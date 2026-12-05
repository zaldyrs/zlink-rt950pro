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
pub struct Probe<P>{pins:P,align:rx_wire::Alignment,failed:bool}
impl<P:Pins> Probe<P>{
    pub fn new(pins:P)->Self{Self{pins,align:rx_wire::Alignment::default(),failed:false}}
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
    /// Only power-off and frequency staging while already powered off.
    /// No RX/TX enable or generic register writes. Verify every write.
    pub fn stage_idle(&mut self,chip:Chip,reg:u8,value:u16)->Result<(),Error<P::Error>>{
        if self.failed{return Err(Error::Cleanup);}
        if !matches!((reg,value),(0x30,0)|(0x38|0x39,_)){return Err(Error::Protocol(rx_wire::Error::Forbidden));}
        let frame=rx_wire::bk_rx_write_frame(reg,value).map_err(Error::Protocol)?;
        self.align.read(chip,0).map_err(Error::Protocol)?;
        if reg!=0x30&&self.read(chip,0x30)?!=0{return Err(Error::Protocol(rx_wire::Error::Forbidden));}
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
        if self.read(chip,reg)?!=value{self.failed=true;return Err(Error::Protocol(rx_wire::Error::Forbidden));}
        Ok(())
    }
    pub fn identify(&mut self,chip:Chip)->Result<Align,Error<P::Error>>{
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
    #[derive(Default)]struct Fake{bits:Vec<bool>,at:usize,selected:Option<Chip>,driving:bool,address:Vec<bool>,fail:bool}
    impl Pins for Fake{
        type Error=();
        fn deselect_all(&mut self)->Result<(),()>{self.selected=None;Ok(())}
        fn select(&mut self,c:Chip)->Result<(),()>{assert!(self.selected.is_none());self.selected=Some(c);Ok(())}
        fn clock(&mut self,_:bool)->Result<(),()>{Ok(())}
        fn data_out(&mut self,b:bool)->Result<(),()>{self.driving=true;self.address.push(b);Ok(())}
        fn release_data(&mut self)->Result<(),()>{self.driving=false;Ok(())}
        fn data_in(&mut self)->Result<bool,()>{assert!(!self.driving);if self.fail{return Err(());}let b=self.bits[self.at];self.at+=1;Ok(b)}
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
    #[test]fn inconsistent_alignment_not_accepted(){
        let mut f=Fake::default();append(&mut f,0x4829);append(&mut f,0x4829<<1);
        let mut p=Probe::new(f);
        assert!(p.identify(Chip::One).is_err());assert!(p.read(Chip::One,0x67).is_err());
    }
}
