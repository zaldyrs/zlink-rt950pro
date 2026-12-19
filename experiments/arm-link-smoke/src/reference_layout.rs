#![no_std]
#![no_main]
//! OFFLINE ONLY: reference-address linker and vector-table exercise.
//! Both model tags are intentionally invalid. The vector path is linked for
//! offline inspection, not hardware execution. Never package or flash.
use core::panic::PanicInfo;
mod candidate_mmio;
#[cfg(feature="cable-observe")]
mod cable_observe;
#[cfg(feature="cable-observe")]
core::arch::global_asm!(".global zlink_cable_observe", ".equ zlink_cable_observe, 1");
#[cfg(not(feature="boot-stop"))]
mod candidate_lcd;
#[cfg(not(any(feature="boot-stop",feature="alpha01")))]
mod candidate_spi;
#[cfg(not(any(feature="boot-stop",feature="alpha01")))]
mod candidate_inputs;
#[cfg(not(any(feature="boot-stop",feature="alpha01")))]
mod candidate_diagnostic;
mod candidate_quiesce;
mod candidate_native;
#[cfg(feature="alpha01")]
mod alpha01;
#[cfg(all(feature="alpha01",any(feature="boot-stop",feature="tx-policy-sim")))]
compile_error!("Alpha 01 is a standalone diagnostic");
#[cfg(feature="alpha01")]
core::arch::global_asm!(".global zlink_alpha01", ".equ zlink_alpha01, 1");
#[cfg(not(feature="boot-stop"))]
mod candidate_clock;
#[cfg(not(feature="boot-stop"))]
mod candidate_watchdog;
#[cfg(not(any(feature="boot-stop",feature="alpha01")))]
mod candidate_cycle_observe;
#[cfg(not(any(feature="boot-stop",feature="alpha01")))]
mod candidate_bk_probe;
#[cfg(not(any(feature="boot-stop",feature="alpha01")))]
mod candidate_si_identity;
#[cfg(not(any(feature="boot-stop",feature="alpha01")))]
mod candidate_rx_route;
#[cfg(not(any(feature="boot-stop",feature="alpha01")))]
mod candidate_muted_monitor;
#[cfg(not(any(feature="boot-stop",feature="alpha01")))]
mod candidate_rx_session;
#[cfg(feature="tx-policy-sim")]
#[cfg(not(any(feature="boot-stop",feature="alpha01")))]
mod candidate_tx_policy_sim;

#[cfg(all(feature="boot-stop", feature="tx-policy-sim"))]
compile_error!("boot-stop requires an independent RX-only build");

#[cfg(feature="boot-stop")]
core::arch::global_asm!(".global zlink_minimal_boot", ".equ zlink_minimal_boot, 1");

core::arch::global_asm!(
    ".syntax unified",
    ".thumb",
    ".section .offline_vectors, \"a\", %progbits",
    ".balign 512",
    ".word 0x20018000",
    ".word candidate_native_reset",
    // NMI, HardFault, MemManage, BusFault, UsageFault.
    ".rept 5",
    ".word candidate_fault_stop",
    ".endr",
    ".rept 4",
    ".word 0",
    ".endr",
    ".word candidate_fault_stop", // SVCall
    ".word candidate_fault_stop", // DebugMonitor
    ".word 0",
    ".word candidate_fault_stop", // PendSV
    ".word candidate_fault_stop", // SysTick
    // Reference count only, not a verified interrupt assignment.
    ".rept 96",
    ".word candidate_fault_stop",
    ".endr",
    ".section .offline_tag_a, \"a\", %progbits",
    ".space 12, 0",
    ".section .offline_tag_b, \"a\", %progbits",
    ".space 12, 0",

);

#[panic_handler]
fn panic(_: &PanicInfo<'_>) -> ! {
    // This branch is inspection-only; do not execute this ELF on a radio.
    unsafe { core::arch::asm!("b candidate_fault_stop", options(noreturn)); }
}
