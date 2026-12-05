//! Independent RX application coordinator, using an abstract backend.
//! No physical board binding, persistent writes or TX capability.
use crate::{ProfileId, TransmitInhibited, rx_profiles::{Profiles,RxProfile},
    rx_plan::Receiver, rx_audio::{Config,Decision,Gate,Thresholds},
    rx_session::{Backend,Session}};
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Error<E>{Profile(crate::rx_profiles::Error),Session(crate::rx_session::Error<E>),Config}
pub struct App<B>{profiles:Profiles,session:Session<B>,bk:Config,si:Config,active:Option<ProfileId>}
impl<B:Backend> App<B>{
    pub fn new(profiles:Profiles,backend:B,bk:Config,si:Config)->Result<Self,Error<B::Error>>{
        if !matches!(bk.thresholds,Thresholds::Bk{..})||!matches!(si.thresholds,Thresholds::Si{..})
            ||Gate::new(bk,0).is_err()||Gate::new(si,0).is_err(){return Err(Error::Config);}
        Ok(Self{profiles,session:Session::new(backend),bk,si,active:None})
    }
    pub fn active(&self)->Option<ProfileId>{self.active}
    pub fn profile(&self,id:ProfileId)->RxProfile{self.profiles.get(id)}
    pub fn select(&mut self,id:ProfileId)->Result<(),Error<B::Error>>{
        let plan=self.profiles.plan_for(id).map_err(Error::Profile)?;
        let cfg=match plan.path().receiver(){Receiver::Si4732=>self.si,_=>self.bk};
        self.active=None;
        self.session.start(plan,cfg,self.profiles.get(id).volume).map_err(Error::Session)?;
        self.profiles.select(id).map_err(Error::Profile)?;
        self.active=Some(id);
        Ok(())
    }
    pub fn tick(&mut self,now:u64)->Result<Decision,Error<B::Error>>{
        match self.session.tick(now){
            Ok(d)=>Ok(d),
            Err(e)=>{self.active=None;Err(Error::Session(e))}
        }
    }
    pub fn stop(&mut self)->Result<(),Error<B::Error>>{
        self.active=None;self.session.stop().map_err(Error::Session)
    }
    pub const fn request_transmit(&self)->Result<(),TransmitInhibited>{Err(TransmitInhibited)}
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::{FrequencyHz,rx_plan::{Plan,RxMode},rx_controller::{Sample,Level}};
    struct Fake{receiver:Option<Receiver>,amp:bool}
    impl Backend for Fake{
        type Error=();
        fn amp(&mut self,on:bool)->Result<(),()>{self.amp=on;Ok(())}
        fn source_mute(&mut self,_:bool)->Result<(),()>{Ok(())}
        fn volume(&mut self,_:u8)->Result<(),()>{Ok(())}
        fn stop_isolate(&mut self)->Result<(),()>{self.receiver=None;Ok(())}
        fn tune_muted(&mut self,p:Plan)->Result<(),()>{if self.amp{return Err(());}self.receiver=Some(p.path().receiver());Ok(())}
        fn sample(&mut self)->Result<Option<Sample>,()>{
            Ok(self.receiver.map(|r|match r{
                Receiver::Si4732=>Sample{level:Level::SiDbuv(50),snr_db:Some(20),valid:true},
                _=>Sample{level:Level::BkHalfDbm(-180),snr_db:None,valid:true}
            }))
        }
    }
    fn profile(hz:u32,mode:RxMode,volume:u8)->RxProfile{
        RxProfile{frequency:FrequencyHz::new(hz).unwrap(),mode,volume}
    }
    fn app()->App<Fake>{
        let profiles=Profiles::new([profile(145_500_000,RxMode::Nfm,40),profile(433_500_000,RxMode::Nfm,50),
            profile(99_500_000,RxMode::Wfm,60)],false).unwrap();
        let bk=Config{thresholds:Thresholds::Bk{open_half_dbm:-220,close_half_dbm:-230},open_ms:20,hang_ms:30,max_age_ms:100};
        let si=Config{thresholds:Thresholds::Si{open_dbuv:30,close_dbuv:25,min_snr:10},..bk};
        App::new(profiles,Fake{receiver:None,amp:false},bk,si).unwrap()
    }
    #[test]fn switches_three_receivers_and_keeps_tx_inhibited(){
        let mut a=app();
        for id in [ProfileId::A,ProfileId::B,ProfileId::C]{
            a.select(id).unwrap();assert_eq!(a.active(),Some(id));
            assert!(!a.tick(0).unwrap().audible());assert!(a.tick(20).unwrap().audible());
            assert_eq!(a.request_transmit(),Err(TransmitInhibited));
        }
        a.stop().unwrap();assert_eq!(a.active(),None);
    }
    #[test]fn fault_clears_active_profile_and_prevents_retune(){
        let mut a=app();a.select(ProfileId::A).unwrap();a.tick(20).unwrap();
        assert_eq!(a.tick(19),Err(Error::Session(crate::rx_session::Error::ClockReversed)));
        assert_eq!(a.active(),None);
        assert_eq!(a.select(ProfileId::C),Err(Error::Session(crate::rx_session::Error::Fault)));
    }
}
