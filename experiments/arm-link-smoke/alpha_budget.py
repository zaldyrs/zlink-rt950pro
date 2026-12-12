"""Offline scenarios for the hash-checked image. No device access."""
import re
from alpha_depth import instructions
from stack_evidence import EXCEPTION_FRAME_BYTES


def exception_scenarios(asm, peak):
    """After VTOR takeover only. Check the shared terminal path before adding frames."""
    code = instructions(asm)
    pc = 0x080038f6
    if code.get(pc, ())[:2] != ("cpsid", "i"):
        raise ValueError("missing fault mask")
    pc = code[pc][2]
    while pc < 0x080039c6:
        if pc not in code:
            raise ValueError("fault path gap")
        op, args, pc = code[pc]
        if (op not in {"bic", "dsb", "ldr", "mov", "movw", "mvn", "orr", "orrs", "str"}
                or re.search(r"\b(sp|lr|r1[345]|msp|psp)\b", args)
                or args.startswith("pc,")):
            raise ValueError("unexpected fault path operation")
    if pc != 0x080039c6 or code.get(pc, ())[:2] != (
            "b", "80039c6 <candidate_fault_stop+0xd0>"):
        raise ValueError("fault path must stop in place")
    if type(peak) is not int or peak <= 0 or peak % 4:
        raise ValueError("invalid modeled depth")
    # Each allowance includes extended context and up to four bytes of alignment.
    return dict(post_vtor_only=True, stackless_terminal_path=True,
                one_frame_bytes=peak + EXCEPTION_FRAME_BYTES,
                two_frame_bytes=peak + 2 * EXCEPTION_FRAME_BYTES,
                nesting_limit_verified=False, hardware_verified=False)


def timing(ticks, counter_hz=None, remaining_us=None):
    """Reject impossible budgets. A longer remaining interval proves no margin."""
    for number in (ticks, counter_hz, remaining_us):
        if number is not None and (type(number) is not int or number < 0):
            raise ValueError("invalid timing input")
    if not ticks or counter_hz == 0:
        raise ValueError("nonzero ticks and counter rate required")
    delay_us = None
    verdict = "unknown"
    if counter_hz is not None:
        delay_us = (ticks * 1_000_000 + counter_hz - 1) // counter_hz
        if remaining_us is not None:
            verdict = ("insufficient" if remaining_us * counter_hz <= ticks * 1_000_000
                       else "additional_work_unbounded")
    return dict(delay_only_us_rounded_up=delay_us, verdict=verdict, qualified=False)


def lcd_work(root):
    """Successful frame after panel init. Count protocol work, never convert NOPs to time."""
    lcd = (root / "src/candidate_lcd.rs").read_text()
    transfer = (root.parents[1] / "core/src/panel_transfer.rs").read_text().split("#[cfg(test)]")[0]
    byte, transaction = lcd.split("fn byte(", 1)[1].split("fn transaction(", 1)
    transaction = transaction.split("impl PanelBus", 1)[0]
    if (byte.count("self.guard();") != 3 or transaction.count("self.guard();") != 3
            or "for _ in 0..32" not in lcd or 'asm!("nop"' not in lcd
            or transfer.count("bus.command(") != 3 or transfer.count("bus.data(") != 3
            or "pixels.chunks(32)" not in transfer):
        raise ValueError("review panel transfer model")
    # Each row sets two four-byte windows and sends three commands.
    frame_bytes = 320 * (240 * 2 + 8 + 3)
    transactions = 320 * (5 + (240 + 31) // 32)
    return dict(frame_bytes=frame_bytes, transactions=transactions,
                source_guard_iterations=(frame_bytes + transactions)*3*32,
                actual_duration_us=None)
