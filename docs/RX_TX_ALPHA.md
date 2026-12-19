# RX/TX staged delivery and first-flash decision

User reports antenna connected and asks to prepare both RX and TX. This
is not evidence of dummy load, calibrated power measurement, SWR, or
permission to radiate on a particular frequency. No hardware action or
installation artifact is authorized by this document.

## Release stages

1. Guarded diagnostic: existing non-installable ELF. Complete bootloader,
   watchdog, reset/fault and recovery evidence; controlled bench review.
2. RX Alpha: first physical candidate only after stage 1 safety gates.
   Single active RX path, BK VHF/UHF NFM, SI AM/WFM, profile switching,
   scan, volume/squelch. Validate actual transport, cold initialization,
   receive audio and RF isolation. Do not link any transmit backend.
3. RX/TX Alpha: initially manual VHF/UHF FM, per-frequency and power
   calibration, explicit allowed frequency policy, verified PTT input,
   time-out timer, PA-off fault and unkey, independently reviewed switching.
   No HF TX, crossband, VOX, satellite duplex or APRS automatic TX initially.

## TX prerequisites

- Verified calibration integrity is not a calibrated power/deviation table.
- Independent review of PA drive, receive/transmit select polarity, relay,
  chip TX state readback and unkey behavior. Start with PA held inactive.
- Bench test with rated 50-ohm dummy load and suitable RF power/current
  monitoring; measure power, occupied bandwidth/deviation, spurious output
  and fault/reset behavior. Antenna testing only after bench pass and within
  applicable authorization, equipment limits and permitted frequencies.
- No default wideband TX permission. Read-only RX coverage does not imply TX
  capability or permission. PTT held at boot cannot initiate TX.
- Specific candidate package, verified exact erase extents, independent
  disassembly review, recovery evidence and explicit artifact approval.

## Current software work

The pure tx_interlock module returns simulated decisions only. It checks
explicit evidence flags, release-before-key, single PTT, timing, unchanged
request, loss of permission and fault latch. No hardware transmit driver or
PA actuation exists, and the old RadioState transmit refusal is unchanged.
Flags are test inputs, not independently verified evidence. Timing checks
cannot stop actual hardware if firmware stalls.

The rx_wire module validates restricted BK read/write frame encodings,
per-chip identity read alignment and SI FM/AM command shapes. It is not
a physical bus. Its register whitelist deliberately rejects generic REG31
writes; the previous BK NFM subset needs a reviewed full register profile
before it can use this transport. No activation or TX register writes.

Reference sources:
- https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/drivers/bk4829/src/wire.rs
- https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/crates/ferrite-core/src/path.rs
- https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/firmware/src/board.rs

No real radio has executed Z-Link code. No BTF is produced. Both invalid
bootloader tags remain. See FIRST_DIAGNOSTIC_GATE.md.

## Physical BK read-only candidate and TX calibration review

Added an independent pin-level read transaction with two consistent ID reads
per chip, separate alignment, bounded register allowlist and cleanup. An ARM
GPIO adapter is retained for offline inspection only; it is not called by
reset, does not send register writes or enable RF paths. Actual pin ownership,
clock timing and chip response are unverified. SI physical bus remains open.
The TX calibration evidence model checks exact frequency/power and existence
of measurements, not acceptance limits or legal permission. It is not wired
to TX interlock or hardware; no device-specific offsets guessed or data read.
Five new host tests. Both invalid tags unchanged.

## SI4732 physical command transport candidate

Added an independent open-drain bit-level wire transport with fixed SI address,
command allowlist, bounded clock stretching, ACK/NACK handling and response
length checks. Three new mock tests cover normal commands, NACK, timeout,
forbidden commands and status reads. An ARM GPIO adapter for PB6/PB7 and PA6
is retained only for offline inspection. Its identity exercise performs
FM/AM power-up, revision validation and power-down, then holds reset low.
No tuning, antenna switching or speaker output. Actual pullups, bus ownership,
reset timing, clock and physical behavior remain unverified. Neither receiver
candidate is called from native reset. Both invalid model tags unchanged.

## Receiver integration candidate

The diagnostic report now renders BK0/BK1/SI identity status in its footer.
A separate retained offline entry coordinates probes and renders the report;
normal reset still does not run these probes. The SI probe is skipped unless
both BK IDs respond. BK pin/cleanup errors stop the combined probe and cleanup
failure latches the bus instance. Identity acknowledgement is not RF reception.
A separate mock route controller models inhibit/mute/isolate/stop before
route preparation, muted tune and RX connection, with cleanup on failure.
It initially rejects BK AM/HF and SSB; no physical route or audio actuation.
Four additional host tests. Both invalid model tags unchanged.

## Offline tuning integration

BK: restricted idle-only frequency staging on the shared serial transport,
with ID, power-off and exact register readback. No active receive or transmit
power write is available through this interface. The complete cold-start
profile remains open; the reference table contains RX/TX shared settings.
SI: retained isolated AM/WFM power-up, tune, frequency confirmation, quality
and power-down exercise, with reset asserted on return. No antenna/audio
routing. Pure board route map records reference SI input selection and single
VHF/UHF RX selection; no hardware route writes. BK HF deferred. Three new
host tests. No entry is reachable from native reset; invalid tags remain.

## Muted BK receiver exercise and physical route candidate

The BK wire now accepts a limited reference NFM AGC/filter/LDO/mute subset
with idle power readback before every configuration write, exact value
readback, and an explicit REG31==0 precondition (no REG31 write). A bounded
muted RX sample exercise attempts power-off, then independent board isolation.
This is not a full cold-start profile or PLL lock proof; unverified shared
register values are deliberately not imported. No audio amplifier activation.
The target-specific RX selector adapter uses break-before-make, permits only
reference receive and SI switches, never raises TX/PA or HF/relay selects.
Four new host tests. Offline retained entry is not invoked from reset.
Both invalid model tags remain; no physical execution permitted.

## RX session and SI audio control

Added mock session orchestration for tune, volume, signal sampling, squelch,
source mute, speaker amp, retune and shutdown. Four new tests including SI
volume/hard mute property validation and session fault injection. SI physical
candidate now has a finite four-sample routed monitor, hard-muted at zero
volume, with reset and isolation on exit; no speaker enable. BK exercise
checks both chips are off before connecting a route; shutdown-unconfirmed
is returned if power-off cannot be verified. Sample timestamps in the
mock session assume synchronous fresh backend reads; physical timing and
watchdog remain unverified. PB8/PE4 speaker stages and accessory/PA15 routing
need independent board review. All native RF exercises remain unreachable
from normal reset. Both invalid tags remain. No installable image.

## Independent RX and TX-policy offline variants (2026-12-05)

Two ARM reference variants are prepared: the default RX-oriented ELF and the
`tx-policy-sim` ELF. Both retain deliberately invalid model tags and must not
be flashed. The latter contains only a synthetic, offline TX-interlock exercise;
it has no PTT hardware, microphone, transmitter, PA driver or real TX
capability. The verifier checks the simulator symbol is absent in the default
variant and present in the simulation variant, and validates the protected
reference layout and invalid tags in both. This does not verify electrical
behavior or prove that a binary is ready for the radio.

The simulated interlock now requires a matching frequency and power setting in
its bench record and frequency permission input. It stops if those inputs no
longer match, the request changes, or timestamps repeat or go backwards. The
record contains test flags, not actual measured values or reviewed limits;
matching it does not prove calibration or grant permission to transmit. Radio
TX remains unavailable until the actual independent TX driver, RF-path review,
calibrated timing, hardware fail-safe and separate bench qualification exist.
