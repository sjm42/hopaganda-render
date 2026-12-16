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
        "435495fc40e7589a13ad44306491b71577229a082033e9feef502199f5b90479",
    ),
    (
        "plain-markup",
        "c453e4495c08d010f65e56af04578e848d6d3f6d7b2f62958e981a486e527c77",
    ),
    (
        "plain-scripts",
        "b0172ac4143e6725dadf81f29c86a4d87c2a7455b7c567aee8f39c358772499f",
    ),
    (
        "plain-unsupported",
        "41f14c047e6d445b68183e5387d50fdee583829e542d1a9ce7c65f6fceafc2af",
    ),
    (
        "blank",
        "79d923aca10dbef4a0c90252f03560c9b2e232b5af6700d3d4bdfda431f89baa",
    ),
    (
        "pattern-color6-0",
        "b339acb1abdd7ebd34ad6727131ad7cdfa694c28443670c2f1edd6319ef295c6",
    ),
    (
        "pattern-color6-90",
        "95e716a302ce83f979e289b8720514f606f037fb017ed9566add788de2bb4080",
    ),
    (
        "pattern-color6-180",
        "50a19586082f00314fa4ec8699cbc68a0ed293cfd0e61b21dba7940f900b9c75",
    ),
    (
        "pattern-color6-270",
        "d7cca0bc2d7b5d2b4e7abe1f39fc862c0ef7757924edd0e5e5b32e0c08462c18",
    ),
    (
        "pattern-mono",
        "fe5f6269e4d4f88acf7b3f4eca24aa765b3e83baf9f2a0f21959328774e2137d",
    ),
    (
        "pattern-gray",
        "97027a9df7600e36a741df79fe0a9a7f691e457dbaade400c0b6dd0944179a06",
    ),
    (
        "wifi-unbranded",
        "2f985035dfd7937709bdaf1c69185f0ba4afa417a80df4f61d7c1947c3b7c464",
    ),
    (
        "wifi-logo",
        "8a3140ea3d4e4589a72a9df055ab003ceeeec930a7307cbca7f6fcd909b2f794",
    ),
    (
        "wifi-logo-hidden",
        "2f985035dfd7937709bdaf1c69185f0ba4afa417a80df4f61d7c1947c3b7c464",
    ),
    (
        "wifi-portrait-logo",
        "711eca4b94b4e005013babe0fc425084319df4640aef4670e6c4aefda31a59e0",
    ),
    (
        "wifi-long",
        "88001d35dc522f5ac8c9b9bac2ca0ceff58fab4c914b7f3230b37156b0fa6fad",
    ),
    (
        "wifi-long-portrait",
        "3e8ee298089a4fc4f9ac8c743259c5dc7e5621ad16cad8f4905327e5204257b1",
    ),
    (
        "wifi-labels",
        "b3f0d781f93ae04a76df096b878868f1058d0602b4fc1e9cfa3a2cec631aba89",
    ),
    (
        "announcement",
        "c5204654484b3373616abb8ced65f2d056ec832ed785b74d548d4f662999fed0",
    ),
    (
        "text-qr",
        "81e59fe7fdb0412b171b1eb5dc25d634496c3d87b9aa89d1690071fa63d9d45c",
    ),
    (
        "information",
        "8bb3c3d9b75244540c9e05454243d124edbb01ad4d980d2d99afb7c087b9c36c",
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
