//! Offline native handoff candidate. NOT referenced by the actual vectors.
//! No writable static data is permitted by this experiment's ELF verifier.
//! Precondition for future use: privileged Thread mode, known bootloader state,
//! exclusive peripherals, independently reviewed electrical safety.
core::arch::global_asm!(
    ".syntax unified",
    ".thumb",
    ".section .offline_candidate,\"ax\",%progbits",
    ".global candidate_native_reset",
    ".type candidate_native_reset,%function",
    ".thumb_func",
    "candidate_native_reset:",
    "cpsid i",
    // Explicitly select privileged Thread mode with MSP, then set stack.
    // This is not a valid recovery from an unprivileged or Handler-mode jump.
    "movs r0, #0",
    "msr control, r0",
    "isb sy",
    "ldr r0, =0x20018000",
    "msr msp, r0",
    // Reference vector table; actual experiment vectors still trap.
    "ldr r0, =0xe000ed08",
    "ldr r1, =0x08003000",
    "str r1, [r0]",
    "dsb sy",
    "isb sy",
    // Shut off inherited configurable interrupts before running Rust.
    "bl candidate_quiesce",
    // Hard-float ABI: allow CP10/CP11 before invoking any Rust routine.
    "ldr r0, =0xe000ed88",
    "ldr r1, [r0]",
    "ldr r2, =0x00f00000",
    "orrs r1, r1, r2",
    "str r1, [r0]",
    "dsb sy",
    "isb sy",
    // No data/bss initialization needed in this restricted link experiment.
    "bl candidate_rf_off_mmio",
    "cmp r0, #0",
    "bne candidate_fault_stop",
    "bl candidate_board_prepare",
    "cmp r0, #0",
    "bne candidate_fault_stop",
    // Deliberately stop; do not guess panel parameters or private CRC.
    "b candidate_fault_stop",
    ".size candidate_native_reset, . - candidate_native_reset",
    ".global candidate_fault_stop",
    ".type candidate_fault_stop,%function",
    ".thumb_func",
    "candidate_fault_stop:",
    "cpsid i",
    // Best-effort low latches, without stack use or calls. This is not
    // complete electrical fault recovery: clock/config and reset behavior
    // must be independently confirmed. Never claims verified RF safety.
    "ldr r0, =0x40021018",
    "ldr r1, [r0]",
    "orr r1, r1, #0x7c",
    "str r1, [r0]",
    "dsb sy",
    "ldr r0, =0x40021010",
    "ldr r1, [r0]",
    "orr r1, r1, #0x20000000",
    "str r1, [r0]",
    "ldr r0, =0x40010814",
    "movs r1, #32",
    "str r1, [r0]",
    "ldr r0, =0x40010c14",
    "movs r1, #3",
    "str r1, [r0]",
    "ldr r0, =0x40011814",
    "ldr r1, =0x7080",
    "str r1, [r0]",
    "dsb sy",
    "1: b 1b",
    ".size candidate_fault_stop, . - candidate_fault_stop",
    ".ltorg",
);
