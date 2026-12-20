# Test history

| Date | Scope | Result | Evidence |
| --- | --- | --- | --- |
| 2026-12-04 | M0 source pin | Pass | Annotated tag `v0.9.10` resolves to `b5fd2a7baa71a3cea2b58ac99e045617849b8c73`. |
| 2026-12-04 | M0 licence check | Pass | `LICENSE.md` at that tag declares PolyForm Noncommercial 1.0.0 and a required copyright notice. |
| 2026-12-04 | Web Manager logic | Pass | `npm run test:web`: 5 passed, 0 failed. |
| 2026-12-04 | Browser UI | Incomplete | Local HTTP preview could not be reached from the isolated browser surface (`ERR_CONNECTION_TIMED_OUT`); Pages browser check remains pending deployment. |
| 2026-12-04 | GitHub Actions test job | Pass | Workflow run 1 completed `npm run test:web` successfully. |
| 2026-12-04 | GitHub Pages deploy job | Corrected | Workflow run 1 failed because the new repository had no Pages site. The workflow now invokes `configure-pages` with `enablement: true`. |
| 2026-12-04 | GitHub Pages availability | Blocked | Direct Pages creation returned HTTP 422: the current plan does not support Pages for this private repository. Deployment is now gated by Actions variable `ZLINK_PAGES_ENABLED=true`. |
| 2026-12-04 | Public Pages deployment | Pass | After the owner selected public visibility, workflow run 47337493620 passed test and deployment jobs; the site loaded, and profile B plus simulated seek were checked in a browser. |
| 2026-12-04 | Simulator backup validation | Pass, local | `npm run test:web`: 7 passed, including version 1 round-trip and rejection of invalid/duplicate records. Live browser import requires separate verification. |
| 2026-12-04 | Independent Rust core, WSL host | Pass | `cargo test --workspace --locked --offline`: 3 passed; `cargo check --workspace --locked --offline`: passed. No embedded target or hardware was tested. |
| 2026-12-04 | Synthetic spectrum logic | Pass, local | `npm run test:web`: 11 passed; includes sweep bounds, peak wrap/hold, CSV provenance and WFM/favorites backup compatibility. |
| 2026-12-04 | Synthetic spectrum UI | Pass, local browser | Peak selection, tune, sweeps, peak hold, expanded view, 240Ã—320 scope preview, WFM save/favorite/recall were exercised. No RF hardware tested. |
| 2026-12-04 | Synthetic generator timing | Host only | Windows x64 Node v24.20.0, 2,000 Ã— 101 bins: 73.70 ms total / 0.0369 ms mean; excludes rendering and hardware. |
| 2026-12-05 | Generated audio FFT and filter | Pass, local | 14 web tests passed. Browser preview showed a 3 kHz tone at âˆ’18.7 dBFS through the 500 Hz one-pole low-pass. No hardware audio tested. |
| 2026-12-05 | Manual geometry and Doppler | Pass, local | 16 web tests passed, including cardinal/antimeridian, coincident/antipodal and approaching/receding input cases. No orbit or radio validation. |
| 2026-12-05 | New UI local browser | Blocked | Isolated browser returned `ERR_CONNECTION_TIMED_OUT` for localhost; Pages verification and screenshots remain separate. |
| 2026-12-05 | Pages commit `468b4cb` | Pass, partial | Actions run 47408228130 passed tests and deployed. Browser checked Home to Communication, manual coordinate and Doppler results, and disabled flash control. No screenshot file or 18-screen visual acceptance. |
| 2026-12-05 | Profiles and channel memory | Pass, local | 19 web tests pass, including profile persistence and backup migration, invalid profile rejection, channel edit and 128-entry boundary. Browser and on-radio behavior are separate checks. |
| 2026-12-05 | Pages deployment run 47410115748 | Failed, corrected | Attempt 1 uploaded an artifact that was not immediately visible to deploy; retry found two same-name artifacts. Workflow changed to use attempt-specific names and wait for metadata. |
| 2026-12-05 | Pages deployment run 47410489477 | Pass | Tests, artifact metadata wait and deployment passed at `cfe12cf`. Live browser showed profile selection/form, channel memory screen, edit/cancel, and disabled flash. Save/reload flow not checked in browser. |
| 2026-12-05 | Native-sized APRS / satellite preview logic | Pass, local | 22 web tests passed, including radar range clamps, station filtering, simulated heading and next-station selection. No device tests or visual acceptance. |
| 2026-12-05 | APRS / satellite Pages preview `a942991` | Pass, partial | Actions run 47412472362 passed. Live browser exercised radar zoom, station detail/next and split satellite preview. Screenshots inspected but not saved; no physical display acceptance. |
| 2026-12-05 | Waterfall palette and radar bounds | Pass, local | 23 web tests passed, including palette bounds and exclusion of out-of-range stations. Browser interaction and device operation require separate checks. |
| 2026-12-05 | Versioned waterfall Pages build `363892d` | Pass, partial | Actions run 47414607423 passed 24 tests and deployment. Browser verified waterfall rows, run/hold and span/reset, with fresh versioned assets. No hardware or saved-screen acceptance. |
| 2026-12-05 | Startup safety model, WSL host | Pass | Six Rust tests and `cargo check` passed. Every model stage was failed in turn and both inhibit retry outcomes exercised. Formatting passed after `cargo fmt`; no hardware was accessed. |
| 2026-12-05 | Startup core GitHub Actions | Pass | Commit `12eb1f1`, run `47415909148`: offline host `cargo test` and `cargo check` passed. No embedded target or radio tested. |
| 2026-12-05 | Connected radio identification | Pass, limited | Ferrite Console connected via CH340/115200; it reported v0.9.10 TX, protocol 1, and an ID matching the selected backup. Console was disconnected. No radio configuration or flash action requested. |
| 2026-12-05 | Existing radio backup | Pass, file consistency only | Selected 4 MiB SPI image passes archive CRC and manifest SHA-256/CRC; calibration region nonblank. Two other matching-ID backups have matching calibration hashes. No live calibration comparison or restore; selected archive lacks stock icons and complete MCU image. |
| 2026-12-05 | Local stock firmware candidate | Pass, archive integrity only | A local RT-950 V0.29 archive contains a `.BTF` and passes ZIP CRC; its provenance, device compatibility and recovery behavior are unverified. |
| 2026-12-05 | Offline recovery candidates | Mixed | Pinned `btf.py` reference checks: non-Pro V0.29 failed both model tags; Pro V0.27, Pro V0.29 and V0.30 SSB-patched candidates passed structural checks. Authenticity, original version, compatibility and restore unverified. |
| 2026-12-05 | Backup marker clarification | Checked | Selected archive has 16 marker bytes, but they are all `FF`, not a recognized stock model marker. Stock icons were absent from all three inspected backups. |
| 2026-12-05 | Official Ferrite fallback candidate | Pass, offline package only | Official v0.9.10 `.ffw` SHA-256 matches release metadata; ZIP CRC, six payload hashes/sizes and manifest signature pass with pinned upstream checker and public key. No device, installation or recovery test. |
| 2026-12-05 | Ferrite recovery source audit | Source review only | Documented protected ranges and read/write limits in `docs/FERRITE_RECOVERY_AUDIT.md`; no radio access or restoration test. |
| 2026-12-05 | Connected Ferrite read-only link | Pass, limited | CH340 COM14: protocol-1 HELLO reported v0.9.10 TX; a one-byte settings-area `DATA_READ` succeeded without retaining the value. No backup, flash write or restore test. |
| 2026-12-05 | Independent startup executor | Pass, host only | Offline Rust test: 8 passed, including ordered execution and each injected failure with both inhibit-retry outcomes; offline `cargo check` and formatting check passed. No board backend or hardware test. |
| 2026-12-05 | Candidate ARM core build | Pass, library only | Rust 1.100.1: offline `cargo check` and optimized `cargo build` for `thumbv7em-none-eabihf`. No linked application, firmware image, radio access or target execution. |
| 2026-12-05 | Independent RGB565 drawing surface | Pass, host and ARM library | 12 host tests passed including colors, clipping, stride padding and invalid geometry; optimized ARM library build and formatting check passed. No panel driver or hardware test. |
| 2026-12-05 | Partial Ferrite data snapshot | Pass, integrity only | Text dump refused status 9 with no file saved. Fresh read-only SPI snapshot: each region's radio CRC matched before and after and matched local CRC; saved region lengths and hashes verified. No calibration or restore test. |
| 2026-12-05 | Storage guard and Settings preview | Pass, model/simulator | 15 Rust tests and optimized ARM library build passed; 25 web tests passed. Edge showed the Settings menu and APRS link. No device storage writes or hardware guard. |
| 2026-12-05 | Flash preparation models | Pass, offline only | 17 Rust tests and ARM library build passed; 3 synthetic snapshot-verifier tests passed. New partial snapshot passed fixed-coverage, stored CRC and SHA-256 checks; official Ferrite package SHA-256 still matches. No radio or restore test. |
| 2026-12-05 | Calibration capture comparator | Pass, synthetic only | Four tests checked matching, blank, mismatched, wrong-size and same-file cases, and confirmed files are not changed. No actual calibration capture, radio access or recovery test. |
| 2026-12-05 | Independent communication renderer | Pass, host and ARM library | 20 Rust tests passed, including exact frequency formatting, tile/full-frame equivalence and invalid tile rejection; ARM library build passed. Synthetic 240Ã—320 BMP inspected, not visually accepted; no panel or radio test. |
| 2026-12-05 | Ferrite-like communication font | Pass, host and ARM library | 21 Rust tests passed, including glyph coverage, blend endpoints and tiled rendering; ARM library build passed. Generated font data reproduced byte-for-byte with local Pillow 13.0.0; synthetic preview inspected. 26 web tests passed, and A/B/C and radar previews were checked in Edge with the font loaded. No physical display or radio test. |
| 2026-12-05 | Synthetic ARM link smoke | Pass, link only | Independent renderer and font linked into a synthetic ARM hard-float ELF; header/section inspection and four verifier tests passed. 21 core host tests passed. No vector table, emulator execution, radio firmware or hardware test. |
| 2026-12-05 | Startup preview | Pass, browser preview | 24 web tests passed; in Edge, BOOT opened the illustrated screen and the Home control returned to the main menu. Visual comparison was informal; no screenshot acceptance or radio boot test. |
| 2026-12-05 | Channel memory preview | Pass, simulator only | 25 web tests passed, including empty, deleted and multi-page selections. In Edge, NEXT selected the second channel and TUNE updated the simulated profile and spectrum to 144.39000 MHz. No radio access. |
| 2026-12-04 | Hardware/USB/flashing | Not run by design | No hardware interaction is in scope for M0. |

## Test policy

Passing simulator tests is not evidence of radio safety, receiver performance,
transmit behaviour, APRS RF operation, satellite operation or flashing safety.

## Offline timing validation — 2026-12-05

An intermediate Rust run failed to compile because the test-fixture helper had
an accidental extra argument; the fixture was corrected. The subsequent full
local run passed 210 Rust and 31 Python tests. Counter/trace disable, post-read
clock failure, slow sampling and timed-watch behavior used simulated hardware.
Both ARM reference flavors retained invalid model tags and passed their layout
checks. No hardware timing or radio behavior was measured.

## Fresh recovery bundle verification — 2026-12-05

A read-only local check compared the user's two fresh SPI files and separate
calibration files with saved evidence and the historical post-recovery report.
The marker length and recovery package's previously recorded checksum matched.
Five new synthetic regression tests cover mismatch, alias and privacy errors.
No fresh signature check, marker-content validation, live radio read or restore
was performed. Failed historical backup files were not used.

## Offline core-vector package checks — 2026-12-05

Synthetic decoded and BTF fixtures passed new core exception-vector checks.
Tests reject 36 invalid required-vector combinations, five nonzero reserved
entries, an incomplete final halfword and one invalid BTF vector despite
matching hashes. After replaying onto remote RX safety changes, the full local suite passed
212 Rust and 40 Python tests. No radio, live fault or flash was tested.

## BK gain invalid-input CI fix — 2026-12-06

GitHub run 47561196064 failed one native receiver-gain test because its invalid
input list included 99.5 MHz NFM, which the current RX plan permits on the BK
VHF path. The case now uses an unsupported BK HF path, and a simulated 99.5 MHz
NFM gain-cycle regression was added. The combined local suite passed 226 Rust
and 40 Python tests; both reference ARM flavors built and remained invalid-tagged.
These are simulated receiver operations; no radio, speaker or RF was exercised.

## Guarded ELF segment-mapping verification — 2026-12-06

Before the fix, four mutation assertions failed because malformed load
mappings were accepted. The verifier was corrected and seven malformed-load
scenarios now reject. The subsequent local suite passed 226 Rust and 45 Python
tests and both invalid-tagged ARM variants. No target execution was performed.

## Offline runtime supervision - 2026-12-06

Code commit 1e8582fd3ea294651c6c840e62f66303ff27707d passed GitHub run 47564673611: 236 Rust and 45 Python tests, with both non-installable ARM variants verified. The new supervisor is a simulated policy only; no watchdog, radio, RF or physical safety behavior was tested.

## Cross-branch audit â€” 2026-12-19
Inspected existing results (not fresh local or physical tests).
| Exact source | Run / job | Result / limits |
|---|---|---|
| 7b7a167d5e4ebf05d6815a4fa69e4c500e0fa62b | [49024888987](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/49024888987), jobs 150794986679 and 150794986410 | PASS; independent boundary, host Rust, ARM build/link, offline BTF export and guarded USB checks, Windows mocked bindings; no physical startup |
| 065cd30e3684ffd3fde254da2063d4cd87482231 | [49025994680](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/49025994680), job 150798505042 and [49025990362](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/49025990362), job 151022762088 | FAIL at Inspect guarded Alpha 01; first log ValueError: invalid source_commit. Prior steps incl Rust/ARM passed but full workflow failed. Windows mocked test job passed. |
| db99a6ea81eb14489232643d32b94b7ddb9d6b80 | GitHub tree 4ac22769c26565e0e23e722090b12df8410447d6, PR #3 | INCOMPLETE tree (two files only); no complete CI demonstrated for that HEAD |
| c9bd0bf8b2627660d7e84cf8ce212525ca1a10a7 | [50172086556](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/50172086556), [50172086658](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/50172086658) | PASS metadata, Cargo-deny and Cargo-about; 182/182 declared licences, not release or legal clearance |
| cdd141ee78e27536625cc2c279688fb65de353b4 | P0 candidate-review recovery, [hosted CI 50475434947](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/50475434947) | PASS: core and Windows mocked-binding jobs. The functional fix at cba8654 and raw-anchor clarification at cdd141e preserve the valid SHA check and all-three-unresolved guard. Qualification-report artifact 48,578 B, sha256 360e30075dcfd823b594467579403e761e9c8f46a99f62d4b535efdbd16807e6; no device access or physical startup. |
| 2026-12-19 | User-directed Z-Link logo reconstruction | PASS, file integrity only: docs/visual-references/zlink-boot.png is 1254 x 1254 RGB PNG; SHA-256 e889af29e5637668ec8c06872f5cc28a2934316f63471a6c1d807570181164a6. GitHub did not contain the reported historical file/commit. This is a reconstruction from the owner-supplied visual, not native LCD, RGB565, BTF, or radio validation. |

| 2026-12-19 | Offline RGB565 boot-logo preparation | PASS, host-only: `tools/prepare_boot_logo.py` produced docs/visual-references/zlink-boot-240x320.rgb565 from the preserved source. The raw 240 x 320 big-endian RGB565 reference is 153,600 B with SHA-256 80108afe0a0cac228b4ddae43e900531ee4ba8e20bd80ccfb0ffa16d49b38f97; manifest docs/visual-references/zlink-boot-240x320.json binds source, geometry and digest. Focused verifier tests: 2/2 pass. No native firmware, BTF, LCD panel, device, flash or radio test occurred. |
| 2fc95a6cb6f58ec6c5f0c1099f1cf07bd49ca73f | Offline logo evidence, [hosted CI 50478583872](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/50478583872) | PASS: core and Windows mocked-binding jobs, including checked RGB565 logo verification. Qualification-report artifact: 48,580 B; GitHub artifact digest sha256:5354b591c63291f9b5da284136ececbf7c0a8a53a06a7f583496940456d15c74. No device access, native startup, firmware installation or radio validation. |
| 2026-12-19 | Bootloader/storage offline preflight | PASS, reference-envelope evidence only: 13 decoded-image, 6 zero-key-BTF, 2 guarded-candidate-review and 12 private-recovery tests passed; independent-boundary scan passed. The checks retain invalid tags and `flash_authorized=false`, reject malformed vectors/transfers and protected-overlap assumptions. They do not access BARA, the OEM bootloader, SPI, USB or a device; compatibility, actual storage protection and non-booting-app recovery remain NOT VERIFIED. |
| 2026-12-19 | OEM bootloader compatibility | OWNER-REPORTED VERIFIED: owner reports compatibility with the installed BARA/OEM bootloader. No method, device log, candidate/package hash or recovery outcome was supplied; this task neither reproduced nor independently validated it. No authorization, flash, radio or storage-protection claim follows. |
| 2026-12-19 | P2 private-recovery material availability | BLOCKED: no private recovery-material mount is available in this Cloud workspace. The existing read-only verifier was inspected but not run against SPI, calibration or recovery files; no file names, contents or private values were read. This is not a recovery-test failure and does not change flash authorization. |
| 2026-12-19 | Local safe-suite rerun | PASS with declared prerequisites: tools 13/13 passed; experiment discovery has 112 passes and 17 expected skips (one Windows-only plus 16 generated-ARM-ELF checks). Artifact-dependent test classes skip only when their local ELF is absent; hosted CI builds the artifacts before running them. Independent-boundary scan passed. |
| 2512312d608323614cf78980591c2deec74eafff | Artifact-prerequisite correction, [hosted CI 50483368545](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/50483368545) | PASS: CI built the required ARM ELF before its dependent tests, which then passed alongside core, guarded Alpha 01, BTF/qualification, logo verification and Windows mocked bindings. Qualification-report artifact: 48,580 B; GitHub artifact digest sha256:008030347adc2de6627218142b96b089e695e09c6c27ef7ef6c7c2d0da9c28d1. No device access or physical startup. |
| d1e96a82edce33cb6227e0b4b3049deee3133ca5 | PR #4 merge, [hosted CI 50484230130](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/50484230130) | PASS: recovery First Boot Sprint merged to main after core, ARM/reference-layout, guarded Alpha 01, BTF/qualification, logo, and Windows mocked-binding jobs passed. Qualification-report artifact: 48,576 B; GitHub artifact digest sha256:4381007e26c387eed36ad59e4f18c0f42ada5db481e95dbcbf4fc479e08ccb88. No device access or physical startup. |
| 2026-12-19 | Post-merge P2 mount availability | BLOCKED: read-only directory checks found the documented private recovery mount, official fallback subdirectory, and readonly-export subdirectory absent. The private verifier was not run and no private file names, bytes, hashes, calibration values, port, SPI, flash, or RF interface were accessed. |
| 2026-12-19 | Owner-local P2 archive inventory | PARTIAL PASS / BLOCKED: four private backup archives and an official fallback package were located locally; one inspected archive has a manifest, a 4 MiB SPI image, and 16-byte marker encoding. The local recovery folder has no standalone 4 KiB calibration/marker file, and a constrained local text search found no historical post-recovery report candidate. No values, paths, hashes, bytes, device interface, or radio operation were retained; do not synthesize missing historical evidence. |
| 2026-12-19 | D-028 archive-consistency verifier | PASS, synthetic only: three tests accept two manifest-bound 4 MiB archive SPI copies and valid fallback-package digest while retaining false historical-calibration, post-recovery, physical-recovery, restore, and flash-authorization fields; mismatch, invalid marker, and manifest tampering reject. The strict private verifier is unchanged. No private archive, device, flash, or radio operation was run. |
| 2026-12-19 | Owner-local P2A archive-consistency result | FAIL for the owner-selected pair: `verify_archive_recovery.py` returned `archive SPI copies differ`. This records only a failed self-consistency check for that pair; it does not establish archive corruption, calibration preservation, post-recovery state, external-SPI protection, physical recovery, restore, or flash authorization. Both archives remain untouched; no private values or device interface were retained or accessed. |
| 2026-12-19 | Pinned Ferrite `.fbin` calibration source review | PASS, source-only: at `c9bd0bf`, Ferrite's archive checker validates a backup manifest's SPI SHA-256, rejects a blank 4 KiB calibration slice, and computes CRC-32 over `0x00F000â€“0x00FFFF`. This permits a private archive-derived checksum only; it is not historic P2B evidence, current-device evidence, or a physical recovery result. No private archive or device was accessed. |
| 2026-12-19 | Owner-local Ferrite archive calibration result | PASS, archive-only: the owner reported a manifest-bound 4 MiB `.fbin` archive passed the pinned Ferrite nonblank-calibration check and produced a private CRC. The value was not received or committed. This is not historic P2B evidence, current-device evidence, recovery/restore proof, a repair of the failed P2A pair, or flash authorization; no radio interface was opened. |
| 2026-12-19 | D-029 P2B physical qualification plan | PREPARED, non-executable: admission, bench controls, abort criteria, private evidence handling, and later review are documented. No device operation, port opening, reader load, bootloader entry, installation, recovery, flash, SPI, calibration, marker, or RF action was authorized or performed. Historic P2B remains BLOCKED. |
| 2026-12-19 | D-030 Ghidra P2 worksheet | PREPARED, offline-only: bounded static questions and redacted evidence/review rules were recorded for lawfully held files. Patching, bypasses, secret extraction, package generation, device connection, and physical-gate claims are explicitly excluded. No binary or device data was received. |
| 2026-12-19 | G-01 Cloud input availability | BLOCKED: workspace inventory found no bootloader/updater binary, BTF/FFW, or private recovery export. No binary, archive, decompilation, device interface, or radio action was accessed. Local Ghidra analysis must return only the redacted worksheet conclusion. |
| 2026-12-19 | D-031 local Ghidra automation | PASS, controller-only at `206f8720abeffb7027892494e5e196e8f481180b`, with Windows Git correction `9c08e4adcd9e82cc215f5f5375b37d9ae0f3ab21`, Headless logging correction `02a5e83910ffdb6ed9cc8b21520156ce7e515561`, and batch-safe import correction `19ad332b1ec186faf83009d9f7b607d30e6dd233`: `py_compile` and eleven Python regression tests passed for the standard-library checkpoint/controller. Tests cover ZIP-manifest binding, mismatch failure, private-recovery exclusion, traversal rejection, local metadata layout, non-overwriting Ghidra resume command construction, redacted mapping-script selection, Windows `git.exe` detection, separate/logically ordered Headless logs, and generated hard-link staging for batch-unsafe input names. Cloud doctor confirms Python/Git but no Ghidra Headless. No package, updater, project, decompilation, private backup, device, port, flash, or radio was accessed. |
| 2026-12-20 | Owner-local R0/R1 research setup | PASS, owner report: the access-controlled research layout/checkpoint database initialized, Ghidra Headless was found, and the public Ferrite-reference package manifest check passed in place. The initial Git doctor false BLOCKED result was traced to extensionless lookup and corrected before the next command. No package was extracted/published, no private recovery input was processed, and no device interface, radio action, or Ghidra binary analysis occurred. |
| 2026-12-20 | Owner-local first mapping invocation | BLOCKED, owner report: no redacted result was produced. Sanitized launcher output later identified Windows batch parsing of parentheses in the permitted BTF filename before Ghidra import; local project inventory found no artifact. The next correction uses a generated same-volume hard link only for this permitted input and cleans it afterwards. No BTF classification, private data access, device interface, radio action, or physical conclusion occurred. |
| 2026-12-20 | Owner-local corrected reader-BTF import | BLOCKED, owner report and `5304459802baf0fdddf34ea25acaeebc37e37515`: the generated hard-link import reached Ghidra, but Ghidra reported no load specification for the BTF and produced no program or post-script output. This is a container-type blocker only; no payload extraction, processor/offset inference, alternate loader attempt, private-data access, device interface, radio action, or physical conclusion occurred. |
| 2026-12-20 | Owner-local G-01 executable inventory | BLOCKED, owner report: read-only local Firmware inventory and Ferrite ZIP central-directory enumeration found no `.exe`, `.dll`, `.elf`, or `.axf`; no archive extraction, private recovery material, device, or radio was accessed. Existing BTF/FFW remain container-type blockers. G-01 requires a directly analyzable lawful executable or separately documented container format. |
| 2026-12-20 | Public G-01 input availability check | BLOCKED: read-only public GitHub release, current-main tree, and repository-code inventories found no release asset, `.exe`, `.dll`, `.elf`, `.axf`, or BTF-format document. Nothing was downloaded; no private material, device, or radio was accessed. This only records the current repository and does not rule out a lawful input elsewhere. |
| 2026-12-20 | Owner-local host-tool import preparation | PREPARED, owner report: a local Windows desktop-console executable was registered privately with role `unknown` by prepare-only Headless mode. The output was `Headless run prepared`; Ghidra and the executable were not started, and no device, radio, archive extraction, or physical conclusion occurred. Provenance/analysis-right attestation and host-tool scope review remain required. |
| 2026-12-20 | D-031 host-tool preflight route | PASS, controller-only: a redacted `host` report selects a separate read-only Ghidra script for an owner-attested desktop executable. The route reports only non-ARM host-program import status, conclusion, confidence, reviewer requirement, and limitation. It cannot run the executable, reveal architecture/name/address/bytes, classify a package/write path, access a device, or release P2. Targeted controller tests: 13 pass; no local Ghidra import was run in Cloud. |
Historical operator evidence is preserved at the pinned recovery handoff. Do not report device access, native physical startup, RF measurement or independent rollback as passed. See PROJECT_STATUS.md.
