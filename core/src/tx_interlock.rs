//! Host-testable future TX interlock. This module NEVER keys a radio.
//! A simulated permission is not physical or legal authorization. No PA,
//! transmit register, microphone, GPIO or hardware backend is provided.
use crate::{FrequencyHz,rx_plan::RxMode,tx_calibration_evidence::{self,BenchRecord}};
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct Request{pub frequency:FrequencyHz,pub mode:RxMode,pub power_setting:u8}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct Evidence{
    pub calibration_integrity:bool,
    pub bench_record:Option<BenchRecord>,
    pub permitted_frequency_hz:Option<u32>,
    pub rf_path_verified:bool,
    pub bench_verified:bool,
    pub ptt_inputs_verified:bool,
    pub hardware_fault:bool,
}
impl Evidence{
    fn complete(self,request:Request)->bool{
        self.calibration_integrity&&self.permitted_frequency_hz==Some(request.frequency.get())&&
        self.bench_record.is_some_and(|record|tx_calibration_evidence::review(
            record,request.frequency.get(),request.power_setting).is_ok())&&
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
        if e.hardware_fault||self.last.is_some_and(|t|now<=t||now-t>self.max_sample_gap_ms){
            self.state=State::Fault;return stop;
        }
        self.last=Some(now);
        if !e.complete(request)||request.mode!=RxMode::Nfm||ptt & !0b111!=0||ptt.count_ones()>1{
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
    fn req()->Request{Request{frequency:FrequencyHz::new(145_500_000).unwrap(),mode:RxMode::Nfm,power_setting:0}}
    fn evidence()->Evidence{Evidence{calibration_integrity:true,bench_record:Some(BenchRecord{
        frequency_hz:145_500_000,power_setting:0,calibration_integrity:true,power_measured:true,
        deviation_measured:true,spurious_measured:true}),permitted_frequency_hz:Some(145_500_000),
        rf_path_verified:true,bench_verified:true,ptt_inputs_verified:true,hardware_fault:false}}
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
        e.bench_verified=true;e.bench_record=None;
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
        let mut g=Interlock::new(100,50).unwrap();let mut e=evidence();
        g.update(0,0,req(),e);g.update(1,1,req(),e);
        let other=Request{frequency:FrequencyHz::new(433_500_000).unwrap(),..req()};
        assert_eq!(g.update(2,1,other,e),Decision::SimulatedStop);
        e.permitted_frequency_hz=Some(other.frequency.get());e.bench_record.as_mut().unwrap().frequency_hz=other.frequency.get();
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
        g.update(0,0,req(),e);g.update(1,1,req(),e);e.permitted_frequency_hz=None;
        assert_eq!(g.update(2,1,req(),e),Decision::SimulatedStop);
        e.permitted_frequency_hz=Some(req().frequency.get());assert_eq!(g.update(3,1,req(),e),Decision::Locked);
    }
    #[test]fn exact_frequency_power_and_complete_measurements_are_required(){
        let cases=[0,1,2,3,4,5,6];
        for case in cases{
            let mut e=evidence();
            match case{
                0=>e.permitted_frequency_hz=Some(433_500_000),
                1=>e.bench_record.as_mut().unwrap().frequency_hz=433_500_000,
                2=>e.bench_record.as_mut().unwrap().power_setting=1,
                3=>e.bench_record.as_mut().unwrap().power_measured=false,
                4=>e.bench_record.as_mut().unwrap().deviation_measured=false,
                5=>e.bench_record.as_mut().unwrap().spurious_measured=false,
                _=>e.bench_record.as_mut().unwrap().calibration_integrity=false,
            }
            let mut g=Interlock::new(100,50).unwrap();
            assert_eq!(g.update(0,0,req(),e),Decision::Locked);
            assert_eq!(g.update(1,1,req(),e),Decision::Locked,"case {case}");
        }
    }
    #[test]fn changed_power_immediately_stops_and_requires_release(){
        let mut g=Interlock::new(100,50).unwrap();let mut e=evidence();
        g.update(0,0,req(),e);assert_eq!(g.update(1,1,req(),e),Decision::SimulatedPermit);
        let next=Request{power_setting:1,..req()};e.bench_record.as_mut().unwrap().power_setting=1;
        assert_eq!(g.update(2,1,next,e),Decision::SimulatedStop);
        assert_eq!(g.update(3,1,next,e),Decision::Locked);
        assert_eq!(g.update(4,0,next,e),Decision::Locked);
        assert_eq!(g.update(5,1,next,e),Decision::SimulatedPermit);
    }
    #[test]fn repeated_timestamp_stops_and_latches(){
        let mut g=Interlock::new(100,50).unwrap();let e=evidence();
        g.update(0,0,req(),e);assert_eq!(g.update(1,1,req(),e),Decision::SimulatedPermit);
        assert_eq!(g.update(1,1,req(),e),Decision::SimulatedStop);
        assert_eq!(g.update(2,0,req(),e),Decision::Locked);
        assert_eq!(g.update(3,1,req(),e),Decision::Locked);
    }

    #[test]fn missing_exact_power_evidence_during_keying_stops_immediately(){
        let mut g=Interlock::new(100,50).unwrap();let mut e=evidence();
        g.update(0,0,req(),e);assert_eq!(g.update(1,1,req(),e),Decision::SimulatedPermit);
        e.bench_record.as_mut().unwrap().power_setting=1;
        assert_eq!(g.update(2,1,req(),e),Decision::SimulatedStop);
        e.bench_record.as_mut().unwrap().power_setting=0;
        assert_eq!(g.update(3,1,req(),e),Decision::Locked);
    }

}
