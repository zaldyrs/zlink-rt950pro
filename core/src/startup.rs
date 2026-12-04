//! Host-testable startup sequence model, with no hardware implementation.
//!
//! Acknowledgements here are model inputs, not proof of electrical safety.
//! The first instruction after reset and actual fault handling must later be
//! implemented and verified separately for the target board and bootloader.

use crate::TransmitInhibited;

/// Abstract operations only; no peripheral registers or physical pins are used.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StartupAction {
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
    ReassertTxInhibit,
}

/// A negative result requests one further inhibit attempt before stopping.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StartupStatus {
    Pending(StartupAction),
    Recovering {
        failed_at: StartupAction,
    },
    Failed {
        failed_at: StartupAction,
        inhibit_acknowledged: bool,
    },
    Ready,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SequenceError {
    UnexpectedAction,
    AlreadyFinished,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Startup {
    status: StartupStatus,
}

impl Default for Startup {
    fn default() -> Self {
        Self::new()
    }
}

impl Startup {
    pub const fn new() -> Self {
        Self {
            status: StartupStatus::Pending(StartupAction::RequestTxInhibit),
        }
    }

    pub const fn status(&self) -> StartupStatus {
        self.status
    }

    pub const fn next_action(&self) -> Option<StartupAction> {
        match self.status {
            StartupStatus::Pending(action) => Some(action),
            StartupStatus::Recovering { .. } => Some(StartupAction::ReassertTxInhibit),
            StartupStatus::Failed { .. } | StartupStatus::Ready => None,
        }
    }

    /// Record the result of exactly the expected model action. An invalid or
    /// out-of-order result leaves the model unchanged. Acknowledging an
    /// operation does not operate a device or establish a physical guarantee.
    pub fn record(&mut self, action: StartupAction, succeeded: bool) -> Result<(), SequenceError> {
        match self.status {
            StartupStatus::Pending(expected) => {
                if action != expected {
                    return Err(SequenceError::UnexpectedAction);
                }
                if !succeeded {
                    self.status = StartupStatus::Recovering {
                        failed_at: expected,
                    };
                } else {
                    self.status = match next_startup_action(expected) {
                        Some(next) => StartupStatus::Pending(next),
                        None => StartupStatus::Ready,
                    };
                }
                Ok(())
            }
            StartupStatus::Recovering { failed_at } => {
                if action != StartupAction::ReassertTxInhibit {
                    return Err(SequenceError::UnexpectedAction);
                }
                self.status = StartupStatus::Failed {
                    failed_at,
                    inhibit_acknowledged: succeeded,
                };
                Ok(())
            }
            StartupStatus::Failed { .. } | StartupStatus::Ready => {
                Err(SequenceError::AlreadyFinished)
            }
        }
    }

    /// TX remains refused in every state of this development model.
    pub const fn request_transmit(&self) -> Result<(), TransmitInhibited> {
        Err(TransmitInhibited)
    }
}

const fn next_startup_action(action: StartupAction) -> Option<StartupAction> {
    use StartupAction::*;
    match action {
        RequestTxInhibit => Some(InitializeMcu),
        InitializeMcu => Some(InitializeDisplay),
        InitializeDisplay => Some(ValidateConfiguration),
        ValidateConfiguration => Some(InitializeRadio),
        InitializeRadio => Some(InitializeStorage),
        InitializeStorage => Some(InitializeGps),
        InitializeGps => Some(InitializeBluetooth),
        InitializeBluetooth => Some(RestoreOperatingState),
        RestoreOperatingState => Some(EnterHome),
        EnterHome | ReassertTxInhibit => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use StartupAction::*;

    const ACTIONS: [StartupAction; 10] = [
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

    #[test]
    fn startup_requires_the_full_order_and_never_enables_transmit() {
        let mut model = Startup::new();
        for action in ACTIONS {
            assert_eq!(model.next_action(), Some(action));
            assert_eq!(model.request_transmit(), Err(TransmitInhibited));
            assert_eq!(model.record(action, true), Ok(()));
        }
        assert_eq!(model.status(), StartupStatus::Ready);
        assert_eq!(model.request_transmit(), Err(TransmitInhibited));
        assert_eq!(
            model.record(EnterHome, true),
            Err(SequenceError::AlreadyFinished)
        );
    }

    #[test]
    fn each_failure_requires_an_inhibit_retry_and_stops_before_home() {
        for (failed_index, failed_at) in ACTIONS.iter().copied().enumerate() {
            for retry_succeeded in [true, false] {
                let mut model = Startup::new();
                for action in ACTIONS.iter().copied().take(failed_index) {
                    model.record(action, true).unwrap();
                }
                model.record(failed_at, false).unwrap();
                assert_eq!(model.next_action(), Some(ReassertTxInhibit));
                let before = model;
                assert_eq!(
                    model.record(EnterHome, true),
                    Err(SequenceError::UnexpectedAction)
                );
                assert_eq!(model, before);
                model.record(ReassertTxInhibit, retry_succeeded).unwrap();
                assert_eq!(
                    model.status(),
                    StartupStatus::Failed {
                        failed_at,
                        inhibit_acknowledged: retry_succeeded,
                    }
                );
                assert_eq!(model.next_action(), None);
                assert_eq!(model.request_transmit(), Err(TransmitInhibited));
                assert_eq!(
                    model.record(EnterHome, true),
                    Err(SequenceError::AlreadyFinished)
                );
            }
        }
    }

    #[test]
    fn out_of_order_or_duplicate_actions_do_not_advance_the_sequence() {
        let mut model = Startup::new();
        let before = model;
        assert_eq!(
            model.record(InitializeRadio, true),
            Err(SequenceError::UnexpectedAction)
        );
        assert_eq!(model, before);
        model.record(RequestTxInhibit, true).unwrap();
        let after = model;
        assert_eq!(
            model.record(RequestTxInhibit, true),
            Err(SequenceError::UnexpectedAction)
        );
        assert_eq!(model, after);
    }
}
