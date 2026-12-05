# Offline qualification snapshot — 2026-12-05

The checked-in JSON describes a local working-tree test based on commit
`086ca134f0aed09cd9f76d43bc58e891995b95de`; it is not a claim that this
snapshot is the latest CI result. GitHub Actions now generates a separate
`qualification-report` artifact from the actual Rust and Python test logs and
records the tested checkout SHA. The report is produced only after all earlier
workflow steps pass. Missing or failed Python summaries are rejected.

Local results: 168 Rust and 31 Python tests passed, none failed or skipped.
Amplifier fault cases: 30 initial-selection and 30 active-switch scenarios
passed in mocked registers. Two BK polling-error shutdown scenarios passed in a
mock. Neither proves electrical behavior. Native ARM reference ELF built and
its intentionally invalid model tags were verified. One pre-existing unused
method warning remains.

Physical independent firmware tests: zero; measurements not recorded. Release
and physical-flash decision: **NO-GO**. See the JSON and
`docs/RX_AUDIO_QUALIFICATION.md` for blockers and physical acceptance targets.
