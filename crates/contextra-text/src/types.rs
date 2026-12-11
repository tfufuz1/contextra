//! Lokale Grundtypen für autarke Volltextsuche (Klasse A / SPEC §4.3).

use serde::{Deserialize, Serialize};

/// Standard 64-Bit Dokument-Identifikator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(transparent)]
pub struct DocId(pub u64);

impl DocId {
    /// Erzeugt eine neue `DocId`.
    #[inline]
    pub const fn new(id: u64) -> Self {
        Self(id)
    }

    /// Liefert den primitiven Identifikator.
    #[inline]
    pub const fn inner(self) -> u64 {
        self.0
    }

    /// Kompatibilitäts-Alias für `inner()`.
    #[inline]
    pub const fn as_u64(self) -> u64 {
        self.0
    }
}

impl From<u64> for DocId {
    #[inline]
    fn from(id: u64) -> Self {
        Self(id)
    }
}

#[cfg(feature = "types-compat")]
impl From<contextra_types::DocId> for DocId {
    #[inline]
    fn from(id: contextra_types::DocId) -> Self {
        Self(id.inner())
    }
}

#[cfg(feature = "types-compat")]
impl From<DocId> for contextra_types::DocId {
    #[inline]
    fn from(id: DocId) -> Self {
        contextra_types::DocId::new(id.inner())
    }
}

/// Ergebnisdokument mit Relevanz-Score für BM25-Suchen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextHit {
    /// Eindeutige ID des Dokuments.
    pub doc_id: DocId,
    /// Berechneter BM25-Relevanz-Score.
    pub score: f32,
}

#[cfg(feature = "types-compat")]
impl From<TextHit> for contextra_types::ScoredDocument {
    fn from(hit: TextHit) -> Self {
        Self {
            doc_id: hit.doc_id.into(),
            score: hit.score,
        }
    }
}

#[cfg(feature = "types-compat")]
impl From<contextra_types::ScoredDocument> for TextHit {
    fn from(doc: contextra_types::ScoredDocument) -> Self {
        Self {
            doc_id: doc.doc_id.into(),
            score: doc.score,
        }
    }
}

/// Maximale Anzahl von Suchtreffern pro Anfrage (SPEC §11.3).
pub const MAX_SEARCH_K: usize = 10_000;
