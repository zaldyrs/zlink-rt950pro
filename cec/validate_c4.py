"""C4.0 through C4.2 emulator-only validation. No connected radio access."""
from pathlib import Path
import subprocess
import sys
root=Path(__file__).resolve().parent
for version in ("40","41","42"):
    print(f"=== C4.{version[-1]} ===",flush=True)
    rc=subprocess.call([sys.executable,"-I",str(root/f"validate_c{version}.py")])
    if rc:
        print(f"STOP - C4.{version[-1]} validation not passed",flush=True)
        sys.exit(rc)
print("PASS - all C4 stages; no physical install or TX",flush=True)
