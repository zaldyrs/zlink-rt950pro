"""Offline check of an experimental FFW created by the pinned upstream packer.

No serial access, no signing, no installation. The check is not a flash approval.
"""
import argparse
import hashlib
import importlib.util
import json
import struct
import zlib
from pathlib import Path

SLOTS={
    "spi/text-en.bin": (0x090000,0x10000,b"FTXT"),
    "spi/words-en.bin": (0x0B0000,0x10000,b"FDIC"),
    "spi/airlines.bin": (0x0C0000,0x8000,b"FAIR"),
    "spi/logo.bin": (0x240000,0x8000,b"FLGO"),
    "spi/term-vt.bin": (0x248000,0x8000,b"FVTP"),
}
def require(value,reason):
    if not value:raise ValueError(reason)
def check(upstream,package,kind,build,decoded):
    spec=importlib.util.spec_from_file_location("upstream_ffw",upstream/"tools/ffw.py")
    ffw=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(ffw)
    m,entries,signed=ffw.check(str(package),dev_unsigned=True)
    require(not signed,"experimental package must be unsigned")
    require(m.get("kind")==kind and m.get("build")==build,"wrong kind/build")
    require(m.get("version")=="0.9.10" and m.get("layout")==3 and m.get("model")=="RT-950","wrong baseline")
    files=m["files"]
    require(len(files)==6 and {f["file"] for f in files}=={"firmware.btf",*SLOTS},"unexpected or duplicate entries")
    require(next(f for f in files if f["file"]=="firmware.btf")["target"]=="mcu","missing MCU image")
    for f in files:
        name=f["file"]
        if name=="firmware.btf":continue
        addr,maximum,magic=SLOTS[name]
        require(f["target"]=="spi" and f["addr"]==addr and f["max"]==maximum,name+": unexpected slot")
        b=entries[name]
        require(b[:4]==magic,name+": wrong magic")
        if magic==b"FAIR":
            require(ffw.airline_rows(b) is not None,name+": airline CRC")
            continue
        _,fmt,reserved,bid,size,crc=struct.unpack("<4sHH16sII",b[:32])
        body=b[32:]
        require(fmt==1 and reserved==0 and bid==build.encode().ljust(16,b"\0") and size==len(body),name+": header")
        require(zlib.crc32(body)==crc,name+": CRC mismatch")
        if magic==b"FLGO":
            require(body==struct.pack("<HH",224,224)+bytes([63,47])*224,"original or unexpected logo resource")
    btf_spec=importlib.util.spec_from_file_location("upstream_btf",upstream/"tools/btf.py")
    btf=importlib.util.module_from_spec(btf_spec)
    btf_spec.loader.exec_module(btf)
    raw=decoded.read_bytes()
    transfer=entries["firmware.btf"]
    image,key=btf.unpack(transfer)
    require(not btf.check_image(raw),"invalid decoded image")
    require(key==bytes(1024) and transfer==btf.pack(raw),"BTF does not match compiled binary")
    require(image==raw+b"\xff"*((-len(raw))%1024),"incorrect transfer padding")
    require(build.encode() in raw,"experimental ID absent from binary")
    # Conservative first derivative: do not erase the stock marker page.
    erase_end=btf.APP_BASE+((len(image)+2047)//2048)*2048
    require(erase_end<=btf.MARKER_ADDR,"candidate would erase stock marker page")
    report={"kind":kind,"decoded_sha256":hashlib.sha256(raw).hexdigest(),
            "decoded_bytes":len(raw),"erase_end_exclusive":hex(erase_end),"build":build,"baseline":"0.9.10","model":m["model"],"layout":3,
            "package_bytes":package.stat().st_size,"package_sha256":hashlib.sha256(package.read_bytes()).hexdigest(),
            "manifest_files":files,"original_logo_absent_from_packaged_logo_part":True,
            "unsigned":True,"flash_authorized":False,"device_tested":False}
    return report
if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("upstream",type=Path);p.add_argument("package",type=Path)
    p.add_argument("kind",choices=["rx","tx"]);p.add_argument("build")
    p.add_argument('--decoded',type=Path,required=True)
    a=p.parse_args()
    print(json.dumps(check(a.upstream.resolve(),a.package,a.kind,a.build,a.decoded),indent=2))
