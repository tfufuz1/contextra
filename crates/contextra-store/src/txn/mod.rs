#![deny(dead_code)]
#![warn(missing_docs)]
//! # Transaktionsschicht — Pins, Staging-Puffer, Sequenzlog und SSI-Validierung
//!
//! Aufgenommen aus dem früheren Crate `contextra-mvcc` (`D-77`, Paket `V3`). Der Code ist
//! verhaltensgleich verschoben; die Modulnamen folgen `crates/contextra-store/PLAN.md`:
//!
//! | früher (`contextra-mvcc`) | jetzt (`contextra_store::txn`) |
//! |---|---|
//! | `snapshot` | [`pins`] (`SnapshotRegistry`, `SnapshotGuard`) |
//! | `tx_buffer` | [`buffer`] (`TxBuffer`) |
//! | `ssi`, `seq_log`, `committed` | [`ssi`], [`seq_log`], `committed` (intern) |
//!
//! **Offene Entscheidung `PA-24`:** Ob SSI (`ssi`, `seq_log`, `committed`) bleibt oder durch
//! First-Committer-Wins auf dem Dokument-Manifest ersetzt wird, ist nicht entschieden. Bis zum
//! Ergebnis des `V0`-Tests bleibt der Code unverändert hier; ein Löschen ist eine
//! Spezifikationsentscheidung und gehört nicht in einen mechanischen Umzug.
//!
//! ## Kernkomponenten
//! - [`SequenceLog`]: Monotone Versionsverfolgung von Dokument-Änderungen für Snapshot-Suchen.
//! - [`SnapshotRegistry`] / [`SnapshotGuard`]: RAII-geschützte Pins, die minimale aktive Sequenzen garantieren.
//! - [`TxBuffer`]: Nach Transaktions-ID partitionierter Staging-Puffer.
//! - [`ReadSet`] / [`SsiValidator`] / [`SequenceLogSsiValidator`]: Serializable Snapshot Isolation (SSI)
//!   zur Erkennung von Write-Skew-Anomalien und Phantom-Reads.
//!
//! ## Sperrenordnung & Invarianten (`INV-LOCK-ORDER-1`)
//!
//! Für diese Schicht und die darüberliegende Engine gilt eine strikte, totale Sperrenhierarchie:
//!
//! 1. **Document / Key Lock**: Externe Zeilen- bzw. Dokumentsperre (z. B. striped Shard-Locks).
//! 2. **TxBuffer Shards**: Partitionierte Staging-Shards (`shards[0..N-1]`). Es wird **niemals**
//!    mehr als ein Shard-Lock gleichzeitig erworben. Operationen, die alle Shards durchlaufen
//!    (z. B. `reap_orphans`, `min_read_snapshot`), sperren streng sequentiell Shard für Shard
//!    in aufsteigender Index-Reihenfolge (0 bis N-1) unter kurzem Lock und verschachteln niemals Locks.
//! 3. **SnapshotRegistry**: Zentraler `contextra_sync::Mutex` für die aktive Pin-Map. Die Sperre wird nur
//!    für minimale O(1)-Operationen gehalten (Eintrag einfügen/entfernen, atomares Minimum aktualisieren)
//!    und ruft keinen externen Code auf.
//! 4. **SequenceLog / SSI (CommittedWrites)**: Feingranularer `contextra_sync::RwLock` zur Verfolgung
//!    bestätigter Schreibvorgänge und Phantom-Präfixe.
//!
//! **Regel (`INV-LOCK-ORDER-1`):** Kein Sperr-Guard wird über `.await`-Punkte hinweg gehalten;
//! dieses Modul ist vollständig synchron und frei von Async-Runtimes (`DEC-01`).
//!
//! ## Anwendungsbeispiel (Doctest)
//!
//! ```rust
//! use std::sync::Arc;
//! use contextra_store::txn::{SnapshotRegistry, TxBuffer, ReadSet, SequenceLogSsiValidator, SsiValidator, IndexOp};
//! use contextra_store::txn::types::{TxId, DocId};
//!
//! let registry = Arc::new(SnapshotRegistry::new());
//! let ssi = SequenceLogSsiValidator::new();
//! let buffer = TxBuffer::<String>::new();
//!
//! let tx = TxId::new(1);
//! let guard = registry.register(100);
//!
//! let mut read_set = ReadSet::new();
//! read_set.record_read(b"account:42", 100);
//!
//! buffer.begin(tx);
//! buffer.stage(tx, IndexOp::Insert { doc_id: DocId::from(1u64), data: "value".into() })?;
//!
//! // Validierung vor Commit gegen Anti-Dependencies
//! assert!(ssi.validate(tx, &read_set).is_ok());
//! drop(guard);
//! # Ok::<(), contextra_store::txn::ContextraError>(())
//! ```

pub use contextra_types::{
    error::{self, ContextraError, Result},
    tombstone::{SeqBitTombstone, TombstoneSemanticsCheck},
    types::{self, DocId, TenantId, TxId, TOMBSTONE_BIT},
};

pub mod buffer;
mod committed;
pub mod pins;
pub mod seq_log;
pub mod ssi;

pub use buffer::{IndexOp, StagedKey, StagedOpSize, TxBuffer};
pub use pins::{
    Blocker, ReapPolicy, Reaped, RegistrationId, RegistrationKind, RevokeReport, SnapshotGuard,
    SnapshotRegistry, SnapshotRegistryConfig,
};
pub use seq_log::{SeqLogChange, SeqLogEntry, SequenceLog};
pub use ssi::{PruningBlockerInfo, ReadSet, Registration, SequenceLogSsiValidator, SsiValidator};
