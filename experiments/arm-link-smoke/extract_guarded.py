"""Inspect the deliberately non-installable ELF in memory. Never writes a BIN/BTF.

Uses verified load segments (not section names alone), fills gaps with erased
bytes, and asserts both anti-installation guards are retained. Reports metadata
only. No model-tag replacement, serial port or firmware output.
"""
import hashlib
import json
import struct
from verify_reference_layout import APP, MARKER, ELF, inspect
from preflight_decoded import inspect as decoded_preflight

def extract_guarded(data):
    inspect(data)
    phoff=struct.unpack_from("<I",data,28)[0]
    phsize,phcount=struct.unpack_from("<HH",data,42)
    chunks=[]
    for i in range(phcount):
        typ,off,vaddr,paddr,filesz,memsz,flags,align=struct.unpack_from("<IIIIIIII",data,phoff+i*phsize)
        if typ==1: chunks.append((paddr, data[off:off+filesz]))
    chunks.sort()
    if not chunks or chunks[0][0]!=APP: raise ValueError("missing application base")
    result=bytearray()
    for addr,chunk in chunks:
        if addr<APP+len(result): raise ValueError("overlapping load segments")
        result.extend(b"\xff"*(addr-APP-len(result)))
        result.extend(chunk)
    if APP+len(result)>MARKER: raise ValueError("marker overlap")
    for off in (0x3e0,0x7e0):
        if result[off:off+12]!=bytes(12): raise ValueError("guard lost")
    return bytes(result)

def report(data):
    decoded=extract_guarded(data)
    padded=decoded+b"\xff"*((-len(decoded))%1024)
    sha=hashlib.sha256(decoded).hexdigest()
    # The production-oriented preflight MUST reject the guarded experiment.
    try: decoded_preflight(decoded,padded,sha)
    except ValueError as exc:
        if str(exc)!="missing model tag": raise
    else: raise ValueError("guarded image unexpectedly accepted")
    return {"offline_only":True,"flash_authorized":False,"bytes":len(decoded),
            "sha256":sha,"padded_bytes":len(padded),"invalid_tags_preserved":True}
if __name__=="__main__":
    print(json.dumps(report(ELF.read_bytes()),sort_keys=True))
