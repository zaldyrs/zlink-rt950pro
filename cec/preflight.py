"""Offline CEC provenance check. No serial, device, firmware or backup writes."""
import argparse
import hashlib
import json
import shutil
import subprocess
from pathlib import Path

BASELINE = json.loads(Path(__file__).with_name("baseline.json").read_text(encoding="utf-8"))


def verify_asset(path, asset):
    if not path.is_file():
        return "MISSING"
    if path.stat().st_size != asset["size"]:
        return "SIZE_MISMATCH"
    with path.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    return "MATCH" if digest == asset["sha256"] else "HASH_MISMATCH"


def sdk_status(path):
    if not path or not (path / "sdk" / "tools" / "checkenv.py").is_file():
        return "MISSING"
    if not shutil.which("git"):
        return "UNVERIFIED"
    result = subprocess.run(["git", "-C", str(path), "rev-parse", "HEAD"],
                            text=True, capture_output=True, check=False)
    if result.returncode or result.stdout.strip() != BASELINE["sdk_commit"]:
        return "UNVERIFIED"
    result = subprocess.run(["git", "-C", str(path), "status", "--porcelain",
                             "--untracked-files=no"], text=True, capture_output=True, check=False)
    return "PINNED_CLEAN_TRACKED" if not result.returncode and not result.stdout.strip() else "UNVERIFIED"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--manager-zip", type=Path, required=True)
    parser.add_argument("--manager-dir", type=Path, required=True)
    parser.add_argument("--sdk", type=Path)
    args = parser.parse_args()
    statuses = {}
    for asset in BASELINE["assets"]:
        file = args.manager_zip if asset["location"] == "manager_zip" else args.manager_dir / "firmware" / asset["name"]
        statuses[asset["name"]] = verify_asset(file, asset)
    sdk = sdk_status(args.sdk)
    # PATH alone is preliminary: vendor checkenv is authoritative for toolchain.
    tools = {name: bool(shutil.which(name)) for name in ("python", "make", "arm-none-eabi-gcc", "dotnet")}
    result = {"assets": statuses, "sdk": sdk, "tools_on_path": tools,
              "asset_match": all(v == "MATCH" for v in statuses.values()),
              "upstream_sample_test_passed": False, "flash_authorized": False,
              "tx_authorized": False, "gate_c0": "BLOCKED_PENDING_VENDOR_CHECKENV_AND_SAMPLE"}
    print(json.dumps(result, indent=2))
    return 0 if result["asset_match"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
