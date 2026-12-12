"""Review only the straight-line observer in the baseline-checked Alpha ELF."""
import re

EXPECTED = (0x4002201c, 0x40003004, 0x40003008, 0x4000300c, 0x40021024)


def audit_reads(rows):
    if not rows or rows[0][1:] != ("push", "{r7, lr}") or rows[-1][1:] != ("pop", "{r7, pc}"):
        raise ValueError("observer frame changed")
    known, reads = {}, []
    for _, op, args in rows[1:-1]:
        immediate = re.fullmatch(r"(r[0-3]), #(\d+)", args)
        load = re.fullmatch(r"(r[0-3]), \[(r[0-3]), #(\d+)\]", args)
        if op in ("movw", "movt") and immediate:
            dest, value = immediate[1], int(immediate[2])
            if value > 65535 or (op == "movt" and dest not in known):
                raise ValueError("unknown literal")
            known[dest] = value if op == "movw" else (value << 16) | (known[dest] & 65535)
        elif op == "ldr" and load and load[2] in known:
            reads.append(known[load[2]] + int(load[3]))
            known.pop(load[1], None)
        elif op == "it" and args == "eq" and len(reads) == 5:
            continue
        elif op in ("mov", "movs", "ubfx", "lsls", "addeq", "and", "add"):
            if not re.match(r"^(r[0-3]|r7|ip), ", args):
                raise ValueError("unexpected destination")
            known.pop(args.split(",")[0], None)
        else:
            raise ValueError("unsupported watchdog instruction " + op)
    if tuple(reads) != EXPECTED:
        raise ValueError("watchdog read sequence changed")
    return [hex(x) for x in reads]
