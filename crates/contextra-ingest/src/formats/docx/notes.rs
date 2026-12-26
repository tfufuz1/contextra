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
// ZWECK: Parsing von Fußnoten, Endnoten, Kommentaren, Kopf- & Fußzeilen (WP-ING-04).
// INVARIANTEN: Zero-Panic, Policy-Prüfung vor Extraktion von Kommentaren/Kopfzeilen, kein unsafe.
// STAND: TS:2026-10-31T00:00:00Z

use crate::error::IngestError;
use crate::extractor::{ExtractContext, ResourceBudget};
use crate::formats::docx::runs::{Fate, RunFilter};
use crate::ir::NoteKind;
use crate::limits::ExtractPolicy;
use crate::safe::xml::{attribute, SafeXmlReader};
use quick_xml::events::{BytesStart, BytesText, Event};

/// Extrahierte Notiz aus Fußnoten, Endnoten, Kommentaren, Kopf-/Fußzeilen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractedNote {
    pub kind: NoteKind,
    pub text: String,
}

/// Sammelt den Text eines Teils und meldet, ob Ausgeblendetes ausgelassen wurde.
#[derive(Debug, Default)]
struct NoteText {
    runs: RunFilter,
    text: String,
    hidden_skipped: bool,
}

impl NoteText {
    fn start(&mut self, element: &BytesStart<'_>, policy: &ExtractPolicy) {
        if !self.runs.start(element) || !self.runs.in_run() {
            return;
        }
        let mark = match element.local_name().as_ref() {
            b"br" => '\n',
            b"tab" => '\t',
            b"noBreakHyphen" => '-',
            _ => return,
        };
        if self.runs.mark(policy) == Fate::Keep {
            self.text.push(mark);
        }
    }

    fn push(&mut self, text: &BytesText<'_>, policy: &ExtractPolicy) {
        match self.runs.text(policy) {
            Fate::Keep => {
                if let Ok(text) = text.decode() {
                    self.text.push_str(&text);
                }
            }
            Fate::Hidden => self.hidden_skipped = true,
            Fate::Drop => {}
        }
    }

    fn end(&mut self, name: &[u8]) {
        if self.runs.end(name) && name == b"p" {
            self.text.push('\n');
        }
    }
}

/// Parst eine Footnotes- oder Endnotes-XML-Datei mit der Standard-Richtlinie.
pub fn parse_footnotes_or_endnotes(
    bytes: &[u8],
    is_endnote: bool,
    max_xml_depth: u32,
    budget: &ResourceBudget,
) -> Result<Vec<ExtractedNote>, IngestError> {
    let (note_tag, kind) = note_tag(is_endnote);
    let policy = ExtractPolicy::default();
    collect(
        bytes,
        Some(note_tag),
        kind,
        max_xml_depth,
        budget,
        &policy,
        &mut false,
    )
}

pub(super) fn note_tag(is_endnote: bool) -> (&'static [u8], NoteKind) {
    if is_endnote {
        (b"endnote", NoteKind::Endnote)
    } else {
        (b"footnote", NoteKind::Footnote)
    }
}

/// Je Element `tag` eine Notiz, ohne `tag` der ganze Teil als eine. Trennlinien-Notizen von
/// Word entfallen.
pub(super) fn collect(
    bytes: &[u8],
    tag: Option<&[u8]>,
    kind: NoteKind,
    max_xml_depth: u32,
    budget: &ResourceBudget,
    policy: &ExtractPolicy,
    hidden_skipped: &mut bool,
) -> Result<Vec<ExtractedNote>, IngestError> {
    let mut reader = SafeXmlReader::new(bytes, max_xml_depth);
    let mut notes = Vec::new();
    let mut note = NoteText::default();
    let mut current_type: Option<String> = None;
    let mut in_note = tag.is_none();

    loop {
        match reader.next_event(budget)? {
            Event::Start(ref e) | Event::Empty(ref e) => {
                if tag == Some(e.local_name().as_ref()) {
                    in_note = true;
                    note.text.clear();
                    current_type = attribute(e, b"type");
                }
                note.start(e, policy);
            }
            Event::Text(ref e) => {
                if in_note {
                    note.push(e, policy);
                }
            }
            Event::End(ref e) => {
                let local_name = e.local_name();
                note.end(local_name.as_ref());
                if tag == Some(local_name.as_ref()) {
                    in_note = false;
                    let is_sep = current_type
                        .as_deref()
                        .is_some_and(|t| t == "separator" || t == "continuationSeparator");
                    if !is_sep {
                        push_note(&mut notes, kind, &note.text);
                    }
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }

    if tag.is_none() {
        push_note(&mut notes, kind, &note.text);
    }
    *hidden_skipped |= note.hidden_skipped;
    Ok(notes)
}

fn push_note(notes: &mut Vec<ExtractedNote>, kind: NoteKind, text: &str) {
    let text = text.trim();
    if !text.is_empty() {
        notes.push(ExtractedNote {
            kind,
            text: text.to_string(),
        });
    }
}

/// Parst word/comments.xml wenn `policy.include_comments` true ist.
pub fn parse_comments(
    bytes: &[u8],
    ctx: &ExtractContext<'_>,
) -> Result<Vec<ExtractedNote>, IngestError> {
    if !ctx.policy.include_comments {
        return Ok(Vec::new());
    }
    collect(
        bytes,
        Some(b"comment"),
        NoteKind::Comment,
        ctx.limits.max_xml_depth,
        ctx.budget,
        ctx.policy,
        &mut false,
    )
}

/// Parst eine Header/Footer-XML-Datei wenn `policy.include_headers_footers` true ist.
pub fn parse_header_footer(
    bytes: &[u8],
    is_footer: bool,
    ctx: &ExtractContext<'_>,
) -> Result<Option<ExtractedNote>, IngestError> {
    if !ctx.policy.include_headers_footers {
        return Ok(None);
    }
    let kind = if is_footer {
        NoteKind::Footer
    } else {
        NoteKind::Header
    };
    let notes = collect(
        bytes,
        None,
        kind,
        ctx.limits.max_xml_depth,
        ctx.budget,
        ctx.policy,
        &mut false,
    )?;
    Ok(notes.into_iter().next())
}
