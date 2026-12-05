//! Host-testable future TX interlock. This module NEVER keys a radio.
//! A simulated permission is not physical or legal authorization. No PA,
//! transmit register, microphone, GPIO or hardware backend is provided.
use crate::{FrequencyHz,rx_plan::RxMode};
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct Request{pub frequency:FrequencyHz,pub mode:RxMode}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct Evidence{
    pub calibration_integrity:bool,
    pub calibrated_power_profile:bool,
    pub frequency_permitted:bool,
    pub rf_path_verified:bool,
    pub bench_verified:bool,
    pub ptt_inputs_verified:bool,
    pub hardware_fault:bool,
}
impl Evidence{
    fn complete(self)->bool{
        self.calibration_integrity&&self.calibrated_power_profile&&self.frequency_permitted&&
        self.rf_path_verified&&self.bench_verified&&self.ptt_inputs_verified&&!self.hardware_fault
    }
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Decision{Locked,SimulatedPermit,SimulatedStop}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
enum State{NeedRelease,Idle,Keyed{request:Request,ptt:u8,start:u64},Fault}
pub struct Interlock{state:State,last:Option<u64>,timeout_ms:u64,max_sample_gap_ms:u64}
impl Interlock{
    pub fn new(timeout_ms:u64,max_sample_gap_ms:u64)->Option<Self>{
        if timeout_ms==0||max_sample_gap_ms==0||max_sample_gap_ms>=timeout_ms{return None;}
        Some(Self{state:State::NeedRelease,last:None,timeout_ms,max_sample_gap_ms})
    }
    /// Only a single verified manual PTT may request simulated FM transmit.
    /// All PTTs must be released at boot, after refusal, and after timeout.
    /// Permission evidence must refer to the exact request on every call.
    /// No default TX band or power table; caller must verify authorization.
    pub fn update(&mut self,now:u64,ptt:u8,request:Request,e:Evidence)->Decision{
        let keyed=matches!(self.state,State::Keyed{..});
        let stop=if keyed{Decision::SimulatedStop}else{Decision::Locked};
        if self.state==State::Fault{return Decision::Locked;}
        if e.hardware_fault||self.last.is_some_and(|t|now<t||now-t>self.max_sample_gap_ms){
            self.state=State::Fault;return stop;
        }
        self.last=Some(now);
        if !e.complete()||request.mode!=RxMode::Nfm||ptt & !0b111!=0||ptt.count_ones()>1{
            self.state=State::NeedRelease;return stop;
        }
        match self.state{
            State::NeedRelease=>{if ptt==0{self.state=State::Idle;}Decision::Locked},
            State::Idle=>{if ptt==0{Decision::Locked}else{
                self.state=State::Keyed{request,ptt,start:now};Decision::SimulatedPermit
            }},
            State::Keyed{request:old,ptt:old_ptt,start}=>{
                if ptt==0{self.state=State::Idle;Decision::SimulatedStop}
                else if old!=request||old_ptt!=ptt||now-start>=self.timeout_ms{
                    self.state=State::NeedRelease;Decision::SimulatedStop
                }else{Decision::SimulatedPermit}
            },
            State::Fault=>Decision::Locked,
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn req()->Request{Request{frequency:FrequencyHz::new(145_500_000).unwrap(),mode:RxMode::Nfm}}
    fn evidence()->Evidence{Evidence{calibration_integrity:true,calibrated_power_profile:true,frequency_permitted:true,rf_path_verified:true,bench_verified:true,ptt_inputs_verified:true,hardware_fault:false}}
    #[test]fn held_ptt_at_boot_never_keys(){
        let mut g=Interlock::new(100,50).unwrap();let e=evidence();
        assert_eq!(g.update(0,1,req(),e),Decision::Locked);
        assert_eq!(g.update(1,1,req(),e),Decision::Locked);
        assert_eq!(g.update(2,0,req(),e),Decision::Locked);
        assert_eq!(g.update(3,1,req(),e),Decision::SimulatedPermit);
        assert_eq!(g.update(4,0,req(),e),Decision::SimulatedStop);
    }
    #[test]fn refuses_missing_bench_and_calibration(){
        let mut g=Interlock::new(100,50).unwrap();let mut e=evidence();e.bench_verified=false;
        g.update(0,0,req(),e);assert_eq!(g.update(1,1,req(),e),Decision::Locked);
        e.bench_verified=true;e.calibrated_power_profile=false;
        g.update(2,0,req(),e);assert_eq!(g.update(3,1,req(),e),Decision::Locked);
    }
    #[test]fn timeout_requires_new_release(){
        let mut g=Interlock::new(100,50).unwrap();let e=evidence();
        g.update(0,0,req(),e);g.update(1,1,req(),e);g.update(51,1,req(),e);
        assert_eq!(g.update(101,1,req(),e),Decision::SimulatedStop);
        assert_eq!(g.update(102,1,req(),e),Decision::Locked);
        g.update(103,0,req(),e);assert_eq!(g.update(104,1,req(),e),Decision::SimulatedPermit);
    }
    #[test]fn frequency_change_and_multiple_ptt_stop(){
        let mut g=Interlock::new(100,50).unwrap();let e=evidence();
        g.update(0,0,req(),e);g.update(1,1,req(),e);
        let other=Request{frequency:FrequencyHz::new(433_500_000).unwrap(),..req()};
        assert_eq!(g.update(2,1,other,e),Decision::SimulatedStop);
        g.update(3,0,other,e);g.update(4,1,other,e);
        assert_eq!(g.update(5,3,other,e),Decision::SimulatedStop);
    }
    #[test]fn stale_poll_or_fault_latches(){
        let mut g=Interlock::new(100,50).unwrap();let e=evidence();
        g.update(0,0,req(),e);g.update(1,1,req(),e);
        assert_eq!(g.update(52,1,req(),e),Decision::SimulatedStop);
        g.update(53,0,req(),e);assert_eq!(g.update(54,1,req(),e),Decision::Locked);
    }
    #[test]fn loss_of_permission_stops_and_requires_release(){
        let mut g=Interlock::new(100,50).unwrap();let mut e=evidence();
        g.update(0,0,req(),e);g.update(1,1,req(),e);e.frequency_permitted=false;
        assert_eq!(g.update(2,1,req(),e),Decision::SimulatedStop);
        e.frequency_permitted=true;assert_eq!(g.update(3,1,req(),e),Decision::Locked);
    }
}
