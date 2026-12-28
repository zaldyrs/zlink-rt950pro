# Z-Link OS — canonical project status

**Current execution priority (owner approved): [First Boot Sprint](docs/FIRST_BOOT_SPRINT.md).** Logo and basic menu first; GPS and functional features follow. Preserve A1.1 and all physical safety gates. Token-efficient handoff and canonical GitHub status updates mandatory.


## A1.1 — Navigation First (2026-12-19, owner approved)
Supersedes A1 release ordering and satellite deferral only; retain Rust no_std, existing UI, safety, storage, bootloader and independent implementation. P0 recovery/CI remains mandatory. Alpha 01 startup/LCD/watchdog/GPS/USB/guarded BTF; Alpha 02 APRS RX/AX.25/KISS/station list; Alpha 03 original Garmin-style radar/waypoints/breadcrumb/GPX; Alpha 04 satellite TLE/SGP4/pass prediction/Doppler; Alpha 05 VHF/UHF FM RX/TX/VFO/memory; Alpha 06 scan/spectrum; Alpha 07 HF/AM/SSB/USB/LSB/CW RX; Alpha 08 CW/FT8/FT4 DSP; Alpha 09 DMR/YSF lab; v1.0 gate-passed release. APRS requires minimum VHF RX/AFSK before full radio milestone; TX separately gated. Preserve all earlier acceptance criteria by capability, not old alpha number. See [satellite specification](docs/SATELLITE_TRACKING_SPEC.md).
P0 recovery CI is green on the new branch from the frozen anchor; PR review remains required before any merge. No physical startup or flash.

Updated 2026-12-19 (Asia/Jakarta) | Architecture baseline A1 | **NO-GO for physical installation**

This is the single current cross-branch status. Read [architecture](docs/ARCHITECTURE_BASELINE.md), [roadmap](ROADMAP.md), [reference register](docs/REFERENCE_EVIDENCE.md), [decisions](DECISIONS.md), [test history](TEST_HISTORY.md) and [handoff](CHAT_HANDOFF.md) from **main** before starting any work. Historical branch documents are evidence snapshots, not competing current plans. Update this file and relevant linked records on main after each verified iteration.

## Repository integrity — P0
| Branch / pinned commit | Audited finding | Disposition |
|---|---|---|
| main @ 5592a94f84ffd128753de3ed104fa2b0f396b6fa (pre-documentation audit) | PR #1 calibration merged; independent M0/M1 foundation and simulator | Canonical documentation / preserve code |
| dev/independent-zlink-os @ db99a6ea81eb14489232643d32b94b7ddb9d6b80 | Tree 4ac22769c26565e0e23e722090b12df8410447d6 contains only two files (candidate_review.py and its test); [PR #3](https://github.com/zaldyrs/zlink-rt950pro/pull/3) reported 130 changed files, 172 additions and 9,572 deletions | **HOLD; do not merge or develop on this HEAD** |
| recovery/independent-alpha01-20261219 @ 7b7a167d5e4ebf05d6815a4fa69e4c500e0fa62b | Frozen complete tree d054d57426cb9aea42fbfe79bc581ee31b494d95 (231 entries), green [CI 49024888987](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/49024888987) | Independent development recovery anchor; create a new working branch from this SHA after review; do not alter anchor |
| Independent commit 065cd30e3684ffd3fde254da2063d4cd87482231 | Complete tree (233 entries) but [CI 49025994680](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/49025994680) and [49025990362](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/49025990362) failed at Inspect guarded Alpha 01; job 150798505042 log: ValueError: invalid source_commit | Review candidate manifest work, not as green baseline |
| dev/rx-alpha-calibration @ d16c2dfffcef71c61edabbd3bcf1da618eb05e1d | Same tree as pre-doc main | Historical |
| main @ d1e96a82edce33cb6227e0b4b3049deee3133ca5 | [PR #4](https://github.com/zaldyrs/zlink-rt950pro/pull/4) merged the recovered First Boot Sprint from 7b7a167. It retains the candidate-review guard, offline logo evidence, and explicit local ARM-artifact prerequisites; invalid tags and installation guards are unchanged. | Hosted [CI 50484230130](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/50484230130) PASS: core, ARM build/reference-layout, guarded Alpha 01, BTF/qualification, logo verification, and Windows mocked bindings. Qualification-report artifact: 48,576 B, GitHub artifact digest sha256:4381007e26c387eed36ad59e4f18c0f42ada5db481e95dbcbf4fc479e08ccb88. No physical startup. |
| dev/rx-alpha-operation @ f12e41eb76b089ab34a16d4a78fca4f827aaf451 | RX audio, routes, seek and private reference build experiment; PR #2 open | Preserve separately; selectively review original independent code, no wholesale merge |
| dev/ferrite-baseline-0.9.15 @ c9bd0bf8b2627660d7e84cf8ce212525ca1a10a7 | Full Ferrite source imported in firmware/ under upstream licence; isolated geo/track modules; no integrated Z-Link release | Reference quarantine; no merge into independent target |

PR #3 warning posted; recovery branch created without resetting original refs. Determine how full-tree loss happened using changes between 065cd30 and 46cba338/874e3b5/db99a6e. Do NOT rewrite history. Review the two final manifest files against the green tree and failing fixture before selectively applying on a new working branch. Keep guard flags and invalid model tags; run focused tests then existing full core CI. No wholesale file moves or rebuild of verified components. Check PR diff shows no unexpected deletion, including docs and workflows, before asking to merge.

## Evidence and gates
| Area | State | Evidence / next gate |
|---|---|---|
| Recovery files | HISTORICAL OPERATOR PASS | Two 4 MiB SPI dumps matched, calibration/CRC/header consistency passed; signed reader-to-Ferrite recovery observed. Marker content, backup binding and rollback after failed independent boot remain unproven. Private files stay local. |
| Device | HISTORICAL OPERATOR PASS | Windows COM15 CH340 read-only open and UID match on reported session; no live device here. Recheck identity only when appropriate for a new physical session, not every offline iteration. |
| Device current report | PRESERVE BARA; OEM COMPATIBILITY OWNER-REPORTED | Radtel RT-950 Pro is reported on BARA v2.0.0, build date 2026-12-03, via CH340 previously COM12. The owner reports BARA/OEM bootloader compatibility verified; no method, device log, package hash or recovery result was supplied to this task, so it is not independently reproduced evidence. The 2026-12-19 offline preflight passed 33 targeted structural/recovery checks and keeps invalid tags, `flash_authorized=false` and installation BLOCKED. The post-merge P2 availability check confirmed `/workspace/radio-backups/`, its official-fallback subdirectory, and its readonly-export subdirectory are absent; the existing read-only verifier therefore could not recheck private SPI/calibration/recovery files. Owner-directed local metadata checks subsequently found four private RT-950 backup archives and an official fallback package; one archive has `manifest.json`, a 4 MiB `spi.bin`, and a 16-byte marker encoding. The local recovery folder has no standalone 4 KiB calibration/marker file, and a constrained local text search found no historical post-recovery-report candidate. D-028 authorizes a separate host-only archive-consistency check, which can verify self-consistency only and always retains false historical-calibration, post-recovery, physical-recovery, restore, and flash-authorization claims. No values, paths, hashes, bytes, port, SPI, flash, or RF interface were retained or accessed by this task. Do not reconstruct a historical report or derive new expected values to pass the strict verifier. Reference bounds are calibration `0x00F000–0x00FFFF` and update area `0x300000+`; actual external-SPI protection and recovery from a non-booting independent image remain unverified. |
| Independent software | GREEN PINNED SNAPSHOT | [CI 49024888987](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/49024888987) core, ARM link, guarded offline export and Windows mocked bindings success. Earlier exact code 74306b14862694ef0a07b4f337a879e67b1ad4ca had 272 Rust, 95 Python, 10 Windows test executions per historical handoff. Do not claim those counts for later runs without logs. |
| Diagnostic Alpha 01 BTF | OFFLINE REVIEW ONLY | USB variant 23,552 B / 22,468 B decoded, hash recorded in [historical handoff](https://github.com/zaldyrs/zlink-rt950pro/blob/7b7a167d5e4ebf05d6815a4fa69e4c500e0fa62b/CHATGPT_CONTINUATION_LATEST.md). Intentional model tag rejection; no valid installable independent BTF. |
| Native electrical startup | NOT TESTED | Pre-inhibit interval, actual inherited clock/watchdog budget, stack aliases and nested exceptions, fault stop, LCD timing, RF/current monitoring and recovery are unresolved; [startup review](https://github.com/zaldyrs/zlink-rt950pro/blob/7b7a167d5e4ebf05d6815a4fa69e4c500e0fa62b/docs/ALPHA01_STARTUP_REVIEW.md). |
| Ferrite experience | REFERENCE HARDWARE REPORTED | Official recovery v0.9.10 and user-reported RX experiment 6350b86 with Z-Link splash and SSB installed; neither proves independent kernel, RX sensitivity or safety. |
| Original Z-Link boot logo | USER-DIRECTED RECONSTRUCTION; original provenance still unavailable | Owner supplied the logo visually and explicitly authorized a faithful reconstruction when GitHub search found no historical file. Source asset: docs/visual-references/zlink-boot.png; 1254 x 1254 RGB PNG; SHA-256 e889af29e5637668ec8c06872f5cc28a2934316f63471a6c1d807570181164a6. Deterministic offline preparation is docs/visual-references/zlink-boot-240x320.rgb565: 240 x 320, big-endian RGB565, 153,600 B, SHA-256 80108afe0a0cac228b4ddae43e900531ee4ba8e20bd80ccfb0ffa16d49b38f97; its checked manifest is docs/visual-references/zlink-boot-240x320.json. It is not the original historical byte stream, included in native firmware/BTF, or a physical-display proof. Preserve the source unchanged; native LCD and radio acceptance remain separate gates. |
| Dependency audit | CI PASS / LEGAL OPEN | [50172086556](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/50172086556) exact inventory and [50172086658](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/50172086658) Cargo-deny/about succeeded at c9bd0bf. 182/182 SPDX declarations, zero unresolved metadata. PolyForm source restrictions, notices, non-Cargo assets and SSB patch rights remain. |
| UI / console | PROTOTYPE | Existing web-manager + 240x320 approved image; independent live protocol, installer, actual RF/PCM/GPS and display hardware unverified. |
| Product release | BLOCKED | No valid independent flashable candidate. No physical operation; no TX. Do not replace release gate with percent-complete. |

### P2A owner-local archive result

The owner ran the D-028 archive-consistency verifier against two candidate archives. It returned `FAIL: archive SPI copies differ`. This fails P2A for that pair only; it does not establish archive corruption, calibration preservation, post-recovery state, external-SPI protection, physical recovery, restore, or flash authorization. Both archives remain untouched and no private values or device interface were retained or accessed.

### Ferrite archive-only calibration rule

Pinned Ferrite v0.9.15 source at `c9bd0bf` verifies an existing `.fbin` manifest's SPI hash and calculates CRC-32 over its 4 KiB calibration slice. An owner may record that result privately as an archive-derived checksum, but it is not the missing historical expected CRC, current BARA evidence, or admissible P2B input. The separate Ferrite reader's source-level read-only behavior does not make bootloader loading non-writing. No private archive, port, or device was accessed in this review.

The owner subsequently ran that archive-only check against one manifest-bound 4 MiB backup and reported PASS for a nonblank calibration sector with a private CRC result. The value remains outside this repository and task context. It neither repairs the failed P2A archive pair nor establishes historic-P2B, current-BARA, recovery, restore, or authorization evidence. Installing Ferrite merely to obtain this result is not an acceptable substitute and is not authorized.

### P2B physical qualification preparation

[P2B physical qualification plan](docs/P2B_PHYSICAL_QUALIFICATION_PLAN.md) is prepared under D-029. It defines only the admission, monitoring, abort, private-evidence, and review conditions for a possible future capture-only session. It explicitly excludes radio operation until a later exact-operation authorization and cannot release historic P2B, install Ferrite/Z-Link, load a reader, run recovery, or permit TX.

[Ghidra P2 static-analysis worksheet](docs/GHIDRA_P2_WORKSHEET.md) is prepared under D-030. It bounds offline analysis to package/write/reader/protected-storage/reset questions and requires redacted, independently reviewed conclusions. It cannot create a valid package, bypass a check, access the radio, or close a physical gate.

G-01 is currently BLOCKED in Cloud: no bootloader/updater binary, BTF/FFW, or private recovery export is mounted. The owner must complete the worksheet locally against a lawfully held static input and return only its redacted conclusion; do not upload the binary or decompilation.

D-031 adds a local-only, standard-library Ghidra research controller and two
read-only redacted reporting scripts (candidate mapping and G-01). Cloud validation passed its eight regression
tests, but this Cloud host has no Ghidra Headless, Windows research project, or
lawfully held analysis input, so no static binary conclusion was produced.
The controller rejects private recovery/SPI/calibration/backup inputs and
retains its checkpoint database, logs, project state, input identity, and
redacted report locally. See [RESEARCH_STATUS.md](RESEARCH_STATUS.md) and
[GHIDRA_AUTOMATION.md](GHIDRA_AUTOMATION.md). This is process preparation only;
G-01 and all P2 physical gates remain BLOCKED.
Implementation is `206f8720abeffb7027892494e5e196e8f481180b` on
`codex/offline-ghidra-automation`; only research tooling/docs/tests changed.

Owner-local R0/R1 now reports the research layout/checkpoint database initialized,
Ghidra Headless found, and the lawfully held public Ferrite reference package's
manifest-integrity check PASS in place. The package was neither extracted nor
published; private recovery material remained isolated; no device interface or
radio action occurred. A Windows `git.exe` doctor false negative was identified
and corrected with a regression test before the next local command. G-01 has
not run: its local mapping preflight is the next action, and all physical gates
remain BLOCKED.
The Windows detector correction is
`9c08e4adcd9e82cc215f5f5375b37d9ae0f3ab21` on
`codex/fix-windows-ghidra-doctor`.

The first owner-local mapping invocation produced no redacted result and no
sanitized error signature. This does not classify the BTF or change any gate.
The Headless runner is being corrected to place its log options before
post-script arguments and keep Ghidra application/script/launcher logs
separate. Do not re-import the BTF; after that correction, use local resume
mode against the existing project. G-01 and all physical gates remain BLOCKED.
The Headless logging correction is
`02a5e83910ffdb6ed9cc8b21520156ce7e515561` on
`codex/fix-ghidra-headless-logging`.

The sanitized Windows launcher output subsequently identified the actual
pre-import blocker: batch parsing terminated on parentheses in the permitted
BTF filename. Project inventory confirmed no project was created, so there is
no import to resume. D-031 now adds a generated same-volume hard-link staging
path for permitted batch-unsafe inputs; it preserves the original unchanged,
removes the link after Headless exits, and blocks instead of copying if link
creation fails. Private recovery/SPI/calibration/backup inputs remain rejected.
G-01 and all physical gates remain BLOCKED pending one corrected static import.
The Windows batch-safe import correction is
`19ad332b1ec186faf83009d9f7b607d30e6dd233` on
`codex/windows-safe-ghidra-import`.

The corrected local reader-BTF import reached Ghidra but returned `No load spec
found`; Ghidra produced no program or post-script output. This is a static
container-type blocker only. Do not extract a payload, infer an ARM processor
or image offset, choose a different loader, or retry the BTF. G-01 now requires
a lawfully held directly analyzable updater/bootloader executable or separately
documented container format. No device interface or physical gate changed.
The BTF container blocker record is
`5304459802baf0fdddf34ea25acaeebc37e37515` on
`codex/record-btf-import-blocker`.

The subsequent owner-local read-only executable inventory found no `.exe`,
`.dll`, `.elf`, or `.axf` in the declared Firmware directory or in the Ferrite
ZIP central directory. No archive was extracted. This confirms the genuine
G-01 input blocker: none of the declared local references is a directly
analyzable program. It does not permit BTF/FFW extraction, an alternate loader,
or processor/base/offset inference. G-01 and all P2 physical gates remain
BLOCKED pending a lawfully held updater/bootloader executable or separately
documented container format.

The executable-input blocker record is
`094bce997d0d9705140764bd1ec0d6705ab6ec36` on
`codex/record-executable-input-blocker`.

A subsequent read-only public GitHub inventory found no repository release
assets, tracked `.exe`/`.dll`/`.elf`/`.axf` on current `main`, or public
repository code-search result for those extensions or a BTF-format document.
Nothing was downloaded. This establishes only the current public repository's
unavailability; it does not establish that no lawful input exists elsewhere or
release G-01/P2.
The public-input availability record is
`d80b30770cd2bfb323d6bda6ba529325ebbd098a` on
`codex/record-public-input-availability`.

The owner subsequently located a local Windows desktop-console executable and
ran the controller's prepare-only import under role `unknown`. It recorded only
private local identity/checkpoint data and emitted `Headless run prepared`; it
did not start Ghidra, execute the candidate, open a device interface, or touch
the radio. The owner subsequently attested lawful acquisition, analysis
permission, and offline-only authorization. The existing mapping report checks
an ARM reference candidate and is not applicable to classify a host executable,
so do not run it or treat an ARM mapping result as a G-01 conclusion. D-031
now adds a separate read-only `host` import preflight. It can establish only a
low-confidence host-program import result and requires independent review
before G-01 tags/report. It cannot execute the candidate, identify a protocol,
touch a device, or release P2; all physical gates remain BLOCKED.
The host-tool preflight implementation is
`1f165299698ea0d6591c28781f1dc4aa1a259803` on
`codex/add-host-tool-preflight`.

The owner-local authorized `host` preflight subsequently completed with the
redacted low-confidence conclusion `host-tool-imported` and a non-ARM host
program observed. It establishes only static import metadata and expressly does
not establish tool purpose, package handling, device transport, write
capability, radio behavior, or approval. No executable runtime, device,
firmware, package, or radio action occurred. The report requires an independent
reviewer before any local G-01 tag review; G-01 and all P2 physical gates
remain BLOCKED.
The host-tool preflight result record is
`0073c27925d0708006297bbed6ad7fb75649da16` on
`codex/record-host-preflight-result`.
The host-tool preparation record is
`9b5a52ebaf1bcec033de0731d29626f1ad50db21` on
`codex/record-host-input-preparation`.

## Immediate next work (in order)
1. P2B: Complete the offline Ghidra worksheet and the physical-plan admission package, then obtain the missing bench controls. No radio action occurs without a separate exact-operation authorization. Historic P2B remains blocked until the original report and calibration record permit the existing strict verifier.
2. P2A: Preserve the failed pair unchanged. Rerun only with an owner-identified, evidence-backed duplicate-snapshot pair; do not try arbitrary pairings. Its false historical/physical/authorization fields remain mandatory.
3. P1: Preserve the checked 240 x 320 RGB565 logo evidence and do not alter the guarded Alpha 01 one-frame diagnostic or BTF for logo/menu work. Refresh [reference register](docs/REFERENCE_EVIDENCE.md) only for unresolved startup facts.
4. P2: Close pre-installation gate evidence (handoff/clock/watchdog, stack/fault, RF inhibit timing, protected map, monitored bench and recovery); bring-up plan and package review only. User has cable/limited bench; lack of necessary monitoring is a blocker, not permission to infer safety.
5. P3: After P2, separately review bounded logo/menu integration against the existing UI and its render/watchdog budget; first RX, scan, APRS, navigation and HF features follow roadmap. DSP offline first; DMR/YSF isolated research.

No firmware code, flash contents, radio settings, or upstream baseline changed in the documentation audit. CI results above were inspected through GitHub; not new physical or local build results.

## CEC Dock development track - 2026-12-28

On dev/cec-dock, C0 passed in the owner PowerShell session at 81f1baa. See [validation evidence](cec/C0_STATUS.md) and [Hub acceptance](cec/C1_ACCEPTANCE.md). The Hub source includes six menu entries and a read-only APRS list. C1 emulator validation remains pending. Independent firmware gates remain unchanged.

## CEC Hub 0.1.1
All standard emulator navigation, package integrity, and visual checks passed against the pinned SDK image and verified 2026-12-19 CEC Dock release base. See [C0 status](cec/C0_STATUS.md) and [released-base emulator evidence](cec/evidence/hub-0.1.1-dock19/result.log). Physical validation remains pending and requires separate approval. Independent firmware status unchanged.


## CEC Dock physical milestone - 2026-12-29

First real-device installation of Z-Link Hub 0.1.1 and full package checksum readback PASS. Dock storage recovery using the official CEC SPI Tool resolved the zero-free-space condition; free app pool 900 KiB after installation, existing packages preserved. See [CEC checkpoint](cec/C0_STATUS.md). First physical UI smoke test pending. Independent OS/recovery branch and TX gates unchanged.
