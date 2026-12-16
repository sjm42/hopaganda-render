// SPDX-License-Identifier: MIT
//! Locally generated QR codes: integer modules, a four-module quiet zone and no logo overlay.

use alloc::string::String;

use qrcodegen::{QrCode, QrCodeEcc};

use crate::{RenderError, canvas::Canvas, frame::index, theme};

/// Quiet zone width in modules on every side.
pub const QUIET_ZONE: i32 = 4;
/// Smallest module drawn, in pixels. Denser codes are rejected rather than drawn unreadably small.
pub const MIN_MODULE_PX: i32 = 3;

/// The ZXing Wi-Fi payload for a visible WPA/WPA2 Personal network.
pub fn wifi_payload(ssid: &str, passphrase: &str) -> String {
    let mut out = String::with_capacity(ssid.len() + passphrase.len() + 24);
    out.push_str("WIFI:T:WPA;S:");
    escape_into(&mut out, ssid);
    out.push_str(";P:");
    escape_into(&mut out, passphrase);
    out.push_str(";;");
    out
}

fn escape_into(out: &mut String, value: &str) {
    for c in value.chars() {
        if matches!(c, '\\' | ';' | ',' | '"' | ':') {
            out.push('\\');
        }
        out.push(c);
    }
}

pub(crate) struct Code {
    qr: QrCode,
    pub module: i32,
}

impl Code {
    /// Encode at medium error correction or better, and pick the largest whole module that fits `budget` pixels
    /// including the quiet zone.
    pub fn fit(text: &str, budget: i32) -> Result<Self, RenderError> {
        if text.is_empty() {
            return Err(RenderError::EmptyQr);
        }
        let qr = QrCode::encode_text(text, QrCodeEcc::Medium).map_err(|_| RenderError::QrTooLarge)?;
        let modules = qr.size() + 2 * QUIET_ZONE;
        let module = budget / modules;
        if module < MIN_MODULE_PX {
            return Err(RenderError::QrTooDense);
        }
        Ok(Self { qr, module })
    }

    /// Side length in pixels including the quiet zone.
    pub fn side(&self) -> i32 {
        (self.qr.size() + 2 * QUIET_ZONE) * self.module
    }

    pub fn draw(&self, canvas: &mut Canvas, x: i32, y: i32) {
        let side = self.side();
        canvas.fill_rect(x, y, side, side, index::WHITE);
        let black = theme::black(canvas.format());
        for my in 0..self.qr.size() {
            for mx in 0..self.qr.size() {
                if self.qr.get_module(mx, my) {
                    let px = x + (mx + QUIET_ZONE) * self.module;
                    let py = y + (my + QUIET_ZONE) * self.module;
                    canvas.fill_rect(px, py, self.module, self.module, black);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_each_field() {
        assert_eq!(
            wifi_payload("Example-Guest", "example-password"),
            "WIFI:T:WPA;S:Example-Guest;P:example-password;;"
        );
        assert_eq!(
            wifi_payload(r#"a;b,c"d:e\f"#, "p;:"),
            r#"WIFI:T:WPA;S:a\;b\,c\"d\:e\\f;P:p\;\:;;"#
        );
    }
}
