#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
//! # Integrationstest: Snapshot-Isolation mit Dokument-FCW (ST-30)
//!
//! **Zweck:** Ersetzt die früheren SSI-Tests (`ssi_read_path_coverage`, `write_skew_via_engine_api`).
//! SSI ist nach `D-83` / SPEC §6.9 zurückgebaut. Die Garantie ist jetzt Snapshot-Isolation
//! plus First-Committer-Wins (FCW) je Dokument über den Single-Writer-Aktor:
//!
//! - Zwei Transaktionen, die **dasselbe** Dokument ändern: Höchstens eine darf gewinnen
//!   (kein „Lost Update“). **Am HEAD nicht erfüllt**, siehe Inventar `ST-36`: Die Engine schreibt
//!   Dokumente noch per KV-Put statt `PutManifest` mit `expected_version`. Der Test dafür entsteht
//!   mit der Korrektur (ohne `#[ignore]`).
//! - Zwei Transaktionen mit **disjunkten** Schreibmengen: Beide committen. Write-Skew ist
//!   unter Snapshot-Isolation bewusst zulässig (`D-83`) und wird hier als Vertrag festgehalten,
//!   damit eine spätere Änderung der Isolationsstufe sichtbar wird.

#![cfg(not(loom))]
use contextra_engine::{Contextra, ContextraConfig};
use proptest::prelude::*;
use serde_json::json;
use tempfile::TempDir;

const EMB: [f32; 4] = [1.0, 0.0, 0.0, 0.0];

async fn open_db(dir: &TempDir) -> Contextra {
    let config = ContextraConfig {
        dimension: 4,
        consolidation_enabled: false,
        ..Default::default()
    };
    Contextra::open_with_config(dir.path(), config)
        .await
        .unwrap()
}

async fn val(col: &contextra_engine::Collection, id: &str) -> i64 {
    col.get(id).await.unwrap().unwrap().metadata.unwrap()["val"]
        .as_i64()
        .unwrap()
}

/// Disjunkte Schreibmengen: beide committen (Write-Skew zulässig, `D-83`).
#[tokio::test]
async fn disjoint_write_sets_both_commit_under_snapshot_isolation() {
    let tmp = TempDir::new().unwrap();
    let db = open_db(&tmp).await;
    let col = db.collection("default").await.unwrap();
    col.insert("a", &EMB, Some(json!({ "val": 0 })))
        .await
        .unwrap();
    col.insert("b", &EMB, Some(json!({ "val": 0 })))
        .await
        .unwrap();

    let tx1 = col.begin_transaction().unwrap();
    let tx2 = col.begin_transaction().unwrap();
    col.update_op(&tx1, "a", &EMB, Some(json!({ "val": 1 })))
        .await
        .unwrap();
    col.update_op(&tx2, "b", &EMB, Some(json!({ "val": 2 })))
        .await
        .unwrap();

    tx1.commit().await.unwrap();
    tx2.commit().await.unwrap();
    assert_eq!(val(&col, "a").await, 1);
    assert_eq!(val(&col, "b").await, 2);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(20))]
    /// Zwei überlappende Read-Modify-Write-Transaktionen auf verschiedenen Dokumenten
    /// committen in beliebiger Reihenfolge beide; jede sieht nur ihren Start-Snapshot.
    #[test]
    fn prop_disjoint_overlapping_transactions_both_commit(
        init1 in 0i64..100,
        init2 in 0i64..100,
        tx1_writes_k1 in prop::bool::ANY,
        delta1 in 1i64..10,
        delta2 in 1i64..10,
        commit_tx1_first in prop::bool::ANY,
    ) {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();

        rt.block_on(async move {
            let tmp = TempDir::new().unwrap();
            let db = open_db(&tmp).await;
            let col = db.collection("default").await.unwrap();
            col.insert("k1", &EMB, Some(json!({ "val": init1 }))).await.unwrap();
            col.insert("k2", &EMB, Some(json!({ "val": init2 }))).await.unwrap();

            let tx1 = col.begin_transaction().unwrap();
            let tx2 = col.begin_transaction().unwrap();
            let (t1, b1, t2, b2) = if tx1_writes_k1 {
                ("k1", init1, "k2", init2)
            } else {
                ("k2", init2, "k1", init1)
            };
            col.update_op(&tx1, t1, &EMB, Some(json!({ "val": b1 + delta1 }))).await.unwrap();
            col.update_op(&tx2, t2, &EMB, Some(json!({ "val": b2 + delta2 }))).await.unwrap();

            if commit_tx1_first {
                tx1.commit().await.unwrap();
                tx2.commit().await.unwrap();
            } else {
                tx2.commit().await.unwrap();
                tx1.commit().await.unwrap();
            }

            assert_eq!(val(&col, t1).await, b1 + delta1);
            assert_eq!(val(&col, t2).await, b2 + delta2);
        });
    }
}
