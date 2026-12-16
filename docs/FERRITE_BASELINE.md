# Z-Link OS — Ferrite baseline

Decision: 2026-12-16. Target upstream baseline: Ferrite v0.9.15 (verify tag and full commit SHA before importing). Upstream: https://github.com/FerriteFW/ferrite/releases.

Z-Link OS targets RT950 Pro using Ferrite as the proposed technical base. Existing independent Z-Link work is preserved. This repository is public; do not import or redistribute upstream code, binaries or branding until license, notices and upstream contribution requirements have been reviewed. Do not publish calibration dumps or device identifiers.

## Release tracking
Check upstream releases daily; record tag, full SHA, release date, changes, known errors, affected modules, regression tests and adoption decision. Compare against the last accepted tag. Never automatically merge, flash or promote a new release. Retain rollback baseline. ChatGPT notification monitoring is separate from repository CI.

## Implementation gates
1. Verify upstream tag, license and reproducible build; select compliant integration approach.
2. Map hardware, bootloader and flash layout; preserve calibration and original bootloader.
3. Validate RX, audio, volume, squelch, tuning and UI on bench.
4. Validate TX only with suitable dummy load and test equipment, then APRS/BLE and Z-Link integration.
5. Keep per-build hashes, test evidence and rollback instructions. Full signature, integrity and target checks remain mandatory before flashing; cache only development analysis.

Status: planning baseline only; upstream source import, CI monitoring, build and hardware tests not yet performed.
