"""Update the exact verified Hub 0.3.10 to the emulator-validated 0.4.2 using the pinned official SDK."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import time
import zlib

SDK = Path(r"C:\workspace\CECDockSDK")
TOOLS = Path(r"C:\workspace\cec-tools")
PIN = "47115b38ff8354b0116bc1a3c13e701db01a58fe"
HUB = Path(__file__).parent / "hub_c42/build/zlinkhub.cpk"
OLD_HASH = "abb60b43054c543e51fb81a61c10b65f4cb981fca7887e9680d9e6c5ae39f39c"
ROLLBACK = TOOLS / "stable/zlinkhub-0.3.10.cpk"
HASH = "34f0abb53909b39bc9109c29d8be19214ca68fa62960bf7113f778362c604bd7"
IDENT = "CECRT950ProBase Dock FT-817 CAT 1.0"
sys.path.insert(0, str(SDK / "sdk/tools"))
import cpkinstall as cpk


def sha(data):
    return hashlib.sha256(data).hexdigest()


def require(ok, why):
    if not ok:
        raise RuntimeError(why)


def verified_package():
    require(subprocess.check_output(["git", "-C", str(SDK), "rev-parse", "HEAD"], text=True).strip() == PIN,
            "SDK pin differs")
    require(not subprocess.check_output(["git", "-C", str(SDK), "status", "--porcelain"], text=True).strip(),
            "SDK checkout is modified")
    data = HUB.read_bytes()
    require(sha(data) == HASH, "Hub hash differs from emulator-tested 0.4.2")
    m = cpk.cpk_meta(data)
    require(m["magic_ok"] and m["size"] == len(data) == 26128
            and m["name"] == "Z-Link Hub" and m["version"] == "0.4.2"
            and m["dock_api"] == 12 and m["kind_code"] == 0 and m["role"] == 0
            and m["perms"] == 11 and m["cfg_bytes"] == m["data_kb"] == 0
            and not m["autostart"] and m["entries"] == 1,
            "Unexpected package metadata")
    crc = zlib.crc32(data[:12] + b"\0"*4 + data[16:]) & 0xffffffff
    require(crc == int.from_bytes(data[12:16], "little"), "CRC mismatch")
    require(sha(ROLLBACK.read_bytes()) == OLD_HASH, "Verified local 0.3.10 rollback package missing or altered")
    return data, m


def inventory(r):
    require(r.ident() == IDENT, "Unexpected device identity")
    s = r.summary()
    require(s["is_dock"] and s["dock"] == 12 and 0 <= s["count"] <= s["max"] <= 64,
            "Unexpected Dock API or package directory")
    packages = r.packages()
    require(len(packages) == s["count"], "Inconsistent directory")
    require(all(p["state"] == "live" and p.get("magic_ok") for p in packages),
            "Damaged or unknown existing package; stop")
    require(len({p["name"].lower() for p in packages}) == len(packages),
            "Duplicate package identities")
    return s, packages


def comparable(packages):
    return sorted((p["name"], p["version"], p["addr"], p["span"], p["size"],
                   p["role"], p["kind_code"], p["perms"]) for p in packages
                  if p["name"].lower() != "z-link hub")


def verify_installed(r, data, before):
    s, packages = inventory(r)
    target = next((p for p in packages if p["name"].lower() == "z-link hub"), None)
    require(target is not None and target["version"] == "0.4.2"
            and target["size"] == len(data) and target["perms"] == 11, "Expected package not found")
    require(sha(r.spi_read(target["addr"], target["size"])) == HASH,
            "Installed package readback differs; do not retry automatically")
    require(comparable(packages) == comparable(before), "Existing package inventory changed")
    print("PASS: exact Hub readback SHA256; prior package inventory preserved.", flush=True)
    return s, packages


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--port", default="COM15")
    ap.add_argument("--backup", type=Path)
    ap.add_argument("--verify-files-only", action="store_true", help="Verify candidate and rollback without radio access")
    a = ap.parse_args()
    data, m = verified_package()
    if a.verify_files_only:
        print("PASS: exact candidate and rollback hashes, metadata and CRC verified; no radio access")
        return 0
    require(a.backup is not None, "--backup is required for physical installation")
    # After official initialization require the verified pre-initialization full backup.
    evidence_dir = TOOLS / "private-backups"
    evidence = json.loads((evidence_dir / "backup-verification.json").read_text(encoding="utf-8-sig"))
    require(evidence.get("manager_identity_match_reported") is True
            and evidence.get("manager_payload_kib") == 4096
            and evidence.get("manager_parts") == 1
            and evidence.get("copied_and_hash_verified") is True,
            "Complete backup verification checkpoint missing")
    require(a.backup.is_file() and a.backup.name == evidence["file"]
            and a.backup.stat().st_size == evidence["bytes"]
            and evidence["bytes"] >= 4 * 1024 * 1024,
            "Expected verified full CEC backup not found")
    expected = evidence["sha256"].lower()
    require(sha(a.backup.read_bytes()) == expected
            and sha((evidence_dir / evidence["file"]).read_bytes()) == expected,
            "Full backup or local copy hash differs")
    import serial.tools.list_ports
    ports = [p for p in serial.tools.list_ports.comports() if p.device == a.port]
    require(len(ports) == 1 and (ports[0].vid, ports[0].pid) == (0x1a86, 0x7523),
            "Expected CH340 programming cable not found")
    report = {"package_sha256": HASH, "backup_sha256": sha(a.backup.read_bytes()),
              "backup_bytes": a.backup.stat().st_size}
    log = TOOLS / ("hub-c42-physical-" + time.strftime("%Y%m%d-%H%M%S") + ".json")
    def save():
        log.write_text(json.dumps(report, indent=2), encoding="utf8")
    r = None
    try:
        r = cpk.Radio(a.port)
        s, before = inventory(r)
        report.update(before_summary=s, before_packages=before, result="preflight")
        save()
        print("Dock API:", s["dock"], "free KiB:", s["free_kb"], "packages:", s["count"])
        print("Installed:", ", ".join(p["name"]+" "+p["version"] for p in before))
        old = next((p for p in before if p["name"].lower() == m["name"].lower()), None)
        require(old is not None, "Expected existing Hub 0.3.10; no new install")
        require({("Basic Skin", "1.29"), ("Voice Recorder", "2.4"), ("CEC Radio", "1.9"), ("APRS", "1.4")}
                <= {(p["name"], p["version"]) for p in before},
                "Expected preserved CEC Dock 1.9 apps not found")
        if old["version"] == "0.4.2":
            verify_installed(r, data, before)
            report["result"] = "already installed; exact readback verified; no write"
            return
        def check_old(pkg):
            require(pkg["version"] == "0.3.10" and pkg["size"] == 18964
                    and pkg["perms"] == 8 and pkg["cfg_bytes"] == pkg["data_kb"] == pkg["role"] == 0
                    and sha(r.spi_read(pkg["addr"], pkg["size"])) == OLD_HASH,
                    "Installed 0.3.10 is not the verified baseline")
        check_old(old)
        require(s["running"] < 0, "Exit any foreground Dock app to the main screen before installing")
        require(s["free_kb"] >= cpk.span_of(m)//1024, "Insufficient free capacity")
        print("Preflight passed. Confirm normal RX, healthy channels/settings, charged radio and normal mode.")
        print("Same-name update replaces only Hub; an interrupted write may leave Hub absent. C3.10 rollback preserved.")
        require(input("New permissions: GPS, radio settings and explicit manual APRS TX. No channel-write permission. Do not transmit, edit APRS settings or remove CEC APRS during initial physical UI/RX test.\nType READY to update only Hub 0.3.10 to 0.4.2: ").strip() == "READY", "Cancelled before write")
        s2, before2 = inventory(r)
        require(s2 == s and comparable(before2) == comparable(before), "Radio state changed; stop")
        old2 = next((p for p in before2 if p["name"].lower() == "z-link hub"), None)
        require(old2 == old, "Hub directory changed")
        check_old(old2)
        report["result"] = "install started; do not retry automatically"
        save()
        print("Installing (radio will restart). Do not unplug.", flush=True)
        result = r.install(data, progress=lambda done,total: print(min(done,total), "/", total, flush=True))
        report["installer"] = result
        save()
        require(result["replaced"] and result["span"] == cpk.span_of(m), "Unexpected update result; stop")
        r.s.close()
        r = None
        time.sleep(8)
        r = cpk.Radio(a.port)
        after, packages = verify_installed(r, data, before)
        require(after["count"] == s["count"], "Unexpected package count after update")
        report.update(after_summary=after, after_packages=packages,
                      result="installation and readback PASS; physical UI pending")
        print("PASS: installation verified. Open Z-Link Hub from the Dock menu. Initial testing is UI/RX only; do not confirm manual TX or save APRS settings yet.")
    except Exception as exc:
        report["error"] = str(exc)
        print("STOP:", exc, file=sys.stderr)
        return 1
    finally:
        if r is not None:
            r.s.close()
        save()
        print("Local report:", log)
    return 0


if __name__ == "__main__":
    sys.exit(main())
