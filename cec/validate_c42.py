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
    if name in ("home", "home_restored"):
        focus = 0 if name == "home" else 3
        background(120, 21, base)
        for i in range(6):
            x, y = 120*(i%2), 24+84*(i//2)
            background(x+10,y+5,(24,65,78) if i==focus else (15,36,57))
            for top,bottom in [(5,49),(49,73)]:
                lo,hi=rgb.crop((x+8,y+top,x+112,y+bottom)).convert("L").getextrema()
                if hi-lo<60:
                    raise ValueError(f"{name}: tile {i} missing graphic or label")
            # S20 is the font's nominal size, not the ink height. Actual S20
            # labels have 11-14 bright rows and 131-229 bright pixels in the
            # inspected Dock 1.9 screenshot; the previous S14 had 8-10 rows.
            crop=rgb.crop((x+8,y+49,x+112,y+73)).convert("L")
            bright=[sum(pixel>170 for pixel in crop.crop((0,yy,crop.width,yy+1)).get_flattened_data())
                    for yy in range(crop.height)]
            if sum(count>0 for count in bright)<11 or sum(bright)<100:
                raise ValueError(f"{name}: tile {i} label too small")
        ink((20,272,220,320))
    else:
        background(18,66,(34,225,193))
        ink((40,34,200,58))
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
    with (TOOLS / "hub-c42-validation.log").open("w", encoding="utf-8") as log:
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
            hub = Path(__file__).resolve().parent / "hub_c42"
            fixture = hub.parent / "hub_c42_fixture"
            stable = TOOLS / "stable/zlinkhub-0.3.10.cpk"
            old = hub.parent / "hub_c310/build/zlinkhub.cpk"
            expected = "abb60b43054c543e51fb81a61c10b65f4cb981fca7887e9680d9e6c5ae39f39c"
            if any(hashlib.sha256(x.read_bytes()).hexdigest() != expected for x in (stable, old)):
                raise RuntimeError("C3.10 rollback artifact differs; stop")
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
                            struct.unpack_from("<HHI", data, 124) != (0, 0, 11 if folder == hub else 8 if folder == fixture else 0)):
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
                        for name in ["home", "home_restored"] + [f"page{i}" for i in range(6)]:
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
                    names = (["radar_empty", "observer", "aprs_menu"] if folder == hub else
                             ["radar", "radar_moving", "radar_sat11", "course_up", "north_up", "radar_close", "radar_zoom", "radar_no_reference", "radar_fallback", "observer", "detail", "message2", "invalid", "list_restored", "radar_empty_live", "radar_first_station", "aprs_menu", "inbox", "inbox_detail", "beacon_setup", "confirm_beacon", "ticker_scroll", "mode_a", "mode_b", "mode_c", "mode_d"] if folder == fixture else [])
                    for name in names:
                        shot = folder / "build/shots" / (name + ".png")
                        if shot.stat().st_mtime_ns < start:
                            raise RuntimeError(f"Stale screenshot {shot}")
                        with Image.open(shot) as im:
                            if im.size != (240, 320): raise RuntimeError(f"Unexpected size {shot}")
                            im.verify()
                        with Image.open(shot) as im:
                            rgb=im.convert("RGB")
                            if name in ("aprs_menu","inbox","inbox_detail","beacon_setup","confirm_beacon"):
                                for box in ((4,20,236,55),(4,56,236,118),(4,286,236,320)):
                                    if max(rgb.crop(box).convert("L").getextrema())<110:
                                        raise RuntimeError("APRS page is missing readable title, content or footer")
                            if name in ("radar","radar_empty","radar_no_reference","mode_a","mode_b","mode_c","mode_d"):
                                for box in ((3,61,70,73),(3,73,70,85),(170,61,237,73),(170,73,237,85)):
                                    lo,hi=rgb.crop(box).convert("L").getextrema()
                                    if hi-lo<55:
                                        raise RuntimeError("Navigation shortcut text missing")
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
                                if not any(rr>190 and gg>100 and bb<130 for rr,gg,bb in rgb.crop((121,270,240,294)).get_flattened_data()):
                                    raise RuntimeError("Amber selected bearing missing")
                                for bounds in ((0,270,119,294),(121,270,240,294)):
                                    if max(rgb.crop(bounds).convert("L").getextrema())<110:
                                        raise RuntimeError("Large navigation field missing")
                            if name=="list_restored":
                                if max(rgb.crop((40,34,200,58)).convert("L").getextrema())<110:
                                    raise RuntimeError("Title not restored after radar")
                        report(str(shot))
                    if folder == fixture:
                        # Check actual compact marker geometry at the known fixture coordinates.
                        # The amber dashed line approaches diagonally; it cannot affect the
                        # center row of the selected disk outside its radius.
                        with Image.open(folder / "build/shots/radar.png") as im:
                            rgb=im.convert("RGB")
                            selected=(255,195,82)
                            normal=(123,182,222)
                            if [rgb.getpixel((164+x,112))==selected for x in range(-6,7)] != [abs(x)<=3 for x in range(-6,7)]:
                                raise RuntimeError("Selected station marker is not 7 pixels wide")
                            for cx,cy in ((120,112),(164,156),(120,200),(76,156)):
                                for dy in range(-3,4):
                                    for dx in range(-3,4):
                                        if (rgb.getpixel((cx+dx,cy+dy))==normal) != (dx*dx+dy*dy<=4):
                                            raise RuntimeError("Other station marker is not a 5-pixel disk")
                            # C3.6 and C3.9 must differ only around the old received-station
                            # markers in this fixture, not the compass, arrow, labels or fields.
                            baseline=hub.parent / "hub_c36_fixture/build/shots/radar.png"
                            if baseline.is_file():
                                with Image.open(baseline) as old_im:
                                    diff=ImageChops.difference(old_im.convert("RGB"),rgb)
                                    for cx,cy,r in ((164,112,6),(120,112,3),(164,156,3),(120,200,3),(76,156,3),(120,156,3)):
                                        diff.paste((0,0,0),(cx-r,cy-r,cx+r+1,cy+r+1))
                                    for box in ((0,60,70,86),(170,60,240,86)):
                                        diff.paste((0,0,0),box)
                                    remaining=diff.crop((0,60,240,252)).getbbox()
                                    if remaining:
                                        x0,y0,x1,y1=remaining
                                        raise RuntimeError(f"Unexpected change outside station markers and shortcut areas: {(x0,y0+60,x1,y1+60)}")
                            report("PASS - compact station marker geometry (7/5 pixels)")
                            prior=hub.parent / "hub_c310_fixture/build/shots/radar.png"
                            if prior.is_file():
                                with Image.open(prior) as old_img:
                                    diff=ImageChops.difference(old_img.convert("RGB"),rgb)
                                    for box in ((0,60,70,86),(170,60,240,86)):
                                        diff.paste((0,0,0),box)
                                    if diff.crop((0,60,240,252)).getbbox():
                                        raise RuntimeError("C4.2 A must preserve the installed radar plot")
                        with Image.open(folder / "build/shots/detail.png") as a, Image.open(folder / "build/shots/message2.png") as b:
                            a,b=a.convert("RGB"),b.convert("RGB")
                            for box in ((0,20,240,68),(0,68,240,148),(0,148,240,220),(0,220,240,292),(0,296,240,320)):
                                if max(a.crop(box).convert("L").getextrema())<110:
                                    raise RuntimeError("Single detail screen missing a required section")
                            if ImageChops.difference(a.crop((0,20,240,220)),b.crop((0,20,240,220))).getbbox():
                                raise RuntimeError("Changing received message altered other station details")
                            if not ImageChops.difference(a.crop((0,220,240,292)),b.crop((0,220,240,292))).getbbox():
                                raise RuntimeError("Message selection did not update single detail screen")
                        report("PASS - single-page detail and message update")
                        with Image.open(folder / "build/shots/radar_empty_live.png") as a, Image.open(folder / "build/shots/radar_first_station.png") as b:
                            a,b=a.convert("RGB"),b.convert("RGB")
                            if not ImageChops.difference(a.crop((0,60,240,320)),b.crop((0,60,240,320))).getbbox():
                                raise RuntimeError("Station arrival did not update live empty radar")
                        report("PASS - empty navigation remains live and updates on first station")
                        shots=folder/"build/shots"
                        with Image.open(shots/"radar.png") as a, Image.open(shots/"ticker_scroll.png") as b:
                            a,b=a.convert("RGB"),b.convert("RGB")
                            if ImageChops.difference(a.crop((0,20,240,300)),b.crop((0,20,240,300))).getbbox():
                                raise RuntimeError("Ticker animation changed navigation area")
                            if not ImageChops.difference(a.crop((0,300,240,320)),b.crop((0,300,240,320))).getbbox():
                                raise RuntimeError("Nearest ticker did not scroll")
                        with Image.open(shots/"mode_a.png") as a, Image.open(shots/"mode_b.png") as b, Image.open(shots/"mode_c.png") as c, Image.open(shots/"mode_d.png") as d:
                            a,b,c,d=[i.convert("RGB") for i in (a,b,c,d)]
                            if not ImageChops.difference(a.crop((0,60,240,252)),b.crop((0,60,240,252))).getbbox():
                                raise RuntimeError("Direct arrow mode identical to radar")
                            if min(c.getpixel((1,70)))<180 or max(a.getpixel((1,70)))>100:
                                raise RuntimeError("Daylight palette missing")
                            if not ImageChops.difference(a.crop((120,252,240,300)),d.crop((120,252,240,300))).getbbox():
                                raise RuntimeError("Vehicle speed field missing")
                        report("PASS - four modes and independent nearest ticker")

                        with Image.open(folder / "build/shots/radar.png") as a, Image.open(folder / "build/shots/radar_sat11.png") as b:
                            a,b=a.convert("RGB"),b.convert("RGB")
                            if not ImageChops.difference(a.crop((120,20,240,35)),b.crop((120,20,240,35))).getbbox():
                                raise RuntimeError("Satellite count did not visibly change")
                            if ImageChops.difference(a.crop((0,60,240,300)),b.crop((0,60,240,300))).getbbox():
                                raise RuntimeError("Satellite-only change should not redraw navigation data")
            # Confirm actual candidate upgrade and rollback against the archived C3.9 package.
            env["DOCK_FIRMWARE"] = str(release)
            result = run(PY, "-I", "sdk/tools/docktest.py", hub.parent / "test_c42_update.json")
            if not result.endswith("== ALL PASSED"):
                raise RuntimeError("C3 update/rollback not verified")
            report("PASS - C4.2 production and emulator-only fixture checks completed. Review screenshots; no physical install.")
        except Exception as error:
            report(f"STOP - {error}")
            return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
