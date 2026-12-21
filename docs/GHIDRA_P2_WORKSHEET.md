# Ghidra P2 static-analysis worksheet

**Status: PREPARED; OFFLINE ANALYSIS ONLY.**

This worksheet narrows Ghidra work to unresolved P2 evidence questions. It is
not a flashing guide, package-format implementation, radio test procedure, or
authorization to use a cable, bootloader, reader, Ferrite, BARA updater, or
Z-Link image.

## Current G-01 execution blocker

The Cloud workspace has no mounted bootloader/updater binary, BTF/FFW, or
private recovery export, so G-01 remains **BLOCKED here**. Owner-local
inventory found no direct executable in the originally declared references, but
the owner has now attested a separate local desktop-console executable for
offline analysis. It is registered privately as `unknown`; the authorized
redacted `host` import preflight in
[GHIDRA_AUTOMATION.md](../GHIDRA_AUTOMATION.md) completed locally with only
low-confidence `host-tool-imported` metadata. Independent review must accept
or reject that limited result before any G-01 tag review. Do not upload a
binary, backup, or Ghidra database to GitHub or chat, transform a BTF/FFW
container, or run the ARM mapping report for the desktop host tool.

The local-only controller, read-only report script, and operating procedure are
at [tools/ghidra_research.py](../tools/ghidra_research.py),
[tools/ghidra-scripts/P2RedactedHostTool.java](../tools/ghidra-scripts/P2RedactedHostTool.java),
[tools/ghidra-scripts/P2RedactedG01.java](../tools/ghidra-scripts/P2RedactedG01.java),
and [GHIDRA_AUTOMATION.md](../GHIDRA_AUTOMATION.md). They implement D-031;
the host preflight does not remove this blocker until an independent reviewer
accepts its redacted conclusion and the next bounded static question.

## Non-negotiable boundaries

- Analyse only lawfully held, static files. Never acquire a binary from the
  radio, open a serial port, invoke a flasher, or connect Ghidra tooling to the
  device.
- Keep OEM/BARA binaries, private archives, SPI images, calibration bytes,
  markers, keys, device identifiers, and raw decompilation output local.
- Do not patch instructions, alter model tags, remove validation, reconstruct
  signing material, generate BTF/FFW files, or copy decompiled code into
  Z-Link. The objective is facts and write-surface classification only.
- Treat all static findings as reference evidence until separately validated.
  A function name, constant, or apparent call graph cannot prove the behavior
  of this unit, its bootloader revision, or its electrical state.

## Permitted input register

For each local input, record this table privately before import. Do not commit
the file, its full hash, its path, or any device-specific data.

| Private record | Required answer |
|---|---|
| Provenance and right to analyse | Which lawfully held release, vendor file, or public reference is it? |
| Immutable identity | Local SHA-256 and byte length. |
| File role | Bootloader, application, updater, reader, package parser, or unknown. |
| Architecture basis | How processor/language/base address was chosen; mark an assumption when not proved by the file. |
| Scope | Which worksheet question(s) this input may answer. |

Do not import a private `.fbin`/`spi.bin` archive into a public Ghidra project;
it cannot establish a safe live-read method and risks exposing calibration.

## Project setup and evidence hygiene

1. Create a local, access-controlled Ghidra project. Disable any sharing or
   upload integration that would expose the input binary or analysis database.
2. Record the private input register, then choose processor, endianness, and
   base address from a documented source or file evidence. Do not guess and
   convert a guess into a conclusion.
3. Label findings with `observed`, `inferred`, or `unresolved`. A decompiler's
   guessed type/name is an inference unless supported by bytes and references.
4. Preserve the original import unchanged. Use local comments/bookmarks and
   retain an audit note identifying the tool version and analysis settings.
5. Publish only a redacted conclusion table: question ID, conclusion class,
   source/version label, confidence, and remaining limit. Never publish
   disassembly, private hashes, keys, raw bytes, or an executable recipe.

## Question register

| ID | Static question | Required evidence | Explicitly not established |
|---|---|---|---|
| G-01 | Which parsed package paths can reach MCU/SPI erase, program, status-register write, reset, or bootloader-transfer routines? | Cross-reference/call-path record from parser entry to each identified write-capable primitive; input assumptions and confidence. | Actual radio acceptance, correct base address, erase geometry, or permission to send a package. |
| G-02 | What checks separate rejected, read-only, and write-capable package/command paths? | Validation-condition map for length, target/model, CRC/hash/signature result, and error branches. Record only the existence and effect of checks. | A bypass, valid tags, key material, a valid package, or an installable Z-Link image. |
| G-03 | Does any claimed reader/backup path have a static path to write, reset, bootloader-load, or update routines before read service begins? | Entry-path map from launch/request handler through initialization to read service; classify `write-free proven`, `write-capable`, or `unresolved`. | That a `write-free proven` static path is electrically non-writing on this radio. |
| G-04 | Which references access protected storage constants or equivalent ranges? | Xrefs for calibration, marker, boot-font, and update-area references, each classified read/write/unknown. Compare only against the reference bounds in MEMORY_MAP.md. | That the constants match the current unit or that a referenced range is safe to access. |
| G-05 | What static evidence exists for reset, watchdog, and early RF/PA handling before normal application control? | Reset-vector/control-flow notes and call paths to watchdog/RF-related routines, with all unresolved hardware dependencies listed. | Actual pin polarity, timing, inherited watchdog state, or RF-safe behavior. |
| G-06 | Where public reference implementations agree or conflict with the analysed file? | Redacted comparison against JKI757, Hertzz58, Ferrite, Nicsure, BARA, and open standards, citing source/version and confidence. | Licence to import code or a substitute for unit measurement. |

## Per-question worksheet

Copy this block for each completed question. All values in brackets remain
local unless explicitly safe to publish.

```text
Question ID:
Input role / private identity:
Provenance and analysis right checked: yes / no
Architecture/base evidence:
Observed byte-level facts:
Cross-references / call-path summary:
Comparison source(s) and agreement/conflict:
Conclusion: observed / inferred / unresolved
Confidence: high / medium / low, with reason
What this does NOT prove:
Public-redaction-safe outcome:
Independent reviewer:
```

An answer is admissible only when it includes a negative conclusion as readily
as a positive one. For example, `unresolved` is the required result when a
candidate path cannot be shown free of program/erase/reset behavior.

### G-01 redacted return form

After local analysis, return only this completed form; omit all addresses,
disassembly, hashes, paths, strings, function names, package bytes, and tool
screenshots:

```text
G-01 input role: bootloader / updater / package parser / unknown
Provenance and analysis right checked: yes / no
Architecture/base justified: yes / no
Parser-to-write-capable path observed: yes / no / unresolved
Validation-condition categories observed: length / target-model / integrity / other / none / unresolved
Conclusion: write-capable / no static path found / unresolved
Confidence: high / medium / low
Independent reviewer: yes / no
What this does NOT prove: [plain-language limitation]
```

`write-capable` or `unresolved` disqualifies that input from any future
capture-only method. `no static path found` is not physical approval and must
be independently reviewed.

## Review rules

1. At least one independent reviewer checks every conclusion that would affect
   storage, bootloader, recovery, watchdog, or RF safety planning.
2. Cross-check facts against the six-source matrix in
   [P2B_PHYSICAL_QUALIFICATION_PLAN.md](P2B_PHYSICAL_QUALIFICATION_PLAN.md).
   A conflict stays open; do not select the most convenient source.
3. Add a fact to the public reference register only when its provenance,
   licence boundary, uncertainty, and affected gate are stated. Do not attach
   the analysed binary or decompiler database.
4. A result that finds any possible write, reset, or bootloader-load path
   disqualifies that path from the future capture-only session until a new
   physical safety review is approved.

## Stop conditions

Stop analysis and record a blocker when any of these applies:

- input provenance or permission to analyse is unclear;
- processor/base address cannot be justified;
- the only proposed read path reaches a write/reset/bootloader-load primitive;
- conclusions depend on bypassing model/package checks or extracting secrets;
- the result conflicts with another source and there is no independent way to
  resolve it offline; or
- the work would require a radio connection, package generation, or physical
  observation.

## Completion and effect on gates

The worksheet is complete when all six questions have a redacted outcome or a
documented blocker, and an independent reviewer has checked the conclusions.
Completion can improve the P2 admission package only. It does not release
historic P2B, prove a non-writing live capture, permit a reader load, install
Ferrite/BARA/Z-Link, change invalid model tags, authorize a BTF transfer, or
permit TX. Any eventual physical action remains governed by the separate
[P2B physical qualification plan](P2B_PHYSICAL_QUALIFICATION_PLAN.md) and a
later exact-operation authorization.
