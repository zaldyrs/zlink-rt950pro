# Recovery materials — offline inventory

**Status: not recovery-ready.** The user chose the original Ferrite firmware
as the preferred fallback and instructed that files that failed checks must
not be used. This record does not authorize flashing. Backup and firmware
bytes remain local and are not in this repository.

## Preferred fallback: official Ferrite firmware

The official [Ferrite 0.9.10 release](https://github.com/FerriteFW/ferrite/releases/tag/v0.9.10)
provides `ferrite-0.9.10.ffw`. A local copy is stored outside the Z-Link Git
repository, in the workspace's `radio-backups/official-ferrite-v0.9.10/`
directory. It is a fallback **candidate**, not a Z-Link dependency or image.

| Check | Result |
| --- | --- |
| Downloaded package SHA-256 | `78ad3303a1eff73022861019893bdb56b7a9d7e91d125716991d5272de7017bb`; matches official release metadata. |
| Archive and payload integrity | ZIP CRC and all six manifest payload sizes and SHA-256 values pass. |
| Signature | Manifest signature passes the pinned Ferrite [`ffw.py` checker](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/tools/ffw.py) against the pinned [`minisign.pub`](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/minisign.pub). Reference package checks also pass. |
| Manifest identity | Version `0.9.10`, build `b5fd2a7`, model `RT-950`, TX build, layout 3. The running radio reported v0.9.10 TX. |
| Device recovery | **Not tested.** No compatibility, flash, rollback or restoration test was performed. |

An official firmware package cannot substitute for unit-specific calibration,
settings, channels or a verified recovery method. Its verified signature and
hash do not prove it can recover the radio after a failed future Z-Link update.
Failed candidates are excluded from recovery use; historical results below
are retained only to explain the audit.

The [Ferrite recovery audit](FERRITE_RECOVERY_AUDIT.md) distinguishes the
running firmware's partial data-read route from its protected calibration and
update areas, and identifies which reference recovery operations write flash.

## Backup

### New partial read-only snapshot — 2026-12-05

The running v0.9.10 TX firmware refused a text-dump request with status 9; no
text-dump file was created. A separate session then read SPI ranges
`0x001000–0x007FFF` and `0x010000–0x057FFF` through `DATA_READ`: settings,
trims, presets, satellites, channel, zone and APRS areas per the upstream
layout. Each range's radio CRC matched before and after the read and matched
the locally calculated CRC; the stored file's region lengths and SHA-256 values
were rechecked. The new JSON snapshot is local only, under the workspace's
`radio-backups/readonly-exports/`, outside this repository. It contains private
radio data; do not publish it.

This is a **partial raw snapshot**, not a full backup: calibration, the MCU
firmware and bootloader, update area and other regions are excluded. CRC checks
do not guarantee an atomic snapshot or authenticate data; restoration and
semantic completeness have not been tested. No excluded or failed backup file
was used, no flash-write request was sent, and the radio connection was closed.

The repository's `tools/verify_partial_snapshot.py` can recheck the expected
coverage and self-declared hashes and CRCs offline. It neither authenticates
the file nor verifies the current radio, calibration or a restore.

### Historical file observations

The user-selected `.fbin` contains a 4 MiB SPI image and passes ZIP CRC plus
its own manifest SHA-256 and CRC-32. Its reported radio ID matches the ID
observed through Ferrite Console. Its calibration region is nonblank, and two
other local backups with the same ID contain the same calibration-region hash.
There has been no live calibration comparison or restore test.

The file contains 16 recorded model-marker bytes, but they are **all erased**;
they do not identify a stock model marker under the reference check. It does
not contain stock menu icons or a complete MCU firmware/bootloader image. This
does not establish that the captured SPI image is suitable for restoring stock.

## Historical stock-image checks — not the selected fallback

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

- For the chosen Ferrite fallback, establish what unit-specific data must be
  preserved and how recovery would work from a failed Z-Link installation.
- If a return to Radtel stock is later desired, separately identify a trustworthy
  compatible stock image and stock icons; that is not the selected fallback.
- Establish the precise recovery route, required package, backup coverage,
  protected regions and behavior on interruption. Compare live calibration
  only by a separately verified read-only method.
- Complete a Z-Link target build and host/integration tests, then perform an
  explicitly authorized safe hardware validation and recovery test.
- Keep browser flashing disabled and obtain separate installation authorization
  only after the safety gates have actually passed.
