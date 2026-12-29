# C3 - APRS radar / navigation acceptance

Use frozen Hub 0.2.0 C2 baseline, Dock 1.9 and pinned SDK. Live APRS packet list/detail now confirmed physically; C2 actual observer correctness remains open (documented test GPS position matched erroneous real-world distance). No source or firmware change is required to investigate that setting. See C2_ACCEPTANCE.md.

## Design scope
- Add an original Z-Link north-up radar from the APRS list, retaining station details and all six home tiles. Keep UI distinct from proprietary navigator products. No artificial heading or compass sensor claims. Orient by true north, not the user's physical heading. Use the existing validated spherical distance/initial bearing calculation, and position-source label.
- Proposed range steps: 1, 5, 20, 50, 200 km. Draw concentric rings with a clearly marked selected range. Plot valid located stations only; show count of unlocated or off-range stations rather than clipping them to fictitious positions. Preserve selected callsign across explicit refresh; if it disappears, remove its marker and indicate unavailable. Coincident stations appear at centre with undefined bearing. When no observer is valid, suppress all geographic plots and say why.
- Show selected callsign/distance/bearing; expose reference coordinates and source in a read-only position view so the operator can identify stale or wrong references. Fallback sources clearly labeled; no presumed live GPS. No hardcoded location, no GPS power writes, no TX or radio permissions, no changes to CEC settings, flash, or calibration. No new RF decoder.
- Keep 76-row canvas limit; split radar painting into clipped bands and ensure no clipping. Use approved SDK drawing primitives and key events, no raw hardware access. Use separate candidate folder/version and test-only fixture package; preserve exact archived C2 CPK.

## Test gate
1. Confirm C2 real GPS observer and independently match local distance/bearing against known station position. If GPS not available, verify unknown/reference-source labeling; keep live-fix acceptance open.
2. Host geometry fixtures and official emulator tests: all quadrants, zero distance, antimeridian, unknown/no position, fallback source, range boundary and out-of-range stations, selection refresh, empty list, multiple or coincident stations. Synthetic test locations only in fixture, never production.
3. Pinned SDK clean build, exact Dock 1.9 and SDK emulator screens and stack/fault/zero-permission checks, same-name upgrade/rollback test. Review visible layout and actual logs. No physical package install without separately reviewed artifact and operator approval.

Status: design checkpoint only; no C3 build or install yet.

## C3 development checkpoint - 2026-12-29

Owner photograph shows a recent received APRS station (2 s), Live GPS, credible local distance 1.413 km and true bearing 201 deg after the earlier test-reference diagnosis. Live C2 station/detail and plausible navigation output observed; not an independent metre-level verification because actual observer coordinates were not supplied. Do not publish received station coordinates or callsign. No device settings or package changes made by assistant. C2 frozen artifact rechecked, SHA unchanged. C3 candidate source 0.3.0 created separately in hub_c3 and hub_c3_fixture. Original hub_c2 and geo.h unchanged. North-up radar from APRS list via HASH, UP/DOWN or dial selection, LEFT/RIGHT zoom, STAR refresh, MENU detail, HASH observer position, EXIT back. Range 1/5/20/50/200 km, draw cap 48 with separate count, selected plotted first; off-range/invalid/ambiguous locations not placed. Source/coordinate page displays SDK observer, no position writes. Manual refresh only. Two 72-row canvases, individually clipped markers and rings, 1 KiB RAM-top linker. Synthetic fixture validates cardinal projections, centre, invalid and out-of-range, zoom, reference absent/fallback and key paths. Fixture never for hardware.

Static JSON/Python syntax, permission manifest, stable C2 hashes and unchanged geometry header checks passed. C3 compiler, both emulator runs, screenshot review, update and rollback remain pending normal PowerShell validator:

    & "C:\workspace\cec-tools\venv\Scripts\python.exe" -I "C:\workspace\zlink-rt950pro\cec\validate_c3.py"

No C3 CPK release or physical update yet. Owner can compare actual observer coordinates to known GPS when C3 position page is validated; C2 numerical accuracy still not independently established.
