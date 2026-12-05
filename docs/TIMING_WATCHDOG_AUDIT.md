# Timing and watchdog evidence — offline only

Status: **not qualified for hardware**. The native reset path does not run
the RX UI experiment. A separate bounded offline UI entry now uses the DWT
elapsed-time model; it remains unreachable from reset. Both reference ELF variants retain invalid tags.

## What the new code checks

- `cycle_elapsed` converts counter deltas using a caller-supplied exact clock
  frequency, carries fractional milliseconds and fails closed on a stopped
  counter, an excessive observed gap or arithmetic overflow.
- `candidate_cycle_observe` reads only the DWT/trace control and cycle-counter
  registers. It refuses a disabled, absent or non-advancing counter and limits
  the number of observations. It does not enable or reset the DWT, configure
  a clock, write option bytes, or start or feed a watchdog.
- A separate bounded UI exercise samples this model, rejects stalls and gaps,
  and attempts receiver/display isolation on error. Existing panel initialization
  can enable DWT tracing; the observer itself performs no register writes.
- The cycle source rechecks trace/counter enable on each sample and latches
  faults. The timed receiver path checks the clock after the blocking read,
  rejects a read exceeding its configured sample-age limit, and uses the
  completion time for squelch and timed watch decisions. Untimed compatibility
  methods assume instantaneous reads and are not suitable for hardware timing.
- Host tests inject simulated register values; ARM builds verify linkage only.
  No actual target register, elapsed time or watchdog state was measured.

## Why this does not close the timing gate

A 32-bit counter wraps. A modular delta cannot detect one or more complete
wraps between observations, even if the displayed delta is small or zero.
A separate, independently verified mechanism must bound the sampling interval.
For context only, a full wrap is about 17.9 seconds at an assumed 240 MHz;
the actual radio clock and its prescalers are not established by this example.
A caller-provided clock rate is not proof of the real rate. A software timeout
cannot turn off an amplifier or PA while the processor is stalled.

The watchdog observer can read option and configuration fields but cannot
establish whether a software-started watchdog is currently running or its
remaining time. Do not infer that an auto-start option marked disabled means
that the watchdog is stopped. No code in this iteration starts, feeds, disables
or modifies a watchdog.

## Evidence needed before connecting timing to a hardware candidate

1. Confirm board/MCU variant, oscillator source, actual prescalers and exact
   CPU clock on the target, with evidence and acceptable tolerance.
2. Establish DWT availability and ownership in the actual bootloader handoff,
   including debug state and clock changes, without modifying option bytes.
3. Bound receiver, display, input and error-handling durations, including the
   slowest SI command and full display transfer; independently bound time
   between samples so complete counter wraps cannot be missed.
4. Determine watchdog start/ownership and safe behavior from the actual
   hardware and bootloader; design a reviewed independent fail-safe for stalls.
5. Repeat relevant tests on the exact candidate and setup, then review the
   reset and fault paths. Treat all unmeasured items as open.

None of these steps authorizes a flash or physical radio operation.

## Independent supervision policy (offline, 2026-12-06)

`core/src/runtime_supervisor.rs` models a watchdog-feed permit only after
every configured task reports new progress. It latches clock regressions,
missed task or feed deadlines, externally reported faults and failed feed
acknowledgements. A permit remains pending until acknowledged, and progress
reported while it is pending does not count toward the next permit. Tests
cover missing or late acknowledgements, deadline boundaries and frozen or
regressing supplied timestamps. No particular deadline is qualified here.

This is a host-testable policy, not a watchdog driver or a hardware safety
mechanism. It is not called from the reset path and cannot detect a permanently
stalled processor, prove that a task made meaningful progress, independently
measure time or shut off RF. An acknowledged feed is only the caller's report.
An independent, verified clock, watchdog backend, progress definitions, actual
execution-time bounds and electrical fault response remain required.

## Follow-up offline candidate changes

The silent native receiver backend now attempts amplifier disable, route isolation and RF inhibit before potentially blocking chip shutdown transactions. The timed UI exercise also observes the counter before and after input handling, profile selection, encoder tuning and display refresh, including the initial selection and frame. These checkpoints detect more observed gaps, but cannot establish an independent upper bound on blocking duration or detect complete counter wraps. No watchdog control, physical execution or flash authorization is added.
