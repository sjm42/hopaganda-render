// SPDX-License-Identifier: MIT
//! Drawing surface over a physical frame. Panels are mounted landscape, so layout and panel pixels coincide.

use crate::frame::{Format, Frame, FrameError};

/// Physical panel description.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Profile {
    pub width: u16,
    pub height: u16,
    pub format: Format,
}

impl Profile {
    /// The 800 × 480 six-colour E1002 panel.
    pub const fn e1002() -> Self {
        Self {
            width: 800,
            height: 480,
            format: Format::Color6,
        }
    }
}

pub(crate) struct Canvas {
    frame: Frame,
    width: i32,
    height: i32,
}

impl Canvas {
    pub fn new(profile: &Profile) -> Result<Self, FrameError> {
        let frame = Frame::new(profile.format, profile.width, profile.height)?;
        Ok(Self {
            frame,
            width: i32::from(profile.width),
            height: i32::from(profile.height),
        })
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    pub fn format(&self) -> Format {
        self.frame.format()
    }

    pub fn into_frame(self) -> Frame {
        self.frame
    }

    /// Set one pixel. Positions outside the canvas are ignored.
    pub fn set(&mut self, x: i32, y: i32, value: u8) {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return;
        }
        // Both coordinates are inside a frame whose dimensions fit u16.
        self.frame.set(x as u16, y as u16, value);
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, width: i32, height: i32, value: u8) {
        let (x0, y0) = (x.max(0), y.max(0));
        let (x1, y1) = ((x + width).min(self.width), (y + height).min(self.height));
        for py in y0..y1 {
            for px in x0..x1 {
                self.set(px, py, value);
            }
        }
    }

    /// Draw the set bits of a 1-bit bitmap (row-major, most significant bit first, rows not byte-aligned).
    pub fn blit_bits(&mut self, x: i32, y: i32, width: u16, height: u16, bits: &[u8], value: u8) {
        for row in 0..usize::from(height) {
            for col in 0..usize::from(width) {
                let bit = row * usize::from(width) + col;
                if bits.get(bit / 8).is_some_and(|byte| byte & (0x80 >> (bit % 8)) != 0) {
                    self.set(x + col as i32, y + row as i32, value);
                }
            }
        }
    }
}
