//! RX-only orchestration on an abstract, synchronous mock backend.
//! No physical implementation and no permission to activate RF.
//! Each backend call must itself be bounded; the controller does not
//! guarantee timing of a blocking transport. Caller supplies monotonic ms.
use crate::rx_plan::{Plan, Receiver};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Level { BkHalfDbm(i16), SiDbuv(u8) }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Sample { pub level:Level, pub snr_db:Option<u8>, pub valid:bool }
pub trait RxBackend {
    type Error;
    fn mute(&mut self)->Result<(),Self::Error>;
    /// Disable previous receiving paths and leave TX inhibited.
    fn isolate(&mut self)->Result<(),Self::Error>;
    /// Configure only the selected receive path; no transmit operation.
    fn configure_rx(&mut self,plan:Plan)->Result<(),Self::Error>;
    /// True only after receiver-specific tune-complete checks.
    fn ready(&mut self)->Result<bool,Self::Error>;
    fn sample(&mut self)->Result<Sample,Self::Error>;
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Error<E>{Backend(E),Timeout,ClockReversed,WrongMetric,InvalidTiming,FaultLatched}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
enum State{Idle,Waiting{plan:Plan,start:u64,last:u64},Ready{plan:Plan,last:u64},Fault}
pub struct Controller<B>{bus:B,state:State,settle_ms:u64,timeout_ms:u64}
impl<B:RxBackend> Controller<B>{
    pub fn new(bus:B,settle_ms:u64,timeout_ms:u64)->Result<Self,Error<B::Error>>{
        if settle_ms==0||timeout_ms<=settle_ms{return Err(Error::InvalidTiming);}
        Ok(Self{bus,state:State::Idle,settle_ms,timeout_ms})
    }
    pub fn faulted(&self)->bool{self.state==State::Fault}
    fn fault(&mut self){
        self.state=State::Fault;
        // Best-effort cleanup; attempt both even if either fails.
        let _=self.bus.mute();
        let _=self.bus.isolate();
    }
    pub fn start(&mut self,plan:Plan,now:u64)->Result<(),Error<B::Error>>{
        if self.faulted(){return Err(Error::FaultLatched);}
        let result=self.bus.mute().and_then(|_|self.bus.isolate()).and_then(|_|self.bus.configure_rx(plan));
        if let Err(e)=result{self.fault();return Err(Error::Backend(e));}
        self.state=State::Waiting{plan,start:now,last:now};Ok(())
    }
    pub fn poll(&mut self,now:u64)->Result<Option<Sample>,Error<B::Error>>{
        let plan=match self.state{
            State::Idle=>return Ok(None),
            State::Fault=>return Err(Error::FaultLatched),
            State::Waiting{plan,start,last}=>{
                if now<last{self.fault();return Err(Error::ClockReversed);}
                if now-start>=self.timeout_ms{self.fault();return Err(Error::Timeout);}
                self.state=State::Waiting{plan,start,last:now};
                if now-start<self.settle_ms{return Ok(None);}
                match self.bus.ready(){Ok(true)=>{},Ok(false)=>return Ok(None),Err(e)=>{self.fault();return Err(Error::Backend(e));}}
                self.state=State::Ready{plan,last:now};
                plan
            }
            State::Ready{plan,last}=>{
                if now<last{self.fault();return Err(Error::ClockReversed);}
                // A receiver losing tune-complete must not yield a stale sample.
                match self.bus.ready(){Ok(true)=>{},Ok(false)=>{self.fault();return Err(Error::Timeout);},Err(e)=>{self.fault();return Err(Error::Backend(e));}}
                self.state=State::Ready{plan,last:now};plan
            }
        };
        let sample=match self.bus.sample(){Ok(s)=>s,Err(e)=>{self.fault();return Err(Error::Backend(e));}};
        let correct=matches!((plan.path().receiver(),sample.level),
            (Receiver::Si4732,Level::SiDbuv(_))|(Receiver::Bk0|Receiver::Bk1,Level::BkHalfDbm(_)));
        if !correct{self.fault();return Err(Error::WrongMetric);}
        Ok(Some(sample))
    }
    pub fn stop(&mut self)->Result<(),Error<B::Error>>{
        if self.faulted(){return Err(Error::FaultLatched);}
        let a=self.bus.mute();
        let b=self.bus.isolate();
        match (a,b){(Ok(()),Ok(()))=>{self.state=State::Idle;Ok(())},
            (Err(e),_)|(_,Err(e))=>{self.fault();Err(Error::Backend(e))}}
    }
}
#[cfg(test)]
mod tests{
    extern crate std;
    use super::*;use std::vec::Vec;
    use crate::{FrequencyHz,rx_plan::{plan,RxMode}};
    #[derive(Default)]struct Fake{calls:Vec<u8>,fail:u8,ready:bool,wrong:bool}
    impl Fake{fn call(&mut self,n:u8)->Result<(),u8>{self.calls.push(n);if self.fail==n{Err(n)}else{Ok(())}}}
    impl RxBackend for Fake{
        type Error=u8;
        fn mute(&mut self)->Result<(),u8>{self.call(1)}
        fn isolate(&mut self)->Result<(),u8>{self.call(2)}
        fn configure_rx(&mut self,_:Plan)->Result<(),u8>{self.call(3)}
        fn ready(&mut self)->Result<bool,u8>{self.call(4)?;Ok(self.ready)}
        fn sample(&mut self)->Result<Sample,u8>{self.call(5)?;Ok(Sample{level:if self.wrong{Level::SiDbuv(40)}else{Level::BkHalfDbm(-200)},snr_db:None,valid:true})}
    }
    fn p()->Plan{plan(FrequencyHz::new(145_500_000).unwrap(),RxMode::Nfm,false).unwrap()}
    #[test]fn ordered_tune_settle_sample_stop(){
        let mut c=Controller::new(Fake{ready:true,..Fake::default()},20,100).unwrap();
        c.start(p(),10).unwrap();
        assert_eq!(c.poll(29),Ok(None));
        assert_eq!(c.poll(30).unwrap().unwrap().level,Level::BkHalfDbm(-200));
        c.stop().unwrap();
        assert_eq!(c.bus.calls,[1,2,3,4,5,1,2]);
        assert_eq!(c.poll(40),Ok(None));
    }
    #[test]fn timeout_latches_and_cleans_up(){
        let mut c=Controller::new(Fake::default(),20,100).unwrap();
        c.start(p(),0).unwrap();assert_eq!(c.poll(20),Ok(None));
        assert_eq!(c.poll(100),Err(Error::Timeout));
        assert_eq!(c.bus.calls,[1,2,3,4,1,2]);
        assert_eq!(c.start(p(),101),Err(Error::FaultLatched));
    }
    #[test]fn injected_failures_and_wrong_metric(){
        for fail in 1..=5{
            let mut c=Controller::new(Fake{ready:true,fail,..Fake::default()},20,100).unwrap();
            let result=c.start(p(),0).and_then(|_|c.poll(20).map(|_|()));
            assert_eq!(result,Err(Error::Backend(fail)));
            assert!(c.faulted());assert!(c.bus.calls.ends_with(&[1,2]));
        }
        let mut c=Controller::new(Fake{ready:true,wrong:true,..Fake::default()},20,100).unwrap();
        c.start(p(),0).unwrap();assert_eq!(c.poll(20),Err(Error::WrongMetric));
    }
    #[test]fn loss_of_ready_after_tune_isolates(){
        let mut c=Controller::new(Fake{ready:true,..Fake::default()},20,100).unwrap();
        c.start(p(),0).unwrap();assert!(c.poll(20).unwrap().is_some());
        c.bus.ready=false;assert_eq!(c.poll(21),Err(Error::Timeout));
        assert!(c.faulted());assert!(c.bus.calls.ends_with(&[4,1,2]));
    }
    #[test]fn cancellation_and_reversed_clock(){
        let mut c=Controller::new(Fake::default(),20,100).unwrap();
        c.start(p(),50).unwrap();c.stop().unwrap();
        assert_eq!(c.bus.calls,[1,2,3,1,2]);
        c.start(p(),50).unwrap();assert_eq!(c.poll(49),Err(Error::ClockReversed));
    }
}
