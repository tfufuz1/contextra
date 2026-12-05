//! Rückwärtsindex der `SUPERSEDES`-Links (SPEC §8.7, `E-53`).
//!
//! Je Verdrängung steht ein Eintrag `Präfix ‖ Ziel (u64 LE) ‖ Quelle (u64 LE)` mit dem Wert
//! `[1]` (Formatversion) im Store. Er wird im selben Commit wie der Link geschrieben, überlebt
//! das Löschen der Quelle und verschwindet nur mit `unlink_memories` oder mit dem Ziel.
//! Gelesen wird er per Präfix-Scan zum Snapshot der Abfrage; es gibt keinen RAM-Zustand.

use std::collections::BTreeSet;

use crate::collection::{Collection, StoredDocumentMeta};
use contextra_ports::{StorageEngine, VectorIndex};
use contextra_types::domain::{LinkRelation, MemoryLink};
use contextra_types::{ContextraError, DocId, Result, TxId};

const FORMAT_V1: &[u8] = &[1];
const BACKFILL_DONE: &[u8] = b"__meta:supersedes_backfill_v1";

/// Ziele der `Supersedes`-Links in den Metadaten eines Dokuments.
fn superseded_targets(metadata: Option<&serde_json::Value>) -> Vec<DocId> {
    let Some(links) = metadata.and_then(|m| m.get("links")) else {
        return Vec::new();
    };
    // Frei geschriebene Metadaten dürfen ein beliebiges Feld "links" tragen: kein Link, kein Eintrag.
    let Ok(links) = serde_json::from_value::<Vec<MemoryLink>>(links.clone()) else {
        return Vec::new();
    };
    links
        .into_iter()
        .filter(|l| l.relation == LinkRelation::Supersedes)
        .map(|l| l.target)
        .collect()
}

impl<S: StorageEngine, V: VectorIndex> Collection<S, V> {
    /// Schlüssel des Eintrags „`source` verdrängt `target`“.
    pub(crate) fn superseded_key(&self, target: DocId, source: DocId) -> Vec<u8> {
        let mut suffix = target.inner().to_le_bytes().to_vec();
        suffix.extend_from_slice(&source.inner().to_le_bytes());
        self.namespaced_key(&suffix, 5)
    }

    /// Alle zum Stand `seq` verdrängten Dokumente. Ein unlesbarer Eintrag ist ein Fehler,
    /// damit nie stillschweigend eine verdrängte Fassung ausgeliefert wird.
    pub(crate) async fn superseded_at(&self, seq: u64) -> Result<BTreeSet<DocId>> {
        let prefix = self.namespaced_key(b"", 5);
        let mut out = BTreeSet::new();
        for (key, value) in self.storage.scan_prefix_at(&prefix, seq).await? {
            let target = key
                .strip_prefix(prefix.as_slice())
                .filter(|rest| rest.len() == 16 && value.as_ref() == FORMAT_V1)
                .and_then(|rest| rest.first_chunk::<8>())
                .ok_or_else(|| ContextraError::Serialization("corrupt supersedes entry".into()))?;
            out.insert(DocId::new(u64::from_le_bytes(*target)));
        }
        Ok(out)
    }

    pub(crate) async fn put_superseded_entry(
        &self,
        tx: TxId,
        target: DocId,
        source: DocId,
    ) -> Result<()> {
        self.storage
            .put(tx, &self.superseded_key(target, source), FORMAT_V1)
            .await
    }

    /// Legt die Einträge zu Links an, die direkt mit den Metadaten geschrieben werden
    /// (Insert, Upsert, Import).
    pub(crate) async fn stage_superseded_from_metadata(
        &self,
        tx: TxId,
        source: DocId,
        metadata: Option<&serde_json::Value>,
    ) -> Result<()> {
        for target in superseded_targets(metadata) {
            if target != source {
                self.put_superseded_entry(tx, target, source).await?;
            }
        }
        Ok(())
    }

    /// Entfernt alle Einträge, deren Ziel `target` ist (das Ziel wird gelöscht).
    pub(crate) async fn delete_superseded_entries_of(&self, tx: TxId, target: DocId) -> Result<()> {
        for key in self.superseded_keys_of(target).await? {
            self.storage.delete(tx, &key).await?;
        }
        Ok(())
    }

    /// Schlüssel aller Einträge, deren Ziel `target` ist.
    pub(crate) async fn superseded_keys_of(&self, target: DocId) -> Result<Vec<Vec<u8>>> {
        let prefix = self.namespaced_key(&target.inner().to_le_bytes(), 5);
        let entries = self.storage.scan_prefix(&prefix).await?;
        Ok(entries.into_iter().map(|(key, _)| key.to_vec()).collect())
    }

    /// Ergänzt fehlende Einträge für Bestandsdaten (Links ohne Rückwärtseintrag).
    /// Läuft beim Öffnen einmal je Collection (Marker im selben Commit): Ein späterer Lauf
    /// würde Einträge wiederbeleben, die mit ihrem Ziel gelöscht wurden.
    pub(crate) async fn backfill_superseded_index(&self) -> Result<u64> {
        let done_key = self.namespaced_key(BACKFILL_DONE, 4);
        if self.storage.get(&done_key).await?.is_some() {
            return Ok(0);
        }
        let prefix = self.namespaced_key(b"", 1);
        let seq = self.snapshot_seq().await?;
        let tx = self.allocate_tx()?;
        let mut written = 0u64;
        for (_, value) in self.storage.scan_prefix_at(&prefix, seq).await? {
            // Nicht lesbare Zeilen behandelt der Lesepfad; hier gibt es daraus keinen Link.
            let Ok(meta) = serde_json::from_slice::<StoredDocumentMeta>(&value) else {
                continue;
            };
            let targets = superseded_targets(meta.metadata.as_ref());
            if targets.is_empty() {
                continue;
            }
            let source = DocId::from_key(&meta.id)?;
            for target in targets {
                let key = self.superseded_key(target, source);
                if target != source && self.storage.get_at_seq(&key, seq).await?.is_none() {
                    self.put_superseded_entry(tx, target, source).await?;
                    written += 1;
                }
            }
        }
        self.storage.put(tx, &done_key, FORMAT_V1).await?;
        self.storage.commit(tx).await?;
        if written > 0 {
            tracing::info!(written, collection = %self.name, "Backfilled supersedes index");
        }
        Ok(written)
    }
}
