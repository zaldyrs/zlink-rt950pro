# C4 staged candidates ? 2026-12-31
Installed baseline: 0.3.10, SHA256 abb60b43054c543e51fb81a61c10b65f4cb981fca7887e9680d9e6c5ae39f39c.
Status: **C4.0, C4.1 and C4.2 emulator validation passed; no physical install**.
Pinned SDK 47115b38ff8354b0116bc1a3c13e701db01a58fe. Agent Windows process launch of ARM GCC 14.2.1 is blocked by Illegal System DLL Relocation; validate in normal PowerShell.
- 0.4.0: 1/2 zoom; arrows select; 3 cycles original A radar, B direct, C daylight, D vehicle; 4 changes north/course orientation. Nearest positioned station scrolls at bottom independently of selected station. GPS only permissions.
- 0.4.1: 5 opens native APRS overview, read-only beacon setup/type/advanced, native APRS subtree browser (if host exposes it), received inbox and selected message. 0 opens read-only beacon preview. GPS only.
- 0.4.2: individual native APRS setting edits with save/readback, built-in keypad for callsign/comment/SMS, manual beacon and SMS preview and explicit MENU confirmation; TX and radio permissions. No auto beacons, retries, screen claim, package removal or raw radio writes. Host APRS ON/timing/ACK and unsupported native options stay read-only. Requires existing APRS enabled, manual timing, ACK/digipeat/TNC off, low-power allowed FM simplex, valid identity, live GPS for beacon. Native result queued is not delivery confirmation. Direct API test only with mocked APRS and radio modules; fixture permissions remain GPS only.
- Native APRS 1.4 remains installed. Complete replacement, automatic beacon scheduling, digipeater/TNC, custom paths and fixed position editor deferred until separately verified. Native API not exposing per-station path or telemetry remains a limitation.
- Run validate_c4.py (all three, halt on first failure) in user PowerShell. Review 240x320 screenshots and permission/CRC/hash checks; rollback emulator candidate to C3.10. No physical installer until validation and separate approval, and no RF test without authorization.

- Compact navigation key hints: top map corners, visible across all four layouts and without GPS. Radar radius, numeric fields and independent ticker unchanged.

## Validation results (2026-12-31)
- C4.0 and C4.1 full validator logs: ALL PASSED, including upgrade and rollback.
- C4.2 production build SHA256: 34f0abb53909b39bc9109c29d8be19214ca68fa62960bf7113f778362c604bd7; both production emulator runs passed in the user's prior validation log.
- C4.2 fixture SHA256: ac5c9bdf221ac6d002dad59418490350f13f3c01d2d14a2f6a74213c5b08a881. Reused the exact compiled package; corrected only the fixture JSON (log ordering, 7 DOWN presses and no request before confirmation). Both SDK and Dock 1.9 emulator fixture runs ALL PASSED. The actual manual beacon preview, guard checks and mocked request after confirmation passed; no RF transmission.
- C4.2 production and fixture screenshot checks passed; Dock 1.9 upgrade from C3.10 and rollback to C3.10 ALL PASSED (stack free 2440 bytes, no CPU fault).
- Physical installation and exact package readback PASS; physical UI/RX acceptance pending. Native on-air beacon/SMS, native setting persistence on physical hardware and APRS package replacement remain unverified.

- Installer: cec/install_hub_042.py, exact C4.2 candidate 26128 bytes, SHA256 and metadata/CRC verified; exact C3.10 rollback retained. Requires backup verification, original Hub package readback, preserved Dock apps, free capacity and READY confirmation. Initial physical check is UI/RX only; no settings write or TX test.

## Physical installation (2026-12-31)
- Exact Hub 0.4.2 SHA256 readback and prior package inventory preservation PASS. Local report: hub-c42-physical-20261231-102903.json (not committed).
- Dock API 12; 856 KiB free; packages: Basic Skin 1.29, Voice Recorder 2.4, APRS 1.4, Z-Link Hub 0.4.2, CEC Radio 1.9.
- Physical UI/RX test pending; no manual TX confirmation or setting writes yet. Keep native APRS 1.4 installed.
