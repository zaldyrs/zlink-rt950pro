"""Run the pinned CEC Hub template and application in the bundled emulator only."""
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



def check_screen(image, name):
    # A 16-row app canvas used to truncate every band despite successful key logs.
    rgb = image.convert("RGB")
    if rgb.size != (240, 320):
        raise ValueError(f"{name}: unexpected screen size")
    def background(x, y, expected):
        if any(abs(a-b) > 8 for a, b in zip(rgb.getpixel((x, y)), expected)):
            raise ValueError(f"{name}: wrong background at {x},{y}")
    def ink(box):
        if max(rgb.crop(box).convert("L").getextrema()) < 110:
            raise ValueError(f"{name}: missing text or icon at {box}")
    base = (3, 12, 23)
    background(18, 66, (34, 225, 193))
    ink((40, 34, 200, 58))
    if name == "home":
        for i in range(6):
            x, y = 80*(i%3), 72+76*(i//3)
            background(x+8, y+68, (34, 225, 193) if i == 0 else (15, 36, 57))
            # Check contrast against the selected or unselected tile.
            for top, bottom in [(8, 43), (43, 68)]:
                lo, hi = rgb.crop((x+4, y+top, x+76, y+bottom)).convert("L").getextrema()
                if hi-lo < 80:
                    raise ValueError(f"{name}: tile {i} missing graphic or label")
        ink((20, 296, 220, 320))
    else:
        for y in (94, 142, 166, 214, 262, 286, 310):
            background(10, y, base)
        ink((30, 72, 210, 96))
        ink((12, 120, 228, 144))
        ink((20, 288, 220, 312))


def main():
    env = os.environ.copy()
    env.update(PATH=os.pathsep.join(map(str, [PY.parent, MAKE, ARM, env["PATH"]])),
               TOOLCHAIN=ARM.as_posix(), DOCK_EMU=str(SDK / "emulator/Rt950Cli.exe"),
               DOCK_FIRMWARE=str(FW), PYTHONIOENCODING="utf-8")
    with (TOOLS / "hub-c36-validation.log").open("w", encoding="utf-8") as log:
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
            import tempfile
            import struct
            from PIL import Image, ImageChops
            hub = Path(__file__).resolve().parent / "hub_c36"
            fixture = hub.parent / "hub_c36_fixture"
            stable = TOOLS / "stable/zlinkhub-0.3.5.cpk"
            old = hub.parent / "hub_c35/build/zlinkhub.cpk"
            expected = "545f5efa38f21a3f72e7aa63d26af7fc7b1f6eb83347d8fdf144d5a53b5e7958"
            if any(hashlib.sha256(x.read_bytes()).hexdigest() != expected for x in (stable, old)):
                raise RuntimeError("C3.5 rollback artifact differs; stop")
            release = TOOLS / "dock19-emulator/CECRT950ProBase.BTF"
            if hashlib.sha256(release.read_bytes()).hexdigest() != "6de79b05992c238f09c42c1ecc225ef3e8d4c68cf58c2098c6a61dd354f78d2a":
                raise RuntimeError("Unexpected Dock 1.9 firmware")
            with tempfile.TemporaryDirectory(dir=TOOLS) as tmp:
                template = Path(tmp) / "template"
                run(PY, "-I", "sdk/tools/newpkg.py", template, "Z-Link Hub", "--kind", "app")
                for folder in (template, hub, fixture):
                    start = time.time_ns()
                    output = run(MAKE / "make.exe", "-B", "-C", folder, "all")
                    if "warning:" in output.lower():
                        raise RuntimeError("Compiler warning requires review")
                    if folder in (hub, fixture) and "apptop.ld" not in output:
                        raise RuntimeError("Hub must use the SDK 76-row canvas linker script")
                    package = folder / ("build/zlc3fixture.cpk" if folder == fixture else "build/zlinkhub.cpk")
                    data = package.read_bytes()
                    info = run(PY, "-I", "sdk/tools/mkcpk.py", "--info", package)
                    if (package.stat().st_mtime_ns < start or "CRC ok" not in info or
                            struct.unpack_from("<I", data, 8)[0] != len(data) or
                            struct.unpack_from("<HHI", data, 124) != (0, 0, 8 if folder in (hub, fixture) else 0)):
                        raise RuntimeError("Package freshness, length, CRC, storage or permission check failed")
                    report("SHA256 " + hashlib.sha256(data).hexdigest())
                    result = run(PY, "-I", "sdk/tools/docktest.py", folder / "test.json")
                    if not result.endswith("== ALL PASSED"):
                        raise RuntimeError("Missing emulator success marker")
                    if folder != template:
                        env["DOCK_FIRMWARE"] = str(release)
                        try:
                            result = run(PY, "-I", "sdk/tools/docktest.py", folder / "test.json")
                            if not result.endswith("== ALL PASSED"):
                                raise RuntimeError("Missing Dock 1.9 emulator success marker")
                        finally:
                            env["DOCK_FIRMWARE"] = str(FW)
                    if folder == hub:
                        for name in ["home"] + [f"page{i}" for i in range(6)]:
                            shot = hub / "build/shots" / (name + ".png")
                            if shot.stat().st_mtime_ns < start:
                                raise RuntimeError(f"Stale screenshot {shot}")
                            with Image.open(shot) as image:
                                if image.size != (240, 320):
                                    raise RuntimeError(f"Unexpected size {shot}")
                                image.verify()
                            with Image.open(shot) as image:
                                check_screen(image, name)
                            report(str(shot))
                    names = (["radar_empty", "observer"] if folder == hub else
                             ["radar", "radar_moving", "radar_sat11", "course_up", "north_up", "radar_close", "radar_zoom", "radar_no_reference", "radar_fallback", "observer", "detail", "invalid", "list_restored"] if folder == fixture else [])
                    for name in names:
                        shot = folder / "build/shots" / (name + ".png")
                        if shot.stat().st_mtime_ns < start:
                            raise RuntimeError(f"Stale screenshot {shot}")
                        with Image.open(shot) as im:
                            if im.size != (240, 320): raise RuntimeError(f"Unexpected size {shot}")
                            im.verify()
                        with Image.open(shot) as im:
                            rgb=im.convert("RGB")
                            if name=="radar":
                                # SDK circle stroke is inset by one pixel (observed x42/x198),
                                # while the filled radius reaches x41/x199. Verify the ring
                                # palette on both edges and across three adjacent scanlines.
                                for center in (41,199):
                                    for y in (155,156,157):
                                        if not any(all(abs(a-b)<=8 for a,b in zip(rgb.getpixel((x,y)),(118,145,157)))
                                                   for x in range(center-2,center+3)):
                                            raise RuntimeError("Expanded radar rim missing")
                            if name in ("radar","radar_moving","radar_sat11","course_up","north_up"):
                                for x,y in ((2,22),(2,254),(2,315)):
                                    if any(abs(a-b)>8 for a,b in zip(rgb.getpixel((x,y)),(24,42,54))):
                                        raise RuntimeError("Navigation panel palette mismatch")
                                if not any(rr>190 and gg>100 and bb<130 for rr,gg,bb in rgb.crop((121,270,240,294)).getdata()):
                                    raise RuntimeError("Amber selected bearing missing")
                                for bounds in ((0,270,119,294),(121,270,240,294)):
                                    if max(rgb.crop(bounds).convert("L").getextrema())<110:
                                        raise RuntimeError("Large navigation field missing")
                            if name=="list_restored":
                                if max(rgb.crop((40,34,200,58)).convert("L").getextrema())<110:
                                    raise RuntimeError("Title not restored after radar")
                        report(str(shot))
                    if folder == fixture:
                        # Navigation code is unchanged; compare the actual prior fixture image when available.
                        baseline = hub.parent / "hub_c35_fixture/build/shots/radar.png"
                        if baseline.is_file():
                            with Image.open(baseline) as old_image, Image.open(folder / "build/shots/radar.png") as new_image:
                                if ImageChops.difference(old_image.convert("RGB").crop((0,20,240,320)),new_image.convert("RGB").crop((0,20,240,320))).getbbox():
                                    raise RuntimeError("Navigation display changed unexpectedly")
                        with Image.open(folder / "build/shots/radar.png") as a, Image.open(folder / "build/shots/radar_sat11.png") as b:
                            a,b=a.convert("RGB"),b.convert("RGB")
                            if not ImageChops.difference(a.crop((120,20,240,35)),b.crop((120,20,240,35))).getbbox():
                                raise RuntimeError("Satellite count did not visibly change")
                            if ImageChops.difference(a.crop((0,60,240,320)),b.crop((0,60,240,320))).getbbox():
                                raise RuntimeError("Satellite-only change should not redraw navigation data")
            # Confirm actual candidate upgrade and rollback against the archived C3.5 package.
            env["DOCK_FIRMWARE"] = str(release)
            result = run(PY, "-I", "sdk/tools/docktest.py", hub.parent / "test_c36_update.json")
            if not result.endswith("== ALL PASSED"):
                raise RuntimeError("C3 update/rollback not verified")
            report("PASS - C3.6 production and emulator-only fixture checks completed. Review screenshots; no physical install.")
        except Exception as error:
            report(f"STOP - {error}")
            return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
