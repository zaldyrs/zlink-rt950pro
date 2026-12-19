//! BK4829 read probe and restricted idle-only write transaction.
//! Transport owns both selects; SDA must be released before read turnaround.
use crate::{bk_rx::Chip,rx_wire::{self,Align}};
pub trait Pins {
    type Error;
    fn deselect_all(&mut self)->Result<(),Self::Error>;
    fn select(&mut self,chip:Chip)->Result<(),Self::Error>;
    fn clock(&mut self,high:bool)->Result<(),Self::Error>;
    fn data_out(&mut self,high:bool)->Result<(),Self::Error>;
    fn release_data(&mut self)->Result<(),Self::Error>;
    fn data_in(&mut self)->Result<bool,Self::Error>;
    fn delay_half(&mut self);
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Error<E>{Pin(E),Protocol(rx_wire::Error),Cleanup}
pub struct Probe<P>{pins:P,align:rx_wire::Alignment,failed:bool,active:Option<Chip>}
impl<P:Pins> Probe<P>{
    pub fn new(pins:P)->Self{Self{pins,align:rx_wire::Alignment::default(),failed:false,active:None}}
    fn samples(&mut self,chip:Chip,address:u8)->Result<u32,Error<P::Error>>{
        if self.failed{return Err(Error::Cleanup);}
        let r=(||{
            self.pins.deselect_all()?;
            self.pins.clock(false)?;
            self.pins.select(chip)?;
            self.pins.delay_half();
            for i in (0..8).rev(){
                self.pins.clock(false)?;
                self.pins.data_out(address&(1<<i)!=0)?;
                self.pins.delay_half();
                self.pins.clock(true)?;
                self.pins.delay_half();
            }
            self.pins.release_data()?;
            self.pins.delay_half();
            let mut bits=u32::from(self.pins.data_in()?);
            for n in 0..16{
                self.pins.clock(false)?;
                self.pins.delay_half();
                if n==0{self.pins.delay_half();}
                bits=(bits<<1)|u32::from(self.pins.data_in()?);
                if n<15{self.pins.clock(true)?;self.pins.delay_half();}
            }
            Ok(bits)
        })();
        // Attempt all cleanup operations even if a preceding operation failed.
        let a=self.pins.deselect_all();
        let b=self.pins.clock(false);
        let c=self.pins.release_data();
        if a.is_err()||b.is_err()||c.is_err(){self.failed=true;return Err(Error::Cleanup);}
        r.map_err(Error::Pin)
    }
    /// Only power-off and allowlisted RX preparation while already powered off.
    /// No RX/TX enable or generic register writes. Verify every write.
    pub fn stage_idle(&mut self,chip:Chip,reg:u8,value:u16)->Result<(),Error<P::Error>>{
        if self.failed{return Err(Error::Cleanup);}
        if self.active.is_some(){return Err(Error::Protocol(rx_wire::Error::Forbidden));}
        if !matches!((reg,value),(0x30,0)|(0x10..=0x14|0x2a|0x2b|0x37|0x38|0x39|0x42|0x43|0x47,_)){return Err(Error::Protocol(rx_wire::Error::Forbidden));}
        let frame=rx_wire::bk_rx_write_frame(reg,value).map_err(Error::Protocol)?;
        self.align.read(chip,0).map_err(Error::Protocol)?;
        if reg!=0x30&&self.read(chip,0x30)?!=0{return Err(Error::Protocol(rx_wire::Error::Forbidden));}
        self.write_frame(chip,frame,reg,value)
    }
    fn write_frame(&mut self,chip:Chip,frame:[u8;3],reg:u8,value:u16)->Result<(),Error<P::Error>>{
        if self.failed{return Err(Error::Cleanup);}
        let result=(||{
            self.pins.deselect_all()?;self.pins.clock(false)?;
            self.pins.select(chip)?;self.pins.delay_half();
            for byte in frame{
                for i in (0..8).rev(){
                    self.pins.clock(false)?;self.pins.data_out(byte&(1<<i)!=0)?;
                    self.pins.delay_half();self.pins.clock(true)?;self.pins.delay_half();
                }
            }
            self.pins.clock(false)?;Ok(())
        })();
        let a=self.pins.deselect_all();let b=self.pins.clock(false);let c=self.pins.release_data();
        if a.is_err()||b.is_err()||c.is_err(){self.failed=true;return Err(Error::Cleanup);}
        if let Err(e)=result{self.failed=true;return Err(Error::Pin(e));}
        match self.read(chip,reg){Ok(v) if v==value=>{},Ok(_)=>{self.failed=true;return Err(Error::Protocol(rx_wire::Error::Forbidden));},Err(e)=>{self.failed=true;return Err(e);}}
        Ok(())
    }
    /// Reference NFM preparation subset; not a complete cold-start profile.
    /// Refuse inherited AM mode or unreviewed shared function bits: this
    /// exercise requires REG31==0, and never writes REG31.
    pub fn prepare_muted_nfm(&mut self,chip:Chip,low:u16,high:u16)->Result<(),Error<P::Error>>{
        self.stage_idle(chip,0x30,0)?;
        if self.read(chip,0x31)?!=0{return Err(Error::Protocol(rx_wire::Error::Forbidden));}
        for (r,v) in [(0x37,0x9f1f),(0x10,0x0318),(0x11,0x033a),(0x12,0x03db),
            (0x13,0x03df),(0x14,0x0210),(0x42,0x6b5a),(0x2a,0x7400),
            (0x2b,0),(0x43,0x4008),(0x47,0x6042),(0x38,low),(0x39,high)] {
            self.stage_idle(chip,r,v)?;
        }
        Ok(())
    }
    /// Stop both chips independently. Never skip the second chip because
    /// identification or shutdown of the first failed.
    pub fn stop_both(&mut self)->Result<(),Error<P::Error>>{
        let a=self.identify(Chip::Zero).and_then(|_|self.stage_idle(Chip::Zero,0x30,0));
        let b=self.identify(Chip::One).and_then(|_|self.stage_idle(Chip::One,0x30,0));
        a.and(b)
    }
    /// Begin a muted RX session on the exclusively owned shared bus.
    /// The caller must first inhibit TX, disable audio and isolate the other
    /// paths. Readback verifies register writes, not PLL lock or reception.
    pub fn begin_muted_nfm(&mut self,chip:Chip,low:u16,high:u16)->Result<(),Error<P::Error>>{
        if self.active.is_some()||self.failed{return Err(Error::Protocol(rx_wire::Error::Forbidden));}
        let result=(||{
            self.prepare_muted_nfm(chip,low,high)?;
            for v in [0x0200,0xbff1] {
                let frame=rx_wire::bk_rx_write_frame(0x30,v).map_err(Error::Protocol)?;
                self.write_frame(chip,frame,0x30,v)?;
                for _ in 0..10{self.pins.delay_half();}
            }
            Ok(())
        })();
        if let Err(e)=result{
            let stop=self.stage_idle(chip,0x30,0);
            self.failed=true;
            return match stop{Ok(())=>Err(e),Err(_)=>Err(Error::Cleanup)};
        }
        self.active=Some(chip);Ok(())
    }
    /// Check the active RX configuration and the other chip's off register.
    /// Readback only, not PLL lock, calibrated gain, or electrical isolation.
    /// Caller must perform board shutdown on any error.
    pub fn verify_muted_nfm(&mut self,low:u16,high:u16)->Result<(),Error<P::Error>>{
        let Some(chip)=self.active else{return Err(Error::Protocol(rx_wire::Error::Forbidden));};
        let other=match chip{Chip::Zero=>Chip::One,Chip::One=>Chip::Zero};
        for (c,r,expected) in [(chip,0x30,0xbff1),(chip,0x31,0),(chip,0x38,low),(chip,0x39,high),(chip,0x47,0x6042),(other,0x30,0)]{
            if self.read(c,r)?!=expected{return Err(Error::Protocol(rx_wire::Error::Forbidden));}
        }
        Ok(())
    }
    /// Change only AF gain on a verified muted RX session. The caller must
    /// keep external amplifiers disabled and isolate on all failures.
    /// Readback is not an acoustic measurement; minimum gain is not mute.
    pub fn bench_gain_muted(&mut self,low:u16,high:u16,percent:u8)->Result<(),Error<P::Error>>{
        let frame=rx_wire::bk_muted_gain_frame(percent).map_err(Error::Protocol)?;
        let Some(chip)=self.active else{return Err(Error::Protocol(rx_wire::Error::Forbidden));};
        self.verify_muted_nfm(low,high)?;
        self.write_frame(chip,frame,0x48,u16::from_be_bytes([frame[1],frame[2]]))
    }
    /// Read one sample without retuning. Delay is uncalibrated; no lock claim.
    /// On error attempt shutdown; board-level isolation is still mandatory.
    pub fn poll_muted_nfm(&mut self)->Result<u16,Error<P::Error>>{
        let Some(chip)=self.active else{return Err(Error::Protocol(rx_wire::Error::Forbidden));};
        for _ in 0..2000{self.pins.delay_half();}
        match self.read(chip,0x67){
            Ok(v)=>Ok(v),
            Err(e)=>{
                let stop=self.end_muted_nfm();
                self.failed=true;
                match stop{Ok(())=>Err(e),Err(_)=>Err(Error::Cleanup)}
            },
        }
    }
    /// Always explicitly stop a session; software cannot guarantee shutdown
    /// if the bus or power fails. Independent board isolation is required.
    pub fn end_muted_nfm(&mut self)->Result<(),Error<P::Error>>{
        let Some(chip)=self.active.take() else{return Err(Error::Protocol(rx_wire::Error::Forbidden));};
        match self.stage_idle(chip,0x30,0){Ok(())=>Ok(()),Err(_)=>{self.failed=true;Err(Error::Cleanup)}}
    }
    /// Bounded diagnostic wrapper; never leaves a session running on success.
    pub fn monitor_muted_nfm(&mut self,chip:Chip,low:u16,high:u16,count:u8,
        mut report:impl FnMut(u16))->Result<(),Error<P::Error>>{
        if !(1..=16).contains(&count){return Err(Error::Protocol(rx_wire::Error::Forbidden));}
        self.begin_muted_nfm(chip,low,high)?;
        for _ in 0..count{report(self.poll_muted_nfm()?);}
        self.end_muted_nfm()
    }
    /// Single-sample compatibility wrapper. Report only after shutdown.
    pub fn sample_muted_nfm(&mut self,chip:Chip,low:u16,high:u16)->Result<u16,Error<P::Error>>{
        let mut value=0;
        self.monitor_muted_nfm(chip,low,high,1,|v|value=v)?;
        Ok(value)
    }
    pub fn identify(&mut self,chip:Chip)->Result<Align,Error<P::Error>>{
        if self.active.is_some(){return Err(Error::Protocol(rx_wire::Error::Forbidden));}
        // Clear any prior alignment even if the new wire transaction fails.
        let _=self.align.record(chip,0);
        let a=self.samples(chip,0x80)?;
        let b=self.samples(chip,0x80)?;
        let aa=rx_wire::detect_id(a).map_err(Error::Protocol)?;
        let bb=rx_wire::detect_id(b).map_err(Error::Protocol)?;
        if aa!=bb{return Err(Error::Protocol(rx_wire::Error::Identity));}
        self.align.record(chip,a).map_err(Error::Protocol)?;
        Ok(aa)
    }
    pub fn read(&mut self,chip:Chip,reg:u8)->Result<u16,Error<P::Error>>{
        let address=rx_wire::bk_read_address(reg).map_err(Error::Protocol)?;
        self.align.read(chip,0).map_err(Error::Protocol)?;
        let bits=self.samples(chip,address)?;
        self.align.read(chip,bits).map_err(Error::Protocol)
    }
}
#[cfg(test)]
mod tests{
    extern crate std;
    use super::*;use std::vec::Vec;
    #[derive(Default)]struct Fake{bits:Vec<bool>,at:usize,selected:Option<Chip>,driving:bool,address:Vec<bool>,fail:bool,fail_once:bool}
    impl Pins for Fake{
        type Error=();
        fn deselect_all(&mut self)->Result<(),()>{self.selected=None;Ok(())}
        fn select(&mut self,c:Chip)->Result<(),()>{assert!(self.selected.is_none());self.selected=Some(c);Ok(())}
        fn clock(&mut self,_:bool)->Result<(),()>{Ok(())}
        fn data_out(&mut self,b:bool)->Result<(),()>{self.driving=true;self.address.push(b);Ok(())}
        fn release_data(&mut self)->Result<(),()>{self.driving=false;Ok(())}
        fn data_in(&mut self)->Result<bool,()>{assert!(!self.driving);if self.fail{return Err(());}if self.fail_once{self.fail_once=false;return Err(());}let b=self.bits[self.at];self.at+=1;Ok(b)}
        fn delay_half(&mut self){}
    }
    fn append(f:&mut Fake,v:u32){for i in (0..17).rev(){f.bits.push(v&(1<<i)!=0);}}
    #[test]fn repeated_identity_and_read_only_address(){
        let mut f=Fake::default();append(&mut f,0x4829<<1);append(&mut f,0x4829<<1);append(&mut f,0x1234<<1);
        let mut p=Probe::new(f);
        assert_eq!(p.identify(Chip::Zero),Ok(Align::First16));
        assert_eq!(p.read(Chip::Zero,0x67),Ok(0x1234));
        assert!(p.pins.address.chunks(8).all(|a|a[0]));
        assert_eq!(p.pins.selected,None);assert!(!p.pins.driving);
    }
    #[test]fn rejects_unidentified_and_cleans_up_on_error(){
        let mut p=Probe::new(Fake{fail:true,..Fake::default()});
        assert!(p.read(Chip::One,0x67).is_err());
        assert!(p.pins.address.is_empty());
        assert_eq!(p.identify(Chip::One),Err(Error::Pin(())));
        assert_eq!(p.pins.selected,None);assert!(!p.pins.driving);
    }
    #[test]fn only_idle_staging_and_verified_readback(){
        let mut f=Fake::default();
        for word in [0x4829u32,0x4829,0,0,0x1234]{append(&mut f,word<<1);}
        let mut p=Probe::new(f);p.identify(Chip::Zero).unwrap();
        assert!(p.stage_idle(Chip::Zero,0x30,0xbff1).is_err());
        p.stage_idle(Chip::Zero,0x30,0).unwrap();
        p.stage_idle(Chip::Zero,0x38,0x1234).unwrap();
        assert_eq!(p.pins.selected,None);assert!(!p.pins.driving);
    }
    #[test]fn rejects_unknown_function_state_before_setup(){
        let mut f=Fake::default();
        for word in [0x4829u32,0x4829,0,1]{append(&mut f,word<<1);}
        let mut p=Probe::new(f);p.identify(Chip::Zero).unwrap();
        assert!(p.prepare_muted_nfm(Chip::Zero,1,2).is_err());
        assert_eq!(p.pins.selected,None);assert!(!p.pins.driving);
    }
    #[test]fn muted_rx_sequence_and_off_readback(){
        let mut f=Fake::default();
        for word in [0x4829u32,0x4829,0,0]{append(&mut f,word<<1);}
        for v in [0x9f1f,0x0318,0x033a,0x03db,0x03df,0x0210,0x6b5a,0x7400,0,0x4008,0x6042,0x1234,0x56]{
            append(&mut f,0);append(&mut f,v<<1);
        }
        for word in [0x0200u32,0xbff1,100,0]{append(&mut f,word<<1);}
        let mut p=Probe::new(f);p.identify(Chip::One).unwrap();
        assert_eq!(p.sample_muted_nfm(Chip::One,0x1234,0x56),Ok(100));
        assert_eq!(p.pins.selected,None);assert!(!p.pins.driving);
    }
    #[test]fn bounded_monitor_samples_without_reinitialization(){
        let mut f=Fake::default();
        for word in [0x4829u32,0x4829,0,0]{append(&mut f,word<<1);}
        for v in [0x9f1f,0x0318,0x033a,0x03db,0x03df,0x0210,0x6b5a,0x7400,0,0x4008,0x6042,0x1234,0x56]{
            append(&mut f,0);append(&mut f,v<<1);
        }
        for word in [0x0200u32,0xbff1,100,101,102,0]{append(&mut f,word<<1);}
        let mut p=Probe::new(f);p.identify(Chip::One).unwrap();
        let mut values=Vec::new();
        assert!(p.monitor_muted_nfm(Chip::One,0x1234,0x56,0,|_|{}).is_err());
        assert!(p.monitor_muted_nfm(Chip::One,0x1234,0x56,17,|_|{}).is_err());
        p.monitor_muted_nfm(Chip::One,0x1234,0x56,3,|v|values.push(v)).unwrap();
        assert_eq!(values,[100,101,102]);
        assert_eq!(p.pins.at,(4+26+6)*17);
        assert_eq!(p.pins.selected,None);assert!(!p.pins.driving);
    }
    #[test]fn persistent_session_rejects_reentry_and_stops_without_retuning(){
        let mut f=Fake::default();
        for word in [0x4829u32,0x4829,0,0]{append(&mut f,word<<1);}
        for v in [0x9f1f,0x0318,0x033a,0x03db,0x03df,0x0210,0x6b5a,0x7400,0,0x4008,0x6042,0x1234,0x56]{
            append(&mut f,0);append(&mut f,v<<1);
        }
        for word in [0x0200u32,0xbff1,100,101,102,0]{append(&mut f,word<<1);}
        let mut p=Probe::new(f);p.identify(Chip::One).unwrap();
        assert!(p.poll_muted_nfm().is_err());
        p.begin_muted_nfm(Chip::One,0x1234,0x56).unwrap();
        assert!(p.begin_muted_nfm(Chip::Zero,1,2).is_err());
        assert!(p.stage_idle(Chip::Zero,0x30,0).is_err());
        assert!(p.identify(Chip::Zero).is_err());
        assert_eq!([p.poll_muted_nfm().unwrap(),p.poll_muted_nfm().unwrap(),p.poll_muted_nfm().unwrap()],[100,101,102]);
        p.end_muted_nfm().unwrap();
        assert!(p.poll_muted_nfm().is_err());
        assert!(p.end_muted_nfm().is_err());
        assert_eq!(p.pins.at,(4+26+6)*17);
        assert_eq!(p.pins.selected,None);assert!(!p.pins.driving);
    }
    #[test]fn polling_error_attempts_shutdown_and_ends_session(){
        let mut f=Fake::default();
        for word in [0x4829u32,0x4829,0,0]{append(&mut f,word<<1);}
        for v in [0x9f1f,0x0318,0x033a,0x03db,0x03df,0x0210,0x6b5a,0x7400,0,0x4008,0x6042,0x1234,0x56]{
            append(&mut f,0);append(&mut f,v<<1);
        }
        for word in [0x0200u32,0xbff1,0]{append(&mut f,word<<1);}
        let mut p=Probe::new(f);p.identify(Chip::One).unwrap();
        p.begin_muted_nfm(Chip::One,0x1234,0x56).unwrap();
        p.pins.fail_once=true;
        assert_eq!(p.poll_muted_nfm(),Err(Error::Pin(())));
        assert_eq!(p.pins.at,(4+26+3)*17);
        assert!(p.poll_muted_nfm().is_err());
        assert!(p.begin_muted_nfm(Chip::One,0x1234,0x56).is_err());
        assert_eq!(p.pins.selected,None);assert!(!p.pins.driving);
    }
    #[test]fn polling_and_shutdown_failure_latches_cleanup_error(){
        let mut f=Fake::default();
        for word in [0x4829u32,0x4829,0,0]{append(&mut f,word<<1);}
        for v in [0x9f1f,0x0318,0x033a,0x03db,0x03df,0x0210,0x6b5a,0x7400,0,0x4008,0x6042,0x1234,0x56]{
            append(&mut f,0);append(&mut f,v<<1);
        }
        for word in [0x0200u32,0xbff1]{append(&mut f,word<<1);}
        let mut p=Probe::new(f);p.identify(Chip::One).unwrap();
        p.begin_muted_nfm(Chip::One,0x1234,0x56).unwrap();p.pins.fail=true;
        assert_eq!(p.poll_muted_nfm(),Err(Error::Cleanup));
        assert!(p.begin_muted_nfm(Chip::One,0x1234,0x56).is_err());
        assert_eq!(p.pins.selected,None);assert!(!p.pins.driving);
    }
    #[test]fn preparation_failure_still_attempts_power_off(){
        let mut f=Fake::default();
        // Identify, first off readback, rejected inherited mode, final off readback.
        for word in [0x4829u32,0x4829,0,1,0]{append(&mut f,word<<1);}
        let mut p=Probe::new(f);p.identify(Chip::Zero).unwrap();
        assert_eq!(p.sample_muted_nfm(Chip::Zero,1,2),Err(Error::Protocol(rx_wire::Error::Forbidden)));
        assert_eq!(p.pins.at,5*17);
        assert_eq!(p.pins.selected,None);assert!(!p.pins.driving);
    }
    #[test]fn stop_both_attempts_second_chip_after_first_identity_failure(){
        let mut f=Fake::default();
        for word in [0u32,0,0x4829,0x4829,0]{append(&mut f,word<<1);}
        let mut p=Probe::new(f);
        assert!(p.stop_both().is_err());
        assert_eq!(p.pins.at,5*17);
        assert_eq!(p.pins.selected,None);
        assert!(!p.pins.driving);
    }
    #[test]fn stop_both_verifies_each_power_register(){
        let mut f=Fake::default();
        for word in [0x4829u32,0x4829,0,0x4829,0x4829,0]{append(&mut f,word<<1);}
        let mut p=Probe::new(f);
        assert_eq!(p.stop_both(),Ok(()));
        assert_eq!(p.pins.at,6*17);
    }
    #[test]fn inconsistent_alignment_not_accepted(){
        let mut f=Fake::default();append(&mut f,0x4829);append(&mut f,0x4829<<1);
        let mut p=Probe::new(f);
        assert!(p.identify(Chip::One).is_err());assert!(p.read(Chip::One,0x67).is_err());
    }
}
