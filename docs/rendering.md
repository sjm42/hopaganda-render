# Rendering design

## Public boundary

Inputs are a resolved typed directive, landscape panel dimensions and format, template version, renderer version and deterministic assets. Output is the [shared packed framebuffer](https://github.com/sjm42/hopaganda-proto/blob/master/docs/rendering.md) plus structured layout warnings or a failure. Never depend on host-local fonts, a clock, network data, ESP-IDF or controller-specific palette codes.

The standalone relay accepts typed values from the editor. Politburo will supply the same values for managed signs. A relay owns layout, font rendering and QR generation. A sign handles controller-specific conversion. Use integer or fixed-point layout where practical, with explicit rounding. Produce a host PNG from the very same pixels. The relay web UI previews the pixels with browser canvas. The standalone relay holds its current compressed default frame in RAM and releases the uncompressed rendering buffer.

## Guest Wi-Fi layout

The first rich layout displays one visible WPA/WPA2 Personal network. Include both the human-readable password and a locally generated join QR. Keep guest credentials independent of infrastructure settings. No hidden or enterprise SSIDs, open networks, multiple networks or QR-only policy required initially.

| Region | Landscape starting layout |
|---|---|
| Header | Optional embedded company mark in the top-left corner, the heading (default “Welcome!”) below it, left-aligned unless the Wifi chooses centre or right |
| Left column | Configurable bold “Guest Wi-Fi” and “Password” labels with literal values |
| Right column | Black QR on white with an approximately 300 px square budget |
| Instruction | Configurable “Scan to connect” below the code |

Allow roughly 20 px margins. Signs are mounted landscape only, so layouts use the panel's own pixel frame with no rotation.

Preserve case, spaces and punctuation. Reduce font size within a tested legibility range, then wrap at character boundaries without inserting a hyphen or changing the stored value. If the complete credential cannot be shown alongside a valid QR, reject the layout, retain the previous good state and report the error. Never truncate credential or QR content.

Use the [ZXing Wi-Fi convention](https://github.com/zxing/zxing/wiki/Barcode-Contents#wi-fi-network-config-android-ios-11). An illustrative payload is `WIFI:T:WPA;S:Example-Guest;P:example-password;;`. Escape backslashes, semicolons, commas, double quotes and colons in individual fields. Use integer modules, a [four-module quiet zone](https://www.qrcode.com/en/howto/code.html) on all sides and no logo overlay. Validate capacity and scan at the intended distance. The general TextQr layout accepts literal QR text.

## Typography and authoring

Use a pinned subset of [JetBrains Mono](https://www.jetbrains.com/lp/mono/) regular, bold, italic and bold italic without programming ligatures. Include the copyright and [SIL Open Font License](https://github.com/JetBrains/JetBrainsMono/blob/master/OFL.txt) with redistributed fonts. Validate Latin and extended Latin including Finnish, Swedish and Baltic examples, Greek, Cyrillic, common punctuation, degree and currency signs. UTF-8 input is broader than glyph coverage. Provide a predictable fallback and warning. Do not present an ambiguous replacement glyph as a valid credential.

Starting sizes in pixels are 56 and 40 for headings, 32 for body and 24 for small text and footer. Test at moderate viewing distance. Tune metrics from real panels: on the E1002, hinted regular 24 px reads well and 20 px looks thin.

| Author input | Meaning |
|---|---|
| `# Heading` and `## Heading` at line start | Large and small heading |
| `*text*`, `**text**`, `***text***` | Italic, bold, both |
| Newline and empty line | Line break and paragraph break |
| `[red]text[/red]` | Colour: `black`, `red`, `yellow`, `blue` or `green` |
| `[center]` and `[/center]` alone on their lines | Centre the lines between them, headings included |
| `[center]text[/center]` around a whole line | Centre that line |

Authors name the panel's ink colours directly. Templates keep their own roles for headings and labels. Map to a limited six-colour palette or monochrome emphasis. Preserve contrast, especially for QR and passwords. No inverted theme initially. Unmatched delimiters remain literal, as do nested or unpaired centring markers. Unknown colours inherit the default. Never parse markup in credential or QR fields. Wrap general text on words, truncate the last available line with an ellipsis where possible and return a warning. A changed transmission timestamp alone must never alter pixels.

## Branding and evolution

A public build works with no private files. An optional ignored `branding/company-logo.png` supplies a monochrome mark at build time. Target a box around 256 × 64 px preserving aspect ratio. Support omission even when the asset exists. The Linux and firmware builds need the same asset identity to predict matching pixels. Use fictional public fixtures only. No font or image upload service.

Start with compiled templates. A future relay may cache versioned declarative layouts and receive only complete typed values. Evaluate Tera separately for flash, execution bounds and determinism before adopting a runtime engine. Never execute arbitrary author scripts.

## Verification fixtures

Compare Linux and S3 pixel hashes for plain text, markup, corner labels, monochrome and palette strips, an absent logo and a synthetic logo. Change font or configuration and check invalidation. Test a long guest password, escaping, non-ASCII, whitespace and unsupported characters. Decode QR codes independently from the final packed pixels and compare the recovered credentials byte for byte. Test real Android and iOS scans separately. Report peak memory, render time, compressed size and revision. No reference hashes have been measured yet.

## Implementation decisions

These choices fill gaps in the design above. Each is local to the renderer unless marked **coordinate**.

- **Determinism by construction.** Glyphs are committed 1-bit strikes rasterized offline from the pinned font (see
  [font notices](../assets/fonts/README.md)). Runtime layout, blitting and QR placement use integers only.
  The library cross-compiles for `xtensa-esp32s3-espidf`. Strikes cost about 0.9 MB of flash.
- **Sizes.** Headings 56 → 40 bold, body 32, labels, instruction and footer 24. Credentials shrink together
  through 32, 28 and 24 bold, then break at character boundaries. 24 px is the legibility floor, chosen on the
  E1002 panel. Body text stays regular so that bold markup keeps its meaning.
- **Hinting.** Strikes come from the fonts' TrueType instructions run in monochrome mode, so stems are whole pixels
  and even. Unhinted regular strikes looked ragged on the panel.
- **Inputs.** `Document` is the renderer's typed input. Only PlainText and Blank map from `hopaganda-proto` today;
  Announcement, Wifi, TextQr and Information use the field order proposed in the protocol, at template revision 1;
  Wifi revision 2 adds optional heading, label and scan instruction colours and a heading alignment (left, centre or
  right, across the full width under the logo).
  **Coordinate** their wire assignment and byte limits with the protocol owner.
- **Wi-Fi validation.** SSID 1–32 bytes. Passphrase 8–63 bytes, or exactly 64 hex digits. Every credential
  character must have a bold glyph, otherwise the layout is rejected. Control characters and U+00A0 are rejected.
- **Centring.** `[center]`/`[/center]` marker lines centre the rows between them; a line wrapped in the pair is
  centred alone. Other text stays left-aligned.
- **Markup scope.** PlainText, Announcement body and TextQr body use markup. Titles, headings, labels, footers,
  Information pairs, credentials and QR text are literal.
- **Colour.** Markup names the inks: `black`, `red`, `yellow`, `blue`, `green`. White is the background only. Yellow
  on white is faint, so keep it for large bold text. Template text is black, labels blue. The Guest Wi-Fi template
  can choose any ink for its heading, labels and scan instruction. Mono and gray draw all text black. QR codes,
  logos and credentials are always black on white. `LAYOUT_REVISION` 5.
- **Orientation.** Landscape only. Portrait rotation was removed after 1.0.0; render identities still hash a
  rotation of 0, preserving that input for landscape. A renderer package version change still changes the render identity.
- **QR.** Medium error correction, raised if the version allows. Largest whole module within the budget, at least
  3 px, otherwise the layout is rejected.
- **Logo.** Composited on white, thresholded at half luminance and placed flush left, vertically centred, in a white
  256 × 64 box. A logo that fits is never scaled; a larger one is reduced by integer box filtering first.
  `HOPAGANDA_LOGO` can point at another file. A malformed runtime bitmap is ignored. The build watches the logo, or
  its folder while the file is missing; Git keeps `branding/` present for that. An unbranded build prints a Cargo
  warning. If an outside `HOPAGANDA_LOGO` folder did not exist, run `cargo clean -p hopaganda-render` once after
  creating it.
- **Identity.** `identity()` hashes renderer version, `LAYOUT_REVISION`, font strikes, profile, template and every
  visible field. The logo counts only when the document draws it. Revisions and timestamps are not inputs.
- **Warnings.** At most 32 per render, deduplicated, ending in `More` when capped. Errors never carry credential
  text, and `Debug` output for documents and frames hides content.
- **Test pattern.** A local `Document::TestPattern` with palette strips, border, corner labels and an up arrow, for
  checking palette order and orientation on a panel. It has no wire template.

### Open questions

- A space at a wrapped credential's line end or start is invisible. Is a visible marker wanted?
- ZXing suggests quoting an SSID or password that looks like hex. This is not implemented, because iOS support is
  unclear. Test on real phones.
- The legibility floor, QR minimum module size and colour roles need measurement on real panels.

### Measurements

Linux x86_64 release build, `cargo run --release --example preview --features fixtures,png`: about 0.5 ms per
Wi-Fi layout, under 0.2 ms for text, 2.7–5.7 KB zlib for Wi-Fi frames. Peak heap is one frame (192,000 bytes for
six colours) plus the QR matrix and small layout vectors. Reference fingerprints live in `tests/fixtures.rs`. The Wio-LR2021 bench
relay rendered a revision in 937 ms with about 80 KiB of stack in use. All five templates looked as previewed and a
phone joined Wi-Fi from the panel QR. Exact Linux/S3 fixture parity is a separate check.
[Relay hardware evidence](https://github.com/sjm42/hopaganda-relay/blob/master/docs/bring-up.md#hardware-evidence)
