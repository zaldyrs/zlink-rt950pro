//! Offline checks for a *decoded* candidate RT-950 Pro application.
//! These are reference constraints, not permission to flash or proof of boot.
//! No packer, uploader, reset implementation, or hardware access is provided.

pub const APP_BASE: u32 = 0x0800_3000;
pub const MARKER_BASE: u32 = 0x080f_0000;
pub const APP_LIMIT: usize = (MARKER_BASE - APP_BASE) as usize;
pub const RAM_BASE: u32 = 0x2000_0000;
pub const RAM_TOP: u32 = 0x2001_8000;
pub const CODE_OFFSET: usize = 0x800;
pub const BLOCK_BYTES: usize = 1024;
pub const MODEL_OFFSETS: [usize; 2] = [0x3e0, 0x7e0];
const MODEL: &[u8; 12] = b"RT-950      ";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImageError {
    TooShort,
    MarkerOverlap,
    BadModelTag(usize),
    BadStack,
    BadReset,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ImageEnvelope {
    pub initial_sp: u32,
    pub reset_vector: u32,
    pub padded_bytes: usize,
}

/// Restrict this alpha to the reference application region below the stock
/// marker, including transfer padding. Check both model tags, initial stack
/// and reset pointer. This is deliberately not a full ELF or BTF validator.
pub fn inspect(image: &[u8]) -> Result<ImageEnvelope, ImageError> {
    if image.len() < CODE_OFFSET + 2 {
        return Err(ImageError::TooShort);
    }
    if image.len() > APP_LIMIT {
        return Err(ImageError::MarkerOverlap);
    }
    let padded = (image.len() + BLOCK_BYTES - 1) / BLOCK_BYTES * BLOCK_BYTES;
    if padded > APP_LIMIT {
        return Err(ImageError::MarkerOverlap);
    }
    for offset in MODEL_OFFSETS {
        if &image[offset..offset + MODEL.len()] != MODEL {
            return Err(ImageError::BadModelTag(offset));
        }
    }
    let sp = u32::from_le_bytes([image[0], image[1], image[2], image[3]]);
    let reset = u32::from_le_bytes([image[4], image[5], image[6], image[7]]);
    if sp <= RAM_BASE || sp > RAM_TOP || sp % 8 != 0 {
        return Err(ImageError::BadStack);
    }
    let pc = reset & !1;
    if reset & 1 == 0 || pc < APP_BASE + CODE_OFFSET as u32
        || pc >= APP_BASE + image.len() as u32 - 1
    {
        return Err(ImageError::BadReset);
    }
    Ok(ImageEnvelope { initial_sp: sp, reset_vector: reset, padded_bytes: padded })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> [u8; 0x900] {
        let mut bytes = [0u8; 0x900];
        bytes[..4].copy_from_slice(&RAM_TOP.to_le_bytes());
        bytes[4..8].copy_from_slice(&(APP_BASE + CODE_OFFSET as u32 + 1).to_le_bytes());
        for offset in MODEL_OFFSETS {
            bytes[offset..offset + MODEL.len()].copy_from_slice(MODEL);
        }
        bytes
    }

    #[test]
    fn accepts_synthetic_envelope_and_counts_padding() {
        let report = inspect(&fixture()).unwrap();
        assert_eq!(report.padded_bytes, 0xc00);
        assert_eq!(report.initial_sp, RAM_TOP);
    }

    #[test]
    fn rejects_short_and_wrong_tags() {
        assert_eq!(inspect(&[0; 0x800]), Err(ImageError::TooShort));
        for offset in MODEL_OFFSETS {
            let mut bytes = fixture();
            bytes[offset] = 0;
            assert_eq!(inspect(&bytes), Err(ImageError::BadModelTag(offset)));
        }
    }

    #[test]
    fn rejects_bad_stack() {
        for sp in [RAM_BASE, RAM_TOP + 8, RAM_TOP - 4, 0] {
            let mut bytes = fixture();
            bytes[..4].copy_from_slice(&sp.to_le_bytes());
            assert_eq!(inspect(&bytes), Err(ImageError::BadStack));
        }
    }

    #[test]
    fn rejects_reset_outside_actual_code_or_not_thumb() {
        for reset in [APP_BASE + 1, APP_BASE + 0x800, APP_BASE + 0x901, MARKER_BASE + 1] {
            let mut bytes = fixture();
            bytes[4..8].copy_from_slice(&reset.to_le_bytes());
            assert_eq!(inspect(&bytes), Err(ImageError::BadReset));
        }
    }
}
