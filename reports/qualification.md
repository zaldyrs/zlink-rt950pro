# Offline qualification snapshot — 2026-12-06

The checked-in JSON describes a full local test of guarded ELF load-mapping
changes on the branch based on documentation commit
`9d7289e1162d291010c751b93b3f6052dbfd9427`. A later CI result must be checked.

Local results: 226 Rust and 45 Python tests passed, none failed or skipped.
Amplifier fault cases: 30 initial-selection and 30 active-switch scenarios
passed in mocked registers. Two BK polling-error shutdown scenarios passed in a
mock. Neither proves electrical behavior. Native ARM reference ELF built and
its intentionally invalid model tags were verified. One pre-existing unused
method warning remains.

Physical independent firmware tests: zero; measurements not recorded. Release
and physical-flash decision: **NO-GO**. See the JSON and
`docs/RX_AUDIO_QUALIFICATION.md` for blockers and physical acceptance targets.

Thirty-three Rust integration tests execute the same silent native binding with simulated GPIO, including BK, SI AM and SI WFM polling, invalid requests, sequential A/B/C switching, and nine initialization, route and receiver communication fault scenarios. These do not exercise real MMIO or RF.

The RX reference and TX-policy-simulation variants both pass non-installable ELF layout and flavor checks. The latter contains no transmitter driver and is not a TX firmware release.

The bounded native UI exercise uses simulated inputs and display callbacks, including six input/display failure scenarios; it has no validated clock or device execution.

Cycle-counter and watchdog readiness remains open; see `docs/TIMING_WATCHDOG_AUDIT.md`. The new native observer is read-only and tested with fake registers only.

A bounded native UI variant consumes simulated DWT timing; tests cover stalled, excessive-gap and disabled counter cases. Hardware timing and watchdog state remain unverified.

Timing review added post-read sample-duration validation, repeated counter-enable checks and completion-based watch scheduling. These use mocks and do not establish hardware safety.

A local fresh-bundle consistency check passed for the separate SPI and calibration captures, saved post-recovery report, marker length and recorded recovery checksum. It was not a new radio read, signature verification, marker-content check or restore test.

Offline preflight checks core exception-vector range, Thumb alignment and reserved-zero entries with 43 synthetic rejection cases. External IRQs and actual handler execution remain unverified.

Seven synthetic ELF load-mapping rejection cases pass; this does not verify bootloader or physical behavior.
