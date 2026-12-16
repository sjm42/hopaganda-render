// SPDX-License-Identifier: MIT
//! Render every shared fixture, print its fingerprint and warnings, and write preview PNGs.
//!
//! `cargo run --example preview --features fixtures,png -- [output directory]`

use std::{env, fs, path::PathBuf, process::ExitCode, time::Instant};

use hopaganda_render::{fixtures, render};

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn main() -> ExitCode {
    let dir = env::args_os().nth(1).map(PathBuf::from);
    if let Some(dir) = &dir
        && let Err(e) = fs::create_dir_all(dir)
    {
        eprintln!("{}: {e}", dir.display());
        return ExitCode::FAILURE;
    }
    let mut failed = false;
    for fixture in fixtures::all() {
        let started = Instant::now();
        let result = render(&fixture.document, &fixture.profile, &fixture.branding);
        let elapsed = started.elapsed();
        match result {
            Ok(rendered) => {
                let frame = &rendered.frame;
                println!(
                    "{:<20} {} {:>6} B zlib {:>6} µs {:?}",
                    fixture.name,
                    hex(&frame.fingerprint()),
                    frame.compress().len(),
                    elapsed.as_micros(),
                    rendered.warnings
                );
                if let Some(dir) = &dir {
                    let path = dir.join(format!("{}.png", fixture.name));
                    let written = frame
                        .to_png()
                        .map_err(|e| e.to_string())
                        .and_then(|png| fs::write(&path, png).map_err(|e| e.to_string()));
                    if let Err(e) = written {
                        eprintln!("{}: {e}", path.display());
                        failed = true;
                    }
                }
            }
            Err(e) => {
                println!("{:<20} error {e}", fixture.name);
                failed = true;
            }
        }
    }
    if failed { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}
