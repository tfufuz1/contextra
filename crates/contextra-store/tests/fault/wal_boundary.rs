//! Bestätigte WAL-Grenze im `MANIFEST` (`B-588`, `B-589`): Verlust davor lässt das Öffnen
//! scheitern, ein Rest dahinter nicht, und sie reicht nie weiter als der letzte geglückte
//! `fsync`.

use crate::fsync_sites::{ack, assert_all, keys, put_req, value_len, Disk};
use contextra_ports::{CommitOutcome, StorageEngine, Vfs};
use contextra_store::wal::{Action, Latch, TxMatch};
use contextra_store::{CompactionConfig, LsmConfig, LsmStorage};
use contextra_testkit::crash_vfs::{CrashPolicy, ErrKind};
use contextra_types::ContextraError;
use std::path::PathBuf;
use std::sync::Arc;

const PAGE: usize = 4096;

fn cfg(disk: &Disk) -> LsmConfig {
    LsmConfig {
        compaction: CompactionConfig {
            min_sstables_per_tier: 2,
            ..Default::default()
        },
        ..disk.cfg()
    }
}

/// Zwei SSTables, dahinter Commits im WAL. Die nächste Verdichtung veröffentlicht ein
/// `MANIFEST`, ohne das WAL zu schneiden.
async fn two_tables_and_a_wal(disk: &Disk) -> (LsmStorage, Vec<(String, usize)>) {
    let s = disk.open(cfg(disk)).await;
    let mut acked = Vec::new();
    for round in 0..2 {
        for (k, l) in keys(&format!("t{round}-"), 4, 200) {
            ack(&s, &k, l).await;
            acked.push((k, l));
        }
        s.flush().await.expect("flush");
    }
    for (k, l) in keys("w", 3, 32) {
        ack(&s, &k, l).await;
        acked.push((k, l));
    }
    (s, acked)
}

fn last_wal(disk: &Disk) -> PathBuf {
    disk.dir().join(disk.files(".wal").pop().expect("Segment"))
}

/// Jeder Schreibvorgang beginnt auf einer eigenen Seite: Beginn des letzten.
fn last_write(bytes: &[u8]) -> usize {
    bytes.iter().rposition(|&b| b != 0).expect("Frames") / PAGE * PAGE
}

/// Ein genulltes, ein gekürztes und ein fehlendes Stück vor der Grenze. Für sich genommen sieht
/// jedes wie ein sauberes Ende des WAL aus.
#[tokio::test]
async fn loss_before_the_boundary_is_reported() {
    for case in ["zero", "cut", "missing"] {
        let mut disk = Disk::new();
        let (s, _) = two_tables_and_a_wal(&disk).await;
        assert!(s.maybe_compact().await.expect("compact"), "Vorbedingung");
        disk.power_loss();
        drop(s);

        let wal = last_wal(&disk);
        let mut bytes = disk.vfs.inner.read(&wal).expect("read");
        let at = last_write(&bytes);
        match case {
            "zero" => bytes[at..].fill(0),
            "cut" => bytes.truncate(at),
            _ => {}
        }
        if case == "missing" {
            disk.vfs.inner.remove_file(&wal).expect("remove");
            disk.vfs.inner.sync_dir(disk.dir()).expect("sync_dir");
        } else {
            disk.vfs.inner.write_atomic(&wal, &bytes).expect("write");
        }
        let before = disk.files("");
        let out = LsmStorage::open(cfg(&disk)).await;
        assert!(
            matches!(out, Err(ContextraError::WalCorruption(_))),
            "{case}: {:?}",
            out.map(|_| "geöffnet")
        );
        assert_eq!(disk.files(""), before, "{case}: nichts gelöscht");
    }
}

/// Hinter der Grenze ist ein unlesbares Ende ein gewöhnlicher Absturzrest.
#[tokio::test]
async fn a_torn_rest_behind_the_boundary_opens() {
    let mut torn = 0;
    for seed in 0..12u64 {
        let mut disk = Disk::seeded(seed);
        let (s, acked) = two_tables_and_a_wal(&disk).await;
        assert!(s.maybe_compact().await.expect("compact"), "Vorbedingung");
        disk.vfs.inner.fail_sync(&last_wal(&disk), 0, ErrKind::Io);
        let out = s.submit_commit(put_req("offen", 3_000)).await;
        assert!(
            matches!(out, CommitOutcome::DurabilityOutcomeUnknown { .. }),
            "{out:?}"
        );
        let after = disk
            .vfs
            .inner
            .restart(CrashPolicy::ReorderSectors { sector: 512 });
        disk.vfs.inner.crash_after(0);
        drop(s);
        disk.vfs.inner = after;

        let s = disk.open(cfg(&disk)).await;
        torn += usize::from(s.open_report().wal_tail_loss.is_some());
        assert_all(&s, &acked).await;
        ack(&s, "danach", 32).await;
        s.close().await.expect("close");
    }
    assert!(torn > 0, "kein Seed hinterließ einen Rest");
}

/// Ein `MANIFEST`, das während eines laufenden Schreibvorgangs entsteht, bezeugt ihn nicht:
/// Scheitert sein `fsync`, öffnet der Store ohne ihn. Einmal mitten im Segment, einmal beim
/// ersten Schreiben in ein neues.
#[tokio::test]
async fn an_unconfirmed_write_is_never_attested() {
    for new_segment in [false, true] {
        let mut disk = Disk::new();
        let (s, mut acked) = two_tables_and_a_wal(&disk).await;
        if new_segment {
            s.flush().await.expect("flush");
        }
        let s = Arc::new(s);
        let latch = Latch::new();
        let _hold = s.faults().arm(TxMatch::Any, Action::Block(latch.clone()));
        let writer = Arc::clone(&s);
        let held = tokio::spawn(async move { writer.submit_commit(put_req("offen", 32)).await });
        latch.entered().await;
        assert!(s.maybe_compact().await.expect("compact"), "Vorbedingung");
        disk.vfs.inner.fail_sync(disk.dir(), 0, ErrKind::Io);
        latch.release();
        let out = held.await.expect("join");
        assert!(!matches!(out, CommitOutcome::Committed(_)), "{out:?}");
        disk.power_loss();
        drop(s);

        let s = disk.open(cfg(&disk)).await;
        assert_all(&s, &acked).await;
        assert_eq!(value_len(&s, "offen").await, None);
        ack(&s, "danach", 32).await;
        acked.push(("danach".into(), 32));
        s.close().await.expect("close");
        let s = disk.open(cfg(&disk)).await;
        assert_all(&s, &acked).await;
    }
}

/// Absturz an jeder Stelle zwischen dem `fsync` der letzten Commits und dem fertigen
/// `MANIFEST`: Ob die neue Grenze schon gilt oder noch nicht, der Store öffnet vollständig.
#[tokio::test]
async fn crash_between_wal_sync_and_publication() {
    let ops = {
        let disk = Disk::new();
        let (s, _) = two_tables_and_a_wal(&disk).await;
        let start = disk.vfs.inner.op_count();
        assert!(s.maybe_compact().await.expect("compact"), "Vorbedingung");
        disk.vfs.inner.op_count() - start
    };
    assert!(ops > 3, "Vorbedingung: {ops} Operationen");
    for at in 0..=ops {
        for policy in [CrashPolicy::DropUnsynced, CrashPolicy::PartialNamespace] {
            let mut disk = Disk::new();
            let (s, acked) = two_tables_and_a_wal(&disk).await;
            let start = disk.vfs.inner.op_count();
            disk.vfs.inner.crash_after(start + at);
            let compacted = s.maybe_compact().await;
            let after = disk.vfs.inner.restart(policy.clone());
            disk.vfs.inner.crash_after(0);
            drop(s);
            disk.vfs.inner = after;
            let s = LsmStorage::open(cfg(&disk))
                .await
                .unwrap_or_else(|e| panic!("Op {at}, {policy:?}, {compacted:?}: {e}"));
            assert_all(&s, &acked).await;
            s.close().await.expect("close");
        }
    }
}

/// Absturz an jeder Stelle eines Flushes, der mehrere alte Segmente löscht. Welche davon noch
/// liegen, ist gleich: Alle liegen vor dem Schnitt.
#[tokio::test]
async fn crash_while_old_segments_are_removed() {
    // Jeder Commit belegt im WAL eine Seite, in der MemTable wenige Byte: So wechselt das
    // Segment mehrmals, bevor ein Flush die alten entfernt.
    let small = |disk: &Disk| LsmConfig {
        memtable_size_limit: 64 * 1024,
        ..cfg(disk)
    };
    let fill = |s: LsmStorage| async move {
        let acked = keys("s", 40, 32);
        for (k, l) in &acked {
            ack(&s, k, *l).await;
        }
        (s, acked)
    };
    let (ops, segments) = {
        let disk = Disk::new();
        let (s, _) = fill(disk.open(small(&disk)).await).await;
        let segments = disk.files(".wal").len();
        let start = disk.vfs.inner.op_count();
        s.flush().await.expect("flush");
        (disk.vfs.inner.op_count() - start, segments)
    };
    assert!(segments >= 3, "Vorbedingung: {segments} Segmente");
    let mut partial = 0;
    for at in 0..=ops {
        for policy in [CrashPolicy::DropUnsynced, CrashPolicy::PartialNamespace] {
            let mut disk = Disk::seeded(at);
            let (s, acked) = fill(disk.open(small(&disk)).await).await;
            // `crash_after` zählt ab dem Anlegen, nicht ab hier.
            let start = disk.vfs.inner.op_count();
            disk.vfs.inner.crash_after(start + at);
            let flushed = s.flush().await;
            let after = disk.vfs.inner.restart(policy.clone());
            disk.vfs.inner.crash_after(0);
            drop(s);
            disk.vfs.inner = after;
            partial += usize::from((1..segments).contains(&disk.files(".wal").len()));
            let s = LsmStorage::open(small(&disk))
                .await
                .unwrap_or_else(|e| panic!("Op {at}, {policy:?}, {flushed:?}: {e}"));
            assert_all(&s, &acked).await;
            ack(&s, "danach", 32).await;
            s.close().await.expect("close");
        }
    }
    assert!(partial > 0, "kein Absturz traf mitten in das Löschen");
}
