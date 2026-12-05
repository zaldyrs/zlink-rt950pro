# Changelog

All notable changes are recorded here. This project begins at the M0 planning
stage; no firmware has been imported, built, signed or flashed.

## Unreleased — backup safety

- Add an isolated, deliberately non-bootable ARM link smoke experiment and
  structural checks. It is not a firmware image and must not be flashed.
- Replace the communication prototype's blocky font with an antialiased
  JetBrains Mono Bold subset and use the same family in the browser radio
  preview, separately attributed under SIL OFL 1.1.
- Add an independent tiled RGB565 A/B/C communication-screen prototype and a
  synthetic host preview; no device display driver or firmware image exists.
- Prepare a read-only comparator for two future calibration captures; no real
  calibration capture or restore has been established.
- Add erase/page geometry checks to the abstract storage guard, a read-only
  partial snapshot verifier and an evidence-based pre-flash readiness record.
- Record a fresh, private, read-only partial settings/channel snapshot with CRC
  checks; calibration and a proven restore remain outstanding.
- Add a host-tested storage-range planning guard and a native-sized simulated
  Settings menu; neither controls real hardware.
- Add a host-tested RGB565 drawing surface with caller-owned tile buffers and
  clipped rectangles; no display driver or physical screen output is provided.
- Cross-compile the independent `no_std` core library for the candidate
  Cortex-M4F Rust target locally and in CI; this does not link an application
  or produce firmware.
- Add paged channel selection and simulated recall from the radio preview;
  recall changes the active browser profile and synthetic spectrum only.
- Add an approved-style startup screen preview with a simulator-only Home
  control; the illustrated progress bar is not radio boot progress.
- Add a host-tested startup executor with an abstract backend and fail-stop
  inhibit retry; no physical board backend or installable image is provided.
- Record the user's selection of the official, separately stored Ferrite
  0.9.10 release as a fallback candidate; failed candidates remain excluded.
- Add an independent host-only startup model with ordered initialization,
  fail-stop recovery and unconditional transmit refusal; no hardware support.
- Add a native-sized synthetic waterfall showing the actual browser sweep
  history, with span and run/hold controls, and activate spectrum marker and
  tuning softkeys. Hide out-of-range stations in the larger synthetic radar.
- Expand the approved-style radio preview with separate APRS radar, station
  details and setup plus satellite selection, tracking and Doppler screens.
  Add synthetic radar zoom/orientation and station selection, alongside
  receiver, scan and unavailable-decoder previews and screen softkeys.
- Add independent browser-local A/B/C profile editing, a native-sized channel
  memory preview, channel edit/copy/search, deletion confirmation and storage
  limit handling. Add version 2 profile backups and version 1 migration.
- Save the approved UI reference, document screen-level gaps, align the roadmap
  with M0–M10, and begin the dark-theme home and A/B/C communication preview.
- Add manual spherical distance/bearing and first-order Doppler calculators;
  both are browser-only, without GPS, prediction, device control or RF.
- Validate version 1 simulator backups before replacing local data, reject
  malformed station records and duplicate IDs, and ask before replacement.
- Reject invalid APRS frequencies instead of silently saving a default.
- Add backup round-trip and invalid-import tests.
- Start an original hardware-independent Rust core with three profiles and an
  unconditional transmit inhibit, plus host CI. No firmware image is built.
- Add a synthetic receiver spectrum and waterfall with band presets, manual
  tuning, step/span/mode controls, peak seek/hold, marker, memory save/recall,
  favorites, synthetic signal log, CSV export and expanded view.
- Document the pinned hardware evidence and unverified I/Q, audio, performance
  and streaming boundaries in `docs/SDR_FEASIBILITY.md`.
- Add a generated-audio FFT and one-pole low-pass demonstration, with no
  microphone, radio or I/Q input.

## 0.6.0-alpha.0 — 2026-12-04

- Created the independent `zaldyrs/zlink-rt950pro` project record.
- Pinned Ferrite `v0.9.10` to commit
  `b5fd2a7baa71a3cea2b58ac99e045617849b8c73` for reference-only M0 audit.
- Recorded the upstream PolyForm Noncommercial 1.0.0 obligation and trademark
  boundary.
- Added the static Z-Link Web Manager/simulator:
  - A/B/C profiles;
  - local channel memory and receiver seek/save;
  - Garmin-style APRS radar and setup;
  - separate satellite TX/RX frequency setup;
  - local JSON export/import.
- Added a GitHub Pages workflow and Node-based deterministic logic tests.
- Kept every firmware/USB flashing control disabled by design.
