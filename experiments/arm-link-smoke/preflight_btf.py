"""Read-only zero-key BTF preflight, using supplied decoded bytes.

No output file, uploader, serial access or authorization. The reference BTF
key block is not part of the MCU image. Nonzero keys are unsupported here.
"""
import hashlib
from preflight_decoded import BLOCK, LIMIT, inspect

def inspect_btf(package, decoded, expected_package_sha, expected_decoded_sha):
    if not isinstance(package, bytes) or not isinstance(decoded, bytes):
        raise ValueError("bytes required")
    if not 4*BLOCK <= len(package) <= LIMIT+BLOCK or len(package)%BLOCK:
        raise ValueError("invalid BTF extent")
    if hashlib.sha256(package).hexdigest() != expected_package_sha:
        raise ValueError("package SHA256 mismatch")
    if package[BLOCK:2*BLOCK] != bytes(BLOCK):
        raise ValueError("only canonical zero-key block supported")
    transferred=package[:BLOCK]+package[2*BLOCK:]
    report=inspect(decoded,transferred,expected_decoded_sha)
    report["btf_sha256"]=expected_package_sha
    report["btf_file_blocks"]=len(package)//BLOCK
    report["key_block_not_written_to_mcu"]=True
    return report
