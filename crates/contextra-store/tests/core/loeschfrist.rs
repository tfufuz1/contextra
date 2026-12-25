//! Löschfrist im laufenden Store (`B-593`, `L-3`/`L-4`, `INV-DELETE-5`, `INV-CLOCK-1`).
//!
//! Alle Zeiten kommen aus simulierten Uhren. Geprüft wird durch Bytesuche in jeder Datei des
//! Datenverzeichnisses: Nach der Frist darf weder die abgelöste Fassung noch ein gelöschter
//! Schlüssel irgendwo liegen, ohne dass jemand `erase` ruft.

use bytes::Bytes;
use contextra_ports::{Clock, CommitOutcome, CommitRequest, StagedOp, StorageEngine};
use contextra_store::io_seam::StoreEnv;
use contextra_store::record::{
    manifest_key, record_key, ChunkSlotRef, DocumentManifest, ManifestSource,
    StagedDocumentManifest,
};
use contextra_store::{LsmConfig, LsmStorage};
use contextra_testkit::ManualClock;
use contextra_types::{
    CatalogColId, ChunkSlot, CollectionName, ContextraError, DeploymentProfile, DocKey,
    GenerationId, TenantId, TxId,
};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

const HOUR: Duration = Duration::from_secs(3_600);

/// Wanduhr und monotone Uhr getrennt stellbar.
#[derive(Default)]
struct TwoClocks {
    wall_ms: AtomicU64,
    mono_ms: AtomicU64,
}

impl Clock for TwoClocks {
    fn now_unix_nanos(&self) -> u64 {
        self.wall_ms.load(Ordering::SeqCst) * 1_000_000
    }
    fn monotonic_nanos(&self) -> u64 {
        self.mono_ms.load(Ordering::SeqCst) * 1_000_000
    }
}

/// `tick` ist der Takt des Hintergrundlaufs; `HOUR` schaltet ihn für die Testdauer praktisch ab.
fn config(dir: &Path, clock: Arc<dyn Clock>, tick: Duration) -> LsmConfig {
    let mut config = LsmConfig {
        path: dir.to_path_buf(),
        env: StoreEnv {
            clock,
            ..StoreEnv::system()
        },
        ..Default::default()
    };
    config.compaction.tombstone_deadline = HOUR * 24;
    config.compaction.check_interval = tick;
    config
}

async fn open(dir: &Path, clock: &Arc<ManualClock>) -> LsmStorage {
    LsmStorage::open(config(dir, Arc::clone(clock) as _, HOUR))
        .await
        .expect("open")
}

async fn put(store: &LsmStorage, tx: u64, key: &str, value: &str) {
    store
        .put(TxId(tx), key.as_bytes(), value.as_bytes())
        .await
        .expect("put");
    store.commit(TxId(tx)).await.expect("commit");
}

async fn delete(store: &LsmStorage, tx: u64, key: &str) {
    store
        .delete(TxId(tx), key.as_bytes())
        .await
        .expect("delete");
    store.commit(TxId(tx)).await.expect("commit");
}

/// Dateien unter `dir`, die `needle` enthalten.
fn files_with(dir: &Path, needle: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(next) = pending.pop() {
        for entry in std::fs::read_dir(next).expect("read_dir") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                pending.push(path);
                continue;
            }
            // Der Hintergrundlauf darf zwischen Auflisten und Lesen aufräumen.
            let bytes = match contextra_testkit::canary::read_file(&path) {
                Ok(bytes) => bytes,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) => panic!("{}: {error}", path.display()),
            };
            if bytes.windows(needle.len()).any(|w| w == needle.as_bytes()) {
                found.push(path.display().to_string());
            }
        }
    }
    found
}

/// Wartet (höchstens 20 s Echtzeit), bis der Hintergrundlauf `needle` entfernt hat.
async fn wait_until_gone(dir: &Path, needle: &str) {
    for _ in 0..2_000 {
        if files_with(dir, needle).is_empty() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("{needle} liegt noch in {:?}", files_with(dir, needle));
}

/// 30 Tage, jeden Tag eine Löschung, alle drei Tage ein Neustart. Die Wanduhr beginnt danach
/// wieder bei null wie auf einem Gerät ohne RTC: Nur der Zeitstand im `MANIFEST` zählt weiter.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn frist_kein_geloeschter_schluessel_ueberlebt_30_tage_und_neustarts() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut clock = Arc::new(ManualClock::default());
    let mut store = open(dir.path(), &clock).await;
    for day in 0..30u64 {
        let key = format!("kanarie-schluessel-{day:02}");
        let value = format!("kanarie-wert-{day:02}");
        put(&store, day * 2 + 1, &key, &value).await;
        store.flush().await.expect("flush");
        delete(&store, day * 2 + 2, &key).await;
        assert!(
            !files_with(dir.path(), &value).is_empty(),
            "Positivkontrolle"
        );

        if day % 3 == 2 {
            store.close().await.expect("close");
            drop(store);
            clock = Arc::new(ManualClock::new(0));
            store = open(dir.path(), &clock).await;
        }
        for _ in 0..24 {
            clock.advance(HOUR);
            store.run_deadline_maintenance().await.expect("maintain");
        }
        assert_eq!(
            files_with(dir.path(), &value),
            Vec::<String>::new(),
            "Tag {day}"
        );
        assert_eq!(
            files_with(dir.path(), &key),
            Vec::<String>::new(),
            "Tag {day}"
        );
    }
    store.close().await.expect("close");
}

/// Eine überschriebene Fassung hat keinen Grabstein und muss trotzdem zur Frist verschwinden.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn frist_entfernt_ueberschriebene_fassungen() {
    let dir = tempfile::tempdir().expect("tempdir");
    let clock = Arc::new(ManualClock::default());
    let store = open(dir.path(), &clock).await;
    put(&store, 1, "dokument", "kanarie-fassung-eins").await;
    store.flush().await.expect("flush");
    put(&store, 2, "dokument", "kanarie-fassung-zwei").await;
    store.flush().await.expect("flush");

    clock.advance(HOUR * 23);
    store.run_deadline_maintenance().await.expect("maintain");
    assert!(
        !files_with(dir.path(), "kanarie-fassung-eins").is_empty(),
        "vor der Frist passiert nichts"
    );
    clock.advance(HOUR);
    store.run_deadline_maintenance().await.expect("maintain");
    assert_eq!(
        files_with(dir.path(), "kanarie-fassung-eins"),
        Vec::<String>::new()
    );
    assert_eq!(
        store.get(b"dokument").await.expect("get").as_deref(),
        Some(b"kanarie-fassung-zwei".as_slice())
    );
    store.close().await.expect("close");
}

/// Ruhender Store: Der Grabstein liegt nur in der MemTable, niemand schreibt und niemand ruft
/// eine Wartung. Der Takt des Stores hält die Frist allein.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn frist_haelt_auch_im_ruhenden_store() {
    let dir = tempfile::tempdir().expect("tempdir");
    let clock = Arc::new(ManualClock::default());
    let tick = Duration::from_millis(10);
    let store = LsmStorage::open(config(dir.path(), Arc::clone(&clock) as _, tick))
        .await
        .expect("open");
    put(&store, 1, "kanarie-ruhend", "kanarie-ruhend-wert").await;
    store.flush().await.expect("flush");
    delete(&store, 2, "kanarie-ruhend").await;

    clock.advance(HOUR * 13);
    tokio::time::sleep(Duration::from_millis(100)).await;
    clock.advance(HOUR * 11);
    wait_until_gone(dir.path(), "kanarie-ruhend").await;
    assert_eq!(store.get(b"kanarie-ruhend").await.expect("get"), None);
    store.close().await.expect("close");
}

/// Die Wanduhr springt um Jahre zurück: Die Frist läuft mit der monotonen Uhr weiter.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn frist_uhr_ruecksprung_verschiebt_nicht() {
    let dir = tempfile::tempdir().expect("tempdir");
    let start = 10 * 365 * 24 * 3_600_000u64;
    let clock = Arc::new(TwoClocks::default());
    clock.wall_ms.store(start, Ordering::SeqCst);
    let store = LsmStorage::open(config(dir.path(), Arc::clone(&clock) as _, HOUR))
        .await
        .expect("open");
    put(&store, 1, "kanarie-sprung", "kanarie-sprung-wert").await;
    store.flush().await.expect("flush");
    delete(&store, 2, "kanarie-sprung").await;

    clock.wall_ms.store(1, Ordering::SeqCst);
    for hour in 1..=24u64 {
        clock.mono_ms.store(hour * 3_600_000, Ordering::SeqCst);
        store.run_deadline_maintenance().await.expect("maintain");
    }
    assert_eq!(
        files_with(dir.path(), "kanarie-sprung"),
        Vec::<String>::new()
    );
    store.close().await.expect("close");
}

/// Absturz nach 20 ruhigen Stunden ohne RTC: Der Takt hat die Zeit festgehalten, fünf weitere
/// Stunden genügen.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn frist_ruhezeit_ueberlebt_einen_absturz() {
    let dir = tempfile::tempdir().expect("tempdir");
    let clock = Arc::new(ManualClock::default());
    let tick = Duration::from_millis(10);
    let store = LsmStorage::open(config(dir.path(), Arc::clone(&clock) as _, tick))
        .await
        .expect("open");
    put(&store, 1, "kanarie-absturz", "kanarie-absturz-wert").await;
    store.flush().await.expect("flush");
    delete(&store, 2, "kanarie-absturz").await;
    store.flush().await.expect("flush");
    clock.advance(HOUR * 20);
    tokio::time::sleep(Duration::from_millis(300)).await;
    // Ohne `close`: Kein Abschlussschreiben hält die Zeit nachträglich fest.
    drop(store);

    let clock = Arc::new(ManualClock::new(0));
    let store = open(dir.path(), &clock).await;
    clock.advance(HOUR * 5);
    store.run_deadline_maintenance().await.expect("maintain");
    assert_eq!(
        files_with(dir.path(), "kanarie-absturz"),
        Vec::<String>::new()
    );
    store.close().await.expect("close");
}

/// `Regulated` verkürzt die Frist auf 24 Stunden, ohne Profil gelten 7 Tage.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn frist_regulated_24_stunden_sonst_7_tage() {
    for (profile, hours) in [(Some(DeploymentProfile::Regulated), 24), (None, 168)] {
        let dir = tempfile::tempdir().expect("tempdir");
        let clock = Arc::new(ManualClock::default());
        let mut cfg = config(dir.path(), Arc::clone(&clock) as _, HOUR * 1000);
        cfg.compaction = Default::default();
        cfg.compaction.check_interval = HOUR * 1000;
        cfg.profile = profile;
        let store = LsmStorage::open(cfg).await.expect("open");
        put(&store, 1, "kanarie-profil", "kanarie-profil-wert").await;
        store.flush().await.expect("flush");
        delete(&store, 2, "kanarie-profil").await;
        store.flush().await.expect("flush");

        clock.advance(HOUR * (hours - 1));
        store.run_deadline_maintenance().await.expect("maintain");
        assert!(
            !files_with(dir.path(), "kanarie-profil").is_empty(),
            "{profile:?}: vor der Frist"
        );
        clock.advance(HOUR);
        store.run_deadline_maintenance().await.expect("maintain");
        assert_eq!(
            files_with(dir.path(), "kanarie-profil"),
            Vec::<String>::new(),
            "{profile:?}"
        );
        store.close().await.expect("close");
    }
}

async fn committed(store: &LsmStorage, req: CommitRequest) {
    let outcome = store.submit_commit(req).await;
    assert!(
        matches!(outcome, CommitOutcome::Committed(_)),
        "{outcome:?}"
    );
}

fn staged_manifest(content_hash: [u8; 32], uri: &str) -> Bytes {
    let manifest = StagedDocumentManifest {
        content_hash,
        chunk_slots: vec![ChunkSlotRef::New(0)],
        source: ManifestSource {
            uri: uri.to_owned(),
            mime: "text/plain".to_owned(),
            pages: 1,
        },
        acl_labels: Default::default(),
        embedding_fingerprint: Vec::new(),
        ingested_at_ms: 0,
        version: 1,
    };
    Bytes::from(manifest.encode().expect("encode staged manifest"))
}

/// `B-599`: Nach `CompactCutover` (`g:0 -> g:1`) haben die veralteten Datensätze der Generation 0
/// keinen Grabstein im KV. Ein Snapshot vor dem Cutover hält sie fest (`Conflict`), nach seinem
/// Ende und Ablauf der Frist verschwinden sie physisch, während `g:1` weiter lesbar bleibt.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn b599_frist_entfernt_alte_generation_nach_compact_cutover() {
    let dir = tempfile::tempdir().expect("tempdir");
    let clock = Arc::new(ManualClock::default());
    let store = open(dir.path(), &clock).await;

    let tenant = TenantId::try_new(1).expect("tenant");
    let col = CatalogColId(1);
    committed(
        &store,
        CommitRequest::CreateCollection {
            tenant,
            name: CollectionName::try_new("b599-docs").expect("collection name"),
            expected_dim: None,
            fingerprint_bytes: None,
        },
    )
    .await;

    let doc_alt = DocKey::try_new(b"doc-alt".to_vec()).expect("doc_alt");
    let doc_neu = DocKey::try_new(b"doc-neu".to_vec()).expect("doc_neu");
    committed(
        &store,
        CommitRequest::SubmitBatch {
            ops: vec![
                StagedOp::PutChunk {
                    tenant,
                    col,
                    record_bytes: Bytes::from_static(b"kanarie-alt"),
                    vector: None,
                },
                StagedOp::PutManifest {
                    tenant,
                    col,
                    expected_version: None,
                    doc_key: doc_alt.clone(),
                    manifest_bytes: staged_manifest([1; 32], "file:///doc-alt"),
                },
            ],
        },
    )
    .await;
    committed(
        &store,
        CommitRequest::SubmitBatch {
            ops: vec![
                StagedOp::PutChunk {
                    tenant,
                    col,
                    record_bytes: Bytes::from_static(b"kanarie-neu"),
                    vector: None,
                },
                StagedOp::PutManifest {
                    tenant,
                    col,
                    expected_version: None,
                    doc_key: doc_neu.clone(),
                    manifest_bytes: staged_manifest([2; 32], "file:///doc-neu"),
                },
            ],
        },
    )
    .await;
    committed(
        &store,
        CommitRequest::SubmitBatch {
            ops: vec![
                StagedOp::DeleteManifest {
                    tenant,
                    col,
                    expected_version: 1,
                    doc_key: doc_alt,
                },
                StagedOp::Retire {
                    tenant,
                    col,
                    gen: GenerationId::INITIAL,
                    slot: ChunkSlot(0),
                },
            ],
        },
    )
    .await;
    store.flush().await.expect("flush vor cutover");

    // Snapshot vor dem Cutover hält Generation 0 fest.
    let snap_vor_cutover = store.pin_current();
    let report = store
        .compact_collection(tenant, col)
        .await
        .expect("compact_collection");
    assert_eq!(report.new_gen, GenerationId(1));
    assert!(snap_vor_cutover.seq_no() < report.cutover_seq.as_u64());
    store.flush().await.expect("flush nach cutover");

    assert!(
        !files_with(dir.path(), "kanarie-alt").is_empty(),
        "Positivkontrolle: kanarie-alt liegt vor der Frist noch auf Platte"
    );

    clock.advance(HOUR * 24);
    let err = store
        .run_deadline_maintenance()
        .await
        .expect_err("Snapshot vor Cutover muss Bereinigung von g:0 aufschieben");
    assert!(
        matches!(err, ContextraError::Conflict(_)),
        "erwartet Conflict, war: {err:?}"
    );
    assert!(
        !files_with(dir.path(), "kanarie-alt").is_empty(),
        "kanarie-alt muss unter aktivem Snapshot erhalten bleiben"
    );

    drop(snap_vor_cutover);
    store
        .run_deadline_maintenance()
        .await
        .expect("maintain nach Snapshot-Drop");

    assert_eq!(
        files_with(dir.path(), "kanarie-alt"),
        Vec::<String>::new(),
        "kanarie-alt aus g:0 muss nach Frist physisch verschwunden sein"
    );

    let manifest_bytes = store
        .get(&manifest_key(tenant, col, &doc_neu))
        .await
        .expect("get manifest")
        .expect("Manifest für doc-neu vorhanden");
    let manifest = DocumentManifest::decode(&manifest_bytes).expect("decode manifest");
    assert_eq!(manifest.gen, GenerationId(1));
    assert_eq!(manifest.chunk_slots, vec![ChunkSlot(0)]);
    let rec = store
        .get(&record_key(tenant, col, GenerationId(1), ChunkSlot(0)))
        .await
        .expect("get record")
        .expect("kanarie-neu in g:1 weiter lesbar");
    assert_eq!(rec.as_ref(), b"kanarie-neu");

    store.close().await.expect("close");
}

/// `B-599`: SSTables aus Beständen vor `B-593` (`clock_hwm_unix_ms = 0`, Stempel `0`) erhalten
/// beim Öffnen konservativ die aktuelle Zeit als Stempel und verfallen nach Ablauf der Frist.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn b599_alt_sstable_ohne_clock_hwm_verfaellt_nach_frist() {
    let dir = tempfile::tempdir().expect("tempdir");
    let clock = Arc::new(ManualClock::default());
    let store = open(dir.path(), &clock).await;
    put(&store, 1, "kanarie-alt-sst", "kanarie-alt-sst-wert").await;
    store.flush().await.expect("flush 1");
    delete(&store, 2, "kanarie-alt-sst").await;
    store.flush().await.expect("flush 2");
    store.close().await.expect("close");
    drop(store);

    assert!(
        !files_with(dir.path(), "kanarie-alt-sst-wert").is_empty(),
        "Positivkontrolle: gelöschter Wert liegt vor Reopen in Alt-SSTable"
    );

    // Pre-B-593-MANIFEST herstellen: `clock_hwm_unix_ms = 0` und alle SST-Stempel `0`.
    let manifest_path = dir.path().join("MANIFEST");
    let mut raw = std::fs::read(&manifest_path).expect("read MANIFEST");
    assert_eq!(&raw[..8], b"CMAN0003");
    raw[120..128].copy_from_slice(&0u64.to_le_bytes());
    let sst_count = u32::from_le_bytes(raw[128..132].try_into().expect("sst_count")) as usize;
    assert!(sst_count >= 2, "erwartet mindestens 2 SSTables");
    for i in 0..sst_count {
        let stamp_at = 136 + i * 56 + 16;
        raw[stamp_at..stamp_at + 8].copy_from_slice(&0u64.to_le_bytes());
    }
    let content_len = raw.len() - 32;
    let hash = blake3::hash(&raw[..content_len]);
    raw[content_len..].copy_from_slice(hash.as_bytes());
    std::fs::write(&manifest_path, &raw).expect("write MANIFEST");

    let store = open(dir.path(), &clock).await;
    clock.advance(HOUR * 23);
    store
        .run_deadline_maintenance()
        .await
        .expect("maintain vor Frist");
    assert!(
        !files_with(dir.path(), "kanarie-alt-sst-wert").is_empty(),
        "vor der Frist bleibt die Alt-SSTable noch liegen"
    );

    clock.advance(HOUR);
    store
        .run_deadline_maintenance()
        .await
        .expect("maintain nach Frist");
    assert_eq!(
        files_with(dir.path(), "kanarie-alt-sst-wert"),
        Vec::<String>::new(),
        "gelöschter Wert aus Pre-B-593-SSTable muss physisch verschwunden sein"
    );
    assert_eq!(
        files_with(dir.path(), "kanarie-alt-sst"),
        Vec::<String>::new(),
        "gelöschter Schlüssel aus Pre-B-593-SSTable muss physisch verschwunden sein"
    );
    assert_eq!(store.get(b"kanarie-alt-sst").await.expect("get"), None);
    store.close().await.expect("close");
}
