# License audit report

## Scope and evidence

- Source baseline: Ferrite v0.9.15 commit `c7c0f7de1b9c0c5036e7ecf422fdc937f35d73d0`.
- Cargo.lock entries: 182.
- cargo metadata packages: 182.
- Entries with a declared SPDX expression: 182.
- Unresolved Cargo metadata entries: 0.
- Evidence command: `cargo metadata --locked --offline --format-version 1`.

## Interpretation

Every lockfile entry is correlated with an exact metadata package and its declared SPDX expression. This is dependency metadata completion only; it is not legal clearance.

## Release blockers

- The checked-in Z-Link snapshot is incomplete: 1,012 files from the verified upstream tree are absent, so no integrated firmware build exists.
- Ferrite is PolyForm Noncommercial 1.0.0 and requires the upstream notice. Any commercial use or distribution outside that licence needs permission from its copyright holder.
- Ferrite trademarks and logo assets are reserved. An approved Z-Link replacement logo has not been supplied.
- The Silicon Labs SI4732 SSB patch is not distributed by upstream and must not be added without separate usage and redistribution rights.
- No RT950 Pro BTF packaging specification, compatible bootloader evidence, or hardware validation is present.

## Status

Do not claim `LICENSE AUDIT COMPLETE — 100%` or produce a first-trial firmware package while any blocker above remains open.
