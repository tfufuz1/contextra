//! `V0` Rev. 11 `T-APPLY-1` (`D-90`): Replay über `max_ram_mb` muss das Budget durch
//! inkrementelle Flushes während des Replays einhalten (mindestens 2 Segmente bei >1.75 MiB / 1 MiB)
//! oder mit einem typisierten Fehler ablehnen — nie den gesamten WAL ungebremst in eine MemTable laden.

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::{DurabilityMode, TxId};

#[tokio::test]
#[ignore = "V3: S-0 Rev.11 T-APPLY-1 — Replay laedt gesamten WAL ungebremst in eine MemTable mit warn! statt inkrementellem Flush/Error (D-90)"]
async fn v0_red_t_apply_1_replay_over_budget_must_not_silently_exceed_ram_limit() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("db");

    // Schreibe 7 * 256 KiB (~1.75 MiB) unkomprimierbare/unterschiedliche Daten in das WAL ohne Flush.
    {
        let storage = LsmStorage::new(LsmConfig {
            path: path.clone(),
            max_ram_mb: 16,
            memtable_size_limit: 32 * 1024 * 1024,
            durability_mode: DurabilityMode::Synced,
            ..Default::default()
        })
        .await
        .expect("open writer");

        for i in 1u64..=7 {
            let tx = TxId::new(i);
            let key = format!("k_{i:04}");
            // Pseudozufällige nicht-triviale Nutzlast je Entry (256 KiB).
            let mut payload = vec![0u8; 256 * 1024];
            for (idx, byte) in payload.iter_mut().enumerate() {
                *byte = ((idx.wrapping_mul(131) ^ (i as usize)) & 0xFF) as u8;
            }
            storage.put(tx, key.as_bytes(), &payload).await.expect("put");
            storage.commit(tx).await.expect("commit");
        }
        // Drop ohne close(), damit kein finaler Flush stattfindet und alle 1.75 MiB im WAL liegen.
        drop(storage);
    }

    let reopen_res = LsmStorage::new(LsmConfig {
        path,
        max_ram_mb: 1,
        memtable_size_limit: 32 * 1024 * 1024,
        durability_mode: DurabilityMode::Synced,
        ..Default::default()
    })
    .await;

    if let Ok(reopened) = reopen_res {
        let stats = reopened.stats().await.expect("stats");
        assert!(
            stats.num_segments >= 2,
            "T-APPLY-1 (D-90): expected >= 2 incremental flush segments during replay of 1.75 MiB under max_ram_mb=1, got num_segments={} (memtable={}, total={})",
            stats.num_segments,
            stats.memtable_size_bytes,
            stats.total_size_bytes
        );
        reopened.close().await.expect("close");
    }
}
