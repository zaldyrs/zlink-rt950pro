//! Executes the abstract startup model against a caller-supplied backend.
//!
//! No backend for a real board exists. A successful backend result is only a
//! caller assertion; it is not evidence of an electrically safe RF path.

use crate::startup::{Startup, StartupAction, StartupStatus};

/// Abstract operations for the startup model. This interface exposes no TX
/// enable operation and does not itself prevent a backend from doing harm.
pub trait StartupBackend {
    type Error;

    fn perform(&mut self, action: StartupAction) -> Result<(), Self::Error>;
}

#[derive(Debug, Eq, PartialEq)]
pub enum StartupReport<E> {
    Ready,
    Failed {
        failed_at: StartupAction,
        error: E,
        inhibit_retry_error: Option<E>,
    },
}

/// Run the model from its first action. On any failure, attempt the model's
/// inhibit retry exactly once, then return without running further actions.
/// This cannot enforce behavior inside a backend or before the model runs.
pub fn run_startup<B: StartupBackend>(backend: &mut B) -> StartupReport<B::Error> {
    let mut model = Startup::new();
    loop {
        // The model begins pending, advances deterministically, and terminates
        // below on Ready or after the one recovery attempt.
        let action = model.next_action().expect("startup model must be pending");
        match backend.perform(action) {
            Ok(()) => {
                model.record(action, true).expect("model action must match");
                if model.status() == StartupStatus::Ready {
                    return StartupReport::Ready;
                }
            }
            Err(error) => {
                model
                    .record(action, false)
                    .expect("model action must match");
                let retry = StartupAction::ReassertTxInhibit;
                let inhibit_retry_error = backend.perform(retry).err();
                model
                    .record(retry, inhibit_retry_error.is_none())
                    .expect("model must request inhibit retry");
                return StartupReport::Failed {
                    failed_at: action,
                    error,
                    inhibit_retry_error,
                };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::vec::Vec;
    use StartupAction::*;

    const STEPS: [StartupAction; 10] = [
        RequestTxInhibit,
        InitializeMcu,
        InitializeDisplay,
        ValidateConfiguration,
        InitializeRadio,
        InitializeStorage,
        InitializeGps,
        InitializeBluetooth,
        RestoreOperatingState,
        EnterHome,
    ];

    struct Fake {
        calls: Vec<StartupAction>,
        fail: Option<StartupAction>,
        retry_fails: bool,
    }

    impl StartupBackend for Fake {
        type Error = StartupAction;

        fn perform(&mut self, action: StartupAction) -> Result<(), Self::Error> {
            self.calls.push(action);
            if self.fail == Some(action) || (action == ReassertTxInhibit && self.retry_fails) {
                Err(action)
            } else {
                Ok(())
            }
        }
    }

    #[test]
    fn success_executes_each_step_in_order() {
        let mut backend = Fake {
            calls: Vec::new(),
            fail: None,
            retry_fails: false,
        };
        assert_eq!(run_startup(&mut backend), StartupReport::Ready);
        assert_eq!(backend.calls.as_slice(), STEPS);
    }

    #[test]
    fn failures_only_attempt_inhibit_then_stop_and_report_both_errors() {
        for (i, failed) in STEPS.iter().copied().enumerate() {
            for retry_fails in [false, true] {
                let mut backend = Fake {
                    calls: Vec::new(),
                    fail: Some(failed),
                    retry_fails,
                };
                assert_eq!(
                    run_startup(&mut backend),
                    StartupReport::Failed {
                        failed_at: failed,
                        error: failed,
                        inhibit_retry_error: if retry_fails {
                            Some(ReassertTxInhibit)
                        } else {
                            None
                        },
                    }
                );
                assert_eq!(&backend.calls[..=i], &STEPS[..=i]);
                assert_eq!(&backend.calls[i + 1..], &[ReassertTxInhibit]);
            }
        }
    }
}
