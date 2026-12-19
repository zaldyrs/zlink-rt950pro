//! ST7789-style RGB565 tile transfer over an abstract command/data bus.
//! The panel must already be initialized and configured to 240x320 RGB565
//! with the matching orientation and origin. No GPIO, timing, reset,
//! initialization, or hardware verification is supplied here.
use crate::communication_ui::{WIDTH, HEIGHT};

pub trait PanelBus {
    type Error;
    fn command(&mut self, cmd: u8) -> Result<(), Self::Error>;
    fn data(&mut self, data: &[u8]) -> Result<(), Self::Error>;
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PanelError<E> { InvalidTile, Bus(E) }

/// Send one full-width tile, high byte first. Bounded scratch memory:
/// one 32-pixel block; no full framebuffer or heap needed.
pub fn send_tile<B: PanelBus>(bus: &mut B, top: usize, height: usize, pixels: &[u16]) -> Result<(), PanelError<B::Error>> {
    if height == 0 || top.checked_add(height).is_none_or(|end| end > HEIGHT)
        || height.checked_mul(WIDTH) != Some(pixels.len()) {
        return Err(PanelError::InvalidTile);
    }
    let x = (WIDTH as u16 - 1).to_be_bytes();
    let y0 = (top as u16).to_be_bytes();
    let y1 = ((top + height - 1) as u16).to_be_bytes();
    bus.command(0x2a).map_err(PanelError::Bus)?;
    bus.data(&[0, 0, x[0], x[1]]).map_err(PanelError::Bus)?;
    bus.command(0x2b).map_err(PanelError::Bus)?;
    bus.data(&[y0[0], y0[1], y1[0], y1[1]]).map_err(PanelError::Bus)?;
    bus.command(0x2c).map_err(PanelError::Bus)?;
    let mut scratch = [0u8; 64];
    for chunk in pixels.chunks(32) {
        for (i, pixel) in chunk.iter().enumerate() {
            scratch[i*2..i*2+2].copy_from_slice(&pixel.to_be_bytes());
        }
        bus.data(&scratch[..chunk.len()*2]).map_err(PanelError::Bus)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::vec::Vec;
    #[derive(Default)]
    struct Mock { calls: Vec<(bool, Vec<u8>)>, fail_at: Option<usize> }
    impl PanelBus for Mock {
        type Error = ();
        fn command(&mut self, c: u8) -> Result<(), ()> {
            if self.fail_at == Some(self.calls.len()) { return Err(()); }
            self.calls.push((true, [c].to_vec())); Ok(())
        }
        fn data(&mut self, d: &[u8]) -> Result<(), ()> {
            if self.fail_at == Some(self.calls.len()) { return Err(()); }
            self.calls.push((false, d.to_vec())); Ok(())
        }
    }
    #[test]
    fn window_and_pixel_order() {
        let mut m = Mock::default();
        send_tile(&mut m, 319, 1, &[0xf81f; WIDTH]).unwrap();
        assert_eq!(m.calls[0], (true, [0x2a].to_vec()));
        assert_eq!(m.calls[1], (false, [0,0,0,239].to_vec()));
        assert_eq!(m.calls[2], (true, [0x2b].to_vec()));
        assert_eq!(m.calls[3], (false, [1,63,1,63].to_vec()));
        assert_eq!(m.calls[4], (true, [0x2c].to_vec()));
        let bytes: Vec<u8> = m.calls[5..].iter().flat_map(|(cmd, b)| { assert!(!cmd); b.iter().copied() }).collect();
        assert_eq!(bytes.len(), WIDTH*2);
        assert!(bytes.chunks_exact(2).all(|b| b == [0xf8, 0x1f]));
    }
    #[test]
    fn invalid_tiles_do_not_touch_bus() {
        let mut m = Mock::default();
        for (top, height, len) in [(0,0,0),(320,1,WIDTH),(usize::MAX,2,0),(0,1,1)] {
            assert_eq!(send_tile(&mut m, top, height, &[0; WIDTH][..len]), Err(PanelError::InvalidTile));
        }
        assert!(m.calls.is_empty());
    }
    #[test]
    fn all_row_transfer_failures_stop_immediately() {
        let mut good=Mock::default();
        send_tile(&mut good,0,1,&[0;WIDTH]).unwrap();
        for fail in 0..good.calls.len(){
            let mut m=Mock{fail_at:Some(fail),..Mock::default()};
            assert_eq!(send_tile(&mut m,0,1,&[0;WIDTH]),Err(PanelError::Bus(())));
            assert_eq!(m.calls.len(),fail);
        }
    }
    #[test]
    fn bus_failure_stops_transfer() {
        let mut m = Mock { fail_at: Some(6), ..Mock::default() };
        assert_eq!(send_tile(&mut m, 0, 1, &[0; WIDTH]), Err(PanelError::Bus(())));
        assert_eq!(m.calls.len(), 6);
    }
}
