"""Extract software test counts from CI logs; no hardware claim is implied."""
import argparse
import json
import re
from datetime import datetime, timezone
from pathlib import Path

RUST = re.compile(r"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;")
PYTHON = re.compile(r"Ran (\d+) tests? in [0-9.]+s.*?^(OK(?: \(skipped=(\d+)\))?|FAILED(?: \(.*?\))?)$", re.M | re.S)


def extract(rust, python_logs):
    rows = RUST.findall(rust)
    if not rows:
        raise ValueError("missing Rust test summary")
    rp, rf, rs = (sum(int(row[i]) for row in rows) for i in range(3))
    pp = pf = ps = 0
    for log in python_logs:
        match = PYTHON.search(log)
        if not match or match.group(2).startswith("FAILED"):
            raise ValueError("missing or unsuccessful Python test summary")
        skipped = int(match.group(3) or 0)
        count = int(match.group(1))
        if skipped > count:
            raise ValueError("invalid skipped count")
        pp += count - skipped
        ps += skipped
    return {"passed": rp + pp, "failed": rf + pf, "skipped": rs + ps,
            "rust_passed": rp, "python_passed": pp}


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--rust", required=True, type=Path)
    p.add_argument("--python", required=True, action="append", type=Path)
    p.add_argument("--sha", required=True)
    p.add_argument("--output", required=True, type=Path)
    a = p.parse_args()
    if not re.fullmatch(r"[0-9a-f]{40}", a.sha):
        p.error("SHA must be a complete lowercase commit ID")
    counts = extract(a.rust.read_text(), [path.read_text() for path in a.python])
    report = {"source_commit": a.sha, "generated_utc": datetime.now(timezone.utc).isoformat(),
              "automated_tests": counts, "hardware_tests": {"status": "not_recorded_by_ci"},
              "physical_flash_in_ci": "not_performed", "release_decision": "no_go"}
    a.output.write_text(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
