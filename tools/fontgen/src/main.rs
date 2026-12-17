// SPDX-License-Identifier: MIT
//! Rasterize the pinned JetBrains Mono NL 2.304 faces into 1-bit strikes.
//!
//! The fonts carry TrueType hinting instructions. `skrifa` runs them in monochrome mode (FreeType's
//! `FT_LOAD_TARGET_MONO`), which snaps stems to whole pixels so a 1-bit strike gets even strokes. `zeno` fills the
//! hinted outlines, and a pixel is ink when its coverage reaches one half.
//!
//! Runs on a development host only. The renderer reads the committed output with integer code, so the firmware never
//! rasterizes outlines and Linux and ESP32 output cannot diverge through floating point.
//!
//! Usage: `cargo run -p hopaganda-fontgen -- <directory with the four NL .ttf files> [output directory]`

use std::{env, fs, path::PathBuf, process::ExitCode};

use sha2::{Digest, Sha256};
use skrifa::{
    FontRef, GlyphId, MetadataProvider,
    instance::{LocationRef, Size},
    outline::{DrawSettings, Engine, HintingInstance, HintingOptions, OutlineGlyphCollection, OutlinePen, Target},
};
use zeno::{Command, Format, Mask, PathBuilder};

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
        let font = FontRef::new(&bytes).map_err(|e| format!("{file}: {e}"))?;
        for size in SIZES {
            let blob = strike(&font, size)?;
            let path = output.join(format!("{style}-{size}.hgf"));
            fs::write(&path, &blob).map_err(|e| format!("{}: {e}", path.display()))?;
            println!("{} {} bytes", path.display(), blob.len());
        }
    }
    Ok(())
}

fn strike(font: &FontRef, size: u16) -> Result<Vec<u8>, String> {
    let px = Size::new(f32::from(size));
    let lines = font.metrics(px, LocationRef::default());
    let ascent = lines.ascent.ceil() as u16;
    let descent = (-lines.descent).ceil() as u16;

    let outlines = font.outline_glyphs();
    let options = HintingOptions {
        engine: Engine::Interpreter,
        target: Target::Mono,
    };
    let hinter = HintingInstance::new(&outlines, px, LocationRef::default(), options)
        .map_err(|e| format!("hinting at {size} px: {e}"))?;
    let charmap = font.charmap();
    let m = charmap.map('M').ok_or("font has no M")?;
    let (_, m_advance) = raster(&outlines, &hinter, 'M' as u32, m)?;
    let advance = m_advance.ok_or("hinter gave no advance for M")?.round() as u16;

    // Entry 0 is the .notdef box, used as the visible fallback for unsupported characters.
    let mut glyphs = vec![raster(&outlines, &hinter, 0, GlyphId::NOTDEF)?.0];
    for &(first, last) in RANGES {
        for codepoint in first..=last {
            let Some(c) = char::from_u32(codepoint) else { continue };
            let Some(index) = charmap.map(c).filter(|&i| i != GlyphId::NOTDEF) else {
                continue;
            };
            glyphs.push(raster(&outlines, &hinter, codepoint, index)?.0);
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

/// Collects an outline as a `zeno` path, flipping font y-up to raster y-down.
struct Path(Vec<Command>);

impl OutlinePen for Path {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to([x, -y]);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to([x, -y]);
    }
    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        self.0.quad_to([cx, -cy], [x, -y]);
    }
    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        self.0.curve_to([cx0, -cy0], [cx1, -cy1], [x, -y]);
    }
    fn close(&mut self) {
        self.0.close();
    }
}

/// Rasterizes one hinted glyph; also returns the hinted advance width.
fn raster(
    outlines: &OutlineGlyphCollection,
    hinter: &HintingInstance,
    codepoint: u32,
    index: GlyphId,
) -> Result<(Glyph, Option<f32>), String> {
    let empty = Glyph {
        codepoint,
        left: 0,
        top: 0,
        width: 0,
        height: 0,
        bits: Vec::new(),
    };
    let outline = outlines.get(index).ok_or(format!("U+{codepoint:04X}: no outline"))?;
    let mut path = Path(Vec::new());
    let metrics = outline
        .draw(DrawSettings::hinted(hinter, false), &mut path)
        .map_err(|e| format!("U+{codepoint:04X}: {e}"))?;
    if path.0.is_empty() {
        return Ok((empty, metrics.advance_width));
    }
    let (coverage, place) = Mask::new(&path.0).format(Format::Alpha).render();
    let width = place.width as usize;
    let height = place.height as usize;
    // Crop to the thresholded ink so blank rows and columns cost nothing.
    let ink = |x: usize, y: usize| coverage[y * width + x] >= THRESHOLD;
    let rows: Vec<usize> = (0..height).filter(|&y| (0..width).any(|x| ink(x, y))).collect();
    let cols: Vec<usize> = (0..width).filter(|&x| (0..height).any(|y| ink(x, y))).collect();
    let (Some(&y0), Some(&y1), Some(&x0), Some(&x1)) = (rows.first(), rows.last(), cols.first(), cols.last()) else {
        return Ok((empty, metrics.advance_width));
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
    let glyph = Glyph {
        codepoint,
        left: (place.left + x0 as i32) as i16,
        top: -(place.top + y0 as i32) as i16,
        width: w as u16,
        height: h as u16,
        bits,
    };
    Ok((glyph, metrics.advance_width))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
