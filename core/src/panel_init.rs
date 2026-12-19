//! Candidate minimal ST7789 controller initialization, independent of GPIO.
//! Assumes a compatible 240x320 panel; panel-specific polarity, gamma,
//! orientation and inversion must be verified before physical deployment.
use crate::panel_transfer::PanelBus;

pub trait PanelControl: PanelBus {
    fn reset(&mut self, asserted: bool) -> Result<(), Self::Error>;
    fn delay_ms(&mut self, milliseconds: u32) -> Result<(), Self::Error>;
    fn backlight(&mut self, enabled: bool) -> Result<(), Self::Error>;
}

/// Leave backlight off until a frame has been drawn by the caller.
/// No automatic retry; errors must be handled by the board fault path.
pub fn initialize<B: PanelControl>(bus: &mut B, madctl: u8, invert: bool) -> Result<(), B::Error> {
    bus.backlight(false)?;
    bus.reset(true)?;
    bus.delay_ms(20)?;
    bus.reset(false)?;
    bus.delay_ms(150)?;
    bus.command(0x01)?; // SWRESET
    bus.delay_ms(150)?;
    bus.command(0x28)?; // DISPOFF
    bus.command(0x11)?; // SLPOUT
    bus.delay_ms(120)?;
    bus.command(0x3a)?; // COLMOD
    bus.data(&[0x55])?; // RGB565
    bus.command(0x36)?; // MADCTL: board-specific
    bus.data(&[madctl])?;
    bus.command(if invert { 0x21 } else { 0x20 })?;
    bus.command(0x13)?; // NORON
    bus.command(0x29)?; // DISPON
    bus.delay_ms(20)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::vec::Vec;
    #[derive(Debug, PartialEq, Eq)]
    enum Event { Reset(bool), Light(bool), Delay(u32), Cmd(u8), Data(u8) }
    #[derive(Default)]
    struct Mock { events: Vec<Event>, fail_at: Option<usize> }
    impl Mock {
        fn event(&mut self, e: Event) -> Result<(), ()> {
            if self.fail_at == Some(self.events.len()) { return Err(()); }
            self.events.push(e); Ok(())
        }
    }
    impl PanelBus for Mock {
        type Error = ();
        fn command(&mut self, cmd: u8) -> Result<(), ()> { self.event(Event::Cmd(cmd)) }
        fn data(&mut self, data: &[u8]) -> Result<(), ()> {
            for &b in data { self.event(Event::Data(b))?; } Ok(())
        }
    }
    impl PanelControl for Mock {
        fn reset(&mut self, v: bool) -> Result<(), ()> { self.event(Event::Reset(v)) }
        fn backlight(&mut self, v: bool) -> Result<(), ()> { self.event(Event::Light(v)) }
        fn delay_ms(&mut self, ms: u32) -> Result<(), ()> { self.event(Event::Delay(ms)) }
    }
    #[test]
    fn init_keeps_backlight_off_and_observes_delays() {
        let mut m = Mock::default();
        initialize(&mut m, 0, true).unwrap();
        assert_eq!(&m.events[..7], &[Event::Light(false), Event::Reset(true), Event::Delay(20), Event::Reset(false), Event::Delay(150), Event::Cmd(1), Event::Delay(150)]);
        assert!(m.events.windows(2).any(|w| w == [Event::Cmd(0x11), Event::Delay(120)]));
        assert!(m.events.windows(2).any(|w| w == [Event::Cmd(0x3a), Event::Data(0x55)]));
        assert!(m.events.contains(&Event::Cmd(0x21)));
        assert!(!m.events.contains(&Event::Light(true)));
    }
    #[test]
    fn every_initialization_failure_aborts(){
        let mut good=Mock::default();
        initialize(&mut good,0,false).unwrap();
        for i in 0..good.events.len(){
            let mut m=Mock{fail_at:Some(i),..Mock::default()};
            assert_eq!(initialize(&mut m,0,false),Err(()));
            assert_eq!(m.events.len(),i);
            assert!(!m.events.contains(&Event::Light(true)));
        }
    }
    #[test]
    fn bus_failure_prevents_further_commands() {
        let mut m = Mock { fail_at: Some(5), ..Mock::default() };
        assert_eq!(initialize(&mut m, 0, false), Err(()));
        assert_eq!(m.events.len(), 5);
    }
}
