# License review stage 3
Verified upstream v0.9.15 manifests inherit workspace license for ferrite-core, ferrite-app, ferrite-radio, si4732, bk4829, uaprs and firmware. Workspace license: PolyForm-Noncommercial-1.0.0. Preserve Required Notice: Copyright 2026 Alex Harvey (https://ferritefw.dev).

Locked offline Cargo metadata now verifies a declared SPDX expression for all
182 exact package entries, including cortex-m 0.7.10, embassy-sync 0.8.0,
embedded-hal 0.2.7 and 1.0.0, heapless 0.9.4, serde 1.0.229, sgp4 2.4.0 and
ufmt 0.2.0. The pinned cargo-deny policy passes on the full upstream tree.
This resolves package-metadata collection only; it does not itself establish
distribution compatibility, source-notice completeness or asset rights.

Silicon Labs SSB patch and other binary assets require separate provenance and
rights review. No release clearance. Next: complete source import, verify
notices and non-Cargo assets, implement TX inhibit, compile and test before
flashing.
