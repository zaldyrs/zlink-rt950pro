//! Candidate bit-banged SPI mode 0, offline only. No write/erase opcodes.
//! Pin roles: PB12 CS, PB13 SCK, PB14 MISO, PB15 MOSI.
//! Must be reviewed for peripheral ownership, timing and physical safety.
use zlink_core::spi_read::{ReadOnlyNor, ReadTransaction, CAPACITY};
use zlink_core::calibration::{CAL_SIZE, capture};

const CRM: usize = 0x4002_1018;
const B: usize = 0x4001_0c00;
const CS: u32 = 1 << 12;
const CLK: u32 = 1 << 13;
const MISO: u32 = 1 << 14;
const MOSI: u32 = 1 << 15;

#[derive(Clone, Copy)]
enum Error { Config, Command }

fn read(a: usize) -> u32 {
    unsafe { core::ptr::read_volatile(a as *const u32) }
}
fn write(a: usize, v: u32) {
    unsafe {
        core::ptr::write_volatile(a as *mut u32, v);
        core::arch::asm!("dsb sy", options(nostack, preserves_flags));
    }
}
fn set(mask: u32, high: bool) {
    write(B + if high { 0x10 } else { 0x14 }, mask);
}
fn pause() {
    for _ in 0..48 {
        unsafe { core::arch::asm!("nop", options(nomem, nostack, preserves_flags)); }
    }
}
struct Flash;
impl Flash {
    fn prepare() -> Result<Self, Error> {
        write(CRM, read(CRM) | (1 << 3));
        if read(CRM) & (1 << 3) == 0 { return Err(Error::Config); }
        // Ensure deselection before changing clock/data direction.
        set(CS, true);
        set(CLK | MOSI, false);
        let old = read(B + 4);
        // PB12/13/15 push-pull, PB14 floating input.
        write(B + 4, (old & 0xffff) | 0x2422_0000);
        if read(B + 4) & 0xffff_0000 != 0x2422_0000 { return Err(Error::Config); }
        Ok(Self)
    }
    fn byte(&self, value: u8) -> u8 {
        let mut result = 0;
        for bit in (0..8).rev() {
            set(MOSI, value & (1 << bit) != 0);
            pause();
            set(CLK, true);
            pause();
            result = (result << 1) | u8::from(read(B + 8) & MISO != 0);
            set(CLK, false);
            pause();
        }
        result
    }
}
impl ReadTransaction for Flash {
    type Error = Error;
    fn read(&mut self, command: &[u8], result: &mut [u8]) -> Result<(), Error> {
        // Accept only exact JEDEC probe and ordinary bounded read shapes.
        match command {
            [0x9f] if result.len() == 3 => {},
            [0x03, hi, mid, lo] if !result.is_empty() => {
                let start = u32::from_be_bytes([0,*hi,*mid,*lo]);
                let len = u32::try_from(result.len()).map_err(|_| Error::Command)?;
                if start.checked_add(len).is_none_or(|end| end > CAPACITY) {
                    return Err(Error::Command);
                }
            },
            _ => return Err(Error::Command),
        }
        set(CLK, false);
        set(CS, false);
        pause();
        for &b in command { self.byte(b); }
        for b in result { *b = self.byte(0); }
        set(CS, true);
        set(MOSI, false);
        pause();
        Ok(())
    }
}

/// Retained for offline compiler inspection; never called from reset.
/// Expected fingerprint must be supplied by the caller, not hardcoded.
/// Report only success/failure, never export the private sector.
#[unsafe(no_mangle)]
#[unsafe(link_section = ".offline_candidate")]
pub extern "C" fn candidate_calibration_mmio(expected: u32) -> u32 {
    let Ok(bus) = Flash::prepare() else { return 1; };
    let Ok(mut nor) = ReadOnlyNor::probe(bus) else { return 2; };
    let mut data = [0u8; CAL_SIZE];
    if capture(&mut nor, &mut data, Some(expected)).is_err() { return 3; }
    0
}
