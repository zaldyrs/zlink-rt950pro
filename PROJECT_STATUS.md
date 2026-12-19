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
| codex/first-boot-sprint @ cdd141ee78e27536625cc2c279688fb65de353b4 | New branch from 7b7a167; cba8654 adds only the candidate-review workflow, reviewer and tests, and cdd141e documents the raw-regex anchor. The failing regex escaped its end anchor twice; all three unresolved whole-path findings are now required explicitly. | Hosted [CI 50475434947](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/50475434947) PASS: core and Windows mocked bindings. Qualification-report artifact: 48,578 B, sha256 360e30075dcfd823b594467579403e761e9c8f46a99f62d4b535efdbd16807e6. No physical startup. |
| dev/rx-alpha-operation @ f12e41eb76b089ab34a16d4a78fca4f827aaf451 | RX audio, routes, seek and private reference build experiment; PR #2 open | Preserve separately; selectively review original independent code, no wholesale merge |
| dev/ferrite-baseline-0.9.15 @ c9bd0bf8b2627660d7e84cf8ce212525ca1a10a7 | Full Ferrite source imported in firmware/ under upstream licence; isolated geo/track modules; no integrated Z-Link release | Reference quarantine; no merge into independent target |

PR #3 warning posted; recovery branch created without resetting original refs. Determine how full-tree loss happened using changes between 065cd30 and 46cba338/874e3b5/db99a6e. Do NOT rewrite history. Review the two final manifest files against the green tree and failing fixture before selectively applying on a new working branch. Keep guard flags and invalid model tags; run focused tests then existing full core CI. No wholesale file moves or rebuild of verified components. Check PR diff shows no unexpected deletion, including docs and workflows, before asking to merge.

## Evidence and gates
| Area | State | Evidence / next gate |
|---|---|---|
| Recovery files | HISTORICAL OPERATOR PASS | Two 4 MiB SPI dumps matched, calibration/CRC/header consistency passed; signed reader-to-Ferrite recovery observed. Marker content, backup binding and rollback after failed independent boot remain unproven. Private files stay local. |
| Device | HISTORICAL OPERATOR PASS | Windows COM15 CH340 read-only open and UID match on reported session; no live device here. Recheck identity only when appropriate for a new physical session, not every offline iteration. |
| Device current report | PRESERVE BARA; NOT RE-PROBED | Radtel RT-950 Pro is reported on BARA v2.0.0, build date 2026-12-03, via CH340 previously COM12. Existing SPI and calibration backups remain private. This task did not open the port; preserve BARA until a Z-Link candidate and recovery procedure are validated. OEM bootloader compatibility and external-SPI protection remain unverified. |
| Independent software | GREEN PINNED SNAPSHOT | [CI 49024888987](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/49024888987) core, ARM link, guarded offline export and Windows mocked bindings success. Earlier exact code 74306b14862694ef0a07b4f337a879e67b1ad4ca had 272 Rust, 95 Python, 10 Windows test executions per historical handoff. Do not claim those counts for later runs without logs. |
| Diagnostic Alpha 01 BTF | OFFLINE REVIEW ONLY | USB variant 23,552 B / 22,468 B decoded, hash recorded in [historical handoff](https://github.com/zaldyrs/zlink-rt950pro/blob/7b7a167d5e4ebf05d6815a4fa69e4c500e0fa62b/CHATGPT_CONTINUATION_LATEST.md). Intentional model tag rejection; no valid installable independent BTF. |
| Native electrical startup | NOT TESTED | Pre-inhibit interval, actual inherited clock/watchdog budget, stack aliases and nested exceptions, fault stop, LCD timing, RF/current monitoring and recovery are unresolved; [startup review](https://github.com/zaldyrs/zlink-rt950pro/blob/7b7a167d5e4ebf05d6815a4fa69e4c500e0fa62b/docs/ALPHA01_STARTUP_REVIEW.md). |
| Ferrite experience | REFERENCE HARDWARE REPORTED | Official recovery v0.9.10 and user-reported RX experiment 6350b86 with Z-Link splash and SSB installed; neither proves independent kernel, RX sensitivity or safety. |
| Original Z-Link boot logo | BLOCKED: provenance artifact unavailable | Required historical asset is zlink-boot.png, reported at RX experiment 6350b86. It is absent from all cloned refs/object history; git fetch origin 6350b86 found no remote ref and GitHub's commit lookup returned 422. No verified repository path or SHA-256 is available; do not regenerate, substitute, or integrate a replacement. Recover the original asset or full source commit before LCD-logo work. |
| Dependency audit | CI PASS / LEGAL OPEN | [50172086556](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/50172086556) exact inventory and [50172086658](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/50172086658) Cargo-deny/about succeeded at c9bd0bf. 182/182 SPDX declarations, zero unresolved metadata. PolyForm source restrictions, notices, non-Cargo assets and SSB patch rights remain. |
| UI / console | PROTOTYPE | Existing web-manager + 240x320 approved image; independent live protocol, installer, actual RF/PCM/GPS and display hardware unverified. |
| Product release | BLOCKED | No valid independent flashable candidate. No physical operation; no TX. Do not replace release gate with percent-complete. |

## Immediate next work (in order)
1. P0: Inspect the complete 113-file recovery PR #4 diff and obtain merge review; CI 50475434947 is green. Preserve history and exact CI; no forced ref change or merge without review.
2. P1: Recover and hash the original zlink-boot.png from the reported 6350b86 source or a local historical artifact, then record its verified path, full source commit and SHA-256. Do not create an alternative logo. Refresh [reference register](docs/REFERENCE_EVIDENCE.md) only for unresolved startup facts.
3. P2: Close pre-installation gate evidence (handoff/clock/watchdog, stack/fault, RF inhibit timing, protected map, monitored bench and recovery); bring-up plan and package review only. User has cable/limited bench; lack of necessary monitoring is a blocker, not permission to infer safety.
4. P3: Reuse existing browser manager, replay helpers and core for read-only console foundation; first RX, scan, APRS, navigation and HF features follow roadmap. DSP offline first; DMR/YSF isolated research.

No firmware code, flash contents, radio settings, or upstream baseline changed in the documentation audit. CI results above were inspected through GitHub; not new physical or local build results.
