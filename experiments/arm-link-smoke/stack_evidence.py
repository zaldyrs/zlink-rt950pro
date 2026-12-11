"""Conservative static stack evidence for the guarded, non-installable ELF.

No hardware access. Unknown stack/control-flow forms yield an unresolved report,
not a guessed bound. The bound sums all allocations in each function and the
largest reachable callee bound; backward edges crossing an allocation are
rejected. Exception nesting and inherited stack state are outside this model.
"""
import argparse
import hashlib
import json
import re
import subprocess
from pathlib import Path

from verify_boot_stop import verify

ROOT = "candidate_rf_off_mmio"
EXCEPTION_FRAME_BYTES = 108  # 32 basic + 72 FP + 4 alignment
LINE = re.compile(r"^\s*([0-9a-f]+):\s+(?:[0-9a-f]{4}\s+)+([a-z][a-z0-9.]*)\s*(.*?)\s*$", re.I)
LABEL = re.compile(r"^\s*([0-9a-f]+) <([^>]+)>:\s*$", re.I)
BRANCH = re.compile(r"b(?:eq|ne|cs|hs|cc|lo|mi|pl|vs|vc|hi|ls|ge|lt|gt|le|al)?$")


def parse(text):
    functions = {}
    current = None
    for line in text.splitlines():
        label = LABEL.match(line)
        if label:
            current = int(label[1], 16)
            functions[current] = (label[2], [])
        elif current is not None and (m := LINE.match(line)):
            functions[current][1].append((int(m[1], 16), m[2].lower().split(".")[0],
                                           m[3].split("@")[0].strip().lower()))
    return functions


def allocation(op, args):
    # Conditionalized stack instructions cannot be counted as one unconditional
    # allocation. Their path-dependent balance is outside this static model.
    if re.fullmatch(r"(?:v?push|v?pop|stmdb|stmfd|ldmia|ldmfd)(?:eq|ne|cs|hs|cc|lo|mi|pl|vs|vc|hi|ls|ge|lt|gt|le)", op):
        raise ValueError("untracked predicated stack transfer: " + op)
    # Register-list count: objdump normally expands ranges; support both.
    if op in ("push", "vpush") or (op in ("stmdb", "stmfd") and args.startswith("sp!")):
        regs = re.search(r"\{([^}]+)\}", args)
        if not regs:
            raise ValueError("unparsed stack save")
        count = 0
        for reg in regs[1].split(","):
            reg = reg.strip()
            interval = re.fullmatch(r"([rsd])(\d+)-\1(\d+)", reg)
            if interval:
                n = int(interval[3]) - int(interval[2]) + 1
                if n <= 0:
                    raise ValueError("invalid register range")
                count += n * (8 if interval[1] == "d" else 4)
            elif re.fullmatch(r"(?:r|s|d)\d+|lr|fp|ip|sl|sb", reg):
                count += 8 if reg.startswith("d") else 4
            else:
                raise ValueError("unknown saved register")
        return count
    if op == "sub" and args.startswith("sp,"):
        m = re.fullmatch(r"sp,\s*(?:sp,\s*)?#(0x[0-9a-f]+|\d+)", args)
        if m:
            return int(m[1], 0)
    if op in ("pop", "vpop") or (op in ("ldmia", "ldmfd") and args.startswith("sp!")):
        return 0
    if op == "add" and re.fullmatch(r"sp,\s*(?:sp,\s*)?#(?:0x[0-9a-f]+|\d+)", args):
        return 0
    # Permit only non-writeback SP-relative accesses, or reading SP to form
    # a frame address. Reject dynamic adjustment, aliases and unknown forms.
    if re.search(r"\b(?:sp|r13|msp|psp|msplim|psplim)\b", args):
        if re.fullmatch(r"(?:r\d+|fp|ip|lr),\s*sp(?:,\s*#(?:0x[0-9a-f]+|\d+))?", args) and op in ("mov", "add"):
            # The analyzer validates that this alias is never used for
            # another instruction; accounting here alone would be unsafe.
            return 0
        if op in ("ldr", "str", "ldrb", "strb", "ldrh", "strh", "ldrd", "strd", "vldr", "vstr") and re.search(r"\[sp(?:,\s*#\+?(?:0x[0-9a-f]+|\d+))?\]$", args) and not args.startswith("sp,"):
            return 0
        raise ValueError("unknown stack use: " + op + " " + args)
    return 0


def analyze(functions, root):
    results, visiting = {}, set()

    def visit(addr):
        if addr in results:
            return results[addr]["bound_bytes"]
        if addr in visiting:
            raise ValueError("recursive call graph")
        if addr not in functions or not functions[addr][1]:
            raise ValueError("missing disassembled callee")
        visiting.add(addr)
        name, rows = functions[addr]
        addresses = {a for a, _, _ in rows}
        saves, edges, back, aliases = [], set(), [], []
        for i, (a, op, args) in enumerate(rows):
            alias = re.fullmatch(r"(r\d+|fp|ip|lr),\s*sp(?:,\s*#(?:0x[0-9a-f]+|\d+))?", args)
            if op in ("mov", "add") and alias:
                aliases.append((a, alias[1]))
            n = allocation(op, args)
            if n:
                saves.append((a, n))
            # IT blocks are safe for stack accounting only when all
            # predicated instructions are register-only or non-SP memory
            # operations, without calls, branches or CPU state changes.
            if op.startswith("it"):
                if not re.fullmatch(r"it[te]{0,3}", op):
                    raise ValueError("unknown conditional block in " + name)
                count = len(op) - 1
                block = rows[i + 1:i + 1 + count]
                if len(block) != count:
                    raise ValueError("truncated conditional block in " + name)
                for _, bop, barg in block:
                    if (bop.startswith(("it", "svc", "bkpt", "udf", "hvc", "smc",
                                        "push", "pop", "vpush", "vpop", "stm", "ldm"))
                            or bop in ("push", "pop", "vpush", "vpop", "stmdb", "stmfd",
                                       "ldmia", "ldmfd", "msr", "cps", "cpsid", "cpsie",
                                       "tbb", "tbh", "bx", "bl", "blx", "bxj")
                            or BRANCH.fullmatch(bop) or bop in ("cbz", "cbnz")
                            or re.search(r"\b(?:sp|r13|msp|psp|pc|r15)\b", barg)):
                        raise ValueError("untracked conditional stack/control operation in " + name)
                continue
            if op in ("msr", "cps", "cpsid", "cpsie"):
                raise ValueError("unmodelled CPU state change in " + name)
            if op.startswith(("svc", "bkpt", "udf", "hvc", "smc")) or op in ("tbb", "tbh", "bxj", "eret", "rfe"):
                raise ValueError("unsupported control transfer in " + name)
            if op == "bx":
                if args != "lr":
                    raise ValueError("indirect branch in " + name)
                continue
            if op in ("bl", "blx") or BRANCH.fullmatch(op) or op in ("cbz", "cbnz"):
                target_arg = args.split(",", 1)[-1].strip() if op in ("cbz", "cbnz") else args
                m = re.fullmatch(r"([0-9a-f]+)(?: <[^>]+>)?", target_arg)
                if not m:
                    raise ValueError("unresolved branch in " + name)
                target = int(m[1], 16)
                if op in ("bl", "blx") or target not in addresses:
                    edges.add(target)
                elif target <= a:
                    back.append((target, a))
            elif re.match(r"(?:pc|r15)\s*,", args):
                raise ValueError("unrecognized PC write in " + name)
            elif re.search(r"\b(?:pc|r15)\b", args) and op.startswith("ldm") and not args.startswith("sp!"):
                raise ValueError("unrecognized PC load in " + name)
        # Common optimized prologues establish an unused frame pointer
        # (e.g. add r7, sp, #12). Allow this only if no instruction reads the
        # alias outside saving/restoring the register. This is deliberately
        # more restrictive than tracking arbitrary SP-derived pointers.
        for source, reg in aliases:
            for pos, other_op, other_args in rows:
                if pos == source:
                    continue
                if not re.search(rf"\b{re.escape(reg)}\b", other_args):
                    continue
                if other_op in ("push", "pop", "vpush", "vpop"):
                    continue
                if other_op in ("stmdb", "stmfd", "ldmia", "ldmfd") and other_args.startswith("sp!"):
                    continue
                raise ValueError("stack-pointer alias is used in " + name)
        if any(lo <= pos <= hi for lo, hi in back for pos, _ in saves):
            raise ValueError("allocation inside backward branch in " + name)
        # Summing every static allocation is deliberately conservative across
        # mutually exclusive paths. Tail calls are also counted as nested.
        own = sum(n for _, n in saves)
        children = [visit(c) for c in sorted(edges)]
        bound = own + max(children, default=0)
        results[addr] = {"name": name, "own_allocation_bytes": own,
                         "callees": [functions[c][0] for c in sorted(edges)],
                         "bound_bytes": bound}
        visiting.remove(addr)
        return bound

    bound = visit(root)
    return bound, list(results.values())


def report(path, sha):
    verify(path)
    output = subprocess.check_output(["arm-none-eabi-objdump", "-d", str(path)], text=True)
    functions = parse(output)
    roots = [a for a, (name, _) in functions.items() if name == ROOT]
    result = {"source_commit": sha, "elf_sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
              "offline_only": True, "flash_authorized": False,
              "single_extended_exception_frame_bytes": EXCEPTION_FRAME_BYTES,
              "nested_exception_bound_verified": False,
              "physical_stack_verified": False,
              "release_decision": "no_go"}
    try:
        if len(roots) != 1:
            raise ValueError("RF-inhibit root not uniquely identified")
        bound, graph = analyze(functions, roots[0])
        result.update(static_status="bounded_under_model", rf_stack_bound_bytes=bound,
                      with_one_exception_bytes=bound + EXCEPTION_FRAME_BYTES, call_graph=graph)
    except ValueError as exc:
        result.update(static_status="unresolved", reason=str(exc))
    return result


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("elf", type=Path)
    p.add_argument("--sha", required=True)
    p.add_argument("--output", type=Path, required=True)
    args = p.parse_args()
    if not re.fullmatch(r"[0-9a-f]{40}", args.sha):
        p.error("full commit SHA required")
    evidence = report(args.elf, args.sha)
    args.output.write_text(json.dumps(evidence, indent=2) + "\n")
    print(json.dumps(evidence, sort_keys=True))
