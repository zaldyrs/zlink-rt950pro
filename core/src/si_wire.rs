//! SI4732 open-drain wire transport with bounded SCL release.
//! No GPIO implementation in this core. Never actively drive either line high.
use crate::{rx_wire::{si_command_allowed,SI_ADDRESS_7BIT},si_rx};
pub trait Pins{
    type Error;
    fn scl_low(&mut self,low:bool)->Result<(),Self::Error>;
    fn sda_low(&mut self,low:bool)->Result<(),Self::Error>;
    fn scl_high(&mut self)->Result<bool,Self::Error>;
    fn sda_high(&mut self)->Result<bool,Self::Error>;
    fn reset_pulse(&mut self)->Result<(),Self::Error>;
    fn delay_half(&mut self);
    fn delay_ms(&mut self,ms:u32);
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Error<E>{Pin(E),StretchTimeout,Busy,Nack,Forbidden,Cleanup}
pub struct Wire<P>{pins:P}
impl<P:Pins> Wire<P>{
    pub fn new(pins:P)->Self{Self{pins}}
    fn scl(&mut self,low:bool)->Result<(),Error<P::Error>>{
        self.pins.scl_low(low).map_err(Error::Pin)?;
        if !low{
            for _ in 0..64{
                if self.pins.scl_high().map_err(Error::Pin)?{self.pins.delay_half();return Ok(());}
                self.pins.delay_half();
            }
            return Err(Error::StretchTimeout);
        }
        self.pins.delay_half();Ok(())
    }
    fn sda(&mut self,low:bool)->Result<(),Error<P::Error>>{
        self.pins.sda_low(low).map_err(Error::Pin)?;self.pins.delay_half();Ok(())
    }
    fn start(&mut self)->Result<(),Error<P::Error>>{
        self.sda(false)?;self.scl(false)?;
        if !self.pins.sda_high().map_err(Error::Pin)?{return Err(Error::Busy);}
        self.sda(true)?;self.scl(true)
    }
    fn stop(&mut self)->Result<(),Error<P::Error>>{
        self.scl(true)?;self.sda(true)?;self.scl(false)?;self.sda(false)
    }
    fn cleanup<T>(&mut self,r:Result<T,Error<P::Error>>)->Result<T,Error<P::Error>>{
        // Do not actively clock a bus whose idle check failed.
        let stop=if matches!(&r,Err(Error::Busy|Error::StretchTimeout)){Ok(())}else{self.stop()};
        let a=self.pins.sda_low(false);let b=self.pins.scl_low(false);
        if stop.is_err()||a.is_err()||b.is_err(){return Err(Error::Cleanup);}
        r
    }
    fn put(&mut self,v:u8)->Result<(),Error<P::Error>>{
        for i in (0..8).rev(){self.sda(v&(1<<i)==0)?;self.scl(false)?;self.scl(true)?;}
        self.sda(false)?;self.scl(false)?;
        let ack=!self.pins.sda_high().map_err(Error::Pin)?;
        self.scl(true)?;if ack{Ok(())}else{Err(Error::Nack)}
    }
    fn get(&mut self,ack:bool)->Result<u8,Error<P::Error>>{
        let mut v=0;self.sda(false)?;
        for _ in 0..8{self.scl(false)?;v=(v<<1)|u8::from(self.pins.sda_high().map_err(Error::Pin)?);self.scl(true)?;}
        self.sda(ack)?;self.scl(false)?;self.scl(true)?;self.sda(false)?;Ok(v)
    }
}
impl<P:Pins> si_rx::Bus for Wire<P>{
    type Error=Error<P::Error>;
    fn reset(&mut self)->Result<(),Self::Error>{self.pins.reset_pulse().map_err(Error::Pin)}
    fn write(&mut self,c:&[u8])->Result<(),Self::Error>{
        if !si_command_allowed(c){return Err(Error::Forbidden);}
        let r=(||{self.start()?;self.put(SI_ADDRESS_7BIT<<1)?;for &b in c{self.put(b)?;}Ok(())})();
        self.cleanup(r)
    }
    fn read(&mut self,r:&mut[u8])->Result<(),Self::Error>{
        if !matches!(r.len(),1|6|8|9){return Err(Error::Forbidden);}
        r.fill(0);
        let result=(||{self.start()?;self.put((SI_ADDRESS_7BIT<<1)|1)?;
            let n=r.len();for (i,b) in r.iter_mut().enumerate(){*b=self.get(i+1<n)?;}Ok(())})();
        let result=self.cleanup(result);if result.is_err(){r.fill(0);}result
    }
    fn delay_ms(&mut self,ms:u32){self.pins.delay_ms(ms);}
}
#[cfg(test)]
mod tests{
    extern crate std;
    use super::*;use crate::si_rx::Bus;
    use std::collections::VecDeque;
    #[derive(Default)]struct Fake{samples:VecDeque<bool>,stuck:bool,clocks:u32,low_scl:bool,low_sda:bool}
    impl Pins for Fake{
        type Error=();
        fn scl_low(&mut self,low:bool)->Result<(),()>{self.clocks+=1;self.low_scl=low;Ok(())}
        fn sda_low(&mut self,low:bool)->Result<(),()>{self.low_sda=low;Ok(())}
        fn scl_high(&mut self)->Result<bool,()>{Ok(!self.stuck&&!self.low_scl)}
        fn sda_high(&mut self)->Result<bool,()>{Ok(self.samples.pop_front().unwrap_or(true))}
        fn reset_pulse(&mut self)->Result<(),()>{Ok(())}
        fn delay_half(&mut self){}
        fn delay_ms(&mut self,_:u32){}
    }
    #[test]fn allowed_command_and_nack_cleanup(){
        let mut w=Wire::new(Fake{samples:VecDeque::from([true,false,false]),..Fake::default()});
        assert_eq!(w.write(&[0x10]),Ok(()));assert!(!w.pins.low_scl&&!w.pins.low_sda);
        let mut w=Wire::new(Fake::default());
        assert_eq!(w.write(&[0x10]),Err(Error::Nack));assert!(!w.pins.low_scl&&!w.pins.low_sda);
    }
    #[test]fn forbidden_has_no_bus_activity_and_stretch_is_bounded(){
        let mut w=Wire::new(Fake{stuck:true,..Fake::default()});
        assert_eq!(w.write(&[0x12,0,0,0,0,0]),Err(Error::Forbidden));assert_eq!(w.pins.clocks,0);
        assert_eq!(w.write(&[0x10]),Err(Error::StretchTimeout));assert!(w.pins.clocks<5);
        assert!(!w.pins.low_scl&&!w.pins.low_sda);
    }
    #[test]fn reads_status_and_releases_lines(){
        let mut w=Wire::new(Fake{samples:VecDeque::from([true,false,true,false,false,false,false,false,false,false]),..Fake::default()});
        let mut r=[0];assert_eq!(w.read(&mut r),Ok(()));assert_eq!(r,[0x80]);
        assert!(!w.pins.low_scl&&!w.pins.low_sda);
    }
}
