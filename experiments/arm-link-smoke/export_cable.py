"""Export only the reviewed invalid-tag cable image. No serial access."""
import json
import sys
from pathlib import Path
from alpha01 import BLOCK, digest, extract_guarded, package
from preflight_btf import inspect_btf
from startup_preflight import check_startup
from verify_cable import inspect_cable

NAME = "ZLink-RT950Pro-Alpha01-USB-OFFLINE-DO-NOT-FLASH.btf"
PIN = "786e4a0e8a324d305a02f10a7c5be66095cb29e57d6d69f44371ba6a0162675b"


def check(data):
    if len(data) != 23552 or any(data[BLOCK:2*BLOCK]):
        raise ValueError("wrong extent or key")
    transfer = data[:BLOCK] + data[2*BLOCK:]
    if any(transfer[992:1004]) or any(transfer[2016:2028]):
        raise ValueError("missing guard")
    if transfer[22468:] != b"\xff"*60:
        raise ValueError("bad padding")
    image = transfer[:22468]
    if digest(image) != PIN:
        raise ValueError("unreviewed cable payload")
    check_startup(image, cable=True)
    try:
        inspect_btf(data, image, digest(data), PIN)
    except ValueError as exc:
        if str(exc) != "missing model tag":
            raise
    else:
        raise ValueError("release preflight unexpectedly accepted cable image")
    return digest(transfer)


def export(elf, commit, folder):
    evidence = inspect_cable(elf)
    if (evidence["sha256"] != PIN or evidence["flash_authorized"] is not False
            or evidence["invalid_tags_preserved"] is not True or evidence["offline_only"] is not True):
        raise ValueError("guarded cable build required")
    data = package(extract_guarded(elf.read_bytes()))
    evidence.update(source_commit=commit, btf_bytes=len(data), btf_sha256=digest(data),
                    transfer_sha256=check(data), release="NO-GO", flavor="cable-observe")
    folder.mkdir(exist_ok=False)
    target = folder / NAME
    target.write_bytes(data)
    if check(target.read_bytes()) != evidence["transfer_sha256"]:
        raise ValueError("readback mismatch")
    (folder/"SHA256SUMS").write_text(f"{digest(data)}  {NAME}\n", encoding="ascii")
    (folder/"cable.json").write_text(json.dumps(evidence,indent=2)+"\n")
    (folder/"README.txt").write_text(
        "RT-950 Pro Diagnostic Alpha 01 USB | OFFLINE ONLY | DO NOT FLASH\n"
        "The model tags are intentionally invalid. Physical startup NOT TESTED.\n"
        "No real UART capture. The programming cable observer needs compatible inherited UART4 settings.\n"
        "The included synthetic.bin is a host fixture only. To replay it offline on Windows run\n"
        "py -B capture_cable.py --replay synthetic.bin\n", encoding="ascii")
    print(json.dumps(evidence, sort_keys=True))


if __name__ == "__main__":
    export(Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3]))
