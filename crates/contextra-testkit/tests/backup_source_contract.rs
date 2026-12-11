//! Konformanztests für den Port `BackupSource` mit einer Attrappe.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use contextra_ports::backup::{BackupFile, BackupLease, BackupSet, BackupSource};
use contextra_ports::{CommitSeq, Result};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// Attrappe: zählt offene Leases in `held`.
struct FakeSource {
    held: Arc<AtomicUsize>,
}

/// Guard, dessen Drop die Lease freigibt.
struct FakeGuard {
    held: Arc<AtomicUsize>,
}

impl Drop for FakeGuard {
    fn drop(&mut self) {
        self.held.fetch_sub(1, Ordering::SeqCst);
    }
}

impl BackupSource for FakeSource {
    fn begin_backup(&self) -> Result<BackupSet> {
        self.held.fetch_add(1, Ordering::SeqCst);
        Ok(BackupSet {
            seq: CommitSeq::from_wire(42),
            store_format: 7,
            files: vec![
                BackupFile {
                    path: PathBuf::from("wal/000001.log"),
                    len: 128,
                },
                BackupFile {
                    path: PathBuf::from("sst/000002.sst"),
                    len: 4096,
                },
            ],
            lease: BackupLease::new(FakeGuard {
                held: Arc::clone(&self.held),
            }),
        })
    }
}

fn fake() -> (FakeSource, Arc<AtomicUsize>) {
    let held = Arc::new(AtomicUsize::new(0));
    (
        FakeSource {
            held: Arc::clone(&held),
        },
        held,
    )
}

#[test]
fn backup_source_lease_haelt_bis_drop() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let (src, held) = fake();
    let set = src.begin_backup()?;
    assert_eq!(held.load(Ordering::SeqCst), 1);
    drop(set);
    assert_eq!(held.load(Ordering::SeqCst), 0);
    Ok(())
}

#[test]
fn backup_source_liefert_relative_pfade_und_seq(
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let (src, _held) = fake();
    let set = src.begin_backup()?;
    assert_eq!(set.seq, CommitSeq::from_wire(42));
    assert_eq!(set.store_format, 7);
    assert_eq!(set.files.len(), 2);
    for f in &set.files {
        assert!(f.path.is_relative(), "Pfad nicht relativ: {:?}", f.path);
    }
    assert_eq!(set.files[0].len, 128);
    assert_eq!(set.files[1].len, 4096);
    Ok(())
}

#[test]
fn backup_source_dyn_und_arc() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let (src, held) = fake();
    let dyn_ref: &dyn BackupSource = &src;
    let set = dyn_ref.begin_backup()?;
    assert_eq!(held.load(Ordering::SeqCst), 1);
    drop(set);

    let arc = Arc::new(src);
    let set = arc.begin_backup()?;
    assert_eq!(held.load(Ordering::SeqCst), 1);
    drop(set);
    assert_eq!(held.load(Ordering::SeqCst), 0);
    Ok(())
}
