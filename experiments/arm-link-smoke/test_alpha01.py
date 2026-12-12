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
