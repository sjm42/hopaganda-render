// SPDX-License-Identifier: MIT
//! Reference fingerprints for the shared fixtures, measured on x86_64 Linux.
//!
//! The relay must reproduce these exact values from the same renderer revision. Any intended pixel change updates
//! this table together with `LAYOUT_REVISION` or the crate version. Print current values with
//! `cargo run --example preview --features fixtures,png`.

use hopaganda_render::{fixtures, render};

const EXPECTED: &[(&str, &str)] = &[
    (
        "plain-hi",
        "3e6e78abfaa6a09d09c3cc51cff7b16915bdc83d3357a3b0f56444934f4d9579",
    ),
    (
        "plain-markup",
        "287071617795aaf97b46236958a218a779f437cdc8049ce9488181ea2f4d231c",
    ),
    (
        "plain-scripts",
        "aa9cef305d323d0e3c821c5a1242586a0ab570eac176429b6343e3035ede9731",
    ),
    (
        "plain-unsupported",
        "e7503b93bcef2d46e39825d63ab1b4704215124d55ebb25bae32ffe628a2d872",
    ),
    (
        "blank",
        "79d923aca10dbef4a0c90252f03560c9b2e232b5af6700d3d4bdfda431f89baa",
    ),
    (
        "pattern-color6-0",
        "c767cc5169f438c9d3c68e326f8b957894eef374bf76e528727c0ec59c48dab3",
    ),
    (
        "pattern-color6-90",
        "c650751c5f9ad49c956a13c51a06fc081a70e7b2f527abfc5d67f3c61c2f6888",
    ),
    (
        "pattern-color6-180",
        "0f39ee039fa75b1cca24e8fc92fe8f5c05b4bc9ceca8ea88b0bda1c17b02196e",
    ),
    (
        "pattern-color6-270",
        "34270610f7ceb54c5c7224bc679ccef0c75065d7d359bef1374c0fad42ab3869",
    ),
    (
        "pattern-mono",
        "4b228f00cce0c0e8ed86cfdbc011f1b9254bbc596d812657b51335bdab007a09",
    ),
    (
        "pattern-gray",
        "c402a200a52da1cca5af20c2bd6a1c56f2b9d5474b20f28c5e6c2f99a968524e",
    ),
    (
        "wifi-unbranded",
        "0783cd61e123e234c101d1261e635ced3e4490d4e9bbc451223932dca04fad58",
    ),
    (
        "wifi-logo",
        "1bca8c7801c59e1b18e8b4f261b8c0a6bffe3e4d3942b295600c215943226872",
    ),
    (
        "wifi-logo-hidden",
        "0783cd61e123e234c101d1261e635ced3e4490d4e9bbc451223932dca04fad58",
    ),
    (
        "wifi-portrait-logo",
        "cd65d05d2257b3269b21dd8da1c98d562cb58de686805646a0597d907980bcdc",
    ),
    (
        "wifi-long",
        "fe12f05c2429ca204a28b6d3504ce85eb5b109755cda340542a3280b86cdb50f",
    ),
    (
        "wifi-long-portrait",
        "d8eb4cd5528e603000d618b9bcda6617df4b3ee91b413ec83b53298c406d5fbb",
    ),
    (
        "wifi-labels",
        "53f3de7fa769e089c4f0e7bcbb7070ac25ad8797d8abf96efd756129cdd0e6fe",
    ),
    (
        "announcement",
        "95a5b33c9346962bd637b8f7db9791f7b3bf294a6eb5b057fe1730d90d15629d",
    ),
    (
        "text-qr",
        "9e00682c308ddc46defd5c12fc0c5d390c6cddb0ac9f823bad2898fdf16e6cd2",
    ),
    (
        "information",
        "ef07df6355ce45dae0487b43754ee5763c571bc2f22db6b12fd9895e34e2a456",
    ),
];

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn fixtures_match_reference_fingerprints() {
    let all = fixtures::all();
    assert_eq!(all.len(), EXPECTED.len());
    for (fixture, (name, expected)) in all.iter().zip(EXPECTED) {
        assert_eq!(fixture.name, *name);
        let first = render(&fixture.document, &fixture.profile, &fixture.branding).unwrap();
        let second = render(&fixture.document, &fixture.profile, &fixture.branding).unwrap();
        assert_eq!(first.frame, second.frame, "{name} is not deterministic");
        assert_eq!(hex(&first.frame.fingerprint()), *expected, "{name}");
    }
}

#[test]
fn every_fixture_round_trips_through_compression() {
    for fixture in fixtures::all() {
        let frame = render(&fixture.document, &fixture.profile, &fixture.branding)
            .unwrap()
            .frame;
        let stream = frame.compress();
        let back = hopaganda_render::Frame::decompress(
            frame.format(),
            frame.width(),
            frame.height(),
            &stream,
            Some(&frame.fingerprint()),
        )
        .unwrap();
        assert_eq!(back, frame, "{}", fixture.name);
    }
}
