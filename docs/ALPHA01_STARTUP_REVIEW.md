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
