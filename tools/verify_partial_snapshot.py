#!/usr/bin/env python3
"""Read-only integrity check for the fresh, local Ferrite partial snapshot.

This is not a restore tool, full backup validator, signature verifier, or
proof that a snapshot is coherent, authentic, or usable for recovery.
"""

import argparse
import base64
import binascii
import hashlib
import json
import pathlib
import re
import sys
import zlib

EXPECTED = {
    "settings_presets_satellites": ("0x001000", 0x7000),
    "channels_zones_aprs": ("0x010000", 0x48000),
}
MAX_FILE_BYTES = 1024 * 1024


class InvalidSnapshot(ValueError):
    pass


def validate_snapshot(snapshot):
    """Validate fixed coverage and self-declared checksums without revealing data."""
    if not isinstance(snapshot, dict) or snapshot.get("kind") != "ferrite-readonly-partial-raw":
        raise InvalidSnapshot("Unexpected snapshot format")
    if snapshot.get("firmware_version") != "v0.9.10":
        raise InvalidSnapshot("Unexpected firmware version")
    uid = snapshot.get("radio_uid_sha256")
    if not isinstance(uid, str) or not re.fullmatch(r"[0-9a-f]{64}", uid):
        raise InvalidSnapshot("Missing or malformed radio identifier hash")
    regions = snapshot.get("regions")
    if not isinstance(regions, list) or len(regions) != len(EXPECTED):
        raise InvalidSnapshot("Unexpected region count")
    seen = set()
    for region in regions:
        if not isinstance(region, dict):
            raise InvalidSnapshot("Invalid region")
        name = region.get("name")
        if not isinstance(name, str) or name not in EXPECTED or name in seen:
            raise InvalidSnapshot("Unexpected or duplicate region")
        seen.add(name)
        start, length = EXPECTED[name]
        if region.get("start_hex") != start or type(region.get("length")) is not int or region["length"] != length:
            raise InvalidSnapshot("Unexpected region coverage")
        encoded = region.get("data_base64")
        if not isinstance(encoded, str) or len(encoded) != ((length + 2) // 3) * 4:
            raise InvalidSnapshot("Unexpected encoded data length")
        try:
            raw = base64.b64decode(encoded, validate=True)
        except (binascii.Error, ValueError) as exc:
            raise InvalidSnapshot("Invalid data encoding") from exc
        if len(raw) != length:
            raise InvalidSnapshot("Unexpected decoded data length")
        if hashlib.sha256(raw).hexdigest() != region.get("sha256"):
            raise InvalidSnapshot("Region SHA-256 mismatch")
        if f"{zlib.crc32(raw) & 0xffffffff:08X}" != region.get("radio_crc32"):
            raise InvalidSnapshot("Region CRC-32 mismatch")
    return sum(length for _, length in EXPECTED.values())


def main():
    parser = argparse.ArgumentParser(description="Read-only integrity check of a partial Ferrite snapshot")
    parser.add_argument("snapshot", type=pathlib.Path)
    args = parser.parse_args()
    try:
        with args.snapshot.open("rb") as source:
            data = source.read(MAX_FILE_BYTES + 1)
        if len(data) > MAX_FILE_BYTES:
            raise InvalidSnapshot("Snapshot exceeds size limit")
        count = validate_snapshot(json.loads(data))
    except (OSError, UnicodeError, json.JSONDecodeError, InvalidSnapshot) as exc:
        print(f"Snapshot check failed: {exc}", file=sys.stderr)
        return 1
    print(f"Partial snapshot integrity: PASS ({len(EXPECTED)} regions, {count} bytes)")
    print("Calibration and MCU firmware are excluded; authenticity and restore are not verified.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
