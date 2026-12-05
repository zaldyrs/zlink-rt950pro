//! Independent RX application coordinator, using an abstract backend.
//! No physical board binding, persistent writes or TX capability.
use crate::{ProfileId, TransmitInhibited, rx_profiles::{Profiles,RxProfile},
    rx_plan::Receiver, rx_audio::{Config,Decision,Gate,Thresholds},
    rx_session::{Backend,Session}};
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Error<E>{Profile(crate::rx_profiles::Error),Session(crate::rx_session::Error<E>),Config,Input(crate::navigation::Error)}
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
    /// Dispatch one matrix sample through the configurable navigation map.
    /// Return true only when the communication view needs a selection update.
    /// Input failure stops reception; a failed stop is reported preferentially.
    pub fn keypad(&mut self,nav:&mut crate::navigation::Navigation,raw:Option<u16>)
        ->Result<bool,Error<B::Error>>{
        match nav.sample(raw){
            Ok(Some(id)) if self.active!=Some(id)=>{self.select(id)?;Ok(true)}
            Ok(_)=>Ok(false),
            Err(e)=>{self.stop()?;Err(Error::Input(e))}
        }
    }
    /// Change the active profile volume without losing its frequency or mode.
    /// Persist only in volatile profile state after the backend acknowledges.
    pub fn set_volume(&mut self,volume:u8)->Result<(),Error<B::Error>>{
        if volume>100{return Err(Error::Profile(crate::rx_profiles::Error::Volume));}
        let Some(id)=self.active else{return Err(Error::Session(crate::rx_session::Error::Inactive));};
        if let Err(e)=self.session.set_volume(volume){self.active=None;return Err(Error::Session(e));}
        let mut profile=self.profiles.get(id);profile.volume=volume;
        self.profiles.replace(id,profile).map_err(Error::Profile)?;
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
    #[test]fn volume_edit_is_local_and_zero_mutes(){
        let mut a=app();a.select(ProfileId::A).unwrap();
        a.tick(0).unwrap();assert!(a.tick(20).unwrap().audible());
        a.set_volume(0).unwrap();assert_eq!(a.profile(ProfileId::A).volume,0);
        assert_eq!(a.profile(ProfileId::B).volume,50);
        assert!(!a.tick(21).unwrap().audible());
        assert_eq!(a.set_volume(101),Err(Error::Profile(crate::rx_profiles::Error::Volume)));
        assert_eq!(a.active(),Some(ProfileId::A));
        a.select(ProfileId::B).unwrap();a.select(ProfileId::A).unwrap();
        assert!(!a.tick(30).unwrap().audible());assert!(!a.tick(50).unwrap().audible());
        a.stop().unwrap();assert_eq!(a.set_volume(50),Err(Error::Session(crate::rx_session::Error::Inactive)));
    }
    #[test]fn communication_renderer_tracks_selection_and_stopped_state(){
        use crate::communication_ui::{render_rx_app_tile,WIDTH};
        let mut a=app();
        let mut idle=[0u16;WIDTH*8];let mut selected=idle;let mut stopped=idle;
        render_rx_app_tile(&a,&mut idle,31,8).unwrap();
        a.select(ProfileId::A).unwrap();
        render_rx_app_tile(&a,&mut selected,31,8).unwrap();
        assert_ne!(idle,selected);
        a.stop().unwrap();
        render_rx_app_tile(&a,&mut stopped,31,8).unwrap();
        assert_eq!(idle,stopped);
    }
    #[test]fn keypad_selects_profiles_and_stops_on_input_loss(){
        let mut a=app();
        let mut nav=crate::navigation::Navigation::new([2,6,10]).unwrap();
        for _ in 0..3{assert!(!a.keypad(&mut nav,Some(0)).unwrap());}
        for (bit,id) in [(2,ProfileId::A),(6,ProfileId::B),(10,ProfileId::C)]{
            for _ in 0..2{assert!(!a.keypad(&mut nav,Some(1<<bit)).unwrap());}
            assert!(a.keypad(&mut nav,Some(1<<bit)).unwrap());
            assert_eq!(a.active(),Some(id));
            for _ in 0..4{assert!(!a.keypad(&mut nav,Some(1<<bit)).unwrap());}
            for _ in 0..3{assert!(!a.keypad(&mut nav,Some(0)).unwrap());}
        }
        assert_eq!(a.keypad(&mut nav,None),Err(Error::Input(crate::navigation::Error::InputFault)));
        assert_eq!(a.active(),None);
        for _ in 0..5{assert!(!a.keypad(&mut nav,Some(4)).unwrap());}
        assert_eq!(a.active(),None);
    }
    #[test]fn fault_clears_active_profile_and_prevents_retune(){
        let mut a=app();a.select(ProfileId::A).unwrap();a.tick(20).unwrap();
        assert_eq!(a.tick(19),Err(Error::Session(crate::rx_session::Error::ClockReversed)));
        assert_eq!(a.active(),None);
        assert_eq!(a.select(ProfileId::C),Err(Error::Session(crate::rx_session::Error::Fault)));
    }
}
