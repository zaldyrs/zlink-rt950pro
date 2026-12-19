# Z-Link OS for RT-950 Pro

## A1.1 — Navigation First (2026-12-19, owner approved)
Supersedes A1 release ordering and satellite deferral only; retain Rust no_std, existing UI, safety, storage, bootloader and independent implementation. P0 recovery/CI remains mandatory. Alpha 01 startup/LCD/watchdog/GPS/USB/guarded BTF; Alpha 02 APRS RX/AX.25/KISS/station list; Alpha 03 original Garmin-style radar/waypoints/breadcrumb/GPX; Alpha 04 satellite TLE/SGP4/pass prediction/Doppler; Alpha 05 VHF/UHF FM RX/TX/VFO/memory; Alpha 06 scan/spectrum; Alpha 07 HF/AM/SSB/USB/LSB/CW RX; Alpha 08 CW/FT8/FT4 DSP; Alpha 09 DMR/YSF lab; v1.0 gate-passed release. APRS requires minimum VHF RX/AFSK before full radio milestone; TX separately gated. Preserve all earlier acceptance criteria by capability, not old alpha number. See [satellite specification](docs/SATELLITE_TRACKING_SPEC.md).


> **Current development record (19 Dec 2026):** Read [Project status](PROJECT_STATUS.md), [Architecture A1](docs/ARCHITECTURE_BASELINE.md), [Roadmap](ROADMAP.md), [Reference evidence](docs/REFERENCE_EVIDENCE.md) and [Chat handoff](CHAT_HANDOFF.md) before work. The independent branch HEAD is incomplete; do not merge PR #3. Frozen complete CI-green recovery anchor: [recovery/independent-alpha01-20261219](https://github.com/zaldyrs/zlink-rt950pro/tree/recovery/independent-alpha01-20261219). Guarded offline BTF exists historically, but no valid installable independent firmware; physical startup NOT TESTED. The description below reflects the older main prototype.


Z-Link OS is an **independent, non-flashing early-stage project** for exploring a
future RT-950 Pro experience. Version `0.6.0-alpha.0` contains a browser
simulator and a GitHub Pages Web Manager prototype; it does not contain a
firmware image, a radio transport, a bootloader implementation, or any code
that writes to a radio.

## What is here now

- A static Web Manager/simulator with independently editable browser-local A,
  B and C frequencies, modes, bandwidths and sample seek catalogs.
- Local channel memory, receiver seek/save, APRS radar/setup and separate
  satellite TX/RX controls.
- A synthetic swept-level spectrum and waterfall, peak hold/seek, marker tuning,
  receiver memory favorites, CSV export and 240×320 scope/waterfall previews. These are
  not live RF, I/Q or calibrated measurements; see [SDR feasibility](docs/SDR_FEASIBILITY.md).
- A browser-only audio FFT and adjustable low-pass using generated tones.
- An approved visual reference and partial dark-theme radio UI previews,
  including separate APRS radar and satellite screens; reference screens still
  need complete implementation and visual acceptance.
- Manual coordinate distance/bearing and approximate Doppler calculators. They
  do not provide GPS, satellite prediction or control a radio.
- Browser-local configuration persistence, channel edit/copy/search and JSON
  export/import. Version 2 imports legacy version 1 simulator backups.
- A hard-disabled firmware-update area. There is deliberately no WebUSB,
  WebSerial or flashing code.
- A pinned M0 audit of Ferrite `v0.9.10` as a hardware reference only.
- An original, hardware-independent Rust core modelling three profiles and
  rejecting every transmit request. It now includes an abstract startup and
  failure sequence; neither is a firmware image or electrical safety proof.

Use the [GitHub Pages simulator](https://zaldyrs.github.io/zlink-rt950pro/).
For a local preview, serve `web-manager/` over HTTP (for example,
`python -m http.server 4173 --bind 127.0.0.1`) and open
`http://127.0.0.1:4173/`. Browsers may block module imports from a `file:` URL.

## Safety boundary

This repository is safe to inspect and run in a browser. It **must not** be
used to flash an RT-950 Pro. Flashing remains disabled until the stock
bootloader framing, signed-package validation, full-chip backup/recovery and
on-radio acceptance tests have each passed and been recorded.

## Upstream reference and licensing

The M0 reference is [FerriteFW/ferrite `v0.9.10`](https://github.com/FerriteFW/ferrite/releases/tag/v0.9.10),
commit `b5fd2a7baa71a3cea2b58ac99e045617849b8c73`. Ferrite is licensed
under PolyForm Noncommercial 1.0.0 and reserves its names and logo for
FerriteFW releases. No Ferrite source, binaries, assets, signing keys or
trademarks are included here; see [the audit](docs/M0_HARDWARE_REFERENCE_AUDIT.md).

The original Z-Link work has no distribution licence yet. Public visibility
does not itself grant a licence. Do not represent it as a Ferrite release.

The user selected the official, separately stored Ferrite 0.9.10 release as a
fallback candidate. It is not included in this repository or needed to run
Z-Link. Its signature and package checks do not prove a safe restoration or
replace a unit-specific calibration and settings backup.

## Development

The Web Manager deliberately has no dependency install or build step.

```powershell
npm run test:web
cargo test --workspace --locked --offline
```

Read the project record before working on a milestone:

- [Development story](DEVELOPMENT_STORY.md)
- [Decisions](DECISIONS.md)
- [Test history](TEST_HISTORY.md)
- [Known issues](KNOWN_ISSUES.md)
- [Roadmap](ROADMAP.md)
- [Recovery materials inventory](docs/RECOVERY_MATERIALS.md)
- [Pre-flash readiness](docs/PREFLASH_READINESS.md)
- [Calibration preparation](docs/CALIBRATION_PREPARATION.md)
- [Ferrite recovery and data-preservation audit](docs/FERRITE_RECOVERY_AUDIT.md)
