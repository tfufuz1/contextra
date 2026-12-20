//! # Manifest-Rollover (Ring 1)
//!
//! Schreibt periodisch kompakte Manifest-Snapshots, um Logdateien klein zu halten.

use crate::io_seam::append_file::AppendFile;
use crate::io_seam::StoreIo;
use contextra_ports::VfsOpenOptions;
use contextra_types::{ContextraError, Result};
use parking_lot::Mutex;
use std::path::Path;
use std::sync::Arc;

use super::core::Manifest;

async fn write_durable_temp(io: &StoreIo, path: &Path, contents: Vec<u8>) -> Result<()> {
    let options = VfsOpenOptions {
        write: true,
        create_new: true,
        ..Default::default()
    };
    let file = io.open_async(path, options).await?;
    let file = Arc::new(Mutex::new(AppendFile::new(file, 0)));
    let append_file = Arc::clone(&file);
    tokio::task::spawn_blocking(move || append_file.lock().append_durable(&contents))
        .await
        .map_err(|error| {
            ContextraError::Storage(format!("Temporary MANIFEST write task failed: {error}").into())
        })?
        .map_err(|error| ContextraError::Storage(error.to_string().into()))?;
    let sync_file = Arc::clone(&file);
    tokio::task::spawn_blocking(move || sync_file.lock().sync_all())
        .await
        .map_err(|error| {
            ContextraError::Storage(format!("Temporary MANIFEST sync task failed: {error}").into())
        })?
        .map_err(|error| ContextraError::Storage(error.to_string().into()))?;
    drop(file);
    Ok(())
}

impl Manifest {
    /// Forces an atomic rollover from the state owned by this Manifest.
    ///
    /// Writes live entries into `MANIFEST.new.<pid>.<rand>`, flushes, fsyncs,
    /// atomically renames to `MANIFEST`, and fsyncs the parent directory.
    pub async fn rollover(&self) -> Result<()> {
        let _ = self.maybe_rollover(0).await?;
        Ok(())
    }

    /// Evaluates whether the MANIFEST file size exceeds `threshold_bytes` and performs an atomic
    /// rollover if needed.
    ///
    /// Rollover process:
    /// (a) Write this Manifest's reduced state as a snapshot into a temporary file.
    /// (b) `flush` + `sync_all` on the temporary file.
    /// (c) Atomically `rename` temporary file to `MANIFEST`.
    /// (d) `fsync` the parent directory.
    /// (e) Re-open `MANIFEST` handle in append mode and update `self.file`.
    ///
    /// If an error occurs prior to `rename`, the temporary file is cleaned up and the original `MANIFEST`
    /// remains untouched and valid.
    pub async fn maybe_rollover(&self, threshold_bytes: u64) -> Result<bool> {
        let _operation = self.operation_lock.lock().await;
        if self.is_poisoned() {
            return Err(ContextraError::Storage(
                format!(
                    "Manifest handle for {} is poisoned and cannot roll over",
                    self.path.display()
                )
                .into(),
            ));
        }
        let current_len = self.file.lock().committed_len();
        let state_snapshot = self.state.lock().await.clone();
        let snapshot_frame = state_snapshot.snapshot_frame()?;
        if current_len < threshold_bytes {
            return Ok(false);
        }

        tracing::info!(
            manifest_size = current_len,
            threshold_bytes = threshold_bytes,
            "MANIFEST size threshold exceeded; initiating atomic rollover"
        );

        let parent = self
            .path
            .parent()
            .ok_or_else(|| ContextraError::Storage("Invalid MANIFEST parent directory".into()))?;

        let pid = std::process::id();

        const MAX_ATTEMPTS: usize = 100;
        let mut attempt = 0;
        let tmp_path = loop {
            attempt += 1;
            let counter = crate::util::next_temp_file_counter();
            let path = parent.join(format!("MANIFEST.new.{}.{}", pid, counter));
            if !self.io.exists(&path).await? {
                break path;
            }
            if attempt >= MAX_ATTEMPTS {
                return Err(ContextraError::Storage(
                    format!(
                        "Exhausted {} attempts trying to create temporary MANIFEST file {:?}",
                        MAX_ATTEMPTS, path
                    )
                    .into(),
                ));
            }
        };

        let mut renamed = false;
        let mut rename_attempted = false;
        let mut swap_guard = PoisonOnDrop {
            flag: &self.is_poisoned,
            armed: false,
        };
        let rollover_res: Result<()> = async {
            let mut header = Vec::with_capacity(5);
            header.extend_from_slice(super::core::MANIFEST_HEADER_MAGIC);
            header.push(super::core::CURRENT_MANIFEST_VERSION);
            header.extend_from_slice(&snapshot_frame);
            let mut extra = Vec::new();
            if let Some(fmt) = state_snapshot.store_format() {
                extra.push(crate::manifest::ManifestEntry::StoreFormat { version: fmt });
            }
            if let Some(cp) = state_snapshot.wal_checkpoint_v5() {
                extra.push(crate::manifest::ManifestEntry::WalCheckpointV5(cp));
            }
            extra.extend(state_snapshot.rollover_fused_entries());
            if !extra.is_empty() {
                header.extend_from_slice(&super::entry::encode_batch_frame(&extra)?);
            }

            write_durable_temp(&self.io, &tmp_path, header).await?;

            rename_attempted = true;
            // Abbruchsicherheit (WP-T2): Ab hier zeigt `self.file` womöglich auf die ersetzte
            // Datei. Wird das Future vor dem Handle-Tausch verworfen, vergiftet der Guard.
            swap_guard.armed = true;
            self.io.rename(&tmp_path, &self.path).await.map_err(|e| {
                ContextraError::Storage(
                    format!(
                        "Failed to rename temporary MANIFEST from {:?} to {:?}: {e}",
                        tmp_path, self.path
                    )
                    .into(),
                )
            })?;
            renamed = true;

            let parent = crate::io_seam::parent_dir(&self.path);
            if let Err(e) = self.io.sync_dir(parent).await {
                return Err(crate::io_seam::wrap_replaced_sync_open(&self.path, e));
            }

            let options = VfsOpenOptions {
                read: true,
                write: true,
                ..Default::default()
            };
            let reopened_file = self.io.open_async(&self.path, options).await?;
            let (reopened_file, len) = tokio::task::spawn_blocking(move || {
                let len = reopened_file.len().map_err(ContextraError::Io)?;
                Ok::<_, ContextraError>((reopened_file, len))
            })
            .await
            .map_err(|error| {
                ContextraError::Storage(
                    format!("Reopen MANIFEST metadata task failed: {error}").into(),
                )
            })??;

            self.file.lock().replace_file(reopened_file, len);
            swap_guard.armed = false;
            Ok(())
        }
        .await;

        if let Err(ref e) = rollover_res {
            if rename_attempted {
                self.is_poisoned
                    .store(true, std::sync::atomic::Ordering::SeqCst);
            }
            tracing::error!(
                path = ?self.path,
                tmp_path = ?tmp_path,
                error = %e,
                "MANIFEST rollover failed"
            );
            if !renamed {
                if let Err(clean_err) = self.io.remove_file(&tmp_path).await {
                    if !matches!(clean_err, ContextraError::NotFound(_)) {
                        tracing::warn!(
                            tmp_path = ?tmp_path,
                            error = %clean_err,
                            "Failed to remove temporary MANIFEST file after failed rollover"
                        );
                    }
                }
            }
            rollover_res?;
        }

        tracing::info!(
            path = ?self.path,
            live_entries_count = state_snapshot.live().len(),
            "MANIFEST rollover completed successfully"
        );

        Ok(true)
    }
}

/// Vergiftet das Manifest beim Drop, solange `armed` (Fehler oder Abbruch beim Handle-Tausch).
struct PoisonOnDrop<'a> {
    flag: &'a std::sync::atomic::AtomicBool,
    armed: bool,
}

impl Drop for PoisonOnDrop<'_> {
    fn drop(&mut self) {
        if self.armed {
            self.flag.store(true, std::sync::atomic::Ordering::SeqCst);
        }
    }
}

#[cfg(test)]
mod cancel_tests {
    use super::*;
    use crate::io_seam::RealFs;
    use crate::manifest::ManifestEntry;
    use contextra_ports::vfs::{Vfs, VfsFile};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    /// Hält `sync_dir` an, solange scharf geschaltet: nach dem `rename` des Rollovers.
    #[derive(Default)]
    struct HoldingFs {
        armed: AtomicBool,
        reached: AtomicBool,
    }

    impl Vfs for HoldingFs {
        fn open(&self, p: &Path, o: &VfsOpenOptions) -> Result<Box<dyn VfsFile>> {
            RealFs.open(p, o)
        }
        fn read(&self, p: &Path) -> Result<Vec<u8>> {
            RealFs.read(p)
        }
        fn write_atomic(&self, p: &Path, d: &[u8]) -> Result<()> {
            RealFs.write_atomic(p, d)
        }
        fn create_dir_all(&self, p: &Path) -> Result<()> {
            RealFs.create_dir_all(p)
        }
        fn remove_file(&self, p: &Path) -> Result<()> {
            RealFs.remove_file(p)
        }
        fn rename(&self, f: &Path, t: &Path) -> Result<()> {
            RealFs.rename(f, t)
        }
        fn read_dir(&self, p: &Path) -> Result<Vec<std::path::PathBuf>> {
            RealFs.read_dir(p)
        }
        fn exists(&self, p: &Path) -> Result<bool> {
            RealFs.exists(p)
        }
        fn len(&self, p: &Path) -> Result<u64> {
            RealFs.len(p)
        }
        fn set_readonly(&self, p: &Path) -> Result<()> {
            RealFs.set_readonly(p)
        }
        fn list_dir(&self, p: &Path) -> Result<Vec<String>> {
            RealFs.list_dir(p)
        }
        fn sync_dir(&self, p: &Path) -> Result<()> {
            if self.armed.load(Ordering::SeqCst) {
                self.reached.store(true, Ordering::SeqCst);
                while self.armed.load(Ordering::SeqCst) {
                    std::thread::yield_now();
                }
            }
            RealFs.sync_dir(p)
        }
    }

    fn add(name: &str) -> ManifestEntry {
        ManifestEntry::Add {
            path: name.into(),
            max_tx: 1,
        }
    }

    /// Nach einem zwischen `rename` und Handle-Tausch abgebrochenen Rollover darf kein
    /// Append mehr als erfolgreich gelten, der beim nächsten Laden fehlt.
    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn cancelled_rollover_never_loses_acknowledged_appends() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("MANIFEST");
        let fs = Arc::new(HoldingFs::default());
        let manifest = Arc::new(
            Manifest::open_with_io(&path, StoreIo::new(Arc::clone(&fs) as Arc<dyn Vfs>))
                .await
                .expect("open"),
        );
        manifest.append(&add("sst-a.sst")).await.expect("append");

        fs.armed.store(true, Ordering::SeqCst);
        let task = tokio::spawn({
            let manifest = Arc::clone(&manifest);
            async move { manifest.maybe_rollover(0).await }
        });
        while !fs.reached.load(Ordering::SeqCst) {
            tokio::task::yield_now().await;
        }
        task.abort();
        assert!(task.await.expect_err("aborted").is_cancelled());
        fs.armed.store(false, Ordering::SeqCst);

        let acknowledged = manifest.append(&add("sst-b.sst")).await.is_ok();
        let live = Manifest::load(&path).await.expect("load");
        let has_b = Manifest::reconstruct_valid_sstables(&live)
            .iter()
            .any(|(p, _)| p.ends_with("sst-b.sst"));
        assert!(
            !acknowledged || has_b,
            "bestätigter Append nach abgebrochenem Rollover verloren"
        );
    }

    /// WPS-04: Rollover nach einem Purge-Eintrag ohne Segmente darf die alte Segmentkette nicht
    /// zum vollständigen Stand bei `applied_seq` machen (sonst fehlten beim Restore Commits).
    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[tokio::test]
    async fn rollover_keeps_segment_state_behind_applied_seq() {
        use crate::manifest::{state::ManifestState, FusedFlushArtifacts};
        use contextra_types::CommitSeq;
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("MANIFEST");
        let manifest = Manifest::open(&path).await.expect("open");
        let arts = FusedFlushArtifacts {
            time_index_file: Some("time_index-5.bin".into()),
            ..Default::default()
        };
        for (seq, a) in [(5, arts.clone()), (7, FusedFlushArtifacts::default())] {
            manifest
                .append(&ManifestEntry::FusedFlush {
                    applied_seq: CommitSeq::from_wire(seq),
                    sst_files: Vec::new(),
                    artifacts: a,
                })
                .await
                .expect("append");
        }
        manifest.rollover().await.expect("rollover");
        let st = ManifestState::from_entries(&Manifest::load(&path).await.expect("load"))
            .expect("state");
        assert_eq!(st.applied_seq(), CommitSeq::from_wire(7));
        assert_eq!(st.latest_artifacts(), &arts);
        assert_eq!(
            st.restorable_views_seq(),
            None,
            "Segmentstand 5 gilt nach Rollover fälschlich als Stand 7"
        );
    }
}
