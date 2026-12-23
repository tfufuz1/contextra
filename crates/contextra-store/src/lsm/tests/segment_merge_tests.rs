//! # Segment-Merge-Reproduktions- und Durability-Tests (P1, P2)
//!
//! Deterministische Beweistests für:
//! - P1: Flush-Sweep löscht eine außerhalb des `flush_mutex` geschriebene Merge-Ausgabe.
//! - P2: Namenskollision nach Neustart überschreibt und löscht das eigene Merge-Ergebnis.

use super::*;
use crate::lsm::ops::segment_merge::{
    commit_window, merge_window, pick_merge_window, MAX_SEGMENT_CHAIN,
};
use bytes::Bytes;
use contextra_ports::{
    ApplyInvariantViolation, CatalogColId, CommitApplier, CommitOutcome, CommitRequest,
    DurableBatch, FrozenCollectionView, FrozenViews, StagedOp, WalOp,
};
use contextra_types::{ChunkSlot, CollectionName, CommitSeq, GenerationId, TenantId};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::Ordering;
use std::sync::Mutex as StdMutex;

const DIM: u32 = 4;

#[derive(Default)]
pub(super) struct MiniApplier {
    slots: StdMutex<BTreeMap<u32, (u64, Vec<f32>)>>,
    applied: StdMutex<u64>,
}

impl CommitApplier for MiniApplier {
    fn apply_batch(
        &self,
        batch: &DurableBatch,
    ) -> std::result::Result<(), ApplyInvariantViolation> {
        let seq = batch.commit_seq.as_u64();
        let mut slots = self.slots.lock().unwrap();
        for op in &batch.ops {
            if let WalOp::PutVector { slot, values, .. } = op {
                slots.insert(slot.as_u32(), (seq, values.clone()));
            }
        }
        *self.applied.lock().unwrap() = seq;
        Ok(())
    }

    fn freeze_at(&self, seq: CommitSeq) -> Result<FrozenViews> {
        let slots = self.slots.lock().unwrap();
        let mut vectors = Vec::new();
        let mut vis_entries = Vec::new();
        let mut next_slot = 0u32;
        for (&s, (ins, v)) in slots.iter() {
            next_slot = next_slot.max(s + 1);
            let slot = ChunkSlot(s);
            vectors.push((slot, DIM, v.clone()));
            vis_entries.push((slot, CommitSeq::from_wire(*ins), None));
        }
        Ok(FrozenViews {
            seq,
            collections: vec![FrozenCollectionView {
                tenant: TenantId::SYSTEM,
                col: CatalogColId(1),
                gen: GenerationId(0),
                next_slot,
                vectors,
                text_postings: Vec::new(),
                doc_lengths: Vec::new(),
                vis_entries,
                hnsw_snapshot: None,
                text_analyzer_fp: None,
            }],
        })
    }

    fn freeze_delta(&self, since: CommitSeq, seq: CommitSeq) -> Result<FrozenViews> {
        let _ = since;
        self.freeze_at(seq)
    }

    fn restore(&self, views: &FrozenViews) -> Result<()> {
        let mut slots = self.slots.lock().unwrap();
        let seq = views.seq.as_u64();
        for c in &views.collections {
            for (slot, _, v) in &c.vectors {
                slots.insert(slot.as_u32(), (seq, v.clone()));
            }
        }
        *self.applied.lock().unwrap() = seq;
        Ok(())
    }
}

pub(super) async fn setup_collection(store: &LsmStorage) {
    let c = store
        .submit_commit(CommitRequest::CreateCollection {
            tenant: TenantId::SYSTEM,
            name: CollectionName::try_new("merge_test").unwrap(),
            expected_dim: None,
            fingerprint_bytes: None,
        })
        .await;
    assert!(matches!(c, CommitOutcome::Committed(_)), "{c:?}");
    let b = store
        .submit_commit(CommitRequest::BindFingerprint {
            tenant: TenantId::SYSTEM,
            col: CatalogColId(1),
            dim: DIM,
            fingerprint_bytes: Bytes::from_static(b"fp-4d"),
        })
        .await;
    assert!(matches!(b, CommitOutcome::Committed(_)), "{b:?}");
}

pub(super) async fn put_slot(store: &LsmStorage, slot: u32) {
    let o = store
        .submit_commit(CommitRequest::SubmitBatch {
            ops: vec![StagedOp::PutChunk {
                tenant: TenantId::SYSTEM,
                col: CatalogColId(1),
                record_bytes: Bytes::from(format!("chunk {slot}")),
                vector: Some((DIM, vec![slot as f32; DIM as usize])),
            }],
        })
        .await;
    assert!(matches!(o, CommitOutcome::Committed(_)), "{o:?}");
}

async fn assert_all_manifest_segments_exist(store: &LsmStorage, data_dir: &std::path::Path) {
    let snap = store.flush_ctx.deps.manifest.state_snapshot().await;
    let segments = &snap.latest_artifacts().segments;
    let mut seen = BTreeSet::new();
    for seg in segments {
        assert!(
            seen.insert(seg.file.clone()),
            "Doppelter Segmentname im Manifest: {}",
            seg.file
        );
        let path = data_dir.join(&seg.file);
        assert!(
            path.exists(),
            "Manifest referenziert fehlende Segmentdatei: {}",
            path.display()
        );
        crate::csg2::read_checked_segment(&store.flush_ctx.deps.io, data_dir, seg)
            .await
            .unwrap_or_else(|e| panic!("Segment {} nicht lesbar: {e}", seg.file));
    }
}

/// P1: Deterministischer Interleaving-Test — Merge schreibt ohne `flush_mutex`,
/// danach räumt ein Flush-Commit mit Sweep die unreferenzierte Merge-Datei ab,
/// und `commit_window` trägt die gelöschte Datei ins Manifest ein.
#[cfg_attr(miri, ignore = "requires OS fsync")]
#[tokio::test]
async fn p1_flush_sweep_must_not_delete_in_progress_merge_output() {
    let dir = TempDir::new().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let applier = Arc::new(MiniApplier::default());
    let store = LsmStorage::open_with_applier(cfg, applier).await.unwrap();
    store.set_segment_merge_paused(true);
    setup_collection(&store).await;

    for slot in 0..=(MAX_SEGMENT_CHAIN as u32 + 1) {
        put_slot(&store, slot).await;
        store.force_flush().await.unwrap();
    }

    let snap = store.flush_ctx.deps.manifest.state_snapshot().await;
    let segments = &snap.latest_artifacts().segments;
    let window = pick_merge_window(segments, crate::segments::DEFAULT_MAX_REWRITE_FILE_BYTES)
        .unwrap_or_else(|| {
            panic!(
                "Kette über MAX_SEGMENT_CHAIN muss ein Merge-Fenster haben (len={}, seq={:?}, files={:?})",
                segments.len(),
                snap.restorable_views_seq(),
                segments.iter().map(|s| (&s.file, s.len)).collect::<Vec<_>>()
            )
        });
    let inputs: Vec<_> = window
        .iter()
        .filter_map(|&i| segments.get(i).cloned())
        .collect();
    let n = store
        .flush_ctx
        .deps
        .segment_counter
        .fetch_add(1, Ordering::Relaxed);
    let merged = merge_window(
        &store.flush_ctx.deps.io,
        &store.flush_ctx.deps.data_dir,
        snap.artifacts_seq().as_u64(),
        u32::try_from(n % 1_000_000).unwrap_or(0),
        store.flush_ctx.deps.key_manager.as_deref(),
        &inputs,
    )
    .await
    .unwrap();

    // Interleaving: ein Flush-Commit läuft vor `commit_window` und führt seinen Sweep aus.
    put_slot(&store, 100).await;
    store.force_flush().await.unwrap();

    let committed = commit_window(&store.flush_ctx, &inputs, merged)
        .await
        .unwrap();
    assert!(
        committed,
        "Fenster ist unverändert und muss committet werden"
    );

    assert_all_manifest_segments_exist(&store, dir.path()).await;
    store.close().await.unwrap();
}

/// P2: Nach einem Neustart ohne Änderung an `artifacts_seq` darf ein zweites Merge-Fenster
/// mit demselben `slot_lo` und Zählerstand keine Eingabedatei überschreiben und löschen.
#[cfg_attr(miri, ignore = "requires OS fsync")]
#[tokio::test]
async fn p2_restart_segment_counter_must_not_collide_with_merge_input() {
    let dir = TempDir::new().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };

    let n_first_merge;
    {
        let applier = Arc::new(MiniApplier::default());
        let store = LsmStorage::open_with_applier(cfg.clone(), applier)
            .await
            .unwrap();
        store.set_segment_merge_paused(true);
        setup_collection(&store).await;

        // 12 Flushes -> Kette der Länge 12 (> 8).
        // Flushes 0..4 mit je 1 Slot, Flushes 4..12 mit je 5 Slots, damit das gemergte
        // Segment (4 Slots) kleiner bleibt als spätere Segmente und das zweite Fenster
        // wieder bei `slot_lo = 0` beginnt.
        let mut next_slot = 0u32;
        for round in 0..12u32 {
            let count = if round < 4 { 1 } else { 5 };
            for _ in 0..count {
                put_slot(&store, next_slot).await;
                next_slot += 1;
            }
            store.force_flush().await.unwrap();
        }

        let snap = store.flush_ctx.deps.manifest.state_snapshot().await;
        let segments = &snap.latest_artifacts().segments;
        let window = pick_merge_window(segments, crate::segments::DEFAULT_MAX_REWRITE_FILE_BYTES)
            .expect("erstes Merge-Fenster");
        let inputs: Vec<_> = window
            .iter()
            .filter_map(|&i| segments.get(i).cloned())
            .collect();
        n_first_merge = store
            .flush_ctx
            .deps
            .segment_counter
            .fetch_add(1, Ordering::Relaxed);
        let merged = merge_window(
            &store.flush_ctx.deps.io,
            &store.flush_ctx.deps.data_dir,
            snap.artifacts_seq().as_u64(),
            u32::try_from(n_first_merge % 1_000_000).unwrap_or(0),
            store.flush_ctx.deps.key_manager.as_deref(),
            &inputs,
        )
        .await
        .unwrap();
        assert!(commit_window(&store.flush_ctx, &inputs, merged)
            .await
            .unwrap());
        assert_all_manifest_segments_exist(&store, dir.path()).await;
        store.close().await.unwrap();
    }

    // Neustart: `artifacts_seq` ist unverändert, Zähler wieder bei 0 (auf `n_first_merge` gesetzt).
    {
        let applier = Arc::new(MiniApplier::default());
        let store = LsmStorage::open_with_applier(cfg, applier).await.unwrap();
        store.set_segment_merge_paused(true);
        store
            .flush_ctx
            .deps
            .segment_counter
            .store(n_first_merge, Ordering::Relaxed);

        let snap = store.flush_ctx.deps.manifest.state_snapshot().await;
        let segments = &snap.latest_artifacts().segments;
        let window = pick_merge_window(segments, crate::segments::DEFAULT_MAX_REWRITE_FILE_BYTES)
            .expect("zweites Merge-Fenster nach Neustart");
        let inputs: Vec<_> = window
            .iter()
            .filter_map(|&i| segments.get(i).cloned())
            .collect();
        let n = store
            .flush_ctx
            .deps
            .segment_counter
            .fetch_add(1, Ordering::Relaxed);
        let merged = merge_window(
            &store.flush_ctx.deps.io,
            &store.flush_ctx.deps.data_dir,
            snap.artifacts_seq().as_u64(),
            u32::try_from(n % 1_000_000).unwrap_or(0),
            store.flush_ctx.deps.key_manager.as_deref(),
            &inputs,
        )
        .await
        .unwrap();
        assert!(commit_window(&store.flush_ctx, &inputs, merged)
            .await
            .unwrap());

        assert_all_manifest_segments_exist(&store, dir.path()).await;
        store.close().await.unwrap();
    }
}

/// P1 Stufe 1 Absturzfenster:
/// 1. Absturz vor `rename`: Rest in `staging/` wird beim Öffnen entfernt.
/// 2. Absturz nach `rename`, vor Manifest-Commit: Waise in `data_dir` wird von der Open-Inventur entfernt.
/// 3. Absturz nach Manifest-Commit, vor `remove_after_commit`: alte Eingaben räumt der nächste Flush ab.
#[cfg_attr(miri, ignore = "requires OS fsync")]
#[tokio::test]
async fn p1_publication_crash_windows_leave_manifest_consistent_on_reopen() {
    let dir = TempDir::new().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };

    let (staged_name, orphan_name) = (
        "vec-t0-c1-g0-s00000000000000000003-l0000000000-m9001.csg",
        "vec-t0-c1-g0-s00000000000000000003-l0000000000-m9002.csg",
    );

    {
        let applier = Arc::new(MiniApplier::default());
        let store = LsmStorage::open_with_applier(cfg.clone(), applier)
            .await
            .unwrap();
        store.set_segment_merge_paused(true);
        setup_collection(&store).await;
        put_slot(&store, 0).await;
        store.force_flush().await.unwrap();

        // Fenster 1: Datei bleibt in `staging/` liegen.
        let staging_dir = dir.path().join("staging");
        std::fs::create_dir_all(&staging_dir).unwrap();
        std::fs::write(staging_dir.join(staged_name), b"partial-stage").unwrap();

        // Fenster 2: Umbenannte, aber noch nicht im Manifest stehende `.csg`-Waise in `data_dir`.
        std::fs::write(dir.path().join(orphan_name), b"uncommitted-csg").unwrap();

        store.close().await.unwrap();
    }

    // Reopen muss beide Reste bereinigen und das Manifest intakt lassen.
    let applier = Arc::new(MiniApplier::default());
    let store = LsmStorage::open_with_applier(cfg, applier).await.unwrap();
    assert!(
        !dir.path().join("staging").join(staged_name).exists(),
        "staging/-Rest muss beim Öffnen entfernt werden"
    );
    assert!(
        !dir.path().join(orphan_name).exists(),
        "unreferenzierte .csg-Waise muss von der Open-Inventur entfernt werden"
    );
    assert_all_manifest_segments_exist(&store, dir.path()).await;
    store.close().await.unwrap();
}

/// P1 Stufe 2: `drain_pending` darf eine noch vom Manifest referenzierte Datei niemals löschen.
#[cfg_attr(miri, ignore = "requires OS fsync")]
#[tokio::test]
async fn p1_stage2_drain_pending_skips_manifest_referenced_file() {
    let dir = TempDir::new().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let applier = Arc::new(MiniApplier::default());
    let store = LsmStorage::open_with_applier(cfg, applier).await.unwrap();
    store.set_segment_merge_paused(true);
    setup_collection(&store).await;
    put_slot(&store, 0).await;
    store.force_flush().await.unwrap();

    let snap = store.flush_ctx.deps.manifest.state_snapshot().await;
    let referenced = snap
        .latest_artifacts()
        .segments
        .first()
        .expect("mindestens ein Segment im Manifest")
        .file
        .clone();
    let referenced_path = dir.path().join(&referenced);
    assert!(referenced_path.exists());

    // Simuliert einen veralteten/kollidierenden Eintrag in `pending-delete.list`.
    let removed = store
        .flush_ctx
        .erasure
        .pending_ref()
        .remove_after_commit(std::slice::from_ref(&referenced_path))
        .await
        .unwrap();
    assert_eq!(removed, 0, "referenzierte Datei darf nicht gelöscht werden");
    assert!(
        referenced_path.exists(),
        "Manifest-referenzierte Datei muss auf Platte erhalten bleiben"
    );
    assert!(
        store
            .flush_ctx
            .erasure
            .pending_ref()
            .snapshot_entries()
            .await
            .unwrap()
            .is_empty(),
        "übersprungener veralteter Eintrag muss aus pending-delete.list bereinigt sein"
    );
    store.close().await.unwrap();
}

/// Schreibt eine gültige `pending-delete.list` mit genau einem Eintrag, wie sie ein Vorlauf
/// hinterlassen kann.
fn write_pending_list(data_dir: &std::path::Path, name: &str) {
    let mut buf = b"CTXPDL01".to_vec();
    buf.extend_from_slice(&1u32.to_le_bytes());
    buf.extend_from_slice(&u16::try_from(name.len()).unwrap().to_le_bytes());
    buf.extend_from_slice(name.as_bytes());
    let crc = crc32fast::hash(&buf);
    buf.extend_from_slice(&crc.to_le_bytes());
    let dir = crate::erasure::StoreErasureConfig::for_data_dir(data_dir).dir;
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("pending-delete.list"), buf).unwrap();
}

async fn boot_drain_keeps_referenced(pick_sstable: bool) {
    let dir = TempDir::new().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let store = LsmStorage::open_with_applier(cfg.clone(), Arc::new(MiniApplier::default()))
        .await
        .unwrap();
    store.set_segment_merge_paused(true);
    setup_collection(&store).await;
    put_slot(&store, 0).await;
    store.force_flush().await.unwrap();

    let snap = store.flush_ctx.deps.manifest.state_snapshot().await;
    let referenced = if pick_sstable {
        let path = snap
            .live()
            .keys()
            .next()
            .expect("mindestens eine SSTable im Manifest")
            .to_path_buf();
        path.file_name().unwrap().to_str().unwrap().to_owned()
    } else {
        snap.latest_artifacts()
            .segments
            .first()
            .expect("mindestens ein Segment im Manifest")
            .file
            .clone()
    };
    drop(snap);
    store.close().await.unwrap();
    drop(store);

    let referenced_path = dir.path().join(&referenced);
    let before = std::fs::read(&referenced_path).unwrap();
    write_pending_list(dir.path(), &referenced);

    let reopened = LsmStorage::open_with_applier(cfg, Arc::new(MiniApplier::default())).await;
    assert!(
        matches!(std::fs::read(&referenced_path), Ok(now) if now == before),
        "Boot-Drain hat die Manifest-referenzierte Datei {referenced} gelöscht oder verändert"
    );
    let store = reopened.unwrap();
    assert!(
        store
            .flush_ctx
            .erasure
            .pending_ref()
            .snapshot_entries()
            .await
            .unwrap()
            .is_empty(),
        "veralteter Eintrag muss nach dem Öffnen aus pending-delete.list bereinigt sein"
    );
    store.close().await.unwrap();
}

/// B-511: Der Abbau beim Öffnen darf erst mit geladenem Manifest laufen (CSG2-Segment).
#[tokio::test]
#[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]
async fn b511_boot_drain_keeps_manifest_referenced_segment() {
    boot_drain_keeps_referenced(false).await;
}

/// B-511: wie oben, für eine SSTable aus `live()`.
#[tokio::test]
#[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]
async fn b511_boot_drain_keeps_manifest_referenced_sstable() {
    boot_drain_keeps_referenced(true).await;
}

/// B-511, Gegenprobe: Ein nicht referenzierter Eintrag wird beim Öffnen weiterhin gelöscht
/// und im `BootReport` gezählt (CP-17).
#[cfg_attr(miri, ignore = "requires OS fsync")]
#[tokio::test]
async fn b511_boot_drain_removes_unreferenced_entry() {
    let dir = TempDir::new().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let store = LsmStorage::open_with_applier(cfg.clone(), Arc::new(MiniApplier::default()))
        .await
        .unwrap();
    store.close().await.unwrap();
    drop(store);

    let orphan = dir.path().join("sst-99999999999999999999-999999.old");
    std::fs::write(&orphan, b"alt").unwrap();
    write_pending_list(dir.path(), "sst-99999999999999999999-999999.old");

    let store = LsmStorage::open_with_applier(cfg, Arc::new(MiniApplier::default()))
        .await
        .unwrap();
    assert!(!orphan.exists());
    assert_eq!(store.erasure_boot_report.pending_deleted, 1);
    store.close().await.unwrap();
}

/// B-511: Die Namen aus `pending-delete.list` gelten erst unter `flush_mutex`. Kommt ein Name
/// dazu, während `commit_window` auf den Lock wartet, darf er nicht erneut vergeben werden:
/// ein laufender Abbau mit älterem Manifest-Snapshot löschte sonst die neue Datei.
#[cfg_attr(miri, ignore = "requires OS fsync")]
#[tokio::test]
async fn b511_commit_window_reads_pending_names_under_flush_mutex() {
    let dir = TempDir::new().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let store = LsmStorage::open_with_applier(cfg, Arc::new(MiniApplier::default()))
        .await
        .unwrap();
    store.set_segment_merge_paused(true);
    setup_collection(&store).await;
    for slot in 0..=(MAX_SEGMENT_CHAIN as u32 + 1) {
        put_slot(&store, slot).await;
        store.force_flush().await.unwrap();
    }

    let deps = &store.flush_ctx.deps;
    let snap = deps.manifest.state_snapshot().await;
    let segments = &snap.latest_artifacts().segments;
    let window = pick_merge_window(segments, crate::segments::DEFAULT_MAX_REWRITE_FILE_BYTES)
        .expect("Merge-Fenster");
    let inputs: Vec<_> = window
        .iter()
        .filter_map(|&i| segments.get(i).cloned())
        .collect();
    let merged = merge_window(
        &deps.io,
        &deps.data_dir,
        snap.artifacts_seq().as_u64(),
        0,
        deps.key_manager.as_deref(),
        &inputs,
    )
    .await
    .unwrap();

    let counter = 4242u64;
    let seg = &merged.segment;
    let tag = match seg.kind {
        crate::csg2::Csg2Kind::Vector => "vec",
        crate::csg2::Csg2Kind::Text => "txt",
        crate::csg2::Csg2Kind::Vis => "vis",
    };
    let reserved = format!(
        "{tag}-t{}-c{}-g{}-s{:020}-l{:010}-m{counter:04}.csg",
        seg.tenant.as_u64(),
        seg.col.as_u32(),
        seg.gen.as_u64(),
        snap.artifacts_seq().as_u64(),
        seg.slot_lo,
    );
    drop(snap);

    // Seit `B-56b` fällt jeder Eintrag einzeln aus der Liste, sobald er entfernt (oder nicht
    // mehr vorhanden) ist. Ein vorgemerkter Name bleibt nur, wenn er nicht löschbar ist: Ein
    // nicht leeres Verzeichnis unter genau diesem Namen hält den Eintrag offen.
    std::fs::create_dir_all(dir.path().join(&reserved).join("inhalt")).unwrap();

    let guard = deps.flush_mutex.lock().await;
    let mut commit = Box::pin(commit_window(&store.flush_ctx, &inputs, merged));
    assert!(futures::poll!(&mut commit).is_pending());

    let pending = store.flush_ctx.erasure.pending_ref();
    pending
        .remove_after_commit(&[dir.path().join(&reserved)])
        .await
        .unwrap();
    assert!(
        pending
            .snapshot_entries()
            .await
            .unwrap()
            .contains(&reserved),
        "Voraussetzung: der nicht löschbare Eintrag steht noch aus"
    );
    deps.segment_counter.store(counter, Ordering::Relaxed);
    drop(guard);

    assert!(commit.await.unwrap());
    let snap = deps.manifest.state_snapshot().await;
    assert!(
        snap.latest_artifacts()
            .segments
            .iter()
            .all(|s| s.file != reserved),
        "Name {reserved} steht in pending-delete.list und wurde trotzdem vergeben"
    );
    assert_all_manifest_segments_exist(&store, dir.path()).await;
    store.close().await.unwrap();
}

/// B-511: Wenn `manifest.append_batch` während `commit_window` das Manifest vergiftet
/// (z. B. `sync_data`-Fehler nach geschriebenem Frame), darf das umbenannte Segment
/// nicht per `remove_best_effort` gelöscht werden — sonst scheitert das nächste `open()`.
#[cfg_attr(miri, ignore = "requires OS fsync")]
#[cfg(feature = "fault-injection")]
#[tokio::test]
async fn b511_commit_window_preserves_segment_on_manifest_poison() {
    use contextra_ports::Vfs;
    use contextra_testkit::crash_vfs::{CrashSeed, CrashVfs, ErrKind};

    let tmp = TempDir::new().unwrap();
    let data_dir = tmp.path();
    let vfs = CrashVfs::new(CrashSeed(5110));
    vfs.create_dir_all(data_dir).unwrap();
    vfs.sync_dir(std::path::Path::new("/")).unwrap();

    let cfg = LsmConfig {
        path: data_dir.to_path_buf(),
        env: crate::io_seam::StoreEnv::with_io(crate::io_seam::StoreIo::new(Arc::new(vfs.clone()))),
        allow_volatile_fs: true,
        ..Default::default()
    };
    let store = LsmStorage::open_with_applier(cfg, Arc::new(MiniApplier::default()))
        .await
        .unwrap();
    store.set_segment_merge_paused(true);
    setup_collection(&store).await;
    for slot in 0..=(MAX_SEGMENT_CHAIN as u32 + 1) {
        put_slot(&store, slot).await;
        store.force_flush().await.unwrap();
    }

    let deps = &store.flush_ctx.deps;
    let snap = deps.manifest.state_snapshot().await;
    let segments = &snap.latest_artifacts().segments;
    let window = pick_merge_window(segments, crate::segments::DEFAULT_MAX_REWRITE_FILE_BYTES)
        .expect("Merge-Fenster");
    let inputs: Vec<_> = window
        .iter()
        .filter_map(|&i| segments.get(i).cloned())
        .collect();
    let merged = merge_window(
        &deps.io,
        &deps.data_dir,
        snap.artifacts_seq().as_u64(),
        0,
        deps.key_manager.as_deref(),
        &inputs,
    )
    .await
    .unwrap();
    drop(snap);

    let before_files: std::collections::BTreeSet<_> = deps
        .io
        .read_dir(data_dir)
        .await
        .unwrap()
        .into_iter()
        .filter(|p| p.extension().is_some_and(|e| e == "csg"))
        .collect();

    // Schreibvorgang auf MANIFEST vergiften, nachdem das neue Segment umbenannt wurde.
    vfs.fail_write(&data_dir.join("MANIFEST"), 0, ErrKind::Io);

    let res = commit_window(&store.flush_ctx, &inputs, merged).await;
    assert!(
        res.is_err(),
        "commit_window muss bei Manifest-EIO scheitern"
    );
    assert!(
        deps.manifest.is_poisoned(),
        "Manifest muss nach EIO vergiftet sein"
    );

    let after_files: std::collections::BTreeSet<_> = deps
        .io
        .read_dir(data_dir)
        .await
        .unwrap()
        .into_iter()
        .filter(|p| p.extension().is_some_and(|e| e == "csg"))
        .collect();
    let added: Vec<_> = after_files.difference(&before_files).collect();
    assert!(
        !added.is_empty(),
        "B-511: neues CSG2-Segment wurde nach Manifest-Poison gelöscht"
    );
}

/// S-01 Schritt 1 & 2: Mehrfache erzwungene Segment-Merges mit aktivem `FileLedger`
/// (`INV-MANIFEST-FILES`), gefolgt von 10 sauberen Reopens ohne fehlende Segmentdateien.
#[cfg_attr(miri, ignore = "requires OS fsync")]
#[tokio::test]
async fn s01_b511_stress_repro_forced_merges_and_reopens() {
    let dir = TempDir::new().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..LsmConfig::default()
    };

    let total_slots = (MAX_SEGMENT_CHAIN as u32) * 3 + 4;
    {
        let applier = Arc::new(MiniApplier::default());
        let store = LsmStorage::open_with_applier(cfg.clone(), applier)
            .await
            .unwrap();
        store.set_segment_merge_paused(true);
        setup_collection(&store).await;
        for slot in 0..total_slots {
            put_slot(&store, slot).await;
            store.force_flush().await.unwrap();
            if slot > 0 && slot % (MAX_SEGMENT_CHAIN as u32) == 0 {
                store.set_segment_merge_paused(false);
                let _ = store.force_segment_merge().await.unwrap();
                store.set_segment_merge_paused(true);
            }
        }
        store.set_segment_merge_paused(false);
        let merged = store.force_segment_merge().await.unwrap();
        assert!(merged >= 1 || store.flush_ctx.merge.merged_windows() >= 1);
        assert_all_manifest_segments_exist(&store, dir.path()).await;
        assert!(!store
            .flush_ctx
            .erasure
            .pending_ref()
            .any_outstanding(&[])
            .await
            .unwrap());
        if let Some(ledger) = store.flush_ctx.deps.io.file_ledger() {
            assert_eq!(ledger.violation_count(), 0);
        }
        store.close().await.unwrap();
    }

    for round in 0..10 {
        let applier = Arc::new(MiniApplier::default());
        let store = LsmStorage::open_with_applier(cfg.clone(), applier)
            .await
            .unwrap_or_else(|e| panic!("Reopen #{round} fehlgeschlagen: {e}"));
        assert_eq!(store.open_report().derived_segments_degraded_total, 0);
        assert!(!store.derived_rebuild_needed());
        assert_all_manifest_segments_exist(&store, dir.path()).await;
        assert!(!store
            .flush_ctx
            .erasure
            .pending_ref()
            .any_outstanding(&[])
            .await
            .unwrap());
        if let Some(ledger) = store.flush_ctx.deps.io.file_ledger() {
            assert_eq!(ledger.violation_count(), 0);
        }
        store.close().await.unwrap();
    }
}

/// S-01 Schritt 3 (Positivkontrolle): Ein absichtlich gelöschtes abgeleitetes `vis`-Segment
/// darf `open()` nicht scheitern lassen (Fail-soft für abgeleitete Artefakte).
#[cfg_attr(miri, ignore = "requires OS fsync")]
#[tokio::test]
async fn s01_fail_soft_missing_vis_segment_opens_and_flags_rebuild() {
    let dir = TempDir::new().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..LsmConfig::default()
    };

    let vis_file = {
        let applier = Arc::new(MiniApplier::default());
        let store = LsmStorage::open_with_applier(cfg.clone(), applier)
            .await
            .unwrap();
        store.set_segment_merge_paused(true);
        setup_collection(&store).await;
        put_slot(&store, 0).await;
        put_slot(&store, 1).await;
        store.force_flush().await.unwrap();
        let snap = store.flush_ctx.deps.manifest.state_snapshot().await;
        let vis = snap
            .latest_artifacts()
            .segments
            .iter()
            .find(|s| s.kind == crate::csg2::Csg2Kind::Vis)
            .expect("Vis-Segment im Manifest")
            .file
            .clone();
        store.close().await.unwrap();
        vis
    };

    // Absichtlich das abgeleitete Vis-Segment entfernen (S-01 Positivkontrolle).
    std::fs::remove_file(dir.path().join(&vis_file)).unwrap();

    // 1. Reopen: Fail-soft -> Store öffnet, meldet degradiertes Segment und Rebuild-Bedarf.
    {
        let applier = Arc::new(MiniApplier::default());
        let store = LsmStorage::open_with_applier(cfg.clone(), applier)
            .await
            .expect("S-01 Fail-soft: fehlendes Vis-Segment darf open() nicht abbrechen");
        assert!(
            store.open_report().derived_segments_degraded_total >= 1,
            "degradierte Segmente müssen gezählt werden"
        );
        assert!(
            store.derived_rebuild_needed(),
            "Health muss Neuaufbau aus KV signalisieren"
        );
        // KV-Bestand (SSTable) bleibt vollständig lesbar.
        let pairs = store
            .scan_prefix_tracked(contextra_types::TxId::new(0), b"")
            .await
            .unwrap();
        assert!(
            pairs.len() >= 2,
            "KV-Bestand muss trotz fehlendem Vis-Segment lesbar sein (gefunden: {})",
            pairs.len()
        );
        store.close().await.unwrap();
    }

    // 2. Reopen: Der Schaden ist bereinigt; die lückenhafte Kette verlangt weiter den Neuaufbau.
    {
        let applier = Arc::new(MiniApplier::default());
        let store = LsmStorage::open_with_applier(cfg, applier).await.unwrap();
        assert_eq!(store.open_report().derived_segments_degraded_total, 0);
        assert!(store.derived_rebuild_needed());
        store.close().await.unwrap();
    }
}

/// S-01 Schritt 4: Unbekannte abgeleitete Dateien werden konservativ nach `orphan/`
/// verschoben, in `quarantine_has_blockers` (DSGVO/RETENTION) mitgezählt und erst nach
/// zwei weiteren sauberen Öffnungen entfernt.
#[cfg_attr(miri, ignore = "requires OS fsync")]
#[tokio::test]
async fn s01_orphan_inventory_quarantines_then_deletes_after_two_clean_opens() {
    let dir = TempDir::new().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..LsmConfig::default()
    };
    let orphan_name = "vis-t0-c1-g0-s00000000000000000099-l0000000000-m9999.csg";

    {
        let applier = Arc::new(MiniApplier::default());
        let store = LsmStorage::open_with_applier(cfg.clone(), applier)
            .await
            .unwrap();
        setup_collection(&store).await;
        put_slot(&store, 0).await;
        store.force_flush().await.unwrap();
        std::fs::write(dir.path().join(orphan_name), b"unknown-derived").unwrap();
        store.close().await.unwrap();
    }

    // Open #1: aus data_dir nach orphan/ verschoben, noch nicht gelöscht.
    {
        let applier = Arc::new(MiniApplier::default());
        let store = LsmStorage::open_with_applier(cfg.clone(), applier)
            .await
            .unwrap();
        assert!(!dir.path().join(orphan_name).exists());
        assert_eq!(store.open_report().orphan_derived_quarantined, 1);
        assert_eq!(store.open_report().orphan_derived_deleted, 0);
        assert!(
            store.quarantine_has_blockers().unwrap(),
            "orphan/ muss unter RETENTION/DSGVO als Blocker erkannt werden"
        );
        store.close().await.unwrap();
    }

    // Open #2 (1. sauberes Öffnen danach): bleibt noch in orphan/.
    {
        let applier = Arc::new(MiniApplier::default());
        let store = LsmStorage::open_with_applier(cfg.clone(), applier)
            .await
            .unwrap();
        assert_eq!(store.open_report().orphan_derived_quarantined, 0);
        assert_eq!(store.open_report().orphan_derived_deleted, 0);
        store.close().await.unwrap();
    }

    // Open #3 (2. sauberes Öffnen danach): jetzt endgültig entfernt.
    {
        let applier = Arc::new(MiniApplier::default());
        let store = LsmStorage::open_with_applier(cfg, applier).await.unwrap();
        assert_eq!(store.open_report().orphan_derived_quarantined, 0);
        assert_eq!(store.open_report().orphan_derived_deleted, 1);
        assert!(!store.quarantine_has_blockers().unwrap());
        store.close().await.unwrap();
    }
}

/// S-01 Schritt 2 (Positivkontrolle, R-12): Das `FileLedger` schlägt sofort an, wenn ein
/// `remove_file` auf eine noch im Manifest referenzierte Datei versucht wird.
#[cfg_attr(miri, ignore = "requires OS fsync")]
#[tokio::test]
#[should_panic(expected = "INV-MANIFEST-FILES")]
async fn s01_file_ledger_positive_control_catches_unlink_of_live_manifest_file() {
    let dir = TempDir::new().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..LsmConfig::default()
    };
    let applier = Arc::new(MiniApplier::default());
    let store = LsmStorage::open_with_applier(cfg, applier).await.unwrap();
    store.set_segment_merge_paused(true);
    setup_collection(&store).await;
    put_slot(&store, 0).await;
    store.force_flush().await.unwrap();

    let snap = store.flush_ctx.deps.manifest.state_snapshot().await;
    let live_seg = snap
        .latest_artifacts()
        .segments
        .first()
        .expect("mindestens ein live Segment")
        .file
        .clone();
    // Absichtliche Verletzung: Löschen einer live im Manifest referenzierten Datei.
    let _ = store
        .flush_ctx
        .deps
        .io
        .remove_file(&dir.path().join(live_seg))
        .await;
}
