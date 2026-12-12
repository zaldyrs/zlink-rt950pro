"""Local Windows Alpha 01 check. No firmware commands, data transfer or networking."""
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


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--btf", type=Path)
    parser.add_argument("--check-port", action="store_true",
                        help="Briefly open COM15 for reading. Drivers may toggle control lines.")
    args = parser.parse_args()
    result = dict(package_match=False, local_port="not opened", device_identity_verified=False,
                  physical_startup="NOT TESTED", flash_authorized=False, installation="BLOCKED")
    try:
        verify_file(args.btf or find_package())
        result["package_match"] = True
        if args.check_port:
            if os.name != "nt":
                raise ValueError("Use native Windows Python on the computer with COM15")
            from serial.tools.list_ports import comports
            require_adapter(comports())
            result["local_port"] = "open or close not verified"
            probe(windows_api())
            result["local_port"] = "COM15 CH340 opened read-only and closed"
    except (OSError, ImportError, ValueError) as exc:
        if isinstance(exc, OSError):
            result["error"] = "Windows error " + str(getattr(exc, "winerror", exc.errno))
        else:
            result["error"] = str(exc)
    print(json.dumps(result, indent=2))
    return int("error" in result)


if __name__ == "__main__":
    sys.exit(main())
