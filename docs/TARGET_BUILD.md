# Candidate ARM target check

The pinned Ferrite hardware reference identifies an AT32F403A in the RT-950
Pro. The manufacturer's [AT32F403A datasheet](https://www.arterychip.com/download/DS/DS_AT32F403A_V2.04_EN.pdf)
describes a Cortex-M4 core with a floating-point unit, and the pinned reference
[build configuration](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/.cargo/config.toml)
uses Rust's `thumbv7em-none-eabihf` target. The exact MCU and memory variant
on this unit have not been independently identified by a hardware inspection.

On 2026-12-05, the project's independent, dependency-free `no_std` core passed
the following check in WSL using Rust 1.100.1, after installing the official
Rust target. The optimized core library also compiled for that target. GitHub
Actions runs the target check and library build for changes to the core.

```sh
rustup target add thumbv7em-none-eabihf
cargo check --workspace --locked --offline --target thumbv7em-none-eabihf
cargo build --workspace --release --locked --offline --target thumbv7em-none-eabihf
```

These commands type-check and compile a library for the candidate
instruction-set target. They do **not** link an application, set a memory map or vector table,
provide a reset handler, initialize the board, validate the FPU startup state,
or produce a radio firmware image. It establishes no flash size, bootloader
compatibility, electrical safety, radio functionality or recovery capability.
No code or binary was sent to the radio.

## Synthetic link experiment

The isolated [ARM link smoke experiment](../experiments/arm-link-smoke/README.md)
also links the core renderer and font into an ELF using an intentionally
different, synthetic memory map and no vector table or startup. The local
ELF inspection reported ARM EABI5 hard-float and a synthetic Thumb entry;
the linked `.text` section, including read-only data, was 16,240 bytes on the
local Rust 1.100.1 build. This is not a size estimate for complete firmware.

The artifact is not a radio application and must never be flashed. No emulator
was available, and no execution, target hardware or recovery behavior was
tested. The project's ordinary core build remains a library-only build.

Before an installable image is contemplated, independently verify the chip and
board, toolchain and ABI choices, startup and TX-safe electrical behavior,
memory and bootloader boundaries, packaging, protected-region preservation,
recovery and target integration tests. Browser flashing remains disabled.

## RX-alpha target envelope and storage protocol

The new pure Rust image_envelope module checks the candidate decoded image
against the reference application range below the stock marker, transfer
padding, both model tags, initial stack and Thumb reset address. It cannot
validate ELF sections, executable instructions, interrupt vectors, FPU
startup, erase geometry or a BTF package, and produces no installable image.
The spi_read module models JEDEC probe and ordinary 24-bit read transactions
with a mock backend only. It provides no physical GPIO/SPI implementation.
All tests use synthetic fixtures. See docs/RX_ALPHA_BOARD_GATE.md.
