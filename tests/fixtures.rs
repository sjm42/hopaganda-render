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
        "5737b7ed54acb4c663c4873a69982496c1ae445ba0e74b2d047fbb44f08ef04f",
    ),
    (
        "wifi-logo",
        "caab9bf22608d57daf4721b2eef220e68cf3707908fb691b07272bbac102ef9a",
    ),
    (
        "wifi-logo-hidden",
        "5737b7ed54acb4c663c4873a69982496c1ae445ba0e74b2d047fbb44f08ef04f",
    ),
    (
        "wifi-portrait-logo",
        "cbab86e549d4d6345cab41a62b4460a737c6109b216ab1c30ae7744675091bdf",
    ),
    (
        "wifi-long",
        "f7bf2e479f3b76eeb392545477f6bd1a8022d18d96566f5cf1e4ecff8e22ca94",
    ),
    (
        "wifi-long-portrait",
        "c7d7ed0cae68176d203bd67610ef57e2c2deb8b79a463a75eb996c6e0a6e731c",
    ),
    (
        "wifi-labels",
        "a5b12b7b3ab068a04c8911a2a2a2531ff17c3235975f38ff955a9b971f3fa328",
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
    (
        "wifi-colors",
        "eba6613150fcad63c36e9592a91dc73f1aab5330bb01040b077d4b9971b98533",
    ),
    (
        "wifi-center",
        "f5d030e0d585d01ca6b5d6d58377aed8bbdd6f8463326d00905e27abf5548ef6",
    ),
    (
        "wifi-right",
        "be6e13dfea1a4197a2b234fc7c6b2f01d4c0939839cccbe110de47906e75269e",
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
