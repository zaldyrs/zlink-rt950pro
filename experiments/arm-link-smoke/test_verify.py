import pathlib
import struct
import unittest

from verify_elf import verify

ELF = pathlib.Path(__file__).parent / "target/thumbv7em-none-eabihf/release/zlink-arm-link-smoke"


class SyntheticElfTests(unittest.TestCase):
    def setUp(self):
        self.data = ELF.read_bytes()

    def test_real_link_artifact(self):
        self.assertIsNone(verify(self.data))

    def test_wrong_target_and_radio_address_are_rejected(self):
        bad_machine = bytearray(self.data)
        struct.pack_into("<H", bad_machine, 18, 62)
        with self.assertRaises(ValueError):
            verify(bad_machine)
        bad_entry = bytearray(self.data)
        struct.pack_into("<I", bad_entry, 24, 0x08003001)
        with self.assertRaises(ValueError):
            verify(bad_entry)

    def test_truncated_or_corrupt_headers_are_rejected(self):
        for data in (self.data[:20], self.data[:-1], b"not an ELF"):
            with self.subTest(size=len(data)):
                with self.assertRaises((ValueError, struct.error)):
                    verify(data)

    def test_missing_renderer_symbol_is_rejected(self):
        data = self.data.replace(b"render_tile", b"removed_fn_")
        with self.assertRaises(ValueError):
            verify(data)



class ReferenceLayoutTests(unittest.TestCase):
    def setUp(self):
        from verify_reference_layout import ELF, inspect
        self.inspect = inspect
        self.data = ELF.read_bytes()

    def test_reference_layout(self):
        self.assertIn(b".offline_vectors", self.inspect(self.data))

    def test_correct_model_tag_is_deliberately_rejected(self):
        s = self.inspect(self.data)[b".invalid_tag_a"]
        bad = bytearray(self.data)
        bad[s[4]:s[4]+12] = b"RT-950      "
        with self.assertRaises(ValueError):
            self.inspect(bad)

    def test_bad_reset_vector_rejected(self):
        s = self.inspect(self.data)[b".offline_vectors"]
        bad = bytearray(self.data)
        struct.pack_into("<I", bad, s[4]+4, 0x08000001)
        with self.assertRaises(ValueError):
            self.inspect(bad)


from test_preflight_decoded import DecodedPreflightTests
from test_preflight_btf import BtfPreflightTests
from test_extract_guarded import GuardedExtractionTests

from test_private_recovery import PrivateRecoveryTests, FreshBundleTests

if __name__ == "__main__":
    unittest.main()
