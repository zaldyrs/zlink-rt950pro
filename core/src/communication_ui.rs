//! Independent, tile-rendered communication-screen prototype.
//!
//! Values are supplied by the caller; there is no panel driver, RF input,
//! device connection, transmission or claim of visual acceptance.

use crate::generated_font as font;
use crate::surface::{Rgb565, Surface, SurfaceError};
use crate::{ProfileId, RadioState};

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
    let ids=[ProfileId::A,ProfileId::B,ProfileId::C];
    let entries=ids.map(|id|{
        let p=state.profile(id);
        (p.frequency.get(), crate::rx_plan::RxMode::from(p.mode))
    });
    render_profiles(entries,Some(state.active_id()),pixels,top,height)
}

/// Compact snapshot of only the fields visible on the communication screen.
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct CommView {
    entries:[(u32,crate::rx_plan::RxMode);3],
    active:Option<ProfileId>,
}
impl CommView{
    pub fn capture<B:crate::rx_session::Backend>(app:&crate::rx_app::App<B>)->Self{
        Self{entries:[ProfileId::A,ProfileId::B,ProfileId::C].map(|id|{
            let p=app.profile(id);(p.frequency.get(),p.mode)
        }),active:app.active()}
    }
    pub fn render(&self,pixels:&mut [u16],top:usize,height:usize)->Result<(),RenderError>{
        render_profiles(self.entries,self.active,pixels,top,height)
    }
    /// Each dirty region includes its complete profile band. No framebuffer
    /// or allocation is needed; first paint or unknown panel state is full.
    pub fn dirty_rows(&self,previous:Option<&Self>)->[Option<(usize,usize)>;3]{
        let Some(old)=previous else{return [Some((0,HEIGHT)),None,None];};
        let ids=[ProfileId::A,ProfileId::B,ProfileId::C];
        core::array::from_fn(|i|{
            if self.entries[i]!=old.entries[i]||
                (self.active==Some(ids[i]))!=(old.active==Some(ids[i])){
                Some((31+i*54,31+(i+1)*54))
            }else{None}
        })
    }
}

/// Render the actual application's volatile profile data without inventing
/// signal measurements or highlighting a receiver that failed to start.
/// Geometry, colors, typography and softkeys match the existing prototype.
pub fn render_rx_app_tile<B:crate::rx_session::Backend>(
    app:&crate::rx_app::App<B>, pixels:&mut [u16], top:usize,height:usize
)->Result<(),RenderError>{
    CommView::capture(app).render(pixels,top,height)
}

fn render_profiles(
    entries:[(u32,crate::rx_plan::RxMode);3], active_id:Option<ProfileId>,
    pixels:&mut [u16],top:usize,height:usize
)->Result<(),RenderError>{
    use crate::rx_plan::RxMode;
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
    p.text(8, 3, b"COMM", FontSize::Small, WHITE, PANEL);
    p.text(151, 3, b"VFO", FontSize::Small, SELECTED, PANEL);
    p.text(194, 3, b"--", FontSize::Small, MUTED, PANEL);

    for (i, id) in [ProfileId::A, ProfileId::B, ProfileId::C]
        .iter()
        .copied()
        .enumerate()
    {
        let y = 31 + i * 54;
        let active = Some(id) == active_id;
        p.rect(6, y, 228, 48, if active { SELECTED_BG } else { PANEL });
        p.rect(6, y, 30, 48, if active { SELECTED } else { PANEL });
        p.text(
            15,
            y + 8,
            &[b'A' + i as u8],
            FontSize::Large,
            if active { BG } else { WHITE },
            if active { SELECTED } else { PANEL },
        );
        let (hz, rx_mode) = entries[i];
        let (frequency, len) = frequency_label(hz);
        p.text(
            42,
            y + 8,
            &frequency[..len],
            FontSize::Large,
            WHITE,
            if active { SELECTED_BG } else { PANEL },
        );
        let mode = match rx_mode {
            RxMode::Nfm => &b"FM"[..],
            RxMode::Wfm => &b"WFM"[..],
            RxMode::Am => &b"AM"[..],
            RxMode::Usb => &b"USB"[..],
            RxMode::Lsb => &b"LSB"[..],
            RxMode::Cw => &b"CW"[..],
        };
        p.text(
            203,
            y + 14,
            mode,
            FontSize::Small,
            SELECTED,
            if active { SELECTED_BG } else { PANEL },
        );
    }

    p.text(9, 199, b"S: --", FontSize::Small, MUTED, BG);
    p.text(9, 220, b"NO LIVE RF", FontSize::Small, MUTED, BG);
    for (i, label) in [&b"VFO"[..], &b"MR"[..], &b"SCAN"[..], &b"MEM"[..]]
        .iter()
        .enumerate()
    {
        let x = 6 + i * 58;
        p.rect(x, 287, 54, 26, PANEL);
        p.text(x + 6, 291, label, FontSize::Small, WHITE, PANEL);
    }
    Ok(())
}


/// A diagnostic snapshot. "1" means the backend acknowledged the operation,
/// not that the corresponding electrical behavior has been measured.
pub fn render_diagnostic_tile(
    report: &crate::diagnostic_flow::Report,
    pixels: &mut [u16], top: usize, height: usize,
) -> Result<(), RenderError> {
    use crate::diagnostic_flow::Status;
    if height == 0 || top.checked_add(height).is_none_or(|end| end > HEIGHT) {
        return Err(RenderError::InvalidTile);
    }
    let surface=Surface::new(pixels, WIDTH, height, WIDTH).map_err(RenderError::Buffer)?;
    let mut p=Painter{surface,top,height};
    p.rect(0,0,WIDTH,HEIGHT,BG);
    p.rect(0,0,WIDTH,30,PANEL);
    p.text(8,6,b"SERVICE 0.6.1",FontSize::Small,SELECTED,PANEL);
    for (i,(label,status)) in [
        (&b"RF LINES"[..],report.rf),(&b"IO"[..],report.board),
        (&b"CAL"[..],report.calibration),(&b"SCAN"[..],report.inputs)
    ].into_iter().enumerate() {
        let y=42+i*32;
        let (text,color)=match status {
            Status::Wait => (&b"..."[..],MUTED),
            Status::Ack => (&b"1"[..],SELECTED),
            Status::Fail => (&b"FAIL"[..],Rgb565::from_rgb888(255,100,90)),
        };
        p.rect(6,y,228,26,PANEL);
        p.text(12,y+4,label,FontSize::Small,WHITE,PANEL);
        p.text(186,y+4,text,FontSize::Small,color,PANEL);
    }
    if let Some(raw)=report.snapshot {
        let mut matrix=[b'0';16];
        for (i, bit) in matrix.iter_mut().enumerate() {
            if raw & (1<<i) !=0 { *bit=b'1'; }
        }
        p.text(12,178,b"SCAN 0-15",FontSize::Small,MUTED,BG);
        p.text(12,199,&matrix,FontSize::Small,WHITE,BG);
        let enc=[b'0'+((raw>>16)&3) as u8];
        let sw=[b'0'+((raw>>18)&1) as u8];
        p.text(12,222,b"ENC:",FontSize::Small,MUTED,BG);
        p.text(54,222,&enc,FontSize::Small,WHITE,BG);
        p.text(100,222,b"SW:",FontSize::Small,MUTED,BG);
        p.text(135,222,&sw,FontSize::Small,WHITE,BG);
    }
    // Font subset has no K, D, T, X. B0/B1/SI are explicit chip labels.
    for (i,(label,status)) in [(&b"B0"[..],report.receivers[0]),(&b"B1"[..],report.receivers[1]),(&b"SI"[..],report.receivers[2])].into_iter().enumerate() {
        let x=8+i*78;
        let (label_status,color)=match status {
            Status::Wait=>(&b"..."[..],MUTED),
            Status::Ack=>(&b"1"[..],SELECTED),
            Status::Fail=>(&b"FAIL"[..],Rgb565::from_rgb888(255,100,90)),
        };
        p.rect(x,248,72,34,PANEL);
        p.text(x+4,249,label,FontSize::Small,WHITE,PANEL);
        p.text(x+4,265,label_status,FontSize::Small,color,PANEL);
    }
    p.text(8,291,b"RF OFF: NO SAVE",FontSize::Small,MUTED,BG);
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

#[derive(Clone, Copy)]
enum FontSize {
    Small,
    Large,
}

fn blend(foreground: Rgb565, background: Rgb565, alpha: u8) -> Rgb565 {
    let (f, b, a) = (foreground.bits(), background.bits(), u16::from(alpha));
    let component = |shift: u32, mask: u16| {
        let x = (f >> shift) & mask;
        let y = (b >> shift) & mask;
        ((x * a + y * (15 - a) + 7) / 15) << shift
    };
    Rgb565::from_bits(component(11, 31) | component(5, 63) | component(0, 31))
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

    fn text(
        &mut self,
        x: usize,
        y: usize,
        text: &[u8],
        size: FontSize,
        color: Rgb565,
        background: Rgb565,
    ) {
        let (width, height, data): (usize, usize, &[u8]) = match size {
            FontSize::Small => (font::UI_WIDTH, font::UI_HEIGHT, &font::UI_DATA),
            FontSize::Large => (
                font::FREQUENCY_WIDTH,
                font::FREQUENCY_HEIGHT,
                &font::FREQUENCY_DATA,
            ),
        };
        let glyph_bytes = (width * height).div_ceil(2);
        for (i, byte) in text.iter().copied().enumerate() {
            let glyph = font::CHARS
                .iter()
                .position(|&c| c == byte)
                .or_else(|| font::CHARS.iter().position(|&c| c == b'?'));
            let Some(glyph) = glyph else { continue };
            for row in 0..height {
                for col in 0..width {
                    let index = row * width + col;
                    let packed = data[glyph * glyph_bytes + index / 2];
                    let alpha = if index % 2 == 0 {
                        packed >> 4
                    } else {
                        packed & 15
                    };
                    if alpha != 0 {
                        self.rect(
                            x + i * width + col,
                            y + row,
                            1,
                            1,
                            blend(color, background, alpha),
                        );
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use crate::{FrequencyHz, Profile, Mode};
    use std::vec;


    #[test]
    fn partial_refresh_matches_full_render(){
        use crate::rx_plan::RxMode;
        let mut old=CommView{entries:[(145_500_000,RxMode::Nfm),(433_500_000,RxMode::Nfm),(99_500_000,RxMode::Wfm)],active:None};
        let mut frame=vec![0;WIDTH*HEIGHT];
        old.render(&mut frame,0,HEIGHT).unwrap();
        assert_eq!(old.dirty_rows(None),[Some((0,HEIGHT)),None,None]);
        assert_eq!(old.dirty_rows(Some(&old)),[None;3]);
        let mut full=vec![0;WIDTH*HEIGHT];
        for (active,hz) in [(Some(ProfileId::A),145_500_000),(Some(ProfileId::B),145_512_500),(Some(ProfileId::C),145_512_500),(None,145_500_000)]{
            let mut next=old;next.active=active;next.entries[0].0=hz;
            for (top,end) in next.dirty_rows(Some(&old)).into_iter().flatten(){
                next.render(&mut frame[top*WIDTH..end*WIDTH],top,end-top).unwrap();
            }
            next.render(&mut full,0,HEIGHT).unwrap();
            assert_eq!(frame,full);
            old=next;
        }
    }
    #[test]
    fn diagnostic_tiles_match_full_frame_and_report_changes() {
        use crate::diagnostic_flow::{Report, Status};
        let mut report=Report::default();
        let mut full=vec![0; WIDTH*HEIGHT];
        let mut tiles=vec![0; WIDTH*HEIGHT];
        render_diagnostic_tile(&report,&mut full,0,HEIGHT).unwrap();
        for y in 0..HEIGHT {
            render_diagnostic_tile(&report,&mut tiles[y*WIDTH..(y+1)*WIDTH],y,1).unwrap();
        }
        assert_eq!(full,tiles);
        report.calibration=Status::Fail;
        report.snapshot=Some(0x50001);
        render_diagnostic_tile(&report,&mut tiles,0,HEIGHT).unwrap();
        assert_ne!(full,tiles);
        assert!(render_diagnostic_tile(&report,&mut tiles,HEIGHT,1).is_err());
    }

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

    #[test]
    fn font_contains_every_screen_glyph_and_blends_antialiasing() {
        for byte in b" COMMVFO--ABCFMAMUSBLSBCWS: NO LIVE RFMRSCANMEM0123456789.?" {
            assert!(
                font::CHARS.contains(byte),
                "missing glyph {}",
                *byte as char
            );
        }
        assert_eq!(blend(WHITE, BG, 0), BG);
        assert_eq!(blend(WHITE, BG, 15), WHITE);
        assert_ne!(blend(WHITE, BG, 7), BG);
        assert_ne!(blend(WHITE, BG, 7), WHITE);
        assert!(font::FREQUENCY_DATA
            .iter()
            .any(|&byte| (1..15).contains(&(byte >> 4)) || (1..15).contains(&(byte & 15))));
        for (width, height, data) in [
            (font::UI_WIDTH, font::UI_HEIGHT, &font::UI_DATA[..]),
            (
                font::FREQUENCY_WIDTH,
                font::FREQUENCY_HEIGHT,
                &font::FREQUENCY_DATA[..],
            ),
        ] {
            let bytes = (width * height).div_ceil(2);
            assert_eq!(data.len(), bytes * font::CHARS.len());
            for (index, ch) in font::CHARS.iter().enumerate() {
                if *ch != b' ' {
                    assert!(
                        data[index * bytes..(index + 1) * bytes]
                            .iter()
                            .any(|&v| v != 0),
                        "empty glyph {}",
                        *ch as char
                    );
                }
            }
        }
        // The longest representable frequency must not overlap the mode label.
        assert!(42 + font::FREQUENCY_WIDTH * 11 <= 203);
    }
}


/// One scanline for the guarded startup diagnostic. No live RF claim.
pub fn alpha01_row(row: &mut [u16], top: usize, flags: u32) -> Result<(), RenderError> {
    if top >= HEIGHT { return Err(RenderError::InvalidTile); }
    let surface = Surface::new(row, WIDTH, 1, WIDTH).map_err(RenderError::Buffer)?;
    let mut p = Painter { surface, top, height: 1 };
    p.rect(0, 0, WIDTH, HEIGHT, BG);
    let option: &[u8] = match flags & 3 {
        1 => b"AUTO ON", 2 => b"AUTO OFF", _ => b"OPTION ERROR",
    };
    let settings: &[u8] = if flags & 4 == 0 { b"UPDATING" } else { b"STABLE" };
    let history: &[u8] = match (flags >> 3) & 3 {
        1 => b"WDT", 2 => b"WWDT", 3 => b"BOTH", _ => b"NONE",
    };
    for (i, label) in [b"Z LINK ALPHA 01" as &[u8], b"RF GPIO ACK", b"WDT OPTION",
                       option, settings, b"RESET FLAGS", history, b"OFFLINE ONLY"].iter().enumerate() {
        p.text(8, 12 + i * 36, label, FontSize::Small, SELECTED, BG);
    }
    Ok(())
}

#[test]
fn alpha01_scanlines() {
    let mut row = [0u16; WIDTH];
    for flags in 0..32 {
        for y in 0..HEIGHT { alpha01_row(&mut row, y, flags).unwrap(); }
    }
    assert!(alpha01_row(&mut row, HEIGHT, 0).is_err());
    assert!(alpha01_row(&mut row[..WIDTH-1], 0, 0).is_err());
}
