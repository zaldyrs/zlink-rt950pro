//! Continuous RX backend contract. No physical GPIO implementation.
//! The board adapter must verify isolation, mute and receiver readiness.
use crate::{rx_plan::{Plan,Path,RxMode,Receiver},rx_controller::{Sample,Level},rx_session::Backend};
pub trait Board{
    type Error;
    fn amp_off(&mut self)->Result<(),Self::Error>;
    fn mute_all(&mut self)->Result<(),Self::Error>;
    fn isolate(&mut self)->Result<(),Self::Error>;
    fn stop(&mut self,r:Receiver)->Result<(),Self::Error>;
    fn prepare_muted(&mut self,p:Plan)->Result<(),Self::Error>;
    fn route(&mut self,p:Path)->Result<(),Self::Error>;
    fn ready(&mut self,r:Receiver)->Result<bool,Self::Error>;
    fn sample(&mut self,r:Receiver)->Result<Sample,Self::Error>;
    fn gain(&mut self,r:Receiver,v:u8)->Result<(),Self::Error>;
    fn unmute(&mut self,r:Receiver)->Result<(),Self::Error>;
    fn amp_on(&mut self)->Result<(),Self::Error>;
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Error<E>{Board(E),Unsupported,Inactive,NotReady,WrongMetric,Unsafe,Fault}
pub struct NativeRx<B>{board:B,active:Option<Plan>,isolated:bool,muted:bool,amp:bool,volume:u8,fault:bool}
impl<B:Board> NativeRx<B>{
    pub fn new(board:B)->Self{Self{board,active:None,isolated:false,muted:false,amp:false,volume:0,fault:false}}
    fn clean(&mut self)->Result<(),B::Error>{
        self.active=None;self.isolated=false;self.muted=false;self.amp=false;self.volume=0;
        let a=self.board.amp_off();let b=self.board.mute_all();let c=self.board.isolate();
        let d=self.board.stop(Receiver::Bk0);let e=self.board.stop(Receiver::Bk1);let f=self.board.stop(Receiver::Si4732);
        let result=a.and(b).and(c).and(d).and(e).and(f);
        if result.is_ok(){self.isolated=true;self.muted=true;}
        result
    }
    fn failed<T>(&mut self,e:Error<B::Error>)->Result<T,Error<B::Error>>{
        self.fault=true;let _=self.clean();Err(e)
    }
    fn check(&self)->Result<(),Error<B::Error>>{if self.fault{Err(Error::Fault)}else{Ok(())}}
    fn checked<T>(&mut self,r:Result<T,B::Error>)->Result<T,Error<B::Error>>{
        match r{Ok(v)=>Ok(v),Err(e)=>self.failed(Error::Board(e))}
    }
}
impl<B:Board> Backend for NativeRx<B>{
    type Error=Error<B::Error>;
    fn amp(&mut self,on:bool)->Result<(),Self::Error>{
        if !on{self.amp=false;let r=self.board.amp_off();return self.checked(r);}
        self.check()?;
        let Some(p)=self.active else{return Err(Error::Inactive);};
        if self.muted||self.volume==0{return self.failed(Error::Unsafe);}
        let r=self.board.ready(p.path().receiver());
        if !self.checked(r)?{return self.failed(Error::NotReady);}
        let r=self.board.amp_on();self.checked(r)?;self.amp=true;Ok(())
    }
    fn source_mute(&mut self,on:bool)->Result<(),Self::Error>{
        if on{let r=self.board.mute_all();self.checked(r)?;self.muted=true;return Ok(());}
        self.check()?;
        let Some(p)=self.active else{return Err(Error::Inactive);};
        if self.amp||self.volume==0{return self.failed(Error::Unsafe);}
        let r=self.board.ready(p.path().receiver());
        if !self.checked(r)?{return self.failed(Error::NotReady);}
        let r=self.board.unmute(p.path().receiver());self.checked(r)?;self.muted=false;Ok(())
    }
    fn volume(&mut self,v:u8)->Result<(),Self::Error>{
        self.check()?;let Some(p)=self.active else{return Err(Error::Inactive);};
        if v>100||self.amp||!self.muted{return self.failed(Error::Unsafe);}
        let r=self.board.gain(p.path().receiver(),v);self.checked(r)?;self.volume=v;Ok(())
    }
    fn stop_isolate(&mut self)->Result<(),Self::Error>{
        match self.clean(){Ok(())=>Ok(()),Err(e)=>{self.fault=true;Err(Error::Board(e))}}
    }
    fn tune_muted(&mut self,p:Plan)->Result<(),Self::Error>{
        self.check()?;
        if !matches!((p.path(),p.mode()),(Path::BkVhf|Path::BkUhf,RxMode::Nfm)|(Path::SiHf,RxMode::Am)|(Path::SiBroadcast,RxMode::Wfm)){return Err(Error::Unsupported);}
        if !self.isolated||!self.muted||self.amp||self.active.is_some(){return self.failed(Error::Unsafe);}
        self.isolated=false;
        let r=self.board.prepare_muted(p);self.checked(r)?;
        let r=self.board.route(p.path());self.checked(r)?;
        let r=self.board.ready(p.path().receiver());
        if !self.checked(r)?{return self.failed(Error::NotReady);}
        self.active=Some(p);Ok(())
    }
    fn sample(&mut self)->Result<Option<Sample>,Self::Error>{
        self.check()?;let Some(p)=self.active else{return Err(Error::Inactive);};
        let receiver=p.path().receiver();
        let r=self.board.ready(receiver);
        if !self.checked(r)?{return self.failed(Error::NotReady);}
        let r=self.board.sample(receiver);let s=self.checked(r)?;
        if !matches!((receiver,s.level),(Receiver::Si4732,Level::SiDbuv(_))|(Receiver::Bk0|Receiver::Bk1,Level::BkHalfDbm(_))){return self.failed(Error::WrongMetric);}
        Ok(Some(s))
    }
}
#[cfg(test)]
mod tests{
    extern crate std;
    use super::*;use std::vec::Vec;use crate::{FrequencyHz,rx_plan::plan,rx_session::Session,rx_audio::{Config,Thresholds}};
    #[derive(Default)]struct Fake{calls:Vec<u8>,fail:u8,not_ready:bool}
    impl Fake{fn call(&mut self,n:u8)->Result<(),u8>{self.calls.push(n);if n==self.fail{Err(n)}else{Ok(())}}}
    impl Board for Fake{
        type Error=u8;
        fn amp_off(&mut self)->Result<(),u8>{self.call(1)}
        fn mute_all(&mut self)->Result<(),u8>{self.call(2)}
        fn isolate(&mut self)->Result<(),u8>{self.call(3)}
        fn stop(&mut self,r:Receiver)->Result<(),u8>{self.call(match r{Receiver::Bk0=>4,Receiver::Bk1=>5,Receiver::Si4732=>6})}
        fn prepare_muted(&mut self,_:Plan)->Result<(),u8>{self.call(7)}
        fn route(&mut self,_:Path)->Result<(),u8>{self.call(8)}
        fn ready(&mut self,_:Receiver)->Result<bool,u8>{self.call(9)?;Ok(!self.not_ready)}
        fn sample(&mut self,r:Receiver)->Result<Sample,u8>{self.call(10)?;Ok(match r{Receiver::Si4732=>Sample{level:Level::SiDbuv(50),snr_db:Some(20),valid:true},_=>Sample{level:Level::BkHalfDbm(-200),snr_db:None,valid:true}})}
        fn gain(&mut self,_:Receiver,_:u8)->Result<(),u8>{self.call(11)}
        fn unmute(&mut self,_:Receiver)->Result<(),u8>{self.call(12)}
        fn amp_on(&mut self)->Result<(),u8>{self.call(13)}
    }
    fn p(hz:u32,m:RxMode)->Plan{plan(FrequencyHz::new(hz).unwrap(),m,false).unwrap()}
    #[test]fn complete_switch_and_shutdown(){
        let mut n=NativeRx::new(Fake::default());n.stop_isolate().unwrap();
        n.tune_muted(p(145_500_000,RxMode::Nfm)).unwrap();n.volume(50).unwrap();
        n.source_mute(false).unwrap();n.amp(true).unwrap();
        assert_eq!(n.board.calls,[1,2,3,4,5,6,7,8,9,11,9,12,9,13]);
        n.stop_isolate().unwrap();n.tune_muted(p(99_500_000,RxMode::Wfm)).unwrap();
        assert!(n.board.calls.ends_with(&[1,2,3,4,5,6,7,8,9]));
        assert_eq!(n.sample().unwrap().unwrap().level,Level::SiDbuv(50));
    }
    #[test]fn faults_attempt_all_shutdown_operations(){
        for fail in 1..=13{
            let mut n=NativeRx::new(Fake{fail,..Fake::default()});
            let r=n.stop_isolate().and_then(|_|n.tune_muted(p(145_500_000,RxMode::Nfm)))
                .and_then(|_|n.volume(50)).and_then(|_|n.sample().map(|_|()))
                .and_then(|_|n.source_mute(false)).and_then(|_|n.amp(true));
            assert_eq!(r,Err(Error::Board(fail)));
            assert!(n.board.calls.ends_with(&[1,2,3,4,5,6]));
            assert_eq!(n.tune_muted(p(145_500_000,RxMode::Nfm)),Err(Error::Fault));
        }
    }
    #[test]fn session_squelch_integration(){
        let cfg=Config{thresholds:Thresholds::Bk{open_half_dbm:-220,close_half_dbm:-230},open_ms:20,hang_ms:30,max_age_ms:100};
        let mut s=Session::new(NativeRx::new(Fake::default()));
        s.start(p(145_500_000,RxMode::Nfm),cfg,40).unwrap();
        assert!(!s.tick(0).unwrap().audible());assert!(s.tick(20).unwrap().audible());
        s.stop().unwrap();
    }
}
