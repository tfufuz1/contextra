//! Fuzz-Target `fuzz_byte_reader` (types PLAN Schritt 7, Gate ≥ 10 Min. ohne Panic).
//!
//! Das erste Byte steuert die Folge der Leseoperationen, der Rest ist die Eingabe. Geprüft wird
//! neben „kein Panic“ die Positionsinvariante: Erfolg verbraucht genau die gelesenen Bytes,
//! Fehler verbraucht nichts. Zusätzlich läuft `open_crc` über die ganze Eingabe.
#![no_main]

use contextra_types::{open_crc, ByteReader};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = open_crc(data);
    let Some((&seed, input)) = data.split_first() else {
        return;
    };
    let mut r = ByteReader::new(input);
    let mut state = seed;
    for _ in 0..64 {
        let before = r.remaining();
        let consumed = match state % 7 {
            0 => r.u8().map(|_| 1),
            1 => r.u16_le().map(|_| 2),
            2 => r.u32_le().map(|_| 4),
            3 => r.u64_le().map(|_| 8),
            4 => r.bytes(usize::from(state)).map(<[u8]>::len),
            5 => r.str_u16().map(|s| 2 + s.len()),
            _ => r.bytes_u32().map(|b| 4 + b.len()),
        };
        assert_eq!(before - r.remaining(), consumed.unwrap_or(0));
        state = state.wrapping_mul(31).wrapping_add(17) ^ before.to_le_bytes()[0];
    }
});
