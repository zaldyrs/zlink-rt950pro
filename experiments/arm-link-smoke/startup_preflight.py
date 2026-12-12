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

def check_startup(image):
    if len(image) < 0x880 or struct.unpack_from("<II", image) != (0x20018000, 0x08003801):
        raise ValueError("unexpected initial MSP or reset vector")
    if image[0x800:0x802] != b"\x72\xb6" or image[0x87c:0x880] != b"\xfe\xe7"*2:
        raise ValueError("interrupt mask or stop loops changed")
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
        if vectors[i] != (0 if i in (7, 8, 9, 10, 13) else 0x080038f7):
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
