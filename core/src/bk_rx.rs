//! BK4829 receive-control subset. Mock bus only; no board startup wiring.
//! Register facts are documented in the pinned hardware reference.
//! Full cold-start AGC, filter and calibration setup is NOT implemented.
use crate::{rx_plan::{Plan,Receiver,RxMode},rx_protocol::{bk_tune,bk_rssi_half_dbm}};
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Chip{Zero,One}
pub trait Bus{
    type Error;
    fn read(&mut self,chip:Chip,reg:u8)->Result<u16,Self::Error>;
    fn write(&mut self,chip:Chip,reg:u8,value:u16)->Result<(),Self::Error>;
    fn delay_us(&mut self,us:u32);
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Error<E>{Bus(E),Identity,WrongPath,UnsupportedMode,NotPrepared,Readback,Fault}
pub struct Bk<B>{bus:B,chip:Chip,prepared:bool,active:bool,fault:bool}
impl<B:Bus>Bk<B>{
    pub fn new(bus:B,chip:Chip)->Self{Self{bus,chip,prepared:false,active:false,fault:false}}
    fn write(&mut self,reg:u8,value:u16)->Result<(),Error<B::Error>>{
        self.bus.write(self.chip,reg,value).map_err(Error::Bus)
    }
    fn read(&mut self,reg:u8)->Result<u16,Error<B::Error>>{
        self.bus.read(self.chip,reg).map_err(Error::Bus)
    }
    fn fail<T>(&mut self,e:Error<B::Error>)->Result<T,Error<B::Error>>{
        self.active=false;self.prepared=false;self.fault=true;
        let _=self.write(0x30,0);
        Err(e)
    }
    /// Probe identity and force power register off. Caller must establish
    /// external PA/path inhibit first. Does not reset the chip.
    pub fn probe_idle(&mut self)->Result<(),Error<B::Error>>{
        if self.fault{return Err(Error::Fault);}
        let result=(||{
            if self.read(0x00)?!=0x4829{return Err(Error::Identity);}
            self.write(0x30,0)?;
            if self.read(0x30)?!=0{return Err(Error::Readback);}
            Ok(())
        })();
        match result{Ok(())=>{self.active=false;self.prepared=true;Ok(())},Err(e)=>self.fail(e)}
    }
    /// NFM candidate on an independently initialized chip; the caller's
    /// assertion represents test-fixture evidence, not hardware proof.
    /// No generic register write is exposed by this driver.
    pub fn tune_nfm(&mut self,p:Plan,initialization_reviewed:bool)->Result<(),Error<B::Error>>{
        if self.fault{return Err(Error::Fault);}
        if !self.prepared||!initialization_reviewed{return Err(Error::NotPrepared);}
        if p.mode()!=RxMode::Nfm{return Err(Error::UnsupportedMode);}
        let t=bk_tune(p).ok_or(Error::WrongPath)?;
        if !matches!((self.chip,t.receiver),(Chip::Zero,Receiver::Bk0)|(Chip::One,Receiver::Bk1)){
            return Err(Error::WrongPath);
        }
        let result=(||{
            self.write(0x30,0)?;
            self.write(0x37,0x9f1f)?;
            let demod=self.read(0x31)? & !1;
            self.write(0x31,demod)?;
            self.write(0x38,t.low)?;
            self.write(0x39,t.high)?;
            if self.read(0x38)?!=t.low||self.read(0x39)?!=t.high{return Err(Error::Readback);}
            self.write(0x30,0x0200)?;
            self.bus.delay_us(50);
            self.write(0x30,0xbff1)?;
            if self.read(0x30)?!=0xbff1{return Err(Error::Readback);}
            Ok(())
        })();
        match result{Ok(())=>{self.active=true;Ok(())},Err(e)=>self.fail(e)}
    }
    /// Register readback is not PLL lock; caller must enforce settling and
    /// validate the RF path before interpreting the uncalibrated RSSI.
    pub fn rssi(&mut self)->Result<i16,Error<B::Error>>{
        if self.fault{return Err(Error::Fault);}
        if !self.active{return Err(Error::NotPrepared);}
        match self.read(0x67){Ok(w)=>Ok(bk_rssi_half_dbm(w)),Err(e)=>self.fail(e)}
    }
    pub fn stop(&mut self)->Result<(),Error<B::Error>>{
        self.active=false;
        match self.write(0x30,0){Ok(())=>Ok(()),Err(e)=>self.fail(e)}
    }
}
#[cfg(test)]
mod tests{
    extern crate std;
    use super::*;use std::{vec::Vec,collections::BTreeMap};
    use crate::{FrequencyHz,rx_plan::plan};
    struct Mock{reg:BTreeMap<u8,u16>,writes:Vec<(u8,u16)>,delays:Vec<u32>,fail:Option<u8>}
    impl Mock{fn new()->Self{Self{reg:BTreeMap::from([(0,0x4829),(0x67,100)]),writes:Vec::new(),delays:Vec::new(),fail:None}}}
    impl Bus for Mock{
        type Error=();
        fn read(&mut self,_:Chip,r:u8)->Result<u16,()>{Ok(*self.reg.get(&r).unwrap_or(&0))}
        fn write(&mut self,_:Chip,r:u8,v:u16)->Result<(),()>{if self.fail==Some(r){return Err(());}self.writes.push((r,v));self.reg.insert(r,v);Ok(())}
        fn delay_us(&mut self,n:u32){self.delays.push(n);}
    }
    fn p(hz:u32,m:RxMode)->Plan{plan(FrequencyHz::new(hz).unwrap(),m,false).unwrap()}
    #[test]fn receive_subset_order_and_stop(){
        let mut b=Bk::new(Mock::new(),Chip::Zero);b.probe_idle().unwrap();
        b.tune_nfm(p(145_500_000,RxMode::Nfm),true).unwrap();
        assert_eq!(b.bus.delays,[50]);assert_eq!(b.rssi(),Ok(-220));
        assert_eq!(b.bus.writes.iter().filter(|(r,_)|*r==0x30).map(|(_,v)|*v).collect::<Vec<_>>(),[0,0,0x0200,0xbff1]);
        b.stop().unwrap();assert_eq!(b.rssi(),Err(Error::NotPrepared));
    }
    #[test]fn reject_wrong_path_or_unreviewed_initialization(){
        let mut b=Bk::new(Mock::new(),Chip::Zero);b.probe_idle().unwrap();
        assert_eq!(b.tune_nfm(p(145_500_000,RxMode::Nfm),false),Err(Error::NotPrepared));
        assert_eq!(b.tune_nfm(p(433_500_000,RxMode::Nfm),true),Err(Error::WrongPath));
        assert_eq!(b.tune_nfm(p(118_000_000,RxMode::Am),true),Err(Error::UnsupportedMode));
        assert_eq!(b.bus.writes,[(0x30,0)]);
    }
    #[test]fn bus_error_latches_and_attempts_power_off(){
        let mut b=Bk::new(Mock::new(),Chip::One);b.probe_idle().unwrap();b.bus.fail=Some(0x38);
        assert_eq!(b.tune_nfm(p(433_500_000,RxMode::Nfm),true),Err(Error::Bus(())));
        assert_eq!(b.bus.writes.last(),Some(&(0x30,0)));assert_eq!(b.probe_idle(),Err(Error::Fault));
    }
}
