# Offline research decision register

This register records workflow decisions for the D-030 research tools. It does
not supersede [DECISIONS.md](DECISIONS.md), which owns architecture and safety
ADRs.

| ID | Decision | Status | Boundary |
|---|---|---|---|
| RD-01 | Use a standard-library local Python controller for repeatable layout, checkpoint, package-manifest, and Headless orchestration. | Accepted | It has no serial, network, firmware-write, package-build, or flash capability. |
| RD-02 | Reject private recovery archives, raw SPI, calibration, and backup-labelled inputs before automation. | Accepted | The private radio recovery set stays outside the research workflow. |
| RD-03 | Use analyst-applied local Ghidra function tags to classify G-01 rather than exporting names, addresses, disassembly, strings, or decompiler output. | Accepted | Tags are local analyst metadata; the script reads them and does not alter the loaded program. |
| RD-04 | Emit only a redacted JSON conclusion and require independent review before it affects the worksheet. | Accepted | `write-capable` and `unresolved` stop a capture-only candidate; `no static path found` is not physical approval. |
| RD-05 | Preserve Ghidra projects and resume them without reanalysis or overwrite. | Accepted | The immutable input is never altered; local project state remains access-controlled. |
| RD-06 | Use `shutil.which` for the controller's Git availability check. | Accepted | Windows resolves `git.exe` through `PATHEXT`; an extensionless-only lookup caused a false BLOCKED result despite Git being usable. A regression test covers this case. |
| RD-07 | Keep Headless application, script, and launcher logs separate; place Headless log options before post-script arguments. | Accepted | This prevents the launcher and Ghidra from sharing a Windows log handle and prevents global options being treated as script arguments. The controller reports only non-sensitive exit/log-presence diagnostics. |
| RD-08 | Stage a permitted Windows batch-unsafe import as a generated same-volume hard link with a neutral filename. | Accepted | The BTF filename's parentheses caused the Ghidra batch launcher to terminate before import. The hard link is not a copy, the original remains unchanged, private recovery inputs remain rejected, and the generated link is removed after the Headless process ends. A failed hard-link creation blocks the run rather than copying the input. |
| RD-09 | Do not force a BTF container into an ARM processor mapping when Ghidra has no load specification. | Accepted | The owner-local permitted reader BTF import reached Ghidra but returned `No load spec found`; no program or post-script result was produced. Extracting a payload, guessing an offset/processor, or treating container bytes as a program would exceed D-030. G-01 requires a lawfully held directly analyzable updater/bootloader executable or separately documented container format. |
| RD-10 | Treat the absence of a directly analyzable executable as a blocker, not permission to transform a container. | Accepted | Owner-local, read-only inventory found no `.exe`, `.dll`, `.elf`, or `.axf` in the declared Firmware directory or Ferrite ZIP central directory; no archive was extracted. BTF/FFW payload extraction, alternate-loader selection, processor/base guessing, and physical action remain out of scope under D-030. |
| RD-11 | Do not apply the ARM reference-candidate mapping report to a desktop host executable. | Accepted | A local Windows desktop-console candidate is prepared under role `unknown`, with no execution. The current mapping script checks only ARM plus a reference application window; `mapping-unresolved` would not classify host package/write behavior. Provenance/analysis-right attestation and a separately reviewed host-tool redacted route are required before G-01 execution. |
| RD-12 | Use a separate read-only host-tool import preflight for an owner-attested desktop executable. | Accepted | The `host` report emits only whether Ghidra imported a non-ARM host program and a low-confidence, reviewer-required conclusion. It does not execute the file, identify its architecture, inspect device I/O, classify package/write behavior, or release G-01/P2. The ARM mapping report remains prohibited for this route. |

The corresponding project ADR is D-031. Any change to the target architecture,
memory map, storage policy, package policy, safety gate, or physical procedure
requires a new ADR and owner review before adoption.
