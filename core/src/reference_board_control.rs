//! Board control model for candidate diagnostic startup.
//! Reference pin roles, not verified electrical wiring. No real backend.
//! RF-off must be established independently before calling this module.
use crate::reference_gpio::Registers;
const A: u32 = 0x4001_0800;
const B: u32 = 0x4001_0c00;
const C: u32 = 0x4001_1000;
const E: u32 = 0x4001_1800;

fn output<R: Registers>(r: &mut R, port: u32, pin: u32, high: bool) -> Result<(), R::Error> {
    r.write(port + if high {0x10} else {0x14}, 1 << pin)?;
    let addr = port + if pin < 8 {0} else {4};
    let shift = (pin % 8) * 4;
    let prev = r.read(addr)?;
    r.write(addr, (prev & !(0xf << shift)) | (2 << shift))
}

/// Prerequisite: GPIO clocks enabled, candidate RF-off established.
/// Protect SPI/BK chip selects; hold broadcast receiver in reset; keep
/// audio amps, relay, GPS, Bluetooth and screen light in inactive states.
/// Several board roles remain reference hypotheses.
pub fn prepare<R: Registers>(r: &mut R) -> Result<(), R::Error> {
    for (port,pin,high) in [
        (A,11,true), (B,12,true), (E,8,true), (E,15,true),
        (E,10,false), (A,6,false), (C,4,false),
        (B,8,false), (E,4,false), (A,8,true), (B,9,false),
        (C,6,false), (C,12,false), (E,1,false), (C,10,true)
    ] { output(r,port,pin,high)?; }
    Ok(())
}

/// Only after independent RF-off and shutdown sequencing.
pub fn release_power<R: Registers>(r: &mut R) -> Result<(), R::Error> {
    output(r,A,11,false)
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::{vec::Vec,collections::BTreeMap};
    #[derive(Default)]
    struct Mock { writes: Vec<(u32,u32)>, values: BTreeMap<u32,u32> }
    impl Registers for Mock {
        type Error=();
        fn read(&mut self,a:u32)->Result<u32,()> { Ok(*self.values.get(&a).unwrap_or(&0)) }
        fn write(&mut self,a:u32,v:u32)->Result<(),()> {self.writes.push((a,v));self.values.insert(a,v);Ok(())}
    }
    #[test]
    fn hold_power_and_deselect_before_configuring() {
        let mut m=Mock::default();
        prepare(&mut m).unwrap();
        assert_eq!(m.writes[0],(A+0x10,1<<11));
        assert_eq!(m.writes[2],(B+0x10,1<<12));
        assert_eq!(m.writes[4],(E+0x10,1<<8));
        assert_eq!(m.writes[6],(E+0x10,1<<15));
        assert_eq!(m.writes.len(),30);
        assert!(m.writes.contains(&(A+0x14,1<<6)));
    }
    #[test]
    fn shutdown_lowers_only_power_hold() {
        let mut m=Mock::default();
        release_power(&mut m).unwrap();
        assert_eq!(m.writes,[(A+0x14,1<<11),(A+4,2<<12)]);
    }
}
