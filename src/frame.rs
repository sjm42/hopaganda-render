// SPDX-License-Identifier: MIT
//! The canonical packed framebuffer shared by the relay, the sign and previews.
//!
//! Top-left origin, rows top to bottom, columns left to right, most significant bits first and a new byte on each
//! row. Unused low bits of a row's final byte are zero. See `hopaganda-proto/docs/rendering.md`.

use alloc::vec::Vec;
use core::fmt;

use miniz_oxide::inflate::{
    TINFLStatus,
    core::{
        DecompressorOxide, decompress,
        inflate_flags::{
            TINFL_FLAG_COMPUTE_ADLER32, TINFL_FLAG_PARSE_ZLIB_HEADER, TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF,
        },
    },
};
use sha2::{Digest, Sha256};

/// Largest accepted width or height. Checked before any allocation.
pub const MAX_DIMENSION: u16 = 4096;

/// Pixel format ID from the shared delivery contract. The ID also fixes the palette and the packing.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[repr(u8)]
pub enum Format {
    /// 1 bit: 0 white, 1 black.
    Mono = 1,
    /// 2 bits: 0 white, 1 light gray, 2 dark gray, 3 black.
    Gray = 2,
    /// 4 bits: 0 white, 1 black, 2 red, 3 yellow, 4 blue, 5 green.
    Color6 = 3,
}

impl Format {
    pub const fn id(self) -> u8 {
        self as u8
    }

    pub const fn from_id(id: u8) -> Option<Self> {
        match id {
            1 => Some(Self::Mono),
            2 => Some(Self::Gray),
            3 => Some(Self::Color6),
            _ => None,
        }
    }

    pub const fn bits_per_pixel(self) -> u8 {
        match self {
            Self::Mono => 1,
            Self::Gray => 2,
            Self::Color6 => 4,
        }
    }

    /// Highest valid palette index.
    pub const fn max_index(self) -> u8 {
        match self {
            Self::Mono => 1,
            Self::Gray => 3,
            Self::Color6 => 5,
        }
    }

    /// Bytes per row.
    pub const fn stride(self, width: u16) -> usize {
        (width as usize * self.bits_per_pixel() as usize).div_ceil(8)
    }
}

/// Palette index constants per format.
pub mod index {
    pub const WHITE: u8 = 0;
    pub const MONO_BLACK: u8 = 1;
    pub const GRAY_LIGHT: u8 = 1;
    pub const GRAY_DARK: u8 = 2;
    pub const GRAY_BLACK: u8 = 3;
    pub const COLOR_BLACK: u8 = 1;
    pub const COLOR_RED: u8 = 2;
    pub const COLOR_YELLOW: u8 = 3;
    pub const COLOR_BLUE: u8 = 4;
    pub const COLOR_GREEN: u8 = 5;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FrameError {
    /// Zero or larger than [`MAX_DIMENSION`].
    UnsupportedDimensions,
    UnsupportedFormat,
    /// Pixel data length differs from the format and dimensions.
    LengthMismatch,
    /// An index outside the format's palette.
    InvalidIndex,
    /// Unused low bits at the end of a row are not zero.
    NonZeroPadding,
    OutOfMemory,
    /// The zlib stream is malformed, truncated or fails its checksum.
    MalformedStream,
    /// The stream decompresses to more bytes than the frame holds.
    Overlong,
    /// Bytes follow the end of the zlib stream.
    TrailingBytes,
    FingerprintMismatch,
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl core::error::Error for FrameError {}

/// One complete physical frame of palette indices.
#[derive(Clone, Eq, PartialEq)]
pub struct Frame {
    format: Format,
    width: u16,
    height: u16,
    data: Vec<u8>,
}

// A frame may show a guest password, so never dump pixels into logs.
impl fmt::Debug for Frame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Frame")
            .field("format", &self.format)
            .field("width", &self.width)
            .field("height", &self.height)
            .finish_non_exhaustive()
    }
}

impl Frame {
    /// Exact uncompressed byte length, after validating the dimensions.
    pub fn byte_len(format: Format, width: u16, height: u16) -> Result<usize, FrameError> {
        if width == 0 || height == 0 || width > MAX_DIMENSION || height > MAX_DIMENSION {
            return Err(FrameError::UnsupportedDimensions);
        }
        format
            .stride(width)
            .checked_mul(usize::from(height))
            .ok_or(FrameError::UnsupportedDimensions)
    }

    /// A white frame.
    pub fn new(format: Format, width: u16, height: u16) -> Result<Self, FrameError> {
        let len = Self::byte_len(format, width, height)?;
        let mut data = Vec::new();
        data.try_reserve_exact(len).map_err(|_| FrameError::OutOfMemory)?;
        data.resize(len, 0);
        Ok(Self {
            format,
            width,
            height,
            data,
        })
    }

    /// Adopt packed bytes after checking length, palette indices and padding.
    pub fn from_bytes(format: Format, width: u16, height: u16, data: Vec<u8>) -> Result<Self, FrameError> {
        if data.len() != Self::byte_len(format, width, height)? {
            return Err(FrameError::LengthMismatch);
        }
        let frame = Self {
            format,
            width,
            height,
            data,
        };
        frame.validate()?;
        Ok(frame)
    }

    fn validate(&self) -> Result<(), FrameError> {
        let bits = usize::from(self.format.bits_per_pixel());
        let used = usize::from(self.width) * bits;
        let stride = self.stride();
        let pad_mask = match used % 8 {
            0 => 0,
            rem => 0xffu8 >> rem,
        };
        for row in self.data.chunks_exact(stride) {
            if row.last().is_some_and(|last| last & pad_mask != 0) {
                return Err(FrameError::NonZeroPadding);
            }
            if self.format == Format::Color6 {
                for x in 0..usize::from(self.width) {
                    let byte = row[x / 2];
                    let value = if x % 2 == 0 { byte >> 4 } else { byte & 0x0f };
                    if value > Format::Color6.max_index() {
                        return Err(FrameError::InvalidIndex);
                    }
                }
            }
        }
        Ok(())
    }

    pub fn format(&self) -> Format {
        self.format
    }

    pub fn width(&self) -> u16 {
        self.width
    }

    pub fn height(&self) -> u16 {
        self.height
    }

    pub fn stride(&self) -> usize {
        self.format.stride(self.width)
    }

    /// The exact packed pixel bytes.
    pub fn as_bytes(&self) -> &[u8] {
        &self.data
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.data
    }

    /// Palette index at a physical position.
    pub fn get(&self, x: u16, y: u16) -> Option<u8> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let bits = usize::from(self.format.bits_per_pixel());
        let bit = usize::from(x) * bits;
        let byte = self.data[usize::from(y) * self.stride() + bit / 8];
        let shift = 8 - bits - bit % 8;
        Some((byte >> shift) & ((1u8 << bits) - 1))
    }

    /// Store a palette index. Out-of-range positions are ignored. An index outside the palette is stored as white, so
    /// a layout bug can never produce an invalid frame.
    pub(crate) fn set(&mut self, x: u16, y: u16, value: u8) {
        if x >= self.width || y >= self.height {
            return;
        }
        let value = if value > self.format.max_index() {
            index::WHITE
        } else {
            value
        };
        let bits = usize::from(self.format.bits_per_pixel());
        let bit = usize::from(x) * bits;
        let at = usize::from(y) * self.stride() + bit / 8;
        let shift = 8 - bits - bit % 8;
        let mask = ((1u8 << bits) - 1) << shift;
        self.data[at] = (self.data[at] & !mask) | (value << shift);
    }

    /// SHA-256 over the format byte, width and height as little-endian u16 and the exact pixel bytes.
    pub fn fingerprint(&self) -> [u8; 32] {
        let mut hash = Sha256::new();
        hash.update([self.format.id()]);
        hash.update(self.width.to_le_bytes());
        hash.update(self.height.to_le_bytes());
        hash.update(&self.data);
        hash.finalize().into()
    }

    /// One zlib-wrapped DEFLATE stream of the pixels, without a preset dictionary. Compressed bytes are not part of
    /// the frame identity and may differ between library versions.
    pub fn compress(&self) -> Vec<u8> {
        miniz_oxide::deflate::compress_to_vec_zlib(&self.data, 9)
    }

    /// Decompress a complete stream into exactly one frame of the given shape. Rejects malformed, truncated,
    /// overlong and trailing data, and checks the fingerprint when one is given. Allocates only the frame size.
    pub fn decompress(
        format: Format,
        width: u16,
        height: u16,
        stream: &[u8],
        expected: Option<&[u8; 32]>,
    ) -> Result<Self, FrameError> {
        let mut frame = Self::new(format, width, height)?;
        let mut state = DecompressorOxide::new();
        let flags =
            TINFL_FLAG_PARSE_ZLIB_HEADER | TINFL_FLAG_COMPUTE_ADLER32 | TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF;
        let (status, consumed, written) = decompress(&mut state, stream, &mut frame.data, 0, flags);
        match status {
            TINFLStatus::Done => {}
            TINFLStatus::HasMoreOutput => return Err(FrameError::Overlong),
            _ => return Err(FrameError::MalformedStream),
        }
        if written != frame.data.len() {
            return Err(FrameError::LengthMismatch);
        }
        if consumed != stream.len() {
            return Err(FrameError::TrailingBytes);
        }
        frame.validate()?;
        if expected.is_some_and(|fingerprint| *fingerprint != frame.fingerprint()) {
            return Err(FrameError::FingerprintMismatch);
        }
        Ok(frame)
    }

    /// Indexed host preview PNG made from these exact pixels.
    #[cfg(feature = "png")]
    pub fn to_png(&self) -> Result<Vec<u8>, png::EncodingError> {
        let palette: &[[u8; 3]] = match self.format {
            Format::Mono => &[[0xff; 3], [0; 3]],
            Format::Gray => &[[0xff; 3], [0xaa; 3], [0x55; 3], [0; 3]],
            Format::Color6 => &[
                [0xff, 0xff, 0xff],
                [0x00, 0x00, 0x00],
                [0xc8, 0x1e, 0x1e],
                [0xf0, 0xd0, 0x00],
                [0x1e, 0x3c, 0xb4],
                [0x1e, 0x8c, 0x32],
            ],
        };
        let depth = match self.format {
            Format::Mono => png::BitDepth::One,
            Format::Gray => png::BitDepth::Two,
            Format::Color6 => png::BitDepth::Four,
        };
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, u32::from(self.width), u32::from(self.height));
        encoder.set_color(png::ColorType::Indexed);
        encoder.set_depth(depth);
        encoder.set_palette(palette.concat());
        // The canonical packing is the PNG packing for these depths, so rows are copied unchanged.
        let mut writer = encoder.write_header()?;
        writer.write_image_data(&self.data)?;
        writer.finish()?;
        Ok(out)
    }
}
