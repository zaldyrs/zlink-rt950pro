"""Direct SP depth for the exact guarded Alpha image, after baseline comparison.
Assumes intact return state and ABI-conforming callees. No pointer safety claim.
"""
import re
from stack_evidence import BRANCH, allocation, parse

ROOTS = ("candidate_rf_off_mmio", "candidate_board_prepare", "candidate_clock_handoff",
         "candidate_watchdog_observe", "candidate_native_diagnostic")
SAFE = set("""dsb isb add adds and ands bfc bfi bic cmn cmp eor eors ldmia ldr ldrb ldrd ldrh
ldrsb lsl lsls lsr lsrs mla mls mov movs movt movw mul muls mvn mvns negs nop orr
orrs rev rsb sbcs smlabb stmia str strb strd strh sub subs tst ubfx umull uxtb uxtb16 uxth""".split())


def instructions(asm):
    out = {}
    for line in asm.splitlines():
        m = re.match(r"^\s*([0-9a-f]+):\s+([0-9a-f]{4})(?: ([0-9a-f]{4}))?\s+([a-z][\w.]*)\s*(.*)$", line)
        if m:
            pc = int(m[1], 16)
            if pc in out:
                raise ValueError("duplicate address")
            out[pc] = (m[4].split(".")[0], m[5].split("@")[0].strip(), pc+(4 if m[3] else 2))
    return out


def depth(ins, root, memo, active):
    if root in active:
        raise ValueError("recursive call")
    if root in memo:
        return memo[root]
    active.add(root)
    returns = False
    seen, pending, peak = {}, [(root, 0)], 0
    while pending:
        pc, used = pending.pop()
        if pc in seen:
            if seen[pc] != used:
                raise ValueError(f"SP mismatch at {pc:x}")
            continue
        seen[pc] = used
        if pc not in ins:
            raise ValueError(f"missing instruction {pc:x}")
        op, args, nxt = ins[pc]
        # Verified separately as a stackless nonreturning leaf.
        if pc == 0x080038f6 and (op, args) == ("cpsid", "i"):
            continue
        if op == "bx" and args == "lr":
            returns = True
            if used:
                raise ValueError("unbalanced return")
            continue
        if op in ("bl", "cbz", "cbnz") or BRANCH.fullmatch(op):
            token = args.split(",")[-1].strip().split()[0]
            if not re.fullmatch("[0-9a-f]+", token):
                raise ValueError("indirect branch")
            dest = int(token, 16)
            if op == "bl":
                if used % 8:
                    raise ValueError(f"misaligned call {pc:x}")
                child, resumes = depth(ins, dest, memo, active)
                peak = max(peak, used + child)
                if not resumes:
                    continue
            else:
                pending.append((dest, used))
                if op == "b":
                    continue
        elif op in ("pop", "popcc", "popeq") or (op == "ldmia" and args.startswith("sp!")):
            if op in ("popcc", "popeq"):
                if "pc" not in args:
                    raise ValueError("conditional restore")
                pending.append((nxt, used))
            used -= allocation("push", args.replace("pc", "lr"))
            if "pc" in args:
                returns = True
                if used:
                    raise ValueError(f"unbalanced pop {pc:x}")
                continue
        elif op == "str" and args == "fp, [sp, #-4]!":
            used += 4
        elif op == "ldr" and args == "fp, [sp], #4":
            used -= 4
        elif op == "push" or (op == "stmdb" and args.startswith("sp!")):
            used += allocation(op, args)
        elif op in ("add", "sub") and args.startswith("sp,"):
            size = allocation("sub", args)
            used += size if op == "sub" else -size
        elif re.fullmatch("it[te]{0,3}", op):
            pass
        else:
            base = op if op in SAFE else re.sub("(?:eq|ne|cc|cs|gt|hi|ls|pl)$", "", op)
            if base == "ldr" and re.fullmatch(r"(?:r[0-9]|sl|fp|ip), \[pc, #\d+\]", args):
                pending.append((nxt, used))
                continue
            if base not in SAFE or re.search(r"\b(?:pc|r15|r13|msp|psp)\b", args):
                raise ValueError(f"unsupported {pc:x} {op} {args}")
            if re.search(r"\bsp\b", args):
                allocation(base, args)
                # Count the entire transfer, including both words of LDRD/STRD.
                if "[sp" in args:
                    access = re.search(r"\[sp(?:,\s*#(0x[0-9a-f]+|\d+))?\]$", args)
                    width = {"ldr": 4, "str": 4, "ldrb": 1, "strb": 1,
                             "ldrh": 2, "strh": 2, "ldrd": 8, "strd": 8}.get(base)
                    if not access or not width or int(access[1] or "0", 0) + width > used:
                        raise ValueError(f"outside current frame at {pc:x}")
                elif base in ("mov", "add"):
                    offset = args.partition("#")[2]
                    if int(offset or "0", 0) >= used:
                        raise ValueError(f"out-of-frame address at {pc:x}")
        if used < 0:
            raise ValueError("SP underflow")
        peak = max(peak, used)
        pending.append((nxt, used))
    active.remove(root)
    memo[root] = peak, returns
    return memo[root]


def report(asm):
    ins, functions, memo = instructions(asm), parse(asm), {}
    bounds = {}
    for name in ROOTS:
        addr, = [a for a, (label, _) in functions.items() if name == label]
        bounds[name] = depth(ins, addr, memo, set())[0]
    return dict(root_bytes=bounds, peak_bytes=max(bounds.values()),
                direct_frame_offsets_checked=True, alias_lifetimes_verified=False,
                call_entries=len(memo), hardware_verified=False, nested_exceptions=False)
