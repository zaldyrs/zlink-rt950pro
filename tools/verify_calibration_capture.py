#!/usr/bin/env python3
"""Compare two fresh calibration-sector captures without modifying them.

Identical bytes and nonblank content do not prove source identity, independent
acquisition, actual calibration coverage, authenticity or a usable restore.
This tool never accesses a radio and does not create a backup.
"""

import argparse
import os
import pathlib
import sys

REFERENCE_SECTOR_BYTES = 4096


class InvalidCapture(ValueError):
    pass


def check_captures(first, second):
    if len(first) != REFERENCE_SECTOR_BYTES or len(second) != REFERENCE_SECTOR_BYTES:
        raise InvalidCapture("Each capture must be exactly 4096 bytes")
    if first != second:
        raise InvalidCapture("Captures differ")
    if first == bytes(REFERENCE_SECTOR_BYTES) or first == bytes([255]) * REFERENCE_SECTOR_BYTES:
        raise InvalidCapture("The matching captures are entirely blank")


def main():
    parser = argparse.ArgumentParser(description="Compare two fresh calibration-sector captures read-only")
    parser.add_argument("first", type=pathlib.Path)
    parser.add_argument("second", type=pathlib.Path)
    args = parser.parse_args()
    try:
        if os.path.samefile(args.first, args.second):
            raise InvalidCapture("Provide two distinct files")
        with args.first.open("rb") as f:
            first = f.read(REFERENCE_SECTOR_BYTES + 1)
        with args.second.open("rb") as f:
            second = f.read(REFERENCE_SECTOR_BYTES + 1)
        check_captures(first, second)
    except (OSError, InvalidCapture) as exc:
        print(f"Calibration comparison failed: {exc}", file=sys.stderr)
        return 1
    print("Two 4096-byte nonblank files match.")
    print("This does not prove independent reads, radio identity, authenticity, or restoration.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
