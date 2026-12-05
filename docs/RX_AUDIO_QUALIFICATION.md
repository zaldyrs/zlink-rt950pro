# Quantified RX and audio qualification

Baseline: be418e7, CI 47507942351 (2026-12-05).
190 automated tests passed: 163 Rust, 27 Python. Zero failed.
12 validation steps successful (excluding checkout, setup, cleanup and target installation).
No physical independent-firmware RX or audio tests executed. Test counts are not code coverage.

## Bench acceptance targets (proposed, not measured)

| ID | Test | Target | Evidence |
|---|---|---|---|
| RX01 | VHF NFM continuous | 10 min, zero unexpected resets | time-stamped log |
| RX02 | UHF NFM continuous | 10 min, zero unexpected resets | time-stamped log |
| RX03 | SI AM continuous | 10 min, zero unexpected resets | time-stamped log |
| RX04 | SI WFM continuous | 10 min, zero unexpected resets | time-stamped log |
| RX05 | A/B/C sequential watch | 100 complete rotations, no failed tunes or simultaneous amp enables | event log and GPIO trace |
| RX06 | Hold on activity | 20 signal arrivals, 20 correct holds | controlled RF source and event log |
| RX07 | Resume after loss | 20 signal removals, 20 correct resumes | controlled RF source and event log |
| AU01 | Local speaker test | 10 trials, 500 ms, start at 10% requested volume, audible with zero unintended RF | audio recording and RF monitor |
| AU02 | Mute and zero volume | 20 cycles, no audible output while muted | microphone measurement relative to noise floor |
| AU03 | VHF RX audio | 5 intelligible trials | known input and audio recording |
| AU04 | UHF RX audio | 5 intelligible trials | known input and audio recording |
| AU05 | AM RX audio | 5 intelligible trials | known input and audio recording |
| AU06 | WFM RX audio | 5 intelligible trials | known input and audio recording |
| AU07 | Receiver switch transient | 100 switches; measure mute interval and peak transient; limit to be set from hardware baseline | scope/audio capture |
| AU08 | Amplifier exclusivity | No simultaneous unintended amplifier enables | GPIO trace for all relevant operations |
| SF01 | TX inhibit | no measurable unintended emission during all tests | appropriate RF monitor/dummy load |
| SF02 | Calibration integrity | before/after CRC identical | private device backup |

Hardware tests remain blocked by unverified amplifier mapping, native audio binding and independent installable image. Do not use a microphone-injection DAC path for speaker testing. No invented measurement results. Sequential watch does not establish simultaneous multi-receiver capability. All durations and counts above are engineering targets, not specifications from the manufacturer. Record actual frequency, signal level, volume, elapsed time, errors, commit SHA, board revision and measurement equipment for every trial. Report unexecuted separately from failure. No private calibration bytes in GitHub.

Legacy result mapping: the former combined AU03 covers the new AU03-AU06;
the former AU04 transient test is now AU07. Preserve any historical evidence
under its original ID and record its equivalent current ID. AU08 makes the
existing RX05 amplifier-exclusivity condition explicit; it does not replace it.

## Offline persistent-BK iteration (2026-12-05)

The shared BK bus now has explicit begin, poll and stop calls, and the offline
native binding performs 1-16 samples after one tune. GPIO mapping, bus timing,
RF inhibit, shutoff and PLL behavior are not verified on hardware. Readback is
not proof of PLL lock. This binding is not connected to a persistent native
application loop. The ELF remains non-installable with invalid model tags.
Physical test counts and measurements remain zero/not run. No audio path,
watchdog, RF output or recovery behavior has been physically qualified.

## Silent native session binding (2026-12-05)

An offline-only ARM candidate now binds the existing receive session to the
BK and SI GPIO transports. It accepts one supported plan, runs 1-16 samples
using synthetic tick values, and attempts shutdown and board isolation. It
rejects amplifier enable, source unmute, and nonzero volume. The target binding is ARM-compiled and exercised on the host with simulated
GPIO responses; no actual MMIO has been exercised.
Synthetic ticks are not calibrated time, readback is not PLL lock, and a
software shutdown attempt does not prove the electrical receiver is off. It
is not a continuous native event loop or an installable image. Actual TX
inhibit, amplifier polarity, RF reception, audio and watchdog behavior are not
verified on a device. GPIO preparation failures require further review.

## Offline A/B/C native integration (2026-12-05)

The silent target binding can now run a finite synthetic A/B/C sequence through
its application coordinator: two simulated polls per VHF, UHF and WFM profile,
with shutdown between selections. Host tests exercise the same code using
scripted receiver buses, including failure on the second route switch. It is
sequential and not an on-device, timed, audible or sustained reception test.
The reset path remains diagnostic-only and the ELF remains non-installable.

## Bounded native input and display exercise (2026-12-05)

An offline-only target entry now binds the silent RX session to candidate
matrix input, encoder and partial-row display refresh. It accepts caller-supplied
A/B/C key positions rather than claiming a physical mapping. Host tests exercise
profile selection, one encoder detent, unchanged-view refresh suppression and
cleanup on input, display and backlight faults using simulated peripherals.
There is no calibrated real-time loop, verified input mapping, watchdog service,
speaker output, live RF proof or physical execution. It is not called by reset;
both model tags remain invalid. Power-sense polarity remains unverified.

## Receiver-read timing validation (2026-12-05)

The offline timed UI checks time again after receiver sampling before using a
sample. Counter/trace disable, clock loss, reversed time and sample-duration
excess latch the session and attempt isolation. A separate timed sequential
watch model uses sample completion time. Compatibility `tick` and `watch_tick`
assume instantaneous reads; the timed paths remain unqualified on hardware.
No software check can stop an RF output while the CPU is unable to execute.
