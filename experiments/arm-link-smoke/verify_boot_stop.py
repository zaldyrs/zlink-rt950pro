"""Check a guarded boot-stop ELF and its linked reset branch targets."""
import re
import subprocess
import sys
from pathlib import Path

from verify_reference_layout import inspect


def verify(path):
    inspect(path.read_bytes())
    reset = subprocess.check_output(
        ["arm-none-eabi-objdump", "-d", "--disassemble=candidate_native_reset", str(path)],
        text=True,
    )
    # Parse branch instructions even when objdump cannot resolve a symbol.
    # Otherwise an added indirect branch could disappear from the comparison.
    branches = re.findall(
        r"^\s*[0-9a-f]+:\s+(?:[0-9a-f]{4}\s+)+(b|bl|blx|bx|bne|beq|cbz|cbnz)(?:\.[nw])?\s+([^\n]+)",
        reset, re.MULTILINE,
    )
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
    targets = [
        (operation, match.group(1) if (match := re.fullmatch(r"[0-9a-f]+ <([^>]+)>", operand.strip())) else None)
        for operation, operand in branches
    ]
    if targets != expected:
        raise ValueError("unexpected linked boot-stop reset control flow")
    stop = subprocess.check_output(
        ["arm-none-eabi-objdump", "-d", "--disassemble=candidate_boot_stop", str(path)],
        text=True,
    )
    instructions = [line for line in stop.splitlines() if re.match(r"\s*[0-9a-f]+:", line)]
    if len(instructions) != 1 or not re.search(r"\sb(?:\.[nw])?\s+[0-9a-f]+ <candidate_boot_stop>", instructions[0]):
        raise ValueError("boot-stop label does not loop at its own entry")


if __name__ == "__main__":
    verify(Path(sys.argv[1]))
    print("Guarded boot-stop reset control flow verified")
