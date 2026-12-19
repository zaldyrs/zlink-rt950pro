# Calibration preservation preparation

## Recovery evidence update — 5 December 2026

The user supplied successful logs from two fresh independent full 4 MiB SPI
captures with the signed official reader. Both byte sequences matched each
other and the radio's whole-chip CRC before and after capture. Both extracted
4096-byte calibration sectors matched the previously recorded fingerprint;
the pre-installation layout header matched and no pending update was found.
The MCU marker was captured. All device-specific files and fingerprints stay
private and are not included here. Earlier failed backups were not used.

The official signed Ferrite v0.9.10 TX recovery installation transferred all
846 blocks, restarted and verified all five SPI resource files by readback.
The user confirmed all nine post-recovery hardware checks, including
calibration valid, self-test 6/6, SSB installed and normal reception.
The separate post-recovery read-only header JSON has not been supplied.
This establishes the observed official-reader-to-Ferrite recovery route, not
restoration of erased calibration or recovery after arbitrary Z-Link faults.
No Z-Link firmware has been installed or authorized.

## Independent RX-alpha module

The new `core::calibration` module checks exact sector size, blank data,
caller-supplied CRC and read failures. It exposes only a calibration read via
an abstract read-only source; it does not implement SPI or interpret factory
RF fields. Tests use synthetic data only. No validated CRC can unlock TX.
Physical storage enforcement and target startup remain unresolved.

## Historical preparation (before the successful reader operation)

**Status: no verified fresh calibration capture.** The user selected official
Ferrite v0.9.10 as the fallback and excluded failed backup files. The user also
reported having neither an external SPI programmer with a suitable clip nor a
second RT-950 Pro available. No excluded file is used in this preparation.

The pinned Ferrite source identifies external SPI offset
`0x00F000–0x00FFFF` as factory calibration, but its normal `DATA_READ` refuses
that region. The read-only helper image described upstream is loaded through
the bootloader; its own read-only code does not establish that loading it is
non-writing. The existing local partial snapshot excludes calibration. The
official `.ffw` contains firmware and assets, not this unit's factory data.

Possible future routes require separate verification: a documented non-writing
read path in the running firmware, or appropriate external SPI-reading
equipment and a verified board, chip, voltage and connection procedure. A
second radio can help test a recovery process but does not provide this unit's
calibration. No reader, firmware or recovery image has been installed here.

## Offline comparison tool

`tools/verify_calibration_capture.py` is prepared for **two future fresh files**.
It opens the files read-only, rejects the same file (including hard links),
requires 4096 bytes in each, rejects both all-zero and all-`FF` data, and
compares every byte. Its size matches the pinned reference's sector length,
which has not been independently established on this unit.

Passing this comparison cannot prove that the files were independently read,
came from the correct radio or address, contain authentic calibration, or can
be restored. It does not produce a backup, connect to hardware or modify the
files. No calibration capture was supplied or tested; automated tests use
synthetic bytes only. A real capture must remain local and private.

## Pinned Ferrite archive check — archival only

The quarantined [Ferrite v0.9.15 source at c9bd0bf](https://github.com/zaldyrs/zlink-rt950pro/blob/c9bd0bf8b2627660d7e84cf8ce212525ca1a10a7/firmware/tools/flash.py#L165-L207) defines a read-only check for an existing `.fbin`: it validates `manifest.json`'s SPI SHA-256, rejects a blank sector, and computes CRC-32 over `spi.bin[0x00F000:0x010000]`. This is the source-backed method for an owner to record an **archive-derived** calibration checksum privately, without opening a serial port, extracting a file, or touching the radio.

It is not a replacement for the missing historic expected CRC, and must not be fed back into the strict P2B verifier as newly manufactured evidence. It says neither that the archived snapshot is current BARA state nor that it is authentic, restorable, or calibration-preserving. The owner subsequently ran the check locally against one manifest-bound archive and reported a nonblank-sector PASS; its CRC remains private and was not received by this task. Ferrite's separate reader image can read that address, but reaching it requires bootloader loading; its source-level read-only behavior does not prove loading the image is non-writing. Do not install Ferrite merely to obtain this archive-derived result.

Firmware installation remains blocked until calibration preservation, target
compatibility and recovery are adequately established, an actual Z-Link image
is built and tested, and the user authorizes that installation.
