//! Offline integrated snapshot. Intentionally unreachable from reset.
//! No runtime, fault vector integration, physical execution or authorization.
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
