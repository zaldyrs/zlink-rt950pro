# Z-Link OS Alpha 0.1 status

## Current phase

Phase B — approved Z-Link branding, local SSB-input verification and exact
source-baseline import. A local-only navigation-math module is integrated and
host-tested; RX-only safety validation and release packaging are still
incomplete.

## Evidence recorded on this branch

- Branch: `dev/ferrite-baseline-0.9.15`.
- Latest audited implementation commit before the source import: `b8fbe43`.
- Verified upstream tag: `v0.9.15`, annotated tag `b06b06106b5a386dc51b2f48f88d149fc5f2b94f`, target commit `c7c0f7de1b9c0c5036e7ecf422fdc937f35d73d0`.
- The checked-in `firmware/` baseline is an exact source export of that commit,
  excluding only Ferrite logo and promotion assets. The earlier
  `upstream/ferrite` audit snapshot remains incomplete and is not the build
  source.
- The project owner provided an approved Z-Link base mark. `web-manager/assets/zlink-logo.png` is now the Web Manager mark and favicon; it contains no Ferrite branding.
- A user-supplied RT-950 Pro BTF was inspected locally. Its SHA-256 is `6ae458b6648bce46505378fea9e0c06a54bda2e1f1afe0807b3047b495d52a9a`; local extraction found the known 15,832-byte SSB payload with SHA-256 `343076b9e4726056e8db469834f2610e5683095bf19b41674eb5d5bf0fa3dc9f`. Neither binary is committed. See `docs/LOCAL_SSB_INPUT.md`.
- Exact Cargo.lock count: 182 packages. `cargo metadata --locked --offline` resolves all 182 and every entry has a declared SPDX expression. This is metadata completion, not legal clearance.
- Local `cargo-deny 0.18.3 check licenses` passed against the full verified upstream tree with the checked-in policy.
- Local `cargo-about 0.9.3` generated `THIRD_PARTY_LICENSES.html` from the full verified upstream dependency graph.
- `npm run test:web` passed: 26 tests.
- `cargo test --workspace --locked --offline` passed on the checked-in exact
  source baseline. This is a host test result, not RT950 Pro hardware evidence.
- `cargo fw --locked --offline` completed successfully for the checked-in
  source baseline. Its target feature graph contains the default `bk4829` and
  `ferrite-radio` features, not their `tx` features. These are baseline
  observations, not Z-Link compatibility or hardware-safety proof.
- The v0.5 archive's self-contained fixed-point navigation math is now in
  `ferrite-app::zlink::geo`. Five host tests passed, including 2,000
  deterministic comparisons to a spherical reference and widest-input
  projection checks. The module has no radio, storage, display or device-I/O
  dependency; `ZLINK-1` enforces that narrow boundary. It is not exposed in a
  device UI and is not a hardware validation result.
- `ferrite-app::zlink::track` now supplies in-memory track-record validation,
  CRC encoding/decoding and admission rules. Its three tests pass. It has no
  persistent-storage, UI, simulator or radio-task integration; the archive's
  flash-region patch remains deliberately unported.

## Audit status

| Measure | Actual result |
| --- | --- |
| Cargo metadata entries verified | 182 / 182 |
| Cargo metadata entries unresolved | 0 |
| Cargo license policy | Passes for the full upstream source tree |
| Z-Link branding asset | Present in the Web Manager; no Ferrite mark used as Z-Link identity |
| Complete firmware source baseline | Present; provenance recorded; no Z-Link feature port yet |
| Binary SSB input | Verified as a local-only user input; not redistributed |
| Non-Cargo asset / trademark / binary-patch audit | Open |
| Overall completion percentage | Not meaningful while hard source, rights, safety and hardware gates remain open; no 100% claim is permitted |

## Build and test status

There is no integrated Z-Link firmware build. The checked-in `firmware/` tree
is a complete, compilable Ferrite-derived baseline, but no Z-Link feature has
yet been enabled in a device target. The root workspace remains the independent
`core` prototype. No Z-Link target image, BTF package, checksum or hardware
test result exists for Z-Link OS Alpha 0.1.

## Outstanding blockers

1. The SSB patch is local-only and absent from Git. Its availability does not establish redistribution rights; do not publish it or a stock-derived BTF.
2. A reviewed RX-only integration with defence-in-depth hardware-level TX inhibition and tests. Upstream has transmitting paths, so its passing tests are not evidence of a Z-Link RX-only safety case.
3. RT950 Pro bootloader, memory-layout and BTF-package compatibility evidence. A stock BTF input is available locally, but a Z-Link package has not been specified or validated.
4. Hardware validation and explicit authorization before any physical flash operation.
5. Owner selection of a distribution licence for independent Z-Link material before any external distribution. The owner has confirmed the current project is noncommercial and experimental under the Ferrite licence.

## GitHub Actions

- Latest successful exact-version inventory: <https://github.com/zaldyrs/zlink-rt950pro/actions/runs/49905446111>. It verified the tag commit, collected the 182-entry offline metadata inventory, uploaded `license-audit`, and recorded the remaining gates.
- Latest successful dependency review: <https://github.com/zaldyrs/zlink-rt950pro/actions/runs/49905446150>. It verified the same source, ran `cargo-deny` and `cargo-about`, and uploaded `dependency-license-review`.

## Firmware readiness

**BLOCKED — no firmware package may be produced or flashed.**

## Next action

Add separately testable, receive-only Z-Link functionality while designing a
defence-in-depth TX-inhibition boundary. Do not produce executable packages or
perform device operations until the safety and hardware gates are closed.
