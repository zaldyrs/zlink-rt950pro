# Recovery materials — offline inventory

**Status: not recovery-ready.** This document records file checks, not a
procedure or permission to flash. Backup and firmware bytes remain local and
are not in this repository. Identification of the connected radio does not
independently establish the origin or suitability of any firmware image.

## Backup

The user-selected `.fbin` contains a 4 MiB SPI image and passes ZIP CRC plus
its own manifest SHA-256 and CRC-32. Its reported radio ID matches the ID
observed through Ferrite Console. Its calibration region is nonblank, and two
other local backups with the same ID contain the same calibration-region hash.
There has been no live calibration comparison or restore test.

The file contains 16 recorded model-marker bytes, but they are **all erased**;
they do not identify a stock model marker under the reference check. It does
not contain stock menu icons or a complete MCU firmware/bootloader image. This
does not establish that the captured SPI image is suitable for restoring stock.

## Candidate images

Each `.BTF` below was read locally, decoded in memory with the pinned Ferrite
`v0.9.10` [reference checker](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/tools/btf.py)
(blob `b7472e6fa0d9a502f4836d3f21b61f423babd853`). No reference source or image
was added to Z-Link; no data was sent to the radio. The checks cover image size,
initial stack/reset vectors and model tags at offsets `0x3E0` and `0x7E0`.
The Pro candidates also lacked the known Ferrite, reader and restorer markers
used by Ferrite Console's stock-candidate filter.

| Local candidate | BTF SHA-256 | Offline result |
| --- | --- | --- |
| RT-950 V0.29, non-Pro archive | `daf691bc3b7593ec5b16fa66ba6b6228fe95640d24d8a9ca880a3b3199db8df3` | **Failed** both RT-950 model-tag checks. Do not use as a recovery image. |
| RT-950 Pro V0.27 | `33109a62b4c803800a0aef2ea81df246c274838fb46d41ea90111c9f9ade227e` | Passed reference structural checks; provenance and compatibility unverified. |
| RT-950 Pro V0.29 | `53226024c9b4a782c85556a120afa5e690c132a85bf4048e59d2d193e5eaf272` | Passed reference structural checks; provenance and compatibility unverified. |
| RT-950 Pro V0.30 SSB patch | `6ae458b6648bce46505378fea9e0c06a54bda2e1f1afe0807b3047b495d52a9a` | Passed reference structural checks; filename indicates a modified image and its provenance is unverified. |

Structural checks are not signature or authenticity checks and do not prove a
candidate is the firmware originally installed on this radio, includes the
stock icons, will boot on this unit, or can restore it. The current project has
no installable Z-Link image. Preserve the user's existing backup files.

## Remaining gates

- Identify the radio's original stock version and independently trustworthy
  stock source; establish whether compatible stock icons are available.
- Establish the precise recovery route, required package, backup coverage,
  protected regions and behavior on interruption. Compare live calibration
  only by a separately verified read-only method.
- Complete a Z-Link target build and host/integration tests, then perform an
  explicitly authorized safe hardware validation and recovery test.
- Keep browser flashing disabled and obtain separate installation authorization
  only after the safety gates have actually passed.
