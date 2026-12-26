//! Modul
//!
//! # Zweck & Architektur
//! Komponente von `contextra-ingest` (Ring 2).
//! Stellt Parser-, Extraktions- oder Hilfsfunktionen fuer die strukturierte Dokumentverarbeitung bereit.
//!
//! # Invarianten
//! - Zero-Panic: Alle Operationen sind defensiv aufgebaut.
//! - Fail-Closed: Fehlerhafte oder unvollstaendige Daten fuehren zu typisierten Fehlern.
//! - Kein externer I/O ueber Netzwerk oder unkontrollierte Dateisystempfade.

// FILE-CONTEXT
// ZWECK: Kodierungserkennung (BOM, UTF-8, UTF-16, Windows-1252) und Sanitization (WP M4).
// INVARIANTEN: Zero-Panic, typisierte Warnungen, Sanitization über canonical::sanitize_text.
// STAND: TS:2026-10-31T00:00:00Z

use crate::canonical::sanitize_text;
use crate::ir::{ExtractWarning, WarningCode};

/// Dekodiert Rohbytes unter Berücksichtigung von BOMs, UTF-8 Validierung, UTF-16 NUL-Muster
/// und Windows-1252 Fallback. Wendet anschließend `sanitize_text` an.
pub fn decode_text(input: &[u8]) -> (String, Vec<ExtractWarning>) {
    let mut warnings = Vec::new();

    let (raw, guessed, lossy) = decode_raw_bytes(input);
    if guessed {
        warnings.push(ExtractWarning {
            code: WarningCode::EncodingGuessed,
            detail: "Kodierung per Heuristik/Fallback erkannt".into(),
        });
    }

    if lossy {
        warnings.push(ExtractWarning {
            code: WarningCode::TextSanitized,
            detail: "Ungültige Codeeinheiten ersetzt oder verworfen".into(),
        });
    }

    let (clean, sanitized_count) = sanitize_text(&raw);
    if sanitized_count > 0 {
        warnings.push(ExtractWarning {
            code: WarningCode::TextSanitized,
            detail: format!("{} Zeichen bereinigt/entfernt", sanitized_count),
        });
    }

    (clean, warnings)
}

/// Text, ob die Kodierung geraten ist und ob dabei Zeichen verloren gingen.
fn decode_raw_bytes(input: &[u8]) -> (String, bool, bool) {
    if input.is_empty() {
        return (String::new(), false, false);
    }

    // 1. BOM Check (UTF-32 vor UTF-16, weil FF FE 00 00 mit FF FE beginnt)
    if let Some(rest) = input.strip_prefix(&[0xFF, 0xFE, 0x00, 0x00]) {
        let (text, lossy) = decode_utf32(rest, u32::from_le_bytes);
        return (text, false, lossy);
    }
    if let Some(rest) = input.strip_prefix(&[0x00, 0x00, 0xFE, 0xFF]) {
        let (text, lossy) = decode_utf32(rest, u32::from_be_bytes);
        return (text, false, lossy);
    }
    if let Some(rest) = input.strip_prefix(&[0xFF, 0xFE]) {
        let (text, lossy) = decode_utf16(rest, u16::from_le_bytes);
        return (text, false, lossy);
    }
    if let Some(rest) = input.strip_prefix(&[0xFE, 0xFF]) {
        let (text, lossy) = decode_utf16(rest, u16::from_be_bytes);
        return (text, false, lossy);
    }
    // Die UTF-8-Marke gehört auch dann nicht zum Text, wenn dahinter kein UTF-8 steht.
    let input = input.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(input);

    // 2. Strikte UTF-8 Validierung
    if let Ok(s) = std::str::from_utf8(input) {
        return (s.to_string(), false, false);
    }

    // 3. UTF-16 ohne BOM (NUL-Muster Heuristik)
    if input.len() >= 4 {
        let mut even_nul = 0usize;
        let mut odd_nul = 0usize;
        let sample_len = input.len().min(1024);

        for (idx, &b) in input.iter().take(sample_len).enumerate() {
            if b == 0 {
                if idx % 2 == 0 {
                    even_nul = even_nul.saturating_add(1);
                } else {
                    odd_nul = odd_nul.saturating_add(1);
                }
            }
        }

        let total_pairs = sample_len / 2;
        if total_pairs > 0 {
            let even_ratio = (even_nul * 100) / total_pairs;
            let odd_ratio = (odd_nul * 100) / total_pairs;

            if odd_ratio >= 30 && even_ratio <= 5 {
                // UTF-16LE ASCII text has 0x00 in odd byte positions
                let (text, lossy) = decode_utf16(input, u16::from_le_bytes);
                return (text, true, lossy);
            }
            if even_ratio >= 30 && odd_ratio <= 5 {
                // UTF-16BE ASCII text has 0x00 in even byte positions
                let (text, lossy) = decode_utf16(input, u16::from_be_bytes);
                return (text, true, lossy);
            }
        }
    }

    // 4. Windows-1252 Fallback über encoding_rs
    let (cow, _) = encoding_rs::WINDOWS_1252.decode_without_bom_handling(input);
    (cow.into_owned(), true, false)
}

// `chunks_exact` liefert nur volle Gruppen; ein unvollständiger Rest zählt als Verlust.
fn decode_utf16(bytes: &[u8], unit: fn([u8; 2]) -> u16) -> (String, bool) {
    let units = bytes.chunks_exact(2).filter_map(|c| match c {
        &[a, b] => Some(unit([a, b])),
        _ => None,
    });
    let mut lossy = bytes.len() % 2 != 0;
    let text = char::decode_utf16(units)
        .map(|c| {
            c.unwrap_or_else(|_| {
                lossy = true;
                char::REPLACEMENT_CHARACTER
            })
        })
        .collect();
    (text, lossy)
}

fn decode_utf32(bytes: &[u8], unit: fn([u8; 4]) -> u32) -> (String, bool) {
    let mut lossy = bytes.len() % 4 != 0;
    let text = bytes
        .chunks_exact(4)
        .filter_map(|c| match c {
            &[a, b, c, d] => {
                let decoded = char::from_u32(unit([a, b, c, d]));
                lossy |= decoded.is_none();
                decoded
            }
            _ => None,
        })
        .collect();
    (text, lossy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_utf8_with_and_without_bom() {
        let plain = "Hallo Welt".as_bytes();
        let (s1, w1) = decode_text(plain);
        assert_eq!(s1, "Hallo Welt");
        assert!(w1.is_empty());

        let bom_utf8 = [0xEF, 0xBB, 0xBF, b'H', b'a', b'l', b'l', b'o'];
        let (s2, w2) = decode_text(&bom_utf8);
        assert_eq!(s2, "Hallo");
        assert!(w2.is_empty());
    }

    #[test]
    fn test_utf16_le_bom() {
        let mut bytes = vec![0xFF, 0xFE];
        for u in "Hallo".encode_utf16() {
            bytes.extend_from_slice(&u.to_le_bytes());
        }
        let (s, w) = decode_text(&bytes);
        assert_eq!(s, "Hallo");
        assert!(w.is_empty());
    }

    #[test]
    fn test_windows1252_fallback() {
        // 0xE4 in Windows-1252 is 'ä'
        let bytes = [0xE4, 0xF6, 0xFC];
        let (s, w) = decode_text(&bytes);
        assert_eq!(s, "äöü");
        assert!(w
            .iter()
            .any(|warning| warning.code == WarningCode::EncodingGuessed));
    }
}
