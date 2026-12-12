"""Check a guarded boot-stop ELF and its linked reset branch targets."""
import re
import subprocess
import sys
from pathlib import Path

from verify_reference_layout import inspect


def disassemble(path, symbol):
    return subprocess.check_output(
        ["arm-none-eabi-objdump", "-d", f"--disassemble={symbol}", str(path)],
        text=True,
    )


def verify_stackless(disassembly, stage):
    count = 0
    for line in disassembly.splitlines():
        match = re.match(r"^\s*[0-9a-f]+:\s+(?:[0-9a-f]{4}\s+)+([a-z][a-z0-9.]*)\s*(.*?)\s*$", line, re.I)
        if not match:
            continue
        mnemonic, operands = match.groups()
        mnemonic = mnemonic.lower().split(".")[0]
        operands = operands.split("@")[0].lower()
        count += 1
        if (mnemonic in {"push", "pop", "vpush", "vpop", "rfe", "srs"}
                or re.search(r"\b(?:sp|r13|msp|psp|msplim|psplim)\b", operands)
                or mnemonic.startswith(("svc", "bkpt", "udf", "hvc", "smc"))):
            raise ValueError(f"unexpected stack access or exception instruction in {stage}")
    if not count:
        raise ValueError(f"no parsed instructions in {stage}")


# GNU objdump emits either one or two halfwords for Thumb instructions.
# Recognize all condition suffixes, indirect control transfers, and common
# PC-writing instructions instead of silently ignoring unexpected branches.
def reset_branches(disassembly):
    branches = []
    for line in disassembly.splitlines():
        match = re.match(r"^\s*[0-9a-f]+:\s+(?:[0-9a-f]{4}\s+)+([a-z][a-z0-9.]*)\s*(.*?)\s*$", line, re.I)
        if not match:
            continue
        mnemonic, operand = match.groups()
        mnemonic = mnemonic.lower().split(".")[0]
        operand = operand.split("@")[0].strip()
        if re.fullmatch(r"b(?:l|lx|x|eq|ne|cs|hs|cc|lo|mi|pl|vs|vc|hi|ls|ge|lt|gt|le|al)?|cbz|cbnz|tbb|tbh|bxj|eret", mnemonic):
            branches.append((mnemonic, operand))
        elif (mnemonic.startswith(("it", "svc", "bkpt", "udf", "hvc", "smc"))
              or re.search(r"\b(?:pc|r15)\b", operand, re.I)
              and (mnemonic.startswith(("pop", "ldm")) or re.match(r"(?:pc|r15)\s*,", operand, re.I))):
            raise ValueError("unexpected control transfer in boot-stop reset")
    return branches

def verify_stackless_leaf(disassembly, stage, returns):
    """Check explicit stackless leaf control transfers; not exception safety."""
    verify_stackless(disassembly, stage)
    branches = reset_branches(disassembly)
    returns_seen = 0
    addresses = set(re.findall(r"^\s*([0-9a-f]+):", disassembly, re.M | re.I))
    for operation, operand in branches:
        if operation == "bx" and operand.lower() == "lr" and returns:
            returns_seen += 1
            continue
        target = re.fullmatch(r"([0-9a-f]+)(?: <[^>]+>)?", operand, re.I)
        if operation not in {"b", "beq", "bne"} or not target or target.group(1) not in addresses:
            raise ValueError(f"unexpected nonlocal control transfer in {stage}")
    if returns_seen != int(returns):
        raise ValueError(f"unexpected return count in {stage}")


def verify(path, *, alpha01=False, cable=False):
    inspect(path.read_bytes())
    reset = disassemble(path, "candidate_native_reset")
    stack_setup = list(re.finditer(r"^.*:\s+[0-9a-f ]+\s+msr\s+MSP,\s*r0\s*$", reset, re.MULTILINE | re.IGNORECASE))
    if len(stack_setup) != 1:
        raise ValueError("expected a single MSP initialization")
    before_stack = reset[:stack_setup[0].start()]
    verify_stackless(before_stack, "reset before MSP initialization")
    if "<candidate_dma_isolate>" not in before_stack or "<candidate_quiesce>" in before_stack or "<candidate_rf_off_mmio>" in before_stack:
        raise ValueError("unexpected call placement before MSP initialization")
    for symbol in ("candidate_dma_isolate", "candidate_fault_stop", "candidate_quiesce"):
        body = disassemble(path, symbol)
        if f"<{symbol}>:" not in body:
            raise ValueError(f"missing disassembly for {symbol}")
        verify_stackless_leaf(body, symbol, returns=symbol != "candidate_fault_stop")
    branches = reset_branches(reset)
    expected = [
        ("bne", "candidate_bad_handoff"),
        ("bne", "candidate_bad_handoff"),
        ("bl", "candidate_dma_isolate"),
        ("bne", "candidate_fault_stop"),
        ("bl", "candidate_quiesce"),
        ("bl", "candidate_rf_off_mmio"),
        ("bne", "candidate_fault_stop"),
        ("b", "candidate_boot_stop"),
        ("b", "candidate_bad_handoff"),
    ]
    if alpha01:
        expected[-2:-1] = [
            ("bl", "candidate_board_prepare"), ("bne", "candidate_fault_stop"),
            ("bl", "candidate_clock_handoff"), ("bne", "candidate_fault_stop"),
            ("bl", "candidate_native_diagnostic"), ("bne", "candidate_fault_stop"),
            ("b", "candidate_native_reset+0x7c"),
        ]
        stop_pc = "8003880" if cable else "800387c"
        if cable:
            expected.insert(7, ("bl", "candidate_cable_observe"))
            expected[-2] = ("b", "candidate_native_reset+0x80")
        if not re.search(rf"^\s*{stop_pc}:\s+e7fe\s+b\.n\s+{stop_pc} ", reset, re.M):
            raise ValueError("Alpha success must stop in place")
    targets = [
        (operation, match.group(1) if (match := re.fullmatch(r"[0-9a-f]+ <([^>]+)>", operand.strip())) else None)
        for operation, operand in branches
    ]
    if targets != expected:
        raise ValueError("unexpected linked boot-stop reset control flow")
    stop = disassemble(path, "candidate_boot_stop")
    instructions = [line for line in stop.splitlines() if re.match(r"\s*[0-9a-f]+:", line)]
    if len(instructions) != 1 or not re.search(r"\sb(?:\.[nw])?\s+[0-9a-f]+ <candidate_boot_stop>", instructions[0]):
        raise ValueError("boot-stop label does not loop at its own entry")


if __name__ == "__main__":
    verify(Path(sys.argv[1]))
    print("Guarded boot-stop reset control flow verified")
