//! Finite single-path frequency scan planner. No hardware or timing claims.
//! Reject any scan crossing a receiver/path boundary or off-grid frequency.
use crate::{FrequencyHz,rx_plan::{self,Plan,RxMode}};
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Error{InvalidRange,TooManyPoints,InvalidPoint,PathChange}
pub struct Scan{start:u32,step:u32,count:u32,index:u32,mode:RxMode,patch:bool}
impl Scan{
    pub fn new(start:u32,end:u32,step:u32,mode:RxMode,patch:bool)->Result<Self,Error>{
        if start==0||end<start||step==0||(end-start)%step!=0{return Err(Error::InvalidRange);}
        // Reject jumping over the unsupported BK gap even when no sampled point lands inside it.
        if start<=580_000_000 && end>=760_000_000{return Err(Error::InvalidPoint);}
        let count=(end-start)/step+1;
        if count>4096{return Err(Error::TooManyPoints);}
        let mut previous=None;
        for i in 0..count{
            let hz=start+i*step;
            let p=rx_plan::plan(FrequencyHz::new(hz).ok_or(Error::InvalidPoint)?,mode,patch).map_err(|_|Error::InvalidPoint)?;
            if previous.is_some_and(|v|v!=p.path()){return Err(Error::PathChange);}
            previous=Some(p.path());
        }
        Ok(Self{start,step,count,index:0,mode,patch})
    }
    pub fn remaining(&self)->u32{self.count-self.index}
    /// Stop at the final frequency. No wrap and no automatic relay changes.
    pub fn next_plan(&mut self)->Option<Plan>{
        if self.index>=self.count{return None;}
        let hz=self.start+self.index*self.step;
        self.index+=1;
        rx_plan::plan(FrequencyHz::new(hz)?,self.mode,self.patch).ok()
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn finite_grid(){
        let mut s=Scan::new(144_000_000,144_025_000,12_500,RxMode::Nfm,false).unwrap();
        assert_eq!(s.remaining(),3);
        for hz in [144_000_000,144_012_500,144_025_000]{assert_eq!(s.next_plan().unwrap().frequency().get(),hz);}
        assert!(s.next_plan().is_none());
    }
    #[test]fn reject_path_changes_gaps_and_invalid_steps(){
        assert!(matches!(Scan::new(299_990_000,300_010_000,10_000,RxMode::Nfm,false),Err(Error::PathChange)));
        assert!(matches!(Scan::new(580_000_000,760_000_000,90_000_000,RxMode::Nfm,false),Err(Error::InvalidPoint)));
        assert!(matches!(Scan::new(580_000_000,760_000_000,180_000_000,RxMode::Nfm,false),Err(Error::InvalidPoint)));
        assert!(matches!(Scan::new(144_000_000,144_000_001,1,RxMode::Nfm,false),Err(Error::InvalidPoint)));
        assert!(matches!(Scan::new(144_000_000,145_000_000,10,RxMode::Nfm,false),Err(Error::TooManyPoints)));
    }
}
