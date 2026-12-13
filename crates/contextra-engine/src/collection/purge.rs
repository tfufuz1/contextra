//! # Modul: collection::purge
//!
//! **Zweck:** Physische Löschung retirter Datensätze (`D-158`, PS §6.4).
//!
//! `Retire` lässt den Datensatz im Store stehen; er trägt seinen Dokumentschlüssel. Deshalb
//! findet der Präfix-Scan auch weich gelöschte und überschriebene Fassungen, ohne dass ein
//! eigener Quellendatensatz nötig wäre.

use std::collections::BTreeMap;

use bytes::Bytes;
use contextra_store::record::{manifest_key, record_prefix, ChunkRecord};
use contextra_types::{
    ChunkSlot, ContextraError, DocKey, EraseTarget as PortEraseTarget, GenerationId, Result, TxId,
};

use super::{hex_key, CollectionHandle};
use crate::erasure::{kernel, EraseOutcome, EraseStage};

/// Ein Chunk-Datensatz, wie er im Store liegt.
pub(super) struct StoredRecord {
    pub(super) key: Bytes,
    /// `false`: retirt oder aus einer früheren Generation.
    live: bool,
    record: ChunkRecord,
}

impl CollectionHandle {
    /// Texte, die eine physische Löschung entfernt: mit `doc_key` alle Fassungen dieses
    /// Dokuments, sonst alle retirten Datensätze. Dient als Marke für den Plattenscan.
    pub async fn erasable_texts(&self, doc_key: Option<&DocKey>) -> Result<Vec<String>> {
        self.ensure_open()?;
        Ok(self
            .stored_records()
            .await?
            .into_iter()
            .filter(|r| match doc_key {
                Some(key) => &r.record.doc_key == key,
                None => !r.live,
            })
            .map(|r| r.record.text)
            .collect())
    }

    /// Entfernt alle retirten Datensätze physisch: weich gelöschte Dokumente samt ihren
    /// Manifest-Spuren und überschriebene Fassungen lebender Dokumente.
    pub async fn purge_retired(&self) -> Result<EraseOutcome> {
        self.ensure_open()?;
        let mut documents: BTreeMap<DocKey, Vec<Bytes>> = BTreeMap::new();
        for stored in self.stored_records().await? {
            if !stored.live {
                documents
                    .entry(stored.record.doc_key)
                    .or_default()
                    .push(stored.key);
            }
        }

        let mut outcome = EraseOutcome {
            stage: EraseStage::Purged,
            affected_slots: 0,
        };
        for (doc_key, mut keys) in documents {
            outcome.affected_slots = outcome.affected_slots.saturating_add(keys.len());
            if self
                .read_existing_manifest_under_pin(&doc_key)
                .await?
                .is_none()
            {
                keys.push(manifest_key(self.tenant, self.col, &doc_key));
            }
            if self.purge_keys(&doc_key, keys).await? == EraseStage::Purging {
                outcome.stage = EraseStage::Purging;
            }
        }
        Ok(outcome)
    }

    /// Alle Datensätze dieses Dokuments, auch retirte.
    pub(super) async fn document_records(&self, doc_key: &DocKey) -> Result<Vec<StoredRecord>> {
        let mut records = self.stored_records().await?;
        records.retain(|r| &r.record.doc_key == doc_key);
        Ok(records)
    }

    /// Führt den Löschkern für `keys` eines Dokuments aus.
    pub(super) async fn purge_keys(
        &self,
        doc_key: &DocKey,
        keys: Vec<Bytes>,
    ) -> Result<EraseStage> {
        let target = PortEraseTarget::Document {
            tenant: self.tenant,
            collection: self.name.as_str().to_string(),
            key: hex_key(doc_key),
        };
        let pin = self.storage.pin_current();
        let id = kernel::erasure_id(self.tenant, pin.seq_no(), &keys);
        drop(pin);
        Ok(
            match kernel::purge_document(&self.storage, id, self.tenant, target, keys).await? {
                kernel::KernelOutcome::Purged => EraseStage::Purged,
                kernel::KernelOutcome::Purging => EraseStage::Purging,
            },
        )
    }

    async fn stored_records(&self) -> Result<Vec<StoredRecord>> {
        let view = self.applier.view(self.tenant, self.col);
        let current = self.current_gen();
        let mut out = Vec::new();
        for gen in 0..=current.0 {
            let prefix = record_prefix(self.tenant, self.col, GenerationId(gen));
            for (key, value) in self
                .storage
                .scan_prefix_tracked(TxId::new(0), &prefix)
                .await?
            {
                let slot = key
                    .last_chunk::<4>()
                    .map(|b| ChunkSlot(u32::from_be_bytes(*b)))
                    .ok_or_else(|| {
                        ContextraError::Serialization("Datensatzschlüssel ohne Slot".into())
                    })?;
                let live =
                    gen == current.0 && view.as_ref().is_none_or(|v| !v.vis.is_retired(slot));
                out.push(StoredRecord {
                    key: Bytes::copy_from_slice(&key),
                    live,
                    record: ChunkRecord::decode(&value)?,
                });
            }
        }
        Ok(out)
    }
}
