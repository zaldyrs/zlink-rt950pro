//! Independent RX application coordinator, using an abstract backend.
//! No physical board binding, persistent writes or TX capability.
use crate::{ProfileId, TransmitInhibited, rx_profiles::{Profiles,RxProfile},
    rx_plan::Receiver, rx_audio::{Config,Decision,Gate,Thresholds},
    rx_session::{Backend,Session}};
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Error<E>{Profile(crate::rx_profiles::Error),Session(crate::rx_session::Error<E>),Config,Input(crate::navigation::Error),InvalidStep,Watch(crate::multi_watch::Error)}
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
    /// Apply one decoded rotary detent. The UI chooses a step in Hz.
    /// Reject invalid frequencies before touching the active receive session.
    pub fn tune_step(&mut self,direction:i8,step_hz:u32)->Result<bool,Error<B::Error>>{
        if direction==0{return Ok(false);}
        if !matches!(direction,-1|1)||step_hz==0{return Err(Error::InvalidStep);}
        let Some(id)=self.active else{return Err(Error::Session(crate::rx_session::Error::Inactive));};
        let mut profile=self.profiles.get(id);
        let hz=if direction>0{profile.frequency.get().checked_add(step_hz)}
            else{profile.frequency.get().checked_sub(step_hz)};
        profile.frequency=hz.and_then(crate::FrequencyHz::new).ok_or(Error::InvalidStep)?;
        let plan=self.profiles.validate(profile).map_err(Error::Profile)?;
        let cfg=match plan.path().receiver(){Receiver::Si4732=>self.si,_=>self.bk};
        self.active=None;
        self.session.start(plan,cfg,profile.volume).map_err(Error::Session)?;
        self.profiles.replace(id,profile).map_err(Error::Profile)?;
        self.active=Some(id);
        Ok(true)
    }
    /// Consume raw encoder phases through the existing Gray-code decoder.
    pub fn encoder(&mut self,encoder:&mut crate::diagnostic_input::Encoder,a:bool,b:bool,step_hz:u32)
        ->Result<bool,Error<B::Error>>{
        self.tune_step(encoder.sample(a,b),step_hz)
    }
    /// Recall a validated channel into the active profile. Commit the new
    /// profile only after the muted receiver session starts successfully.
    pub fn recall_profile(&mut self,profile:RxProfile)->Result<(),Error<B::Error>>{
        let Some(id)=self.active else{return Err(Error::Session(crate::rx_session::Error::Inactive));};
        let plan=self.profiles.validate(profile).map_err(Error::Profile)?;
        let cfg=match plan.path().receiver(){Receiver::Si4732=>self.si,_=>self.bk};
        self.active=None;
        self.session.start(plan,cfg,profile.volume).map_err(Error::Session)?;
        self.profiles.replace(id,profile).map_err(Error::Profile)?;
        self.active=Some(id);Ok(())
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
    /// Compatibility watch path assumes instantaneous receiver reads.
    pub fn watch_tick(&mut self,watch:&mut crate::multi_watch::Watch,now:u64)->Result<Decision,Error<B::Error>>{
        self.validate_watch(watch,now)?;
        let d=self.tick(now)?;self.apply_watch(watch,now,d,||Some(now))
    }
    /// Hardware-facing watch path checks clock after the read and schedules
    /// switches from sample completion, not the earlier request timestamp.
    pub fn watch_tick_timed(&mut self,watch:&mut crate::multi_watch::Watch,now:u64,
        mut clock:impl FnMut()->Option<u64>)->Result<Decision,Error<B::Error>>{
        self.validate_watch(watch,now)?;
        let d=self.tick_timed(now,&mut clock)?;
        let Some(completed)=self.session.last_tick()else{return Err(Error::Session(crate::rx_session::Error::Inactive));};
        self.apply_watch(watch,completed,d,clock)
    }
    fn validate_watch(&mut self,watch:&crate::multi_watch::Watch,now:u64)->Result<(),Error<B::Error>>{
        let Some(id)=self.active else{return Err(Error::Session(crate::rx_session::Error::Inactive));};
        if let Err(e)=watch.validate(id,now){self.stop()?;return Err(Error::Watch(e));}
        Ok(())
    }
    fn apply_watch(&mut self,watch:&mut crate::multi_watch::Watch,now:u64,d:Decision,after_tune:impl FnOnce()->Option<u64>)->Result<Decision,Error<B::Error>>{
        let Some(id)=self.active else{return Err(Error::Session(crate::rx_session::Error::Inactive));};
        let next=match watch.update(id,now,d){
            Ok(next)=>next,
            Err(e)=>{self.stop()?;return Err(Error::Watch(e));}
        };
        if let Some(next)=next{
            self.select(next)?;
            let Some(tuned)=after_tune()else{self.stop()?;return Err(Error::Session(crate::rx_session::Error::ClockUnavailable));};
            if let Err(e)=watch.switched(next,tuned){self.stop()?;return Err(Error::Watch(e));}
            return Ok(Decision{squelch_open:false,volume:0});
        }
        Ok(d)
    }
    pub fn tick(&mut self,now:u64)->Result<Decision,Error<B::Error>>{
        match self.session.tick(now){
            Ok(d)=>Ok(d),
            Err(e)=>{self.active=None;Err(Error::Session(e))}
        }
    }
    /// Hardware-facing variant checks time after the potentially blocking
    /// receiver read before any sample may affect squelch or audio.
    pub fn tick_timed(&mut self,now:u64,after_read:impl FnOnce()->Option<u64>)->Result<Decision,Error<B::Error>>{
        match self.session.tick_timed(now,after_read){
            Ok(d)=>Ok(d),
            Err(e)=>{self.active=None;Err(Error::Session(e))}
        }
    }
    pub fn stop(&mut self)->Result<(),Error<B::Error>>{
        self.active=None;self.session.stop().map_err(Error::Session)
    }
    pub const fn request_transmit(&self)->Result<(),TransmitInhibited>{Err(TransmitInhibited)}
}
/// Offline bounded receiver task. Owns the application so a fault cannot
/// be bypassed by selecting another profile through this wrapper.
/// No native board, clock, watchdog or continuous loop is supplied.
pub struct BoundedRxTask<B> {
    app: App<B>,
    fault: bool,
}
impl<B: Backend> BoundedRxTask<B> {
    pub fn new(app: App<B>) -> Self { Self { app, fault: false } }
    pub fn active(&self) -> Option<ProfileId> { self.app.active() }
    pub fn select(&mut self, id: ProfileId) -> Result<(), crate::runtime_supervisor::Fault> {
        if self.fault { return Err(crate::runtime_supervisor::Fault::External); }
        if self.app.profile(id).volume != 0 || self.app.select(id).is_err() {
            self.isolate();
            return Err(crate::runtime_supervisor::Fault::External);
        }
        Ok(())
    }
    /// Run one timed receiver sample; any failure or audible decision in
    /// this muted exercise latches the wrapper and attempts shutdown.
    /// Callers must configure zero volume before selecting a profile.
    pub fn step(&mut self, now: u64, after_read: impl FnOnce()->Option<u64>)
        -> Result<(), crate::runtime_supervisor::Fault>
    {
        use crate::runtime_supervisor::Fault;
        if self.fault { return Err(Fault::External); }
        if !matches!(self.app.active(),Some(id) if self.app.profile(id).volume == 0) {
            self.isolate(); return Err(Fault::External);
        }
        match self.app.tick_timed(now,after_read) {
            Ok(d) if !d.audible() => Ok(()),
            _ => { self.isolate(); Err(Fault::External) }
        }
    }
    /// Latch the task and report the backend shutdown outcome. Success
    /// is a software acknowledgement, not proof of electrical isolation.
    pub fn shutdown(&mut self)->Result<(),Error<B::Error>>{
        self.fault=true;
        self.app.stop()
    }
    pub fn isolate(&mut self) {
        let _=self.shutdown();
    }
}

/// Offline timing and feed boundary for a receiver-only supervised cycle.
/// A successful feed is a caller report, not proof of hardware watchdog service.
pub trait RxCycleTiming {
    fn now(&mut self) -> Result<u64, crate::runtime_supervisor::Fault>;
    fn feed(&mut self) -> bool;
}

/// Connect the bounded receiver task to the existing cooperative supervisor.
/// Input and display are intentionally unsupported at this stage.
pub struct SupervisedRx<B,T> {
    receiver: BoundedRxTask<B>,
    timing: T,
}
impl<B:Backend,T:RxCycleTiming> SupervisedRx<B,T> {
    pub fn new(receiver:BoundedRxTask<B>,timing:T)->Self{Self{receiver,timing}}
    pub fn active(&self)->Option<ProfileId>{self.receiver.active()}
    pub fn shutdown(&mut self)->Result<(),Error<B::Error>>{self.receiver.shutdown()}
}
impl<B:Backend,T:RxCycleTiming> crate::runtime_supervisor::CycleBackend for SupervisedRx<B,T>{
    fn now(&mut self)->Result<u64,crate::runtime_supervisor::Fault>{self.timing.now()}
    fn step(&mut self,task:crate::runtime_supervisor::Task)->Result<(),crate::runtime_supervisor::Fault>{
        use crate::runtime_supervisor::{Task,Fault};
        if task!=Task::Receiver{return Err(Fault::External);}
        let now=self.timing.now()?;
        let timing=&mut self.timing;
        self.receiver.step(now,||timing.now().ok())
    }
    fn feed(&mut self)->bool{self.timing.feed()}
    fn isolate(&mut self){self.receiver.isolate();}
}

/// Offline input/display boundary. No physical panel or GPIO backend supplied.
pub trait RxUi {
    fn input(&mut self)->Result<(u16,bool,bool),crate::runtime_supervisor::Fault>;
    fn display(&mut self,view:crate::communication_ui::CommView)->Result<(),crate::runtime_supervisor::Fault>;
    fn blank(&mut self);
}
/// Supervised muted RX, keypad, encoder and display exercise.
pub struct SupervisedUi<B,T,U>{
    rx:SupervisedRx<B,T>,
    ui:U,
    nav:crate::navigation::Navigation,
    encoder:crate::diagnostic_input::Encoder,
    step_hz:u32,
}
impl<B:Backend,T:RxCycleTiming,U:RxUi> SupervisedUi<B,T,U>{
    pub fn new(rx:SupervisedRx<B,T>,ui:U,nav:crate::navigation::Navigation,
        encoder:crate::diagnostic_input::Encoder,step_hz:u32)->Self{
        Self{rx,ui,nav,encoder,step_hz}
    }
}
impl<B:Backend,T:RxCycleTiming,U:RxUi> crate::runtime_supervisor::CycleBackend for SupervisedUi<B,T,U>{
    fn now(&mut self)->Result<u64,crate::runtime_supervisor::Fault>{
        crate::runtime_supervisor::CycleBackend::now(&mut self.rx)
    }
    fn step(&mut self,task:crate::runtime_supervisor::Task)->Result<(),crate::runtime_supervisor::Fault>{
        use crate::runtime_supervisor::{Task,Fault,CycleBackend};
        if self.rx.receiver.fault{return Err(Fault::External);}
        match task{
            Task::Receiver=>self.rx.step(task),
            Task::Input=>{
                if self.step_hz==0{return Err(Fault::External);}
                let (keys,a,b)=self.ui.input()?;
                if let Some(id)=self.nav.sample(Some(keys)).map_err(|_|Fault::External)?{
                    if self.rx.active()!=Some(id){self.rx.receiver.select(id)?;}
                }
                let direction=self.encoder.sample(a,b);
                if direction!=0{
                    let Some(id)=self.rx.active()else{return Err(Fault::External);};
                    if self.rx.receiver.app.profile(id).volume!=0{return Err(Fault::External);}
                    self.rx.receiver.app.tune_step(direction,self.step_hz).map_err(|_|Fault::External)?;
                }
                Ok(())
            }
            Task::Display=>self.ui.display(crate::communication_ui::CommView::capture(&self.rx.receiver.app)),
        }
    }
    fn feed(&mut self)->bool{crate::runtime_supervisor::CycleBackend::feed(&mut self.rx)}
    fn isolate(&mut self){
        crate::runtime_supervisor::CycleBackend::isolate(&mut self.rx);
        self.ui.blank();
    }
}

#[cfg(test)]
mod tests{
    extern crate std;
    use super::*;
    use crate::{FrequencyHz,rx_plan::{Plan,RxMode},rx_controller::{Sample,Level}};
    struct Fake{receiver:Option<Receiver>,amp:bool,weak:bool}
    impl Backend for Fake{
        type Error=();
        fn amp(&mut self,on:bool)->Result<(),()>{self.amp=on;Ok(())}
        fn source_mute(&mut self,_:bool)->Result<(),()>{Ok(())}
        fn volume(&mut self,_:u8)->Result<(),()>{Ok(())}
        fn stop_isolate(&mut self)->Result<(),()>{self.receiver=None;Ok(())}
        fn tune_muted(&mut self,p:Plan)->Result<(),()>{if self.amp{return Err(());}self.receiver=Some(p.path().receiver());Ok(())}
        fn sample(&mut self)->Result<Option<Sample>,()>{
            Ok(self.receiver.map(|r|match r{
                Receiver::Si4732=>Sample{level:Level::SiDbuv(if self.weak{10}else{50}),snr_db:Some(20),valid:true},
                _=>Sample{level:Level::BkHalfDbm(if self.weak{-260}else{-180}),snr_db:None,valid:true}
            }))
        }
    }
    fn profile(hz:u32,mode:RxMode,volume:u8)->RxProfile{
        RxProfile{frequency:FrequencyHz::new(hz).unwrap(),mode,volume}
    }
    fn app()->App<Fake>{app_with_signal(false)}
    fn app_with_signal(weak:bool)->App<Fake>{
        let profiles=Profiles::new([profile(145_500_000,RxMode::Nfm,40),profile(433_500_000,RxMode::Nfm,50),
            profile(99_500_000,RxMode::Wfm,60)],false).unwrap();
        let bk=Config{thresholds:Thresholds::Bk{open_half_dbm:-220,close_half_dbm:-230},open_ms:20,hang_ms:30,max_age_ms:100};
        let si=Config{thresholds:Thresholds::Si{open_dbuv:30,close_dbuv:25,min_snr:10},..bk};
        App::new(profiles,Fake{receiver:None,amp:false,weak},bk,si).unwrap()
    }
    #[test]fn bounded_rx_refuses_nonzero_volume_and_latches(){
        let mut task=BoundedRxTask::new(app());
        assert_eq!(task.select(ProfileId::A),Err(crate::runtime_supervisor::Fault::External));
        assert_eq!(task.active(),None);
        assert!(task.select(ProfileId::C).is_err());
    }
    #[test]fn bounded_rx_samples_muted_profiles_and_latches_clock_failure(){
        let mut a=app();
        for id in [ProfileId::A,ProfileId::C] {
            a.select(id).unwrap();a.set_volume(0).unwrap();
        }
        let mut task=BoundedRxTask::new(a);
        for id in [ProfileId::A,ProfileId::C] {
            task.select(id).unwrap();
            assert_eq!(task.step(0,||Some(1)),Ok(()));
        }
        assert!(task.step(2,||None).is_err());
        assert_eq!(task.active(),None);
        assert!(task.select(ProfileId::A).is_err());
        assert!(task.step(3,||panic!("latched task sampled")).is_err());
    }
    struct RxTiming{now:u64,reads:usize,fail_at:Option<usize>,feeds:usize}
    impl RxCycleTiming for RxTiming{
        fn now(&mut self)->Result<u64,crate::runtime_supervisor::Fault>{
            self.reads+=1;
            if self.fail_at==Some(self.reads){return Err(crate::runtime_supervisor::Fault::External);}
            self.now+=1;Ok(self.now)
        }
        fn feed(&mut self)->bool{self.feeds+=1;true}
    }
    fn supervised_rx(id:ProfileId,fail_at:Option<usize>)->SupervisedRx<Fake,RxTiming>{
        let mut a=app();a.select(id).unwrap();a.set_volume(0).unwrap();
        let mut task=BoundedRxTask::new(a);task.select(id).unwrap();
        SupervisedRx::new(task,RxTiming{now:0,reads:0,fail_at,feeds:0})
    }
    #[test]fn supervised_muted_receiver_runs_bk_and_si_cycles(){
        use crate::runtime_supervisor::{Supervisor,Task};
        for id in [ProfileId::A,ProfileId::B,ProfileId::C]{
            let mut rx=supervised_rx(id,None);
            let mut s=Supervisor::new(0,20,15,Task::Receiver.mask()).unwrap();
            for _ in 0..3{assert_eq!(s.run_cycle(&mut rx),Ok(()));}
            assert_eq!(rx.active(),Some(id));assert_eq!(rx.timing.feeds,3);
        }
    }
    #[test]fn supervised_receiver_clock_fault_prevents_feed_and_restart(){
        use crate::runtime_supervisor::{Supervisor,Task,Fault};
        for fail_at in [1,2,3,4,5,6]{
            let mut rx=supervised_rx(ProfileId::A,Some(fail_at));
            let mut s=Supervisor::new(0,20,15,Task::Receiver.mask()).unwrap();
            assert_eq!(s.run_cycle(&mut rx),Err(Fault::External));
            assert_eq!(rx.active(),None);assert_eq!(rx.timing.feeds,0);
            assert_eq!(s.run_cycle(&mut rx),Err(Fault::External));
            assert_eq!(rx.timing.feeds,0);
        }
    }
    #[test]fn supervised_receiver_rejects_unsupported_task(){
        use crate::runtime_supervisor::{Supervisor,Task,Fault};
        let mut rx=supervised_rx(ProfileId::C,None);
        let mut s=Supervisor::new(0,20,15,Task::Receiver.mask()|Task::Input.mask()).unwrap();
        assert_eq!(s.run_cycle(&mut rx),Err(Fault::External));
        assert_eq!(rx.active(),None);assert_eq!(rx.timing.feeds,0);
    }
    #[derive(Default)]
    struct UiFake{inputs:usize,frames:usize,blanked:bool,fail_display:bool,fail_input:bool,script:std::collections::VecDeque<(u16,bool,bool)>}
    impl RxUi for UiFake{
        fn input(&mut self)->Result<(u16,bool,bool),crate::runtime_supervisor::Fault>{
            self.inputs+=1;if self.fail_input{return Err(crate::runtime_supervisor::Fault::External);}
            Ok(self.script.pop_front().unwrap_or((0,false,false)))
        }
        fn display(&mut self,_:crate::communication_ui::CommView)->Result<(),crate::runtime_supervisor::Fault>{
            self.frames+=1;
            if self.fail_display{Err(crate::runtime_supervisor::Fault::External)}else{Ok(())}
        }
        fn blank(&mut self){self.blanked=true;}
    }
    #[test]fn supervised_ui_runs_all_tasks_and_blanks_on_display_failure(){
        use crate::runtime_supervisor::{Supervisor,Task,Fault};
        let rx=supervised_rx(ProfileId::A,None);
        let mut ui=SupervisedUi::new(rx,UiFake::default(),
            crate::navigation::Navigation::new([2,6,10]).unwrap(),
            crate::diagnostic_input::Encoder::new(false,false),12_500);
        let mut s=Supervisor::new(0,30,25,Task::Receiver.mask()|Task::Input.mask()|Task::Display.mask()).unwrap();
        assert_eq!(s.run_cycle(&mut ui),Ok(()));
        assert_eq!((ui.ui.inputs,ui.ui.frames,ui.rx.timing.feeds),(1,1,1));
        ui.ui.fail_display=true;
        assert_eq!(s.run_cycle(&mut ui),Err(Fault::External));
        assert!(ui.ui.blanked);assert_eq!(ui.rx.active(),None);
        assert_eq!(ui.rx.timing.feeds,1);
        assert_eq!(s.run_cycle(&mut ui),Err(Fault::External));
        assert_eq!((ui.ui.inputs,ui.ui.frames),(2,2));
    }
    #[test]fn supervised_ui_selects_profile_and_tunes_one_detent(){
        use crate::runtime_supervisor::{Supervisor,Task};
        let mut rx=supervised_rx(ProfileId::A,None);
        rx.receiver.app.select(ProfileId::B).unwrap();
        rx.receiver.app.set_volume(0).unwrap();
        rx.receiver.select(ProfileId::A).unwrap();
        let script=[(0,false,false),(0,false,false),(0,false,false),
            (1<<6,false,false),(1<<6,false,false),(1<<6,false,false),
            (0,false,true),(0,true,true),(0,true,false),(0,false,false)];
        let mut ui=SupervisedUi::new(rx,UiFake{script:script.into_iter().collect(),..UiFake::default()},
            crate::navigation::Navigation::new([2,6,10]).unwrap(),
            crate::diagnostic_input::Encoder::new(false,false),12_500);
        let mut s=Supervisor::new(0,30,25,Task::Receiver.mask()|Task::Input.mask()|Task::Display.mask()).unwrap();
        for _ in 0..6{assert_eq!(s.run_cycle(&mut ui),Ok(()));}
        assert_eq!(ui.rx.active(),Some(ProfileId::B));
        for _ in 0..4{assert_eq!(s.run_cycle(&mut ui),Ok(()));}
        assert_eq!(ui.rx.receiver.app.profile(ProfileId::B).frequency.get(),433_512_500);
        assert_eq!(ui.rx.timing.feeds,10);
        assert!(!ui.ui.blanked);
    }
    #[test]fn supervised_ui_input_fault_prevents_display_and_feed(){
        use crate::runtime_supervisor::{Supervisor,Task,Fault};
        let rx=supervised_rx(ProfileId::A,None);
        let mut ui=SupervisedUi::new(rx,UiFake{fail_input:true,..UiFake::default()},
            crate::navigation::Navigation::new([2,6,10]).unwrap(),
            crate::diagnostic_input::Encoder::new(false,false),12_500);
        let mut s=Supervisor::new(0,30,25,Task::Receiver.mask()|Task::Input.mask()|Task::Display.mask()).unwrap();
        assert_eq!(s.run_cycle(&mut ui),Err(Fault::External));
        assert_eq!((ui.ui.inputs,ui.ui.frames,ui.rx.timing.feeds),(1,0,0));
        assert!(ui.ui.blanked);assert_eq!(ui.rx.active(),None);
        assert_eq!(s.run_cycle(&mut ui),Err(Fault::External));
        assert_eq!(ui.ui.inputs,1);
    }
    #[test]fn explicit_supervised_shutdown_latches_receiver(){
        use crate::runtime_supervisor::{Supervisor,Task,Fault};
        let mut rx=supervised_rx(ProfileId::A,None);
        let mut s=Supervisor::new(0,20,15,Task::Receiver.mask()).unwrap();
        assert_eq!(s.run_cycle(&mut rx),Ok(()));
        assert_eq!(rx.shutdown(),Ok(()));
        assert_eq!(rx.active(),None);
        assert_eq!(s.run_cycle(&mut rx),Err(Fault::External));
        assert_eq!(rx.timing.feeds,1);
    }
    #[test]fn triple_watch_cycles_all_profiles_on_weak_signal(){
        let mut a=app_with_signal(true);a.select(ProfileId::A).unwrap();
        let mut w=crate::multi_watch::Watch::new(crate::multi_watch::Config{dwell_ms:100,hold_ms:200},ProfileId::A,0).unwrap();
        for t in 0..=30_000{
            assert!(!a.watch_tick(&mut w,t).unwrap().audible());
            let expected=match (t/100)%3{0=>ProfileId::A,1=>ProfileId::B,_=>ProfileId::C};
            assert_eq!(a.active(),Some(expected));
            assert_eq!(a.request_transmit(),Err(TransmitInhibited));
        }
        a.stop().unwrap();assert_eq!(a.active(),None);
    }
    #[test]fn sustained_signal_holds_profile_with_audio(){
        let mut a=app();a.select(ProfileId::A).unwrap();
        let mut w=crate::multi_watch::Watch::new(crate::multi_watch::Config{dwell_ms:100,hold_ms:200},ProfileId::A,0).unwrap();
        for t in (0..=3_600_000).step_by(10){
            let d=a.watch_tick(&mut w,t).unwrap();
            assert_eq!(d.audible(),t>=20);
            assert_eq!(a.active(),Some(ProfileId::A));
        }
        a.stop().unwrap();assert_eq!(a.active(),None);
    }
    #[test]fn timed_watch_switches_using_sample_completion_time(){
        let mut a=app_with_signal(true);a.select(ProfileId::A).unwrap();
        let mut w=crate::multi_watch::Watch::new(crate::multi_watch::Config{dwell_ms:100,hold_ms:200},ProfileId::A,0).unwrap();
        assert!(!a.watch_tick_timed(&mut w,80,||Some(100)).unwrap().audible());
        assert_eq!(a.active(),Some(ProfileId::B));
    }
    #[test]fn timed_watch_dwell_begins_after_tune_completion(){
        let mut a=app_with_signal(true);a.select(ProfileId::A).unwrap();
        let mut w=crate::multi_watch::Watch::new(crate::multi_watch::Config{dwell_ms:100,hold_ms:200},ProfileId::A,0).unwrap();
        let mut times=[100,650].into_iter();
        a.watch_tick_timed(&mut w,80,||times.next()).unwrap();
        assert_eq!(a.active(),Some(ProfileId::B));assert_eq!(times.next(),None);
        a.watch_tick_timed(&mut w,740,||Some(749)).unwrap();
        assert_eq!(a.active(),Some(ProfileId::B));
        let mut times=[750,1300].into_iter();
        a.watch_tick_timed(&mut w,749,||times.next()).unwrap();
        assert_eq!(a.active(),Some(ProfileId::C));
    }
    #[test]fn timed_watch_rejects_missing_or_reversed_post_tune_clock(){
        for after in [None,Some(99)]{
            let mut a=app_with_signal(true);a.select(ProfileId::A).unwrap();
            let mut w=crate::multi_watch::Watch::new(crate::multi_watch::Config{dwell_ms:100,hold_ms:200},ProfileId::A,0).unwrap();
            let mut times=[Some(100),after].into_iter();
            let expected=if after.is_none(){Error::Session(crate::rx_session::Error::ClockUnavailable)}else{Error::Watch(crate::multi_watch::Error::Clock)};
            assert_eq!(a.watch_tick_timed(&mut w,80,||times.next().flatten()),Err(expected));
            assert_eq!(a.active(),None);
        }
    }
    #[test]fn timed_watch_clock_failure_stops_and_does_not_switch(){
        let mut a=app_with_signal(true);a.select(ProfileId::A).unwrap();
        let mut w=crate::multi_watch::Watch::new(crate::multi_watch::Config{dwell_ms:100,hold_ms:200},ProfileId::A,0).unwrap();
        assert_eq!(a.watch_tick_timed(&mut w,80,||None),Err(Error::Session(crate::rx_session::Error::ClockUnavailable)));
        assert_eq!(a.active(),None);
        assert_eq!(a.select(ProfileId::B),Err(Error::Session(crate::rx_session::Error::Fault)));
    }
    #[test]fn stale_watch_is_rejected_before_clock_or_receiver_sample(){
        let mut a=app();a.select(ProfileId::B).unwrap();
        let mut w=crate::multi_watch::Watch::new(crate::multi_watch::Config{dwell_ms:100,hold_ms:200},ProfileId::A,0).unwrap();
        assert_eq!(a.watch_tick_timed(&mut w,20,||panic!("stale watch sampled")),Err(Error::Watch(crate::multi_watch::Error::UnexpectedProfile)));
        assert_eq!(a.active(),None);
        a.select(ProfileId::A).unwrap();
        let mut w=crate::multi_watch::Watch::new(crate::multi_watch::Config{dwell_ms:100,hold_ms:200},ProfileId::A,50).unwrap();
        assert_eq!(a.watch_tick_timed(&mut w,49,||panic!("reversed watch sampled")),Err(Error::Watch(crate::multi_watch::Error::Clock)));
        assert_eq!(a.active(),None);
    }
    #[test]fn manual_selection_invalidates_old_watch(){
        let mut a=app();a.select(ProfileId::A).unwrap();
        let mut w=crate::multi_watch::Watch::new(crate::multi_watch::Config{dwell_ms:100,hold_ms:200},ProfileId::A,0).unwrap();
        a.select(ProfileId::B).unwrap();
        assert_eq!(a.watch_tick(&mut w,1),Err(Error::Watch(crate::multi_watch::Error::UnexpectedProfile)));
        assert_eq!(a.active(),None);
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
    #[test]fn rotary_tunes_only_after_complete_detent(){
        let mut a=app();a.select(ProfileId::A).unwrap();
        let mut e=crate::diagnostic_input::Encoder::new(false,false);
        for (x,y) in [(false,true),(true,true),(true,false)]{
            assert!(!a.encoder(&mut e,x,y,12_500).unwrap());
        }
        assert!(a.encoder(&mut e,false,false,12_500).unwrap());
        assert_eq!(a.profile(ProfileId::A).frequency.get(),145_512_500);
        assert_eq!(a.profile(ProfileId::B).frequency.get(),433_500_000);
        assert!(a.tune_step(-1,12_500).unwrap());
        assert_eq!(a.profile(ProfileId::A).frequency.get(),145_500_000);
    }
    #[test]fn rejected_tuning_preserves_active_profile(){
        let mut a=app();a.select(ProfileId::C).unwrap();
        let old=a.profile(ProfileId::C);
        assert!(a.tune_step(1,1).is_err());
        assert!(a.tune_step(-1,u32::MAX).is_err());
        assert!(a.tune_step(1,u32::MAX).is_err());
        assert!(a.tune_step(2,100_000).is_err());
        assert!(a.tune_step(1,0).is_err());
        assert!(a.tune_step(1,20_000_000).is_err());
        assert_eq!(a.profile(ProfileId::C),old);
        assert_eq!(a.active(),Some(ProfileId::C));
        assert!(a.tune_step(1,100_000).unwrap());
        assert_eq!(a.profile(ProfileId::C).frequency.get(),99_600_000);
    }
    #[test]fn channel_recall_changes_only_active_profile(){
        let mut a=app();let mut bank=crate::channel_memory::Bank::new();
        a.select(ProfileId::A).unwrap();
        let saved=a.profile(ProfileId::C);
        bank.save(3,saved,false,false).unwrap();
        a.recall_profile(bank.recall(3).unwrap()).unwrap();
        assert_eq!(a.profile(ProfileId::A),saved);
        assert_eq!(a.profile(ProfileId::B).frequency.get(),433_500_000);
        assert_eq!(a.active(),Some(ProfileId::A));
        assert!(a.recall_profile(profile(700_000_000,RxMode::Nfm,40)).is_err());
        assert_eq!(a.profile(ProfileId::A),saved);
        assert_eq!(a.active(),Some(ProfileId::A));
    }
    #[test]fn fault_clears_active_profile_and_prevents_retune(){
        let mut a=app();a.select(ProfileId::A).unwrap();a.tick(20).unwrap();
        assert_eq!(a.tick(19),Err(Error::Session(crate::rx_session::Error::ClockReversed)));
        assert_eq!(a.active(),None);
        assert_eq!(a.select(ProfileId::C),Err(Error::Session(crate::rx_session::Error::Fault)));
    }
}
