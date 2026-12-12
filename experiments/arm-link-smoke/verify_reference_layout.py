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
    loads = []
    for i in range(phcount):
        typ, off, vaddr, paddr, filesz, memsz, perm, align = struct.unpack_from("<IIIIIIII", data, phoff + i * phsize)
        if typ == 1:
            require(vaddr == paddr and APP <= vaddr < MARKER and vaddr + memsz <= MARKER, "outside reference app")
            require(0 < filesz == memsz and off + filesz <= len(data) and perm in (4,5), "unexpected writable or invalid load")
            require(align in (0,1) or (align & (align-1)==0 and off % align == vaddr % align), "invalid load alignment")
            for old_off, old_addr, old_size, _ in loads:
                require(vaddr + memsz <= old_addr or old_addr + old_size <= vaddr, "overlapping load addresses")
                require(off + filesz <= old_off or old_off + old_size <= off, "overlapping load file ranges")
            loads.append((off,vaddr,filesz,perm))
    require(loads, "no load sections")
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
            require(s[1] != 8 and not s[2] & 1 and s[5] > 0 and APP <= s[3] and s[3]+s[5] <= MARKER and s[4]+s[5] <= len(data), "unexpected alloc section")
            # A section must map to exactly one load, including identical
            # relative virtual and file offsets. Metadata must not be executable.
            mapped=[load for load in loads if s[3]>=load[1] and s[3]+s[5]<=load[1]+load[2]
                    and s[4]>=load[0] and s[4]+s[5]<=load[0]+load[2]
                    and s[3]-load[1]==s[4]-load[0]]
            require(len(mapped)==1, "alloc section not mapped by one load")
            require(bool(s[2]&4)==bool(mapped[0][3]&1), "section/load execute mismatch")
    def payload(name, addr, size=None):
        require(name in sections, "missing section")
        s = sections[name]
        require(s[3] == addr and (size is None or s[5] == size) and s[4]+s[5] <= len(data), "bad section extent")
        return data[s[4]:s[4]+s[5]]
    vectors = struct.unpack("<112I", payload(b".offline_vectors", APP, 448))
    for name, offset in ((b".invalid_tag_a", 0x3e0), (b".invalid_tag_b", 0x7e0)):
        require(payload(name, APP + offset, 12) == bytes(12), "anti-installation guard changed")
    code = payload(b".text", APP+0x800)
    require(sections[b".text"][2] & 4, "code section not executable")
    require(vectors[0] == SP and vectors[1] == entry, "stack/reset mismatch")
    require(entry & 1 and APP+0x800 <= (entry & ~1) and (entry & ~1)+2 <= APP+0x800+len(code), "reset outside code")
    for i, vector in enumerate(vectors[2:], 2):
        if i in (7,8,9,10,13):
            require(vector == 0, "reserved vector nonzero")
        else:
            require(vector & 1 and APP+0x800 <= (vector & ~1) and (vector & ~1)+2 <= APP+0x800+len(code), "invalid trap pointer")
    # Check actual vector targets against defined ELF function symbols.
    syms = sections.get(b".symtab")
    require(syms is not None and syms[9] == 16 and syms[5] % 16 == 0 and syms[6] < shcount, "missing symbol table")
    strsec = section(syms[6])
    require(strsec[4] + strsec[5] <= len(data), "bad symbol strings")
    symnames = data[strsec[4]:strsec[4]+strsec[5]]
    values = {}
    require(syms[4]+syms[5] <= len(data), "bad symbol extent")
    for off in range(syms[4],syms[4]+syms[5],16):
        n,v,size,info,other,ndx=struct.unpack_from("<IIIBBH",data,off)
        require(n < len(symnames), "bad symbol name")
        end=symnames.find(b"\0",n)
        require(end >= 0, "bad symbol name terminator")
        if ndx != 0:
            values[bytes(symnames[n:end])] = v
    require(values.get(b"candidate_native_reset") == entry, "native entry symbol mismatch")
    fault=values.get(b"candidate_fault_stop")
    require(fault is not None and all(v == fault for v in vectors[2:] if v), "fault vector target mismatch")
    if b"zlink_alpha01" in values:
        required = {b"candidate_"+s.encode() for s in (
            "native_reset", "dma_isolate", "quiesce", "fault_stop", "boot_stop",
            "rf_off_mmio", "board_prepare", "clock_handoff", "watchdog_observe",
            "native_diagnostic")}
        if b"zlink_cable_observe" in values:
            required.add(b"candidate_cable_observe")
        actual = {s for s in values if s.startswith(b"candidate_")}
        require(required <= actual, "missing Alpha symbols: "+repr(required-actual))
        require(actual <= required | {b"candidate_bad_handoff"}, "extra Alpha symbols: "+repr(actual-required))
        require(b"zlink_minimal_boot" not in values and len(code) <= 32768, "Alpha layout")
        return sections
    if b"zlink_minimal_boot" in values:
        for name in (b"candidate_boot_stop", b"candidate_rf_off_mmio", b"candidate_quiesce", b"candidate_dma_isolate"):
            require(name in values, "minimal startup symbol missing")
        for name in (b"candidate_native_diagnostic", b"candidate_rx_session", b"candidate_lcd_mmio", b"candidate_calibration_mmio",
                     b"candidate_tx_policy_sim", b"candidate_board_prepare", b"candidate_speaker_off"):
            require(name not in values, "unexpected subsystem in minimal diagnostic")
        require(len(code) <= 8192, "minimal diagnostic exceeds code size budget")
        return sections
    require(b"candidate_rf_off_mmio" in data and b"candidate_quiesce" in data and b"candidate_lcd_mmio" in data and b"candidate_calibration_mmio" in data and b"candidate_inputs_mmio" in data and b"candidate_diagnostic_snapshot" in data and b"candidate_native_reset" in data and b"candidate_fault_stop" in data, "candidate symbols missing")
    for name in (b"candidate_native_diagnostic", b"candidate_dma_isolate", b"candidate_clock_handoff", b"candidate_watchdog_observe", b"candidate_cycle_observe", b"candidate_bk_readonly_probe", b"candidate_si_identity", b"candidate_receiver_report", b"candidate_bk_idle_tune", b"candidate_si_isolated_tune", b"candidate_bk_muted_sample", b"candidate_bk_muted_monitor", b"candidate_rx_session", b"candidate_rx_profile_cycle", b"candidate_rx_ui_loop", b"candidate_rx_ui_timed", b"candidate_rx_ui_watch", b"candidate_si_gain_cycle", b"candidate_bk_checked_monitor", b"candidate_bk_gain_cycle", b"candidate_si_monitor", b"candidate_rx_display_only", b"candidate_muted_monitor", b"candidate_speaker_off"):
        require(name in values, "native handoff symbol missing")
    return sections
