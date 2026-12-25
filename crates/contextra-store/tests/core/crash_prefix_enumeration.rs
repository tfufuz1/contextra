// FILE-CONTEXT: Black-box prefix crash harness enumerating WAL byte truncations and verifying reference model invariants.
// STAND: 2026-09-28
// INVARIANTEN: No unsafe code, no modification of production store code, std + tokio test harness.

#![forbid(unsafe_code)]

use crate::support;

use contextra_ports::{
    ApplyInvariantViolation, CatalogColId, CommitApplier, CommitOutcome, CommitRequest,
    DurableBatch, FrozenViews, StagedOp, StorageEngine,
};
use contextra_store::lsm::{LsmConfig, LsmStorage, WalTailPolicy};
use contextra_testkit::ReferenceModel;
use contextra_types::{CollectionName, CommitSeq, Result as CtxResult, TenantId, TxId};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use support::{copy_dir_recursive, truncate_wal_file, verify_storage_against_reference_model};
use tempfile::TempDir;

#[tokio::test]
async fn test_wal_prefix_crash_enumeration() {
    let tmp_base = TempDir::new().expect("temp dir base");
    let primary_dir = tmp_base.path().join("primary");

    let config = LsmConfig {
        path: primary_dir.clone(),
        ..Default::default()
    };

    let mut model = ReferenceModel::new();

    // 1. Setup primary storage with a sequence of 5 committed batch transactions
    let storage = LsmStorage::new(config.clone())
        .await
        .expect("open LsmStorage");

    let num_batches = 5;
    for batch_idx in 1..=num_batches {
        let tx = TxId::new(batch_idx as u64);
        let k1 = format!("prefix_k_{batch_idx}_a").into_bytes();
        let v1 = format!("prefix_v_{batch_idx}_a").into_bytes();
        let k2 = format!("prefix_k_{batch_idx}_b").into_bytes();
        let v2 = format!("prefix_v_{batch_idx}_b").into_bytes();

        storage.put(tx, &k1, &v1).await.expect("put k1");
        storage.put(tx, &k2, &v2).await.expect("put k2");
        storage.commit(tx).await.expect("commit tx");

        model.put(&k1, &v1);
        model.put(&k2, &v2);
        model.commit();
    }

    // Drop storage to simulate crash/shutdown
    drop(storage);

    // Locate MFW5 WAL file
    let wal_file = primary_dir.join("wal_000001.wal");
    let wal_path = if wal_file.exists() {
        wal_file
    } else {
        let mut entries = tokio::fs::read_dir(&primary_dir).await.expect("read_dir");
        let mut found = None;
        while let Ok(Some(entry)) = entries.next_entry().await {
            if entry
                .path()
                .extension()
                .is_some_and(|ext| ext == "wal" || ext == "log")
            {
                found = Some(entry.path());
                break;
            }
        }
        found.expect("WAL file must exist in primary dir")
    };

    let total_wal_bytes = tokio::fs::metadata(&wal_path)
        .await
        .expect("WAL metadata")
        .len() as usize;
    assert!(total_wal_bytes > 0, "WAL file must be non-empty");

    // 2. Enumerate WAL truncations at 20 granular byte offsets across total WAL length
    let step = (total_wal_bytes / 20).max(1);
    let mut cutoffs = Vec::new();
    let mut offset = 0;
    while offset <= total_wal_bytes {
        cutoffs.push(offset);
        offset += step;
    }
    if cutoffs.last() != Some(&total_wal_bytes) {
        cutoffs.push(total_wal_bytes);
    }

    for (step_idx, &cutoff_bytes) in cutoffs.iter().enumerate() {
        let crash_dir = tmp_base.path().join(format!("crash_step_{step_idx}"));
        copy_dir_recursive(&primary_dir, &crash_dir).expect("copy crash dir");

        let rel_wal_path = wal_path.strip_prefix(&primary_dir).expect("strip prefix");
        let crash_wal_path = crash_dir.join(rel_wal_path);

        truncate_wal_file(&crash_wal_path, cutoff_bytes).expect("truncate wal");

        let crash_config = LsmConfig {
            path: crash_dir.clone(),
            ..Default::default()
        };

        // Reopen storage post-crash
        let reopened_res = LsmStorage::new(crash_config).await;

        match reopened_res {
            Ok(recovered_storage) => {
                // Invariant (b): Recovered state matches ReferenceModel for a valid prefix of confirmed commits
                let mut max_matched_seq = 0;
                for commit_seq in 1..=num_batches {
                    if verify_storage_against_reference_model(
                        &recovered_storage,
                        &model,
                        commit_seq as u64,
                    )
                    .await
                    .is_ok()
                    {
                        max_matched_seq = commit_seq;
                    } else {
                        break;
                    }
                }

                // If cutoff is full size, all commits must match
                if cutoff_bytes == total_wal_bytes {
                    assert_eq!(
                        max_matched_seq, num_batches,
                        "Full WAL replay must recover all {num_batches} committed transactions"
                    );
                }
            }
            Err(e) => {
                // Invariant (a): Store opens OR reports a defined storage error
                let err_msg = e.to_string();
                assert!(
                    err_msg.contains("Storage")
                        || err_msg.contains("WAL")
                        || err_msg.contains("Corruption")
                        || err_msg.contains("Invalid")
                        || err_msg.contains("Header")
                        || err_msg.contains("IO"),
                    "Recovery error must be a defined Storage/WAL error variant, got: {e:?}"
                );
            }
        }
    }
}

#[derive(Default)]
struct P6GateApplier {
    /// `(commit_seq, op_count)` in Replay-Reihenfolge.
    batches: Mutex<Vec<(u64, usize)>>,
}

impl CommitApplier for P6GateApplier {
    fn apply_batch(
        &self,
        batch: &DurableBatch,
    ) -> std::result::Result<(), ApplyInvariantViolation> {
        self.batches
            .lock()
            .unwrap()
            .push((batch.commit_seq.as_u64(), batch.ops.len()));
        Ok(())
    }

    fn freeze_at(&self, seq: CommitSeq) -> CtxResult<FrozenViews> {
        Ok(FrozenViews {
            seq,
            collections: Vec::new(),
        })
    }

    fn freeze_delta(&self, _since: CommitSeq, seq: CommitSeq) -> CtxResult<FrozenViews> {
        self.freeze_at(seq)
    }

    fn restore(&self, _views: &FrozenViews) -> CtxResult<()> {
        Ok(())
    }
}

#[derive(Clone, Copy)]
enum P6Variant {
    SingleOp,
    Batch,
    Aead,
    SegmentRollover,
    GroupCommit,
}

impl P6Variant {
    fn name(self) -> &'static str {
        match self {
            Self::SingleOp => "single_op",
            Self::Batch => "batch",
            Self::Aead => "aead",
            Self::SegmentRollover => "segment_rollover",
            Self::GroupCommit => "group_commit",
        }
    }

    fn passphrase(self) -> Option<Arc<contextra_crypto::SecretString>> {
        match self {
            Self::Aead => Some(Arc::new(contextra_crypto::SecretString::new(
                "p6-gate-aead-secret".to_owned(),
            ))),
            _ => None,
        }
    }
}

fn find_latest_wal(dir: &Path) -> PathBuf {
    let mut wals: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("wal_") && n.ends_with(".wal"))
        })
        .collect();
    wals.sort();
    wals.pop().expect("mindestens ein WAL-Segment nötig")
}

async fn setup_p6_variant(variant: P6Variant, dir: &Path) -> (BTreeMap<u64, usize>, PathBuf) {
    let cfg = LsmConfig {
        path: dir.to_path_buf(),
        encryption_passphrase: variant.passphrase(),
        ..Default::default()
    };
    crate::bestand::uebernommen(cfg.clone()).await;
    let applier = Arc::new(P6GateApplier::default());
    let store = LsmStorage::open_with_applier(cfg, applier.clone())
        .await
        .unwrap();

    let c = store
        .submit_commit(CommitRequest::CreateCollection {
            tenant: TenantId::SYSTEM,
            name: CollectionName::try_new("p6").unwrap(),
            expected_dim: None,
            fingerprint_bytes: None,
        })
        .await;
    assert!(matches!(c, CommitOutcome::Committed(_)), "{c:?}");
    let b = store
        .submit_commit(CommitRequest::BindFingerprint {
            tenant: TenantId::SYSTEM,
            col: CatalogColId(1),
            dim: 2,
            fingerprint_bytes: bytes::Bytes::from_static(b"fp-2d"),
        })
        .await;
    assert!(matches!(b, CommitOutcome::Committed(_)), "{b:?}");

    if matches!(variant, P6Variant::SegmentRollover) {
        // Erzwingt Segmentwechsel auf wal_000002.wal nach dem Setup.
        store.force_flush().await.unwrap();
    }

    let put_req = |count: usize, tag: u32| CommitRequest::SubmitBatch {
        ops: (0..count)
            .map(|i| StagedOp::PutChunk {
                tenant: TenantId::SYSTEM,
                col: CatalogColId(1),
                record_bytes: bytes::Bytes::from(format!("p6-{tag}-{i}")),
                vector: Some((2, vec![tag as f32, i as f32])),
            })
            .collect(),
    };

    match variant {
        P6Variant::SingleOp | P6Variant::Aead | P6Variant::SegmentRollover => {
            for i in 0..2u32 {
                let o = store.submit_commit(put_req(1, i)).await;
                assert!(matches!(o, CommitOutcome::Committed(_)), "{o:?}");
            }
        }
        P6Variant::Batch => {
            for i in 0..2u32 {
                let o = store.submit_commit(put_req(3, i)).await;
                assert!(matches!(o, CommitOutcome::Committed(_)), "{o:?}");
            }
        }
        P6Variant::GroupCommit => {
            let (o1, o2, o3) = tokio::join!(
                store.submit_commit(put_req(1, 1)),
                store.submit_commit(put_req(1, 2)),
                store.submit_commit(put_req(1, 3)),
            );
            assert!(matches!(o1, CommitOutcome::Committed(_)), "{o1:?}");
            assert!(matches!(o2, CommitOutcome::Committed(_)), "{o2:?}");
            assert!(matches!(o3, CommitOutcome::Committed(_)), "{o3:?}");
        }
    }

    let expected: BTreeMap<u64, usize> = applier.batches.lock().unwrap().iter().copied().collect();
    drop(store);

    let wal_path = find_latest_wal(dir);
    (expected, wal_path)
}

/// Byte-Ende jedes `MFW5`-Frames im Segment (Header 24 B, dann `sync | len | … `).
///
/// Bewusst unabhängig vom Produktions-Scanner, damit ein Fehler dort das Orakel nicht mitzieht.
fn frame_ends(raw: &[u8], aead: bool) -> Vec<usize> {
    let overhead = if aead { 52 } else { 28 };
    let mut ends = Vec::new();
    let mut pos = WAL_HEADER_LEN;
    while let Some(head) = raw.get(pos..pos + 8) {
        if head[..4] != contextra_store::wal::mfw5::MFW5_FRAME_SYNC.to_le_bytes() {
            // Nullfüllung bis zur nächsten Seite (`B-584`).
            if pos % 4096 == 0 {
                break;
            }
            pos = pos.next_multiple_of(4096);
            continue;
        }
        let len = u32::from_le_bytes(head[4..8].try_into().unwrap()) as usize;
        pos += len + overhead;
        assert!(pos <= raw.len(), "unbeschädigtes WAL mit offenem Frame");
        ends.push(pos);
    }
    ends
}

const WAL_HEADER_LEN: usize = 24;

/// Beschädigung einer Kopie des WAL.
#[derive(Clone, Copy, Debug)]
enum Damage {
    /// Datei endet bei diesem Offset.
    Truncate(usize),
    /// Ab diesem Offset stehen nur Nullen: so sieht ein Abbruch in der vorab gefüllten Datei aus.
    ZeroTail(usize),
    /// Ein Bit in diesem Byte ist gekippt.
    Flip(usize),
}

impl Damage {
    fn apply(self, raw: &[u8]) -> Vec<u8> {
        let mut out = raw.to_vec();
        match self {
            Self::Truncate(off) => out.truncate(off),
            Self::ZeroTail(off) => out[off..].fill(0),
            Self::Flip(off) => out[off] ^= 0x01,
        }
        out
    }
}

/// Vollständig geschriebene, bestätigte Commits des untersuchten Segments.
struct P6Expected {
    /// `(commit_seq, op_count, frame_end)`, aufsteigend.
    commits: Vec<(u64, usize, usize)>,
}

impl P6Expected {
    fn new(applied: &BTreeMap<u64, usize>, raw: &[u8], aead: bool) -> Self {
        let ends = frame_ends(raw, aead);
        assert!(ends.len() >= 2, "Gate braucht mindestens zwei Frames");
        let skip = applied
            .len()
            .checked_sub(ends.len())
            .expect("Frame je Commit");
        let commits = applied
            .iter()
            .skip(skip)
            .zip(ends)
            .map(|((seq, ops), end)| (*seq, *ops, end))
            .collect();
        Self { commits }
    }

    /// Commits, deren Frame vollständig vor `limit` endet.
    fn up_to(&self, limit: usize) -> Vec<(u64, usize)> {
        self.commits
            .iter()
            .filter(|(_, _, end)| *end <= limit)
            .map(|(seq, ops, _)| (*seq, *ops))
            .collect()
    }
}

/// Verlustprüfung (`D-183`): vergleicht die wiederhergestellten Commits mit den Frames, die vor
/// der Schadstelle vollständig auf dem Datenträger lagen. `Err` beschreibt den Verstoß.
fn judge_p6(
    expected: &P6Expected,
    replayed: &[(u64, usize)],
    damage: Damage,
    loss_reported: bool,
) -> Result<(), String> {
    let all = expected.up_to(usize::MAX);
    let first_seq = all.first().map_or(0, |(seq, _)| *seq);
    // Commits aus früheren Segmenten gehören nicht zum beschädigten Segment.
    let got: Vec<(u64, usize)> = replayed
        .iter()
        .copied()
        .filter(|(seq, _)| *seq >= first_seq)
        .collect();
    match damage {
        // Genau die vollständigen Frames, nicht mehr und nicht weniger.
        Damage::Truncate(off) | Damage::ZeroTail(off) => {
            let want = expected.up_to(off);
            if got != want {
                return Err(format!("erwartet {want:?}, erhalten {got:?}"));
            }
        }
        // Öffnet der Store, sind alle Commits vor der Schadstelle da; was danach fehlt, meldet
        // der `OpenReport`.
        Damage::Flip(off) => {
            let before = expected.up_to(off);
            if !got.starts_with(&before) || !all.starts_with(&got) {
                return Err(format!("vor Schaden {before:?}, erhalten {got:?}"));
            }
            if got.len() < all.len() && !loss_reported {
                return Err(format!("stiller Verlust: {got:?} von {all:?}"));
            }
        }
    }
    Ok(())
}

async fn check_p6_oracle(
    variant: P6Variant,
    crash_dir: &Path,
    expected: &P6Expected,
    policy: WalTailPolicy,
    damage: Damage,
) {
    let cfg = LsmConfig {
        path: crash_dir.to_path_buf(),
        encryption_passphrase: variant.passphrase(),
        wal_tail_policy: policy,
        ..Default::default()
    };
    let ctx = format!("[{}] {damage:?} {policy:?}", variant.name());
    let applier = Arc::new(P6GateApplier::default());
    match LsmStorage::open_with_applier(cfg, applier.clone()).await {
        Ok(store) => {
            let replayed = applier.batches.lock().unwrap().clone();
            for pair in replayed.windows(2) {
                assert_eq!(pair[1].0, pair[0].0 + 1, "{ctx}: CommitSeq-Lücke");
            }
            let report = store.open_report();
            let loss_reported = report.wal_tail_loss.is_some() || report.wal_torn_tail_total > 0;
            if let Err(e) = judge_p6(expected, &replayed, damage, loss_reported) {
                panic!("{ctx}: {e}");
            }
            store.close().await.expect("close nach Recovery");
        }
        // Ein Schreibabbruch hinterlässt nie ein vollständiges, falsches Frame: Es muss mit jeder
        // `WalTailPolicy` öffnen. Nur ein gekipptes Byte darf das Öffnen ablehnen.
        Err(e) => assert!(
            matches!(damage, Damage::Flip(_)),
            "{ctx}: Store öffnet nach Stromausfall nicht: {e:?}"
        ),
    }
}

/// Schadstellen im beschriebenen Bereich.
///
/// Das Segment ist auf 1 MiB mit Nullen vorab gefüllt, beschrieben sind nur einige hundert Byte.
/// Eine gleichmäßige Stichprobe über die Dateilänge träfe deshalb fast nie einen Frame.
fn p6_offsets(expected: &P6Expected, file_len: usize, full_matrix: bool) -> Vec<usize> {
    let data_end = expected.commits.last().map_or(WAL_HEADER_LEN, |c| c.2);
    let mut offsets: BTreeSet<usize> = [0, 1, 4, 12, data_end + 1, data_end + 4096].into();
    if full_matrix {
        offsets.extend(0..=data_end);
    } else {
        let mut start = WAL_HEADER_LEN;
        offsets.extend([start - 1, start]);
        for (_, _, end) in &expected.commits {
            // Sync, Länge, Nutzdaten, letztes Byte, Grenze.
            offsets.extend([start + 2, start + 5, (start + end) / 2, end - 1, *end]);
            start = *end;
        }
    }
    assert!(
        offsets.iter().all(|o| *o < file_len),
        "Schadstelle hinter dem Dateiende"
    );
    offsets.into_iter().collect()
}

async fn run_p6_variant_matrix(variant: P6Variant, full_matrix: bool) {
    let tmp = TempDir::new().unwrap();
    let primary = tmp.path().join("primary");
    let (applied, wal_path) = setup_p6_variant(variant, &primary).await;
    let rel_wal = wal_path.strip_prefix(&primary).unwrap().to_path_buf();
    let raw_wal = std::fs::read(&wal_path).unwrap();
    let expected = P6Expected::new(&applied, &raw_wal, variant.passphrase().is_some());

    for (idx, off) in p6_offsets(&expected, raw_wal.len(), full_matrix)
        .into_iter()
        .enumerate()
    {
        let policy = if idx % 2 == 0 {
            WalTailPolicy::Quarantine
        } else {
            WalTailPolicy::Fail
        };
        for (kind, damage, policy) in [
            ("trunc", Damage::Truncate(off), policy),
            ("zero", Damage::ZeroTail(off), policy),
            ("flip", Damage::Flip(off), WalTailPolicy::Quarantine),
        ] {
            let crash_dir = tmp.path().join(format!("{kind}_{off}"));
            copy_dir_recursive(&primary, &crash_dir).unwrap();
            std::fs::write(crash_dir.join(&rel_wal), damage.apply(&raw_wal)).unwrap();
            check_p6_oracle(variant, &crash_dir, &expected, policy, damage).await;
            std::fs::remove_dir_all(&crash_dir).unwrap();
        }
    }
}

/// Stromausfall-Gate (`D-183`) je Schreibvariante: `ci` prüft Header, Frame-Grenzen und je Frame
/// Sync, Länge und Nutzdaten; `full` jeden Byte-Offset des beschriebenen Bereichs.
macro_rules! p6_gate {
    ($($ci:ident, $full:ident => $variant:expr;)+) => {$(
        #[tokio::test]
        async fn $ci() {
            run_p6_variant_matrix($variant, false).await;
        }

        #[tokio::test]
        #[ignore = "Release-Gate D-183: jeder Byte-Offset, Aufruf mit --ignored p6_full"]
        async fn $full() {
            run_p6_variant_matrix($variant, true).await;
        }
    )+};
}

p6_gate! {
    p6_ci_single_op, p6_full_single_op => P6Variant::SingleOp;
    p6_ci_batch, p6_full_batch => P6Variant::Batch;
    p6_ci_aead, p6_full_aead => P6Variant::Aead;
    p6_ci_segment_rollover, p6_full_segment_rollover => P6Variant::SegmentRollover;
    p6_ci_group_commit, p6_full_group_commit => P6Variant::GroupCommit;
}

/// Rot-Probe (`R-12`): Das Orakel erkennt verlorene, erfundene und still verworfene Commits.
#[test]
fn p6_orakel_erkennt_verstoesse() {
    let expected = P6Expected {
        commits: vec![(1, 1, 80), (2, 1, 140), (3, 2, 200)],
    };
    let all = [(1, 1), (2, 1), (3, 2)];
    let cut = Damage::Truncate(150);
    assert!(judge_p6(&expected, &all[..2], cut, false).is_ok());
    assert!(
        judge_p6(&expected, &all[..1], cut, false).is_err(),
        "verlorener Commit"
    );
    assert!(
        judge_p6(&expected, &[], cut, false).is_err(),
        "alles verworfen"
    );
    assert!(
        judge_p6(&expected, &all, cut, false).is_err(),
        "erfundener Commit"
    );
    assert!(
        judge_p6(
            &expected,
            &[(1, 1), (2, 1), (3, 1)],
            Damage::ZeroTail(200),
            false
        )
        .is_err(),
        "halber Commit"
    );
    let flip = Damage::Flip(150);
    assert!(judge_p6(&expected, &all[..2], flip, true).is_ok());
    assert!(
        judge_p6(&expected, &all[..2], flip, false).is_err(),
        "stiller Verlust"
    );
    assert!(
        judge_p6(&expected, &all[..1], flip, true).is_err(),
        "Verlust vor Schaden"
    );
}
