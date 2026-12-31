"""Run the pinned CEC Hello sample in the bundled emulator only."""
import hashlib
import os
from pathlib import Path
import subprocess
import sys
import time

ROOT = Path(r"C:\workspace")
SDK = ROOT / "CECDockSDK"
TOOLS = ROOT / "cec-tools"
ARM = TOOLS / "arm-gnu-14.2-x64/bin"
MAKE = TOOLS / "make-4.4.1/bin"
PY = TOOLS / "venv/Scripts/python.exe"
FW = SDK / "firmware/CECRT950ProBase.BTF"
PIN = "47115b38ff8354b0116bc1a3c13e701db01a58fe"
BUILD = SDK / "samples/hello/build"


def main():
    env = os.environ.copy()
    env.update(PATH=os.pathsep.join(map(str, [PY.parent, MAKE, ARM, env["PATH"]])),
               TOOLCHAIN=ARM.as_posix(), DOCK_EMU=str(SDK / "emulator/Rt950Cli.exe"),
               DOCK_FIRMWARE=str(FW), PYTHONIOENCODING="utf-8")
    with (TOOLS / "hello-validation.log").open("w", encoding="utf-8") as log:
        def report(line):
            print(line, flush=True)
            print(line, file=log, flush=True)

        def run(*args):
            report(subprocess.list2cmdline(list(map(str, args))))
            result = subprocess.run(args, cwd=SDK, env=env, stdout=subprocess.PIPE,
                                    stderr=subprocess.STDOUT, encoding="utf-8",
                                    errors="replace", timeout=180)
            report(result.stdout.rstrip())
            if result.returncode:
                raise RuntimeError(f"{args[0]} exited {result.returncode}")
            return result.stdout.strip()

        try:
            if run("git", "rev-parse", "HEAD") != PIN or run("git", "status", "--porcelain"):
                raise RuntimeError("Expected a clean pinned SDK checkout")
            if hashlib.sha256(FW.read_bytes()).hexdigest() != "29c95065c3a8567d5326d949f118ccbf2f64ed15b8512fbfbc8c80b270adaf47":
                raise RuntimeError("Unexpected emulator firmware")
            run(PY, "-I", "sdk/tools/checkenv.py")
            start = time.time_ns()
            run(MAKE / "make.exe", "-B", "-C", "samples/hello", "all")
            package = BUILD / "hello.cpk"
            if package.stat().st_mtime_ns < start or not package.stat().st_size:
                raise RuntimeError("Missing fresh Hello package")
            report("Hello SHA256 " + hashlib.sha256(package.read_bytes()).hexdigest())
            result = run(PY, "-I", "sdk/tools/docktest.py", "samples/hello/test.json")
            if not result.endswith("== ALL PASSED"):
                raise RuntimeError("Vendor test success marker missing")
            from PIL import Image
            for name in ("hello", "counter", "textin", "launcher"):
                shot = BUILD / "shots" / (name + ".png")
                if shot.stat().st_mtime_ns < start:
                    raise RuntimeError(f"Stale screenshot {shot}")
                with Image.open(shot) as image:
                    image.verify()
                report(str(shot))
            report("PASS - Hello emulator checks completed. Screenshots ready for review.")
        except Exception as error:
            report(f"STOP - {error}")
            return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
