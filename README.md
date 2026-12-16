# Hopaganda Render

<img src="images/hopaganda-logo.png" alt="Hopaganda logo" width="420">

One Rust renderer for a Linux preview and the physical sign. Given the same document, profile, branding and renderer
build, both targets produce identical packed pixels. The relay sends those pixels to the sign. Politburo can convert
them to a preview PNG.

**Unreleased 0.1.0.** Implements the [shared packed framebuffer](https://github.com/sjm42/hopaganda-proto/blob/master/docs/rendering.md)
(formats 1–3, fingerprint, bounded zlib), templates 1–5 plus a local test pattern, author markup, all four rotations,
locally generated QR codes, the optional build-time logo and render identities. The first target is the
800 × 480 E1002 guest Wi-Fi sign. The small relay OLED uses its own text-only diagnostic view.

```rust
use hopaganda_render::{Branding, Document, Profile, Rotation, Wifi, identity, render};

let document = Document::Wifi(Wifi::new("Example-Guest", "example-password"));
let profile = Profile::e1002(Rotation::Deg0);
let branding = Branding::built_in();
let key = identity(&document, &profile, &branding); // store with the sign's fingerprint
let rendered = render(&document, &profile, &branding)?; // Frame + warnings, or an error
let stream = rendered.frame.compress(); // zlib for BLE; fingerprint() for verification
```

| Feature | Use |
|---|---|
| *(none)* | Firmware: layout, pixels, fingerprint, zlib |
| `png` | Host preview PNG from the exact frame (Politburo, tools) |
| `proto` | `Document::from_operation` for `hopaganda-proto` records |
| `fixtures` | Shared verification fixtures for cross-target hash comparison |

```sh
cargo test --all-features
cargo run --example preview --features fixtures,png -- /tmp/preview   # hashes, sizes, timings, PNGs
```

- [Layouts, typography, branding and validation](docs/rendering.md)
- [Canonical pixels and delivery](https://github.com/sjm42/hopaganda-proto/blob/master/docs/rendering.md) · [Directive schemas](https://github.com/sjm42/hopaganda-proto/blob/master/docs/protocol.md)
- [Font notices](assets/fonts/README.md) · [Contributing](AGENTS.md) · [Changelog](CHANGELOG.md) · [MIT](LICENSE)
