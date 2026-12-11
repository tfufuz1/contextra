//! Binär-Codec `ByteReader`/`ByteWriter`, `seal_crc`/`open_crc` (PLAN Schritt 7, Wurzel `RP-7`).
//!
//! Prüft: kein Panic bei beliebigen Eingaben, atomare Lesevorgänge (bei Fehler wird nichts
//! verbraucht), Roundtrip Writer → Reader und Erkennung jedes Einzelbitfehlers durch die CRC.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use contextra_types::{open_crc, seal_crc, ByteReader, ByteWriter, CodecFault};
use proptest::prelude::*;

#[test]
fn reader_reads_little_endian_in_order() {
    let buf = [1u8, 2, 0, 3, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 9];
    let mut r = ByteReader::new(&buf);
    assert_eq!(r.u8(), Ok(1));
    assert_eq!(r.u16_le(), Ok(2));
    assert_eq!(r.u32_le(), Ok(3));
    assert_eq!(r.u64_le(), Ok(4));
    assert_eq!(r.remaining(), 1);
    assert_eq!(r.bytes(1), Ok(&[9u8][..]));
    assert_eq!(r.remaining(), 0);
    assert_eq!(r.u8(), Err(CodecFault::Truncated { need: 1, have: 0 }));
}

#[test]
fn reader_failure_consumes_nothing() {
    // Längenpräfix 5, aber nur 2 Nutzbytes.
    let buf = [5u8, 0, b'a', b'b'];
    let mut r = ByteReader::new(&buf);
    assert_eq!(r.str_u16(), Err(CodecFault::Truncated { need: 5, have: 2 }));
    assert_eq!(r.remaining(), 4);
    assert_eq!(r.u16_le(), Ok(5));
}

#[test]
fn reader_rejects_invalid_utf8() {
    let buf = [2u8, 0, 0xff, 0xfe];
    let mut r = ByteReader::new(&buf);
    assert_eq!(r.str_u16(), Err(CodecFault::InvalidUtf8));
    assert_eq!(r.remaining(), 4);
}

#[test]
fn writer_rejects_overlong_str() {
    let mut w = ByteWriter::new();
    let long = "x".repeat(usize::from(u16::MAX) + 1);
    assert_eq!(w.str_u16(&long), Err(CodecFault::Overflow));
    assert!(w.is_empty(), "abgelehnter Wert schreibt nichts");
    assert_eq!(w.str_u16(&long[1..]), Ok(()));
}

#[test]
fn seal_crc_matches_store_convention() {
    // body ‖ crc32(body) als u32 LE, wie `store` (`catalog_state.rs`).
    let framed = seal_crc(b"abc");
    assert_eq!(framed, [b'a', b'b', b'c', 0xc2, 0x41, 0x24, 0x35]);
    assert_eq!(open_crc(&framed), Ok(&b"abc"[..]));
    assert_eq!(
        open_crc(&[1, 2, 3]),
        Err(CodecFault::Truncated { need: 4, have: 3 })
    );
}

#[derive(Debug, Clone)]
enum Op {
    U8,
    U16,
    U32,
    U64,
    Bytes(usize),
    Str,
    BytesU32,
}

fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        Just(Op::U8),
        Just(Op::U16),
        Just(Op::U32),
        Just(Op::U64),
        any::<usize>().prop_map(Op::Bytes),
        (0usize..64).prop_map(Op::Bytes),
        Just(Op::Str),
        Just(Op::BytesU32),
    ]
}

proptest! {
    #[test]
    fn byte_reader_never_panics(buf in prop::collection::vec(any::<u8>(), 0..256),
                                ops in prop::collection::vec(op(), 0..32)) {
        let mut r = ByteReader::new(&buf);
        for op in ops {
            let before = r.remaining();
            let consumed = match op {
                Op::U8 => r.u8().map(|_| 1),
                Op::U16 => r.u16_le().map(|_| 2),
                Op::U32 => r.u32_le().map(|_| 4),
                Op::U64 => r.u64_le().map(|_| 8),
                Op::Bytes(n) => r.bytes(n).map(<[u8]>::len),
                Op::Str => r.str_u16().map(|s| 2 + s.len()),
                Op::BytesU32 => r.bytes_u32().map(|b| 4 + b.len()),
            };
            // Positionsinvariante: Erfolg verbraucht genau die gelesenen Bytes, Fehler nichts.
            prop_assert_eq!(before - r.remaining(), consumed.unwrap_or(0));
        }
    }

    #[test]
    fn writer_reader_roundtrip(a in any::<u8>(), b in any::<u16>(), c in any::<u32>(), d in any::<u64>(),
                               s in ".{0,40}", blob in prop::collection::vec(any::<u8>(), 0..64)) {
        let mut w = ByteWriter::new();
        w.u8(a);
        w.u16_le(b);
        w.u32_le(c);
        w.u64_le(d);
        w.str_u16(&s).unwrap();
        w.bytes_u32(&blob).unwrap();
        w.bytes(&blob);
        let out = w.into_vec();
        let mut r = ByteReader::new(&out);
        prop_assert_eq!(r.u8(), Ok(a));
        prop_assert_eq!(r.u16_le(), Ok(b));
        prop_assert_eq!(r.u32_le(), Ok(c));
        prop_assert_eq!(r.u64_le(), Ok(d));
        prop_assert_eq!(r.str_u16(), Ok(s.as_str()));
        prop_assert_eq!(r.bytes_u32(), Ok(blob.as_slice()));
        prop_assert_eq!(r.bytes(blob.len()), Ok(blob.as_slice()));
        prop_assert_eq!(r.remaining(), 0);
    }

    #[test]
    fn open_crc_detects_bitflip(body in prop::collection::vec(any::<u8>(), 0..128), bit in any::<usize>()) {
        let mut framed = seal_crc(&body);
        prop_assert_eq!(open_crc(&framed), Ok(body.as_slice()));
        let bit = bit % (framed.len() * 8);
        framed[bit / 8] ^= 1 << (bit % 8);
        prop_assert_eq!(open_crc(&framed), Err(CodecFault::CrcMismatch));
    }

    #[test]
    fn open_crc_never_panics(buf in prop::collection::vec(any::<u8>(), 0..64)) {
        let _ = open_crc(&buf);
    }
}
