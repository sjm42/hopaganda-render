// SPDX-License-Identifier: MIT
//! Hash the font strikes and convert the optional private logo into a 1-bit bitmap.
//!
//! The logo comes from `branding/company-logo.png` (ignored by Git) or the path in `HOPAGANDA_LOGO`. It is composited
//! on white, thresholded at half luminance and placed in a white 256 × 64 px box, so every logo takes the same slot:
//! flush left, to line up with the heading below it, and centred vertically.
//! A logo that fits is never scaled; only a larger one is reduced with integer box filtering. With no file the build is
//! unbranded.

use std::{env, fs, io::BufReader, path::PathBuf};

use sha2::{Digest, Sha256};

const BOX_WIDTH: u32 = 256;
const BOX_HEIGHT: u32 = 64;
const STYLES: [&str; 4] = ["regular", "bold", "italic", "bold-italic"];
const SIZES: [u16; 6] = [20, 24, 28, 32, 40, 56];

fn main() -> Result<(), String> {
    let out = PathBuf::from(env::var("OUT_DIR").map_err(|e| e.to_string())?);
    println!("cargo:rerun-if-changed=assets/fonts");
    println!("cargo:rerun-if-env-changed=HOPAGANDA_LOGO");

    let mut fonts = Sha256::new();
    for style in STYLES {
        for size in SIZES {
            let path = format!("assets/fonts/{style}-{size}.hgf");
            println!("cargo:rerun-if-changed={path}");
            let bytes = fs::read(&path).map_err(|e| format!("{path}: {e}"))?;
            fonts.update((bytes.len() as u64).to_le_bytes());
            fonts.update(&bytes);
        }
    }
    let font_id: [u8; 32] = fonts.finalize().into();

    let logo_path =
        env::var_os("HOPAGANDA_LOGO").map_or_else(|| PathBuf::from("branding/company-logo.png"), PathBuf::from);
    // Cargo treats a missing watched path as changed, which would rebuild every dependant on every build. Watch the
    // logo when it exists, else the folder that would receive it: Git keeps `branding/` present, and adding a file
    // changes the folder's own time even when the copy keeps an older file time. Never watch further up.
    let logo = if logo_path.is_file() {
        println!("cargo:rerun-if-changed={}", logo_path.display());
        Some(convert_logo(&logo_path)?)
    } else {
        match logo_path.parent().filter(|p| p.is_dir()) {
            Some(folder) => println!("cargo:rerun-if-changed={}", folder.display()),
            None => println!(
                "cargo:warning=The folder for {} is missing: add it, then clean",
                logo_path.display()
            ),
        }
        println!(
            "cargo:warning=No logo at {}: this build is unbranded",
            logo_path.display()
        );
        None
    };

    let mut code = format!("pub(crate) const FONT_ID: [u8; 32] = {font_id:?};\n");
    match logo {
        Some((width, height, bits)) => {
            fs::write(out.join("logo.bits"), &bits).map_err(|e| e.to_string())?;
            code.push_str(&format!(
                "pub(crate) const LOGO: Option<(u16, u16, &[u8])> = \
                 Some(({width}, {height}, include_bytes!(concat!(env!(\"OUT_DIR\"), \"/logo.bits\"))));\n"
            ));
        }
        None => code.push_str("pub(crate) const LOGO: Option<(u16, u16, &[u8])> = None;\n"),
    }
    fs::write(out.join("assets.rs"), code).map_err(|e| e.to_string())
}

fn convert_logo(path: &PathBuf) -> Result<(u16, u16, Vec<u8>), String> {
    let file = fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut decoder = png::Decoder::new(BufReader::new(file));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(|e| format!("logo: {e}"))?;
    let size = reader.output_buffer_size().ok_or("logo: image too large")?;
    let mut buf = vec![0; size];
    let info = reader.next_frame(&mut buf).map_err(|e| format!("logo: {e}"))?;
    let (w, h) = (info.width, info.height);
    let channels = info.color_type.samples();
    if w == 0 || h == 0 || w > 8192 || h > 8192 {
        return Err("logo: unsupported dimensions".into());
    }
    // Luminance composited on white, 0..=255.
    let luma = |x: u32, y: u32| -> u32 {
        let p = &buf[(y * w + x) as usize * channels..][..channels];
        let (l, a) = match channels {
            1 => (u32::from(p[0]), 255),
            2 => (u32::from(p[0]), u32::from(p[1])),
            3 => (
                (299 * u32::from(p[0]) + 587 * u32::from(p[1]) + 114 * u32::from(p[2])) / 1000,
                255,
            ),
            _ => (
                (299 * u32::from(p[0]) + 587 * u32::from(p[1]) + 114 * u32::from(p[2])) / 1000,
                u32::from(p[3]),
            ),
        };
        (l * a + 255 * (255 - a)) / 255
    };
    // Fit the box, never enlarging. Integer arithmetic keeps the result reproducible.
    let (tw, th) = if w <= BOX_WIDTH && h <= BOX_HEIGHT {
        (w, h)
    } else if w * BOX_HEIGHT >= h * BOX_WIDTH {
        (BOX_WIDTH, (h * BOX_WIDTH / w).max(1))
    } else {
        ((w * BOX_HEIGHT / h).max(1), BOX_HEIGHT)
    };
    // White padding: flush left, centred vertically.
    let (left, top) = (0, (BOX_HEIGHT - th) / 2);
    let mut bits = vec![0u8; (BOX_WIDTH * BOX_HEIGHT).div_ceil(8) as usize];
    for ty in 0..th {
        for tx in 0..tw {
            let (x0, x1) = (tx * w / tw, ((tx + 1) * w / tw).max(tx * w / tw + 1));
            let (y0, y1) = (ty * h / th, ((ty + 1) * h / th).max(ty * h / th + 1));
            let mut sum = 0u64;
            for y in y0..y1 {
                for x in x0..x1 {
                    sum += u64::from(luma(x, y));
                }
            }
            let count = u64::from((x1 - x0) * (y1 - y0));
            if sum < 128 * count {
                let bit = ((top + ty) * BOX_WIDTH + left + tx) as usize;
                bits[bit / 8] |= 0x80 >> (bit % 8);
            }
        }
    }
    Ok((BOX_WIDTH as u16, BOX_HEIGHT as u16, bits))
}
