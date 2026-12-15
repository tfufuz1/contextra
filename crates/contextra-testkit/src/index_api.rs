//! # Synchrone Prüf-Schnittstellen für Index-Doubles (`index_api`)
//!
//! Die async-Ports `TextIndex`/`VectorIndex` in `contextra-ports` haben keinen
//! Produktionsaufrufer mehr (`B-11`, `D-178`). Die Referenz-Doubles und die
//! Konformitätssuiten des Testkits hängen deshalb nicht mehr an ihnen, sondern an
//! diesen beiden kleinen, rein synchronen Traits. Die Prüfstärke bleibt gleich:
//! dieselben Operationen (Staging über `TxId`, Commit, Rollback, Suche), nur ohne `async`.
//!
//! ## Ring & Architektur-Einordnung
//! - **Ring:** Werkzeug / Tooling (kein `tokio`, kein `.await`).

use contextra_ports::{TextIndexStats, VectorIndexStats};
use contextra_types::{DocId, Result, ScoredDocument, TxId};

// ANCHOR[contextra-testkit:INDEX-API-TEXT-001]
/// Synchroner Prüfvertrag für Volltextindizes mit transaktionalem Staging.
pub trait TextIndexUnderTest {
    /// Stellt das Einfügen von `text` für `id` in Transaktion `tx` bereit.
    ///
    /// # Errors
    /// Liefert `ContextraError` bei ungültigen Eingaben oder Speicherfehlern.
    fn insert(&self, tx: TxId, id: DocId, text: &str) -> Result<()>;
    /// Stellt das Löschen von `id` in Transaktion `tx` bereit.
    ///
    /// # Errors
    /// Liefert `ContextraError` bei Transaktions- oder Speicherfehlern.
    fn delete(&self, tx: TxId, id: DocId) -> Result<()>;
    /// Bestätigt alle gestageten Operationen von `tx`.
    ///
    /// # Errors
    /// Liefert `ContextraError`, wenn der Commit nicht dauerhaft wurde.
    fn commit(&self, tx: TxId) -> Result<()>;
    /// Verwirft alle gestageten Operationen von `tx`.
    ///
    /// # Errors
    /// Liefert `ContextraError` bei Transaktionsverwaltungsfehlern.
    fn rollback(&self, tx: TxId) -> Result<()>;
    /// Verwirft alle offenen Staging-Puffer.
    ///
    /// # Errors
    /// Liefert `ContextraError` bei Transaktionsverwaltungsfehlern.
    fn rollback_to_tx(&self, tx_id: TxId) -> Result<()>;
    /// Liefert die ID der letzten bestätigten Transaktion.
    ///
    /// # Errors
    /// Liefert `ContextraError` bei Lesefehlern.
    fn last_tx_id(&self) -> Result<TxId>;
    /// Liefert bis zu `k` beste Treffer für `query`.
    ///
    /// # Errors
    /// Liefert `ContextraError` bei ungültigen Parametern.
    fn search(&self, query: &str, k: usize) -> Result<Vec<ScoredDocument>>;
    /// Anzahl bestätigter Dokumente.
    fn len(&self) -> usize;
    /// `true`, wenn kein bestätigtes Dokument existiert.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// Statistik über den Index.
    ///
    /// # Errors
    /// Liefert `ContextraError` bei Lesefehlern.
    fn stats(&self) -> Result<TextIndexStats>;
}

// ANCHOR[contextra-testkit:INDEX-API-VECTOR-001]
/// Synchroner Prüfvertrag für Vektorindizes mit transaktionalem Staging.
pub trait VectorIndexUnderTest {
    /// Stellt das Einfügen von `embedding` für `id` in Transaktion `tx` bereit.
    ///
    /// # Errors
    /// Liefert `ContextraError` bei falscher Dimension oder nicht-endlichen Werten.
    fn insert(&self, tx: TxId, id: DocId, embedding: &[f32]) -> Result<()>;
    /// Stellt das Löschen von `id` in Transaktion `tx` bereit.
    ///
    /// # Errors
    /// Liefert `ContextraError` bei Transaktions- oder Speicherfehlern.
    fn delete(&self, tx: TxId, id: DocId) -> Result<()>;
    /// Bestätigt alle gestageten Operationen von `tx`.
    ///
    /// # Errors
    /// Liefert `ContextraError`, wenn der Commit nicht dauerhaft wurde.
    fn commit(&self, tx: TxId) -> Result<()>;
    /// Verwirft alle gestageten Operationen von `tx`.
    ///
    /// # Errors
    /// Liefert `ContextraError` bei Transaktionsverwaltungsfehlern.
    fn rollback(&self, tx: TxId) -> Result<()>;
    /// Verwirft alle offenen Staging-Puffer.
    ///
    /// # Errors
    /// Liefert `ContextraError` bei Transaktionsverwaltungsfehlern.
    fn rollback_to_tx(&self, tx_id: TxId) -> Result<()>;
    /// Liefert die ID der letzten bestätigten Transaktion.
    ///
    /// # Errors
    /// Liefert `ContextraError` bei Lesefehlern.
    fn last_tx_id(&self) -> Result<TxId>;
    /// Liefert alle bestätigten Dokument-IDs.
    ///
    /// # Errors
    /// Liefert `ContextraError` bei Lesefehlern.
    fn all_doc_ids(&self) -> Result<Vec<DocId>>;
    /// Liefert die `k` nächsten Nachbarn zu `query`.
    ///
    /// # Errors
    /// Liefert `ContextraError` bei falscher Dimension oder nicht-endlichen Werten.
    fn search(&self, query: &[f32], k: usize) -> Result<Vec<ScoredDocument>>;
    /// Anzahl bestätigter Vektoren.
    fn len(&self) -> usize;
    /// `true`, wenn kein bestätigter Vektor existiert.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// Statistik über den Index.
    ///
    /// # Errors
    /// Liefert `ContextraError` bei Lesefehlern.
    fn stats(&self) -> Result<VectorIndexStats>;
}
