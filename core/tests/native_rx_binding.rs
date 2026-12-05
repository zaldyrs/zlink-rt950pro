//! Exercise the actual offline native binding against scripted GPIO pins.
//! No MMIO, radio, wall-clock or electrical behavior is tested here.
use std::{cell::RefCell, collections::VecDeque};
use zlink_core::bk_rx::Chip;

#[derive(Default)]
struct Fixture { bits:VecDeque<bool>, si_bits:VecDeque<bool>, events:Vec<&'static str>, fail_connect:bool }
thread_local! {static FIX:RefCell<Fixture>=RefCell::new(Fixture::default());}
fn event(e:&'static str){FIX.with(|f|f.borrow_mut().events.push(e));}
fn append(v:u16){FIX.with(|f|{let word=u32::from(v)<<1;for i in (0..17).rev(){f.borrow_mut().bits.push_back(word&(1<<i)!=0);}});}
fn id_off(){for word in [0x4829,0x4829,0,0x4829,0x4829,0]{append(word);}}

mod candidate_bk_probe {
    use super::*;
    use zlink_core::bk_probe::Pins;
    pub(crate) struct Wire;
    impl Wire {pub(crate) fn prepare()->Result<Self,()>{event("bk_prepare");Ok(Self)}}
    impl Pins for Wire {
        type Error=();
        fn deselect_all(&mut self)->Result<(),()>{Ok(())}
        fn select(&mut self,_:Chip)->Result<(),()>{Ok(())}
        fn clock(&mut self,_:bool)->Result<(),()>{Ok(())}
        fn data_out(&mut self,_:bool)->Result<(),()>{Ok(())}
        fn release_data(&mut self)->Result<(),()>{Ok(())}
        fn data_in(&mut self)->Result<bool,()>{FIX.with(|f|f.borrow_mut().bits.pop_front().ok_or(()))}
        fn delay_half(&mut self){}
    }
}
mod candidate_si_identity {
    use super::*;
    use zlink_core::si_wire::Pins;
    pub(crate) struct Lines;
    impl Lines {
        pub(crate) fn hold_reset()->bool{event("si_reset");true}
        pub(crate) fn prepare()->Result<Self,()>{event("si_prepare");Ok(Self)}
    }
    impl Pins for Lines {
        type Error=();
        fn scl_low(&mut self,_:bool)->Result<(),()>{Ok(())}
        fn sda_low(&mut self,_:bool)->Result<(),()>{Ok(())}
        fn scl_high(&mut self)->Result<bool,()>{Ok(true)}
        fn sda_high(&mut self)->Result<bool,()>{FIX.with(|f|f.borrow_mut().si_bits.pop_front().ok_or(()))}
        fn reset_pulse(&mut self)->Result<(),()>{Ok(())}
        fn delay_half(&mut self){}
        fn delay_ms(&mut self,_:u32){}
    }
}
mod candidate_mmio {
    use super::*;
    pub(crate) fn candidate_rf_off_mmio()->u32{event("rf_off");0}
    pub(crate) fn candidate_board_prepare()->u32{event("board_prepare");0}
    pub(crate) fn speaker_disable_only()->bool{event("amp_off");true}
}
mod candidate_rx_route {
    use super::*;
    use zlink_core::rx_plan::Path;
    pub(crate) fn isolate()->bool{event("isolate");true}
    pub(crate) fn connect(_:Path)->bool{event("connect");FIX.with(|f|!f.borrow().fail_connect)}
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
