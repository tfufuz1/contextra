//! Fehlerarten aus Audit `Z-1`: `fsyncgate`, zurückgerolltes Löschen, umgeordnete Sektoren,
//! `EDQUOT`/`EROFS`. Gegen WAL, Manifest und SSTable.

use crate::fsync_sites::{
    ack, assert_all, assert_poisoned, keys, put_req, value_len, wait_until, Disk,
};
use bytes::Bytes;
use contextra_ports::clock::SystemClock;
use contextra_ports::erasure::{
    Cancel, EraseRequest, EraseTarget, ErasureError, ErasurePolicy, ErasureReason, IoBudget,
    IoClass, KeyPattern, KeyScope, LayerErrorKind, LayerProgress, PressureHint, ProgressSink,
    PurgeCx, ResolvedScope, TargetKind, Verdict,
};
use contextra_ports::scanner::{ScanTechnique, WitnessLayer};
use contextra_ports::{
    BoxFuture, CatalogColId, CommitOutcome, CommitRequest, ErasureId, ErasureKernel,
    RequestContext, StagedOp, StorageEngine,
};
use contextra_ports::{Vfs, VfsOpenOptions};
use contextra_store::wal::{Action, Latch, TxMatch};
use contextra_store::{LsmConfig, LsmStorage};
use contextra_testkit::crash_vfs::{CrashPolicy, ErrKind};
use contextra_types::{ChunkSlot, CollectionName, ContextraError, GenerationId, TenantId, TxId};
use std::sync::atomic::Ordering;
use std::sync::Arc;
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

/// Wie oben für das `MANIFEST`: Gilt nach dem Neustart noch die alte Fassung, müssen die Commits
/// aus dem WAL kommen und die nächste Veröffentlichung einen Stromausfall überstehen.
#[tokio::test]
async fn fsyncgate_manifest_nach_neustart_bleibt_lesbar() {
    let mut disk = Disk::new();
    let s = disk.open(disk.cfg()).await;
    ack(&s, "a", 32).await;
    s.flush().await.expect("flush");
    ack(&s, "b", 32).await;
    disk.vfs
        .inner
        .fail_sync_and_drop_dirty(&disk.dir().join("MANIFEST"), 0);
    s.flush().await.expect_err("Vorbedingung: fsync scheitert");
    drop(s);

    let s = disk.open(disk.cfg()).await;
    ack(&s, "c", 32).await;
    s.flush().await.expect("flush");
    disk.power_loss();
    drop(s);
    let s = disk.open(disk.cfg()).await;
    for key in ["a", "b", "c"] {
        assert_eq!(value_len(&s, key).await, Some(32), "{key}");
    }
}

/// Nimmt einen Löschauftrag an (`Requested`/`Planned` ins Journal).
async fn accept_erasure(s: &LsmStorage, n: u8) -> Result<ErasureId, ErasureError> {
    let id = ErasureId([n; 16]);
    let target = EraseTarget::Document {
        tenant: TenantId::SYSTEM,
        collection: "z1".to_string(),
        key: format!("doc{n}"),
    };
    let scope = ResolvedScope::new(
        id,
        TargetKind::Document,
        &target,
        KeyScope::new(vec![(KeyPattern::Exact(vec![n]), Verdict::In)]).expect("scope"),
        vec![],
        0,
    );
    let req = EraseRequest {
        id,
        target,
        reason: ErasureReason::UserRequest,
        policy: ErasurePolicy::default(),
    };
    s.erasure_kernel().accept(&req, &scope).await?;
    Ok(id)
}

/// Wie oben für das Löschjournal.
#[tokio::test]
async fn fsyncgate_loeschjournal_nach_neustart_bleibt_lesbar() {
    let mut disk = Disk::new();
    let s = disk.open(disk.cfg()).await;
    let a = accept_erasure(&s, 1).await.expect("a");
    let journal = disk.dir().join("erasure").join("journal.log");
    disk.vfs.inner.fail_sync_and_drop_dirty(&journal, 0);
    accept_erasure(&s, 2)
        .await
        .expect_err("Vorbedingung: fsync scheitert");
    drop(s);

    let s = disk.open(disk.cfg()).await;
    let c = accept_erasure(&s, 3).await.expect("c");
    disk.power_loss();
    drop(s);
    let s = disk.open(disk.cfg()).await;
    let kernel = s.erasure_kernel();
    assert!(kernel.status(a).is_some(), "quittierter Auftrag a fehlt");
    assert!(kernel.status(c).is_some(), "quittierter Auftrag c fehlt");
    accept_erasure(&s, 4)
        .await
        .expect("Journal nimmt weiter an");
}

/// Hinterlässt acht Commits einer Gruppe, deren `fsync` scheiterte und die Seiten verwarf: im
/// Page-Cache lesbar, auf der Platte nicht vorhanden. „a“ und „erster“ sind quittiert.
async fn lost_group(disk: &Disk, len: usize) -> Vec<(String, usize)> {
    let s = Arc::new(disk.open(disk.cfg()).await);
    ack(&s, "a", 32).await;
    let latch = Latch::new();
    let _hold = s
        .faults()
        .arm(TxMatch::Nth(1), Action::Block(latch.clone()));
    let first = tokio::spawn({
        let s = Arc::clone(&s);
        async move { ack(&s, "erster", 8).await }
    });
    latch.entered().await;
    let wal = disk.dir().join(disk.files(".wal").pop().expect("Segment"));
    disk.vfs.inner.fail_sync_and_drop_dirty(&wal, 1);
    let lost = keys("g", 8, len);
    let mut set = tokio::task::JoinSet::new();
    for (k, l) in lost.clone() {
        let s = Arc::clone(&s);
        set.spawn(async move { s.submit_commit(put_req(&k, l)).await });
    }
    tokio::time::sleep(Duration::from_millis(20)).await;
    latch.release();
    first.await.expect("join");
    while let Some(out) = set.join_next().await {
        let out = out.expect("join");
        assert!(
            matches!(out, CommitOutcome::DurabilityOutcomeUnknown { .. }),
            "Vorbedingung: eine Gruppe, {out:?}"
        );
    }
    lost
}

/// Stromausfall an jeder Operation des Öffnens, das die verlorene Gruppe wieder einspielt. Das
/// kleine Budget erzwingt dabei Zwischen-Flushes: Auch eine SSTable darf keinen Frame enthalten,
/// der im WAL noch fehlen kann.
#[tokio::test]
async fn absturz_waehrend_der_wal_reparatur_beim_oeffnen() {
    let small = |disk: &Disk| LsmConfig {
        max_ram_mb: 1,
        ..disk.cfg()
    };
    let ops = {
        let disk = Disk::new();
        lost_group(&disk, 100 * 1024).await;
        let before = disk.vfs.inner.op_count();
        let s = disk.open(small(&disk)).await;
        let ops = before..=disk.vfs.inner.op_count();
        assert!(
            !disk.files(".sst").is_empty(),
            "Vorbedingung: Zwischen-Flush"
        );
        s.close().await.expect("close");
        ops
    };
    for policy in [
        CrashPolicy::DropUnsynced,
        CrashPolicy::ReorderSectors { sector: 512 },
        CrashPolicy::PartialNamespace,
    ] {
        for point in ops.clone() {
            let label = format!("{policy:?} bei Op {point}");
            let mut disk = Disk::seeded(point);
            let lost = lost_group(&disk, 100 * 1024).await;
            disk.vfs.inner.crash_after(point);
            let opened = LsmStorage::open(small(&disk)).await;
            let after = disk.vfs.inner.restart(policy.clone());
            disk.vfs.inner.crash_after(0);
            drop(opened);
            disk.vfs.inner = after;

            let s = LsmStorage::open(disk.cfg())
                .await
                .unwrap_or_else(|e| panic!("{label}: {e:?}"));
            for (k, l) in &lost {
                let got = value_len(&s, k).await;
                assert!(got.is_none() || got == Some(*l), "{label}: {k} {got:?}");
            }
            ack(&s, "c", 32).await;
            disk.power_loss();
            drop(s);
            let s = LsmStorage::open(disk.cfg())
                .await
                .unwrap_or_else(|e| panic!("{label}, zweites Öffnen: {e:?}"));
            for (k, l) in [("a", 32), ("erster", 8), ("c", 32)] {
                assert_eq!(value_len(&s, k).await, Some(l), "{label}: {k}");
            }
            s.close().await.expect("close");
        }
    }
}

/// Absturz an jeder Operation der Reparatur an Ort und Stelle (volles Dateisystem): Auch sie
/// darf keinen abgerissenen Frame vor einem gültigen hinterlassen.
#[tokio::test]
async fn absturz_waehrend_der_reparatur_an_ort_und_stelle() {
    let full = |disk: &Disk| {
        let flag = &disk.vfs.hooks.enospc_on_wal_copy;
        flag.store(true, Ordering::SeqCst);
    };
    let ops = {
        let disk = Disk::new();
        lost_group(&disk, 40).await;
        full(&disk);
        let before = disk.vfs.inner.op_count();
        let s = disk.open(disk.cfg()).await;
        let ops = before..=disk.vfs.inner.op_count();
        s.close().await.expect("close");
        ops
    };
    for (seed, point) in (0..8).flat_map(|seed| ops.clone().map(move |p| (seed, p))) {
        let label = format!("Op {point}, Seed {seed}");
        let mut disk = Disk::seeded(point * 31 + seed);
        let lost = lost_group(&disk, 40).await;
        full(&disk);
        disk.vfs.inner.crash_after(point);
        let opened = LsmStorage::open(disk.cfg()).await;
        let after = disk
            .vfs
            .inner
            .restart(CrashPolicy::ReorderSectors { sector: 512 });
        disk.vfs.inner.crash_after(0);
        drop(opened);
        disk.vfs.inner = after;
        let flag = &disk.vfs.hooks.enospc_on_wal_copy;
        flag.store(false, Ordering::SeqCst);

        let s = LsmStorage::open(disk.cfg())
            .await
            .unwrap_or_else(|e| panic!("{label}: {e:?}"));
        assert_eq!(value_len(&s, "a").await, Some(32), "{label}");
        assert_eq!(value_len(&s, "erster").await, Some(8), "{label}");
        for (k, l) in &lost {
            let got = value_len(&s, k).await;
            assert!(got.is_none() || got == Some(*l), "{label}: {k} {got:?}");
        }
        s.close().await.expect("close");
    }
}

/// Das neu geschriebene letzte Segment gilt erst mit dauerhaftem `rename`: Scheitert der
/// `sync_dir`, öffnet der Store nicht, sonst hingen Quittungen an einer Datei, die nach einem
/// Stromausfall fehlen kann.
#[tokio::test]
async fn oeffnen_ohne_verzeichnis_sync_scheitert() {
    let disk = Disk::new();
    let s = disk.open(disk.cfg()).await;
    ack(&s, "a", 32).await;
    drop(s);
    disk.vfs.hooks.fail_sync_dir.store(true, Ordering::SeqCst);
    let opened = LsmStorage::open(disk.cfg()).await;
    assert!(opened.is_err(), "open meldet Erfolg");
}

/// Volles Dateisystem beim Öffnen: Ohne Platz für die Kopie wird das Segment an Ort und Stelle
/// neu geschrieben. Der Store öffnet, und neue Quittungen hängen an dauerhaften Frames.
#[tokio::test]
async fn wal_reparatur_ohne_freien_platz() {
    let mut disk = Disk::new();
    let mut acked = lost_group(&disk, 100 * 1024).await;
    disk.vfs
        .hooks
        .enospc_on_wal_copy
        .store(true, Ordering::SeqCst);
    let s = disk.open(disk.cfg()).await;
    ack(&s, "c", 32).await;
    disk.power_loss();
    drop(s);
    let s = disk.open(disk.cfg()).await;
    acked.extend([("a".to_string(), 32), ("c".to_string(), 32)]);
    assert_all(&s, &acked).await;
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

/// Ein vor dem Gate gescheiterter Auftrag bleibt nach einem Neustart zu Ende führbar.
#[tokio::test]
async fn fehlschlag_vor_dem_gate_laesst_sich_abschliessen() {
    let disk = Disk::new();
    let s = disk.open(disk.cfg()).await;
    let (req, scope) = canary_erasure();
    let id = req.id;
    let kernel = s.erasure_kernel();
    kernel.accept(&req, &scope).await.expect("accept");
    kernel
        .fail(id, None, LayerErrorKind::Retryable)
        .await
        .expect("fail");
    s.close().await.expect("close");
    drop(s);

    let s = disk.open(disk.cfg()).await;
    finish_erasure(&s, id, &scope)
        .await
        .expect("nach Neustart abschließen");
    drop(s);
    disk.open(disk.cfg()).await;
}

/// Beendete Aufträge dürfen das Journal nicht unbegrenzt wachsen lassen.
#[tokio::test]
async fn loeschjournal_bleibt_nach_vielen_auftraegen_beschraenkt() {
    let disk = Disk::new();
    let s = disk.open(disk.cfg()).await;
    for n in 0u16..2_000 {
        let mut id = [0u8; 16];
        id[..2].copy_from_slice(&n.to_le_bytes());
        let id = ErasureId(id);
        let target = EraseTarget::Document {
            tenant: TenantId::SYSTEM,
            collection: "z1".to_string(),
            key: format!("doc{n}"),
        };
        let scope = ResolvedScope::new(
            id,
            TargetKind::Document,
            &target,
            KeyScope::new(vec![(
                KeyPattern::Exact(n.to_le_bytes().to_vec()),
                Verdict::In,
            )])
            .expect("scope"),
            vec![],
            0,
        );
        let req = EraseRequest {
            id,
            target,
            reason: ErasureReason::UserRequest,
            policy: ErasurePolicy::default(),
        };
        s.erasure_kernel()
            .accept(&req, &scope)
            .await
            .expect("accept");
        finish_erasure(&s, id, &scope).await.expect("erase");
        // Wie die Engine nach dem Löschbeleg; unbestätigt gilt die Grenze aus `B-564`.
        s.forget_completed_erasures().await.expect("forget");
    }
    let journal = disk.dir().join("erasure").join("journal.log");
    let len = disk
        .vfs
        .inner
        .open(&journal, &VfsOpenOptions::read_only())
        .expect("open")
        .len()
        .expect("len");
    assert!(len <= 128 * 1024, "Journal hat {len} Bytes");
}

/// Dokument-Erase des Kanarienwerts.
fn canary_erasure() -> (EraseRequest, ResolvedScope) {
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
        KeyScope::new(vec![(KeyPattern::Exact(key.to_vec()), Verdict::In)]).expect("scope"),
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

/// Führt einen Dokument-Erase bis `Purged`; `Err`, sobald ein Schritt scheitert.
async fn erase_to_purged(s: &LsmStorage) -> Result<(), ContextraError> {
    let (req, scope) = canary_erasure();
    s.erasure_kernel().accept(&req, &scope).await?;
    finish_erasure(s, req.id, &scope).await
}

/// Führt einen angenommenen Auftrag vom Gate bis `Completed`.
async fn finish_erasure(
    s: &LsmStorage,
    id: ErasureId,
    scope: &ResolvedScope,
) -> Result<(), ContextraError> {
    let kernel = s.erasure_kernel();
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
        witnesses.push(scanner.scan(&ctx, scope, ScanTechnique::Structural, &clock)?);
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

/// Eine nicht veröffentlichte SSTable, die sich beim Öffnen nicht entfernen lässt, kann gelöschte Daten enthalten:
/// Sie muss für Löschaufträge als ausstehend zählen.
#[tokio::test]
async fn nicht_entfernbare_sst_beim_oeffnen_bleibt_ausstehend() {
    let disk = Disk::new();
    let s = disk.open(disk.cfg()).await;
    s.close().await.expect("close");
    drop(s);
    let stale = disk.dir().join("sst-00000000000000ff.sst");
    disk.vfs
        .inner
        .write_atomic(&stale, b"Altbestand")
        .expect("write");
    *disk.vfs.hooks.fail_remove_of.lock() = Some("sst-00000000000000ff");

    let s = disk.open(disk.cfg()).await;
    assert!(s.erasure_outstanding_files().await.unwrap() > 0);
}

/// `B-585`: Geänderte Katalogzeilen gelten erst mit dem geglückten Flush als geschrieben. Fehlt
/// der Platz an einer beliebigen Stelle, nimmt der nächste Flush sie wieder mit. Das Öffnen
/// vergleicht sie mit dem Aktorzustand und scheiterte sonst.
#[tokio::test]
async fn katalogzeilen_ueberstehen_einen_gescheiterten_flush() {
    let create = |dim: u32| CommitRequest::CreateCollection {
        tenant: TenantId(1),
        name: CollectionName::try_new("akten").expect("name"),
        expected_dim: Some(dim),
        fingerprint_bytes: Some(vec![7]),
    };
    let mut retried = 0;
    for nth in 1.. {
        let disk = Disk::new();
        let s = disk.open(disk.cfg()).await;
        let out = s.submit_commit(create(4)).await;
        assert!(matches!(out, CommitOutcome::Committed(_)), "{out:?}");
        let before = disk.vfs.inner.op_count();
        disk.vfs.inner.fail_op(before + nth, ErrKind::NoSpace);
        let first = s.flush().await;
        let done = disk.vfs.inner.op_count() < before + nth;
        if first.is_err() && s.flush().await.is_ok() {
            retried += 1;
        }
        // Ein vergifteter Store meldet beim Schließen einen Fehler, das WAL bleibt vollständig.
        let closed = s.close().await;
        assert!(closed.is_ok() || first.is_err(), "Op {nth}: {closed:?}");
        drop(s);

        let s = disk.open(disk.cfg()).await;
        // Nur die gemerkte Bindung an Dimension 4 lehnt 5 so ab.
        let out = s.submit_commit(create(5)).await;
        assert!(
            matches!(
                out,
                CommitOutcome::Rejected(ContextraError::ModelMismatch(_))
            ),
            "Op {nth}: {out:?}"
        );
        s.close().await.expect("close");
        if done {
            break;
        }
    }
    assert!(retried > 0, "kein Flush wurde wiederholt");
}
