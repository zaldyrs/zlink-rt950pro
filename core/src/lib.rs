#![no_std]
#![forbid(unsafe_code)]
//! Hardware-independent state for an experimental radio UI.
//!
//! This crate does not initialize a board, control RF, or produce a firmware
//! image. Transmit is intentionally unavailable in this milestone.

pub mod calibration;
pub mod clock_handoff;
pub mod watchdog_observation;
pub mod runtime_supervisor;
pub mod communication_ui;
pub mod diagnostic_input;
pub mod navigation;
pub mod diagnostic_flow;
pub mod diagnostic_poll;
mod generated_font;
pub mod image_envelope;
pub mod panel_init;
pub mod cycle_delay;
pub mod cycle_elapsed;
pub mod panel_transfer;
pub mod reference_board_control;
pub mod reference_gpio;
pub mod spi_read;
pub mod bk_rx;
pub mod bk_probe;
pub mod tx_calibration_evidence;
pub mod si_rx;
pub mod si_wire;
pub mod rx_audio;
pub mod rx_session;
pub mod native_rx;
pub mod multi_watch;
pub mod speaker_bench;
pub mod speaker_gpio;
pub mod rx_app;
pub mod rx_profiles;
pub mod channel_memory;
pub mod rx_seek;
pub mod rx_controller;
pub mod muted_monitor;
pub mod rx_wire;
pub mod rx_route;
pub mod rx_board_lines;
pub mod rx_board_control;
pub mod tx_interlock;
pub mod rx_plan;
pub mod rx_protocol;
pub mod rx_scan;
pub mod startup;
pub mod startup_runner;
pub mod storage_guard;
pub mod surface;

/// A UI profile identifier; it does not imply a physical receiver allocation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProfileId {
    A,
    B,
    C,
}

impl ProfileId {
    const fn index(self) -> usize {
        match self {
            Self::A => 0,
            Self::B => 1,
            Self::C => 2,
        }
    }
}

/// A requested receive mode. Hardware support has not been established.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mode {
    Fm,
    Am,
    Usb,
    Lsb,
    Cw,
}

/// A non-zero frequency in whole hertz. This is not a hardware band check.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FrequencyHz(u32);

impl FrequencyHz {
    pub const fn new(hz: u32) -> Option<Self> {
        if hz == 0 {
            None
        } else {
            Some(Self(hz))
        }
    }

    pub const fn get(self) -> u32 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Profile {
    pub frequency: FrequencyHz,
    pub mode: Mode,
}

impl Profile {
    pub const fn new(frequency: FrequencyHz, mode: Mode) -> Self {
        Self { frequency, mode }
    }
}

/// Volatile UI state only; saving to a radio is not implemented.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RadioState {
    profiles: [Profile; 3],
    active: ProfileId,
}

impl RadioState {
    pub const fn new(profiles: [Profile; 3]) -> Self {
        Self {
            profiles,
            active: ProfileId::A,
        }
    }

    pub const fn active_id(&self) -> ProfileId {
        self.active
    }

    pub fn select(&mut self, id: ProfileId) {
        self.active = id;
    }

    pub fn profile(&self, id: ProfileId) -> Profile {
        self.profiles[id.index()]
    }

    pub fn set_profile(&mut self, id: ProfileId, profile: Profile) {
        self.profiles[id.index()] = profile;
    }

    /// Every transmit request is refused in this pre-hardware foundation.
    pub const fn request_transmit(&self) -> Result<(), TransmitInhibited> {
        Err(TransmitInhibited)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TransmitInhibited;

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(hz: u32, mode: Mode) -> Profile {
        Profile::new(FrequencyHz::new(hz).unwrap(), mode)
    }

    #[test]
    fn profiles_are_independent_and_selection_preserves_each_value() {
        let a = profile(145_500_000, Mode::Fm);
        let b = profile(439_900_000, Mode::Fm);
        let c = profile(7_100_000, Mode::Lsb);
        let mut state = RadioState::new([a, b, c]);
        assert_eq!(state.active_id(), ProfileId::A);
        state.select(ProfileId::B);
        state.set_profile(ProfileId::B, profile(433_500_000, Mode::Am));
        assert_eq!(state.active_id(), ProfileId::B);
        assert_eq!(state.profile(ProfileId::A), a);
        assert_eq!(state.profile(ProfileId::C), c);
        assert_eq!(state.profile(ProfileId::B).frequency.get(), 433_500_000);
    }

    #[test]
    fn transmit_remains_inhibited_across_profile_and_mode_changes() {
        let mut state = RadioState::new([profile(145_500_000, Mode::Fm); 3]);
        for id in [ProfileId::A, ProfileId::B, ProfileId::C] {
            state.select(id);
            for mode in [Mode::Fm, Mode::Am, Mode::Usb, Mode::Lsb, Mode::Cw] {
                state.set_profile(id, profile(145_500_000, mode));
                assert_eq!(state.request_transmit(), Err(TransmitInhibited));
            }
        }
    }

    #[test]
    fn zero_frequency_is_rejected_without_changing_state() {
        let mut state = RadioState::new([profile(145_500_000, Mode::Fm); 3]);
        let before = state.clone();
        if let Some(frequency) = FrequencyHz::new(0) {
            state.set_profile(ProfileId::A, Profile::new(frequency, Mode::Fm));
        }
        assert_eq!(state, before);
    }
}
