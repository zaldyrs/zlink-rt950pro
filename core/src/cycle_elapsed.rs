//! Offline cycle-to-millisecond accounting, no clock or watchdog control.
//! Correctness requires an independently verified *exact* frequency, a running
//! counter and an independent guarantee that fewer than one complete counter
//! wrap occurs between samples. A modular counter cannot detect missing wraps.
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Error{Frequency,GapLimit,Stalled,Gap,Overflow,Fault}
pub struct CycleElapsed{hz:u32,max_gap:u32,last:u32,remainder:u64,ms:u64,fault:bool}
impl CycleElapsed{
    pub fn new(hz:u32,max_gap:u32,first:u32)->Result<Self,Error>{
        if !(1_000_000..=240_000_000).contains(&hz){return Err(Error::Frequency);}
        if max_gap==0||max_gap>u32::MAX/2{return Err(Error::GapLimit);}
        Ok(Self{hz,max_gap,last:first,remainder:0,ms:0,fault:false})
    }
    /// Consume one strictly advancing observation, including a single wrap.
    /// A gap/stall latches a fault; no elapsed time is supplied on failure.
    pub fn sample(&mut self,now:u32)->Result<u64,Error>{
        if self.fault{return Err(Error::Fault);}
        let delta=now.wrapping_sub(self.last);
        let error=if delta==0{Some(Error::Stalled)}else if delta>self.max_gap{Some(Error::Gap)}else{None};
        if let Some(e)=error{self.fault=true;return Err(e);}
        let numerator=self.remainder+u64::from(delta)*1_000;
        let Some(ms)=self.ms.checked_add(numerator/u64::from(self.hz))else{self.fault=true;return Err(Error::Overflow);};
        self.ms=ms;self.remainder=numerator%u64::from(self.hz);self.last=now;Ok(ms)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn accumulates_fractional_cycles_without_drift(){
        let mut c=CycleElapsed::new(8_000_000,1_000_000,0).unwrap();
        assert_eq!(c.sample(4_000),Ok(0));assert_eq!(c.sample(8_000),Ok(1));
        assert_eq!(c.sample(12_000),Ok(1));assert_eq!(c.sample(16_000),Ok(2));
    }
    #[test]fn one_wrap_is_handled_and_gap_is_bounded(){
        let mut c=CycleElapsed::new(1_000_000,5_000,u32::MAX-999).unwrap();
        assert_eq!(c.sample(0),Ok(1));assert_eq!(c.sample(2_000),Ok(3));
        assert_eq!(c.sample(8_000),Err(Error::Gap));assert_eq!(c.sample(8_001),Err(Error::Fault));
    }
    #[test]fn stalls_and_invalid_configuration_fail_closed(){
        assert!(matches!(CycleElapsed::new(0,1,0),Err(Error::Frequency)));
        assert!(matches!(CycleElapsed::new(8_000_000,0,0),Err(Error::GapLimit)));
        assert!(matches!(CycleElapsed::new(8_000_000,u32::MAX,0),Err(Error::GapLimit)));
        let mut c=CycleElapsed::new(8_000_000,100,123).unwrap();
        assert_eq!(c.sample(123),Err(Error::Stalled));assert_eq!(c.sample(124),Err(Error::Fault));
    }
    #[test]fn overflow_latches_without_returning_time(){
        let mut c=CycleElapsed::new(1_000_000,5_000,0).unwrap();c.ms=u64::MAX;
        assert_eq!(c.sample(1_000),Err(Error::Overflow));assert_eq!(c.sample(2_000),Err(Error::Fault));
    }
}
