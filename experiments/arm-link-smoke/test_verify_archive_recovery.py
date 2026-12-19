import hashlib
import json
from pathlib import Path
import tempfile
import unittest
import zipfile
import zlib

from verify_archive_recovery import InvalidArchive, verify
from verify_private_recovery import CAL_BYTES, CAL_OFFSET, SPI_BYTES


class ArchiveRecoveryTests(unittest.TestCase):
    def setUp(self):
        self.spi = bytearray(SPI_BYTES)
        self.spi[CAL_OFFSET:CAL_OFFSET + CAL_BYTES] = b"\x42" * CAL_BYTES
        self.spi = bytes(self.spi)
        self.marker = bytes(range(16))
        self.recovery = b"synthetic recovery package"

    def archive(self, path, spi=None, marker=None, radio_id="private-radio", crc_as_int=False,
                manifest_spi_sha=None):
        spi = self.spi if spi is None else spi
        marker = self.marker if marker is None else marker
        crc = zlib.crc32(spi) & 0xffffffff
        manifest = {
            "format": "synthetic-fbin",
            "version": 1,
            "radio_id": radio_id,
            "spi": {
                "file": "spi.bin",
                "bytes": len(spi),
                "sha256": manifest_spi_sha or hashlib.sha256(spi).hexdigest(),
                "crc32": crc if crc_as_int else f"{crc:08x}",
            },
            "marker": marker.hex(),
        }
        with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as archive:
            archive.writestr("manifest.json", json.dumps(manifest))
            archive.writestr("spi.bin", spi)

    def test_valid_archives_are_explicitly_limited(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.archive(root / "a.fbin")
            self.archive(root / "b.fbin", crc_as_int=True)
            result = verify(root / "a.fbin", root / "b.fbin", self.recovery,
                            hashlib.sha256(self.recovery).hexdigest())
        self.assertTrue(result["archive_manifests_match_spi"])
        self.assertTrue(result["calibration_slices_nonblank"])
        self.assertFalse(result["historical_calibration_crc_verified"])
        self.assertFalse(result["historical_post_recovery_report_verified"])
        self.assertFalse(result["physical_recovery_verified"])
        self.assertFalse(result["restore_tested"])
        self.assertFalse(result["flash_authorized"])
        self.assertTrue(result["read_only"])

    def test_rejects_mismatch_and_invalid_manifest_material(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.archive(root / "a.fbin")
            changed = bytearray(self.spi)
            changed[0] = 1
            self.archive(root / "different.fbin", bytes(changed))
            with self.assertRaisesRegex(InvalidArchive, "SPI copies differ"):
                verify(root / "a.fbin", root / "different.fbin", self.recovery,
                       hashlib.sha256(self.recovery).hexdigest())
            self.archive(root / "marker.fbin", marker=bytes(15))
            with self.assertRaisesRegex(InvalidArchive, "marker"):
                verify(root / "a.fbin", root / "marker.fbin", self.recovery,
                       hashlib.sha256(self.recovery).hexdigest())

    def test_rejects_archive_manifest_digest_tampering(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            path = root / "bad.fbin"
            self.archive(path, manifest_spi_sha="0" * 64)
            self.archive(root / "other.fbin")
            with self.assertRaisesRegex(InvalidArchive, "SHA256 mismatch"):
                verify(path, root / "other.fbin", self.recovery,
                       hashlib.sha256(self.recovery).hexdigest())


if __name__ == "__main__":
    unittest.main()
