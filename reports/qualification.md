# Offline qualification snapshot — 2026-12-05

The checked-in JSON describes a local full test after the preflight change was
replayed onto remote RX safety commit
`39633073ee6ab83f9247584865b874c5741b189c`; it is not a claim that this
snapshot is the latest CI result. GitHub Actions now generates a separate
`qualification-report` artifact from the actual Rust and Python test logs and
records the tested checkout SHA. The report is produced only after all earlier
workflow steps pass. Missing or failed Python summaries are rejected.

Local results: 212 Rust and 40 Python tests passed, none failed or skipped.
Amplifier fault cases: 30 initial-selection and 30 active-switch scenarios
passed in mocked registers. Two BK polling-error shutdown scenarios passed in a
mock. Neither proves electrical behavior. Native ARM reference ELF built and
its intentionally invalid model tags were verified. One pre-existing unused
method warning remains.

Physical independent firmware tests: zero; measurements not recorded. Release
and physical-flash decision: **NO-GO**. See the JSON and
`docs/RX_AUDIO_QUALIFICATION.md` for blockers and physical acceptance targets.

Twenty-one Rust integration tests execute the same silent native binding with simulated GPIO, including BK, SI AM and SI WFM polling, invalid requests, sequential A/B/C switching, and nine initialization, route and receiver communication fault scenarios. These do not exercise real MMIO or RF.

The RX reference and TX-policy-simulation variants both pass non-installable ELF layout and flavor checks. The latter contains no transmitter driver and is not a TX firmware release.

The bounded native UI exercise uses simulated inputs and display callbacks, including six input/display failure scenarios; it has no validated clock or device execution.

Cycle-counter and watchdog readiness remains open; see `docs/TIMING_WATCHDOG_AUDIT.md`. The new native observer is read-only and tested with fake registers only.

A bounded native UI variant consumes simulated DWT timing; tests cover stalled, excessive-gap and disabled counter cases. Hardware timing and watchdog state remain unverified.

Timing review added post-read sample-duration validation, repeated counter-enable checks and completion-based watch scheduling. These use mocks and do not establish hardware safety.

A local fresh-bundle consistency check passed for the separate SPI and calibration captures, saved post-recovery report, marker length and recorded recovery checksum. It was not a new radio read, signature verification, marker-content check or restore test.

Offline preflight checks core exception-vector range, Thumb alignment and reserved-zero entries with 43 synthetic rejection cases. External IRQs and actual handler execution remain unverified.
