# Z-Link OS for RT-950 Pro

Z-Link OS is a **noncommercial, early-stage experimental derivative** for
exploring a future RT-950 Pro experience. It contains a browser simulator, a
GitHub Pages Web Manager prototype, and an exact Ferrite `v0.9.15` source
baseline for review and host-side tests. It does not contain a Z-Link firmware
image, radio transport, bootloader implementation, or code that writes to a
radio.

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
- A complete, provenance-recorded Ferrite `v0.9.15` source baseline in
  `firmware/`, with Ferrite logo and promotion assets excluded.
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

## Upstream source and licensing

The checked-in source baseline is [FerriteFW/ferrite
`v0.9.15`](https://github.com/FerriteFW/ferrite/tree/v0.9.15), commit
`c7c0f7de1b9c0c5036e7ecf422fdc937f35d73d0`. Ferrite is licensed under
PolyForm Noncommercial 1.0.0 and reserves its names and logo for FerriteFW
releases. The retained source licence and required notice apply to this
derivative; see `firmware/ZLINK_NOTICE.md`. Ferrite logo and promotion assets,
stock binaries, signing keys and trademarks as a product identity are excluded.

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
