"""Export only the exact reviewed, invalid-tag Alpha 01 for offline inspection."""
import json
import sys
from pathlib import Path

from alpha01 import audit, digest, extract_guarded, package
from startup_preflight import compare

NAME = "ZLink-RT950Pro-Alpha01-OFFLINE-DO-NOT-FLASH.btf"
PIN = "c0785c5f719ac41c3cab5a7bc2fa631e1b93eb41eddf816cbf0967b352bbb4bf"


def check_bytes(data):
    if len(data) != 23552 or any(data[1024:2048]):
        raise ValueError("invalid guarded BTF layout")
    # The second guard follows the inserted 1 KiB key block.
    for offset in (0x3e0, 0xbe0):
        if any(data[offset:offset+12]):
            raise ValueError("model guard changed")
    if digest(data) != PIN:
        raise ValueError("guarded Alpha 01 digest mismatch")


def export(elf, sha, folder):
    evidence = audit(elf, sha)
    compare(evidence)
    data = package(extract_guarded(elf.read_bytes()))
    check_bytes(data)
    if evidence["btf_sha256"] != PIN or evidence["source_commit"] != sha:
        raise ValueError("audit mismatch")
    folder.mkdir(exist_ok=False)
    target = folder / NAME
    target.write_bytes(data)
    check_bytes(target.read_bytes())
    (folder / "SHA256SUMS").write_text(f"{PIN}  {NAME}\n", encoding="ascii")
    (folder / "alpha01.json").write_text(json.dumps(evidence, indent=2)+"\n")
    (folder / "README.txt").write_text(
        "Z-Link OS Diagnostic Alpha 01 | RT-950 Pro\n"
        "OFFLINE INSPECTION ONLY. DO NOT FLASH.\n"
        "Both model tags are intentionally invalid. No installation authorized.\n"
        "Physical startup NOT TESTED. No radio or recovery data included.\n"
        f"Source commit {sha}\n", encoding="ascii")
    print(f"Verified offline package {NAME} {len(data)} bytes SHA256 {PIN}")


if __name__ == "__main__":
    export(Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3]))
