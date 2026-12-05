#!/usr/bin/env python3
"""Check the intentionally non-bootable synthetic ARM link artifact.

This does not establish safety of any ELF for a physical device.
"""
import pathlib
import struct
import sys

CODE_START, CODE_END = 0x00010000, 0x00030000


def verify(data):
    def require(condition, message):
        if not condition:
            raise ValueError(message)

    require(len(data) >= 52 and data[:7] == b"\x7fELF\x01\x01\x01", "not a little-endian ELF32")
    fields = struct.unpack_from("<16sHHIIIIIHHHHHH", data)
    _, kind, machine, version, entry, phoff, shoff, flags, ehsize, phsize, phcount, shsize, shcount, shstr = fields
    require(kind == 2 and machine == 40 and version == 1 and ehsize == 52, "unexpected ELF type or machine")
    require(flags & 0x400 and flags >> 24 == 5, "expected ARM EABI5 hard-float ABI")
    require(entry & 1 and CODE_START <= (entry & ~1) < CODE_END, "entry outside synthetic Thumb code")
    require(phsize == 32 and 0 < phcount <= 16 and phoff + phsize * phcount <= len(data), "invalid program headers")
    loads = []
    for index in range(phcount):
        kind, offset, vaddr, paddr, filesz, memsz, flags, _ = struct.unpack_from("<IIIIIIII", data, phoff + index * phsize)
        if kind == 1:
            require(offset + filesz <= len(data) and 0 < filesz <= memsz, "invalid load segment")
            require(vaddr == paddr == CODE_START and vaddr + memsz <= CODE_END, "load outside synthetic code")
            require(flags & 1 and not flags & 2, "expected non-writable executable load")
            loads.append((vaddr, memsz))
    require(len(loads) == 1, "expected exactly one synthetic load segment")
    require(shsize == 40 and 0 < shcount <= 128 and shstr < shcount and shoff + shsize * shcount <= len(data), "invalid section headers")
    def section(i):
        return struct.unpack_from("<IIIIIIIIII", data, shoff + i * shsize)
    strings = section(shstr)
    offset, length = strings[4], strings[5]
    require(offset + length <= len(data), "invalid section-name table")
    names = data[offset:offset + length]
    found = set()
    for index in range(shcount):
        name_offset = section(index)[0]
        require(name_offset < len(names), "invalid section name")
        end = names.find(b"\0", name_offset)
        require(end >= 0, "unterminated section name")
        found.add(names[name_offset:end])
    require(b".text" in found, "missing text section")
    require(not found.intersection({b".vector_table", b".vectors", b".isr_vector"}), "unexpected vector section")
    require(b"link_smoke_entry" in data and b"render_tile" in data and b"generated_font" in data,
            "expected core renderer or font symbols missing")


def main():
    if len(sys.argv) != 2:
        print("usage: verify_elf.py SYNTHETIC_ELF", file=sys.stderr)
        return 2
    try:
        verify(pathlib.Path(sys.argv[1]).read_bytes())
    except (OSError, ValueError, struct.error) as exc:
        print(f"Synthetic ELF check failed: {exc}", file=sys.stderr)
        return 1
    print("Synthetic ARM link artifact checks passed; NOT bootable radio firmware.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
