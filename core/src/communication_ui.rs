//! Independent, tile-rendered communication-screen prototype.
//!
//! Values are supplied by the caller; there is no panel driver, RF input,
//! device connection, transmission or claim of visual acceptance.

use crate::surface::{Rgb565, Surface, SurfaceError};
use crate::{Mode, ProfileId, RadioState};

pub const WIDTH: usize = 240;
pub const HEIGHT: usize = 320;

const BG: Rgb565 = Rgb565::from_rgb888(5, 13, 22);
const PANEL: Rgb565 = Rgb565::from_rgb888(16, 35, 51);
const SELECTED: Rgb565 = Rgb565::from_rgb888(25, 199, 172);
const SELECTED_BG: Rgb565 = Rgb565::from_rgb888(11, 61, 67);
const WHITE: Rgb565 = Rgb565::from_rgb888(255, 255, 255);
const MUTED: Rgb565 = Rgb565::from_rgb888(166, 182, 200);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RenderError {
    InvalidTile,
    Buffer(SurfaceError),
}

/// Render a full-width, contiguous horizontal tile into RGB565 words.
///
/// Caller must send pixels to a display separately. The tile may be as small
/// as one row; pixel order on a physical bus is deliberately unspecified.
pub fn render_tile(
    state: &RadioState,
    pixels: &mut [u16],
    top: usize,
    height: usize,
) -> Result<(), RenderError> {
    if height == 0 || top.checked_add(height).is_none_or(|end| end > HEIGHT) {
        return Err(RenderError::InvalidTile);
    }
    let surface = Surface::new(pixels, WIDTH, height, WIDTH).map_err(RenderError::Buffer)?;
    let mut p = Painter {
        surface,
        top,
        height,
    };
    p.rect(0, 0, WIDTH, HEIGHT, BG);
    p.rect(0, 0, WIDTH, 25, PANEL);
    p.text(8, 7, b"COMM", 2, WHITE);
    p.text(151, 7, b"VFO", 2, SELECTED);
    p.text(194, 7, b"--", 2, MUTED);

    for (i, id) in [ProfileId::A, ProfileId::B, ProfileId::C]
        .iter()
        .copied()
        .enumerate()
    {
        let y = 31 + i * 54;
        let active = id == state.active_id();
        p.rect(6, y, 228, 48, if active { SELECTED_BG } else { PANEL });
        p.rect(6, y, 30, 48, if active { SELECTED } else { PANEL });
        p.text(
            15,
            y + 17,
            &[b'A' + i as u8],
            3,
            if active { BG } else { WHITE },
        );
        let profile = state.profile(id);
        let (frequency, len) = frequency_label(profile.frequency.get());
        p.text(42, y + 17, &frequency[..len], 3, WHITE);
        let mode = match profile.mode {
            Mode::Fm => &b"FM"[..],
            Mode::Am => &b"AM"[..],
            Mode::Usb => &b"USB"[..],
            Mode::Lsb => &b"LSB"[..],
            Mode::Cw => &b"CW"[..],
        };
        p.text(203, y + 19, mode, 2, SELECTED);
    }

    p.text(9, 204, b"S: --", 2, MUTED);
    p.text(9, 225, b"NO LIVE RF", 2, MUTED);
    for (i, label) in [&b"VFO"[..], &b"MR"[..], &b"SCAN"[..], &b"MEM"[..]]
        .iter()
        .enumerate()
    {
        let x = 6 + i * 58;
        p.rect(x, 287, 54, 26, PANEL);
        p.text(x + 6, 295, label, 2, WHITE);
    }
    Ok(())
}

// Five fractional digits for 10 Hz-aligned values; a sixth when needed to
// represent the exact stored frequency rather than silently rounding it.
fn frequency_label(hz: u32) -> ([u8; 11], usize) {
    let mut out = [0; 11];
    let mut reverse = [0; 4];
    let mut whole = hz / 1_000_000;
    let mut digits = 0;
    loop {
        reverse[digits] = b'0' + (whole % 10) as u8;
        digits += 1;
        whole /= 10;
        if whole == 0 {
            break;
        }
    }
    let mut pos = 0;
    while digits > 0 {
        digits -= 1;
        out[pos] = reverse[digits];
        pos += 1;
    }
    out[pos] = b'.';
    pos += 1;
    let fractional = hz % 1_000_000;
    let count = if fractional % 10 == 0 { 5 } else { 6 };
    let mut divisor = 100_000;
    for _ in 0..count {
        out[pos] = b'0' + ((fractional / divisor) % 10) as u8;
        pos += 1;
        divisor /= 10;
    }
    (out, pos)
}

struct Painter<'a> {
    surface: Surface<'a>,
    top: usize,
    height: usize,
}

impl Painter<'_> {
    fn rect(&mut self, x: usize, y: usize, width: usize, height: usize, color: Rgb565) {
        let top = y.max(self.top);
        let bottom = y.saturating_add(height).min(self.top + self.height);
        if top < bottom {
            self.surface
                .fill_rect(x, top - self.top, width, bottom - top, color);
        }
    }

    fn text(&mut self, x: usize, y: usize, text: &[u8], scale: usize, color: Rgb565) {
        for (i, byte) in text.iter().copied().enumerate() {
            for (row, bits) in glyph(byte).iter().copied().enumerate() {
                for col in 0..3 {
                    if bits & (1 << (2 - col)) != 0 {
                        self.rect(
                            x + i * 4 * scale + col * scale,
                            y + row * scale,
                            scale,
                            scale,
                            color,
                        );
                    }
                }
            }
        }
    }
}

// Small, original 3×5 bitmap glyphs for the prototype's fixed labels.
fn glyph(c: u8) -> [u8; 5] {
    match c {
        b'0' => [7, 5, 5, 5, 7],
        b'1' => [2, 6, 2, 2, 7],
        b'2' => [7, 1, 7, 4, 7],
        b'3' => [7, 1, 7, 1, 7],
        b'4' => [5, 5, 7, 1, 1],
        b'5' => [7, 4, 7, 1, 7],
        b'6' => [7, 4, 7, 5, 7],
        b'7' => [7, 1, 1, 1, 1],
        b'8' => [7, 5, 7, 5, 7],
        b'9' => [7, 5, 7, 1, 7],
        b'A' => [2, 5, 7, 5, 5],
        b'B' => [6, 5, 6, 5, 6],
        b'C' => [7, 4, 4, 4, 7],
        b'E' => [7, 4, 6, 4, 7],
        b'F' => [7, 4, 6, 4, 4],
        b'I' => [7, 2, 2, 2, 7],
        b'L' => [4, 4, 4, 4, 7],
        b'M' => [5, 7, 7, 5, 5],
        b'N' => [5, 7, 7, 7, 5],
        b'O' => [7, 5, 5, 5, 7],
        b'R' => [6, 5, 6, 5, 5],
        b'S' => [7, 4, 7, 1, 7],
        b'U' => [5, 5, 5, 5, 7],
        b'V' => [5, 5, 5, 5, 2],
        b'W' => [5, 5, 7, 7, 5],
        b'.' => [0, 0, 0, 0, 2],
        b':' => [0, 2, 0, 2, 0],
        b'-' => [0, 0, 7, 0, 0],
        _ => [0; 5],
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use crate::{FrequencyHz, Profile};
    use std::vec;

    fn state() -> RadioState {
        let profile = |hz, mode| Profile::new(FrequencyHz::new(hz).unwrap(), mode);
        RadioState::new([
            profile(145_500_000, Mode::Fm),
            profile(439_000_001, Mode::Am),
            profile(7_100_000, Mode::Lsb),
        ])
    }

    #[test]
    fn frequency_text_is_exact_without_rounding() {
        for (hz, expected) in [
            (1, "0.000001"),
            (7_100_000, "7.10000"),
            (145_500_000, "145.50000"),
            (439_000_001, "439.000001"),
            (u32::MAX, "4294.967295"),
        ] {
            let (bytes, len) = frequency_label(hz);
            assert_eq!(core::str::from_utf8(&bytes[..len]).unwrap(), expected);
        }
    }

    #[test]
    fn tiled_output_matches_full_frame_and_selection_changes() {
        let mut state = state();
        let mut frame = vec![0; WIDTH * HEIGHT];
        render_tile(&state, &mut frame, 0, HEIGHT).unwrap();
        let mut tiled = vec![0; WIDTH * HEIGHT];
        for top in (0..HEIGHT).step_by(13) {
            let height = 13.min(HEIGHT - top);
            render_tile(
                &state,
                &mut tiled[top * WIDTH..(top + height) * WIDTH],
                top,
                height,
            )
            .unwrap();
        }
        assert_eq!(frame, tiled);
        assert_eq!(frame[32 * WIDTH + 7], SELECTED.bits());
        state.select(ProfileId::B);
        render_tile(&state, &mut tiled, 0, HEIGHT).unwrap();
        assert_ne!(tiled[32 * WIDTH + 7], SELECTED.bits());
        assert_eq!(tiled[86 * WIDTH + 7], SELECTED.bits());
    }

    #[test]
    fn invalid_tiles_and_short_buffers_are_refused() {
        let state = state();
        let mut small = [0u16; WIDTH];
        assert_eq!(
            render_tile(&state, &mut small, 0, 0),
            Err(RenderError::InvalidTile)
        );
        assert_eq!(
            render_tile(&state, &mut small, HEIGHT, 1),
            Err(RenderError::InvalidTile)
        );
        assert_eq!(
            render_tile(&state, &mut small, usize::MAX, 1),
            Err(RenderError::InvalidTile)
        );
        assert_eq!(
            render_tile(&state, &mut small, 0, 2),
            Err(RenderError::Buffer(SurfaceError::BufferTooSmall))
        );
        assert_eq!(small, [0; WIDTH]);
    }
}
