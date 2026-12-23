//! `B-551`, `B-587`: Schreibgruppen und Segmentwechsel des WAL über den ganzen Store.

use crate::fsync_sites::{ack, put_req, value_len, Disk};
use contextra_ports::{CommitOutcome, StorageEngine, Vfs};
use contextra_store::wal::{Action, Latch, TxMatch};
use contextra_store::{LsmConfig, LsmStorage};
use contextra_testkit::crash_vfs::{CrashPolicy, ErrKind};
use contextra_types::ContextraError;
use std::sync::Arc;

/// Mehrere Commits in einem Schreibvorgang, Stromausfall vor dem `fsync`, einzelne Sektoren
/// überleben. Ein gültiger Frame hinter einem abgerissenen ist dann kein Schaden an bestätigten
/// Daten; der Store öffnet und behält alles Bestätigte.
#[tokio::test]
async fn reordered_sectors_in_an_unconfirmed_group() {
    let mut reported = 0;
    for seed in 0..40u64 {
        let mut disk = Disk::seeded(seed);
        let s = Arc::new(disk.open(disk.cfg()).await);
        ack(&s, "a", 32).await;
        let wal = disk.dir().join(disk.files(".wal").pop().expect("Segment"));
        let latch = Latch::new();
        let _hold = s
            .faults()
            .arm(TxMatch::Nth(1), Action::Block(latch.clone()));
        let submit = |key: String, len: usize| {
            let s = Arc::clone(&s);
            tokio::spawn(async move { s.submit_commit(put_req(&key, len)).await })
        };
        let held = submit("b".into(), 32);
        latch.entered().await;
        let group: Vec<_> = (0..8).map(|i| submit(format!("g{i}"), 1_500)).collect();
        for _ in 0..64 {
            tokio::task::yield_now().await;
        }
        disk.vfs.inner.fail_sync(&wal, 1, ErrKind::Io);
        latch.release();
        let out = held.await.expect("join");
        assert!(matches!(out, CommitOutcome::Committed(_)), "{out:?}");
        for commit in group {
            let out = commit.await.expect("join");
            assert!(!matches!(out, CommitOutcome::Committed(_)), "{out:?}");
        }
        let after = disk
            .vfs
            .inner
            .restart(CrashPolicy::ReorderSectors { sector: 512 });
        disk.vfs.inner.crash_after(0);
        drop(s);
        disk.vfs.inner = after;

        let s = disk.open(disk.cfg()).await;
        reported += usize::from(s.open_report().wal_tail_loss.is_some());
        for key in ["a", "b"] {
            assert_eq!(value_len(&s, key).await, Some(32), "{key}, Seed {seed}");
        }
        let mut gap = false;
        for i in 0..8 {
            let found = value_len(&s, &format!("g{i}")).await;
            assert!(
                matches!(found, None | Some(1_500)),
                "Seed {seed}: {found:?}"
            );
            assert!(!(gap && found.is_some()), "Seed {seed}: Lücke vor g{i}");
            gap |= found.is_none();
        }
        ack(&s, "c", 32).await;
        s.close().await.expect("close");
    }
    assert!(reported > 0, "kein Seed traf die Mitte der Gruppe");
}

/// Kleine Segmente. Jeder Commit belegt im WAL eine Seite, in der MemTable nur wenige Byte: So
/// wechselt das Segment, bevor ein Flush die alten entfernt.
fn small_segments(disk: &Disk) -> LsmConfig {
    LsmConfig {
        memtable_size_limit: 64 * 1024,
        ..disk.cfg()
    }
}

/// `B-587`: Das Ende eines abgelösten Segments ist bestätigt. Schaden dort, ein gekürztes und
/// ein fehlendes Segment lassen das Öffnen unter jeder Politik scheitern.
#[tokio::test]
async fn damaged_end_of_a_replaced_segment_is_never_skipped() {
    for case in ["flip", "zero", "missing"] {
        let mut disk = Disk::new();
        let s = disk.open(small_segments(&disk)).await;
        for i in 0..40 {
            ack(&s, &format!("k{i}"), 32).await;
        }
        disk.power_loss();
        drop(s);
        let names = disk.files(".wal");
        assert!(names.len() >= 3, "Vorbedingung: {names:?}");
        let victim = disk.dir().join(&names[names.len() - 3]);
        let mut bytes = disk.vfs.inner.read(&victim).expect("read");
        let end = bytes.iter().rposition(|&b| b != 0).expect("Frames") + 1;
        match case {
            "flip" => bytes[end - 100] ^= 1,
            "zero" => bytes[end - 10_000..].fill(0),
            _ => {}
        }
        if case == "missing" {
            let middle = disk.dir().join(&names[names.len() - 2]);
            disk.vfs.inner.remove_file(&middle).expect("remove");
            disk.vfs.inner.sync_dir(disk.dir()).expect("sync_dir");
        } else {
            disk.vfs.inner.write_atomic(&victim, &bytes).expect("write");
        }
        let before = disk.files(".wal");
        let out = LsmStorage::open(small_segments(&disk)).await;
        assert!(
            matches!(out, Err(ContextraError::WalCorruption { .. })),
            "{case}: {:?}",
            out.map(|_| "geöffnet")
        );
        assert_eq!(disk.files(".wal"), before, "{case}");
        assert_eq!(disk.vfs.inner.read(&victim).expect("read"), bytes, "{case}");
    }
}

/// WAL der Version 1: typisierte Ablehnung vor jeder schreibenden Operation.
#[tokio::test]
async fn wal_version_1_is_rejected_before_any_write() {
    let mut disk = Disk::new();
    let s = disk.open(disk.cfg()).await;
    ack(&s, "a", 32).await;
    disk.power_loss();
    drop(s);
    let wal = disk.dir().join(disk.files(".wal").remove(0));
    let mut bytes = disk.vfs.inner.read(&wal).expect("read");
    bytes[4] = 1;
    disk.vfs.inner.write_atomic(&wal, &bytes).expect("write");
    let before = disk.vfs.inner.op_count();
    let out = LsmStorage::open(disk.cfg()).await;
    assert!(
        matches!(out, Err(ContextraError::UnsupportedStoreVersion { .. })),
        "{:?}",
        out.map(|_| "geöffnet")
    );
    assert_eq!(disk.vfs.inner.op_count(), before, "nichts geschrieben");
}
