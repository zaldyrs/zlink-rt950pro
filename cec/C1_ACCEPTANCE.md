# C1 acceptance contract: Z-Link Hub (no RF)

Reference the approved 240x320 UI in `docs/visual-references/ZLink_OS_v060_Approved_UI.png` and preserved logo source in `docs/visual-references/zlink-boot.png`. Keep the screen order (Comm, Receiver, Satellite, APRS, Settings, Web) and dark/high-contrast teal theme. Preserve Dock's own status bar and use the app-level branding rather than altering the MCU boot image. Do not synthesize a date, GPS position, battery reading or connection status.

- Prerequisite: C0 vendor checkenv and unchanged `samples/hello` test PASS; no generated application before that gate.
- C1: a foreground package (CPK), no raw radio/flash operations, no TX, no automatic beacon or background service. Only supported Dock application API. Keep all default Dock apps, settings, calibration and recovery procedure unchanged.
- Show real module availability; if a feature is not implemented, label it unavailable or planned. Never represent menu artwork as a working RF feature. Any stock app delegation is explicitly user-initiated; defer TX-capable launch paths until reviewed.
- Confirm all menu focus transitions, MENU action, EXIT back/quit, redraw without flicker, absent peripheral/module path, and PTT does not initiate any app-controlled action; use known sample/test conventions and actual emulator screenshots. Confirm package size, permissions, CPK CRC and stack minimum. No physical installation until separate approval and backup review.
- C2 APRS read-only data first; C3 navigation; C4 satellite; C5 PC/USB/BLE and other apps. Retain independent original kernel/recovery track.

Owner reported CEC Dock 1.9 already installed (2026-12-28). No base firmware reflash or SPI clear is needed for app development. This is an operator report, not a fresh physical identity or calibration validation.
