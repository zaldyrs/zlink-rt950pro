# Z-Link OS RT-950 Pro — latest normal-chat handoff

Updated: 2026-12-05 (Asia/Jakarta).

This is the current handoff for continuing in ordinary ChatGPT. Git history
preserves older revisions of this file. At the end of each future development
iteration, update this handoff with the latest *verified* code commit, CI and
hardware evidence. If only a draft is produced, label it as a draft.

## Copy into a normal ChatGPT conversation

> Continue my independent Z-Link OS project for the Radtel RT-950 Pro from
> the latest `dev/independent-zlink-os` branch in
> https://github.com/zaldyrs/zlink-rt950pro. Read
> `CHATGPT_CONTINUATION_LATEST.md` and the current branch before proposing the
> next change. Preserve the approved UI and work toward a safe, recoverable
> RX-first candidate and later RX/TX firmware. Distinguish actual evidence
> from proposed or simulated work. Do not flash, transmit, change calibration
> or upload private radio backups. Ask for explicit approval of the exact
> candidate and procedure only after the pre-flash gates are complete.
> Update the latest handoff after each verified iteration.

If ordinary ChatGPT cannot access GitHub, the local filesystem or CI, say so
and ask for the necessary source or logs. Do not claim to have edited, built,
pushed, deployed or tested anything without the corresponding evidence.

## Source of truth and last tested revision

- Repository: https://github.com/zaldyrs/zlink-rt950pro
- Independent development branch: `dev/independent-zlink-os`.
- Development PR: https://github.com/zaldyrs/zlink-rt950pro/pull/3
- Most recently tested code commit: `ae6644995576b308990699f3aa21e22890499068`.
- GitHub push CI: https://github.com/zaldyrs/zlink-rt950pro/actions/runs/47518744181
  — passed 210 Rust and 36 Python tests, zero failures or skips. Both offline
  ARM variants built and their invalid model tags were verified.
- This handoff can be committed after the tested code commit; check the branch
  head and newer CI before making further changes. A documentation-only commit
  does not itself prove that later code was tested.

## Project direction and limitations

Z-Link OS is an **independent firmware implementation**. Ferrite is a hardware
and protocol reference, not the Z-Link runtime. Do not merge the Ferrite overlay
branch into this branch. The pinned Ferrite v0.9.10 reference is
`b5fd2a7baa71a3cea2b58ac99e045617849b8c73`; respect its noncommercial license
and the repository's provenance audit. Preserve the approved UI at
`docs/visual-references/ZLink_OS_v060_Approved_UI.png`.

The RX side has offline, bounded native experiments for BK4829 and SI4732,
sequential A/B/C profiles, input/display integration and timing checks. They
use simulated tests, remain silent and are not a real-time hardware operating
loop. The default reference ELF and a separate TX-policy simulation ELF are
**deliberately non-installable**. The TX policy is simulated; no working TX,
PTT, microphone or PA driver has been qualified. No physical independent
Z-Link RX/audio/TX test or independent Z-Link firmware installation has been
performed. Do not represent sample readback, unit tests or compilation as RF,
audio, device or release acceptance.

## Recovery evidence and privacy

The latest offline recheck found the two fresh full-SPI files consistent with
each other and their saved record; two distinct calibration captures also
matched the SPI calibration slice. The marker was checked for length only.
The saved historical post-recovery report matched the saved calibration record,
and the recovery package matched its previously recorded checksum. The current
radio was not read; marker contents and the package signature were not newly
verified in this check. A prior official reader-to-Ferrite recovery and follow-up
checks are historical user-reported evidence, not a guarantee of recovery from
an arbitrary interrupted or non-booting Z-Link image.

Keep backups, device identifiers, calibration bytes, hashes and fingerprints
local and private. Do not use the failed historical backups. An original
firmware file does not itself restore unit-specific calibration.

## Remaining work before a first controlled RX-only flash

There are six **groups of gates**, not six simple operations; additional work
may emerge. See `docs/PREFLASH_READINESS.md` for the maintained checklist.

1. Complete and review independent startup, a real RX operating loop, verified
   clock/timing and watchdog ownership. Current timing assumptions and the
   limits of cycle-counter checks are in `docs/TIMING_WATCHDOG_AUDIT.md`.
2. Establish board identity, electrical TX inhibit and safe GPIO states, with
   an appropriate monitored bench setup. Availability of a rated dummy load,
   RF/current monitoring and suitable supply was not confirmed.
3. Produce and independently review an exact RX-only installable image and
   package, including bootloader handoff, stack, integrity, erase boundaries,
   marker, option bytes and external SPI protection. Never bypass invalid tags
   merely to make the reference ELF appear installable.
4. Verify recovery assets and establish a credible non-booting-app recovery
   procedure using the user's private verified backups.
5. Run a final preflight against the exact image hash, target, port, backup,
   protection boundaries and approved bench setup.
6. Obtain explicit user approval for that exact candidate and procedure.

Physical RX/audio qualification follows an authorized first test installation.
TX additionally requires an independent driver, PTT and PA fail-safes,
frequency/power calibration evidence, and separate controlled RF bench tests.

## Most useful next work

Inspect current GitHub head and CI. Continue the independent native RX runtime,
especially verified timing/watchdog integration, input mapping, audio routing
and startup/fault handling. Keep any prospective TX hardware inactive until its
own evidence and bench gates are satisfied. Review `docs/RX_AUDIO_QUALIFICATION.md`,
`docs/RX_AUDIO_BENCH_PROCEDURE.md`, `docs/FIRST_DIAGNOSTIC_GATE.md`,
`reports/qualification.json` and `TEST_HISTORY.md`. Record exact tests and
blockers; never invent a readiness percentage or physical success.

## Pending iteration (not yet verified)

Commit `76cc8e711395cf9c4b710e4d75cbc08b850af75d` failed CI run 47519265353: two native UI timing integration fixtures failed after additional counter checkpoints were introduced. The follow-up extends the scripted counter sequence and positions injected gaps at receiver-read completion; it also checks the actual display refresh count, not only dirty frames. Follow-up CI is pending. The last verified code and CI above remain the baseline. No physical evidence has changed.
