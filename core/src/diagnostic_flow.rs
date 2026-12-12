//! Diagnostic-only startup coordination. No physical safety claims.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status { Wait, Ack, Fail }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Report {
    pub rf: Status,
    pub board: Status,
    pub calibration: Status,
    pub inputs: Status,
    pub snapshot: Option<u32>,
    /// BK0, BK1, SI4732. Acknowledgement means identity only.
    pub receivers: [Status;3],
}
impl Default for Report {
    fn default() -> Self {
        Self { rf: Status::Wait, board: Status::Wait, calibration: Status::Wait,
               inputs: Status::Wait, snapshot: None, receivers: [Status::Wait;3] }
    }
}
pub trait DiagnosticBoard {
    fn rf_off(&mut self) -> bool;
    fn prepare(&mut self) -> bool;
    fn calibration(&mut self, expected: u32) -> bool;
    fn inputs(&mut self) -> Option<u32>;
    fn display(&mut self, report: &Report) -> bool;
    /// Best-effort fallback. Must not be considered proof of physical safety.
    fn fault_inhibit(&mut self);
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome { PrerequisiteFailed, DisplayFailed, DiagnosticShown }

/// A single snapshot. Never activates RF, interprets PTT, or writes storage.
/// Calibration/input failures are diagnostic information, not RF permission.
pub fn run<B: DiagnosticBoard>(board: &mut B, expected: Option<u32>) -> (Outcome, Report) {
    let mut report=Report::default();
    if !board.rf_off() {
        report.rf=Status::Fail;
        board.fault_inhibit();
        return (Outcome::PrerequisiteFailed,report);
    }
    report.rf=Status::Ack;
    if !board.prepare() {
        report.board=Status::Fail;
        board.fault_inhibit();
        return (Outcome::PrerequisiteFailed,report);
    }
    report.board=Status::Ack;
    if let Some(expected)=expected {
        report.calibration=if board.calibration(expected) { Status::Ack } else { Status::Fail };
    }
    report.snapshot=board.inputs();
    report.inputs=if report.snapshot.is_some() { Status::Ack } else { Status::Fail };
    // Recheck the RF-off acknowledgement after the calibration/input
    // operations, before allowing display work. This is still only a backend
    // acknowledgement, not a measurement of PA output or electrical safety.
    if !board.rf_off() {
        report.rf=Status::Fail;
        board.fault_inhibit();
        return (Outcome::PrerequisiteFailed,report);
    }
    if !board.display(&report) {
        board.fault_inhibit();
        return (Outcome::DisplayFailed,report);
    }
    // Display transport may disturb shared board state. Do not report a
    // successful diagnostic unless the backend still acknowledges inhibit.
    if !board.rf_off() {
        report.rf=Status::Fail;
        board.fault_inhibit();
        return (Outcome::PrerequisiteFailed,report);
    }
    (Outcome::DiagnosticShown,report)
}
#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::vec::Vec;
    #[derive(Default)]
    struct Fake { calls:Vec<u8>, fail:u8, fail_second_rf:bool, fail_final_rf:bool }
    impl Fake {
        fn step(&mut self,n:u8)->bool { self.calls.push(n); self.fail!=n }
    }
    impl DiagnosticBoard for Fake {
        fn rf_off(&mut self)->bool {
            let second=self.calls.contains(&1);
            let final_check=self.calls.contains(&5);
            self.step(1) && !(second && self.fail_second_rf) && !(final_check && self.fail_final_rf)
        }
        fn prepare(&mut self)->bool {self.step(2)}
        fn calibration(&mut self,_:u32)->bool {self.step(3)}
        fn inputs(&mut self)->Option<u32> {self.step(4).then_some(7)}
        fn display(&mut self,_:&Report)->bool {self.step(5)}
        fn fault_inhibit(&mut self) {self.calls.push(6);}
    }
    #[test]
    fn success_order_and_missing_fingerprint() {
        let mut f=Fake::default();
        let (result,r)=run(&mut f,None);
        assert_eq!(result,Outcome::DiagnosticShown);
        assert_eq!(r.calibration,Status::Wait);
        assert_eq!(f.calls,[1,2,4,1,5,1]);
        let mut f=Fake::default();
        let (_,r)=run(&mut f,Some(123));
        assert_eq!(r.calibration,Status::Ack);
        assert_eq!(f.calls,[1,2,3,4,1,5,1]);
    }
    #[test]
    fn prerequisites_fail_closed() {
        for fail in [1,2] {
            let mut f=Fake{fail,..Fake::default()};
            let (result,_)=run(&mut f,Some(123));
            assert_eq!(result,Outcome::PrerequisiteFailed);
            assert_eq!(f.calls.len(),usize::from(fail)+1);
            assert_eq!(f.calls.last(),Some(&6));
        }
    }
    #[test]
    fn lost_rf_off_acknowledgement_blocks_display() {
        let mut f=Fake{fail_second_rf:true,..Fake::default()};
        let (result,r)=run(&mut f,Some(123));
        assert_eq!(result,Outcome::PrerequisiteFailed);
        assert_eq!(r.rf,Status::Fail);
        assert_eq!(f.calls,[1,2,3,4,1,6]);
    }
    #[test]
    fn lost_inhibit_after_display_is_not_success() {
        let mut f=Fake{fail_final_rf:true,..Fake::default()};
        let (result,r)=run(&mut f,Some(123));
        assert_eq!(result,Outcome::PrerequisiteFailed);
        assert_eq!(r.rf,Status::Fail);
        assert_eq!(f.calls,[1,2,3,4,1,5,1,6]);
    }
    #[test]
    fn cal_and_input_failure_reported_and_display_failure_retries_inhibit() {
        for fail in [3,4,5] {
            let mut f=Fake{fail,..Fake::default()};
            let (result,r)=run(&mut f,Some(123));
            if fail==5 {
                assert_eq!(result,Outcome::DisplayFailed);
                assert_eq!(f.calls,[1,2,3,4,1,5,6]);
            } else {
                assert_eq!(result,Outcome::DiagnosticShown);
                assert_eq!(f.calls,[1,2,3,4,1,5,1]);
                assert_eq!(if fail==3 {r.calibration} else {r.inputs},Status::Fail);
            }
        }
    }
}

/// Decode the guarded BK probe result and optional SI result. A failed
/// prerequisite or transport cleanup leaves later probes unattempted.
pub fn receiver_status(bk:u32,si:Option<u32>)->[Status;3] {
    if bk & (1<<31)!=0 {return [Status::Fail,Status::Wait,Status::Wait];}
    let flag=|bit|if bk&bit!=0 {Status::Ack}else{Status::Fail};
    [flag(1),flag(2),match (bk,si){(3,Some(0))=>Status::Ack,(3,Some(_))=>Status::Fail,_=>Status::Wait}]
}
#[cfg(test)]
mod receiver_tests {
    use super::*;
    #[test]
    fn identity_report_distinguishes_unattempted_and_failed() {
        assert_eq!(receiver_status(3,Some(0)),[Status::Ack;3]);
        assert_eq!(receiver_status(1,None),[Status::Ack,Status::Fail,Status::Wait]);
        assert_eq!(receiver_status(1,Some(0)),[Status::Ack,Status::Fail,Status::Wait]);
        assert_eq!(receiver_status(1<<31,Some(0)),[Status::Fail,Status::Wait,Status::Wait]);
        assert_eq!(receiver_status(3,Some(3)),[Status::Ack,Status::Ack,Status::Fail]);
    }
}
