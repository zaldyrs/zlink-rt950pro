//! Sequential multi-profile watch. One receiver/audio owner at a time.
//! No claim of simultaneous reception on shared analog routing.
use crate::{ProfileId,rx_audio::Decision};
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Error{Timing,Clock,UnexpectedProfile}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct Config{pub dwell_ms:u64,pub hold_ms:u64}
pub struct Watch{cfg:Config,active:ProfileId,since:u64,last:u64,heard:Option<u64>}
impl Watch{
    pub fn new(cfg:Config,active:ProfileId,now:u64)->Result<Self,Error>{
        if cfg.dwell_ms==0||cfg.hold_ms==0{return Err(Error::Timing);}
        Ok(Self{cfg,active,since:now,last:now,heard:None})
    }
    pub fn validate(&self,active:ProfileId,now:u64)->Result<(),Error>{
        if now<self.last{return Err(Error::Clock);}
        if active!=self.active{return Err(Error::UnexpectedProfile);}
        Ok(())
    }
    pub fn update(&mut self,active:ProfileId,now:u64,d:Decision)->Result<Option<ProfileId>,Error>{
        self.validate(active,now)?;
        self.last=now;
        // Hold a channel with open squelch even if volume is zero.
        if d.squelch_open{self.heard=Some(now);return Ok(None);}
        if now-self.since<self.cfg.dwell_ms||self.heard.is_some_and(|t|now-t<self.cfg.hold_ms){return Ok(None);}
        Ok(Some(match self.active{ProfileId::A=>ProfileId::B,ProfileId::B=>ProfileId::C,ProfileId::C=>ProfileId::A}))
    }
    /// Only acknowledge a switch after hardware tune succeeds.
    pub fn switched(&mut self,id:ProfileId,now:u64)->Result<(),Error>{
        if now<self.last{return Err(Error::Clock);}
        self.active=id;self.since=now;self.last=now;self.heard=None;Ok(())
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn d(open:bool)->Decision{Decision{squelch_open:open,volume:0}}
    #[test]fn round_robin_hold_and_wrap(){
        let mut w=Watch::new(Config{dwell_ms:100,hold_ms:300},ProfileId::A,0).unwrap();
        assert_eq!(w.update(ProfileId::A,99,d(false)),Ok(None));
        assert_eq!(w.update(ProfileId::A,100,d(false)),Ok(Some(ProfileId::B)));
        w.switched(ProfileId::B,100).unwrap();
        assert_eq!(w.update(ProfileId::B,200,d(true)),Ok(None));
        assert_eq!(w.update(ProfileId::B,499,d(false)),Ok(None));
        assert_eq!(w.update(ProfileId::B,500,d(false)),Ok(Some(ProfileId::C)));
        w.switched(ProfileId::C,500).unwrap();
        assert_eq!(w.update(ProfileId::C,600,d(false)),Ok(Some(ProfileId::A)));
        assert_eq!(w.update(ProfileId::C,599,d(false)),Err(Error::Clock));
    }
}
