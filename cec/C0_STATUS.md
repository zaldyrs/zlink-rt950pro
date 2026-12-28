# C0 checkpoint — 2026-12-28

- Local CEC Manager archive, Dock firmware archive, and SPI Tool matched official release SHA-256 + file sizes.
- Two offline preflight tests passed (synthetic integrity and missing SDK).
- Python 3.14.7, Pillow 13.0.0, .NET Desktop Runtime 8.0.34 observed.
- No local SDK checkout found in inspected locations; make and arm-none-eabi-gcc not found on PATH. SDK checkenv/sample not run.
- A recent CEC quick backup exists locally; its completeness, identity and recovery were not validated. Historical independent calibration records remain unchanged.
- No radio connection, firmware update, app installation, SPI manipulation, calibration change or TX.
- Next gate: obtain pinned SDK checkout, run vendor checkenv, authorize any prerequisite installation, build unchanged hello sample and run vendor emulator tests before C1.

**C0 blocked; no deployable CPK.** The verified baseline is a prerelease; firmware hardware qualification is not claimed.
