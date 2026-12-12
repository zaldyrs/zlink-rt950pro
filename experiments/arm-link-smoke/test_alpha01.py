import unittest
from alpha01 import package, BLOCK

class GuardedPackage(unittest.TestCase):
    def test_round_trip(self):
        for length in (3*BLOCK, 3*BLOCK+1, 4*BLOCK-1):
            data = bytearray(length)
            data[0], data[BLOCK], data[-1] = 1, 2, 3
            wrapped = package(bytes(data))
            self.assertEqual(wrapped[BLOCK:2*BLOCK], bytes(BLOCK))
            self.assertEqual(wrapped[:BLOCK]+wrapped[2*BLOCK:], data+b"\xff"*((-length)%BLOCK))

    def test_refuse_changed_guards(self):
        for offset in (0x3e0, 0x7e0):
            data = bytearray(3*BLOCK)
            data[offset] = 1
            with self.assertRaises(ValueError):
                package(bytes(data))


class StartupTests(unittest.TestCase):
    def test_vector_and_literal_mutations(self):
        import struct
        from startup_preflight import check_startup
        image = bytearray(0xa00)
        struct.pack_into("<II", image, 0, 0x20018000, 0x08003801)
        for i in range(2,112):
            if i not in (7,8,9,10,13):
                struct.pack_into("<I", image, i*4, 0x080038f7)
        for off, word in [(0x800,0xb672),(0x828,0x4867),(0x82e,0x4867),
                          (0x830,0x4967),(0x840,0x4864),(0x87c,0xe7fe),(0x87e,0xe7fe)]:
            struct.pack_into("<H", image, off, word)
        struct.pack_into("<IIII", image, 0x9c8, 0x20018000, 0xe000ed08, 0x08003000, 0xe000ed88)
        check_startup(image)
        for off in (0,4,8,28,444,0x800,0x828,0x82f,0x87c,0x87e,0x9c8,0x9cc,0x9d0,0x9d4):
            changed = image.copy()
            changed[off] ^= 1
            with self.subTest(offset=off), self.assertRaises(ValueError):
                check_startup(changed)
        with self.assertRaises(ValueError):
            check_startup(image[:0x900])

    def test_reject_drift_and_missing_guards(self):
        import json
        from startup_preflight import compare, BASELINE, FIELDS
        record = json.loads(BASELINE.read_text())
        self.assertTrue(compare(record)["installation_blocked"])
        for key in (*FIELDS, "flash_authorized", "offline_only", "invalid_tags_preserved",
                    "release", "physical_startup"):
            with self.subTest(key=key), self.assertRaises(ValueError):
                compare({**record, key: None})
