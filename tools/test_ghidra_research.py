#!/usr/bin/env python3
"""Regression tests for the bounded local Ghidra research controller."""

import argparse
import contextlib
import hashlib
import io
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch
import zipfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ghidra_research as research  # noqa: E402


class PackageInspectionTests(unittest.TestCase):
    def write_archive(self, root: Path, digest: str | None = None) -> Path:
        payload = b"public reference payload"
        manifest = {
            "payloads": [
                {
                    "file": "payload.bin",
                    "bytes": len(payload),
                    "sha256": digest or hashlib.sha256(payload).hexdigest(),
                }
            ]
        }
        archive = root / "reference.ffw"
        with zipfile.ZipFile(archive, "w") as bundle:
            bundle.writestr("manifest.json", json.dumps(manifest))
            bundle.writestr("payload.bin", payload)
        return archive

    def test_manifest_digest_binding_passes_without_extracting(self):
        with tempfile.TemporaryDirectory() as temporary:
            summary = research.inspect_manifest_archive(self.write_archive(Path(temporary)), None, 1024 * 1024)
        self.assertTrue(summary["integrity_pass"])
        self.assertEqual(summary["bindings_checked"], 1)
        self.assertEqual(summary["digest_mismatches"], 0)

    def test_digest_mismatch_is_reported_as_failure(self):
        with tempfile.TemporaryDirectory() as temporary:
            summary = research.inspect_manifest_archive(self.write_archive(Path(temporary), "0" * 64), None, 1024 * 1024)
        self.assertFalse(summary["integrity_pass"])
        self.assertEqual(summary["digest_mismatches"], 1)

    def test_private_recovery_archive_is_rejected_before_opening(self):
        with tempfile.TemporaryDirectory() as temporary:
            private = Path(temporary) / "private.fbin"
            private.write_bytes(b"not opened")
            with self.assertRaisesRegex(research.ResearchError, "excluded"):
                research.inspect_manifest_archive(private, None, 1024 * 1024)

    def test_unsafe_manifest_member_is_rejected(self):
        with tempfile.TemporaryDirectory() as temporary:
            archive = Path(temporary) / "reference.ffw"
            with zipfile.ZipFile(archive, "w") as bundle:
                bundle.writestr("manifest.json", json.dumps({"file": "../payload.bin", "sha256": "0" * 64}))
            with self.assertRaisesRegex(research.ResearchError, "unsafe"):
                research.inspect_manifest_archive(archive, None, 1024 * 1024)


class ControllerTests(unittest.TestCase):
    def test_layout_creates_only_research_metadata(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary) / "Research"
            database = research.initialize_layout(root)
            self.assertTrue(database.parent.is_dir())
            with research.connect_database(database) as connection:
                tables = {row[0] for row in connection.execute("SELECT name FROM sqlite_master WHERE type='table'")}
        self.assertTrue({"inputs", "runs", "checkpoints"}.issubset(tables))

    def test_resume_command_never_requests_reanalysis_or_overwrite(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            ghidra_home = root / "ghidra"
            executable = ghidra_home / "support" / "analyzeHeadless"
            executable.parent.mkdir(parents=True)
            executable.write_text("placeholder", encoding="utf-8")
            arguments = argparse.Namespace(
                ghidra_home=ghidra_home,
                project_location=root / "Projects",
                project_name="ZLinkP2",
                mode="resume",
                report="g01",
                input=None,
                program_name="ExistingProgram",
                role="updater",
                log_file=root / "Logs" / "run.log",
            )
            command = research.build_headless_command(arguments, root / "Output" / "result.json")
        self.assertIn("-process", command)
        self.assertIn("-noanalysis", command)
        self.assertNotIn("-overwrite", command)
        self.assertIn("P2RedactedG01.java", command)
        post_script = command.index("-postScript")
        self.assertLess(command.index("-log"), post_script)
        self.assertLess(command.index("-scriptlog"), post_script)
        self.assertEqual(command[post_script + 1], "P2RedactedG01.java")
        self.assertEqual(len(command), post_script + 4)

    def test_log_paths_do_not_share_a_writer(self):
        log_file = Path("C:/Research/Logs/mapping.log")
        self.assertEqual(research.sibling_log_path(log_file, "script").name, "mapping.script.log")
        self.assertEqual(research.sibling_log_path(log_file, "launcher").name, "mapping.launcher.log")

    def test_windows_batch_unsafe_import_uses_generated_hard_link(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            source = root / "ferrite-reader (2).btf"
            source.write_bytes(b"static input")
            with patch.object(research.os, "name", "nt"):
                self.assertTrue(research.requires_windows_batch_staging(source))
            staged = research.stage_import_hard_link(source, root, "run-id")
            self.assertEqual(staged.name, "run-id-input.btf")
            self.assertEqual(staged.read_bytes(), b"static input")
            self.assertEqual(source.read_bytes(), b"static input")
            staged.unlink()

    def test_staged_import_path_replaces_unsafe_original_in_command(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            ghidra_home = root / "ghidra"
            executable = ghidra_home / "support" / "analyzeHeadless"
            executable.parent.mkdir(parents=True)
            executable.write_text("placeholder", encoding="utf-8")
            original = root / "ferrite-reader (2).btf"
            staged = root / "Output" / "staging" / "run-id-input.btf"
            arguments = argparse.Namespace(
                ghidra_home=ghidra_home,
                project_location=root / "Projects",
                project_name="ZLinkP2",
                mode="import",
                report="mapping",
                input=original,
                program_name=None,
                role="reader",
                log_file=root / "Logs" / "run.log",
            )
            command = research.build_headless_command(arguments, root / "Output" / "result.json", staged)
        import_index = command.index("-import")
        self.assertEqual(command[import_index + 1], str(staged))
        self.assertNotIn(str(original), command)

    def test_mapping_report_uses_redacted_mapping_script(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            ghidra_home = root / "ghidra"
            executable = ghidra_home / "support" / "analyzeHeadless"
            executable.parent.mkdir(parents=True)
            executable.write_text("placeholder", encoding="utf-8")
            arguments = argparse.Namespace(
                ghidra_home=ghidra_home,
                project_location=root / "Projects",
                project_name="ZLinkP2",
                mode="resume",
                report="mapping",
                input=None,
                program_name="ExistingProgram",
                role="updater",
                log_file=root / "Logs" / "run.log",
            )
            command = research.build_headless_command(arguments, root / "Output" / "result.json")
        self.assertIn("P2RedactedMapping.java", command)
        self.assertNotIn("P2RedactedG01.java", command)

    def test_host_report_uses_redacted_host_script(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            ghidra_home = root / "ghidra"
            executable = ghidra_home / "support" / "analyzeHeadless"
            executable.parent.mkdir(parents=True)
            executable.write_text("placeholder", encoding="utf-8")
            arguments = argparse.Namespace(
                ghidra_home=ghidra_home,
                project_location=root / "Projects",
                project_name="ZLinkP2HostConsole",
                mode="resume",
                report="host",
                input=None,
                program_name="ExistingHostProgram",
                role="unknown",
                log_file=root / "Logs" / "host.log",
            )
            command = research.build_headless_command(arguments, root / "Output" / "result.json")
        self.assertIn("P2RedactedHostTool.java", command)
        self.assertNotIn("P2RedactedMapping.java", command)
        self.assertNotIn("P2RedactedG01.java", command)

    def test_parser_accepts_host_report(self):
        arguments = research.parser().parse_args(
            [
                "headless",
                "--root", "Research",
                "--ghidra-home", "Ghidra",
                "--project-location", "Projects",
                "--project-name", "ZLinkP2HostConsole",
                "--mode", "import",
                "--report", "host",
                "--input", "console.exe",
                "--role", "unknown",
                "--log-file", "Logs/host.log",
            ]
        )
        self.assertEqual(arguments.report, "host")

    def test_doctor_accepts_windows_git_executable(self):
        with tempfile.TemporaryDirectory() as temporary:
            ghidra_home = Path(temporary) / "ghidra"
            executable = ghidra_home / "support" / "analyzeHeadless"
            executable.parent.mkdir(parents=True)
            executable.write_text("placeholder", encoding="utf-8")
            arguments = argparse.Namespace(ghidra_home=ghidra_home)
            with patch.object(research.shutil, "which", return_value=r"C:\Program Files\Git\cmd\git.exe"):
                with contextlib.redirect_stdout(io.StringIO()):
                    result = research.command_doctor(arguments)
        self.assertEqual(result, 0)


if __name__ == "__main__":
    unittest.main()
