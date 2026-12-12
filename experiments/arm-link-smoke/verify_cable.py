"""Linked checks for the separate cable build, no firmware export."""
import json
import sys
import subprocess
from pathlib import Path
from alpha_depth import ROOTS, depth, instructions
from extract_guarded import report
from verify_boot_stop import verify
from stack_evidence import parse


def cable_stack(asm):
    # Only called after verifying the cable-specific image and fault leaf.
    names, code, memo = parse(asm), instructions(asm), {}

    def address(label):
        matches = [pc for pc, (name, _) in names.items() if name == label]
        if len(matches) != 1:
            raise ValueError("missing or ambiguous symbol " + label)
        return matches[0]

    fault = address("candidate_fault_stop")
    if code.get(fault, ())[:2] != ("cpsid", "i"):
        raise ValueError("unexpected fault entry")
    bounds = {}
    for name in (*ROOTS, "candidate_cable_observe"):
        used, returns = depth(code, address(name), memo, set(), fault_pc=fault)
        if not returns:
            raise ValueError("missing return path in " + name)
        bounds[name] = used
    # Reset calls the roots sequentially. The diagnostic may call some again.
    return dict(root_bytes=bounds, peak_bytes=max(bounds.values()),
                call_entries=len(memo), nesting_verified=False,
                alias_lifetimes_verified=False, physical_stack_verified=False)


def inspect_cable(path):
    verify(path, alpha01=True, cable=True)
    result = report(path.read_bytes())
    if result["sha256"] != "786e4a0e8a324d305a02f10a7c5be66095cb29e57d6d69f44371ba6a0162675b":
        raise ValueError("review changed cable image")
    asm = subprocess.check_output(["arm-none-eabi-objdump", "-d", "-j", ".text", str(path)], text=True)
    result["direct_sp_model"] = cable_stack(asm)
    used = result["direct_sp_model"]["root_bytes"]["candidate_cable_observe"]
    if used != 68:
        raise ValueError("unexpected cable observer stack")
    result.update(observer_only_stack_bytes=used, reset_order_checked=True,
                  physical_startup="NOT TESTED", live_capture=False)
    return result


if __name__ == "__main__":
    print(json.dumps(inspect_cable(Path(sys.argv[1])), sort_keys=True))
