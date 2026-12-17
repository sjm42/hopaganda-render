// SPDX-License-Identifier: MIT
//! Write one shared fixture as a zlib frame stream for development delivery, and print its fingerprint.
//!
//! `cargo run --example frame --features fixtures -- <fixture name> <output.zlib>`
//! Without arguments, lists the fixture names.

use std::{env, fs, process::ExitCode};

use hopaganda_render::{fixtures, render};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let all = fixtures::all();
    let [name, output] = args.as_slice() else {
        eprintln!("Usage: frame <fixture> <output.zlib>");
        for fixture in &all {
            eprintln!("  {}", fixture.name);
        }
        return ExitCode::FAILURE;
    };
    let Some(fixture) = all.iter().find(|f| f.name == name) else {
        eprintln!("Unknown fixture {name}");
        return ExitCode::FAILURE;
    };
    let frame = match render(&fixture.document, &fixture.profile, &fixture.branding) {
        Ok(rendered) => rendered.frame,
        Err(error) => {
            eprintln!("{name}: {error}");
            return ExitCode::FAILURE;
        }
    };
    let stream = frame.compress();
    if let Err(error) = fs::write(output, &stream) {
        eprintln!("{output}: {error}");
        return ExitCode::FAILURE;
    }
    let fingerprint: String = frame.fingerprint().iter().map(|b| format!("{b:02x}")).collect();
    println!(
        "format={} width={} height={}",
        frame.format().id(),
        frame.width(),
        frame.height()
    );
    println!("fingerprint={fingerprint}");
    println!("bytes={}", stream.len());
    println!(
        "curl -H 'X-Hopaganda: 1' -H \"Authorization: Bearer $TOKEN\" -T {output} \
         'http://DISPLAY/api/v1/frame?format={}&width={}&height={}&fingerprint={fingerprint}'",
        frame.format().id(),
        frame.width(),
        frame.height()
    );
    ExitCode::SUCCESS
}
