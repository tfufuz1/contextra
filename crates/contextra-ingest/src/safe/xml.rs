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
// ZWECK: Sicheres XML-Parsing mit Event-Budgetierung (SafeXmlReader) (P00B/P04).
// INVARIANTEN: Zero-Panic, ResourceBudget-Prüfung, XXE-Schutz.
// STAND: TS:2026-11-08T00:00:00Z

use crate::error::{IngestError, LimitKind};
use crate::extractor::ResourceBudget;
use quick_xml::escape::{resolve_xml_entity, unescape};
use quick_xml::events::{BytesRef, BytesStart, BytesText, Event};
use quick_xml::Reader;

/// Safe XML reader enforcing XML depth limits, event budget, and XXE protection.
pub struct SafeXmlReader<'a> {
    reader: Reader<&'a [u8]>,
    depth: u32,
    max_depth: u32,
    /// Ereignis, das beim Zusammenfassen von Text schon gelesen, aber noch nicht geliefert wurde.
    pending: Option<Event<'static>>,
    /// OOXML erlaubt UTF-16; ohne Dekodierer entstünde daraus still leerer oder falscher Text.
    utf16: bool,
}

impl<'a> SafeXmlReader<'a> {
    /// Creates a new `SafeXmlReader` from XML byte slice.
    pub fn new(bytes: &'a [u8], max_depth: u32) -> Self {
        let mut reader = Reader::from_reader(bytes);
        reader.config_mut().trim_text_start = false;
        reader.config_mut().trim_text_end = false;
        reader.config_mut().expand_empty_elements = true;

        Self {
            reader,
            depth: 0,
            max_depth,
            pending: None,
            utf16: bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]),
        }
    }

    /// Liefert das nächste XML-Ereignis. Aufeinanderfolgende Text-, CDATA- und Referenzereignisse
    /// kommen als **ein** `Event::Text` mit aufgelöstem Inhalt; Aufrufer lesen ihn mit `decode()`.
    pub fn next_event(&mut self, budget: &ResourceBudget) -> Result<Event<'static>, IngestError> {
        let mut event = match self.pending.take() {
            Some(event) => event,
            None => self.read_event(budget)?,
        };
        let mut text = String::new();
        let mut has_text = false;
        loop {
            match &event {
                Event::Text(t) => push_text(&mut text, t.as_ref())?,
                Event::CData(c) => push_text(&mut text, c.as_ref())?,
                Event::GeneralRef(r) => push_reference(&mut text, r),
                _ => break,
            }
            has_text = true;
            event = self.read_event(budget)?;
        }
        if has_text {
            self.pending = Some(event);
            return Ok(Event::Text(BytesText::from_escaped(text)));
        }
        Ok(event)
    }

    /// Reads one parser event while charging the resource budget and enforcing depth limits.
    fn read_event(&mut self, budget: &ResourceBudget) -> Result<Event<'static>, IngestError> {
        budget.charge_xml_events(1)?;
        if self.utf16 {
            return Err(corrupt("XML in UTF-16 wird nicht unterstützt".into()));
        }

        let mut buf = Vec::new();
        let event = self
            .reader
            .read_event_into(&mut buf)
            .map_err(|e| corrupt(format!("XML Parse-Fehler: {e}")))?;

        match &event {
            Event::Start(_) => {
                self.depth = self.depth.saturating_add(1);
                if self.depth > self.max_depth {
                    return Err(IngestError::LimitExceeded {
                        kind: LimitKind::XmlDepth,
                        limit: u64::from(self.max_depth),
                        observed: u64::from(self.depth),
                    });
                }
            }
            Event::End(_) => {
                self.depth = self.depth.saturating_sub(1);
            }
            // `quick-xml` meldet ein abgeschnittenes Dokument als reguläres Ende.
            Event::Eof if self.depth > 0 => {
                return Err(corrupt("XML endet vor dem schließenden Element".into()));
            }
            Event::DocType(dt) => {
                // Reject DTD external entity declarations or entity expansion (XXE protection)
                let dt_bytes: &[u8] = dt.as_ref();
                if dt_bytes
                    .windows(6)
                    .any(|w| w.eq_ignore_ascii_case(b"ENTITY"))
                    || dt_bytes
                        .windows(6)
                        .any(|w| w.eq_ignore_ascii_case(b"SYSTEM"))
                    || dt_bytes
                        .windows(6)
                        .any(|w| w.eq_ignore_ascii_case(b"PUBLIC"))
                {
                    return Err(IngestError::Corrupt {
                        format: None,
                        detail: "XXE-Sicherheitsverstoß: Externe DTDs/Entitäten sind verboten"
                            .into(),
                    });
                }
            }
            _ => {}
        }

        Ok(event.into_owned())
    }
}

fn corrupt(detail: String) -> IngestError {
    IngestError::Corrupt {
        format: None,
        detail,
    }
}

/// Wert des Attributs mit dem lokalen Namen `name`, Zeichenreferenzen aufgelöst. Eine
/// unbekannte Referenz bleibt wörtlich stehen.
pub(crate) fn attribute(element: &BytesStart<'_>, name: &[u8]) -> Option<String> {
    let attr = element
        .attributes()
        .flatten()
        .find(|attr| attr.key.local_name().as_ref() == name)?;
    let Ok(raw) = std::str::from_utf8(&attr.value) else {
        return None;
    };
    Some(match unescape(raw) {
        Ok(value) => value.into_owned(),
        Err(_) => raw.to_string(),
    })
}

fn push_text(out: &mut String, text: &[u8]) -> Result<(), IngestError> {
    let text =
        std::str::from_utf8(text).map_err(|e| corrupt(format!("XML-Text ist kein UTF-8: {e}")))?;
    out.push_str(text);
    Ok(())
}

/// Löst Zeichenreferenzen und die vordefinierten XML-Entitäten auf. Unbekanntes bleibt
/// wörtlich als `&name;` stehen, damit nichts still verloren geht (keine Entity-Expansion).
fn push_reference(out: &mut String, reference: &BytesRef<'_>) {
    if let Ok(Some(c)) = reference.resolve_char_ref() {
        out.push(c);
        return;
    }
    let name = String::from_utf8_lossy(reference.as_ref());
    match resolve_xml_entity(&name) {
        Some(value) => out.push_str(value),
        None => {
            out.push('&');
            out.push_str(&name);
            out.push(';');
        }
    }
}
