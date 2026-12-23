//! Tests für `CollectionHandle::upsert_batch` (`B-751`, `D-208 §3.4`).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod support;

use contextra_engine::{ExpectedVersion, SearchQuery, WriteOutcome, MAX_BATCH_DOCS};
use contextra_testkit::crash_vfs::{CrashPolicy, ErrKind};
use contextra_types::{ContextraError, TenantId};
use support::*;

#[tokio::test]
async fn upsert_batch_differenztest_gegen_einzel_upserts() {
    let dir_a = tempfile::tempdir().unwrap();
    let dir_b = tempfile::tempdir().unwrap();
    let (_engine_a, col_a) = open_with(disk_cfg(dir_a.path())).await;
    let (_engine_b, col_b) = open_with(disk_cfg(dir_b.path())).await;

    let writes: Vec<_> = (0..10)
        .map(|i| {
            write(
                &format!("doc-{i:02}"),
                &format!("apfel birne doc {i}"),
                1,
                ExpectedVersion::Any,
            )
        })
        .collect();

    let batch_outcomes = col_a.upsert_batch(writes.clone()).await.unwrap();
    assert_eq!(batch_outcomes.len(), 10);

    let mut single_outcomes = Vec::with_capacity(10);
    for w in writes {
        single_outcomes.push(col_b.upsert(w).await.unwrap());
    }

    for (b_out, s_out) in batch_outcomes.iter().zip(&single_outcomes) {
        match (b_out, s_out) {
            (
                WriteOutcome::Committed { version: bv, .. },
                WriteOutcome::Committed { version: sv, .. },
            ) => assert_eq!(bv, sv),
            _ => panic!("erwartet Committed: {b_out:?} vs {s_out:?}"),
        }
    }

    for i in 0..10 {
        let dk = key(&format!("doc-{i:02}"));
        let da = col_a
            .get(&dk, &principal(), Default::default())
            .await
            .unwrap();
        let db = col_b
            .get(&dk, &principal(), Default::default())
            .await
            .unwrap();
        assert_eq!(da.chunks.len(), db.chunks.len());
        assert_eq!(da.chunks[0].text, db.chunks[0].text);
    }

    let mut q = SearchQuery::new(TenantId::SYSTEM, 10);
    q.text = Some("apfel".into());
    let ra = col_a.search(q.clone()).await.unwrap();
    let rb = col_b.search(q).await.unwrap();
    assert_eq!(ra.hits.len(), rb.hits.len());
    assert_eq!(ra.hits.len(), 10);
}

#[tokio::test]
async fn upsert_batch_alles_oder_nichts_duplikat_und_limit() {
    let dir = tempfile::tempdir().unwrap();
    let (_engine, col) = open_with(disk_cfg(dir.path())).await;

    // 1. Alles-oder-nichts: zweites Dokument hat unerfüllbares `Exactly(5)`
    let err = col
        .upsert_batch(vec![
            write("d0", "eins", 1, ExpectedVersion::Absent),
            write(
                "d1",
                "zwei",
                1,
                ExpectedVersion::Exactly(contextra_types::KeyVersion::try_new(5).unwrap()),
            ),
        ])
        .await
        .unwrap_err();
    assert!(matches!(err, ContextraError::Conflict(_)));
    assert!(matches!(
        col.get(&key("d0"), &principal(), Default::default()).await,
        Err(ContextraError::NotFound(_))
    ));

    // 2. Duplikat-doc_key im Batch wird deterministisch abgelehnt
    let err = col
        .upsert_batch(vec![
            write("dup", "eins", 1, ExpectedVersion::Any),
            write("dup", "zwei", 1, ExpectedVersion::Any),
        ])
        .await
        .unwrap_err();
    assert!(matches!(err, ContextraError::InvalidInput(_)));

    // 3. > MAX_BATCH_DOCS (64) wird abgelehnt
    let too_many: Vec<_> = (0..=MAX_BATCH_DOCS)
        .map(|i| write(&format!("k-{i}"), "x", 1, ExpectedVersion::Any))
        .collect();
    let err = col.upsert_batch(too_many).await.unwrap_err();
    assert!(matches!(err, ContextraError::InvalidInput(_)));
}

#[tokio::test]
async fn upsert_batch_idempotenz_ein_commit_und_crash_praefix() {
    let (vfs, dir) = fresh_vfs(0x751);
    let (engine, col) = open_with(crash_cfg(&vfs, dir.path())).await;

    let writes: Vec<_> = (0..8)
        .map(|i| {
            write(
                &format!("id-{i}"),
                &format!("inhalt {i}"),
                1,
                ExpectedVersion::Any,
            )
        })
        .collect();

    let out1 = col.upsert_batch(writes.clone()).await.unwrap();
    let seqs: Vec<_> = out1
        .iter()
        .map(|o| match o {
            WriteOutcome::Committed { seq, .. } => *seq,
            other => panic!("erwartet Committed, erhalten: {other:?}"),
        })
        .collect();
    // Alle 8 Dokumente teilen sich exakt denselben CommitSeq (1 Commit je Batch).
    assert!(seqs.windows(2).all(|w| w[0] == w[1]));

    // Idempotenz: zweiter identischer Aufruf liefert Unchanged ohne neuen Commit.
    let out2 = col.upsert_batch(writes).await.unwrap();
    assert!(out2
        .iter()
        .all(|o| matches!(o, WriteOutcome::Unchanged { version: 1 })));

    // Crash-Präfix: zweiter Batch schlägt bei WAL-Sync fehl → nach Neustart entweder
    // komplett sichtbar oder gar nicht sichtbar (hier: gar nicht sichtbar, Batch 1 intakt).
    vfs.fail_sync(dir.path(), 0, ErrKind::Io);
    let batch2: Vec<_> = (0..4)
        .map(|i| write(&format!("crash-{i}"), "verloren", 1, ExpectedVersion::Any))
        .collect();
    assert!(col.upsert_batch(batch2).await.is_err());
    drop(col);
    drop(engine);

    let after = vfs.restart(CrashPolicy::DropUnsynced);
    let (_engine2, col2) = reopen(crash_cfg(&after, dir.path())).await;
    for i in 0..8 {
        let doc = col2
            .get(&key(&format!("id-{i}")), &principal(), Default::default())
            .await
            .unwrap();
        assert_eq!(doc.chunks[0].text, format!("inhalt {i} 0"));
    }
    let crash_vis: Vec<bool> = {
        let mut v = Vec::new();
        for i in 0..4 {
            v.push(
                col2.get(
                    &key(&format!("crash-{i}")),
                    &principal(),
                    Default::default(),
                )
                .await
                .is_ok(),
            );
        }
        v
    };
    assert!(
        crash_vis.iter().all(|&x| !x) || crash_vis.iter().all(|&x| x),
        "Crash-Präfix verletzt: {crash_vis:?}"
    );
}
