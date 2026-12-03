//! Ein nicht vollendeter Rollback (Fehler oder Abbruch) sperrt die Instanz bis zum Neustart.
//! Sonst verwürfe der nachgeholte Rollback beim nächsten Start später bestätigte Commits.

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::TxId;
use std::path::Path;
use tempfile::tempdir;

async fn open(dir: &Path) -> LsmStorage {
    LsmStorage::new(LsmConfig {
        path: dir.to_path_buf(),
        ..Default::default()
    })
    .await
    .unwrap()
}

async fn commit(storage: &LsmStorage, tx: u64) -> contextra_types::Result<()> {
    storage
        .put(TxId::new(tx), format!("k{tx}").as_bytes(), b"v")
        .await?;
    storage.commit(TxId::new(tx)).await
}

fn intent_pending(dir: &Path) -> bool {
    std::fs::read_dir(dir)
        .unwrap()
        .any(|e| e.unwrap().path().extension().is_some_and(|x| x == "intent"))
}

/// Bricht den Rollback nach `polls` Schritten ab. Jeder danach bestätigte Commit muss
/// den Neustart überleben.
#[tokio::test]
async fn acknowledged_commits_survive_a_cancelled_rollback() {
    for polls in 1..40 {
        let dir = tempdir().unwrap();
        let storage = open(dir.path()).await;
        commit(&storage, 1).await.unwrap();
        commit(&storage, 2).await.unwrap();

        let finished = {
            let rollback = storage.rollback_to_tx(TxId::new(1));
            tokio::pin!(rollback);
            let mut finished = false;
            for _ in 0..polls {
                if futures::poll!(rollback.as_mut()).is_ready() {
                    finished = true;
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(1)).await;
            }
            finished
        };
        // Losgelöste Blocking-Aufgaben (Intent-Schreiben) auslaufen lassen.
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;

        let pending = intent_pending(dir.path());
        let acknowledged = commit(&storage, 3).await.is_ok();
        assert!(
            !(pending && acknowledged),
            "polls {polls}: Commit trotz offenem Rollback bestätigt"
        );
        drop(storage);

        let storage = open(dir.path()).await;
        if acknowledged {
            assert!(
                storage.get(b"k3").await.unwrap().is_some(),
                "polls {polls}: bestätigter Commit verloren"
            );
        }
        if finished {
            break;
        }
    }
}
