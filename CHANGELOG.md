# Changelog

## 0.2.0 (unreleased)

- Version aligned with the 0.2.0 milestone; used by the relay to render content for displays.
- `Document::with_operation` replaces `from_operation` and covers templates 2–5 from the wire.
- `[center]` markup: marker lines centre the lines between them, or wrap one line to centre it. `LAYOUT_REVISION` 3.
- Markup colours are named after the panel inks: `[black]`, `[red]`, `[yellow]`, `[blue]`, `[green]`. Yellow is
  faint on white. `LAYOUT_REVISION` 4.
- The logo is centred unscaled in a white 256 × 64 px box; only a larger logo is reduced.
- The build script no longer watches a missing logo file, which rebuilt the renderer and every firmware on each build.

## 0.1.0

- Dependencies: `miniz_oxide` 0.9, `png` 0.18, `sha2` 0.11, `rqrr` 0.11. Fingerprints and strikes unchanged.
- Canonical frame packing for formats 1–3, validation, SHA-256 fingerprint, zlib output and bounded decompression
  that rejects truncated, trailing, overlong and checksum-failing streams.
- Templates PlainText, Announcement, Wifi, TextQr and Information, a local test pattern, 0°/90°/180°/270° rotation.
- Author markup with literal fallback, word wrap and ellipsis warnings, `.notdef` fallback warnings.
- Wi-Fi credentials shown complete with shrinking and character wrapping, or rejected. ZXing payload escaping and QR
  codes with whole modules and a four-module quiet zone, decoded independently in tests.
- Pinned JetBrains Mono NL 2.304 bitmap strikes with OFL notice, offline generator that applies the
  fonts' monochrome TrueType hinting for even stems, optional build-time logo.
- Render identities, shared fixtures with reference fingerprints, preview example with PNG output.
- `glyphs`: public single-line text from individually linkable strikes, for local screens without the layout engine.
- `frame` example: writes one fixture as a zlib stream with its fingerprint, for development upload to a display.
- Hinted strikes and a 24 px floor (footer and smallest credential size, formerly 20 px), from E1002 panel
  photographs. `LAYOUT_REVISION` 2.

No tagged release yet. This repository versions independently of the wire protocol.
