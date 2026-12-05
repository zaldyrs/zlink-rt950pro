//! AT32F403A candidate RF-off register sequence, for offline tests only.
//! Register offsets: Artery AT32F403A/407 firmware library device headers.
//! Pin roles: pinned RT-950 Pro upstream board reference. These roles and
//! levels have not been electrically verified on the physical radio.
//! This module is transport independent and exposes no transmit-enable API.

const CRM: u32 = 0x4002_1000;
const APB2_ENABLE: u32 = CRM + 0x18;
const APB1_RESET: u32 = CRM + 0x10;
const GPIO_CLOCKS: u32 = 0x7c;
const DAC_RESET: u32 = 1 << 29;
const A: u32 = 0x4001_0800;
const B: u32 = 0x4001_0c00;
const E: u32 = 0x4001_1800;
const OUTPUT_LATCH: u32 = 0x0c;
const RF_OUTPUTS: [(u32, u32); 7] = [(A, 5), (B, 0), (B, 1), (E, 7), (E, 12), (E, 13), (E, 14)];

#[derive(Debug, Eq, PartialEq)]
pub enum RfOffError<E> {
    Register(E),
    LatchHigh,
}

/// A register transaction interface.
/// Real use would require exclusive peripheral ownership, masked interrupts,
/// barriers, validated bootloader state, and separate electrical review.
pub trait Registers {
    type Error;
    fn read(&mut self, address: u32) -> Result<u32, Self::Error>;
    fn write(&mut self, address: u32, value: u32) -> Result<(), Self::Error>;
}

fn update<R: Registers>(r: &mut R, address: u32, mask: u32, bits: u32) -> Result<(), R::Error> {
    let old = r.read(address)?;
    r.write(address, (old & !mask) | (bits & mask))
}

/// Set a candidate low output latch before changing the configuration nibble.
/// This avoids intentionally commanding high on RF-related output pins.
/// An actual electrical transition still depends on the bootloader and board.
fn low<R: Registers>(r: &mut R, port: u32, pin: u32) -> Result<(), R::Error> {
    r.write(port + 0x14, 1 << pin)?;
    let cfg = port + if pin < 8 { 0 } else { 4 };
    let shift = (pin % 8) * 4;
    // General-purpose push-pull output, moderate drive per vendor register map.
    update(r, cfg, 0xf << shift, 0x2 << shift)
}

/// Reference RF selects and PA only. Not the complete safe-state sequence:
/// power hold, audio, chip selects, SI reset and bootloader IRQ state still
/// require integration. Stop at the first bus error; no safety claim follows.
pub fn reference_rf_off<R: Registers>(r: &mut R) -> Result<(), RfOffError<R::Error>> {
    update(r, APB2_ENABLE, GPIO_CLOCKS, GPIO_CLOCKS).map_err(RfOffError::Register)?;
    update(r, APB1_RESET, DAC_RESET, DAC_RESET).map_err(RfOffError::Register)?;
    // PA drive first, then all RX/TX path selects.
    for (port, pin) in RF_OUTPUTS {
        low(r, port, pin).map_err(RfOffError::Register)?;
    }
    // Confirm all affected latches after configuring every RF output. These
    // register values do not establish the physical pin or PA state.
    for (port, mask) in [(A, 1 << 5), (B, 0x3), (E, 0x7080)] {
        let latch = r.read(port + OUTPUT_LATCH).map_err(RfOffError::Register)?;
        if latch & mask != 0 {
            return Err(RfOffError::LatchHigh);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::{collections::BTreeMap, vec::Vec};

    #[derive(Default)]
    struct Mock {
        values: BTreeMap<u32, u32>,
        writes: Vec<(u32, u32)>,
        fail_at: Option<usize>,
        stuck_output: Option<(u32, u32)>,
    }
    impl Registers for Mock {
        type Error = ();
        fn read(&mut self, a: u32) -> Result<u32, ()> {
            Ok(*self.values.get(&a).unwrap_or(&0))
        }
        fn write(&mut self, a: u32, v: u32) -> Result<(), ()> {
            if self.fail_at == Some(self.writes.len()) { return Err(()); }
            self.writes.push((a, v));
            for port in [A, B, E] {
                if a == port + 0x14 {
                    let latch = self.values.entry(port + OUTPUT_LATCH).or_default();
                    *latch &= !v;
                    if let Some((stuck_port, pin)) = self.stuck_output {
                        if stuck_port == port {
                            *latch |= 1 << pin;
                        }
                    }
                    return Ok(());
                }
            }
            self.values.insert(a, v);
            Ok(())
        }
    }
    #[test]
    fn clocks_then_dac_then_low_before_each_configuration() {
        let mut m = Mock::default();
        m.values.insert(APB2_ENABLE, 0x8000);
        m.values.insert(APB1_RESET, 1);
        m.values.insert(A, 0xffff_ffff);
        for port in [A, B, E] {
            m.values.insert(port + OUTPUT_LATCH, u32::MAX);
        }
        reference_rf_off(&mut m).unwrap();
        assert_eq!(m.writes[0], (APB2_ENABLE, 0x8000 | GPIO_CLOCKS));
        assert_eq!(m.writes[1], (APB1_RESET, 1 | DAC_RESET));
        let pins = [(A, 5), (B, 0), (B, 1), (E, 7), (E, 12), (E, 13), (E, 14)];
        for (i, (port, pin)) in pins.into_iter().enumerate() {
            assert_eq!(m.writes[2+i*2], (port+0x14, 1 << pin));
            let (addr, value) = m.writes[3+i*2];
            assert_eq!(addr, port + if pin < 8 { 0 } else { 4 });
            assert_eq!((value >> ((pin%8)*4)) & 0xf, 2);
        }
        assert_eq!(m.values[&A], 0xff2f_ffff);
    }
    #[test]
    fn rejects_each_stuck_high_latch_after_configuring_all_outputs() {
        for output in RF_OUTPUTS {
            let mut m = Mock { stuck_output: Some(output), ..Mock::default() };
            assert_eq!(reference_rf_off(&mut m), Err(RfOffError::LatchHigh));
            assert_eq!(m.writes.len(), 16);
        }
    }
    #[test]
    fn injected_write_errors_stop_sequence() {
        for i in 0..16 {
            let mut m = Mock { fail_at: Some(i), ..Mock::default() };
            assert_eq!(reference_rf_off(&mut m), Err(RfOffError::Register(())));
            assert_eq!(m.writes.len(), i);
        }
    }
}
