# Ghidra automation — bounded local P2 workflow

Use this document only on the owner's declared local research workstation.
It automates evidence handling, not reverse-engineering conclusions. Read the
[P2 worksheet](docs/GHIDRA_P2_WORKSHEET.md) first; its stop conditions win.

## Components

- `tools/ghidra_research.py`: standard-library controller. It makes a local
  layout/checkpoint database, validates a ZIP manifest in place, and prepares
  or runs Headless without ever echoing a private-path command.
- `tools/ghidra-scripts/P2RedactedMapping.java`,
  `tools/ghidra-scripts/P2RedactedHostTool.java`, and
  `tools/ghidra-scripts/P2RedactedG01.java`: read-only scripts. The first
  classifies an imported ARM candidate against the documented reference; the
  second performs a bounded host-tool import preflight; the third reads only
  local Ghidra function tags. None emits names, addresses, bytes, hashes,
  strings, disassembly, or decompiler output.
- `RESEARCH_STATUS.md` and `RESEARCH_ROADMAP.md`: current public-safe state
  and sequence. Do not copy local SQLite, logs, project databases, package
  files, or raw results into the repository.

The controller is deliberately not a flasher, decoder, signer, package builder,
serial client, or recovery tool. It rejects `.fbin`, raw SPI, calibration, and
backup-labelled inputs.

## First local run

Substitute local values only in the terminal; do not save them in a repository
script or share them in chat. The following PowerShell sequence changes no
radio state and opens no port:

```powershell
$research = '<access-controlled research root>'
$ghidra = '<Ghidra installation root>'
py -3 -B .\tools\ghidra_research.py init --root $research
py -3 -B .\tools\ghidra_research.py doctor --ghidra-home $ghidra
```

`doctor` checks executable presence only; it does not start Ghidra. A
non-PASS result is a blocker. Keep recovery backups isolated even if their
filenames look compatible with the controller.

## R1: public-reference package manifest integrity

Use `package` only for a lawfully held public/reference ZIP-compatible package,
such as the supplied Ferrite release package. It reads members in place and
checks only conventional manifest `file`/`sha256` bindings. It does not extract
the archive.

```powershell
py -3 -B .\tools\ghidra_research.py package `
  --root $research `
  --archive '<lawfully-held-public-reference-package>'
```

The only shareable outcome is `PASS`, `FAIL`, or `BLOCKED` and the stated
limitation. Do not publish archive names, paths, hashes, manifests, payloads,
or the generated local output.

## R2: mapping check, then G-01 preparation and execution

Create or reuse an access-controlled Ghidra project. Import only a lawfully
held updater, bootloader, reader, or package-parser binary—not a recovery
archive, SPI image, calibration dump, or radio capture. Preserve the original
import unchanged. First run the mapping report; it needs no function tags and
only classifies the imported candidate against the documented reference.
Before running the G-01 report, the analyst privately applies these local
function tags after reviewing static evidence:

| Local tag | Meaning |
|---|---|
| `ZLINK_P2_G01_PARSER` | Candidate package/command parsing entry. |
| `ZLINK_P2_G01_WRITE_CAPABLE` | Function with a justified possible program/erase/status-register/reset/bootloader-transfer role. |
| `ZLINK_P2_G01_VALIDATION_LENGTH` | Length check that affects a relevant path. |
| `ZLINK_P2_G01_VALIDATION_TARGET_MODEL` | Target/model validation that affects a relevant path. |
| `ZLINK_P2_G01_VALIDATION_INTEGRITY` | Integrity/CRC/hash/signature-result branch that affects a relevant path. |
| `ZLINK_P2_G01_VALIDATION_OTHER` | Another relevant validation category. |

The script never adds tags or changes the loaded program. Missing parser or
write-capable tags yields `unresolved`; that is the correct result when scope
cannot be justified. The call-graph result is direct static evidence only.

First prepare the import operation, inspect the local log/project setup, then
run the exact same command with `--execute` when it remains within D-030:

```powershell
py -3 -B .\tools\ghidra_research.py headless `
  --root $research --ghidra-home $ghidra `
  --project-location "$research\Projects" --project-name ZLinkP2 `
  --mode import --input '<lawfully-held-static-input>' --role updater --report mapping `
  --log-file "$research\Logs\mapping-import.log"

# Add --execute only after the local input register, architecture/base evidence,
# and Ghidra project selection have been checked privately.
```

The mapping output can only be
`mapping-consistent` or `mapping-unresolved`, with low confidence. It cannot
validate a bootloader, vector table, actual memory map, or radio behaviour.
It is specifically an ARM reference-candidate check. Do not execute or
interpret it for a Windows/macOS/Linux desktop console or other host executable:
an unresolved ARM result would not classify host package/write behavior. Keep
such a file at role `unknown` until its provenance/analysis right is attested
and a bounded host-tool-specific redacted route is reviewed.

### Attested desktop host-tool preflight

For an owner-attested local desktop executable only, use the `host` report with
role `unknown`. It imports the file into a separate access-controlled Ghidra
project for static analysis; it does not run the executable, open a device,
extract a package, or contact the radio. Do not use this route for BTF/FFW,
recovery, SPI, calibration, or backup material.

```powershell
py -3 -B .\tools\ghidra_research.py headless `
  --root $research --ghidra-home $ghidra `
  --project-location "$research\Projects" --project-name ZLinkP2HostConsole `
  --mode import --input '<attested-local-desktop-executable>' `
  --role unknown --report host `
  --log-file "$research\Logs\host-tool-import.log" --execute
```

Return only the resulting redacted conclusion and limitation. A
`host-tool-imported` result establishes only that Ghidra imported a non-ARM
host program; it does not identify a protocol, package parser, write path, or
safe device behavior. `host-tool-unresolved` is a blocker—do not retry with a
different loader or infer an architecture. In either case, do not apply local
G-01 tags or run the G-01 report until an independent reviewer accepts the
preflight result and confirms the next bounded static question.

For an existing project/program, use `--mode resume --program-name
'<local-program-name>'`. Resume uses Ghidra `-noanalysis` and has no overwrite
option; it only runs the redacted report script against existing analysis. Use
`--report g01` (the default) for the tagged G-01 report.

The controller creates three local-only logs from the requested log filename:
Ghidra application log, Ghidra script log, and launcher stdout/stderr log. They
are intentionally separate and no log is a GitHub artifact. On a missing
redacted result, the controller reports only exit/log-presence booleans. Do not
retry import: inspect the local project and continue with resume mode after the
runner correction has been reviewed.

On Windows, an otherwise permitted input whose filename has batch-control
characters (including parentheses) is staged only as a generated, same-volume
hard link below the local research output directory. Ghidra imports that neutral
link name; the original is never renamed, written, copied, or published, and
the generated link is removed when Headless exits. This is never available for
private recovery/SPI/calibration/backup inputs. If a project was not created
because the batch launcher stopped before import, the corrected controller may
perform one fresh static import; otherwise use resume mode.

If Ghidra reports that no load specification exists for a permitted package,
stop. A package container is not thereby an ARM program. Do not extract a
payload, guess an image offset, choose a processor, or retry with a different
loader. Record the redacted blocker and use a lawfully held directly analyzable
updater/bootloader executable or separately documented container format.

The owner-local read-only inventory of the declared Firmware directory and
Ferrite ZIP central directory found no `.exe`, `.dll`, `.elf`, or `.axf`; no
archive was extracted. That absence is a G-01 input blocker, not a reason to
transform BTF/FFW content or relax the preceding stop condition.

## Checkpoints and publication

The controller creates `Output/checkpoints/research.sqlite3` below the local
research root. It retains local immutable input identity and run state; it is
not a public artifact. Headless logs remain local. The report contains only the
G-01 role, path classification, validation categories, conclusion, confidence,
review requirement, and limitation.

Complete the exact redacted form in the worksheet from that local report. A
`write-capable` or `unresolved` result disqualifies the candidate from any
future capture-only method. `no static path found` still cannot approve a
reader load, radio connection, recovery, installation, flash, or TX.
