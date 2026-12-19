"""Guarded BTF check. --identify sends only Ferrite Link HELLO and INFO."""
import binascii
import getpass
import hmac
import secrets
import time
import argparse
import ctypes
import hashlib
import json
import os
from pathlib import Path
import sys

NAME = "ZLink-RT950Pro-Alpha01-USB-OFFLINE-DO-NOT-FLASH.btf"
PIN = "80611f4a08f363bd89f99d18705419d429f44539d6c6637024884bcbfc6bcf77"


def find_package():
    for directory in (Path.cwd(), Path(__file__).resolve().parent,
                      Path.home() / "Downloads" / "ZLink-RT950Pro-Alpha01-USB-OFFLINE"):
        candidate = directory / NAME
        if candidate.is_file():
            return candidate
    raise ValueError("Run from the extracted USB package folder or pass --btf PATH")


def verify_file(path):
    with path.open("rb") as stream:
        b = stream.read(23553)
    if len(b) != 23552 or hashlib.sha256(b).hexdigest() != PIN:
        raise ValueError("Wrong or changed USB BTF. Port left closed.")
    if any(b[992:1004]+b[1024:2048]+b[3040:3052]):
        raise ValueError("Invalid offline guards. Port left closed.")


def require_adapter(ports):
    found = [p for p in ports if p.device.upper() == "COM15"]
    if len(found) != 1 or (found[0].vid, found[0].pid) != (0x1a86, 0x7523):
        raise ValueError("Expected CH340 adapter on COM15. Port left closed.")


def probe(api):
    # GENERIC_READ, exclusive, OPEN_EXISTING. No SetCommState or WriteFile.
    handle = api.CreateFileW(r"\\.\COM15", 0x80000000, 0, None, 3, 0, None)
    if handle == ctypes.c_void_p(-1).value:
        raise ctypes.WinError(ctypes.get_last_error())
    if not api.CloseHandle(handle):
        raise ctypes.WinError(ctypes.get_last_error())


def windows_api():
    from ctypes import wintypes as w
    api = ctypes.WinDLL("kernel32", use_last_error=True)
    api.CreateFileW.argtypes = (w.LPCWSTR, w.DWORD, w.DWORD, w.LPVOID, w.DWORD, w.DWORD, w.HANDLE)
    api.CreateFileW.restype = w.HANDLE
    api.CloseHandle.argtypes = (w.HANDLE,)
    api.CloseHandle.restype = w.BOOL
    return api



# Independently implemented Ferrite Link v1 subset. Only HELLO and INFO.
DIGITS = "0123456789ABCDEFGHJKMNPQRSTVWXYZ"


def expected_uid(value):
    compact = "".join(value.upper().split()).replace("-", "")
    if len(compact) != 20 or any(c not in DIGITS for c in compact):
        raise ValueError("Enter the 20-character Ferrite About unique ID locally")
    number = 0
    for c in compact:
        number = number * 32 + DIGITS.index(c)
    if number & 15 or number >> 4 in (0, (1 << 96)-1):
        raise ValueError("Invalid About unique ID")
    return (number >> 4).to_bytes(12, "big")


def wire(body):
    raw = body + binascii.crc_hqx(body, 65535).to_bytes(2, "little")
    if len(raw) > 253:
        raise ValueError("Frame too long")
    pieces = (bytes([len(group)+1]) + group for group in raw.split(b"\0"))
    return b"\0" + b"".join(pieces) + b"\0"


def unpack(data):
    pos, raw = 0, bytearray()
    while pos < len(data):
        length = data[pos]
        if not length or pos + length > len(data):
            return None
        raw.extend(data[pos+1:pos+length])
        pos += length
        if pos < len(data) and length < 255:
            raw.append(0)
    if len(raw) < 4 or binascii.crc_hqx(raw[:-2],65535) != int.from_bytes(raw[-2:],"little"):
        return None
    return bytes(raw[:-2])


def query(port, kind, seq):
    payload = {1: bytes([1])+bytes(8)+b"ZLink-ID", 2: b""}[kind]
    request = wire(bytes([kind, seq])+payload)
    if port.write(request) != len(request):
        raise ValueError("Incomplete serial request")
    end = time.monotonic()+2
    buf = bytearray()
    damaged = False
    while time.monotonic() < end:
        buf.extend(port.read(64))
        while 0 in buf:
            fragment, _, buf = buf.partition(b"\0")
            if not fragment:
                continue
            answer = unpack(fragment)
            if answer is None or len(answer) < 3:
                damaged = True
                continue
            if answer[:2] != bytes([kind | 128, seq]):
                continue
            if answer[2]:
                raise ValueError("Ferrite rejected the identity query")
            return answer[3:]
        if len(buf) > 512:
            raise ValueError("Unexpected serial stream")
    raise ValueError("Invalid serial frames" if damaged else "No matching Ferrite response")


def field(data):
    if not data or data[0] >= len(data):
        raise ValueError("Truncated Ferrite response")
    stop = 1 + data[0]
    return data[1:stop], data[stop:]


def identify(port, expected):
    seq = secrets.randbelow(253)+1
    hello = query(port, 1, seq)
    if len(hello) < 4 or hello[0] != 1:
        raise ValueError("Unexpected Ferrite protocol")
    if not hello[2]:
        raise ValueError("Radio locked. Unlock locally and retry")
    version, flags = field(hello[3:])
    if not version or not flags:
        raise ValueError("Missing firmware identification")
    reported, info = field(query(port, 2, seq+1))
    if reported != version or len(info) < 9:
        raise ValueError("Inconsistent HELLO and INFO")
    _, tail = field(info[8:])  # Skip the private callsign.
    if len(tail) < 13 or tail[0] != flags[0]:
        raise ValueError("Missing UID or inconsistent firmware build")
    actual = tail[1:13]
    if actual in (bytes(12), b"\xff"*12):
        raise ValueError("No usable radio UID")
    return hmac.compare_digest(actual, expected)


def live_identity():
    import serial
    if not sys.stdin.isatty():
        raise ValueError("Use interactive PowerShell to enter the private ID")
    expected = expected_uid(getpass.getpass("Ferrite About unique ID (hidden): "))
    port = serial.Serial(port=None, baudrate=115200, timeout=0.05, write_timeout=1,
                         rtscts=False, dsrdtr=False, xonxoff=False)
    port.dtr = port.rts = False
    port.port = "COM15"
    port.open()
    try:
        return identify(port, expected)
    finally:
        port.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--btf", type=Path)
    options = parser.add_mutually_exclusive_group()
    options.add_argument("--identify", action="store_true",
                         help="Normal Ferrite mode only. Compare INFO with the device About ID.")
    options.add_argument("--check-port", action="store_true",
                        help="Briefly open COM15 for reading. Drivers may toggle control lines.")
    args = parser.parse_args()
    result = dict(package_match=False, local_port="not opened", device_identity_verified=False,
                  identity_status="not_checked",
                  physical_startup="NOT TESTED", flash_authorized=False, installation="BLOCKED")
    try:
        verify_file(args.btf or find_package())
        result["package_match"] = True
        if args.check_port or args.identify:
            if os.name != "nt":
                raise ValueError("Use native Windows Python on the computer with COM15")
            from serial.tools.list_ports import comports
            require_adapter(comports())
            result["local_port"] = "open or close not verified"
            if args.identify:
                result["identity_status"] = "unconfirmed"
                matched = live_identity()
                result["local_port"] = "COM15 Ferrite Link closed"
                result["identity_status"] = "uid_match" if matched else "uid_mismatch"
                result["device_identity_verified"] = matched
                if not matched:
                    raise ValueError("Radio UID differs from the entered About ID")
            else:
                probe(windows_api())
                result["local_port"] = "COM15 CH340 opened read-only and closed"
    except (OSError, ImportError, ValueError, EOFError) as exc:
        if isinstance(exc, OSError):
            result["error"] = "Windows error " + str(getattr(exc, "winerror", exc.errno))
        else:
            result["error"] = str(exc)
    print(json.dumps(result, indent=2))
    return int("error" in result)


if __name__ == "__main__":
    sys.exit(main())
