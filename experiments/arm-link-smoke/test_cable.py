import unittest
import struct
import zlib
from decode_cable import decode


class CableTests(unittest.TestCase):
    def test_invalid_frames(self):
        data = b"ZL\x01\x01" + struct.pack("<6I", 0, 521, 4, 1, 4095, 0)
        frame = data + struct.pack("<I", zlib.crc32(data))
        self.assertFalse(decode(frame)["final_stop_verified"])
        for bad in (frame[:-1], frame*2, b"X"+frame[1:], frame[:8]+b"x"+frame[9:]):
            with self.assertRaises(ValueError):
                decode(bad)

    def test_bad_fields_even_with_matching_crc(self):
        for i, value in [(1,0), (2,2), (3,8), (4,4096), (5,4)]:
            fields = [0, 521, 4, 1, 4095, 0]
            fields[i] = value
            body = b"ZL\x01\x01" + struct.pack("<6I", *fields)
            with self.assertRaises(ValueError):
                decode(body + struct.pack("<I", zlib.crc32(body)))
