import hashlib
import struct
import unittest
from preflight_decoded import inspect, BASE, LIMIT, MARKER, CORE_REQUIRED, CORE_RESERVED, reference_erase_end, BLOCK, PAGE

class DecodedPreflightTests(unittest.TestCase):
    def fixture(self, size=0x901):
        b=bytearray(size)
        struct.pack_into("<II", b, 0, 0x20018000, BASE+0x801)
        for index in CORE_REQUIRED: struct.pack_into("<I",b,index*4,BASE+0x801)
        for off in (0x3e0,0x7e0):
            b[off:off+12]=b"RT-950      "
        return bytes(b)
    def verify(self,b,transfer=None,sha=None):
        if transfer is None:
            transfer=b+b"\xff"*((-len(b))%1024)
        return inspect(b,transfer,sha if sha is not None else hashlib.sha256(b).hexdigest())
    def test_valid_synthetic_transfer(self):
        report=self.verify(self.fixture())
        self.assertEqual(report["transfer_blocks"],3)
        self.assertEqual(report["reference_erase_end_exclusive"],BASE+4096)
        self.assertTrue(report["core_exception_vectors_checked"])
        self.assertFalse(report["external_irq_vectors_checked"])
        self.assertFalse(report["handler_execution_verified"])
        self.assertFalse(report["flash_authorized"])
    def test_boundary_and_oversize(self):
        self.assertEqual(self.verify(self.fixture(LIMIT))["reference_erase_end_exclusive"],MARKER)
        with self.assertRaises(ValueError): self.verify(self.fixture(LIMIT+1))
    def test_reject_stock_padding_or_corrupt_payload(self):
        b=self.fixture()
        for transfer in (b, b+b"\xff"*(LIMIT+2048-len(b)), b+b"\x00"*((-len(b))%1024)):
            with self.assertRaises(ValueError): self.verify(b,transfer)
        with self.assertRaises(ValueError): self.verify(b,sha="0"*64)
    def test_reject_invalid_experiment_tags(self):
        b=bytearray(self.fixture())
        b[0x3e0:0x3ec]=bytes(12)
        with self.assertRaises(ValueError): self.verify(bytes(b))

    def test_each_required_exception_rejects_null_unaligned_or_outside_target(self):
        for index in CORE_REQUIRED:
            for value in (0,BASE+0x800,0x08000001,MARKER+1):
                b=bytearray(self.fixture());struct.pack_into("<I",b,index*4,value)
                with self.subTest(index=index,value=value),self.assertRaises(ValueError):
                    self.verify(bytes(b))
    def test_each_reserved_core_vector_must_be_zero(self):
        for index in CORE_RESERVED:
            b=bytearray(self.fixture());struct.pack_into("<I",b,index*4,BASE+0x801)
            with self.subTest(index=index),self.assertRaises(ValueError):self.verify(bytes(b))
    def test_handler_requires_full_halfword_inside_image(self):
        b=bytearray(self.fixture())
        struct.pack_into("<I",b,2*4,(BASE+len(b)-1)|1)
        with self.assertRaises(ValueError):self.verify(bytes(b))
        struct.pack_into("<I",b,2*4,(BASE+len(b)-3)|1)
        self.assertTrue(self.verify(bytes(b))["core_exception_vectors_checked"])

    def test_reference_erase_extent_rejects_invalid_sizes(self):
        for size in (0, -BLOCK, 1, BLOCK+1, LIMIT+BLOCK, True, 1024.0, None):
            with self.subTest(size=size), self.assertRaises(ValueError):
                reference_erase_end(size)

    def test_reference_erase_extent_rounds_only_valid_blocks(self):
        for size, expected in ((BLOCK, BASE+PAGE), (2*BLOCK, BASE+PAGE),
                               (3*BLOCK, BASE+2*PAGE), (LIMIT-BLOCK, MARKER),
                               (LIMIT, MARKER)):
            with self.subTest(size=size):
                self.assertEqual(reference_erase_end(size), expected)
