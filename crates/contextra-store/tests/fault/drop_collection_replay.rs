//! `AP6` (`B-565`): Nach `DropCollection` darf ein Zwischen-Flush beim WAL-Replay die Collection
//! nicht aus den Katalogzeilen entfernen. Der Checkpoint rückt dabei nicht vor, also wendet das
//! nächste Öffnen dieselben Frames noch einmal an und braucht die Zeile `0x02`.

use bytes::Bytes;
use contextra_ports::{CommitOutcome, CommitRequest, StorageEngine};
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::{CollectionName, ContextraError, DurabilityMode, TenantId, TxId};

fn config(path: &std::path::Path, max_ram_mb: u64) -> LsmConfig {
    LsmConfig {
        path: path.to_path_buf(),
        max_ram_mb,
        memtable_size_limit: 32 * 1024 * 1024,
        durability_mode: DurabilityMode::Synced,
        ..Default::default()
    }
}

/// Legt Collection `name` in einer SSTable an, löscht sie per `DropCollection`, schreibt genug
/// Daten für einen Replay-Zwischen-Flush ohne `close` und erzwingt diesen Zwischen-Flush.
async fn create_drop_and_force_replay_mid_flush(
    path: &std::path::Path,
    tenant: TenantId,
    name: &CollectionName,
) {
    {
        let storage = LsmStorage::new(config(path, 16)).await.expect("open");
        let created = storage
            .submit_commit(CommitRequest::CreateCollection {
                tenant,
                name: name.clone(),
                expected_dim: None,
                fingerprint_bytes: None,
            })
            .await;
        assert!(
            matches!(created, CommitOutcome::Committed(_)),
            "{created:?}"
        );
        // `close` flusht: Die Katalogzeile `0x02` steht danach in einer SSTable.
        storage.close().await.expect("close");
    }

    {
        let storage = LsmStorage::new(config(path, 16)).await.expect("reopen");
        let dropped = storage
            .submit_commit(CommitRequest::DropCollection {
                tenant,
                name: name.clone(),
                intent_key: Bytes::from_static(b"erase-col-intent:1:1"),
                intent_value: Bytes::from_static(b"intent"),
            })
            .await;
        assert!(
            matches!(dropped, CommitOutcome::Committed(_)),
            "{dropped:?}"
        );
        for i in 1u64..=7 {
            let tx = TxId::new(i);
            let payload = vec![i as u8; 256 * 1024];
            storage
                .put(tx, format!("k_{i:04}").as_bytes(), &payload)
                .await
                .expect("put");
            storage.commit(tx).await.expect("commit");
        }
        drop(storage);
    }

    // Kleines Budget: Der Replay flusht zwischendurch. Ohne `close` bleibt der Checkpoint.
    {
        let storage = LsmStorage::new(config(path, 1)).await.expect("replay");
        let stats = storage.stats().await.expect("stats");
        assert!(stats.num_segments >= 2, "kein Zwischen-Flush: {stats:?}");
        drop(storage);
    }
}

#[tokio::test]
async fn zwischen_flush_beim_replay_laesst_drop_collection_wiederholbar() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("db");
    let tenant = TenantId(1);
    let name = CollectionName::try_new("docs").expect("name");

    create_drop_and_force_replay_mid_flush(&path, tenant, &name).await;

    let storage = LsmStorage::new(config(&path, 16))
        .await
        .expect("Store muss nach dem Zwischen-Flush wieder öffnen");
    assert_eq!(
        storage
            .get(b"erase-col-intent:1:1")
            .await
            .expect("get")
            .as_deref(),
        Some(&b"intent"[..])
    );
    let again = storage
        .submit_commit(CommitRequest::CreateCollection {
            tenant,
            name,
            expected_dim: None,
            fingerprint_bytes: None,
        })
        .await;
    assert!(matches!(again, CommitOutcome::Committed(_)), "{again:?}");
    storage.close().await.expect("close");
}

#[tokio::test]
async fn drop_collection_nach_zwischen_flush_und_close_bleibt_entfernt() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("db");
    let tenant = TenantId(1);
    let name = CollectionName::try_new("docs").expect("name");

    create_drop_and_force_replay_mid_flush(&path, tenant, &name).await;

    // Reguläres Öffnen und `close`: Die Flush-Barriere persistiert den `0x02`-Grabstein
    // zusammen mit dem neuen Checkpoint.
    {
        let storage = LsmStorage::new(config(&path, 16))
            .await
            .expect("Store muss nach dem Zwischen-Flush wieder öffnen");
        storage.close().await.expect("close");
    }

    // Nach erneutem Öffnen darf die gelöschte Collection nicht zurückkehren.
    let storage = LsmStorage::new(config(&path, 16))
        .await
        .expect("Store muss nach regulärem close wieder öffnen");
    let cat_key = contextra_store::record::catalog_key(tenant, name.as_str());
    assert_eq!(storage.get(&cat_key).await.expect("get"), None);
    let drop_again = storage
        .submit_commit(CommitRequest::DropCollection {
            tenant,
            name,
            intent_key: Bytes::from_static(b"erase-col-intent:1:2"),
            intent_value: Bytes::from_static(b"intent2"),
        })
        .await;
    assert!(
        matches!(
            drop_again,
            CommitOutcome::Rejected(ContextraError::NotFound(_))
        ),
        "gelöschte Collection darf nach close+reopen nicht mehr existieren: {drop_again:?}"
    );
    storage.close().await.expect("close");
}
