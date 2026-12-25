//! # Stapelweises Lesen auf festem Stand (Ring 1)
//!
//! [`BatchReader`] löst viele Schlüssel auf einmal auf, vor allem die Vektoren der
//! Rescoring-Kandidaten (`B-545`). Nur das Öffnen ist `async`; gelesen wird synchron, damit
//! die Suche es auf ihrem Rechen-Pool tun kann statt auf dem Executor (`D-198`).

use super::engine::LsmStorage;
use super::ops::read::ensure_history;
use super::validate_key;
use crate::memtable::MemTable;
use crate::sstable::SstableReader;
use bytes::Bytes;
use contextra_crypto::SubjectKeyStore;
use contextra_ports::gate::ReadGate;
use contextra_types::{
    CatalogColId, CommitSeq, ContextraError, DocKey, Result, Seq, TenantId, TxId, TOMBSTONE_BIT,
};
use std::sync::Arc;

/// Gleichzeitige Blocklesezugriffe je SSTable (`D-196` Nr. 1).
const BATCH_READ_QD: usize = 4;

/// Synchroner Leser über einen festen Stand des Stores.
///
/// Besitzt die beim Öffnen gezogenen Handles und hält keine Sperre. Das Löschgate gilt je
/// Zugriff live (`INV-DELETE-2`). Wie ein offener Scan hält er entfernte SSTables bis zum
/// Drop am Leben, gehört also nicht über eine Anfrage hinaus aufbewahrt.
pub struct BatchReader {
    /// Neueste zuerst.
    mems: Vec<Arc<MemTable>>,
    /// Neueste zuerst.
    ssts: Vec<Arc<SstableReader>>,
    gate: Arc<crate::erasure::gate::StoreGate>,
    key_registry: Option<Arc<parking_lot::Mutex<SubjectKeyStore>>>,
    seq: u64,
    last_tx: u64,
}

impl LsmStorage {
    /// Öffnet einen [`BatchReader`] auf dem Stand `max_seq`, höchstens dem sichtbaren.
    pub async fn open_batch_reader(&self, max_seq: u64) -> BatchReader {
        let state = self.state.read().await;
        let sstables = self.sstables.read().await;
        let visible = self.pipeline.visible_seq_u64();
        BatchReader {
            mems: std::iter::once(&state.memtable)
                .chain(state.immutable_memtables.iter().rev())
                .cloned()
                .collect(),
            ssts: sstables.iter().rev().cloned().collect(),
            gate: Arc::clone(self.erasure.gate_ref()),
            key_registry: self.key_registry.as_ref().map(|r| r.store()),
            seq: (max_seq & !TOMBSTONE_BIT).min(visible),
            last_tx: visible,
        }
    }
}

impl BatchReader {
    /// Stand, auf dem gelesen wird.
    #[must_use]
    pub fn seq(&self) -> CommitSeq {
        crate::manifest::wire_seq_to_commit(self.seq)
    }

    /// Liest alle `keys` (beliebige Reihenfolge); das Ergebnis hat deren Reihenfolge.
    /// Fehlende, gelöschte und vom Löschgate gesperrte Schlüssel ergeben `None`.
    ///
    /// Vektoren: Schlüssel aus [`crate::record::vector_key`], Werte mit
    /// [`crate::record::decode_vector_into`] dekodieren.
    ///
    /// # Fehler
    /// Ungültiger Schlüssel, `SnapshotExpired` oder Lesefehler einer SSTable.
    pub fn get_many(&self, keys: &[&[u8]]) -> Result<Vec<Option<Bytes>>> {
        for key in keys {
            validate_key(key)?;
        }
        let mut results: Vec<Option<Bytes>> = vec![None; keys.len()];
        let mut set = |idx: usize, value: Option<Bytes>| {
            if let Some(slot) = results.get_mut(idx) {
                *slot = value;
            }
        };
        let mut pending: Vec<(usize, &[u8])> = keys.iter().copied().enumerate().collect();
        pending.sort_by(|a, b| a.1.cmp(b.1));

        pending.retain(|&(idx, key)| {
            let hit = self
                .mems
                .iter()
                .find_map(|mt| mt.get_at_seq(key, self.seq, self.last_tx));
            match hit {
                Some((val, seq, _)) => {
                    set(idx, self.visible(key, seq).then_some(val));
                    false
                }
                None => true,
            }
        });

        for sst in &self.ssts {
            if pending.is_empty() {
                break;
            }
            // Vor dem `min_seq`-Sprung: Eine Tabelle, die nur neuere Versionen behielt,
            // verdeckt sonst den Verlust.
            ensure_history(sst, self.seq)?;
            let meta = sst.metadata();
            if (meta.min_tx_id < TxId::INTERNAL_BASE && self.last_tx < meta.min_tx_id)
                || self.seq < meta.min_seq
            {
                continue;
            }
            let wanted: Vec<&[u8]> = pending.iter().map(|(_, key)| *key).collect();
            let hits = sst.get_many_at_sync(&wanted, self.seq, self.last_tx, BATCH_READ_QD)?;
            let mut open = Vec::with_capacity(pending.len());
            for ((idx, key), hit) in pending.into_iter().zip(hits) {
                match hit {
                    // Kopie: Ein Ausschnitt hielte den ganzen Block fest.
                    Some((val, seq, _)) => set(
                        idx,
                        self.visible(key, seq).then(|| Bytes::copy_from_slice(&val)),
                    ),
                    None => open.push((idx, key)),
                }
            }
            pending = open;
        }
        Ok(results)
    }

    /// Öffnet einen Stapel gespeicherter Vektoren synchron (unversiegelt `0x01` oder versiegelt
    /// `0x81`, `D-229`). Hält die `parking_lot`-Sperre der Registratur nur kurz und niemals über
    /// `.await`, damit der Aufruf auf dem `ComputePool` und im 1-Kern-Bypass sicher ist.
    ///
    /// # Fehler
    /// `CapabilityUnsupported` bei versiegelten Werten ohne Registratur; `Storage`/`Crypto` bei
    /// unlesbarer Schlüsseldatei. Fehler einzelner Vektoren stehen in der Ergebnisliste.
    pub fn open_vectors_sync(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        items: &[(DocKey, Bytes)],
    ) -> Result<Vec<Result<super::doc_keys::OpenedVector>>> {
        if !items
            .iter()
            .any(|(_, v)| v.first() == Some(&crate::record::SEALED_VALUE_VERSION))
        {
            return Ok(items
                .iter()
                .map(|(_, v)| {
                    let mut out = Vec::new();
                    let dim = crate::record::decode_vector_into(v, &mut out)?;
                    Ok((dim, out))
                })
                .collect());
        }
        let store = self.key_registry.as_ref().ok_or_else(|| {
            ContextraError::capability_unsupported(
                "document_dek",
                "Store ohne Schlüsselregistratur (unverschlüsselt oder keys.hdr v1)",
            )
        })?;
        let guard = store.lock();
        super::doc_keys::DocumentCrypto::from_store(&guard).open_vectors(tenant, col, items)
    }

    fn visible(&self, key: &[u8], seq: u64) -> bool {
        (seq & TOMBSTONE_BIT) == 0
            && !(self.gate.is_active() && self.gate.check_version(key, Seq(seq)).is_blocked())
    }
}
