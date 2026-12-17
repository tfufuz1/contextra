//! Einheitliches Backend-Interface für `contextra` und `sqlite`.

pub mod contextra_backend;
pub mod sqlite_backend;

use std::path::Path;

use contextra_types::ContextraError;

/// Auswahl des zu messenden Backends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendKind {
    /// Backend A: `contextra` über die öffentliche Fassade.
    Contextra,
    /// Backend B: `rusqlite` (bundled, FTS5, WAL, synchronous=FULL).
    Sqlite,
}

impl BackendKind {
    /// Kurzer Bezeichner für CLI und `results.json`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Contextra => "contextra",
            Self::Sqlite => "sqlite",
        }
    }

    /// Parst `contextra` oder `sqlite`.
    pub fn parse(s: &str) -> Result<Self, ContextraError> {
        match s {
            "contextra" => Ok(Self::Contextra),
            "sqlite" => Ok(Self::Sqlite),
            other => Err(ContextraError::InvalidInput(
                format!("unbekanntes Backend: {other}").into(),
            )),
        }
    }
}

/// Ein einzelner einzufügender Abschnitt.
#[derive(Debug, Clone)]
pub struct ChunkInput {
    /// Text des Abschnitts (~1,3 KB im Korpus).
    pub text: String,
    /// Optionaler Einbettungsvektor fester Dimension.
    pub vector: Option<Vec<f32>>,
}

/// Suchtreffer eines Backends.
#[derive(Debug, Clone, PartialEq)]
pub struct SearchHit {
    /// Dokument-Schlüssel.
    pub doc_key: String,
    /// Abschnitt-Index innerhalb des Dokuments.
    pub chunk_index: u32,
    /// Relevanzwert (größer = besser).
    pub score: f64,
}

/// Gemeinsame Schnittstelle beider Speicher-Backends.
pub trait Backend: Send {
    /// Öffnet oder erstellt eine Datenbank im Verzeichnis `dir`.
    fn open(dir: &Path, dim: u32) -> Result<Self, ContextraError>
    where
        Self: Sized;

    /// Fügt ein Dokument mit seinen Abschnitten dauerhaft ein (oder ersetzt es).
    /// `&self`: Schreiben und Suchen müssen gleichzeitig laufen können.
    fn insert_doc(&self, doc_key: &str, chunks: &[ChunkInput]) -> Result<(), ContextraError>;

    /// Sucht nach Text und/oder Vektor und liefert bis zu `k` Treffer.
    fn search(
        &self,
        text: Option<&str>,
        vector: Option<&[f32]>,
        k: usize,
    ) -> Result<Vec<SearchHit>, ContextraError>;

    /// Löscht ein Dokument dauerhaft.
    fn delete_doc(&mut self, doc_key: &str) -> Result<(), ContextraError>;

    /// Schließt das Backend sauber.
    fn close(self) -> Result<(), ContextraError>;

    /// Betriebsprüfung (`doctor`-Äquivalent) nach dem Öffnen.
    fn doctor_check(&self) -> Result<String, ContextraError> {
        Ok("ok".to_string())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
mod tests {
    use super::contextra_backend::ContextraBackend;
    use super::sqlite_backend::SqliteBackend;
    use super::*;

    /// Nach SIGKILL zwischen Commit und `ACK` wiederholt der Crash-Writer dieselbe Sequenz.
    fn wiederholung<B: Backend>() {
        let dir = tempfile::tempdir().unwrap();
        let chunk = [ChunkInput {
            text: "Wiederholter Schreibvorgang".to_string(),
            vector: Some(vec![1.0, 0.0, 0.0, 0.0]),
        }];
        let be = B::open(dir.path(), 4).unwrap();
        be.insert_doc("doc-1", &chunk).unwrap();
        be.close().unwrap();
        let be = B::open(dir.path(), 4).unwrap();
        be.insert_doc("doc-1", &chunk).unwrap();
        be.close().unwrap();
    }

    #[test]
    fn contextra_insert_ist_idempotent() {
        wiederholung::<ContextraBackend>();
    }

    #[test]
    fn sqlite_insert_ist_idempotent() {
        wiederholung::<SqliteBackend>();
    }

    fn roundtrip<B: Backend>() {
        let dir = tempfile::tempdir().unwrap();
        {
            let be = B::open(dir.path(), 4).unwrap();
            be.insert_doc(
                "doc-1",
                &[ChunkInput {
                    text: "Die Wärmepumpenförderung gilt für Bestandsgebäude.".to_string(),
                    vector: Some(vec![1.0, 0.0, 0.0, 0.0]),
                }],
            )
            .unwrap();
            be.insert_doc(
                "doc-2",
                &[ChunkInput {
                    text: "Die Straßenverkehrsordnung regelt den Radverkehr.".to_string(),
                    vector: Some(vec![0.0, 1.0, 0.0, 0.0]),
                }],
            )
            .unwrap();

            // Suche mit Schreibvariante + Kompositum-Zerlegung
            let hits = be
                .search(Some("Waerme Pumpen Foerderung"), None, 5)
                .unwrap();
            assert!(!hits.is_empty(), "erwartet Treffer fuer Paraphrase");
            assert_eq!(hits[0].doc_key, "doc-1");

            // Vektorsuche
            let vhits = be.search(None, Some(&[0.0, 1.0, 0.0, 0.0]), 5).unwrap();
            assert!(!vhits.is_empty());
            assert_eq!(vhits[0].doc_key, "doc-2");

            be.close().unwrap();
        }

        // Wiederöffnen und löschen
        let mut be = B::open(dir.path(), 4).unwrap();
        be.delete_doc("doc-1").unwrap();
        let after = be
            .search(Some("Waerme Pumpen Foerderung"), None, 5)
            .unwrap();
        assert!(
            after.iter().all(|h| h.doc_key != "doc-1"),
            "geloeschtes Dokument darf nicht mehr erscheinen: {after:?}"
        );
        be.close().unwrap();
    }

    #[test]
    fn contextra_backend_roundtrip() {
        roundtrip::<ContextraBackend>();
    }

    #[test]
    fn sqlite_backend_roundtrip() {
        roundtrip::<SqliteBackend>();
    }
}
