# Z-Link offline firmware research status

**Status: R0/R1 complete locally; the owner-local G-01 host-tool preflight
PASS requires independent review before any G-01 tagging.** No Ghidra program
analysis has run in the Cloud workspace. This is the authoritative status for
the bounded D-030 research workflow only. [PROJECT_STATUS.md](PROJECT_STATUS.md)
remains the project-wide authority; the current physical gate remains NO-GO.

Implementation is pinned at `206f8720abeffb7027892494e5e196e8f481180b` on
`codex/offline-ghidra-automation`; it adds only the controller, read-only
scripts, tests, and redacted research records listed below.
The Windows Git-detector correction is
`9c08e4adcd9e82cc215f5f5375b37d9ae0f3ab21` on
`codex/fix-windows-ghidra-doctor`.
The Headless logging correction is
`02a5e83910ffdb6ed9cc8b21520156ce7e515561` on
`codex/fix-ghidra-headless-logging`.
The Windows batch-safe import correction is
`19ad332b1ec186faf83009d9f7b607d30e6dd233` on
`codex/windows-safe-ghidra-import`.
The BTF container blocker record is
`5304459802baf0fdddf34ea25acaeebc37e37515` on
`codex/record-btf-import-blocker`.
The executable-input blocker record is
`094bce997d0d9705140764bd1ec0d6705ab6ec36` on
`codex/record-executable-input-blocker`.

## Scope and current state

- Scope is limited to the six questions in
  [GHIDRA_P2_WORKSHEET.md](docs/GHIDRA_P2_WORKSHEET.md). It is static and
  offline: no radio, serial port, flashing, package construction, validation
  bypass, signing-material work, or proprietary-source import.
- The local controller and its read-only Ghidra scripts are prepared at
  [tools/ghidra_research.py](tools/ghidra_research.py) and
  [tools/ghidra-scripts/](tools/ghidra-scripts/).
  Their procedure is [GHIDRA_AUTOMATION.md](GHIDRA_AUTOMATION.md).
- The controller refuses `.fbin`, raw SPI, calibration, and backup-labelled
  inputs before automated processing. It never extracts an archive, sends data
  anywhere, or prints a Ghidra command that could disclose a local path.
- Cloud verification found Python and Git but no Ghidra Headless executable,
  research project, legally held package/updater input, or private recovery
  mount. This is an environment limitation, not evidence about the Windows
  research host named by the owner.
- Owner-local R0/R1 report: the access-controlled research layout/checkpoint
  database initialized; Ghidra Headless was found; and the lawfully held public
  Ferrite reference package's manifest-integrity check passed in place. No
  archive was extracted or published, no private recovery material was offered
  to the controller, and no radio/device interface was accessed. The original
  Windows Git result was a `git.exe` detection false negative; the controller
  now uses the standard-library Windows-aware lookup and has a regression test.
- The first mapping invocation produced no redacted result and no sanitized
  error signature. The controller's Headless logging path had a positional and
  shared-writer ambiguity; D-031 now separates application/script/launcher
  logs and reports non-sensitive diagnostics. Do not re-import the BTF. After
  the correction is merged, resume the existing local project only.
- A later sanitized launcher line established that Windows batch parsing
  terminated on the permitted BTF filename's parentheses before Ghidra import
  or script execution. Project inventory confirmed no project artifacts were
  created. D-031 now stages only this permitted input as a generated local hard
  link with a neutral name, removes the link afterwards, and blocks rather than
  copying on any hard-link error.
- The corrected import reached Ghidra, but Ghidra reported no load specification
  for the BTF container. No program or post-script report was produced. This
  establishes only that the package is not a directly analyzable program under
  the available loader; it does not establish an ARM mapping, payload offset,
  or package behavior.
- Owner-local, read-only inventory then found no `.exe`, `.dll`, `.elf`, or
  `.axf` in the declared Firmware directory or in the Ferrite ZIP central
  directory. No archive was extracted. This confirms that no directly
  analyzable G-01 input is currently available from the declared local
  references; it does not authorize BTF/FFW extraction, loader selection, or
  processor/base inference.
- A follow-up read-only public GitHub inventory found no release assets, no
  tracked `.exe`, `.dll`, `.elf`, or `.axf` on `main`, and zero public
  repository code-search hits for those extensions or a BTF-format document.
  Nothing was downloaded. This is only a current-repository availability
  result; it does not establish that no lawful input exists elsewhere.
  Record: `d80b30770cd2bfb323d6bda6ba529325ebbd098a` on
  `codex/record-public-input-availability`.
- The owner located a local Windows desktop-console executable and prepared a
  Headless import with role `unknown`, without `--execute`. The controller
  recorded its private identity locally and prepared a command only; Ghidra,
  the executable, device interfaces, and radio were not run. The owner had not
  yet attested to provenance/analysis rights when preparation ran. The
  owner has since attested lawful acquisition, analysis permission, and
  offline-only authorization. The existing mapping script is an ARM
  reference-candidate check, so it must not be used to classify a desktop host
  tool or treated as a failed G-01 conclusion.
  Record: `9b5a52ebaf1bcec033de0731d29626f1ad50db21` on
  `codex/record-host-input-preparation`.
- The owner then ran the authorized `host` preflight. Its redacted conclusion
  is `host-tool-imported`, with a non-ARM host program observed, low confidence,
  and independent review required. This establishes only static import metadata;
  it does not establish tool purpose, package handling, device transport, write
  capability, radio behavior, or approval. No executable runtime, device,
  firmware, package, or radio action occurred.
  Record: `0073c27925d0708006297bbed6ad7fb75649da16` on
  `codex/record-host-preflight-result`.

## Question register

| Question | Status | Next admissible action |
|---|---|---|
| G-01 package path to write-capable primitive | HOST PREFLIGHT PASS; INDEPENDENT REVIEW REQUIRED | A host program imported statically with a redacted low-confidence result; it remains role `unknown` and does not classify an update/write path. An independent reviewer must accept or reject the preflight and explicitly bound any later local tag review before G-01. Do not run the ARM mapping report, extract containers, or guess a target mapping. |
| G-02 validation branches | NOT STARTED | Start only after G-01 has an independently reviewed local conclusion. |
| G-03 reader path classification | NOT STARTED | Start only after G-01; a write/reset/bootloader-load finding is disqualifying. |
| G-04 protected-storage references | NOT STARTED | Compare only against reference bounds in `docs/MEMORY_MAP.md`. |
| G-05 reset/watchdog/early RF | NOT STARTED | Record static limits; do not infer electrical safety. |
| G-06 six-source comparison | NOT STARTED | Reconcile only redacted conclusions against the existing evidence register. |

The host-tool preflight implementation is
`1f165299698ea0d6591c28781f1dc4aa1a259803` on
`codex/add-host-tool-preflight`; it adds only the controller report selection,
read-only redacted script, tests, and bounded documentation.

## Local evidence handling

The local checkpoint database stores immutable input identity and run state
only on the analyst's access-controlled workstation. Keep the project database,
logs, controller checkpoint database, package, binary, full hash, local path,
raw strings, decompilation, calibration, and recovery material off GitHub and
out of chat. A publishable result is the worksheet's redacted conclusion plus
confidence, limitation, and independent-review status.

## Verification for this automation milestone

- `python3 -B -m py_compile tools/ghidra_research.py tools/test_ghidra_research.py`
  — PASS in Cloud.
- `python3 -B -m unittest tools/test_ghidra_research.py -v` — PASS, 13 tests.
- Cloud `doctor` — Python/Git PASS; Ghidra Headless BLOCKED because this is not
  the declared Windows research host.

No firmware package, updater, Ghidra database, decompiler output, recovery
backup, radio interface, or physical device was accessed for this milestone.
