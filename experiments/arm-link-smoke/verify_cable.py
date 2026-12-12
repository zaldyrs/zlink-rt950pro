"""Linked checks for the separate cable build, no firmware export."""
import json
import sys
from pathlib import Path
from alpha_depth import depth, instructions
from extract_guarded import report
from verify_boot_stop import verify, disassemble
from stack_evidence import parse


def inspect_cable(path):
    verify(path, alpha01=True, cable=True)
    result = report(path.read_bytes())
    if result["sha256"] != "786e4a0e8a324d305a02f10a7c5be66095cb29e57d6d69f44371ba6a0162675b":
        raise ValueError("review changed cable image")
    asm = disassemble(path, "candidate_cable_observe")
    root, = [pc for pc, (name, _) in parse(asm).items() if name == "candidate_cable_observe"]
    used, returns = depth(instructions(asm), root, {}, set())
    if not returns or used != 68:
        raise ValueError("unexpected cable observer stack")
    result.update(observer_only_stack_bytes=used, reset_order_checked=True,
                  physical_startup="NOT TESTED", live_capture=False)
    return result


if __name__ == "__main__":
    print(json.dumps(inspect_cable(Path(sys.argv[1])), sort_keys=True))
