# RX and audio bench preparation (not an authorization to flash)

All results are pending. The existing reference ELF is deliberately
non-installable; do not run it on a radio. Before a controlled independent
firmware test, complete the candidate, image-layout, bootloader, timing,
watchdog, RF-inhibit and recovery gates and obtain explicit authorization for
its exact hash. Keep both independent calibration reads and recovery material
private. A prior successful recovery does not guarantee recovery after a new
interruption or restore missing factory calibration.

1. Record board revision, firmware SHA, test equipment and calibration dates.
   Check the current port and the available official recovery route without
   assuming the radio or its current firmware from prior notes.
2. Equip the bench with suitable RF monitoring and a dummy load, current-limited
   supply and a multimeter or oscilloscope. Establish RF and audio noise floors.
   If equipment is unavailable, leave the physical tests not run.
3. With power off and a reviewed, isolated test arrangement, independently
   establish the roles and active polarities of PB8, PE4, PE1 and PC9. Do not
   energize an unknown amplifier or enable a receiver or PA by inference from
   register readback. Record voltage, current and probe points.
4. After review and an authorized candidate, start with RF inhibited and audio
   muted. Use only a separately verified, isolated speaker source: proposed
   1 kHz, 500 ms, 10% requested volume, at most 20% for initial trials, with
   automatic shutdown. Do not use the microphone-injection DAC as a tone source.
5. Conduct RX01-RX07 and AU01-AU08 using the acceptance counts in
   `RX_AUDIO_QUALIFICATION.md`. Record frequency, supplied RF level, volume,
   elapsed time, audio relative to noise, switching transient, faults and reset
   count. Measure unintended RF and retain private before/after calibration
   evidence. A missing measurement is NOT RUN, not a pass.

Audio transient limits require a measured baseline. Sequential watch must not
be described as simultaneous multi-receiver operation. Separate authorization
and qualification are required before any TX activity.

The offline `candidate_si_gain_cycle` experiment exercises 1–16 muted gain/zero cycles, at 1–20% requested gain, using the native silent board binding. Both amplifiers remain disabled; scripted AM and WFM tests are not acoustic measurements. Do not run the invalid-tagged ELF on the radio.
