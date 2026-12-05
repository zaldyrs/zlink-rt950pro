# Preparation for a first Z-Link installation

**Status: not ready to flash.** This is a record of evidence and remaining work,
not a flash procedure or an authorization to install an image. No flashable
Z-Link image currently exists.

## Six remaining gate groups for a first controlled RX-only flash

To get earlier hardware evidence, target a separate first diagnostic milestone
described in [the diagnostic gate](FIRST_DIAGNOSTIC_GATE.md). This milestone
concentrates on boot, electrical safety, and recovery. A functional RX-only
release still requires the continuous receiver runtime below.

These are planning groups, not six guaranteed button presses. A failure or
new finding can add work. Physical RX/audio acceptance happens after the
first authorized test flash; it is not claimed as a prerequisite result.

1. **Native image:** Complete and review reset/startup, continuous receive
   control, clock/timing and watchdog handling. The A/B/C and input/display native sequences are
   finite, silent offline exercises, not a real-time operating loop. A read-only
   counter observer and bounded UI integration are prepared; clock and watchdog evidence remain open
   as detailed in [timing and watchdog audit](TIMING_WATCHDOG_AUDIT.md).
2. **Electrical safety and test setup:** Verify target identity, TX inhibit,
   GPIO safe levels, power and monitoring. Dummy load, RF/current monitoring
   and suitable power equipment have not been confirmed.
3. **Image and package protection:** Produce and independently review one
   exact RX-only candidate, including bootloader handoff, stack/disassembly,
   integrity, transfer and erase ranges, and protected regions. Current ELF
   tags are intentionally invalid; do not alter them merely to bypass a gate.
4. **Recovery and data:** Recheck private backups and signed recovery assets,
   and establish a credible procedure for an unbootable application. Earlier
   reader-to-Ferrite recovery does not prove every failure can be recovered.
5. **Final candidate preflight:** Verify exact image hash, target and port,
   physical setup, package boundaries, local backup and offline tool checks;
   resolve any discrepancy before proceeding.
6. **Specific authorization:** The user explicitly approves that exact image
   and procedure after the evidence is presented. No independent Z-Link image has been approved for flashing.

For TX, additional work includes an actual independent TX/PTT/PA driver and
fail-safes, per-frequency/power calibration and separate controlled RF bench
qualification. The present TX-policy simulation is not TX firmware.

| Gate | Current evidence | Still required |
| --- | --- | --- |
| Device and target | Ferrite v0.9.10 TX answered on the radio; the independent core compiles for the candidate Cortex-M4F target. | Verify the actual board and MCU variant, electrical safe states, memory map and bootloader compatibility. |
| Unit data | User-reported two fresh full SPI captures match one another, radio CRC and original calibration fingerprint; marker captured. | Keep private copies; establish a restoration strategy for loss or corruption. The locally stored post-recovery report has now been checked against the fresh calibration record, but it is historical rather than a live-radio check. |
| Recovery firmware | User logs show signed official Ferrite v0.9.10 recovery from the official reader; all nine hardware checks subsequently reported passed. | Recovery from an interrupted or non-booting Z-Link application remains untested. |
| Z-Link application | Guarded native diagnostic ELF links. [CI for fecb2d6](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47565122105) passed; local checks passed 238 Rust tests and 56 Python experiment tests. The RX loop supervisor uses a simulated backend. | Review physical reset/fault behavior, watchdog, electrical state and target validation; see [first diagnostic gate](FIRST_DIAGNOSTIC_GATE.md). |
| Package and testing | Host and ARM CI cover the diagnostic core, guarded ELF, extraction and offline decoded/BTF validators. | Verify the actual target build, bootloader envelope, package integrity, size, protected storage and interruption behavior, using an appropriate test setup. |
| Hardware safety | TX-inhibit behavior is modeled in host code. | Establish electrical safe behavior, suitable power and bench monitoring. Tests requiring an installed image cannot be claimed before an actual installation. |
| Installation | Browser flashing is disabled and no Z-Link image exists. | Complete the gates above and obtain the user's explicit installation authorization. |

The snapshot verifier in `tools/verify_partial_snapshot.py` reads only the
named local partial snapshot. It validates its expected two regions, lengths,
encoded data, stored SHA-256 and CRC-32 values. These are self-declared,
unsigned integrity checks: the tool does not verify radio identity, live data,
calibration, snapshot atomicity, authenticity or restore capability. The
snapshot contains private radio data and stays outside this repository.

See [calibration preparation](CALIBRATION_PREPARATION.md) for the fresh capture evidence and remaining limits.

Do not flash a reader, restorer, test program, Ferrite package or Z-Link image
as part of these preparations. Any future hardware action must have its own
verified procedure and remain within the user's authorization.

## Fresh local recovery recheck (2026-12-05)

A subsequent offline recheck used the public key from pinned Ferrite v0.9.10
source and passed the release checksum manifest signature, FFW digest and
internal signed package checks, and detached reader signature. Those checks
did not run a recovery procedure or read the current radio.

The two distinct 4 MiB SPI files match each other and their saved report; the
separate 4 KiB calibration captures match each other and the SPI calibration
slice. The local 16-byte marker has the expected length. The stored historical
post-recovery report matches the saved calibration record and reports a valid
header and radio CRC. The official recovery package matches its previously
recorded checksum. This is file consistency against saved evidence; the marker
contents, package signature and current radio were not reverified here. It does
not establish recovery from a future interrupted or non-booting Z-Link image.

The offline package preflight now also rejects invalid core exception-vector
addresses and nonzero reserved core entries. This is partial static evidence:
external IRQs, instruction execution and physical fault safety remain open.
