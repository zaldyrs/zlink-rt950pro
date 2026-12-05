//! Independent RX protocol encodings. No hardware transport or initialization.
//! BK register facts and SI command facts: pinned RT-950 reference drivers.
//! These commands do not imply the chip is initialized or safe to operate.
use crate::rx_plan::{Plan,Receiver,RxMode};
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct BkTune {pub receiver:Receiver,pub low:u16,pub high:u16}
pub fn bk_tune(p:Plan)->Option<BkTune>{
    let receiver=p.path().receiver();
    if receiver==Receiver::Si4732{return None;}
    let units=p.frequency().get()/10;
    Some(BkTune{receiver,low:units as u16,high:(units>>16) as u16})
}
/// RSSI in half-dBm integer units, upstream conversion (not calibrated).
pub fn bk_rssi_half_dbm(word:u16)->i16{(word&0x1ff) as i16-320}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct SiTune {bytes:[u8;6],len:u8}
impl SiTune {pub fn bytes(&self)->&[u8]{&self.bytes[..self.len as usize]}}
pub fn si_tune(p:Plan)->Option<SiTune>{
    if p.path().receiver()!=Receiver::Si4732{return None;}
    let (command,arg,unit,len)=match p.mode(){
        RxMode::Wfm=>(0x20,0,10_000,5),
        RxMode::Am=>(0x40,0,1_000,6),
        RxMode::Usb=>(0x40,0x80,1_000,6),
        RxMode::Lsb=>(0x40,0x40,1_000,6),
        _=>return None,
    };
    let [hi,lo]=((p.frequency().get()/unit) as u16).to_be_bytes();
    Some(SiTune{bytes:[command,arg,hi,lo,0,0],len})
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct SiQuality{pub valid:bool,pub rssi_dbuv:u8,pub snr_db:u8,pub stereo:Option<bool>}
/// Reject incomplete or error/not-ready responses; stereo is FM-only.
pub fn si_quality(response:&[u8],fm:bool)->Option<SiQuality>{
    if response.len()!=6||response[0]&0xc0!=0x80{return None;}
    Some(SiQuality{valid:response[2]&1!=0,rssi_dbuv:response[4],snr_db:response[5],
        stereo:fm.then_some(response[3]&0x80!=0)})
}
#[cfg(test)]
mod tests{
    use super::*;use crate::{FrequencyHz,rx_plan::plan};
    fn p(hz:u32,m:RxMode)->Plan{plan(FrequencyHz::new(hz).unwrap(),m,true).unwrap()}
    #[test]
    fn bk_frequency_words_and_signed_rssi(){
        let t=bk_tune(p(145_500_000,RxMode::Nfm)).unwrap();
        assert_eq!(t.receiver,Receiver::Bk0);
        assert_eq!(((t.high as u32)<<16)|t.low as u32,14_550_000);
        assert_eq!(bk_rssi_half_dbm(101),-219);
        assert_eq!(bk_rssi_half_dbm(0xffff),191);
    }
    #[test]
    fn si_fm_am_and_sideband_commands(){
        assert_eq!(si_tune(p(99_500_000,RxMode::Wfm)).unwrap().bytes(),[0x20,0,0x26,0xde,0]);
        assert_eq!(si_tune(p(7_100_000,RxMode::Lsb)).unwrap().bytes(),[0x40,0x40,0x1b,0xbc,0,0]);
        assert_eq!(si_tune(p(15_570_000,RxMode::Am)).unwrap().bytes(),[0x40,0,0x3c,0xd2,0,0]);
        assert!(si_tune(p(145_500_000,RxMode::Nfm)).is_none());
    }
    #[test]
    fn quality_units_separate_and_status_checked(){
        let b=[0x80,0,1,0x80,45,20];
        assert_eq!(si_quality(&b,true).unwrap().stereo,Some(true));
        assert_eq!(si_quality(&b,false).unwrap().stereo,None);
        assert_eq!(si_quality(&b[..5],true),None);
        assert_eq!(si_quality(&[0xc0,0,1,0,45,20],false),None);
    }
}
