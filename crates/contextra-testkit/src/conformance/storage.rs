//! # Konformitätsprüfsuite für den `StorageEngine`-Port (`conformance/storage`)
//!
//! Dieses Modul testet die vertraglichen Zusicherungen (Contract Invariants)
//! für Speicher-Engines des [`contextra_ports::StorageEngine`]-Ports.
//!
//! ## Getestete Verträge
//! 1. **Put-Commit-Get-Delete:** Gespeicherte Werte sind nach `commit` abrufbar und nach `delete` + `commit` getilgt.
//! 2. **Überschreiben (Overwrite):** Neuer `put` auf denselben Schlüssel überschreibt den Altwert.
//! 3. **Lexikografische Scan-Ordnung:** `scan_prefix` und `scan` liefern Einträge strikt lexikografisch sortiert zurück.
//! 4. **Mandanten-Präfix-Isolation (Regel 7):** Scans nach `t1:` isolieren vollständig gegen `t2:`.
//! 5. **Große Werte (Large Values):** 1 MB große Werte werden fehlerfrei persistiert und gelesen.
//! 6. **Grenzfälle (Edge Cases):** Leere Werte werden unterstützt; ein leerer Schlüssel darf abgewiesen,
//!    aber nie angenommen und verloren werden.
//! 7. **Atomare Batches:** `put_batch`, `delete_many`, `delete_prefix` verhalten sich atomar.
//! 8. **Transaktions-Isolation & Rollback:** Nicht bestätigte Mutationen sind unsichtbar; nach `rollback` verworfen.
//! 9. **Snapshots:** `get_at_seq` behält seinen Stand über Überschreiben und Löschen.
//! 10. **`put_if_absent`:** überschreibt weder Vorgemerktes noch Bestätigtes.
//! 11. **Verdrehte Grenzen:** `scan` bricht nicht ab und liefert keine Treffer.

use super::failure::setup_step;
use super::failure::{ConformanceFailure, ConformanceResult};
use contextra_ports::StorageEngine;
use contextra_types::TxId;
use std::future::Future;

// ANCHOR[contextra-testkit:CONF-STORAGE-SUITE-001]
/// Führt die vollständige Konformitätsprüfung für eine [`StorageEngine`]-Implementierung durch.
///
/// **Parameter:**
/// - `factory`: Eine Closure, die für jeden isolierten Testfall eine frische Storage-Instanz asynchron erzeugt.
///
/// **Ablauf:**
/// 1. Test 1: Basis-Lebenszyklus (`put` -> `commit` -> `get` -> `delete` -> `commit` -> `get`).
/// 2. Test 2: Überschreiben bestehender Schlüssel.
/// 3. Test 3: Lexikografische Sortierordnung bei Präfix-Scans.
/// 4. Test 4: Isolation von Mandanten-Präfixen (`t1:` vs `t2:`).
/// 5. Test 5: Speichern und Lesen von 1-MB-Großwerten.
/// 6. Test 6: Grenzfälle leerer Schlüssel und leerer Nutzdaten.
/// 7. Test 7: Batch-Operationen (`put_batch`, `delete_many`, `delete_prefix`).
/// 8. Test 8: Uncommitted Isolation und Transaktions-Rollback.
///
/// **Rückgabe:** `Ok(())` bei Vertragskonformität, andernfalls `Err(ConformanceFailure)`.
pub async fn run_storage_engine_suite<F, Fut, S>(factory: F) -> ConformanceResult
where
    F: Fn() -> Fut,
    Fut: Future<Output = S>,
    S: StorageEngine,
{
    let suite = "StorageEngine";

    // Test 1: Put, Get, Delete
    {
        let engine = factory().await;
        let tx1 = TxId::new(1);
        if let Err(e) = engine.put(tx1, b"k1", b"v1").await {
            return Err(ConformanceFailure::new(
                suite,
                "put_get_delete",
                format!("put failed: {e:?}"),
            ));
        }
        if let Err(e) = engine.commit(tx1).await {
            return Err(ConformanceFailure::new(
                suite,
                "put_get_delete",
                format!("commit failed: {e:?}"),
            ));
        }
        match engine.get(b"k1").await {
            Ok(Some(val)) if val.as_ref() == b"v1" => {}
            Ok(other) => {
                return Err(ConformanceFailure::new(
                    suite,
                    "put_get_delete",
                    format!("expected Some(v1), got {other:?}"),
                ))
            }
            Err(e) => {
                return Err(ConformanceFailure::new(
                    suite,
                    "put_get_delete",
                    format!("get failed: {e:?}"),
                ))
            }
        }

        let tx2 = TxId::new(2);
        if let Err(e) = engine.delete(tx2, b"k1").await {
            return Err(ConformanceFailure::new(
                suite,
                "put_get_delete",
                format!("delete failed: {e:?}"),
            ));
        }
        if let Err(e) = engine.commit(tx2).await {
            return Err(ConformanceFailure::new(
                suite,
                "put_get_delete",
                format!("commit delete failed: {e:?}"),
            ));
        }
        match engine.get(b"k1").await {
            Ok(None) => {}
            Ok(Some(val)) => {
                return Err(ConformanceFailure::new(
                    suite,
                    "put_get_delete",
                    format!("expected None after delete, got Some({val:?})"),
                ))
            }
            Err(e) => {
                return Err(ConformanceFailure::new(
                    suite,
                    "put_get_delete",
                    format!("get after delete failed: {e:?}"),
                ))
            }
        }
    }

    // Test 2: Overwrite
    {
        let engine = factory().await;
        let tx1 = TxId::new(10);
        setup_step(suite, engine.put(tx1, b"k", b"v1").await)?;
        setup_step(suite, engine.commit(tx1).await)?;

        let tx2 = TxId::new(11);
        setup_step(suite, engine.put(tx2, b"k", b"v2").await)?;
        setup_step(suite, engine.commit(tx2).await)?;

        match engine.get(b"k").await {
            Ok(Some(val)) if val.as_ref() == b"v2" => {}
            Ok(other) => {
                return Err(ConformanceFailure::new(
                    suite,
                    "overwrite",
                    format!("expected v2, got {other:?}"),
                ))
            }
            Err(e) => {
                return Err(ConformanceFailure::new(
                    suite,
                    "overwrite",
                    format!("get failed: {e:?}"),
                ))
            }
        }
    }

    // Test 3: Scan ordering
    {
        let engine = factory().await;
        let tx = TxId::new(20);
        setup_step(suite, engine.put(tx, b"prefix:c", b"val_c").await)?;
        setup_step(suite, engine.put(tx, b"prefix:a", b"val_a").await)?;
        setup_step(suite, engine.put(tx, b"prefix:b", b"val_b").await)?;
        setup_step(suite, engine.commit(tx).await)?;

        let res = match engine.scan_prefix(b"prefix:").await {
            Ok(r) => r,
            Err(e) => {
                return Err(ConformanceFailure::new(
                    suite,
                    "scan_ordering",
                    format!("scan_prefix failed: {e:?}"),
                ))
            }
        };
        if res.len() != 3 {
            return Err(ConformanceFailure::new(
                suite,
                "scan_ordering",
                format!("expected 3 items, got {}", res.len()),
            ));
        }
        let k0 = res.first().map(|(k, _)| k.as_ref());
        let k1 = res.get(1).map(|(k, _)| k.as_ref());
        let k2 = res.get(2).map(|(k, _)| k.as_ref());
        if k0 != Some(b"prefix:a".as_slice())
            || k1 != Some(b"prefix:b".as_slice())
            || k2 != Some(b"prefix:c".as_slice())
        {
            return Err(ConformanceFailure::new(
                suite,
                "scan_ordering",
                format!("items not in lexicographical order: {res:?}"),
            ));
        }
    }

    // Test 4: Tenant prefix separation
    {
        let engine = factory().await;
        let tx = TxId::new(30);
        setup_step(suite, engine.put(tx, b"t1:k1", b"v1").await)?;
        setup_step(suite, engine.put(tx, b"t2:k2", b"v2").await)?;
        setup_step(suite, engine.commit(tx).await)?;

        let res_t1 = match engine.scan_prefix(b"t1:").await {
            Ok(r) => r,
            Err(e) => {
                return Err(ConformanceFailure::new(
                    suite,
                    "tenant_prefix_separation",
                    format!("scan_prefix t1 failed: {e:?}"),
                ))
            }
        };
        let first_k = res_t1.first().map(|(k, _)| k.as_ref());
        if res_t1.len() != 1 || first_k != Some(b"t1:k1".as_slice()) {
            return Err(ConformanceFailure::new(
                suite,
                "tenant_prefix_separation",
                format!("expected [t1:k1], got {res_t1:?}"),
            ));
        }
    }

    // Test 5: Large values (1MB)
    {
        let engine = factory().await;
        let tx = TxId::new(40);
        let large_val = vec![0x42u8; 1_000_000];
        setup_step(suite, engine.put(tx, b"large_key", &large_val).await)?;
        setup_step(suite, engine.commit(tx).await)?;

        match engine.get(b"large_key").await {
            Ok(Some(val)) if val.as_ref() == large_val.as_slice() => {}
            Ok(other) => {
                return Err(ConformanceFailure::new(
                    suite,
                    "large_values",
                    format!("large value mismatch: expected 1MB, got {other:?}"),
                ))
            }
            Err(e) => {
                return Err(ConformanceFailure::new(
                    suite,
                    "large_values",
                    format!("get large value failed: {e:?}"),
                ))
            }
        }
    }

    // Test 6: Leere Werte; leere Schlüssel dürfen abgewiesen werden (der Store tut es)
    {
        let engine = factory().await;
        let tx = TxId::new(50);
        setup_step(suite, engine.put(tx, b"key_empty_val", b"").await)?;
        // Wird der leere Schlüssel angenommen, muss er auch lesbar sein.
        let empty_key_accepted = engine.put(tx, b"", b"empty_key_val").await.is_ok();
        setup_step(suite, engine.commit(tx).await)?;

        if empty_key_accepted {
            match engine.get(b"").await {
                Ok(Some(val)) if val.as_ref() == b"empty_key_val" => {}
                other => {
                    return Err(ConformanceFailure::new(
                        suite,
                        "empty_keys_values",
                        format!("accepted empty key is not readable: {other:?}"),
                    ))
                }
            }
        }
        match engine.get(b"key_empty_val").await {
            Ok(Some(val)) if val.as_ref() == b"" => {}
            other => {
                return Err(ConformanceFailure::new(
                    suite,
                    "empty_keys_values",
                    format!("expected empty val, got {other:?}"),
                ))
            }
        }
    }

    // Test 7: Atomic Batches
    {
        let engine = factory().await;
        let tx1 = TxId::new(60);
        let batch = vec![("b:1".into(), "v1".into()), ("b:2".into(), "v2".into())];
        if let Err(e) = engine.put_batch(tx1, &batch).await {
            return Err(ConformanceFailure::new(
                suite,
                "atomic_batches",
                format!("put_batch failed: {e:?}"),
            ));
        }
        setup_step(suite, engine.commit(tx1).await)?;

        let res = match engine.scan_prefix(b"b:").await {
            Ok(r) => r,
            Err(e) => {
                return Err(ConformanceFailure::new(
                    suite,
                    "atomic_batches",
                    format!("scan_prefix failed: {e:?}"),
                ))
            }
        };
        if res.len() != 2 {
            return Err(ConformanceFailure::new(
                suite,
                "atomic_batches",
                format!("expected 2 items from batch, got {}", res.len()),
            ));
        }

        let tx2 = TxId::new(61);
        setup_step(suite, engine.delete_many(tx2, vec![b"b:1".to_vec()]).await)?;
        setup_step(suite, engine.commit(tx2).await)?;
        match engine.get(b"b:1").await {
            Ok(None) => {}
            Ok(other) => {
                return Err(ConformanceFailure::new(
                    suite,
                    "atomic_batches",
                    format!("expected None after delete_many, got {other:?}"),
                ))
            }
            Err(e) => {
                return Err(ConformanceFailure::new(
                    suite,
                    "atomic_batches",
                    format!("get failed: {e:?}"),
                ))
            }
        }

        let tx3 = TxId::new(62);
        setup_step(suite, engine.delete_prefix(tx3, b"b:").await)?;
        setup_step(suite, engine.commit(tx3).await)?;
        let res_after = match engine.scan_prefix(b"b:").await {
            Ok(r) => r,
            Err(e) => {
                return Err(ConformanceFailure::new(
                    suite,
                    "atomic_batches",
                    format!("scan_prefix failed: {e:?}"),
                ))
            }
        };
        if !res_after.is_empty() {
            return Err(ConformanceFailure::new(
                suite,
                "atomic_batches",
                format!("expected empty after delete_prefix, got {res_after:?}"),
            ));
        }
    }

    // Test 8: Uncommitted isolation and rollback
    {
        let engine = factory().await;
        let tx1 = TxId::new(70);
        setup_step(suite, engine.put(tx1, b"uncommitted_key", b"val").await)?;
        match engine.get(b"uncommitted_key").await {
            Ok(None) => {}
            Ok(Some(val)) => {
                return Err(ConformanceFailure::new(
                    suite,
                    "uncommitted_isolation",
                    format!("uncommitted key visible before commit: {val:?}"),
                ))
            }
            Err(e) => {
                return Err(ConformanceFailure::new(
                    suite,
                    "uncommitted_isolation",
                    format!("get failed: {e:?}"),
                ))
            }
        }

        setup_step(suite, engine.rollback(tx1).await)?;
        // Commit nach Rollback darf Ok (No-op) oder Err liefern; geprüft wird nur die Sichtbarkeit.
        let _commit_after_rollback = engine.commit(tx1).await;
        match engine.get(b"uncommitted_key").await {
            Ok(None) => {}
            Ok(Some(val)) => {
                return Err(ConformanceFailure::new(
                    suite,
                    "uncommitted_isolation",
                    format!("rolled back key visible after commit: {val:?}"),
                ))
            }
            Err(e) => {
                return Err(ConformanceFailure::new(
                    suite,
                    "uncommitted_isolation",
                    format!("get failed: {e:?}"),
                ))
            }
        }
    }

    // Test 9: Ein Snapshot behält seinen Stand über Überschreiben und Löschen (MVCC)
    {
        let engine = factory().await;
        let case = "snapshot_history";
        let tx1 = TxId::new(80);
        setup_step(suite, engine.put(tx1, b"mvcc", b"old").await)?;
        setup_step(suite, engine.commit(tx1).await)?;
        let seq = setup_step(suite, engine.last_seq_no().await)?;

        let tx2 = TxId::new(81);
        setup_step(suite, engine.put(tx2, b"mvcc", b"new").await)?;
        setup_step(suite, engine.commit(tx2).await)?;
        let after_overwrite = setup_step(suite, engine.get_at_seq(b"mvcc", seq).await)?;

        let tx3 = TxId::new(82);
        setup_step(suite, engine.delete(tx3, b"mvcc").await)?;
        setup_step(suite, engine.commit(tx3).await)?;
        let after_delete = setup_step(suite, engine.get_at_seq(b"mvcc", seq).await)?;

        for (stage, got) in [("overwrite", after_overwrite), ("delete", after_delete)] {
            if got.as_deref() != Some(b"old".as_slice()) {
                return Err(ConformanceFailure::new(
                    suite,
                    case,
                    format!("snapshot after {stage} returned {got:?}"),
                ));
            }
        }
    }

    // Test 10: `put_if_absent` überschreibt weder Vorgemerktes noch Bestätigtes
    {
        let engine = factory().await;
        let case = "put_if_absent";
        let tx1 = TxId::new(90);
        let first = setup_step(suite, engine.put_if_absent(tx1, b"once", b"v1").await)?;
        let staged = setup_step(suite, engine.put_if_absent(tx1, b"once", b"v2").await)?;
        setup_step(suite, engine.commit(tx1).await)?;
        let tx2 = TxId::new(91);
        let committed = setup_step(suite, engine.put_if_absent(tx2, b"once", b"v3").await)?;
        setup_step(suite, engine.commit(tx2).await)?;
        let value = setup_step(suite, engine.get(b"once").await)?;
        if !first || staged || committed || value.as_deref() != Some(b"v1".as_slice()) {
            return Err(ConformanceFailure::new(
                suite,
                case,
                format!("first={first} staged={staged} committed={committed} value={value:?}"),
            ));
        }
    }

    // Test 11: Verdrehte Scan-Grenzen liefern nichts (oder einen Fehler), nie Treffer
    {
        let engine = factory().await;
        let tx = TxId::new(95);
        setup_step(suite, engine.put(tx, b"b", b"1").await)?;
        setup_step(suite, engine.commit(tx).await)?;
        let start = std::ops::Bound::Excluded(b"c".as_slice());
        let end = std::ops::Bound::Excluded(b"a".as_slice());
        if let Ok(hits) = engine.scan(start, end, None).await {
            if !hits.is_empty() {
                return Err(ConformanceFailure::new(
                    suite,
                    "inverted_range",
                    format!("inverted bounds returned {hits:?}"),
                ));
            }
        }
    }

    Ok(())
}
