//! Exercise the native DWT observer with fake registers; no hardware is read.
use std::{cell::RefCell,collections::VecDeque};
#[derive(Default)]
struct Fixture{demcr:u32,demcrs:VecDeque<u32>,ctrl:u32,ctrls:VecDeque<u32>,cycles:VecDeque<u32>,reads:Vec<usize>}
thread_local!{static FIX:RefCell<Fixture>=RefCell::new(Fixture::default());}
mod fake_cycle{
    use super::*;
    pub(super) fn read(a:usize)->u32{FIX.with(|f|{let mut f=f.borrow_mut();f.reads.push(a);match a{
        0xe000_edfc=>f.demcrs.pop_front().unwrap_or(f.demcr),0xe000_1000=>f.ctrls.pop_front().unwrap_or(f.ctrl),0xe000_1004=>f.cycles.pop_front().unwrap_or(0),_=>panic!("unexpected register"),
    }})}
}
#[path="../../experiments/arm-link-smoke/src/candidate_cycle_observe.rs"]
mod candidate_cycle_observe;
fn set(demcr:u32,ctrl:u32,cycles:&[u32]){FIX.with(|f|*f.borrow_mut()=Fixture{demcr,demcrs:VecDeque::new(),ctrl,ctrls:VecDeque::new(),cycles:cycles.iter().copied().collect(),reads:Vec::new()});}
#[test]
fn reads_only_trace_control_and_counter_and_converts_cycles(){
    set(1<<24,1,&[100,8_100,16_100]);
    assert_eq!(candidate_cycle_observe::candidate_cycle_observe(8_000_000,20_000,2),2);
    FIX.with(|f|assert_eq!(f.borrow().reads,[0xe000_edfc,0xe000_1000,0xe000_1004,0xe000_edfc,0xe000_1000].repeat(3)));
}
#[test]
fn disabled_missing_and_stalled_counters_fail(){
    for (demcr,ctrl,cycles) in [(0,1,vec![]),(1<<24,0,vec![]),(1<<24,1|(1<<25),vec![]),(1<<24,1,vec![10,10])]{
        set(demcr,ctrl,&cycles);
        assert_eq!(candidate_cycle_observe::candidate_cycle_observe(8_000_000,20_000,1),1<<31);
    }
}
#[test]
fn too_large_gap_and_invalid_bounds_are_rejected(){
    set(1<<24,1,&[0,1_001]);
    assert_eq!(candidate_cycle_observe::candidate_cycle_observe(8_000_000,1_000,1),1<<31);
    set(1<<24,1,&[]);
    assert_eq!(candidate_cycle_observe::candidate_cycle_observe(8_000_000,1_000,0),1<<31);
    FIX.with(|f|assert!(f.borrow().reads.is_empty()));
}

#[test]
fn counter_disable_after_start_latches_fault_and_does_not_resume(){
    set(1<<24,1,&[100,8_100]);
    FIX.with(|f|f.borrow_mut().ctrls=VecDeque::from([1,1,0,1]));
    let mut source=candidate_cycle_observe::CycleSource::new(8_000_000,20_000).unwrap();
    assert_eq!(source.sample(),Err(()));
    assert_eq!(source.sample(),Err(()));
    FIX.with(|f|{let f=f.borrow();assert_eq!(f.cycles.len(),1);assert_eq!(f.ctrls.len(),1);});
}

#[test]
fn trace_disable_after_start_latches_without_reading_counter(){
    set(1<<24,1,&[100,8_100]);
    FIX.with(|f|f.borrow_mut().demcrs=VecDeque::from([1<<24,1<<24,0,1<<24]));
    let mut source=candidate_cycle_observe::CycleSource::new(8_000_000,20_000).unwrap();
    assert_eq!(source.sample(),Err(()));assert_eq!(source.sample(),Err(()));
    FIX.with(|f|{let f=f.borrow();assert_eq!(f.cycles.len(),1);assert_eq!(f.demcrs.len(),1);});
}


#[test]
fn availability_loss_after_counter_read_latches_and_never_resumes(){
    for trace_loss in [true,false] {
        set(1<<24,1,&[100,8_100,16_100]);
        FIX.with(|f| {
            let mut f=f.borrow_mut();
            if trace_loss {
                f.demcrs=VecDeque::from([1<<24,1<<24,1<<24,0,1<<24]);
            } else {
                f.ctrls=VecDeque::from([1,1,1,0,1]);
            }
        });
        let mut source=candidate_cycle_observe::CycleSource::new(8_000_000,20_000).unwrap();
        assert_eq!(source.sample(),Err(()));
        let reads=FIX.with(|f|f.borrow().reads.len());
        assert_eq!(source.sample(),Err(()));
        FIX.with(|f|{
            let f=f.borrow();
            assert_eq!(f.reads.len(),reads);
            assert_eq!(f.cycles.len(),1);
        });
    }
}

#[test]
fn availability_loss_during_initial_observation_rejects_source(){
    for bad_ctrl in [0,1|(1<<25)] {
        set(1<<24,1,&[100,8_100]);
        FIX.with(|f|f.borrow_mut().ctrls=VecDeque::from([1,bad_ctrl]));
        assert!(candidate_cycle_observe::CycleSource::new(8_000_000,20_000).is_err());
        FIX.with(|f|assert_eq!(f.borrow().cycles.len(),1));
    }
}


// Simulated task/feed operations: never touch RF or watchdog registers.
use zlink_core::runtime_supervisor::{Fault,Supervisor,Task};
use candidate_cycle_observe::{SupervisedCounter,SupervisedTasks};
#[derive(Default)]
struct Tasks { steps: Vec<Task>, feeds: usize, isolated: bool }
impl SupervisedTasks for Tasks {
    fn step(&mut self, task:Task)->Result<(),Fault>{self.steps.push(task);Ok(())}
    fn feed(&mut self)->bool{self.feeds+=1;true}
    fn isolate(&mut self){self.isolated=true;}
}
#[test]
fn native_counter_drives_simulated_supervisor_across_wrap(){
    let first=u32::MAX-3999;
    let cycles:Vec<u32>=(0..=9).map(|n|first.wrapping_add(n*8000)).collect();
    set(1<<24,1,&cycles);
    let mut backend=SupervisedCounter::start(Tasks::default(),8_000_000,20_000).unwrap();
    let mut supervisor=Supervisor::new(0,20,15,Task::Receiver.mask()|Task::Input.mask()|Task::Display.mask()).unwrap();
    assert_eq!(supervisor.run_cycle(&mut backend),Ok(()));
    let tasks=backend.into_inner().into_tasks();
    assert_eq!(tasks.steps,[Task::Receiver,Task::Input,Task::Display]);
    assert_eq!(tasks.feeds,1);
    assert!(!tasks.isolated);
}
#[test]
fn native_counter_loss_before_second_task_latches_supervisor_fault(){
    set(1<<24,1,&[0,8000,16000,24000,32000]);
    // Initial observation and first three runtime observations succeed;
    // the next pre-task observation sees disabled trace.
    FIX.with(|f|f.borrow_mut().demcrs=VecDeque::from([1<<24;8]).into_iter().chain([0,1<<24]).collect());
    let mut backend=SupervisedCounter::start(Tasks::default(),8_000_000,20_000).unwrap();
    let mut supervisor=Supervisor::new(0,20,15,Task::Receiver.mask()|Task::Input.mask()).unwrap();
    assert_eq!(supervisor.run_cycle(&mut backend),Err(Fault::External));
    assert_eq!(supervisor.run_cycle(&mut backend),Err(Fault::External));
    let tasks=backend.into_inner().into_tasks();
    assert_eq!(tasks.steps,[Task::Receiver]);
    assert_eq!(tasks.feeds,0);
    assert!(tasks.isolated);
}
