# Preparation for a first Z-Link installation

**Status: not ready to flash.** This is a record of evidence and remaining work,
not a flash procedure or an authorization to install an image. No flashable
Z-Link image currently exists.

| Gate | Current evidence | Still required |
| --- | --- | --- |
| Device and target | Ferrite v0.9.10 TX answered on the radio; the independent core compiles for the candidate Cortex-M4F target. | Verify the actual board and MCU variant, electrical safe states, memory map and bootloader compatibility. |
| Unit data | A fresh, private partial snapshot of selected settings and channel regions passed its stored checks. | Preserve calibration and other required unit-specific data by a trustworthy method. Establish coverage and a usable restore; do not use excluded failed files. |
| Recovery firmware | The separately stored official Ferrite v0.9.10 package matches the published SHA-256 and previously passed the pinned signature checker. | Establish and validate a recovery route for interrupted installation or a non-booting Z-Link application. A signed package alone is not a tested recovery method. |
| Z-Link application | An independent `no_std` library builds for the candidate target. | Implement and link the application, safe reset and fault behavior, board support, UI, storage and intended radio functions. |
| Package and testing | Host tests cover the core and the browser prototype. | Verify the actual target build, bootloader envelope, package integrity, size, protected storage and interruption behavior, using an appropriate test setup. |
| Hardware safety | TX-inhibit behavior is modeled in host code. | Establish electrical safe behavior, suitable power and bench monitoring. Tests requiring an installed image cannot be claimed before an actual installation. |
| Installation | Browser flashing is disabled and no Z-Link image exists. | Complete the gates above and obtain the user's explicit installation authorization. |

The snapshot verifier in `tools/verify_partial_snapshot.py` reads only the
named local partial snapshot. It validates its expected two regions, lengths,
encoded data, stored SHA-256 and CRC-32 values. These are self-declared,
unsigned integrity checks: the tool does not verify radio identity, live data,
calibration, snapshot atomicity, authenticity or restore capability. The
snapshot contains private radio data and stays outside this repository.

See [calibration preparation](CALIBRATION_PREPARATION.md) for the currently
blocked capture route and the comparison tool for two future fresh reads.

Do not flash a reader, restorer, test program, Ferrite package or Z-Link image
as part of these preparations. Any future hardware action must have its own
verified procedure and remain within the user's authorization.
