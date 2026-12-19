# P2B physical qualification plan — preparation only

**Status: PREPARED; NO RADIO OPERATION AUTHORIZED.**

This plan prepares a possible future, owner-controlled physical evidence track
for the RT-950 Pro. It preserves the installed BARA firmware and does not
authorize opening a port, entering the bootloader, loading a reader/restorer,
installing Ferrite or Z-Link, transmitting, or writing MCU flash, SPI flash,
calibration, marker, bootloader, or settings.

## Purpose and boundary

The historic strict P2B evidence remains blocked because its original
post-recovery report and contemporaneous calibration record are unavailable.
A new physical capture cannot recreate that historic evidence or make an
archive-derived CRC eligible for `verify_private_recovery.py`.

If separately approved and completed, this plan can create a new, private
evidence package for later review. Whether that new package can satisfy a
future P2B replacement gate requires a new ADR and owner decision. It cannot
authorize a Z-Link image, a Ferrite installation, recovery, or TX.

## Known method limits

- Running Ferrite's normal link cannot read `0x00F000–0x00FFFF`.
- Ferrite's reader source is read-only once running, but its bootloader loading
  path is not demonstrated non-writing. It is therefore **not an admissible
  capture method** for this plan.
- Installing Ferrite to obtain a calibration result is excluded. It can change
  MCU/SPI state and violates the BARA-preservation condition.
- An external-SPI read candidate is admissible only after an independent,
  documented review of the exact board revision, flash part, voltage levels,
  connections, tool mode, and proof that it performs no program, erase, or
  status-register write. None is approved today.

## Cross-reference matrix — six-source comparison

This matrix uses the pinned references in
[REFERENCE_EVIDENCE.md](REFERENCE_EVIDENCE.md). They inform the plan; none
authorizes radio access or supersedes an observed unit-specific result.

| Reference | What it contributes | P2B conclusion / boundary |
|---|---|---|
| JKI757 — hardware facts | Documents RT-950 Pro hardware observations, including an SPI2/PB12 flash reference and conflicting board/pin interpretations. | Useful to review a proposed external-reader connection, but it does not establish this unit's flash part, voltage, board revision, or safe attachment method. Verify all of those before admitting any external-SPI method. |
| Hertzz58 — native boot | Reports custom OEM-bootloader startup and an SPI calibration read; its stated project status leaves RF/GPS/SI work incomplete and its source is GPL-3.0. | Corroborates that a hardware-specific read path may exist, but is not a protocol specification, non-writing proof, or reusable Z-Link implementation. Do not copy code or infer current BARA behavior. |
| Ferrite — recovery reference | Provides the strongest reviewed layout and recovery evidence: the normal link refuses calibration, the reader is read-only only after it runs, and recovery/restore flows can write. | Confirms protected reference bounds and the danger of using a reader/installer as a shortcut. It does not prove a non-writing launch or recovery from a failed Z-Link application. |
| Nicsure — USB protocol | Documents captured OEM framed transport and a separate-firmware path for 4 MiB backup/restore. | Supports a whole-chip backup workflow as a research reference only. A separate firmware path may write, so it is excluded until its exact write surface is independently proved safe. |
| BARA — installed behavior / feasibility | BARA v2.0.0 is the reported installed baseline; public BARA material supports feature feasibility and distributes update artifacts. | It is the state to preserve, not a calibration reader or recovery proof. No BARA update, downgrade, package transfer, or serial experiment is authorized by this plan. |
| Open standards | CRC-32/SHA-256, serial framing, and measurement practice provide reproducible integrity and evidence-recording conventions. | They can validate captured data and logs, but cannot prove data provenance, electrical safety, bootloader behavior, or calibration correctness. |

The references converge on two facts: calibration is unit-specific external
storage, and backup/recovery tooling can have write surfaces even when its
payload is described as a reader. They do **not** establish a shared,
non-writing, current-BARA calibration path. That unresolved gap is the Stage 0
admission criterion, not a reason to try multiple firmware tools.

The optional [Ghidra P2 static-analysis worksheet](GHIDRA_P2_WORKSHEET.md)
may reduce uncertainty about candidate write surfaces before Stage 0. It is
offline-only and cannot turn a static conclusion into capture approval.

## Stage 0 — offline admission package

Before the radio is touched, the operator must prepare a private package
containing:

1. The exact candidate capture method, tool version, immutable download hash,
   complete invocation, and a write-surface analysis. The analysis must show
   no MCU/SPI erase, program, status-register write, bootloader load, reset,
   or RF command.
2. A private inventory of the original archives, the known official recovery
   package and its recorded digest, and the local storage location for newly
   captured evidence. Nothing device-specific is committed to GitHub.
3. A recovery decision tree for loss of normal BARA boot. It may reference the
   known official fallback, but it must not claim that fallback works from a
   non-booting independent application.
4. A signed-off target identity procedure that records only private identity
   evidence and rejects a mismatch before any capture.

The operator must stop if any item is absent, ambiguous, or requires a write.

## Stage 1 — bench admission

No capture begins until all of the following are physically present and checked
offline:

| Control | Required condition |
|---|---|
| Power | Current-limited supply and independent current measurement; known cutoff method; no battery-only operation. |
| RF containment | Suitable 50-ohm dummy load rated for the radio's possible output, plus RF/power monitoring. No antenna connection. |
| Instrumentation | Voltage/current observation and a way to observe unexpected heat, current, reset, or RF activity. |
| Recovery | Verified official fallback package locally available; recovery procedure reviewed but not invoked. |
| Personnel | One operator and one independent observer, with written stop authority. |
| Data handling | Private, access-controlled storage; two capture destinations; no private bytes, hashes, CRCs, UID, or marker values in public logs. |

Failure to meet any control blocks the session. No workaround, trial command, or reduced monitoring is allowed.

## Stage 2 — operation-specific authorization gate

Planning approval is not execution approval. Before a future physical session,
the owner must explicitly approve one immutable operation sheet that names:

- radio identity and its reported BARA state;
- approved capture method and exact tool hash;
- bench controls and observer names;
- expected non-writing behavior and abort criteria;
- exact files that may be read and private evidence destination;
- prohibition on bootloader entry, firmware installation, recovery, TX, and
  all writes; and
- the start and stop window.

Any changed tool, cable, board condition, power arrangement, or procedure
invalidates the approval and returns the work to Stage 0.

## Stage 3 — future non-writing capture session

This stage is deliberately a checklist, not a command sequence. It may occur
only after Stage 2 authorization.

1. Observer records the private pre-session BARA state and verifies the bench
   controls are active. No Z-Link image is present or selected.
2. Operator performs two separately initiated captures using the approved
   non-writing method. Each must cover the actually verified whole SPI device;
   do not assume 4 MiB from a reference map alone.
3. The operator records private tool output, full-image digest, calibration
   slice digest/CRC, capture time, method identity, and any marker evidence.
   The capture tool must not create a public report containing values.
4. Observer confirms no unexpected current, RF emission, heat, reset, error,
   or state change occurred. The radio remains on BARA.

### Immediate abort conditions

Stop and preserve the state without retrying if any of these occurs:

- any prompt or action would enter a bootloader or write/erase/program path;
- unexpected current, heat, RF indication, reset, loss of BARA operation, or
  cable/tool protocol deviation;
- identity, tool hash, storage capacity, or capture-size mismatch;
- the two captures differ; or
- the observer cannot make an independent record.

An abort is evidence, not permission to try another method. Recovery requires
a new assessment and a separate owner authorization.

## Stage 4 — offline reconciliation and review

With the radio disconnected, the operator may use local, read-only tools to:

- verify the two complete captures are distinct files and byte-identical;
- verify nonblank 4 KiB calibration slices and private checksums;
- check known protected reference bounds (`0x00F000–0x00FFFF` calibration and
  `0x300000+` update area) without claiming they are unit measurements;
- verify the official fallback package against its separately recorded digest;
- produce a redacted evidence summary containing only booleans, tool versions,
  and limitations.

Do not feed values first obtained in this new session into the historical strict
P2B verifier as if they were pre-existing records. Keep its result blocked
unless the original historical evidence is recovered.

## Stage 5 — disposition

The review has only these outcomes:

| Outcome | Disposition |
|---|---|
| Admission/capture incomplete or any abort | P2B remains BLOCKED; preserve evidence and investigate offline. |
| New captures match with no observed state change | Record a new private evidence package; P2B still remains BLOCKED pending an ADR and owner decision on whether a new gate is acceptable. |
| Original historic report and record recovered | Run the existing strict verifier locally; retain all no-flash and no-restore claims. |

No outcome authorizes a firmware image, recovery exercise, Ferrite install,
reader load, BTF transfer, Z-Link startup, or TX. Those are separate gates
requiring their own exact procedures and approvals.

## Public status record

After any future session, public GitHub records may state only the selected
stage, PASS/BLOCKED/ABORT outcome, non-secret tool/version identifiers, and
whether an explicit authorization existed. Store private paths, captures,
device identifiers, marker contents, hashes, CRCs, and recovery logs outside
the repository.
