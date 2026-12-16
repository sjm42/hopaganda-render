// SPDX-License-Identifier: MIT
//! Rasterize the pinned JetBrains Mono NL 2.304 faces into 1-bit strikes.
//!
//! Runs on a development host only. The renderer reads the committed output with integer code, so the firmware never
//! rasterizes outlines and Linux and ESP32 output cannot diverge through floating point.
//!
//! Usage: `cargo run -p hopaganda-fontgen -- <directory with the four NL .ttf files> [output directory]`

use std::{env, fs, path::PathBuf, process::ExitCode};

use fontdue::{Font, FontSettings};
use sha2::{Digest, Sha256};

/// Face file, style name used in the output and SHA-256 of the pinned upstream release file.
const FACES: [(&str, &str, &str); 4] = [
    (
        "JetBrainsMonoNL-Regular.ttf",
        "regular",
        "fb3b2575d7b0657359707993288f12a7360344d39387bb26050e276d61f6bd2a",
    ),
    (
        "JetBrainsMonoNL-Bold.ttf",
        "bold",
        "0198e841824025f8876e5c297f0b9b497ee8d6eb9969710a3328e1303f996ec3",
    ),
    (
        "JetBrainsMonoNL-Italic.ttf",
        "italic",
        "c7392a134293e1af1d36fbf04940dd844f632afbf97f8325d1591d3af5096cb8",
    ),
    (
        "JetBrainsMonoNL-BoldItalic.ttf",
        "bold-italic",
        "6c2716f2e85101f4109a8c16916061eb38176b3b10342834858d6221ec2fda1b",
    ),
];

/// Pixel sizes. Keep in step with `font::SIZES` in the renderer.
const SIZES: [u16; 6] = [20, 24, 28, 32, 40, 56];

const RANGES: &[(u32, u32)] = &[
    (0x0020, 0x007e), // Basic Latin
    (0x00a0, 0x00ff), // Latin-1 supplement: Nordic letters, degree, currency
    (0x0100, 0x017f), // Latin Extended-A: Baltic, Central European
    (0x0218, 0x021b), // Romanian comma-below letters
    (0x0370, 0x03ff), // Greek
    (0x0400, 0x045f), // Cyrillic
    (0x0490, 0x0491), // Ukrainian ghe with upturn
    (0x2010, 0x2027), // Dashes, quotes, bullet, ellipsis
    (0x2030, 0x2030),
    (0x2032, 0x2033),
    (0x2039, 0x203a),
    (0x20a0, 0x20c0), // Currency signs
    (0x2116, 0x2116),
    (0x2122, 0x2122),
    (0x2190, 0x2193),
    (0x2212, 0x2212),
];

const THRESHOLD: u8 = 128;

struct Glyph {
    codepoint: u32,
    left: i16,
    top: i16,
    width: u16,
    height: u16,
    bits: Vec<u8>,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("fontgen: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let source = PathBuf::from(args.next().ok_or("missing font source directory")?);
    let output = args.next().map_or_else(|| PathBuf::from("assets/fonts"), PathBuf::from);

    for (file, style, pinned) in FACES {
        let bytes = fs::read(source.join(file)).map_err(|e| format!("{file}: {e}"))?;
        let digest = hex(&Sha256::digest(&bytes));
        if digest != pinned {
            return Err(format!("{file}: SHA-256 {digest} does not match pinned {pinned}"));
        }
        let font = Font::from_bytes(
            bytes.as_slice(),
            FontSettings {
                scale: 64.0,
                ..FontSettings::default()
            },
        )
        .map_err(|e| format!("{file}: {e}"))?;
        for size in SIZES {
            let blob = strike(&font, size)?;
            let path = output.join(format!("{style}-{size}.hgf"));
            fs::write(&path, &blob).map_err(|e| format!("{}: {e}", path.display()))?;
            println!("{} {} bytes", path.display(), blob.len());
        }
    }
    Ok(())
}

fn strike(font: &Font, size: u16) -> Result<Vec<u8>, String> {
    let px = f32::from(size);
    let lines = font
        .horizontal_line_metrics(px)
        .ok_or("font has no horizontal metrics")?;
    let ascent = lines.ascent.ceil() as u16;
    let descent = (-lines.descent).ceil() as u16;
    let advance = font.metrics('M', px).advance_width.round() as u16;

    // Entry 0 is the .notdef box, used as the visible fallback for unsupported characters.
    let mut glyphs = vec![raster(font, 0, 0, px)];
    for &(first, last) in RANGES {
        for codepoint in first..=last {
            let Some(c) = char::from_u32(codepoint) else { continue };
            let index = font.lookup_glyph_index(c);
            if index == 0 && c != ' ' {
                continue;
            }
            glyphs.push(raster(font, codepoint, index, px));
        }
    }

    let count = u16::try_from(glyphs.len()).map_err(|_| "too many glyphs")?;
    let mut out = Vec::new();
    out.extend_from_slice(b"HGF1");
    for value in [size, advance, ascent, descent, ascent + descent, count] {
        out.extend_from_slice(&value.to_le_bytes());
    }
    let mut offset = 0u32;
    for glyph in &glyphs {
        out.extend_from_slice(&glyph.codepoint.to_le_bytes());
        out.extend_from_slice(&glyph.left.to_le_bytes());
        out.extend_from_slice(&glyph.top.to_le_bytes());
        out.extend_from_slice(&glyph.width.to_le_bytes());
        out.extend_from_slice(&glyph.height.to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += glyph.bits.len() as u32;
    }
    for glyph in &glyphs {
        out.extend_from_slice(&glyph.bits);
    }
    Ok(out)
}

fn raster(font: &Font, codepoint: u32, index: u16, px: f32) -> Glyph {
    let (metrics, coverage) = font.rasterize_indexed(index, px);
    let (width, height) = (metrics.width, metrics.height);
    // Crop to the thresholded ink so blank rows and columns cost nothing.
    let ink = |x: usize, y: usize| coverage[y * width + x] >= THRESHOLD;
    let rows: Vec<usize> = (0..height).filter(|&y| (0..width).any(|x| ink(x, y))).collect();
    let cols: Vec<usize> = (0..width).filter(|&x| (0..height).any(|y| ink(x, y))).collect();
    let top_full = metrics.ymin + height as i32;
    let (Some(&y0), Some(&y1), Some(&x0), Some(&x1)) = (rows.first(), rows.last(), cols.first(), cols.last()) else {
        return Glyph {
            codepoint,
            left: 0,
            top: 0,
            width: 0,
            height: 0,
            bits: Vec::new(),
        };
    };
    let (w, h) = (x1 - x0 + 1, y1 - y0 + 1);
    let mut bits = vec![0u8; (w * h).div_ceil(8)];
    for y in 0..h {
        for x in 0..w {
            if ink(x0 + x, y0 + y) {
                let bit = y * w + x;
                bits[bit / 8] |= 0x80 >> (bit % 8);
            }
        }
    }
    Glyph {
        codepoint,
        left: (metrics.xmin + x0 as i32) as i16,
        top: (top_full - y0 as i32) as i16,
        width: w as u16,
        height: h as u16,
        bits,
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
