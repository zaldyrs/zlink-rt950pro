"""Receive-only Alpha cable diagnostic. Default self-test never opens a port."""
import argparse
import json
import re
import struct
import sys
import time
import zlib
from pathlib import Path

from decode_cable import decode

MAGIC = b"ZL\x01\x01"


class Scanner:
    def __init__(self):
        self.pending = bytearray()
        self.rejected = 0

    def feed(self, block):
        self.pending.extend(block)
        while True:
            pos = self.pending.find(MAGIC)
            if pos == -1:
                del self.pending[:-3]
                return
            del self.pending[:pos]
            if len(self.pending) < 32:
                return
            raw = bytes(self.pending[:32])
            try:
                record = decode(raw)
            except ValueError:
                self.rejected += 1
                del self.pending[:1]
                continue
            del self.pending[:32]
            yield raw, record


def listen(port, seconds, clock=time.monotonic):
    stop = clock() + seconds
    parser = Scanner()
    while clock() < stop:
        for frame in parser.feed(port.read(128)):
            return frame
    raise TimeoutError(f"No valid frame. Rejected candidates {parser.rejected}. "
                       "Silence is inconclusive.")


def open_adapter(name, baud):
    import serial
    from serial.tools.list_ports import comports
    if not re.fullmatch(r"COM[1-9][0-9]*", name):
        raise ValueError("Expected Windows COM port")
    matches = [p for p in comports() if p.device.upper() == name]
    if len(matches) != 1 or (matches[0].vid, matches[0].pid) != (0x1a86, 0x7523):
        raise ValueError("Expected one CH340 adapter at the specified port")
    port = serial.Serial(port=None, baudrate=baud, timeout=0.1,
                         xonxoff=False, rtscts=False, dsrdtr=False)
    port.dtr = False
    port.rts = False
    port.port = name
    port.open()
    return port


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    mode = ap.add_mutually_exclusive_group()
    mode.add_argument("--listen", metavar="COM_PORT")
    mode.add_argument("--replay", type=Path)
    ap.add_argument("--baud", type=int, choices=(9600,19200,38400,57600,115200))
    ap.add_argument("--seconds", type=int, default=10, choices=range(1,61), metavar="1..60")
    ap.add_argument("--save-frame", type=Path)
    args = ap.parse_args()
    if bool(args.listen) != bool(args.baud) or (args.save_frame and not args.listen):
        ap.error("Live capture requires --listen and --baud together. Save is live-only.")
    if args.listen:
        with open_adapter(args.listen.upper(), args.baud) as port:
            raw, report = listen(port, args.seconds)
        if args.save_frame:
            with args.save_frame.open("xb") as output:
                output.write(raw)
        origin = "serial input (unauthenticated)"
    elif args.replay:
        with args.replay.open("rb") as stream:
            report = decode(stream.read(33))
        origin = "file replay"
    else:
        body = MAGIC + struct.pack("<6I", 0, 521, 4, 1, 4095, 0)
        packet = body + struct.pack("<I", zlib.crc32(body))
        scanner = Scanner()
        records = [item for byte in b"noise"+packet for item in scanner.feed(bytes([byte]))]
        if len(records) != 1 or records[0][0] != packet:
            raise ValueError("Self-test failed")
        report = records[0][1]
        origin = "synthetic self-test (no port opened)"
    print(json.dumps(dict(source=origin, **report), indent=2))


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, ImportError) as error:
        print(str(error), file=sys.stderr)
        sys.exit(1)
