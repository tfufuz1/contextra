//! Rot-Tests der Store-Befunde `ST-xx` (`docs/fehlerinventar.md` §1.11).
//!
//! Jeder Test lief zuerst rot aus dem benannten Grund (R-12). Solange das zugehörige Paket
//! offen ist, trägt er `#[ignore = "ST-xx offen (Paket Sx)"]`; das Paket entfernt das Ignore.

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_store::wal::mfw5::WalTailPolicy;
use contextra_types::TxId;

fn cfg(path: &std::path::Path) -> LsmConfig {
    LsmConfig {
        path: path.to_path_buf(),
        ..Default::default()
    }
}

/// ST-01: Replay-Flush beim Öffnen hebt den Wasserstand über das WAL, ohne es zu kürzen;
/// das nächste Öffnen scheitert dauerhaft mit `WalCorruption`.
#[tokio::test]
async fn st01_replay_flush_reopen_idempotent() {
    let dir = tempfile::tempdir().unwrap();
    let value = vec![0xA5u8; 16 * 1024];
    {
        let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
        for i in 1..=40u64 {
            s.put(TxId::new(i), format!("k{i:03}").as_bytes(), &value)
                .await
                .unwrap();
            s.commit(TxId::new(i)).await.unwrap();
        }
        drop(s); // Absturz ohne close()
    }
    let small = LsmConfig {
        max_ram_mb: 1,
        ..cfg(dir.path())
    };
    for round in 0..5 {
        let s = LsmStorage::open(small.clone())
            .await
            .unwrap_or_else(|e| panic!("Öffnen {round} scheitert: {e:?}"));
        for i in 1..=40u64 {
            assert_eq!(
                s.get(format!("k{i:03}").as_bytes())
                    .await
                    .unwrap()
                    .as_deref(),
                Some(value.as_slice()),
                "Runde {round}, Schlüssel {i}"
            );
        }
        drop(s);
    }
}

/// ST-25: SIGKILL zwischen Anlegen eines neuen WAL-Segments und dem ersten Schreiben
/// hinterlässt eine leere Datei ohne Header. Daraus wurde nie etwas bestätigt; das
/// Öffnen darf daran nicht scheitern, und spätere Commits müssen dauerhaft bleiben.
#[tokio::test]
async fn st25_empty_tail_segment_after_crash_opens() {
    let dir = tempfile::tempdir().unwrap();
    {
        let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
        for i in 1..=3u64 {
            s.put(TxId::new(i), format!("k{i}").as_bytes(), b"v")
                .await
                .unwrap();
            s.commit(TxId::new(i)).await.unwrap();
        }
        drop(s);
    }
    let max_seg = std::fs::read_dir(dir.path())
        .unwrap()
        .map(Result::unwrap)
        .filter_map(|e| {
            let name = e.file_name().into_string().unwrap();
            name.strip_prefix("wal_")?
                .strip_suffix(".wal")?
                .parse::<u32>()
                .map(Some)
                .unwrap()
        })
        .max()
        .unwrap();
    std::fs::File::create(dir.path().join(format!("wal_{:06}.wal", max_seg + 1))).unwrap();

    for round in 0..2u64 {
        let s = LsmStorage::open(cfg(dir.path()))
            .await
            .unwrap_or_else(|e| panic!("Öffnen {round} scheitert: {e:?}"));
        for i in 1..=3u64 {
            assert_eq!(
                s.get(format!("k{i}").as_bytes()).await.unwrap().as_deref(),
                Some(b"v".as_slice())
            );
        }
        let tx = TxId::new(100 + round);
        s.put(tx, format!("n{round}").as_bytes(), b"w")
            .await
            .unwrap();
        s.commit(tx).await.unwrap();
        for r in 0..=round {
            assert_eq!(
                s.get(format!("n{r}").as_bytes()).await.unwrap().as_deref(),
                Some(b"w".as_slice())
            );
        }
        drop(s);
    }
}

// ---------------------------------------------------------------------------
// Aktor-Zulassung (Pakete S2/S3)
// ---------------------------------------------------------------------------

use bytes::Bytes;
use contextra_ports::{
    ApplyInvariantViolation, CommitApplier, CommitOutcome, CommitRequest, DurableBatch,
    FrozenViews, StagedOp, WalOp,
};
use contextra_store::record::{ChunkSlotRef, ManifestSource, StagedDocumentManifest};
use contextra_types::{
    CatalogColId, ChunkSlot, CollectionName, CommitSeq, DocKey, GenerationId, TenantId,
};
use std::sync::{Arc, Mutex};

fn tenant() -> TenantId {
    TenantId::try_new(1).unwrap()
}

fn doc(k: &str) -> DocKey {
    DocKey::try_new(k.as_bytes().to_vec()).unwrap()
}

async fn submit(s: &LsmStorage, req: CommitRequest) -> CommitOutcome {
    s.submit_commit(req).await
}

async fn batch(s: &LsmStorage, ops: Vec<StagedOp>) -> CommitOutcome {
    submit(s, CommitRequest::SubmitBatch { ops }).await
}

/// Legt Collection `docs` an; der Aktor vergibt für den ersten Namen `CatalogColId(1)`.
async fn create_docs(s: &LsmStorage) -> CatalogColId {
    let o = submit(
        s,
        CommitRequest::CreateCollection {
            tenant: tenant(),
            name: CollectionName::try_new("docs").unwrap(),
            expected_dim: None,
            fingerprint_bytes: None,
        },
    )
    .await;
    assert!(matches!(o, CommitOutcome::Committed(_)), "{o:?}");
    CatalogColId(1)
}

fn chunk(col: CatalogColId, vector: Option<(u32, Vec<f32>)>) -> StagedOp {
    StagedOp::PutChunk {
        tenant: tenant(),
        col,
        record_bytes: Bytes::from_static(b"rec"),
        vector,
    }
}

/// Manifest vor der Slot-Vergabe; der Aktor löst `ChunkSlotRef` auf.
fn staged_manifest(col: CatalogColId, key: &str, chunk_slots: Vec<ChunkSlotRef>) -> StagedOp {
    let manifest = StagedDocumentManifest {
        content_hash: [7; 32],
        chunk_slots,
        source: ManifestSource {
            uri: format!("file:///{key}"),
            mime: "text/plain".to_owned(),
            pages: 1,
        },
        acl_labels: Default::default(),
        embedding_fingerprint: Vec::new(),
        ingested_at_ms: 0,
        version: 1,
    };
    StagedOp::PutManifest {
        tenant: tenant(),
        col,
        expected_version: None,
        doc_key: doc(key),
        manifest_bytes: Bytes::from(manifest.encode().unwrap()),
    }
}

fn assert_rejected(o: &CommitOutcome, what: &str) {
    assert!(matches!(o, CommitOutcome::Rejected(_)), "{what}: {o:?}");
}

/// ST-04: Zwei `PutManifest` desselben `doc_key` in einem Batch umgehen FCW.
#[tokio::test]
async fn st04_two_manifests_same_doc_in_one_batch_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
    let col = create_docs(&s).await;
    let put = |b: &'static [u8]| StagedOp::PutManifest {
        tenant: tenant(),
        col,
        expected_version: None,
        doc_key: doc("d1"),
        manifest_bytes: Bytes::from_static(b),
    };
    let o = batch(&s, vec![put(b"m1"), put(b"m2")]).await;
    assert_rejected(&o, "doppeltes PutManifest im Batch");
}

/// ST-04: Rohes `KvPut` auf einen Systemschlüssel (Manifest, Katalog, `:fp`, `:gen`) umgeht
/// FCW und Katalog.
#[tokio::test]
async fn st04_raw_kv_put_on_system_keys_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
    let col = create_docs(&s).await;
    let keys = [
        contextra_store::record::manifest_key(tenant(), col, &doc("d1")),
        contextra_store::record::catalog_key(tenant(), "andere"),
        contextra_store::record::record_key(tenant(), col, GenerationId(0), ChunkSlot(0)),
        Bytes::from_static(b"t:1:c:1:fp"),
        Bytes::from_static(b"t:1:c:1:gen"),
    ];
    for key in keys {
        let o = batch(
            &s,
            vec![StagedOp::KvPut {
                key: key.clone(),
                value: Bytes::from_static(b"x"),
            }],
        )
        .await;
        assert_rejected(
            &o,
            &format!("KvPut auf {:?}", String::from_utf8_lossy(&key)),
        );
    }
}

/// ST-07: Ein zweites `Retire` desselben Slots wird angenommen.
#[tokio::test]
async fn st07_double_retire_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
    let col = create_docs(&s).await;
    let o = batch(&s, vec![chunk(col, None)]).await;
    assert!(matches!(o, CommitOutcome::Committed(_)), "{o:?}");
    let retire = || StagedOp::Retire {
        tenant: tenant(),
        col,
        gen: contextra_types::GenerationId(0),
        slot: ChunkSlot(0),
    };
    let first = batch(&s, vec![retire()]).await;
    assert!(matches!(first, CommitOutcome::Committed(_)), "{first:?}");
    let second = batch(&s, vec![retire()]).await;
    assert_rejected(&second, "zweites Retire desselben Slots");
}

/// ST-08: Ohne gebundenen Fingerprint nimmt der Aktor jede Dimension und `NaN` an.
#[tokio::test]
async fn st08_vector_without_fingerprint_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
    let col = create_docs(&s).await;
    let o = batch(&s, vec![chunk(col, Some((3, vec![1.0, 2.0, 3.0])))]).await;
    assert_rejected(&o, "Vektor ohne Fingerprint");

    let bind = submit(
        &s,
        CommitRequest::BindFingerprint {
            tenant: tenant(),
            col,
            dim: 3,
            fingerprint_bytes: Bytes::from_static(b"fp"),
        },
    )
    .await;
    assert!(matches!(bind, CommitOutcome::Committed(_)), "{bind:?}");
    let nan = batch(&s, vec![chunk(col, Some((3, vec![1.0, f32::NAN, 3.0])))]).await;
    assert_rejected(&nan, "NaN im Vektor");
    let inf = batch(
        &s,
        vec![chunk(col, Some((3, vec![f32::INFINITY, 0.0, 0.0])))],
    )
    .await;
    assert_rejected(&inf, "Inf im Vektor");
}

/// Zeichnet die Slots aller `PutRecord`-Ops auf.
#[derive(Default)]
struct SlotRecorder(Mutex<Vec<ChunkSlot>>);

impl CommitApplier for SlotRecorder {
    fn apply_batch(&self, b: &DurableBatch) -> Result<(), ApplyInvariantViolation> {
        let mut g = self.0.lock().unwrap();
        for op in &b.ops {
            if let WalOp::PutRecord { slot, .. } = op {
                g.push(*slot);
            }
        }
        Ok(())
    }

    fn restore(&self, _views: &contextra_ports::FrozenViews) -> contextra_types::Result<()> {
        // Testapplier ohne Segmentstand: Restore bewusst ohne Wirkung.
        Ok(())
    }

    fn freeze_at(&self, seq: CommitSeq) -> contextra_types::Result<FrozenViews> {
        Ok(FrozenViews {
            seq,
            collections: Vec::new(),
        })
    }
}

/// ST-09: `new_next_slot` aus `CompactCutover` steht nicht im WAL; nach Reopen beginnt die
/// neue Generation wieder bei Slot 0 und vergibt Slots doppelt.
#[tokio::test]
async fn st09_cutover_next_slot_survives_reopen() {
    let dir = tempfile::tempdir().unwrap();
    {
        let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
        let col = create_docs(&s).await;
        // Acht Chunks, das Manifest referenziert sieben: Der Cutover vergibt Slots 0..7.
        let mut ops: Vec<StagedOp> = (0..8).map(|_| chunk(col, None)).collect();
        ops.push(staged_manifest(
            col,
            "d",
            (0..7).map(ChunkSlotRef::New).collect(),
        ));
        let o = batch(&s, ops).await;
        assert!(matches!(o, CommitOutcome::Committed(_)), "{o:?}");
        let report = s.compact_collection(tenant(), col).await.unwrap();
        assert_eq!((report.new_gen, report.records), (GenerationId(1), 7));
        drop(s);
    }
    let rec = Arc::new(SlotRecorder::default());
    let s = LsmStorage::open_with_applier(cfg(dir.path()), rec.clone())
        .await
        .unwrap();
    let o = batch(&s, vec![chunk(CatalogColId(1), None)]).await;
    assert!(matches!(o, CommitOutcome::Committed(_)), "{o:?}");
    let slots = rec.0.lock().unwrap().clone();
    assert_eq!(slots.last().copied(), Some(ChunkSlot(7)), "{slots:?}");
}

/// ST-10: Der Datensatzschlüssel trägt keine Generation. Nach einem Cutover mit
/// `new_next_slot = 0` überschreibt Slot 0 der neuen Generation den Datensatz der alten.
#[tokio::test]
async fn st10_record_key_separates_generations() {
    let dir = tempfile::tempdir().unwrap();
    let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
    let col = create_docs(&s).await;
    let put = |rec: &'static [u8]| StagedOp::PutChunk {
        tenant: tenant(),
        col,
        record_bytes: Bytes::from_static(rec),
        vector: None,
    };
    let o = batch(&s, vec![put(b"alt")]).await;
    assert!(matches!(o, CommitOutcome::Committed(_)), "{o:?}");
    // Ohne Manifest wandert kein Datensatz; die neue Generation beginnt bei Slot 0.
    let report = s.compact_collection(tenant(), col).await.unwrap();
    assert_eq!((report.new_gen, report.records), (GenerationId(1), 0));
    let o = batch(&s, vec![put(b"neu")]).await;
    assert!(matches!(o, CommitOutcome::Committed(_)), "{o:?}");

    let mut values: Vec<Vec<u8>> = s
        .scan_prefix(b"t:1:c:1:")
        .await
        .unwrap()
        .into_iter()
        .map(|(_, v)| v.to_vec())
        .filter(|v| v == b"alt" || v == b"neu")
        .collect();
    values.sort();
    assert_eq!(values, vec![b"alt".to_vec(), b"neu".to_vec()]);
}

// ---------------------------------------------------------------------------
// Flush und Aufräumen (Paket S4)
// ---------------------------------------------------------------------------

fn count_files(dir: &std::path::Path, pred: impl Fn(&str) -> bool) -> usize {
    std::fs::read_dir(dir)
        .unwrap()
        .map(Result::unwrap)
        .filter(|e| pred(&e.file_name().to_string_lossy()))
        .count()
}

/// ST-00b: Ein ungepinnter Leser bei alter Seq darf nach einem Flush, der die gesuchte
/// Version verworfen hat, kein leeres oder falsches Ergebnis bekommen, sondern
/// `SnapshotExpired` (`D-103`). `get_at_seq`, `multi_get_at` und `scan_prefix_at`.
#[tokio::test]
async fn st00b_read_below_flush_horizon_is_snapshot_expired() {
    use contextra_types::ContextraError;
    let dir = tempfile::tempdir().unwrap();
    let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
    s.put(TxId::new(1), b"p:k", b"alt").await.unwrap();
    s.commit(TxId::new(1)).await.unwrap();
    let old_seq = s.last_seq_no().await.unwrap();
    s.put(TxId::new(2), b"p:k", b"neu").await.unwrap();
    s.commit(TxId::new(2)).await.unwrap();
    s.flush().await.unwrap();

    fn expired<T>(r: &contextra_types::Result<T>) -> bool {
        matches!(r, Err(ContextraError::SnapshotExpired { .. }))
    }
    let got = s.get_at_seq(b"p:k", old_seq).await;
    assert!(expired(&got), "get_at_seq: {got:?}");
    let many = s.multi_get_at(&[&b"p:k"[..]], old_seq).await;
    assert!(expired(&many), "multi_get_at: {many:?}");
    let scan = s.scan_prefix_at(b"p:", old_seq).await;
    assert!(expired(&scan), "scan_prefix_at: {scan:?}");

    // Aktueller Stand und gepinnte Leser bleiben unberührt (ST-00a: keine Fehlablehnung).
    let now = s.last_seq_no().await.unwrap();
    assert_eq!(
        s.get_at_seq(b"p:k", now).await.unwrap().as_deref(),
        Some(&b"neu"[..])
    );
    let guard = s.pin_current();
    s.put(TxId::new(3), b"p:k", b"neuer").await.unwrap();
    s.commit(TxId::new(3)).await.unwrap();
    s.flush().await.unwrap();
    assert_eq!(
        s.get_at_seq(b"p:k", guard.seq_no())
            .await
            .unwrap()
            .as_deref(),
        Some(&b"neu"[..])
    );
    assert_eq!(
        s.scan_prefix_at(b"p:", guard.seq_no()).await.unwrap().len(),
        1
    );
}

/// ST-14: Jeder Flush legt neue Artefakte an, alte werden nie gelöscht.
#[tokio::test]
async fn st14_old_artifacts_removed_after_flush() {
    let dir = tempfile::tempdir().unwrap();
    let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
    for round in 1..=3u64 {
        s.put(TxId::new(round), format!("k{round}").as_bytes(), b"v")
            .await
            .unwrap();
        s.commit(TxId::new(round)).await.unwrap();
        s.flush().await.unwrap();
    }
    let n = count_files(dir.path(), |n| n.ends_with(".bin") || n.ends_with(".csg"));
    assert_eq!(n, 0, "Katalog und Zeitindex stehen in den SSTables");
}

/// ST-14: Absturz an jeder Stelle eines Flushes (inklusive Aufräumen): Wiederöffnen gelingt,
/// bestätigte Daten sind da, und der nächste Flush räumt Liegengebliebenes ab.
#[tokio::test]
async fn st14_crash_during_flush_cleanup_keeps_data() {
    use contextra_ports::Vfs;
    use contextra_store::{StoreEnv, StoreIo};
    use contextra_testkit::crash_vfs::{CrashPolicy, CrashSeed, CrashVfs};
    use std::collections::BTreeSet;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;

    // Die Verzeichnissperre arbeitet auf dem echten Dateisystem; je Lauf ein echtes
    // Temp-Verzeichnis als Pfad, alle Store-Daten laufen über die CrashVfs.
    let config = |vfs: &CrashVfs, dir: &Path| LsmConfig {
        path: dir.to_path_buf(),
        env: StoreEnv::with_io(StoreIo::new(Arc::new(vfs.clone()))),
        ..Default::default()
    };
    let prepare = || {
        let real = tempfile::tempdir().unwrap();
        let vfs = CrashVfs::new(CrashSeed(0x1414));
        vfs.create_dir_all(real.path()).unwrap();
        vfs.sync_dir(Path::new("/")).unwrap();
        (vfs, real)
    };
    // Erster Flush + zweiter bestätigter Commit; gibt den Store für den zweiten Flush zurück.
    let setup = |vfs: CrashVfs, dir: PathBuf| {
        let cfg = config(&vfs, &dir);
        async move {
            let s = LsmStorage::open(cfg).await.unwrap();
            for i in 1..=2u64 {
                s.put(TxId::new(i), format!("k{i}").as_bytes(), b"v")
                    .await
                    .unwrap();
                s.commit(TxId::new(i)).await.unwrap();
                if i == 1 {
                    s.flush().await.unwrap();
                }
            }
            s
        }
    };
    // Nichts außer dem, was das `MANIFEST` nennt: keine Temp-Datei, keine verwaiste SSTable.
    let assert_tidy = |vfs: &CrashVfs, dir: &Path, context: &str| {
        let manifest = vfs.read(&dir.join("MANIFEST")).unwrap();
        let live = crate::manifest_v3::ManifestFile::parse(manifest).sst_names();
        let names = vfs.list_dir(dir).unwrap();
        let ssts: BTreeSet<_> = names
            .iter()
            .filter(|n| n.ends_with(".sst"))
            .cloned()
            .collect();
        assert_eq!(ssts, live, "{context}");
        assert!(
            !names.iter().any(|n| n.ends_with(".tmp")),
            "{context}: {names:?}"
        );
    };

    let (probe, probe_dir) = prepare();
    let s = setup(probe.clone(), probe_dir.path().to_path_buf()).await;
    let base = probe.op_count();
    s.flush().await.unwrap();
    let total = probe.op_count();
    s.close().await.unwrap();
    assert_tidy(&probe, probe_dir.path(), "ohne Absturz");

    for point in base..=total {
        for policy in [
            CrashPolicy::DropUnsynced,
            CrashPolicy::TornTail { sector: 512 },
            CrashPolicy::PartialNamespace,
        ] {
            let (vfs, real) = prepare();
            let s = setup(vfs.clone(), real.path().to_path_buf()).await;
            vfs.crash_after(point);
            let flushed = s.flush().await;
            drop(s);
            let policy_name = format!("{policy:?}");
            let after = vfs.restart(policy);
            let s = LsmStorage::open(config(&after, real.path()))
                .await
                .unwrap_or_else(|e| {
                    panic!("Reopen nach Crash bei Op {point} ({policy_name}): {e}")
                });
            for i in 1..=2u64 {
                let got = s.get(format!("k{i}").as_bytes()).await.unwrap();
                assert_eq!(
                    got.as_deref(),
                    Some(&b"v"[..]),
                    "k{i} verloren bei Op {point}"
                );
            }
            s.put(TxId::new(3), b"k3", b"v").await.unwrap();
            s.commit(TxId::new(3)).await.unwrap();
            s.flush().await.unwrap();
            s.close().await.unwrap();
            let context = format!("Op {point} ({policy_name}, Flush {flushed:?})");
            assert_tidy(&after, real.path(), &context);
        }
    }
}

/// ST-17: WAL-Segmente unter dem Checkpoint, die der laufende Prozess nicht selbst versiegelt
/// hat (Reste aus einem früheren Lauf oder Absturz), bleiben nach Reopen und Flush liegen.
///
/// Seit ST-18 räumt der Auto-Flush die Segmente schon im ersten Lauf ab; der Rest aus einem
/// abgestürzten Lauf wird deshalb gezielt als altes Segment `wal_000001.wal` angelegt.
#[tokio::test]
async fn st17_old_wal_segments_removed_after_reopen_flush() {
    let dir = tempfile::tempdir().unwrap();
    let small = LsmConfig {
        memtable_size_limit: 64 * 1024,
        ..cfg(dir.path())
    };
    let value = vec![0x5Au8; 8 * 1024];
    {
        let s = LsmStorage::open(small.clone()).await.unwrap();
        for i in 1..=40u64 {
            s.put(TxId::new(i), format!("k{i:03}").as_bytes(), &value)
                .await
                .unwrap();
            s.commit(TxId::new(i)).await.unwrap();
        }
        s.close().await.unwrap();
    }
    let s = LsmStorage::open(small).await.unwrap();
    let stale = dir.path().join("wal_000001.wal");
    assert!(!stale.exists(), "Vorbedingung: Segment 1 schon abgeräumt");
    std::fs::write(&stale, b"Rest eines abgebrochenen Laufs").unwrap();
    s.put(TxId::new(41), b"k041", &value).await.unwrap();
    s.commit(TxId::new(41)).await.unwrap();
    s.flush().await.unwrap();
    assert!(
        !stale.exists(),
        "altes WAL-Segment unter dem Checkpoint liegt noch"
    );
    let is_wal = |n: &str| n.starts_with("wal_") && n.ends_with(".wal");
    let after = count_files(dir.path(), is_wal);
    assert!(after <= 1, "{after} WAL-Segmente nach Flush");
}

/// ST-18: Erreicht die MemTable `memtable_size_limit`, schreibt die Flush-Schleife eine SST.
#[tokio::test]
async fn st18_auto_flush_after_memtable_limit() {
    let dir = tempfile::tempdir().unwrap();
    let small = LsmConfig {
        memtable_size_limit: 64 * 1024,
        ..cfg(dir.path())
    };
    let s = LsmStorage::open(small).await.unwrap();
    let value = vec![0x33u8; 8 * 1024];
    for i in 1..=50u64 {
        s.put(TxId::new(i), format!("k{i:03}").as_bytes(), &value)
            .await
            .unwrap();
        s.commit(TxId::new(i)).await.unwrap();
    }
    let mut ssts = 0;
    for _ in 0..40 {
        ssts = count_files(dir.path(), |n| n.ends_with(".sst"));
        if ssts > 0 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    assert!(ssts > 0, "keine SST nach ~400 KiB bei Limit 64 KiB");
}

/// ST-18: Signale fallen zusammen (keine SST je Commit), `close()` beendet die Schleife
/// ohne Hängen, und alle Daten überstehen Auto-Flush plus Wiederöffnen.
#[tokio::test]
async fn st18_auto_flush_coalesces_and_close_cancels_loop() {
    let dir = tempfile::tempdir().unwrap();
    let small = LsmConfig {
        memtable_size_limit: 16 * 1024,
        ..cfg(dir.path())
    };
    let value = vec![0x44u8; 4 * 1024];
    {
        let s = LsmStorage::open(small.clone()).await.unwrap();
        for i in 1..=60u64 {
            s.put(TxId::new(i), format!("k{i:03}").as_bytes(), &value)
                .await
                .unwrap();
            s.commit(TxId::new(i)).await.unwrap();
        }
        tokio::time::timeout(std::time::Duration::from_secs(10), s.close())
            .await
            .expect("close hängt: Flush-Schleife nicht beendet")
            .unwrap();
    }
    let ssts = count_files(dir.path(), |n| n.ends_with(".sst"));
    assert!(ssts >= 1, "kein Auto-Flush");
    assert!(ssts < 60, "{ssts} SSTs: Signale nicht zusammengefasst");
    let s = LsmStorage::open(small).await.unwrap();
    for i in 1..=60u64 {
        let got = s.get(format!("k{i:03}").as_bytes()).await.unwrap();
        assert_eq!(got.as_deref(), Some(&value[..]), "k{i:03} verloren");
    }
}

// ---------------------------------------------------------------------------
// S2-Abnahme: Live-Zustand == Replay-Zustand
// ---------------------------------------------------------------------------

use proptest::prelude::*;
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
enum Act {
    Create(u8),
    Bind(u32, u32),
    Chunk(u32, bool),
    Retire(u32, u32),
    PutMan(u32, u8, Option<u64>),
    DelMan(u32, u8, u64),
    /// Generationswechsel über den Treiber (WPS-10); `expected_mutation` kennt nur der Aktor.
    Cutover(u32),
    Flush,
    Reopen,
}

fn act() -> impl Strategy<Value = Act> {
    let col = 1u32..=3;
    prop_oneof![
        1 => (0u8..3).prop_map(Act::Create),
        1 => (col.clone(), 2u32..=3).prop_map(|(c, d)| Act::Bind(c, d)),
        3 => (col.clone(), any::<bool>()).prop_map(|(c, v)| Act::Chunk(c, v)),
        1 => (col.clone(), 0u32..6).prop_map(|(c, s)| Act::Retire(c, s)),
        2 => (col.clone(), 0u8..3, proptest::option::of(1u64..4))
            .prop_map(|(c, d, v)| Act::PutMan(c, d, v)),
        1 => (col.clone(), 0u8..3, 1u64..4).prop_map(|(c, d, v)| Act::DelMan(c, d, v)),
        1 => col.prop_map(Act::Cutover),
        1 => Just(Act::Flush),
        1 => Just(Act::Reopen),
    ]
}

fn request(a: &Act) -> Option<CommitRequest> {
    let t = tenant();
    Some(match a {
        Act::Create(n) => CommitRequest::CreateCollection {
            tenant: t,
            name: CollectionName::try_new(format!("c{n}")).unwrap(),
            expected_dim: None,
            fingerprint_bytes: None,
        },
        Act::Bind(c, d) => CommitRequest::BindFingerprint {
            tenant: t,
            col: CatalogColId(*c),
            dim: *d,
            fingerprint_bytes: Bytes::from(format!("fp{d}")),
        },
        Act::Chunk(c, v) => CommitRequest::SubmitBatch {
            ops: vec![chunk(CatalogColId(*c), v.then(|| (2, vec![0.5, 0.25])))],
        },
        Act::Retire(c, s) => CommitRequest::SubmitBatch {
            ops: vec![StagedOp::Retire {
                tenant: t,
                col: CatalogColId(*c),
                gen: contextra_types::GenerationId(0),
                slot: ChunkSlot(*s),
            }],
        },
        Act::PutMan(c, d, v) => CommitRequest::SubmitBatch {
            ops: vec![StagedOp::PutManifest {
                tenant: t,
                col: CatalogColId(*c),
                expected_version: *v,
                doc_key: doc(&format!("d{d}")),
                manifest_bytes: Bytes::from_static(b"m"),
            }],
        },
        Act::DelMan(c, d, v) => CommitRequest::SubmitBatch {
            ops: vec![StagedOp::DeleteManifest {
                tenant: t,
                col: CatalogColId(*c),
                expected_version: *v,
                doc_key: doc(&format!("d{d}")),
            }],
        },
        Act::Cutover(_) | Act::Flush | Act::Reopen => return None,
    })
}

/// Zeichnet die WAL-Ops je Sequenz auf; ein Replay muss dieselben Ops liefern.
type OpsLog = (BTreeMap<u64, Vec<WalOp>>, Vec<String>);
#[derive(Default)]
struct OpsRecorder(Mutex<OpsLog>);

impl CommitApplier for OpsRecorder {
    fn apply_batch(&self, b: &DurableBatch) -> Result<(), ApplyInvariantViolation> {
        let mut g = self.0.lock().unwrap();
        let seq = b.commit_seq.as_u64();
        if let Some(prev) = g.0.get(&seq) {
            if *prev != b.ops {
                g.1.push(format!("seq {seq}: Replay weicht ab"));
            }
        }
        g.0.insert(seq, b.ops.clone());
        Ok(())
    }

    fn restore(&self, _views: &contextra_ports::FrozenViews) -> contextra_types::Result<()> {
        // Testapplier ohne Segmentstand: Restore bewusst ohne Wirkung.
        Ok(())
    }

    fn freeze_at(&self, seq: CommitSeq) -> contextra_types::Result<FrozenViews> {
        Ok(FrozenViews {
            seq,
            collections: Vec::new(),
        })
    }
}

async fn run_acts(acts: &[Act], restarts: bool) -> (Vec<String>, Arc<OpsRecorder>) {
    let dir = tempfile::tempdir().unwrap();
    let rec = Arc::new(OpsRecorder::default());
    let open = || LsmStorage::open_with_applier(cfg(dir.path()), rec.clone());
    let mut s = open().await.unwrap();
    let mut outcomes = Vec::new();
    for a in acts {
        if let Act::Cutover(c) = a {
            // Ohne `cutover_seq`: Der Bericht soll nur Zulassung und Inhalt vergleichen.
            let r = s.compact_collection(tenant(), CatalogColId(*c)).await;
            outcomes.push(format!(
                "{:?}",
                r.map(|r| (r.new_gen, r.records, r.manifests))
            ));
            continue;
        }
        match (request(a), restarts) {
            (Some(req), _) => outcomes.push(format!("{:?}", s.submit_commit(req).await)),
            (None, false) => {}
            (None, true) => {
                if matches!(a, Act::Flush) {
                    s.flush().await.unwrap();
                } else {
                    drop(s);
                    s = open().await.unwrap();
                }
            }
        }
    }
    drop(s);
    (outcomes, rec)
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 48, ..ProptestConfig::default() })]

    /// Zulassung nach Flush/Neustart entscheidet gleich wie ohne; die Ops sind identisch.
    #[test]
    fn s2_live_state_equals_replay_state(acts in proptest::collection::vec(act(), 1..40)) {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let (live, rec_live) = rt.block_on(run_acts(&acts, false));
        let (replayed, rec_replay) = rt.block_on(run_acts(&acts, true));
        prop_assert_eq!(live, replayed);
        let a = rec_live.0.lock().unwrap();
        let b = rec_replay.0.lock().unwrap();
        prop_assert!(b.1.is_empty(), "{:?}", b.1);
        prop_assert_eq!(&a.0, &b.0);
    }
}

// ---------------------------------------------------------------------------
// ST-21: Poison-Ursache bei verletzter Applier-Invariante
// ---------------------------------------------------------------------------

struct RejectingApplier;

impl CommitApplier for RejectingApplier {
    fn apply_batch(&self, b: &DurableBatch) -> Result<(), ApplyInvariantViolation> {
        Err(ApplyInvariantViolation {
            seq: b.commit_seq,
            op_index: 0,
            reason: "Test".into(),
        })
    }

    fn restore(&self, _views: &contextra_ports::FrozenViews) -> contextra_types::Result<()> {
        // Testapplier ohne Segmentstand: Restore bewusst ohne Wirkung.
        Ok(())
    }

    fn freeze_at(&self, seq: CommitSeq) -> contextra_types::Result<FrozenViews> {
        Ok(FrozenViews {
            seq,
            collections: Vec::new(),
        })
    }
}

#[tokio::test]
async fn st21_applier_violation_poisons_with_own_cause() {
    let dir = tempfile::tempdir().unwrap();
    let s = LsmStorage::open_with_applier(cfg(dir.path()), Arc::new(RejectingApplier))
        .await
        .unwrap();
    let out = s
        .submit_commit(CommitRequest::CreateCollection {
            tenant: tenant(),
            name: CollectionName::try_new("docs").unwrap(),
            expected_dim: None,
            fingerprint_bytes: None,
        })
        .await;
    assert!(
        matches!(out, CommitOutcome::DurabilityOutcomeUnknown { .. }),
        "{out:?}"
    );
    match s.flush().await {
        Err(contextra_types::ContextraError::Poisoned { cause }) => {
            assert_eq!(
                cause,
                contextra_types::PoisonCauseKind::ApplyInvariantViolated
            );
        }
        other => panic!("Poisoned erwartet, war {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// Umgebung (ST-15)
// ---------------------------------------------------------------------------

/// Delegiert an `RealFs` und protokolliert jeden über das VFS geöffneten Pfad.
struct RecordingVfs {
    inner: contextra_store::io_seam::RealFs,
    opened: Mutex<Vec<std::path::PathBuf>>,
}

impl contextra_ports::Vfs for RecordingVfs {
    fn open(
        &self,
        path: &std::path::Path,
        opts: &contextra_ports::VfsOpenOptions,
    ) -> contextra_types::Result<Box<dyn contextra_ports::VfsFile>> {
        self.opened.lock().unwrap().push(path.to_path_buf());
        self.inner.open(path, opts)
    }
    fn read(&self, path: &std::path::Path) -> contextra_types::Result<Vec<u8>> {
        self.opened.lock().unwrap().push(path.to_path_buf());
        self.inner.read(path)
    }
    fn write_atomic(&self, path: &std::path::Path, data: &[u8]) -> contextra_types::Result<()> {
        self.inner.write_atomic(path, data)
    }
    fn create_dir_all(&self, path: &std::path::Path) -> contextra_types::Result<()> {
        self.inner.create_dir_all(path)
    }
    fn remove_file(&self, path: &std::path::Path) -> contextra_types::Result<()> {
        self.inner.remove_file(path)
    }
    fn rename(&self, from: &std::path::Path, to: &std::path::Path) -> contextra_types::Result<()> {
        self.inner.rename(from, to)
    }
    fn read_dir(&self, path: &std::path::Path) -> contextra_types::Result<Vec<std::path::PathBuf>> {
        self.inner.read_dir(path)
    }
    fn exists(&self, path: &std::path::Path) -> contextra_types::Result<bool> {
        self.inner.exists(path)
    }
    fn len(&self, path: &std::path::Path) -> contextra_types::Result<u64> {
        self.inner.len(path)
    }
    fn list_dir(&self, path: &std::path::Path) -> contextra_types::Result<Vec<String>> {
        self.inner.list_dir(path)
    }
    fn sync_dir(&self, path: &std::path::Path) -> contextra_types::Result<()> {
        self.inner.sync_dir(path)
    }
    fn set_readonly(&self, path: &std::path::Path) -> contextra_types::Result<()> {
        self.inner.set_readonly(path)
    }
}

/// ST-15: Der WAL-Writer und der Replay greifen am konfigurierten VFS vorbei direkt auf
/// das Dateisystem zu.
#[tokio::test]
async fn st15_wal_goes_through_configured_vfs() {
    let dir = tempfile::tempdir().unwrap();
    let vfs = Arc::new(RecordingVfs {
        inner: contextra_store::io_seam::RealFs,
        opened: Mutex::new(Vec::new()),
    });
    let config = LsmConfig {
        env: contextra_store::StoreEnv::with_io(contextra_store::io_seam::StoreIo::new(
            Arc::clone(&vfs) as Arc<dyn contextra_ports::Vfs>,
        )),
        ..cfg(dir.path())
    };
    {
        let s = LsmStorage::open(config.clone()).await.unwrap();
        s.put(TxId::new(1), b"k", b"v").await.unwrap();
        s.commit(TxId::new(1)).await.unwrap();
        drop(s);
    }
    let is_wal = |p: &std::path::PathBuf| {
        p.file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with("wal_") && n.ends_with(".wal"))
    };
    let writes = vfs
        .opened
        .lock()
        .unwrap()
        .iter()
        .filter(|p| is_wal(p))
        .count();
    assert!(writes > 0, "WAL-Writer hat das VFS umgangen");
    vfs.opened.lock().unwrap().clear();

    let s = LsmStorage::open(config).await.unwrap();
    assert_eq!(s.get(b"k").await.unwrap().as_deref(), Some(&b"v"[..]));
    let reads = vfs
        .opened
        .lock()
        .unwrap()
        .iter()
        .filter(|p| is_wal(p))
        .count();
    assert!(reads > 0, "WAL-Replay hat das VFS umgangen");
}

/// Liefert beim Einfrieren zwei Collections mit je einem HNSW-Snapshot.
struct TwoHnswApplier;

impl CommitApplier for TwoHnswApplier {
    fn apply_batch(&self, _b: &DurableBatch) -> Result<(), ApplyInvariantViolation> {
        Ok(())
    }

    fn restore(&self, _views: &contextra_ports::FrozenViews) -> contextra_types::Result<()> {
        // Testapplier ohne Segmentstand: Restore bewusst ohne Wirkung.
        Ok(())
    }

    fn freeze_at(&self, seq: CommitSeq) -> contextra_types::Result<FrozenViews> {
        let view = |col: u32| contextra_ports::FrozenCollectionView {
            tenant: tenant(),
            col: CatalogColId(col),
            gen: GenerationId(0),
            next_slot: 0,
            vectors: Vec::new(),
            text_postings: Vec::new(),
            doc_lengths: Vec::new(),
            vis_entries: Vec::new(),
            hnsw_snapshot: Some((0, Bytes::from(vec![u8::try_from(col).unwrap(); 8]))),
            text_analyzer_fp: None,
        };
        Ok(FrozenViews {
            seq,
            collections: vec![view(1), view(2)],
        })
    }
}

/// ST-13: Das Manifest hält je Flush nur einen HNSW-Snapshot; bei zwei Collections bleibt
/// nur der der letzten referenziert, die anderen Dateien sind verwaist.
#[tokio::test]
async fn st13_every_collection_hnsw_snapshot_is_referenced() {
    let dir = tempfile::tempdir().unwrap();
    let s = LsmStorage::open_with_applier(cfg(dir.path()), Arc::new(TwoHnswApplier))
        .await
        .unwrap();
    let col = create_docs(&s).await;
    let o = batch(&s, vec![chunk(col, None)]).await;
    assert!(matches!(o, CommitOutcome::Committed(_)), "{o:?}");
    s.force_flush().await.unwrap();

    let on_disk: std::collections::BTreeSet<String> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.starts_with("hnsw-"))
        .collect();
    assert_eq!(on_disk.len(), 2, "{on_disk:?}");
    let referenced: std::collections::BTreeSet<String> = s
        .latest_fused_artifacts()
        .await
        .hnsw_snapshots
        .into_iter()
        .map(|(_, n)| n)
        .collect();
    assert_eq!(referenced, on_disk);

    // Liste übersteht das Wiedereinlesen des Manifests (Flag 2).
    drop(s);
    let s = LsmStorage::open_with_applier(cfg(dir.path()), Arc::new(TwoHnswApplier))
        .await
        .unwrap();
    let reread: std::collections::BTreeSet<String> = s
        .latest_fused_artifacts()
        .await
        .hnsw_snapshots
        .into_iter()
        .map(|(_, n)| n)
        .collect();
    assert_eq!(reread, on_disk);
}

/// ST-03: `Committed` meldet die im Aktor vergebenen Slots je `PutChunk` in Batch-Reihenfolge,
/// identisch zu dem, was der Applier sieht.
#[tokio::test]
async fn st03_committed_reports_assigned_slots() {
    let dir = tempfile::tempdir().unwrap();
    let rec = Arc::new(SlotRecorder::default());
    let s = LsmStorage::open_with_applier(cfg(dir.path()), rec.clone())
        .await
        .unwrap();
    let col = create_docs(&s).await;
    let o = batch(&s, vec![chunk(col, None), chunk(col, None)]).await;
    let CommitOutcome::Committed(receipt) = o else {
        panic!("{o:?}");
    };
    let seen = rec.0.lock().unwrap().clone();
    assert_eq!(receipt.slots, vec![ChunkSlot(0), ChunkSlot(1)]);
    assert_eq!(receipt.slots, seen);
    let o2 = batch(&s, vec![chunk(col, None)]).await;
    let CommitOutcome::Committed(r2) = o2 else {
        panic!("{o2:?}");
    };
    assert_eq!(r2.slots, vec![ChunkSlot(2)]);
    assert!(r2.seq > receipt.seq);
}

#[derive(Default)]
struct VectorApplier {
    vectors: std::sync::Mutex<Vec<(ChunkSlot, u32, Vec<f32>)>>,
}

impl CommitApplier for VectorApplier {
    fn apply_batch(
        &self,
        batch: &contextra_ports::DurableBatch,
    ) -> std::result::Result<(), contextra_ports::ApplyInvariantViolation> {
        let mut guard = self.vectors.lock().unwrap();
        for op in &batch.ops {
            if let contextra_ports::WalOp::PutVector {
                slot, dim, values, ..
            } = op
            {
                guard.push((*slot, *dim, values.clone()));
            }
        }
        Ok(())
    }

    fn restore(&self, _views: &contextra_ports::FrozenViews) -> contextra_types::Result<()> {
        // Testapplier ohne Segmentstand: Restore bewusst ohne Wirkung.
        Ok(())
    }

    fn freeze_at(&self, seq: CommitSeq) -> contextra_types::Result<contextra_ports::FrozenViews> {
        let guard = self.vectors.lock().unwrap();
        let vectors = guard.clone();
        let view = contextra_ports::FrozenCollectionView {
            tenant: tenant(),
            col: CatalogColId(1),
            gen: GenerationId::INITIAL,
            next_slot: vectors.len() as u32,
            vectors,
            text_postings: Vec::new(),
            doc_lengths: Vec::new(),
            vis_entries: Vec::new(),
            hnsw_snapshot: None,
            text_analyzer_fp: None,
        };
        Ok(contextra_ports::FrozenViews {
            seq,
            collections: vec![view],
        })
    }
}

/// ST-02 (`PLAN.md` Schritt 2): Vektoren, die über `submit_commit` + `CommitApplier` geschrieben
/// wurden, überleben `close()` und `open_with_applier()` sowohl über WAL-Replay als auch über
/// persistierte `FusedFlushArtifacts` (`.vseg` + `vis_table`).
#[tokio::test]
async fn vectors_survive_close_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let expected_vec = vec![0.25_f32, 0.5, 0.75, 1.0];

    {
        let applier = Arc::new(VectorApplier::default());
        let s = LsmStorage::open_with_applier(cfg(dir.path()), applier.clone())
            .await
            .unwrap();
        let col = create_docs(&s).await;
        let bind = submit(
            &s,
            CommitRequest::BindFingerprint {
                tenant: tenant(),
                col,
                dim: 4,
                fingerprint_bytes: Bytes::from_static(b"fp-4d"),
            },
        )
        .await;
        assert!(matches!(bind, CommitOutcome::Committed(_)), "{bind:?}");
        let o = batch(&s, vec![chunk(col, Some((4, expected_vec.clone())))]).await;
        assert!(matches!(o, CommitOutcome::Committed(_)), "{o:?}");
        assert_eq!(applier.vectors.lock().unwrap().len(), 1);
        s.force_flush().await.unwrap();
        let artifacts = s.latest_fused_artifacts().await;
        assert!(
            artifacts
                .segments
                .iter()
                .any(|r| r.kind == contextra_store::csg2::Csg2Kind::Vector),
            "ST-02: force_flush must persist vector segment"
        );
        // Ein zweiter Vektor bleibt im WAL-Tail bis close()/reopen():
        let o2 = batch(&s, vec![chunk(col, Some((4, vec![1.0, 0.0, 0.0, 0.0])))]).await;
        assert!(matches!(o2, CommitOutcome::Committed(_)), "{o2:?}");
        s.close().await.unwrap();
    }

    // Neustart nach sauberem `close()`: Manifest liefert die geflushten Segmente
    // (da `close()` selbst flusht, liegen beide Vektoren in Vektor- und vis-Segmenten).
    let applier_after_close = Arc::new(VectorApplier::default());
    let s2 = LsmStorage::open_with_applier(cfg(dir.path()), applier_after_close.clone())
        .await
        .unwrap();
    let artifacts_after = s2.latest_fused_artifacts().await;
    assert!(
        artifacts_after
            .segments
            .iter()
            .any(|r| r.kind == contextra_store::csg2::Csg2Kind::Vector),
        "ST-02: persisted vector segments must survive close/reopen"
    );
    for seg in &artifacts_after.segments {
        let meta = std::fs::metadata(dir.path().join(&seg.file))
            .expect("ST-02: segment file must exist on disk after reopen");
        assert_eq!(
            meta.len(),
            seg.len,
            "ST-02: segment {} must match the manifest length",
            seg.file
        );
    }

    // Ein weiterer Vektor-Commit ohne `close()` (abrupter Drop) muss beim nächsten
    // `open_with_applier()` über WAL-Replay in `CommitApplier::apply_batch` landen:
    let col = CatalogColId(1);
    let o3 = batch(&s2, vec![chunk(col, Some((4, vec![0.0, 0.0, 1.0, 0.0])))]).await;
    assert!(matches!(o3, CommitOutcome::Committed(_)), "{o3:?}");
    drop(s2);

    let applier_after_crash = Arc::new(VectorApplier::default());
    let s3 = LsmStorage::open_with_applier(cfg(dir.path()), applier_after_crash.clone())
        .await
        .unwrap();
    let replayed = applier_after_crash.vectors.lock().unwrap().clone();
    assert_eq!(
        replayed.len(),
        1,
        "ST-02: WAL-tail vector must be replayed into CommitApplier on reopen"
    );
    assert_eq!(replayed[0].2, vec![0.0, 0.0, 1.0, 0.0]);
    s3.close().await.unwrap();
}

/// ST-13 (`PLAN.md` Schritt 2): Zwei Collections behalten beide HNSW-Snapshots über `close()` + Reopen.
#[tokio::test]
async fn two_collections_keep_both_hnsw() {
    let dir = tempfile::tempdir().unwrap();
    let expected_hnsw: std::collections::BTreeSet<String>;
    {
        let s = LsmStorage::open_with_applier(cfg(dir.path()), Arc::new(TwoHnswApplier))
            .await
            .unwrap();
        let col = create_docs(&s).await;
        let o = batch(&s, vec![chunk(col, None)]).await;
        assert!(matches!(o, CommitOutcome::Committed(_)), "{o:?}");
        s.force_flush().await.unwrap();
        expected_hnsw = s
            .latest_fused_artifacts()
            .await
            .hnsw_snapshots
            .into_iter()
            .map(|(_, name)| name)
            .collect();
        assert_eq!(
            expected_hnsw.len(),
            2,
            "ST-13: both collections must have HNSW snapshots: {expected_hnsw:?}"
        );
        s.close().await.unwrap();
    }

    let s2 = LsmStorage::open_with_applier(cfg(dir.path()), Arc::new(TwoHnswApplier))
        .await
        .unwrap();
    let after: std::collections::BTreeSet<String> = s2
        .latest_fused_artifacts()
        .await
        .hnsw_snapshots
        .into_iter()
        .map(|(_, name)| name)
        .collect();
    assert_eq!(
        after, expected_hnsw,
        "ST-13: both HNSW snapshots must survive close/reopen"
    );
    for name in &after {
        assert!(dir.path().join(name).exists(), "HNSW file {name} missing");
    }
    s2.close().await.unwrap();
}

/// Schritt 3 (`V3E`, SPEC §6.9): Bricht ein `async`-Aufrufer die `submit_commit`-Future ab,
/// läuft ein bereits eingereichter Commit im WAL-Writer-Aktor sauber zu Ende; der Store bleibt
/// konsistent (kein halber Zustand, kein Deadlock, kein Poison), und das Ergebnis ist über
/// die publizierte `CommitSeq` bzw. `visible_seq` deterministisch abfragbar.
#[tokio::test]
async fn cancelled_submit_has_defined_outcome() {
    let dir = tempfile::tempdir().unwrap();
    let rec = Arc::new(SlotRecorder::default());
    let s = Arc::new(
        LsmStorage::open_with_applier(cfg(dir.path()), rec.clone())
            .await
            .unwrap(),
    );
    let col = create_docs(&s).await;

    // 1. Starte `submit_commit` und brich die Future sofort nach dem ersten Poll ab.
    let mut cancelled_fut = Box::pin(batch(&s, vec![chunk(col, None)]));
    // Einmal pollen, damit der Request in den Aktor-Kanal übergeben wird, dann sofort droppen:
    let _ = std::future::poll_fn(|cx| {
        let _ = std::future::Future::poll(cancelled_fut.as_mut(), cx);
        std::task::Poll::Ready(())
    })
    .await;
    drop(cancelled_fut);

    // 2. Ein direkt nachfolgender Commit muss ohne Deadlock/Poison durchlaufen und
    //    eine definierte `CommitSeq` liefern.
    let followup = batch(&s, vec![chunk(col, None)]).await;
    let CommitOutcome::Committed(receipt) = followup else {
        panic!("nach Cancel eines Aufrufers muss der Folge-Commit sauber committen: {followup:?}");
    };

    // 3. Zustand ist eindeutig: entweder wurde der abgebrochene Commit vollständig ausgeführt
    //    (2 Slots: [0, 1]) oder gar nicht eingereiht (1 Slot: [0]) — niemals ein halber Zustand.
    let applied_slots = rec.0.lock().unwrap().clone();
    assert!(
        applied_slots == vec![ChunkSlot(0)] || applied_slots == vec![ChunkSlot(0), ChunkSlot(1)],
        "undefinierter/halber Zustand nach Cancel: slots={applied_slots:?}, followup={receipt:?}"
    );
    assert_eq!(
        applied_slots.last().copied(),
        receipt.slots.last().copied(),
        "Folge-Commit muss konsistent am Ende der vergebenen Slots stehen"
    );
    s.close().await.unwrap();
}

async fn store_mit_einem_commit(dir: &std::path::Path) {
    let s = LsmStorage::open(cfg(dir)).await.unwrap();
    s.put(TxId::new(1), b"k", b"v").await.unwrap();
    s.commit(TxId::new(1)).await.unwrap();
    drop(s);
}

/// `B-08`: SIGKILL nach der Null-Vorabfüllung, aber vor dem ersten Frame-Schreiben. Das letzte
/// Segment besteht vollständig aus Nullen und hat nie etwas Bestätigtes getragen.
#[tokio::test]
async fn b08_prezeroed_tail_segment_after_crash_opens() {
    for len in [24usize, 4096, 106_496] {
        let dir = tempfile::tempdir().unwrap();
        store_mit_einem_commit(dir.path()).await;
        std::fs::write(dir.path().join("wal_000002.wal"), vec![0u8; len]).unwrap();

        for round in 0..2u64 {
            let s = LsmStorage::open(cfg(dir.path()))
                .await
                .unwrap_or_else(|e| panic!("len {len}, Öffnen {round}: {e:?}"));
            assert_eq!(s.get(b"k").await.unwrap().as_deref(), Some(b"v".as_slice()));
            let tx = TxId::new(100 + round);
            s.put(tx, format!("n{round}").as_bytes(), b"w")
                .await
                .unwrap();
            s.commit(tx).await.unwrap();
            for r in 0..=round {
                assert_eq!(
                    s.get(format!("n{r}").as_bytes()).await.unwrap().as_deref(),
                    Some(b"w".as_slice())
                );
            }
        }
    }
}

/// `B-08`, Grenze: Ein genullter Header mit späteren Nutzbytes verschwindet nie still
/// (`D-183` Nr. 10). `Fail` lehnt ab und fasst die Datei nicht an, `Quarantine` sichert alle
/// Bytes und meldet sie. Steht dahinter noch ein Frame, lehnen beide ab (`wal_header_lost.rs`).
#[tokio::test]
async fn b08_zeroed_header_with_data_is_refused_or_reported() {
    let dir = tempfile::tempdir().unwrap();
    store_mit_einem_commit(dir.path()).await;
    let seg = dir.path().join("wal_000002.wal");
    let mut bytes = vec![0u8; 8192];
    bytes[5000] = 1;
    std::fs::write(&seg, &bytes).unwrap();

    let fail = LsmConfig {
        wal_tail_policy: WalTailPolicy::Fail,
        ..cfg(dir.path())
    };
    assert!(LsmStorage::open(fail).await.is_err());
    assert_eq!(std::fs::read(&seg).unwrap(), bytes);

    let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
    let loss = s.open_report().wal_tail_loss.clone().expect("gemeldet");
    assert_eq!((loss.segment, loss.offset, loss.bytes), (2, 0, 5001));
    assert_eq!(std::fs::read(&loss.quarantine_path).unwrap(), bytes[..5001]);
    assert_eq!(s.get(b"k").await.unwrap().as_deref(), Some(b"v".as_slice()));
}
