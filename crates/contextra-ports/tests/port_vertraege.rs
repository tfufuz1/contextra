//! Vertragstests für `B-23` (Vfs-Weiterleitung, Noop-Applier) und `B-19` (`KeyScope`).

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use contextra_ports::erasure::{KeyPattern, KeyScope, Verdict};
use contextra_ports::{
    CommitApplier, CommitSeq, ContextraError, DurableBatch, FrozenViews, NoopCommitApplier, Result,
    Vfs, VfsFile, VfsOpenOptions,
};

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
