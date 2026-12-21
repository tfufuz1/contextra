//! # Deterministische Nebenläufigkeits- & Absturzsimulation (S-07)
//!
//! Fährt unter `tokio::test(flavor = "current_thread", start_paused = true)` mit
//! [`CrashVfs`] und [`SimClock`] geseedete Verschränkungen aus `commit`, `flush`,
//! `merge_pass`, `compact` und simulierten Stromausfällen (`DropUnsynced`, `TornTail`,
//! `PartialNamespace`) inkl. anschließendem Reopen.
//!
//! Nach jedem Schritt und nach jedem Reopen gelten:
//! 1. `INV-MANIFEST-FILES`: `FileLedger::violation_count() == 0`.
//! 2. Jede quittierte `(key, value)`-Schreiboperation aus dem `AckLog` ist exakt lesbar.
//! 3. `visible_seq >= max_acked_seq`.

use crate::io_seam::{StoreEnv, StoreIo};
use crate::lsm::{LsmConfig, LsmStorage};
use bytes::Bytes;
use contextra_ports::{CommitOutcome, CommitRequest, StagedOp, Vfs};
use contextra_testkit::crash_vfs::{CrashPolicy, CrashSeed, CrashVfs};
use contextra_testkit::sim_clock::SimClock;
use contextra_types::TxId;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

struct SplitMix64(u64);

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self(seed.wrapping_add(0x9E37_79B9_7F4A_7C15))
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn range(&mut self, upper: u64) -> u64 {
        self.next_u64() % upper
    }
}

fn sim_cfg(vfs: &CrashVfs, dir: &Path) -> LsmConfig {
    LsmConfig {
        path: dir.to_path_buf(),
        env: StoreEnv::with_io(StoreIo::new(Arc::new(vfs.clone()))),
        memtable_size_limit: 4 * 1024,
        ..LsmConfig::default()
    }
}

async fn run_single_seed(seed: u64) {
    let mut rng = SplitMix64::new(seed);
    let clock: Arc<SimClock> = Arc::new(SimClock::new(1_700_000_000_000_000_000, seed));
    let clock_dyn: Arc<dyn contextra_ports::Clock> = clock.clone();
    let mut vfs = CrashVfs::new(CrashSeed(seed));
    let real = tempfile::tempdir().unwrap();
    let data_dir = real.path().to_path_buf();
    vfs.create_dir_all(&data_dir).unwrap();
    vfs.sync_dir(Path::new("/")).unwrap();

    let mut acked: BTreeMap<Vec<u8>, Vec<u8>> = BTreeMap::new();
    let mut max_acked_seq = 0u64;

    let mut store = LsmStorage::open(sim_cfg(&vfs, &data_dir))
        .await
        .expect("initial open")
        .with_clock(Arc::clone(&clock_dyn));

    let steps = 12 + rng.range(10);
    for step in 0..steps {
        clock.advance(std::time::Duration::from_millis(5 + rng.range(25)));
        match rng.range(10) {
            0..=5 => {
                // Commit eines zufälligen Schlüssels.
                let k = format!("s{seed}-k{:02}", rng.range(12)).into_bytes();
                let v = format!("v-{seed}-{step}-{}", rng.next_u64()).into_bytes();
                let out = store
                    .submit_commit(CommitRequest::SubmitBatch {
                        ops: vec![StagedOp::KvPut {
                            key: Bytes::from(k.clone()),
                            value: Bytes::from(v.clone()),
                        }],
                    })
                    .await;
                if let CommitOutcome::Committed(receipt) = out {
                    max_acked_seq = max_acked_seq.max(receipt.seq.as_u64());
                    acked.insert(k, v);
                }
            }
            6 => {
                let _ = store.force_flush().await;
            }
            7 => {
                let _ = store.force_segment_merge().await;
            }
            8 => {
                let _ = store.maybe_compact_for_test().await;
            }
            _ => {
                // Simulierter harter Stromausfall + Reopen + Invariantenprüfung.
                if let Some(ledger) = store.flush_ctx.deps.io.file_ledger() {
                    assert_eq!(ledger.violation_count(), 0, "seed={seed} step={step}");
                }
                drop(store);
                let policy = match rng.range(3) {
                    0 => CrashPolicy::DropUnsynced,
                    1 => CrashPolicy::TornTail { sector: 512 },
                    _ => CrashPolicy::PartialNamespace,
                };
                vfs = vfs.restart(policy);
                store = LsmStorage::open(sim_cfg(&vfs, &data_dir))
                    .await
                    .unwrap_or_else(|e| panic!("seed={seed} step={step} reopen failed: {e}"))
                    .with_clock(Arc::clone(&clock_dyn));
                assert!(
                    store.last_applied_seq() >= max_acked_seq,
                    "seed={seed} step={step}: last_applied_seq {} < max_acked_seq {}",
                    store.last_applied_seq(),
                    max_acked_seq
                );
                for (k, expected_v) in &acked {
                    let got = store
                        .get_tracked(TxId::new(0), k)
                        .await
                        .expect("get after crash");
                    assert_eq!(
                        got.as_deref(),
                        Some(expected_v.as_slice()),
                        "seed={seed} step={step}: quittierter Schlüssel verloren oder verfälscht"
                    );
                }
                if let Some(ledger) = store.flush_ctx.deps.io.file_ledger() {
                    assert_eq!(ledger.violation_count(), 0, "seed={seed} step={step}");
                }
            }
        }
    }

    if let Some(ledger) = store.flush_ctx.deps.io.file_ledger() {
        assert_eq!(ledger.violation_count(), 0, "seed={seed} final");
    }
    store.close().await.expect("final close");

    // Abschließendes Reopen nach sauberem Close.
    let reopened = LsmStorage::open(sim_cfg(&vfs, &data_dir))
        .await
        .unwrap_or_else(|e| panic!("seed={seed} final reopen failed: {e}"))
        .with_clock(clock_dyn);
    assert!(reopened.last_applied_seq() >= max_acked_seq);
    for (k, expected_v) in &acked {
        let got = reopened
            .get_tracked(TxId::new(0), k)
            .await
            .expect("final get");
        assert_eq!(got.as_deref(), Some(expected_v.as_slice()));
    }
    reopened.close().await.expect("final close 2");
}

#[cfg_attr(miri, ignore = "requires tokio current_thread sim")]
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn s07_deterministic_sim_50_seeds_crash_reopen_invariants() {
    for seed in 1..=50u64 {
        run_single_seed(seed).await;
    }
}

#[cfg_attr(miri, ignore = "requires tokio current_thread sim")]
#[ignore = "nightly 10k seeds (S-07)"]
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn s07_deterministic_sim_10k_seeds_nightly() {
    for seed in 1..=10_000u64 {
        run_single_seed(seed).await;
    }
}

/// S-07 Positivkontrolle (`R-12`): Ein absichtlich eingebauter Defekt (`remove_file` auf
/// eine im Manifest referenzierte SSTable) wird auf Seed 1 (<= 100 Seeds) sofort gefunden.
#[cfg_attr(miri, ignore = "requires tokio current_thread sim")]
#[tokio::test(flavor = "current_thread", start_paused = true)]
#[should_panic(expected = "INV-MANIFEST-FILES")]
async fn s07_deterministic_sim_positive_control_catches_injected_bug() {
    let clock: Arc<dyn contextra_ports::Clock> =
        Arc::new(SimClock::new(1_700_000_000_000_000_000, 1));
    let vfs = CrashVfs::new(CrashSeed(1));
    let real = tempfile::tempdir().unwrap();
    let data_dir = real.path().to_path_buf();
    vfs.create_dir_all(&data_dir).unwrap();
    vfs.sync_dir(Path::new("/")).unwrap();

    let store = LsmStorage::open(sim_cfg(&vfs, &data_dir))
        .await
        .unwrap()
        .with_clock(clock);
    let out = store
        .submit_commit(CommitRequest::SubmitBatch {
            ops: vec![StagedOp::KvPut {
                key: Bytes::from_static(b"k1"),
                value: Bytes::from_static(b"v1"),
            }],
        })
        .await;
    assert!(matches!(out, CommitOutcome::Committed(_)));
    store.force_flush().await.unwrap();

    let snap = store.flush_ctx.deps.manifest.state_snapshot().await;
    let live_sst = snap
        .live()
        .keys()
        .next()
        .expect("mindestens eine live SSTable")
        .to_path_buf();
    // Absichtlicher Fehler: Unlink einer live SSTable vor Manifest-Update.
    let _ = store
        .flush_ctx
        .deps
        .io
        .remove_file(&data_dir.join(live_sst))
        .await;
}
