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


class CaptureTests(unittest.TestCase):
    def setUp(self):
        body = b"ZL\x01\x01"+struct.pack("<6I", 0, 521, 4, 1, 4095, 0)
        self.frame = body + struct.pack("<I", zlib.crc32(body))

    def test_all_splits_with_noise(self):
        from capture_cable import Scanner
        for cut in range(33):
            parser = Scanner()
            found = list(parser.feed(b"noise"+self.frame[:cut])) + list(parser.feed(self.frame[cut:]))
            self.assertEqual([x[0] for x in found], [self.frame])

    def test_crc_resync_and_back_to_back(self):
        from capture_cable import Scanner
        parser = Scanner()
        records = list(parser.feed(self.frame[:12]+self.frame*2))
        self.assertEqual(len(records), 2)
        self.assertEqual(parser.rejected, 1)
        self.assertFalse(list(parser.feed(bytes(100000))))
        self.assertLessEqual(len(parser.pending), 3)

    def test_read_only_stream_and_timeout(self):
        from capture_cable import listen
        from unittest.mock import Mock
        port = Mock(spec=["read"])
        port.read.side_effect = [b"junk", self.frame[:9], self.frame[9:]]
        self.assertEqual(listen(port, 2)[0], self.frame)
        port.read.side_effect = [b""]
        with self.assertRaises(TimeoutError):
            listen(port, 1, iter([0, 0.5, 1]).__next__)


class CableExportTests(unittest.TestCase):
    def test_unreviewed_and_malformed_packages(self):
        from export_cable import check
        fixture = bytes(23552-60) + bytes([255])*60
        with self.assertRaisesRegex(ValueError, "unreviewed"):
            check(fixture)
        with self.assertRaisesRegex(ValueError, "extent"):
            check(fixture[:-1])
        for offset, reason in [(992,"guard"), (3040,"guard"), (1024,"key"), (-1,"padding")]:
            copy = bytearray(fixture)
            copy[offset] ^= 1
            with self.subTest(offset=offset), self.assertRaisesRegex(ValueError,reason):
                check(bytes(copy))


class CableResetTests(unittest.TestCase):
    def test_handoff_mutations(self):
        from startup_preflight import check_cable_handoff
        data = bytearray(0x900)
        for offset, encoded in ((0x81e, "002080f31488bff36f8f"),
                                (0x82a, "80f30888"),
                                (0x832, "0160bff34f8fbff36f8f"),
                                (0x8fa, "72b6")):
            data[offset:offset+len(encoded)//2] = bytes.fromhex(encoded)
        check_cable_handoff(data)
        for offset in (0x81e, 0x820, 0x824, 0x82a, 0x832, 0x834, 0x838, 0x8fa):
            bad = data.copy()
            bad[offset] ^= 1
            with self.subTest(offset=offset), self.assertRaisesRegex(ValueError, "USB handoff"):
                check_cable_handoff(bad)
