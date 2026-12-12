"""Offline decoded-image and transfer extent checks; no uploader or BTF packer.

This validates supplied bytes, not hardware safety or authorization.
Reference application/marker bounds; 1 KiB blocks and 2 KiB erase pages.
No stock-restore padding is accepted.
"""
import hashlib
import struct

BASE, MARKER, RAM_TOP = 0x08003000, 0x080F0000, 0x20018000
LIMIT = MARKER - BASE
BLOCK, PAGE = 1024, 2048
TAG = b"RT-950      "
# The reference layout reserves 96 external vectors. Actual wiring is unverified.
REFERENCE_IRQS = range(16, 112)
CORE_REQUIRED = (2, 3, 4, 5, 6, 11, 12, 14, 15)
CORE_RESERVED = (7, 8, 9, 10, 13)


def reference_erase_end(transfer_bytes):
    """Exclusive end under the reference page-erase model."""
    if type(transfer_bytes) is not int or not 0 < transfer_bytes <= LIMIT or transfer_bytes % BLOCK:
        raise ValueError("invalid transfer extent")
    end = BASE + ((transfer_bytes + PAGE - 1) // PAGE) * PAGE
    if BASE % PAGE or end > MARKER:
        raise ValueError("erase extent overlaps protected region")
    return end

def inspect(decoded, transferred, expected_sha256):
    def require(ok, reason):
        if not ok:
            raise ValueError(reason)
    require(isinstance(decoded, bytes) and isinstance(transferred, bytes), "bytes required")
    require(0x802 <= len(decoded) <= LIMIT, "decoded image size outside reference range")
    require(hashlib.sha256(decoded).hexdigest() == expected_sha256, "decoded SHA256 mismatch")
    sp, reset = struct.unpack_from("<II", decoded)
    require(0x20000000 < sp <= RAM_TOP and sp % 8 == 0, "invalid stack")
    def valid_handler(value):
        # ARMv7-M ARM A5.1. A wide entry cannot borrow transfer padding.
        # This checks instruction extent only, not opcode validity or execution.
        offset = (value & ~1) - BASE
        if not value & 1 or offset < 0x800 or offset + 2 > len(decoded):
            return False
        first = struct.unpack_from("<H", decoded, offset)[0]
        width = 4 if first >> 11 in (0b11101, 0b11110, 0b11111) else 2
        return offset + width <= len(decoded)
    require(valid_handler(reset), "invalid reset vector")
    vectors = struct.unpack_from("<112I", decoded)
    for index in CORE_REQUIRED:
        require(valid_handler(vectors[index]), "invalid core exception vector")
    for index in CORE_RESERVED:
        require(vectors[index] == 0, "reserved core vector is nonzero")
    for index in REFERENCE_IRQS:
        require(valid_handler(vectors[index]), f"invalid external IRQ vector {index-16}")
    padded = (len(decoded) + BLOCK - 1) // BLOCK * BLOCK
    require(len(transferred) == padded, "unexpected transferred size or stock padding")
    require(transferred[:len(decoded)] == decoded and transferred[len(decoded):] == b"\xff" * (padded-len(decoded)), "transferred content mismatch")
    erase_end = reference_erase_end(padded)
    # Run all structural checks even for deliberately untagged link experiments.
    for off in (0x3e0, 0x7e0):
        require(decoded[off:off+12] == TAG, "missing model tag")
    return {"decoded_bytes": len(decoded), "transfer_blocks": padded//BLOCK,
            "transfer_end_exclusive": BASE+padded, "reference_erase_end_exclusive": erase_end,
            "decoded_sha256": expected_sha256,
            "transfer_sha256": hashlib.sha256(transferred).hexdigest(),
            "core_exception_vectors_checked": True, "external_irq_vectors_checked": True,
            "reference_irq_count": len(REFERENCE_IRQS), "device_irq_map_verified": False,
            "handler_execution_verified": False, "flash_authorized": False}
