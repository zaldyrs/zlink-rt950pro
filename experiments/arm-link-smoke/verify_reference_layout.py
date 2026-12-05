"""Offline ELF reference-layout verification. Never authorizes flashing."""
import pathlib
import struct

APP, MARKER, SP = 0x08003000, 0x080F0000, 0x20018000
ELF = pathlib.Path(__file__).parent / "target/thumbv7em-none-eabihf/release/zlink-reference-layout"

def inspect(data):
    def require(condition, message):
        if not condition:
            raise ValueError(message)
    require(len(data) >= 52 and data[:7] == b"\x7fELF\x01\x01\x01", "ELF32 required")
    _, kind, machine, version, entry, phoff, shoff, flags, ehsize, phsize, phcount, shsize, shcount, shstr = struct.unpack_from("<16sHHIIIIIHHHHHH", data)
    require(kind == 2 and machine == 40 and version == 1 and ehsize == 52, "wrong target")
    require(flags >> 24 == 5 and flags & 0x400, "wrong ARM ABI")
    require(phsize == 32 and 0 < phcount <= 16 and phoff + phsize * phcount <= len(data), "bad program table")
    loads = 0
    for i in range(phcount):
        typ, off, vaddr, paddr, filesz, memsz, perm, _ = struct.unpack_from("<IIIIIIII", data, phoff + i * phsize)
        if typ == 1:
            loads += 1
            require(vaddr == paddr and APP <= vaddr < MARKER and vaddr + memsz <= MARKER, "outside reference app")
            require(0 < filesz == memsz and off + filesz <= len(data) and not perm & 2, "unexpected writable or invalid load")
    require(loads > 0, "no load sections")
    require(shsize == 40 and 0 < shcount <= 128 and shstr < shcount and shoff + shsize * shcount <= len(data), "bad section table")
    def section(i):
        return struct.unpack_from("<IIIIIIIIII", data, shoff + i * shsize)
    strings = section(shstr)
    require(strings[4] + strings[5] <= len(data), "bad section names")
    names = data[strings[4]:strings[4]+strings[5]]
    sections = {}
    for i in range(shcount):
        s = section(i)
        require(s[0] < len(names), "bad section name")
        end = names.find(b"\0", s[0])
        require(end >= 0, "bad section name")
        name = bytes(names[s[0]:end])
        require(name not in sections, "duplicate section")
        sections[name] = s
        if s[2] & 2:
            require(s[1] != 8 and not s[2] & 1 and APP <= s[3] and s[3]+s[5] <= MARKER and s[4]+s[5] <= len(data), "unexpected alloc section")
    def payload(name, addr, size=None):
        require(name in sections, "missing section")
        s = sections[name]
        require(s[3] == addr and (size is None or s[5] == size) and s[4]+s[5] <= len(data), "bad section extent")
        return data[s[4]:s[4]+s[5]]
    vectors = struct.unpack("<112I", payload(b".offline_vectors", APP, 448))
    for name, offset in ((b".invalid_tag_a", 0x3e0), (b".invalid_tag_b", 0x7e0)):
        require(payload(name, APP + offset, 12) == bytes(12), "anti-installation guard changed")
    code = payload(b".text", APP+0x800)
    require(vectors[0] == SP and vectors[1] == entry, "stack/reset mismatch")
    require(entry & 1 and APP+0x800 <= entry & ~1 < APP+0x800+len(code), "reset outside code")
    for i, vector in enumerate(vectors[2:], 2):
        if i in (7,8,9,10,13):
            require(vector == 0, "reserved vector nonzero")
        else:
            require(vector & 1 and APP+0x800 <= vector & ~1 < APP+0x800+len(code), "invalid trap pointer")
    require(b"candidate_rf_off_mmio" in data and b"candidate_quiesce" in data and b"candidate_lcd_mmio" in data and b"candidate_calibration_mmio" in data and b"candidate_inputs_mmio" in data and b"candidate_diagnostic_snapshot" in data and b"candidate_native_reset" in data and b"candidate_fault_stop" in data, "candidate symbols missing")
    return sections
