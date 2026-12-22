//! Vertragstests für `B-23` (Vfs-Weiterleitung, Noop-Applier) und `B-19` (`KeyScope`).

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::future::Future;
use std::ops::{Bound, Range};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use bytes::Bytes;
use contextra_ports::erasure::{KeyPattern, KeyScope, Verdict};
use contextra_ports::{
    ApplyInvariantViolation, BackupLease, BackupSet, BackupSource, ChunkSlot, CommitApplier,
    CommitHandle, CommitOutcome, CommitReceipt, CommitRequest, CommitSeq, CommitSink, CommitStatus,
    ContextraError, DurableBatch, DurableView, FrozenViews, FsClass, IndexCache, IndexCacheMeta,
    KvCursor, KvRead, NoopCommitApplier, Result, StagedOp, Vfs, VfsFile, VfsOpenOptions, WalOp,
};
use contextra_types::CommitLane;

/// Zählt nur `set_readonly`; alle anderen Operationen sind hier unbenutzt.
#[derive(Default)]
struct ZaehlVfs(AtomicUsize);

fn unbenutzt<T>() -> Result<T> {
    Err(ContextraError::Internal("im Test unbenutzt".into()))
}

impl Vfs for ZaehlVfs {
    fn open(&self, _: &Path, _: &VfsOpenOptions) -> Result<Box<dyn VfsFile>> {
        unbenutzt()
    }
    fn read(&self, _: &Path) -> Result<Vec<u8>> {
        unbenutzt()
    }
    fn write_atomic(&self, _: &Path, _: &[u8]) -> Result<()> {
        unbenutzt()
    }
    fn create_dir_all(&self, _: &Path) -> Result<()> {
        unbenutzt()
    }
    fn remove_file(&self, _: &Path) -> Result<()> {
        unbenutzt()
    }
    fn exists(&self, _: &Path) -> Result<bool> {
        unbenutzt()
    }
    fn len(&self, _: &Path) -> Result<u64> {
        unbenutzt()
    }
    fn list_dir(&self, _: &Path) -> Result<Vec<String>> {
        unbenutzt()
    }
    fn sync_dir(&self, _: &Path) -> Result<()> {
        unbenutzt()
    }
    fn set_readonly(&self, _: &Path) -> Result<()> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

#[test]
fn arc_vfs_leitet_set_readonly_weiter() {
    let pfad = PathBuf::from("wal.000001");
    let konkret = Arc::new(ZaehlVfs::default());
    <Arc<ZaehlVfs> as Vfs>::set_readonly(&konkret, &pfad).unwrap();
    assert_eq!(konkret.0.load(Ordering::SeqCst), 1);

    let dynamisch: Arc<dyn Vfs> = konkret.clone();
    <Arc<dyn Vfs> as Vfs>::set_readonly(&dynamisch, &pfad).unwrap();
    assert_eq!(konkret.0.load(Ordering::SeqCst), 2);
}

fn frame(seq: u64) -> DurableBatch {
    DurableBatch {
        commit_seq: CommitSeq::from_wire(seq),
        commit_unix_ms: 0,
        ops: Vec::new(),
        applied_bytes: 0,
    }
}

#[test]
fn noop_applier_friert_nur_angewendete_sequenzen_ein() {
    let applier = NoopCommitApplier;
    assert!(applier.freeze_at(CommitSeq::from_wire(0)).is_ok());
    assert!(applier.freeze_at(CommitSeq::from_wire(1)).is_err());
    assert!(applier
        .freeze_delta(CommitSeq::from_wire(0), CommitSeq::from_wire(1))
        .is_err());

    applier.apply_batch(&frame(2)).unwrap();
    // Replay eines älteren Frames setzt den Stand nicht zurück.
    applier.apply_batch(&frame(1)).unwrap();
    let sicht = applier.freeze_at(CommitSeq::from_wire(2)).unwrap();
    assert_eq!(sicht.seq, CommitSeq::from_wire(2));
    assert!(sicht.collections.is_empty());
    assert!(applier.freeze_at(CommitSeq::from_wire(3)).is_err());
}

#[test]
fn noop_applier_uebernimmt_stand_aus_restore() {
    let applier = NoopCommitApplier;
    applier
        .restore(&FrozenViews {
            seq: CommitSeq::from_wire(7),
            collections: Vec::new(),
        })
        .unwrap();
    assert!(applier.freeze_at(CommitSeq::from_wire(7)).is_ok());
    assert!(applier.freeze_at(CommitSeq::from_wire(8)).is_err());
}

fn regeln_json(regeln: &[(KeyPattern, Verdict)]) -> String {
    format!(r#"{{"rules":{}}}"#, serde_json::to_string(regeln).unwrap())
}

#[test]
fn key_scope_roundtrip_und_kanonisierung() {
    let a = (KeyPattern::Prefix(b"t:7:".to_vec()), Verdict::In);
    let b = (KeyPattern::Exact(b"t:7:keep".to_vec()), Verdict::Out);
    let scope = KeyScope::new(vec![a.clone(), b.clone()]).unwrap();

    let json = serde_json::to_string(&scope).unwrap();
    assert_eq!(serde_json::from_str::<KeyScope>(&json).unwrap(), scope);

    // Unsortiert und mit Duplikat: Deserialisierung liefert die kanonische Form.
    let roh = regeln_json(&[b, a.clone(), a]);
    assert_eq!(serde_json::from_str::<KeyScope>(&roh).unwrap(), scope);
}

#[test]
fn key_scope_deserialize_lehnt_ungueltige_eingaben_ab() {
    let muster = KeyPattern::Prefix(b"x".to_vec());
    let widerspruch = regeln_json(&[
        (muster.clone(), Verdict::In),
        (muster.clone(), Verdict::Out),
    ]);
    assert!(serde_json::from_str::<KeyScope>(&widerspruch).is_err());

    let zu_viele = regeln_json(&vec![(muster, Verdict::In); KeyScope::MAX_RULES + 1]);
    assert!(serde_json::from_str::<KeyScope>(&zu_viele).is_err());

    let zu_gross = regeln_json(&[(
        KeyPattern::Exact(vec![0; KeyScope::MAX_BYTES + 1]),
        Verdict::In,
    )]);
    assert!(serde_json::from_str::<KeyScope>(&zu_gross).is_err());
}

// ── B-152 Teil A: Objektsicherheit & Default-Verträge ──

struct LeerCursor;

impl KvCursor for LeerCursor {
    fn advance(&mut self) -> Result<Option<(&[u8], &[u8])>> {
        Ok(None)
    }

    fn advance_stoppable(
        &mut self,
        _should_stop: &dyn Fn() -> bool,
    ) -> Result<Option<(&[u8], &[u8])>> {
        self.advance()
    }

    fn seek(&mut self, _target: &[u8]) -> Result<()> {
        Ok(())
    }
}

struct LeerKvRead(CommitSeq);

impl KvRead for LeerKvRead {
    fn seq(&self) -> CommitSeq {
        self.0
    }

    fn get(&self, _key: &[u8], out: &mut Vec<u8>) -> Result<bool> {
        out.clear();
        Ok(false)
    }

    fn get_many_sorted(
        &self,
        keys: &[&[u8]],
        buf: &mut Vec<u8>,
        ranges: &mut Vec<Option<Range<usize>>>,
    ) -> Result<()> {
        buf.clear();
        ranges.clear();
        ranges.resize(keys.len(), None);
        Ok(())
    }

    fn cursor(&self, _start: Bound<&[u8]>, _end: Bound<&[u8]>) -> Result<Box<dyn KvCursor + '_>> {
        Ok(Box::new(LeerCursor))
    }
}

#[derive(Default)]
struct RamIndexCache {
    entries: Mutex<std::collections::BTreeMap<String, (IndexCacheMeta, Vec<u8>)>>,
}

impl IndexCache for RamIndexCache {
    fn load(
        &self,
        name: &str,
        expected_fingerprint: &[u8; 32],
    ) -> Result<Option<(IndexCacheMeta, Vec<u8>)>> {
        let guard = self.entries.lock().expect("lock");
        let Some((meta, payload)) = guard.get(name) else {
            return Ok(None);
        };
        if &meta.fingerprint != expected_fingerprint {
            return Ok(None);
        }
        Ok(Some((*meta, payload.clone())))
    }

    fn store(&self, name: &str, meta: IndexCacheMeta, payload: &[u8]) -> Result<()> {
        self.entries
            .lock()
            .expect("lock")
            .insert(name.to_owned(), (meta, payload.to_vec()));
        Ok(())
    }

    fn invalidate(&self, name: &str) -> Result<()> {
        self.entries.lock().expect("lock").remove(name);
        Ok(())
    }
}

#[test]
fn b152_objektsicherheit_kv_read_index_cache_cursor() {
    let kv: Box<dyn KvRead> = Box::new(LeerKvRead(CommitSeq::from_wire(5)));
    assert_eq!(kv.seq(), CommitSeq::from_wire(5));
    let mut out = vec![1, 2, 3];
    assert!(!kv.get(b"k", &mut out).unwrap());
    assert!(out.is_empty());

    let mut ranges = Vec::new();
    kv.get_many_sorted(&[b"a", b"b"], &mut out, &mut ranges)
        .unwrap();
    assert_eq!(ranges, vec![None, None]);

    let mut cur = kv.cursor(Bound::Unbounded, Bound::Unbounded).unwrap();
    let dyn_cur: &mut dyn KvCursor = cur.as_mut();
    dyn_cur.seek(b"a").unwrap();
    assert_eq!(dyn_cur.advance().unwrap(), None);
    assert_eq!(dyn_cur.advance_stoppable(&|| false).unwrap(), None);

    let cache: Arc<dyn IndexCache> = Arc::new(RamIndexCache::default());
    let fp = [1u8; 32];
    let other_fp = [2u8; 32];
    assert!(cache.load("vec", &fp).unwrap().is_none());
    let meta = IndexCacheMeta {
        covered_seq: CommitSeq::from_wire(9),
        fingerprint: fp,
    };
    cache.store("vec", meta, b"daten").unwrap();
    assert_eq!(
        cache.load("vec", &fp).unwrap(),
        Some((meta, b"daten".to_vec()))
    );
    // Abweichender Fingerabdruck ist fail-soft `Ok(None)`.
    assert!(cache.load("vec", &other_fp).unwrap().is_none());
    cache.invalidate("vec").unwrap();
    cache.invalidate("vec").unwrap();
    assert!(cache.load("vec", &fp).unwrap().is_none());
}

#[test]
fn vfs_fs_class_default_ist_konservativ_unknown() {
    let pfad = Path::new("store");
    let konkret = Arc::new(ZaehlVfs::default());
    assert_eq!(konkret.fs_class(pfad).unwrap(), FsClass::Unknown);
    let dynamisch: Arc<dyn Vfs> = konkret;
    assert_eq!(dynamisch.fs_class(pfad).unwrap(), FsClass::Unknown);
}

#[derive(Default)]
struct AufzeichnungsApplier {
    batches: Mutex<Vec<DurableBatch>>,
}

impl CommitApplier for AufzeichnungsApplier {
    fn apply_batch(
        &self,
        batch: &DurableBatch,
    ) -> std::result::Result<(), ApplyInvariantViolation> {
        self.batches.lock().expect("lock").push(batch.clone());
        Ok(())
    }

    fn freeze_at(&self, seq: CommitSeq) -> Result<FrozenViews> {
        Ok(FrozenViews {
            seq,
            collections: Vec::new(),
        })
    }

    fn restore(&self, _views: &FrozenViews) -> Result<()> {
        Ok(())
    }
}

#[test]
fn commit_applier_apply_view_default_entspricht_apply_batch() {
    let ops = vec![
        WalOp::KvPut {
            key: Bytes::from_static(b"k1"),
            value: Bytes::from_static(b"v1"),
        },
        WalOp::KvDelete {
            key: Bytes::from_static(b"k2"),
        },
    ];
    let batch = DurableBatch {
        commit_seq: CommitSeq::from_wire(11),
        commit_unix_ms: 1_234_567,
        ops: ops.clone(),
        applied_bytes: 64,
    };
    let view = DurableView {
        commit_seq: batch.commit_seq,
        commit_unix_ms: batch.commit_unix_ms,
        ops: &ops,
        applied_bytes: batch.applied_bytes,
    };

    let applier = AufzeichnungsApplier::default();
    applier.apply_batch(&batch).unwrap();
    applier.apply_view(&view).unwrap();

    let recorded = applier.batches.lock().expect("lock");
    assert_eq!(recorded.len(), 2);
    assert_eq!(recorded.first(), recorded.get(1));
}

/// `Debug` landet in Protokollen: Datensätze, Manifeste, KV-Werte und Terme dürfen nicht darin stehen.
#[test]
fn debug_der_commit_typen_enthaelt_keine_nutzdaten() {
    use contextra_ports::{FrozenCollectionView, StagedOp, WalOp};
    use contextra_types::{CatalogColId, ChunkSlot, GenerationId, TenantId};

    let geheim = || bytes::Bytes::from_static(b"GEHEIM");
    let ops = vec![
        WalOp::PutRecord {
            tenant: TenantId::SYSTEM,
            col: CatalogColId(1),
            gen: GenerationId(0),
            slot: ChunkSlot(1),
            record_bytes: geheim(),
        },
        WalOp::KvPut {
            key: geheim(),
            value: geheim(),
        },
        WalOp::KvDelete { key: geheim() },
    ];
    let staged = StagedOp::KvPut {
        key: geheim(),
        value: geheim(),
    };
    let view = FrozenCollectionView {
        tenant: TenantId::SYSTEM,
        col: CatalogColId(1),
        gen: GenerationId(0),
        next_slot: 1,
        vectors: vec![(ChunkSlot(0), 1, vec![42.125])],
        text_postings: vec![("geheimterm".into(), vec![(ChunkSlot(0), 1)])],
        doc_lengths: Vec::new(),
        vis_entries: Vec::new(),
        hnsw_snapshot: None,
        text_analyzer_fp: None,
    };
    let ausgabe = format!("{ops:?} {staged:?} {view:?}");
    assert!(!ausgabe.to_lowercase().contains("geheim"), "{ausgabe}");
    assert!(
        !ausgabe.contains("71, 69, 72"),
        "Bytes als Zahlenliste: {ausgabe}"
    );
    assert!(!ausgabe.contains("42.125"), "{ausgabe}");
}

// ── B-152 Teil B: `CommitSink` und `CommitHandle` ──

#[derive(Default)]
struct Platz {
    ausgang: Option<CommitOutcome>,
    stand: Option<CommitStatus>,
    waker: Option<Waker>,
}

/// Ticket, dessen Ausgang der Test von außen setzt ([`Ticket::entscheide`]).
#[derive(Clone, Default)]
struct Ticket(Arc<(Mutex<Platz>, Condvar)>);

fn unbekannt(reason: &str) -> CommitOutcome {
    CommitOutcome::DurabilityOutcomeUnknown {
        reason: reason.into(),
    }
}

impl Ticket {
    fn entscheide(&self, ausgang: CommitOutcome) {
        let (platz, wecker) = &*self.0;
        let waker = {
            let mut p = platz.lock().expect("lock");
            p.stand = Some(match &ausgang {
                CommitOutcome::Committed(r) => CommitStatus::Committed(r.seq),
                CommitOutcome::Rejected(_) => CommitStatus::Rejected,
                CommitOutcome::DurabilityOutcomeUnknown { .. } => CommitStatus::OutcomeUnknown,
            });
            p.ausgang = Some(ausgang);
            p.waker.take()
        };
        wecker.notify_all();
        if let Some(w) = waker {
            w.wake();
        }
    }
}

impl Future for Ticket {
    type Output = CommitOutcome;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<CommitOutcome> {
        let mut p = self.0 .0.lock().expect("lock");
        if let Some(ausgang) = p.ausgang.take() {
            return Poll::Ready(ausgang);
        }
        p.waker = Some(cx.waker().clone());
        Poll::Pending
    }
}

impl CommitHandle for Ticket {
    fn wait(self: Box<Self>) -> CommitOutcome {
        let (platz, wecker) = &*self.0;
        let mut p = wecker
            .wait_while(platz.lock().expect("lock"), |p| p.ausgang.is_none())
            .expect("lock");
        p.ausgang.take().expect("Ausgang gesetzt")
    }

    fn wait_timeout(self: Box<Self>, timeout: Duration) -> CommitOutcome {
        let (platz, wecker) = &*self.0;
        let (mut p, _) = wecker
            .wait_timeout_while(platz.lock().expect("lock"), timeout, |p| {
                p.ausgang.is_none()
            })
            .expect("lock");
        p.ausgang.take().unwrap_or_else(|| unbekannt("Frist"))
    }

    fn poll_seq(&self) -> CommitStatus {
        let p = self.0 .0.lock().expect("lock");
        p.stand.unwrap_or(CommitStatus::Pending)
    }
}

/// Nur `submit` umgesetzt: prüft die Standardmethoden des Traits.
#[derive(Default)]
struct StandardSink {
    ticket: Ticket,
    ops: AtomicUsize,
}

impl CommitSink for StandardSink {
    fn submit(&self, _: CommitLane, request: CommitRequest) -> Result<Box<dyn CommitHandle>> {
        let CommitRequest::SubmitBatch { ops } = request else {
            return unbenutzt();
        };
        self.ops.store(ops.len(), Ordering::SeqCst);
        Ok(Box::new(self.ticket.clone()))
    }
}

fn quittung(seq: u64) -> CommitReceipt {
    CommitReceipt {
        seq: CommitSeq::from_wire(seq),
        slots: vec![ChunkSlot(3)],
    }
}

fn batch() -> Vec<StagedOp> {
    vec![StagedOp::KvDelete {
        key: Bytes::from_static(b"k"),
    }]
}

#[test]
fn submit_kehrt_vor_dem_ausgang_zurueck_und_poll_seq_trennt_alle_staende() {
    for (ausgang, stand) in [
        (
            CommitOutcome::Committed(quittung(7)),
            CommitStatus::Committed(CommitSeq::from_wire(7)),
        ),
        (
            CommitOutcome::Rejected(ContextraError::ReadOnlyDegraded),
            CommitStatus::Rejected,
        ),
        (unbekannt("fsync"), CommitStatus::OutcomeUnknown),
    ] {
        let sink = StandardSink::default();
        let handle = sink.submit_opaque(CommitLane::P1, batch()).unwrap();
        assert_eq!(sink.ops.load(Ordering::SeqCst), 1);
        assert_eq!(handle.poll_seq(), CommitStatus::Pending);
        sink.ticket.entscheide(ausgang);
        assert_eq!(handle.poll_seq(), stand);
    }
}

/// `Box<dyn CommitHandle>` muss selbst ein `Future` sein und den Wartenden wecken. Der Abschluss
/// kommt von einem anderen Thread, wie später von `ctx-commit`.
#[tokio::test]
async fn box_dyn_commit_handle_ist_awaitbar() {
    let sink = StandardSink::default();
    let ticket = sink.ticket.clone();
    let handle: Box<dyn CommitHandle> = sink.submit_opaque(CommitLane::P0, batch()).unwrap();
    let abschluss = std::thread::spawn(move || {
        // Erst abschließen, wenn der Wartende seinen Waker hinterlegt hat.
        while ticket.0 .0.lock().expect("lock").waker.is_none() {
            std::thread::yield_now();
        }
        ticket.entscheide(CommitOutcome::Committed(quittung(9)));
    });
    assert!(matches!(handle.await, CommitOutcome::Committed(r) if r == quittung(9)));
    abschluss.join().unwrap();
}

#[test]
fn fristablauf_ist_unbekannter_ausgang_und_bricht_den_commit_nicht_ab() {
    let sink = StandardSink::default();
    let handle = sink.submit_opaque(CommitLane::P0, batch()).unwrap();
    assert!(matches!(
        handle.wait_timeout(Duration::ZERO),
        CommitOutcome::DurabilityOutcomeUnknown { .. }
    ));
    // Der Commit läuft ohne Wartenden weiter und kann danach noch dauerhaft werden.
    sink.ticket
        .entscheide(CommitOutcome::Committed(quittung(1)));
    assert_eq!(
        sink.ticket.poll_seq(),
        CommitStatus::Committed(CommitSeq::from_wire(1))
    );
}

#[test]
fn commit_opaque_blocking_haelt_ablehnung_und_unbekannt_auseinander() {
    let mit = |ausgang| {
        let sink = StandardSink::default();
        sink.ticket.entscheide(ausgang);
        sink.commit_opaque_blocking(CommitLane::P3, batch())
    };
    assert_eq!(
        mit(CommitOutcome::Committed(quittung(4))).unwrap(),
        quittung(4)
    );
    assert!(matches!(
        mit(CommitOutcome::Rejected(ContextraError::ReadOnlyFilesystem)),
        Err(ContextraError::ReadOnlyFilesystem)
    ));
    assert!(matches!(
        mit(unbekannt("fsync")),
        Err(ContextraError::DurabilityOutcomeUnknown { .. })
    ));
}

/// Überschreibt alle drei Methoden und zählt je Methode die Aufrufe.
#[derive(Default)]
struct UeberschreibenderSink([AtomicUsize; 3]);

impl CommitSink for UeberschreibenderSink {
    fn submit(&self, _: CommitLane, _: CommitRequest) -> Result<Box<dyn CommitHandle>> {
        self.0[0].fetch_add(1, Ordering::SeqCst);
        Ok(Box::new(Ticket::default()))
    }
    fn submit_opaque(&self, _: CommitLane, _: Vec<StagedOp>) -> Result<Box<dyn CommitHandle>> {
        self.0[1].fetch_add(1, Ordering::SeqCst);
        Ok(Box::new(Ticket::default()))
    }
    fn commit_opaque_blocking(&self, _: CommitLane, _: Vec<StagedOp>) -> Result<CommitReceipt> {
        self.0[2].fetch_add(1, Ordering::SeqCst);
        Ok(quittung(1))
    }
}

/// Ruft über den Trait-Bound auf, damit wirklich die Weiterleitung des Zeigertyps läuft und nicht
/// die automatische Dereferenzierung.
fn rufe_alle<S: CommitSink>(sink: &S) {
    let _ticket = sink
        .submit(
            CommitLane::P2,
            CommitRequest::SubmitBatch { ops: Vec::new() },
        )
        .unwrap();
    let _ticket = sink.submit_opaque(CommitLane::P2, Vec::new()).unwrap();
    sink.commit_opaque_blocking(CommitLane::P2, Vec::new())
        .unwrap();
}

#[test]
fn arc_und_box_leiten_auch_ueberschriebene_methoden_weiter() {
    let sink = Arc::new(UeberschreibenderSink::default());
    let dynamisch: Arc<dyn CommitSink> = sink.clone();
    let boxed: Box<dyn CommitSink> = Box::new(sink.clone());
    rufe_alle(&sink);
    rufe_alle(&dynamisch);
    rufe_alle(&boxed);
    let zaehler = sink.0.each_ref().map(|z| z.load(Ordering::SeqCst));
    assert_eq!(zaehler, [3, 3, 3]);
}

/// Ring 3 hält Tickets und Ports über Thread-Grenzen; fällt eine Schranke weg, soll das hier
/// auffallen und nicht erst beim Aufrufer.
#[test]
fn ports_tragen_die_zugesagten_auto_traits() {
    fn ticket<T: Future<Output = CommitOutcome> + Send + Unpin>() {}
    fn geteilt<T: Send + Sync + ?Sized>() {}
    ticket::<Box<dyn CommitHandle>>();
    geteilt::<dyn CommitSink>();
    geteilt::<dyn KvRead>();
    geteilt::<dyn IndexCache>();
    geteilt::<dyn BackupSource>();
}

struct LeerSicherung;

impl BackupSource for LeerSicherung {
    fn begin_backup(&self) -> Result<BackupSet> {
        Ok(BackupSet {
            seq: CommitSeq::from_wire(4),
            store_format: 8,
            files: Vec::new(),
            lease: BackupLease::new(()),
        })
    }
}

fn lies_ueber_bound<K: KvRead, B: BackupSource>(kv: &K, quelle: &B) -> (CommitSeq, CommitSeq) {
    (kv.seq(), quelle.begin_backup().unwrap().seq)
}

#[test]
fn arc_leitet_kv_read_und_backup_source_weiter() {
    let kv: Arc<dyn KvRead> = Arc::new(LeerKvRead(CommitSeq::from_wire(5)));
    let quelle: Arc<dyn BackupSource> = Arc::new(LeerSicherung);
    assert_eq!(
        lies_ueber_bound(&kv, &quelle),
        (CommitSeq::from_wire(5), CommitSeq::from_wire(4))
    );
}
