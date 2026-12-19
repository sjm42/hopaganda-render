// SPDX-License-Identifier: MIT
//! Compiled templates. All geometry is integer pixels in the panel's landscape frame.

use alloc::{format, vec::Vec};

use crate::{
    Bitmap, Document, Field, Ink, RenderError, Role, Style, Warning, Wifi,
    canvas::Canvas,
    font::Strike,
    frame::Format,
    markup::{self, Cell, Kind, Line},
    qr::{self, Code},
    text::{self, Align, Block, Row, Sizes},
    theme,
};

const MARGIN: i32 = 20;
const GAP: i32 = 16;
const COLUMN_GAP: i32 = 24;
const QR_BUDGET: i32 = 300;
const HEADING_SIZES: [u16; 2] = [56, 40];
/// Credential sizes, largest first. The smallest is the bottom of the legibility range: on the E1002 panel, hinted
/// 24 px reads well and 20 px looks thin.
const CREDENTIAL_SIZES: [u16; 3] = [32, 28, 24];
const LABEL_SIZE: u16 = 24;
const SMALL_SIZE: u16 = 24;
const FOOTER_SIZE: u16 = 24;
const BODY_SIZES: Sizes = Sizes {
    heading1: 56,
    heading2: 40,
    body: 32,
};

const DEFAULT_HEADING: &str = "Welcome!";
const DEFAULT_NETWORK_LABEL: &str = "Guest Wi-Fi";
const DEFAULT_PASSWORD_LABEL: &str = "Password";
const DEFAULT_SCAN_INSTRUCTION: &str = "Scan to connect";

struct Area {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
}

impl Area {
    fn inner(canvas: &Canvas) -> Self {
        Self {
            x: MARGIN,
            y: MARGIN,
            width: canvas.width() - 2 * MARGIN,
            height: canvas.height() - 2 * MARGIN,
        }
    }

    fn bottom(&self) -> i32 {
        self.y + self.height
    }

    /// The part below `y`.
    fn below(&self, y: i32) -> Self {
        Self {
            x: self.x,
            y,
            width: self.width,
            height: (self.bottom() - y).max(0),
        }
    }
}

pub(crate) fn render(
    canvas: &mut Canvas,
    document: &Document<'_>,
    logo: Option<Bitmap<'_>>,
    warnings: &mut Vec<Warning>,
) -> Result<(), RenderError> {
    match document {
        Document::Blank => Ok(()),
        Document::PlainText { text } => plain_text(canvas, text, warnings),
        Document::Announcement { title, body, footer } => announcement(canvas, title, body, *footer, warnings),
        Document::Wifi(wifi) => self::wifi(canvas, wifi, logo.filter(|_| wifi.show_logo), warnings),
        Document::TextQr { body, qr_text } => text_qr(canvas, body, qr_text, warnings),
        Document::Information { title, pairs } => information(canvas, title, pairs, warnings),
        Document::TestPattern => test_pattern(canvas, warnings),
    }
}

fn warn_truncated(block: &Block, field: Field, warnings: &mut Vec<Warning>) {
    if block.truncated {
        Warning::push(warnings, Warning::Truncated { field });
    }
}

fn one_line(cells: Vec<Cell>, kind: Kind) -> [Line; 1] {
    [Line {
        kind,
        cells,
        center: false,
    }]
}

/// A literal heading: the largest size that fits one row, else word-wrapped at the smaller size within `max_rows`.
fn heading_block(text: &str, role: Role, width: i32, max_rows: i32) -> Result<Block, RenderError> {
    let cells = markup::literal(text, role, Style::Bold);
    if cells.is_empty() {
        return Ok(Block::default());
    }
    for size in HEADING_SIZES {
        if text::text_width(size, cells.len())? <= width {
            return Ok(Block {
                rows: alloc::vec![Row {
                    cells,
                    size,
                    gap: 0,
                    center: false,
                }],
                truncated: false,
            });
        }
    }
    let size = HEADING_SIZES[HEADING_SIZES.len() - 1];
    let sizes = Sizes {
        heading1: size,
        heading2: size,
        body: size,
    };
    text::flow(
        &one_line(cells, Kind::Body),
        &sizes,
        width,
        max_rows * text::line_height(size)?,
    )
}

/// Small literal text such as a footer or instruction, at most `max_rows` rows.
fn small_block(text: &str, size: u16, width: i32, max_rows: i32) -> Result<Block, RenderError> {
    small_block_in(text, Role::Foreground, size, width, max_rows)
}

/// `small_block` in another colour.
fn small_block_in(text: &str, role: Role, size: u16, width: i32, max_rows: i32) -> Result<Block, RenderError> {
    let sizes = Sizes {
        heading1: size,
        heading2: size,
        body: size,
    };
    let cells = markup::literal(text, role, Style::Regular);
    if cells.is_empty() {
        return Ok(Block::default());
    }
    text::flow(
        &one_line(cells, Kind::Body),
        &sizes,
        width,
        max_rows * text::line_height(size)?,
    )
}

fn draw_logo(canvas: &mut Canvas, logo: Bitmap<'_>, x: i32, y: i32) {
    let black = theme::black(canvas.format());
    canvas.blit_bits(x, y, logo.width, logo.height, logo.bits, black);
}

/// Optional logo and heading: the logo in the top-left corner, always at the same place, and the heading below it, or
/// at the top without a logo, aligned in the full width.
struct Header<'a> {
    logo: Option<(Bitmap<'a>, i32, i32)>,
    block: Block,
    align: Align,
    x: i32,
    y: i32,
    width: i32,
    bottom: i32,
}

impl<'a> Header<'a> {
    fn plan(
        area: &Area,
        heading: &str,
        role: Role,
        align: Align,
        logo: Option<Bitmap<'a>>,
    ) -> Result<Self, RenderError> {
        let logo = logo.filter(|l| i32::from(l.width) <= area.width);
        let block = heading_block(heading, role, area.width, 2)?;
        let text_y = match (logo, block.rows.is_empty()) {
            (Some(logo), false) => area.y + i32::from(logo.height) + GAP / 2,
            (Some(logo), true) => area.y + i32::from(logo.height),
            (None, _) => area.y,
        };
        Ok(Self {
            logo: logo.map(|l| (l, area.x, area.y)),
            x: area.x,
            y: text_y,
            width: area.width,
            bottom: text_y + block.height()?,
            block,
            align,
        })
    }

    fn draw(&self, canvas: &mut Canvas, warnings: &mut Vec<Warning>) -> Result<(), RenderError> {
        if let Some((logo, x, y)) = self.logo {
            draw_logo(canvas, logo, x, y);
        }
        warn_truncated(&self.block, Field::Heading, warnings);
        text::draw(
            canvas,
            &self.block,
            self.x,
            self.y,
            self.width,
            self.align,
            Field::Heading,
            warnings,
        )?;
        Ok(())
    }
}

fn plain_text(canvas: &mut Canvas, text: &str, warnings: &mut Vec<Warning>) -> Result<(), RenderError> {
    let area = Area::inner(canvas);
    let lines = markup::parse(text, Role::Foreground);
    let block = text::flow(&lines, &BODY_SIZES, area.width, area.height)?;
    warn_truncated(&block, Field::Text, warnings);
    text::draw(
        canvas,
        &block,
        area.x,
        area.y,
        area.width,
        Align::Left,
        Field::Text,
        warnings,
    )?;
    Ok(())
}

fn announcement(
    canvas: &mut Canvas,
    title: &str,
    body: &str,
    footer: Option<&str>,
    warnings: &mut Vec<Warning>,
) -> Result<(), RenderError> {
    let area = Area::inner(canvas);
    let title_block = heading_block(title, Role::Heading, area.width, 2)?;
    warn_truncated(&title_block, Field::Title, warnings);
    let mut y = text::draw(
        canvas,
        &title_block,
        area.x,
        area.y,
        area.width,
        Align::Center,
        Field::Title,
        warnings,
    )?;
    if !title_block.rows.is_empty() {
        y += GAP;
    }

    let mut bottom = area.bottom();
    if let Some(footer) = footer {
        let block = small_block(footer, FOOTER_SIZE, area.width, 2)?;
        warn_truncated(&block, Field::Footer, warnings);
        bottom -= block.height()?;
        text::draw(
            canvas,
            &block,
            area.x,
            bottom,
            area.width,
            Align::Center,
            Field::Footer,
            warnings,
        )?;
        bottom -= GAP;
    }

    let lines = markup::parse(body, Role::Foreground);
    let block = text::flow(&lines, &BODY_SIZES, area.width, (bottom - y).max(0))?;
    warn_truncated(&block, Field::Body, warnings);
    text::draw(
        canvas,
        &block,
        area.x,
        y,
        area.width,
        Align::Left,
        Field::Body,
        warnings,
    )?;
    Ok(())
}

fn valid_passphrase(passphrase: &str) -> bool {
    (8..=63).contains(&passphrase.len())
        || (passphrase.len() == 64 && passphrase.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// Every credential character must have a glyph in the bold strikes, so nothing ambiguous is shown.
fn check_credential(value: &str, field: Field) -> Result<(), RenderError> {
    for size in CREDENTIAL_SIZES {
        let strike = Strike::get(Style::Bold, size).ok_or(RenderError::FontData)?;
        if !value.chars().all(|c| c != '\u{a0}' && strike.covers(c)) {
            return Err(RenderError::UnsupportedCredentialCharacter { field });
        }
    }
    Ok(())
}

/// Labels and complete credential values, shrinking credentials together until both fit. Never truncates.
fn credentials(
    labels: [&str; 2],
    values: [&str; 2],
    width: i32,
    max_height: i32,
    label_role: Role,
) -> Result<(Block, Vec<Field>), RenderError> {
    let label_sizes = Sizes {
        heading1: LABEL_SIZE,
        heading2: LABEL_SIZE,
        body: LABEL_SIZE,
    };
    for size in CREDENTIAL_SIZES {
        let cols = text::columns(size, width)?;
        let mut block = Block::default();
        let mut fields = Vec::new();
        let mut gap = 0;
        let names = [
            (Field::NetworkLabel, Field::Ssid),
            (Field::PasswordLabel, Field::Passphrase),
        ];
        for ((label, value), (label_field, value_field)) in labels.iter().zip(values).zip(names) {
            let label_cells = markup::literal(label, label_role, Style::Bold);
            if !label_cells.is_empty() {
                let label_block = text::flow(&one_line(label_cells, Kind::Body), &label_sizes, width, i32::MAX)?;
                for (i, mut row) in label_block.rows.into_iter().enumerate() {
                    row.gap = if i == 0 { gap } else { 0 };
                    block.rows.push(row);
                    fields.push(label_field);
                }
                gap = 2;
            }
            let value_cells = markup::literal(value, Role::Foreground, Style::Bold);
            for (i, cells) in text::char_wrap(&value_cells, cols).into_iter().enumerate() {
                block.rows.push(Row {
                    cells,
                    size,
                    gap: if i == 0 { gap } else { 0 },
                    center: false,
                });
                fields.push(value_field);
            }
            gap = GAP;
        }
        if block.height()? <= max_height {
            return Ok((block, fields));
        }
    }
    Err(RenderError::CredentialsDoNotFit)
}

/// QR code with its instruction below, centred in `width`. Returns the code, the instruction block and the height.
fn qr_group(
    payload: &str,
    width: i32,
    max_height: i32,
    instruction: Option<(&str, Role)>,
) -> Result<(Code, Block, i32), RenderError> {
    let block = match instruction {
        Some((text, role)) => small_block_in(text, role, SMALL_SIZE, width, 2)?,
        None => Block::default(),
    };
    let text_h = block.height()?;
    let spacing = if block.rows.is_empty() { 0 } else { GAP / 2 };
    let budget = QR_BUDGET.min(width).min(max_height - text_h - spacing);
    let code = Code::fit(payload, budget)?;
    let height = code.side() + spacing + text_h;
    Ok((code, block, height))
}

fn draw_qr_group(
    canvas: &mut Canvas,
    code: &Code,
    instruction: &Block,
    x: i32,
    y: i32,
    width: i32,
    warnings: &mut Vec<Warning>,
) -> Result<(), RenderError> {
    code.draw(canvas, x + (width - code.side()) / 2, y);
    warn_truncated(instruction, Field::ScanInstruction, warnings);
    let text_y = y + code.side() + GAP / 2;
    text::draw(
        canvas,
        instruction,
        x,
        text_y,
        width,
        Align::Center,
        Field::ScanInstruction,
        warnings,
    )?;
    Ok(())
}

fn draw_credentials(
    canvas: &mut Canvas,
    block: &Block,
    fields: &[Field],
    x: i32,
    y: i32,
    warnings: &mut Vec<Warning>,
) -> Result<(), RenderError> {
    // Row by row so warnings name the right field. Credential glyphs were checked, so only labels can warn.
    let mut top = y;
    for (row, field) in block.rows.iter().zip(fields) {
        let single = Block {
            rows: alloc::vec![row.clone()],
            truncated: false,
        };
        top = text::draw(canvas, &single, x, top, 0, Align::Left, *field, warnings)?;
    }
    Ok(())
}

/// A chosen ink as a text role, else the template's default role.
fn ink_role(ink: Option<Ink>, default: Role) -> Role {
    ink.map_or(default, Ink::role)
}

fn wifi(
    canvas: &mut Canvas,
    wifi: &Wifi<'_>,
    logo: Option<Bitmap<'_>>,
    warnings: &mut Vec<Warning>,
) -> Result<(), RenderError> {
    if wifi.ssid.is_empty() || wifi.ssid.len() > 32 {
        return Err(RenderError::InvalidSsid);
    }
    if !valid_passphrase(wifi.passphrase) {
        return Err(RenderError::InvalidPassphrase);
    }
    check_credential(wifi.ssid, Field::Ssid)?;
    check_credential(wifi.passphrase, Field::Passphrase)?;
    let payload = qr::wifi_payload(wifi.ssid, wifi.passphrase);
    let labels = [
        wifi.network_label.unwrap_or(DEFAULT_NETWORK_LABEL),
        wifi.password_label.unwrap_or(DEFAULT_PASSWORD_LABEL),
    ];
    let values = [wifi.ssid, wifi.passphrase];
    let instruction = wifi.scan_instruction.unwrap_or(DEFAULT_SCAN_INSTRUCTION);
    let instruction = (!instruction.is_empty()).then_some((instruction, ink_role(wifi.scan_color, Role::Foreground)));
    let label_role = ink_role(wifi.label_color, Role::Label);

    // Everything is measured before the first pixel is drawn, so a rejection leaves nothing half-done.
    let area = Area::inner(canvas);
    let heading = wifi.heading.unwrap_or(DEFAULT_HEADING);
    let align = wifi.heading_align.unwrap_or(Align::Left);
    let header = Header::plan(&area, heading, ink_role(wifi.heading_color, Role::Heading), align, logo)?;
    let body = area.below(if header.bottom > area.y {
        header.bottom + GAP
    } else {
        area.y
    });

    if canvas.width() >= canvas.height() {
        let left_w = body.width - QR_BUDGET - COLUMN_GAP;
        let right_x = body.x + body.width - QR_BUDGET;
        let (code, instruction_block, qr_h) = qr_group(&payload, QR_BUDGET, body.height, instruction)?;
        let (block, fields) = credentials(labels, values, left_w, body.height, label_role)?;
        header.draw(canvas, warnings)?;
        let cred_h = block.height()?;
        draw_qr_group(
            canvas,
            &code,
            &instruction_block,
            right_x,
            body.y + (body.height - qr_h) / 2,
            QR_BUDGET,
            warnings,
        )?;
        draw_credentials(
            canvas,
            &block,
            &fields,
            body.x,
            body.y + (body.height - cred_h) / 2,
            warnings,
        )?;
    } else {
        let (code, instruction_block, qr_h) = qr_group(&payload, body.width, body.height, instruction)?;
        let cred_max = body.height - qr_h - GAP;
        let (block, fields) = credentials(labels, values, body.width, cred_max, label_role)?;
        header.draw(canvas, warnings)?;
        let cred_h = block.height()?;
        let spare = (body.height - qr_h - GAP - cred_h).max(0);
        let top = body.y + spare / 3;
        draw_credentials(canvas, &block, &fields, body.x, top, warnings)?;
        draw_qr_group(
            canvas,
            &code,
            &instruction_block,
            body.x,
            top + cred_h + GAP + spare / 3,
            body.width,
            warnings,
        )?;
    }
    Ok(())
}

fn text_qr(canvas: &mut Canvas, body: &str, qr_text: &str, warnings: &mut Vec<Warning>) -> Result<(), RenderError> {
    let area = Area::inner(canvas);
    let lines = markup::parse(body, Role::Foreground);
    if canvas.width() >= canvas.height() {
        let (code, none, qr_h) = qr_group(qr_text, QR_BUDGET, area.height, None)?;
        let right_x = area.x + area.width - QR_BUDGET;
        draw_qr_group(
            canvas,
            &code,
            &none,
            right_x,
            area.y + (area.height - qr_h) / 2,
            QR_BUDGET,
            warnings,
        )?;
        let text_w = area.width - QR_BUDGET - COLUMN_GAP;
        let block = text::flow(&lines, &BODY_SIZES, text_w, area.height)?;
        warn_truncated(&block, Field::Body, warnings);
        text::draw(
            canvas,
            &block,
            area.x,
            area.y,
            text_w,
            Align::Left,
            Field::Body,
            warnings,
        )?;
    } else {
        let (code, none, qr_h) = qr_group(qr_text, area.width, area.height, None)?;
        draw_qr_group(canvas, &code, &none, area.x, area.bottom() - qr_h, area.width, warnings)?;
        let block = text::flow(&lines, &BODY_SIZES, area.width, area.height - qr_h - GAP)?;
        warn_truncated(&block, Field::Body, warnings);
        text::draw(
            canvas,
            &block,
            area.x,
            area.y,
            area.width,
            Align::Left,
            Field::Body,
            warnings,
        )?;
    }
    Ok(())
}

fn information(
    canvas: &mut Canvas,
    title: &str,
    pairs: &[(&str, &str)],
    warnings: &mut Vec<Warning>,
) -> Result<(), RenderError> {
    let area = Area::inner(canvas);
    let title_block = heading_block(title, Role::Heading, area.width, 2)?;
    warn_truncated(&title_block, Field::Title, warnings);
    let mut y = text::draw(
        canvas,
        &title_block,
        area.x,
        area.y,
        area.width,
        Align::Center,
        Field::Title,
        warnings,
    )?;
    if !title_block.rows.is_empty() {
        y += GAP;
    }
    let mut lines = Vec::new();
    for (i, (label, value)) in pairs.iter().enumerate() {
        if i > 0 {
            lines.push(Line {
                kind: Kind::Body,
                cells: Vec::new(),
                center: false,
            });
        }
        lines.push(Line {
            kind: Kind::Body,
            cells: markup::literal(label, Role::Label, Style::Bold),
            center: false,
        });
        lines.push(Line {
            kind: Kind::Body,
            cells: markup::literal(value, Role::Foreground, Style::Regular),
            center: false,
        });
    }
    let sizes = Sizes {
        heading1: 28,
        heading2: 28,
        body: 28,
    };
    let block = text::flow(&lines, &sizes, area.width, (area.bottom() - y).max(0))?;
    warn_truncated(&block, Field::Value, warnings);
    text::draw(
        canvas,
        &block,
        area.x,
        y,
        area.width,
        Align::Left,
        Field::Value,
        warnings,
    )?;
    Ok(())
}

/// Palette strips, a border, corner labels and an up arrow, for checking colour order and orientation on a panel.
fn test_pattern(canvas: &mut Canvas, warnings: &mut Vec<Warning>) -> Result<(), RenderError> {
    let (w, h) = (canvas.width(), canvas.height());
    let format = canvas.format();
    let black = theme::black(format);
    canvas.fill_rect(0, 0, w, 2, black);
    canvas.fill_rect(0, h - 2, w, 2, black);
    canvas.fill_rect(0, 0, 2, h, black);
    canvas.fill_rect(w - 2, 0, 2, h, black);

    let max = i32::from(format.max_index());
    let strip_top = h / 3;
    let strip_h = h / 3;
    let strip_w = (w - 2 * MARGIN) / (max + 1);
    for i in 0..=max {
        let x = MARGIN + i * strip_w;
        canvas.fill_rect(x, strip_top, strip_w, strip_h, i as u8);
        let label = format!("{i}");
        let block = small_block(&label, SMALL_SIZE, strip_w, 1)?;
        text::draw(
            canvas,
            &block,
            x,
            strip_top + strip_h + 4,
            strip_w,
            Align::Center,
            Field::Text,
            warnings,
        )?;
    }
    if format != Format::Mono {
        // Outline strips that could vanish against white.
        canvas.fill_rect(MARGIN, strip_top - 1, strip_w * (max + 1), 1, black);
        canvas.fill_rect(MARGIN, strip_top + strip_h, strip_w * (max + 1), 1, black);
    }

    let size = 32;
    let line = text::line_height(size)?;
    let corner = |label: &str| -> Result<(Block, i32), RenderError> {
        let block = small_block(label, size, w, 1)?;
        let width = block.widest()?;
        Ok((block, width))
    };
    for (label, right, bottom) in [
        ("TL", false, false),
        ("TR", true, false),
        ("BL", false, true),
        ("BR", true, true),
    ] {
        let (block, width) = corner(label)?;
        let x = if right { w - MARGIN - width } else { MARGIN };
        let y = if bottom { h - MARGIN - line } else { MARGIN };
        text::draw(canvas, &block, x, y, width, Align::Left, Field::Text, warnings)?;
    }
    let caption = format!(
        "{w}×{h} {}",
        match format {
            Format::Mono => "mono",
            Format::Gray => "gray",
            Format::Color6 => "6-colour",
        }
    );
    let block = small_block(&caption, SMALL_SIZE, w - 2 * MARGIN, 1)?;
    text::draw(
        canvas,
        &block,
        MARGIN,
        strip_top - GAP - text::line_height(SMALL_SIZE)?,
        w - 2 * MARGIN,
        Align::Center,
        Field::Text,
        warnings,
    )?;
    let arrow = small_block("↑ up", size, w, 1)?;
    text::draw(canvas, &arrow, 0, MARGIN, w, Align::Center, Field::Text, warnings)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn joined(block: &Block, fields: &[Field], field: Field) -> alloc::string::String {
        block
            .rows
            .iter()
            .zip(fields)
            .filter(|(_, f)| **f == field)
            .flat_map(|(r, _)| r.cells.iter().map(|c| c.c))
            .collect()
    }

    #[test]
    fn credentials_are_complete_and_shrink_together() {
        let ssid = r#"Café;Guest,"A":B\C"#;
        let pass = " Long; guest:pass, with \"quotes\" \\ and  spaces -- 0123456789ab ";
        let (block, fields) = credentials(["Guest Wi-Fi", "Password"], [ssid, pass], 436, 349, Role::Label).unwrap();
        assert_eq!(joined(&block, &fields, Field::Ssid), ssid);
        assert_eq!(joined(&block, &fields, Field::Passphrase), pass);
        let sizes: alloc::collections::BTreeSet<u16> = block
            .rows
            .iter()
            .zip(&fields)
            .filter(|(_, f)| matches!(f, Field::Ssid | Field::Passphrase))
            .map(|(r, _)| r.size)
            .collect();
        assert_eq!(sizes.len(), 1);
        // Too little room even at the smallest size is an error, never a truncation.
        assert_eq!(
            credentials(["a", "b"], [ssid, pass], 436, 100, Role::Label).unwrap_err(),
            RenderError::CredentialsDoNotFit
        );
    }

    #[test]
    fn credentials_shrink_before_failing() {
        let pass = "0123456789".repeat(6);
        let (big, _) = credentials(["", ""], ["s", &pass], 436, 1000, Role::Label).unwrap();
        let (small, _) = credentials(["", ""], ["s", &pass], 436, 120, Role::Label).unwrap();
        assert_eq!(big.rows[0].size, 32);
        assert!(small.rows[0].size < 32);
    }

    #[test]
    fn credentials_never_go_below_the_legibility_floor() {
        let pass = "0123456789".repeat(8);
        let floor = CREDENTIAL_SIZES[CREDENTIAL_SIZES.len() - 1];
        assert_eq!(floor, 24);
        let mut fitted = 0;
        for height in (20..400).step_by(4) {
            if let Ok((block, _)) = credentials(["Network", "Password"], ["s", &pass], 436, height, Role::Label) {
                assert!(block.rows.iter().all(|row| row.size >= floor), "height {height}");
                fitted += 1;
            }
        }
        assert!(fitted > 0);
    }
}
