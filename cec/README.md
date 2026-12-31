# Z-Link for CEC — Phase C0, 2026-12-28

Owner direction: continue the established Z-Link concept using CEC Dock; reuse
the known base and calibration procedures, no trial-and-error on the radio.
This is an additive track, not an Independent OS or Ferrite branch replacement.
Canonical independent project records and original logo/UI assets remain intact.

## Pinned baseline (upstream prerelease, not a Z-Link stable release)
- CEC Manager 0.6.2 (20261219), Dock 1.9, SPI Tool 1.2, Basic Skin 1.29,
  CEC Radio 1.9; release [v_beta0.5](https://github.com/phdlee/RT950-AppStore/releases/tag/v_beta0.5).
- SDK [47115b38ff8354b0116bc1a3c13e701db01a58fe](https://github.com/phdlee/RT950-DockSDK/tree/47115b38ff8354b0116bc1a3c13e701db01a58fe).
- Z-Link main anchor 0227df0c0cba31a103778be99175a60dd35222fd.
- Official release asset hashes: `baseline.json`; verify *local* copies using
  `python cec/preflight.py --manager-zip PATH --manager-dir PATH --sdk PATH`.
  Optional SDK path is a checkout of the pinned commit. No downloads, serial,
  firmware modification, backup parsing, or device access are performed.
- Upstream calls the CEC release beta and says many fixes were emulator-verified
  only. Never describe it as hardware-qualified merely because hashes match.

## Delivery sequence
| Gate | Deliverable | Acceptance |
|---|---|---|
| C0 | Provenance + development host | Vendor file hashes match; official SDK pinned; upstream checkenv and unchanged hello sample build/test pass. |
| C1 | Z-Link Hub .cpk | Original branding; 240x320 layout, key/encoder navigation; no TX permission or register/flash operations. SDK emulator screenshots and exit test. |
| C2 | APRS RX dashboard | Reuse Dock APRS heard-list API, bearing/distance, valid/stale GPS labels. No beacon, send, config writes. Emulator fixtures and empty/no-module cases. |
| C3 | Navigation | Original radar/compass, position, waypoints and breadcrumb; existing Z-Link geometry and approved UI concepts. Validate course/fix and distance boundaries. |
| C4 | Satellite | Reuse documented SAT/SGP4 API and published TLE set, compare AOS/LOS and Doppler fixtures; no auto-TX. |
| C5 | Integration | Launcher plus optional stock app interoperability; USB/BLE read-only protocol, existing web manager, Z-Link server only after transport validation. |
| C6 | TX and digital | Existing CEC capabilities first; separate permissions and RF bench approval. DMR/YSF remains lab, no unsupported claims. |

Reuse the existing Z-Link visual references under docs/visual-references/.
First package uses the Dock foreground component (108 KiB code, 30 KiB RAM),
not a custom startup image. Don't assume skin/launcher screen APIs when not
verified against SDK. Core hardware startup, RF drivers, settings/calibration,
bootloader and storage are owned by CEC Dock. No direct register calls, raw
flash writes, firmware repacking, automatic TX, or SPI clear by Z-Link apps.

## Device/recovery boundary
Keep previous Ferrite/Bara recovery records and independent firmware safeguards.
A CEC backup is not interchangeable with Ferrite .fbin; use documented original
recovery methods. Do not use calibration from another unit, regenerate expected
values, or restore historical backup to prove success. Current firmware/UID and
backup integrity not established in this offline task. CEC's first-install guide
requires SPI preparation for a radio previously running third-party firmware;
that is a destructive storage operation and **not authorized here**. If already
on Dock, do not reinstall simply to develop apps. Only install CPK after SDK
baseline and emulator tests pass, exact user approval and device/recovery review.
No TX authorization. Private backup evidence stays local.

## SDK prerequisite
Use the official pinned SDK, not a hand-assembled imitation; read its AGENTS.md,
SDK_GUIDE, KEYS and TESTING. Install missing tools only after approval per SDK.
Run checkenv, then build and test unchanged SDK hello. Do not edit upstream
SDK/firmware/emulator to make tests pass. After C0, generate the first package
using newpkg.py and copy the nearest documented sample patterns. Keep emulator
and tool versions and checksums logged; CPK artifacts are not flashable BTFs.
GPLv3 SDK source obligations apply to distributed linked applications; no
redistribution of bundled firmware/emulator binaries or private device files.

## Local development activation

See [C0_STATUS.md](C0_STATUS.md) for the latest gate result and [C1_ACCEPTANCE.md](C1_ACCEPTANCE.md) for the preserved Z-Link Hub scope. Local tools live under C:\workspace\cec-tools. From a normal PowerShell terminal:

```powershell
Set-Location C:\workspace\zlink-rt950pro
. .\cec\host-env.ps1
Set-Location C:\workspace\CECDockSDK
make -C samples/hello
if ($LASTEXITCODE -ne 0) { throw 'Upstream hello build failed' }
python -I sdk/tools/docktest.py samples/hello/test.json
if ($LASTEXITCODE -ne 0) { throw 'Upstream emulator test failed' }
```

Run these sequentially only after the host compiler runs successfully and host-env.ps1 reports checkenv PASS. C0 must pass before C1; do not flash or install anything on the radio.
