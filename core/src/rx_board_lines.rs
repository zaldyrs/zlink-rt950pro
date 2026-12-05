//! Pure reference receiver route mapping. No MMIO or PA/TX outputs.
//! Source: pinned RT-950 board.rs; SI path interpretation remains tentative.
use crate::rx_plan::Path;
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct Lines{pub vhf:bool,pub uhf:bool,pub hf:bool,pub relay:bool,pub si_a:bool,pub si_b:bool}
impl Lines{
    pub const fn isolated()->Self{Self{vhf:false,uhf:false,hf:false,relay:false,si_a:false,si_b:false}}
    /// Initial alpha defers BK HF and uses only one path at a time.
    pub fn for_path(path:Path)->Option<Self>{
        let mut v=Self::isolated();
        match path{
            Path::BkVhf=>{v.vhf=true;v.si_a=true;},
            Path::BkUhf=>{v.uhf=true;v.si_a=true;},
            Path::BkHf=>return None,
            Path::SiBroadcast=>{},
            Path::SiHf=>{v.si_a=true;v.si_b=true;},
        }
        Some(v)
    }
    pub fn prepare(path:Path)->Option<Self>{
        let mut v=Self::for_path(path)?;
        v.vhf=false;v.uhf=false;v.hf=false;
        Some(v)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn no_multiple_receive_selects(){
        for p in [Path::BkVhf,Path::BkUhf,Path::SiBroadcast,Path::SiHf]{
            let l=Lines::for_path(p).unwrap();
            assert!(u8::from(l.vhf)+u8::from(l.uhf)+u8::from(l.hf)<=1);
            let a=Lines::prepare(p).unwrap();assert!(!a.vhf&&!a.uhf&&!a.hf&&!a.relay);
        }
        assert_eq!(Lines::for_path(Path::BkHf),None);
    }
    #[test]fn reference_si_switch_states(){
        let fm=Lines::for_path(Path::SiBroadcast).unwrap();assert!(!fm.si_a&&!fm.si_b);
        let am=Lines::for_path(Path::SiHf).unwrap();assert!(am.si_a&&am.si_b);
        let bk=Lines::for_path(Path::BkVhf).unwrap();assert!(bk.si_a&&!bk.si_b);
    }
}
