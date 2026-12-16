# Z-Link firmware source baseline

This directory is the Z-Link OS experimental firmware source baseline, derived
exactly from [Ferrite v0.9.15](https://github.com/FerriteFW/ferrite/tree/v0.9.15),
upstream commit `c7c0f7de1b9c0c5036e7ecf422fdc937f35d73d0`, before Z-Link
changes. The original source licence, required notice and third-party notices
are retained in this directory.

Z-Link is an unofficial, noncommercial experimental derivative. It is not a
FerriteFW release and is not supported by FerriteFW. It must not use the
Ferrite, Ferrite Console, Ferrite Pocket or FerriteFW names or logo as its own
product identity. Ferrite logo assets and promotion material have deliberately
not been imported; Z-Link's separate approved mark is used by the Web Manager.

## Safety and distribution boundary

- This source tree is for review and host-side testing only at this stage.
- No Z-Link BTF/FFW package has been produced, and no device has been flashed.
- The user-supplied stock BTF and extracted Si473x SSB patch are local-only
  inputs and are not contained here; see `../docs/LOCAL_SSB_INPUT.md`.
- RX-only is an active engineering requirement, not a claim established merely
  by this import. Upstream transmit paths are present in the baseline and must
  be removed or positively inhibited with tests before a Z-Link device build is
  considered.
- Never write calibration, bootloader, MCU-flash or device-identity data.

## Licence and attribution

Ferrite-derived material is available under the PolyForm Noncommercial License
1.0.0. It permits the current noncommercial experimental use, subject to its
terms. Read `LICENSE.md`, `TRADEMARKS.md`, `THIRD-PARTY-LICENSES.md` and
`ZLINK_NOTICE.md` before redistributing any part of this source tree.

Z-Link changes are recorded in the enclosing repository history. A generally
useful Ferrite fix should also be proposed upstream as described in
`CONTRIBUTING.md`.
