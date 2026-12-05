# Z-Link OS — Ferrite v0.9.10 baseline decision

Decision: user requests actual Ferrite baseline rather than incremental
independent RF driver reconstruction. This supersedes the independent native
candidate as the intended first installation path. Preserve prior code and
guarded tests for research; do not merge their hardware drivers into Ferrite.

## Exact baseline and evidence

- Source: https://github.com/FerriteFW/ferrite/tree/b5fd2a7baa71a3cea2b58ac99e045617849b8c73
- Version: 0.9.10; pinned commit above, not moving main.
- User's own radio recovered with official signed Ferrite v0.9.10 TX;
  user reported nine post-recovery checks passed. No Z-Link hardware tests.
- Existing verified local backup and recovery files remain private and unchanged.
- Last independent RX integration CI at 0db092f passed, but independent
  physical operation and first installation were never validated.

## Licence and branding

Upstream LICENSE.md: PolyForm Noncommercial 1.0.0; Required Notice:
Copyright 2026 Alex Harvey (https://ferritefw.dev). Permitted personal
noncommercial hobby/research use includes changes. Commercial use needs
a separate licence. TRADEMARKS.md requires a changed build to have its own
name, omit the Ferrite logo and identify itself as unofficial and not
supported by FerriteFW. Keep required notices and third-party licences.
No assumption of commercial permission. Do not copy upstream code into
this repository or publish derivative firmware until intended use/licensing
is confirmed. The new CI obtains exact upstream source for comparison
and builds in an ephemeral runner, without uploading source or binaries.

## Architecture and change boundary

Use upstream firmware startup/HAL, radio task, chip drivers, path planner,
calibration, TX sequencing, audio, watchdog, storage, input, GPS and link
unchanged. Preserve storage layout and protected calibration/update/option
areas. Use existing app messages and rendering interfaces for Z-Link UI,
not direct register calls from UI. Keep both RX and TX build flavours; TX
must retain every upstream safety check and region/power/battery limit.

| Upstream component | Role |
|---|---|
| firmware/src/tasks/radio | Exclusive RF hardware owner |
| crates/ferrite-radio | Chip setup and RX/TX recipe implementation |
| crates/ferrite-core | Frequency, path, txseq, txcal, policy and messages |
| crates/ferrite-app | UI, screens, key handling, app messages |
| crates/ferrite-ui | Drawing and widgets |
| crates/ferrite-store | Existing protected storage layout |
| drivers | Existing radio, LCD, SPI and keypad drivers |
| tools/mkbtf.sh and ffw.py | Existing package build and verification |
| sim and sim-web | Test UI before native execution |

## Verification milestones

1. Reproduce unchanged source builds for host tests, RX and TX in parallel.
   New GitHub Actions workflow fetches the exact pin, verifies version,
   runs selected upstream regression tests and builds both target ELF
   variants with the pinned nightly. It runs the original fast-flash and
   stack checks. No installation files, signatures or release uploads.
2. After licence/use confirmation, create a separate baseline-derived
   source workspace. Preserve original history/notices. First changes
   limited to Z-Link branding/UI (no RF behavior or storage change).
3. Run original host/driver, UI simulator, target RX/TX, flash and stack
   checks again. Compare against baseline. Record any pre-existing failure,
   do not modify hardware logic merely to make a check pass. The upstream
   stackcheck.py describes a separate --nested estimate not currently a
   passing release gate; do not imply full worst-case stack proof.
4. Review first derivative package using upstream .ffw process (not raw BTF);
   include matching SPI resources, unofficial identity and exact hashes.
   Do not forge official signatures or bypass backup/protected ranges.
5. Physical installation only after specific candidate review and approval;
   verified backup does not establish recovery from all failure modes.
   First derivative RX-only build, then separately reviewed TX with bench
   verification. Antenna connected does not substitute for dummy load.
   Existing Ferrite may continue to operate normally.

No new independent RF initialization experiments. Do not use failed backups,
write private fingerprints to GitHub, flash hardware, or publish artifacts.
See upstream DEVELOPING.md, LICENSE.md, TRADEMARKS.md, firmware/Cargo.toml.

## Experimental use confirmation and first overlay

User confirmed experimental purpose. Proceed on the noncommercial hobby/research
basis only; no commercial permission assumed. Baseline run 47479887235 had RX
and TX jobs pass original target builds, slowcheck and stackcheck; host job was
still running at observation. No physical execution.

Use baseline/apply_presentation.py against a clean checkout of the exact pin.
It modifies only boot.rs and screens/info.rs: Z-Link wordmark, no upstream
logo drawing, unofficial experimental notice and retained copyright/licence.
Two obsolete original logo animation tests are replaced by a new wordmark
regression; other boot tests remain. The owner card, failure text, version,
boot timing and radio command paths are retained. About's original update
hint is removed from its short note; upstream update mechanism unchanged.
The logo part is not yet changed in packer/resources; no packaging or release
is allowed until brand/resource review completes. Existing UI golden images
may need intentional update, not blanket acceptance. New workflow verifies
UI and both target builds in separate jobs, without publishing firmware.
No radio hardware modules copied or modified by the overlay.

## First package verification stage

Original baseline host/RX/TX all passed run 47479887235. Presentation run
47480162213: RX and TX build/audits passed, UI library 68 tests passed,
app 1246 passed/3 failed/1 ignored. Failures were the changed About title
(mismatched navigation and >8-character constraint) and legacy owner-card
logo assertion. Keep About title; retain unofficial Z-Link notice. Update
only the obsolete logo assertion; keep navigation and width regressions.

Resource overlay now substitutes two valid transparent RLE masks for FLGO
in the host packer, retaining the original fixed slot, header and layout.
The workflow uses exact upstream mkbtf.sh for RX and TX independently,
with distinct experimental build IDs derived from source revision and kind.
The additional offline checker validates exact expected files/slots, model,
layout, per-resource CRC, matching IDs and blank logo part; original FFW
checker verifies SHA-256 and protected ranges. Candidate packages remain
inside ephemeral CI runners, with review manifest and hashes in job summary.
No firmware upload or release, no signature, no device access. Package
verification is not flash authorization. New results pending.

## Private local build route

The repository is public. No candidate package upload. See
[PRIVATE_EXPERIMENTAL_BUILD.md](PRIVATE_EXPERIMENTAL_BUILD.md). Added Linux/WSL2
private build tool and content-derived RX/TX ID shared by CI and local builds.
The offline checker now verifies BTF equality with the compiled binary,
exact padding, model tags and conservative erase extent below marker. No flash.

## Local preflight usability

Ignore Python cache directories and suppress bytecode writing before local
build imports. Added Windows offline dry-run procedure to private build doc.
No serial access or flash performed. Review actual candidate hash and backup
locally; no private recovery files are committed.
