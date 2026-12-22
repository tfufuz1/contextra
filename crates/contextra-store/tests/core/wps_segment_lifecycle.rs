//! WPS-01: Rot-Tests für den Segment-Lebenszyklus (`SB-01`…`SB-05`, `SB-07`).
//!
//! Jeder Test nagelt eine fehlende Kernzusage fest, bevor der Produktionscode geändert wird:
//! - `T-SEG-1`: Reopen nach Flush stellt Vektor-/Text-Sichten aus Segmenten wieder her (`SB-01`/`02`).
//! - `T-GC-1`: Verzeichnisgröße bleibt über N Flushes bei konstantem Bestand begrenzt (`SB-03`).
//! - `T-GATE-1`: G1-gesperrter Slot schreibt keine Nutzbytes in Segmente (`SB-05`, `D-99`).
//! - `T-ENC-1`: Abgeleitete Dateien enthalten in verschlüsselten Stores keinen Klartext (`SB-07`, E-2).
//! - `T-INV-1`: Verwaiste abgeleitete Dateien, überholte WAL-Segmente und Quarantäne-Inhalt werden
//!   beim Öffnen inventarisiert (`I-STO-7`, `D-91`).

use bytes::Bytes;
use contextra_ports::{
    ApplyInvariantViolation, CatalogColId, CommitApplier, CommitOutcome, CommitRequest,
    DurableBatch, FrozenCollectionView, FrozenViews, NoopCommitApplier, StagedOp, WalOp,
};
use contextra_store::{LsmConfig, LsmStorage};
use contextra_types::{ChunkSlot, CollectionName, CommitSeq, GenerationId, Result, TenantId};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use tempfile::tempdir;

type VecKey = (TenantId, CatalogColId, ChunkSlot);
type ColVectors = Vec<(ChunkSlot, u32, Vec<f32>)>;

#[derive(Default)]
struct RecordingVectorApplier {
    vectors: Mutex<BTreeMap<VecKey, (u32, Vec<f32>)>>,
    postings: Mutex<BTreeMap<String, Vec<(ChunkSlot, u32)>>>,
}

impl CommitApplier for RecordingVectorApplier {
    fn apply_batch(
        &self,
        batch: &DurableBatch,
    ) -> std::result::Result<(), ApplyInvariantViolation> {
        let mut vecs = self.vectors.lock().unwrap();
        let mut posts = self.postings.lock().unwrap();
        for op in &batch.ops {
            match op {
                WalOp::PutVector {
                    tenant,
                    col,
                    slot,
                    dim,
                    values,
                } => {
                    vecs.insert((*tenant, *col, *slot), (*dim, values.clone()));
                }
                WalOp::PutRecord {
                    slot, record_bytes, ..
                } => {
                    if let Ok(text) = std::str::from_utf8(record_bytes) {
                        for tok in text.split_whitespace() {
                            posts.entry(tok.to_string()).or_default().push((*slot, 1));
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn restore(&self, views: &FrozenViews) -> Result<()> {
        let mut vecs = self.vectors.lock().unwrap();
        let mut posts = self.postings.lock().unwrap();
        for c in &views.collections {
            for (slot, dim, values) in &c.vectors {
                vecs.insert((c.tenant, c.col, *slot), (*dim, values.clone()));
            }
            for (term, list) in &c.text_postings {
                posts
                    .entry(term.clone())
                    .or_default()
                    .extend(list.iter().copied());
            }
        }
        Ok(())
    }

    fn freeze_at(&self, seq: CommitSeq) -> Result<FrozenViews> {
        let vecs = self.vectors.lock().unwrap();
        let posts = self.postings.lock().unwrap();
        let mut by_col: BTreeMap<(TenantId, CatalogColId), ColVectors> = BTreeMap::new();
        for ((t, c, s), (d, v)) in vecs.iter() {
            by_col
                .entry((*t, *c))
                .or_default()
                .push((*s, *d, v.clone()));
        }
        let mut collections = Vec::new();
        for ((tenant, col), vectors) in by_col {
            let max_slot = vectors
                .iter()
                .map(|(s, _, _)| s.as_u32())
                .max()
                .unwrap_or(0);
            let doc_lengths: Vec<(ChunkSlot, u32)> =
                vectors.iter().map(|(s, _, _)| (*s, 1)).collect();
            let text_postings: Vec<(String, Vec<(ChunkSlot, u32)>)> =
                posts.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
            collections.push(FrozenCollectionView {
                tenant,
                col,
                gen: GenerationId(0),
                next_slot: max_slot.saturating_add(1),
                vis_entries: vectors
                    .iter()
                    .map(|(s, _, _)| (*s, CommitSeq::from_wire(1), None))
                    .collect(),
                vectors,
                doc_lengths,
                text_postings,
                hnsw_snapshot: None,
                text_analyzer_fp: None,
            });
        }
        Ok(FrozenViews { seq, collections })
    }
}

/// T-SEG-1: Nach `force_flush` + `close` + `reopen` müssen Sichten ≤ `S` im Applier ankommen.
#[tokio::test]
async fn t_seg_1_reopen_restores_views_from_segments() {
    let dir = tempdir().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };

    let applier1 = Arc::new(RecordingVectorApplier::default());
    {
        let store = LsmStorage::open_with_applier(cfg.clone(), applier1.clone())
            .await
            .unwrap();
        let name = CollectionName::try_new("seg_restore").unwrap();
        let c = store
            .submit_commit(CommitRequest::CreateCollection {
                tenant: TenantId::SYSTEM,
                name,
                expected_dim: None,
                fingerprint_bytes: None,
            })
            .await;
        assert!(matches!(c, CommitOutcome::Committed(_)));
        let b = store
            .submit_commit(CommitRequest::BindFingerprint {
                tenant: TenantId::SYSTEM,
                col: CatalogColId(1),
                dim: 4,
                fingerprint_bytes: Bytes::from_static(b"fp-4d"),
            })
            .await;
        assert!(matches!(b, CommitOutcome::Committed(_)));

        let o = store
            .submit_commit(CommitRequest::SubmitBatch {
                ops: vec![StagedOp::PutChunk {
                    tenant: TenantId::SYSTEM,
                    col: CatalogColId(1),
                    record_bytes: Bytes::from_static(b"alpha beta gamma"),
                    vector: Some((4, vec![0.25, 0.5, 0.75, 1.0])),
                }],
            })
            .await;
        assert!(matches!(o, CommitOutcome::Committed(_)));
        store.force_flush().await.unwrap();
        store.close().await.unwrap();
    }

    let applier2 = Arc::new(RecordingVectorApplier::default());
    let reopened = LsmStorage::open_with_applier(cfg, applier2.clone())
        .await
        .unwrap();
    let restored_vecs = applier2.vectors.lock().unwrap().len();
    assert_eq!(
        restored_vecs, 1,
        "T-SEG-1: nach Reopen müssen Vektoren <= S aus Segmenten im Applier ankommen"
    );
    assert!(
        reopened.open_report().segments_loaded > 0,
        "T-SEG-1: OpenReport"
    );
    reopened.close().await.unwrap();
}

/// T-GC-1: Bei konstantem Bestand darf die Anzahl der Segmentdateien über 10 Flushes nicht unbegrenzt wachsen.
#[tokio::test]
async fn t_gc_1_data_dir_bounded_after_n_flushes() {
    let dir = tempdir().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let applier = Arc::new(RecordingVectorApplier::default());
    let store = LsmStorage::open_with_applier(cfg, applier).await.unwrap();
    let name = CollectionName::try_new("gc_bound").unwrap();
    assert!(matches!(
        store
            .submit_commit(CommitRequest::CreateCollection {
                tenant: TenantId::SYSTEM,
                name,
                expected_dim: None,
                fingerprint_bytes: None,
            })
            .await,
        CommitOutcome::Committed(_)
    ));
    assert!(matches!(
        store
            .submit_commit(CommitRequest::BindFingerprint {
                tenant: TenantId::SYSTEM,
                col: CatalogColId(1),
                dim: 4,
                fingerprint_bytes: Bytes::from_static(b"fp-4d"),
            })
            .await,
        CommitOutcome::Committed(_)
    ));
    assert!(matches!(
        store
            .submit_commit(CommitRequest::SubmitBatch {
                ops: vec![StagedOp::PutChunk {
                    tenant: TenantId::SYSTEM,
                    col: CatalogColId(1),
                    record_bytes: Bytes::from_static(b"constant payload"),
                    vector: Some((4, vec![1.0, 2.0, 3.0, 4.0])),
                }],
            })
            .await,
        CommitOutcome::Committed(_)
    ));

    for i in 0u32..10 {
        let _ = store
            .submit_commit(CommitRequest::SubmitBatch {
                ops: vec![StagedOp::KvPut {
                    key: Bytes::from(format!("tick:{i}")),
                    value: Bytes::from_static(b"1"),
                }],
            })
            .await;
        store.force_flush().await.unwrap();
    }

    let seg_files: Vec<String> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| {
            n.ends_with(".vseg")
                || n.ends_with(".tseg")
                || n.ends_with(".csg")
                || n.starts_with("hnsw-")
        })
        .collect();

    store.close().await.unwrap();
    assert!(
        seg_files.len() <= 4,
        "T-GC-1: Segmentdateien wachsen unbegrenzt ({}): {seg_files:?}",
        seg_files.len()
    );
}

/// T-ENC-1: In einem verschlüsselten Store dürfen abgeleitete Dateien keine Klartext-Terme enthalten (E-2).
#[tokio::test]
async fn t_enc_1_encrypted_store_segments_contain_no_plaintext_terms() {
    let dir = tempdir().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        encryption_passphrase: Some(std::sync::Arc::new(contextra_crypto::SecretString::new(
            "super-secret-passphrase-123".to_string(),
        ))),
        ..Default::default()
    };
    let applier = Arc::new(RecordingVectorApplier::default());
    let store = LsmStorage::open_with_applier(cfg, applier).await.unwrap();
    let name = CollectionName::try_new("enc_seg").unwrap();
    assert!(matches!(
        store
            .submit_commit(CommitRequest::CreateCollection {
                tenant: TenantId::SYSTEM,
                name,
                expected_dim: None,
                fingerprint_bytes: None,
            })
            .await,
        CommitOutcome::Committed(_)
    ));
    assert!(matches!(
        store
            .submit_commit(CommitRequest::BindFingerprint {
                tenant: TenantId::SYSTEM,
                col: CatalogColId(1),
                dim: 4,
                fingerprint_bytes: Bytes::from_static(b"fp-4d"),
            })
            .await,
        CommitOutcome::Committed(_)
    ));
    let canary = "CANARY_SECRET_TERM_99887766";
    assert!(matches!(
        store
            .submit_commit(CommitRequest::SubmitBatch {
                ops: vec![StagedOp::PutChunk {
                    tenant: TenantId::SYSTEM,
                    col: CatalogColId(1),
                    record_bytes: Bytes::from(canary.as_bytes().to_vec()),
                    vector: Some((4, vec![1.0, 2.0, 3.0, 4.0])),
                }],
            })
            .await,
        CommitOutcome::Committed(_)
    ));
    store.force_flush().await.unwrap();
    store.close().await.unwrap();
    drop(store);

    for entry in std::fs::read_dir(dir.path()).unwrap().flatten() {
        let path = entry.path();
        if path.is_file() {
            let bytes = std::fs::read(&path).unwrap();
            let found = bytes.windows(canary.len()).any(|w| w == canary.as_bytes());
            assert!(
                !found,
                "T-ENC-1: Klartext-Canary in verschlüsseltem Store gefunden in {:?}",
                path.file_name()
            );
            // WPS-09 Teil B: Der Collection-Name steht im Aktor-Zustand; auch er nie im Klartext.
            // Ausnahme SST: Index-/Metadaten-Schlüssel sind dort noch Klartext (Befund SB-22).
            let col_name = b"enc_seg";
            assert!(
                path.extension().is_some_and(|e| e == "sst")
                    || !bytes.windows(col_name.len()).any(|w| w == col_name),
                "WPS-09 B: Collection-Name im Klartext in {:?}",
                path.file_name()
            );
        }
    }
    let names: Vec<String> = std::fs::read_dir(dir.path())
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    for prefix in ["actor_state-", "time_index-"] {
        let f = names
            .iter()
            .find(|n| n.starts_with(prefix))
            .unwrap_or_else(|| panic!("{prefix}-Datei fehlt: {names:?}"));
        let head = std::fs::read(dir.path().join(f)).unwrap();
        assert!(head.starts_with(b"CSB1"), "{f}: keine AEAD-Hülle");
    }
    // Wiederöffnen liest beide Dateien über die Hülle.
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        encryption_passphrase: Some(std::sync::Arc::new(contextra_crypto::SecretString::new(
            "super-secret-passphrase-123".to_string(),
        ))),
        ..Default::default()
    };
    let store = LsmStorage::open_with_applier(cfg, Arc::new(RecordingVectorApplier::default()))
        .await
        .unwrap();
    store.close().await.unwrap();
}

/// T-INV-1: Verwaiste abgeleitete Dateien im Datenverzeichnis werden beim Öffnen bereinigt.
#[tokio::test]
async fn t_inv_1_data_dir_inventory_cleans_orphan_derived_files() {
    let dir = tempdir().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    {
        let store = LsmStorage::open_with_applier(cfg.clone(), Arc::new(NoopCommitApplier))
            .await
            .unwrap();
        store.close().await.unwrap();
    }

    let orphan = dir
        .path()
        .join("vec-t0-c1-g0-s00000000000000000099-p0000.vseg");
    std::fs::write(&orphan, b"orphan-segment-bytes").unwrap();
    assert!(orphan.exists());

    let reopened = LsmStorage::open_with_applier(cfg, Arc::new(NoopCommitApplier))
        .await
        .unwrap();
    reopened.close().await.unwrap();

    assert!(
        !orphan.exists(),
        "T-INV-1: verwaiste abgeleitete Datei muss beim Öffnen gelöscht werden"
    );
}

/// T-INV-1 (WAL): Ein WAL-Segment unter dem Checkpoint (Absturz zwischen Manifest und Unlink)
/// verschwindet beim Öffnen, nicht erst beim nächsten Flush. Der Report zählt es.
#[tokio::test]
async fn t_inv_1_open_removes_wal_segments_below_checkpoint() {
    let dir = tempdir().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    {
        let store = LsmStorage::open(cfg.clone()).await.unwrap();
        seed_one_chunk_and_flush(&store).await;
        store.close().await.unwrap();
    }
    let stale = dir.path().join("wal_000001.wal");
    assert!(!stale.exists(), "Vorbedingung: Segment 1 schon abgeräumt");
    std::fs::write(&stale, b"Rest eines abgebrochenen Laufs").unwrap();

    let reopened = LsmStorage::open(cfg).await.unwrap();
    assert!(
        !stale.exists(),
        "T-INV-1: WAL-Segment unter dem Checkpoint muss beim Öffnen entfernt werden"
    );
    assert_eq!(reopened.open_report().stale_wal_deleted, 1);
    reopened.close().await.unwrap();
}

/// T-INV-1 (Quarantäne): Inhalt von `quarantine/` und `wal.quarantine/` wird nie still
/// gelöscht, aber im `OpenReport` gezählt (`D-91`: sichtbar für `status`/`doctor`).
#[tokio::test]
async fn t_inv_1_open_reports_quarantine_files() {
    let dir = tempdir().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    LsmStorage::open(cfg.clone())
        .await
        .unwrap()
        .close()
        .await
        .unwrap();
    for sub in ["quarantine", "wal.quarantine"] {
        std::fs::create_dir_all(dir.path().join(sub)).unwrap();
        std::fs::write(dir.path().join(sub).join("beweis.bin"), b"canary").unwrap();
    }
    let reopened = LsmStorage::open(cfg).await.unwrap();
    assert_eq!(reopened.open_report().quarantine_files, 2);
    assert!(dir.path().join("quarantine/beweis.bin").exists());
    assert!(dir.path().join("wal.quarantine/beweis.bin").exists());
    reopened.close().await.unwrap();
}

/// Legt Collection, Fingerprint und einen Chunk an und erzwingt einen Flush.
async fn seed_one_chunk_and_flush(store: &LsmStorage) {
    let name = CollectionName::try_new("seg_seed").unwrap();
    assert!(matches!(
        store
            .submit_commit(CommitRequest::CreateCollection {
                tenant: TenantId::SYSTEM,
                name,
                expected_dim: None,
                fingerprint_bytes: None,
            })
            .await,
        CommitOutcome::Committed(_)
    ));
    assert!(matches!(
        store
            .submit_commit(CommitRequest::BindFingerprint {
                tenant: TenantId::SYSTEM,
                col: CatalogColId(1),
                dim: 4,
                fingerprint_bytes: Bytes::from_static(b"fp-4d"),
            })
            .await,
        CommitOutcome::Committed(_)
    ));
    put_one(store, b"alpha beta").await;
    store.force_flush().await.unwrap();
}

async fn put_one(store: &LsmStorage, text: &'static [u8]) {
    assert!(matches!(
        store
            .submit_commit(CommitRequest::SubmitBatch {
                ops: vec![StagedOp::PutChunk {
                    tenant: TenantId::SYSTEM,
                    col: CatalogColId(1),
                    record_bytes: Bytes::from_static(text),
                    vector: Some((4, vec![1.0, 0.0, 0.0, 0.0])),
                }],
            })
            .await,
        CommitOutcome::Committed(_)
    ));
}

/// Zählt `restore`-Stand und jede angewendete `CommitSeq`.
#[derive(Default)]
struct SeqCounter {
    restored: Mutex<Option<CommitSeq>>,
    applied: Mutex<BTreeMap<u64, u32>>,
}

impl CommitApplier for SeqCounter {
    fn apply_batch(
        &self,
        batch: &DurableBatch,
    ) -> std::result::Result<(), ApplyInvariantViolation> {
        *self
            .applied
            .lock()
            .unwrap()
            .entry(batch.commit_seq.as_u64())
            .or_default() += 1;
        Ok(())
    }

    fn restore(&self, views: &FrozenViews) -> Result<()> {
        *self.restored.lock().unwrap() = Some(views.seq);
        Ok(())
    }

    fn freeze_at(&self, seq: CommitSeq) -> Result<FrozenViews> {
        Ok(FrozenViews {
            seq,
            collections: Vec::new(),
        })
    }
}

/// T-SEG-2: Nach Restore bei `S` kommt keine `CommitSeq <= S` mehr an, jede `> S` genau einmal.
#[tokio::test]
async fn t_seg_2_no_double_apply_after_restore() {
    let dir = tempdir().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    {
        let store = LsmStorage::open_with_applier(cfg.clone(), Arc::new(SeqCounter::default()))
            .await
            .unwrap();
        seed_one_chunk_and_flush(&store).await;
        put_one(&store, b"after flush").await;
        // Abrupt fallen lassen: `close` würde den letzten Commit noch in S flushen.
        drop(store);
    }
    let counter = Arc::new(SeqCounter::default());
    let store = LsmStorage::open_with_applier(cfg, counter.clone())
        .await
        .unwrap();
    let s = counter
        .restored
        .lock()
        .unwrap()
        .expect("T-SEG-2: restore muss nach FusedFlush aufgerufen werden")
        .as_u64();
    let applied = counter.applied.lock().unwrap().clone();
    assert!(
        applied.keys().all(|&k| k > s),
        "T-SEG-2: Frames <= S={s} erneut angewendet: {applied:?}"
    );
    assert!(applied.values().all(|&n| n == 1), "T-SEG-2: {applied:?}");
    assert_eq!(
        applied.keys().copied().collect::<Vec<_>>(),
        vec![s + 1],
        "T-SEG-2: genau der Commit nach dem Flush muss nachgespielt werden"
    );
    store.close().await.unwrap();
}

/// T-SEG-3 (`F-01`): Ein beschädigtes Vektorsegment verhindert das Öffnen nicht, ist aber
/// Datenverlust (nicht herleitbar): gemeldet über `lost_vector_segments()`, auch nach Neustarts,
/// und die Datei bleibt in `quarantine/`.
#[tokio::test]
async fn t_seg_3_corrupt_vector_segment_is_reported_as_loss() {
    let dir = tempdir().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    {
        let store =
            LsmStorage::open_with_applier(cfg.clone(), Arc::new(RecordingVectorApplier::default()))
                .await
                .unwrap();
        seed_one_chunk_and_flush(&store).await;
        store.close().await.unwrap();
    }
    let mut segs: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("vec-") && n.ends_with(".csg"))
        })
        .collect();
    segs.sort();
    let seg = segs.into_iter().next().expect("Vektorsegment vorhanden");
    let mut bytes = std::fs::read(&seg).unwrap();
    bytes[100] ^= 0xFF;
    std::fs::write(&seg, bytes).unwrap();

    for round in 0..3 {
        let (store, _) = open_recording(cfg.clone()).await;
        let lost = store.lost_vector_segments();
        assert_eq!(
            lost.len(),
            1,
            "Öffnen {round}: Verlust darf nie still werden"
        );
        assert_eq!(lost[0].tenant, TenantId::SYSTEM);
        assert_eq!(lost[0].col, CatalogColId(1));
        assert_eq!(store.open_report().derived_segments_degraded_total, 0);
        store.close().await.unwrap();
    }
    assert_eq!(
        std::fs::read_dir(dir.path().join("quarantine"))
            .unwrap()
            .count(),
        1,
        "beschädigte Datei bleibt in Quarantäne"
    );
}

fn segment_files(dir: &std::path::Path, prefix: &str) -> Vec<std::path::PathBuf> {
    let mut segs: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(prefix) && n.ends_with(".csg"))
        })
        .collect();
    segs.sort();
    segs
}

async fn open_recording(cfg: LsmConfig) -> (LsmStorage, Arc<RecordingVectorApplier>) {
    let applier = Arc::new(RecordingVectorApplier::default());
    let store = LsmStorage::open_with_applier(cfg, applier.clone())
        .await
        .unwrap();
    (store, applier)
}

/// T-SEG-4 (`F-01`): Ein beschädigtes Text-/Vis-Segment darf die intakten Vektorsegmente nicht
/// mitreißen; Vektoren sind aus den KV-Records nicht herleitbar.
#[tokio::test]
async fn t_seg_4_broken_derived_segment_keeps_vector_segments() {
    let dir = tempdir().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    {
        let (store, _) = open_recording(cfg.clone()).await;
        seed_one_chunk_and_flush(&store).await;
        store.close().await.unwrap();
    }
    let vis = segment_files(dir.path(), "vis-").remove(0);
    let mut bytes = std::fs::read(&vis).unwrap();
    bytes[70] ^= 0xFF;
    std::fs::write(&vis, bytes).unwrap();

    for round in 0..4 {
        let (store, applier) = open_recording(cfg.clone()).await;
        assert!(
            !applier.vectors.lock().unwrap().is_empty(),
            "Öffnen {round}: intakte Vektoren müssen restauriert werden"
        );
        assert!(
            store.derived_rebuild_needed(),
            "Öffnen {round}: ohne neue Kette bleibt der Neuaufbau nötig"
        );
        store.close().await.unwrap();
    }
    assert_eq!(segment_files(dir.path(), "vec-").len(), 1);
}

/// T-SEG-5 (`F-01`): Ein Lesefehler, der keine Beschädigung ist, bricht das Öffnen ab, statt
/// Segmente auszusortieren.
#[tokio::test]
async fn t_seg_5_io_error_is_not_treated_as_corruption() {
    let dir = tempdir().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    {
        let (store, _) = open_recording(cfg.clone()).await;
        seed_one_chunk_and_flush(&store).await;
        store.close().await.unwrap();
    }
    let vec_seg = segment_files(dir.path(), "vec-").remove(0);
    std::fs::remove_file(&vec_seg).unwrap();
    std::fs::create_dir(&vec_seg).unwrap();

    let res = LsmStorage::open_with_applier(cfg, Arc::new(RecordingVectorApplier::default())).await;
    assert!(res.is_err(), "EISDIR ist kein Segmentschaden");
}

/// T-GATE-1 (`D-99`): Ein vom Löschgate gesperrter Slot schreibt keine Nutzbytes in Segmente.
#[tokio::test]
async fn t_gate_1_gated_slot_has_no_payload_in_segment() {
    use contextra_ports::erasure::{
        EraseRequest, EraseTarget, KeyPattern, KeyScope, ResolvedScope, Verdict,
    };
    use contextra_types::{ErasureId, ErasurePolicy, ErasureReason, TargetKind};

    let dir = tempdir().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let store = LsmStorage::open_with_applier(cfg, Arc::new(RecordingVectorApplier::default()))
        .await
        .unwrap();
    let name = CollectionName::try_new("gate_canary").unwrap();
    assert!(matches!(
        store
            .submit_commit(CommitRequest::CreateCollection {
                tenant: TenantId::SYSTEM,
                name,
                expected_dim: None,
                fingerprint_bytes: None,
            })
            .await,
        CommitOutcome::Committed(_)
    ));
    assert!(matches!(
        store
            .submit_commit(CommitRequest::BindFingerprint {
                tenant: TenantId::SYSTEM,
                col: CatalogColId(1),
                dim: 4,
                fingerprint_bytes: Bytes::from_static(b"fp-4d"),
            })
            .await,
        CommitOutcome::Committed(_)
    ));
    let canary = 7_777_777.5f32;
    assert!(matches!(
        store
            .submit_commit(CommitRequest::SubmitBatch {
                ops: vec![StagedOp::PutChunk {
                    tenant: TenantId::SYSTEM,
                    col: CatalogColId(1),
                    record_bytes: Bytes::from_static(b"kanarienvogelterm"),
                    vector: Some((4, vec![canary; 4])),
                }],
            })
            .await,
        CommitOutcome::Committed(_)
    ));

    // Gate über den ganzen Mandanten setzen (Phase Restricted), noch nicht löschen.
    let id = ErasureId([0x61; 16]);
    let prefix = format!("t:{}:", TenantId::SYSTEM.inner()).into_bytes();
    let req = EraseRequest {
        id,
        target: EraseTarget::Tenant {
            tenant: TenantId::SYSTEM,
        },
        reason: ErasureReason::UserRequest,
        policy: ErasurePolicy::default(),
    };
    let plan = ResolvedScope {
        id,
        target_kind: TargetKind::Tenant,
        keys: KeyScope::new(vec![(KeyPattern::Prefix(prefix), Verdict::In)]).unwrap(),
        docs: vec![],
        plan_hash: [0x61; 32],
        unprovenanced: 0,
        expected_layers: Vec::new(),
    };
    let kernel = store.erasure_kernel();
    kernel.accept(&req, &plan).await.unwrap();
    kernel.publish_gate(id).await.unwrap();

    store.force_flush().await.unwrap();

    let needle_vec = canary.to_le_bytes();
    let mut scanned = 0;
    for entry in std::fs::read_dir(dir.path()).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("csg") {
            continue;
        }
        scanned += 1;
        let bytes = std::fs::read(&path).unwrap();
        assert!(
            !bytes.windows(4).any(|w| w == needle_vec),
            "T-GATE-1: Canary-Vektor in {path:?}"
        );
        assert!(
            !bytes.windows(17).any(|w| w == b"kanarienvogelterm"),
            "T-GATE-1: Canary-Term in {path:?}"
        );
    }
    assert!(
        scanned > 0,
        "T-GATE-1: Flush muss Segmente schreiben (vis bleibt)"
    );
    store.close().await.unwrap();
}

/// T-APPLY-3 (WPS-08): Replay über dem RAM-Budget flusht zwischendurch statt das Budget zu
/// überschreiten; der Store öffnet, alle Frames sind eingespielt.
#[tokio::test]
async fn t_apply_3_replay_over_budget_flushes_or_errors() {
    let dir = tempdir().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    // Geschrieben mit Standardbudget, geöffnet mit 256 KiB (Untergrenze bei `max_ram_mb = 0`).
    let small = LsmConfig {
        max_ram_mb: 0,
        ..cfg.clone()
    };
    {
        let store = LsmStorage::open_with_applier(cfg, Arc::new(NoopCommitApplier))
            .await
            .unwrap();
        for i in 0u32..48 {
            let out = store
                .submit_commit(CommitRequest::SubmitBatch {
                    ops: vec![StagedOp::KvPut {
                        key: Bytes::from(format!("big:{i:04}")),
                        value: Bytes::from(vec![0xA5u8; 16 * 1024]),
                    }],
                })
                .await;
            assert!(matches!(out, CommitOutcome::Committed(_)), "{out:?}");
        }
        // Abrupt: das WAL (~768 KiB, dreimal das Budget) muss beim Öffnen nachgespielt werden.
        drop(store);
    }
    let reopened = LsmStorage::open_with_applier(small, Arc::new(NoopCommitApplier))
        .await
        .expect("T-APPLY-3: Replay über Budget muss per Zwischen-Flush gelingen");
    assert!(reopened.open_report().frames_replayed >= 48);
    reopened.close().await.unwrap();
}
