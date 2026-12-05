//! Host-only preview generator; the supplied profiles are synthetic examples.
use std::fs::OpenOptions;
use std::io::{self, BufWriter, Write};
use zlink_core::communication_ui::{render_tile, HEIGHT, WIDTH};
use zlink_core::{FrequencyHz, Mode, Profile, ProfileId, RadioState};

fn main() -> io::Result<()> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "provide an output BMP path"))?;
    let profile = |hz, mode| Profile::new(FrequencyHz::new(hz).unwrap(), mode);
    let mut state = RadioState::new([
        profile(145_500_000, Mode::Fm),
        profile(439_900_000, Mode::Fm),
        profile(7_100_000, Mode::Lsb),
    ]);
    state.select(ProfileId::A);

    // BMP output is for visual inspection on the host only. All rendering uses
    // 16-row tiles; no panel protocol or embedded framebuffer is involved.
    let mut image = vec![0u16; WIDTH * HEIGHT];
    for top in (0..HEIGHT).step_by(16) {
        let h = 16.min(HEIGHT - top);
        render_tile(&state, &mut image[top * WIDTH..(top + h) * WIDTH], top, h)
            .map_err(|_| io::Error::other("preview tile rendering failed"))?;
    }
    let mut file = BufWriter::new(OpenOptions::new().write(true).create_new(true).open(path)?);
    let byte_count = (WIDTH * HEIGHT * 3) as u32; // width 240 has no BMP row padding
    file.write_all(b"BM")?;
    file.write_all(&(54 + byte_count).to_le_bytes())?;
    file.write_all(&[0; 4])?;
    file.write_all(&54u32.to_le_bytes())?;
    file.write_all(&40u32.to_le_bytes())?;
    file.write_all(&(WIDTH as i32).to_le_bytes())?;
    file.write_all(&(HEIGHT as i32).to_le_bytes())?;
    file.write_all(&1u16.to_le_bytes())?;
    file.write_all(&24u16.to_le_bytes())?;
    file.write_all(&[0; 24])?;
    for y in (0..HEIGHT).rev() {
        for x in 0..WIDTH {
            let pixel = image[y * WIDTH + x];
            let red = ((pixel >> 11) & 31) * 255 / 31;
            let green = ((pixel >> 5) & 63) * 255 / 63;
            let blue = (pixel & 31) * 255 / 31;
            file.write_all(&[blue as u8, green as u8, red as u8])?;
        }
    }
    file.flush()
}
