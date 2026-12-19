//! Reference oscillator handoff. No PLL, divider, flash or watchdog changes.
//! Register facts from the pinned Artery AT32F403A/407 CRM header.
use crate::reference_gpio::Registers;
const CTRL:u32=0x4002_1000;
const CFG:u32=0x4002_1004;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClockError<E>{Bus(E),OscillatorTimeout,SwitchTimeout}
/// Select the internal oscillator with bounded polling, preserving prescalers
/// and PLL configuration. This is not a calibrated frequency measurement.
pub fn select_internal<R:Registers>(r:&mut R,budget:u32)->Result<(),ClockError<R::Error>> {
    if budget == 0 {return Err(ClockError::OscillatorTimeout);}
    let old=r.read(CTRL).map_err(ClockError::Bus)?;
    r.write(CTRL,old|1).map_err(ClockError::Bus)?;
    let mut ready=false;
    for _ in 0..budget {
        if r.read(CTRL).map_err(ClockError::Bus)? & 2!=0 {ready=true;break;}
    }
    if !ready {return Err(ClockError::OscillatorTimeout);}
    let old=r.read(CFG).map_err(ClockError::Bus)?;
    r.write(CFG,old & !3).map_err(ClockError::Bus)?;
    for _ in 0..budget {
        if r.read(CFG).map_err(ClockError::Bus)? & 0xf==0 {
            if r.read(CTRL).map_err(ClockError::Bus)? & 3 != 3 {
                return Err(ClockError::OscillatorTimeout);
            }
            return Ok(());
        }
    }
    Err(ClockError::SwitchTimeout)
}
#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::vec::Vec;
    struct Mock{ctrl:u32,cfg:u32,ready:bool,switch:bool,writes:Vec<(u32,u32)>}
    impl Registers for Mock {
        type Error=();
        fn read(&mut self,a:u32)->Result<u32,()> {
            match a {CTRL=>Ok(self.ctrl),CFG=>Ok(self.cfg),_=>Err(())}
        }
        fn write(&mut self,a:u32,v:u32)->Result<(),()> {
            self.writes.push((a,v));
            match a {CTRL=>self.ctrl=v|if self.ready {2}else{0},
                CFG=>self.cfg=if self.switch {v & !12}else{v},_=>return Err(())}
            Ok(())
        }
    }
    fn mock()->Mock {Mock{ctrl:0x10000,cfg:0x1234_000a,ready:true,switch:true,writes:Vec::new()}}
    #[test]
    fn preserves_unrelated_clock_configuration() {
        let mut m=mock();assert_eq!(select_internal(&mut m,5),Ok(()));
        assert_eq!(m.writes,[(CTRL,0x10001),(CFG,0x1234_0008)]);
        assert_eq!(m.cfg,0x1234_0000);
    }
    #[test]
    fn oscillator_timeout_never_switches_source() {
        let mut m=mock();m.ready=false;
        assert_eq!(select_internal(&mut m,3),Err(ClockError::OscillatorTimeout));
        assert_eq!(m.writes.len(),1);
    }
    #[test]
    fn zero_budget_leaves_registers_unchanged() {
        let mut m=mock();
        let before=(m.ctrl,m.cfg);
        assert_eq!(select_internal(&mut m,0),Err(ClockError::OscillatorTimeout));
        assert_eq!((m.ctrl,m.cfg),before);
        assert!(m.writes.is_empty());
    }
    #[test]
    fn oscillator_loss_after_switch_rejects_success() {
        struct Lost { inner: Mock }
        impl Registers for Lost {
            type Error=();
            fn read(&mut self,a:u32)->Result<u32,()> {self.inner.read(a)}
            fn write(&mut self,a:u32,v:u32)->Result<(),()> {
                self.inner.write(a,v)?;
                if a==CFG {self.inner.ctrl &= !2;}
                Ok(())
            }
        }
        let mut m=Lost{inner:mock()};
        assert_eq!(select_internal(&mut m,5),Err(ClockError::OscillatorTimeout));
    }
    #[test]
    fn switch_timeout_is_bounded() {
        let mut m=mock();m.switch=false;
        assert_eq!(select_internal(&mut m,3),Err(ClockError::SwitchTimeout));
        assert_eq!(m.writes.len(),2);
    }
}
