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
| AU03 | RX audio paths | 5 trials each VHF/UHF/AM/WFM, intelligible known input | audio recording |
| AU04 | Receiver switch transient | 100 switches; measure mute interval and peak transient; limit to be set from hardware baseline | scope/audio capture |
| SF01 | TX inhibit | no measurable unintended emission during all tests | appropriate RF monitor/dummy load |
| SF02 | Calibration integrity | before/after CRC identical | private device backup |

Hardware tests remain blocked by unverified amplifier mapping, native audio binding and independent installable image. Do not use a microphone-injection DAC path for speaker testing. No invented measurement results. Sequential watch does not establish simultaneous multi-receiver capability. All durations and counts above are engineering targets, not specifications from the manufacturer. Record actual frequency, signal level, volume, elapsed time, errors, commit SHA, board revision and measurement equipment for every trial. Report unexecuted separately from failure. No private calibration bytes in GitHub.
