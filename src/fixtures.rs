// SPDX-License-Identifier: MIT
//! Fictional verification fixtures shared by Linux tests and on-device checks. Render each one on both targets and
//! compare [`Frame::fingerprint`](crate::Frame::fingerprint) values.

use alloc::vec::Vec;

use crate::{Align, Bitmap, Branding, Document, Ink, Profile, Rotation, Wifi, frame::Format};

pub struct Fixture {
    pub name: &'static str,
    pub document: Document<'static>,
    pub profile: Profile,
    pub branding: Branding<'static>,
}

const LOGO_WIDTH: u16 = 160;
const LOGO_HEIGHT: u16 = 48;
const LOGO_BYTES: usize = (LOGO_WIDTH as usize * LOGO_HEIGHT as usize).div_ceil(8);

/// A synthetic 160 × 48 mark: a frame, a diagonal and a solid block. Not a real logo.
pub static SYNTHETIC_LOGO: [u8; LOGO_BYTES] = synthetic_logo();

const fn synthetic_logo() -> [u8; LOGO_BYTES] {
    let mut bits = [0u8; LOGO_BYTES];
    let (w, h) = (LOGO_WIDTH as usize, LOGO_HEIGHT as usize);
    let mut y = 0;
    while y < h {
        let mut x = 0;
        while x < w {
            let border = x < 3 || y < 3 || x >= w - 3 || y >= h - 3;
            let diagonal = x < h && (x + 1 == y || x == y || x == y + 1);
            let block = x >= w - 48 && x < w - 12 && y >= 12 && y < h - 12;
            if border || diagonal || block {
                let bit = y * w + x;
                bits[bit / 8] |= 0x80 >> (bit % 8);
            }
            x += 1;
        }
        y += 1;
    }
    bits
}

pub fn synthetic_branding() -> Branding<'static> {
    Branding {
        logo: Some(Bitmap {
            width: LOGO_WIDTH,
            height: LOGO_HEIGHT,
            bits: &SYNTHETIC_LOGO,
        }),
    }
}

pub const GUEST: Wifi<'static> = Wifi {
    ssid: "Example-Guest",
    passphrase: "correct horse battery",
    heading: None,
    network_label: None,
    password_label: None,
    scan_instruction: None,
    show_logo: true,
    heading_color: None,
    label_color: None,
    scan_color: None,
    heading_align: None,
};

/// 63 bytes, the WPA maximum, with spaces and punctuation.
pub const LONG_PASSPHRASE: &str = "Long; guest:pass, with \"quotes\" \\ and spaces -- 0123456789abcde";
pub const ESCAPED_SSID: &str = r#"Café;Guest,"A":B\C"#;

const INFORMATION: &[(&str, &str)] = &[
    ("Opening hours", "Mon–Fri 08:00–17:00"),
    ("Lunch", "11:00–13:00 in the canteen, 2nd floor"),
    ("Reception", "Dial 100 or visit the front desk"),
];

const MARKUP: &str = "# Weekly notice\n## Building B\nThe *lift* is **out of service** until ***Friday***.\n\
    Use [blue]stairs C[/blue] or [red]call 100[/red].\n\nUnmatched *stars and [unknown]tags stay literal.";

const SCRIPTS: &str = "Hyvää päivää! Välkommen, Åsa.\nĄžuolas, Ēriks, Šarūnas, Õie\nΚαλημέρα κόσμε\nДобро пожаловать\n\
    20 °C · 12,50 € · £5 · ¥100 · № 7";

const UNSUPPORTED: &str = "Emoji 🎉 and CJK 漢字 fall back\n\tTab and combining A\u{30a} too";

pub fn all() -> Vec<Fixture> {
    let landscape = Profile::e1002(Rotation::Deg0);
    let mut out = Vec::new();
    let mut add = |name, document, profile, branding| {
        out.push(Fixture {
            name,
            document,
            profile,
            branding,
        })
    };

    add(
        "plain-hi",
        Document::PlainText { text: "Hi" },
        landscape,
        Branding::none(),
    );
    add(
        "plain-markup",
        Document::PlainText { text: MARKUP },
        landscape,
        Branding::none(),
    );
    add(
        "plain-scripts",
        Document::PlainText { text: SCRIPTS },
        landscape,
        Branding::none(),
    );
    add(
        "plain-unsupported",
        Document::PlainText { text: UNSUPPORTED },
        landscape,
        Branding::none(),
    );
    add("blank", Document::Blank, landscape, Branding::none());
    for rotation in Rotation::ALL {
        let name = match rotation {
            Rotation::Deg0 => "pattern-color6-0",
            Rotation::Deg90 => "pattern-color6-90",
            Rotation::Deg180 => "pattern-color6-180",
            Rotation::Deg270 => "pattern-color6-270",
        };
        add(name, Document::TestPattern, Profile::e1002(rotation), Branding::none());
    }
    add(
        "pattern-mono",
        Document::TestPattern,
        Profile {
            format: Format::Mono,
            ..landscape
        },
        Branding::none(),
    );
    add(
        "pattern-gray",
        Document::TestPattern,
        Profile {
            format: Format::Gray,
            ..landscape
        },
        Branding::none(),
    );
    add("wifi-unbranded", Document::Wifi(GUEST), landscape, Branding::none());
    add("wifi-logo", Document::Wifi(GUEST), landscape, synthetic_branding());
    add(
        "wifi-logo-hidden",
        Document::Wifi(Wifi {
            show_logo: false,
            ..GUEST
        }),
        landscape,
        synthetic_branding(),
    );
    add(
        "wifi-portrait-logo",
        Document::Wifi(GUEST),
        Profile::e1002(Rotation::Deg90),
        synthetic_branding(),
    );
    add(
        "wifi-long",
        Document::Wifi(Wifi {
            ssid: ESCAPED_SSID,
            passphrase: LONG_PASSPHRASE,
            ..GUEST
        }),
        landscape,
        Branding::none(),
    );
    add(
        "wifi-long-portrait",
        Document::Wifi(Wifi {
            ssid: ESCAPED_SSID,
            passphrase: LONG_PASSPHRASE,
            ..GUEST
        }),
        Profile::e1002(Rotation::Deg270),
        Branding::none(),
    );
    add(
        "wifi-labels",
        Document::Wifi(Wifi {
            heading: Some("Tervetuloa!"),
            network_label: Some("Vierasverkko"),
            password_label: Some("Salasana"),
            scan_instruction: Some("Skannaa ja yhdistä"),
            ..GUEST
        }),
        Profile {
            format: Format::Mono,
            ..landscape
        },
        Branding::none(),
    );
    add(
        "announcement",
        Document::Announcement {
            title: "Fire drill on Thursday",
            body: "Leave by the **nearest exit** when the alarm sounds.\nMeet at the [blue]north car park[/blue].",
            footer: Some("Facilities team · ext. 100"),
        },
        landscape,
        Branding::none(),
    );
    add(
        "text-qr",
        Document::TextQr {
            body: "## Menu\nScan for today's *lunch* menu.",
            qr_text: "https://example.com/menu",
        },
        landscape,
        Branding::none(),
    );
    add(
        "information",
        Document::Information {
            title: "Visitor information",
            pairs: INFORMATION,
        },
        landscape,
        Branding::none(),
    );
    add(
        "wifi-colors",
        Document::Wifi(Wifi {
            heading: Some("Welcome, guests"),
            heading_color: Some(Ink::Blue),
            label_color: Some(Ink::Red),
            scan_color: Some(Ink::Green),
            ..GUEST
        }),
        landscape,
        synthetic_branding(),
    );
    for (name, align) in [("wifi-center", Align::Center), ("wifi-right", Align::Right)] {
        add(
            name,
            Document::Wifi(Wifi {
                heading: Some("Welcome, guests"),
                heading_align: Some(align),
                ..GUEST
            }),
            landscape,
            synthetic_branding(),
        );
    }
    out
}
