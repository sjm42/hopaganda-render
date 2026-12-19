// SPDX-License-Identifier: MIT
//! Hopaganda layouts rendered into canonical packed pixels.
//!
//! The same document, profile, branding and renderer build give the same bytes on Linux and on the relay. Layout,
//! text and QR placement use integers only. Glyphs come from committed 1-bit strikes, so nothing depends on host
//! fonts, floating point, a clock or the network. Output is a physical-sized [`Frame`] plus warnings, or an error
//! that leaves the caller's previous good state untouched.
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;

pub mod bitmap;
mod canvas;
#[cfg(feature = "fixtures")]
pub mod fixtures;
mod font;
pub mod frame;
pub mod glyphs;
mod identity;
mod layout;
mod markup;
pub mod qr;
mod text;
mod theme;

mod assets {
    include!(concat!(env!("OUT_DIR"), "/assets.rs"));
}

pub use canvas::Profile;
pub use frame::{Format, Frame, FrameError};
pub use identity::identity;
pub use text::Align;

/// Crate version, part of every render identity.
pub const RENDERER_VERSION: &str = env!("CARGO_PKG_VERSION");
/// Bump whenever a layout change can alter pixels without a crate version change.
pub const LAYOUT_REVISION: u16 = 5;
/// Smallest supported logical width or height.
pub const MIN_LOGICAL_DIMENSION: u16 = 200;

/// SHA-256 over the compiled font strikes.
pub fn font_id() -> [u8; 32] {
    assets::FONT_ID
}

/// Whether every compiled style and size has a glyph for this character.
pub fn is_supported(c: char) -> bool {
    font::is_supported(c)
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Style {
    Regular = 0,
    Bold = 1,
    Italic = 2,
    BoldItalic = 3,
}

impl Style {
    pub(crate) fn combine(self, bold: bool, italic: bool) -> Self {
        let bold = bold || matches!(self, Self::Bold | Self::BoldItalic);
        let italic = italic || matches!(self, Self::Italic | Self::BoldItalic);
        match (bold, italic) {
            (false, false) => Self::Regular,
            (true, false) => Self::Bold,
            (false, true) => Self::Italic,
            (true, true) => Self::BoldItalic,
        }
    }
}

/// Colours for text, resolved per output format. Templates use the first four; authors name the panel's ink colours
/// in markup. Mono and gray formats draw every text colour black.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Role {
    Foreground,
    Background,
    Heading,
    /// Template labels: blue on colour panels.
    Label,
    Red,
    Yellow,
    Blue,
    Green,
}

/// A 1-bit image, row-major, most significant bit first, rows not byte-aligned. Set bits draw black.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Bitmap<'a> {
    pub width: u16,
    pub height: u16,
    pub bits: &'a [u8],
}

impl fmt::Debug for Bitmap<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Bitmap({} × {})", self.width, self.height)
    }
}

impl Bitmap<'_> {
    fn is_valid(&self) -> bool {
        self.width > 0
            && self.height > 0
            && self.bits.len() == (usize::from(self.width) * usize::from(self.height)).div_ceil(8)
    }
}

/// Optional company mark. A public build has none.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Branding<'a> {
    pub logo: Option<Bitmap<'a>>,
}

impl Branding<'static> {
    /// The logo compiled from `branding/company-logo.png`, if the build had one.
    pub fn built_in() -> Self {
        Self {
            logo: assets::LOGO.map(|(width, height, bits)| Bitmap { width, height, bits }),
        }
    }

    pub const fn none() -> Self {
        Self { logo: None }
    }
}

/// A visible WPA/WPA2 Personal network (template 3). Absent labels select the defaults.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Wifi<'a> {
    pub ssid: &'a str,
    pub passphrase: &'a str,
    pub heading: Option<&'a str>,
    pub network_label: Option<&'a str>,
    pub password_label: Option<&'a str>,
    pub scan_instruction: Option<&'a str>,
    pub show_logo: bool,
    /// `None` keeps the template colour: black heading, blue labels, black scan instruction.
    pub heading_color: Option<Ink>,
    pub label_color: Option<Ink>,
    pub scan_color: Option<Ink>,
    /// `None` keeps the heading left-aligned, under the logo when there is one.
    pub heading_align: Option<Align>,
}

/// A text colour a template field can choose, named after the panel inks. Mono and gray draw it black.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Ink {
    Black,
    Red,
    Yellow,
    Blue,
    Green,
}

impl Ink {
    pub(crate) fn role(self) -> Role {
        match self {
            Self::Black => Role::Foreground,
            Self::Red => Role::Red,
            Self::Yellow => Role::Yellow,
            Self::Blue => Role::Blue,
            Self::Green => Role::Green,
        }
    }
}

impl<'a> Wifi<'a> {
    pub fn new(ssid: &'a str, passphrase: &'a str) -> Self {
        Self {
            ssid,
            passphrase,
            heading: None,
            network_label: None,
            password_label: None,
            scan_instruction: None,
            show_logo: true,
            heading_color: None,
            label_color: None,
            scan_color: None,
            heading_align: None,
        }
    }

    /// Wire template revision: 2 when any colour or the heading alignment is chosen.
    pub fn revision(&self) -> u16 {
        let colors = self.heading_color.is_some() || self.label_color.is_some() || self.scan_color.is_some();
        if colors || self.heading_align.is_some() { 2 } else { 1 }
    }
}

impl fmt::Debug for Wifi<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Wifi(ssid {} bytes, passphrase {} bytes)",
            self.ssid.len(),
            self.passphrase.len()
        )
    }
}

/// A resolved directive with complete typed values. Delivery metadata such as revision and timestamp is not part of
/// it, so it can never change pixels.
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Document<'a> {
    /// Persistent explicit empty screen.
    Blank,
    /// Template 1. Author markup.
    PlainText { text: &'a str },
    /// Template 2. Literal title and footer, markup body.
    Announcement {
        title: &'a str,
        body: &'a str,
        footer: Option<&'a str>,
    },
    /// Template 3.
    Wifi(Wifi<'a>),
    /// Template 4. Markup body and literal QR text.
    TextQr { body: &'a str, qr_text: &'a str },
    /// Template 5. Literal title, labels and values.
    Information {
        title: &'a str,
        pairs: &'a [(&'a str, &'a str)],
    },
    /// Local calibration screen: palette strips, corner labels and an up arrow. Not a wire template.
    TestPattern,
}

impl Document<'_> {
    /// Wire template ID and revision, for templates that have one.
    pub fn template(&self) -> Option<(u16, u16)> {
        Some(match self {
            Self::PlainText { .. } => (1, 1),
            Self::Announcement { .. } => (2, 1),
            Self::Wifi(wifi) => (3, wifi.revision()),
            Self::TextQr { .. } => (4, 1),
            Self::Information { .. } => (5, 1),
            Self::Blank | Self::TestPattern => return None,
        })
    }
}

impl fmt::Debug for Document<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Blank => f.write_str("Blank"),
            Self::PlainText { text } => write!(f, "PlainText({} bytes)", text.len()),
            Self::Announcement { .. } => f.write_str("Announcement"),
            Self::Wifi(wifi) => wifi.fmt(f),
            Self::TextQr { .. } => f.write_str("TextQr"),
            Self::Information { pairs, .. } => write!(f, "Information({} pairs)", pairs.len()),
            Self::TestPattern => f.write_str("TestPattern"),
        }
    }
}

#[cfg(feature = "proto")]
fn ink(ink: hopaganda_proto::Ink) -> Ink {
    use hopaganda_proto::Ink as Wire;
    match ink {
        Wire::Black => Ink::Black,
        Wire::Red => Ink::Red,
        Wire::Yellow => Ink::Yellow,
        Wire::Blue => Ink::Blue,
        Wire::Green => Ink::Green,
    }
}

#[cfg(feature = "proto")]
fn align(align: hopaganda_proto::Align) -> Align {
    use hopaganda_proto::Align as Wire;
    match align {
        Wire::Left => Align::Left,
        Wire::Center => Align::Center,
        Wire::Right => Align::Right,
    }
}

#[cfg(feature = "proto")]
impl Document<'_> {
    /// Run `f` with the document for a content operation. `RemoveOverride` resolves to inherited content first, so it
    /// has none. A callback, because Information pairs need a temporary list of borrowed pairs.
    pub fn with_operation<R>(
        operation: &hopaganda_proto::Operation<'_>,
        f: impl for<'d> FnOnce(Option<Document<'d>>) -> R,
    ) -> R {
        use hopaganda_proto::Operation;
        match operation {
            Operation::PlainText(text) => f(Some(Document::PlainText { text })),
            Operation::Blank => f(Some(Document::Blank)),
            Operation::RemoveOverride => f(None),
            Operation::Announcement(a) => f(Some(Document::Announcement {
                title: &a.title,
                body: &a.body,
                footer: a.footer.as_deref(),
            })),
            Operation::Wifi(w) => f(Some(Document::Wifi(Wifi {
                ssid: &w.ssid,
                passphrase: &w.passphrase,
                heading: w.heading.as_deref(),
                network_label: w.network_label.as_deref(),
                password_label: w.password_label.as_deref(),
                scan_instruction: w.scan_instruction.as_deref(),
                show_logo: w.show_logo,
                heading_color: w.heading_color.map(ink),
                label_color: w.label_color.map(ink),
                scan_color: w.scan_color.map(ink),
                heading_align: w.heading_align.map(align),
            }))),
            Operation::TextQr(t) => f(Some(Document::TextQr {
                body: &t.body,
                qr_text: &t.qr_text,
            })),
            Operation::Information(i) => {
                let pairs: alloc::vec::Vec<(&str, &str)> = i.pairs.iter().map(|(l, v)| (&**l, &**v)).collect();
                f(Some(Document::Information {
                    title: &i.title,
                    pairs: &pairs,
                }))
            }
        }
    }
}

/// Which input a warning or error refers to.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Field {
    Text,
    Title,
    Body,
    Footer,
    Heading,
    NetworkLabel,
    PasswordLabel,
    ScanInstruction,
    Ssid,
    Passphrase,
    QrText,
    Label,
    Value,
}

/// A layout that rendered but not exactly as authored.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Warning {
    /// No glyph for this character; the `.notdef` box was drawn instead.
    MissingGlyph { field: Field, codepoint: u32 },
    /// The text did not fit and ends with an ellipsis.
    Truncated { field: Field },
    /// More warnings were suppressed.
    More,
}

/// Warnings kept per render, including [`Warning::More`].
pub const MAX_WARNINGS: usize = 32;

impl Warning {
    pub(crate) fn push(warnings: &mut Vec<Self>, warning: Self) {
        if warnings.contains(&warning) || warnings.contains(&Self::More) {
            return;
        }
        if warnings.len() + 1 >= MAX_WARNINGS {
            warnings.push(Self::More);
        } else {
            warnings.push(warning);
        }
    }
}

/// Why nothing was rendered. Errors never carry credential text.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RenderError {
    /// The logical layout is smaller than [`MIN_LOGICAL_DIMENSION`], or the frame cannot be allocated.
    UnsupportedDimensions,
    Frame(FrameError),
    /// Embedded font data is corrupt.
    FontData,
    /// SSID must be 1–32 bytes.
    InvalidSsid,
    /// Passphrase must be 8–63 bytes, or exactly 64 hexadecimal digits.
    InvalidPassphrase,
    /// A credential contains a character with no unambiguous glyph.
    UnsupportedCredentialCharacter {
        field: Field,
    },
    /// The complete credentials do not fit beside the QR code even at the smallest size.
    CredentialsDoNotFit,
    EmptyQr,
    /// The text exceeds QR capacity.
    QrTooLarge,
    /// The QR code would need modules smaller than [`qr::MIN_MODULE_PX`].
    QrTooDense,
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl core::error::Error for RenderError {}

impl From<FrameError> for RenderError {
    fn from(error: FrameError) -> Self {
        match error {
            FrameError::UnsupportedDimensions | FrameError::OutOfMemory => Self::UnsupportedDimensions,
            other => Self::Frame(other),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Rendered {
    pub frame: Frame,
    pub warnings: Vec<Warning>,
}

/// Render one document into a fresh physical frame.
pub fn render(document: &Document<'_>, profile: &Profile, branding: &Branding<'_>) -> Result<Rendered, RenderError> {
    let (width, height) = (profile.width, profile.height);
    if width < MIN_LOGICAL_DIMENSION || height < MIN_LOGICAL_DIMENSION {
        return Err(RenderError::UnsupportedDimensions);
    }
    let logo = branding.logo.filter(Bitmap::is_valid);
    let mut canvas = canvas::Canvas::new(profile)?;
    let mut warnings = Vec::new();
    layout::render(&mut canvas, document, logo, &mut warnings)?;
    Ok(Rendered {
        frame: canvas.into_frame(),
        warnings,
    })
}
