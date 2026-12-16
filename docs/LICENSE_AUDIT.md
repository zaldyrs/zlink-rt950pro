# License audit — current evidence

The active branch targets Ferrite `v0.9.15`, not the historical `v0.9.10`
reference cited by earlier project documents. The verified upstream tag points
to commit `c7c0f7de1b9c0c5036e7ecf422fdc937f35d73d0`.

The current `upstream/ferrite` directory is a partial snapshot, not a full
upstream checkout. Of the 1,085 files in that verified release, 73 are present
byte-for-byte and 1,012 are absent. The other five files in the snapshot are
Z-Link audit records. Do not treat that directory as an integrated or
buildable firmware baseline.

The automated evidence is reproducible with the pinned audit policy and tool
versions:

```sh
cargo-deny 0.18.3 check licenses
cargo-about 0.9.3 generate
```

`dependency-inventory.csv` correlates all 182 Cargo.lock entries to exact
locked metadata and their declared SPDX expressions.
`THIRD_PARTY_LICENSES.html` supplies generated Cargo-package license texts and
package attribution. `license-audit-summary.json` deliberately says
`METADATA_COMPLETE_NOT_LEGAL_CLEARANCE`.

Ferrite is licensed under PolyForm Noncommercial 1.0.0 and requires this
notice in downstream copies:

> Required Notice: Copyright 2026 Alex Harvey (https://ferritefw.dev)

Its names and logo are reserved for FerriteFW releases. A changed build needs
its own name, must say it is unofficial and unsupported by FerriteFW, and must
not use upstream logo assets. The Silicon Labs SI4732 SSB patch is intentionally
absent upstream and from this repository; importing or distributing it requires
separate rights confirmation.

## Status

**LICENSE AUDIT COMPLETE — 100% must not be claimed.** The remaining
non-Cargo asset, trademark, usage-rights and distribution-licence decisions
are release blockers. See [PROJECT_STATUS.md](../PROJECT_STATUS.md) and
[`license-audit-report.md`](../license-audit-report.md) for the current,
evidence-based blocker list.
