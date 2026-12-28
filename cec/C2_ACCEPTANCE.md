# C2 - APRS RX and navigation acceptance

Baseline: Hub 0.1.1, source at 6e78fde, emulator and physical installation/readback PASS. Physical home, empty APRS and satellite status pages photographed. Confirm full EXIT to CEC Dock and reception after exit before final hardware C1 signoff. Retain known C1 package; do not overwrite it during C2 build. C2 is a foreground CPK update after emulator review and owner approval.

## API contract

Pinned SDK 47115b38ff8354b0116bc1a3c13e701db01a58fe:
- cec/aprs.h: state, heard_count, heard. Read-only. newest station added is highest index, known stations retain place. Never clear, send, beacon_now, set, or set_text. Do not acquire TX/radio permissions.
- cec/types.h: station lat/lon are signed microdegrees, has_pos must be true, age_s seconds since heard, course 0xFFFF unknown, speed km/h. Copy and terminate call/comment; validate latitude/longitude bounds. Never treat zero coordinates as missing if validity flag true.
- cec/gps.h: get reads the current position and fix; where provides fallback position with source (GPS, last GPS, Manager, APRS, app, locator) and acquisition timestamp. Read only; no gps->power, clock_set, or where_set. If no live fix, label fallback explicitly and show age only when both timestamps are valid. A stale/fixed reference must be visibly labeled, never shown as live GPS.
- cec/math.h: distance/initial true bearing use documented radians math functions and haversine with clamping. Validate equal positions, poles, antimeridian, antipodes and rounding. No float formatting; scale values to integers. Hide bearing if coincident/ambiguous and hide both if either position unknown. No fictitious distances.
- Preserve CEC status bar, 76-row canvas linker layout, app permissions empty, no codeplug, boot, SPI settings, or RF driver changes.

## UI scope

APRS list: station callsigns, heard age, position/availability status and selected row, including empty/no-module state. UP/DOWN or dial selects; MENU opens detail; EXIT backs out. Explicit refresh policy, avoid changing selection silently when list changes. Details: call, age, station position, observer-source indicator, distance/bearing, speed/course if known; no data invented. Radar follows as C3 only after correct C2 geometry.

## Verification

1. Mock host tests with valid/absent/invalid position, empty list, many entries, refresh/shrink, and geometry reference cases. Do not embed mock coordinates or mock stations in physical package.
2. Official pinned SDK build without own warnings; package CRC/size/permission and linker RAM verified. Use unchanged source template gate already passed. Build artifact separately retain 0.1.1 for recovery.
3. SDK emulator plus exact 2026-12-19 release firmware tests, state logs, empty screen and screenshot checks; only use documented emulator fixtures. If station injection is unsupported, state that limitation and test station data path in mock host tests.
4. Physical smoke plus real received APRS packet only, compare read-only station data with existing Dock APRS list. No transmit or changes to existing beacon configuration for testing. User approval before actual package update.

## C2 implementation checkpoint - 2026-12-29

C1 owner confirmed EXIT and normal RX; known package archived and hash rechecked. C2 candidate 0.2.0 in hub_c2, separate emulator-only synthetic test package in hub_c2_fixture; never install the fixture on hardware. List is newest-added first, selected callsign retained across explicit refresh; when a selected station disappears it is not silently replaced. No automatic GPS power, tuning, TX, storage or writes. Distance spherical mean-earth radius, true initial bearing, invalid or absent position suppressed, last/fixed source and age (whole minutes when known) clearly labeled. Speed shown only when course known because SDK does not specify a separate speed-valid flag. C2 retains Hub layout and exact permissions.

Validator validate_c2.py checks unchanged template, production and fixture packages, both SDK firmware and exact Dock 1.9 release, package CRC/size/zero permissions, stack, no fault and screenshots. Fixture checks geometry and station data with synthetic SDK modules only in the distinct test executable; does not validate the live Dock APRS engine. Local managed environment cannot launch Arm GCC (Illegal System DLL Relocation); no C2 build, emulator run or physical install yet. Run normal PowerShell command below, review screenshots and logs before separately approving any physical upgrade.

    & "C:\workspace\cec-tools\venv\Scripts\python.exe" -I "C:\workspace\zlink-rt950pro\cec\validate_c2.py"

C1 remains on radio. Do not reflash CEC Dock or initialize SPI for C2.

## C2 emulator acceptance - 2026-12-29

Owner ran validate_c2.py in normal PowerShell. The pinned template passed; production C2 built cleanly (text 5464 bytes, data 0, BSS 140) and its 11992-byte package CRC, Dock API 12, zero permissions/settings/data and 12 KiB pool span passed. SHA256 07734ff45abc0b89f0875dd34c1230e8e4f3f90cf5e6358f3af0feb7aab000d8 was independently rechecked on the local artifact. Production tests passed on both SDK firmware and exact Dock 1.9 firmware, with stack free 2492/2440 B, no CPU fault and TX LED false. Owner's full validator stopped only at fixture packaging: missing required description in fixture package.json. Fixed fixture manifest only; reused already clean-built fixture main.bin (no production or fixture C source change). Fixture package CRC and zero permissions verified; emulator fixture suite passed on both firmwares, including geometry, selection, no-position and unknown-observer cases. Visually inspected production home/empty APRS and fixture populated list/detail/invalid position screenshots. Fixture showed 111.195 km, 90 deg T for synthetic equatorial coordinates and suppressed invalid distance/bearing. SDK firmware and release results were individually observed; no claim the original single uninterrupted validator run completed. Live RF APRS data remains untested.

Ran test_c2_update.json in the exact Dock 1.9 emulator: C1 install, same-name C2 update, C2 run/exit, same-name rollback to C1, C1 run/exit all PASS, versions/sizes/permissions correct, stack free 2456 B, TX LED false and no CPU fault. Actual hardware rollback has not been attempted. The vendor updater deletes the old package before allocating/writing its replacement; interruption may leave only the Hub absent. Retain verified C1 archive. Guarded install_hub_020.py offline CPK and rollback gate PASS, requiring existing exact C1 readback, CEC apps/version inventory, full backup verified copies, no foreground app, free pool, correct CH340 port, and operator READY. No physical command/write performed. Owner approval required for C2-only update. Do not install the fixture or reinitialize SPI.

## C2 physical installation checkpoint - 2026-12-29

Owner explicitly approved physical C2-only update and ran guarded install_hub_020.py on COM15, confirmed READY. Report hub-c2-physical-20261229-050125.json independently reviewed locally: same-name replacement true, exact 11992-byte Hub 0.2.0 SHA256 readback PASS (07734ff45abc0b89f0875dd34c1230e8e4f3f90cf5e6358f3af0feb7aab000d8), span 12 KiB, Dock API 12, free pool 900 KiB both before and after, package count 4 unchanged, Basic Skin 1.29, Voice Recorder 2.4, CEC Radio 1.9 unchanged by inventory comparison. All four directory entries live. Full report stays private. C1 recovery package retained; no base firmware flash, SPI initialization, or TX test. Calibration not independently re-read. Physical install/readback PASS; runtime UI, APRS live received packets, real GPS reference and normal RX after exiting remain pending. Next: owner opens Hub, verifies APRS list/refresh/detail and exits to Dock, checks normal RX. Do not advance to C3 until runtime smoke; record live packet validation separately if no stations available.

## C2 physical smoke closure - 2026-12-29

Owner supplied physical Hub 0.2.0 APRS empty-list photo, confirming launch and no clipping of the principal content. Owner then confirmed normal radio reception after exit and stated native CEC APRS had not been set up. Application install/readback, physical launch, empty-list rendering and return-to-normal-RX smoke accepted. Real RF APRS packets and live GPS distance/bearing remain unverified, not a demonstrated C2 defect. Frozen C2 recovery package at C:\workspace\cec-tools\stable\zlinkhub-0.2.0.cpk, SHA256 07734ff45abc0b89f0875dd34c1230e8e4f3f90cf5e6358f3af0feb7aab000d8. C1 archive retained.

Native APRS setup prerequisite: pinned SDK cec/aprs.h documents Menu > APRS, a selected A/B/C slot whose frequency is the APRS frequency, manual/timed beacon option, and automatic native acknowledgements/retries. Hub 0.2.0 only reads the Dock engine, not an independent decoder. Indonesia terrestrial APRS 144.390 MHz confirmed by ORARI https://orari.or.id/aprs-tracker-urban-city/. The native APRS display screen may require a separate CEC APRS app, but Hub can read the engine's list directly. Manual beacon and message acknowledgement request off do not prove all TX inhibited; use a verified RX-only configuration before enabling an APRS test, and obtain owner approval before changing TX restrictions or radio settings. Ask owner for native System > APRS screen; no hardware setting writes by assistant. C3 UI/radar design may proceed separately, but actual receive validation stays open.
