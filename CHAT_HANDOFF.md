> For the current normal-ChatGPT continuation, use
> [CHATGPT_CONTINUATION_LATEST.md](CHATGPT_CONTINUATION_LATEST.md).
> Older sections below are historical and may refer to superseded branches.

# Active direction — independent Z-Link OS

See [INDEPENDENT_DIRECTION.md](docs/INDEPENDENT_DIRECTION.md). This supersedes any earlier proposal to reuse Ferrite runtime. No physical flash authorized.

# Z-Link OS RT-950 Pro — handoff for ChatGPT

**Current execution priority (owner approved): [First Boot Sprint](docs/FIRST_BOOT_SPRINT.md).** Logo and basic menu first; GPS and functional features follow. Preserve A1.1 and all physical safety gates. Token-efficient handoff and canonical GitHub status updates mandatory.


## A1.1 — Navigation First (2026-12-19, owner approved)
Supersedes A1 release ordering and satellite deferral only; retain Rust no_std, existing UI, safety, storage, bootloader and independent implementation. P0 recovery/CI remains mandatory. Alpha 01 startup/LCD/watchdog/GPS/USB/guarded BTF; Alpha 02 APRS RX/AX.25/KISS/station list; Alpha 03 original Garmin-style radar/waypoints/breadcrumb/GPX; Alpha 04 satellite TLE/SGP4/pass prediction/Doppler; Alpha 05 VHF/UHF FM RX/TX/VFO/memory; Alpha 06 scan/spectrum; Alpha 07 HF/AM/SSB/USB/LSB/CW RX; Alpha 08 CW/FT8/FT4 DSP; Alpha 09 DMR/YSF lab; v1.0 gate-passed release. APRS requires minimum VHF RX/AFSK before full radio milestone; TX separately gated. Preserve all earlier acceptance criteria by capability, not old alpha number. See [satellite specification](docs/SATELLITE_TRACKING_SPEC.md).


## CURRENT — 2026-12-19 (Asia/Jakarta)

Start here: [PROJECT_STATUS.md](PROJECT_STATUS.md) on main, then [Architecture A1](docs/ARCHITECTURE_BASELINE.md), [ROADMAP.md](ROADMAP.md), [Reference evidence](docs/REFERENCE_EVIDENCE.md), [DECISIONS.md](DECISIONS.md) and [AGENTS.md](AGENTS.md). This updated section supersedes conflicting historical status below.

**Do not merge PR #3 or use its two-file HEAD.** The frozen intact independent recovery branch is recovery/independent-alpha01-20261219 @ 7b7a167d5e4ebf05d6815a4fa69e4c500e0fa62b, CI 49024888987 green. The later complete candidate-review commit 065cd30 failed at invalid source_commit; selectively review fix, do not weaken guardrails. Create a work branch from green anchor, do not rewrite refs or rebuild verified parts. Full prior handoff lives at [pinned recovery source](https://github.com/zaldyrs/zlink-rt950pro/blob/7b7a167d5e4ebf05d6815a4fa69e4c500e0fa62b/CHATGPT_CONTINUATION_LATEST.md).

Continue independent RX-first Rust firmware and existing Web Manager + local Console. Use JKI757/Hertzz58/Nicsure documented working evidence, Ferrite reference only (do not merge), BARA behavior, open specs. No deep RE unless a documented blocker requires it. Keep current architecture stable; owner approves material changes via ADR. Update canonical status, evidence, design and roadmap in GitHub each cycle. Guarded BTF is offline-only; physical startup NOT TESTED, flash BLOCKED, no device action or TX. Historical COM15 UID match, backup consistency and replay already recorded; don't repeat offline. Current hardware session must be revalidated only when needed.

### P0 recovery checkpoint — 2026-12-19

codex/first-boot-sprint at 2512312d608323614cf78980591c2deec74eafff was created from the frozen 7b7a167 anchor. Its functional P0 fix is cba8654: the SHA regex had double-escaped its end anchor, and the reviewer now requires all three already-recorded unresolved whole-path entries, so no safety evidence is hidden. cdd141e documents the raw anchor; 2fc95a6 adds checked host-only RGB565 logo evidence and no native firmware/BTF; 2512312 declares the 16 generated-ARM-ELF test prerequisites only when the local build artifacts are absent. Local tools 13/13, experiment tests 112/112 and the independent-boundary scan pass; 17 experiment skips are declared prerequisites (one Windows-only and 16 absent local ELFs). [PR #4](https://github.com/zaldyrs/zlink-rt950pro/pull/4) merged to main as d1e96a82edce33cb6227e0b4b3049deee3133ca5 after [CI 50484230130](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/50484230130) passed core, ARM/reference-layout, guarded Alpha 01, BTF/qualification, logo and Windows mocked bindings; qualification-report is 48,576 B with GitHub artifact digest sha256:4381007e26c387eed36ad59e4f18c0f42ada5db481e95dbcbf4fc479e08ccb88.

### Current physical device report — preserve BARA

User report only; no port was opened in this task: Radtel RT-950 Pro running BARA v2.0.0, reported build date 2026-12-03, CH340 previously COM12. Existing SPI/calibration backups remain private. The owner reports OEM bootloader compatibility verified, but did not supply a method, log, candidate hash or recovery result; keep this as owner-reported rather than independently reproduced evidence. Preserve BARA until external-SPI protection and recovery procedure are validated. Do not flash, transmit or repeat completed hardware analysis.

### Bootloader/storage preflight — offline only

On 2026-12-19, 33 targeted offline checks passed (13 decoded-envelope, 6 zero-key BTF, 2 guarded-candidate-review, 12 private-recovery); the independent-boundary scan also passed. They confirm a reference application/marker envelope and enforce invalid tags plus `flash_authorized=false`; they do not access BARA or the OEM bootloader. The owner later reported OEM bootloader compatibility verified; without supporting method/log/hash/recovery evidence, that closes no independent safety claim. The existing signed Ferrite v0.9.10 fallback package is retained as historical recovery material. The post-merge Cloud P2 check found `/workspace/radio-backups/` and its documented official-fallback and readonly-export subdirectories absent, so the existing read-only verifier was not run against private files. Owner-directed local metadata checks found four private backup archives and an official fallback package; one archive contains a manifest, 4 MiB SPI image, and 16-byte marker encoding. Its local recovery folder had no standalone 4 KiB calibration/marker file, and the constrained Documents/Downloads/Desktop text search found no historical post-recovery report candidate. D-028 authorizes `verify_archive_recovery.py` solely as a weaker self-consistency check: it must not claim historical calibration, post-recovery state, physical recovery, restore, or flash authorization. No private values were recorded. Do not manufacture the absent historical report or expected calibration record. Reference SPI exclusions are calibration `0x00F000–0x00FFFF` and update area `0x300000+`; actual protection and recovery after a non-booting Z-Link application remain unverified physical gates.

The owner then ran the D-028 verifier against two candidate archives. It returned `FAIL: archive SPI copies differ`; P2A is failed for that pair only. Both archives remain untouched, and this says nothing about corruption or any physical/calibration/recovery gate. Do not try arbitrary pairings.

Pinned Ferrite v0.9.15 source at `c9bd0bf` shows a private, archive-only checksum method: validate an existing `.fbin` manifest's SPI hash, then CRC-32 its 4 KiB `0x00F000–0x00FFFF` slice. That can record an archive-derived checksum locally, but cannot reconstruct P2B's missing historic expected CRC, prove current BARA state, or close a physical gate. Ferrite's reader source permits an SPI read only after bootloader loading, which remains a separate non-writing safety question. No private archive or device was accessed in this review.

The owner subsequently reported a nonblank-sector PASS from that method on one manifest-bound archive; the CRC remains private. This is not historic P2B evidence, does not repair the failed P2A pair, and is not a reason to install Ferrite. No radio interface was opened.

The owner requested preparation of a future physical P2B evidence track. D-029 and [P2B_PHYSICAL_QUALIFICATION_PLAN.md](docs/P2B_PHYSICAL_QUALIFICATION_PLAN.md) provide a non-executable admission/bench/abort/review plan only. They do not authorize a device connection, reader loading, BARA replacement, recovery, firmware install, or TX, and cannot release historic P2B without the original record or a later ADR/owner decision.

The owner also requested a bounded offline Ghidra track. D-030 and [GHIDRA_P2_WORKSHEET.md](docs/GHIDRA_P2_WORKSHEET.md) limit it to static, redacted evidence about package/write/reader/protected-storage/reset paths in lawfully held files. It forbids patching, bypasses, secret extraction, image generation, source import, device access, and any physical-gate claim.

G-01 cannot run in Cloud: no bootloader/updater binary, BTF/FFW, or private recovery export is mounted. The owner must perform the static analysis locally and return only the worksheet's redacted conclusion; no binary, archive, path, hash, decompilation, or Ghidra database may be uploaded.

D-031 prepares the bounded local workflow in [GHIDRA_AUTOMATION.md](GHIDRA_AUTOMATION.md): a standard-library controller with a local checkpoint database and read-only candidate-mapping/G-01 report scripts. It rejects private recovery/SPI/calibration/backup inputs and writes only redacted reports. Eight controller regression tests pass in Cloud, but this host has no Ghidra Headless, Windows research project, or lawful analysis input; it produced no static conclusion and changes no P2 gate.

The prepared automation is commit `206f8720abeffb7027892494e5e196e8f481180b` on `codex/offline-ghidra-automation`; the only changed paths are research docs, controller/scripts/tests, their tool note, and Python-cache ignore rules. No firmware code, package, or device state changed.

Owner-local R0/R1 subsequently reports the research layout/checkpoint database initialized, Ghidra Headless available, and public Ferrite-reference manifest integrity PASS in place. No package extraction/publication, private recovery input, device interface, or radio action occurred. The Windows Git doctor initially false-blocked `git.exe`; the follow-up controller uses Windows-aware `shutil.which` with a regression test. G-01 itself remains unrun; mapping preflight is next.

The Windows detector correction is `9c08e4adcd9e82cc215f5f5375b37d9ae0f3ab21` on `codex/fix-windows-ghidra-doctor`; it makes no firmware or physical-gate change.

The first local mapping call produced no redacted result and no sanitized error signature. The current Headless correction separates Ghidra application/script/launcher logs and fixes ordering before post-script arguments. Do not re-import the BTF; resume the existing local project only after that correction is merged. This is an offline tooling blocker and does not classify the BTF or alter any physical gate.

The Headless correction is `02a5e83910ffdb6ed9cc8b21520156ce7e515561` on `codex/fix-ghidra-headless-logging`; it changes no firmware or physical gate.

The sanitized Windows launcher output then identified parentheses in the permitted BTF filename as the pre-import batch-parser blocker; local project inventory returned no artifact, so there is nothing to resume. The current D-031 correction uses a generated, same-volume hard link with a neutral name only for permitted batch-unsafe inputs, cleans it after Headless stops, and blocks instead of copying if linking fails. Original BTF and private recovery material remain unchanged/excluded. G-01 remains unclassified and physical gates remain blocked.

The batch-safe import correction is `19ad332b1ec186faf83009d9f7b607d30e6dd233` on `codex/windows-safe-ghidra-import`; it changes no firmware or physical gate.

The corrected local reader-BTF import reached Ghidra but reported `No load spec found`; no program or post-script output was produced. It establishes a container-type blocker only: do not extract a payload, guess an offset/ARM processor, switch loader, or retry the BTF. G-01 requires a lawfully held directly analyzable updater/bootloader executable or separately documented container format. No device interface or physical gate changed.

The BTF container blocker record is `5304459802baf0fdddf34ea25acaeebc37e37515` on `codex/record-btf-import-blocker`.

Owner-local read-only inventory of the declared Firmware directory and Ferrite
ZIP central directory found no `.exe`, `.dll`, `.elf`, or `.axf`; it extracted
no archive. This confirms no directly analyzable G-01 input among the declared
references. Do not turn that absence into BTF/FFW extraction, an alternate
loader, or guessed processor/base/offset work. G-01 and all physical gates
remain BLOCKED pending a lawfully held updater/bootloader executable or a
separately documented container format.

The executable-input blocker record is `094bce997d0d9705140764bd1ec0d6705ab6ec36` on
`codex/record-executable-input-blocker`.

A further read-only public GitHub inventory found no repository release assets,
tracked `.exe`/`.dll`/`.elf`/`.axf` on current `main`, or public repository
code-search result for those extensions or a BTF-format document. Nothing was
downloaded. This does not rule out a lawful input elsewhere or release G-01/P2.
The public-input availability record is `d80b30770cd2bfb323d6bda6ba529325ebbd098a` on
`codex/record-public-input-availability`.

The owner later located a local Windows desktop-console executable and prepared
an import with role `unknown`, without `--execute`. The controller recorded
private local identity/checkpoint data and did not start Ghidra, execute the
candidate, access a device, or operate the radio. The owner subsequently
attested lawful acquisition, analysis permission, and offline-only
authorization. The ARM reference mapping report is not a host-tool classifier.
D-031 now adds a read-only `host` preflight that can establish only a
low-confidence host-program import result; independent review is required
before G-01 tags/report. It cannot identify a protocol, touch a device, or
release P2; all physical gates remain BLOCKED.
The host-tool preflight implementation is `1f165299698ea0d6591c28781f1dc4aa1a259803` on
`codex/add-host-tool-preflight`.
The authorized owner-local `host` preflight then completed with redacted
low-confidence `host-tool-imported` and a non-ARM host program observed. It
establishes static import metadata only, not tool purpose, package handling,
device transport, write capability, radio behavior, or approval. No executable
runtime, device, firmware, package, or radio action occurred. Independent
review is mandatory before any G-01 tag review; all physical gates remain
BLOCKED.
The host-tool preflight result record is `0073c27925d0708006297bbed6ad7fb75649da16` on
`codex/record-host-preflight-result`.
The host-tool preparation record is `9b5a52ebaf1bcec033de0731d29626f1ad50db21` on
`codex/record-host-input-preparation`.

The same Cloud image passes all 13 tools tests. Its full experiment discovery is clean: 112 pass and 17 are explicit prerequisite skips (one Windows-only and 16 generated-ARM-ELF tests). Artifact-dependent tests skip only when the required local ELF is absent; hosted CI builds it before executing them, so its ARM coverage remains required.

### Original logo gate

The current clone, GitHub commit lookup, and public code search cannot recover zlink-boot.png from RX experiment 6350b86. On explicit owner direction, the supplied logo image was faithfully reconstructed and stored as docs/visual-references/zlink-boot.png (1254 x 1254 RGB PNG, SHA-256 e889af29e5637668ec8c06872f5cc28a2934316f63471a6c1d807570181164a6). This is user-directed reconstruction provenance, not a claim of the unavailable original bytes or physical-display validation. Preserve it unchanged; no alternate logo.

The checked offline display reference is docs/visual-references/zlink-boot-240x320.rgb565 (240 x 320 big-endian RGB565, 153,600 B, SHA-256 80108afe0a0cac228b4ddae43e900531ee4ba8e20bd80ccfb0ffa16d49b38f97). Its manifest is docs/visual-references/zlink-boot-240x320.json; `tools/verify_boot_logo.py` verifies both asset hashes and the geometry/format contract. It is host-only evidence, not native firmware/BTF or a panel/radio test. Do not alter Alpha 01's one-frame diagnostic for a menu loop until watchdog, pre-inhibit, panel and recovery P2 gates are closed.

---

## Historical handoff — 5 December 2026

Status snapshot: 5 December 2026. Project code was at commit `669efe4` when
this handoff was written; later commits may exist. Check the repository before
making claims about current state.

## Copy into a new chat

> Help me continue the independent Z-Link OS v0.6.0 firmware project for the
> Radtel RT-950 Pro. Read the public project handoff at
> https://github.com/zaldyrs/zlink-rt950pro/blob/main/CHAT_HANDOFF.md and the
> linked repository documentation. Continue with research, design, and review
> that can be done in chat. Provide concrete, reviewable instructions or code
> for a future Codex session, and distinguish verified results from proposals.
> Do not claim access to my computer or radio unless a tool actually provides
> it. Do not instruct me to flash or modify the radio before the documented
> recovery and safety gates are satisfied and I explicitly authorize it.

## Project and preferences

- Repository: <https://github.com/zaldyrs/zlink-rt950pro>.
- Browser simulator: <https://zaldyrs.github.io/zlink-rt950pro/>. It uses
  simulated data; browser firmware flashing is disabled.
- Goal: independent Z-Link OS with the approved 240 × 320 UI, A/B/C profiles,
  memory and scan, receiver and SDR-inspired tools, APRS radar, satellite
  TX/RX planning, and a Web Manager. Track the M0–M10 milestones in
  [`ROADMAP.md`](ROADMAP.md). Real RF, GPS, decoding, satellite prediction,
  radio storage, and device management are not established by simulator demos.
- The approved visual reference is
  [`docs/visual-references/ZLink_OS_v060_Approved_UI.png`](docs/visual-references/ZLink_OS_v060_Approved_UI.png).
  The user asked for a font similar to Ferrite; the UI prototypes now use an
  attributed, open-licensed JetBrains Mono font. The design and acceptance
  gaps are in [`docs/UI_DESIGN_SPEC.md`](docs/UI_DESIGN_SPEC.md).
- Do not modify the existing Ferrite checkout or flash the physical radio.
  The user's choice is official Ferrite v0.9.10 as a **fallback candidate**;
  do not use the failed backup files. Keep any radio-specific data private and
  outside the public repository.

## Recovery evidence update — 5 December 2026

The user supplied successful logs from two fresh independent full 4 MiB SPI
captures with the signed official reader. Both byte sequences matched each
other and the radio's whole-chip CRC before and after capture. Both extracted
4096-byte calibration sectors matched the previously recorded fingerprint;
the pre-installation layout header matched and no pending update was found.
The MCU marker was captured. All device-specific files and fingerprints stay
private and are not included here. Earlier failed backups were not used.

The official signed Ferrite v0.9.10 TX recovery installation transferred all
846 blocks, restarted and verified all five SPI resource files by readback.
The user confirmed all nine post-recovery hardware checks, including
calibration valid, self-test 6/6, SSB installed and normal reception.
The separate post-recovery read-only header JSON has not been supplied.
This establishes the observed official-reader-to-Ferrite recovery route, not
restoration of erased calibration or recovery after arbitrary Z-Link faults.
No Z-Link firmware has been installed or authorized.

## Active development branch

See PR #1, branch dev/rx-alpha-calibration, for the independent diagnostic
core, candidate physical peripheral drivers, ARM link experiments and
packaging preflight. CI at 7818c1f passed; native diagnostic polling, local-only CRC and guarded extraction are linked and tested offline. Later commits must be checked
separately. Both invalid model tags remain; no installable Z-Link image
exists. Physical startup/fault safety, timing, watchdog, actual bootloader
transfer and first-flash authorization remain open.

## Historical verified state at the original snapshot (superseded where noted above)

- Ferrite v0.9.10 hardware reference is pinned to commit
  `b5fd2a7baa71a3cea2b58ac99e045617849b8c73`. Its source has a PolyForm
  Noncommercial licence; do not copy source or assets without resolving their
  licences. See [`docs/LICENSE_AUDIT.md`](docs/LICENSE_AUDIT.md).
- A prior read-only USB session identified the connected radio as running
  Ferrite v0.9.10 TX. USB connection and port can change; recheck instead of
  assuming it is still connected.
- The official Ferrite `.ffw` package was stored separately and passed its
  published SHA-256, payload, and pinned-key signature checks. This is not
  proof that rollback will work or that calibration can be recovered.
- A new **partial**, read-only local snapshot of selected settings and channel
  regions passed integrity checks. It excludes calibration and has never been
  restore-tested. The failed backup files are excluded from use.
- There is no verified fresh calibration capture. Ferrite's normal raw read
  interface refuses that sector; loading the dedicated reader may write the
  existing application. The user reports having neither an external SPI
  programmer with a suitable clip nor a second RT-950 Pro available. See
  [`docs/CALIBRATION_PREPARATION.md`](docs/CALIBRATION_PREPARATION.md).
- The independent `no_std` Rust core has host-tested A/B/C state, startup and
  storage-safety models, and a tiled RGB565 communication-screen prototype.
  It compiles as an ARM library. The separate ARM link experiment deliberately
  uses a synthetic map and has no bootable radio vector table. **It must never
  be flashed.** No installable Z-Link firmware image or physical driver exists.
- Latest recorded validation: 21 Rust host tests, ARM library build, four
  synthetic ELF-verifier tests, and 26 web tests passed. The latest core GitHub
  workflow at this snapshot was
  [run 47463742445](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47463742445).

## Useful next chat work

1. Research a documented, non-writing way to preserve this unit's calibration
   while retaining the currently installed firmware. Distinguish reading data
   from loading a reader image, which may flash the device. If no safe method
   is established, leave the gate open; do not improvise commands.
2. Design the independent target startup, display and storage interfaces from
   verifiable hardware sources, including pre-runtime TX-off behavior, failure
   handling, power-loss safety, and protected memory. Treat upstream pin maps
   as reference evidence until independently checked.
3. Plan and review implementation of the approved screens, radio profiles,
   memory, APRS and satellite features. Clearly label synthetic data and
   distinguish achievable receiver/spectrum features from unverified SDR or
   I/Q capabilities.
4. Prepare a test plan for a real target build, package compatibility,
   calibration preservation, interruption, and Ferrite rollback. Tests that
   require running Z-Link on a radio cannot be claimed before installation.
5. When Codex access returns, inspect the current repository and local state,
   apply any reviewed changes, run the appropriate host/ARM/browser tests,
   and report actual commits and CI. The final installation remains blocked
   until the gates in [`docs/PREFLASH_READINESS.md`](docs/PREFLASH_READINESS.md)
   pass and the user explicitly authorizes it.

This document is a handoff, not evidence that later work has been performed.

## Current equipment constraint

Recovery package and verified fresh SPI backups are available; RF dummy load,
RF power monitoring, multimeter/current monitor and current-limited supply
are not confirmed. Continue offline only; first installation remains blocked.
See docs/FIRST_DIAGNOSTIC_GATE.md for updated evidence and local verification.

## RX Alpha focus

User requests RX-first development. See docs/RX_ALPHA.md and core RX modules.
Latest preceding diagnostic CI at 2abb7ff passed. No receiver is connected to
physical startup. Continue offline; no transmit, flash or private data upload.

## RX operation continuation

PR #1 was merged into main at 5592a94. Further RX operation work is on
 dev/rx-alpha-operation, with receive-only audio policy, scan execution and
A/B/C profile models. No physical receiver transport or installation.

## RX/TX staged development

CI for 2292dbc passed (PR #2). User asks to prepare RX and TX, antenna attached.
Continue offline RX transport and simulated TX interlocks, with RX first and
manual VHF/UHF FM TX only after independent bench validation. See
 docs/RX_TX_ALPHA.md. No flashable image or hardware action.

RX/TX foundation b4fef8c CI passed. Added offline BK read-only probe candidate
and TX calibration evidence checklist; no real radio operation authorized.

## Independent branch continuation (2026-12-05)

The user's latest instruction selects `dev/independent-zlink-os`, not the
Ferrite-derived overlay branch. At the start of this iteration its remote head
was `200b51d29a95b87260fb404b43df10313670cf91`. The offline BK probe now owns
a session across repeated samples; the ARM reference candidate uses it for a
bounded burst. There is no continuous native application loop, verified audio,
installable independent image or authorization to flash. Do not infer physical
success from mocks, register readback or ELF checks. Calibration backups remain
private; earlier byte-comparison findings are not a new device read. See
`docs/RX_AUDIO_QUALIFICATION.md` for revised bench IDs and open gates.

CI run 47511568890 passed for commit 086ca134f0aed09cd9f76d43bc58e891995b95de
and uploaded a machine-readable qualification report. A follow-up latches BK
session faults even if cleanup appears successful; if cleanup fails, board
isolation is still essential and cannot be inferred from software tests.

Offline native session continuation: the target now has a bounded silent
`candidate_rx_session` binding to the BK and SI transports. It is compiled
into the invalid-tagged reference ELF, not called from reset; its synthetic
ticks do not represent measured milliseconds. It cannot enable audio. The
concrete MMIO implementation has not been executed on the radio.
Continuous RX, clock/watchdog, physical amplifier mapping, recoverable package
and explicit exact-image authorization remain open before physical flashing.

The same native session binding is now exercised on the host using scripted
BK and SI pin responses (BK NFM, SI AM and WFM), as well as invalid-request
and route-failure tests. This is simulated GPIO, not a physical test. CI for
280af15 passed at run 47512306331; later commits require their own CI checks.

CI 47512628439 passed for efcf7a3. A subsequent local integration-test
iteration adds five simulated initialization faults, a BK poll fault and an
SI NACK; the pre-existing route failure is an eighth fault scenario. GPIO
isolation is only observed through mocks, with no electrical safety proof.

The user requests RX and TX preparation. The independent branch now develops
separate non-installable RX-oriented and TX-policy-simulation ARM reference
variants; the latter is synthetic policy only, not TX firmware or an approved
radio image. The simulated TX policy matches calibration evidence and explicit
frequency permission to the exact frequency and power, and treats repeated
timestamps as a fault. No PA, microphone, PTT or TX driver has been enabled.

Offline A/B/C profile cycling now uses the concrete silent RX binding and the
application coordinator; scripted host tests cover successful sequential VHF,
UHF and WFM and failure on profile B. This is not a live or timed loop. The
first controlled RX-only flash has six gate groups in PREFLASH_READINESS.md;
TX additionally needs a real driver, calibration and separate RF qualification.

Native RX now has an unreachable, bounded input/display exercise with caller-
supplied key positions, simulated ticks, partial-row refresh, silent receiver
binding and shutdown on error. Its host integration tests use mocked inputs,
display and receiver buses. This is not a timed hardware loop or flashable
firmware; pin mapping, clocks, watchdog and electrical behavior remain open.

Timing continuation: `cycle_elapsed` and a retained read-only DWT observer are
host-tested with simulated registers and ARM-compiled. They do not configure a
clock, feed a watchdog, or establish real timing or watchdog state. A modular
counter cannot detect missed complete wraps. See TIMING_WATCHDOG_AUDIT.md.
The observer was not connected to the native reset or RX UI path at that milestone.

A later offline UI entry uses the cycle source, with simulated tests for clock
stall, excess gap and disabled counter. It remains unreachable from reset and
cannot prove timing or protect against a CPU stall. The existing display init
may enable DWT tracing; only the separate observer is read-only.

Timing validation fixed two offline-path gaps: CycleSource now rechecks trace
and counter enable on each sample, and the timed receiver path rechecks time
following a potentially blocking read before applying its sample. Timed watch
uses completion time. Untimed tick/watch compatibility paths assume immediate
reads and are not evidence for physical safety. Watchdog and true clock remain
unverified; no hardware was accessed.

Latest fresh-bundle local recheck: distinct SPI and calibration captures agree,
the saved post-recovery report matches the calibration record, marker length
is 16 bytes, and the recovery package matches its recorded checksum. This is
not a new signature verification, marker-content check, live radio read or
proof of restoration from a broken Z-Link image. Private values stay local.
See FIRST_DIAGNOSTIC_GATE.md and the current normal-chat handoff.

Package preflight now validates core exception handler address range/Thumb bit
and reserved-zero entries in synthetic decoded/BTF fixtures. It does not check
external IRQ vectors, instruction correctness or hardware fault behavior.
See the latest normal-chat handoff for the verified code/CI revision.

Guarded ELF verification now checks load permissions, alignment, overlap and
section-to-segment file/address mapping. Seven synthetic malformed cases are
rejected. This is offline ELF evidence, not bootloader or physical proof.

## CEC Dock continuation - 2026-12-28

The official Hello sample passed in normal PowerShell. From that session run the following command for the template and Hub. The managed shell still fails the compiler check.

```powershell
& "C:\workspace\cec-tools\venv\Scripts\python.exe" -I "C:\workspace\zlink-rt950pro\cec\validate_hub.py"
```

Review the log and seven Hub screenshots. The APRS page reads the existing Dock list without changing radio settings. Populated station data, absent modules, PTT handling and physical behavior still need verification. See [C0 status](cec/C0_STATUS.md).
