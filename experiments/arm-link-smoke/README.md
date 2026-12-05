# ARM link-only smoke experiment

This isolated `no_std` experiment links the independent Z-Link core into a
32-bit ARM ELF using a **synthetic** memory map. It is intentionally missing a
vector table, reset handler, hardware initialization, real memory boundaries,
bootloader tags, packaging and a safe TX-off implementation. It is not a
bootable application, firmware candidate or radio recovery tool. Never flash it.

The example uses no physical peripherals and is not an emulator or hardware
test. Only the compiler and linker are exercised. Outputs remain in ignored
`target/`; they are not GitHub releases or web-flashing artifacts.

From the repository root, with the official Rust `thumbv7em-none-eabihf` target
installed:

```sh
cargo build --manifest-path experiments/arm-link-smoke/Cargo.toml --release --locked --offline --target thumbv7em-none-eabihf
python3 -B experiments/arm-link-smoke/verify_elf.py experiments/arm-link-smoke/target/thumbv7em-none-eabihf/release/zlink-arm-link-smoke
python3 -B -m unittest discover -s experiments/arm-link-smoke -p 'test_verify.py'
```

The verifier checks the ARM ELF header, hard-float ABI, synthetic load and
entry addresses, absence of common vector-table sections and presence of core
renderer/font symbol names. These structural checks are not proof of electrical
safety or of suitability for any hardware.

This map and ELF must not be repurposed as a real device image. A separate
target implementation requires verified startup, memory, electrical safety,
calibration protection, bootloader packaging and recovery.

## Reference-address layout experiment (offline only)

The second binary, zlink-reference-layout, exercises a reference-address
linker script, stack word, 112 vector entries and Thumb reset/trap symbols.
It deliberately has invalid (zero) model tags at both required locations.
It masks configurable interrupts and loops; it has no runtime or GPIO access
and cannot establish an electrical safe state. Never flash or package it.
The existing build/test workflow builds both ELF targets and checks the
reference layout, including mutation tests of its anti-installation guard.
No physical startup or RF behavior is established.

The reference ELF additionally retains offline candidate GPIO/CRM MMIO and
interrupt-quiesce routines, not reachable from the reset or trap vectors.
They exist for compiler/linker inspection only and must not be executed on
hardware. Both intentionally invalid tags remain unchanged.

Update: the reference vector table now points to native reset/fault candidates
and the one-shot diagnostic wrapper. Earlier statements about inert vectors
are historical. The invalid model tags are unchanged; the ELF must never be
executed on a radio or packaged for installation. No real hardware run.
