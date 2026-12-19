import hashlib
import struct
import unittest
from preflight_btf import inspect_btf
from preflight_decoded import BASE, CORE_REQUIRED

class BtfPreflightTests(unittest.TestCase):
    def fixture(self):
        b=bytearray(0x901)
        struct.pack_into("<II",b,0,0x20018000,BASE+0x801)
        for index in (*CORE_REQUIRED, *range(16,112)): struct.pack_into("<I",b,index*4,BASE+0x801)
        for offset in (0x3e0,0x7e0): b[offset:offset+12]=b"RT-950      "
        decoded=bytes(b)
        # Synthetic test fixture only, no executable or file output.
        package=decoded[:1024]+bytes(1024)+decoded[1024:]+b"\xff"*((-len(decoded))%1024)
        return decoded,package
    def verify(self,d,p,sha=None):
        return inspect_btf(p,d,sha or hashlib.sha256(p).hexdigest(),hashlib.sha256(d).hexdigest())
    def test_key_block_is_not_an_mcu_block(self):
        d,p=self.fixture()
        r=self.verify(d,p)
        self.assertEqual(r["btf_file_blocks"],4)
        self.assertEqual(r["transfer_blocks"],3)
        self.assertFalse(r["flash_authorized"])
    def test_reject_wrong_key_or_package_hash(self):
        d,p=self.fixture()
        bad=bytearray(p);bad[1024]=1
        with self.assertRaises(ValueError): self.verify(d,bytes(bad))
        with self.assertRaises(ValueError): self.verify(d,p,"f"*64)
    def test_reject_truncated_or_extra_block(self):
        d,p=self.fixture()
        for bad in (p[:-1],p[:-1024],p+bytes(1024)):
            with self.assertRaises(ValueError): self.verify(d,bad)
    def test_reject_modified_application(self):
        d,p=self.fixture()
        bad=bytearray(p);bad[-1024]=7
        with self.assertRaises(ValueError): self.verify(d,bytes(bad))

    def test_matching_hashes_do_not_excuse_invalid_core_vector(self):
        d,_=self.fixture(); bad=bytearray(d);struct.pack_into("<I",bad,2*4,0x08000001)
        decoded=bytes(bad)
        package=decoded[:1024]+bytes(1024)+decoded[1024:]+b"\xff"*((-len(decoded))%1024)
        with self.assertRaises(ValueError):self.verify(decoded,package)


    def test_last_irq_rejected_even_with_matching_hashes(self):
        d, p = self.fixture()
        d, p = bytearray(d), bytearray(p)
        for image in (d, p):
            struct.pack_into("<I", image, 111*4, 0)
        with self.assertRaisesRegex(ValueError, "invalid external IRQ vector 95"):
            self.verify(bytes(d), bytes(p))
