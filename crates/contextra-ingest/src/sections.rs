//! # Modul: sections
//!
//! **Zweck:** Zeichenbasierter Abschnitts-Chunker des Produktpfads (PS §6.3, `D-159`).
//!
//! **Regeln, in dieser Reihenfolge:**
//! 1. Überschriften der Ebenen 1 bis 3 und Seitenwechsel setzen harte Grenzen.
//! 2. Absätze werden bis [`TARGET_CHARS`] zusammengefasst; Überlänge wird an Satzgrenzen
//!    geteilt. Kein Abschnitt überschreitet [`MAX_CHARS`].
//!    Codeblöcke und Tabellen bleiben bis [`MAX_CHARS`] ungetrennt, darüber werden sie nur
//!    an Zeilengrenzen geteilt (allein eine überlange Zeile auch dazwischen).
//!    Jede E-Mail beginnt einen eigenen Abschnitt mit Absender, Empfängern, Datum und Betreff.
//! 3. Abschnitte unter [`MIN_CHARS`] werden mit dem Nachbarn im selben Überschriftenpfad
//!    zusammengelegt.
//!
//! Die Funktion ist total und deterministisch: Jede IR ergibt eine Abschnittsliste.

pub mod markdown_blocks;
pub mod sentence;

use self::markdown_blocks::{parse_markdown_blocks, ParsedBlockKind};
use self::sentence::split_sentences;
use crate::canonical::{render_message, sanitize_text};
use crate::format::FormatId;
use crate::ir::{BlockKind, Boundary, DocumentIr};

/// Zielgröße eines Abschnitts in Zeichen.
pub const TARGET_CHARS: usize = 1_000;
/// Harte Obergrenze eines Abschnitts in Zeichen.
pub const MAX_CHARS: usize = 2_000;
/// Darunter wird ein Abschnitt mit seinem Nachbarn zusammengelegt.
pub const MIN_CHARS: usize = 200;
/// Tiefste Überschriftenebene, die eine Grenze setzt.
const SPLIT_LEVEL: u8 = 3;
/// Längste Überschrift im Überschriftenpfad in Zeichen. Der Pfad wird in jeden
/// Abschnitt kopiert; die volle Zeile steht im Text.
const MAX_HEADING_CHARS: usize = 200;
// Jeder Abschnitt samt Überschriftenpfad passt auch im kleinsten Profil in einen Datensatz
// (`D-201`): höchstens vier Bytes je Zeichen. Eine Profilwahl ist deshalb nicht nötig.
const _: () = assert!(
    4 * (MAX_CHARS + SPLIT_LEVEL as usize * (MAX_HEADING_CHARS + 3))
        <= contextra_types::MAX_RECORD_BYTES_MICRO
);

/// Ein Abschnitt: Grundeinheit der Suche.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    /// Überschriften von außen nach innen.
    pub heading_path: Vec<String>,
    pub text: String,
    /// Seite, auf der der Abschnitt beginnt (nur seitenbasierte Formate).
    pub page: Option<u32>,
}

/// Zerlegt ein Dokument in Abschnitte.
pub fn sections(ir: &DocumentIr) -> Vec<Section> {
    let mut builder = Builder::default();
    for block in &ir.blocks {
        match &block.kind {
            BlockKind::Raw { text } if ir.format == FormatId::Markdown => builder.markdown(text),
            BlockKind::Heading { level, text } => builder.heading(*level, text),
            BlockKind::Boundary(Boundary::Page { number }) => {
                builder.flush();
                builder.page = Some(*number);
            }
            BlockKind::Paragraph { text }
            | BlockKind::ListItem { text, .. }
            | BlockKind::Quote { text }
            | BlockKind::Caption { text }
            | BlockKind::Note { text, .. }
            | BlockKind::Raw { text } => builder.paragraph(text),
            BlockKind::Code { text, .. } => builder.verbatim(text),
            BlockKind::Table(table) => {
                let rows: Vec<String> = table.rows.iter().map(|r| r.join(" | ")).collect();
                builder.verbatim(&rows.join("\n"));
            }
            BlockKind::Record { path, value } => builder.paragraph(&format!("{path}: {value}")),
            BlockKind::Message(header) => {
                builder.document_boundary();
                builder.paragraph(&render_message(header));
            }
            BlockKind::Boundary(_) => builder.flush(),
        }
    }
    builder.finish()
}

#[derive(Default)]
struct Builder {
    out: Vec<Section>,
    stack: Vec<(u8, String)>,
    page: Option<u32>,
    /// Noch nicht ausgegebene Überschriftenzeilen; sie stehen vor dem nächsten Absatz.
    headings: Vec<String>,
    current: String,
    current_chars: usize,
    /// Abschnitte davor gehören zu einer früheren Nachricht und nehmen nichts mehr auf.
    barrier: usize,
}

impl Builder {
    fn markdown(&mut self, text: &str) {
        for block in parse_markdown_blocks(text, 0) {
            match block.kind {
                ParsedBlockKind::Heading { level, text } => self.heading(level, &text),
                ParsedBlockKind::YamlFrontMatter | ParsedBlockKind::ThematicBreak => {}
                ParsedBlockKind::FencedCode { .. }
                | ParsedBlockKind::IndentedCode { .. }
                | ParsedBlockKind::Table { .. } => self.verbatim(&block.text),
                _ => self.paragraph(&block.text),
            }
        }
    }

    fn heading(&mut self, level: u8, title: &str) {
        let title = title.trim();
        let line = format!("{} {title}", "#".repeat(usize::from(level.clamp(1, 6))));
        if level > SPLIT_LEVEL {
            self.paragraph(&line);
            return;
        }
        self.flush();
        self.stack.retain(|(l, _)| *l < level);
        self.stack
            .push((level, title.chars().take(MAX_HEADING_CHARS).collect()));
        self.headings.push(line);
    }

    fn paragraph(&mut self, text: &str) {
        let (clean, _) = sanitize_text(text);
        let clean = clean.trim();
        if clean.is_empty() {
            return;
        }
        let mut unit = std::mem::take(&mut self.headings);
        unit.push(clean.to_string());
        self.prose(&unit.join("\n\n"));
    }

    /// Fließtext: passt er nicht in einen Abschnitt, wird er an Satzgrenzen geteilt.
    fn prose(&mut self, unit: &str) {
        if unit.chars().count() <= TARGET_CHARS {
            self.push(unit, "\n\n");
            return;
        }
        let mut sep = "\n\n";
        for sentence in split_sentences(unit, 0) {
            for piece in hard_split(&sentence.text) {
                self.push(piece, sep);
                sep = "";
            }
        }
    }

    /// Codeblock oder Tabelle: ungetrennt bis [`MAX_CHARS`], sonst an Zeilengrenzen.
    fn verbatim(&mut self, text: &str) {
        let (clean, _) = sanitize_text(text);
        let clean = clean.trim();
        if clean.is_empty() {
            return;
        }
        let lead = std::mem::take(&mut self.headings).join("\n\n");
        let unit = if lead.is_empty() {
            clean.to_string()
        } else {
            format!("{lead}\n\n{clean}")
        };
        let chars = unit.chars().count();
        if chars <= TARGET_CHARS {
            self.push(&unit, "\n\n");
            return;
        }
        self.emit();
        if chars <= MAX_CHARS {
            self.push(&unit, "\n\n");
        } else if clean.chars().count() <= MAX_CHARS {
            // Nur die Überschriften sprengen die Grenze: Sie stehen für sich.
            self.prose(&lead);
            self.emit();
            self.push(clean, "\n\n");
        } else {
            for line in unit.split('\n') {
                let mut sep = "\n";
                for piece in hard_split(line) {
                    self.push(piece, sep);
                    sep = "";
                }
            }
        }
    }

    /// Überschriften ohne folgenden Text bleiben durchsuchbar.
    fn pending_headings(&mut self) {
        let rest = std::mem::take(&mut self.headings).join("\n\n");
        if !rest.is_empty() {
            self.prose(&rest);
        }
    }

    /// Beginn einer neuen Nachricht: Nichts davor wird mit dem Folgenden zusammengelegt.
    fn document_boundary(&mut self) {
        self.pending_headings();
        self.emit();
        self.stack.clear();
        self.page = None;
        self.barrier = self.out.len();
    }

    /// Hängt ein Stück an den laufenden Abschnitt an oder beginnt einen neuen.
    fn push(&mut self, piece: &str, separator: &str) {
        let chars = piece.chars().count();
        if self.current_chars > 0 && self.current_chars + separator.len() + chars > TARGET_CHARS {
            self.emit();
        }
        if self.current_chars > 0 {
            self.current.push_str(separator);
            self.current_chars += separator.len();
        }
        self.current.push_str(piece);
        self.current_chars += chars;
    }

    fn emit(&mut self) {
        let text = std::mem::take(&mut self.current).trim().to_string();
        self.current_chars = 0;
        if text.is_empty() {
            return;
        }
        let heading_path: Vec<String> = self.stack.iter().map(|(_, t)| t.clone()).collect();
        let chars = text.chars().count();
        let mergeable = self.out.len() > self.barrier;
        if let Some(last) = self.out.last_mut().filter(|_| mergeable) {
            let last_chars = last.text.chars().count();
            if last.heading_path == heading_path
                && last.page == self.page
                && (chars < MIN_CHARS || last_chars < MIN_CHARS)
                && last_chars + 2 + chars <= MAX_CHARS
            {
                last.text.push_str("\n\n");
                last.text.push_str(&text);
                return;
            }
        }
        self.out.push(Section {
            heading_path,
            text,
            page: self.page,
        });
    }

    /// Schließt den laufenden Abschnitt an einer harten Grenze.
    fn flush(&mut self) {
        self.emit();
    }

    fn finish(mut self) -> Vec<Section> {
        self.pending_headings();
        self.emit();
        self.out
    }
}

/// Teilt ein Stück, das allein über [`TARGET_CHARS`] liegt, an Leerraum oder Zeichengrenzen.
fn hard_split(mut text: &str) -> Vec<&str> {
    let mut pieces = Vec::new();
    while let Some((limit, _)) = text.char_indices().nth(TARGET_CHARS) {
        let (head, _) = text.split_at(limit);
        let cut = head
            .rfind(char::is_whitespace)
            .filter(|&i| i > 0)
            .unwrap_or(limit);
        let (piece, rest) = text.split_at(cut);
        pieces.push(piece);
        text = rest;
    }
    pieces.push(text);
    pieces
}
