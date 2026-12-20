# Decisions

**Current execution priority (owner approved): [First Boot Sprint](docs/FIRST_BOOT_SPRINT.md).** Logo and basic menu first; GPS and functional features follow. Preserve A1.1 and all physical safety gates. Token-efficient handoff and canonical GitHub status updates mandatory.


## A1.1 — Navigation First (2026-12-19, owner approved)
Supersedes A1 release ordering and satellite deferral only; retain Rust no_std, existing UI, safety, storage, bootloader and independent implementation. P0 recovery/CI remains mandatory. Alpha 01 startup/LCD/watchdog/GPS/USB/guarded BTF; Alpha 02 APRS RX/AX.25/KISS/station list; Alpha 03 original Garmin-style radar/waypoints/breadcrumb/GPX; Alpha 04 satellite TLE/SGP4/pass prediction/Doppler; Alpha 05 VHF/UHF FM RX/TX/VFO/memory; Alpha 06 scan/spectrum; Alpha 07 HF/AM/SSB/USB/LSB/CW RX; Alpha 08 CW/FT8/FT4 DSP; Alpha 09 DMR/YSF lab; v1.0 gate-passed release. APRS requires minimum VHF RX/AFSK before full radio milestone; TX separately gated. Preserve all earlier acceptance criteria by capability, not old alpha number. See [satellite specification](docs/SATELLITE_TRACKING_SPEC.md).
D-026: Owner approved Navigation First sequence; no runtime architecture rewrite. D-027: Satellite reference versions pinned; native dependency approval remains pending.


| ID | Decision | Status | Rationale |
| --- | --- | --- | --- |
| D-001 | Use a new private repository, `zaldyrs/zlink-rt950pro`. | Accepted | Keeps Z-Link work separate from Ferrite and existing experiments. |
| D-002 | Pin, audit and reference Ferrite `v0.9.10`; do not modify its checkout. | Accepted | Hardware knowledge must be grounded before work begins. |
| D-003 | Do not copy Ferrite source in M0. | Accepted | Avoids accidental licence/trademark mishandling while the project scope is being defined. |
| D-004 | Implement the manager as dependency-free static HTML/CSS/JS. | Accepted | It is inspectable, GitHub Pages-compatible and has no build-chain risk. |
| D-005 | Treat A/B/C profiles as a simulator UX model, not a hardware capability claim. | Accepted | The physical receiver/routing behaviour has not yet been validated on this radio. |
| D-006 | Keep firmware update disabled, with no USB API code. | Accepted | Bootloader framing, package validation, backup/recovery and hardware acceptance are not verified. |
| D-007 | Store simulator settings locally and make export/import explicit. | Accepted | No account, server, radio or network service is needed for M0. |
| D-008 | Use GitHub Pages only for the static manager. | Accepted | It is separate from radio transport; GitHub is not a substitute for a verified flashing protocol. |
| D-009 | Use `web-manager/` for the Pages artifact and reserve `simulator/` for a future headless/UI-test simulator. | Accepted | The static manager is directly deployable; firmware simulation needs a separate contract and toolchain. |
| D-010 | Gate the Pages deployment job on `ZLINK_PAGES_ENABLED=true`. | Accepted | The current plan rejects Pages for this private repository; CI must remain green while account/visibility choices stay with the owner. |
| D-011 | Build an original, dependency-free `no_std` core, with transmit unconditionally refused in the model. | Accepted | Host-test the independent state foundation before adding any physical output or firmware image. |
| D-012 | Label all spectrum samples and CSV rows synthetic; present relative levels, not dBm. | Accepted | No radio measurement or calibration exists. |
| D-013 | Treat I/Q access as unverified and audio as a separately sourced demodulated signal. | Accepted | The pinned source does not establish a usable I/Q path on this board. |
| D-014 | Keep spectrum state separate from A/B/C profile and APRS state; only explicit memory actions change browser memory. | Accepted | A simulated sweep must not imply RF ownership or disturb other modes. |
| D-015 | Keep the initial audio FFT demonstrator on generated samples only. | Accepted | The available path and performance are not yet verified for Z-Link hardware. |
| D-016 | Use the 2026-12-05 approved UI image and the master instruction's M0–M10 milestone names. | Accepted | Aligns work with the visual reference while keeping incomplete work visible. |
| D-017 | Keep coordinate and Doppler calculations manual and isolated from device operations. | Accepted | No GPS, TLE propagation, verified step size or radio protocol exists. |
| D-018 | Use the official Ferrite 0.9.10 release as the preferred external fallback candidate; exclude files that failed checks. | Accepted | User preference; the package is separate from Z-Link and does not replace a unit-specific backup or validated recovery procedure. |

D-001 and the private-plan rationale in D-010 record the original state. The
owner subsequently chose a public repository and Pages is enabled.

## Revisit triggers

- Importing upstream code requires a licence, notice and trademark review.
- Enabling a physical connection requires a read-only protocol proof first.
- Enabling flashing requires the M8/M9 safety gates in the roadmap to pass,
  and installation still requires the user's explicit authorization.


## 2026-12-19 — architecture A1 decision log
| ID | Decision | Status | Rationale / impact |
|---|---|---|---|
| D-019 | Main is the canonical cross-branch design/status/roadmap record. Update after each development cycle. | Accepted (owner direction) | Eliminates searching old chats/branches; evidence links pinned, prior snapshots preserved. |
| D-020 | Preserve original Rust no_std core and existing layout/build/test harness; use external working firmware and RE notes for independently authored implementation. No Ferrite runtime or source merge. | Accepted (owner direction; consistent with prior independent direction) | Avoid rework/licence coupling. C/RTOS/bootloader rewrites require ADR. Ferrite reference branch remains subject to upstream terms. |
| D-021 | Freeze broken independent HEAD; keep original PR #3 on hold; recovery anchor from last complete green 7b7a167. | Audit action completed; working-branch recovery pending | Full-tree loss/9572 deleted lines and later CI failure observed. No reset, force push, deletion or merge. Review manifest-only fix on new branch. |
| D-022 | Keep existing approved UI and browser manager, local Python adapter for independent Console protocol proposed after read-only/replay proof. | Accepted design direction; transport not implemented | Minimize new frontend effort; no live status claims. Installer isolated and blocked by gate. |
| D-023 | GPX/WGS84 and original relative radar as initial Garmin-compatible tracking; Garmin device-specific binary/FMI deferred pending model/permission. FT8/FT4 Console-first; DMR/YSF research only. | Accepted planning assumption; confirm exact Garmin model later | Portable data and MCU RAM/audio limits; no native digital voice or HF TX guarantee. |
| D-024 | New upstream release never automatically changes reference baseline. Use ADR with competing evidence, risk, licence, rollback, tests and owner review for architecture changes. | Accepted (owner direction) | Prevent trial-and-error. Ferrite v0.9.16 seen; retain pinned v0.9.15 reference and separate v0.9.10 recovery candidate. |
| D-025 | Guarded Alpha 01 offline BTF is not installable, no tags changed, no TX/flash without gate evidence and explicit approval of exact image. | Accepted; safety gate remains blocked | Supersedes older no-artifact statement only: guarded artifact exists, not a release. |
| D-028 | Add a separate, read-only `.fbin` archive-consistency verifier after historical post-recovery evidence could not be recovered. | Accepted (owner decision 2) | It may verify two archive manifests against their embedded 4 MiB SPI images, compare the images/calibration slices/16-byte marker, and verify a separately supplied fallback-package digest. It must always report historical calibration CRC, post-recovery state, physical recovery, restore, and flash authorization as false. It does not modify or weaken `verify_private_recovery.py`; no physical gate is closed. |
| D-029 | Prepare a non-executable physical P2B qualification plan for a possible future capture-only evidence track. | Accepted (owner direction; planning only) | Preserve BARA and keep every radio operation blocked. The plan cannot recreate historic P2B evidence or authorize Ferrite/Z-Link installation, reader loading, recovery, or TX; a separate exact-operation authorization remains mandatory. |
| D-030 | Prepare a bounded Ghidra worksheet for documented P2 questions only. | Accepted (owner direction; offline analysis only) | It may classify static package/write/reader/protected-storage/reset paths from lawfully held files, with redacted evidence and independent review. It may not patch/bypass, extract secrets, generate packages, import code, connect to the radio, or release any physical gate. |
| D-031 | Add reproducible local automation for the bounded D-030 worksheet. | Accepted (owner direction; offline research only) | The standard-library controller and read-only Ghidra report scripts preserve local projects, reject private recovery/SPI/calibration inputs, retain checkpoints locally, and emit only redacted conclusions. They contain no radio, serial, flashing, package-generation, validation-bypass, signing, or physical-gate capability. |

For future architecture decisions append an ADR: ID/date, problem, existing design/decision, alternative(s), pinned evidence, licence/provenance, compatibility/safety impact, test acceptance, rollback, owner approval/status. Never silently change accepted decisions.
