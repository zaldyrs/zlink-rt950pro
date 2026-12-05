"""Private local recovery consistency check. Never connects to radio or writes files.

Expected values must come from previously independently verified local records.
A matching hash proves file integrity, not authenticity or restore capability.
No raw radio bytes, hashes or CRCs are printed. No historical failed backups.
"""
import argparse
import hashlib
import json
from pathlib import Path
import zlib

SPI_BYTES=4*1024*1024
CAL_OFFSET=0x00f000
CAL_BYTES=4096

def sha(b):
    return hashlib.sha256(b).hexdigest()

def verify(a,b,expected_spi_sha,expected_cal_crc,recovery,expected_recovery_sha):
    if len(a)!=SPI_BYTES or len(b)!=SPI_BYTES:
        raise ValueError("full SPI length mismatch")
    if a!=b:
        raise ValueError("independent SPI copies differ")
    if sha(a)!=expected_spi_sha.lower():
        raise ValueError("SPI hash mismatch")
    cal=a[CAL_OFFSET:CAL_OFFSET+CAL_BYTES]
    if cal==bytes(CAL_BYTES) or cal==b"\xff"*CAL_BYTES:
        raise ValueError("blank calibration")
    if (zlib.crc32(cal)&0xffffffff)!=expected_cal_crc:
        raise ValueError("calibration fingerprint mismatch")
    if not recovery or sha(recovery)!=expected_recovery_sha.lower():
        raise ValueError("official recovery package hash mismatch")
    return {"spi_copies_match":True,"spi_sha256_matches_record":True,
            "calibration_crc_matches_record":True,"recovery_sha256_matches_record":True,
            "read_only":True,"restore_tested":False,"flash_authorized":False}

def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--spi-a",type=Path,required=True)
    ap.add_argument("--spi-b",type=Path,required=True)
    ap.add_argument("--spi-sha256",required=True)
    ap.add_argument("--cal-crc",required=True)
    ap.add_argument("--recovery",type=Path,required=True)
    ap.add_argument("--recovery-sha256",required=True)
    args=ap.parse_args()
    import re
    for s in (args.spi_sha256,args.recovery_sha256):
        if not re.fullmatch("[0-9a-fA-F]{64}",s):ap.error("expected SHA256 must be 64 hex characters")
    if not re.fullmatch("[0-9a-fA-F]{8}",args.cal_crc):ap.error("expected CRC must be eight hex characters")
    if args.spi_a.samefile(args.spi_b):ap.error("two distinct backup files required")
    # Size check before reading untrusted local file.
    for p in (args.spi_a,args.spi_b):
        if p.stat().st_size!=SPI_BYTES:ap.error("full SPI length mismatch")
    if not 0<args.recovery.stat().st_size<=32*1024*1024:ap.error("unexpected recovery package size")
    try:
        result=verify(args.spi_a.read_bytes(),args.spi_b.read_bytes(),args.spi_sha256,
                      int(args.cal_crc,16),args.recovery.read_bytes(),args.recovery_sha256)
    except ValueError as e:
        ap.exit(1,"FAIL: "+str(e)+"\n")
    print(json.dumps(result,sort_keys=True))
if __name__=="__main__": main()
