# Diagnostic Alpha 01 programming cable observation

## Local radio identity comparison | 13 December 2026

Code `2597ee5593f4f131011ffd91ab8eb8a405f1d19b` passed [push](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/49023102211)
and [PR](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/49023106718) CI.
Main job 272 Rust and 92 Python passed. Windows job 10 passed using simulated
serial responses. Both guarded BTF digests remained unchanged.

The Windows helper now separates port access from identity. With no options
or with `--check-port`, identity_status stays not_checked. For Ferrite in
normal mode, use `py -B check_com15.py --identify` in the extracted USB
folder with the updated script. The standalone download is named
`zlink_identity.py` and can also locate the original extracted folder under
Downloads. Keep the other serial clients closed.

Use the 20-character Unique ID shown in Ferrite About or an independent
private record of the intended radio. Enter it only at the hidden local
prompt. The helper checks the guarded BTF and adapter first and sends only
Ferrite Link v1 HELLO and INFO at 115200 baud. No firmware writes, PIN
attempts, keying or reboot. Opening a port can affect driver control lines.
The comparison uses the 12-byte MCU UID and checks framing, CRC, response
sequence and version/build consistency. Output does not disclose the UID
or callsign. See the pinned [protocol reference](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/tools/ferrite_link.py).

Only uid_match sets device_identity_verified to true. uid_mismatch means a
different ID was reported. unconfirmed means the query was inconclusive.
A UID match is not cryptographic authentication or proof of backup binding.
Installation remains blocked independently. The operator subsequently ran the live
Windows check on COM15. Ferrite Link closed after returning a UID match
(`device_identity_verified=true`, `identity_status=uid_match`). The guarded
USB package matched (`package_match=true`). Identity is complete for this
session. No UID was recorded. No flash was authorized or performed.
Physical startup NOT TESTED.

## Windows COM15 operator result | 13 December 2026

The local helper matched the guarded Alpha 01 USB BTF and opened the
CH340 on COM15 read-only, then closed it. Local port access confirmed.
No data exchange or device identity check occurred. No remote handle
was established. Do not repeat enumeration, port opening or replay for
this checkpoint. The helper reports BLOCKED because it recognizes only
the offline package and has no installation path.

Physical startup NOT TESTED. No flash authorized. Remaining work concerns
the inherited clock and watchdog budget, early RF behavior, independent
fault observation and recovery. A separately qualified candidate is needed.

## Local COM15 access boundary | 13 December 2026

Code `0e3712f09efd0a1c50110e053efa1f2a0742704d` passed [push](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/49022373595)
and [PR](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/49022378348) CI.
The main job passed 272 Rust and 92 Python tests. The separate native Windows
job passed four tests with real API bindings and simulated serial handles.
Both guarded BTF checks passed. No access to an operator device is implied.

The controller in this session has no Windows serial device, USB bus or
existing bridge. The local helper is for the PC attached to the CH340.
It checks the exact guarded USB BTF before allowing the optional port probe.
Run `py -B check_com15.py --check-port` from the extracted USB package
with the helper present. With no arguments it only validates the package.
The probe checks adapter identity, requests an exclusive GENERIC_READ
handle to COM15 and closes it. There is no data transfer, DCB configuration,
network forwarding or firmware programming. Opening a serial device can
still affect driver control lines. Close conflicting serial applications first.

A local handle is not a remote connection. A previous successful Ferrite
session is historical evidence. Opening COM15 cannot qualify Alpha startup
or establish a watchdog deadline. No change to the existing USB BTF or
its installation guards. Keep Ferrite running normally. Physical startup
NOT TESTED. No live hardware test or installation was performed by CI.

## Windows USB record replay | 13 December 2026

PASS for offline decoding. The operator ran `py -B capture_cable.py --replay synthetic.bin`
in the extracted USB archive. The reported early_gpio_ack matches the packaged
32-byte Rust host mock. Independent archive inspection confirmed the CRC32,
CRM value 0, UART divisor 521 and four zero watchdog fields. The built-in
Python self-test deliberately uses a different fixture (4, 1, 4095, 0).
Neither fixture describes the connected radio. Remaining time is unknown.

This completes the Windows replay check. No repeat needed. File replay did
not open COM15. Live UART, final stop and physical startup remain NOT TESTED.
The next evidence must come from hardware or independently verified handoff
records. Ferrite does not emit this frame. Keep the guarded BTF offline.
No flash authorized.

## Guarded USB BTF | 13 December 2026 Jakarta

Code `44e15a90446f315da67989dabccbd55c04979512` passed [push](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/49021260465)
and [PR](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/49021263903) checks.
272 Rust and 92 Python tests passed. The [USB offline archive](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/49021260465/artifacts/16637365278)
contains the first exported guarded cable BTF, metadata, offline receiver
and a synthetic record. This supersedes earlier no-export notes.
Independent download checks confirmed ZIP and image digests, 112 vectors,
both invalid model tags, zero key block, 60 padding bytes and sample CRC.
Cable image 22,468 bytes, BTF 23,552 bytes. BTF SHA-256
`80611f4a08f363bd89f99d18705419d429f44539d6c6637024884bcbfc6bcf77`.

The operator reports a USB connection. COM15 is unavailable in this workspace.
No live capture or radio action. Physical startup NOT TESTED. Release NO-GO.
Do not flash. Only the cable variant includes the UART observer. Existing
Ferrite cannot produce this record.

## Windows self-test and cable stack | 12 December 2026

Operator reported that the Windows utility returned "synthetic self-test (no port opened)"
and all five test_cable unit tests passed in 0.170 s. These five repeat
host tests on Windows and are separate from CI totals. The displayed
early_gpio_ack and watchdog fields were fixture data. Neither COM15 nor
the radio was exercised by these commands. No need to repeat them.
The installed Ferrite firmware and original guarded BTF do not emit this
diagnostic record. Do not use serial silence as a health test.
Physical startup NOT TESTED. No flash or recovery action occurred.

Code `a53feecc8d8bbc7525bb9ccd2019473b8748e108` passed [push](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48977021193)
and [PR](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48977024784) CI.
272 Rust and 91 Python tests passed. Push job 150640750340 modeled
17 call entries using the linked cable fault address. Observer depth 68
bytes, peak 960 bytes. The observer returns before board preparation,
so its frame does not add to the LCD peak. Alias lifetimes and exception
nesting remain unverified. Guarded cable image unchanged. Release NO-GO.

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

## USB capture and linked checks | 12 December 2026

Code `d673a930532a47f6684b3bfdeff3930d4d41ebe3` passed [push](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48976673262)
and [PR](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48976676984) CI.
272 Rust and 90 Python tests passed. The cable-specific reset sequence,
guarded image digest and observer-only 68-byte stack frame passed.
Whole-path hardware usage remains unverified. Host stream tests cover
fragmentation, noise, corrupt frames and timeout. Rust synthetic replay passed.
The extracted Windows utility passed offline tests under Linux. Windows
COM15 has not been opened here. Neither Ferrite nor the guarded Alpha 01
BTF emits this record. No cable firmware exported. Physical startup NOT TESTED.
Release NO-GO. USB tool ZIP SHA256
`9a2ed65a93c437cc9b2ca38608f3b05a3b0f653f9e23545050d0398c5ead89e6`.

# Z-Link USB Diagnostic | Alpha 01

Windows tools from commit d673a930532a47f6684b3bfdeff3930d4d41ebe3. No firmware, installer or radio commands included.

## Run now

Extract the ZIP. Open PowerShell in the extracted folder and run

    py -B capture_cable.py

This synthetic self-test uses Python 3.9+ and opens no port. The source
field must read "synthetic self-test (no port opened)". Simulated register
values do not describe the radio. Run the regression suite with

    py -B -m unittest test_cable

## File replay

    py -B capture_cable.py --replay capture.bin

Accepts exactly one 32-byte frame. A CRC checks accidental corruption only.
A saved file cannot authenticate a device or establish a successful startup.

## Future passive capture

Only a separately qualified observer-equipped build can generate this frame.
Current Ferrite and the original guarded Alpha 01 BTF do not implement it.
Keep Ferrite installed. No live capture is requested now.

For an authorized future run, pySerial is needed only in live mode. Example
syntax for a known matching line rate and COM port follows. The baud is
illustrative. The actual inherited UART rate has not been established.

    py -B capture_cable.py --listen COM15 --baud 115200 --seconds 10 --save-frame capture.bin

Do not use concurrently with a flasher, terminal or other port owner.
The tool checks the CH340 VID and PID, requests DTR and RTS off before
opening, reads only, then closes after one valid record or timeout.
Drivers can toggle control lines on open. No firmware commands are sent.
The optional output file must be new. Only a valid frame is saved.
The adapter ID does not identify the radio. Silence is inconclusive.
A valid early GPIO acknowledgment cannot verify RF state, clock rate,
remaining watchdog time, display completion, final stop or recovery.
Physical startup NOT TESTED. No flash authorization.
