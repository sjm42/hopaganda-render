# Hopaganda Render

One Rust renderer for a Linux preview and the physical sign. Given the same directive, layout, assets and display profile, both targets should produce identical packed pixels. The relay sends those pixels to the sign. Politburo can convert them to a preview PNG.

**Design stage.** No library or fonts are distributed yet. First target the landscape and rotated 800 × 480 E1002 guest Wi-Fi sign. The small relay OLED uses its own text-only diagnostic view.

- [Layouts, typography, branding and validation](docs/rendering.md)
- [Canonical pixels and delivery](https://github.com/sjm42/hopaganda-proto/blob/master/docs/rendering.md) · [Directive schemas](https://github.com/sjm42/hopaganda-proto/blob/master/docs/protocol.md)
- [Contributing](AGENTS.md) · [Changelog](CHANGELOG.md) · [MIT](LICENSE)
