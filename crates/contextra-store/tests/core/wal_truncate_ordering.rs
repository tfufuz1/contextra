// FILE-CONTEXT
// ZWECK: Audit-Test B-7 — Proof WAL-Truncate-Ordering & Size-Counter-Integrität.
// INVARIANT 1: WAL-Size-Zähler (self.size) DARF erst NACH erfolgreichem set_len() aktualisiert werden.
//              Beweis: Action::FailTruncate lässt flusher-seitiges set_len() scheitern BEVOR size.store().
// INVARIANT 2: truncate() und append_batch() sind über truncate_lock serialisiert.
// REQUIRES: Feature "fault-injection" für Test 1.

use contextra_store::wal::{Wal, WalEntry, WalOp};
use contextra_types::{Result, TxId};
use std::sync::Arc;
use tempfile::tempdir;

pub fn verify_hmac_chain(entries: &[WalEntry]) -> bool {
    if entries.is_empty() {
        return true;
    }
    for i in 1..entries.len() {
        if entries[i].prev_hmac != entries[i - 1].checksum {
            return false;
        }
    }
    true
}

#[tokio::test]
async fn proof_hmac_chain_valid_after_truncate_and_rewrite() -> Result<()> {
    let dir = tempdir()?;
    let wal_path = dir.path().join("truncate_rewrite_hmac.wal");

    let wal = Wal::open(&wal_path).await?;

    // 1. Write 50 WAL entries
    let mut hmac_at_20 = [0u8; 32];
    for i in 1..=50u64 {
        let op = WalOp::Put {
            tx_id: TxId::new(i),
            key: format!("k_{i}").into_bytes(),
            value: format!("v_{i}").into_bytes(),
        };
        let (batch, _last_hmac) = wal.prepare_batch(vec![(op, i)]).await?;
        wal.append_batch(batch).await?;

        if i == 20 {
            hmac_at_20 = wal.last_hmac_snapshot().await;
        }
    }

    // Record offset at entry 20
    let (offset_at_20, snapshot_hmac_at_20) = wal.find_tx_offset(TxId::new(20)).await?;
    assert_eq!(snapshot_hmac_at_20, hmac_at_20);

    // 2. Truncate back to entry 20
    wal.truncate(offset_at_20, hmac_at_20).await?;

    // 3. Write 10 new entries (seq_no 21..30)
    for i in 21..=30u64 {
        let op = WalOp::Put {
            tx_id: TxId::new(i),
            key: format!("new_k_{i}").into_bytes(),
            value: format!("new_v_{i}").into_bytes(),
        };
        let (batch, _) = wal.prepare_batch(vec![(op, i)]).await?;
        wal.append_batch(batch).await?;
    }

    // 4. Replay and verify HMAC chain
    let replayed = wal.replay().await?;
    let entries: Vec<WalEntry> = replayed.into_iter().map(|(_, e, _)| e).collect();

    assert_eq!(
        entries.len(),
        30,
        "Replayed entry count must be exactly 30 (20 original + 10 rewritten)"
    );

    assert!(
        verify_hmac_chain(&entries),
        "HMAC chain continuity check failed after truncate and rewrite"
    );

    Ok(())
}

#[tokio::test]
async fn proof_size_counter_consistent_after_truncate() -> Result<()> {
    let dir = tempdir()?;
    let wal_path = dir.path().join("size_counter_truncate.wal");

    let wal = Wal::open(&wal_path).await?;

    for i in 1..=5u64 {
        let op = WalOp::Put {
            tx_id: TxId::new(i),
            key: format!("k_{i}").into_bytes(),
            value: format!("v_{i}").into_bytes(),
        };
        let (batch, _) = wal.prepare_batch(vec![(op, i)]).await?;
        wal.append_batch(batch).await?;
    }

    let size_before = wal.size();
    assert!(size_before > 0, "WAL size should be non-zero after writes");

    wal.truncate(0, [0u8; 32]).await?;

    assert_eq!(
        wal.size(),
        0,
        "In-memory wal.size() must be 0 after truncate(0)"
    );

    let file_meta = tokio::fs::metadata(&wal_path).await?;
    assert_eq!(
        file_meta.len(),
        0,
        "Physical file length on disk must be 0 after truncate(0)"
    );

    Ok(())
}

#[test]
fn proof_flusher_actor_exclusive_after_single_consumer_refactor() {
    let source = include_str!("../../src/wal/io.rs");
    let lock_calls: Vec<_> = source
        .lines()
        .enumerate()
        .filter(|(_, l)| l.contains("file.lock()") && !l.trim().starts_with("//"))
        .collect();
    assert!(
        lock_calls.len() <= 2,
        "WAL file.lock() Callsites: {} (max 2 erwartet)",
        lock_calls.len()
    );
}

#[tokio::test]
async fn proof_concurrent_flush_and_truncate_no_panic() -> Result<()> {
    use std::time::Duration;

    let dir = tempdir()?;
    // BX-03: 100 sequenzielle `append_batch`-Aufrufe führen ~105 reale `fsync`s aus.
    // Unter `-j 8`-ext4-Last stieg die fsync-Latenz empirisch von 5–17 ms (Median) auf
    // 78 ms (Median) / 163 ms (p95), womit ein starres 3-s-Timeout gerissen wurde.
    // Timeout wird aus einer fsync-Probe auf demselben Dateisystem abgeleitet:
    // unit = max(p95, 3*median, 5 ms), Budget = 120 * unit (geklemmt auf [10 s, 90 s]).
    let probe = crate::support::probe_fsync_latency(dir.path(), 15)?;
    let unit = probe
        .p95
        .max(probe.median.saturating_mul(3))
        .max(Duration::from_millis(5));
    let op_timeout = unit
        .saturating_mul(120)
        .clamp(Duration::from_secs(10), Duration::from_secs(90));
    let truncate_delay = probe
        .median
        .saturating_mul(2)
        .clamp(Duration::from_millis(10), Duration::from_millis(50));

    let wal_path = dir.path().join("concurrent_no_panic.wal");
    let res = tokio::time::timeout(op_timeout, async {
        let wal = Arc::new(Wal::open(&wal_path).await?);

        // deterministisches Präfix (Einträge 1..=5) vor dem nebenläufigen Lauf schreiben
        let mut prefix_hmac = [0u8; 32];
        for i in 1..=5u64 {
            let op = WalOp::Put {
                tx_id: TxId::new(i),
                key: format!("prefix_k_{i}").into_bytes(),
                value: format!("prefix_v_{i}").into_bytes(),
            };
            let (batch, _) = wal.prepare_batch(vec![(op, i)]).await?;
            wal.append_batch(batch).await?;
            if i == 5 {
                prefix_hmac = wal.last_hmac_snapshot().await;
            }
        }
        let prefix_offset = wal.size();

        let wal_writer = Arc::clone(&wal);
        let writer_handle = tokio::spawn(async move {
            for i in 6..=105u64 {
                let op = WalOp::Put {
                    tx_id: TxId::new(i),
                    key: format!("k_{i}").into_bytes(),
                    value: format!("v_{i}").into_bytes(),
                };
                if let Ok((batch, _)) = wal_writer.prepare_batch(vec![(op, i)]).await {
                    if let Err(e) = wal_writer.append_batch(batch).await {
                        tracing::debug!(error = %e, "Concurrent append_batch returned error");
                    }
                }
                tokio::task::yield_now().await;
            }
        });

        let wal_truncater = Arc::clone(&wal);
        let truncater_handle = tokio::spawn(async move {
            tokio::time::sleep(truncate_delay).await;
            wal_truncater
                .truncate(prefix_offset, prefix_hmac)
                .await
                .expect("truncate to valid prefix must succeed under concurrency");
        });

        let (res_w, res_t) = tokio::join!(writer_handle, truncater_handle);
        res_w.expect("writer task panicked");
        res_t.expect("truncater task panicked");

        // Konsistenzprüfung 1: Nach nebenläufigem Append + Truncate auf das Präfix zurückkürzen
        // (simuliert geordneten Rollback-Abschluss), WAL schließen und neu öffnen:
        // Recovery muss exakt das erwartete Präfix 1..=5 mit gültiger HMAC-Kette liefern.
        wal.truncate(prefix_offset, prefix_hmac).await?;
        drop(wal);

        let reopened_prefix = Wal::open(&wal_path).await?;
        let replayed_prefix = reopened_prefix.replay().await?;
        let entries_prefix: Vec<WalEntry> =
            replayed_prefix.into_iter().map(|(_, e, _)| e).collect();
        let seqs_prefix: Vec<u64> = entries_prefix.iter().map(|e| e.seq_no).collect();
        assert_eq!(
            seqs_prefix,
            vec![1, 2, 3, 4, 5],
            "Recovery nach Flush+Truncate muss exakt das erwartete Präfix 1..=5 liefern"
        );
        assert!(
            verify_hmac_chain(&entries_prefix),
            "HMAC-Kette des wiederhergestellten Präfixes muss gültig sein"
        );

        // Konsistenzprüfung 2: Fortsetzen ab Seq 6 auf dem wiedergeöffneten WAL funktioniert
        // lückenlos und überlebt erneutes Öffnen.
        let (post_batch, _) = reopened_prefix
            .prepare_batch(vec![(
                WalOp::Put {
                    tx_id: TxId::new(6),
                    key: b"post_truncate_k_6".to_vec(),
                    value: b"post_truncate_v_6".to_vec(),
                },
                6,
            )])
            .await?;
        reopened_prefix.append_batch(post_batch).await?;
        drop(reopened_prefix);

        let reopened_after = Wal::open(&wal_path).await?;
        let replayed_after = reopened_after.replay().await?;
        let entries_after: Vec<WalEntry> = replayed_after.into_iter().map(|(_, e, _)| e).collect();
        let seqs_after: Vec<u64> = entries_after.iter().map(|e| e.seq_no).collect();
        assert_eq!(seqs_after, vec![1, 2, 3, 4, 5, 6]);
        assert!(verify_hmac_chain(&entries_after));

        Ok::<(), contextra_types::ContextraError>(())
    })
    .await;

    assert!(
        res.is_ok(),
        "Concurrent flush and truncate timed out (budget={op_timeout:?}, probe={probe:?})"
    );
    res.unwrap()?;
    Ok(())
}

#[cfg(feature = "fault-injection")]
#[tokio::test]
async fn proof_wal_size_counter_consistent_after_failed_truncate() -> Result<()> {
    let dir = tempdir()?;
    let wal_path = dir.path().join("failed_truncate.wal");

    let wal = Wal::open(&wal_path).await?;

    // 1. Write initial entries to grow WAL file size
    for i in 1..=3 {
        let op = WalOp::Put {
            tx_id: TxId::new(i),
            key: format!("key_{i}").into_bytes(),
            value: format!("val_{i}").into_bytes(),
        };
        let (batch, _) = wal.prepare_batch(vec![(op, i)]).await?;
        wal.append_batch(batch).await?;
    }

    let initial_size = wal.size();
    assert!(
        initial_size > 4,
        "WAL size should be greater than header length"
    );

    // 2. Arm next truncate to fail via fault-injection
    let _truncate_fault = wal.faults().arm(
        contextra_store::wal::TxMatch::Any,
        contextra_store::wal::Action::FailTruncate,
    );

    // 3. Call truncate to offset 4 (should fail due to the injected truncate failure)
    let truncate_res = wal.truncate(4, [0xBB; 32]).await;
    assert!(
        truncate_res.is_err(),
        "truncate must return Err when fault-injected"
    );

    // 4. Invariant Check: wal.size() MUST NOT have been updated to 4
    let size_after_failed_truncate = wal.size();
    assert_eq!(
        size_after_failed_truncate, initial_size,
        "WAL size counter (wal.size()) was prematurely updated before set_len() succeeded! Expected {}, got {}",
        initial_size, size_after_failed_truncate
    );

    Ok(())
}

#[tokio::test]
async fn proof_wal_truncate_ordering_under_concurrent_flush() -> Result<()> {
    let dir = tempdir()?;
    let wal_path = dir.path().join("concurrent_flush_truncate.wal");

    let wal = Arc::new(Wal::open(&wal_path).await?);

    // Write baseline entry
    let op = WalOp::Put {
        tx_id: TxId::new(1),
        key: b"base_k".to_vec(),
        value: b"base_v".to_vec(),
    };
    let (batch, _base_hmac) = wal.prepare_batch(vec![(op, 1)]).await?;
    let last_hmac_1 = batch.entries()[0].checksum;
    wal.append_batch(batch).await?;

    let base_offset = wal.size();

    let done = Arc::new(std::sync::atomic::AtomicBool::new(false));

    let wal_writer = Arc::clone(&wal);
    let done_writer = Arc::clone(&done);
    let writer_handle = tokio::spawn(async move {
        let mut seq = 2u64;
        while !done_writer.load(std::sync::atomic::Ordering::Relaxed) {
            let op = WalOp::Put {
                tx_id: TxId::new(seq),
                key: format!("concurrent_k_{seq}").into_bytes(),
                value: b"concurrent_v".to_vec(),
            };
            if let Ok((batch, _)) = wal_writer.prepare_batch(vec![(op, seq)]).await {
                if let Err(e) = wal_writer.append_batch(batch).await {
                    tracing::debug!(error = %e, "Concurrent append_batch returned error");
                }
            }
            seq += 1;
            tokio::task::yield_now().await;
        }
    });

    let wal_truncater = Arc::clone(&wal);
    let done_truncater = Arc::clone(&done);
    let truncater_handle = tokio::spawn(async move {
        for _ in 0..50 {
            tokio::task::yield_now().await;
            if let Err(e) = wal_truncater.truncate(base_offset, last_hmac_1).await {
                tracing::debug!(error = %e, "Concurrent truncate returned error");
            }
        }
        done_truncater.store(true, std::sync::atomic::Ordering::Relaxed);
    });

    let (res_w, res_t) = tokio::join!(writer_handle, truncater_handle);
    res_w.expect("writer task panicked");
    res_t.expect("truncater task panicked");

    // Perform final truncate to known base_offset
    wal.truncate(base_offset, last_hmac_1).await?;

    // Reopen and replay WAL — must replay without HMAC corruption or invalid entry length errors
    drop(wal);
    let reopened = Wal::open(&wal_path).await?;
    let replayed = reopened.replay().await?;

    assert_eq!(
        replayed.len(),
        1,
        "WAL should replay cleanly to exactly 1 baseline entry after truncate operations"
    );
    assert_eq!(replayed[0].1.seq_no, 1);

    Ok(())
}

/// WP-2 (BX-03): Ein vor `truncate()` vorbereiteter Batch darf nach dem Truncate
/// nicht mit veraltetem `prev_hmac` auf die gekürzte WAL-Datei geschrieben werden.
#[tokio::test]
async fn proof_stale_prepared_batch_rejected_after_truncate_preserves_hmac_chain() -> Result<()> {
    let dir = tempdir()?;
    let wal_path = dir.path().join("stale_batch_after_truncate.wal");
    let wal = Wal::open(&wal_path).await?;

    let mut prefix_hmac = [0u8; 32];
    for i in 1..=5u64 {
        let op = WalOp::Put {
            tx_id: TxId::new(i),
            key: format!("prefix_k_{i}").into_bytes(),
            value: format!("prefix_v_{i}").into_bytes(),
        };
        let (batch, _) = wal.prepare_batch(vec![(op, i)]).await?;
        wal.append_batch(batch).await?;
        if i == 5 {
            prefix_hmac = wal.last_hmac_snapshot().await;
        }
    }
    let prefix_offset = wal.size();

    // Eintrag 6 anfügen, dann Batch 7 vorbereiten (kettet an H_6), aber noch nicht anhängen.
    let (batch6, _) = wal
        .prepare_batch(vec![(
            WalOp::Put {
                tx_id: TxId::new(6),
                key: b"k_6".to_vec(),
                value: b"v_6".to_vec(),
            },
            6,
        )])
        .await?;
    wal.append_batch(batch6).await?;

    let (stale_batch7, _) = wal
        .prepare_batch(vec![(
            WalOp::Put {
                tx_id: TxId::new(7),
                key: b"k_7".to_vec(),
                value: b"v_7".to_vec(),
            },
            7,
        )])
        .await?;

    // Nebenläufiges Truncate setzt das WAL auf das Präfix (1..=5) zurück.
    wal.truncate(prefix_offset, prefix_hmac).await?;

    // Der veraltete Batch 7 muss abgewiesen werden, bevor ein Byte auf Platte landet.
    let stale_res = wal.append_batch(stale_batch7).await;
    assert!(
        stale_res.is_err(),
        "Veralteter PreparedBatch nach truncate() muss abgewiesen werden, sonst bricht die HMAC-Kette"
    );

    // Ein nach dem Truncate frisch vorbereiteter Batch ab Seq 6 kettet sauber ans Präfix an.
    let (fresh_batch6, _) = wal
        .prepare_batch(vec![(
            WalOp::Put {
                tx_id: TxId::new(8),
                key: b"k_6_rewritten".to_vec(),
                value: b"v_6_rewritten".to_vec(),
            },
            6,
        )])
        .await?;
    wal.append_batch(fresh_batch6).await?;

    drop(wal);

    // Recovery muss das exakte Präfix 1..=5 gefolgt vom neu geschriebenen Eintrag 6 liefern.
    let reopened = Wal::open(&wal_path).await?;
    let replayed = reopened.replay().await?;
    let entries: Vec<WalEntry> = replayed.into_iter().map(|(_, e, _)| e).collect();
    let seqs: Vec<u64> = entries.iter().map(|e| e.seq_no).collect();
    assert_eq!(seqs, vec![1, 2, 3, 4, 5, 6]);
    assert!(
        matches!(
            &entries[5].op,
            WalOp::Put { key, value, .. } if key == b"k_6_rewritten" && value == b"v_6_rewritten"
        ),
        "Eintrag 6 muss den nach Truncate neu geschriebenen Wert tragen"
    );
    assert!(
        verify_hmac_chain(&entries),
        "HMAC-Kette nach Truncate + neuem Batch muss vollständig gültig sein"
    );

    Ok(())
}

/// WP-2 (BX-03): `truncate(offset)` jenseits der aktuellen Dateilänge darf die WAL-Datei
/// nicht mit Null-Bytes erweitern und den Store nicht vergiften.
#[tokio::test]
async fn proof_truncate_offset_beyond_size_rejected_without_poison() -> Result<()> {
    let dir = tempdir()?;
    let wal_path = dir.path().join("truncate_beyond_size.wal");
    let wal = Wal::open(&wal_path).await?;

    let err = wal.truncate(4, [0u8; 32]).await;
    assert!(
        err.is_err(),
        "truncate(4) auf leerem WAL (Größe 0) muss abgelehnt werden"
    );
    assert_eq!(wal.size(), 0, "WAL-Größe muss 0 bleiben");

    // WAL bleibt nutzbar (nicht vergiftet) und akzeptiert reguläre Appends.
    let (batch1, _) = wal
        .prepare_batch(vec![(
            WalOp::Put {
                tx_id: TxId::new(1),
                key: b"ok_k".to_vec(),
                value: b"ok_v".to_vec(),
            },
            1,
        )])
        .await?;
    wal.append_batch(batch1).await?;
    drop(wal);

    let reopened = Wal::open(&wal_path).await?;
    let replayed = reopened.replay().await?;
    assert_eq!(replayed.len(), 1);
    assert_eq!(replayed[0].1.seq_no, 1);

    Ok(())
}
