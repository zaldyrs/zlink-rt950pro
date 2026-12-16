# Local SSB input record

This record identifies a user-supplied stock RT-950 Pro firmware input used
only for local SSB-patch verification. It contains no proprietary firmware or
patch bytes.

## Verified local input

- Filename supplied by the project owner:
  `RT_950Pro_V0.30_261112_SSB_patch.BTF`
- BTF size: 394,216 bytes.
- BTF SHA-256:
  `6ae458b6648bce46505378fea9e0c06a54bda2e1f1afe0807b3047b495d52a9a`.
- Extraction tool: Ferrite `v0.9.15` `tools/ssbpatch.py`.
- Extracted Si473x patch: 15,832 bytes, 1,979 records in six blocks.
- Extracted patch SHA-256:
  `343076b9e4726056e8db469834f2610e5683095bf19b41674eb5d5bf0fa3dc9f`.

The extracted hash matches Ferrite's documented known stock-patch hash. The
BTF and extracted patch remain outside this repository and are not release
artifacts. A future flasher may consume the owner-provided BTF locally only
after the Z-Link firmware, RX-only safety case, package format, and hardware
validation are complete. This record does not authorize redistribution or
flashing.
