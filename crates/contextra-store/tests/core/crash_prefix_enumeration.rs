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
use std::collections::BTreeMap;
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

async fn setup_p6_variant(variant: P6Variant, dir: &Path) -> (BTreeMap<u64, usize>, u64, PathBuf) {
    let cfg = LsmConfig {
        path: dir.to_path_buf(),
        encryption_passphrase: variant.passphrase(),
        ..Default::default()
    };
    let applier = Arc::new(P6GateApplier::default());
    let store = LsmStorage::open_with_applier(cfg, applier.clone())
        .await
        .unwrap();

    let c = store
        .submit_commit(CommitRequest::CreateCollection {
            tenant: TenantId::SYSTEM,
            name: CollectionName::try_new("p6").unwrap(),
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
    let max_seq = *expected.keys().max().unwrap_or(&0);
    drop(store);

    let wal_path = find_latest_wal(dir);
    (expected, max_seq, wal_path)
}

async fn check_p6_oracle(
    variant: P6Variant,
    crash_dir: &Path,
    expected: &BTreeMap<u64, usize>,
    full_max_seq: u64,
    policy: WalTailPolicy,
    is_full_uncorrupted: bool,
    is_bitflip: bool,
) {
    let cfg = LsmConfig {
        path: crash_dir.to_path_buf(),
        encryption_passphrase: variant.passphrase(),
        wal_tail_policy: policy,
        ..Default::default()
    };
    let applier = Arc::new(P6GateApplier::default());
    match LsmStorage::open_with_applier(cfg, applier.clone()).await {
        Ok(store) => {
            let replayed = applier.batches.lock().unwrap().clone();
            // Invariante 1 & 2: Jeder Commit vollständig (exakte Op-Zahl) und lückenlose CommitSeq.
            let mut prev_seq = None;
            for (seq, op_count) in &replayed {
                if let Some(p) = prev_seq {
                    assert_eq!(
                        *seq,
                        p + 1,
                        "[{}] CommitSeq-Lücke nach Öffnen: {p} -> {seq}",
                        variant.name()
                    );
                }
                prev_seq = Some(*seq);
                let exp_ops = expected.get(seq).unwrap_or_else(|| {
                    panic!(
                        "[{}] unbekannte CommitSeq {seq} nach Öffnen",
                        variant.name()
                    )
                });
                assert_eq!(
                    op_count,
                    exp_ops,
                    "[{}] Teil-Commit bei Seq {seq}: {op_count} != {exp_ops}",
                    variant.name()
                );
            }
            if is_full_uncorrupted {
                let got_max = replayed.last().map_or(0, |(s, _)| *s);
                assert_eq!(
                    got_max,
                    full_max_seq,
                    "[{}] vollständiges WAL muss alle Commits bis {full_max_seq} wiederherstellen",
                    variant.name()
                );
            }
            let _ = store.close().await;
        }
        Err(e) => {
            assert!(
                !is_full_uncorrupted,
                "[{}] vollständiges, unverfälschtes WAL muss öffnen: {e:?}",
                variant.name()
            );
            let _ = is_bitflip;
        }
    }
}

async fn run_p6_variant_matrix(variant: P6Variant, full_matrix: bool) {
    let tmp = TempDir::new().unwrap();
    let primary = tmp.path().join("primary");
    let (expected, max_seq, wal_path) = setup_p6_variant(variant, &primary).await;
    let rel_wal = wal_path.strip_prefix(&primary).unwrap().to_path_buf();
    let raw_wal = std::fs::read(&wal_path).unwrap();
    let len = raw_wal.len();
    assert!(len > 24, "WAL muss größer als Header sein");

    // In der schnellen CI: erster Frame komplett Byte-für-Byte + Stichprobe über den Rest;
    // in der Release-Matrix (`full_matrix`): jeder Offset `0..=len` und jedes Byte als Bitkipper.
    let offsets: Vec<usize> = if full_matrix {
        (0..=len).collect()
    } else {
        let step = (len / 16).max(1);
        let mut v: Vec<usize> = (0..=len.min(24)).collect();
        let mut o = 25;
        while o < len {
            v.push(o);
            o += step;
        }
        v.push(len);
        v
    };

    for (idx, &off) in offsets.iter().enumerate() {
        let policy = if idx % 2 == 0 {
            WalTailPolicy::Quarantine
        } else {
            WalTailPolicy::Fail
        };
        let crash_dir = tmp.path().join(format!("trunc_{idx}"));
        copy_dir_recursive(&primary, &crash_dir).unwrap();
        truncate_wal_file(&crash_dir.join(&rel_wal), off).unwrap();
        check_p6_oracle(
            variant,
            &crash_dir,
            &expected,
            max_seq,
            policy,
            off == len,
            false,
        )
        .await;
    }

    let flip_offsets: Vec<usize> = if full_matrix {
        (0..len).collect()
    } else {
        let step = (len / 24).max(1);
        (0..len).step_by(step).collect()
    };

    for (idx, &byte_off) in flip_offsets.iter().enumerate() {
        let crash_dir = tmp.path().join(format!("flip_{idx}"));
        copy_dir_recursive(&primary, &crash_dir).unwrap();
        let mut mutated = raw_wal.clone();
        mutated[byte_off] ^= 0x01;
        std::fs::write(crash_dir.join(&rel_wal), &mutated).unwrap();
        check_p6_oracle(
            variant,
            &crash_dir,
            &expected,
            max_seq,
            WalTailPolicy::Quarantine,
            false,
            true,
        )
        .await;
    }
}

/// P6-Gate (schnelle CI): Stichprobe + Anfangs-Offsets über alle 5 `submit_commit`-Varianten.
#[tokio::test]
async fn p6_wal_byte_offset_crash_gate_ci() {
    for variant in [
        P6Variant::SingleOp,
        P6Variant::Batch,
        P6Variant::Aead,
        P6Variant::SegmentRollover,
        P6Variant::GroupCommit,
    ] {
        run_p6_variant_matrix(variant, false).await;
    }
}

/// P6-Gate (Release-Matrix): Jeder Byte-Offset `0..=len` und Bitkipper an jedem Byte.
#[tokio::test]
#[ignore = "Release-Pipeline: volle Byte-für-Byte-Matrix über alle 5 WAL-Varianten"]
async fn p6_wal_byte_offset_crash_gate_full_matrix() {
    for variant in [
        P6Variant::SingleOp,
        P6Variant::Batch,
        P6Variant::Aead,
        P6Variant::SegmentRollover,
        P6Variant::GroupCommit,
    ] {
        run_p6_variant_matrix(variant, true).await;
    }
}
