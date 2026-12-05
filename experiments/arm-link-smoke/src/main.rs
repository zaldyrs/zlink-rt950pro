#![no_std]
#![no_main]
//! Intentionally non-bootable ELF for offline Cortex-M4F link checks only.
//! No reset vector, startup, initialization, memory-mapped I/O or radio code.

use core::hint::{black_box, spin_loop};
use core::panic::PanicInfo;
use zlink_core::communication_ui::{WIDTH, render_tile};
use zlink_core::{FrequencyHz, Mode, Profile, RadioState};

// Symbol only for the synthetic linker's ENTRY; no device entry contract.
#[unsafe(no_mangle)]
pub extern "C" fn link_smoke_entry() -> ! {
    let frequency = FrequencyHz::new(black_box(145_500_000)).unwrap();
    let profile = Profile::new(frequency, Mode::Fm);
    let state = RadioState::new([profile; 3]);
    let mut row = [0u16; WIDTH];
    let _ = black_box(render_tile(&state, &mut row, black_box(0), 1));
    black_box(&row);
    loop {
        spin_loop();
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo<'_>) -> ! {
    loop {
        spin_loop();
    }
}
