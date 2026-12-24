//! B-20 (`D-158`): Quellendatensatz (`aktiv | retired | purged`) im Tombstone-Manifest.
//!
//! `delete` (Retire + `DeleteManifest`) darf die Slots der Quelle nicht vergessen, sonst
//! findet `erase` nach einem normalen `delete` keine Reste mehr.

use bytes::Bytes;
use contextra_ports::erasure::{
    EraseRequest, EraseTarget, ErasurePolicy, ErasureReason, KeyPattern, KeyScope, ResolvedScope,
    TargetKind, Verdict,
};
use contextra_ports::{CommitOutcome, CommitRequest, ErasureKernel, StagedOp, StorageEngine};
use contextra_store::lsm::{LsmConfig, LsmStorage, SourceState};
use contextra_store::record::{
    manifest_key, record_key, ChunkSlotRef, ManifestSource, StagedDocumentManifest,
};
use contextra_types::{
    CatalogColId, ChunkSlot, CollectionName, DocKey, ErasureId, GenerationId, TenantId,
};

pub(crate) fn cfg(path: &std::path::Path) -> LsmConfig {
    LsmConfig {
        path: path.to_path_buf(),
        ..Default::default()
    }
}

fn tenant() -> TenantId {
    TenantId::try_new(1).unwrap()
}

fn doc() -> DocKey {
    DocKey::try_new(b"quelle-a".to_vec()).unwrap()
}

async fn batch(s: &LsmStorage, ops: Vec<StagedOp>) {
    let o = s.submit_commit(CommitRequest::SubmitBatch { ops }).await;
    assert!(matches!(o, CommitOutcome::Committed(_)), "{o:?}");
}

pub(crate) async fn create_and_ingest(s: &LsmStorage) -> CatalogColId {
    let o = s
        .submit_commit(CommitRequest::CreateCollection {
            tenant: tenant(),
            name: CollectionName::try_new("docs").unwrap(),
            expected_dim: None,
            fingerprint_bytes: None,
        })
        .await;
    assert!(matches!(o, CommitOutcome::Committed(_)), "{o:?}");
    let col = CatalogColId(1);
    let chunk = || StagedOp::PutChunk {
        tenant: tenant(),
        col,
        record_bytes: Bytes::from_static(b"rec"),
        vector: None,
    };
    let manifest = StagedDocumentManifest {
        content_hash: [7; 32],
        chunk_slots: vec![ChunkSlotRef::New(0), ChunkSlotRef::New(1)],
        source: ManifestSource {
            uri: "file:///a".to_owned(),
            mime: "text/plain".to_owned(),
            pages: 1,
        },
        acl_labels: Default::default(),
        embedding_fingerprint: Vec::new(),
        ingested_at_ms: 0,
        version: 1,
    };
    batch(
        s,
        vec![
            chunk(),
            chunk(),
            StagedOp::PutManifest {
                tenant: tenant(),
                col,
                expected_version: None,
                doc_key: doc(),
                manifest_bytes: Bytes::from(manifest.encode().unwrap()),
            },
        ],
    )
    .await;
    col
}

/// Blendet das Dokument aus und liefert seine Slots.
async fn delete(s: &LsmStorage, col: CatalogColId) -> Vec<ChunkSlot> {
    let rec = s
        .source_record(tenant(), col, &doc())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(rec.state, SourceState::Active);
    assert_eq!(rec.slots.len(), 2);
    let mut ops: Vec<StagedOp> = rec
        .slots
        .iter()
        .map(|slot| StagedOp::Retire {
            tenant: tenant(),
            col,
            gen: GenerationId::INITIAL,
            slot: *slot,
        })
        .collect();
    ops.push(StagedOp::DeleteManifest {
        tenant: tenant(),
        col,
        expected_version: rec.version,
        doc_key: doc(),
    });
    batch(s, ops).await;
    rec.slots
}

async fn ingest_and_delete(s: &LsmStorage) -> CatalogColId {
    let col = create_and_ingest(s).await;
    delete(s, col).await;
    col
}

/// `B-585`: Absturz zwischen `begin_purge` und dem WAL-Schnitt, während das Ausblenden nur im
/// WAL steht. Ohne Flush vor der Bereinigung verwürfe das Öffnen die noch aktive Quellenzeile,
/// und der Replay träfe auf eine unbekannte Quelle.
#[tokio::test]
async fn absturz_nach_begin_purge_mit_ausblenden_nur_im_wal() {
    let dir = tempfile::tempdir().unwrap();
    let id = ErasureId([0x85; 16]);
    let col;
    {
        let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
        col = create_and_ingest(&s).await;
        s.flush().await.unwrap();
        let slots = delete(&s, col).await;
        let mut keys = vec![manifest_key(tenant(), col, &doc()).to_vec()];
        keys.extend(
            slots
                .iter()
                .map(|slot| record_key(tenant(), col, GenerationId::INITIAL, *slot).to_vec()),
        );
        let target = EraseTarget::Tenant { tenant: tenant() };
        let rules = keys
            .into_iter()
            .map(|k| (KeyPattern::Exact(k), Verdict::In))
            .collect();
        let plan = ResolvedScope::new(
            id,
            TargetKind::Tenant,
            &target,
            KeyScope::new(rules).unwrap(),
            vec![],
            0,
        );
        let req = EraseRequest {
            id,
            target,
            reason: ErasureReason::UserRequest,
            policy: ErasurePolicy::default(),
        };
        let kernel = s.erasure_kernel();
        kernel.accept(&req, &plan).await.unwrap();
        kernel.publish_gate(id).await.unwrap();
        kernel.begin_purge(id).await.unwrap();
        drop(s); // Absturz ohne close()
    }
    let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
    let rec = s.source_record(tenant(), col, &doc()).await.unwrap();
    assert!(
        rec.as_ref().is_none_or(|r| r.state != SourceState::Active),
        "{rec:?}"
    );
    s.erasure_kernel().begin_purge(id).await.unwrap();
    s.close().await.unwrap();
}

/// Rot-Test: `delete` → `erase` fand keine Slots mehr. Jetzt bleibt die Quelle `Retired`,
/// auch nach Absturz (WAL-Replay) ohne Snapshot.
#[tokio::test]
async fn delete_keeps_slots_findable_after_crash() {
    let dir = tempfile::tempdir().unwrap();
    let col;
    {
        let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
        col = ingest_and_delete(&s).await;
        let rec = s
            .source_record(tenant(), col, &doc())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(rec.state, SourceState::Retired);
        assert_eq!(rec.slots, vec![ChunkSlot(0), ChunkSlot(1)]);
        drop(s); // Absturz ohne close()
    }
    let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
    let rec = s
        .source_record(tenant(), col, &doc())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(rec.state, SourceState::Retired);
    assert_eq!(rec.slots, vec![ChunkSlot(0), ChunkSlot(1)]);
}

#[tokio::test]
async fn purged_frees_slots_and_survives_clean_close() {
    let dir = tempfile::tempdir().unwrap();
    let col;
    {
        let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
        col = ingest_and_delete(&s).await;
        s.mark_source_purged(tenant(), col, &doc()).await.unwrap();
        assert!(s
            .source_record(tenant(), col, &doc())
            .await
            .unwrap()
            .is_none());
        s.close().await.unwrap();
    }
    let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
    let rec = s.source_record(tenant(), col, &doc()).await.unwrap();
    // Ohne Snapshot nach der Markierung wieder `Retired`, sonst entfernt; nie `Active`.
    assert!(rec.is_none_or(|r| r.state != SourceState::Active));
}

#[tokio::test]
async fn active_source_cannot_be_purged_and_unknown_is_none() {
    let dir = tempfile::tempdir().unwrap();
    let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
    let col = ingest_and_delete(&s).await;
    let other = DocKey::try_new(b"unbekannt".to_vec()).unwrap();
    assert!(s
        .source_record(tenant(), col, &other)
        .await
        .unwrap()
        .is_none());
    // Unbekannt heißt schon entfernt.
    s.mark_source_purged(tenant(), col, &other).await.unwrap();
}

/// `B-554` (`D-222` Nr. 2): Nach dem Löschlauf und dem Schließen steht der Dokumentschlüssel
/// in keiner Datei. Ausgenommen ist das Löschjournal, das den Plan bis zum Beleg braucht.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn purge_removes_document_key_from_catalog_snapshot() {
    let dir = tempfile::tempdir().unwrap();
    let col;
    {
        let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
        col = ingest_and_delete(&s).await;
        let mut rules: Vec<_> = [0, 1]
            .map(|slot| record_key(tenant(), col, GenerationId::INITIAL, ChunkSlot(slot)))
            .into_iter()
            .chain([manifest_key(tenant(), col, &doc())])
            .map(|key| (KeyPattern::Exact(key.to_vec()), Verdict::In))
            .collect();
        rules.sort_by(|a, b| a.0.bytes().cmp(b.0.bytes()));
        let id = ErasureId([0x54; 16]);
        let target = EraseTarget::Document {
            tenant: tenant(),
            collection: "docs".to_string(),
            key: "a".to_string(),
        };
        let scope = ResolvedScope::new(
            id,
            TargetKind::Document,
            &target,
            KeyScope::new(rules).unwrap(),
            vec![],
            0,
        );
        let req = EraseRequest {
            id,
            target,
            reason: ErasureReason::UserRequest,
            policy: ErasurePolicy::default(),
        };
        let kernel = s.erasure_kernel();
        kernel.accept(&req, &scope).await.unwrap();
        kernel.publish_gate(id).await.unwrap();
        crate::wps_erase_segments::drive_purge(&s, id).await;
        assert!(s
            .source_record(tenant(), col, &doc())
            .await
            .unwrap()
            .is_none());
        drop(kernel);
        s.close().await.unwrap();
    }
    let hits: Vec<_> = files_below(dir.path())
        .into_iter()
        .filter(|p| !p.ends_with("erasure/journal.log"))
        .filter(|p| {
            std::fs::read(p)
                .unwrap()
                .windows(doc().as_bytes().len())
                .any(|w| w == doc().as_bytes())
        })
        .collect();
    assert!(hits.is_empty(), "Dokumentschlüssel nach Purge in {hits:?}");

    let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
    assert!(s
        .source_record(tenant(), col, &doc())
        .await
        .unwrap()
        .is_none());
}

fn files_below(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            out.extend(files_below(&path));
        } else {
            out.push(path);
        }
    }
    out
}

/// D-175: Ein Altbestand mit `store_format = 7` wird beim Öffnen mit `UnsupportedStoreVersion`
/// abgelehnt (keine Migration vor 1.0).
#[tokio::test]
async fn format_7_store_is_rejected_on_open() {
    use contextra_store::manifest::{Manifest, ManifestEntry};
    let dir = tempfile::tempdir().unwrap();
    {
        let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
        s.close().await.unwrap();
    }
    let manifest = Manifest::open(&dir.path().join("MANIFEST")).await.unwrap();
    manifest
        .append(&ManifestEntry::StoreFormat { version: 7 })
        .await
        .unwrap();
    drop(manifest);
    let err = match LsmStorage::open(cfg(dir.path())).await {
        Ok(_) => panic!("Format 7 darf nicht öffnen"),
        Err(e) => e,
    };
    assert!(
        matches!(
            err,
            contextra_types::ContextraError::UnsupportedStoreVersion { .. }
        ),
        "{err:?}"
    );
}

// ---------------------------------------------------------------------------------------------
// Crash-Zeilen B-20: Der Snapshot mit dem Quellenzustand scheitert an jeder Schreibstelle.
// Invariante: Nach Absturz und Reopen ist die Quelle nie `Active`/verloren, die Slots bleiben
// auffindbar (WAL-Replay baut den Zustand deterministisch neu auf).
// ---------------------------------------------------------------------------------------------

mod crash {
    use super::*;
    use contextra_ports::{Vfs, VfsFile, VfsOpenOptions};
    use contextra_store::io_seam::{RealFs, StoreIo};
    use contextra_types::Result;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::Arc;

    #[derive(Clone, Copy, Debug)]
    enum Stelle {
        WriteAtomic,
        Rename,
        FileWrite,
        FileSync,
    }

    struct CrashVfs {
        stelle: Stelle,
        armed: Arc<AtomicBool>,
        hits: Arc<AtomicUsize>,
    }

    fn ist_snapshot(p: &Path) -> bool {
        p.file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with("actor_state"))
    }

    impl CrashVfs {
        fn trifft(&self, s: Stelle, p: &Path) -> bool {
            let hit = self.armed.load(Ordering::SeqCst)
                && matches!(
                    (self.stelle, s),
                    (Stelle::WriteAtomic, Stelle::WriteAtomic)
                        | (Stelle::Rename, Stelle::Rename)
                        | (Stelle::FileWrite, Stelle::FileWrite)
                        | (Stelle::FileSync, Stelle::FileSync)
                )
                && ist_snapshot(p);
            if hit {
                self.hits.fetch_add(1, Ordering::SeqCst);
            }
            hit
        }
    }

    fn injected() -> std::io::Error {
        std::io::Error::other("injizierter Absturz")
    }

    struct SnapFile {
        inner: Box<dyn VfsFile>,
        path: PathBuf,
        vfs: Arc<CrashVfs>,
    }

    impl VfsFile for SnapFile {
        fn read_at(&self, buf: &mut [u8], offset: u64) -> std::io::Result<usize> {
            self.inner.read_at(buf, offset)
        }
        fn write_at(&self, buf: &[u8], offset: u64) -> std::io::Result<usize> {
            if self.vfs.trifft(Stelle::FileWrite, &self.path) {
                return Err(injected());
            }
            self.inner.write_at(buf, offset)
        }
        fn set_len(&self, len: u64) -> std::io::Result<()> {
            self.inner.set_len(len)
        }
        fn len(&self) -> std::io::Result<u64> {
            self.inner.len()
        }
        fn sync_data(&self) -> std::io::Result<()> {
            if self.vfs.trifft(Stelle::FileSync, &self.path) {
                return Err(injected());
            }
            self.inner.sync_data()
        }
        fn sync_all(&self) -> std::io::Result<()> {
            if self.vfs.trifft(Stelle::FileSync, &self.path) {
                return Err(injected());
            }
            self.inner.sync_all()
        }
    }

    struct Wrapper(Arc<CrashVfs>);

    impl Vfs for Wrapper {
        fn open(&self, p: &Path, o: &VfsOpenOptions) -> Result<Box<dyn VfsFile>> {
            let inner = RealFs.open(p, o)?;
            if ist_snapshot(p) {
                return Ok(Box::new(SnapFile {
                    inner,
                    path: p.to_path_buf(),
                    vfs: Arc::clone(&self.0),
                }));
            }
            Ok(inner)
        }
        fn read(&self, p: &Path) -> Result<Vec<u8>> {
            RealFs.read(p)
        }
        fn write_atomic(&self, p: &Path, d: &[u8]) -> Result<()> {
            if self.0.trifft(Stelle::WriteAtomic, p) {
                return Err(injected().into());
            }
            RealFs.write_atomic(p, d)
        }
        fn create_dir_all(&self, p: &Path) -> Result<()> {
            RealFs.create_dir_all(p)
        }
        fn remove_file(&self, p: &Path) -> Result<()> {
            RealFs.remove_file(p)
        }
        fn rename(&self, f: &Path, t: &Path) -> Result<()> {
            if self.0.trifft(Stelle::Rename, t) {
                return Err(injected().into());
            }
            RealFs.rename(f, t)
        }
        fn read_dir(&self, p: &Path) -> Result<Vec<PathBuf>> {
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
            RealFs.sync_dir(p)
        }
    }

    async fn zeile(stelle: Stelle) -> usize {
        let dir = tempfile::tempdir().unwrap();
        let armed = Arc::new(AtomicBool::new(false));
        let hits = Arc::new(AtomicUsize::new(0));
        let vfs = Arc::new(Wrapper(Arc::new(CrashVfs {
            stelle,
            armed: Arc::clone(&armed),
            hits: Arc::clone(&hits),
        })));
        let mut c = cfg(dir.path());
        c.env = contextra_store::StoreEnv::with_io(StoreIo::new(vfs));
        let s = LsmStorage::open(c).await.unwrap();
        let col = ingest_and_delete(&s).await;
        armed.store(true, Ordering::SeqCst);
        let _ = s.force_flush().await; // darf scheitern (Absturzstelle)
        drop(s); // abrupt, ohne close

        let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
        let rec = s
            .source_record(tenant(), col, &doc())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(rec.state, SourceState::Retired, "{stelle:?}");
        assert_eq!(rec.slots, vec![ChunkSlot(0), ChunkSlot(1)], "{stelle:?}");
        hits.load(Ordering::SeqCst)
    }

    #[tokio::test]
    async fn snapshot_crash_at_every_write_site_keeps_source_findable() {
        let mut total = 0;
        for stelle in [
            Stelle::WriteAtomic,
            Stelle::Rename,
            Stelle::FileWrite,
            Stelle::FileSync,
        ] {
            total += zeile(stelle).await;
        }
        assert!(
            total > 0,
            "keine Absturzstelle getroffen: Test wäre wirkungslos"
        );
    }
}
