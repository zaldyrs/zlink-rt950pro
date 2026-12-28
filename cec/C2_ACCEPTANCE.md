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
