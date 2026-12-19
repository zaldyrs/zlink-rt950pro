//! Conservative RX-only planning, independent of board and chip access.
//! Reference ranges are not proof of usable sensitivity or PLL lock.
//! No register writes, TX operation, PA control, or simultaneous paths.
use crate::{FrequencyHz,Mode,Profile};

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum RxMode { Nfm, Wfm, Am, Usb, Lsb, Cw }
impl From<Mode> for RxMode {
    fn from(m:Mode)->Self {match m {
        Mode::Fm=>Self::Nfm,Mode::Am=>Self::Am,Mode::Usb=>Self::Usb,
        Mode::Lsb=>Self::Lsb,Mode::Cw=>Self::Cw,
    }}
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Path { BkVhf, BkUhf, BkHf, SiBroadcast, SiHf }
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Receiver { Bk0,Bk1,Si4732 }
impl Path {
    pub const fn receiver(self)->Receiver {match self {
        Self::BkVhf=>Receiver::Bk0,Self::BkUhf|Self::BkHf=>Receiver::Bk1,
        Self::SiBroadcast|Self::SiHf=>Receiver::Si4732,
    }}
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct Plan {frequency:FrequencyHz,mode:RxMode,path:Path}
impl Plan {
    pub const fn frequency(self)->FrequencyHz {self.frequency}
    pub const fn mode(self)->RxMode {self.mode}
    pub const fn path(self)->Path {self.path}
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Error { UnsupportedFrequency,UnsupportedMode,PatchRequired,Unrepresentable }
/// Initial conservative BK range, not the wider upstream experimental range.
fn bk_path(hz:u32)->Option<Path>{
    if !((18_000_000..=580_000_000).contains(&hz)||(760_000_000..=1_160_000_000).contains(&hz)){return None;}
    Some(if hz<64_000_000 {Path::BkHf} else if hz<300_000_000 {Path::BkVhf} else {Path::BkUhf})
}
/// Prefer SI4732 for AM up to 30 MHz. SSB requires a separately verified
/// compatible patch (not supplied). CW and fine BFO tuning are deferred.
pub fn plan(frequency:FrequencyHz,mode:RxMode,ssb_patch_ready:bool)->Result<Plan,Error>{
    let hz=frequency.get();
    let (path,step)=match mode {
        RxMode::Wfm if (64_000_000..=108_000_000).contains(&hz)=>(Path::SiBroadcast,10_000),
        RxMode::Wfm=>return Err(Error::UnsupportedFrequency),
        RxMode::Usb|RxMode::Lsb=>{
            if !(149_000..=30_000_000).contains(&hz){return Err(Error::UnsupportedFrequency);}
            if !ssb_patch_ready{return Err(Error::PatchRequired);}
            (Path::SiHf,1_000)
        },
        RxMode::Cw=>return Err(Error::UnsupportedMode),
        RxMode::Am if (149_000..=30_000_000).contains(&hz)=>(Path::SiHf,1_000),
        RxMode::Nfm|RxMode::Am=>(bk_path(hz).ok_or(Error::UnsupportedFrequency)?,10),
    };
    if hz%step!=0{return Err(Error::Unrepresentable);}
    Ok(Plan{frequency,mode,path})
}
pub fn profile_plan(p:Profile,ssb_patch_ready:bool)->Result<Plan,Error>{
    plan(p.frequency,p.mode.into(),ssb_patch_ready)
}

#[cfg(test)]
mod tests{
    use super::*;
    fn f(hz:u32)->FrequencyHz{FrequencyHz::new(hz).unwrap()}
    #[test]
    fn reference_routes(){
        for (hz,m,path) in [(145_500_000,RxMode::Nfm,Path::BkVhf),(99_500_000,RxMode::Nfm,Path::BkVhf),
            (118_000_000,RxMode::Am,Path::BkVhf),
            (433_500_000,RxMode::Nfm,Path::BkUhf),(27_000_000,RxMode::Nfm,Path::BkHf),
            (15_570_000,RxMode::Am,Path::SiHf),(756_000,RxMode::Am,Path::SiHf),(99_500_000,RxMode::Wfm,Path::SiBroadcast)] {
            assert_eq!(plan(f(hz),m,false).unwrap().path(),path);
        }
    }
    #[test]
    fn rejects_gaps_and_extended_ranges(){
        for hz in [17_999_990,580_000_010,630_000_000,700_000_000,759_999_990,1_160_000_010]{
            assert_eq!(plan(f(hz),RxMode::Nfm,false),Err(Error::UnsupportedFrequency));
        }
        for hz in [18_000_000,580_000_000,760_000_000,1_160_000_000]{
            assert!(plan(f(hz),RxMode::Nfm,false).is_ok());
        }
    }
    #[test]
    fn precise_step_and_patch_gate(){
        assert_eq!(plan(f(7_100_000),RxMode::Lsb,false),Err(Error::PatchRequired));
        assert_eq!(plan(f(7_100_000),RxMode::Lsb,true).unwrap().path(),Path::SiHf);
        assert_eq!(plan(f(7_100_500),RxMode::Usb,true),Err(Error::Unrepresentable));
        assert_eq!(plan(f(7_100_000),RxMode::Cw,true),Err(Error::UnsupportedMode));
        assert_eq!(plan(f(99_500_001),RxMode::Wfm,false),Err(Error::Unrepresentable));
    }
}
