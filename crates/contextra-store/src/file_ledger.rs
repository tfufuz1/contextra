//! # Datei-Ledger (`INV-MANIFEST-FILES`, S-01 / S-07)
//!
//! Prüft zur Test- und Simulationszeit (unter `cfg(any(test, feature = "test-hooks"))`,
//! im Release-Build vollständig aus), dass:
//! 1. nach jedem erfolgreichen `Manifest::append_batch` jede im Manifest referenzierte Datei
//!    (SSTable und abgeleitetes Artefakt) existiert und für `CSG2`-Segmente `len` sowie
//!    `blake3_prefix` mit dem Inhalt übereinstimmen;
//! 2. vor jedem `remove_file` im Store-Verzeichnis der Dateiname in keinem durablen
//!    Manifest-Stand referenziert ist.

use crate::manifest::ManifestState;
use contextra_ports::Vfs;
#[cfg(not(test))]
use contextra_types::ContextraError;
use contextra_types::Result;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Debug, Default)]
struct LedgerInner {
    data_dir: PathBuf,
    live_sstables: BTreeSet<String>,
    live_derived: BTreeSet<String>,
    violations: Vec<String>,
}

/// Prozesslokales Datei-Ledger für einen Store (`INV-MANIFEST-FILES`).
#[derive(Debug, Clone)]
pub struct FileLedger {
    inner: Arc<parking_lot::Mutex<LedgerInner>>,
}

/// Liest die Datei über `open`/`read_at` statt `Vfs::read`: Die Prüfung des Ledgers darf in
/// Tests nicht als Lesezugriff des Produktpfads zählen.
fn read_for_ledger(vfs: &dyn Vfs, path: &std::path::Path) -> Result<Vec<u8>> {
    let file = vfs.open(path, &contextra_ports::VfsOpenOptions::read_only())?;
    let len = usize::try_from(file.len().map_err(contextra_types::ContextraError::Io)?).map_err(
        |_| contextra_types::ContextraError::Storage("Datei zu groß für das Ledger".into()),
    )?;
    let mut buf = vec![0u8; len];
    let mut done = 0usize;
    while let Some(rest) = buf.get_mut(done..).filter(|r| !r.is_empty()) {
        match file
            .read_at(rest, done as u64)
            .map_err(contextra_types::ContextraError::Io)?
        {
            0 => break,
            n => done += n,
        }
    }
    buf.truncate(done);
    Ok(buf)
}

impl FileLedger {
    /// Legt ein neues Ledger für `data_dir` an.
    #[must_use]
    pub fn new(data_dir: PathBuf) -> Self {
        Self {
            inner: Arc::new(parking_lot::Mutex::new(LedgerInner {
                data_dir,
                live_sstables: BTreeSet::new(),
                live_derived: BTreeSet::new(),
                violations: Vec::new(),
            })),
        }
    }

    /// Übernimmt den durablen Manifest-Stand ohne Plattenprüfung (z. B. beim Öffnen vor
    /// dem Aufbau oder nach Fail-soft-Bereinigung).
    pub(crate) fn sync_manifest_names(&self, state: &ManifestState) {
        let live_sstables = state
            .live()
            .keys()
            .filter_map(|p| {
                let pb = p.to_path_buf();
                pb.file_name().and_then(|n| n.to_str()).map(str::to_owned)
            })
            .collect();
        let live_derived =
            crate::lsm::ops::compaction::derived_artifact_names(state.latest_artifacts());
        let mut guard = self.inner.lock();
        guard.live_sstables = live_sstables;
        guard.live_derived = live_derived;
    }

    /// Prüft nach einem durablen `Manifest::append_batch`, dass jede referenzierte Datei
    /// existiert und bei `CSG2`-Segmenten Länge und BLAKE3-Präfix stimmen.
    pub(crate) fn record_and_verify_manifest(
        &self,
        vfs: &dyn Vfs,
        state: &ManifestState,
    ) -> Result<()> {
        let data_dir = self.inner.lock().data_dir.clone();

        for sst in state.live().keys() {
            let sst_path = sst.to_path_buf();
            let full = data_dir.join(&sst_path);
            if !vfs.exists(&full)? {
                let msg = format!(
                    "INV-MANIFEST-FILES: Manifest referenziert fehlende SSTable {}",
                    sst_path.display()
                );
                return self.record_violation(msg);
            }
        }

        let artifacts = state.latest_artifacts();
        for seg in &artifacts.segments {
            let full = data_dir.join(&seg.file);
            let bytes = match read_for_ledger(vfs, &full) {
                Ok(b) => b,
                Err(err) => {
                    let msg = format!(
                        "INV-MANIFEST-FILES: Manifest referenziert nicht lesbares Segment {} ({err})",
                        seg.file
                    );
                    return self.record_violation(msg);
                }
            };
            let raw = bytes::Bytes::from(bytes);
            if let Err(err) = crate::csg2::check_segment_ref(seg, &raw) {
                let msg = format!(
                    "INV-MANIFEST-FILES: Segment {} verletzt SegmentRef-Prüfung ({err})",
                    seg.file
                );
                return self.record_violation(msg);
            }
        }

        let singletons = [
            &artifacts.time_index_file,
            &artifacts.actor_state_file,
            &artifacts.vis_table_file,
        ];
        for name in singletons.into_iter().flatten() {
            let full = data_dir.join(name);
            if !vfs.exists(&full)? {
                let msg =
                    format!("INV-MANIFEST-FILES: Manifest referenziert fehlendes Artefakt {name}");
                return self.record_violation(msg);
            }
        }
        for (_, name) in &artifacts.hnsw_snapshots {
            let full = data_dir.join(name);
            if !vfs.exists(&full)? {
                let msg = format!(
                    "INV-MANIFEST-FILES: Manifest referenziert fehlenden HNSW-Snapshot {name}"
                );
                return self.record_violation(msg);
            }
        }

        self.sync_manifest_names(state);
        Ok(())
    }

    /// Prüft vor jedem `remove_file`, dass `path` in keinem durablen Manifest-Stand steht.
    pub(crate) fn check_before_remove(&self, path: &Path) -> Result<()> {
        let violation = {
            let guard = self.inner.lock();
            if path.parent() != Some(guard.data_dir.as_path()) {
                return Ok(());
            }
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                return Ok(());
            };
            if guard.live_sstables.contains(name) {
                Some(format!(
                    "INV-MANIFEST-FILES: remove_file auf live Manifest-SSTable {name}"
                ))
            } else if guard.live_derived.contains(name) {
                Some(format!(
                    "INV-MANIFEST-FILES: remove_file auf live Manifest-Artefakt {name}"
                ))
            } else {
                None
            }
        };
        if let Some(msg) = violation {
            return self.record_violation(msg);
        }
        Ok(())
    }

    fn record_violation(&self, msg: String) -> Result<()> {
        tracing::error!(violation = %msg, "INV-MANIFEST-FILES verletzt");
        self.inner.lock().violations.push(msg.clone());
        #[cfg(test)]
        {
            panic!("{msg}");
        }
        #[cfg(not(test))]
        {
            Err(ContextraError::Internal(msg.into()))
        }
    }

    /// Bisher aufgezeichnete Verletzungen (leer im fehlerfreien Lauf).
    #[must_use]
    pub fn violations(&self) -> Vec<String> {
        self.inner.lock().violations.clone()
    }

    /// Anzahl aufgezeichneter Verletzungen.
    #[must_use]
    pub fn violation_count(&self) -> usize {
        self.inner.lock().violations.len()
    }
}
