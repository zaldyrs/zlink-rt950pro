# Diagnostic Alpha 01 programming cable observation

## Cable-only experiment | 12 December 2026

Code `e78cecf93d8417f1e84a9a240e75e52677c6c745` passed [push](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48976337120)
and [PR](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48976340750) CI.
Push job 150638555696 recorded 272 Rust and 87 Python tests passed.
The ARM reset call to candidate_cable_observe linked at 0x0800385e.
Synthetic frame decoding passed. Cable variant decoded size 22,468 bytes,
SHA-256 786e4a0e8a324d305a02f10a7c5be66095cb29e57d6d69f44371ba6a0162675b.
Original guarded BTF digest unchanged. No cable variant BTF exported.

Operator has the radio and a USB programming cable only. No ST-Link or
J-Link is available. Windows previously enumerated the CH340 on COM15.
This workspace cannot access that port. Do not repeat the previous probe.

The released offline Alpha 01 BTF has no cable reporter. The separate
`cable-observe` feature builds an invalid-tag ARM experiment only. Its
observer runs after the first successful RF GPIO acknowledgement and
before board setup changes PC10 or clock handoff changes UART timing.
The hardware mapping is based on the pinned [UART reference](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/firmware/src/hal/uart.rs).
The implementation is independent. No Ferrite files were changed.

The observer checks UART4 clock enable, PC10 mode, serial framing and idle
flags. It does not set a baud rate, configure pins, enable interrupts,
process input or write the watchdog. Only the UART data register receives
writes. One shared budget of 16,384 status polls covers output and drain.
No retry occurs on timeout. Timeout may truncate the frame. The result is
deliberately ignored so normal startup can continue. The extra work delays
board setup and requires independent timing and stack review.

A complete 32-byte record contains ZL, version 1, stage 1, six little-endian
32-bit fields (CRM configuration, UART divisor, masked option bits, divider
code, reload, update bits) and CRC32 over the preceding 28 bytes.
Use `python -B experiments/arm-link-smoke/decode_cable.py capture.bin`
on one saved record only. The decoder has no serial interface.
A valid frame reports early software progress only. It cannot prove RF
state, remaining watchdog time, LCD completion or the final stop. Silence
is inconclusive because inherited UART state and cable rate are unknown.
No real capture, physical startup or independent recovery test took place.
Physical startup NOT TESTED. Installation NO-GO. Do not use the original
Alpha stack numbers for this variant.
