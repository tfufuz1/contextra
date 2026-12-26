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
// ZWECK: RTF (Rich Text Format) Extractor ohne externe Abhängigkeiten (WP M4).
// INVARIANTEN: Zero-Panic, Stack-Tiefe aus max_xml_depth, \u/\'hh/\v/Tabellen/\info Handling.
// STAND: TS:2026-10-31T00:00:00Z

use crate::canonical::sanitize_text;
use crate::error::{IngestError, LimitKind};
use crate::extractor::ExtractContext;
use crate::format::FormatId;
use crate::ir::{BlockKind, DocumentIr, ExtractWarning, Locator, Table, WarningCode};

#[derive(Debug, Clone)]
struct RtfGroupState {
    skip_group: bool,
    is_info: bool,
    is_title: bool,
    is_author: bool,
    is_hidden: bool,
    /// Nachverfolgte Streichung (`\deleted`).
    is_deleted: bool,
    uc_count: usize,
}

impl Default for RtfGroupState {
    fn default() -> Self {
        Self {
            skip_group: false,
            is_info: false,
            is_title: false,
            is_author: false,
            is_hidden: false,
            is_deleted: false,
            uc_count: 1,
        }
    }
}

/// Extrahiert RTF-Dokumente unter Einhaltung des Verschachtelungslimits und der ExtractPolicy.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn parse_rtf(input: &[u8], ctx: &ExtractContext<'_>) -> Result<DocumentIr, IngestError> {
    let mut ir = DocumentIr::new(FormatId::Rtf);
    let max_depth = ctx.limits.max_xml_depth as usize;

    let mut stack: Vec<RtfGroupState> = vec![RtfGroupState::default()];
    let mut sink = RtfSink::default();

    let mut codepage = 1252u16;
    let mut idx = 0usize;

    while idx < input.len() {
        let b = match input.get(idx) {
            Some(&byte) => byte,
            None => break,
        };

        if b == b'{' {
            if stack.len() >= max_depth {
                return Err(IngestError::LimitExceeded {
                    kind: LimitKind::NestingDepth,
                    limit: ctx.limits.max_xml_depth as u64,
                    observed: stack.len() as u64,
                });
            }

            let parent_state = stack.last().cloned().unwrap_or_default();
            stack.push(parent_state);
            idx = idx.saturating_add(1);
            continue;
        }

        if b == b'}' {
            if stack.len() > 1 {
                let closing = stack.pop().unwrap_or_default();
                if closing.is_title && !sink.title.is_empty() {
                    let (clean_title, _) = sanitize_text(&sink.title);
                    ir.meta.title = Some(clean_title);
                }
                if closing.is_author && ctx.policy.keep_personal_metadata {
                    let (author, _) = sanitize_text(&std::mem::take(&mut sink.author));
                    if !author.trim().is_empty() {
                        ir.meta.authors.push(author.trim().to_string());
                    }
                }
            }
            idx = idx.saturating_add(1);
            continue;
        }

        let state = stack.last().cloned().unwrap_or_default();

        if state.skip_group {
            idx = if b == b'\\' {
                skip_in_destination(input, idx)
            } else {
                idx.saturating_add(1)
            };
            continue;
        }

        if b == b'\\' {
            // Control Word oder Control Symbol
            idx = idx.saturating_add(1);
            if idx >= input.len() {
                break;
            }

            let next_b = match input.get(idx) {
                Some(&byte) => byte,
                None => break,
            };

            // Escaped Sonderzeichen
            if next_b == b'\\' || next_b == b'{' || next_b == b'}' {
                sink.push_char(&state, ctx, next_b as char);
                idx = idx.saturating_add(1);
                continue;
            }

            // Hex Escape \'hh
            if next_b == b'\'' {
                idx = idx.saturating_add(1);
                if idx.saturating_add(2) <= input.len() {
                    // Ungültige Hex-Bytes ergeben "", das der Radix-Parser verwirft.
                    let hex_str = match input
                        .get(idx..idx.saturating_add(2))
                        .map(std::str::from_utf8)
                    {
                        Some(Ok(s)) => s,
                        _ => "",
                    };
                    if let Ok(byte_val) = u8::from_str_radix(hex_str, 16) {
                        let ch = sink.decode_byte(byte_val, codepage);
                        sink.push_char(&state, ctx, ch);
                    }
                    idx = idx.saturating_add(2);
                }
                continue;
            }

            // Steuersymbole
            if !next_b.is_ascii_alphabetic() {
                match next_b {
                    // Ignorierbares Ziel `{\*\...}`
                    b'*' => {
                        if let Some(top) = stack.last_mut() {
                            top.skip_group = true;
                        }
                    }
                    b'~' => sink.push_char(&state, ctx, '\u{a0}'),
                    b'_' => sink.push_char(&state, ctx, '-'),
                    b'\r' | b'\n' => sink.paragraph(&mut ir),
                    // `\-` (weicher Trennstrich) und Unbekanntes tragen keinen Text.
                    _ => {}
                }
                idx = idx.saturating_add(1);
                continue;
            }

            // Control Word name lesen
            let mut word = String::new();
            while idx < input.len() {
                let cb = match input.get(idx) {
                    Some(&byte) => byte,
                    None => break,
                };
                if cb.is_ascii_alphabetic() {
                    word.push(cb as char);
                    idx = idx.saturating_add(1);
                } else {
                    break;
                }
            }

            // Optional numeric parameter
            let mut arg_str = String::new();
            let mut negative = false;
            if idx < input.len() && input.get(idx) == Some(&b'-') {
                negative = true;
                idx = idx.saturating_add(1);
            }
            while idx < input.len() {
                let cb = match input.get(idx) {
                    Some(&byte) => byte,
                    None => break,
                };
                if cb.is_ascii_digit() {
                    arg_str.push(cb as char);
                    idx = idx.saturating_add(1);
                } else {
                    break;
                }
            }

            let param: Option<i32> = if !arg_str.is_empty() {
                // Überlanger Parameter (i32-Überlauf) gilt als fehlend.
                match arg_str.parse::<i32>() {
                    Ok(n) => Some(if negative { -n } else { n }),
                    Err(_) => None,
                }
            } else {
                None
            };

            // Spatium nach Control Word verzehren
            if idx < input.len() && input.get(idx) == Some(&b' ') {
                idx = idx.saturating_add(1);
            }

            // Process Control Word
            match word.as_str() {
                "ansicpg" => {
                    if let Some(cpg) = param {
                        codepage = u16::try_from(cpg).unwrap_or(0);
                    }
                }
                "fonttbl" | "colortbl" | "stylesheet" | "pict" | "object" => {
                    if let Some(top) = stack.last_mut() {
                        top.skip_group = true;
                    }
                }
                "info" => {
                    if let Some(top) = stack.last_mut() {
                        top.is_info = true;
                    }
                }
                "author" => {
                    if let Some(top) = stack.last_mut() {
                        if top.is_info {
                            top.is_author = true;
                        }
                    }
                }
                "title" => {
                    if let Some(top) = stack.last_mut() {
                        if top.is_info {
                            top.is_title = true;
                        }
                    }
                }
                "v" => {
                    let val = param.unwrap_or(1);
                    if let Some(top) = stack.last_mut() {
                        top.is_hidden = val != 0;
                    }
                }
                "deleted" => {
                    if let Some(top) = stack.last_mut() {
                        top.is_deleted = param.unwrap_or(1) != 0;
                    }
                }
                // Setzt die Zeichenformatierung zurück.
                "plain" => {
                    if let Some(top) = stack.last_mut() {
                        top.is_hidden = false;
                        top.is_deleted = false;
                    }
                }
                // Rohdaten: Klammern und Rückstriche darin sind keine Steuerzeichen.
                "bin" => idx = skip_binary(idx, param),
                "uc" => {
                    let count = param.unwrap_or(1).max(0) as usize;
                    if let Some(top) = stack.last_mut() {
                        top.uc_count = count;
                    }
                }
                "u" => {
                    if let Some(code_val) = param {
                        sink.push_unit(&state, ctx, (code_val as i16) as u16);
                    }
                    // Ersatzdarstellung für Leser ohne Unicode überspringen.
                    idx = skip_fallback(input, idx, state.uc_count);
                }
                "par" => sink.paragraph(&mut ir),
                "pard" => sink.in_table = false,
                "intbl" => sink.in_table = true,
                "line" => {
                    sink.push_char(&state, ctx, '\n');
                }
                "tab" => {
                    sink.push_char(&state, ctx, '\t');
                }
                "trowd" => sink.in_table = true,
                "cell" => sink.cell(),
                "row" => sink.row(),
                _ => {}
            }
            continue;
        }

        // Standard Text Zeichen
        if b != b'\r' && b != b'\n' {
            let ch = sink.decode_byte(b, codepage);
            sink.push_char(&state, ctx, ch);
        }
        idx = idx.saturating_add(1);
    }

    if stack.len() > 1 {
        return Err(IngestError::Corrupt {
            format: Some(FormatId::Rtf),
            detail: "Datei endet in einer offenen Gruppe".into(),
        });
    }

    sink.in_table = false;
    sink.paragraph(&mut ir);
    sink.table(&mut ir);

    if sink.unknown_codepage {
        ir.warnings.push(ExtractWarning {
            code: WarningCode::EncodingGuessed,
            detail: format!("Codepage {codepage} nicht unterstützt, als Windows-1252 gelesen"),
        });
    }

    Ok(ir)
}

/// Gesammelter Text: laufender Absatz oder Zelle, fertige Zeilen und Titel.
#[derive(Default)]
struct RtfSink {
    text: String,
    title: String,
    author: String,
    unknown_codepage: bool,
    row: Vec<String>,
    rows: Vec<Vec<String>>,
    in_table: bool,
    /// Erste Hälfte eines UTF-16-Ersatzpaars aus `\u`.
    high_surrogate: Option<u16>,
}

impl RtfSink {
    fn push_char(&mut self, state: &RtfGroupState, ctx: &ExtractContext<'_>, ch: char) {
        if state.is_hidden && !ctx.policy.include_hidden {
            return;
        }
        if state.is_deleted && !ctx.policy.include_tracked_deletions {
            return;
        }
        // `\info` enthält Metadaten, keinen Dokumenttext.
        if state.is_title {
            self.title.push(ch);
        } else if state.is_author {
            self.author.push(ch);
        } else if !state.is_info {
            self.text.push(ch);
        }
    }

    /// Ein Byte in der Codepage des Dokuments. Mehrbyte- und DOS-Codepages kennt
    /// `encoding_rs` nicht byteweise; sie werden gemeldet.
    fn decode_byte(&mut self, byte: u8, codepage: u16) -> char {
        if byte.is_ascii() {
            return char::from(byte);
        }
        let encoding = match codepage {
            874 => encoding_rs::WINDOWS_874,
            1250 => encoding_rs::WINDOWS_1250,
            1251 => encoding_rs::WINDOWS_1251,
            1252 => encoding_rs::WINDOWS_1252,
            1253 => encoding_rs::WINDOWS_1253,
            1254 => encoding_rs::WINDOWS_1254,
            1255 => encoding_rs::WINDOWS_1255,
            1256 => encoding_rs::WINDOWS_1256,
            1257 => encoding_rs::WINDOWS_1257,
            1258 => encoding_rs::WINDOWS_1258,
            10000 => encoding_rs::MACINTOSH,
            _ => {
                self.unknown_codepage = true;
                encoding_rs::WINDOWS_1252
            }
        };
        let bytes = [byte];
        let (text, _) = encoding.decode_without_bom_handling(&bytes);
        text.chars().next().unwrap_or(char::REPLACEMENT_CHARACTER)
    }

    /// Eine UTF-16-Einheit; Ersatzpaare ergeben erst zusammen ein Zeichen.
    fn push_unit(&mut self, state: &RtfGroupState, ctx: &ExtractContext<'_>, unit: u16) {
        if (0xD800..0xDC00).contains(&unit) {
            self.high_surrogate = Some(unit);
            return;
        }
        let units = self.high_surrogate.take().into_iter().chain([unit]);
        for ch in char::decode_utf16(units) {
            self.push_char(state, ctx, ch.unwrap_or(char::REPLACEMENT_CHARACTER));
        }
    }

    /// Absatzende: innerhalb einer Zelle ein Zeilenumbruch, sonst ein Block.
    fn paragraph(&mut self, ir: &mut DocumentIr) {
        if self.in_table {
            self.text.push('\n');
            return;
        }
        if !self.text.trim().is_empty() {
            self.table(ir);
            let (clean, _) = sanitize_text(&self.text);
            ir.push(BlockKind::Paragraph { text: clean }, Locator::default());
        }
        self.text.clear();
    }

    fn cell(&mut self) {
        let (clean, _) = sanitize_text(&self.text);
        self.row.push(clean.trim().to_string());
        self.text.clear();
    }

    fn row(&mut self) {
        if !self.row.is_empty() {
            self.rows.push(std::mem::take(&mut self.row));
        }
    }

    /// Schließt eine offene Tabelle an ihrer Stelle im Dokument ab.
    fn table(&mut self, ir: &mut DocumentIr) {
        self.row();
        if self.rows.is_empty() {
            return;
        }
        ir.push(
            BlockKind::Table(Table {
                caption: None,
                header_rows: 1,
                rows: std::mem::take(&mut self.rows),
                origin: (0, 0),
            }),
            Locator::default(),
        );
    }
}

/// Überspringt `count` Zeichen der Ersatzdarstellung nach `\u`. `\'hh` und
/// Steuerwörter zählen je als ein Zeichen, Gruppengrenzen beenden das Überspringen.
fn skip_fallback(input: &[u8], mut idx: usize, count: usize) -> usize {
    for _ in 0..count {
        match input.get(idx) {
            None | Some(b'{' | b'}') => break,
            Some(b'\\') => {
                let next = input.get(idx.saturating_add(1));
                if next == Some(&b'\'') {
                    idx = idx.saturating_add(4);
                } else if next.is_some_and(u8::is_ascii_alphabetic) {
                    idx = idx.saturating_add(1);
                    while input.get(idx).is_some_and(u8::is_ascii_alphabetic) {
                        idx = idx.saturating_add(1);
                    }
                    while input
                        .get(idx)
                        .is_some_and(|b| b.is_ascii_digit() || *b == b'-')
                    {
                        idx = idx.saturating_add(1);
                    }
                    if input.get(idx) == Some(&b' ') {
                        idx = idx.saturating_add(1);
                    }
                } else {
                    idx = idx.saturating_add(2);
                }
            }
            Some(_) => idx = idx.saturating_add(1),
        }
    }
    idx
}

/// Stelle hinter den `param` Rohbytes eines `\bin`, die bei `idx` beginnen.
fn skip_binary(idx: usize, param: Option<i32>) -> usize {
    let length = param.map_or(0, |n| usize::try_from(n).unwrap_or(0));
    idx.saturating_add(length)
}

/// Nächste Stelle nach dem `\` bei `idx` in einer übersprungenen Gruppe: `\{` und `\}`
/// öffnen keine Gruppe, die Rohbytes von `\bin` zählen nicht.
fn skip_in_destination(input: &[u8], idx: usize) -> usize {
    let after = idx.saturating_add(1);
    let rest = input.get(after..).unwrap_or_default();
    let Some(digits) = rest.strip_prefix(b"bin") else {
        return idx.saturating_add(2);
    };
    let count = digits.iter().take_while(|b| b.is_ascii_digit()).count();
    let param = digits.get(..count).and_then(|d| {
        d.iter().try_fold(0_i32, |acc, b| {
            acc.checked_mul(10)?
                .checked_add(i32::from(b.saturating_sub(b'0')))
        })
    });
    let space = usize::from(digits.get(count) == Some(&b' '));
    skip_binary(after.saturating_add(3 + count + space), param)
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn test_rtf_basic_parsing() {
        let rtf_bytes = br#"{\rtf1\ansi{\fonttbl{\f0 Arial;}}{\info{\title Mein RTF Dokument}}\f0\fs24 Hallo \b Welt\b0!\par Neue Zeile.}"#;
        let limits = crate::limits::IngestLimits::default();
        let policy = crate::limits::ExtractPolicy::default();
        let budget = crate::extractor::ResourceBudget::new(limits.clone());
        let registry = crate::registry::ExtractorRegistry::new_empty();
        let ctx = ExtractContext {
            limits: &limits,
            policy: &policy,
            budget: &budget,
            registry: &registry,
            filename: Some("test.rtf"),
        };

        let ir = parse_rtf(rtf_bytes, &ctx).expect("RTF parsing failed");
        assert_eq!(ir.meta.title.as_deref(), Some("Mein RTF Dokument"));
        assert!(!ir.blocks.is_empty());
    }
}
