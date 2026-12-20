#!/usr/bin/env python3
"""Run bounded, local-only P2 static research without exposing firmware.

This controller is deliberately unable to contact a radio, open a serial port,
extract a package, alter an input, create a package, or publish evidence.  It
only performs local archive-integrity checks and launches Ghidra Headless with
the redacted reporting script supplied beside it.  Private recovery archives
and raw SPI images are rejected before any automated processing.
"""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import shutil
import sqlite3
import subprocess
import sys
import uuid
import zipfile
from collections.abc import Iterator
from typing import Any


SCHEMA_VERSION = 1
MAX_ARCHIVE_BYTES = 128 * 1024 * 1024
PRIVATE_INPUT_NAMES = {
    "spi.bin",
    "calibration.bin",
    "calibration.img",
    "recovery-backup.bin",
}
PRIVATE_SUFFIXES = {".fbin"}
DIRECTORIES = ("Firmware", "Scripts", "Output", "Projects", "Logs")
ROLES = ("bootloader", "updater", "package-parser", "reader", "unknown")


class ResearchError(ValueError):
    """A request outside the bounded local research workflow."""


def utc_now() -> str:
    return dt.datetime.now(tz=dt.timezone.utc).replace(microsecond=0).isoformat()


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for block in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def ensure_local_input_is_allowed(path: Path) -> None:
    """Reject the recovery material that must remain outside automation."""
    lowered = path.name.lower()
    if lowered in PRIVATE_INPUT_NAMES or path.suffix.lower() in PRIVATE_SUFFIXES:
        raise ResearchError("private recovery/SPI input is excluded from automated research")
    if "calibration" in lowered or "backup" in lowered:
        raise ResearchError("calibration and backup inputs are excluded from automated research")


def initialize_layout(root: Path) -> Path:
    root.mkdir(parents=True, exist_ok=True)
    for directory in DIRECTORIES:
        (root / directory).mkdir(exist_ok=True)
    (root / "Output" / "redacted").mkdir(exist_ok=True)
    (root / "Output" / "checkpoints").mkdir(exist_ok=True)
    return root / "Output" / "checkpoints" / "research.sqlite3"


def connect_database(path: Path) -> sqlite3.Connection:
    path.parent.mkdir(parents=True, exist_ok=True)
    connection = sqlite3.connect(path)
    connection.executescript(
        """
        PRAGMA foreign_keys = ON;
        CREATE TABLE IF NOT EXISTS inputs (
            input_id TEXT PRIMARY KEY,
            role TEXT NOT NULL,
            sha256 TEXT NOT NULL,
            byte_length INTEGER NOT NULL,
            registered_utc TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS runs (
            run_id TEXT PRIMARY KEY,
            kind TEXT NOT NULL,
            status TEXT NOT NULL,
            started_utc TEXT NOT NULL,
            completed_utc TEXT,
            details_json TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS checkpoints (
            run_id TEXT NOT NULL REFERENCES runs(run_id),
            step_name TEXT NOT NULL,
            state TEXT NOT NULL,
            updated_utc TEXT NOT NULL,
            evidence_json TEXT NOT NULL,
            PRIMARY KEY (run_id, step_name)
        );
        """
    )
    return connection


def start_run(connection: sqlite3.Connection, kind: str, details: dict[str, Any]) -> str:
    run_id = str(uuid.uuid4())
    connection.execute(
        "INSERT INTO runs VALUES (?, ?, ?, ?, NULL, ?)",
        (run_id, kind, "started", utc_now(), json.dumps(details, sort_keys=True)),
    )
    connection.commit()
    return run_id


def checkpoint(
    connection: sqlite3.Connection, run_id: str, step_name: str, state: str, evidence: dict[str, Any]
) -> None:
    connection.execute(
        """INSERT INTO checkpoints VALUES (?, ?, ?, ?, ?)
           ON CONFLICT(run_id, step_name) DO UPDATE SET
             state=excluded.state, updated_utc=excluded.updated_utc,
             evidence_json=excluded.evidence_json""",
        (run_id, step_name, state, utc_now(), json.dumps(evidence, sort_keys=True)),
    )
    connection.commit()


def finish_run(connection: sqlite3.Connection, run_id: str, status: str) -> None:
    connection.execute(
        "UPDATE runs SET status=?, completed_utc=? WHERE run_id=?", (status, utc_now(), run_id)
    )
    connection.commit()


def register_input(connection: sqlite3.Connection, path: Path, role: str) -> str:
    ensure_local_input_is_allowed(path)
    if not path.is_file():
        raise ResearchError("input is not a regular file")
    input_id = str(uuid.uuid4())
    connection.execute(
        "INSERT INTO inputs VALUES (?, ?, ?, ?, ?)",
        (input_id, role, sha256_file(path), path.stat().st_size, utc_now()),
    )
    connection.commit()
    return input_id


def safe_member_name(name: str) -> str:
    candidate = PurePosixPath(name)
    if not name or candidate.is_absolute() or ".." in candidate.parts:
        raise ResearchError("archive contains an unsafe member name")
    return candidate.as_posix()


def iter_manifest_bindings(value: Any) -> Iterator[tuple[str, str, int | None]]:
    """Yield conventional file/SHA-256 bindings without assuming a vendor schema."""
    if isinstance(value, dict):
        raw_name = value.get("file", value.get("filename", value.get("path")))
        raw_hash = value.get("sha256")
        raw_size = value.get("bytes", value.get("size"))
        if isinstance(raw_name, str) and isinstance(raw_hash, str):
            size = raw_size if isinstance(raw_size, int) and raw_size >= 0 else None
            yield raw_name, raw_hash.lower(), size
        for child in value.values():
            yield from iter_manifest_bindings(child)
    elif isinstance(value, list):
        for child in value:
            yield from iter_manifest_bindings(child)


def choose_manifest(names: set[str], requested: str | None) -> str:
    if requested:
        candidate = safe_member_name(requested)
        if candidate not in names:
            raise ResearchError("requested manifest is not present in archive")
        return candidate
    candidates = sorted(name for name in names if PurePosixPath(name).name.lower() == "manifest.json")
    if len(candidates) != 1:
        raise ResearchError("archive must contain exactly one manifest.json or use --manifest")
    return candidates[0]


def hash_zip_member(archive: zipfile.ZipFile, member: str, maximum_bytes: int) -> str:
    info = archive.getinfo(member)
    if info.file_size > maximum_bytes:
        raise ResearchError("archive member exceeds configured size limit")
    digest = hashlib.sha256()
    with archive.open(info, "r") as source:
        for block in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def inspect_manifest_archive(archive_path: Path, requested_manifest: str | None, maximum_bytes: int) -> dict[str, Any]:
    """Read a ZIP manifest and validate only its declared file digests in place."""
    ensure_local_input_is_allowed(archive_path)
    if maximum_bytes <= 0:
        raise ResearchError("maximum archive size must be positive")
    if not zipfile.is_zipfile(archive_path):
        raise ResearchError("package is not a ZIP-compatible archive")

    with zipfile.ZipFile(archive_path) as archive:
        infos = archive.infolist()
        names: set[str] = set()
        total_size = 0
        for info in infos:
            name = safe_member_name(info.filename)
            if name in names:
                raise ResearchError("archive has duplicate member names")
            if info.flag_bits & 0x1:
                raise ResearchError("encrypted archives are outside this workflow")
            total_size += info.file_size
            if total_size > maximum_bytes:
                raise ResearchError("archive exceeds configured size limit")
            names.add(name)
        manifest_name = choose_manifest(names, requested_manifest)
        manifest_info = archive.getinfo(manifest_name)
        if manifest_info.file_size > 2 * 1024 * 1024:
            raise ResearchError("manifest exceeds configured size limit")
        try:
            manifest = json.loads(archive.read(manifest_info).decode("utf-8"))
        except (UnicodeDecodeError, json.JSONDecodeError) as exc:
            raise ResearchError("manifest is not UTF-8 JSON") from exc

        bindings = list(iter_manifest_bindings(manifest))
        if not bindings:
            raise ResearchError("manifest contains no conventional file/SHA-256 bindings")
        mismatches = 0
        invalid_bindings = 0
        checked = 0
        for raw_member, expected, expected_size in bindings:
            member = safe_member_name(raw_member)
            if member not in names or len(expected) != 64 or any(c not in "0123456789abcdef" for c in expected):
                invalid_bindings += 1
                continue
            info = archive.getinfo(member)
            if expected_size is not None and info.file_size != expected_size:
                mismatches += 1
                continue
            checked += 1
            if hash_zip_member(archive, member, maximum_bytes) != expected:
                mismatches += 1

    return {
        "manifest_found": True,
        "members_seen": len(names),
        "declared_bindings": len(bindings),
        "bindings_checked": checked,
        "invalid_bindings": invalid_bindings,
        "digest_mismatches": mismatches,
        "integrity_pass": checked > 0 and invalid_bindings == 0 and mismatches == 0,
    }


def redacted_output(root: Path, run_id: str, payload: dict[str, Any]) -> Path:
    destination = root / "Output" / "redacted" / f"{run_id}.json"
    destination.write_text(json.dumps(payload, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    return destination


def headless_executable(ghidra_home: Path) -> Path:
    candidates = (ghidra_home / "support" / "analyzeHeadless.bat", ghidra_home / "support" / "analyzeHeadless")
    for candidate in candidates:
        if candidate.is_file():
            return candidate
    raise ResearchError("Ghidra Headless executable was not found under --ghidra-home")


def sibling_log_path(log_file: Path, label: str) -> Path:
    suffix = log_file.suffix or ".log"
    return log_file.with_name(f"{log_file.stem}.{label}{suffix}")


def requires_windows_batch_staging(path: Path) -> bool:
    """Ghidra's Windows batch launcher cannot safely expand these characters."""
    return os.name == "nt" and any(character in path.name for character in "()&|<>^%!")


def stage_import_hard_link(source: Path, root: Path, run_id: str) -> Path:
    """Create a same-volume, generated hard link without changing the input."""
    staging = root / "Output" / "staging"
    staging.mkdir(parents=True, exist_ok=True)
    suffix = source.suffix.lower() or ".bin"
    staged = staging / f"{run_id}-input{suffix}"
    try:
        os.link(source, staged)
    except OSError as exc:
        raise ResearchError("could not create the required local staging hard link") from exc
    return staged


def build_headless_command(
    args: argparse.Namespace, output: Path, import_input: Path | None = None
) -> list[str]:
    executable = headless_executable(args.ghidra_home)
    script_path = Path(__file__).resolve().parent / "ghidra-scripts"
    if args.mode == "import":
        if not args.input:
            raise ResearchError("--input is required for import mode")
        ensure_local_input_is_allowed(args.input)
        action = ["-import", str(import_input or args.input)]
    else:
        if not args.program_name:
            raise ResearchError("--program-name is required for resume mode")
        action = ["-process", args.program_name, "-noanalysis"]
    scripts = {
        "g01": "P2RedactedG01.java",
        "mapping": "P2RedactedMapping.java",
        "host": "P2RedactedHostTool.java",
    }
    script = scripts[args.report]
    command = [
        str(executable),
        str(args.project_location),
        args.project_name,
        *action,
        "-scriptPath",
        str(script_path),
        "-log",
        str(args.log_file),
        "-scriptlog",
        str(sibling_log_path(args.log_file, "script")),
        "-postScript",
        script,
        str(output),
        args.role,
    ]
    return command


def command_init(args: argparse.Namespace) -> int:
    database = initialize_layout(args.root)
    with connect_database(database) as connection:
        run_id = start_run(connection, "initialize", {"schema": SCHEMA_VERSION})
        checkpoint(connection, run_id, "layout", "complete", {"directories": len(DIRECTORIES)})
        finish_run(connection, run_id, "complete")
    print("Research layout and local checkpoint database initialized.")
    return 0


def command_doctor(args: argparse.Namespace) -> int:
    findings = {
        "python": sys.version_info >= (3, 11),
        # shutil.which honours PATHEXT on Windows, so git.exe is found without
        # treating an extensionless POSIX filename as the only valid form.
        "git": bool(shutil.which("git")),
        "ghidra_headless": False,
    }
    try:
        headless_executable(args.ghidra_home)
        findings["ghidra_headless"] = True
    except ResearchError:
        pass
    for name, passed in findings.items():
        print(f"{name}: {'PASS' if passed else 'BLOCKED'}")
    print("Doctor checks executable availability only; it does not start Ghidra or access a device.")
    return 0 if all(findings.values()) else 2


def command_package(args: argparse.Namespace) -> int:
    database = initialize_layout(args.root)
    with connect_database(database) as connection:
        run_id = start_run(connection, "package_integrity", {"schema": SCHEMA_VERSION})
        try:
            summary = inspect_manifest_archive(args.archive, args.manifest, args.max_bytes)
            checkpoint(connection, run_id, "manifest_integrity", "complete", summary)
            finish_run(connection, run_id, "complete" if summary["integrity_pass"] else "failed")
        except (OSError, ResearchError, zipfile.BadZipFile) as exc:
            checkpoint(connection, run_id, "manifest_integrity", "blocked", {"reason": str(exc)})
            finish_run(connection, run_id, "blocked")
            raise ResearchError(str(exc)) from exc
    redacted_output(args.root, run_id, {"schema": SCHEMA_VERSION, "kind": "package_integrity", "summary": summary})
    print("Package manifest integrity: " + ("PASS" if summary["integrity_pass"] else "FAIL"))
    print("Only a redacted local summary was written; no archive content was extracted or published.")
    return 0 if summary["integrity_pass"] else 1


def command_headless(args: argparse.Namespace) -> int:
    database = initialize_layout(args.root)
    args.project_location.mkdir(parents=True, exist_ok=True)
    args.log_file.parent.mkdir(parents=True, exist_ok=True)
    script_log = sibling_log_path(args.log_file, "script")
    launcher_log = sibling_log_path(args.log_file, "launcher")
    staged_input: Path | None = None
    with connect_database(database) as connection:
        run_id = start_run(
            connection,
            "ghidra_" + args.report,
            {"schema": SCHEMA_VERSION, "mode": args.mode, "role": args.role, "report": args.report},
        )
        try:
            if args.mode == "import":
                if not args.input:
                    raise ResearchError("--input is required for import mode")
                input_id = register_input(connection, args.input, args.role)
                checkpoint(connection, run_id, "input_registered", "complete", {"input_id": input_id})
            output = args.root / "Output" / "redacted" / f"{run_id}-{args.report}.json"
            if args.execute and args.mode == "import" and requires_windows_batch_staging(args.input):
                staged_input = stage_import_hard_link(args.input, args.root, run_id)
            command = build_headless_command(args, output, staged_input)
            checkpoint(
                connection,
                run_id,
                "headless_command",
                "prepared",
                {
                    "mode": args.mode,
                    "role": args.role,
                    "report": args.report,
                    "windows_batch_staging": staged_input is not None,
                },
            )
            if not args.execute:
                finish_run(connection, run_id, "prepared")
                print("Headless run prepared. Re-run with --execute on the local research host.")
                print("No command line is echoed because it may contain private local paths.")
                return 0
            # Ghidra owns --log and --scriptlog. Keep launcher output separate
            # so Windows never has two writers holding the same log file.
            with launcher_log.open("w", encoding="utf-8", errors="backslashreplace") as log:
                completed = subprocess.run(command, stdout=log, stderr=subprocess.STDOUT, check=False)
            state = "complete" if completed.returncode == 0 and output.is_file() else "failed"
            diagnostics = {
                "exit_code": completed.returncode,
                "redacted_output": output.is_file(),
                "application_log_nonempty": args.log_file.is_file() and args.log_file.stat().st_size > 0,
                "script_log_nonempty": script_log.is_file() and script_log.stat().st_size > 0,
                "launcher_log_nonempty": launcher_log.is_file() and launcher_log.stat().st_size > 0,
                "windows_batch_staging": staged_input is not None,
            }
            checkpoint(
                connection,
                run_id,
                "ghidra_" + args.report,
                state,
                diagnostics,
            )
            finish_run(connection, run_id, state)
        except (OSError, ResearchError) as exc:
            checkpoint(connection, run_id, "headless_command", "blocked", {"reason": str(exc)})
            finish_run(connection, run_id, "blocked")
            raise ResearchError(str(exc)) from exc
        finally:
            if staged_input is not None:
                try:
                    staged_input.unlink()
                except OSError as exc:
                    checkpoint(connection, run_id, "staging_cleanup", "blocked", {"reason": str(exc)})
                    finish_run(connection, run_id, "blocked")
                    raise ResearchError("could not remove generated local staging hard link") from exc
    if state != "complete":
        raise ResearchError(
            "Ghidra Headless did not produce the redacted result "
            f"(exit={diagnostics['exit_code']}; application_log={'yes' if diagnostics['application_log_nonempty'] else 'no'}; "
            f"script_log={'yes' if diagnostics['script_log_nonempty'] else 'no'}; "
            f"launcher_log={'yes' if diagnostics['launcher_log_nonempty'] else 'no'}). "
            "Do not retry import; use a sanitized local diagnostic."
        )
    print("Ghidra completed locally and produced a redacted result.")
    return 0


def parser() -> argparse.ArgumentParser:
    program = argparse.ArgumentParser(description=__doc__)
    subcommands = program.add_subparsers(dest="command", required=True)

    init = subcommands.add_parser("init", help="create only the local research layout and checkpoint database")
    init.add_argument("--root", type=Path, required=True)
    init.set_defaults(handler=command_init)

    doctor = subcommands.add_parser("doctor", help="check local executable availability without starting Ghidra")
    doctor.add_argument("--ghidra-home", type=Path, required=True)
    doctor.set_defaults(handler=command_doctor)

    package = subcommands.add_parser("package", help="verify a ZIP package manifest in place")
    package.add_argument("--root", type=Path, required=True)
    package.add_argument("--archive", type=Path, required=True)
    package.add_argument("--manifest")
    package.add_argument("--max-bytes", type=int, default=MAX_ARCHIVE_BYTES)
    package.set_defaults(handler=command_package)

    headless = subcommands.add_parser("headless", help="prepare or run a bounded local G-01 analysis")
    headless.add_argument("--root", type=Path, required=True)
    headless.add_argument("--ghidra-home", type=Path, required=True)
    headless.add_argument("--project-location", type=Path, required=True)
    headless.add_argument("--project-name", required=True)
    headless.add_argument("--mode", choices=("import", "resume"), required=True)
    headless.add_argument("--report", choices=("mapping", "g01", "host"), default="g01")
    headless.add_argument("--input", type=Path)
    headless.add_argument("--program-name")
    headless.add_argument("--role", choices=ROLES, required=True)
    headless.add_argument("--log-file", type=Path, required=True)
    headless.add_argument("--execute", action="store_true")
    headless.set_defaults(handler=command_headless)
    return program


def main() -> int:
    arguments = parser().parse_args()
    try:
        return arguments.handler(arguments)
    except ResearchError as exc:
        print(f"BLOCKED: {exc}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
