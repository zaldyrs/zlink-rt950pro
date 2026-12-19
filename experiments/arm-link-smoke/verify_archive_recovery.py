"""Read-only consistency check for private RT-950 backup archives.

This deliberately weaker evidence path verifies two private ``.fbin`` archives
against their own manifests and a separately recorded recovery-package digest.
It does not replace ``verify_private_recovery.py``: it cannot establish a
historical calibration fingerprint, post-recovery state, restore capability, or
authorization to install anything.
"""

import argparse
import hashlib
import json
from pathlib import Path
import re
import zipfile
import zlib

from verify_private_recovery import CAL_BYTES, CAL_OFFSET, SPI_BYTES


class InvalidArchive(ValueError):
    pass


def _require(condition, message):
    if not condition:
        raise InvalidArchive(message)


def _sha(data):
    return hashlib.sha256(data).hexdigest()


def _parse_manifest(raw):
    def unique(pairs):
        result = {}
        for name, value in pairs:
            if name in result:
                raise InvalidArchive("duplicate manifest field")
            result[name] = value
        return result

    try:
        return json.loads(raw.decode("utf-8-sig"), object_pairs_hook=unique)
    except (UnicodeError, json.JSONDecodeError, ValueError) as exc:
        if isinstance(exc, InvalidArchive):
            raise
        raise InvalidArchive("invalid manifest") from exc


def _crc32(value):
    if isinstance(value, int) and not isinstance(value, bool) and 0 <= value <= 0xffffffff:
        return value
    if isinstance(value, str) and re.fullmatch(r"[0-9a-fA-F]{8}", value):
        return int(value, 16)
    raise InvalidArchive("invalid manifest SPI CRC32")


def _entry(archive, name):
    matches = [item for item in archive.infolist() if item.filename == name]
    _require(len(matches) == 1 and not matches[0].is_dir(), "invalid archive entry layout")
    return matches[0]


def read_archive(path):
    """Read and validate one archive without writing extracted data."""
    try:
        with zipfile.ZipFile(path) as archive:
            _require(archive.testzip() is None, "archive CRC check failed")
            manifest = _parse_manifest(archive.read(_entry(archive, "manifest.json")))
            spi_record = manifest.get("spi")
            _require(isinstance(spi_record, dict), "invalid manifest SPI record")
            _require(spi_record.get("file") == "spi.bin", "unexpected manifest SPI entry")
            _require(spi_record.get("bytes") == SPI_BYTES, "unexpected manifest SPI size")
            expected_sha = spi_record.get("sha256")
            _require(isinstance(expected_sha, str) and re.fullmatch(r"[0-9a-fA-F]{64}", expected_sha),
                     "invalid manifest SPI SHA256")
            expected_crc = _crc32(spi_record.get("crc32"))
            spi = archive.read(_entry(archive, "spi.bin"))
    except (OSError, zipfile.BadZipFile) as exc:
        raise InvalidArchive("unable to read archive") from exc

    _require(len(spi) == SPI_BYTES, "unexpected archive SPI size")
    _require(_sha(spi) == expected_sha.lower(), "manifest SPI SHA256 mismatch")
    _require((zlib.crc32(spi) & 0xffffffff) == expected_crc, "manifest SPI CRC32 mismatch")
    marker = manifest.get("marker")
    _require(isinstance(marker, str) and re.fullmatch(r"[0-9a-fA-F]{32}", marker),
             "invalid manifest marker")
    radio_id = manifest.get("radio_id")
    _require(isinstance(radio_id, str) and radio_id, "invalid manifest radio identity")
    return {"spi": spi, "marker": bytes.fromhex(marker), "radio_id": radio_id}


def verify(archive_a, archive_b, recovery, expected_recovery_sha):
    """Return only non-secret consistency claims for two independent archives."""
    _require(isinstance(expected_recovery_sha, str)
             and re.fullmatch(r"[0-9a-fA-F]{64}", expected_recovery_sha),
             "invalid recovery SHA256")
    first = read_archive(archive_a)
    second = read_archive(archive_b)
    _require(first["radio_id"] == second["radio_id"], "archive radio identities differ")
    _require(first["spi"] == second["spi"], "archive SPI copies differ")
    calibration = first["spi"][CAL_OFFSET:CAL_OFFSET + CAL_BYTES]
    _require(calibration not in (bytes(CAL_BYTES), b"\xff" * CAL_BYTES),
             "blank calibration")
    _require(first["marker"] == second["marker"], "archive markers differ")
    _require(len(first["marker"]) == 16, "invalid marker length")
    _require(0 < len(recovery) <= 32 * 1024 * 1024, "unexpected recovery package size")
    _require(_sha(recovery) == expected_recovery_sha.lower(), "recovery package hash mismatch")
    return {
        "archive_manifests_match_spi": True,
        "archive_radio_identities_match": True,
        "spi_copies_match": True,
        "calibration_slices_match": True,
        "calibration_slices_nonblank": True,
        "marker_length_valid": True,
        "markers_match": True,
        "recovery_sha256_matches_record": True,
        "historical_calibration_crc_verified": False,
        "historical_post_recovery_report_verified": False,
        "physical_recovery_verified": False,
        "restore_tested": False,
        "flash_authorized": False,
        "read_only": True,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive-a", type=Path, required=True)
    parser.add_argument("--archive-b", type=Path, required=True)
    parser.add_argument("--recovery", type=Path, required=True)
    parser.add_argument("--recovery-sha256", required=True)
    args = parser.parse_args()
    try:
        if args.archive_a.samefile(args.archive_b):
            parser.error("two distinct archive files required")
        result = verify(args.archive_a, args.archive_b, args.recovery.read_bytes(),
                        args.recovery_sha256)
    except OSError:
        parser.exit(1, "FAIL: unable to access a required local file\n")
    except InvalidArchive as exc:
        parser.exit(1, f"FAIL: {exc}\n")
    print(json.dumps(result, sort_keys=True))


if __name__ == "__main__":
    main()
