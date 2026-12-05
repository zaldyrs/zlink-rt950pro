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


if __name__ == "__main__":
    unittest.main()
