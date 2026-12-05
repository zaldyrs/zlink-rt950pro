# Startup safety model

This is an independent, host-tested state model, not a board implementation or
evidence that an RT-950 Pro transmitter is electrically disabled. It contains
no register access, drivers, firmware image or device connection. The approved
UI remains the intended screen design; startup graphics and diagnostics have
not yet been implemented in firmware.

## Current model

The model requests TX inhibit first, followed by abstract MCU, display,
configuration, radio, storage, GPS and Bluetooth initialization, state
restoration and entry to Home. Results must be recorded in order. Any failed
action stops the sequence and requests one additional TX-inhibit attempt; after
that attempt, the model is terminal in a failed state. An out-of-order or
duplicate result cannot advance it. Every transmit request is refused,
including after a successful model startup.

All actions in this initial model are treated as required. It does not yet
decide how a disconnected optional GPS or Bluetooth module should affect a real
radio. It also cannot show a diagnostic, perform a backup, turn power off, or
access calibration data. The sequence expresses the approved startup outline;
dependencies such as calibration and storage ordering must be independently
verified before any board implementation.

An `inhibit_acknowledged` value records only what the caller reported. It is
not an electrical measurement, proof of a protected RF path, or permission to
operate a radio. Likewise, the model cannot enforce what runs before it starts,
prevent a disconnected or defective peripheral from transmitting, or handle
an actual reset, brownout, panic or watchdog.

The independent `StartupBackend` interface and `run_startup` executor run the
same action model. With a simulated backend, the executor runs actions in order;
on a failure it attempts `ReassertTxInhibit` once, stops and reports both the
original error and any retry error. Tests inject failure at every step and on
the retry. There is no physical backend: an implementation could misreport a
result or perform unsafe work, and the model does not handle pre-runtime or
panic behavior. These host results do not establish transmitter safety.

## Before board integration

- Establish the original bootloader, calibration and protected-memory
  boundaries for the actual hardware and independently verify recovery.
- Design target-specific startup and fault handling around verified electrical
  safe states, including behavior before the runtime and on resets/failures.
- Verify configuration and calibration dependencies before initializing RF;
  define safe fallback behavior and visible diagnostics for missing devices.
- Test the actual hardware with appropriate monitoring under a separate safe
  bench procedure. Model and host-test success are not hardware safety proof.
- Keep flashing disabled until the project's build, backup, recovery and
  compatibility gates pass and the user authorizes installation.
