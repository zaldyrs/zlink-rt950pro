# Alpha 01 startup review | 12 December 2026

**Installation blocked. Physical startup NOT TESTED.** No device access.

The reviewed firmware is the guarded build from bcb824993c09b8cf4dc0b5939b364ae4ea3f3a3f.
The independent branch retains invalid model tags. CI reconstructs the zero-key
package in memory and compares the decoded, transferred and BTF digests to
[the recorded baseline](ALPHA01_EVIDENCE.json). No installation file is emitted.

## Reset path

| Stage | Evidence from source and linked image | Residual issue |
| --- | --- | --- |
| Entry | Initial MSP 0x20018000, Thumb reset 0x08003801. Interrupt masking precedes IPSR and CONTROL checks. | Unprivileged entry can ignore privileged instructions. Rejected handoff spins before RF inhibition. |
| DMA | Stackless code enables both controller clocks, attempts seven channel disables on each, checks enable bits and gates clocks. A failed check branches to fault stop. | Peripheral state and activity before isolation remain unknown. |
| Stack and vectors | CONTROL cleared before MSP reload. VTOR is set to 0x08003000. Non-reserved exceptions and 96 reference IRQ slots point to 0x080038f7. | An inherited exception before VTOR takeover can use prior vectors. Masking configurable interrupts cannot suppress NMI. |
| Interrupts | SysTick disabled, pending SysTick and PendSV cleared, three NVIC banks masked and cleared. CP10/11 access precedes Rust. | Actual interrupt count and prior state require confirmation. |
| Inhibit | RF GPIO readback occurs after DMA, MSP, VTOR and interrupt preparation. Nonzero results branch to fault stop. | The interval before the first inhibit request remains electrically unqualified. |
| Display | Board and clock setup precede a second inhibit request, five watchdog reads and one LCD frame. Additional inhibit requests bracket backlight activation. | DWT availability, timing and watchdog budget remain unknown. No panel readback. |
| Stop | Success and bad handoff use separate local loops. Fault stop attempts GPIO isolation without stack use. | A fault during isolation can prevent completion. A lit display cannot establish a successful final check. A running watchdog may reset the unit. |

## Before considering an installable candidate

1. Resolve the strict stack analyzer's SP alias and predicated instruction cases. Validate nested exception headroom. The 584-byte entry allocation excludes callees.
2. Establish the actual bootloader handoff and early electrical state. Review RF timing before changing startup order. Verify the watchdog configuration and worst-case duration including LCD delays.
3. Confirm the actual memory map and erase geometry, private backups, signed fallback and recovery route for an interrupted independent application. The modeled interval [0x08003000, 0x08008800) excludes the bootloader and marker under reference assumptions only.
4. Arrange a rated load, calibrated RF measurement, current monitoring and independent observation of stop and fault states. Keep previous Ferrite and bootloader results as historical evidence.
5. Review any future candidate independently with its own hashes and transfer plan. Require explicit approval for the exact image and procedure. Record physical startup separately after a monitored run.

The comparison intentionally fails on a changed payload. Investigate drift before revising the baseline. Matching a guarded image never authorizes a write.

## Alpha 01 startup preflight — 2026-12-12 Jakarta

Verified at code commit `22b0fc0531ec69d136c12521fb46e20c11ccd318`.
[Push](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48905716266)
and [PR](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48905723159)
passed. Job 150407979393 recorded 269 Rust tests and 71 Python test executions.
ARM reset literals, 112 vector entries, stop loops and guarded image comparison
passed. Payload hashes unchanged. No radio activity or installable BTF.
Physical startup NOT TESTED. Installation blocked. Continue with strict
whole-path stack analysis and inherited-state review. The early RF interval
and watchdog timing remain open.

## Stack depth and LCD wait budget | 12 December 2026

The direct SP model follows reachable direct branches and calls from each
post-MSP Rust entry in the hash-checked Alpha image. It checks equal depths
at joins, balanced returns, conditional pops, alignment at calls and
nonreturning panic paths. It stops at the separately reviewed stackless
fault routine. Tests reject recursion, unknown transfers, unbalanced returns,
unsupported SP changes, gaps and changing stack depth on loops.

| Entry | Modeled peak in bytes including callees |
| --- | ---: |
| RF inhibit | 48 |
| Board preparation | 240 |
| Clock handoff | 8 |
| Watchdog observation | 8 |
| Native LCD diagnostic | 960 |

The assembly calls these roots sequentially. The 960-byte maximum already
includes the 584-byte diagnostic entry frame. Adding one 108-byte extended
exception allowance gives 1,068 bytes under that one-frame assumption.
This analysis covers 16 call entries and assumes intact return addresses,
valid pointers and ABI-conforming calls. It tracks SP movement without
proving safety of writes through aliases. Retain the earlier strict analyzer's
unresolved findings. Neither model proves nested exception headroom, actual
stack high-water mark or state before application MSP setup.

The five initialization delays request 20 + 150 + 150 + 120 + 20 ms at a
240 MHz upper bound. That requires 110,400,000 counter ticks on success.
Divide by actual counter Hz for delay time alone. Example values are 0.46 s
at 240 MHz and 13.8 s at 8 MHz. Neither frequency is a measurement. Add
clock transition, polling, drawing, GPIO transfer and other startup time.
Preserved dividers and the unknown remaining watchdog count preclude claiming
a timing margin. Do not shorten waits based on an assumed clock or feed an
unverified watchdog. A watchdog can also reset the final spin.

The operator reconfirmed current monitoring only. The remaining bench needs
are a rated 50-ohm load, calibrated RF monitoring and independent observation
of stop and fault states. Confirm inherited state, the pre-inhibit interval,
memory map, recovery and an exact candidate before installation review.
Physical startup NOT TESTED. No flash authorized or installable file emitted.

## Alpha 01 stack and timing checkpoint — 12 December 2026

Code `11a247297039698ba3035e096a01fdc7911f004c` passed [push CI](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48920732363)
and [PR CI](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48920737990).
Job 150459006728 recorded 269 Rust tests and 75 Python executions, ARM
link and exact payload comparison passed. Direct SP peak 960 bytes across
16 entries under model assumptions. Strict alias analysis and nested
exceptions remain unresolved. LCD waits require 110,400,000 ticks.
Clock and watchdog margin unknown. Operator reconfirmed current monitoring
only. Physical startup NOT TESTED. Installation NO-GO. Next obtain bench
and inherited state evidence before proposing any candidate.

## Observer and frame review | 12 December 2026

The observer check now reconstructs register addresses from the linked
Thumb MOVW/MOVT instructions. It invalidates overwritten address registers,
requires exactly five ordered word loads and rejects unexpected instructions.
The reviewed sequence reads option data, divider, reload, update status and
reset flags. The status screen uses the option, stability and history bits.
Divider and reload are read but do not determine live watchdog time remaining.
No watchdog command or service operation was added.

Direct SP checks now include effective transfer width, including doublewords.
The inspected frame offsets below are relative to the local SP of each
routine and exclude the end address. Each routine owns a separate frame.

| Routine | Object | Start | End | Bytes |
| --- | --- | ---: | ---: | ---: |
| Board preparation | 15 entries at stride 12 | 8 | 188 | 180 |
| Diagnostic | 240 RGB565 pixels | 4 | 484 | 480 |
| Diagnostic | Up to 32 RGB565 pixels | 484 | 548 | 64 |

The local allocations are 188 and 548 bytes respectively, excluding saved
registers. The table and transfer buffer reach the ends of those allocations.
The regression checks use instruction addresses from the pinned image. A
different layout requires a new review. The checks cover selected object
extents and direct SP accesses. They leave pointer lifetimes across calls,
indirect writes and nested exceptions unproven.

Hardware timing, pre-inhibit electrical behavior, inherited state and
independent recovery remain open. Physical startup NOT TESTED. No radio
activity. Keep the invalid tags and the release decision at NO-GO.

## Alpha 01 observer and frame verification — 2026-12-12 Jakarta

Code `9b9a2fd437383b5a1c357c1016f0b1f3208f9a5e` passed [push CI](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48921659004)
and [PR CI](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48921662807).
Job 150462089231 recorded 269 Rust tests and 78 Python test executions,
ARM link and exact baseline match. Five watchdog addresses and direct
frame offsets checked. Modeled peak remains 960 bytes. See
[the recorded report](ALPHA01_FRAME_EVIDENCE.json). Indirect pointer
lifetimes, exception nesting and watchdog timing remain open. No physical
tests repeated. Physical startup NOT TESTED. Installation NO-GO.

## Exception and watchdog scenarios | 12 December 2026

The offline check walks the compiled shared fault handler from 0x080038f6
to its local stop at 0x080039c6. It rejects missing instructions, unexpected
control transfers, stack use and changes to the terminal branch. Existing
checks still verify the vectors, baseline hashes and stackless leaf.

| Scenario after vector takeover | Modeled consumption |
| --- | ---: |
| Deepest reviewed call chain | 960 bytes |
| Plus one 108-byte extended exception allowance | 1,068 bytes |
| Plus two allowances in total | 1,176 bytes |

The two-frame case is a stress scenario. No maximum nesting depth has been
established. These numbers assume successful stacking, intact memory and
the reviewed terminal path. They exclude exceptions during inherited startup,
faults while stacking, corruption through indirect pointers and lockup.

The five LCD initialization waits request 110,400,000 counter ticks. The
subsequent one-row-at-a-time frame includes 320 rows of 480 pixel bytes and
11 command or window bytes each. That gives 157,120 bus bytes in 4,160
transactions. The source adds three 32-iteration guards per byte and three
per transaction, for 15,482,880 guard iterations. These are source-level
counts. They cannot be added to CYCCNT ticks as a measured duration.

The offline comparison accepts a hypothetical counter rate and watchdog
time remaining. If the waits alone consume that interval, the budget is
insufficient. Otherwise rendering, control transfers, polling and other
startup work still require a bound. CI has no measured clock or remaining
watchdog time and reports an unknown budget. A full reload interval does
not establish remaining time. The watchdog could also reset the final spin.

## Alpha 01 exception and timing audit — 2026-12-12 Jakarta

Code `7c67d6694e5bad40ba5b50780af48b2bc71aaedf` passed [push CI](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48970461843)
and [PR CI](https://github.com/zaldyrs/zlink-rt950pro/actions/runs/48970465357).
Push job 150619847918 recorded 269 Rust tests and 81 Python test executions.
ARM build matched the guarded baseline. [Recorded evidence](ALPHA01_BUDGET_EVIDENCE.json)
shows a stackless fault stop and a two-frame scenario of 1,176 bytes.
Actual nesting, indirect pointer lifetimes, clock, watchdog margin,
early RF state and independent recovery remain unverified. Next obtain
independent timing and handoff evidence. Physical startup NOT TESTED.
No hardware action. Release NO-GO.
