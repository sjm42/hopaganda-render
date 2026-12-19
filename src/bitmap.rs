// SPDX-License-Identifier: MIT
//! A small 5 × 7 bitmap font for status text: the relay's OLED and the status line on display panels. Each glyph is
//! five columns with the top pixel in the low bit. Uppercase, lowercase, digits, `Å` and common punctuation; any other
//! character draws as `?`.

/// Glyph width and height in pixels, and the advance from one character to the next.
pub const WIDTH: i32 = 5;
pub const HEIGHT: i32 = 7;
pub const ADVANCE: i32 = 6;

/// The width of `text` at `scale`, without the gap after the last character.
pub fn width(text: &str, scale: i32) -> i32 {
    let count = i32::try_from(text.chars().count()).unwrap_or(i32::MAX);
    count.saturating_mul(ADVANCE * scale).saturating_sub(scale)
}

/// Call `set` for every ink pixel of `text` with its top-left corner at `(x, y)`, each font pixel a `scale` square.
pub fn draw(text: &str, x: i32, y: i32, scale: i32, mut set: impl FnMut(i32, i32)) {
    for (i, ch) in (0..).zip(text.chars()) {
        let left = x + i * ADVANCE * scale;
        for (column, bits) in (0..).zip(glyph(ch)) {
            for row in 0..HEIGHT {
                if bits & (1 << row) != 0 {
                    for dy in 0..scale {
                        for dx in 0..scale {
                            set(left + column * scale + dx, y + row * scale + dy);
                        }
                    }
                }
            }
        }
    }
}

/// The columns of one character.
pub fn glyph(c: char) -> [u8; 5] {
    match c {
        ' ' => [0; 5],
        'A' => [126, 9, 9, 9, 126],
        'B' => [127, 73, 73, 73, 54],
        'C' => [62, 65, 65, 65, 34],
        'D' => [127, 65, 65, 34, 28],
        'E' => [127, 73, 73, 73, 65],
        'F' => [127, 9, 9, 9, 1],
        'G' => [62, 65, 73, 73, 122],
        'H' => [127, 8, 8, 8, 127],
        'I' => [65, 65, 127, 65, 65],
        'J' => [32, 64, 65, 63, 1],
        'K' => [127, 8, 20, 34, 65],
        'L' => [127, 64, 64, 64, 64],
        'M' => [127, 2, 12, 2, 127],
        'N' => [127, 4, 8, 16, 127],
        'O' => [62, 65, 65, 65, 62],
        'P' => [127, 9, 9, 9, 6],
        'Q' => [62, 65, 81, 33, 94],
        'R' => [127, 9, 25, 41, 70],
        'S' => [38, 73, 73, 73, 50],
        'T' => [1, 1, 127, 1, 1],
        'U' => [63, 64, 64, 64, 63],
        'V' => [31, 32, 64, 32, 31],
        'W' => [127, 32, 24, 32, 127],
        'X' => [99, 20, 8, 20, 99],
        'Y' => [3, 4, 120, 4, 3],
        'Z' => [97, 81, 73, 69, 67],
        'Å' | 'å' => [120, 20, 21, 20, 120],
        'a' => [32, 84, 84, 84, 120],
        'b' => [127, 72, 68, 68, 56],
        'c' => [56, 68, 68, 68, 32],
        'd' => [56, 68, 68, 72, 127],
        'e' => [56, 84, 84, 84, 24],
        'f' => [8, 126, 9, 1, 2],
        'g' => [8, 84, 84, 84, 60],
        'h' => [127, 8, 4, 4, 120],
        'i' => [0, 68, 125, 64, 0],
        'j' => [32, 64, 68, 61, 0],
        'k' => [127, 16, 40, 68, 0],
        'l' => [0, 65, 127, 64, 0],
        'm' => [124, 4, 24, 4, 120],
        'n' => [124, 8, 4, 4, 120],
        'o' => [56, 68, 68, 68, 56],
        'p' => [124, 20, 20, 20, 8],
        'q' => [8, 20, 20, 24, 124],
        'r' => [124, 8, 4, 4, 8],
        's' => [72, 84, 84, 84, 32],
        't' => [4, 63, 68, 64, 32],
        'u' => [60, 64, 64, 32, 124],
        'v' => [28, 32, 64, 32, 28],
        'w' => [60, 64, 48, 64, 60],
        'x' => [68, 40, 16, 40, 68],
        'y' => [12, 80, 80, 80, 60],
        'z' => [68, 100, 84, 76, 68],
        '0' => [62, 81, 73, 69, 62],
        '1' => [0, 66, 127, 64, 0],
        '2' => [98, 81, 73, 73, 70],
        '3' => [34, 65, 73, 73, 54],
        '4' => [24, 20, 18, 127, 16],
        '5' => [39, 69, 69, 69, 57],
        '6' => [62, 73, 73, 73, 48],
        '7' => [1, 113, 9, 5, 3],
        '8' => [54, 73, 73, 73, 54],
        '9' => [6, 73, 73, 73, 62],
        '.' => [0, 96, 96, 0, 0],
        ':' => [0, 54, 54, 0, 0],
        '/' => [32, 16, 8, 4, 2],
        '#' => [20, 127, 20, 127, 20],
        '%' => [35, 19, 8, 100, 98],
        '?' => [2, 1, 81, 9, 6],
        '-' => [8, 8, 8, 8, 8],
        '_' => [64, 64, 64, 64, 64],
        '!' => [0, 0, 95, 0, 0],
        '+' => [8, 8, 62, 8, 8],
        ',' => [0, 64, 32, 0, 0],
        '@' => [62, 65, 93, 85, 30],
        '=' => [20, 20, 20, 20, 20],
        '*' => [20, 8, 62, 8, 20],
        '(' => [0, 28, 34, 65, 0],
        ')' => [65, 34, 28, 0, 0],
        // Anything else shows as a question mark.
        _ => [2, 1, 81, 9, 6],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_and_placeholders_have_glyphs() {
        let unknown = glyph('\u{1f389}');
        assert_eq!(glyph('?'), unknown);
        for ch in "%#-:0123456789abcdef".chars() {
            assert_ne!(glyph(ch), unknown, "{ch}");
        }
    }

    #[test]
    fn draws_scaled_pixels_inside_the_text_box() {
        let mut pixels = alloc::vec::Vec::new();
        draw("1%", 10, 20, 2, |x, y| pixels.push((x, y)));
        assert_eq!(width("1%", 2), 22);
        assert!(!pixels.is_empty());
        assert!(
            pixels
                .iter()
                .all(|&(x, y)| (10..32).contains(&x) && (20..34).contains(&y))
        );
    }
}
