# Dependency audit handoff

The original `dependency-inventory.csv` beside this note is a historical,
preliminary inventory and retains `PENDING` values. The canonical current
deliverables are at the repository root.

Evidence now recorded for Ferrite `v0.9.15`:

- `Cargo.lock` has 182 entries and no direct Git sources.
- Locked offline Cargo metadata resolves 182 packages and every entry has a
  declared SPDX expression.
- The pinned `cargo-deny 0.18.3` licence policy passes on the full verified
  upstream checkout.
- The firmware target resolves 127 packages; the remaining locked entries are
  workspace, host, build or simulator dependencies.

This is not release clearance. Preserve the Ferrite PolyForm notice, exclude
Ferrite branding, and keep the Silicon Labs SSB patch absent pending separate
rights review. Full source import, a RX-only TX-inhibition design, target
build validation, package compatibility and hardware tests remain mandatory.
