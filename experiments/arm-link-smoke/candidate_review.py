"""Build a deliberately blocked Alpha 01 candidate-review manifest.

This tool only reads an Alpha 01 offline-evidence JSON file and writes a
review record.  It never opens a serial port, changes package bytes, creates
model tags, or authorizes installation.
"""
import argparse
import json
import re
from pathlib import Path

# Raw strings need one backslash for the regex end anchor; two match a literal backslash.
SHA1 = re.compile(r"[0-9a-f]{40}\Z")
SHA256 = re.compile(r"[0-9a-f]{64}\Z")
REQUIRED_MANUAL_GATES = (
    "Measured bootloader handoff, clock, and watchdog margin",
    "Independent whole-path stack and fault review",
    "Monitored RF and current setup with independent stop observation",
    "Recovery from a non-booting independent application",
    "Separate review and explicit approval of an exact installable package",
)


def _require(condition, message):
    if not condition:
        raise ValueError(message)


def _digest(value, field, width):
    _require(isinstance(value, str) and (SHA1 if width == 40 else SHA256).fullmatch(value),
             f"invalid {field}")
    return value


def build_review(evidence):
    """Return a review-only manifest or reject incomplete Alpha evidence."""
    _require(isinstance(evidence, dict), "evidence object required")
    _require(evidence.get("offline_only") is True, "offline-only safeguard missing")
    _require(evidence.get("flash_authorized") is False, "flash authorization must remain false")
    _require(evidence.get("invalid_tags_preserved") is True, "invalid model-tag safeguard missing")
    _require(evidence.get("release") == "NO-GO", "release decision must remain NO-GO")
    _require(evidence.get("physical_startup") == "NOT TESTED",
             "physical startup status must remain NOT TESTED")

    source_commit = _digest(evidence.get("source_commit"), "source_commit", 40)
    image_sha = _digest(evidence.get("sha256"), "sha256", 64)
    transfer_sha = _digest(evidence.get("transfer_sha256"), "transfer_sha256", 64)
    btf_sha = _digest(evidence.get("btf_sha256"), "btf_sha256", 64)

    decoded = evidence.get("bytes")
    padded = evidence.get("padded_bytes")
    package = evidence.get("btf_bytes")
    _require(type(decoded) is int and decoded > 0, "invalid decoded byte count")
    _require(type(padded) is int and padded >= decoded and padded % 1024 == 0,
             "invalid padded byte count")
    _require(type(package) is int and package == padded + 1024 and package % 1024 == 0,
             "invalid canonical BTF byte count")

    unresolved = (
        "candidate_board_prepare",
        "candidate_clock_handoff",
        "candidate_native_diagnostic",
    )
    _require(
        all(
            isinstance(evidence.get(name), str)
            and evidence[name].startswith("unresolved:")
            for name in unresolved
        ),
        "whole-path unresolved findings must remain explicit",
    )

    return {
        "schema": 1,
        "candidate_class": "guarded_offline_review_only",
        "source_commit": source_commit,
        "image": {
            "decoded_sha256": image_sha,
            "transfer_sha256": transfer_sha,
            "btf_sha256": btf_sha,
            "decoded_bytes": decoded,
            "padded_bytes": padded,
            "btf_bytes": package,
            "invalid_model_tags_preserved": True,
        },
        "automatic_checks": {
            "offline_only": True,
            "flash_authorized": False,
            "physical_startup": "NOT TESTED",
            "release": "NO-GO",
            "unresolved_whole_path_entries": list(unresolved),
        },
        "installation": {
            "status": "BLOCKED",
            "candidate_is_installable": False,
            "authorization_present": False,
            "manual_gates": list(REQUIRED_MANUAL_GATES),
        },
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("evidence", type=Path)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    evidence = json.loads(args.evidence.read_text(encoding="utf-8"))
    args.output.write_text(json.dumps(build_review(evidence), indent=2, sort_keys=True) + "\n",
                           encoding="utf-8")


if __name__ == "__main__":
    main()
