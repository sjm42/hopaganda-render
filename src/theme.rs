// SPDX-License-Identifier: MIT
//! Colour roles to palette indices. Text keeps full contrast: the gray and mono formats draw every text role black.

use crate::{
    Role,
    frame::{Format, index},
};

pub(crate) fn ink(format: Format, role: Role) -> u8 {
    match (format, role) {
        (_, Role::Background) => index::WHITE,
        (Format::Mono, _) => index::MONO_BLACK,
        (Format::Gray, _) => index::GRAY_BLACK,
        (Format::Color6, Role::Foreground | Role::Heading) => index::COLOR_BLACK,
        (Format::Color6, Role::Label | Role::Blue) => index::COLOR_BLUE,
        (Format::Color6, Role::Red) => index::COLOR_RED,
        // Faint on white: authors choose it knowingly, best for large bold text.
        (Format::Color6, Role::Yellow) => index::COLOR_YELLOW,
        (Format::Color6, Role::Green) => index::COLOR_GREEN,
    }
}

/// Black for QR modules, logos and credentials in every format.
pub(crate) fn black(format: Format) -> u8 {
    ink(format, Role::Foreground)
}
