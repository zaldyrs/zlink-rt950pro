# First diagnostic flash — evidence gate

Status: BLOCKED. No installable image or radio action authorized by this file.

## USB reset checks | 13 December 2026

Code `74306b14862694ef0a07b4f337a879e67b1ad4ca` passed [push](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/49024770578)
and [PR](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/49024774458) CI.
ARM builds passed with 272 Rust, 95 Python and 10 separate Windows tests.
Both guarded BTF checksums remained unchanged. USB export now checks
the cable variant's exception targets, stop loops, CONTROL and MSP writes,
VTOR store, barriers and fault entry. Local USB bytes passed and 12
single-byte mutations were rejected. This checks linked bytes only.

COM15 UID match already recorded. Use native Windows locally for future
device work. This cloud session has no serial passthrough. No radio I/O.
Physical startup NOT TESTED. Installation BLOCKED pending clock and
watchdog evidence, stack and fault review, monitored RF and current
setup, independent stop observation and separate candidate review.

## Alpha 01 instruction extent review | 13 December 2026

Commit `33431f0cf4c173b9a5432c72d6afd5754f73c2f1` rejects incomplete 32-bit Thumb
instructions at reset, core and external IRQ entry points. Previously 24
truncation cases were accepted. All 19 local decoded and BTF tests passed
after correction. Instruction length alone does not establish execution.
[CI](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/49024042823)
and [CI](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/49024047597)
both passed including ARM compilation, 272 Rust, 94 Python and 10 separate
Windows tests. Both guarded BTF hashes are unchanged.

The standalone USB BTF equals the archived copy. Package, transfer and
decoded hashes matched cable.json. Preflight reached the intentional
missing model tag rejection. No tag edits, radio access or flash.
Physical startup NOT TESTED. Installation BLOCKED. Resolve inherited
clock and watchdog margin, stack and exception assumptions, early RF
behavior and monitored stop/fault observation before release review.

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

## Cable-only experiment | 12 December 2026

Code `e78cecf93d8417f1e84a9a240e75e52677c6c745` passed [push](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48976337120)
and [PR](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48976340750) CI.
Push job 150638555696 recorded 272 Rust and 87 Python tests passed.
The ARM reset call to candidate_cable_observe linked at 0x0800385e.
Synthetic frame decoding passed. Cable variant decoded size 22,468 bytes,
SHA-256 786e4a0e8a324d305a02f10a7c5be66095cb29e57d6d69f44371ba6a0162675b.
Original guarded BTF digest unchanged. No cable variant BTF exported.

USB cable only, no debugger. See [observer limits](ALPHA01_CABLE.md). No live evidence.

## Operator update | 12 December 2026

The operator reports normal operation under Ferrite and requests skipping
startup power measurements, the dummy load and RF power meter. Record power
and RF behavior as unmeasured. No repeat Ferrite or backup checks requested.
Alpha 01 physical startup remains NOT TESTED. No change to the offline-only
BTF, release decision or installation authorization.

## Alpha 01 guarded BTF export | 12 December 2026

**Offline inspection only. Do not flash.** Physical startup NOT TESTED.
Code `078323eb6ca81eb25e25cd23519703ef0008667c` passed [push](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48974072953)
and [PR](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48974076503) CI.
269 Rust and 85 Python tests passed. [Guarded artifact](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48974072953/artifacts/16616657162)
contains the BTF, audit JSON, SHA256SUMS and README. The downloaded ZIP
matched the Actions archive digest. The BTF was independently checked
for both zero model tags, zero key block, size 23,552 bytes and SHA-256
`c0785c5f719ac41c3cab5a7bc2fa631e1b93eb41eddf816cbf0967b352bbb4bf`.

This supersedes earlier in-memory-only delivery. Only the exact guarded
baseline is exported. No firmware logic changes, device writes or release
approval. Handoff timing, early RF state, stack and recovery limitations
remain as recorded.

## Operator recovery consistency check | 12 December 2026

PASS from the operator's local Windows script. Both 4 MiB SPI files matched
each other and the historical CRC32. The raw calibration sector matched its
recorded CRC32. Layout header size and equality passed. The 16-byte marker
was checked for size only. Both recovery firmware copies matched and had
the expected size. The historical report confirmed all four flags for header
validity, radio CRC, preserved calibration fingerprint and header equality.

No signature recheck, live radio access, restore attempt or flash authorization
occurred. The result establishes local file consistency only. Keep prior
signature and probe evidence historical. Do not repeat completed radio tests.
Next resolve inherited clock and watchdog timing and early RF behavior.
Independent recovery after application failure remains untested.
Physical startup NOT TESTED. Guarded Alpha 01 remains NO-GO.

## Smaller first candidate

Scope the first candidate to startup, RF inhibit, a minimal status indication
and a bounded stop. Keep receiver tuning, audio, persistence, and full UI out
of this candidate. If a measurable status signal replaces the display and
keypad, defer their qualification to the RX-only milestone. The initial bench
test can then focus on boot, reset and fault behavior, and recovery.

Run two preparation tracks in parallel:

- Firmware and package: review the reset paths and their inherited state,
  make the diagnostic dependency list explicit, and verify the exact transfer
  and erase plan against the protected ranges before proposing a package.
- Bench and recovery: arrange a monitored bench, confirm bootloader entry
  without issuing update writes, and prepare the verified signed Ferrite
  fallback and fresh private backups. The
  [Ferrite guide](https://ferritefw.dev/manual/) documents the upstream
  interrupted-install behavior. Confirm the route for this candidate and radio.

Bring both tracks together for exact-image preflight and separate approval.

Before the first run, review the bootloader entry assumptions and failure
paths, confirm the fallback and prepare the equipment to detect RF, current
and the diagnostic stop state. Use the first monitored run to obtain Z-Link
startup and watchdog measurements. These are acceptance results for the run.
Display, keypad, audio and continuous receive checks apply to the later
RX-only firmware milestone.

## Confirmed offline and recovery evidence

- Two independently captured fresh SPI backups and calibration fingerprint
  agreed in user logs; official signed Ferrite reader-to-Ferrite recovery
  succeeded, with nine post-recovery hardware checks reported passed.
- Public CI at 148c456 passed the linked guarded native diagnostic, polling,
  offline extraction, package checks, DMA/clock handoff and fault candidate. New commits require their own CI.
- Default stock restore padding is not permitted for Z-Link. The existing
  pinned uploader documents an as-is mode; exact transfer and erase extents
  must be checked against a specific future image.

## Open blockers and acceptance evidence

| Gate | Required evidence |
| --- | --- |
| Electrical safe state | Independent board review plus suitable RF dummy load, calibrated RF monitoring and current monitoring; observe startup and fault behavior without relying on software indicators. |
| Bootloader handoff | Establish privileged Thread mode, MCU variant, memory map and actual interrupt/DMA/watchdog state. Candidate early DMA isolation and internal oscillator selection are not hardware-tested. |
| Watchdog | Establish whether WDT is already running or hardware-enabled via option configuration, its prescaler/reload and worst-case diagnostic latency. Do not start, blindly feed or write option bytes to hide an unverified watchdog condition. |
| Physical display/input | Deferred to the RX-only milestone. The boot-stop build uses neither subsystem. |
| Recovery | Confirm practical non-booting-app recovery path and preserve verified local backups; previous reader-to-Ferrite restoration is not proof of recovery from all faults. |
| Package | Independently review native disassembly and stack use; exact candidate decoded/transfer hashes, model tags, BTF key block and bounded block/erase plan. No marker, bootloader or external SPI writes. |
| Authorization | Explicit approval of specific validated artifact and recovery procedure before any flash. |

## User-side bench preparation (not a flash instruction)

Keep the working Ferrite radio and private backups unchanged. Identify whether
a 50-ohm dummy load rated for the radio's maximum possible RF output and
frequency range, appropriate RF power monitoring, and a current-limited bench
supply or suitable battery-current monitor are available. A second receiver
is supplementary only. No destructive read, option-byte write or radio
disassembly is requested here. A technician with appropriate equipment may
be needed if the available equipment cannot establish electrical safety.

## Equipment availability update (user confirmation)

The latest equipment check confirmed a programming cable only. COM15 has
already returned a valid bootloader reply. The first diagnostic's completion
and fault stops are currently observable through a debugger. Bench review
still needs access to that observation or an independently reviewed status
signal, plus RF and current monitoring to measure startup and fault behavior.

Verified recovery package and fresh SPI backups available. RF dummy load,
calibrated RF monitoring, multimeter/current monitor and current-limited
supply are not confirmed. Continue offline work only. Do not substitute
software acknowledgements or backups for bench evidence. No hardware action
is requested and no purchase is necessary for offline development.

## Watchdog evidence and private recovery recheck

Pinned Artery headers document FLASH USD bit 2 (0 = auto-start enabled),
USD error bit 0, WDT divider/reload/update status and historical reset flags.
Pinned Ferrite hal/wdt.rs documents its software-started watchdog, reset
semantics and 30–60 kHz reference LICK range. Neither source establishes
this unit's option state or active watchdog counter. A new pure decoder and
unreachable read-only observer support future evidence collection. No WDT
commands, feeding, option writes or activation occur. A full reload interval
estimate is not remaining time and is not proof of safe latency.

The private recovery verifier in experiments/arm-link-smoke compares both
full SPI files, previously recorded SHA-256, calibration CRC and signed
recovery package's previously recorded SHA-256. It opens no radio and prints
only pass/fail fields, never bytes/digests. Use only fresh verified backup
files, not failed historical captures. It does not verify package signatures
or prove restoration; use prior independent signature verification evidence.

## Antenna-connected update

User reports antenna attached and requests RX/TX preparation. Antenna does not
replace the unconfirmed controlled bench setup. First physical deployment is
still blocked on electrical and recovery evidence and a specific validated
image. See RX_TX_ALPHA.md for staged RX/TX acceptance gates.

## Local fresh-bundle recheck (2026-12-05)

Fresh SPI and calibration files, marker length, saved report consistency and
recovery-package checksum were rechecked offline. The new verifier rejects
aliased calibration paths and inconsistent saved post-recovery evidence. It
prints no private hashes, CRCs or raw bytes. Its successful result is not a
new radio read, marker-content verification, package signature verification or
proof of restore from an interrupted application. Do not use failed backups.

## Core exception-vector preflight (2026-12-05)

The offline decoded/BTF preflight now requires each non-reserved Cortex-M core
exception handler to be a Thumb address whose first full halfword lies inside
the decoded application code range. Reserved core entries must be zero. This
rejects obvious jumps into the bootloader, protected marker and malformed
addresses, even if the package and decoded hashes match. The check does not
verify instruction semantics, external IRQ vectors, actual memory mapping,
stack use, physical fault behavior or authorization. Synthetic tests only;
the current ARM experiments retain invalid tags and are not flashable.

## Guarded ELF load mapping check — 2026-12-06

The offline reference ELF verifier now requires allocated sections to map to
one matching load segment with consistent file and virtual offsets. It rejects
writable or non-readable load segments, executable metadata, missing code
execute permission, malformed alignment and overlapping file or address ranges.
Mutation tests reproduced four prior missed cases, then passed after the fix.
These checks verify ELF structure only, not the target bootloader's behavior,
physical execution, stack usage, RF safety or a flashable firmware package.


## Consolidated readiness checkpoint — 2026-12-08 (Jakarta)

**Decision: NO-GO for physical flash. Offline evidence complete for the
listed checks only; not a candidate approval.**

Verified code baseline: `74607320104c40b935e53abe06cd38fdf550f4bb`.
Both [CI 47932370563](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47932370563)
and [CI 47932358971](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47932358971)
completed successfully. The first run's individual job steps were inspected:
host Rust tests, Python regressions, independent boundary check, ARM check
and release build, linked reference ELF, RX-only/TX-policy-simulation flavor
checks, guarded boot-stop build/disassembly/extraction and qualification-report
generation all succeeded. The qualification-report artifact exists (ID
16109473309); its contents and exact test totals were not independently read.

| Evidence | Result | Limitation |
| --- | --- | --- |
| Guarded boot-stop linked control flow | CI PASS | Static checks, not actual MCU execution |
| Pre-MSP stackless checks | CI PASS | No maximum stack-depth or exception-frame proof |
| ELF sections, vector bounds, invalid tags | CI PASS | Reference addresses only |
| Decoded transfer/erase extent and BTF checks | CI PASS | Synthetic/reference checks; no exact installable artifact |
| Supervised muted BK VHF/UHF and SI AM/WFM | CI PASS | Host-only simulated buses and clock; not part of boot-stop |
| Calibration and SPI backups | Historical verification | Private local files not re-read in this review |
| Official signed fallback restoration | Historical verification | Not recovery from non-booting Z-Link |
| Bootloader communication | Historical valid reply | Independent entry after failed app not demonstrated |
| RF, current and stop-state monitoring | Unconfirmed | Requires appropriate monitored bench |
| Actual watchdog, inherited MCU state | Unknown | No hardware measurements in CI |
| Specific firmware authorization | Absent | No installable image proposed |

### Remaining work, in priority order

1. Offline: review bounded stack use of the minimal boot-stop call graph,
   including fault paths; retain invalid tags and exclude RX/UI/audio.
2. Offline: retain commit-bound build and verification evidence, identify
   unresolved device assumptions, and prepare a specific package review
   without producing or authorizing an installable image.
3. Bench/recovery: confirm appropriate RF dummy load, RF/current monitoring,
   and a way to distinguish completion/fault stop; establish non-destructive
   bootloader entry and a recovery procedure independent of application boot.
4. Only after preconditions: review the exact diagnostic artifact and transfer
   plan, then obtain separate explicit approval. Measure actual startup,
   watchdog and RF/current behavior during a controlled first diagnostic.

No serial access, radio writes, option changes, calibration changes, TX,
or modifications to Ferrite were performed for this checkpoint.


## Compiled stack evidence group — 2026-12-08 (Jakarta)

Previous verified baseline: `15a1e7775d6628937e5a111dc8c2437dfece3687`.
[CI 47933831506](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47933831506)
and [CI 47933811891](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47933811891)
passed, including stackless DMA, fault stop and interrupt-quiescence checks.

The RF-inhibit source graph is candidate_rf_off_mmio -> reference_rf_off ->
update/low -> RestrictedRegisters read/write -> volatile register access.
Compiler inlining may change the linked graph. The new stack_evidence.py
uses the actual guarded ELF disassembly, traverses direct linked callees,
sums recognized static allocations conservatively and reports unresolved
forms rather than inventing a number. It is an initial model, not a complete
instruction-level proof: conditional instructions, stack balance, register
aliasing, fallthrough, asynchronous exceptions, actual RAM ownership and
inherited hardware state require further review. A bounded_under_model
result is not an independently certified maximum.

Reference single Cortex-M4F extended exception frame: 32-byte basic frame +
72-byte FP extension + up to 4-byte alignment = 108 bytes. This is not a
nested exception bound or evidence that the device uses this frame. The
pre-MSP exception path remains particularly unresolved.

CI now runs the stack evidence generator on the existing invalid-tagged
boot-stop ELF and retains diagnostic-stack-evidence.json alongside the
qualification report. The evidence includes commit and ELF SHA-256, linked
graph or unresolved reason, single-frame allowance and explicit no-go.
An unresolved analysis can still produce a report; green CI alone does not
establish a numeric stack bound. Inspect the actual report before promoting
any stack claim. New combined CI and its compiled report are pending at
this checkpoint.

No target assembly changes, installable package, hardware access, watchdog
activation, TX, option/calibration writes or Ferrite modifications. The first
diagnostic flash gate remains BLOCKED.


## Five-step stack evidence closure and diagnostic flash preflight — 2026-12-08 Jakarta

Both CI runs [47934824482](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47934824482) and [47934811254](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47934811254) passed for `2ce2574fc1baf405c41d4361d29f5f39ab3f5300`. Actual job 147032524769 logs inspected: static_status bounded_under_model, root allocation 32 B, linked RestrictedRegisters::write allocation 16 B, cumulative model bound 48 B; one extended exception allowance 108 B, combined 156 B. This is not a proof of stack balance, nested exception bound, pre-MSP exception safety, physical RAM ownership or electrical safety. ELF SHA256 41bbcde013992199ceb14035174592120ea5ee8c9f1e3f4b14fefac7b01619bc. Guarded extraction 3796 B, hypothetical padded size 4096 B / four 1 KiB blocks, application 0x08003000 through exclusive 0x08004000 under reference geometry, below marker 0x080f0000. Decoded SHA256 fa2cbd6cca238b5ec7098c24bca1aa5c47cf1fc23ddbfc817b21c072170807d4. Invalid tags preserved; no installable artifact. All five offline evidence tasks now have actual results under the stated model. No-go remains: independent review of stack model and board/handoff, non-booting recovery, appropriate monitored RF/current bench and stop-state observation, actual watchdog state, exact installable artifact preflight and specific authorization. User requests progress toward flashing; this is not exact-image approval. Next actionable step: confirm bench and recovery prerequisites; no flash or TX, no model-tag changes, no private backup or Ferrite modifications.

## Guarded stack evidence review — 2026-12-11 (Jakarta)

Two CI runs for source `8adf220a` passed (push 48792949417,
PR 48792956849). The ARM disassembly contains an unused register-based
frame-pointer alias (`add r7, sp, #12`) and register-only Thumb IT blocks;
the strengthened offline analyzer recognizes those narrowly, while rejecting
alias dereference, below-SP access, predicated stack save/restore and
unmodelled CPU state changes. The linked graph still reports 48 bytes under
this limited static allocation model, with an illustrative 108-byte single
extended exception allowance. This does **not** close exception nesting,
stack balance, bootloader handoff, watchdog, or the electrical RF safety gate.
The diagnostic and web flasher remain non-installable/disabled.

## Current qualification checkpoint — 2026-12-12

Superseding earlier equipment and recovery descriptions: COM15 manual side-button bootloader probe returned CRC-valid 0x42/E5 and normal Ferrite restart succeeded. Nine functional radio observations passed under Ferrite. Historical SPI equality, calibration sector CRC and signed recovery FFW dry-run revalidated locally. Current monitor available; rated dummy load, RF meter and debugger unavailable. Recovery from failed independent application remains untested.

Native diagnostic integration 95fd45a passed push CI 48903391064 and PR CI 48903398679. Post-display inhibit acknowledgement is software evidence only. Native image metadata workflow 2258932 is running (push 48903620800, PR 48903628181). Native LCD path is distinct from minimal boot-stop; do not transfer the latter's stack bound to the former. No installable BTF, physical qualification or flash authorization established. Retain invalid tags. Next inspect actual native metadata and review native startup/stack/watchdog dependencies. Release NO-GO.

## Diagnostic Alpha 01 — 2026-12-12 Jakarta

Verified code `bcb824993c09b8cf4dc0b5939b364ae4ea3f3a3f` on [push](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48905104754)
and [PR](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48905111552).
ARM release link passed. Push job 150405862624 recorded 269 Rust tests
(217+9+42+1) and 69 Python test executions (3+4+51+4+2+5), zero failures.
Guarded decoded image 21,896 bytes, 22,528 padded, 23,552 bytes including
the zero-key BTF block in memory. The reference erase interval is
[0x08003000, 0x08008800), below marker 0x080f0000. Exact transfer round trip
passed and release preflight rejected the missing model tag as required.
No installable bytes exported. See `docs/ALPHA01_EVIDENCE.json` for hashes.
RF stack model 48 bytes, observer 8 bytes, diagnostic entry frame alone
584 bytes. Whole-path stack unresolved. Physical startup NOT TESTED.
Release NO-GO.

The standalone `alpha01` feature reuses the native vector table, DMA isolation,
MSP/VTOR setup, interrupt quiescence, RF GPIO inhibition, board preparation,
clock handoff and stackless fault routine. One 240 x 320 frame uses a scanline
buffer and the native panel bus. RF GPIO ACK describes software acknowledgement
only. The display reports option state, update status and historical reset flags.
The five volatile reads do not establish a running watchdog or its remaining
time. No watchdog servicing, calibration, SPI storage, receiver, audio session,
key loop or TX simulation is requested. Success spins after the single frame.
On a display or post-display error the diagnostic attempts blanking where a
panel is available, then returns to the native fault branch.

Linked checks cover reset branch targets, pre-MSP stack use, stackless DMA,
quiescence and fault paths, the success spin, retained symbols, observer loads
and RF call sites. These checks depend on the current ARM instruction layout.
The strict stack model remains unresolved for board preparation (SP alias),
clock handoff and LCD diagnostic (conditional operations). The entry frame
excludes callees. The single 108-byte exception allowance excludes nesting.
Next review those disassemblies and extend the strict model with negative
tests before asserting a whole-path bound. Keep the invalid model tags.

Installation remains NO-GO. Physical startup qualification is NOT TESTED.
Unsupported handoffs still stop before RF inhibition. Accepted handoffs still
isolate DMA and quiesce interrupts before that request. Confirm inherited
state, watchdog timing, electrical behavior during reset and faults, actual
erase geometry and recovery after an independent application failure.
Current monitoring was reported available. Rated load, calibrated RF monitoring
and debugger or equivalent stop observation remain outstanding. Reconfirm
private recovery readiness and obtain separate exact-image approval before
any installation. No device action, Ferrite change or repeated radio test.

## Alpha 01 startup preflight — 2026-12-12 Jakarta

[Startup review](ALPHA01_STARTUP_REVIEW.md) at code commit `22b0fc0531ec69d136c12521fb46e20c11ccd318`.
[Push](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48905716266)
and [PR](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48905723159)
passed. Job 150407979393 recorded 269 Rust tests and 71 Python test executions.
ARM reset literals, 112 vector entries, stop loops and guarded image comparison
passed. Payload hashes unchanged. No radio activity or installable BTF.
Physical startup NOT TESTED. Installation blocked. Continue with strict
whole-path stack analysis and inherited-state review. The early RF interval
and watchdog timing remain open.

## Alpha 01 stack and timing checkpoint — 12 December 2026

Code `11a247297039698ba3035e096a01fdc7911f004c` passed [push CI](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48920732363)
and [PR CI](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48920737990).
Job 150459006728 recorded 269 Rust tests and 75 Python executions, ARM
link and exact payload comparison passed. Direct SP peak 960 bytes across
16 entries under model assumptions. Strict alias analysis and nested
exceptions remain unresolved. LCD waits require 110,400,000 ticks.
Clock and watchdog margin unknown. Operator reconfirmed current monitoring
only. Physical startup NOT TESTED. Installation NO-GO. Next obtain bench
and inherited state evidence before proposing any candidate.

[Startup review](ALPHA01_STARTUP_REVIEW.md)

## Alpha 01 observer and frame verification — 2026-12-12 Jakarta

Code `9b9a2fd437383b5a1c357c1016f0b1f3208f9a5e` passed [push CI](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48921659004)
and [PR CI](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48921662807).
Job 150462089231 recorded 269 Rust tests and 78 Python test executions,
ARM link and exact baseline match. Five watchdog addresses and direct
frame offsets checked. Modeled peak remains 960 bytes. See
[the recorded report](ALPHA01_FRAME_EVIDENCE.json). Indirect pointer
lifetimes, exception nesting and watchdog timing remain open. No physical
tests repeated. Physical startup NOT TESTED. Installation NO-GO.

## Alpha 01 exception and timing audit — 2026-12-12 Jakarta

Code `7c67d6694e5bad40ba5b50780af48b2bc71aaedf` passed [push CI](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48970461843)
and [PR CI](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48970465357).
Push job 150619847918 recorded 269 Rust tests and 81 Python test executions.
ARM build matched the guarded baseline. [Recorded evidence](ALPHA01_BUDGET_EVIDENCE.json)
shows a stackless fault stop and a two-frame scenario of 1,176 bytes.
Actual nesting, indirect pointer lifetimes, clock, watchdog margin,
early RF state and independent recovery remain unverified. Next obtain
independent timing and handoff evidence. Physical startup NOT TESTED.
No hardware action. Release NO-GO.

## Diagnostic Alpha 01 preflight | 12 December 2026

Verified code `9b1e941956aad32f73fcf165f39773dcae49e8ea` passed
[push CI](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48970820768)
and [PR CI](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48970825984).
Push job 150620985340 reported 348 passed (269 Rust, 79 Python), zero
failures and zero skips. ARM build matched the guarded baseline.
[Recorded package and startup evidence](ALPHA01_PREFLIGHT_RESULT.json)

The standalone decoded and BTF validators now check all 96 reference
external IRQ handlers for a complete in-image Thumb target. The Alpha ELF
check still requires the exact shared fault handler. Device IRQ mapping
and handler execution remain unverified. Guarded images now reach payload,
padding and erase checks before the expected model-tag rejection.
Local preflight ran 17 tests, including 480 invalid IRQ subcases.

The qualification report now includes the Alpha test log. BTF tests run once
through the aggregate ELF suite. Changes to the pinned baseline evidence
also trigger CI. Compare prior totals with care because five BTF tests
previously ran twice.

Physical startup NOT TESTED. Flashing did not occur. The guarded payload
has no valid installation tags. No serial device or USB bus was exposed to
this workspace. Actual watchdog margin, handoff state, early RF behavior,
indirect pointer lifetimes, exception nesting and independent recovery remain
open. Keep the current guarded build offline.

## Alpha 01 private recovery verifier | 12 December 2026

Verified code `370bb533a46baf622bcd497385af940447e8c175` passed
[push CI](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48972589361)
and [PR CI](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48972593235).
Push job 150626578169 recorded 352 passed (269 Rust and 83 Python),
zero failures or skips. All 12 recovery tests used synthetic data.
[Guarded ARM build metadata](ALPHA01_RECOVERY_CHECK_CI.json) confirms
the original image remains unchanged.

The standalone fresh-bundle verifier now rejects blank calibration and
recomputes CRC32 over the raw 4,096-byte SPI calibration sector. The combined
CLI already checked this in its earlier stage. Keep the separate layout
header digest distinct. Duplicate JSON keys are rejected and Windows UTF-8
BOM reports are accepted. The optional `--marker-sha256` argument takes
a trusted digest recorded independently at capture time. Without it only
marker length is checked. Never generate a new digest from the file under
review and use it as its own historical reference. A matching digest does
not prove marker semantics or restore capability.

Operator evidence shows Windows enumerated the CH340 adapter on COM15.
Enumeration alone cannot confirm radio identity, bootloader mode or access
from this workspace. Prior recovery and probe evidence remains historical.
No private artifacts were accessed, no serial session was opened and no
radio test was repeated. Physical startup NOT TESTED. Guarded build only.
Release NO-GO. Inherited clock, watchdog margin, early RF state, stack
assumptions and independent recovery remain open.

