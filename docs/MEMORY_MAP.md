# Memory map — upstream reference only

The upstream [linker map](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/firmware/memory.x)
describes the following. These are not authorized Z-Link write boundaries.

| Region | Upstream reference | Safety state |
| --- | --- | --- |
| Internal bootloader | `0x08000000–0x08002FFF` | Preserve; unverified on this unit. |
| Application linker range | `0x08003000–0x080FFFFF`, 1012 KiB | No Z-Link image or write permission. |
| Stock marker sector | Begins `0x080F0000`, overlapping that linker range | Must be explicitly preserved/recovered; overlap is not free space. |
| Model tags | Application offsets `0x3E0` and `0x7E0` | Package and boot behavior require independent validation. |
| RAM | `0x20000000`, 96 KiB upstream linker allocation | Not a measurement of all physical SRAM. |
| External SPI calibration | `0x00F000–0x00FFFF` per upstream audit | Preserve; no erase/write. |
| External bootloader area | `0x300000` and above per upstream audit | Preserve; no erase/write. |

Fresh full SPI/calibration backups and official reader-to-Ferrite recovery
were demonstrated in user logs. Z-Link write access, target image execution,
full layout semantics and restoration after erased calibration remain unproven. A simulator JSON export is not a backup.

The independent core's `storage_guard` validates caller-supplied half-open
ranges and rejects invalid configuration, protected overlap, out-of-range,
empty and overflowing requests. This is a host-tested planning primitive: it
contains no device map, accesses no storage and cannot stop a driver that does
not enforce it. Reference ranges above are not authorized write permissions.
The model also validates caller-supplied erase alignment and full-sector spans,
and rejects page-crossing or oversized program operations. Actual flash geometry,
driver enforcement and power-loss behavior remain unverified.

RX alpha deliberately limits the candidate decoded application (including
1 KiB transfer padding) to 0x08003000..0x080F0000, exclusive of the marker.
This offline envelope check does not authorize programming.
