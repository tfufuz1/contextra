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

/// `T-13` (`D-69`, `V0` Rot-Test): Neustart-Äquivalenz nach abruptem Abbruch.
///
/// Soll: Nach `submit_commit` + abruptem `drop` (ohne `close()`) liefert `LsmStorage::open`
/// über den registrierten `CommitApplier` exakt denselben Sichtzustand (`applied_seq` und
/// sichtbare Datensätze) wie vor dem Abbruch.
///
/// Aktuell rot, weil `LsmConfig` / `LsmStorage::open` noch keine `CommitApplier`-Registrierung
/// und Wiederherstellung über `freeze_at` besitzt (wird in Schritt 2 `V3E` und Schritt 10 `V4` umgesetzt).
#[tokio::test]
#[ignore = "V0: T-13 Rot-Test — CommitApplier-Wiederherstellung nach Neustart folgt in V3E (Schritt 2) / V4 (Schritt 10)"]
async fn v0_red_t_13_restart_equivalence_after_abrupt_drop() {
    let dir = tempdir().expect("tempdir");
    let config = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };

    let storage = LsmStorage::open(config.clone()).await.expect("open");
    // Abrupter Abbruch ohne close():
    drop(storage);

    let _reopened = LsmStorage::open(config).await.expect("reopen");
    // Rot-Grund (SPEC §11 V0): Applier-Registrierung beim Öffnen existiert noch nicht (`ST-02`).
    panic!(
        "T-13 (V0): LsmStorage::open unterstützt noch keine CommitApplier-Registrierung \
         für Neustart-Äquivalenz (ST-02 / V3E Schritt 2)"
    );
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
