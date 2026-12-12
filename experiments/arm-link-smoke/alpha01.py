"""In-memory guarded BTF rehearsal. Never export bytes or change model tags."""
import hashlib
import json
import subprocess
import sys
from pathlib import Path
from extract_guarded import BLOCK, extract_guarded, report
from preflight_btf import inspect_btf
from stack_evidence import parse, analyze, EXCEPTION_FRAME_BYTES

def digest(data):
    return hashlib.sha256(data).hexdigest()

def package(decoded):
    for offset in (0x3e0, 0x7e0):
        if decoded[offset:offset+12] != bytes(12):
            raise ValueError("invalid-tag guard required")
    padded = decoded + b"\xff" * (-len(decoded) % BLOCK)
    return padded[:BLOCK] + bytes(BLOCK) + padded[BLOCK:]

def audit(path, sha):
    data = path.read_bytes()
    result = report(data)
    decoded = extract_guarded(data)
    btf = package(decoded)
    if b"zlink_alpha01" not in data or len(btf) != result["padded_bytes"] + BLOCK:
        raise ValueError("wrong flavor or extent")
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
    for name in ("candidate_rf_off_mmio", "candidate_board_prepare", "candidate_clock_handoff",
                 "candidate_native_diagnostic", "candidate_watchdog_observe"):
        root, = [a for a, (n, _) in functions.items() if n == name]
        try:
            bound, _ = analyze(functions, root)
            result[name] = bound
        except ValueError as exc:
            result[name] = "unresolved: " + str(exc)
    result["single_exception_extra"] = EXCEPTION_FRAME_BYTES
    return result

if __name__ == "__main__":
    print(json.dumps(audit(Path(sys.argv[1]), sys.argv[2]), sort_keys=True))
