//! Offline candidate matrix scan and encoder GPIO sampling.
//! Rows PC0..3, columns PD7..4; encoder PB4/5, power sense PE0.
//! JTAG ownership, actual pull-up wiring and key mapping are not verified.
//! Never reachable from the offline reset/fault vectors.
const CRM: usize = 0x4002_1018;
const B: usize = 0x4001_0c00;
const C: usize = 0x4001_1000;
const D: usize = 0x4001_1400;
const E: usize = 0x4001_1800;

fn read(a: usize) -> u32 {
    unsafe { core::ptr::read_volatile(a as *const u32) }
}
fn write(a: usize, v: u32) {
    unsafe {
        core::ptr::write_volatile(a as *mut u32, v);
        core::arch::asm!("dsb sy", options(nostack, preserves_flags));
    }
}
fn config(a: usize, mask: u32, value: u32) -> bool {
    write(a, (read(a) & !mask) | (value & mask));
    read(a) & mask == value & mask
}
fn settle() {
    for _ in 0..128 {
        unsafe { core::arch::asm!("nop", options(nomem, nostack, preserves_flags)); }
    }
}

/// Prepare reference inputs. Unselected rows are floating inputs to avoid
/// driving opposite logic levels through simultaneous key closures.
/// This does not change JTAG remapping or assert physical pin ownership.
pub(crate) fn prepare() -> bool {
    if !config(CRM, 0x78, 0x78) { return false; }
    if !config(C, 0xffff, 0x4444) { return false; }
    // Input pull-ups, selected via output latch, on PD4..7, PB4..5, PE0.
    write(D + 0x10, 0xf0);
    write(B + 0x10, 0x30);
    write(E + 0x10, 1);
    config(D, 0xffff_0000, 0x8888_0000)
        && config(B, 0x00ff_0000, 0x0088_0000)
        && config(E, 0xf, 8)
}

fn scan() -> Option<u16> {
    let mut result = 0u16;
    for row in 0..4 {
        let shift = row * 4;
        write(C + 0x14, 1 << row);
        if !config(C, 0xffff, (0x4444 & !(0xf << shift)) | (2 << shift)) {
            let _ = config(C, 0xffff, 0x4444);
            return None;
        }
        settle();
        let columns = !read(D + 8);
        for col in 0..4 {
            if columns & (1 << (7 - col)) != 0 {
                result |= 1 << (row * 4 + col);
            }
        }
        // Release the row before activating the next one.
        if !config(C, 0xffff, 0x4444) { return None; }
    }
    Some(result)
}

/// Raw snapshot: bits 0..15 matrix, 16..17 encoder, 18 power sense.
/// Bit 31 reports setup/scan failure. No PTT interpretation or TX action.
/// Offline link symbol only: never executed on the radio.
#[unsafe(no_mangle)]
#[unsafe(link_section = ".offline_candidate")]
pub extern "C" fn candidate_inputs_mmio() -> u32 {
    if !prepare() { return 1 << 31; }
    sample_prepared()
}

/// Sample already configured inputs without reconfiguring encoder/power pins.
pub(crate) fn sample_prepared()->u32 {
    let Some(matrix) = scan() else { return 1 << 31; };
    let encoder = (read(B + 8) >> 4) & 3;
    let power_off = read(E + 8) & 1;
    u32::from(matrix) | (encoder << 16) | (power_off << 18)
}
