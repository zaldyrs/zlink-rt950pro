//! Offline integrated snapshot. Linked from the guarded native reset.
//! No physical execution or authorization. No operational RF or storage writes.
use zlink_core::diagnostic_flow::{self, DiagnosticBoard, Outcome, Report};
use super::{candidate_mmio, candidate_lcd, candidate_spi, candidate_inputs};

struct Board { clock:u32, madctl:u8, invert:bool }
impl DiagnosticBoard for Board {
    fn rf_off(&mut self)->bool {candidate_mmio::candidate_rf_off_mmio()==0}
    fn prepare(&mut self)->bool {candidate_mmio::candidate_board_prepare()==0}
    fn calibration(&mut self,expected:u32)->bool {candidate_spi::candidate_calibration_mmio(expected)==0}
    fn inputs(&mut self)->Option<u32> {
        let raw=candidate_inputs::candidate_inputs_mmio();
        (raw & (1<<31)==0).then_some(raw)
    }
    fn display(&mut self,report:&Report)->bool {
        candidate_lcd::show_report(self.clock,self.madctl,self.invert,report)
    }
    fn fault_inhibit(&mut self) {let _=candidate_mmio::candidate_rf_off_mmio();}
}

/// Reference-only entry for link/disassembly; no valid model tags.
/// All configuration is explicitly supplied by caller.
#[unsafe(no_mangle)]
#[unsafe(link_section = ".offline_candidate")]
pub extern "C" fn candidate_diagnostic_snapshot(clock:u32,madctl:u8,invert:bool,has_expected:bool,expected:u32)->u32 {
    let mut board=Board{clock,madctl,invert};
    let (outcome,_)=diagnostic_flow::run(&mut board,has_expected.then_some(expected));
    match outcome {Outcome::PrerequisiteFailed=>1,Outcome::DisplayFailed=>2,Outcome::DiagnosticShown=>0}
}

/// Native diagnostic loop candidate. This ELF is deliberately non-installable.
/// CRC is optional and may be provided only via a local private build.
/// No watchdog servicing, timing calibration, JTAG remap or RF proof yet.
#[unsafe(no_mangle)]
#[unsafe(link_section = ".offline_candidate")]
pub extern "C" fn candidate_native_diagnostic() -> u32 {
    use zlink_core::diagnostic_flow::Status;
    use zlink_core::diagnostic_poll::{Action,PollState};
    use zlink_core::panel_init::PanelControl;
    // Native reset has requested RF-off and board control. Repeat RF-off
    // acknowledgement before any optional calibration or input operation.
    if candidate_mmio::candidate_rf_off_mmio()!=0 {return 1;}
    let mut report=Report {rf:Status::Ack,board:Status::Ack,..Report::default()};
    if let Some(expected)=local_crc() {
        report.calibration=if candidate_spi::candidate_calibration_mmio(expected)==0 {Status::Ack} else {Status::Fail};
    }
    if !candidate_inputs::prepare() {return 2;}
    let raw=candidate_inputs::sample_prepared();
    if raw & (1<<31)!=0 {return 2;}
    report.snapshot=Some(raw);report.inputs=Status::Ack;
    // Mirror the tested core's second inhibit acknowledgement before LCD work.
    if candidate_mmio::candidate_rf_off_mmio()!=0 {return 1;}
    let Ok(mut panel)=candidate_lcd::open(240_000_000,0xc0,true) else {return 3;};
    if !panel.draw_report(&report,0,320) {let _=panel.backlight(false);return 3;}
    if candidate_mmio::candidate_rf_off_mmio()!=0 {let _=panel.backlight(false);return 1;}
    if panel.backlight(true).is_err() {return 3;}
    if candidate_mmio::candidate_rf_off_mmio()!=0 {let _=panel.backlight(false);return 1;}
    let mut poll=PollState::default();
    loop {
        let raw=candidate_inputs::sample_prepared();
        match poll.update(&mut report,(raw & (1<<31)==0).then_some(raw)) {
            Action::Idle=>{},
            // Input status row and raw data only.
            Action::Refresh=>{
                if candidate_mmio::candidate_rf_off_mmio()!=0 {let _=panel.backlight(false);return 1;}
                if !panel.draw_report(&report,138,240) {let _=panel.backlight(false);return 3;}
                if candidate_mmio::candidate_rf_off_mmio()!=0 {let _=panel.backlight(false);return 1;}
            },
            Action::Fault=>{let _=panel.backlight(false);return 2;},
            Action::Shutdown=>{
                let _=panel.backlight(false);
                if !candidate_mmio::shutdown() {return 4;}
                // No further GPIO activity after releasing power.
                loop {core::hint::spin_loop();}
            }
        }
        if panel.delay_ms(10).is_err(){let _=panel.backlight(false);return 3;}
    }
}

fn local_crc()->Option<u32> {
    // Build script validates exact eight hexadecimal characters.
    option_env!("ZLINK_LOCAL_CAL_CRC").and_then(|s|u32::from_str_radix(s,16).ok())
}

/// Separate offline diagnostic exercise, not the normal reset path.
/// Must not run on hardware: oscillator/loop timing and watchdog are open.
/// Do not continue to the SI probe unless both BK identities responded and
/// the RF-off register operation succeeds again.
#[unsafe(no_mangle)]
#[unsafe(link_section=".offline_candidate")]
pub extern "C" fn candidate_receiver_report()->u32{
    if candidate_mmio::candidate_rf_off_mmio()!=0 || candidate_mmio::candidate_board_prepare()!=0{return 1;}
    let bk=super::candidate_bk_probe::candidate_bk_readonly_probe();
    // A successful BK identity alone does not establish that RF is isolated.
    if candidate_mmio::candidate_rf_off_mmio()!=0{return 2;}
    let si=if bk==3 {Some(super::candidate_si_identity::candidate_si_identity(false))}else{None};
    if candidate_mmio::candidate_rf_off_mmio()!=0{return 2;}
    let report=Report{rf:diagnostic_flow::Status::Ack,board:diagnostic_flow::Status::Ack,
        receivers:diagnostic_flow::receiver_status(bk,si),..Report::default()};
    let shown=candidate_lcd::show_report(240_000_000,0xc0,true,&report);
    if candidate_mmio::candidate_rf_off_mmio()!=0{return 2;}
    if shown{0}else{3}
}
