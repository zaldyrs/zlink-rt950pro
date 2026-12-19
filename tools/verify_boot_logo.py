#!/usr/bin/env python3
"""Verify the checked-in offline RGB565 boot-logo evidence without Pillow."""

import argparse
import hashlib
import json
from pathlib import Path

WIDTH = 240
HEIGHT = 320
BYTES = WIDTH * HEIGHT * 2


class InvalidLogo(ValueError):
    pass


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def verify(source, prepared, manifest):
    try:
        record = json.loads(manifest.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        raise InvalidLogo("invalid manifest") from exc
    target = record.get("target")
    origin = record.get("source")
    if record.get("schema") != 1 or not isinstance(target, dict) or not isinstance(origin, dict):
        raise InvalidLogo("invalid manifest schema")
    if origin.get("sha256") != digest(source):
        raise InvalidLogo("source digest mismatch")
    if target.get("width") != WIDTH or target.get("height") != HEIGHT:
        raise InvalidLogo("unexpected target geometry")
    if target.get("pixel_format") != "RGB565_BE" or target.get("fit") != "contain":
        raise InvalidLogo("unexpected conversion contract")
    if target.get("bytes") != BYTES or prepared.stat().st_size != BYTES:
        raise InvalidLogo("unexpected RGB565 size")
    if target.get("sha256") != digest(prepared):
        raise InvalidLogo("prepared digest mismatch")
    return record


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("prepared", type=Path)
    parser.add_argument("manifest", type=Path)
    args = parser.parse_args()
    try:
        record = verify(args.source, args.prepared, args.manifest)
    except (OSError, InvalidLogo) as exc:
        parser.error(str(exc))
    print(f"Verified {record['target']['width']}x{record['target']['height']} RGB565 boot-logo evidence.")
    print("Offline asset verification only; no firmware, BTF, panel, or radio validation.")


if __name__ == "__main__":
    main()
