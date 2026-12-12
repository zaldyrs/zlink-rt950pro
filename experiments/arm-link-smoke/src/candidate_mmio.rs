//! Target-specific code for offline ARM compilation/disassembly only.
//! The guarded reference reset can call the RF-off entry.
//! The backend exposes only the register addresses used by the candidate
//! RF-off sequence; no arbitrary memory or flash-writing interface.
use zlink_core::reference_gpio::{Registers, reference_rf_off};

const CLOCK: usize = 0x4002_1018;
const RESET: usize = 0x4002_1010;
const A: usize = 0x4001_0800;
const B: usize = 0x4001_0c00;
const C: usize = 0x4001_1000;
const E: usize = 0x4001_1800;

#[derive(Clone, Copy)]
enum Error { Address, UnsafeValue, Readback }

struct RestrictedRegisters;

fn config_mask(a: usize) -> u32 {
    match a {
        A => (0xf << 20) | (0xf << 24),
        _ if a == A + 4 => (0xf << 0) | (0xf << 12),
        B => 0xff,
        _ if a == B + 4 => (0xf << 0) | (0xf << 4) | (0xf << 16),
        C => (0xf << 16) | (0xf << 24),
        _ if a == C + 4 => (0xf << 8) | (0xf << 16),
        E => (0xf << 4) | (0xf << 16) | (0xf << 28),
        _ if a == E + 4 => 0xf << 0 | 0xf << 8 | 0xf << 16 | 0xf << 20 | 0xf << 24 | 0xf << 28,
        _ => 0,
    }
}

fn low_mask(a: usize) -> u32 {
    match a {
        _ if a == A + 0x14 => (1 << 5) | (1 << 6) | (1 << 11),
        _ if a == B + 0x14 => 3 | (1 << 8) | (1 << 9),
        _ if a == C + 0x14 => (1 << 4) | (1 << 6) | (1 << 12),
        _ if a == E + 0x14 => (1 << 1) | (1 << 4) | (1 << 7) | (1 << 10) | (1 << 12) | (1 << 13) | (1 << 14),
        _ => 0,
    }
}

fn high_mask(a: usize) -> u32 {
    match a {
        _ if a == A + 0x10 => (1<<8)|(1<<11),
        _ if a == B + 0x10 => 1<<12,
        _ if a == C + 0x10 => 1<<10,
        _ if a == E + 0x10 => (1<<8)|(1<<15),
        _ => 0,
    }
}

fn allowed_read(a: usize) -> bool {
    a == CLOCK || a == RESET || config_mask(a) != 0
}

fn read_register(a: usize) -> u32 {
    // SAFETY: private caller checks reference aligned peripheral address.
    // Actual use additionally requires validated target and exclusive access.
    unsafe { core::ptr::read_volatile(a as *const u32) }
}

fn write_register(a: usize, v: u32) {
    // SAFETY: caller checks address and allowed bit changes.
    unsafe {
        core::ptr::write_volatile(a as *mut u32, v);
        core::arch::asm!("dsb sy", options(nostack, preserves_flags));
    }
}

impl Registers for RestrictedRegisters {
    type Error = Error;
    fn read(&mut self, address: u32) -> Result<u32, Error> {
        let a = address as usize;
        if !allowed_read(a) && a != A + 0x0c && a != B + 0x0c && a != E + 0x0c {
            return Err(Error::Address);
        }
        Ok(read_register(a))
    }
    fn write(&mut self, address: u32, value: u32) -> Result<(), Error> {
        let a = address as usize;
        let clear = low_mask(a) | high_mask(a);
        if clear != 0 {
            if value == 0 || value & !clear != 0 { return Err(Error::UnsafeValue); }
            write_register(a, value);
            return Ok(());
        }
        if !allowed_read(a) { return Err(Error::Address); }
        let old = read_register(a);
        let mask = if a == CLOCK { 0x7c } else if a == RESET { 1 << 29 } else { config_mask(a) };
        if (old ^ value) & !mask != 0 { return Err(Error::UnsafeValue); }
        if a == CLOCK || a == RESET {
            if value & mask != mask { return Err(Error::UnsafeValue); }
        } else {
            for shift in (0..32).step_by(4) {
                let nibble = 0xf << shift;
                if mask & nibble != 0 && (old ^ value) & nibble != 0 && (value >> shift) & 0xf != 2 {
                    return Err(Error::UnsafeValue);
                }
            }
        }
        write_register(a, value);
        if read_register(a) & mask != value & mask { return Err(Error::Readback); }
        Ok(())
    }
}

/// Called by the guarded reference reset before the completion marker.
/// A zero result is register-level acknowledgement only, never RF safety.
#[unsafe(no_mangle)]
#[unsafe(link_section = ".offline_candidate")]
pub extern "C" fn candidate_rf_off_mmio() -> u32 {
    match reference_rf_off(&mut RestrictedRegisters) {
        Ok(()) => 0,
        Err(_) => 1,
    }
}

/// Offline only: reference board-control sequence, after RF-off.
#[cfg(not(feature = "boot-stop"))]
#[unsafe(no_mangle)]
#[unsafe(link_section = ".offline_candidate")]
pub extern "C" fn candidate_board_prepare() -> u32 {
    if zlink_core::reference_board_control::prepare(&mut RestrictedRegisters).is_ok() {0} else {1}
}

/// Disable candidate amplifier latches without changing active RF routing.
/// This is only register-level evidence, not verified amplifier polarity.
#[cfg(not(any(feature="alpha01", feature="boot-stop")))]
pub(crate) fn speaker_disable_only()->bool {
    zlink_core::speaker_gpio::disable(&mut RestrictedRegisters).is_ok()
}

/// Offline-only amplifier disable and output-latch verification.
#[cfg(not(any(feature="alpha01", feature="boot-stop")))]
#[unsafe(no_mangle)]
#[unsafe(link_section = ".offline_candidate")]
pub extern "C" fn candidate_speaker_off() -> u32 {
    if candidate_rf_off_mmio()!=0 {return 1;}
    if speaker_disable_only(){0}else{2}
}

/// Candidate shutdown. Reassert inhibit before releasing power hold.
#[cfg(not(any(feature="alpha01", feature="boot-stop")))]
pub(crate) fn shutdown()->bool {
    if candidate_speaker_off()!=0 {return false;}
    zlink_core::reference_board_control::release_power(&mut RestrictedRegisters).is_ok()
}
