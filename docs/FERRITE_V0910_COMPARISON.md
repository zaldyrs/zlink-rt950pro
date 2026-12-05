# Ferrite v0.9.10 and independent Z-Link: pre-flash comparison

Compared 2026-12-06 against Z-Link source `68cb10210ac93a57c4e2df8952b0090f87e485bd`
(latest code tested by CI: `44042da02e6eef77b0cae354fd2668aa7ba45352`) and
Ferrite v0.9.10 commit `b5fd2a7baa71a3cea2b58ac99e045617849b8c73`.
The annotated tag object is `c89a51164d38e8ba1136a429e951b7624f908f58`.
This is source comparison, not an installation, RF measurement, or proof of
behavior on this particular radio. Upstream's own descriptions of operation
are not independent verification by this audit.

Ferrite's [license](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/LICENSE.md)
is PolyForm Noncommercial 1.0.0 with a required copyright notice; commercial
use requires a separate license. Use it as a reference under its terms, not as
a source or asset import into the independent Z-Link runtime. See
[license audit](LICENSE_AUDIT.md).

| Area | Ferrite v0.9.10 source | Z-Link source and evidence | Gap for first RX-only flash |
| --- | --- | --- | --- |
| Reset and fault | [Pre-init](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/firmware/src/main.rs#L44) calls [board safe state](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/firmware/src/board.rs#L111) before RAM initialization; fault paths call it too. | Guarded [native reset](../experiments/arm-link-smoke/src/candidate_native.rs) checks handoff, isolates DMA and quiesces interrupts before requesting RF-off; fault handling is experimental. | Review bad handoff, inherited DMA, RF-off and faults as a whole; prove the intended behavior against documented bootloader entry conditions, then measure electrical behavior with suitable equipment. Do not reorder blindly. |
| Clock, watchdog, runtime | [Board init](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/firmware/src/board.rs#L150) starts clock/time; [executor](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/firmware/src/main.rs#L221) starts scheduled tasks and services its watchdog. | Z-Link has an offline diagnostic loop and bounded RX exercises; counter and watchdog observations do not establish actual clock or watchdog state. See [timing audit](TIMING_WATCHDOG_AUDIT.md). | Independently design real-time ownership, timing, watchdog and fault behavior; validate under stalled/busy paths. |
| Radio receivers and audio | [Radio task](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/firmware/src/tasks/radio/mod.rs#L814) coordinates receiver hardware; [broadcast audio](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/firmware/src/tasks/radio/bcast.rs) arbitrates sources. | Independent BK/SI transports and silent, finite RX tests exist; no qualified continuous receiver or audible path on hardware. | Verify chip ownership, bus timing, RF routing, lock and amplifier/audio behavior with a controlled bench; readback does not prove reception or PLL lock. |
| Pins and accessory audio | [Board map](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/firmware/src/board.rs#L7) identifies two BK chips, SI4732 and panel; amplifier pins are marked likely and SI input semantics remain a bench question. | [Board control](../core/src/reference_board_control.rs) includes candidate pin levels including PC10 high; these are not electrically verified. | Confirm board revision, roles, polarity, startup transitions and accessory behavior. Upstream descriptions are hypotheses where marked likely. |
| Display, controls and UI | Ferrite has a live input/UI task and ST7789V panel mapping. | Approved visual reference and browser simulation exist; [LCD](../experiments/arm-link-smoke/src/candidate_lcd.rs) and input backends are offline candidates; the browser's memories and readings are local/synthetic. | Independently qualify bus timing, keys, encoder, display and native event loop; do not claim the browser preview runs on the device. |
| Firmware update and protection | [Development guide](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/DEVELOPING.md#L47) describes upstream packaging, and warns that a bare BTF omits SPI parts. | Offline validators and [invalid model tags](../experiments/arm-link-smoke/reference-layout.x) deliberately keep Z-Link non-installable; web flashing is disabled. | Establish independent packaging and transfer bounds, protect factory calibration and bootloader regions, review the exact resulting candidate and recovery path. Do not bypass invalid tags to claim readiness. |
| TX and advanced functions | Ferrite describes TX and APRS among its release features, subject to its own operating conditions. | TX is a policy simulation only; APRS, satellite, SDR, spectrum and waterfall in the browser are simulated. | First qualify RX-only. Independently implement and bench-qualify TX/PTT/PA and calibration with separate authorization; do not promise unverified SDR capabilities. |

## Priority review: reset ordering

The Z-Link experimental entry branches to `candidate_bad_handoff` and spins
if it sees an unsupported processor mode or privilege before executing
`candidate_rf_off_mmio`. On an accepted handoff it attempts DMA isolation,
stack/vector setup and interrupt quiescence before RF-off. Ferrite calls its
board safe state during pre-init. These are different sequences, not proof that
either sequence is electrically safe on this device. The unsupported-handoff
path cannot be treated as having inhibited RF. Resolve realistic entry modes,
stack/peripheral access and inherited DMA risks together, including what is
possible if safe GPIO access itself faults; verify the solution with failure
injection and independent review before any physical candidate.

## Practical sequence

Follow-up: an independent offline watchdog-supervision policy now models
fresh per-task progress and acknowledged feed permits; see the [timing audit](TIMING_WATCHDOG_AUDIT.md).
It does not change the reset ordering or qualify a watchdog on hardware.

1. Review startup, fault and bad-handoff paths against the exact upstream and
   MCU references; define testable independent invariants and unknowns.
2. Design and host-test bounded runtime, clock and watchdog ownership, then
   connect the existing independent RX/input/display pieces without enabling TX.
3. Close GPIO/audio identity and recovery/packaging gates using the documented
   bench and private backup evidence. Check reset, fault and interruption paths.
4. Only then produce and independently review an exact RX-only candidate;
   present its hash, procedure and remaining risks for explicit approval.
   TX is a separate later qualification.

Local checks on this comparison: the existing Rust host workspace passed and
the browser suite passed 26 tests. These are software tests, not hardware
acceptance. The last CI evidence is linked from the latest chat handoff.
