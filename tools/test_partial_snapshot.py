import base64
import copy
import hashlib
import importlib.util
import pathlib
import unittest
import zlib

path = pathlib.Path(__file__).resolve().parents[1] / "tools" / "verify_partial_snapshot.py"
spec = importlib.util.spec_from_file_location("verify_partial_snapshot", path)
verifier = importlib.util.module_from_spec(spec)
spec.loader.exec_module(verifier)


def fixture():
    regions = []
    for name, (start, length) in verifier.EXPECTED.items():
        raw = bytes((i % 251 for i in range(length)))
        regions.append({"name": name, "start_hex": start, "length": length,
                        "data_base64": base64.b64encode(raw).decode("ascii"),
                        "sha256": hashlib.sha256(raw).hexdigest(),
                        "radio_crc32": f"{zlib.crc32(raw) & 0xffffffff:08X}"})
    return {"kind": "ferrite-readonly-partial-raw", "firmware_version": "v0.9.10",
            "radio_uid_sha256": "a" * 64, "regions": regions}


class SnapshotChecks(unittest.TestCase):
    def test_valid_synthetic_snapshot(self):
        self.assertEqual(verifier.validate_snapshot(fixture()), 0x7000 + 0x48000)

    def test_corruption_is_rejected(self):
        obj = fixture()
        data = bytearray(base64.b64decode(obj["regions"][0]["data_base64"]))
        data[0] ^= 1
        obj["regions"][0]["data_base64"] = base64.b64encode(data).decode("ascii")
        with self.assertRaises(verifier.InvalidSnapshot):
            verifier.validate_snapshot(obj)

    def test_duplicate_and_changed_coverage_are_rejected(self):
        obj = fixture()
        obj["regions"][1] = copy.deepcopy(obj["regions"][0])
        with self.assertRaises(verifier.InvalidSnapshot):
            verifier.validate_snapshot(obj)
        obj = fixture()
        obj["regions"][0]["start_hex"] = "0x00F000"
        with self.assertRaises(verifier.InvalidSnapshot):
            verifier.validate_snapshot(obj)


if __name__ == "__main__":
    unittest.main()
