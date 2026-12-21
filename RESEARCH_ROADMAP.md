# Offline firmware research roadmap

This roadmap implements D-030 without changing the First Boot Sprint or A1.1
architecture. It is intentionally sequential: an unresolved or write-capable
result stops the candidate capture route rather than causing broader analysis.

| Stage | Deliverable | State | Exit condition |
|---|---|---|---|
| R0 | Research boundaries, controller, redacted script, checkpoint design | Prepared | Local tool availability confirmed without opening Ghidra or a device. |
| R1 | Public-reference package manifest integrity check | PASS, owner-local | A local redacted PASS summary was produced without extraction/publication; `.fbin` and recovery material remain excluded. |
| R2 | G-01 static path classification | Host-tool preflight PASS; independent review required | The BTF remains a container blocker. The owner-attested local Windows desktop executable imported statically as `unknown`; its redacted result is low-confidence `host-tool-imported`. No runtime or device action occurred. Obtain independent review that accepts/rejects this limited result and bounds any later tag review before G-01. Do not run ARM mapping, extract containers, or guess a payload. |
| R3 | G-02 and G-03 validation/reader boundaries | Not started | Each result is redacted and conflicts are recorded; a possible write/reset/load path is disqualifying. |
| R4 | G-04 and G-05 storage/reset/watchdog/RF facts | Not started | Reference comparison includes confidence and limits, with no electrical claim. |
| R5 | G-06 six-source reconciliation | Not started | Existing source matrix is updated only with redaction-safe facts and licence status. |
| R6 | P2B admission review | Blocked | Requires the separate physical-plan controls, an ADR/owner decision, and exact operation authorization. It is never released by static analysis alone. |

## Checkpoint policy

Each local action gets a fresh run ID in the checkpoint database. A completed
run is not repeated merely to obtain a preferred outcome. Resume mode preserves
the Ghidra project and uses `-noanalysis`; it does not overwrite a program or
delete analysis. A changed binary, tool version, project, tag set, or unresolved
conflict requires a new local run and an updated redacted conclusion.

The first native logo/menu remains a later physical acceptance gate. This
research may reduce uncertainty about package/write surfaces; it does not
create a firmware candidate or authorize panel, keypad, radio, or TX activity.
