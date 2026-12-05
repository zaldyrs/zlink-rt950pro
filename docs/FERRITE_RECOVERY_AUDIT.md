# Ferrite v0.9.10 recovery and data-preservation audit

This is a source-code audit, not a tested recovery procedure. The reference is
Ferrite commit [`b5fd2a7baa71a3cea2b58ac99e045617849b8c73`](https://github.com/FerriteFW/ferrite/tree/b5fd2a7baa71a3cea2b58ac99e045617849b8c73),
the source pin for the user-selected v0.9.10 fallback. It does not authorize
writing an image to the radio. The failed backup files are not inputs to this
audit or candidates for recovery.

## What the reference describes

| Route or material | Evidence and limits |
| --- | --- |
| Official signed `.ffw` | The [release](https://github.com/FerriteFW/ferrite/releases/tag/v0.9.10) provides the firmware and packaged assets. The local package passed signature and integrity checks; it does not contain this radio's calibration, channels or settings. Installation and recovery have not been tested. |
| Running Ferrite `DATA_READ` | The [link protocol](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/crates/ferrite-core/src/link.rs#L232-L265) permits reads and CRCs below `0x300000` but expressly refuses any request touching calibration `0x00F000–0x00FFFF`. The [handler](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/crates/ferrite-app/src/link.rs#L1280-L1315) can also return busy. A single-byte settings-area read succeeded on the connected unit; its value was not retained and no export was made. This is a possible partial data-export route, not a complete backup. |
| Dedicated reader | The upstream [reader source](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/reader/src/main.rs#L1-L10) says the reader itself reads SPI without erase or program and can read the MCU marker. Console loads that image through the bootloader; the [flasher](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/tools/flash.py#L1-L20) describes programming images through that bootloader. Therefore a read-only reader does not establish a non-writing way to launch it. No reader was loaded. |
| Stock-restore protocol | The reference [`STOCK_RESTORE`](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/crates/ferrite-core/src/restore.rs#L1-L12) is a write-capable stock-return workflow. Its start operation stops normal operation and its subsequent operations can erase and program permitted sectors. It is not a read-only calibration query and is not a demonstrated Ferrite fallback route. |
| Flashing the `.ffw` | The reference [flasher](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/tools/flash.py#L16-L26) describes programming the MCU, writing SPI assets and restarting; it requires a whole-SPI backup for non-dry-run Ferrite installation. Its checks are necessary reference checks, not proof of compatibility or successful recovery on this unit. |

## Layout 3 reference boundaries

Addresses are SPI offsets; intervals below include both endpoints. They are
derived from the pinned [layout constants](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/crates/ferrite-core/src/layout.rs#L18-L91),
not independently verified physical measurements on this radio.

| Area | Range | Significance |
| --- | --- | --- |
| Factory calibration | `0x00F000–0x00FFFF` | Protected from Ferrite raw link reads and writes; the signed firmware package cannot recreate it. |
| Settings and channels | Settings `0x001000–0x002FFF`; channels `0x010000–0x04FFFF` | Examples of unit-specific data outside the firmware package. Other settings and records occupy additional areas. |
| Bootloader fonts | `0x0E0000–0x15CFFF` | Excluded from Ferrite's writable ranges. |
| Bootloader update area | `0x300000–0x3FFFFF` | Excluded from Ferrite raw link access and writes in layout 3. The bootloader may react to a pending update header. |

Ferrite's [writable-range rules](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/crates/ferrite-core/src/layout.rs#L102-L110)
are properties of Ferrite's implementation, not automatic protection against
different firmware or a bootloader operation. Behavior after an interrupted
Z-Link installation remains unknown.

## Open gates

1. Establish a trustworthy, non-destructive way to preserve this unit's
   calibration and other required data without using the excluded files.
2. Determine a recovery route from an interrupted or non-booting Z-Link image,
   including bootloader access and protection of calibration, fonts, update
   area and user data; do not assume a signed `.ffw` alone is sufficient.
3. Build and test an actual Z-Link target image and verify its bootloader and
   storage interactions before considering hardware validation.
4. Keep physical installation and browser flashing disabled until the project's
   safety gates pass and installation is explicitly authorized.
