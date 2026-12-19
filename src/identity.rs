// SPDX-License-Identifier: MIT
//! Render identity: one digest of everything that can change pixels.
//!
//! The relay stores this next to the sign's frame fingerprint. Equal identities predict equal pixels from the same
//! renderer build; any change to visible content, template, renderer, layout revision, fonts, used branding or the
//! physical profile changes it. Revisions and timestamps are not inputs, so they never invalidate a frame.

use sha2::{Digest, Sha256};

use crate::{Branding, Document, LAYOUT_REVISION, Profile, RENDERER_VERSION, assets};

struct Writer(Sha256);

impl Writer {
    fn bytes(&mut self, value: &[u8]) {
        self.0.update((value.len() as u64).to_le_bytes());
        self.0.update(value);
    }

    fn str(&mut self, value: &str) {
        self.bytes(value.as_bytes());
    }

    fn opt(&mut self, value: Option<&str>) {
        match value {
            None => self.0.update([0]),
            Some(text) => {
                self.0.update([1]);
                self.str(text);
            }
        }
    }

    fn tag(&mut self, tag: u8) {
        self.0.update([tag]);
    }
}

pub fn identity(document: &Document<'_>, profile: &Profile, branding: &Branding<'_>) -> [u8; 32] {
    let mut w = Writer(Sha256::new());
    w.str("hopaganda-render identity v1");
    w.str(RENDERER_VERSION);
    w.0.update(LAYOUT_REVISION.to_le_bytes());
    w.0.update(assets::FONT_ID);
    w.0.update([profile.format.id()]);
    w.0.update(profile.width.to_le_bytes());
    w.0.update(profile.height.to_le_bytes());
    // Where the rotation in degrees was hashed before panels became landscape only: always 0, so identities are
    // unchanged.
    w.0.update(0u16.to_le_bytes());
    let (id, revision) = document.template().unwrap_or((0, 0));
    w.0.update(id.to_le_bytes());
    w.0.update(revision.to_le_bytes());

    let mut uses_logo = false;
    match document {
        Document::Blank => w.tag(0),
        Document::PlainText { text } => {
            w.tag(1);
            w.str(text);
        }
        Document::Announcement { title, body, footer } => {
            w.tag(2);
            w.str(title);
            w.str(body);
            w.opt(*footer);
        }
        Document::Wifi(wifi) => {
            w.tag(3);
            w.str(wifi.ssid);
            w.str(wifi.passphrase);
            w.opt(wifi.heading);
            w.opt(wifi.network_label);
            w.opt(wifi.password_label);
            w.opt(wifi.scan_instruction);
            w.tag(u8::from(wifi.show_logo));
            for color in [wifi.heading_color, wifi.label_color, wifi.scan_color] {
                w.tag(color.map_or(0xff, |ink| ink as u8));
            }
            w.tag(wifi.heading_align.map_or(0xff, |align| align as u8));
            uses_logo = wifi.show_logo;
        }
        Document::TextQr { body, qr_text } => {
            w.tag(4);
            w.str(body);
            w.str(qr_text);
        }
        Document::Information { title, pairs } => {
            w.tag(5);
            w.str(title);
            w.0.update((pairs.len() as u64).to_le_bytes());
            for (label, value) in *pairs {
                w.str(label);
                w.str(value);
            }
        }
        Document::TestPattern => w.tag(6),
    }

    // Branding only matters to documents that draw it.
    match branding.logo.filter(|_| uses_logo) {
        None => w.tag(0),
        Some(logo) => {
            w.tag(1);
            w.0.update(logo.width.to_le_bytes());
            w.0.update(logo.height.to_le_bytes());
            w.bytes(logo.bits);
        }
    }
    w.0.finalize().into()
}
