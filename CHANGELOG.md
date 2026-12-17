# Changelog

## Unreleased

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
- `frame` example: writes one fixture as a zlib stream with its fingerprint, for development upload to a sign.
- Hinted strikes and a 24 px floor (footer and smallest credential size, formerly 20 px), from E1002 panel
  photographs. `LAYOUT_REVISION` 2.

No software release yet. This repository versions independently of the wire protocol.
