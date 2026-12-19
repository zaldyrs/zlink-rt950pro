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

def parse_report(raw):
    """Reject ambiguous duplicate fields without disclosing private values."""
    def unique(pairs):
        result = {}
        for name, value in pairs:
            if name in result:
                raise ValueError("duplicate field in recovery report")
            result[name] = value
        return result
    try:
        return json.loads(raw, object_pairs_hook=unique)
    except (RecursionError, ValueError) as exc:
        raise ValueError("invalid local recovery report") from exc


def verify_fresh_bundle(spi,cal_a,cal_b,marker,post,expected_cal_crc,expected_marker_sha=None):
    """Compare fresh local files and a historical report; never prove restore."""
    import re
    if len(spi)!=SPI_BYTES or len(cal_a)!=CAL_BYTES or len(cal_b)!=CAL_BYTES:
        raise ValueError("fresh capture length mismatch")
    if cal_a!=cal_b or cal_a!=spi[CAL_OFFSET:CAL_OFFSET+CAL_BYTES]:
        raise ValueError("fresh calibration copies do not match SPI")
    # CRC domain is the raw SPI sector, never the separate layout header.
    if cal_a in (bytes(CAL_BYTES), b"\xff"*CAL_BYTES):
        raise ValueError("blank calibration")
    if (zlib.crc32(cal_a) & 0xffffffff) != expected_cal_crc:
        raise ValueError("raw calibration sector fingerprint mismatch")
    if len(marker)!=16:
        raise ValueError("marker length mismatch")
    if expected_marker_sha is not None and (
            not isinstance(expected_marker_sha, str) or sha(marker) != expected_marker_sha.lower()):
        raise ValueError("marker fingerprint mismatch")
    if not isinstance(post,dict):
        raise ValueError("invalid post-recovery report")
    for key in ("header_valid","radio_crc_match","calibration_fingerprint_preserved","header_identical_to_preflash"):
        if post.get(key) is not True:
            raise ValueError("post-recovery report does not confirm required checks")
    for key in ("original_calibration_crc","effective_calibration_crc"):
        value=post.get(key)
        if not isinstance(value,str) or not re.fullmatch("[0-9a-fA-F]{8}",value) or int(value,16)!=expected_cal_crc:
            raise ValueError("post-recovery report does not match calibration record")
    return {"calibration_copies_match_spi":True,"marker_length_valid":True,
            "historical_post_recovery_report_matches":True,
            "marker_sha256_matches_record":expected_marker_sha is not None,
            "flash_authorized":False,"restore_tested":False,
            "marker_contents_verified":False,"live_radio_checked":False,
            "recovery_signature_verified":False}

def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--spi-a",type=Path,required=True)
    ap.add_argument("--spi-b",type=Path,required=True)
    ap.add_argument("--spi-sha256",required=True)
    ap.add_argument("--cal-crc",required=True)
    ap.add_argument("--recovery",type=Path,required=True)
    ap.add_argument("--recovery-sha256",required=True)
    ap.add_argument("--cal-a",type=Path)
    ap.add_argument("--cal-b",type=Path)
    ap.add_argument("--marker",type=Path)
    ap.add_argument("--marker-sha256", help="optional independent historical marker digest")
    ap.add_argument("--post-report",type=Path)
    args=ap.parse_args()
    extra=(args.cal_a,args.cal_b,args.marker,args.post_report)
    if any(extra) and not all(extra):ap.error("fresh bundle requires both calibration files, marker, and post-report")
    import re
    if args.marker_sha256 is not None and (not all(extra) or not re.fullmatch("[0-9a-fA-F]{64}",args.marker_sha256)):
        ap.error("marker digest requires full bundle and 64 hex characters")
    for s in (args.spi_sha256,args.recovery_sha256):
        if not re.fullmatch("[0-9a-fA-F]{64}",s):ap.error("expected SHA256 must be 64 hex characters")
    if not re.fullmatch("[0-9a-fA-F]{8}",args.cal_crc):ap.error("expected CRC must be eight hex characters")
    try:
        if args.spi_a.samefile(args.spi_b):ap.error("two distinct backup files required")
        if all(extra) and args.cal_a.samefile(args.cal_b):ap.error("two distinct calibration files required")
        # Size check before reading untrusted local files.
        for p in (args.spi_a,args.spi_b):
            if p.stat().st_size!=SPI_BYTES:ap.error("full SPI length mismatch")
        if not 0<args.recovery.stat().st_size<=32*1024*1024:ap.error("unexpected recovery package size")
        spi=args.spi_a.read_bytes()
        result=verify(spi,args.spi_b.read_bytes(),args.spi_sha256,
                      int(args.cal_crc,16),args.recovery.read_bytes(),args.recovery_sha256)
        if all(extra):
            if any(p.stat().st_size!=CAL_BYTES for p in (args.cal_a,args.cal_b)):
                raise ValueError("fresh calibration capture length mismatch")
            if args.marker.stat().st_size!=16 or args.post_report.stat().st_size>65536:
                raise ValueError("fresh marker or report size mismatch")
            result.update(verify_fresh_bundle(spi,args.cal_a.read_bytes(),args.cal_b.read_bytes(),
                args.marker.read_bytes(),parse_report(args.post_report.read_bytes()),int(args.cal_crc,16),args.marker_sha256))
    except OSError:
        ap.exit(1,"FAIL: unable to access a required local file\n")
    except (UnicodeError,json.JSONDecodeError):
        ap.exit(1,"FAIL: invalid local recovery report\n")
    except ValueError as e:
        ap.exit(1,"FAIL: "+str(e)+"\n")
    print(json.dumps(result,sort_keys=True))
if __name__=="__main__": main()
