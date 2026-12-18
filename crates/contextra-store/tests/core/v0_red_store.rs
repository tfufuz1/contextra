//! `V0` Rot-Tests für `contextra-store` (SPEC §11 `V0`, `PLAN.md` Schritt 1).
//!
//! Diese Tests dokumentieren die noch offenen Lücken am Übergangsstand vor `V3E`/`F1.2`/`V4`:
//! - `T-13` (`D-69`): Neustart-Äquivalenz nach abruptem Abbruch für `CommitApplier`-Sichten.
//! - `T-SCAN-1` (`D-102`): Blinde Prüfroutine im Lösch-Scanner darf keinen gültigen
//!   Löschnachweis erzeugen; echte Positivkontrolle gegen Platten-Kanarie folgt in `F1.2` (Schritt 7).
//!
//! Die übrigen `V0`-Tests liegen bereits in:
//! - `T-OUT-1`: `tests/fault/t_out_1_flusher_drop.rs`
//! - `T-APPLY-1`: `tests/fault/t_apply_1_replay_over_budget.rs`
//! - `A7` (Zeugenprotokoll Kill-Test): `tests/core/crash_kill_durability.rs`
//! - `T-1`, `T-3`, `T-7a`, `T-REUSE-1`: `crates/contextra-engine/tests/v0_red_hypotheses.rs`
//! - `T-RMW-1`: `crates/contextra/tests/v0_defect_classes.rs`
//! - `T-QUAR-1`: `crates/contextra/tests/deletion_e2e.rs`

use contextra_ports::scanner::{LayerScanner, ScanSession, ScanTechnique, WitnessLayer};
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::{CommitSeq, ContextraError, Result};
use tempfile::tempdir;

/// `T-13` (`D-69`, `V4` Schritt 10): Neustart-Äquivalenz nach abruptem Abbruch.
///
/// Nach `submit_commit` + abruptem `drop` (ohne `close()`) liefert `LsmStorage::open_with_applier`
/// über das WAL-Replay exakt denselben Sichtzustand (`applied_slots`) wie vor dem Abbruch.
#[tokio::test]
async fn t_13_restart_equivalence_after_abrupt_drop() {
    use bytes::Bytes;
    use contextra_ports::{
        ApplyInvariantViolation, CatalogColId, CommitApplier, CommitOutcome, CommitRequest,
        DurableBatch, FrozenViews, StagedOp, WalOp,
    };
    use contextra_types::{ChunkSlot, CollectionName, TenantId};
    use std::sync::{Arc, Mutex};

    #[derive(Default)]
    struct SlotLog(Mutex<Vec<ChunkSlot>>);
    impl CommitApplier for SlotLog {
        fn apply_batch(
            &self,
            batch: &DurableBatch,
        ) -> std::result::Result<(), ApplyInvariantViolation> {
            let mut g = self.0.lock().expect("lock");
            for op in &batch.ops {
                if let WalOp::PutRecord { slot, .. } = op {
                    g.push(*slot);
                }
            }
            Ok(())
        }
        fn restore(&self, _views: &contextra_ports::FrozenViews) -> contextra_types::Result<()> {
            // Testapplier ohne Segmentstand: Restore bewusst ohne Wirkung.
            Ok(())
        }

        fn freeze_at(&self, seq: CommitSeq) -> Result<FrozenViews> {
            Ok(FrozenViews {
                seq,
                collections: Vec::new(),
            })
        }
    }

    let dir = tempdir().expect("tempdir");
    let config = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };

    let before_slots;
    {
        let log = Arc::new(SlotLog::default());
        let storage = LsmStorage::open_with_applier(config.clone(), log.clone())
            .await
            .expect("open");
        let name = CollectionName::try_new("t13_docs").expect("name");
        let c = storage
            .submit_commit(CommitRequest::CreateCollection {
                tenant: TenantId::SYSTEM,
                name,
                expected_dim: None,
                fingerprint_bytes: None,
            })
            .await;
        assert!(matches!(c, CommitOutcome::Committed(_)), "{c:?}");
        for i in 0..3u32 {
            let o = storage
                .submit_commit(CommitRequest::SubmitBatch {
                    ops: vec![StagedOp::PutChunk {
                        tenant: TenantId::SYSTEM,
                        col: CatalogColId(1),
                        record_bytes: Bytes::from(format!("t13-chunk-{i}")),
                        vector: None,
                    }],
                })
                .await;
            assert!(matches!(o, CommitOutcome::Committed(_)), "{o:?}");
        }
        before_slots = log.0.lock().expect("lock").clone();
        assert_eq!(before_slots, vec![ChunkSlot(0), ChunkSlot(1), ChunkSlot(2)]);
        // Abrupter Abbruch ohne close():
        drop(storage);
    }

    let after_log = Arc::new(SlotLog::default());
    let reopened = LsmStorage::open_with_applier(config, after_log.clone())
        .await
        .expect("reopen");
    let after_slots = after_log.0.lock().expect("lock").clone();
    assert_eq!(
        after_slots, before_slots,
        "T-13: Neustart nach abruptem Drop muss exakt dieselben Slots wiederherstellen"
    );
    reopened.close().await.expect("close");
}

/// Schritt 10 (`V4`, `D-69`): Verschmolzener Flush (`FlushBarrier`) + Kaltstart ohne Neuaufbau.
///
/// Nach `force_flush()` + `close()` öffnet `LsmStorage::open_with_applier` im Kaltstart mit
/// O(1)-Katalog- und Zeitindex-Wiederherstellung aus den `FusedFlushArtifacts` ohne WAL-Replay
/// der geflushten Commits; der nächste Commit setzt die `ChunkSlot`-Vergabe lückenlos fort.
#[tokio::test]
async fn restart_without_rebuild() {
    use bytes::Bytes;
    use contextra_ports::{
        CatalogColId, CommitOutcome, CommitRequest, NoopCommitApplier, StagedOp,
    };
    use contextra_types::{ChunkSlot, CollectionName, TenantId};
    use std::sync::Arc;

    let dir = tempdir().expect("tempdir");
    let config = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };

    {
        let storage = LsmStorage::open_with_applier(config.clone(), Arc::new(NoopCommitApplier))
            .await
            .expect("open");
        let name = CollectionName::try_new("v4_coldstart").expect("name");
        let c = storage
            .submit_commit(CommitRequest::CreateCollection {
                tenant: TenantId::SYSTEM,
                name,
                expected_dim: None,
                fingerprint_bytes: None,
            })
            .await;
        assert!(matches!(c, CommitOutcome::Committed(_)), "{c:?}");
        let o = storage
            .submit_commit(CommitRequest::SubmitBatch {
                ops: vec![
                    StagedOp::PutChunk {
                        tenant: TenantId::SYSTEM,
                        col: CatalogColId(1),
                        record_bytes: Bytes::from_static(b"v4-a"),
                        vector: None,
                    },
                    StagedOp::PutChunk {
                        tenant: TenantId::SYSTEM,
                        col: CatalogColId(1),
                        record_bytes: Bytes::from_static(b"v4-b"),
                        vector: None,
                    },
                ],
            })
            .await;
        assert!(matches!(o, CommitOutcome::Committed(_)), "{o:?}");
        storage.force_flush().await.expect("force_flush");
        storage.close().await.expect("close");
    }

    let reopened = LsmStorage::open_with_applier(config, Arc::new(NoopCommitApplier))
        .await
        .expect("reopen");
    let artifacts = reopened.latest_fused_artifacts().await;
    assert!(
        artifacts.actor_state_file.is_some(),
        "V4: actor_state_file muss für O(1)-Kaltstart im Manifest stehen"
    );
    assert!(
        artifacts.time_index_file.is_some(),
        "V4: time_index_file muss für O(1)-Kaltstart im Manifest stehen"
    );
    // Folge-Commit muss direkt bei ChunkSlot(2) fortsetzen (Katalog ohne SST-Scan geladen):
    let next = reopened
        .submit_commit(CommitRequest::SubmitBatch {
            ops: vec![StagedOp::PutChunk {
                tenant: TenantId::SYSTEM,
                col: CatalogColId(1),
                record_bytes: Bytes::from_static(b"v4-c"),
                vector: None,
            }],
        })
        .await;
    let CommitOutcome::Committed(receipt) = next else {
        panic!("V4: Folge-Commit nach Kaltstart fehlgeschlagen: {next:?}");
    };
    assert_eq!(receipt.slots, vec![ChunkSlot(2)]);
    reopened.close().await.expect("close reopened");
}

/// `T-SCAN-1` (`D-102`, `F1.2` Schritt 7): Scanner-Rot-Probe mit Positivkontrolle.
///
/// Eine blinde Prüfroutine (`control_matches == 0` in `ScanSession`) darf keinen gültigen
/// `LayerWitness` erzeugen (`INV-WITNESS-MINT-1`). Die vollständige 3-Schichten-Prüfung
/// gegen `KernelStoreScanner` liegt zusätzlich in `erasure::purge_lsm::ka01_tests::blind_store_scanner_never_mints_witness`.
#[test]
fn t_scan_1_blind_scanner_must_not_mint_valid_witness() {
    use contextra_ports::erasure::{
        EraseTarget, KeyPattern, KeyScope, ResolvedScope, TargetKind, Verdict,
    };
    use contextra_ports::{ErasureId, RequestContext};
    use contextra_types::{TenantId, TxId};

    struct ProbeScanner {
        blind: bool,
    }
    impl LayerScanner for ProbeScanner {
        fn layer(&self) -> WitnessLayer {
            WitnessLayer::SsTableAllLevels
        }
        fn scan_units(
            &self,
            session: &mut ScanSession,
            _ctx: &RequestContext,
            _scope: &ResolvedScope,
        ) -> Result<()> {
            session.record_unit([0xAA; 32], false);
            if !self.blind {
                session.record_control_match();
            }
            Ok(())
        }
    }

    let clock = contextra_ports::SystemClock::new();
    let tenant = TenantId::try_new(1).expect("tenant");
    let ctx = RequestContext::new(tenant, TxId(1));
    let target = EraseTarget::Document {
        tenant,
        collection: "c".to_string(),
        key: "d".to_string(),
    };
    let scope = ResolvedScope::new(
        ErasureId([0x01; 16]),
        TargetKind::Document,
        &target,
        KeyScope::new(vec![(KeyPattern::Exact(b"victim".to_vec()), Verdict::In)]).expect("scope"),
        vec![],
        0,
    );

    let blind = ProbeScanner { blind: true };
    let res = blind.scan(&ctx, &scope, ScanTechnique::Structural, &clock);
    assert!(
        res.is_err(),
        "T-SCAN-1 (D-102): blinder Scanner ohne Positivkontrolle darf keinen Nachweis erzeugen: {res:?}"
    );

    let seeing = ProbeScanner { blind: false };
    let _witness = seeing
        .scan(&ctx, &scope, ScanTechnique::Structural, &clock)
        .expect("sehender Scanner muss gültigen Nachweis liefern");
}
