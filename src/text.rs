// SPDX-License-Identifier: MIT
//! Monospace line breaking and glyph drawing. Every style shares one advance per size, so widths are integers.

use alloc::vec::Vec;

use crate::{
    Field, RenderError, Role, Style, Warning,
    canvas::Canvas,
    font::Strike,
    markup::{Cell, Kind, Line},
};

/// How text sits in its width. Templates choose it for the Wi-Fi heading.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Align {
    Left,
    Center,
    Right,
}

/// One laid-out row.
#[derive(Clone, Debug)]
pub(crate) struct Row {
    pub cells: Vec<Cell>,
    pub size: u16,
    /// Extra space above this row.
    pub gap: i32,
    /// Centred in the block width whatever the block alignment.
    pub center: bool,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Block {
    pub rows: Vec<Row>,
    pub truncated: bool,
}

/// Metrics shared by all styles of one size.
pub(crate) fn metrics(size: u16) -> Result<Strike, RenderError> {
    Strike::get(Style::Regular, size).ok_or(RenderError::FontData)
}

pub(crate) fn line_height(size: u16) -> Result<i32, RenderError> {
    Ok(i32::from(metrics(size)?.line_height))
}

pub(crate) fn columns(size: u16, width: i32) -> Result<usize, RenderError> {
    Ok(usize::try_from(width.max(0) / i32::from(metrics(size)?.advance)).unwrap_or(0))
}

pub(crate) fn text_width(size: u16, chars: usize) -> Result<i32, RenderError> {
    Ok(i32::from(metrics(size)?.advance).saturating_mul(i32::try_from(chars).unwrap_or(i32::MAX)))
}

impl Block {
    pub fn height(&self) -> Result<i32, RenderError> {
        let mut total = 0;
        for row in &self.rows {
            total += row.gap + line_height(row.size)?;
        }
        Ok(total)
    }

    pub fn widest(&self) -> Result<i32, RenderError> {
        let mut widest = 0;
        for row in &self.rows {
            widest = widest.max(text_width(row.size, row.cells.len())?);
        }
        Ok(widest)
    }
}

/// Break at the last space that fits, or at a character boundary when a word is longer than the line.
fn word_wrap(cells: &[Cell], cols: usize) -> Vec<Vec<Cell>> {
    let mut rows = Vec::new();
    let mut start = 0;
    if cols == 0 {
        return rows;
    }
    while start < cells.len() {
        if cells.len() - start <= cols {
            rows.push(cells[start..].to_vec());
            break;
        }
        let limit = start + cols;
        match (start + 1..=limit).rev().find(|&k| cells[k].c == ' ') {
            Some(k) => {
                rows.push(cells[start..k].to_vec());
                start = k + 1;
            }
            None => {
                rows.push(cells[start..limit].to_vec());
                start = limit;
            }
        }
    }
    rows
}

/// Break only at character boundaries, keeping every character including spaces.
pub(crate) fn char_wrap(cells: &[Cell], cols: usize) -> Vec<Vec<Cell>> {
    if cols == 0 {
        return Vec::new();
    }
    cells.chunks(cols).map(<[Cell]>::to_vec).collect()
}

pub(crate) struct Sizes {
    pub heading1: u16,
    pub heading2: u16,
    pub body: u16,
}

/// Lay out general text inside `width` × `max_height`. Words wrap; when rows run out, the last visible row ends in an
/// ellipsis and the block is marked truncated.
pub(crate) fn flow(lines: &[Line], sizes: &Sizes, width: i32, max_height: i32) -> Result<Block, RenderError> {
    let mut block = Block::default();
    let mut used = 0;
    let mut pending_gap = 0;
    'lines: for line in lines {
        let size = match line.kind {
            Kind::Heading1 => sizes.heading1,
            Kind::Heading2 => sizes.heading2,
            Kind::Body => sizes.body,
        };
        if line.kind == Kind::Body && line.cells.is_empty() {
            pending_gap += line_height(size)? / 2;
            continue;
        }
        let cols = columns(size, width)?;
        let height = line_height(size)?;
        let rows = if line.cells.is_empty() {
            alloc::vec![Vec::new()]
        } else {
            word_wrap(&line.cells, cols)
        };
        for cells in rows {
            let gap = if block.rows.is_empty() { 0 } else { pending_gap };
            if used + gap + height > max_height {
                block.truncated = true;
                break 'lines;
            }
            used += gap + height;
            pending_gap = 0;
            block.rows.push(Row {
                cells,
                size,
                gap,
                center: line.center,
            });
        }
    }
    if block.truncated {
        ellipsize(&mut block, width)?;
    }
    Ok(block)
}

fn ellipsize(block: &mut Block, width: i32) -> Result<(), RenderError> {
    let Some(row) = block.rows.last_mut() else {
        return Ok(());
    };
    let cols = columns(row.size, width)?;
    let template = row.cells.last().copied();
    let cell = |template: Option<Cell>| Cell {
        c: '…',
        style: template.map_or(Style::Regular, |t| t.style),
        role: template.map_or(Role::Foreground, |t| t.role),
    };
    if row.cells.len() >= cols {
        row.cells.truncate(cols.saturating_sub(1));
    }
    if cols > 0 {
        row.cells.push(cell(template));
    }
    Ok(())
}

/// Draw rows top-down from `y`. Unsupported characters draw the `.notdef` box and add a warning.
#[allow(clippy::too_many_arguments)] // Internal; a parameter struct would only rename the same values.
pub(crate) fn draw(
    canvas: &mut Canvas,
    block: &Block,
    x: i32,
    y: i32,
    width: i32,
    align: Align,
    field: Field,
    warnings: &mut Vec<Warning>,
) -> Result<i32, RenderError> {
    let mut top = y;
    for row in &block.rows {
        top += row.gap;
        let strike = metrics(row.size)?;
        let row_width = text_width(row.size, row.cells.len())?;
        let left = match align {
            _ if row.center => x + (width - row_width).max(0) / 2,
            Align::Left => x,
            Align::Center => x + (width - row_width).max(0) / 2,
            Align::Right => x + (width - row_width).max(0),
        };
        let baseline = top + i32::from(strike.ascent);
        for (i, cell) in row.cells.iter().enumerate() {
            let pen = left + i32::from(strike.advance) * i32::try_from(i).unwrap_or(i32::MAX);
            draw_cell(canvas, *cell, row.size, pen, baseline, field, warnings)?;
        }
        top += i32::from(strike.line_height);
    }
    Ok(top)
}

fn draw_cell(
    canvas: &mut Canvas,
    cell: Cell,
    size: u16,
    pen: i32,
    baseline: i32,
    field: Field,
    warnings: &mut Vec<Warning>,
) -> Result<(), RenderError> {
    let strike = Strike::get(cell.style, size).ok_or(RenderError::FontData)?;
    let glyph = match strike.glyph(cell.c) {
        Some(glyph) => glyph,
        None => {
            Warning::push(
                warnings,
                Warning::MissingGlyph {
                    field,
                    codepoint: u32::from(cell.c),
                },
            );
            strike.fallback().ok_or(RenderError::FontData)?
        }
    };
    let ink = crate::theme::ink(canvas.format(), cell.role);
    canvas.blit_bits(
        pen + i32::from(glyph.left),
        baseline - i32::from(glyph.top),
        glyph.width,
        glyph.height,
        glyph.bits,
        ink,
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cells(text: &str) -> Vec<Cell> {
        crate::markup::literal(text, Role::Foreground, Style::Regular)
    }

    fn strings(rows: &[Vec<Cell>]) -> Vec<alloc::string::String> {
        rows.iter().map(|r| r.iter().map(|c| c.c).collect()).collect()
    }

    #[test]
    fn wraps_on_words_then_characters() {
        assert_eq!(
            strings(&word_wrap(&cells("hello big world"), 9)),
            ["hello big", "world"]
        );
        assert_eq!(
            strings(&word_wrap(&cells("abcdefghij kl"), 4)),
            ["abcd", "efgh", "ij", "kl"]
        );
        assert_eq!(strings(&word_wrap(&cells("ab cd"), 2)), ["ab", "cd"]);
    }

    #[test]
    fn char_wrap_keeps_spaces() {
        assert_eq!(strings(&char_wrap(&cells("a b c d"), 3)), ["a b", " c ", "d"]);
    }
}
