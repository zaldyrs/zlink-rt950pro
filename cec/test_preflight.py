import hashlib
import tempfile
import unittest
from pathlib import Path
from preflight import verify_asset, sdk_status


class PreflightTests(unittest.TestCase):
    def test_integrity(self):
        data = b"verified test fixture"
        asset = {"size": len(data), "sha256": hashlib.sha256(data).hexdigest()}
        with tempfile.TemporaryDirectory() as temp:
            p = Path(temp) / "firmware.bin"
            self.assertEqual(verify_asset(p, asset), "MISSING")
            p.write_bytes(data)
            self.assertEqual(verify_asset(p, asset), "MATCH")
            self.assertEqual(p.read_bytes(), data)
            p.write_bytes(b"x" * len(data))
            self.assertEqual(verify_asset(p, asset), "HASH_MISMATCH")
            p.write_bytes(b"x")
            self.assertEqual(verify_asset(p, asset), "SIZE_MISMATCH")

    def test_missing_sdk(self):
        self.assertEqual(sdk_status(None), "MISSING")


if __name__ == "__main__":
    unittest.main()
