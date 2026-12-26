//! # In-Memory-Speicher-Engine für schnelle Tests (`in_memory_store`)
//!
//! Dieses Modul stellt mit [`InMemoryStorageEngine`] eine rein speicherbasierte Implementierung
//! des [`contextra_ports::StorageEngine`]-Ports bereit.
//!
//! ## Ring & Architektur-Einordnung
//! - **Ring:** Werkzeug / Tooling
//! - **Port:** Implementiert [`contextra_ports::StorageEngine`].
//! - **Keine Platten-I/O:** Führt keinerlei Dateisystemzugriffe oder `fsync`-Befehle aus.
//! - **Transaktionales Staging:** Unterstützt Transaktionen (`TxId`), `put`, `delete`,
//!   `commit` und `rollback` vollständig im Arbeitsspeicher.
//! - **MVCC-Unterstützung:** Speichert Sequenznummern pro Schlüsselwert-Paar, um
//!   zeitschnittbasierte Leseoperationen ([`contextra_ports::StorageEngine::get_at_seq`],
//!   [`contextra_ports::StorageEngine::scan_prefix_at`]) zu bedienen.
//!
//! ## Treue zum echten Store
//! - Jede Version bleibt erhalten: Snapshots sehen den Stand ihrer Sequenznummer.
//! - Leere Schlüssel werden abgewiesen.
//! - `put_if_absent` achtet auf vorgemerkte Einträge aller Transaktionen.
//! - `rollback_to_tx` kann Bestätigtes nicht zurücknehmen und sagt das als Fehler.
//!
//! ## Nebenläufigkeit & Thread-Sicherheit
//! - Hauptdaten (`data`) und Staging-Bereich (`staged`) sind jeweils in [`parking_lot::RwLock`] gekapselt.
//! - Die Sequenznummer (`seq`) wird über ein [`std::sync::atomic::AtomicU64`] mit `SeqCst`-Ordnung verwaltet.
//! - Mehrere Transaktionen können parallel stagen; beim Commit wird eine neue Sequenznummer
//!   vergeben und die Daten atomar in den Hauptspeicher überführt.

// FILE-CONTEXT
// STAND: 2026-09-19T20:12:00Z (SESSION: 01c5be8b)
// ZWECK: In-Memory StorageEngine implementation for fast, lightweight testing.
// INVARIANTEN: Zero disk I/O, transactional staging & commit/rollback, zero unsafe.

use bytes::Bytes;
use parking_lot::RwLock;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use contextra_ports::{BoxFuture, StorageEngine, StorageStats};
use contextra_types::{ContextraError, Result, TxId};
use std::ops::Bound;

// ANCHOR[contextra-testkit:STAGED-OP-ENUM-001]
/// Repräsentiert eine unbestätigte Operation innerhalb einer Transaktion.
#[derive(Debug, Clone)]
enum StagedOp {
    /// Einfügen oder Aktualisieren eines Wertes.
    Put(Vec<u8>),
    /// Löschmarkierung für einen Schlüssel.
    Delete,
}

/// Versionen eines Schlüssels, aufsteigend nach Sequenznummer; `None` = gelöscht.
type History = Vec<(u64, Option<Vec<u8>>)>;
/// Typalias für den bestätigten Datenbestand: Schlüssel -> Versionen.
type StoreDataMap = BTreeMap<Vec<u8>, History>;
/// Typalias für unbestätigte Transaktionen: Transaktions-ID -> (Schlüssel -> Operation).
type StagedTxMap = BTreeMap<TxId, BTreeMap<Vec<u8>, StagedOp>>;

// ANCHOR[contextra-testkit:IN-MEM-STORE-STRUCT-001]
/// Thread-sichere In-Memory-Implementierung von `StorageEngine` für Tests.
///
/// **Zweck:** Ermöglicht Unit- und Integrationstests von Engines und Abfrageschichten,
/// ohne Festplatten-I/O oder temporäre Verzeichnisse anlegen zu müssen.
///
/// **Transaktionsablauf:**
/// 1. `put` oder `delete` schreibt Operationen in die Staging-Tabelle `staged[tx_id]`.
/// 2. Vor dem Commit sind diese Änderungen für `get` oder Scans unsichtbar.
/// 3. `commit(tx_id)` entnimmt die Operationen aus dem Staging, vergibt eine neue Sequenznummer
///    und schreibt sie in die globale `data`-Map.
/// 4. `rollback(tx_id)` verwirft die Änderungen aus `staged` ersatzlos.
#[derive(Debug, Clone)]
pub struct InMemoryStorageEngine {
    /// Bestätigter globaler Datenbestand.
    data: Arc<RwLock<StoreDataMap>>,
    /// Unbestätigte Staging-Puffer nach Transaktions-ID geordnet.
    staged: Arc<RwLock<StagedTxMap>>,
    /// Globaler Sequenznummern-Zähler.
    seq: Arc<AtomicU64>,
    /// ID der zuletzt erfolgreich bestätigten Transaktion.
    last_tx: Arc<RwLock<TxId>>,
}

impl Default for InMemoryStorageEngine {
    fn default() -> Self {
        Self {
            data: Arc::new(RwLock::new(BTreeMap::new())),
            staged: Arc::new(RwLock::new(BTreeMap::new())),
            seq: Arc::new(AtomicU64::new(0)),
            last_tx: Arc::new(RwLock::new(TxId::new(0))),
        }
    }
}

impl InMemoryStorageEngine {
    // ANCHOR[contextra-testkit:IN-MEM-STORE-NEW-001]
    /// Erstellt eine neue, leere In-Memory-Speicher-Engine.
    pub fn new() -> Self {
        Self::default()
    }
}

/// Jüngste Version mit Sequenz `<= seq`, sofern sie kein Löschmarker ist.
fn visible(history: &[(u64, Option<Vec<u8>>)], seq: u64) -> Option<&[u8]> {
    history
        .iter()
        .rev()
        .find(|(version, _)| *version <= seq)
        .and_then(|(_, value)| value.as_deref())
}

fn check_key(key: &[u8]) -> Result<()> {
    if key.is_empty() {
        return Err(ContextraError::invalid_input("Key cannot be empty"));
    }
    Ok(())
}

fn owned(bound: Bound<&[u8]>) -> Bound<Vec<u8>> {
    match bound {
        Bound::Included(b) => Bound::Included(b.to_vec()),
        Bound::Excluded(b) => Bound::Excluded(b.to_vec()),
        Bound::Unbounded => Bound::Unbounded,
    }
}

/// Grenzen, bei denen `BTreeMap::range` abbräche oder nichts liefern kann.
fn is_empty_range(start: Bound<&[u8]>, end: Bound<&[u8]>) -> bool {
    match (start, end) {
        (Bound::Included(s), Bound::Included(e)) => s > e,
        (Bound::Included(s) | Bound::Excluded(s), Bound::Included(e) | Bound::Excluded(e)) => {
            s >= e
        }
        _ => false,
    }
}

impl InMemoryStorageEngine {
    fn read_at_seq(&self, key: &[u8], seq: u64) -> Option<Bytes> {
        self.data
            .read()
            .get(key)
            .and_then(|h| visible(h, seq))
            .map(Bytes::copy_from_slice)
    }

    fn prefix_at_seq(&self, prefix: &[u8], seq: u64) -> Vec<(Bytes, Bytes)> {
        self.data
            .read()
            .range(prefix.to_vec()..)
            .take_while(|(key, _)| key.starts_with(prefix))
            .filter_map(|(key, h)| {
                visible(h, seq)
                    .map(|value| (Bytes::copy_from_slice(key), Bytes::copy_from_slice(value)))
            })
            .collect()
    }

    fn stage(&self, tx_id: TxId, key: &[u8], op: StagedOp) -> Result<()> {
        check_key(key)?;
        self.staged
            .write()
            .entry(tx_id)
            .or_default()
            .insert(key.to_vec(), op);
        Ok(())
    }
}

// ANCHOR[contextra-testkit:IN-MEM-STORE-TRAIT-IMPL-001]
impl StorageEngine for InMemoryStorageEngine {
    /// Liest den aktuellsten bestätigten Wert eines Schlüssels aus.
    fn get<'a>(&'a self, key: &'a [u8]) -> BoxFuture<'a, Result<Option<Bytes>>> {
        Box::pin(async move { Ok(self.read_at_seq(key, u64::MAX)) })
    }

    /// Liest den Wert, der zum Stand `seq` sichtbar war.
    fn get_at_seq<'a>(&'a self, key: &'a [u8], seq: u64) -> BoxFuture<'a, Result<Option<Bytes>>> {
        Box::pin(async move { Ok(self.read_at_seq(key, seq)) })
    }

    /// Trägt eine `Put`-Operation in den Staging-Puffer der Transaktion `tx_id` ein.
    fn put<'a>(&'a self, tx_id: TxId, key: &'a [u8], value: &'a [u8]) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { self.stage(tx_id, key, StagedOp::Put(value.to_vec())) })
    }

    /// Fügt nur ein, wenn kein bestätigter Wert existiert und der jüngste vorgemerkte Zugriff
    /// (höchste `TxId`) kein Einfügen ist.
    ///
    /// Gibt `true` zurück, wenn der Eintrag vorgemerkt wurde.
    fn put_if_absent<'a>(
        &'a self,
        tx_id: TxId,
        key: &'a [u8],
        value: &'a [u8],
    ) -> BoxFuture<'a, Result<bool>> {
        Box::pin(async move {
            check_key(key)?;
            // Sperrreihenfolge wie in `commit`: erst `staged`, dann `data`.
            let mut staged = self.staged.write();
            let claimed = staged
                .values()
                .rev()
                .find_map(|ops| ops.get(key))
                .is_some_and(|op| matches!(op, StagedOp::Put(_)));
            if claimed || self.read_at_seq(key, u64::MAX).is_some() {
                return Ok(false);
            }
            staged
                .entry(tx_id)
                .or_default()
                .insert(key.to_vec(), StagedOp::Put(value.to_vec()));
            Ok(true)
        })
    }

    /// Trägt eine `Delete`-Operation (Löschmarker) in den Staging-Puffer der Transaktion ein.
    fn delete<'a>(&'a self, tx_id: TxId, key: &'a [u8]) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { self.stage(tx_id, key, StagedOp::Delete) })
    }

    /// Bestätigt alle Änderungen einer Transaktion und macht sie global sichtbar.
    ///
    /// Sequenznummer und Daten ändern sich unter derselben Sperre, damit kein Leser eine
    /// Sequenz sieht, deren Daten noch fehlen.
    fn commit<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            let mut staged = self.staged.write();
            let Some(ops) = staged.remove(&tx_id) else {
                return Ok(());
            };
            let mut data = self.data.write();
            let new_seq = self.seq.load(Ordering::SeqCst) + 1;
            for (key, op) in ops {
                match op {
                    StagedOp::Put(val) => data.entry(key).or_default().push((new_seq, Some(val))),
                    StagedOp::Delete => {
                        if let Some(history) = data.get_mut(&key) {
                            history.push((new_seq, None));
                        }
                    }
                }
            }
            self.seq.store(new_seq, Ordering::SeqCst);
            *self.last_tx.write() = tx_id;
            Ok(())
        })
    }

    /// Verwirft alle unbestätigten Operationen einer Transaktion.
    fn rollback<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            let mut staged = self.staged.write();
            staged.remove(&tx_id);
            Ok(())
        })
    }

    /// Wie der Store (Append-only-WAL): Erfolg nur, wenn nichts zurückzunehmen ist.
    fn rollback_to_tx<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            let current = self.seq.load(Ordering::SeqCst);
            if tx_id.inner() >= current {
                return Ok(());
            }
            Err(ContextraError::Transaction(
                format!(
                    "rollback_to_tx({tx_id}) below current CommitSeq({current}) is unsupported"
                )
                .into(),
            ))
        })
    }

    /// Flush-Operation: Im reinen In-Memory-Speicher eine No-Op.
    fn flush<'a>(&'a self) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { Ok(()) })
    }

    /// Berechnet In-Memory-Speicherstatistiken (Gesamtgröße aller Schlüssel und Werte).
    fn stats<'a>(&'a self) -> BoxFuture<'a, Result<StorageStats>> {
        Box::pin(async move {
            let data = self.data.read();
            let total_size: usize = data
                .iter()
                .filter_map(|(k, h)| visible(h, u64::MAX).map(|v| k.len() + v.len()))
                .sum();
            Ok(StorageStats {
                num_segments: 1,
                total_size_bytes: total_size as u64,
                memtable_size_bytes: total_size as u64,
            })
        })
    }

    /// Liefert die zuletzt vergebene Sequenznummer.
    fn last_seq_no<'a>(&'a self) -> BoxFuture<'a, Result<u64>> {
        Box::pin(async move { Ok(self.seq.load(Ordering::SeqCst)) })
    }

    /// Liefert die ID der zuletzt bestätigten Transaktion.
    fn last_tx_id<'a>(&'a self) -> BoxFuture<'a, Result<TxId>> {
        Box::pin(async move { Ok(*self.last_tx.read()) })
    }

    /// Fixiert einen Checkpoint (im Speicher eine No-Op).
    fn pin_checkpoint<'a>(&'a self, _seq_no: u64) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { Ok(()) })
    }

    /// Gibt einen fixierten Checkpoint wieder frei (No-Op).
    fn unpin_checkpoint<'a>(&'a self, _seq_no: u64) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { Ok(()) })
    }

    /// Führt einen Präfix-Scan über die aktuellsten Daten durch.
    fn scan_prefix<'a>(&'a self, prefix: &'a [u8]) -> BoxFuture<'a, Result<Vec<(Bytes, Bytes)>>> {
        Box::pin(async move { Ok(self.prefix_at_seq(prefix, u64::MAX)) })
    }

    /// Führt einen Präfix-Scan zum Stand `seq_no` durch.
    fn scan_prefix_at<'a>(
        &'a self,
        prefix: &'a [u8],
        seq_no: u64,
    ) -> BoxFuture<'a, Result<Vec<(Bytes, Bytes)>>> {
        Box::pin(async move { Ok(self.prefix_at_seq(prefix, seq_no)) })
    }

    /// Scannt einen Schlüsselbereich mit optionalem Limit; verdrehte Grenzen liefern nichts.
    fn scan<'a>(
        &'a self,
        start: Bound<&'a [u8]>,
        end: Bound<&'a [u8]>,
        limit: Option<usize>,
    ) -> BoxFuture<'a, Result<Vec<(Bytes, Bytes)>>> {
        Box::pin(async move {
            if is_empty_range(start, end) {
                return Ok(Vec::new());
            }
            Ok(self
                .data
                .read()
                .range((owned(start), owned(end)))
                .filter_map(|(key, h)| {
                    visible(h, u64::MAX)
                        .map(|v| (Bytes::copy_from_slice(key), Bytes::copy_from_slice(v)))
                })
                .take(limit.unwrap_or(usize::MAX))
                .collect())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR[contextra-testkit:TEST-IN-MEM-STORE-COMMIT-001]
    // Prüft, dass gestagete Werte erst nach dem Commit sichtbar werden.
    #[tokio::test]
    async fn test_in_memory_store_put_get_commit() -> Result<()> {
        let store = InMemoryStorageEngine::new();
        let tx = TxId::new(1);

        assert!(store.get(b"key1").await?.is_none());

        store.put(tx, b"key1", b"value1").await?;
        // Not visible before commit
        assert!(store.get(b"key1").await?.is_none());

        store.commit(tx).await?;
        let val = store.get(b"key1").await?;
        assert_eq!(val, Some(Bytes::from_static(b"value1")));
        Ok(())
    }

    // ANCHOR[contextra-testkit:TEST-IN-MEM-STORE-ROLLBACK-001]
    // Prüft, dass ein Rollback unbestätigte Änderungen verwirft und diese nicht sichtbar werden.
    #[tokio::test]
    async fn test_in_memory_store_rollback() -> Result<()> {
        let store = InMemoryStorageEngine::new();
        let tx = TxId::new(2);

        store.put(tx, b"key_rb", b"val").await?;
        store.rollback(tx).await?;
        store.commit(tx).await?;

        assert!(store.get(b"key_rb").await?.is_none());
        Ok(())
    }

    // ANCHOR[contextra-testkit:TEST-IN-MEM-STORE-COVERAGE-001]
    // Prüft get_at_seq, put_if_absent, last_seq_no, pin/unpin_checkpoint und scan.
    #[tokio::test]
    async fn test_in_memory_store_extended_api() -> Result<()> {
        let store = InMemoryStorageEngine::new();
        let tx = TxId::new(10);
        let inserted = store.put_if_absent(tx, b"k_ext", b"v_ext").await?;
        assert!(inserted);
        let inserted_again = store.put_if_absent(tx, b"k_ext", b"v_ext2").await?;
        assert!(!inserted_again);
        store.commit(tx).await?;

        let seq = store.last_seq_no().await?;
        assert!(seq > 0);

        let val_at_seq = store.get_at_seq(b"k_ext", seq).await?;
        assert_eq!(val_at_seq, Some(Bytes::from_static(b"v_ext")));

        store.pin_checkpoint(seq).await?;
        store.unpin_checkpoint(seq).await?;

        let range_scan = store
            .scan(
                std::ops::Bound::Unbounded,
                std::ops::Bound::Unbounded,
                Some(10),
            )
            .await?;
        assert!(!range_scan.is_empty());
        Ok(())
    }

    #[tokio::test]
    async fn claims_keys_and_rollback_match_the_store() -> Result<()> {
        let store = InMemoryStorageEngine::new();
        let (first, second) = (TxId::new(1), TxId::new(2));
        assert!(store.put(first, b"", b"v").await.is_err());
        assert!(store.delete(first, b"").await.is_err());
        assert!(store.put_if_absent(first, b"", b"v").await.is_err());

        // Der Anspruch einer offenen Transaktion sperrt andere; ihr Rollback gibt ihn frei.
        assert!(store.put_if_absent(first, b"k", b"v").await?);
        assert!(!store.put_if_absent(second, b"k", b"w").await?);
        store.rollback(first).await?;
        assert!(store.put_if_absent(second, b"k", b"w").await?);
        store.commit(second).await?;

        store.rollback_to_tx(second).await?;
        assert!(matches!(
            store.rollback_to_tx(TxId::new(0)).await,
            Err(ContextraError::Transaction(_))
        ));
        assert_eq!(store.get(b"k").await?, Some(Bytes::from_static(b"w")));

        // Gelöschtes zählt nicht mehr zur Größe und fällt aus Scans.
        let third = TxId::new(3);
        store.delete(third, b"k").await?;
        store.commit(third).await?;
        assert_eq!(store.stats().await?.total_size_bytes, 0);
        assert!(store.scan_prefix(b"k").await?.is_empty());
        let same = Bound::Excluded(b"k".as_slice());
        assert!(store.scan(same, same, None).await?.is_empty());
        Ok(())
    }
}
