# Font strikes

1-bit bitmap strikes of **JetBrains Mono NL 2.304** (the no-ligature family) Regular, Bold, Italic and Bold Italic
at 20, 24, 28, 32, 40 and 56 px. Copyright 2020 The JetBrains Mono Project Authors, licensed under the
[SIL Open Font License 1.1](OFL.txt). See [AUTHORS.txt](AUTHORS.txt). The strikes are a modified version of the font
software under the OFL and keep that license. The rest of this repository is MIT.

Coverage: Basic Latin, Latin-1, Latin Extended-A, Romanian comma-below letters, Greek, basic Cyrillic plus Ґ/ґ,
dashes, quotes, bullet, ellipsis, primes, guillemets, currency signs, №, ™, arrows and minus. Record 0 of each strike
is the font's `.notdef` box, drawn for unsupported characters.

## Regenerating

The generator checks the SHA-256 of each source file before writing anything:

| File | SHA-256 |
|---|---|
| JetBrainsMonoNL-Regular.ttf | `fb3b2575d7b0657359707993288f12a7360344d39387bb26050e276d61f6bd2a` |
| JetBrainsMonoNL-Bold.ttf | `0198e841824025f8876e5c297f0b9b497ee8d6eb9969710a3328e1303f996ec3` |
| JetBrainsMonoNL-Italic.ttf | `c7392a134293e1af1d36fbf04940dd844f632afbf97f8325d1591d3af5096cb8` |
| JetBrainsMonoNL-BoldItalic.ttf | `6c2716f2e85101f4109a8c16916061eb38176b3b10342834858d6221ec2fda1b` |

These are the `fonts/ttf/` files of the upstream 2.304 release archive.

```sh
cargo run -p hopaganda-fontgen -- /path/to/JetBrainsMono-2.304/fonts/ttf assets/fonts
```

Rasterization runs the fonts' own TrueType hinting instructions in monochrome mode with `skrifa` (the equivalent of
FreeType's `FT_LOAD_TARGET_MONO`), which snaps stems to whole pixels, then fills the hinted outlines with `zeno` and
keeps pixels with at least 50 % coverage. Both versions are pinned in `Cargo.lock`. Any change to the strikes
changes `font_id()` and therefore every render identity. Bump `LAYOUT_REVISION` and re-measure the reference
fingerprints in `tests/fixtures.rs`.
