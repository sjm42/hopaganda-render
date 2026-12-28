# Changelog

## 1.4.0 (2026-12-28)

- Dependency updates.

## 1.3.2 (2026-12-27)

- Dependency updates.

## 1.3.1 (2026-12-22)

- Locked to hopaganda-proto 1.6.0.

## 1.3.0 (2026-12-21)

- Rebuild when a logo is added to a fresh clone: Git keeps `branding/` present and the build watches only the logo or
  its folder. An unbranded build prints a Cargo warning.

## 1.2.0 (2026-12-19)

- Landscape only: `Rotation` is gone and `Profile::e1002()` takes no argument. Render identities still hash a
  rotation of 0, so every landscape identity and fixture is unchanged. The portrait fixtures are removed.
- `bitmap`: the relay's 5 × 7 OLED font, now shared, with `%` added and `width` and scaled `draw` helpers. Displays
  draw their status line with it.

## 1.0.0 (2026-12-19)

The first release of the standalone system: relay, displays and no central service. Developed as 0.2.0.

- Used by the relay to render content for displays.
- `Document::with_operation` replaces `from_operation` and covers templates 2–5 from the wire.
- `[center]` markup: marker lines centre the lines between them, or wrap one line to centre it. `LAYOUT_REVISION` 3.
- Markup colours are named after the panel inks: `[black]`, `[red]`, `[yellow]`, `[blue]`, `[green]`. Yellow is
  faint on white. `LAYOUT_REVISION` 4.
- The logo is placed unscaled in a white 256 × 64 px box, flush left and centred vertically; only a larger logo is
  reduced.
- Guest Wi-Fi: the logo sits in the top-left corner and the heading is left-aligned below it; labels are bold.
  `Wifi` takes optional `heading_color`, `label_color` and `scan_color` (`Ink`), wire template revision 2.
  `LAYOUT_REVISION` 5; the Wi-Fi reference fingerprints changed, others did not, and a `wifi-colors` fixture is new.
- Guest Wi-Fi heading alignment: `Wifi::heading_align` (`Align`: left, center, right; `None` is left), also wire
  template revision 2. Text alignment gains `Right`. New `wifi-center` and `wifi-right` fixtures; existing pixels are
  unchanged.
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
