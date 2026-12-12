//! Exercise the actual offline native binding against scripted GPIO pins.
//! No MMIO, radio, wall-clock or electrical behavior is tested here.
use std::{cell::RefCell, collections::VecDeque};
use zlink_core::bk_rx::Chip;

#[derive(Default)]
struct Fixture { bits:VecDeque<bool>, si_bits:VecDeque<bool>, input:VecDeque<u32>, cycle:VecDeque<u32>, cycle_demcr:u32, cycle_ctrl:u32, events:Vec<&'static str>, fail_connect:bool, fail_connect_at:Option<usize>, fail_once:Option<&'static str>, fail_after_connect:Option<&'static str>, fail_bk_at:Option<usize>, bk_reads:usize }
thread_local! {static FIX:RefCell<Fixture>=RefCell::new(Fixture::default());}
fn operation(e:&'static str)->bool{FIX.with(|f|{let mut f=f.borrow_mut();f.events.push(e);if f.fail_once==Some(e){f.fail_once=None;false}else if f.fail_after_connect==Some(e)&&f.events.contains(&"connect"){f.fail_after_connect=None;false}else{true}})}
fn append(v:u16){FIX.with(|f|{let word=u32::from(v)<<1;for i in (0..17).rev(){f.borrow_mut().bits.push_back(word&(1<<i)!=0);}});}
fn id_off(){for word in [0x4829,0x4829,0,0x4829,0x4829,0]{append(word);}}

mod candidate_bk_probe {
    use super::*;
    use zlink_core::bk_probe::Pins;
    pub(crate) struct Wire;
    impl Wire {pub(crate) fn prepare()->Result<Self,()>{if operation("bk_prepare"){Ok(Self)}else{Err(())}}}
    impl Pins for Wire {
        type Error=();
        fn deselect_all(&mut self)->Result<(),()>{Ok(())}
        fn select(&mut self,_:Chip)->Result<(),()>{Ok(())}
        fn clock(&mut self,_:bool)->Result<(),()>{Ok(())}
        fn data_out(&mut self,_:bool)->Result<(),()>{Ok(())}
        fn release_data(&mut self)->Result<(),()>{Ok(())}
        fn data_in(&mut self)->Result<bool,()>{FIX.with(|f|{let mut f=f.borrow_mut();f.events.push("bk_read");f.bk_reads+=1;if f.fail_bk_at==Some(f.bk_reads){return Err(());}f.bits.pop_front().ok_or(())})}
        fn delay_half(&mut self){}
    }
}
mod candidate_si_identity {
    use super::*;
    use zlink_core::si_wire::Pins;
    pub(crate) struct Lines;
    impl Lines {
        pub(crate) fn hold_reset()->bool{operation("si_reset")}
        pub(crate) fn prepare()->Result<Self,()>{if operation("si_prepare"){Ok(Self)}else{Err(())}}
    }
    impl Pins for Lines {
        type Error=();
        fn scl_low(&mut self,_:bool)->Result<(),()>{Ok(())}
        fn sda_low(&mut self,_:bool)->Result<(),()>{Ok(())}
        fn scl_high(&mut self)->Result<bool,()>{Ok(true)}
        fn sda_high(&mut self)->Result<bool,()>{FIX.with(|f|{let mut f=f.borrow_mut();f.events.push("si_read");f.si_bits.pop_front().ok_or(())})}
        fn reset_pulse(&mut self)->Result<(),()>{if operation("si_pulse"){Ok(())}else{Err(())}}
        fn delay_half(&mut self){}
        fn delay_ms(&mut self,_:u32){}
    }
}
mod candidate_mmio {
    use super::*;
    pub(crate) fn candidate_rf_off_mmio()->u32{if operation("rf_off"){0}else{1}}
    pub(crate) fn candidate_board_prepare()->u32{if operation("board_prepare"){0}else{1}}
    pub(crate) fn speaker_disable_only()->bool{operation("amp_off")}
}
mod candidate_rx_route {
    use super::*;
    use zlink_core::rx_plan::Path;
    pub(crate) fn isolate()->bool{operation("isolate")}
    pub(crate) fn connect(_:Path)->bool{operation("connect") && FIX.with(|f|{let f=f.borrow();!f.fail_connect && f.fail_connect_at!=Some(f.events.iter().filter(|&&e|e=="connect").count())})}
}
mod fake_cycle {
    use super::*;
    pub(super) fn read(a:usize)->u32{FIX.with(|f|{let mut f=f.borrow_mut();match a{
        0xe000_edfc=>f.cycle_demcr,0xe000_1000=>f.cycle_ctrl,
        0xe000_1004=>f.cycle.pop_front().unwrap_or(0),_=>panic!("unexpected timer address"),
    }})}
}
#[path="../../experiments/arm-link-smoke/src/candidate_cycle_observe.rs"]
mod candidate_cycle_observe;
mod candidate_inputs {
    use super::*;
    pub(crate) fn prepare()->bool{operation("input_prepare")}
    pub(crate) fn sample_prepared()->u32{
        if !operation("input_sample"){return 1<<31;}
        FIX.with(|f|f.borrow_mut().input.pop_front().unwrap_or(1<<31))
    }
}
mod candidate_lcd {
    use super::*;
    use zlink_core::{communication_ui::CommView,panel_transfer::PanelBus,panel_init::PanelControl};
    pub(crate) struct Panel;
    pub(crate) fn open(_:u32,_:u8,_:bool)->Result<Panel,()>{if operation("panel_open"){Ok(Panel)}else{Err(())}}
    impl Panel {
        pub(crate) fn refresh_rx_view(&mut self,view:CommView,previous:&mut Option<CommView>)->bool{
            if !operation("panel_refresh"){*previous=None;return false;}
            if view.dirty_rows(previous.as_ref()).iter().any(Option::is_some){operation("panel_dirty");}
            *previous=Some(view);true
        }
    }
    impl PanelBus for Panel {
        type Error=();
        fn command(&mut self,_:u8)->Result<(),()>{Ok(())}
        fn data(&mut self,_:&[u8])->Result<(),()>{Ok(())}
    }
    impl PanelControl for Panel {
        fn reset(&mut self,_:bool)->Result<(),()>{Ok(())}
        fn delay_ms(&mut self,_:u32)->Result<(),()>{Ok(())}
        fn backlight(&mut self,on:bool)->Result<(),()>{
            if operation(if on{"light_on"}else{"light_off"}){Ok(())}else{Err(())}
        }
    }
}
#[path="../../experiments/arm-link-smoke/src/candidate_rx_session.rs"]
mod candidate_rx_session;

#[test]
fn actual_binding_keeps_one_bk_tune_for_multiple_samples_and_cleans_up(){
    FIX.with(|f|*f.borrow_mut()=Fixture::default());
    id_off();id_off(); // board prepare and Session::start shutdown
    for word in [0,0]{append(word);} // power-off and mode readback
    for value in [0x9f1f,0x0318,0x033a,0x03db,0x03df,0x0210,0x6b5a,0x7400,0,0x4008,0x6042,0x03f0,0x00de]{append(0);append(value);}
    for word in [0x0200,0xbff1,200,200,200,0]{append(word);}
    id_off();
    assert_eq!(candidate_rx_session::candidate_rx_session(145_500_000,0,3),1);
    FIX.with(|f|{
        let f=f.borrow();assert!(f.bits.is_empty());
        assert_eq!(f.events.iter().filter(|&&e|e=="connect").count(),1);
        assert!(f.events.iter().filter(|&&e|e=="isolate").count()>=2);
        assert!(f.events.iter().filter(|&&e|e=="amp_off").count()>=4);
        let isolate=f.events.iter().rposition(|&e|e=="isolate").unwrap();
        assert_eq!(&f.events[isolate-1..isolate+3],&["amp_off","isolate","rf_off","bk_read"]);
    });
}
#[test]
fn route_failure_attempts_shutdown_and_never_samples(){
    FIX.with(|f|*f.borrow_mut()=Fixture{fail_connect:true,..Fixture::default()});
    id_off();id_off();id_off();id_off();
    assert_eq!(candidate_rx_session::candidate_rx_session(145_500_000,0,3),1<<31);
    FIX.with(|f|{let f=f.borrow();
        assert!(f.events.iter().filter(|&&e|e=="isolate").count()>=2);
        assert!(f.events.iter().filter(|&&e|e=="si_reset").count()>=2);
    });
}
#[test]
fn invalid_request_has_no_gpio_activity(){
    FIX.with(|f|*f.borrow_mut()=Fixture::default());
    assert_eq!(candidate_rx_session::candidate_rx_session(145_500_000,0,0),1<<31);
    assert_eq!(candidate_rx_session::candidate_rx_session(145_500_000,99,1),1<<31);
    FIX.with(|f|assert!(f.borrow().events.is_empty()));
}

// Script I2C idle, address ACK and data bytes as observed by the real wire
// transport. This validates sequencing against a simulated receiver only.
fn si_write(command_len:usize){FIX.with(|f|{let mut f=f.borrow_mut();f.si_bits.push_back(true);for _ in 0..=command_len{f.si_bits.push_back(false);}});}
fn si_read(data:&[u8]){FIX.with(|f|{let mut f=f.borrow_mut();f.si_bits.push_back(true);f.si_bits.push_back(false);for byte in data{for i in (0..8).rev(){f.si_bits.push_back(byte&(1<<i)!=0);}}});}
fn si_command(command_len:usize,response:&[u8]){si_write(command_len);si_read(&[0x80]);if !response.is_empty(){si_read(response);}}
#[test]
fn actual_binding_keeps_si_powered_for_multiple_quality_reads_then_stops(){
    FIX.with(|f|*f.borrow_mut()=Fixture::default());
    id_off();id_off();id_off();
    si_read(&[0x80]); // CTS after reset
    si_command(3,&[]); // POWER_UP
    si_command(1,&[0x80,32,0,0,0,0,0,0,0]); // GET_REV
    si_command(6,&[]);si_command(6,&[]); // hard mute and zero volume
    si_command(5,&[]); // FM_TUNE_FREQ
    si_command(1,&[0x81]); // GET_INT_STATUS: tune complete
    si_command(2,&[0x80,0,0x26,0xde,0,0,0,0]); // FM_TUNE_STATUS
    for _ in 0..3 {si_command(2,&[0x80,0,1,0,42,17]);} // FM_RSQ_STATUS
    si_command(1,&[]); // POWER_DOWN
    assert_eq!(candidate_rx_session::candidate_rx_session(99_500_000,2,3),1);
    FIX.with(|f|{let f=f.borrow();assert!(f.bits.is_empty());assert!(f.si_bits.is_empty());
        assert_eq!(f.events.iter().filter(|&&e|e=="connect").count(),1);
        assert!(f.events.iter().filter(|&&e|e=="si_reset").count()>=2);
        let isolate=f.events.iter().rposition(|&e|e=="isolate").unwrap();
        assert_eq!(&f.events[isolate-1..isolate+3],&["amp_off","isolate","rf_off","si_read"]);
    });
}

#[test]
fn actual_binding_runs_si_am_tune_and_poll_without_reinitializing(){
    FIX.with(|f|*f.borrow_mut()=Fixture::default());
    id_off();id_off();id_off();
    si_read(&[0x80]);si_command(3,&[]);
    si_command(1,&[0x80,32,0,0,0,0,0,0,0]);
    si_command(6,&[]);si_command(6,&[]);
    si_command(6,&[]);si_command(1,&[0x81]);
    si_command(2,&[0x80,0,0x1b,0xbc,0,0,0,0]); // 7100 kHz
    for _ in 0..3 {si_command(2,&[0x80,0,1,0,42,17]);}
    si_command(1,&[]);
    assert_eq!(candidate_rx_session::candidate_rx_session(7_100_000,1,3),1);
    FIX.with(|f|{let f=f.borrow();assert!(f.bits.is_empty());assert!(f.si_bits.is_empty());
        assert_eq!(f.events.iter().filter(|&&e|e=="connect").count(),1);
    });
}

#[test]
fn initialization_faults_attempt_all_available_isolation_steps(){
    for failed in ["rf_off","board_prepare","amp_off","bk_prepare","si_prepare"]{
        FIX.with(|f|*f.borrow_mut()=Fixture{fail_once:Some(failed),..Fixture::default()});
        id_off();
        assert_eq!(candidate_rx_session::candidate_rx_session(145_500_000,0,2),1<<31,"{failed}");
        FIX.with(|f|{let f=f.borrow();
            assert!(f.events.contains(&"rf_off"),"{failed}");
            assert!(f.events.contains(&"amp_off"),"{failed}");
            assert!(f.events.contains(&"isolate"),"{failed}");
            assert!(f.events.contains(&"si_reset"),"{failed}");
        });
    }
}
#[test]
fn bk_poll_fault_attempts_route_isolation_and_si_reset(){
    FIX.with(|f|*f.borrow_mut()=Fixture{fail_bk_at:Some(42*17+1),..Fixture::default()});
    id_off();id_off();
    for word in [0,0]{append(word);}
    for value in [0x9f1f,0x0318,0x033a,0x03db,0x03df,0x0210,0x6b5a,0x7400,0,0x4008,0x6042,0x03f0,0x00de]{append(0);append(value);}
    for word in [0x0200,0xbff1,0]{append(word);}
    assert_eq!(candidate_rx_session::candidate_rx_session(145_500_000,0,2),1<<31);
    FIX.with(|f|{let f=f.borrow();let connect=f.events.iter().position(|&e|e=="connect").unwrap();
        assert!(f.events[connect+1..].contains(&"isolate"));
        assert!(f.events[connect+1..].contains(&"si_reset"));
        assert!(f.events[connect+1..].contains(&"amp_off"));
    });
}

#[test]
fn si_nack_attempts_reset_and_isolation_without_enabling_audio(){
    FIX.with(|f|*f.borrow_mut()=Fixture::default());
    id_off();id_off();id_off();id_off();
    FIX.with(|f|{let mut f=f.borrow_mut();f.si_bits.push_back(true);f.si_bits.push_back(true);});
    assert_eq!(candidate_rx_session::candidate_rx_session(99_500_000,2,2),1<<31);
    FIX.with(|f|{let f=f.borrow();let connect=f.events.iter().position(|&e|e=="connect").unwrap();
        assert!(f.events[connect+1..].contains(&"isolate"));
        assert!(f.events[connect+1..].contains(&"si_reset"));
        assert!(f.events[connect+1..].contains(&"amp_off"));
        assert!(f.events.iter().filter(|&&e|e=="si_pulse").count()>=2);
    });
}

fn bk_tune_samples(low:u16,high:u16,count:usize){
    for word in [0,0]{append(word);}
    for value in [0x9f1f,0x0318,0x033a,0x03db,0x03df,0x0210,0x6b5a,0x7400,0,0x4008,0x6042,low,high]{append(0);append(value);}
    for word in [0x0200,0xbff1]{append(word);}
    for _ in 0..count{append(200);}
}
#[test]
fn actual_binding_cycles_three_profiles_sequentially_and_stops(){
    FIX.with(|f|*f.borrow_mut()=Fixture::default());
    id_off();id_off(); // board preparation, then profile A pre-stop
    bk_tune_samples(0x03f0,0x00de,2); // VHF
    append(0);id_off(); // stop A before B
    bk_tune_samples(0x77f0,0x0295,2); // UHF
    append(0);id_off(); // stop B before C
    si_read(&[0x80]);si_command(3,&[]);
    si_command(1,&[0x80,32,0,0,0,0,0,0,0]);
    si_command(6,&[]);si_command(6,&[]);si_command(5,&[]);
    si_command(1,&[0x81]);si_command(2,&[0x80,0,0x26,0xde,0,0,0,0]);
    for _ in 0..2{si_command(2,&[0x80,0,1,0,42,17]);}
    si_command(1,&[]); // SI power-down
    id_off(); // final stop
    assert_eq!(candidate_rx_session::candidate_rx_profile_cycle(),3);
    FIX.with(|f|{let f=f.borrow();assert!(f.bits.is_empty());assert!(f.si_bits.is_empty());
        assert_eq!(f.events.iter().filter(|&&e|e=="connect").count(),3);
        assert!(f.events.iter().filter(|&&e|e=="isolate").count()>=4);
    });
}

#[test]
fn profile_switch_fault_stops_without_trying_remaining_profiles(){
    FIX.with(|f|*f.borrow_mut()=Fixture{fail_connect_at:Some(2),..Fixture::default()});
    id_off();id_off();
    bk_tune_samples(0x03f0,0x00de,2);
    append(0);id_off();id_off();id_off();
    assert_eq!(candidate_rx_session::candidate_rx_profile_cycle(),1<<31);
    FIX.with(|f|{let f=f.borrow();
        assert_eq!(f.events.iter().filter(|&&e|e=="connect").count(),2);
        assert!(f.events.iter().filter(|&&e|e=="isolate").count()>=3);
        assert!(f.events.iter().filter(|&&e|e=="amp_off").count()>=4);
    });
}

#[test]
fn native_ui_loop_selects_profile_and_refreshes_only_changed_view(){
    FIX.with(|f|*f.borrow_mut()=Fixture{input:VecDeque::from([0,0,0,0,2,2,2]),..Fixture::default()});
    id_off();id_off();bk_tune_samples(0x03f0,0x00de,5);
    append(0);id_off();bk_tune_samples(0x77f0,0x0295,1);
    append(0);id_off();
    assert_eq!(candidate_rx_session::candidate_rx_ui_loop(0x210,12_500,6,240_000_000,0xc0,true),6);
    FIX.with(|f|{let f=f.borrow();assert!(f.bits.is_empty());assert!(f.input.is_empty());
        assert_eq!(f.events.iter().filter(|&&e|e=="connect").count(),2);
        assert_eq!(f.events.iter().filter(|&&e|e=="panel_dirty").count(),2);
        assert_eq!(f.events.iter().filter(|&&e|e=="light_on").count(),1);
        assert_eq!(f.events.iter().filter(|&&e|e=="light_off").count(),1);
    });
}
#[test]
fn native_ui_input_or_display_fault_turns_light_off_and_isolates(){
    for fault in ["panel_refresh","input_sample"]{
        FIX.with(|f|*f.borrow_mut()=Fixture{fail_once:Some(fault),input:VecDeque::from([0]),..Fixture::default()});
        id_off();id_off();
        if fault=="panel_refresh"{bk_tune_samples(0x03f0,0x00de,0);append(0);}
        id_off();
        assert_eq!(candidate_rx_session::candidate_rx_ui_loop(0x210,12_500,1,240_000_000,0xc0,true),1<<31);
        FIX.with(|f|{let f=f.borrow();
            assert!(f.events.contains(&"light_off"),"{fault}");
            assert!(f.events.contains(&"isolate"),"{fault}");
            assert!(f.events.contains(&"amp_off"),"{fault}");
        });
    }
}
#[test]
fn invalid_native_ui_config_does_not_touch_gpio(){
    FIX.with(|f|*f.borrow_mut()=Fixture::default());
    for (keys,step,polls,clock) in [(0,12_500,1,240_000_000),(0x210,0,1,240_000_000),
        (0x210,12_500,0,240_000_000),(0x210,12_500,1,0)]{
        assert_eq!(candidate_rx_session::candidate_rx_ui_loop(keys,step,polls,clock,0xc0,true),1<<31);
    }
    FIX.with(|f|assert!(f.borrow().events.is_empty()));
}

#[test]
fn native_ui_encoder_tunes_once_after_complete_detent(){
    FIX.with(|f|*f.borrow_mut()=Fixture{input:VecDeque::from([0,1<<16,3<<16,2<<16,0]),..Fixture::default()});
    id_off();id_off();bk_tune_samples(0x03f0,0x00de,3);
    append(0);id_off();bk_tune_samples(0x08d2,0x00de,1);
    append(0);id_off();
    assert_eq!(candidate_rx_session::candidate_rx_ui_loop(0x210,12_500,4,240_000_000,0xc0,true),4);
    FIX.with(|f|{let f=f.borrow();assert!(f.bits.is_empty());
        assert_eq!(f.events.iter().filter(|&&e|e=="connect").count(),2);
        assert_eq!(f.events.iter().filter(|&&e|e=="panel_dirty").count(),2);
        assert!(f.events.contains(&"light_off"));
    });
}
#[test]
fn native_ui_initialization_and_backlight_errors_attempt_safe_shutdown(){
    for fault in ["input_prepare","panel_open","light_on","light_off"]{
        FIX.with(|f|*f.borrow_mut()=Fixture{fail_once:Some(fault),input:VecDeque::from([0,0]),..Fixture::default()});
        id_off();
        if fault=="light_on"||fault=="light_off"{
            id_off();bk_tune_samples(0x03f0,0x00de,usize::from(fault=="light_off"));append(0);
        }
        id_off();
        assert_eq!(candidate_rx_session::candidate_rx_ui_loop(0x210,12_500,1,240_000_000,0xc0,true),1<<31,"{fault}");
        FIX.with(|f|{let f=f.borrow();
            assert!(f.events.contains(&"isolate"),"{fault}");assert!(f.events.contains(&"amp_off"),"{fault}");
            if fault=="light_on"||fault=="light_off"{assert!(f.events.contains(&"light_off"),"{fault}");}
        });
    }
}
#[test]
fn native_ui_power_sense_ends_exercise_without_tuning(){
    FIX.with(|f|*f.borrow_mut()=Fixture{input:VecDeque::from([1<<18]),..Fixture::default()});
    id_off();id_off();
    assert_eq!(candidate_rx_session::candidate_rx_ui_loop(0x210,12_500,1,240_000_000,0xc0,true),0);
    FIX.with(|f|{let f=f.borrow();assert!(!f.events.contains(&"connect"));
        assert!(f.events.contains(&"light_off"));assert!(f.events.contains(&"isolate"));});
}

#[test]
fn native_ui_timed_uses_advancing_counter_and_stops_cleanly(){
    FIX.with(|f|*f.borrow_mut()=Fixture{input:VecDeque::from([0,0,0]),
        cycle:(0..16).map(|n|100+n*240_000).collect(),cycle_demcr:1<<24,cycle_ctrl:1,..Fixture::default()});
    id_off();id_off();bk_tune_samples(0x03f0,0x00de,2);append(0);id_off();
    assert_eq!(candidate_rx_session::candidate_rx_ui_timed(0x210,12_500,2,240_000_000,0xc0,true,500_000),2);
    FIX.with(|f|{let f=f.borrow();assert!(f.bits.is_empty());assert!(f.cycle.is_empty());
        assert!(f.events.contains(&"light_off"));assert!(f.events.contains(&"isolate"));});
}
#[test]
fn native_ui_timing_gap_or_stall_turns_off_light_and_isolates(){
    for second in [100,1_000_100]{
        FIX.with(|f|*f.borrow_mut()=Fixture{input:VecDeque::from([0,0]),
            cycle:VecDeque::from([100,second]),cycle_demcr:1<<24,cycle_ctrl:1,..Fixture::default()});
        id_off();id_off();bk_tune_samples(0x03f0,0x00de,0);append(0);id_off();
        assert_eq!(candidate_rx_session::candidate_rx_ui_timed(0x210,12_500,1,240_000_000,0xc0,true,500_000),1<<31);
        FIX.with(|f|{let f=f.borrow();assert!(f.events.contains(&"light_off"));
            assert!(f.events.contains(&"isolate"));assert!(f.events.contains(&"amp_off"));});
    }
}
#[test]
fn native_ui_disabled_counter_isolates_without_tuning(){
    FIX.with(|f|*f.borrow_mut()=Fixture::default());id_off();id_off();
    assert_eq!(candidate_rx_session::candidate_rx_ui_timed(0x210,12_500,1,240_000_000,0xc0,true,500_000),1<<31);
    FIX.with(|f|{let f=f.borrow();assert!(!f.events.contains(&"connect"));
        assert!(f.events.contains(&"light_off"));assert!(f.events.contains(&"isolate"));});
}

#[test]
fn native_ui_rejects_counter_gap_after_receiver_read_before_display_update(){
    FIX.with(|f|*f.borrow_mut()=Fixture{input:VecDeque::from([0,0]),
        cycle:(0..=8).map(|n|100+n*240_000+if n==8{520_000}else{0}).collect(),cycle_demcr:1<<24,cycle_ctrl:1,..Fixture::default()});
    id_off();id_off();bk_tune_samples(0x03f0,0x00de,1);append(0);id_off();id_off();
    assert_eq!(candidate_rx_session::candidate_rx_ui_timed(0x210,12_500,1,240_000_000,0xc0,true,500_000),1<<31);
    FIX.with(|f|{let f=f.borrow();assert!(f.events.contains(&"light_off"));
        assert!(f.events.contains(&"isolate"));assert_eq!(f.events.iter().filter(|&&e|e=="panel_refresh").count(),1);assert!(f.cycle.is_empty());});
}

#[test]
fn native_ui_rejects_slow_receiver_read_even_if_counter_gap_is_allowed(){
    FIX.with(|f|*f.borrow_mut()=Fixture{input:VecDeque::from([0,0]),
        cycle:(0..=9).map(|n|100+n*240_000+if n>=8{480_000}else{0}).collect(),cycle_demcr:1<<24,cycle_ctrl:1,..Fixture::default()});
    id_off();id_off();bk_tune_samples(0x03f0,0x00de,1);append(0);id_off();id_off();
    assert_eq!(candidate_rx_session::candidate_rx_ui_timed(0x210,12_500,1,240_000_000,0xc0,true,1_000_000),1<<31);
    FIX.with(|f|{let f=f.borrow();assert!(f.events.contains(&"light_off"));
        assert!(f.events.contains(&"isolate"));assert_eq!(f.events.iter().filter(|&&e|e=="panel_refresh").count(),1);assert_eq!(f.cycle.len(),1);});
}

#[test]
fn native_timed_watch_rotates_on_weak_sample_and_stops(){
    FIX.with(|f|*f.borrow_mut()=Fixture{input:VecDeque::from([0,0]),
        cycle:(0..11).map(|n|100+n*240_000).collect(),cycle_demcr:1<<24,cycle_ctrl:1,..Fixture::default()});
    id_off();id_off();bk_tune_samples(0x03f0,0x00de,0);append(0);
    append(0);id_off();bk_tune_samples(0x77f0,0x0295,0);append(0);id_off();
    assert_eq!(candidate_rx_session::candidate_rx_ui_watch(0x210,12_500,1,240_000_000,0xc0,true,500_000,6,10),1);
    FIX.with(|f|{let f=f.borrow();assert!(f.bits.is_empty());assert!(f.cycle.is_empty());
        assert_eq!(f.events.iter().filter(|&&e|e=="connect").count(),2);
        assert_eq!(f.events.iter().filter(|&&e|e=="panel_dirty").count(),2);
        assert!(f.events.contains(&"light_off"));assert!(f.events.contains(&"isolate"));});
}
#[test]
fn native_timed_watch_rejects_zero_dwell_or_hold_before_io(){
    FIX.with(|f|*f.borrow_mut()=Fixture::default());
    for (dwell,hold) in [(0,10),(10,0)]{
        assert_eq!(candidate_rx_session::candidate_rx_ui_watch(0x210,12_500,1,240_000_000,0xc0,true,500_000,dwell,hold),1<<31);
    }
    FIX.with(|f|assert!(f.borrow().events.is_empty()));
}

#[test]
fn native_si_gain_cycles_keep_amplifiers_disabled_and_restore_zero(){
    for am in [false,true]{
        FIX.with(|f|*f.borrow_mut()=Fixture::default());
        id_off();id_off();
        si_read(&[0x80]);si_command(3,&[]);
        si_command(1,&[0x80,32,0,0,0,0,0,0,0]);
        si_command(6,&[]);si_command(6,&[]);
        si_command(if am{6}else{5},&[]);si_command(1,&[0x81]);
        si_command(2,if am{&[0x80,0,0x1b,0xbc,0,0,0,0]}else{&[0x80,0,0x26,0xde,0,0,0,0]});
        for _ in 0..10{for _ in 0..4{si_command(6,&[]);}}
        si_command(1,&[]);
        assert_eq!(candidate_rx_session::candidate_si_gain_cycle(if am{7_100_000}else{99_500_000},am,10,10),10);
        FIX.with(|f|{let f=f.borrow();assert!(f.bits.is_empty());assert!(f.si_bits.is_empty());
            assert_eq!(f.events.iter().filter(|&&e|e=="connect").count(),1);
            assert_eq!(f.events.iter().filter(|&&e|e=="amp_off").count(),12);
            assert!(f.events.contains(&"isolate"));assert!(f.events.contains(&"si_reset"));});
    }
}
#[test]
fn native_si_gain_cycle_rejects_invalid_requests_before_io(){
    FIX.with(|f|*f.borrow_mut()=Fixture::default());
    for (hz,am,percent,cycles) in [(99_500_000,false,0,1),(99_500_000,false,21,1),(99_500_000,false,10,0),(99_500_000,false,10,17),(145_500_000,false,10,1)]{
        assert_eq!(candidate_rx_session::candidate_si_gain_cycle(hz,am,percent,cycles),1<<31);
    }
    FIX.with(|f|assert!(f.borrow().events.is_empty()));
}

#[test]
fn checked_bk_both_chips_complete_64_samples_without_retuning(){
    for (hz,low,high) in [(145_500_000,0x03f0,0x00de),(433_500_000,0x77f0,0x0295)]{
        FIX.with(|f|*f.borrow_mut()=Fixture::default());
        id_off();bk_tune_samples(low,high,0);
        for _ in 0..64{for word in [0xbff1,0,low,high,0x6042,0,200]{append(word);}}
        append(0);id_off();
        assert_eq!(candidate_rx_session::candidate_bk_checked_monitor(hz,64),64);
        FIX.with(|f|{let f=f.borrow();assert!(f.bits.is_empty());
            assert_eq!(f.events.iter().filter(|&&e|e=="connect").count(),1);
            assert_eq!(f.events.iter().filter(|&&e|e=="amp_off").count(),66);
            assert!(f.events.contains(&"isolate"));assert!(f.events.contains(&"si_reset"));});
    }
}
#[test]
fn checked_bk_both_chips_reject_each_mismatched_register(){
    for (hz,low,high) in [(145_500_000,0x03f0,0x00de),(433_500_000,0x77f0,0x0295)]{
        let expected=[0xbff1,0,low,high,0x6042,0];
        for fault in 0..expected.len(){
            FIX.with(|f|*f.borrow_mut()=Fixture::default());
            id_off();bk_tune_samples(low,high,0);
            for (i,&word) in expected.iter().enumerate().take(fault+1){append(if i==fault{word^1}else{word});}
            append(0);id_off();
            assert_eq!(candidate_rx_session::candidate_bk_checked_monitor(hz,2),1<<31);
            FIX.with(|f|{let f=f.borrow();assert!(f.bits.is_empty());
                assert_eq!(f.events.iter().filter(|&&e|e=="connect").count(),1);
                assert!(f.events.contains(&"isolate"));assert!(f.events.contains(&"si_reset"));});
        }
    }
}
#[test]
fn checked_bk_rejects_invalid_requests_before_io(){
    FIX.with(|f|*f.borrow_mut()=Fixture::default());
    for (hz,count) in [(145_500_000,0),(433_500_000,65),(0,1),(7_100_000,1)]{
        assert_eq!(candidate_rx_session::candidate_bk_checked_monitor(hz,count),1<<31);
    }
    FIX.with(|f|assert!(f.borrow().events.is_empty()));
}

#[test]
fn native_bk_gain_cycles_both_chips_remain_muted(){
    for (hz,low,high) in [(145_500_000,0x03f0,0x00de),(433_500_000,0x77f0,0x0295)]{
        FIX.with(|f|*f.borrow_mut()=Fixture::default());
        id_off();bk_tune_samples(low,high,0);
        for _ in 0..10{
            for gain in [0xb04f,0xb00f]{
                for word in [0xbff1,0,low,high,0x6042,0,gain]{append(word);}
            }
        }
        append(0);id_off();
        assert_eq!(candidate_rx_session::candidate_bk_gain_cycle(hz,10,10),10);
        FIX.with(|f|{let f=f.borrow();assert!(f.bits.is_empty());
            assert_eq!(f.events.iter().filter(|&&e|e=="connect").count(),1);
            assert_eq!(f.events.iter().filter(|&&e|e=="amp_off").count(),12);
            assert!(f.events.contains(&"isolate"));assert!(f.events.contains(&"si_reset"));});
    }
}
#[test]
fn native_bk_gain_refuses_unmuted_configuration_and_isolates(){
    for (hz,low,high) in [(145_500_000,0x03f0,0x00de),(433_500_000,0x77f0,0x0295)]{
        FIX.with(|f|*f.borrow_mut()=Fixture::default());
        id_off();bk_tune_samples(low,high,0);
        for word in [0xbff1,0,low,high,0x6142]{append(word);}
        append(0);id_off();
        assert_eq!(candidate_rx_session::candidate_bk_gain_cycle(hz,10,10),1<<31);
        FIX.with(|f|{let f=f.borrow();assert!(f.bits.is_empty());
            assert!(f.events.contains(&"isolate"));assert!(f.events.contains(&"si_reset"));});
    }
}
#[test]
fn native_bk_gain_rejects_readback_mismatch_and_attempts_board_cleanup(){
    for (hz,low,high) in [(145_500_000,0x03f0,0x00de),(433_500_000,0x77f0,0x0295)]{
        FIX.with(|f|*f.borrow_mut()=Fixture::default());
        id_off();bk_tune_samples(low,high,0);
        for word in [0xbff1,0,low,high,0x6042,0,0xb05f]{append(word);}
        assert_eq!(candidate_rx_session::candidate_bk_gain_cycle(hz,10,1),1<<31);
        FIX.with(|f|{let f=f.borrow();assert!(f.bits.is_empty());
            assert!(f.events.contains(&"isolate"));assert!(f.events.contains(&"si_reset"));
            assert!(f.events.iter().filter(|&&e|e=="amp_off").count()>=3);});
    }
}
#[test]
fn native_bk_gain_rejects_invalid_requests_without_io(){
    FIX.with(|f|*f.borrow_mut()=Fixture::default());
    for (hz,percent,cycles) in [(145_500_000,0,1),(433_500_000,21,1),(145_500_000,10,0),(433_500_000,10,17),(0,10,1),(27_000_000,10,1)]{
        assert_eq!(candidate_rx_session::candidate_bk_gain_cycle(hz,percent,cycles),1<<31);
    }
    FIX.with(|f|assert!(f.borrow().events.is_empty()));
}

#[test]
fn native_bk_gain_accepts_nfm_at_fm_broadcast_frequency_in_simulation(){
    FIX.with(|f|*f.borrow_mut()=Fixture::default());
    id_off();bk_tune_samples(0xd330,0x0097,0);
    for gain in [0xb04f,0xb00f]{
        for word in [0xbff1,0,0xd330,0x0097,0x6042,0,gain]{append(word);}
    }
    append(0);id_off();
    assert_eq!(candidate_rx_session::candidate_bk_gain_cycle(99_500_000,10,1),1);
    FIX.with(|f|{let f=f.borrow();assert!(f.bits.is_empty());
        assert_eq!(f.events.iter().filter(|&&e|e=="connect").count(),1);
        assert!(f.events.contains(&"isolate"));assert!(f.events.contains(&"si_reset"));});
}


#[test]
fn supervised_native_muted_rx_cycles(){
    FIX.with(|f|*f.borrow_mut()=Fixture{
        cycle:(0..18).map(|n|100+n*240_000).collect(),
        cycle_demcr:1<<24,cycle_ctrl:1,..Fixture::default()});
    id_off();id_off();bk_tune_samples(0x03f0,0x00de,2);
    append(0);id_off();
    assert_eq!(candidate_rx_session::candidate_supervised_rx_test(240_000_000,500_000,2),2);
    FIX.with(|f|{
        let f=f.borrow();
        assert!(f.bits.is_empty());assert!(f.cycle.is_empty());
        assert_eq!(f.events.iter().filter(|&&e|e=="connect").count(),1);
        assert!(f.events.contains(&"amp_off"));assert!(f.events.contains(&"isolate"));
    });
}
#[test]
fn supervised_native_rx_rejects_disabled_counter_before_board_access(){
    FIX.with(|f|*f.borrow_mut()=Fixture::default());
    assert_eq!(candidate_rx_session::candidate_supervised_rx_test(240_000_000,500_000,2),1<<31);
    FIX.with(|f|assert!(f.borrow().events.is_empty()));
}


#[test]
fn supervised_native_si_am_fm(){
    for mode in [2,3] {
        FIX.with(|f|*f.borrow_mut()=Fixture{
            cycle:(0..18).map(|n|100+n*240_000).collect(),
            cycle_demcr:1<<24,cycle_ctrl:1,..Fixture::default()});
        id_off();id_off();id_off();
        si_read(&[0x80]);si_command(3,&[]);
        si_command(1,&[0x80,32,0,0,0,0,0,0,0]);
        si_command(6,&[]);si_command(6,&[]);
        if mode==2{
            si_command(5,&[]);si_command(1,&[0x81]);
            si_command(2,&[0x80,0,0x26,0xde,0,0,0,0]);
        }else{
            si_command(6,&[]);si_command(1,&[0x81]);
            si_command(2,&[0x80,0,0x1b,0xbc,0,0,0,0]);
        }
        for _ in 0..2{si_command(2,&[0x80,0,1,0,42,17]);}
        si_command(1,&[]);
        assert_eq!(candidate_rx_session::candidate_supervised_rx_mode_test(240_000_000,500_000,2,mode),2);
        FIX.with(|f|{let f=f.borrow();
            assert!(f.bits.is_empty());assert!(f.si_bits.is_empty());assert!(f.cycle.is_empty());
            assert_eq!(f.events.iter().filter(|&&e|e=="connect").count(),1);
            assert!(f.events.contains(&"amp_off"));assert!(f.events.contains(&"isolate"));
            assert!(f.events.contains(&"si_reset"));
        });
    }
}
#[test]
fn supervised_native_bk_uhf_cycles(){
    FIX.with(|f|*f.borrow_mut()=Fixture{
        cycle:(0..18).map(|n|100+n*240_000).collect(),
        cycle_demcr:1<<24,cycle_ctrl:1,..Fixture::default()});
    id_off();id_off();bk_tune_samples(0x77f0,0x0295,2);
    append(0);id_off();
    assert_eq!(candidate_rx_session::candidate_supervised_rx_mode_test(240_000_000,500_000,2,1),2);
    FIX.with(|f|{let f=f.borrow();assert!(f.bits.is_empty());assert!(f.cycle.is_empty());
        assert!(f.events.contains(&"isolate"));});
}
#[test]
fn supervised_native_rx_counter_fault_before_sample_attempts_cleanup(){
    for second in [100,1_000_100] {
        FIX.with(|f|*f.borrow_mut()=Fixture{
            cycle:VecDeque::from([100,240_100,480_100,720_100,if second==100{720_100}else{1_720_100}]),cycle_demcr:1<<24,cycle_ctrl:1,..Fixture::default()});
        id_off();id_off();bk_tune_samples(0x03f0,0x00de,0);
        append(0);id_off();
        assert_eq!(candidate_rx_session::candidate_supervised_rx_test(240_000_000,500_000,1),1<<31);
        FIX.with(|f|{let f=f.borrow();
            assert!(f.bits.is_empty());assert!(f.cycle.is_empty());
            let connect=f.events.iter().position(|&e|e=="connect").unwrap();
            assert!(f.events[connect+1..].contains(&"isolate"));
            assert!(f.events[connect+1..].contains(&"amp_off"));
            assert!(f.events[connect+1..].contains(&"si_reset"));
        });
    }
}


#[test]
fn supervised_native_rx_shutdown_failure_is_not_reported_as_success(){
    for fault in ["isolate","rf_off","si_reset"]{
        FIX.with(|f|*f.borrow_mut()=Fixture{
            cycle:(0..11).map(|n|100+n*240_000).collect(),
            cycle_demcr:1<<24,cycle_ctrl:1,fail_after_connect:Some(fault),..Fixture::default()});
        id_off();id_off();bk_tune_samples(0x03f0,0x00de,1);
        append(0);id_off();
        assert_eq!(candidate_rx_session::candidate_supervised_rx_test(240_000_000,500_000,1),1<<31,"{fault}");
        FIX.with(|f|{let f=f.borrow();
            assert!(f.fail_after_connect.is_none());
            assert!(f.cycle.is_empty());
            let connect=f.events.iter().position(|&e|e=="connect").unwrap();
            let tail=&f.events[connect+1..];
            assert!(tail.contains(&"amp_off"));assert!(tail.contains(&"isolate"));
            assert!(tail.contains(&"rf_off"));assert!(tail.contains(&"si_reset"));
        });
    }
}


#[test]
fn supervised_native_startup_rejects_stall_before_board_access(){
    FIX.with(|f|*f.borrow_mut()=Fixture{cycle:VecDeque::from([100,100]),
        cycle_demcr:1<<24,cycle_ctrl:1,..Fixture::default()});
    assert_eq!(candidate_rx_session::candidate_supervised_rx_test(240_000_000,500_000,1),1<<31);
    FIX.with(|f|{let f=f.borrow();assert!(f.events.is_empty());assert!(f.cycle.is_empty());});
}
#[test]
fn supervised_native_startup_rejects_gap_after_prepare_before_tuning(){
    FIX.with(|f|*f.borrow_mut()=Fixture{cycle:VecDeque::from([100,240_100,1_240_100]),
        cycle_demcr:1<<24,cycle_ctrl:1,..Fixture::default()});
    id_off();id_off();
    assert_eq!(candidate_rx_session::candidate_supervised_rx_test(240_000_000,500_000,1),1<<31);
    FIX.with(|f|{let f=f.borrow();assert!(f.bits.is_empty());
        assert!(!f.events.contains(&"connect"));assert!(f.events.contains(&"isolate"));});
}
#[test]
fn supervised_native_startup_rejects_gap_after_tune(){
    FIX.with(|f|*f.borrow_mut()=Fixture{cycle:VecDeque::from([100,240_100,480_100,1_480_100]),
        cycle_demcr:1<<24,cycle_ctrl:1,..Fixture::default()});
    id_off();id_off();bk_tune_samples(0x03f0,0x00de,0);append(0);id_off();
    assert_eq!(candidate_rx_session::candidate_supervised_rx_test(240_000_000,500_000,1),1<<31);
    FIX.with(|f|{let f=f.borrow();assert!(f.bits.is_empty());
        let connect=f.events.iter().position(|&e|e=="connect").unwrap();
        assert!(f.events[connect+1..].contains(&"isolate"));});
}
