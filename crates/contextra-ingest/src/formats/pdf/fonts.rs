//! Fonts einer Seite, bevor `lopdf` sie liest (`B-618`).
//!
//! `lopdf` entpackt und parst **je Seite alle** `ToUnicode`-Ströme neu, ohne Gesamtgrenze, und
//! fällt bei einer unlesbaren Zuordnung still auf StandardEncoding zurück. Beides wird hier
//! vorab begrenzt beziehungsweise zum Fehler.

use std::collections::{BTreeMap, BTreeSet};

use super::{limit_exceeded, stream_end, PageError};

/// Font-Arbeit, die ein Dokument über alle Seiten auslösen darf.
const MAX_FONT_WORK_BYTES: usize = 256 << 20;
/// Grundaufwand je Font und Seite, auch ohne `ToUnicode`.
const FONT_BASE_COST: usize = 128;
/// Aufwand je Eintrag in `/Differences`.
const DIFFERENCE_COST: usize = 32;

/// Buchführung eines Dokuments. Die Caches halten die eigene Prüfung billig.
#[derive(Default)]
pub(super) struct FontAudit {
    work: usize,
    /// Entpackte Länge und Vollständigkeit je `ToUnicode`-Objekt.
    streams: BTreeMap<lopdf::ObjectId, (usize, bool)>,
    /// Je Font-Dictionary (Adresse im geladenen Dokument): Text unlesbar.
    unreadable: BTreeMap<usize, bool>,
}

impl FontAudit {
    /// Prüft die Fonts der Seite; `shown` sind die Namen, mit denen Text ausgegeben wird.
    pub(super) fn check_page(
        &mut self,
        doc: &lopdf::Document,
        fonts: &BTreeMap<Vec<u8>, &lopdf::Dictionary>,
        shown: &BTreeSet<Vec<u8>>,
        cap: usize,
    ) -> Result<(), PageError> {
        for (name, font) in fonts {
            let (length, complete) = self.load_to_unicode(doc, font, cap)?;
            let cost = FONT_BASE_COST
                .saturating_add(length)
                .saturating_add(differences(doc, font).saturating_mul(DIFFERENCE_COST));
            self.work = self.work.saturating_add(cost);
            if self.work > MAX_FONT_WORK_BYTES {
                return Err(PageError::Budget(limit_exceeded(MAX_FONT_WORK_BYTES)));
            }
            if !shown.contains(name) {
                continue;
            }
            if !complete {
                return Err(PageError::Lost(
                    "Zeichenzuordnung (ToUnicode) ist abgeschnitten",
                ));
            }
            if self.is_unreadable(doc, font, cap)? {
                return Err(PageError::Lost("Schrift ohne lesbare Zeichenzuordnung"));
            }
        }
        Ok(())
    }

    fn load_to_unicode(
        &mut self,
        doc: &lopdf::Document,
        font: &lopdf::Dictionary,
        cap: usize,
    ) -> Result<(usize, bool), PageError> {
        let Ok(entry) = font.get(b"ToUnicode") else {
            return Ok((0, true));
        };
        let Ok((id, lopdf::Object::Stream(stream))) = doc.dereference(entry) else {
            return Ok((0, true));
        };
        if let Some(known) = id.and_then(|id| self.streams.get(&id)) {
            return Ok(*known);
        }
        let state = match stream.get_plain_content_with_limit(cap) {
            Ok(plain) => (
                plain.len(),
                stream_end::is_complete(stream, cap).map_err(PageError::Pdf)?,
            ),
            Err(
                e @ lopdf::Error::Decompress(lopdf::DecompressError::MemoryLimitExceeded { .. }),
            ) => return Err(PageError::Pdf(e)),
            // Unlesbar: Ob das Text kostet, entscheidet die Kodierung, die übrig bleibt.
            Err(_) => (stream.content.len(), true),
        };
        if let Some(id) = id {
            self.streams.insert(id, state);
        }
        Ok(state)
    }

    /// Ein zusammengesetzter Font (`Type0`) mit Einbyte-Kodierung ist der stille Rückfall von
    /// `lopdf`: Seine Zwei-Byte-Codes ergäben Zeichensalat oder nichts.
    fn is_unreadable(
        &mut self,
        doc: &lopdf::Document,
        font: &lopdf::Dictionary,
        cap: usize,
    ) -> Result<bool, PageError> {
        let composite = font
            .get(b"Subtype")
            .and_then(lopdf::Object::as_name)
            .is_ok_and(|subtype| subtype == b"Type0");
        if !composite {
            return Ok(false);
        }
        let key = std::ptr::from_ref(font) as usize;
        if let Some(&known) = self.unreadable.get(&key) {
            return Ok(known);
        }
        let encoding = font
            .get_font_encoding_with_limit(doc, cap)
            .map_err(PageError::Pdf)?;
        let unreadable = matches!(encoding, lopdf::Encoding::OneByteEncoding(_));
        self.unreadable.insert(key, unreadable);
        Ok(unreadable)
    }
}

/// Zahl der Einträge in `/Encoding /Differences`.
fn differences(doc: &lopdf::Document, font: &lopdf::Dictionary) -> usize {
    font.get_deref(b"Encoding", doc)
        .and_then(lopdf::Object::as_dict)
        .and_then(|encoding| encoding.get_deref(b"Differences", doc))
        .and_then(lopdf::Object::as_array)
        .map_or(0, Vec::len)
}
