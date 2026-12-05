//! RGB565 drawing on caller-owned memory, independent of any display driver.
//!
//! A surface can represent a small tile; this module does not allocate a full
//! display buffer, communicate with hardware, or prescribe pixel byte order.

/// A color in RGB565 bit layout, independent of wire byte order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rgb565(u16);

impl Rgb565 {
    pub const fn from_bits(bits: u16) -> Self {
        Self(bits)
    }

    pub const fn from_rgb888(red: u8, green: u8, blue: u8) -> Self {
        Self(((red as u16 >> 3) << 11) | ((green as u16 >> 2) << 5) | (blue as u16 >> 3))
    }

    pub const fn bits(self) -> u16 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SurfaceError {
    EmptyDimensions,
    StrideTooSmall,
    BufferTooSmall,
    DimensionsOverflow,
}

/// A rectangular drawing area with a pixel stride that may include padding.
pub struct Surface<'a> {
    pixels: &'a mut [u16],
    width: usize,
    height: usize,
    stride: usize,
}

impl<'a> Surface<'a> {
    pub fn new(
        pixels: &'a mut [u16],
        width: usize,
        height: usize,
        stride: usize,
    ) -> Result<Self, SurfaceError> {
        if width == 0 || height == 0 {
            return Err(SurfaceError::EmptyDimensions);
        }
        if stride < width {
            return Err(SurfaceError::StrideTooSmall);
        }
        let required = (height - 1)
            .checked_mul(stride)
            .and_then(|n| n.checked_add(width))
            .ok_or(SurfaceError::DimensionsOverflow)?;
        if pixels.len() < required {
            return Err(SurfaceError::BufferTooSmall);
        }
        Ok(Self {
            pixels,
            width,
            height,
            stride,
        })
    }

    /// Set an in-bounds pixel; returns false for coordinates outside the tile.
    pub fn set_pixel(&mut self, x: usize, y: usize, color: Rgb565) -> bool {
        if x >= self.width || y >= self.height {
            return false;
        }
        self.pixels[y * self.stride + x] = color.bits();
        true
    }

    /// Fill a rectangle, clipping to the surface even for oversized inputs.
    pub fn fill_rect(&mut self, x: usize, y: usize, width: usize, height: usize, color: Rgb565) {
        if x >= self.width || y >= self.height {
            return;
        }
        let right = x.saturating_add(width).min(self.width);
        let bottom = y.saturating_add(height).min(self.height);
        for row in y..bottom {
            let start = row * self.stride + x;
            self.pixels[start..start + (right - x)].fill(color.bits());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgb565_matches_primary_colors_and_approved_selection_token() {
        assert_eq!(Rgb565::from_rgb888(255, 0, 0).bits(), 0xf800);
        assert_eq!(Rgb565::from_rgb888(0, 255, 0).bits(), 0x07e0);
        assert_eq!(Rgb565::from_rgb888(0, 0, 255).bits(), 0x001f);
        assert_eq!(Rgb565::from_rgb888(25, 199, 172).bits(), 0x1e35);
    }

    #[test]
    fn rejects_invalid_or_overflowing_buffer_geometry() {
        let mut pixels = [0; 8];
        assert!(matches!(
            Surface::new(&mut pixels, 0, 1, 1),
            Err(SurfaceError::EmptyDimensions)
        ));
        assert!(matches!(
            Surface::new(&mut pixels, 3, 2, 2),
            Err(SurfaceError::StrideTooSmall)
        ));
        assert!(matches!(
            Surface::new(&mut pixels, 3, 3, 3),
            Err(SurfaceError::BufferTooSmall)
        ));
        assert!(matches!(
            Surface::new(&mut pixels, 1, 3, usize::MAX),
            Err(SurfaceError::DimensionsOverflow)
        ));
    }

    #[test]
    fn clips_rectangles_and_leaves_stride_padding_untouched() {
        let mut pixels = [0x1234; 14];
        let color = Rgb565::from_rgb888(255, 255, 255);
        let mut surface = Surface::new(&mut pixels, 3, 3, 5).unwrap();
        surface.fill_rect(1, 1, usize::MAX, usize::MAX, color);
        assert!(!surface.set_pixel(3, 0, color));
        assert!(!surface.set_pixel(0, 3, color));
        assert!(surface.set_pixel(0, 0, color));
        assert_eq!(
            pixels,
            [
                0xffff, 0x1234, 0x1234, 0x1234, 0x1234, 0x1234, 0xffff, 0xffff, 0x1234, 0x1234,
                0x1234, 0xffff, 0xffff, 0x1234
            ]
        );
    }

    #[test]
    fn empty_and_offscreen_rectangles_do_not_change_pixels() {
        let mut pixels = [7; 4];
        let mut surface = Surface::new(&mut pixels, 2, 2, 2).unwrap();
        let color = Rgb565::from_rgb888(255, 255, 255);
        surface.fill_rect(0, 0, 0, 2, color);
        surface.fill_rect(0, 0, 2, 0, color);
        surface.fill_rect(usize::MAX, 0, 10, 10, color);
        surface.fill_rect(0, usize::MAX, 10, 10, color);
        assert_eq!(pixels, [7; 4]);
    }
}
