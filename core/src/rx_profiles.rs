//! Independent volatile A/B/C RX profiles, including WFM.
//! Separate from legacy UI profile schema. No persistence or TX.
use crate::{FrequencyHz,ProfileId,rx_plan::{self,Plan,RxMode}};
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct RxProfile{pub frequency:FrequencyHz,pub mode:RxMode,pub volume:u8}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Error{Volume,Route(rx_plan::Error)}
impl RxProfile{
    fn checked(self,patch:bool)->Result<Plan,Error>{
        if self.volume>100{return Err(Error::Volume);}
        rx_plan::plan(self.frequency,self.mode,patch).map_err(Error::Route)
    }
}
pub struct Profiles{items:[RxProfile;3],active:ProfileId,patch:bool}
fn idx(id:ProfileId)->usize{match id{ProfileId::A=>0,ProfileId::B=>1,ProfileId::C=>2}}
impl Profiles{
    pub fn new(items:[RxProfile;3],patch:bool)->Result<Self,Error>{
        for p in items{p.checked(patch)?;}
        Ok(Self{items,active:ProfileId::A,patch})
    }
    pub fn active(&self)->ProfileId{self.active}
    pub fn get(&self,id:ProfileId)->RxProfile{self.items[idx(id)]}
    pub fn validate(&self,p:RxProfile)->Result<Plan,Error>{p.checked(self.patch)}
    pub fn plan_for(&self,id:ProfileId)->Result<Plan,Error>{self.get(id).checked(self.patch)}
    pub fn select(&mut self,id:ProfileId)->Result<Plan,Error>{
        let p=self.get(id).checked(self.patch)?;self.active=id;Ok(p)
    }
    pub fn replace(&mut self,id:ProfileId,p:RxProfile)->Result<(),Error>{
        p.checked(self.patch)?;self.items[idx(id)]=p;Ok(())
    }
}
#[cfg(test)]
mod tests{
    use super::*;use crate::rx_plan::Receiver;
    fn p(hz:u32,mode:RxMode)->RxProfile{RxProfile{frequency:FrequencyHz::new(hz).unwrap(),mode,volume:50}}
    #[test]fn independent_profiles_and_wfm(){
        let a=p(145_500_000,RxMode::Nfm);let b=p(433_500_000,RxMode::Nfm);let c=p(99_500_000,RxMode::Wfm);
        let mut v=Profiles::new([a,b,c],false).unwrap();
        assert_eq!(v.select(ProfileId::C).unwrap().path().receiver(),Receiver::Si4732);
        v.replace(ProfileId::B,p(15_570_000,RxMode::Am)).unwrap();
        assert_eq!(v.get(ProfileId::A),a);assert_eq!(v.get(ProfileId::C),c);
        assert_eq!(v.active(),ProfileId::C);
    }
    #[test]fn rejected_edit_preserves_state(){
        let a=p(145_500_000,RxMode::Nfm);let mut v=Profiles::new([a;3],false).unwrap();
        assert!(v.replace(ProfileId::A,p(700_000_000,RxMode::Nfm)).is_err());
        assert!(v.replace(ProfileId::A,p(7_100_000,RxMode::Lsb)).is_err());
        assert_eq!(v.get(ProfileId::A),a);
    }
}
