import hashlib
import unittest
import zlib
from verify_private_recovery import verify, SPI_BYTES,CAL_OFFSET,CAL_BYTES

class PrivateRecoveryTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.spi=bytes([0x42])*SPI_BYTES
        cls.rec=b"synthetic recovery fixture, not official firmware"
        cls.h=hashlib.sha256(cls.spi).hexdigest()
        cls.crc=zlib.crc32(cls.spi[CAL_OFFSET:CAL_OFFSET+CAL_BYTES])&0xffffffff
        cls.rh=hashlib.sha256(cls.rec).hexdigest()
    def test_consistent_files_do_not_authorize_flash(self):
        report=verify(self.spi,self.spi,self.h,self.crc,self.rec,self.rh)
        self.assertFalse(report["flash_authorized"])
        self.assertFalse(report["restore_tested"])
        self.assertTrue(report["calibration_crc_matches_record"])
    def test_rejects_corruption(self):
        for a,b,h,c,r,rh in [
            (self.spi[:-1],self.spi,self.h,self.crc,self.rec,self.rh),
            (self.spi,b"\x00"+self.spi[1:],self.h,self.crc,self.rec,self.rh),
            (self.spi,self.spi,"0"*64,self.crc,self.rec,self.rh),
            (self.spi,self.spi,self.h,self.crc^1,self.rec,self.rh),
            (self.spi,self.spi,self.h,self.crc,self.rec+b"x",self.rh),
        ]:
            with self.assertRaises(ValueError): verify(a,b,h,c,r,rh)
    def test_blank_calibration_rejected_even_with_matching_hash(self):
        spi=bytes(SPI_BYTES)
        with self.assertRaises(ValueError):
            verify(spi,spi,hashlib.sha256(spi).hexdigest(),zlib.crc32(bytes(CAL_BYTES)),self.rec,self.rh)
