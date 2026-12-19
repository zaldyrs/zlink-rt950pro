# Independent Z-Link OS — RX deployment execution plan (2026-12-05)

## Decision
Continue existing independent Z-Link implementation on `dev/independent-zlink-os`. Ferrite v0.9.10 at pinned upstream commit `b5fd2a7baa71a3cea2b58ac99e045617849b8c73` is **reference evidence**, not a source-code base, runtime dependency, firmware overlay, or a shortcut to mark the independent image flashable. Preserve the separate successful Ferrite-based RX experiment `6350b86` as a known hardware reference; do not merge `dev/rx-alpha-operation`.

## Reuse knowledge, not firmware
Extract and cross-check facts from upstream, vendor documentation and observed radio behavior: MCU boot/vector layout, clock/reset/watchdog, GPIO ownership, LCD transport, keypad/encoder, BK4829 and SI4732 bus protocol, calibration sector boundaries, SPI resource map, bootloader serial handshake, FFW framing and readback. For each fact record source/commit, uncertainty, licence/provenance, independent implementation location and host test. Avoid copying Ferrite code, binary assets, or marks. Do not claim reverse-engineered facts are independently verified on hardware until measured.

## Immediate engineering sequence
1. **Inventory** existing independent modules and CI; identify the current real startup/linker/vector/interrupt and peripheral gaps. Do not rebuild modules that already have adequate tests.
2. **Safe boot** implement own reset handler, clock, vector table, fault handlers, stack/heap boundaries and watchdog policy. Add static assertions and negative tests for MCU protected areas; no installable tag.
3. **Read-only hardware bring-up** implement independent LCD, input, SPI/I2C/UART and diagnostics with explicit GPIO ownership and timing. Host tests and a deterministic peripheral mock must pass before hardware consideration.
4. **RX-only engine** connect own BK4829/SI4732 control, squelch, audio routing and A/B/C UI. Explicitly disable PTT and PA paths in both build configuration and runtime. Add safe-failure tests.
5. **Storage protection** verify read-only calibration and factory metadata handling, sector bounds and resource update behavior. No writes to protected sectors.
6. **Independent package** implement bootloader-compatible FFW framing based on documented protocol; verify model tag, reset vector, memory limits, CRC/hash, resource offsets and unsigned policy. Preserve noninstallable tag until all gates pass.
7. **Offline preflight** test with serial access disabled; compare independently generated manifest to the intended package, test malformed packages, review official recovery availability. Require explicit new approval for a named candidate before any physical flash.

## Required CI gates
- Host unit/regression tests for each driver and UI flow.
- Cross-compile/link for the actual MCU target, verify vector table and flash/SRAM placement against evidence.
- Static checks for forbidden Ferrite runtime/source dependency and protected writes.
- Package parser round-trip, integrity/hash, memory boundary and negative-case tests.
- Independent review of power-on/fault/watchdog and radio safety.
- Produce traceable artifacts: commit SHA, test log, linker map, package manifest, checksums, licence inventory, recovery checklist and GO/NO-GO report.

## Current status and stop rule
Current independent ARM experiment is noninstallable; no independent firmware has been flashed. The prior RX experiment proves the existing loader and recovery process worked for that specific Ferrite-derived image, **not** that a new independent image is safe. Do not operate COM14, alter the radio or issue flash instructions until the independent candidate passes all gates and the user approves it. TX is a separate, later bench-validation milestone.

## Next concrete deliverable
A PR on this branch containing a gap matrix (existing code vs. hardware facts), independently implemented startup/HAL fixes, CI evidence and a noninstallable RX diagnostic image. Only then consider promotion to a flashable RX candidate.
