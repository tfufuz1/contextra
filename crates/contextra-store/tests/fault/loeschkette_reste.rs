//! Nachweis-Harness der Löschkette auf Store-Ebene (`SPEC §9.2.1` `L-1` bis `L-3`, `AP1`).
//!
//! - `L-1`: jede Prüfung im Klartext **und** verschlüsselt.
//! - `L-2`: im selben Prozess, nach Neustart und nach einem Abbruch an jeder mutierenden
//!   Operation (auch während des Öffnens nach einem Abbruch). Am Ende steht `Completed` ohne
//!   Rest oder ein sichtbar offener Auftrag, der fortgesetzt wird.
//! - `L-3`: je Persistenzschicht eine Kanarie mit Positivkontrolle.
//!
//! Im Klartext sucht der Harness die Kanarien in jeder Datei (dauerhaft und im Seitencache).
//! Verschlüsselt sagt eine Bytesuche über Nutzdaten nichts; dort zählen die entschlüsselnden
//! Strukturscanner (vor dem Löschen > 0, danach 0) und die Metadatenabfragen des Stores.
//!
//! `SIGKILL` gegen das Release-Binary gehört in die E2E-Abnahme, nicht hierher.

use crate::delta_applier::{put_chunks, setup, DeltaApplier, DIM};
use crate::fsync_sites::Disk;
use bytes::Bytes;
use contextra_ports::clock::SystemClock;
use contextra_ports::erasure::{
    Cancel, EraseRequest, EraseTarget, ErasureError, ErasurePolicy, ErasureReason, ErasureState,
    IoBudget, IoClass, KeyPattern, KeyScope, LayerProgress, PressureHint, ProgressSink, PurgeCx,
    ResolvedScope, TargetKind, Verdict,
};
use contextra_ports::scanner::{ScanTechnique, WitnessLayer};
use contextra_ports::{
    BoxFuture, CatalogColId, CommitOutcome, CommitRequest, ErasureId, RequestContext, StagedOp,
    StorageEngine, Vfs,
};
use contextra_store::record::{
    manifest_key, record_key, ChunkSlotRef, ManifestSource, StagedDocumentManifest,
};
use contextra_store::{LsmConfig, LsmStorage};
use contextra_testkit::crash_vfs::CrashPolicy;
use contextra_types::{ChunkSlot, DocKey, GenerationId, TenantId, TxId};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

// Kanarien. Jede steht für eine Art von Rest aus `SPEC §9.2.1`.
const TERM: &[u8] = b"zzcanaryterm4711";
const DOC_KEY: &str = "zzcanarydockey4711";
const URI: &str = "file:///zzcanaryuri4711";
const CONTENT_HASH: [u8; 32] = [0xC7; 32];
const VECTOR_VALUE: f32 = 4711.25;

/// Slots der beiden Fassungen des Opfers (`put_chunks` davor bzw. dazwischen).
const OLD_SLOT: u32 = 6;
const NEW_SLOT: u32 = 10;
/// Nachbar, der jede Löschung überleben muss.
const NEIGHBOR_SLOT: u32 = 7;

const JOURNAL_FILES: [&str; 2] = ["erasure/journal.log", "erasure/journal.new"];

struct NoCancel;
impl Cancel for NoCancel {
    fn is_cancelled(&self) -> bool {
        false
    }
    fn cancelled(&self) -> BoxFuture<'_, ()> {
        Box::pin(std::future::pending())
    }
}

struct FreeBudget;
impl IoBudget for FreeBudget {
    fn acquire(&self, _: IoClass, _: u64) -> BoxFuture<'_, Result<(), ErasureError>> {
        Box::pin(async { Ok(()) })
    }
    fn pressure(&self) -> PressureHint {
        PressureHint::Normal
    }
}

struct Progress<'a> {
    kernel: &'a dyn contextra_ports::ErasureKernel,
    id: ErasureId,
}
impl ProgressSink for Progress<'_> {
    fn record<'a>(
        &'a self,
        layer: &'a WitnessLayer,
        p: &'a LayerProgress,
    ) -> BoxFuture<'a, Result<(), ErasureError>> {
        self.kernel.record_layer(self.id, layer, p)
    }
}

fn doc_key() -> DocKey {
    DocKey::try_new(DOC_KEY.as_bytes().to_vec()).expect("doc key")
}

fn slot_key(slot: u32) -> Vec<u8> {
    record_key(
        TenantId::SYSTEM,
        CatalogColId(1),
        GenerationId(0),
        ChunkSlot(slot),
    )
    .to_vec()
}

fn order() -> (EraseRequest, ResolvedScope) {
    let id = ErasureId([0x92; 16]);
    let target = EraseTarget::Document {
        tenant: TenantId::SYSTEM,
        collection: "delta".to_string(),
        key: DOC_KEY.to_string(),
    };
    let mut rules: Vec<_> = [
        slot_key(OLD_SLOT),
        slot_key(NEW_SLOT),
        manifest_key(TenantId::SYSTEM, CatalogColId(1), &doc_key()).to_vec(),
    ]
    .into_iter()
    .map(|key| (KeyPattern::Exact(key), Verdict::In))
    .collect();
    rules.sort_by(|a, b| a.0.bytes().cmp(b.0.bytes()));
    let scope = ResolvedScope::new(
        id,
        TargetKind::Document,
        &target,
        KeyScope::new(rules).expect("scope"),
        vec![],
        0,
    );
    let req = EraseRequest {
        id,
        target,
        reason: ErasureReason::UserRequest,
        policy: ErasurePolicy::default(),
    };
    (req, scope)
}

fn config(disk: &Disk, encrypted: bool) -> LsmConfig {
    LsmConfig {
        encryption_passphrase: encrypted
            .then(|| Arc::new(contextra_crypto::SecretString::new("l2-passphrase".into()))),
        ..disk.cfg()
    }
}

async fn open(disk: &Disk, encrypted: bool) -> Result<LsmStorage, contextra_types::ContextraError> {
    let mut applier = DeltaApplier::default();
    applier.index_snapshot = true;
    LsmStorage::open_with_applier(config(disk, encrypted), Arc::new(applier)).await
}

fn vector_needle() -> Vec<u8> {
    (0..DIM).flat_map(|_| VECTOR_VALUE.to_le_bytes()).collect()
}

/// Kanarien, die vor dem Löschen nachweislich auf der Platte liegen.
fn canaries() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        ("Term", TERM.to_vec()),
        ("Dokumentschlüssel", DOC_KEY.as_bytes().to_vec()),
        ("URI", URI.as_bytes().to_vec()),
        ("Inhalts-Hash", CONTENT_HASH.to_vec()),
        ("Vektor", vector_needle()),
    ]
}

/// Ungeschlüsselte Hashes des Auftrags. Sie entstehen erst mit ihm und dürfen nach dem
/// Abschluss ebenfalls nirgends mehr stehen.
fn derived_canaries() -> Vec<(&'static str, Vec<u8>)> {
    let (req, scope) = order();
    vec![
        (
            "blake3(Dokumentschlüssel)",
            blake3::hash(DOC_KEY.as_bytes()).as_bytes().to_vec(),
        ),
        (
            "blake3(Ziel)",
            blake3::hash(&req.target.canonical_bytes())
                .as_bytes()
                .to_vec(),
        ),
        ("Plan-Hash", scope.plan_hash.to_vec()),
    ]
}

/// Bytesuche, die Nullblöcke (vorbelegte Reserven, WAL) blockweise überspringt: Ohne das
/// dauert ein Absturzlauf im Debug-Build Minuten. Keine Kanarie besteht nur aus Nullen, und
/// jeder Block prüft seine Ränder mit, ein Treffer über eine Blockgrenze geht also nicht
/// verloren.
fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    const BLOCK: usize = 4096;
    let zero = [0u8; BLOCK];
    let overlap = needle.len().saturating_sub(1);
    haystack.chunks(BLOCK).enumerate().any(|(i, chunk)| {
        if zero.starts_with(chunk) {
            return false;
        }
        let start = (i * BLOCK).saturating_sub(overlap);
        let end = ((i + 1) * BLOCK + overlap).min(haystack.len());
        haystack[start..end]
            .windows(needle.len())
            .any(|w| w == needle)
    })
}

/// Dateien (relativ zum Datenverzeichnis), die eine der Kanarien tragen, als Inhalt oder im
/// Namen, im Seitencache oder dauerhaft.
fn hits(disk: &Disk, needles: &[(&'static str, Vec<u8>)]) -> Vec<(String, &'static str)> {
    let mut out = Vec::new();
    for (path, file) in disk.vfs.inner.snapshot_tree().files {
        let name = path
            .strip_prefix(disk.dir())
            .unwrap_or(&path)
            .display()
            .to_string();
        for (label, needle) in needles {
            let holds = |c: &Option<Vec<u8>>| c.as_deref().is_some_and(|b| contains(b, needle));
            if holds(&file.volatile) || holds(&file.durable) || contains(name.as_bytes(), needle) {
                out.push((name.clone(), *label));
            }
        }
    }
    out
}

fn residue(disk: &Disk) -> Vec<(String, &'static str)> {
    let mut all = canaries();
    all.extend(derived_canaries());
    hits(disk, &all)
}

fn files_in(disk: &Disk) -> Vec<PathBuf> {
    disk.vfs.inner.snapshot_tree().files.into_keys().collect()
}

/// Legt eine Datei dauerhaft in ein Unterverzeichnis des Datenverzeichnisses.
fn plant(disk: &Disk, rel: &str, bytes: &[u8]) {
    let path = disk.dir().join(rel);
    let parent = path.parent().expect("parent");
    let vfs = &disk.vfs.inner;
    vfs.create_dir_all(parent).expect("mkdir");
    vfs.write_atomic(&path, bytes).expect("plant");
    vfs.sync_dir(disk.dir()).expect("sync_dir");
}

fn read(disk: &Disk, path: &Path) -> Vec<u8> {
    disk.vfs.inner.read(path).expect("read")
}

async fn batch(store: &LsmStorage, ops: Vec<StagedOp>) {
    let out = store
        .submit_commit(CommitRequest::SubmitBatch { ops })
        .await;
    assert!(matches!(out, CommitOutcome::Committed(_)), "{out:?}");
}

fn victim_version(expected: Option<u64>, version: u64) -> Vec<StagedOp> {
    let manifest = StagedDocumentManifest {
        content_hash: CONTENT_HASH,
        chunk_slots: vec![ChunkSlotRef::New(0)],
        source: ManifestSource {
            uri: URI.to_owned(),
            mime: "text/plain".to_owned(),
            pages: 1,
        },
        acl_labels: Default::default(),
        embedding_fingerprint: Vec::new(),
        ingested_at_ms: 0,
        version,
    };
    vec![
        StagedOp::PutChunk {
            tenant: TenantId::SYSTEM,
            col: CatalogColId(1),
            record_bytes: Bytes::from_static(b"zzcanaryterm4711 geheim"),
            vector: Some((DIM, vec![VECTOR_VALUE; DIM as usize])),
        },
        StagedOp::PutManifest {
            tenant: TenantId::SYSTEM,
            col: CatalogColId(1),
            expected_version: expected,
            doc_key: doc_key(),
            manifest_bytes: Bytes::from(manifest.encode().expect("manifest")),
        },
    ]
}

fn retire(slot: u32) -> StagedOp {
    StagedOp::Retire {
        tenant: TenantId::SYSTEM,
        col: CatalogColId(1),
        gen: GenerationId(0),
        slot: ChunkSlot(slot),
    }
}

async fn source(store: &LsmStorage) -> Option<contextra_store::lsm::SourceRecord> {
    store
        .source_record(TenantId::SYSTEM, CatalogColId(1), &doc_key())
        .await
        .expect("source_record")
}

/// Befüllt jede Persistenzschicht mit Resten des Opfers:
///
/// - Fassung 1: SSTable, Vektor- und Textsegment, Index-Snapshot (geflusht),
/// - Fassung 2 (Upsert) und das Ausblenden: WAL und MemTable,
/// - Kopien davon in `quarantine/`, `wal.quarantine/` und `orphan/` samt nicht prüfbarer Datei,
/// - Nachbarn vor, zwischen und nach den Fassungen; ein unbetroffenes Segment in `orphan/`.
async fn filled(disk: &Disk, encrypted: bool) -> LsmStorage {
    let store = open(disk, encrypted).await.expect("open");
    setup(&store).await;
    put_chunks(&store, 0, OLD_SLOT).await;
    batch(&store, victim_version(None, 1)).await;
    store.force_flush().await.expect("flush");
    let first_flush = files_in(disk);

    put_chunks(&store, NEIGHBOR_SLOT, NEW_SLOT - NEIGHBOR_SLOT).await;
    store.force_flush().await.expect("flush");
    let second_flush = files_in(disk);

    let rec = source(&store).await.expect("Quelle");
    let mut ops = vec![retire(OLD_SLOT)];
    ops.extend(victim_version(Some(rec.version), 2));
    batch(&store, ops).await;
    let rec = source(&store).await.expect("Quelle");
    // Die Quellenzeile kennt beide Fassungen; die erste ist schon ausgeblendet.
    assert_eq!(rec.slots, vec![ChunkSlot(OLD_SLOT), ChunkSlot(NEW_SLOT)]);
    let mut ops = vec![retire(NEW_SLOT)];
    ops.push(StagedOp::DeleteManifest {
        tenant: TenantId::SYSTEM,
        col: CatalogColId(1),
        expected_version: rec.version,
        doc_key: doc_key(),
    });
    batch(&store, ops).await;
    put_chunks(&store, NEW_SLOT + 1, 3).await;

    // Beiseitegelegte Kopien: echte Dateien mit dem Opfer, dazu je eine unlesbare.
    let has_ext = |p: &PathBuf, ext: &str| p.extension().is_some_and(|e| e == ext);
    let sst = first_flush.iter().find(|p| has_ext(p, "sst")).expect("sst");
    plant(disk, "quarantine/victim.sst", &read(disk, sst));
    for (i, seg) in first_flush.iter().filter(|p| has_ext(p, "csg")).enumerate() {
        let name = format!("orphan/g00000000000000000001-victim{i}.csg");
        plant(disk, &name, &read(disk, seg));
    }
    let clean = second_flush
        .iter()
        .find(|p| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            name.starts_with("vec-") && has_ext(p, "csg") && !first_flush.contains(p)
        })
        .expect("unbetroffenes Segment");
    plant(
        disk,
        "orphan/g00000000000000000001-clean.csg",
        &read(disk, clean),
    );
    let wal = files_in(disk)
        .into_iter()
        .filter(|p| has_ext(p, "wal"))
        .max()
        .expect("wal");
    plant(disk, "wal.quarantine/1-0.bin", &read(disk, &wal));
    for rel in [
        "quarantine/opaque.bin",
        "wal.quarantine/opaque.bin",
        "orphan/g00000000000000000001-opaque.bin",
    ] {
        plant(disk, rel, TERM);
    }
    store
}

/// Restmenge je Strukturscanner des Stores.
fn remaining(store: &LsmStorage) -> Vec<(String, u64)> {
    let ctx = RequestContext::new(TenantId::SYSTEM, TxId(99));
    let (_, scope) = order();
    let clock = SystemClock::new();
    store
        .erasure_kernel()
        .store_scanners()
        .iter()
        .map(|s| {
            let w = s
                .scan(&ctx, &scope, ScanTechnique::Structural, &clock)
                .expect("scan");
            (w.layer().to_string(), w.remaining())
        })
        .collect()
}

/// Positivkontrolle: Ohne Treffer vor dem Löschen belegt die Prüfung danach nichts.
async fn assert_positive_controls(disk: &Disk, store: &LsmStorage, encrypted: bool) {
    let layers = remaining(store);
    assert_eq!(layers.len(), 5, "{layers:?}");
    assert!(
        layers.iter().all(|(_, n)| *n > 0),
        "jeder Strukturscanner muss das Opfer vorher sehen: {layers:?}"
    );
    let found = hits(disk, &canaries());
    let has = |label: &str, matches: &dyn Fn(&str) -> bool| {
        found.iter().any(|(f, l)| *l == label && matches(f))
    };
    for dir in ["quarantine/", "wal.quarantine/", "orphan/"] {
        assert!(has("Term", &|f| f.starts_with(dir)), "{dir}: {found:?}");
    }
    if encrypted {
        // Außerhalb der bewusst im Klartext abgelegten Dateien darf nichts lesbar sein. Der
        // Index-Snapshot ist ausgenommen: Er sind die Bytes des Appliers, der Store schreibt
        // sie unverändert (`B-596`).
        let plain: Vec<_> = found
            .iter()
            .filter(|(f, _)| !f.contains("opaque") && !f.starts_with("hnsw-"))
            .collect();
        assert!(
            plain.is_empty(),
            "Klartext im verschlüsselten Store: {plain:?}"
        );
        return;
    }
    let expected: [(&str, &[&str]); 5] = [
        ("Term", &[".sst", ".csg", ".wal"]),
        ("Dokumentschlüssel", &[".sst", ".wal"]),
        ("URI", &[".sst", ".wal"]),
        ("Inhalts-Hash", &[".sst", ".wal"]),
        ("Vektor", &[".csg", ".wal", ".bin"]),
    ];
    for (label, suffixes) in expected {
        for suffix in suffixes {
            assert!(
                has(label, &|f| !f.contains('/') && f.ends_with(suffix)),
                "Positivkontrolle {label} in *{suffix}: {found:?}"
            );
        }
    }
    assert!(
        has("Vektor", &|f| f.starts_with("hnsw-")),
        "Positivkontrolle Index-Snapshot: {found:?}"
    );
}

/// Führt den Auftrag von seinem jetzigen Stand bis `Completed` und verwirft danach den Plan.
/// `accepted` wird gesetzt, sobald die Annahme dauerhaft quittiert ist.
async fn erase(store: &LsmStorage, accepted: &AtomicBool) -> Result<(), ErasureError> {
    let kernel = store.erasure_kernel();
    let (req, scope) = order();
    let state = kernel.status(req.id).map(|s| s.state);
    if state != Some(ErasureState::Completed) {
        kernel.accept(&req, &scope).await?;
        accepted.store(true, Ordering::SeqCst);
        // Nach dem Neustart steht der Auftrag irgendwo in der Kette: nur die offenen Schritte.
        if matches!(
            state,
            None | Some(
                ErasureState::Requested
                    | ErasureState::Planned
                    | ErasureState::Gating
                    | ErasureState::Failed { gated: false, .. }
            )
        ) {
            kernel.publish_gate(req.id).await?;
        }
        if state != Some(ErasureState::Sealed) {
            let reader = kernel.privileged_reader(req.id)?;
            let clock = SystemClock::new();
            let progress = Progress {
                kernel: kernel.as_ref(),
                id: req.id,
            };
            let mut cursor = None;
            loop {
                let cx = PurgeCx {
                    erasure_id: req.id,
                    clock: &clock,
                    cancel: &NoCancel,
                    budget: &FreeBudget,
                    cursor: cursor.take(),
                    reader: reader.as_ref(),
                    progress: &progress,
                    max_units: 4,
                };
                let out = kernel.purge_store(req.id, &cx).await?;
                if out.progress.cursor.is_none() {
                    break;
                }
                cursor = out.progress.cursor;
            }
            let ctx = RequestContext::new(TenantId::SYSTEM, TxId(99));
            let mut witnesses = Vec::new();
            for scanner in kernel.store_scanners() {
                witnesses.push(
                    scanner
                        .scan(&ctx, &scope, ScanTechnique::Structural, &clock)
                        .map_err(|e| ErasureError::Io(format!("scan: {e}")))?,
                );
            }
            kernel.seal(req.id, &witnesses).await?;
        }
        kernel.complete(req.id).await?;
    }
    store.forget_completed_erasures().await
}

/// Endzustand: keine Kanarie in irgendeiner Datei, kein Strukturfund, keine Metadaten des
/// Opfers, Nachbar unverändert.
async fn assert_erased(disk: &Disk, store: &LsmStorage, case: &str) {
    assert_eq!(residue(disk), Vec::<(String, &str)>::new(), "{case}");
    let layers = remaining(store);
    assert!(layers.iter().all(|(_, n)| *n == 0), "{case}: {layers:?}");
    for slot in [OLD_SLOT, NEW_SLOT] {
        let got = store.get(&slot_key(slot)).await.expect("get");
        assert_eq!(got, None, "{case}: Slot {slot}");
    }
    assert!(source(store).await.is_none(), "{case}: Quellenzeile");
    assert!(store.completed_erasures().await.is_empty(), "{case}");
    let neighbor = store.get(&slot_key(NEIGHBOR_SLOT)).await.expect("get");
    assert!(neighbor.is_some(), "{case}: Nachbar verloren");
}

/// Stand nach einem Abbruch, vor dem Fortsetzen: fertig ohne Rest, oder sichtbar offen, oder
/// nie angenommen und dann unverändert vorhanden.
async fn assert_visible(disk: &Disk, store: &LsmStorage, accepted: bool, case: &str) {
    let left = residue(disk);
    match store.erasure_kernel().status(order().0.id).map(|s| s.state) {
        Some(ErasureState::Completed) => {
            // Nur der noch nicht verworfene Plan darf Kennungen des Auftrags tragen.
            assert!(
                left.iter()
                    .all(|(f, _)| JOURNAL_FILES.contains(&f.as_str())),
                "{case}: Completed mit Rest {left:?}"
            );
            assert!(
                left.is_empty() || !store.completed_erasures().await.is_empty(),
                "{case}: Rest im Journal ohne offenen Folgeschritt {left:?}"
            );
        }
        Some(_) => {}
        None if left.is_empty() => {}
        None => {
            assert!(
                !accepted,
                "{case}: angenommener Auftrag nach Neustart unsichtbar, Rest {left:?}"
            );
            assert!(
                source(store).await.is_some(),
                "{case}: Rest ohne Auftrag und ohne Quellenzeile {left:?}"
            );
        }
    }
}

/// Stromausfall nach `policy`: Der alte Store kann nichts mehr schreiben.
fn power_loss(disk: &mut Disk, store: LsmStorage, policy: CrashPolicy) {
    let after = disk.vfs.inner.restart(policy);
    disk.vfs.inner.crash_after(0);
    drop(store);
    disk.vfs.inner = after;
}

async fn same_process(encrypted: bool) {
    let disk = Disk::new();
    let store = filled(&disk, encrypted).await;
    assert_positive_controls(&disk, &store, encrypted).await;
    erase(&store, &AtomicBool::new(false)).await.expect("erase");
    let case = format!("selber Prozess, verschlüsselt {encrypted}");
    assert_erased(&disk, &store, &case).await;
    let clean = disk.dir().join("orphan/g00000000000000000001-clean.csg");
    assert!(
        files_in(&disk).contains(&clean),
        "{case}: unbetroffene Datei entfernt"
    );
    store.close().await.expect("close");
    assert_eq!(
        residue(&disk),
        Vec::<(String, &str)>::new(),
        "{case}, close"
    );
}

async fn after_restart(encrypted: bool) {
    // Neustart zwischen Befüllen und Löschen (sauber und als Stromausfall) und danach.
    for clean_close in [true, false] {
        let case = format!("Neustart sauber {clean_close}, verschlüsselt {encrypted}");
        let mut disk = Disk::new();
        let store = filled(&disk, encrypted).await;
        if clean_close {
            store.close().await.expect("close");
            drop(store);
        } else {
            power_loss(&mut disk, store, CrashPolicy::DropUnsynced);
        }
        let store = open(&disk, encrypted).await.expect("open");
        assert!(source(&store).await.is_some(), "{case}: Quelle fehlt");
        erase(&store, &AtomicBool::new(false)).await.expect("erase");
        assert_erased(&disk, &store, &case).await;
        store.close().await.expect("close");
        drop(store);
        let store = open(&disk, encrypted).await.expect("reopen");
        assert_erased(&disk, &store, &format!("{case}, erneut geöffnet")).await;
        store.close().await.expect("close");
    }
}

/// Zahl der mutierenden Operationen eines ungestörten Laufs.
async fn erase_ops(encrypted: bool) -> u64 {
    let disk = Disk::new();
    let store = filled(&disk, encrypted).await;
    let start = disk.vfs.inner.op_count();
    erase(&store, &AtomicBool::new(false)).await.expect("erase");
    let ops = disk.vfs.inner.op_count() - start;
    store.close().await.expect("close");
    assert!(ops > 10, "Vorbedingung: {ops} Operationen");
    ops
}

/// Befüllt und bricht die Löschung nach `at` Operationen ab. Liefert, ob die Annahme
/// quittiert war, und ob der Lauf gescheitert ist.
async fn crashed_erase(
    encrypted: bool,
    at: u64,
    policy: CrashPolicy,
) -> (Disk, bool, Result<(), ErasureError>) {
    let mut disk = Disk::seeded(at);
    let store = filled(&disk, encrypted).await;
    let start = disk.vfs.inner.op_count();
    disk.vfs.inner.crash_after(start + at);
    let accepted = AtomicBool::new(false);
    let first = erase(&store, &accepted).await;
    power_loss(&mut disk, store, policy);
    (disk, accepted.load(Ordering::SeqCst), first)
}

async fn resume_and_verify(disk: &Disk, encrypted: bool, accepted: bool, case: &str) {
    let store = open(disk, encrypted)
        .await
        .unwrap_or_else(|e| panic!("{case}: Öffnen: {e}"));
    assert_visible(disk, &store, accepted, case).await;
    erase(&store, &AtomicBool::new(false))
        .await
        .unwrap_or_else(|e| panic!("{case}: Fortsetzen: {e}"));
    assert_erased(disk, &store, case).await;
    store.close().await.expect("close");
    assert_eq!(residue(disk), Vec::<(String, &str)>::new(), "{case}, close");
}

async fn sweep(encrypted: bool) {
    let ops = erase_ops(encrypted).await;
    let mut interrupted = 0u64;
    for at in 0..=ops {
        for policy in [
            CrashPolicy::DropUnsynced,
            CrashPolicy::PartialNamespace,
            CrashPolicy::KeepAll,
        ] {
            let case = format!("verschlüsselt {encrypted}, Op {at}/{ops}, {policy:?}");
            let (disk, accepted, first) = crashed_erase(encrypted, at, policy).await;
            interrupted += u64::from(first.is_err());
            resume_and_verify(&disk, encrypted, accepted, &format!("{case}, {first:?}")).await;
        }
    }
    assert!(
        interrupted > 2 * ops,
        "Absturz traf zu selten: {interrupted}"
    );
}

/// Zweiter Abbruch: während des Öffnens (Wiederanlauf), an jeder seiner Operationen.
/// `step` wählt die Stellen des ersten Abbruchs; alle Stellen dauern im Debug-Build rund
/// 20 Minuten (am 2026-12-24 mit `step = 1` im Klartext einmal grün gelaufen).
async fn double_crash(encrypted: bool, step: usize) {
    let ops = erase_ops(encrypted).await;
    let policy = CrashPolicy::KeepAll;
    let mut cases = 0u64;
    for at in (0..=ops).step_by(step) {
        let (probe, _, _) = crashed_erase(encrypted, at, policy.clone()).await;
        let start = probe.vfs.inner.op_count();
        let store = open(&probe, encrypted).await.expect("open");
        let open_ops = probe.vfs.inner.op_count() - start;
        drop(store);
        for during_open in 0..open_ops {
            let (mut disk, accepted, _) = crashed_erase(encrypted, at, policy.clone()).await;
            let start = disk.vfs.inner.op_count();
            disk.vfs.inner.crash_after(start + during_open);
            let second = open(&disk, encrypted).await;
            let after = disk.vfs.inner.restart(policy.clone());
            disk.vfs.inner.crash_after(0);
            drop(second);
            disk.vfs.inner = after;
            let case = format!(
                "verschlüsselt {encrypted}, Op {at}/{ops}, Öffnen {during_open}/{open_ops}"
            );
            resume_and_verify(&disk, encrypted, accepted, &case).await;
            cases += 1;
        }
    }
    assert!(cases > 0, "kein Abbruch während des Öffnens");
}

#[test]
fn bytesuche_findet_treffer_ueber_blockgrenzen() {
    let needle = [0u8, 7, 0];
    for at in [0, 4093, 4094, 4095, 4096, 8190] {
        let mut data = vec![0u8; 3 * 4096];
        data[at..at + needle.len()].copy_from_slice(&needle);
        assert!(contains(&data, &needle), "Versatz {at}");
    }
    assert!(!contains(&vec![0u8; 8192], &needle));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn erase_in_same_process_leaves_no_residue() {
    same_process(false).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn encrypted_erase_in_same_process_leaves_no_residue() {
    same_process(true).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn erase_after_restart_leaves_no_residue() {
    after_restart(false).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn encrypted_erase_after_restart_leaves_no_residue() {
    after_restart(true).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn crash_at_every_step_of_purge_leaves_no_residue() {
    sweep(false).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn crash_at_every_step_of_encrypted_purge_stays_resumable() {
    sweep(true).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn second_crash_during_recovery_leaves_no_residue() {
    double_crash(false, 11).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn second_crash_during_encrypted_recovery_leaves_no_residue() {
    double_crash(true, 31).await;
}

/// Was der Store nicht selbst räumen kann, hält den Auftrag sichtbar offen; nie `Completed`
/// mit Rest.
async fn blocked_by_unknown_files(encrypted: bool) {
    for rel in [
        "segment-loss/rest.bin",
        "staging/rest.csg",
        "zzunbekannt.dat",
        "keys/zzunbekannt",
    ] {
        let case = format!("{rel}, verschlüsselt {encrypted}");
        let disk = Disk::new();
        let store = filled(&disk, encrypted).await;
        plant(&disk, rel, TERM);
        erase(&store, &AtomicBool::new(false))
            .await
            .expect_err(&case);
        let state = store.erasure_kernel().status(order().0.id).map(|s| s.state);
        assert!(
            state.is_some() && state != Some(ErasureState::Completed),
            "{case}: {state:?}"
        );
        assert!(
            residue(&disk).iter().any(|(f, _)| f == rel),
            "{case}: die fremde Datei wird nicht still gelöscht"
        );
        disk.vfs
            .inner
            .remove_file(&disk.dir().join(rel))
            .expect("remove");
        erase(&store, &AtomicBool::new(false)).await.expect(&case);
        assert_erased(&disk, &store, &case).await;
        store.close().await.expect("close");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unknown_files_keep_the_order_open() {
    blocked_by_unknown_files(false).await;
    blocked_by_unknown_files(true).await;
}

/// Reste abgebrochener atomarer Ersetzungen im Wurzelverzeichnis: Im laufenden Prozess hält
/// eine SSTable-Temp-Datei den Auftrag offen, das nächste Öffnen räumt sie.
async fn temp_files(encrypted: bool) {
    let case = format!("Temp-Datei, verschlüsselt {encrypted}");
    let disk = Disk::new();
    let store = filled(&disk, encrypted).await;
    let rel = ".sst-00000000000000000099.sst.1.1.tmp";
    plant(&disk, rel, TERM);
    erase(&store, &AtomicBool::new(false))
        .await
        .expect_err(&case);
    store.close().await.expect("close");
    drop(store);
    let store = open(&disk, encrypted).await.expect("open");
    assert!(
        !files_in(&disk).contains(&disk.dir().join(rel)),
        "{case}: nicht geräumt"
    );
    erase(&store, &AtomicBool::new(false)).await.expect(&case);
    assert_erased(&disk, &store, &case).await;
    store.close().await.expect("close");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn leftover_temp_files_keep_the_order_open_until_reopen() {
    temp_files(false).await;
    temp_files(true).await;
}

/// Ein Rest der Journal-Ersetzung (`erasure/journal.new`) trägt den Plan mit den
/// Dokumentschlüsseln im Klartext, auch im verschlüsselten Store. Die Positivliste des Siegels
/// lässt ihn zu; er muss deshalb im Lauf selbst verschwinden.
async fn journal_temp(encrypted: bool) {
    let case = format!("Journal-Temp, verschlüsselt {encrypted}");
    let disk = Disk::new();
    let store = filled(&disk, encrypted).await;
    let rel = "erasure/journal.new";
    plant(&disk, rel, DOC_KEY.as_bytes());
    store.close().await.expect("close");
    drop(store);
    let store = open(&disk, encrypted).await.expect("open");
    erase(&store, &AtomicBool::new(false)).await.expect(&case);
    assert_erased(&disk, &store, &case).await;
    store.close().await.expect("close");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn leftover_journal_rewrite_does_not_survive_erasure() {
    journal_temp(false).await;
    journal_temp(true).await;
}

/// `B-597` (`D-222` Nr. 3): Ein Absturz mitten in einer atomaren Ersetzung lässt eine
/// Temp-Datei zurück. Die Positivliste des Siegels lässt sie zu, also muss das Öffnen sie in
/// jedem Verzeichnis räumen, nicht nur in der Wurzel.
async fn crash_temps(encrypted: bool) {
    let case = format!("Temp-Reste, verschlüsselt {encrypted}");
    let disk = Disk::new();
    let store = filled(&disk, encrypted).await;
    store.close().await.expect("close");
    drop(store);
    let temps = [
        ".MANIFEST.1.1.tmp",
        "erasure/.journal.log.1.1.tmp",
        "erasure/.pending-delete.list.1.1.tmp",
        "keys/.subjects.kdb.1.1.tmp",
    ];
    for rel in temps {
        plant(&disk, rel, DOC_KEY.as_bytes());
    }
    let store = open(&disk, encrypted).await.expect("open");
    erase(&store, &AtomicBool::new(false)).await.expect(&case);
    let left: Vec<_> = temps
        .iter()
        .filter(|rel| files_in(&disk).contains(&disk.dir().join(rel)))
        .collect();
    assert!(left.is_empty(), "{case}: nach Purged noch da {left:?}");
    assert_erased(&disk, &store, &case).await;
    store.close().await.expect("close");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn crash_leftover_temps_in_every_directory_are_removed() {
    crash_temps(false).await;
    crash_temps(true).await;
}

/// `B-596`: Der Index-Snapshot (`hnsw-*.bin`) wird mit den Bytes des Appliers geschrieben,
/// ohne Verschlüsselung durch den Store. Heute liefert kein Produkt-Applier einen Snapshot.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "B-596: Index-Snapshot liegt im verschlüsselten Store im Klartext"]
async fn encrypted_index_snapshot_is_not_stored_in_plaintext() {
    let disk = Disk::new();
    let store = filled(&disk, true).await;
    let plain: Vec<_> = hits(&disk, &canaries())
        .into_iter()
        .filter(|(f, _)| f.starts_with("hnsw-"))
        .collect();
    assert!(plain.is_empty(), "{plain:?}");
    store.close().await.expect("close");
}

/// `L-4`, `B-593`: Ein nur weich gelöschtes Dokument verliert seine gelöschten Manifest-Fassungen
/// zur Frist, ohne `erase` und über einen Neustart. Datensätze und Quellenzeile der ausgeblendeten
/// Slots sind Sache des Fristlaufs der Fassade (`D-227`).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn frist_entfernt_geloeschte_manifeste_ohne_erase() {
    let disk = Disk::new();
    let store = filled(&disk, false).await;
    let metadata: Vec<_> = canaries()
        .into_iter()
        .filter(|(label, _)| matches!(*label, "URI" | "Inhalts-Hash"))
        .collect();
    // Beiseitegelegte Kopien liegen nicht im Schreibweg; sie räumt `erase`.
    let live = |disk: &Disk| -> Vec<_> {
        hits(disk, &metadata)
            .into_iter()
            .filter(|(file, _)| !file.contains('/'))
            .collect()
    };
    assert!(!live(&disk).is_empty(), "Positivkontrolle");
    store.close().await.expect("close");

    let now = SystemClock::new();
    let later = contextra_ports::Clock::now_unix_nanos(&now) + 8 * 24 * 3_600 * 1_000_000_000;
    let mut cfg = config(&disk, false);
    cfg.env.clock = Arc::new(contextra_testkit::ManualClock::new(later));
    let store = LsmStorage::open_with_applier(cfg, Arc::new(DeltaApplier::default()))
        .await
        .expect("open");
    store.run_deadline_maintenance().await.expect("maintain");
    assert_eq!(live(&disk), Vec::new());
    store.close().await.expect("close");
}

/// Metadaten, die der Fristlauf ohne `erase` aus dem Schreibweg entfernen muss.
fn live_metadata(disk: &Disk) -> Vec<(String, &'static str)> {
    let metadata: Vec<_> = canaries()
        .into_iter()
        .filter(|(label, _)| matches!(*label, "URI" | "Inhalts-Hash"))
        .collect();
    hits(disk, &metadata)
        .into_iter()
        .filter(|(file, _)| !file.contains('/'))
        .collect()
}

/// Konfiguration eines Starts acht Tage nach dem Löschen.
async fn overdue_store(disk: &Disk) -> LsmConfig {
    let store = filled(disk, false).await;
    assert!(!live_metadata(disk).is_empty(), "Positivkontrolle");
    store.close().await.expect("close");
    let now = SystemClock::new();
    let later = contextra_ports::Clock::now_unix_nanos(&now) + 8 * 24 * 3_600 * 1_000_000_000;
    let mut cfg = config(disk, false);
    cfg.env.clock = Arc::new(contextra_testkit::ManualClock::new(later));
    cfg
}

/// Die Verdichtung beim Öffnen hat die Tabellenliste schon getauscht, die alte Datei aber noch
/// nicht entfernt: Der Fristlauf darf erst danach Erfolg melden (`L-4`).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn frist_meldet_erfolg_erst_nach_dem_entfernen() {
    let disk = Disk::new();
    let cfg = overdue_store(&disk).await;
    disk.vfs.hooks.hold_remove.arm("sst-0000000000000001.sst");
    let store = LsmStorage::open_with_applier(cfg, Arc::new(DeltaApplier::default()))
        .await
        .expect("open");
    disk.vfs.hooks.hold_remove.reached().await;

    let mut run = Box::pin(store.run_deadline_maintenance());
    let early = tokio::time::timeout(std::time::Duration::from_millis(500), &mut run).await;
    let rest = live_metadata(&disk);
    disk.vfs.hooks.hold_remove.release();
    assert!(early.is_err(), "Erfolg gemeldet, Rest: {rest:?}");
    run.await.expect("maintain");
    assert_eq!(live_metadata(&disk), Vec::new());
    store.close().await.expect("close");
}

/// Ein kurzlebiger Prozess schließt, während die Fristverdichtung beim Öffnen noch läuft: Sie
/// darf dabei nicht abgebrochen werden, sonst bliebe der Rest über jeden Aufruf hinweg (`L-4`).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn frist_ueberlebt_kurzlebigen_prozess() {
    let disk = Disk::new();
    let cfg = overdue_store(&disk).await;
    disk.vfs.hooks.hold_create.arm("sst-");
    let store = LsmStorage::open_with_applier(cfg, Arc::new(DeltaApplier::default()))
        .await
        .expect("open");
    disk.vfs.hooks.hold_create.reached().await;

    let hooks = Arc::clone(&disk.vfs.hooks);
    let release = tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        hooks.hold_create.release();
    });
    store.close().await.expect("close");
    release.await.expect("release");
    assert_eq!(live_metadata(&disk), Vec::new());
}

// ─── `L-4`/`L-5`: kein Erfolg, solange Überfälliges auf der Platte liegt ───

/// Die Tabelle mit den gelöschten Manifest-Fassungen in [`overdue_store`].
const OLD_SST: &str = "sst-0000000000000001.sst";

async fn open_delta(cfg: LsmConfig) -> LsmStorage {
    LsmStorage::open_with_applier(cfg, Arc::new(DeltaApplier::default()))
        .await
        .expect("open")
}

/// Derselbe späte Start noch einmal (Neustart).
fn overdue_again(disk: &Disk, previous: &LsmConfig) -> LsmConfig {
    let mut cfg = config(disk, false);
    cfg.env.clock = Arc::clone(&previous.env.clock);
    cfg
}

fn assert_conflict(result: Result<(), contextra_types::ContextraError>, what: &str) {
    assert!(
        matches!(result, Err(contextra_types::ContextraError::Conflict(_))),
        "{what}: {result:?}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn frist_unlink_fehler_ist_kein_erfolg() {
    let disk = Disk::new();
    let cfg = overdue_store(&disk).await;
    let again = overdue_again(&disk, &cfg);
    let healed = overdue_again(&disk, &cfg);
    *disk.vfs.hooks.fail_remove_of.lock() = Some(OLD_SST);

    let store = open_delta(cfg).await;
    assert_conflict(store.run_deadline_maintenance().await, "Fristlauf");
    assert!(!live_metadata(&disk).is_empty(), "Positivkontrolle: Rest");
    assert_conflict(store.close().await, "close");
    drop(store);

    // Das gescheiterte `close` hat die Sperre freigegeben; die Liste überdauert den Neustart.
    let store = open_delta(again).await;
    assert!(store.erasure_outstanding_files().await.expect("Liste") > 0);
    assert_conflict(store.close().await, "close nach Neustart");
    drop(store);

    *disk.vfs.hooks.fail_remove_of.lock() = None;
    let store = open_delta(healed).await;
    assert_eq!(
        live_metadata(&disk),
        Vec::new(),
        "schon das Öffnen entfernt"
    );
    store.close().await.expect("close");
}

/// Ohne eigenen Fristlauf: `close` allein darf den Rest nicht verschweigen.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn close_meldet_nicht_entfernbare_datei() {
    let disk = Disk::new();
    let cfg = overdue_store(&disk).await;
    *disk.vfs.hooks.fail_remove_of.lock() = Some(OLD_SST);
    let store = open_delta(cfg).await;
    assert_conflict(store.close().await, "close");
    assert!(!live_metadata(&disk).is_empty(), "Positivkontrolle: Rest");
}

/// Eine Sicherung hält die abgelöste Datei: kein Erfolg, der Neustart entfernt sie.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn frist_unter_lease_ist_kein_erfolg() {
    let disk = Disk::new();
    let cfg = overdue_store(&disk).await;
    let again = overdue_again(&disk, &cfg);
    // Die Verdichtung beim Öffnen wartet vor ihrer Ausgabe, bis die Lease steht.
    disk.vfs.hooks.hold_create.arm("sst-");
    let store = open_delta(cfg).await;
    disk.vfs.hooks.hold_create.reached().await;
    let lease = store.file_leases().acquire(vec![disk.dir().join(OLD_SST)]);
    disk.vfs.hooks.hold_create.release();

    assert_conflict(store.run_deadline_maintenance().await, "Fristlauf");
    assert!(!live_metadata(&disk).is_empty(), "Positivkontrolle: Rest");
    assert_conflict(store.close().await, "close");
    drop(lease);
    drop(store);

    let store = open_delta(again).await;
    assert_eq!(live_metadata(&disk), Vec::new());
    store.close().await.expect("close");
}

/// Ein Store, dessen Grabsteine nach `pin` entstehen; die Uhr steht noch vor der Frist.
async fn deleted_after_pin(
    disk: &Disk,
    pin_before_delete: bool,
) -> (
    LsmStorage,
    contextra_store::txn::SnapshotGuard,
    Arc<contextra_testkit::ManualClock>,
) {
    let now = contextra_ports::Clock::now_unix_nanos(&SystemClock::new());
    let clock = Arc::new(contextra_testkit::ManualClock::new(now));
    let mut cfg = config(disk, false);
    cfg.env.clock = Arc::clone(&clock) as Arc<dyn contextra_ports::Clock>;
    let store = open_delta(cfg).await;
    setup(&store).await;
    put_chunks(&store, 0, OLD_SLOT).await;
    batch(&store, victim_version(None, 1)).await;
    store.force_flush().await.expect("flush");

    let before = store.pin_current();
    let rec = source(&store).await.expect("Quelle");
    batch(
        &store,
        vec![
            retire(OLD_SLOT),
            StagedOp::DeleteManifest {
                tenant: TenantId::SYSTEM,
                col: CatalogColId(1),
                expected_version: rec.version,
                doc_key: doc_key(),
            },
        ],
    )
    .await;
    store.force_flush().await.expect("flush");
    let pin = if pin_before_delete {
        before
    } else {
        drop(before);
        store.pin_current()
    };
    assert!(!live_metadata(disk).is_empty(), "Positivkontrolle");
    clock.advance(std::time::Duration::from_secs(8 * 24 * 3_600));
    (store, pin, clock)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn frist_unter_snapshot_ist_kein_erfolg() {
    let disk = Disk::new();
    let (store, pin, _clock) = deleted_after_pin(&disk, true).await;
    assert_conflict(store.run_deadline_maintenance().await, "Fristlauf");
    assert!(!live_metadata(&disk).is_empty(), "Positivkontrolle: Rest");
    drop(pin);
    store
        .run_deadline_maintenance()
        .await
        .expect("ohne Snapshot");
    assert_eq!(live_metadata(&disk), Vec::new());
    store.close().await.expect("close");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn close_unter_snapshot_meldet_rest_und_gibt_frei() {
    let disk = Disk::new();
    let (store, pin, clock) = deleted_after_pin(&disk, true).await;
    assert_conflict(store.close().await, "close");
    assert!(!live_metadata(&disk).is_empty(), "Positivkontrolle: Rest");
    drop(pin);
    drop(store);

    let mut cfg = config(&disk, false);
    cfg.env.clock = clock;
    let store = open_delta(cfg).await;
    store.run_deadline_maintenance().await.expect("maintain");
    assert_eq!(live_metadata(&disk), Vec::new());
    store.close().await.expect("close");
}

/// Ein Lese-Snapshot, der die Löschung schon sieht, schiebt nichts auf.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn snapshot_nach_dem_loeschen_stoert_close_nicht() {
    let disk = Disk::new();
    let (store, pin, _clock) = deleted_after_pin(&disk, false).await;
    store.close().await.expect("close");
    assert_eq!(live_metadata(&disk), Vec::new());
    drop(pin);
}

struct FailingMerge;

impl contextra_store::MergeOperator for FailingMerge {
    fn merge(&self, _: &[u8], _: &[u8]) -> contextra_types::Result<Vec<u8>> {
        Err(contextra_types::ContextraError::Sandbox("injected".into()))
    }
}

/// Ein `MergeOperator`-Fehler hält die Altfassung nur eine Runde: Der nächste Fristdurchlauf
/// verwirft sie, `Ok` entspricht also der Platte.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn frist_mit_merge_fehler_meldet_erfolg_ohne_rest() {
    let disk = Disk::new();
    let now = contextra_ports::Clock::now_unix_nanos(&SystemClock::new());
    let clock = Arc::new(contextra_testkit::ManualClock::new(now));
    let mut cfg = config(&disk, false);
    cfg.env.clock = Arc::clone(&clock) as Arc<dyn contextra_ports::Clock>;
    let store = LsmStorage::new_with_merge_operator(cfg, Some(Arc::new(FailingMerge)))
        .await
        .expect("open");
    for (tx, value) in [(1, b"zzalt".as_slice()), (2, b"zzneu".as_slice())] {
        store.put(TxId::new(tx), b"k", value).await.expect("put");
        store.commit(TxId::new(tx)).await.expect("commit");
        store.force_flush().await.expect("flush");
    }
    assert!(
        !disk.vfs.inner.snapshot_tree().find(b"zzalt").is_empty(),
        "Positivkontrolle"
    );
    clock.advance(std::time::Duration::from_secs(8 * 24 * 3_600));
    store.run_deadline_maintenance().await.expect("maintain");
    assert!(disk.vfs.inner.snapshot_tree().find(b"zzalt").is_empty());
    store.close().await.expect("close");
}

/// Der Neustart darf eine vorgemerkte, noch nicht entfernbare Datei nicht nach `orphan/`
/// verschieben: Der nächste Abbau sähe „fehlt“ und hielte sie für gelöscht.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn vorgemerktes_segment_bleibt_beim_neustart_am_platz() {
    let disk = Disk::new();
    let store = filled(&disk, false).await;
    let segments = |disk: &Disk| -> Vec<PathBuf> {
        files_in(disk)
            .into_iter()
            .filter(|p| p.extension().is_some_and(|e| e == "csg"))
            .filter(|p| p.parent() == Some(disk.dir()))
            .collect()
    };
    *disk.vfs.hooks.fail_remove_of.lock() = Some(".csg");
    erase(&store, &AtomicBool::new(false))
        .await
        .expect_err("Segmente bleiben stehen");
    let held = segments(&disk);
    assert!(!held.is_empty(), "Positivkontrolle");
    assert_conflict(store.close().await, "close");
    drop(store);

    let store = open(&disk, false).await.expect("open");
    let after = segments(&disk);
    assert!(held.iter().all(|p| after.contains(p)), "{held:?} {after:?}");
    assert_conflict(store.close().await, "close nach Neustart");
    drop(store);

    *disk.vfs.hooks.fail_remove_of.lock() = None;
    let store = open(&disk, false).await.expect("open");
    let after = segments(&disk);
    assert!(held.iter().any(|p| !after.contains(p)), "{after:?}");
    assert_eq!(store.erasure_outstanding_files().await.expect("Liste"), 0);
    store.close().await.expect("close");
}
