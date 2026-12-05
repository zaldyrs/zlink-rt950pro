#![no_std]
#![no_main]
//! OFFLINE ONLY: reference-address linker and vector-table exercise.
//! Both model tags are intentionally invalid. No executed hardware initialization,
//! electrical TX inhibit, runtime, radio application or BTF is provided.
use core::panic::PanicInfo;
mod candidate_mmio;
mod candidate_lcd;
mod candidate_spi;
mod candidate_inputs;
mod candidate_diagnostic;
mod candidate_quiesce;
mod candidate_native;

core::arch::global_asm!(
    ".syntax unified",
    ".thumb",
    ".section .offline_vectors, \"a\", %progbits",
    ".balign 512",
    ".word 0x20018000",
    ".word reference_reset",
    // NMI, HardFault, MemManage, BusFault, UsageFault.
    ".rept 5",
    ".word reference_trap",
    ".endr",
    ".rept 4",
    ".word 0",
    ".endr",
    ".word reference_trap", // SVCall
    ".word reference_trap", // DebugMonitor
    ".word 0",
    ".word reference_trap", // PendSV
    ".word reference_trap", // SysTick
    // Reference count only, not a verified interrupt assignment.
    ".rept 96",
    ".word reference_trap",
    ".endr",
    ".section .offline_tag_a, \"a\", %progbits",
    ".space 12, 0",
    ".section .offline_tag_b, \"a\", %progbits",
    ".space 12, 0",
    ".section .text.reference_reset, \"ax\", %progbits",
    ".global reference_reset",
    ".type reference_reset,%function",
    ".thumb_func",
    "reference_reset:",
    "cpsid i",
    "1: b 1b",
    ".global reference_trap",
    ".type reference_trap,%function",
    ".thumb_func",
    "reference_trap:",
    "cpsid i",
    "2: b 2b",
);

#[panic_handler]
fn panic(_: &PanicInfo<'_>) -> ! {
    loop { core::hint::spin_loop(); }
}
