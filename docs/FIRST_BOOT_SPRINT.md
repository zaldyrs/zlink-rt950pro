# First Boot Sprint — owner approved 2026-12-19

## P0 recovery checkpoint — 2026-12-19

- Working branch: codex/first-boot-sprint from recovery anchor 7b7a167d5e4ebf05d6815a4fa69e4c500e0fa62b; candidate-review fix cba8654d8c409b2443c59b196b3568991785c6bd, raw-anchor clarification cdd141ee78e27536625cc2c279688fb65de353b4, checked offline-logo evidence at 2fc95a6cb6f58ec6c5f0c1099f1cf07bd49ca73f, and local generated-ELF prerequisite correction at 2512312d608323614cf78980591c2deec74eafff.
- Scope: the existing guarded-review workflow, manifest reviewer and focused tests only. The reviewer now accepts a valid 40/64-character lowercase digest and requires all three existing unresolved whole-path entries. Invalid model tags, offline_only=true, flash_authorized=false, release=NO-GO, physical_startup=NOT TESTED, and non-installability remain mandatory.
- Evidence: local focused reviewer tests (2), offline-logo verifier tests (2), source/converted digest equality, independent-boundary scan, all 13 tools tests, and 112 experiment tests passed. Seventeen local experiment skips are declared prerequisites (one Windows-only and 16 generated-ARM-ELF); they apply only when the ELF is absent. Hosted [CI 50483368545](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/50483368545) built the ARM artifacts and passed the complete core, ARM/reference-layout, guarded Alpha 01, BTF/qualification, logo, and Windows mocked-binding jobs. Qualification-report artifact is 48,580 B with GitHub artifact digest sha256:008030347adc2de6627218142b96b089e695e09c6c27ef7ef6c7c2d0da9c28d1. This Cloud image still lacks cargo, Rust target and arm-none-eabi-objdump; no local ARM/ELF build was claimed.
- Physical device report, not re-probed here: RT-950 Pro, BARA v2.0.0, reported build date 2026-12-03; CH340 previously COM12. Preserve BARA and private SPI/calibration backups. OEM bootloader compatibility, external-SPI protection, exact recovery procedure and all first-flash gates remain open.

PR #4 merged to main as d1e96a82edce33cb6227e0b4b3049deee3133ca5 after [CI 50484230130](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/50484230130) passed at its head. P2 continues on a new branch; no firmware behavior changed in the merge.

## Original logo preservation gate

The reported historical asset zlink-boot.png from RX experimental commit 6350b86 is not present in any cloned ref or object, git fetch origin 6350b86 found no remote ref, and GitHub's commit lookup returned 422. On the owner's explicit direction, a faithful reconstruction based on the supplied logo image is stored unchanged at docs/visual-references/zlink-boot.png. It is a 1254 x 1254 RGB PNG with SHA-256 e889af29e5637668ec8c06872f5cc28a2934316f63471a6c1d807570181164a6. This records a user-directed reconstruction, not the unavailable historical bytes or physical-display validation. Do not redesign or regenerate it again.

`tools/prepare_boot_logo.py` prepares a reproducible, host-only reference at docs/visual-references/zlink-boot-240x320.rgb565: 240 x 320 big-endian RGB565, white 240 x 240 contain placement at (0, 40), 153,600 B, SHA-256 80108afe0a0cac228b4ddae43e900531ee4ba8e20bd80ccfb0ffa16d49b38f97. `tools/verify_boot_logo.py` checks the source and raw hashes against docs/visual-references/zlink-boot-240x320.json without Pillow. This reference is not in native firmware or a BTF and is not panel or radio validation. The existing guarded Alpha 01 implementation shows one diagnostic frame and stops; its timing/watchdog/pre-inhibit gates prohibit turning it into a logo/menu loop until P2 evidence closes.

## P2 bootloader/storage preflight — 2026-12-19

Read-only offline checks passed: 13 decoded-envelope tests, 6 zero-key-BTF tests, 2 guarded-candidate-review tests, 12 private-recovery tests, and the independent-boundary scan. They enforce the **reference** application interval `0x08003000..0x080F0000`, exclude the marker, reject malformed vectors/transfers, preserve invalid model tags, and require `flash_authorized=false`. Existing recovery material confirms only that the pinned official Ferrite v0.9.10 fallback package was previously retained and integrity-checked. The owner subsequently reported BARA/OEM bootloader compatibility verified, but supplied no method, device log, package hash or recovery outcome; record it as owner-reported, not independently reproduced evidence. The post-merge P2 availability check found the documented private mount and its official-fallback and readonly-export subdirectories absent, so the existing read-only verifier could not recheck the private SPI, calibration and recovery files. Owner-directed local metadata checks later confirmed four private backup archives and an official fallback package; one inspected archive contains only a manifest, a 4 MiB SPI image, and 16-byte marker encoding. Its local recovery folder had no standalone 4 KiB calibration/marker file, and no historical post-recovery report candidate was found by the constrained local text search. Under owner-approved D-028, `verify_archive_recovery.py` may establish archive self-consistency only; it never replaces the strict verifier and always reports historical calibration, post-recovery, physical recovery, restore, and flash authorization as false. Do not synthesize the missing report or replace historical expected values with newly computed ones. Reference external-SPI protection remains calibration `0x00F000–0x00FFFF` and bootloader update area `0x300000+`; neither boundary nor recovery from a non-booting independent application was tested on this device. No port was opened and no image, BTF, reader, restorer or SPI command was sent. External-SPI/recovery and all remaining P2 safety gates stay open.

P2A owner-local result: the verifier was run against two candidate archives and returned `FAIL: archive SPI copies differ`. This is a failed self-consistency check for that pair only; it establishes neither corruption nor any calibration, recovery, external-SPI, restore, or authorization claim. Preserve both archives unchanged and do not try arbitrary pairings.

The owner also ran the pinned Ferrite archive-only checksum method against one manifest-bound archive and reported a nonblank-sector PASS; its CRC remains private. This is an individual archive observation, not missing historic P2B evidence, proof of current BARA calibration, a repair for the failed P2A pair, or a reason to install Ferrite. No radio interface was opened.

Under D-029, [the P2B physical qualification plan](P2B_PHYSICAL_QUALIFICATION_PLAN.md) is prepared for a possible future capture-only evidence track. It is not a radio procedure or authorization: BARA remains preserved, and reader loading, firmware installation, recovery, BTF transfer, and TX remain prohibited unless later approved as an exact operation.

Under D-030, [the Ghidra P2 worksheet](GHIDRA_P2_WORKSHEET.md) is prepared for offline, redacted evidence only. It may resolve documented package/write/reader/protected-storage/reset questions, but it cannot patch, bypass, generate an image, contact the radio, or release P2.

G-01 is BLOCKED in Cloud because no legally held bootloader/updater input is mounted. Complete it locally and return only the worksheet's redacted result; do not upload a binary, archive, or Ghidra project.

D-031 prepares [local-only Ghidra automation](../GHIDRA_AUTOMATION.md): a
standard-library checkpoint/controller and two read-only redacted scripts for
candidate mapping and G-01. Its eight Cloud regression tests pass, but this host lacks Ghidra Headless, the
Windows research project, and a lawfully held analysis input. No firmware
package, updater, archive, recovery material, device interface, or radio was
accessed. The local tool rejects private recovery/SPI/calibration/backup inputs;
it cannot change the G-01 or P2 physical BLOCKED state until a local conclusion
is independently reviewed.
The prepared automation implementation is
`206f8720abeffb7027892494e5e196e8f481180b` on
`codex/offline-ghidra-automation`; it changes no firmware or physical gate.

Owner-local R0/R1 reports PASS for local research-layout initialization, Ghidra
Headless availability, and the public Ferrite-reference manifest-integrity
check in place. No package was extracted/published, no private recovery input
was processed, and no device interface or radio action occurred. The initial
Windows Git doctor false negative is corrected before the next command. G-01
mapping is next; physical P2 remains BLOCKED.
Correction implementation: `9c08e4adcd9e82cc215f5f5375b37d9ae0f3ab21` on
`codex/fix-windows-ghidra-doctor`.

The first local mapping invocation returned no redacted result and no sanitized
error signature. The bounded runner correction now separates application,
script, and launcher logs and fixes Headless argument order. Do not re-import
the BTF; continue only with resume mode after the correction is merged. This is
an offline tooling blocker, not a BTF, bootloader, recovery, or physical result.
Correction implementation: `02a5e83910ffdb6ed9cc8b21520156ce7e515561` on
`codex/fix-ghidra-headless-logging`.

Sanitized launcher output identified Windows batch parsing of parentheses in the
permitted BTF filename as the pre-import blocker; project inventory confirmed
no project was created. The next correction stages only this permitted input as
a generated same-volume hard link with a neutral filename, removes it after the
offline run, and blocks rather than copying on an error. Private recovery data
remains excluded. G-01 is still not a static or physical conclusion.
Correction implementation: `19ad332b1ec186faf83009d9f7b607d30e6dd233` on
`codex/windows-safe-ghidra-import`.

The corrected static reader-BTF import reached Ghidra but had no load
specification, so no program/mapping script ran. Treat the BTF as a container,
not a guessed ARM image: do not extract a payload, select another loader, or
infer an offset/processor. G-01 is BLOCKED until a lawfully held directly
analyzable updater/bootloader executable or a separately documented container
format is available. No physical gate changed.
Record implementation: `5304459802baf0fdddf34ea25acaeebc37e37515` on
`codex/record-btf-import-blocker`.

The owner then performed a read-only inventory of the declared local Firmware
directory and Ferrite ZIP central directory. It found no `.exe`, `.dll`,
`.elf`, or `.axf`, and extracted no archive. This confirms there is no directly
analyzable G-01 input among those references. It does not permit container
extraction, loader selection, processor/base/offset inference, package work,
or physical action. G-01 and all P2 physical gates remain BLOCKED pending a
lawfully held updater/bootloader executable or separately documented container
format.
Record implementation: `094bce997d0d9705140764bd1ec0d6705ab6ec36` on
`codex/record-executable-input-blocker`.

A further read-only public GitHub inventory found no repository release assets,
tracked `.exe`/`.dll`/`.elf`/`.axf` on current `main`, or public repository
code-search result for those extensions or a BTF-format document. Nothing was
downloaded. It only records current public-repository availability and does not
release G-01/P2 or rule out a lawful input elsewhere.
Record implementation: `d80b30770cd2bfb323d6bda6ba529325ebbd098a` on
`codex/record-public-input-availability`.

The owner later located a local Windows desktop-console executable and used
prepare-only mode with role `unknown`. The controller recorded private local
identity/checkpoint data and emitted `Headless run prepared`; it did not start
Ghidra, execute the candidate, access a device, or operate the radio. The
owner subsequently attested lawful acquisition, analysis permission, and
offline-only authorization. The ARM reference mapping report remains
inapplicable. D-031 now adds a read-only `host` preflight that can establish
only a low-confidence host-program import result; independent review is
required before G-01 tags/report. It cannot identify a protocol, access a
device, or release P2.
Host-tool preflight implementation:
`1f165299698ea0d6591c28781f1dc4aa1a259803` on
`codex/add-host-tool-preflight`.

The authorized owner-local `host` preflight then completed with redacted
low-confidence `host-tool-imported` and a non-ARM host program observed. This
establishes static import metadata only, not tool purpose, package handling,
device transport, write capability, radio behavior, or approval. No executable
runtime, device, firmware, package, or radio action occurred. Independent
review is mandatory before any G-01 tag review; P2 remains BLOCKED.
Result record: `0073c27925d0708006297bbed6ad7fb75649da16` on
`codex/record-host-preflight-result`.
Record implementation: `9b5a52ebaf1bcec033de0731d29626f1ad50db21` on
`codex/record-host-input-preparation`.

Current Cloud local-suite evidence: all 13 tools tests pass. Experiment discovery runs cleanly: 112 pass and 17 are explicit prerequisite skips (one Windows-only and 16 generated-ARM-ELF tests). The ELF skips occur only when the required local artifact is absent; hosted CI builds the artifacts before running these tests, so it retains full ARM qualification coverage.

Mission: first native Z-Link logo and basic menu on RT-950 Pro. Stable boot, keypad/encoder, power cycle and TX inhibited; recovery readiness mandatory. GPS and all functional APRS/navigation/satellite/radio/DSP features deferred until first boot; menu placeholders permitted. A1.1 Navigation First remains subsequent roadmap.
Read PROJECT_STATUS.md and AGENTS.md first; consult other canonical records selectively for the current blocker. Verify actual HEAD and last green CI. Frozen recovery anchor 7b7a167d5e4ebf05d6815a4fa69e4c500e0fa62b; PR #3 HOLD. Create new working branch from anchor, preserve tree. Review candidate manifest failure invalid source_commit using existing logs and tests; do not weaken guards. Reuse Rust core, LCD, startup, linker, BTF and USB tooling. Consult pinned JKI757/Hertzz58/Nicsure evidence only for unresolved questions. No full RE, refactoring or architecture changes. Build and run focused tests then existing full CI; check complete diff before push. Preserve invalid model tags and flash_authorized=false until all existing safety and recovery gates and separate owner authorization are satisfied. No physical flashing or TX before that; do not overwrite bootloader/calibration. Actual LCD logo/menu is physical acceptance, not simulator proof.
Token discipline: use scripts for repeatable checks, read only relevant files, avoid re-auditing unchanged evidence. Commit small verified milestones; update canonical main PROJECT_STATUS.md, TEST_HISTORY.md, CHAT_HANDOFF.md and DECISIONS.md as applicable with exact SHA, paths, CI URL, artifact hashes, blockers and next command. Store design/references in canonical docs, not repeated chat transcripts. Normal ChatGPT may handle research/planning; record findings in GitHub before Codex consumes them. Continue non-destructive work automatically; stop only for genuine blockers, owner decisions or physical gates. Report concise completed work, commit, tests, blocker and next action. No claim of background execution.
