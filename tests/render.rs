// SPDX-License-Identifier: MIT
//! Layout behaviour checked on final packed pixels.

use hopaganda_render::{
    Branding, Document, Field, Format, Frame, Profile, RenderError, Rotation, Warning, Wifi, identity, render,
};

const GUEST: Wifi<'static> = Wifi {
    ssid: "Example-Guest",
    passphrase: "example-password",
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

fn landscape() -> Profile {
    Profile::e1002(Rotation::Deg0)
}

fn rendered(document: &Document<'_>, profile: &Profile) -> Frame {
    render(document, profile, &Branding::none()).unwrap().frame
}

/// Rotate a physical frame 180°.
fn rotate_180(frame: &Frame) -> Vec<u8> {
    let (w, h) = (frame.width(), frame.height());
    let mut out = Vec::with_capacity(usize::from(w) * usize::from(h));
    for y in 0..h {
        for x in 0..w {
            out.push(frame.get(w - 1 - x, h - 1 - y).unwrap());
        }
    }
    out
}

fn indices(frame: &Frame) -> Vec<u8> {
    let mut out = Vec::new();
    for y in 0..frame.height() {
        for x in 0..frame.width() {
            out.push(frame.get(x, y).unwrap());
        }
    }
    out
}

/// Decode every QR code in the frame with an independent decoder. Only black counts as dark.
fn decode_qr(frame: &Frame) -> Vec<String> {
    let black = match frame.format() {
        Format::Mono => 1,
        Format::Gray => 3,
        Format::Color6 => 1,
    };
    let mut image =
        rqrr::PreparedImage::prepare_from_greyscale(usize::from(frame.width()), usize::from(frame.height()), |x, y| {
            if frame.get(x as u16, y as u16) == Some(black) {
                0
            } else {
                255
            }
        });
    image
        .detect_grids()
        .iter()
        .map(|grid| grid.decode().unwrap().1)
        .collect()
}

/// Parse a ZXing Wi-Fi payload without using the renderer's escaping code.
fn parse_wifi(payload: &str) -> (String, String, String) {
    let body = payload.strip_prefix("WIFI:").unwrap().strip_suffix(";;").unwrap();
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut chars = body.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => current.push(chars.next().unwrap()),
            ';' => fields.push(std::mem::take(&mut current)),
            _ => current.push(c),
        }
    }
    fields.push(current);
    let get = |key: &str| fields.iter().find_map(|f| f.strip_prefix(key)).unwrap().to_owned();
    (get("T:"), get("S:"), get("P:"))
}

#[test]
fn renders_physical_sized_frames_in_every_rotation() {
    for rotation in Rotation::ALL {
        let frame = rendered(&Document::TestPattern, &Profile::e1002(rotation));
        assert_eq!(
            (frame.width(), frame.height(), frame.as_bytes().len()),
            (800, 480, 192_000)
        );
    }
    let r0 = rendered(&Document::TestPattern, &Profile::e1002(Rotation::Deg0));
    let r180 = rendered(&Document::TestPattern, &Profile::e1002(Rotation::Deg180));
    let r90 = rendered(&Document::TestPattern, &Profile::e1002(Rotation::Deg90));
    let r270 = rendered(&Document::TestPattern, &Profile::e1002(Rotation::Deg270));
    assert_eq!(rotate_180(&r0), indices(&r180));
    assert_eq!(rotate_180(&r90), indices(&r270));
    assert_ne!(indices(&r0), indices(&r90));
}

#[test]
fn rotation_is_clockwise() {
    // The "TL" corner label sits near the logical top-left corner. At 90° clockwise it lands top-right.
    let ink = |frame: &Frame, x0: u16, y0: u16| {
        (y0..y0 + 60).any(|y| (x0..x0 + 60).any(|x| frame.get(x, y).is_some_and(|i| i != 0)))
    };
    let r0 = rendered(&Document::PlainText { text: "TL" }, &Profile::e1002(Rotation::Deg0));
    let r90 = rendered(&Document::PlainText { text: "TL" }, &Profile::e1002(Rotation::Deg90));
    assert!(ink(&r0, 10, 10) && !ink(&r0, 730, 10));
    assert!(ink(&r90, 730, 10) && !ink(&r90, 10, 10));
}

#[test]
fn palette_strips_use_every_index() {
    for format in [Format::Mono, Format::Gray, Format::Color6] {
        let frame = rendered(&Document::TestPattern, &Profile { format, ..landscape() });
        let used: std::collections::BTreeSet<u8> = indices(&frame).into_iter().collect();
        assert_eq!(used, (0..=format.max_index()).collect(), "{format:?}");
    }
}

#[test]
fn blank_is_white() {
    let frame = rendered(&Document::Blank, &landscape());
    assert!(frame.as_bytes().iter().all(|&b| b == 0));
}

#[test]
fn wifi_qr_decodes_to_exact_credentials_in_every_rotation() {
    let cases = [
        ("Example-Guest", "example-password"),
        (
            r#"Café;Guest,"A":B\C"#,
            "Long; guest:pass, with \"quotes\" \\ and spaces -- 0123456789abcde",
        ),
        ("Ωμέγα Гость", " leading and trailing spaces "),
        ("x", "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"),
    ];
    for (ssid, passphrase) in cases {
        for rotation in Rotation::ALL {
            for format in [Format::Color6, Format::Mono] {
                let profile = Profile {
                    format,
                    rotation,
                    width: 800,
                    height: 480,
                };
                let frame = rendered(
                    &Document::Wifi(Wifi {
                        ssid,
                        passphrase,
                        ..GUEST
                    }),
                    &profile,
                );
                let decoded = decode_qr(&frame);
                assert_eq!(decoded.len(), 1, "{ssid} {rotation:?}");
                let (kind, got_ssid, got_pass) = parse_wifi(&decoded[0]);
                assert_eq!(kind, "WPA");
                assert_eq!(got_ssid.as_bytes(), ssid.as_bytes());
                assert_eq!(got_pass.as_bytes(), passphrase.as_bytes());
            }
        }
    }
}

#[test]
fn text_qr_is_literal() {
    let qr_text = "https://example.com/menu?a=1;b=*bold*&c=[red]";
    for rotation in [Rotation::Deg0, Rotation::Deg90] {
        let frame = rendered(&Document::TextQr { body: "Menu", qr_text }, &Profile::e1002(rotation));
        assert_eq!(decode_qr(&frame), [qr_text]);
    }
}

#[test]
fn qr_uses_whole_modules_with_a_quiet_zone() {
    let frame = rendered(
        &Document::TextQr {
            body: "",
            qr_text: "HELLO",
        },
        &Profile {
            format: Format::Mono,
            ..landscape()
        },
    );
    // Find the bounding box of black pixels; it is the QR code alone. The quiet zone is white.
    let (mut x0, mut y0, mut x1, mut y1) = (u16::MAX, u16::MAX, 0, 0);
    for y in 0..frame.height() {
        for x in 0..frame.width() {
            if frame.get(x, y) == Some(1) {
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
            }
        }
    }
    let side = x1 - x0 + 1;
    assert_eq!(side, y1 - y0 + 1);
    // Version 1 is 21 modules; with the quiet zone 29 modules must fit 300 px.
    assert_eq!(side % 21, 0);
    let module = side / 21;
    assert_eq!(module, 300 / 29);
    for d in 1..=4 * module {
        assert_eq!(frame.get(x0 - d, y0), Some(0));
        assert_eq!(frame.get(x0, y0 - d), Some(0));
    }
}

#[test]
fn rejects_invalid_credentials() {
    fn wifi<'a>(ssid: &'a str, passphrase: &'a str) -> Document<'a> {
        Document::Wifi(Wifi {
            ssid,
            passphrase,
            ..GUEST
        })
    }
    let err = |document: Document<'_>| render(&document, &landscape(), &Branding::none()).unwrap_err();
    assert_eq!(err(wifi("", "password")), RenderError::InvalidSsid);
    assert_eq!(err(wifi(&"s".repeat(33), "password")), RenderError::InvalidSsid);
    assert_eq!(err(wifi("ssid", "short")), RenderError::InvalidPassphrase);
    assert_eq!(err(wifi("ssid", &"p".repeat(64))), RenderError::InvalidPassphrase);
    assert_eq!(err(wifi("ssid", &"p".repeat(65))), RenderError::InvalidPassphrase);
    assert_eq!(
        err(wifi("ssid", "party 🎉 time")),
        RenderError::UnsupportedCredentialCharacter {
            field: Field::Passphrase
        }
    );
    assert_eq!(
        err(wifi("漢字", "password")),
        RenderError::UnsupportedCredentialCharacter { field: Field::Ssid }
    );
    assert_eq!(
        err(wifi("ssid", "tab\tinside")),
        RenderError::UnsupportedCredentialCharacter {
            field: Field::Passphrase
        }
    );
    assert_eq!(
        err(wifi("ssid", "no\u{a0}break space")),
        RenderError::UnsupportedCredentialCharacter {
            field: Field::Passphrase
        }
    );
    // Labels so long that the complete credentials no longer fit beside the code.
    let label = "Label ".repeat(200);
    let crowded = Document::Wifi(Wifi {
        network_label: Some(&label),
        ..GUEST
    });
    assert_eq!(err(crowded), RenderError::CredentialsDoNotFit);
}

#[test]
fn errors_and_debug_never_show_credentials() {
    let secret = "hunter2-secret";
    let document = Document::Wifi(Wifi {
        ssid: "x",
        passphrase: secret,
        ..GUEST
    });
    assert!(!format!("{document:?}").contains(secret));
    let frame = rendered(&document, &landscape());
    assert!(!format!("{frame:?}").contains("hunter"));
    let error = render(
        &Document::Wifi(Wifi {
            passphrase: "hunter2 🎉",
            ..GUEST
        }),
        &landscape(),
        &Branding::none(),
    );
    assert!(!format!("{error:?}").contains("hunter"));
}

#[test]
fn general_text_truncates_with_a_warning() {
    let long = "word ".repeat(2000);
    let result = render(&Document::PlainText { text: &long }, &landscape(), &Branding::none()).unwrap();
    assert_eq!(result.warnings, [Warning::Truncated { field: Field::Text }]);
    let fits = render(&Document::PlainText { text: "short" }, &landscape(), &Branding::none()).unwrap();
    assert!(fits.warnings.is_empty());
}

#[test]
fn missing_glyphs_fall_back_with_warnings() {
    let result = render(&Document::PlainText { text: "a🎉b🎉" }, &landscape(), &Branding::none()).unwrap();
    assert_eq!(
        result.warnings,
        [Warning::MissingGlyph {
            field: Field::Text,
            codepoint: 0x1f389
        }]
    );
    let many: String = (0x4e00u32..0x4e40).filter_map(char::from_u32).collect();
    let result = render(&Document::PlainText { text: &many }, &landscape(), &Branding::none()).unwrap();
    assert_eq!(result.warnings.len(), hopaganda_render::MAX_WARNINGS);
    assert_eq!(result.warnings.last(), Some(&Warning::More));
    // The fallback box is visible, unlike a space.
    let boxed = rendered(&Document::PlainText { text: "🎉" }, &landscape());
    assert!(boxed.as_bytes().iter().any(|&b| b != 0));
}

#[test]
fn coverage() {
    for c in "AaÅåÄäÖöŠšŽžĄąĖėĮįŲųŪūĒēĢģĶķĻļŅņÕõÜüΑαΩωЖжЯяЁёЇїҐґ°€£¥$¢–—“”‘’…•№".chars()
    {
        assert!(hopaganda_render::is_supported(c), "{c}");
    }
    for c in ['🎉', '漢', '\t', '\u{30a}'] {
        assert!(!hopaganda_render::is_supported(c), "{c:?}");
    }
}

#[test]
fn rejects_unsupported_dimensions() {
    let tiny = Profile {
        width: 199,
        ..landscape()
    };
    assert_eq!(
        render(&Document::Blank, &tiny, &Branding::none()).unwrap_err(),
        RenderError::UnsupportedDimensions
    );
    let huge = Profile {
        width: 5000,
        ..landscape()
    };
    assert_eq!(
        render(&Document::Blank, &huge, &Branding::none()).unwrap_err(),
        RenderError::UnsupportedDimensions
    );
}

#[test]
fn qr_limits() {
    let err = |qr_text: &str| render(&Document::TextQr { body: "", qr_text }, &landscape(), &Branding::none());
    assert_eq!(err("").unwrap_err(), RenderError::EmptyQr);
    assert_eq!(err(&"x".repeat(3000)).unwrap_err(), RenderError::QrTooLarge);
    assert_eq!(err(&"x".repeat(1000)).unwrap_err(), RenderError::QrTooDense);
}

#[test]
fn identity_tracks_visible_inputs_only() {
    let profile = landscape();
    let none = Branding::none();
    let logo_bits = [0xffu8; 8];
    let logo = Branding {
        logo: Some(hopaganda_render::Bitmap {
            width: 8,
            height: 8,
            bits: &logo_bits,
        }),
    };
    let base = identity(&Document::Wifi(GUEST), &profile, &none);
    assert_eq!(base, identity(&Document::Wifi(GUEST), &profile, &none));
    assert_ne!(
        base,
        identity(
            &Document::Wifi(Wifi {
                passphrase: "example-passworD",
                ..GUEST
            }),
            &profile,
            &none
        )
    );
    assert_ne!(
        base,
        identity(&Document::Wifi(GUEST), &Profile::e1002(Rotation::Deg180), &none)
    );
    assert_ne!(
        base,
        identity(
            &Document::Wifi(GUEST),
            &Profile {
                format: Format::Mono,
                ..profile
            },
            &none
        )
    );
    assert_ne!(base, identity(&Document::Wifi(GUEST), &profile, &logo));
    assert_ne!(
        base,
        identity(
            &Document::Wifi(Wifi {
                heading: Some("Welcome!"),
                ..GUEST
            }),
            &profile,
            &none
        )
    );
    let hidden = Document::Wifi(Wifi {
        show_logo: false,
        ..GUEST
    });
    assert_eq!(identity(&hidden, &profile, &none), identity(&hidden, &profile, &logo));
    let text = Document::PlainText { text: "Hi" };
    assert_eq!(identity(&text, &profile, &none), identity(&text, &profile, &logo));
    assert_ne!(
        identity(&text, &profile, &none),
        identity(&Document::PlainText { text: "Hi " }, &profile, &none)
    );
}

#[test]
fn logo_can_be_omitted() {
    let logo_bits = [0xffu8; 32];
    let logo = Branding {
        logo: Some(hopaganda_render::Bitmap {
            width: 16,
            height: 16,
            bits: &logo_bits,
        }),
    };
    let with = render(&Document::Wifi(GUEST), &landscape(), &logo).unwrap().frame;
    let without = render(&Document::Wifi(GUEST), &landscape(), &Branding::none())
        .unwrap()
        .frame;
    let hidden = render(
        &Document::Wifi(Wifi {
            show_logo: false,
            ..GUEST
        }),
        &landscape(),
        &logo,
    )
    .unwrap()
    .frame;
    assert_ne!(with, without);
    assert_eq!(hidden, without);
    // A malformed bitmap is ignored rather than drawn.
    let short = Branding {
        logo: Some(hopaganda_render::Bitmap {
            width: 16,
            height: 16,
            bits: &logo_bits[..4],
        }),
    };
    assert_eq!(
        render(&Document::Wifi(GUEST), &landscape(), &short).unwrap().frame,
        without
    );
}

#[cfg(feature = "proto")]
#[test]
fn documents_from_wire_operations() {
    use hopaganda_proto::Operation;
    let text = Operation::PlainText("Hi".into());
    let debug = |o: &Operation<'_>| Document::with_operation(o, |d| format!("{d:?}"));
    assert_eq!(debug(&text), format!("{:?}", Some(Document::PlainText { text: "Hi" })));
    assert_eq!(debug(&Operation::Blank), "Some(Blank)");
    assert_eq!(debug(&Operation::RemoveOverride), "None");
    let info = Operation::Information(hopaganda_proto::Information {
        title: "Info".into(),
        pairs: vec![("A".into(), "1".into())],
    });
    let profile = landscape();
    let from_wire = Document::with_operation(&info, |d| render(&d.unwrap(), &profile, &Branding::built_in()).unwrap());
    let direct = render(
        &Document::Information {
            title: "Info",
            pairs: &[("A", "1")],
        },
        &profile,
        &Branding::built_in(),
    )
    .unwrap();
    assert_eq!(from_wire.frame.fingerprint(), direct.frame.fingerprint());
}

/// Horizontal extent of non-white pixels.
fn ink_columns(frame: &Frame) -> Option<(u16, u16)> {
    let columns: Vec<u16> = (0..frame.width())
        .filter(|&x| (0..frame.height()).any(|y| frame.get(x, y).is_some_and(|p| p != 0)))
        .collect();
    Some((*columns.first()?, *columns.last()?))
}

#[test]
fn centred_lines_sit_in_the_middle() {
    let profile = landscape();
    let left = rendered(&Document::PlainText { text: "Hello" }, &profile);
    let centred = rendered(
        &Document::PlainText {
            text: "[center]\nHello\n[/center]",
        },
        &profile,
    );
    let single = rendered(
        &Document::PlainText {
            text: "[center]Hello[/center]",
        },
        &profile,
    );
    let (l0, _) = ink_columns(&left).unwrap();
    let (c0, c1) = ink_columns(&centred).unwrap();
    assert!(c0 > l0 + 100, "centred text starts well right of the margin");
    let middle = i32::from(c0 + c1) / 2 - i32::from(centred.width() / 2);
    assert!(middle.abs() <= 8, "ink centre {middle} px off the panel centre");
    assert_eq!(indices(&centred), indices(&single));
}
