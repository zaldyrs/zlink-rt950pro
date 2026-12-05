# Calibration preservation preparation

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

Firmware installation remains blocked until calibration preservation, target
compatibility and recovery are adequately established, an actual Z-Link image
is built and tested, and the user authorizes that installation.
