//! Receiver path ownership policy for mock backends. No TX operation,
//! register values, physical GPIO, or timing guarantees.
use crate::rx_plan::{Path,Plan,RxMode};
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Error<E>{Backend(E),Unsupported,Fault}
pub trait Board{
    type Error;
    fn mute(&mut self)->Result<(),Self::Error>;
    fn inhibit_tx(&mut self)->Result<(),Self::Error>;
    fn isolate_all(&mut self)->Result<(),Self::Error>;
    fn stop_receivers(&mut self)->Result<(),Self::Error>;
    // Abstract relay/antenna configuration, allowed only after isolation.
    fn prepare_route(&mut self,path:Path)->Result<(),Self::Error>;
    fn tune_muted(&mut self,plan:Plan)->Result<(),Self::Error>;
    fn connect_rx(&mut self,path:Path)->Result<(),Self::Error>;
}
pub struct Route<B>{board:B,active:Option<Plan>,fault:bool}
impl<B:Board> Route<B>{
    pub fn new(board:B)->Self{Self{board,active:None,fault:false}}
    pub fn active(&self)->Option<Plan>{self.active}
    fn isolate(&mut self)->Result<(),B::Error>{
        // Always attempt each operation even after an earlier error.
        let a=self.board.inhibit_tx();let b=self.board.mute();let c=self.board.isolate_all();let d=self.board.stop_receivers();
        a.and(b).and(c).and(d)
    }
    fn fail(&mut self,e:B::Error)->Error<B::Error>{self.active=None;self.fault=true;let _=self.isolate();Error::Backend(e)}
    pub fn select(&mut self,plan:Plan)->Result<(),Error<B::Error>>{
        if self.fault{return Err(Error::Fault);}
        // Initially only the implemented command modes; BK cold-start and
        // electrical validation remain external prerequisites.
        if !matches!((plan.path(),plan.mode()),(Path::BkVhf|Path::BkUhf,RxMode::Nfm)|(Path::SiHf,RxMode::Am)|(Path::SiBroadcast,RxMode::Wfm)){
            return Err(Error::Unsupported);
        }
        self.active=None;
        let result=self.isolate().and_then(|_|self.board.prepare_route(plan.path()))
            .and_then(|_|self.board.tune_muted(plan)).and_then(|_|self.board.connect_rx(plan.path()));
        match result{Ok(())=>{self.active=Some(plan);Ok(())},Err(e)=>Err(self.fail(e))}
    }
    pub fn stop(&mut self)->Result<(),Error<B::Error>>{
        self.active=None;
        match self.isolate(){Ok(())=>Ok(()),Err(e)=>Err(self.fail(e))}
    }
}
#[cfg(test)]
mod tests{
    extern crate std;
    use super::*;use std::vec::Vec;
    use crate::{FrequencyHz,rx_plan::plan};
    #[derive(Default)]struct Fake{calls:Vec<u8>,fail:u8}
    impl Fake{fn step(&mut self,n:u8)->Result<(),u8>{self.calls.push(n);if self.fail==n{Err(n)}else{Ok(())}}}
    impl Board for Fake{
        type Error=u8;
        fn inhibit_tx(&mut self)->Result<(),u8>{self.step(1)}
        fn mute(&mut self)->Result<(),u8>{self.step(2)}
        fn isolate_all(&mut self)->Result<(),u8>{self.step(3)}
        fn stop_receivers(&mut self)->Result<(),u8>{self.step(4)}
        fn prepare_route(&mut self,_:Path)->Result<(),u8>{self.step(5)}
        fn tune_muted(&mut self,_:Plan)->Result<(),u8>{self.step(6)}
        fn connect_rx(&mut self,_:Path)->Result<(),u8>{self.step(7)}
    }
    fn p(hz:u32,m:RxMode)->Plan{plan(FrequencyHz::new(hz).unwrap(),m,false).unwrap()}
    #[test]fn every_route_switch_isolates_before_tune(){
        let mut r=Route::new(Fake::default());
        for p in [p(145_500_000,RxMode::Nfm),p(433_500_000,RxMode::Nfm),p(99_500_000,RxMode::Wfm)]{
            r.select(p).unwrap();assert_eq!(r.active(),Some(p));assert!(r.board.calls.ends_with(&[1,2,3,4,5,6,7]));
        }
        r.stop().unwrap();assert_eq!(r.active(),None);
    }
    #[test]fn failure_stops_and_latches(){
        for fail in 1..=7{
            let mut r=Route::new(Fake{fail,..Fake::default()});
            assert_eq!(r.select(p(145_500_000,RxMode::Nfm)),Err(Error::Backend(fail)));
            assert_eq!(r.active(),None);assert!(r.board.calls.ends_with(&[1,2,3,4]));
            assert_eq!(r.select(p(145_500_000,RxMode::Nfm)),Err(Error::Fault));
        }
    }
    #[test]fn unsupported_does_not_touch_board(){
        let mut r=Route::new(Fake::default());
        assert_eq!(r.select(p(118_000_000,RxMode::Am)),Err(Error::Unsupported));
        assert!(r.board.calls.is_empty());
    }
}
