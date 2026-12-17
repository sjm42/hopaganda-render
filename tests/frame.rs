// SPDX-License-Identifier: MIT
//! Canonical packing, fingerprints and bounded decompression.

use hopaganda_render::{Format, Frame, FrameError};
use sha2::{Digest, Sha256};

#[test]
fn strides_and_sizes() {
    assert_eq!(Frame::byte_len(Format::Mono, 800, 480), Ok(48_000));
    assert_eq!(Frame::byte_len(Format::Gray, 800, 480), Ok(96_000));
    assert_eq!(Frame::byte_len(Format::Color6, 800, 480), Ok(192_000));
    assert_eq!(Format::Mono.stride(9), 2);
    assert_eq!(Format::Gray.stride(5), 2);
    assert_eq!(Format::Color6.stride(3), 2);
    assert_eq!(
        Frame::byte_len(Format::Mono, 0, 1),
        Err(FrameError::UnsupportedDimensions)
    );
    assert_eq!(
        Frame::byte_len(Format::Mono, 4097, 1),
        Err(FrameError::UnsupportedDimensions)
    );
    assert_eq!(Format::from_id(4), None);
}

#[test]
fn black_then_red_packs_as_0x12() {
    let frame = Frame::from_bytes(Format::Color6, 3, 1, vec![0x12, 0x30]).unwrap();
    assert_eq!(frame.get(0, 0), Some(1));
    assert_eq!(frame.get(1, 0), Some(2));
    assert_eq!(frame.get(2, 0), Some(3));
    assert_eq!(frame.get(3, 0), None);
}

#[test]
fn rejects_bad_pixels() {
    assert_eq!(
        Frame::from_bytes(Format::Color6, 2, 1, vec![0x16]),
        Err(FrameError::InvalidIndex)
    );
    assert_eq!(
        Frame::from_bytes(Format::Color6, 3, 1, vec![0x12, 0x31]),
        Err(FrameError::NonZeroPadding)
    );
    assert_eq!(
        Frame::from_bytes(Format::Mono, 9, 1, vec![0xff, 0x80]).map(|f| f.get(8, 0)),
        Ok(Some(1))
    );
    assert_eq!(
        Frame::from_bytes(Format::Mono, 9, 1, vec![0xff, 0xc0]),
        Err(FrameError::NonZeroPadding)
    );
    assert_eq!(
        Frame::from_bytes(Format::Gray, 3, 1, vec![0xfc]).map(|f| f.get(2, 0)),
        Ok(Some(3))
    );
    assert_eq!(
        Frame::from_bytes(Format::Gray, 3, 1, vec![0xfd]),
        Err(FrameError::NonZeroPadding)
    );
    assert_eq!(
        Frame::from_bytes(Format::Mono, 8, 2, vec![0]),
        Err(FrameError::LengthMismatch)
    );
}

#[test]
fn fingerprint_covers_format_dimensions_and_pixels() {
    let frame = Frame::from_bytes(Format::Color6, 3, 1, vec![0x12, 0x30]).unwrap();
    // Built by hand: format byte, width and height as little-endian u16, then the pixel bytes.
    let expected: [u8; 32] = Sha256::digest([0x03, 0x03, 0x00, 0x01, 0x00, 0x12, 0x30]).into();
    assert_eq!(frame.fingerprint(), expected);
    let other = Frame::from_bytes(Format::Gray, 3, 1, vec![0x64]).unwrap();
    assert_ne!(frame.fingerprint(), other.fingerprint());
}

fn sample() -> Frame {
    let bytes: Vec<u8> = (0..48_000u32).map(|i| if i % 97 < 13 { 0xa5 } else { 0 }).collect();
    Frame::from_bytes(Format::Mono, 800, 480, bytes).unwrap()
}

#[test]
fn compression_round_trip() {
    let frame = sample();
    let stream = frame.compress();
    assert!(stream.len() < 4_000, "{}", stream.len());
    assert_eq!(stream[0] & 0x0f, 8, "zlib deflate method");
    let back = Frame::decompress(Format::Mono, 800, 480, &stream, Some(&frame.fingerprint())).unwrap();
    assert_eq!(back, frame);
}

#[test]
fn rejects_malformed_streams() {
    let frame = sample();
    let stream = frame.compress();
    let decode = |bytes: &[u8]| Frame::decompress(Format::Mono, 800, 480, bytes, None).map(|_| ());

    assert_eq!(decode(&stream[..stream.len() - 1]), Err(FrameError::MalformedStream));
    assert_eq!(decode(&stream[..stream.len() / 2]), Err(FrameError::MalformedStream));
    assert_eq!(decode(&[]), Err(FrameError::MalformedStream));
    let mut trailing = stream.clone();
    trailing.push(0);
    assert_eq!(decode(&trailing), Err(FrameError::TrailingBytes));
    let mut checksum = stream.clone();
    *checksum.last_mut().unwrap() ^= 1;
    assert_eq!(decode(&checksum), Err(FrameError::MalformedStream));
    // Raw DEFLATE without the zlib wrapper.
    let raw = miniz_oxide_raw(&frame);
    assert_eq!(decode(&raw), Err(FrameError::MalformedStream));
    // More pixels than the frame holds, and fewer.
    assert_eq!(
        Frame::decompress(Format::Mono, 800, 479, &stream, None).map(|_| ()),
        Err(FrameError::Overlong)
    );
    assert_eq!(
        Frame::decompress(Format::Mono, 800, 481, &stream, None).map(|_| ()),
        Err(FrameError::LengthMismatch)
    );
    assert_eq!(
        Frame::decompress(Format::Mono, 800, 480, &stream, Some(&[0; 32])).map(|_| ()),
        Err(FrameError::FingerprintMismatch)
    );
    // A stream of valid length but invalid six-colour indices.
    let bad = Frame::from_bytes(Format::Mono, 8, 1, vec![0xff]).unwrap().compress();
    assert_eq!(
        Frame::decompress(Format::Color6, 2, 1, &bad, None).map(|_| ()),
        Err(FrameError::InvalidIndex)
    );
}

fn miniz_oxide_raw(frame: &Frame) -> Vec<u8> {
    // Strip the 2-byte zlib header and 4-byte Adler-32 trailer.
    let stream = frame.compress();
    stream[2..stream.len() - 4].to_vec()
}

#[cfg(feature = "png")]
#[test]
fn png_preview_has_the_same_indices() {
    for (format, bytes) in [
        (Format::Color6, vec![0x12, 0x34, 0x50]),
        (Format::Gray, vec![0x1b, 0x40]),
        (Format::Mono, vec![0xa0]),
    ] {
        let frame = Frame::from_bytes(format, 5, 1, bytes).unwrap();
        let png = frame.to_png().unwrap();
        let decoder = png::Decoder::new(std::io::Cursor::new(png));
        let mut reader = decoder.read_info().unwrap();
        let mut buf = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut buf).unwrap();
        assert_eq!(info.color_type, png::ColorType::Indexed);
        assert_eq!(&buf[..info.line_size], frame.as_bytes());
    }
}
