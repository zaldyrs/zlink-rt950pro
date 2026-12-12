import hashlib
import unittest
import zlib
from verify_private_recovery import verify, verify_fresh_bundle, SPI_BYTES,CAL_OFFSET,CAL_BYTES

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

class FreshBundleTests(unittest.TestCase):
    def setUp(self):
        self.spi=bytes([0x42])*SPI_BYTES
        self.cal=self.spi[CAL_OFFSET:CAL_OFFSET+CAL_BYTES]
        self.crc=zlib.crc32(self.cal)&0xffffffff
        self.post={"header_valid":True,"radio_crc_match":True,
            "calibration_fingerprint_preserved":True,"header_identical_to_preflash":True,
            "original_calibration_crc":f"{self.crc:08X}","effective_calibration_crc":f"{self.crc:08X}"}
    def test_fresh_checks_do_not_claim_marker_or_live_radio_verification(self):
        r=verify_fresh_bundle(self.spi,self.cal,self.cal,bytes(16),self.post,self.crc)
        self.assertTrue(r["calibration_copies_match_spi"])
        self.assertTrue(r["historical_post_recovery_report_matches"])
        self.assertFalse(r["marker_contents_verified"])
        self.assertFalse(r["live_radio_checked"])
        self.assertFalse(r["recovery_signature_verified"])
    def test_rejects_calibration_or_marker_mismatch(self):
        for a,b,marker in [(self.cal[:-1],self.cal,bytes(16)),(self.cal,bytes(CAL_BYTES),bytes(16)),
                           (bytes(CAL_BYTES),bytes(CAL_BYTES),bytes(16)),(self.cal,self.cal,bytes(15))]:
            with self.subTest(marker=len(marker)),self.assertRaises(ValueError):
                verify_fresh_bundle(self.spi,a,b,marker,self.post,self.crc)
    def test_rejects_missing_or_mismatched_historical_evidence(self):
        for key,value in [("header_valid",False),("radio_crc_match",None),
                          ("calibration_fingerprint_preserved",1),("header_identical_to_preflash",False),
                          ("original_calibration_crc","nothex!!"),("effective_calibration_crc","00000000")]:
            post=self.post.copy();post[key]=value
            with self.subTest(key=key),self.assertRaises(ValueError):
                verify_fresh_bundle(self.spi,self.cal,self.cal,bytes(16),post,self.crc)
    def test_alias_calibration_file_is_rejected_by_cli(self):
        import subprocess,sys,tempfile
        from pathlib import Path
        with tempfile.TemporaryDirectory() as tmp:
            p=Path(tmp); (p/"a").write_bytes(self.spi); (p/"b").write_bytes(self.spi)
            (p/"cal").write_bytes(self.cal);(p/"marker").write_bytes(bytes(16))
            (p/"post").write_text("{}");(p/"recovery").write_bytes(b"synthetic")
            script=Path(__file__).with_name("verify_private_recovery.py")
            result=subprocess.run([sys.executable,str(script),"--spi-a",str(p/"a"),"--spi-b",str(p/"b"),
                "--spi-sha256",hashlib.sha256(self.spi).hexdigest(),"--cal-crc",f"{self.crc:08x}",
                "--recovery",str(p/"recovery"),"--recovery-sha256",hashlib.sha256(b"synthetic").hexdigest(),
                "--cal-a",str(p/"cal"),"--cal-b",str(p/"cal"),"--marker",str(p/"marker"),"--post-report",str(p/"post")],
                capture_output=True,text=True)
            self.assertNotEqual(result.returncode,0)
            self.assertIn("two distinct calibration files required",result.stderr)

    def test_missing_file_error_hides_private_path(self):
        import subprocess,sys,tempfile
        from pathlib import Path
        with tempfile.TemporaryDirectory() as tmp:
            private=Path(tmp)/"private-device-id-file"
            script=Path(__file__).with_name("verify_private_recovery.py")
            result=subprocess.run([sys.executable,str(script),"--spi-a",str(private),"--spi-b",str(private)+"2",
                "--spi-sha256","0"*64,"--cal-crc","00000000","--recovery",str(private)+"3",
                "--recovery-sha256","0"*64],capture_output=True,text=True)
            self.assertNotEqual(result.returncode,0)
            self.assertIn("unable to access a required local file",result.stderr)
            self.assertNotIn("private-device-id",result.stderr)
