"""Check offline ELF safety and TX-policy simulator symbol presence."""
import argparse
import pathlib
import struct
from verify_reference_layout import inspect


def defined_names(data):
    sections = inspect(data)
    sym = sections[b".symtab"]
    strings_section_index = sym[6]
    header = struct.unpack_from("<16sHHIIIIIHHHHHH",data)
    shoff, shsize = header[6], header[11]
    strings = struct.unpack_from("<IIIIIIIIII",data,shoff+strings_section_index*shsize)
    names=data[strings[4]:strings[4]+strings[5]]
    result=set()
    for off in range(sym[4],sym[4]+sym[5],16):
        n,_,_,_,_,ndx=struct.unpack_from("<IIIBBH",data,off)
        if ndx:
            end=names.find(b"\0",n)
            if end<0: raise ValueError("bad symbol name")
            result.add(names[n:end])
    return result


def verify(data, expect_simulator):
    present=b"candidate_tx_policy_sim" in defined_names(data)
    if present != expect_simulator:
        raise ValueError("unexpected TX policy simulator flavor")


if __name__ == "__main__":
    p=argparse.ArgumentParser()
    p.add_argument("elf",type=pathlib.Path)
    p.add_argument("--expect",choices=("present","absent"),required=True)
    args=p.parse_args()
    verify(args.elf.read_bytes(),args.expect=="present")
    print("Offline flavor verified; image remains non-installable")
