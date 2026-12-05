//! Offline startup instruction candidate, separate from live reset vector.
//! No GPIO code is executed by the experiment's reset or fault vectors.
//! The function is retained for disassembly, NOT executable on a radio yet.
core::arch::global_asm!(
    ".syntax unified",
    ".thumb",
    ".section .offline_candidate,\"ax\",%progbits",
    ".global candidate_quiesce",
    ".type candidate_quiesce,%function",
    ".thumb_func",
    "candidate_quiesce:",
    "cpsid i",
    // Stop SysTick and clear pending SysTick/PendSV.
    "ldr r0, =0xe000e010",
    "movs r1, #0",
    "str r1, [r0]",
    "ldr r0, =0xe000ed04",
    "ldr r1, =0x0a000000",
    "str r1, [r0]",
    // Mask and clear the 96 reference external interrupt positions.
    "ldr r0, =0xe000e180",
    "ldr r2, =0xe000e280",
    "movs r1, #0",
    "mvns r1, r1",
    "str r1, [r0, #0]",
    "str r1, [r0, #4]",
    "str r1, [r0, #8]",
    "str r1, [r2, #0]",
    "str r1, [r2, #4]",
    "str r1, [r2, #8]",
    "dsb sy",
    "isb sy",
    "bx lr",
    ".ltorg",
);
