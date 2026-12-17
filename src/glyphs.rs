// SPDX-License-Identifier: MIT
//! Single lines of JetBrains Mono for small local screens, such as a sign's diagnostics. This is glyph drawing only,
//! with no wrapping, markup or layout. The caller supplies the pixel writer, so it works with any canvas.
//!
//! ```
//! use hopaganda_render::glyphs::{Font, strikes};
//!
//! let font = Font::parse(strikes::REGULAR_24).unwrap();
//! let mut lit = 0;
//! let end = font.draw("Hello", 10, 10, |_x, _y| lit += 1);
//! assert_eq!(end, 10 + font.width("Hello"));
//! assert!(lit > 0);
//! ```

use crate::font::Strike;
pub use crate::font::{SIZES, strikes};

/// One parsed strike: a style at one pixel size. Monospace, so every character advances the same width.
#[derive(Clone, Copy)]
pub struct Font(Strike);

impl Font {
    /// Parse a strike from [`strikes`]. Naming the constant links only that strike into the program.
    pub fn parse(strike: &'static [u8]) -> Option<Self> {
        Strike::parse(strike).map(Self)
    }

    /// Any compiled style and size. This links every strike, about 0.9 MB.
    pub fn get(style: crate::Style, size: u16) -> Option<Self> {
        Strike::get(style, size).map(Self)
    }

    pub fn size(&self) -> u16 {
        self.0.size
    }

    /// Horizontal advance of every character.
    pub fn advance(&self) -> i32 {
        i32::from(self.0.advance)
    }

    /// Distance from the top of a line to its baseline.
    pub fn ascent(&self) -> i32 {
        i32::from(self.0.ascent)
    }

    /// Recommended distance between consecutive baselines.
    pub fn line_height(&self) -> i32 {
        i32::from(self.0.line_height)
    }

    /// Width of a line in pixels.
    pub fn width(&self, text: &str) -> i32 {
        self.advance()
            .saturating_mul(i32::try_from(text.chars().count()).unwrap_or(i32::MAX))
    }

    /// Whether the strike has a real glyph for the character. Others draw as a visible box.
    pub fn covers(&self, c: char) -> bool {
        self.0.covers(c)
    }

    /// Draw one line with its top-left corner at `(x, y)`, calling `plot` for every set pixel. Returns the x after the
    /// last character. Spaces and control characters only advance.
    pub fn draw(&self, text: &str, x: i32, y: i32, mut plot: impl FnMut(i32, i32)) -> i32 {
        let baseline = y + self.ascent();
        let mut pen = x;
        for c in text.chars() {
            if !c.is_whitespace() && !c.is_control() {
                let glyph = self.0.glyph(c).or_else(|| self.0.fallback());
                if let Some(g) = glyph {
                    let (left, top) = (pen + i32::from(g.left), baseline - i32::from(g.top));
                    let width = usize::from(g.width);
                    for row in 0..usize::from(g.height) {
                        for col in 0..width {
                            let bit = row * width + col;
                            if g.bits.get(bit / 8).is_some_and(|byte| byte & (0x80 >> (bit % 8)) != 0) {
                                plot(left + col as i32, top + row as i32);
                            }
                        }
                    }
                }
            }
            pen += self.advance();
        }
        pen
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_strikes_match_the_table() {
        for (blob, size) in [
            (strikes::REGULAR_20, 20),
            (strikes::BOLD_40, 40),
            (strikes::BOLD_ITALIC_56, 56),
        ] {
            let font = Font::parse(blob).unwrap();
            assert_eq!(font.size(), size);
            assert!(font.line_height() > font.ascent() && font.ascent() > 0);
            assert!(font.covers('Ä') && !font.covers('\u{1F600}'));
        }
        assert!(Font::parse(b"HGF1").is_none());
        assert!(Font::parse(&strikes::REGULAR_20[..100]).is_none());
        assert_eq!(Font::get(crate::Style::Bold, 40).map(|f| f.size()), Some(40));
    }

    #[test]
    fn draws_inside_its_box() {
        let font = Font::parse(strikes::REGULAR_32).unwrap();
        let (mut min_x, mut max_x, mut min_y, mut max_y) = (i32::MAX, i32::MIN, i32::MAX, i32::MIN);
        let end = font.draw("Wg|\u{1F600}", 100, 50, |x, y| {
            (min_x, max_x, min_y, max_y) = (min_x.min(x), max_x.max(x), min_y.min(y), max_y.max(y));
        });
        assert_eq!(end, 100 + 4 * font.advance());
        assert!(min_x >= 100 && max_x < end);
        assert!(min_y >= 50 && max_y < 50 + font.line_height());
        let mut blank = 0;
        font.draw("  \t", 0, 0, |_, _| blank += 1);
        assert_eq!(blank, 0);
    }
}
