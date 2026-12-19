# Z-Link OS RT-950 Pro — latest normal-chat handoff

Updated: 2026-12-13 (Asia/Jakarta).

This is the current handoff for continuing in ordinary ChatGPT. Git history
preserves older revisions of this file. At the end of each future development
iteration, update this handoff with the latest *verified* code commit, CI and
hardware evidence. If only a draft is produced, label it as a draft.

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

## Post-identity offline preflight | 13 December 2026

17 local tests passed across test_preflight_decoded and test_preflight_btf.
The 23,552-byte USB BTF and 22,468-byte decoded image matched cable.json.
The installation preflight rejected the actual package with `missing model tag`
as designed. Preserve the guarded artifact. The live UID match remains valid
for the reported session. No device I/O during this review. Physical startup
NOT TESTED. Installation BLOCKED pending a separately reviewed candidate,
handoff and watchdog evidence and a monitored bench setup.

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

## Copy into a normal ChatGPT conversation

> Continue my independent Z-Link OS project for the Radtel RT-950 Pro from
> the latest `dev/independent-zlink-os` branch in
> https://github.com/zaldyrs/zlink-rt950pro. Read
> `CHATGPT_CONTINUATION_LATEST.md` and the current branch before proposing the
> next change. Preserve the approved UI and work toward a safe, recoverable
> RX-first candidate and later RX/TX firmware. Distinguish actual evidence
> from proposed or simulated work. Do not flash, transmit, change calibration
> or upload private radio backups. Ask for explicit approval of the exact
> candidate and procedure only after the pre-flash gates are complete.
> Update the latest handoff after each verified iteration.

If ordinary ChatGPT cannot access GitHub, the local filesystem or CI, say so
and ask for the necessary source or logs. Do not claim to have edited, built,
pushed, deployed or tested anything without the corresponding evidence.

## Source of truth and last tested revision

- Repository: https://github.com/zaldyrs/zlink-rt950pro
- Independent development branch: `dev/independent-zlink-os`.
- Development PR: https://github.com/zaldyrs/zlink-rt950pro/pull/3
- Push source changes to this branch each development cycle. Record the
  exact tested commit, both CI results and updated evidence on GitHub.
  Keep private radio data out of the repository.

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

See [cable observer limits](docs/ALPHA01_CABLE.md). Physical startup NOT TESTED. No flash.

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

## Alpha 01 private recovery verifier | 12 December 2026

Verified code `370bb533a46baf622bcd497385af940447e8c175` passed
[push CI](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48972589361)
and [PR CI](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48972593235).
Push job 150626578169 recorded 352 passed (269 Rust and 83 Python),
zero failures or skips. All 12 recovery tests used synthetic data.
[Guarded ARM build metadata](docs/ALPHA01_RECOVERY_CHECK_CI.json) confirms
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

## Diagnostic Alpha 01 preflight | 12 December 2026

Verified code `9b1e941956aad32f73fcf165f39773dcae49e8ea` passed
[push CI](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48970820768)
and [PR CI](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48970825984).
Push job 150620985340 reported 348 passed (269 Rust, 79 Python), zero
failures and zero skips. ARM build matched the guarded baseline.
[Recorded package and startup evidence](docs/ALPHA01_PREFLIGHT_RESULT.json)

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

## Project direction and limitations

On 2026-12-06 the pinned Ferrite v0.9.10 source was compared with Z-Link at
`68cb102`. Read [the comparison](docs/FERRITE_V0910_COMPARISON.md) before the
next iteration. It identifies a reset-ordering review: unsupported handoff
spins before the candidate requests RF-off, and accepted handoffs isolate DMA
and quiesce interrupts before that request. This is an unresolved safety gap;
do not reorder blindly or treat the current diagnostic as an installable image.
Rust workspace host tests and 26 browser tests passed locally during the audit;
no device test or firmware change was made during that comparison.

The following independent iteration added `core/src/runtime_supervisor.rs`:
an offline policy for required task progress, feed permits, acknowledgement,
deadlines and latched faults. The local suite and CI passed. It does not
operate a watchdog, establish a clock, execute from reset or prove electrical
safety. Its progress and feed acknowledgements are caller reports. See
`docs/TIMING_WATCHDOG_AUDIT.md`; the reset-ordering problem remains open.

Z-Link OS is an **independent firmware implementation**. Ferrite is a hardware
and protocol reference, not the Z-Link runtime. Do not merge the Ferrite overlay
branch into this branch. The pinned Ferrite v0.9.10 reference is
`b5fd2a7baa71a3cea2b58ac99e045617849b8c73`; respect its noncommercial license
and the repository's provenance audit. Preserve the approved UI at
`docs/visual-references/ZLink_OS_v060_Approved_UI.png`.

The RX side has offline, bounded native experiments for BK4829 and SI4732,
sequential A/B/C profiles, input/display integration and timing checks. They
use simulated tests, remain silent and are not a real-time hardware operating
loop. The default reference ELF and a separate TX-policy simulation ELF are
**deliberately non-installable**. The TX policy is simulated; no working TX,
PTT, microphone or PA driver has been qualified. No physical independent
Z-Link RX/audio/TX test or independent Z-Link firmware installation has been
performed. Do not represent sample readback, unit tests or compilation as RF,
audio, device or release acceptance.

## Recovery evidence and privacy

The [Ferrite manual](https://ferritefw.dev/manual/#update-ferrite) describes
manual recovery entry by holding both lower side buttons while powering on.
A probe-only window on COM15 got no valid bootloader frame. The physical
key sequence was not observed or confirmed. The earlier verified reboot from
running Ferrite remains the only confirmed entry path on this unit.

The latest powered-radio check on COM15 reported Ferrite v0.9.10, receive
build, with the official flag unset. The older partial snapshot's settings,
presets and satellite region differed from the live CRC. Its channels, zones
and APRS region matched. A fresh private partial snapshot now covers 323,584
bytes across both ranges. Before/after radio CRCs matched the captured
bytes, and the saved snapshot passed offline integrity validation. The older
copy remains available. Calibration and MCU flash are outside the capture.

Live serial check: the RT-950 Pro returned a valid Ferrite application
`HELLO` on the CH340 cable at COM15, 115200 baud. A 40-second probe-only
window across a user-confirmed power cycle produced no valid bootloader
reply. The user then approved Ferrite's reboot command. An immediate
probe on COM15 returned a CRC-valid bootloader reply. This verifies entry
from running Ferrite. Entry after an interrupted update and the CPU handoff
to a Z-Link image remain unverified. No firmware was transferred.

The pinned Ferrite uploader's file-only dry run also accepted the signed
0.9.10 recovery package. It validated package framing and calculated 846
application transfer blocks. Dry run exits before serial access. The normal
uploader can send a reboot command and continues into programming, so it
must not be used as a standalone bootloader-access check. Plan a separate
probe-only check, with the unit and port confirmed, before live preflight.

The official Ferrite v0.9.10 recovery assets passed a separate offline
authenticity recheck using the public key from the pinned upstream checkout.
The signed release checksum manifest, FFW digest and internal package
checks, and detached reader signature passed. This verifies the local
official files. Interrupted or non-booting Z-Link recovery remains open.

The latest offline recheck found the two fresh full-SPI files consistent with
each other and their saved record; two distinct calibration captures also
matched the SPI calibration slice. The marker was checked for length only.
The saved historical post-recovery report matched the saved calibration record,
and the recovery package matched its previously recorded checksum. The current
radio was not read; marker contents and the package signature were not newly
verified in this check. A prior official reader-to-Ferrite recovery and follow-up
checks are historical user-reported evidence, not a guarantee of recovery from
an arbitrary interrupted or non-booting Z-Link image.

Keep backups, device identifiers, calibration bytes, hashes and fingerprints
local and private. Do not use the failed historical backups. An original
firmware file does not itself restore unit-specific calibration.

## Remaining work before a first controlled RX-only flash

There are six **groups of gates**, not six simple operations; additional work
may emerge. See `docs/PREFLASH_READINESS.md` for the maintained checklist.

1. Complete and review independent startup, a real RX operating loop, verified
   clock/timing and watchdog ownership. Current timing assumptions and the
   limits of cycle-counter checks are in `docs/TIMING_WATCHDOG_AUDIT.md`.
2. Establish board identity, electrical TX inhibit and safe GPIO states, with
   an appropriate monitored bench setup. Availability of a rated dummy load,
   RF/current monitoring and suitable supply was not confirmed.
3. Produce and independently review an exact RX-only installable image and
   package, including bootloader handoff, stack, integrity, erase boundaries,
   marker, option bytes and external SPI protection. Never bypass invalid tags
   merely to make the reference ELF appear installable.
4. Verify recovery assets and establish a credible non-booting-app recovery
   procedure using the user's private verified backups.
5. Run a final preflight against the exact image hash, target, port, backup,
   protection boundaries and approved bench setup.
6. Obtain explicit user approval for that exact candidate and procedure.

Physical RX/audio qualification follows an authorized first test installation.
TX additionally requires an independent driver, PTT and PA fail-safes,
frequency/power calibration evidence, and separate controlled RF bench tests.

## Reduced boot diagnostic

The guarded ELF stack review found no explicit stack accesses before MSP
initialization or in the DMA and fault routines. The current synchronous
RF-off call chain uses 48 bytes of stack (32 bytes in the caller and 16 in
the register writer). CPU exception stacking and actual handoff are outside
that calculation. The linked verifier now checks the stackless stages.

The latest local boot-stop build excludes the board-preparation and speaker
entry points. The guarded ELF has 3,796 decoded bytes in four transfer
blocks, with two reference erase pages ending at 0x08004000 exclusive.
The reset, guard, TX simulation absence and 56 local Python checks passed.
The diagnostic gate now places startup and watchdog measurements during the
monitored first run. It defers LCD, keypad, audio and continuous receive
qualification to the later RX-only milestone.

The DMA isolation routine now records a failed channel enable-bit readback
and continues the remaining channel clears before attempting to gate both DMA
clocks. If either clock fails to read back enabled, it skips the channel
register accesses, attempts clock gating, and returns failure. The guarded
ARM build and linked reset check passed. That build had 4,636 decoded
bytes in five transfer blocks. The sequence was reviewed in disassembly and
awaits device evidence.

The minimal build now excludes the receiver, LCD, input and SPI diagnostic modules.
The earlier build with RF output latch readback had 4,628 decoded bytes and occupied
five 1 KiB transfer blocks. The reference
erase model covers three 2 KiB pages ending at 0x08004800 exclusive.
The normal reset path checks all seven RF path and PA control output latches
after configuring them. A high latch sends the reset path to the existing
fault stop. The host regression injects a stuck-high latch at each of the
seven positions. Reset disassembly, invalid model tags, TX simulation absence,
239 Rust tests and 56 Python experiment tests passed locally. The readback
checks the GPIO register state. Physical pin levels, processor handoff and
watchdog behavior still require bench evidence.

Push CI passed for `9b2fbaaa93050d0ba60b5f2a8aae0ec2ac016eee`
in [run 47568779338](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47568779338).
The user confirmed a programming cable only. COM15 already provides a
verified bootloader response. Bench equipment remains the dependency for
measuring electrical TX inhibit and checking the diagnostic's stop state.

## Most useful next work

Historical package review of the earlier boot-stop ELF measured 65 hypothetical
1 KiB blocks, spanning 0x08003000 to 0x08013400 exclusive. The production
preflight rejected its invalid model tags. This is a padded software extent,
not a measured bootloader erase map. All 56 Python experiment tests passed.
The reference 2 KiB page model rounds those 65 transfer blocks to 33
pages, ending at 0x08013800 exclusive. The pinned uploader sends a block
count and numbered data frames; it does not report the pages the bootloader
actually erases. CI for the preceding package check passed in run 47567875494.

The strengthened boot diagnostic verifier passed push CI at `4333f8f`
(https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47566346317).

GitHub Actions now includes the boot-stop build and linked reset branch
verification. Local verification accepted the boot-stop ELF and rejected
the full diagnostic ELF. This is a software check of the linked image.
The initial workflow passed in GitHub run 47566172388. The verifier now also
rejects unresolved and indirect branch instructions within its supported
instruction patterns. Ferrite's startup prepares privileged Thread mode
before its board hook. That source does not establish the state in which the
stock bootloader enters the independent Z-Link reset path. Keep this open
pending device evidence.

The `boot-stop` build option now produces a guarded ARM ELF for offline
review. Disassembly confirms that reset branches to the debugger-visible
stop label after RF-off acknowledgement, skipping the normal diagnostic.
The standalone ELF passed layout and TX-policy absence checks. Unsupported
handoff and watchdog ownership remain open. The stop label loops indefinitely
and is not a verified shutdown or a physical status signal.

Prioritize a separate boot and RF-inhibit diagnostic as the first hardware
milestone. Run diagnostic firmware/package review and bench/recovery
preparation in parallel. Keep the functional RX-only release as the next
milestone. See [the diagnostic gate](docs/FIRST_DIAGNOSTIC_GATE.md).

The offline supervisor now runs one cooperative cycle with a simulated
backend. It checks each task's completion time, acknowledges a permitted
feed and requests isolation when a fault occurs. Local checks passed 238
Rust tests and ARM compilation. The next integration needs a trustworthy clock and a reviewed board
backend. A task that never returns still needs hardware watchdog protection.

Inspect current GitHub head and CI. Continue the independent native RX runtime,
especially verified timing/watchdog integration, input mapping, audio routing
and startup/fault handling. Keep any prospective TX hardware inactive until its
own evidence and bench gates are satisfied. Review `docs/RX_AUDIO_QUALIFICATION.md`,
`docs/RX_AUDIO_BENCH_PROCEDURE.md`, `docs/FIRST_DIAGNOSTIC_GATE.md`,
`reports/qualification.json` and `TEST_HISTORY.md`. Record exact tests and
blockers; never invent a readiness percentage or physical success.

## Latest verified safety and preflight work

The combined branch includes the later RX shutdown ordering, timed UI boundary
checks and completion-based sequential-watch dwell. The offline decoded/BTF
preflight additionally checks non-reserved core exception handlers for a Thumb
address within the application and requires reserved entries to be zero.
Synthetic tests cover 43 rejection scenarios. The verifier does not check
external IRQ vectors, actual handler execution or physical fault safety. CI
47525158600 passed the combined code. Sequential watch is not simultaneous
reception. No hardware evidence changed.


## Verified BK monitoring, gain checks and CI correction

The combined branch includes 128 scripted RSSI samples, 768 register checks,
12 mismatch scenarios and 20 muted gain cycles across both chips. The BK gain
exercise is simulated and must keep the amplifier off; minimum gain is not
silence, and REG47 mute and amplifier shutdown are separate. A bus fault can
prevent chip power-off readback. There is no physical audio or RF evidence.

CI 47561196064 failed because a test incorrectly treated 99.5 MHz NFM as
unsupported. The test now uses an unsupported BK HF path and a separate mocked
regression checks 99.5 MHz NFM routing. CI 47561745790 passed at code commit
841485a: 226 Rust and 40 Python tests. Both offline ARM variants remain
non-installable. No radio was contacted or flashed in this iteration.

## Guarded ELF mapping follow-up — 2026-12-06

CI 47563075378 passed on 44042da: 226 Rust and 45 Python tests, both
offline variants still non-installable. The reference ELF verifier now rejects
invalid load permissions, alignment, overlapping loads, and mismatched
section-to-segment file/address mappings. Seven synthetic rejection cases pass.
This does not prove the target bootloader or handler execution, watchdog, RF or
physical hardware behavior. The six pre-flash gate groups remain open.


## Pending verification — 2026-12-07

Code commit `9195888a0629f0b751a0b9d42c2904309cb0a809` hardens the offline cooperative runtime supervisor: checks supplied time immediately before each task and rejects entry with an outstanding feed permit, latching an external fault and requesting backend isolation. Two regression tests cover a time jump before the second task and an outstanding permit. [Push CI run 47839736468](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47839736468) was in progress when recorded; no new local build or hardware test was performed. Do not promote this commit to the verified baseline until CI results are checked. The prior tested baseline remains `8fb0132`. Next: inspect CI, correct any failures, then review timing and native startup integration. No flash, watchdog register access, RF transmission or calibration changes authorized. Reset-ordering and physical bench gates remain open.


## Supervisor verified; watchdog observation correction pending — 2026-12-07

Push CI [47839736468](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47839736468) completed successfully for `9195888a0629f0b751a0b9d42c2904309cb0a809`, now the latest verified code baseline. New code commit `3ef83c113a0c407b2f038e432226ee072a8ebc7f` rejects invalid option data in offline watchdog full-reload interval estimates and adds invalid option and reversed frequency range assertions. [CI 47840358055](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47840358055) was queued at recording. Check its result before promoting. No hardware tests, watchdog activation, option writes or RF operations occurred. Startup ordering, actual clock and watchdog ownership, bench and recovery gates remain open. Next review clock handoff and validate observations without inventing board evidence.


## Watchdog verified; clock handoff hardening pending — 2026-12-07

[CI 47840358055](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47840358055) passed for `3ef83c113a0c407b2f038e432226ee072a8ebc7f`, now the latest verified code baseline. Commit `d4780403d6d0c97d963bd1eabc38518e97125ce5` rejects a zero polling budget before register access and rechecks oscillator enable/ready bits after source switch, with two mock regressions. CI run was not yet listed at the first check; verify before promoting. This is not calibrated timing or electrical evidence. No radio access, flash, watchdog activation or TX occurred. Next: check CI and review clock/supervisor integration and startup preconditions; physical gates remain open.


## Clock guard verified; counter/supervisor integration pending — 2026-12-07

CI runs [47840680695](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47840680695) and [47840663246](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47840663246) passed for `d4780403d6d0c97d963bd1eabc38518e97125ce5`, the latest verified code baseline. Commit `08eeb36546bdd58a4dc27985af5e2e7631c17877` adds the offline CounterCycle adapter between CycleElapsed and Supervisor with mock tests for wrap, stall and excess gap. No native backend is supplied. Frequency and independent observation bounds are caller assumptions, not measured; counter failures map to latched external faults. Check CI before promoting. Next review timing/backend ownership and startup ordering; no flash, RF, watchdog or calibration changes on hardware.


## Counter integration verified; native counter boundary pending — 2026-12-07

CI [47841067060](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47841067060) and [47841051407](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47841051407) passed for `08eeb36546bdd58a4dc27985af5e2e7631c17877`, latest verified code baseline. Commit `1072d588216bf68256665c32e13fa066c2247a63` extracts a private read-only RawCycleSource from the existing native CycleSource, preserving elapsed conversion and latched failure semantics. It is preparatory refactoring only; no new native supervisor backend or reset entry is connected. Existing native regression and ARM checks must pass before promotion. No new hardware evidence, RF, flash or watchdog activation. Next inspect CI, test native counter failure paths and review integration without assuming clock frequency or watchdog ownership.


## Native counter boundary verified; observation recheck pending — 2026-12-07

CI [47841327944](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47841327944) and [47841314236](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47841314236) passed for `1072d588216bf68256665c32e13fa066c2247a63`, latest verified code baseline. Commit `bbec121861fa2ffba48f61501a5871ab72b840e8` rechecks DWT/trace availability after the raw observation and latches detectable loss; factors the read callback for future fault injection. This cannot detect transient changes between checks or missing wraps. No new dedicated regression test yet; check CI and add targeted fault injection using the existing host harness before native supervisor connection. No hardware actions or new physical evidence. Startup, timing ownership and bench gates remain open.


## Native observation regression correction — 2026-12-07

CI runs 47841940019 and 47841926547 failed for `bbec121861fa2ffba48f61501a5871ab72b840e8`; job metadata identifies the Rust workspace test step. Source inspection found stale native counter fixtures expecting three reads per observation rather than five. Commit `bd5bdb50c51ff283251a35d020ab79189f914c5a` updates expected read ordering and scripted pre-read faults, and adds tests for post-read availability loss, latched failure and initial observation rejection. CI for the correction must be checked before promotion; no local execution or hardware tests were performed. Latest verified code remains `1072d588`. Next verify CI and proceed to offline native supervisor integration only if passing. No flash, RF transmission, watchdog activation or calibration changes.


## Native timing correction verified; simulated native supervisor integration pending — 2026-12-07

CI [47842717735](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47842717735) and [47842702224](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47842702224) passed for `bd5bdb50c51ff283251a35d020ab79189f914c5a`, latest verified code baseline. Commits `a373f11e1b0ada0fde94aee1934a142a45b3bde0` and `3494f8fe361d76a15c71d8543fea649763604692` connect the native counter observer to the cooperative supervisor in a test-only adapter, with simulated task/feed operations, wrap and trace-loss tests. Check CI on combined commit before promotion. No production native backend, watchdog feed, RF or physical hardware action; startup ordering and timing ownership remain open. Next verify CI and review bounded RX task integration and startup preconditions.


## Simulated supervisor verified; bounded muted RX task pending — 2026-12-07

CI [47843035185](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47843035185) and [47843020352](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47843020352) passed for `3494f8fe361d76a15c71d8543fea649763604692`, latest verified code baseline. Commit `44184ec7d7c0b17ff2c5aae53b1590eecdaedc0e` adds BoundedRxTask wrapping App for a single timed sample, zero-volume profile requirement, and latched shutdown request on failure; two host tests cover nonzero volume refusal and BK/SI muted samples followed by missing clock. This is not yet wired to the cooperative supervisor or native reset; shutdown is best effort and does not prove electrical silence. Verify CI before promotion. Next integrate with simulated supervisor and review startup preconditions; no hardware operation or flash authorized.


## Bounded RX verified; supervised RX adapter pending — 2026-12-07

CI [47844022688](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47844022688) and [47844006400](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47844006400) passed for `44184ec7d7c0b17ff2c5aae53b1590eecdaedc0e`, latest verified code baseline. Commit `068bce7abaca13dc467f3f708a18445aa77ff397` adds SupervisedRx, connecting BoundedRxTask to CycleBackend with abstract timing and feed, receiver-only task dispatch, and three tests for BK/SI profiles, timing faults before feed, and unsupported task isolation. CI must pass before promotion. No native reset connection, physical watchdog or RF operations; startup ordering, timing ownership, electrical isolation and bench/recovery gates remain open. Next verify CI and review input/display task integration with explicit timing and shutdown evidence.


## Supervised RX verified; supervised UI adapter pending — 2026-12-07

CI [47844516800](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47844516800) and [47844497856](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47844497856) passed for `068bce7abaca13dc467f3f708a18445aa77ff397`, latest verified code baseline. Commit `c9bc4d5c734330ce4252d11f546c481e3977dca8` introduces an offline SupervisedUi adapter for input, encoder, and CommView display using existing navigation, muted RX task and supervisor. One regression covers task dispatch and display-fault shutdown/blanking. Dedicated key selection, encoder detent and input-fault integration tests are still needed. Verify CI before promotion. No physical backend, native reset wiring, watchdog activation or RF action; startup ordering, timing ownership and bench gates remain open. Next check CI, extend UI fault/selection tests and review native integration.


## Supervised UI regression coverage — 2026-12-07

CI [47844817476](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47844817476) passed for `c9bc4d5c734330ce4252d11f546c481e3977dca8`; companion run 47844830205 was still in progress when checked. Commit `cb2e0c7f82aab5a00ec8041931591ac0d7469dab` adds scripted keypad profile selection, encoder detent, and input-failure shutdown regression tests. Verify combined CI before promotion. No native hardware backend or reset connection, no RF, flash or watchdog activation. Next inspect CI and review native startup and bounded runtime integration, preserving physical bench and recovery gates.


## UI regressions verified; supervised native BK exercise pending — 2026-12-07

CI [47845058410](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47845058410) and [47845046123](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47845046123) passed for `cb2e0c7f82aab5a00ec8041931591ac0d7469dab`, latest verified code baseline. Commits `f5bee03d3f5d858112443956d7b109efbaf55298` and `989bf1ef5478ee9f87d9e33586152f100fc0707c` add a host-only supervised native muted BK receiver exercise and scripted bus/counter tests, including disabled counter rejection before board access. Watchdog feed is simulated; cleanup is best effort. Check combined CI before promotion. Next extend native supervised SI and timing fault tests, then review startup preconditions. No target reset connection, hardware operation, flash, or RF transmission. Physical safety and recovery gates remain open.


## Supervised native BK verified; extended AM/FM/UHF exercise pending — 2026-12-08 (Jakarta)

CI [47845466173](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47845466173) and [47845450884](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47845450884) passed for `989bf1ef5478ee9f87d9e33586152f100fc0707c`, latest verified code baseline. Commits `dcf60af53a1c20fa3a95b585c2a0c0c621be5277` and `ff7b0d8e1447b6d5af95ee5caf368b016bc5d446` extend the host-only supervised native binding exercise to BK UHF and SI AM/FM, adding counter stall/excess gap cleanup regression tests. Combined CI pending until observed. Simulated feed, best-effort shutdown, no target reset or hardware operations. Next verify CI and improve shutdown result propagation and startup timing preconditions before any target integration. Physical RF, watchdog, clock ownership and recovery gates remain open. Do not flash or enable TX.


## Multi-receiver CI verified; checked shutdown pending — 2026-12-08 (Jakarta)

CI [47928965226](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47928965226) and [47928953147](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47928953147) passed for `ff7b0d8e1447b6d5af95ee5caf368b016bc5d446`, latest verified code baseline. Commits `9f9e87f70d26b02c5d97c701136492095084eac0`, `e7ce66eb08540df8ffd6d4e151364d54b99f28ca`, and `8f5ff4aee4b81f898977146068b2eaea1d42744a` expose checked shutdown, require software cleanup acknowledgement for host supervised RX success, and inject final shutdown faults (route isolation, RF inhibit, SI reset). Combined CI pending. Fault-path isolation remains best effort; software acknowledgement is not physical safety evidence. Next verify combined CI, review startup timing preconditions and bounded target integration; no reset wiring, physical watchdog activation, RF transmission or flashing. Existing recovery and bench gates remain open.


## Checked shutdown verified; startup timing gates pending — 2026-12-08 (Jakarta)

CI [47929541135](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47929541135) and [47929530140](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47929530140) passed for `8f5ff4aee4b81f898977146068b2eaea1d42744a`, latest verified code baseline. Commits `c39da3c83d53f30e7cb321c0bb8b273ba8faa731` and `9a83e417c7cde639088c7d08849ee867debb8703` add host-only startup timing gates before board access, after preparation and after tune, initialize supervisor from the observed startup completion time, and add regression fixtures for each gate. These are sample-gap checks, not measured hardware latency or proof of safe timing. Combined CI pending. First diagnostic gate remains BLOCKED; do not wire receiver tuning into boot-stop candidate, which intentionally excludes receiver/UI/audio. Next verify CI and review guarded target build and diagnostic evidence gaps. No flashing, watchdog activation, RF transmission or changes to Ferrite/private backups.


## Startup timing CI verified; boot-stop control-flow verifier hardening pending — 2026-12-08 (Jakarta)

CI [47929991431](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47929991431) and [47929980683](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47929980683) passed for `9a83e417c7cde639088c7d08849ee867debb8703`, latest verified code baseline. Commits `8daf4568f8ffa1dc86ebd68bdbeb0cfb7f6e2e71` and `0bd15beb7ad7e4b2beaf55274f66191d92107c7e` expand boot-stop reset disassembly control-transfer recognition and add parser regression tests. This is a static verifier improvement, not a change to target assembly or proof of complete instruction semantics. Combined CI pending; review actual linked boot-stop result, then continue package/stack evidence review. First diagnostic gate remains BLOCKED: non-booting recovery, physical RF/current monitoring, actual watchdog and MCU handoff evidence, exact-image approval remain open. No flash, RF transmission, option or calibration writes; retain invalid model tags and unchanged Ferrite.


## Boot-stop verifier verified; stackless and vector checks pending — 2026-12-08 (Jakarta)

CI [47931398079](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47931398079) and [47931384547](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47931384547) passed for `0bd15beb7ad7e4b2beaf55274f66191d92107c7e`, latest verified code baseline. Commits `74e27f6f88b775dda8c31da0b05efed451b903a6`, `e6fc3aa12cb4c172ef6f8eb8e467090d4bdf38a9`, and `a340bac0dd8498780d17da5b08bfd3f183264a56` strengthen stackless disassembly checks (stack aliases, exception instructions, empty input), require complete first Thumb halfword for vectors, and add stackless regression tests. Combined CI pending. Static checks are not complete instruction semantics, stack-depth analysis or hardware validation. Next verify CI and review package/stack evidence and protected range checks. First diagnostic gate remains blocked; retain invalid tags, no flash, RF, watchdog or calibration writes; Ferrite unchanged.


## Stack and vectors verified; erase extent validation pending — 2026-12-08 (Jakarta)

CI [47932100265](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47932100265) and [47932090715](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47932090715) passed for `a340bac0dd8498780d17da5b08bfd3f183264a56`, latest verified code baseline. Commits `d140bf593948f9a36465e8386f37c49142fb7623` and `74607320104c40b935e53abe06cd38fdf550f4bb` reject invalid standalone transfer extents in reference_erase_end and test invalid types/sizes, page rounding and marker boundary. Combined CI pending. Reference geometry is not measured device erase behavior. No package output, installation tag changes, radio access, RF or writes. Next verify CI and consolidate first diagnostic evidence and remaining stack/recovery/bench blockers; first diagnostic gate stays BLOCKED.


## Erase checks verified; diagnostic readiness checkpoint consolidated — 2026-12-08 (Jakarta)

CI [47932370563](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47932370563) and [47932358971](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47932358971) passed for `74607320104c40b935e53abe06cd38fdf550f4bb`, latest verified code baseline. Individual steps of first run all succeeded including ARM release, guarded boot-stop verification and qualification artifact generation. Artifact metadata observed; test counts not read. Documentation commit `a326a2abcad4accd9495824bab29775f28e60f46` consolidates evidence and NO-GO decision in docs/FIRST_DIAGNOSTIC_GATE.md. Next offline work: minimal boot-stop call graph and bounded stack-use review, including fault paths, and commit-bound evidence. Do not wire receiver/UI/audio into minimal boot-stop. Physical monitoring, independent recovery, MCU/watchdog handoff and exact-image preflight/approval remain open. No flash, radio access, RF, calibration or option writes; Ferrite unchanged.


## Compiled RF-inhibit stack evidence group implemented — 2026-12-08 (Jakarta)

Verified baseline `15a1e7775d6628937e5a111dc8c2437dfece3687`: CI [47933831506](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47933831506) and [47933811891](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47933811891) passed. This includes prior stackless leaf checks and regression tests. New commits: `c9e0fb3e0e476f1f01183a159509a008458f054d` adds linked stack evidence analyzer; `a0e748f886cd63287e66da9aeb3832bbbb90cc69` adds synthetic regression tests; `2ce2574fc1baf405c41d4361d29f5f39ab3f5300` integrates guarded ELF evidence into CI; `b08b1a630b8e1732d6a22ba4fe067019596cfdf5` updates first diagnostic gate. Combined workflow status at handoff: [{"id":47934824482,"status":"in_progress","conclusion":null},{"id":47934811254,"status":"in_progress","conclusion":null}]. Report emits graph, conditional static bound or unresolved reason, and 108-byte single extended exception allowance. No actual linked bound has been read yet. Model is not a full control-flow/stack proof; verify stack balance, conditional forms, aliasing and exception nesting before relying on it. Next retrieve actual report, fix unresolved parser cases based on compiled evidence, independently review stack model and physical preconditions. No flashing, RF, watchdog activation, calibration/option writes or Ferrite changes. Guarded invalid tags remain; first diagnostic NO-GO.


## Five-step stack evidence closure and diagnostic flash preflight — 2026-12-08 Jakarta

Both CI runs [47934824482](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47934824482) and [47934811254](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47934811254) passed for `2ce2574fc1baf405c41d4361d29f5f39ab3f5300`. Actual job 147032524769 logs inspected: static_status bounded_under_model, root allocation 32 B, linked RestrictedRegisters::write allocation 16 B, cumulative model bound 48 B; one extended exception allowance 108 B, combined 156 B. This is not a proof of stack balance, nested exception bound, pre-MSP exception safety, physical RAM ownership or electrical safety. ELF SHA256 41bbcde013992199ceb14035174592120ea5ee8c9f1e3f4b14fefac7b01619bc. Guarded extraction 3796 B, hypothetical padded size 4096 B / four 1 KiB blocks, application 0x08003000 through exclusive 0x08004000 under reference geometry, below marker 0x080f0000. Decoded SHA256 fa2cbd6cca238b5ec7098c24bca1aa5c47cf1fc23ddbfc817b21c072170807d4. Invalid tags preserved; no installable artifact. All five offline evidence tasks now have actual results under the stated model. No-go remains: independent review of stack model and board/handoff, non-booting recovery, appropriate monitored RF/current bench and stop-state observation, actual watchdog state, exact installable artifact preflight and specific authorization. User requests progress toward flashing; this is not exact-image approval. Next actionable step: confirm bench and recovery prerequisites; no flash or TX, no model-tag changes, no private backup or Ferrite modifications.


## User-confirmed bench preparation — 2026-12-08 Jakarta

Operator confirms USB programming connection, official Ferrite recovery firmware, fresh verified SPI/calibration backups, current monitoring or current-limited supply, debugger or verified diagnostic observation, and recovery independent of application boot. These are operator declarations, not independently reproduced bench results. Rated 50-ohm dummy load and RF power meter remain unconfirmed. Record actual recovery mechanism, current monitoring setup and debugger observation before release. Non-destructive preflight only; no reboot, erase, write, model-tag modification or TX authorized. Latest verified software baseline 2ce2574. Guarded diagnostic remains non-installable; release NO-GO pending RF bench and outstanding stack/handoff review and exact image approval.

## Guarded stack model follow-up — 2026-12-11 (Jakarta)

Review of the real guarded ELF disassembly in CI revealed a compiler-generated
`add r7, sp, #12` frame-pointer setup and register-only Thumb IT blocks.
An initial fail-closed parser change exposed these as unresolved rather than
silently trusting the previous 48-byte number. The parser now checks that any
SP-derived alias has **no uses** outside saving/restoring its register, and
that all predicated IT instructions contain no stack/control operation.
Negative below-SP accesses, CPU special-register writes and predicated
push/pop are rejected as unmodelled. Synthetic regression tests cover those
rejections and safe unused frame aliases.

Code commit `8adf220a` passed push CI 48792949417 and PR CI 48792956849:
215 core Rust tests, 9 native tests, 42 ARM experiment host tests,
1 additional library test, and 51 Python experiment tests (plus the other
Python checks). Linked stack evidence again reported
`bounded_under_model`: 48 bytes (32-byte root + 16-byte callee);
a single illustrative 108-byte extended exception frame yields 156 bytes.
This is **not** a proved maximum: alias liveness is conservative and limited,
full path-sensitive stack balance, nested exceptions, pre-MSP safety, RAM
ownership, hardware handoff, watchdog and physical RF levels remain unresolved.

The follow-up predicated-transfer regression changes have not yet been
promoted; check the CI on the new commit. No diagnostic image is installable,
model tags are still deliberately invalid, and no radio, private backup or
Ferrite source was modified. First diagnostic flash remains **NO-GO**.

Physical blockers remain independent non-booting-app recovery verification,
rated 50-ohm dummy load, calibrated RF power measurement, actual monitoring
of startup/fault states, precise MCU/watchdog handoff, reviewed exact package
and explicit authorization. The current COM13 TYT USB endpoint is not the
Radtel CH340 VID:PID 1A86:7523; do not infer a Radtel port from COM number.

## Finalized guarded stack follow-up — 2026-12-11

Commit `a37d3030c830b013c2beec513b2cb49058dd863f` adds regression
coverage rejecting condition-suffixed push/pop/block transfers and records
the stack-audit findings. Push CI 48793218447 and PR CI 48793227046 both
passed. The push job logged 215+9+42+1 Rust tests (267 total across distinct
binaries) and 51 Python experiment tests, all with zero failures; other
Python regression checks also passed. The reference ARM ELF stayed deliberately
non-installable. Linked RF-inhibit static bound was 48 bytes under the model,
or 156 bytes with one illustrative extended exception frame; full physical
stack safety remains unproved. The operator has not been asked to flash.

**Next dependency:** a genuine RT-950 Pro CH340 connection, independent
non-booting-app recovery demonstrated, rated 50-ohm dummy load and RF power
measurement verified, monitored current/stop state, hardware watchdog/MCU
handoff observations, independent review and explicit artifact-specific
authorization. Until then, no flashing or TX. Continue other offline RX/UI
work only if it preserves the boot-stop isolation and verified safeguards.

## Pre-flash operator checkpoint — 2026-12-12 (Asia/Jakarta)

Operator requested that the latest results be committed before flashing. No installation authorization was given. Verified software baseline remains a37d3030c830b013c2beec513b2cb49058dd863f (push CI 48793218447 and PR CI 48793227046 passed; 267 Rust and 51 Python ARM experiment tests passed). No new hardware results or firmware build are claimed. Release remains NO-GO; the guarded diagnostic is intentionally non-installable.

Next operator action: disconnect TYT, connect RT-950 Pro, and run the read-only Windows command `py -m serial.tools.list_ports -v`. Record the actual CH340 VID:PID 1A86:7523 and COM port; the previous COM13 TYT identification is not valid for Radtel. USB bridge identity alone is not proof of radio identity. Reconfirm radio identity, backup applicability, independent recovery, monitored current and watchdog/stop observations, rated dummy load and RF measurement before exact artifact review and explicit installation approval. No flash, erase, TX, model-tag change, or calibration write authorized. Preserve the independent firmware and approved UI.

## Live read-only preflight — 2026-12-12

Operator supplied successful CH340 enumeration (COM15, 1A86:7523), serial open at 115200 and Ferrite Link hello/info/status responses. Firmware reports v0.9.10 TX, protocol 1, payload 240, 9 channels, 3 zones, 2 presets, settings 425 bytes, region 8; status not keyed, remote PTT inactive, crossband disabled. Private identifiers omitted. No write or reboot performed. Backup applicability, independent recovery, monitored RF/current bench, watchdog and exact installable diagnostic remain pending. Release NO-GO.

## Offline recovery revalidation — 2026-12-12

Operator output confirms historical SPI A/B each 4 MiB and SHA-256 equality, marker length 16 and layout header length 4096. Header CRC comparison against previously assumed expected value failed; reconcile original capture report and independent copies locally, without changing expected values merely to pass. Recovery FFW signature check and offline flash dry-run blocked by missing trusted minisign.pub. Interactive PowerShell continued after exceptions, so printed PASS banners are invalid. No radio writes performed. Release NO-GO; private backup hashes and identifiers omitted.

## Corrected offline recovery verification — 2026-12-12

Operator output confirms both historical layout header SHA-256 values match original capture report; raw 4096-byte calibration sector CRC matches recorded original calibration CRC. Previous failure was a comparison of different CRC domains, not demonstrated corruption. Local reference and recovery public-key payloads match; missing key restored locally. Signed Ferrite 0.9.10 TX recovery build b5fd2a7 passed FFW check and offline flash dry-run with historical SPI backup and marker. No radio writes. Local key consistency is not independent trust-anchor authentication. Current radio backup applicability, independent nonbooting recovery, RF/current bench, watchdog/handoff, exact installable independent diagnostic and explicit authorization remain outstanding. Release NO-GO. Private hashes and identifiers omitted.

## Operator hardware readiness — 2026-12-12

Current operator declaration: multimeter or battery current monitor confirmed; rated 50-ohm dummy load, RF power meter, current-limited PSU, debugger or verified diagnostic observation, and independent side-button bootloader recovery not confirmed. This supersedes earlier readiness assumptions. Continue offline independent development and prepare read-only recovery qualification; no flash, TX, erase or reboot authorization. Release NO-GO.

## Radio-only receiver baseline — 2026-12-12

Operator COM15 UI/status/log snapshots under installed Ferrite TX firmware: APRS beacon schedule initially present, later normal NFM mode with other slots off. Terminal `bk 0 dump` rejected: line commands not in this build; BK1 not attempted. No register-level validation. WFM 100.100 MHz reported 27 dBuV/SNR 1, CPU 12%; VHF 145.825 and UHF 436.400 MHz NFM idle S1, CPU 33%; SI4732 HF 15.580 MHz AM S0/SNR0 CPU 11%, MW 999 kHz AM S0/SNR0 CPU 9%. MCU reported 120 MHz throughout; clipping counter unchanged at 6088 across these five snapshots. No keyed TX reported at snapshots; HF tx=0 and broadcast No TX. These establish mode/frequency/UI reporting only, not RF sensitivity, audible reception, individual BK chip identity or independent driver validation. No flash performed. Continue physical audio/control observations and offline independent development; release NO-GO. Private identifiers omitted.

## Operator physical receiver baseline complete — 2026-12-12

Operator confirmed 9/9 functional observations under existing Ferrite: FM broadcast audio, VHF/UHF audio or background noise, SW/MW AM audio or background noise, LCD, rotary encoder, keypad, volume control. Functional baseline complete; no calibrated sensitivity, individual BK register validation, independent firmware driver or boot proof. Do not repeat baseline absent a regression. Next: independent native RX/UI/audio integration and read-only recovery qualification. No flashing or TX authorized; release NO-GO.

## Independent bootloader access verified — 2026-12-12

Operator probe-only COM15 session using reference frame/reply helpers, manual power-on with lower side buttons, no application reboot: CRC-validated command 0x42 result 0xE5 after 431 attempts. Normal power cycle restored Ferrite v0.9.10 TX HELLO and HF idle status. Independent entry and normal exit PASS; no erase/program commands sent. This does not prove restoration after a failed application install. Diagnostic release remains NO-GO pending image and physical startup safety gates.

## Radio-only diagnostic constraints — 2026-12-12

Operator explicitly confirms rated dummy load, RF power meter and debugger/verified stop observation unavailable. Do not repeat equipment questionnaire absent changed circumstances. Proposed offline work: independently review minimal native LCD or status LED indication and read-only serial reporting, preserving RF inhibit and boot-stop isolation; no assumption these are already qualified or replace RF monitoring. Manual bootloader entry and normal exit verified. Physical flash remains NO-GO; no installable tag changes or radio writes.

## Diagnostic flow post-display inhibit fix — 2026-12-12

Code commit 6a3e538ed8211ddffa80d6268675e1ce1f5e957e adds final RF-off backend acknowledgement after successful diagnostic display and a regression for loss of acknowledgement. This is host coordination logic, not physical RF evidence or native boot-stop integration. Verify commit-specific CI before promotion. Existing invalid tags retained; no radio writes or flash. Operator requests progress, but physical RF monitoring and exact installable artifact remain unavailable.

## Diagnostic fix CI checkpoint

Push CI 48903094435 completed successfully for 6a3e538ed8211ddffa80d6268675e1ce1f5e957e; PR CI 48903100581 still in progress at observation. Host diagnostic flow fix verified by push workflow; no native boot-stop integration or installable artifact claimed. Physical flash remains NO-GO. Manual entry/exit verified; missing RF monitoring and observable independent startup remain blockers.

## Native diagnostic integration — 2026-12-12

Commit 95fd45a144d8e7cec951710182ac36b9dec15b72 extends existing offline native diagnostic with RF-off backend checks after initial rendering, backlight activation, before/after refresh and after receiver report. Backlight blanking attempted on failure. No new physical evidence; native diagnostic already linked in non-boot-stop reference target, not in minimal boot-stop. CI pending verification. Invalid tags preserved. Installable BTF not produced; physical RF monitoring, watchdog/handoff and exact artifact qualification remain open. No flash.

## Native image qualification verified — 2026-12-12

Workflow commit 225893275b7e741d228228adbb0f757a9a974f11 passed push 48903620800 and PR 48903628181. Actual job 150400732785 logs: 268 Rust tests passed (216+9+42+1). Native reference image 65039 bytes, padded 65536 bytes / 64 blocks, application start 0x08003000, reference erase end exclusive 0x08013000, marker 0x080f0000. Decoded SHA256 098edd8f14f33aec913bc08785f5c55146daab3007492d6db4cfa5607455684d. Invalid tags preserved, offline only, no flash authorized. This is full reference diagnostic image, not minimal boot-stop; includes additional retained offline functions. Next isolate first observable diagnostic target and review its linked stack, watchdog and fault paths. No installable BTF or physical safety proof.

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

[Startup review](docs/ALPHA01_STARTUP_REVIEW.md) at code commit `22b0fc0531ec69d136c12521fb46e20c11ccd318`.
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

[Startup review](docs/ALPHA01_STARTUP_REVIEW.md)

## Alpha 01 observer and frame verification — 2026-12-12 Jakarta

Code `9b9a2fd437383b5a1c357c1016f0b1f3208f9a5e` passed [push CI](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48921659004)
and [PR CI](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48921662807).
Job 150462089231 recorded 269 Rust tests and 78 Python test executions,
ARM link and exact baseline match. Five watchdog addresses and direct
frame offsets checked. Modeled peak remains 960 bytes. See
[the recorded report](docs/ALPHA01_FRAME_EVIDENCE.json). Indirect pointer
lifetimes, exception nesting and watchdog timing remain open. No physical
tests repeated. Physical startup NOT TESTED. Installation NO-GO.

## Alpha 01 exception and timing audit — 2026-12-12 Jakarta

Code `7c67d6694e5bad40ba5b50780af48b2bc71aaedf` passed [push CI](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48970461843)
and [PR CI](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48970465357).
Push job 150619847918 recorded 269 Rust tests and 81 Python test executions.
ARM build matched the guarded baseline. [Recorded evidence](docs/ALPHA01_BUDGET_EVIDENCE.json)
shows a stackless fault stop and a two-frame scenario of 1,176 bytes.
Actual nesting, indirect pointer lifetimes, clock, watchdog margin,
early RF state and independent recovery remain unverified. Next obtain
independent timing and handoff evidence. Physical startup NOT TESTED.
No hardware action. Release NO-GO.
