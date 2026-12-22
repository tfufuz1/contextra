//! Fehlerarten aus Audit `Z-1`: `fsyncgate`, zurückgerolltes Löschen, umgeordnete Sektoren,
//! `EDQUOT`/`EROFS`. Gegen WAL, Manifest und SSTable.

use crate::fsync_sites::{ack, assert_poisoned, keys, put_req, value_len, wait_until, Disk};
use bytes::Bytes;
use contextra_ports::clock::SystemClock;
use contextra_ports::erasure::{
    Cancel, EraseRequest, EraseTarget, ErasureError, ErasurePolicy, ErasureReason, IoBudget,
    IoClass, KeyPattern, KeyScope, LayerProgress, PressureHint, ProgressSink, PurgeCx,
    ResolvedScope, TargetKind, Verdict,
};
use contextra_ports::scanner::{ScanTechnique, WitnessLayer};
use contextra_ports::{
    BoxFuture, CatalogColId, CommitOutcome, CommitRequest, ErasureId, ErasureKernel,
    RequestContext, StagedOp, StorageEngine,
};
use contextra_store::LsmStorage;
use contextra_testkit::crash_vfs::{CrashPolicy, ErrKind};
use contextra_types::{ChunkSlot, CollectionName, ContextraError, GenerationId, TenantId, TxId};
use std::sync::atomic::Ordering;
use std::time::Duration;

fn multi_put(prefix: &str, n: usize, len: usize) -> CommitRequest {
    CommitRequest::SubmitBatch {
        ops: (0..n)
            .map(|i| StagedOp::KvPut {
                key: Bytes::from(format!("{prefix}{i}")),
                value: Bytes::from(vec![0xC3u8; len]),
            })
            .collect(),
    }
}

/// `fsync` scheitert einmal und verwirft die Seiten; der nächste meldet Erfolg.
#[tokio::test]
async fn fsyncgate_kein_erfolg_und_nichts_bestaetigtes_verloren() {
    let mut disk = Disk::new();
    let s = disk.open(disk.cfg()).await;
    ack(&s, "a", 32).await;
    let wal = disk.dir().join(disk.files(".wal").pop().expect("Segment"));
    disk.vfs.inner.fail_sync_and_drop_dirty(&wal, 0);
    let out = s.submit_commit(put_req("b", 32)).await;
    assert!(
        matches!(out, CommitOutcome::DurabilityOutcomeUnknown { .. }),
        "{out:?}"
    );
    assert_poisoned(&s).await;
    disk.power_loss();
    drop(s);
    let s = disk.open(disk.cfg()).await;
    assert_eq!(value_len(&s, "a").await, Some(32));
    assert_eq!(value_len(&s, "b").await, None);
}

/// Prozessneustart nach `fsyncgate`: Die verlorenen Seiten sind im Cache noch lesbar und werden
/// wieder eingespielt. Was der zweite Lauf danach bestätigt, darf nicht an der Lücke hängen.
#[tokio::test]
async fn fsyncgate_quittung_nach_neustart_bleibt_lesbar() {
    let mut disk = Disk::new();
    let s = disk.open(disk.cfg()).await;
    ack(&s, "a", 32).await;
    let wal = disk.dir().join(disk.files(".wal").pop().expect("Segment"));
    disk.vfs.inner.fail_sync_and_drop_dirty(&wal, 0);
    let out = s.submit_commit(put_req("b", 8 * 1024)).await;
    assert!(!matches!(out, CommitOutcome::Committed(_)), "{out:?}");
    drop(s);

    let s = disk.open(disk.cfg()).await;
    ack(&s, "c", 32).await;
    disk.power_loss();
    drop(s);
    let s = disk.open(disk.cfg()).await;
    assert_eq!(value_len(&s, "a").await, Some(32));
    assert_eq!(value_len(&s, "c").await, Some(32));
}

/// Stromausfall mit beliebiger Teilmenge und Reihenfolge der Sektoren eines Frames: Das Öffnen
/// gelingt und der unbestätigte Commit ist ganz da oder gar nicht.
#[tokio::test]
async fn umgeordnete_sektoren_im_wal_ergeben_keinen_halben_commit() {
    for seed in 0..40u64 {
        let mut disk = Disk::seeded(seed);
        let s = disk.open(disk.cfg()).await;
        ack(&s, "a", 32).await;
        let wal = disk.dir().join(disk.files(".wal").pop().expect("Segment"));
        disk.vfs.inner.fail_sync(&wal, 0, ErrKind::Io);
        let out = s.submit_commit(multi_put("m", 8, 700)).await;
        assert!(!matches!(out, CommitOutcome::Committed(_)), "{out:?}");
        let after = disk
            .vfs
            .inner
            .restart(CrashPolicy::ReorderSectors { sector: 512 });
        disk.vfs.inner.crash_after(0);
        drop(s);
        disk.vfs.inner = after;

        let s = disk.open(disk.cfg()).await;
        assert_eq!(value_len(&s, "a").await, Some(32), "Seed {seed}");
        let mut seen = 0;
        for i in 0..8 {
            seen += usize::from(value_len(&s, &format!("m{i}")).await.is_some());
        }
        assert!(
            seen == 0 || seen == 8,
            "Seed {seed}: halber Commit ({seen}/8)"
        );
        s.close().await.expect("close");
    }
}

/// Stromausfall an jeder Operation eines Flushs (SSTable, Manifest, Nebendateien) mit
/// umgeordneten Sektoren: Alles Bestätigte bleibt lesbar.
#[tokio::test]
async fn umgeordnete_sektoren_waehrend_des_flushs() {
    let acked = keys("f", 12, 700);
    let ops = {
        let disk = Disk::new();
        let s = disk.open(disk.cfg()).await;
        for (k, l) in &acked {
            ack(&s, k, *l).await;
        }
        let before = disk.vfs.inner.op_count();
        s.flush().await.expect("flush");
        let ops = before..=disk.vfs.inner.op_count();
        s.close().await.expect("close");
        ops
    };
    for point in ops {
        let mut disk = Disk::seeded(point);
        let s = disk.open(disk.cfg()).await;
        for (k, l) in &acked {
            ack(&s, k, *l).await;
        }
        disk.vfs.inner.crash_after(point);
        let flushed = tokio::time::timeout(Duration::from_secs(10), s.flush()).await;
        assert!(flushed.is_ok(), "Flush hängt bei Op {point}");
        let after = disk
            .vfs
            .inner
            .restart(CrashPolicy::ReorderSectors { sector: 512 });
        disk.vfs.inner.crash_after(0);
        drop(s);
        disk.vfs.inner = after;
        let s = disk.open(disk.cfg()).await;
        for (k, l) in &acked {
            assert_eq!(value_len(&s, k).await, Some(*l), "{k} bei Op {point}");
        }
        s.close().await.expect("close");
    }
}

/// `EDQUOT`/`EROFS` beim WAL-Schreiben: eindeutiger Fehler, kein Erfolg, kein Festhängen.
#[tokio::test]
async fn quota_und_schreibschutz_im_wal() {
    for kind in [ErrKind::Quota, ErrKind::ReadOnly] {
        let mut disk = Disk::new();
        let s = disk.open(disk.cfg()).await;
        ack(&s, "a", 32).await;
        disk.vfs.inner.fail_write(disk.dir(), 0, kind);
        let out = tokio::time::timeout(Duration::from_secs(5), s.submit_commit(put_req("b", 32)))
            .await
            .expect("Commit hängt");
        assert!(
            matches!(out, CommitOutcome::DurabilityOutcomeUnknown { .. }),
            "{kind:?}: {out:?}"
        );
        tokio::time::timeout(Duration::from_secs(5), assert_poisoned(&s))
            .await
            .expect("Folgeoperationen hängen");
        disk.power_loss();
        drop(s);
        let s = disk.open(disk.cfg()).await;
        assert_eq!(value_len(&s, "a").await, Some(32), "{kind:?}");
        assert_eq!(value_len(&s, "b").await, None, "{kind:?}");
    }
}

/// `EDQUOT`/`EROFS` beim Flush (SSTable, Manifest): Fehler statt Erfolg, Daten bleiben.
#[tokio::test]
async fn quota_und_schreibschutz_beim_flush() {
    for kind in [ErrKind::Quota, ErrKind::ReadOnly] {
        let mut disk = Disk::new();
        let s = disk.open(disk.cfg()).await;
        ack(&s, "a", 32).await;
        disk.vfs.inner.fail_write(disk.dir(), 0, kind);
        let res = tokio::time::timeout(Duration::from_secs(10), s.flush())
            .await
            .expect("Flush hängt");
        assert!(res.is_err(), "{kind:?}: Flush meldet Erfolg");
        assert_eq!(value_len(&s, "a").await, Some(32));
        disk.power_loss();
        drop(s);
        let s = disk.open(disk.cfg()).await;
        assert_eq!(value_len(&s, "a").await, Some(32), "{kind:?}");
    }
}

/// Die vom Flush gelöschten WAL-Segmente dürfen nach Stromausfall nicht wieder auftauchen.
#[tokio::test]
async fn wal_loeschung_ist_nach_stromausfall_nicht_zurueckgerollt() {
    let mut disk = Disk::new();
    let s = disk.open(disk.cfg()).await;
    ack(&s, "a", 32).await;
    s.flush().await.expect("flush");
    wait_until("WAL gekürzt", || disk.files(".wal").is_empty()).await;
    disk.power_loss();
    drop(s);
    assert!(disk.files(".wal").is_empty(), "{:?}", disk.files(".wal"));
}

const CANARY: &str = "zzcanary-z1-4711";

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
    kernel: &'a dyn ErasureKernel,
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

/// Führt einen Dokument-Erase bis `Purged`; `Err`, sobald ein Schritt scheitert.
async fn erase_to_purged(s: &LsmStorage) -> Result<(), ContextraError> {
    let id = ErasureId([0x5A; 16]);
    let key = contextra_store::record::record_key(
        TenantId::SYSTEM,
        CatalogColId(1),
        GenerationId(0),
        ChunkSlot(0),
    );
    let target = EraseTarget::Document {
        tenant: TenantId::SYSTEM,
        collection: "z1".to_string(),
        key: "opfer".to_string(),
    };
    let scope = ResolvedScope::new(
        id,
        TargetKind::Document,
        &target,
        KeyScope::new(vec![(KeyPattern::Exact(key.to_vec()), Verdict::In)])?,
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
    kernel.accept(&req, &scope).await?;
    kernel.publish_gate(id).await?;
    let reader = kernel.privileged_reader(id)?;
    let clock = SystemClock::new();
    let progress = Progress {
        kernel: kernel.as_ref(),
        id,
    };
    let mut cursor = None;
    loop {
        let cx = PurgeCx {
            erasure_id: id,
            clock: &clock,
            cancel: &NoCancel,
            budget: &FreeBudget,
            cursor: cursor.take(),
            reader: reader.as_ref(),
            progress: &progress,
            max_units: 4,
        };
        let out = kernel.purge_store(id, &cx).await?;
        if out.progress.cursor.is_none() {
            break;
        }
        cursor = out.progress.cursor;
    }
    let ctx = RequestContext::new(TenantId::SYSTEM, TxId::new(99));
    let mut witnesses = Vec::new();
    for scanner in kernel.store_scanners() {
        witnesses.push(scanner.scan(&ctx, &scope, ScanTechnique::Structural, &clock)?);
    }
    let seal = kernel.seal(id, &witnesses).await?;
    assert!(seal.guarantee.purged);
    kernel.complete(id).await?;
    Ok(())
}

async fn store_with_canary(disk: &Disk) -> LsmStorage {
    let s = disk.open(disk.cfg()).await;
    for req in [
        CommitRequest::CreateCollection {
            tenant: TenantId::SYSTEM,
            name: CollectionName::try_new("z1".to_owned()).expect("name"),
            expected_dim: None,
            fingerprint_bytes: None,
        },
        CommitRequest::SubmitBatch {
            ops: vec![StagedOp::PutChunk {
                tenant: TenantId::SYSTEM,
                col: CatalogColId(1),
                record_bytes: Bytes::from(CANARY),
                vector: None,
            }],
        },
    ] {
        let out = s.submit_commit(req).await;
        assert!(matches!(out, CommitOutcome::Committed(_)), "{out:?}");
    }
    s.flush().await.expect("flush");
    assert!(
        !disk
            .vfs
            .inner
            .snapshot_tree()
            .find(CANARY.as_bytes())
            .is_empty(),
        "Vorbedingung: Canary liegt auf der Platte"
    );
    s
}

/// Nach `Purged` holt ein Stromausfall keine gelöschte Datei zurück.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn purged_ueberlebt_stromausfall() {
    let mut disk = Disk::new();
    let s = store_with_canary(&disk).await;
    erase_to_purged(&s).await.expect("erase");
    disk.power_loss();
    drop(s);
    let hits = disk.vfs.inner.snapshot_tree().find(CANARY.as_bytes());
    assert!(hits.is_empty(), "Canary nach Purged in {hits:?}");
}

/// Ohne bestätigten `sync_dir` gibt es kein `Purged`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ohne_sync_dir_kein_purged() {
    let disk = Disk::new();
    let s = store_with_canary(&disk).await;
    disk.vfs.hooks.fail_sync_dir.store(true, Ordering::SeqCst);
    let res = erase_to_purged(&s).await;
    assert!(res.is_err(), "Purged ohne bestätigtes sync_dir");
}
