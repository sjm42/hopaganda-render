# Contributor instructions for the shared renderer

This repository holds the renderer implementation, released as 1.0.0. Read the current [milestone](https://github.com/sjm42/hopaganda-proto/blob/master/development/milestones.md) before implementation. Follow the [shared workflow](https://github.com/sjm42/hopaganda-proto/blob/master/development/collaboration.md) and [review checklist](https://github.com/sjm42/hopaganda-proto/blob/master/development/review.md). Offline, find the shared guides under the sibling `hopaganda-proto/development/` directory.

## Firmware requirements

- Write the entire Hopaganda firmware application in Rust, including startup, board drivers and hardware adapters.
  Do not write, generate or add C or C++ source, headers, shims or custom native ESP-IDF components.
- Define a Rust `fn main()` for each firmware binary and build it with Cargo. For ESP-IDF builds, use `esp-idf-sys` with
  `binstart` and use `embuild` in `build.rs` to propagate the SDK configuration and linker arguments. Use the standard
  SDK and bootloader through this build flow.
- Prefer the high-level `esp-idf-svc` and HAL APIs. Use Rust SDK bindings when those APIs lack an operation. Keep
  ESP-IDF dependencies in the firmware crates.

## Ownership and checks

Read [layout design](docs/rendering.md) and [canonical pixels](https://github.com/sjm42/hopaganda-proto/blob/master/docs/rendering.md). Own layout and host preview. Firmware translates canonical indices into controller-native data. Keep inputs deterministic and platform-independent. No ESP-IDF, networking or device I/O. Host PNG is optional for embedded builds.

Use stable Rust for Linux. Run `cargo test --all-features` and check the embedded feature selection (default features, `xtensa-esp32s3-espidf`). Compare packed fixtures and SHA-256 across targets. Include Unicode and markup fallback, all rotations, literal credentials, unbranded builds and independently decoded QR tests. A desktop preview is not a hardware scan.

Respect font notices. Never commit private logos. Coordinate any changes to pixel IDs, geometry or template fields with the protocol owner before changing consumers.

## Working agreements

- One writer per repository. Inspect status and preserve unrelated edits. Use adjacent checkouts for local path dependencies. Bring cross-component changes to the protocol owner with a reproducer and compatibility impact.
- English, Rust 2024, snake_case modules, CamelCase types, 120-column formatting and consistent imports. Use `cargo fmt --check` and Clippy when a manifest exists. Avoid panic, expect and unwrap in operational paths. Favor focused local tests and justified dependencies. No CI or container requirement.
- Retain the MIT license for project work and preserve third-party notices. Use SPDX identifiers where appropriate. Keep private branding, infrastructure secrets, real backups and installation data out of Git. Public fixtures are fictional.
- Verify changes and inspect the staged diff before any local commit. No remote pushes, tags or history rewrites without explicit direction. Report the exact checks, commits, dependency revisions and remaining hardware gaps. Update relevant documentation when behaviour changes.
