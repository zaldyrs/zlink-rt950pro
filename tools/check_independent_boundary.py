#!/usr/bin/env python3
"""Fail closed if the standalone Z-Link branch gains an upstream runtime dependency
or a potentially installable reference-layout binary. Offline repository gate only.
"""
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[1]
problems = []
for manifest in ROOT.rglob("Cargo.toml"):
    if any(p in {"target", ".git"} for p in manifest.parts):
        continue
    source = manifest.read_text(encoding="utf-8")
    # Deliberately conservative: no Ferrite package, Git or local path reference.
    if re.search(r"(?im)^\s*(?:ferrite(?:[-_][\w-]+)?\s*=|[^#\n]*FerriteFW/ferrite)", source):
        problems.append(f"upstream dependency in {manifest.relative_to(ROOT)}")
for path in (ROOT / "experiments/arm-link-smoke").rglob("*"):
    if path.is_file() and path.suffix in {".rs", ".x", ".ld"}:
        s = path.read_text(encoding="utf-8", errors="replace")
        # The reference-layout deliberately carries invalid zero model tags.
        # Never permit real RT-950 model bytes in the synthetic experiment.
        if "RT-950      " in s or 'b"RT-950' in s:
            problems.append(f"installable model tag in synthetic experiment: {path.relative_to(ROOT)}")
if problems:
    print("\n".join(problems), file=sys.stderr)
    sys.exit(1)
print("Independent source boundary PASS (static scan only; not hardware certification).")
