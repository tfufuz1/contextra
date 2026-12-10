use super::entry::{FusedFlushArtifacts, SstName};
use super::ManifestEntry;
use crate::wal::mfw5::WalCheckpoint;
use contextra_types::{CommitSeq, ContextraError, Result};
use std::collections::{BTreeMap, BTreeSet};

/// Reduced durable state of the manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ManifestState {
    live: BTreeMap<SstName, u64>,
    dead: BTreeSet<SstName>,
    rollbacks: BTreeSet<u64>,
    wal_hwm: Option<[u8; 32]>,
    store_format: Option<u32>,
    wal_checkpoint_v5: Option<WalCheckpoint>,
    applied_seq: CommitSeq,
    latest_artifacts: FusedFlushArtifacts,
    /// `applied_seq` des letzten `FusedFlush`, der Artefakte trug (Segmentstand, WPS-03).
    /// Ein Eintrag ohne Artefakte (z. B. aus dem Purge-Pfad) lässt den Wert stehen.
    artifacts_seq: CommitSeq,
}

/// Konvertiert eine aus persistentem Store-Format gelesene Sequenznummer in [`CommitSeq`].
#[inline]
pub(crate) const fn wire_seq_to_commit(raw: u64) -> CommitSeq {
    CommitSeq::from_wire(raw)
}

impl Default for ManifestState {
    fn default() -> Self {
        Self {
            live: BTreeMap::new(),
            dead: BTreeSet::new(),
            rollbacks: BTreeSet::new(),
            wal_hwm: None,
            store_format: None,
            wal_checkpoint_v5: None,
            applied_seq: CommitSeq::ZERO,
            latest_artifacts: FusedFlushArtifacts::default(),
            artifacts_seq: CommitSeq::ZERO,
        }
    }
}

impl ManifestState {
    pub(crate) fn from_entries(entries: &[ManifestEntry]) -> Result<Self> {
        let mut state = Self::default();
        for entry in entries {
            state.apply(entry)?;
        }
        Ok(state)
    }

    /// Wie [`Self::apply`], prüft aber zusätzlich Einträge, die neu geschrieben werden (nicht
    /// beim Laden alter Manifeste): `Remove` muss eine dem Manifest bekannte Datei betreffen.
    /// Ein erneutes `Remove` einer bereits toten Datei bleibt idempotent erlaubt.
    pub(crate) fn apply_checked(&mut self, entry: &ManifestEntry) -> Result<()> {
        if let ManifestEntry::Remove { path } = entry {
            let key = SstName::try_from_path(path)?;
            if !self.live.contains_key(&key) && !self.dead.contains(&key) {
                return Err(ContextraError::Storage(
                    format!("Manifest Remove references unknown SSTable {key:?}").into(),
                ));
            }
        }
        self.apply(entry)
    }

    pub(crate) fn apply(&mut self, entry: &ManifestEntry) -> Result<()> {
        match entry {
            ManifestEntry::Add { path, max_tx } => {
                let key = SstName::try_from_path(path)?;
                self.dead.remove(&key);
                self.live.insert(key, *max_tx);
            }
            ManifestEntry::Remove { path } => {
                let key = SstName::try_from_path(path)?;
                self.live.remove(&key);
                self.dead.insert(key);
            }
            ManifestEntry::Replace {
                removed,
                added,
                added_max_tx,
                ..
            } => {
                let removed_names = removed
                    .iter()
                    .map(|path| SstName::try_from_path(path))
                    .collect::<Result<Vec<_>>>()?;
                for key in removed_names {
                    if self.live.remove(&key).is_none() {
                        return Err(ContextraError::Storage(
                            format!("Manifest Replace references non-live SSTable {:?}", key)
                                .into(),
                        ));
                    }
                    self.dead.insert(key);
                }
                let key = SstName::try_from_path(added)?;
                self.dead.remove(&key);
                self.live.insert(key, *added_max_tx);
            }
            ManifestEntry::RollbackComplete { target_tx } => {
                self.rollbacks.insert(*target_tx);
            }
            ManifestEntry::WalCheckpoint { hmac } => self.wal_hwm = Some(*hmac),
            ManifestEntry::StoreFormat { version } => {
                self.store_format = Some(*version);
            }
            ManifestEntry::WalCheckpointV5(cp) => {
                self.wal_checkpoint_v5 = Some(*cp);
            }
            ManifestEntry::FusedFlush {
                applied_seq,
                sst_files,
                artifacts,
            } => {
                if *applied_seq > self.applied_seq {
                    self.applied_seq = *applied_seq;
                }
                // Ein Eintrag ohne Artefakte (Purge-Pfad) ersetzt die Referenzen nicht: sonst
                // fielen die noch vorhandenen Segmente aus der Keep-Menge des GC (WPS-05).
                if *artifacts != FusedFlushArtifacts::default() {
                    self.artifacts_seq = *applied_seq;
                    self.latest_artifacts = artifacts.clone();
                }
                for path in sst_files {
                    let key = SstName::try_from_path(path)?;
                    self.dead.remove(&key);
                    self.live.entry(key).or_insert(applied_seq.as_u64());
                }
            }
        }
        Ok(())
    }

    pub(crate) fn live(&self) -> &BTreeMap<SstName, u64> {
        &self.live
    }

    pub(crate) fn dead(&self) -> &BTreeSet<SstName> {
        &self.dead
    }

    #[cfg(test)]
    pub(crate) fn wal_hwm(&self) -> Option<[u8; 32]> {
        self.wal_hwm
    }

    pub(crate) fn store_format(&self) -> Option<u32> {
        self.store_format
    }

    pub(crate) fn wal_checkpoint_v5(&self) -> Option<WalCheckpoint> {
        self.wal_checkpoint_v5
    }

    pub(crate) fn applied_seq(&self) -> CommitSeq {
        self.applied_seq
    }

    /// `applied_seq` des letzten `FusedFlush` mit Artefakten (obere Schranke der Segmentkette).
    pub(crate) fn artifacts_seq(&self) -> CommitSeq {
        self.artifacts_seq
    }

    pub(crate) fn latest_artifacts(&self) -> &FusedFlushArtifacts {
        &self.latest_artifacts
    }

    /// Segmentstand, der zu [`Self::latest_artifacts`] passt, oder `None`, wenn der letzte
    /// `FusedFlush` keine Artefakte trug oder der Stand hinter `applied_seq` zurückliegt
    /// (dann fehlen den Segmenten Frames, die das WAL nicht mehr hat; kein Restore).
    pub(crate) fn restorable_views_seq(&self) -> Option<CommitSeq> {
        (self.applied_seq > CommitSeq::ZERO
            && self.artifacts_seq == self.applied_seq
            && self.latest_artifacts != FusedFlushArtifacts::default())
        .then_some(self.applied_seq)
    }

    /// `FusedFlush`-Einträge, die diesen Zustand nach einem Rollover exakt wiederherstellen.
    ///
    /// Die Artefakte tragen ihren eigenen Stand (`artifacts_seq`); liegt `applied_seq` dahinter
    /// (Purge ohne Segmente), folgt ein Eintrag ohne Artefakte. Ein einziger Eintrag mit
    /// `applied_seq` machte die Segmentkette fälschlich zum vollständigen Stand (WPS-04).
    pub(crate) fn rollover_fused_entries(&self) -> Vec<ManifestEntry> {
        let mut out = Vec::new();
        if self.latest_artifacts != FusedFlushArtifacts::default() {
            out.push(ManifestEntry::FusedFlush {
                applied_seq: self.artifacts_seq,
                sst_files: Vec::new(),
                artifacts: self.latest_artifacts.clone(),
            });
        }
        let covered = !out.is_empty() && self.artifacts_seq == self.applied_seq;
        if self.applied_seq > CommitSeq::ZERO && !covered {
            out.push(ManifestEntry::FusedFlush {
                applied_seq: self.applied_seq,
                sst_files: Vec::new(),
                artifacts: FusedFlushArtifacts::default(),
            });
        }
        out
    }

    /// Einträge, die die Artefakte unter ihrem bisherigen Segmentstand durch `artifacts` ersetzen
    /// (G3-Neuschreiben, WPS-06); `applied_seq` bleibt unverändert.
    pub(crate) fn replace_artifacts_entries(
        &self,
        artifacts: FusedFlushArtifacts,
    ) -> Vec<ManifestEntry> {
        let mut out = vec![ManifestEntry::FusedFlush {
            applied_seq: self.artifacts_seq,
            sst_files: Vec::new(),
            artifacts,
        }];
        if self.applied_seq > self.artifacts_seq {
            out.push(ManifestEntry::FusedFlush {
                applied_seq: self.applied_seq,
                sst_files: Vec::new(),
                artifacts: FusedFlushArtifacts::default(),
            });
        }
        out
    }

    pub(crate) fn snapshot_frame(&self) -> Result<Vec<u8>> {
        super::entry::encode_snapshot_frame(&self.live, &self.dead, &self.rollbacks, self.wal_hwm)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod rollover_tests {
    use super::*;

    fn arts() -> FusedFlushArtifacts {
        FusedFlushArtifacts {
            time_index_file: Some("time_index-5.bin".into()),
            ..Default::default()
        }
    }

    fn fused(seq: u64, artifacts: FusedFlushArtifacts) -> ManifestEntry {
        ManifestEntry::FusedFlush {
            applied_seq: CommitSeq::from_wire(seq),
            sst_files: Vec::new(),
            artifacts,
        }
    }

    /// Rollover darf einen hinter `applied_seq` liegenden Segmentstand nicht restorable machen.
    #[test]
    fn rollover_keeps_artifacts_seq_behind_applied_seq() {
        let st =
            ManifestState::from_entries(&[fused(5, arts()), fused(7, Default::default())]).unwrap();
        assert_eq!(st.restorable_views_seq(), None);
        let again = ManifestState::from_entries(&st.rollover_fused_entries()).unwrap();
        assert_eq!(again.restorable_views_seq(), None);
        assert_eq!(again.applied_seq(), CommitSeq::from_wire(7));
        assert_eq!(again.latest_artifacts(), &arts());
    }

    #[test]
    fn rollover_keeps_restorable_state() {
        let st = ManifestState::from_entries(&[fused(5, arts())]).unwrap();
        let again = ManifestState::from_entries(&st.rollover_fused_entries()).unwrap();
        assert_eq!(again.restorable_views_seq(), Some(CommitSeq::from_wire(5)));
        assert_eq!(st.rollover_fused_entries().len(), 1);
    }
}
