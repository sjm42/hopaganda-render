// SPDX-License-Identifier: MIT
//! Logical drawing surface over a physical frame.

use crate::frame::{Format, Frame, FrameError};

/// Clockwise rotation of the logical layout into the panel's native frame.
///
/// At 90° the logical top-left corner lands at the physical top-right corner: a landscape 800 × 480 panel mounted
/// in portrait shows a 480 × 800 layout, still delivered as 800 × 480 physical pixels.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum Rotation {
    #[default]
    Deg0,
    Deg90,
    Deg180,
    Deg270,
}

impl Rotation {
    pub const ALL: [Self; 4] = [Self::Deg0, Self::Deg90, Self::Deg180, Self::Deg270];

    pub const fn degrees(self) -> u16 {
        match self {
            Self::Deg0 => 0,
            Self::Deg90 => 90,
            Self::Deg180 => 180,
            Self::Deg270 => 270,
        }
    }

    pub const fn from_degrees(degrees: u16) -> Option<Self> {
        match degrees {
            0 => Some(Self::Deg0),
            90 => Some(Self::Deg90),
            180 => Some(Self::Deg180),
            270 => Some(Self::Deg270),
            _ => None,
        }
    }

    pub const fn swaps_axes(self) -> bool {
        matches!(self, Self::Deg90 | Self::Deg270)
    }
}

/// Physical panel description. Dimensions are in the native, unrotated frame.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Profile {
    pub width: u16,
    pub height: u16,
    pub format: Format,
    pub rotation: Rotation,
}

impl Profile {
    /// The 800 × 480 six-colour E1002 panel.
    pub const fn e1002(rotation: Rotation) -> Self {
        Self {
            width: 800,
            height: 480,
            format: Format::Color6,
            rotation,
        }
    }

    /// Logical layout size after rotation.
    pub const fn logical_size(&self) -> (u16, u16) {
        if self.rotation.swaps_axes() {
            (self.height, self.width)
        } else {
            (self.width, self.height)
        }
    }
}

pub(crate) struct Canvas {
    frame: Frame,
    rotation: Rotation,
    width: i32,
    height: i32,
}

impl Canvas {
    pub fn new(profile: &Profile) -> Result<Self, FrameError> {
        let frame = Frame::new(profile.format, profile.width, profile.height)?;
        let (width, height) = profile.logical_size();
        Ok(Self {
            frame,
            rotation: profile.rotation,
            width: i32::from(width),
            height: i32::from(height),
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

    /// Set one logical pixel. Positions outside the canvas are ignored.
    pub fn set(&mut self, x: i32, y: i32, value: u8) {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return;
        }
        let (px, py) = match self.rotation {
            Rotation::Deg0 => (x, y),
            Rotation::Deg90 => (self.height - 1 - y, x),
            Rotation::Deg180 => (self.width - 1 - x, self.height - 1 - y),
            Rotation::Deg270 => (y, self.width - 1 - x),
        };
        // Both coordinates are inside a frame whose dimensions fit u16.
        self.frame.set(px as u16, py as u16, value);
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
