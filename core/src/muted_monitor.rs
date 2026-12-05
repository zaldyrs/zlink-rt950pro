//! Finite muted diagnostic sampling, intentionally separate from live audio.
use crate::{rx_plan::{Plan,Path,RxMode},rx_controller::{Sample,Level},rx_protocol::bk_rssi_half_dbm};
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Error{Unsupported,Driver,InvalidResponse}
pub trait MutedProbe{
    fn bk(&mut self,hz:u32)->u32;
    fn si(&mut self,hz:u32,am:bool)->u32;
}
pub fn measure(p:Plan,probe:&mut impl MutedProbe)->Result<Sample,Error>{
    let hz=p.frequency().get();
    match (p.path(),p.mode()){
        (Path::BkVhf|Path::BkUhf,RxMode::Nfm)=>{
            let raw=probe.bk(hz);
            if raw&(1<<31)!=0{return Err(Error::Driver);}
            if raw>u16::MAX as u32{return Err(Error::InvalidResponse);}
            Ok(Sample{level:Level::BkHalfDbm(bk_rssi_half_dbm(raw as u16)),snr_db:None,valid:true})
        }
        (Path::SiHf,RxMode::Am)|(Path::SiBroadcast,RxMode::Wfm)=>{
            let raw=probe.si(hz,p.mode()==RxMode::Am);
            if raw&(1<<31)!=0{return Err(Error::Driver);}
            if raw&!0x1ffff!=0{return Err(Error::InvalidResponse);}
            Ok(Sample{level:Level::SiDbuv(raw as u8),snr_db:Some((raw>>8) as u8),valid:raw&(1<<16)!=0})
        }
        _=>Err(Error::Unsupported)
    }
}
#[cfg(test)]
mod tests{
    use super::*;use crate::{FrequencyHz,rx_plan::plan};
    struct Fake{calls:u8,raw:u32}
    impl MutedProbe for Fake{
        fn bk(&mut self,_:u32)->u32{self.calls+=1;self.raw}
        fn si(&mut self,_:u32,_:bool)->u32{self.calls+=1;self.raw}
    }
    fn p(hz:u32,m:RxMode)->Plan{plan(FrequencyHz::new(hz).unwrap(),m,false).unwrap()}
    #[test]fn decodes_units_and_rejects_unsupported_paths(){
        let mut f=Fake{calls:0,raw:100};
        assert_eq!(measure(p(145_500_000,RxMode::Nfm),&mut f).unwrap().level,Level::BkHalfDbm(-220));
        assert_eq!(measure(p(27_000_000,RxMode::Nfm),&mut f),Err(Error::Unsupported));
        assert_eq!(f.calls,1);
        f.raw=50|(20<<8)|(1<<16);
        assert_eq!(measure(p(99_500_000,RxMode::Wfm),&mut f),Ok(Sample{level:Level::SiDbuv(50),snr_db:Some(20),valid:true}));
        f.raw=1<<31;
        assert_eq!(measure(p(433_500_000,RxMode::Nfm),&mut f),Err(Error::Driver));
        f.raw=1<<17;
        assert_eq!(measure(p(15_570_000,RxMode::Am),&mut f),Err(Error::InvalidResponse));
    }
}
