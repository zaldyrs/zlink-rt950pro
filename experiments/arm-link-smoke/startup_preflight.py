"""Offline comparison with the reviewed Alpha 01. No device interface."""
import json
import struct
from pathlib import Path

BASELINE = Path(__file__).resolve().parents[2] / "docs/ALPHA01_EVIDENCE.json"
FIELDS = (
    "sha256", "transfer_sha256", "btf_sha256", "bytes", "padded_bytes",
    "btf_bytes", "application_start", "protected_marker_start",
    "reference_erase_end_exclusive", "padded_end_exclusive", "hypothetical_blocks",
)
# Offset of each Thumb LDR literal, destination register and expected value.
LITERALS = ((0x828, 0, 0x20018000), (0x82e, 0, 0xe000ed08),
            (0x830, 1, 0x08003000), (0x840, 0, 0xe000ed88))

def check_startup(image, *, cable=False):
    stop = 0x880 if cable else 0x87c
    fault = 0x080038fb if cable else 0x080038f7
    if len(image) < 0x880 or struct.unpack_from("<II", image) != (0x20018000, 0x08003801):
        raise ValueError("unexpected initial MSP or reset vector")
    if image[0x800:0x802] != b"\x72\xb6" or image[stop:stop+4] != b"\xfe\xe7"*2:
        raise ValueError("interrupt mask or stop loops changed")
    if cable:
        check_cable_handoff(image)
    for offset, reg, expected in LITERALS:
        op, = struct.unpack_from("<H", image, offset)
        if op >> 8 != 0x48 + reg:
            raise ValueError("unexpected Thumb literal load")
        pool = ((offset + 4) & ~3) + 4 * (op & 255)
        if pool+4 > len(image) or struct.unpack_from("<I", image, pool)[0] != expected:
            raise ValueError(f"wrong reset literal at {offset:#x}")
    # All non-reserved exceptions and reference IRQs share the fault stop.
    vectors = struct.unpack_from("<112I", image)
    for i in range(2, 112):
        if vectors[i] != (0 if i in (7, 8, 9, 10, 13) else fault):
            raise ValueError(f"unexpected vector {i}")

def compare(result):
    baseline = json.loads(BASELINE.read_text())
    for key in FIELDS:
        if result.get(key) != baseline[key]:
            raise ValueError("Alpha 01 baseline changed, review required: " + key)
    if (result.get("flash_authorized") is not False or result.get("offline_only") is not True
        or result.get("invalid_tags_preserved") is not True or result.get("release") != "NO-GO"
        or result.get("physical_startup") != "NOT TESTED"):
        raise ValueError("guarded state required")
    return {"reviewed_commit": baseline["source_commit"], "image_matches": True,
            "installation_blocked": True, "hardware_verified": False}


def check_cable_handoff(image):
    # Reviewed Thumb encodings from the USB ELF. A literal alone does not
    # establish that reset installs MSP or writes VTOR with barriers.
    for offset, expected in (
        (0x81e, "002080f31488bff36f8f"),  # CONTROL = 0, ISB
        (0x82a, "80f30888"),              # MSR MSP, r0
        (0x832, "0160bff34f8fbff36f8f"),  # STR r1,[r0], DSB, ISB
        (0x8fa, "72b6"),                  # fault entry CPSID i
    ):
        encoded = bytes.fromhex(expected)
        if image[offset:offset+len(encoded)] != encoded:
            raise ValueError(f"changed USB handoff at {offset:#x}")
