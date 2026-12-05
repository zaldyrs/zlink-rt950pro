//! Receive session orchestration; mock backend only. No PTT or TX.
//! Backend owns board routing and must guarantee bounded operations.
//! No claim that caller timestamps enforce real hardware watchdog safety.
use crate::{rx_plan::{Plan,Receiver},rx_audio::{Config,Decision,Gate,Thresholds},rx_controller::{Sample,Level}};
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Error<E>{Backend(E),InvalidConfig,Inactive,Fault,ClockReversed,ClockUnavailable,SampleTimeout,WrongMetric}
pub trait Backend {
    type Error;
    fn amp(&mut self,on:bool)->Result<(),Self::Error>;
    fn source_mute(&mut self,on:bool)->Result<(),Self::Error>;
    fn volume(&mut self,percent:u8)->Result<(),Self::Error>;
    fn stop_isolate(&mut self)->Result<(),Self::Error>;
    fn tune_muted(&mut self,plan:Plan)->Result<(),Self::Error>;
    fn sample(&mut self)->Result<Option<Sample>,Self::Error>;
}
pub struct Session<B>{backend:B,gate:Option<Gate>,active:Option<Plan>,audible:bool,volume:u8,fault:bool,last_tick:Option<u64>,max_sample_ms:u64}
impl<B:Backend> Session<B>{
    pub fn new(backend:B)->Self{Self{backend,gate:None,active:None,audible:false,volume:0,fault:false,last_tick:None,max_sample_ms:0}}
    /// Timestamp of the last completed sample, never the start of its read.
    pub fn last_tick(&self)->Option<u64>{self.last_tick}
    fn quiet(&mut self)->Result<(),B::Error>{
        self.audible=false;
        let a=self.backend.amp(false);let b=self.backend.source_mute(true);
        a.and(b)
    }
    fn shutdown(&mut self)->Result<(),B::Error>{
        self.active=None;self.gate=None;self.last_tick=None;self.max_sample_ms=0;
        let a=self.quiet();let b=self.backend.stop_isolate();a.and(b)
    }
    fn fail(&mut self,e:B::Error)->Error<B::Error>{
        self.fault=true;let _=self.shutdown();Error::Backend(e)
    }
    pub fn start(&mut self,p:Plan,cfg:Config,volume:u8)->Result<(),Error<B::Error>>{
        if self.fault{return Err(Error::Fault);}
        let compatible=matches!((p.path().receiver(),cfg.thresholds),
            (Receiver::Si4732,Thresholds::Si{..})|(Receiver::Bk0|Receiver::Bk1,Thresholds::Bk{..}));
        if !compatible{return Err(Error::InvalidConfig);}
        let gate=Gate::new(cfg,volume).map_err(|_|Error::InvalidConfig)?;
        let r=self.shutdown().and_then(|_|self.backend.tune_muted(p)).and_then(|_|self.backend.volume(volume));
        if let Err(e)=r{return Err(self.fail(e));}
        self.active=Some(p);self.gate=Some(gate);self.volume=volume;self.max_sample_ms=cfg.max_age_ms;Ok(())
    }
    /// Compatibility path assumes sample acquisition is instantaneous.
    /// Hardware callers must use `tick_timed` with an independently checked clock.
    pub fn tick(&mut self,now:u64)->Result<Decision,Error<B::Error>>{
        self.tick_timed(now,||Some(now))
    }
    /// Validate the clock again after the potentially blocking receiver read,
    /// before using its sample or enabling audio. Failure attempts shutdown.
    pub fn tick_timed(&mut self,now:u64,after_read:impl FnOnce()->Option<u64>)->Result<Decision,Error<B::Error>>{
        if self.fault{return Err(Error::Fault);}
        let Some(plan)=self.active else{return Err(Error::Inactive);};
        if self.last_tick.is_some_and(|last|now<last){self.fault=true;let _=self.shutdown();return Err(Error::ClockReversed);}
        let s=match self.backend.sample(){Ok(s)=>s,Err(e)=>return Err(self.fail(e))};
        let Some(after)=after_read()else{self.fault=true;let _=self.shutdown();return Err(Error::ClockUnavailable);};
        if after<now{self.fault=true;let _=self.shutdown();return Err(Error::ClockReversed);}
        if after-now>self.max_sample_ms{self.fault=true;let _=self.shutdown();return Err(Error::SampleTimeout);}
        self.last_tick=Some(after);
        if let Some(sample)=s {
            if !matches!((plan.path().receiver(),sample.level),
                (Receiver::Si4732,Level::SiDbuv(_))|(Receiver::Bk0|Receiver::Bk1,Level::BkHalfDbm(_))){
                self.fault=true;let _=self.shutdown();return Err(Error::WrongMetric);
            }
        }
        let Some(g)=self.gate.as_mut()else{return Err(Error::Inactive);};
        let d=g.update(after,s.map(|s|(after,s)));
        if d.audible()!=self.audible{
            let r=if d.audible(){self.backend.source_mute(false).and_then(|_|self.backend.amp(true))}
                else{self.quiet()};
            if let Err(e)=r{return Err(self.fail(e));}
            self.audible=d.audible();
        }
        Ok(d)
    }
    pub fn set_volume(&mut self,v:u8)->Result<(),Error<B::Error>>{
        if self.fault{return Err(Error::Fault);}
        let Some(g)=self.gate.as_mut()else{return Err(Error::Inactive);};
        g.set_volume(v).map_err(|_|Error::InvalidConfig)?;
        // Require fresh squelch acquisition after changing the gain.
        g.reset();
        // Always mute before changing hardware gain. Next valid sample may
        // reopen; a volume of zero can never leave the amp enabled.
        if let Err(e)=self.quiet().and_then(|_|self.backend.volume(v)){return Err(self.fail(e));}
        self.volume=v;Ok(())
    }
    pub fn stop(&mut self)->Result<(),Error<B::Error>>{
        match self.shutdown(){Ok(())=>Ok(()),Err(e)=>Err(self.fail(e))}
    }
}
#[cfg(test)]
mod tests{
    extern crate std;
    use super::*;use std::vec::Vec;
    use crate::{FrequencyHz,rx_plan::{plan,RxMode}};
    #[derive(Default)]struct Mock{calls:Vec<u8>,missing:bool,fail:u8,wrong:bool}
    impl Mock{fn call(&mut self,n:u8)->Result<(),u8>{self.calls.push(n);if self.fail==n{Err(n)}else{Ok(())}}}
    impl Backend for Mock{
        type Error=u8;
        fn amp(&mut self,on:bool)->Result<(),u8>{self.call(if on{7}else{1})}
        fn source_mute(&mut self,on:bool)->Result<(),u8>{self.call(if on{2}else{6})}
        fn volume(&mut self,_:u8)->Result<(),u8>{self.call(5)}
        fn stop_isolate(&mut self)->Result<(),u8>{self.call(3)}
        fn tune_muted(&mut self,_:Plan)->Result<(),u8>{self.call(4)}
        fn sample(&mut self)->Result<Option<Sample>,u8>{self.call(8)?;Ok((!self.missing).then_some(Sample{level:if self.wrong{Level::SiDbuv(40)}else{Level::BkHalfDbm(-200)},snr_db:None,valid:true}))}
    }
    fn p()->Plan{plan(FrequencyHz::new(145_500_000).unwrap(),RxMode::Nfm,false).unwrap()}
    fn cfg()->Config{Config{thresholds:Thresholds::Bk{open_half_dbm:-220,close_half_dbm:-230},open_ms:20,hang_ms:30,max_age_ms:100}}
    #[test]fn open_then_fail_closed_on_missing_sample(){
        let mut s=Session::new(Mock::default());s.start(p(),cfg(),40).unwrap();
        assert_eq!(s.backend.calls,[1,2,3,4,5]);
        assert!(!s.tick(0).unwrap().audible());assert!(s.tick(20).unwrap().audible());
        assert!(s.backend.calls.ends_with(&[6,7]));s.backend.missing=true;
        assert!(!s.tick(21).unwrap().audible());assert!(s.backend.calls.ends_with(&[1,2]));
        s.stop().unwrap();assert!(s.backend.calls.ends_with(&[1,2,3]));
    }
    #[test]fn retune_and_zero_volume_quiet_first(){
        let mut s=Session::new(Mock::default());s.start(p(),cfg(),40).unwrap();
        s.tick(0).unwrap();s.tick(20).unwrap();
        s.set_volume(0).unwrap();assert!(s.backend.calls.ends_with(&[1,2,5]));
        assert!(!s.tick(21).unwrap().audible());
        s.start(p(),cfg(),40).unwrap();assert!(s.backend.calls.ends_with(&[1,2,3,4,5]));
    }
    #[test]fn wrong_metric_and_backward_clock_latch_and_isolate(){
        let mut s=Session::new(Mock::default());s.start(p(),cfg(),40).unwrap();
        s.tick(10).unwrap();s.tick(30).unwrap();
        assert_eq!(s.tick(29),Err(Error::ClockReversed));
        assert!(s.backend.calls.ends_with(&[1,2,3]));
        assert_eq!(s.start(p(),cfg(),40),Err(Error::Fault));
        let mut s=Session::new(Mock{wrong:true,..Mock::default()});
        s.start(p(),cfg(),40).unwrap();
        assert_eq!(s.tick(0),Err(Error::WrongMetric));
        assert!(s.backend.calls.ends_with(&[1,2,3]));
    }
    #[test]fn every_backend_failure_latches_and_attempts_isolation(){
        for fail in 1..=8 {
            let mut s=Session::new(Mock{fail,..Mock::default()});
            let result=s.start(p(),cfg(),40)
                .and_then(|_|s.tick(0).map(|_|()))
                .and_then(|_|s.tick(20).map(|_|()));
            assert_eq!(result,Err(Error::Backend(fail)));
            assert!(s.backend.calls.ends_with(&[1,2,3]));
            assert_eq!(s.start(p(),cfg(),40),Err(Error::Fault));
        }
    }
    #[test]fn invalid_configuration_does_not_touch_backend(){
        let mut s=Session::new(Mock::default());
        assert_eq!(s.start(p(),cfg(),101),Err(Error::InvalidConfig));
        assert!(s.backend.calls.is_empty());
        let mut bad=cfg();
        bad.thresholds=Thresholds::Si{open_dbuv:30,close_dbuv:25,min_snr:10};
        assert_eq!(s.start(p(),bad,40),Err(Error::InvalidConfig));
        assert!(s.backend.calls.is_empty());
    }
    #[test]fn volume_change_requires_fresh_squelch_acquisition(){
        let mut s=Session::new(Mock::default());s.start(p(),cfg(),40).unwrap();
        s.tick(0).unwrap();assert!(s.tick(20).unwrap().audible());
        s.set_volume(50).unwrap();
        assert!(!s.tick(21).unwrap().audible());
        assert!(!s.tick(40).unwrap().audible());
        assert!(s.tick(41).unwrap().audible());
    }
    #[test]fn zero_volume_samples_without_unmuting_or_retuning(){
        let mut s=Session::new(Mock::default());s.start(p(),cfg(),0).unwrap();
        for t in 0..=100 {let d=s.tick(t).unwrap();assert!(!d.audible());}
        assert_eq!(s.backend.calls.iter().filter(|&&c|c==4).count(),1);
        assert_eq!(s.backend.calls.iter().filter(|&&c|c==8).count(),101);
        assert!(!s.backend.calls.contains(&6));assert!(!s.backend.calls.contains(&7));
        s.stop().unwrap();assert!(s.backend.calls.ends_with(&[1,2,3]));
    }
    #[test]fn muted_retune_stops_old_receiver_before_starting_new_one(){
        let mut s=Session::new(Mock::default());s.start(p(),cfg(),0).unwrap();
        s.tick(0).unwrap();s.tick(1).unwrap();
        s.start(p(),cfg(),0).unwrap();
        assert!(s.backend.calls.ends_with(&[1,2,3,4,5]));
        assert_eq!(s.backend.calls.iter().filter(|&&c|c==4).count(),2);
        assert!(!s.backend.calls.contains(&6));assert!(!s.backend.calls.contains(&7));
    }
    #[test]fn timed_sample_overrun_isolates_before_using_result(){
        let mut s=Session::new(Mock::default());s.start(p(),cfg(),40).unwrap();
        s.tick(0).unwrap();assert!(s.tick(20).unwrap().audible());
        assert_eq!(s.tick_timed(30,||Some(131)),Err(Error::SampleTimeout));
        assert!(s.backend.calls.ends_with(&[1,2,3]));
        assert_eq!(s.tick(132),Err(Error::Fault));
    }
    #[test]fn timed_clock_loss_or_reversal_isolates_and_latches(){
        for after in [None,Some(9)]{
            let mut s=Session::new(Mock::default());s.start(p(),cfg(),40).unwrap();
            let expected=if after.is_none(){Error::ClockUnavailable}else{Error::ClockReversed};
            assert_eq!(s.tick_timed(10,||after),Err(expected));
            assert!(s.backend.calls.ends_with(&[1,2,3]));
            assert_eq!(s.tick(11),Err(Error::Fault));
        }
    }
    #[test]fn timed_squelch_uses_completion_time(){
        let mut s=Session::new(Mock::default());s.start(p(),cfg(),40).unwrap();
        assert!(!s.tick_timed(0,||Some(10)).unwrap().audible());
        assert!(!s.tick_timed(11,||Some(29)).unwrap().audible());
        assert!(s.tick_timed(30,||Some(30)).unwrap().audible());
    }
    #[test]fn amp_failure_latches_and_attempts_shutdown(){
        let mut s=Session::new(Mock{fail:7,..Mock::default()});
        s.start(p(),cfg(),40).unwrap();s.tick(0).unwrap();
        assert_eq!(s.tick(20),Err(Error::Backend(7)));
        assert!(s.backend.calls.ends_with(&[1,2,3]));assert_eq!(s.start(p(),cfg(),40),Err(Error::Fault));
    }
}
