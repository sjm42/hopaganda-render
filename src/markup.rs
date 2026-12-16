// SPDX-License-Identifier: MIT
//! The small author markup: `#`/`##` headings, `*`/`**`/`***` emphasis and `[role]…[/role]` colours.
//!
//! Unmatched delimiters stay literal. An emphasis opener must precede a non-space and a closer must follow one, so
//! `2 * 3 * 4` stays literal. Matched pairs nest properly: closing a pair turns any open delimiter inside it into
//! literal text. A matched tag with an unknown name is removed and its text inherits the surrounding colour. Never
//! use this for credentials or QR text.

use alloc::{string::String, vec::Vec};

use crate::{Role, Style};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Kind {
    Heading1,
    Heading2,
    Body,
}

/// One author line after markup. An empty `cells` list on a `Body` line is a paragraph break.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Line {
    pub kind: Kind,
    pub cells: Vec<Cell>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Cell {
    pub c: char,
    pub style: Style,
    pub role: Role,
}

pub(crate) fn parse(text: &str, default_role: Role) -> Vec<Line> {
    text.split('\n')
        .map(|line| {
            let line = line.strip_suffix('\r').unwrap_or(line);
            if let Some(rest) = line.strip_prefix("## ") {
                Line {
                    kind: Kind::Heading2,
                    cells: inline(rest, Role::Heading, Style::Bold),
                }
            } else if let Some(rest) = line.strip_prefix("# ") {
                Line {
                    kind: Kind::Heading1,
                    cells: inline(rest, Role::Heading, Style::Bold),
                }
            } else {
                Line {
                    kind: Kind::Body,
                    cells: inline(line, default_role, Style::Regular),
                }
            }
        })
        .collect()
}

/// Literal text in one style and role, with no markup interpretation.
pub(crate) fn literal(text: &str, role: Role, style: Style) -> Vec<Cell> {
    text.chars().map(|c| Cell { c, style, role }).collect()
}

#[derive(Clone, Debug)]
enum Token {
    Char(char),
    Stars(usize),
    Open(String),
    Close(String),
}

impl Token {
    fn literal(&self, out: &mut Vec<char>) {
        match self {
            Self::Char(c) => out.push(*c),
            Self::Stars(n) => out.extend(core::iter::repeat_n('*', *n)),
            Self::Open(name) => {
                out.push('[');
                out.extend(name.chars());
                out.push(']');
            }
            Self::Close(name) => {
                out.extend(['[', '/']);
                out.extend(name.chars());
                out.push(']');
            }
        }
    }
}

fn tokenize(text: &str) -> Vec<Token> {
    let chars: Vec<char> = text.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '*' {
            let start = i;
            while i < chars.len() && chars[i] == '*' {
                i += 1;
            }
            let n = i - start;
            if n <= 3 {
                tokens.push(Token::Stars(n));
            } else {
                tokens.extend(core::iter::repeat_n(Token::Char('*'), n));
            }
            continue;
        }
        if chars[i] == '[' {
            let close = chars.get(i + 1) == Some(&'/');
            let name_start = i + 1 + usize::from(close);
            let mut j = name_start;
            while j < chars.len() && chars[j].is_ascii_lowercase() && j - name_start < 16 {
                j += 1;
            }
            if j > name_start && chars.get(j) == Some(&']') {
                let name: String = chars[name_start..j].iter().collect();
                tokens.push(if close { Token::Close(name) } else { Token::Open(name) });
                i = j + 1;
                continue;
            }
        }
        tokens.push(Token::Char(chars[i]));
        i += 1;
    }
    tokens
}

fn is_space_before(tokens: &[Token], i: usize) -> bool {
    match i.checked_sub(1).and_then(|p| tokens.get(p)) {
        Some(Token::Char(c)) => c.is_whitespace(),
        None => true,
        _ => false,
    }
}

fn is_space_after(tokens: &[Token], i: usize) -> bool {
    match tokens.get(i + 1) {
        Some(Token::Char(c)) => c.is_whitespace(),
        None => true,
        _ => false,
    }
}

fn role_named(name: &str) -> Option<Role> {
    Some(match name {
        "foreground" => Role::Foreground,
        "heading" => Role::Heading,
        "accent" => Role::Accent,
        "success" => Role::Success,
        "warning" => Role::Warning,
        "important" => Role::Important,
        _ => return None,
    })
}

fn inline(text: &str, role: Role, base: Style) -> Vec<Cell> {
    let tokens = tokenize(text);
    // partner[i] = Some(j) marks a matched delimiter pair.
    let mut partner: Vec<Option<usize>> = alloc::vec![None; tokens.len()];
    let mut stack: Vec<usize> = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        let opener = match token {
            Token::Stars(n) => {
                let can_close = !is_space_before(&tokens, i);
                let found = can_close
                    .then(|| {
                        stack
                            .iter()
                            .rposition(|&o| matches!(tokens[o], Token::Stars(m) if m == *n))
                    })
                    .flatten();
                if let Some(pos) = found {
                    partner[stack[pos]] = Some(i);
                    partner[i] = Some(stack[pos]);
                    stack.truncate(pos);
                    continue;
                }
                !is_space_after(&tokens, i)
            }
            Token::Close(name) => {
                if let Some(pos) = stack
                    .iter()
                    .rposition(|&o| matches!(&tokens[o], Token::Open(m) if m == name))
                {
                    partner[stack[pos]] = Some(i);
                    partner[i] = Some(stack[pos]);
                    stack.truncate(pos);
                }
                continue;
            }
            Token::Open(_) => true,
            Token::Char(_) => false,
        };
        if opener {
            stack.push(i);
        }
    }

    let mut cells = Vec::new();
    let (mut bold, mut italic) = (0usize, 0usize);
    let mut roles: Vec<Role> = alloc::vec![role];
    let mut buffer = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        match (token, partner[i]) {
            (Token::Stars(n), Some(j)) => {
                let opening = j > i;
                let bump = |count: &mut usize| {
                    if opening {
                        *count += 1;
                    } else {
                        *count = count.saturating_sub(1);
                    }
                };
                if *n != 2 {
                    bump(&mut italic);
                }
                if *n != 1 {
                    bump(&mut bold);
                }
            }
            (Token::Open(name), Some(_)) => {
                let current = roles.last().copied().unwrap_or(role);
                roles.push(role_named(name).unwrap_or(current));
            }
            (Token::Close(_), Some(_)) => {
                if roles.len() > 1 {
                    roles.pop();
                }
            }
            _ => {
                buffer.clear();
                token.literal(&mut buffer);
                let style = base.combine(bold > 0, italic > 0);
                let role = roles.last().copied().unwrap_or(role);
                cells.extend(buffer.iter().map(|&c| Cell { c, style, role }));
            }
        }
    }
    cells
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(cells: &[Cell]) -> String {
        let mut out = String::new();
        let mut last: Option<(Style, Role)> = None;
        for cell in cells {
            if last != Some((cell.style, cell.role)) {
                out.push_str(&alloc::format!("<{:?},{:?}>", cell.style, cell.role));
                last = Some((cell.style, cell.role));
            }
            out.push(cell.c);
        }
        out
    }

    fn body(text: &str) -> String {
        render(&inline(text, Role::Foreground, Style::Regular))
    }

    #[test]
    fn emphasis_levels() {
        assert_eq!(
            body("a *b* c"),
            "<Regular,Foreground>a <Italic,Foreground>b<Regular,Foreground> c"
        );
        assert_eq!(body("**b**"), "<Bold,Foreground>b");
        assert_eq!(body("***b***"), "<BoldItalic,Foreground>b");
        assert_eq!(
            body("**a *b* c**"),
            "<Bold,Foreground>a <BoldItalic,Foreground>b<Bold,Foreground> c"
        );
    }

    #[test]
    fn unmatched_stays_literal() {
        assert_eq!(body("a *b"), "<Regular,Foreground>a *b");
        assert_eq!(body("2 * 3 * 4"), "<Regular,Foreground>2 * 3 * 4");
        assert_eq!(body("**a*"), "<Regular,Foreground>**a*");
        assert_eq!(body("****x****"), "<Regular,Foreground>****x****");
        assert_eq!(body("*a **b* c**"), "<Italic,Foreground>a **b<Regular,Foreground> c**");
        assert_eq!(body("[accent]x"), "<Regular,Foreground>[accent]x");
        assert_eq!(body("[1] [/x"), "<Regular,Foreground>[1] [/x");
    }

    #[test]
    fn colours() {
        assert_eq!(body("[accent]a[/accent]b"), "<Regular,Accent>a<Regular,Foreground>b");
        assert_eq!(body("[nope]a[/nope]"), "<Regular,Foreground>a");
        assert_eq!(body("[important]*a*[/important]"), "<Italic,Important>a");
    }

    #[test]
    fn headings_and_lines() {
        let lines = parse("# Big\n## Small\r\nbody\n\n#nospace", Role::Foreground);
        let kinds: Vec<Kind> = lines.iter().map(|l| l.kind).collect();
        assert_eq!(
            kinds,
            [Kind::Heading1, Kind::Heading2, Kind::Body, Kind::Body, Kind::Body]
        );
        assert_eq!(render(&lines[0].cells), "<Bold,Heading>Big");
        assert_eq!(render(&lines[1].cells), "<Bold,Heading>Small");
        assert!(lines[3].cells.is_empty());
        assert_eq!(render(&lines[4].cells), "<Regular,Foreground>#nospace");
    }
}
