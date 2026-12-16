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
        (Format::Color6, Role::Accent) => index::COLOR_BLUE,
        (Format::Color6, Role::Success) => index::COLOR_GREEN,
        // Yellow on white is too faint for text, so warnings share red with important.
        (Format::Color6, Role::Warning | Role::Important) => index::COLOR_RED,
    }
}

/// Black for QR modules, logos and credentials in every format.
pub(crate) fn black(format: Format) -> u8 {
    ink(format, Role::Foreground)
}
