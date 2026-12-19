"""In-memory guarded BTF rehearsal. Never export bytes or change model tags."""
import hashlib
import alpha_depth
import alpha_budget
from alpha_observer import audit_reads
from startup_preflight import check_startup, compare
import json
import subprocess
import sys
from pathlib import Path
from extract_guarded import BLOCK, extract_guarded, report
from preflight_btf import inspect_btf
from verify_boot_stop import verify
from stack_evidence import allocation, parse, analyze, EXCEPTION_FRAME_BYTES

def digest(data):
    return hashlib.sha256(data).hexdigest()

def package(decoded):
    for offset in (0x3e0, 0x7e0):
        if decoded[offset:offset+12] != bytes(12):
            raise ValueError("invalid-tag guard required")
    padded = decoded + b"\xff" * (-len(decoded) % BLOCK)
    return padded[:BLOCK] + bytes(BLOCK) + padded[BLOCK:]



def panel_waits():
    """Count requested CYCCNT ticks, never infer a device frequency or timeout."""
    import re
    here = Path(__file__).resolve().parent
    panel = (here.parents[1] / "core/src/panel_init.rs").read_text().split("#[cfg(test)]")[0]
    startup = (here / "src/alpha01.rs").read_text()
    waits = [int(x) for x in re.findall(r"bus\.delay_ms\((\d+)\)\?", panel)]
    if waits != [20, 150, 150, 120, 20] or panel.count("bus.delay_ms") != len(waits):
        raise ValueError("review LCD wait schedule")
    if "candidate_lcd::open(240_000_000," not in startup:
        raise ValueError("review LCD clock assumption")
    return {"requested_ticks": sum(waits)*240_000, "actual_clock_hz": None,
            "watchdog_remaining_us": None, "timing_qualified": False}

def audit(path, sha):
    verify(path, alpha01=True)
    data = path.read_bytes()
    result = report(data)
    decoded = extract_guarded(data)
    check_startup(decoded)
    btf = package(decoded)
    if b"zlink_alpha01" not in data or len(btf) != result["padded_bytes"] + BLOCK:
        raise ValueError("wrong flavor or extent")
    transfer = btf[:BLOCK] + btf[2*BLOCK:]
    if transfer != decoded.ljust(result["padded_bytes"], b"\xff"):
        raise ValueError("Alpha transfer round trip failed")
    result["transfer_sha256"] = digest(transfer)
    try:
        inspect_btf(btf, decoded, digest(btf), digest(decoded))
    except ValueError as exc:
        if str(exc) != "missing model tag":
            raise
    else:
        raise ValueError("unexpected release acceptance")
    result.update(source_commit=sha, elf_sha256=digest(data), btf_sha256=digest(btf),
                  btf_bytes=len(btf), release="NO-GO", physical_startup="NOT TESTED")
    asm = subprocess.check_output(["arm-none-eabi-objdump", "-d", str(path)], text=True)
    functions = parse(asm)
    diagnostic, = [rows for name, rows in functions.values() if name == "candidate_native_diagnostic"]
    calls = [args.split("<")[-1].rstrip(">") for _, op, args in diagnostic if op == "bl"]
    observed = [c for c in calls if c in ("candidate_rf_off_mmio", "candidate_watchdog_observe")]
    if observed != ["candidate_rf_off_mmio", "candidate_watchdog_observe",
                    "candidate_rf_off_mmio", "candidate_rf_off_mmio"]:
        raise ValueError("unexpected inhibit/observation call sites")
    observer, = [rows for name, rows in functions.values() if name == "candidate_watchdog_observe"]
    result["observer_read_addresses"] = audit_reads(observer)
    frame = 0
    for _, op, args in diagnostic:
        if op == "bl":
            break
        frame += allocation(op, args)
    result["diagnostic_entry_frame_only_bytes"] = frame
    for name in ("candidate_rf_off_mmio", "candidate_board_prepare", "candidate_clock_handoff",
                 "candidate_native_diagnostic", "candidate_watchdog_observe"):
        root, = [a for a, (n, _) in functions.items() if n == name]
        try:
            bound, _ = analyze(functions, root)
            result[name] = bound
        except ValueError as exc:
            result[name] = "unresolved: " + str(exc)
    result["single_exception_extra"] = EXCEPTION_FRAME_BYTES
    result['startup_preflight'] = compare(result)
    result["lcd_delays_only"] = panel_waits()
    result["direct_sp_model"] = alpha_depth.report(asm)
    result["exception_scenarios"] = alpha_budget.exception_scenarios(
        asm, result["direct_sp_model"]["peak_bytes"])
    result["lcd_work_after_init"] = alpha_budget.lcd_work(Path(__file__).resolve().parent)
    result["watchdog_budget"] = alpha_budget.timing(result["lcd_delays_only"]["requested_ticks"])
    return result

if __name__ == "__main__":
    print(json.dumps(audit(Path(sys.argv[1]), sys.argv[2]), sort_keys=True))
