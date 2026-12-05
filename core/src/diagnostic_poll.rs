//! Diagnostic polling model, with no hardware access or RF permissions.
//! Samples are raw reference input positions. Three consecutive power-off
//! observations request shutdown; this is a sample count, not a timed debounce.
use crate::diagnostic_flow::{Report, Status};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action { Idle, Refresh, Shutdown, Fault }
#[derive(Default)]
pub struct PollState { off_count:u8, stopped:bool }
impl PollState {
    pub fn update(&mut self, report:&mut Report, raw:Option<u32>)->Action {
        if self.stopped {return Action::Idle;}
        let Some(raw)=raw else {
            report.inputs=Status::Fail;
            report.snapshot=None;
            self.stopped=true;
            return Action::Fault;
        };
        if raw & (1<<18)!=0 {self.off_count=self.off_count.saturating_add(1);}
        else {self.off_count=0;}
        if self.off_count>=3 {
            self.stopped=true;
            return Action::Shutdown;
        }
        let changed=report.snapshot!=Some(raw)||report.inputs!=Status::Ack;
        report.inputs=Status::Ack;
        report.snapshot=Some(raw);
        if changed {Action::Refresh} else {Action::Idle}
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refresh_only_on_changes() {
        let mut p=PollState::default();let mut r=Report::default();
        assert_eq!(p.update(&mut r,Some(0)),Action::Refresh);
        assert_eq!(p.update(&mut r,Some(0)),Action::Idle);
        assert_eq!(p.update(&mut r,Some(0x10001)),Action::Refresh);
    }
    #[test]
    fn shutdown_requires_three_consecutive_samples_and_latches() {
        let mut p=PollState::default();let mut r=Report::default();let off=Some(1<<18);
        assert_eq!(p.update(&mut r,off),Action::Refresh);
        assert_eq!(p.update(&mut r,Some(0)),Action::Refresh);
        assert_eq!(p.update(&mut r,off),Action::Refresh);
        assert_eq!(p.update(&mut r,off),Action::Idle);
        assert_eq!(p.update(&mut r,off),Action::Shutdown);
        assert_eq!(p.update(&mut r,Some(0)),Action::Idle);
    }
    #[test]
    fn sampling_failure_stops_and_clears_snapshot() {
        let mut p=PollState::default();let mut r=Report::default();
        p.update(&mut r,Some(1));
        assert_eq!(p.update(&mut r,None),Action::Fault);
        assert_eq!(r.inputs,Status::Fail);
        assert_eq!(r.snapshot,None);
        assert_eq!(p.update(&mut r,Some(1)),Action::Idle);
    }
}
