# Hardware reference index

The baseline is Ferrite `v0.9.10`, commit
`b5fd2a7baa71a3cea2b58ac99e045617849b8c73`; see the
[M0 audit](M0_HARDWARE_REFERENCE_AUDIT.md) for evidence and limitations.
These are observations of upstream documentation and source, not an inventory
or measurement of this user's unit and not a Z-Link implementation.

- [Pin map](HARDWARE_PINMAP.md)
- [Memory map](MEMORY_MAP.md)
- [RF architecture](RF_ARCHITECTURE.md)
- [Licence audit](LICENSE_AUDIT.md)
- [SDR feasibility](SDR_FEASIBILITY.md)
- [Recovery materials inventory](RECOVERY_MATERIALS.md)

The upstream [clock configuration](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/firmware/src/hal/clock.rs)
describes an 8 MHz crystal, a 120 MHz normal core/AHB clock, 60 MHz APB buses,
and 120 MHz timer clocks in that configuration; other power/bench settings
exist. Z-Link has not independently measured the oscillator or timings.
Initialization, interrupt priorities, DMA ownership, peripheral conflicts and
board revision still require a complete source review and target verification.

## Connected-radio inventory — 2026-12-05

The user reported an RT-950 Pro running Ferrite 0.9.10. A read-only
identification session in the existing Ferrite Console reported firmware
`v0.9.10`, a `tx` build, and a CH340 cable link at 115200 baud using protocol 1.
The radio's reported identifier matched the user's selected backup manifest;
the identifier, callsign, channels and backup contents are deliberately not
published in this repository. Console was disconnected after inspection.
This establishes a working identification session, not board revision, RF
routing, transmitter safety, firmware compatibility or recovery capability.

The selected `.fbin` archive's CRC check, declared SPI SHA-256 and CRC-32,
4 MiB length, and nonblank calibration-region checks passed locally. Two other
local backups with the same reported identity also passed archive/hash checks
and had matching calibration-region hashes. These are file consistency checks,
not an independent comparison with live calibration or a restore test. The
selected archive contains SPI flash and recorded model-marker bytes, but those
marker bytes are blank. It has no stock menu-icon file or complete MCU
application/bootloader image. The source and completeness
of stock recovery material remain to be established. Backup bytes remain local.

The local non-Pro RT-950 V0.29 candidate failed both model-tag checks. Separate
local RT-950 Pro V0.27 and V0.29 candidates passed structural checks, as did a
V0.30 SSB-patched candidate. None has verified provenance or demonstrated
compatibility or recovery; no image was installed or modified. The candidates
and pinned reference checks are recorded in [recovery materials](RECOVERY_MATERIALS.md).

The upstream backup workflow can load a reader image via the bootloader. A
reader's data access being read-only does not establish that installing the
reader leaves the existing application untouched; it was not run here.

### Follow-up read-only link check — 2026-12-05

With the user reporting the radio ready, the CH340 cable appeared on COM14.
A Ferrite protocol-1 `HELLO` returned `v0.9.10`, TX build. A single-byte
`DATA_READ` request in the settings area succeeded; the byte's value was not
recorded. The serial connection was then closed. This checks the identification
and a limited read path only: it is not a data export, calibration backup,
restore test or proof of device recovery. No earlier backup file was used,
and no firmware image was installed or flash-write request sent.
