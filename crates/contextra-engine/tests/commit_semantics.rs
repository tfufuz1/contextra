//! Klasse T (altes Transaktions-API) nach Wurzel-PLAN Anhang C, engine `PLAN.md` Schritt 8.
//!
//! Das Alt-API (`begin_transaction`, Staging, Kompensation) gibt es nicht mehr (`D-118`);
//! die Tests sind auf das Verhalten von `submit_commit` abgebildet, nicht übersetzt:
//!
//! | Alt-Datei | Nachfolger |
//! | --- | --- |
//! | `snapshot_isolation_fcw` | `st36_lost_update_rejected`, `disjoint_documents_both_commit` |
//! | `invariant_isolation` | `readers_never_see_a_torn_document` (Snapshot-Pin) |
//! | `tx_fault_injection` | `t_out_wal_fsync_eio_is_outcome_unknown_and_poisons` (`T-OUT-1…4`) |
//! | `tx_recovery_and_erasure` | `erase_document_survives_restart` |
//! | `multi_index_transaction` | `one_commit_updates_every_view` (I-5) |
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod support;

use std::sync::Arc;

use contextra_engine::{EraseTarget, ExpectedVersion};
use contextra_testkit::crash_vfs::{CrashPolicy, ErrKind};
use contextra_types::{ContextraError, ErrorClass};
use support::*;

/// `ST-36`: Zwei Schreiber mit derselben erwarteten Version; genau einer gewinnt,
/// der andere bekommt `Conflict` ohne stilles Retry.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn st36_lost_update_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    col.insert(write("doc", "alt", 1, ExpectedVersion::Absent))
        .await
        .unwrap();
    let v = col
        .get(&key("doc"), &principal(), Default::default())
        .await
        .unwrap()
        .version;

    let col = Arc::new(col);
    let tasks: Vec<_> = ["a", "b", "c", "d"]
        .into_iter()
        .map(|tag| {
            let col = Arc::clone(&col);
            tokio::spawn(async move {
                col.upsert(write(
                    "doc",
                    tag,
                    1,
                    ExpectedVersion::Exactly(contextra_types::KeyVersion::try_new(v).unwrap()),
                ))
                .await
            })
        })
        .collect();
    let mut ok = 0;
    for t in tasks {
        match t.await.unwrap() {
            Ok(_) => ok += 1,
            Err(ContextraError::Conflict(_)) => {}
            Err(e) => panic!("unerwarteter Fehler: {e}"),
        }
    }
    assert_eq!(ok, 1, "genau ein Gewinner");
    let after = col
        .get(&key("doc"), &principal(), Default::default())
        .await
        .unwrap();
    assert_eq!(after.version, v + 1);
    drop(col);
    engine.close().await.unwrap();
}

/// Disjunkte Dokumente kommen sich unter Snapshot-Isolation nicht in die Quere.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn disjoint_documents_both_commit() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    let col = Arc::new(col);
    let tasks: Vec<_> = (0..8)
        .map(|i| {
            let col = Arc::clone(&col);
            tokio::spawn(async move {
                col.insert(write(&format!("d{i}"), "neu", 2, ExpectedVersion::Absent))
                    .await
            })
        })
        .collect();
    for t in tasks {
        t.await.unwrap().unwrap();
    }
    for i in 0..8 {
        assert_eq!(texts(&col, &format!("d{i}")).await.unwrap().len(), 2);
    }
    drop(col);
    engine.close().await.unwrap();
}

/// Leser sehen ein Dokument immer in genau einer Fassung, auch während ein Schreiber
/// es fortlaufend ersetzt (Snapshot-Pin je Lesevorgang).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn readers_never_see_a_torn_document() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    col.insert(write("doc", "v0", 4, ExpectedVersion::Absent))
        .await
        .unwrap();
    let col = Arc::new(col);
    let writer = {
        let col = Arc::clone(&col);
        tokio::spawn(async move {
            for i in 1..=40 {
                col.upsert(write("doc", &format!("v{i}"), 4, ExpectedVersion::Any))
                    .await
                    .unwrap();
            }
        })
    };
    while !writer.is_finished() {
        let chunks = texts(&col, "doc").await.expect("Dokument verschwand");
        assert_eq!(chunks.len(), 4, "{chunks:?}");
        let tag = chunks[0].split(' ').next().unwrap().to_string();
        assert!(
            chunks
                .iter()
                .all(|c| c.split(' ').next() == Some(tag.as_str())),
            "zerrissene Fassung: {chunks:?}"
        );
        tokio::task::yield_now().await;
    }
    writer.await.unwrap();
    drop(col);
    engine.close().await.unwrap();
}

/// `T-OUT-1…4` (`D-89`, R-10): EIO beim WAL-`fsync` meldet `DurabilityOutcomeUnknown`,
/// der Store ist danach vergiftet und nimmt keinen weiteren Commit an; nach dem Neustart
/// ist das Dokument ganz da oder ganz weg, ohne Geisttreffer.
#[tokio::test]
async fn t_out_wal_fsync_eio_is_outcome_unknown_and_poisons() {
    let (vfs, dir) = fresh_vfs(0x7007);
    let (engine, col) = open_with(crash_cfg(&vfs, dir.path())).await;
    vfs.fail_sync(dir.path(), 0, ErrKind::Io);

    let first = col
        .insert(write("doc", "neu", 2, ExpectedVersion::Absent))
        .await;
    let err = first.expect_err("Commit trotz EIO bestätigt");
    assert_eq!(err.class(), ErrorClass::OutcomeUnknown, "{err:?}");

    let syncs_before = vfs.last_ops().len();
    let second = col
        .insert(write("other", "neu", 1, ExpectedVersion::Absent))
        .await;
    assert!(second.is_err(), "Commit nach Vergiftung angenommen");
    assert!(
        !matches!(second, Err(ContextraError::Conflict(_))),
        "{second:?}"
    );
    assert_eq!(
        vfs.last_ops().len(),
        syncs_before,
        "nach vergiftetem fsync folgt keine weitere I/O (kein Retry)"
    );
    drop(col);
    drop(engine);

    let after = vfs.restart(CrashPolicy::DropUnsynced);
    let (engine, col) = reopen(crash_cfg(&after, dir.path())).await;
    let doc = texts(&col, "doc").await;
    let hit = text_hits(&col, "neu").await.contains(&key("doc"));
    assert_eq!(
        doc.is_some(),
        hit,
        "Geisttreffer oder unauffindbar: {doc:?}"
    );
    if let Some(chunks) = doc {
        assert_eq!(chunks.len(), 2, "Teilzustand {chunks:?}");
    }
    assert!(texts(&col, "other").await.is_none());
    drop(col);
    engine.close().await.unwrap();
}

/// Neustart nach `erase(Document)`: weder lesbar noch auffindbar.
#[tokio::test]
async fn erase_document_survives_restart() {
    let dir = tempfile::tempdir().unwrap();
    {
        let (engine, col) = open_with(disk_cfg(dir.path())).await;
        col.insert(write("doc", "neu", 3, ExpectedVersion::Absent))
            .await
            .unwrap();
        col.insert(write("keep", "alt", 1, ExpectedVersion::Absent))
            .await
            .unwrap();
        col.erase(
            EraseTarget::Document {
                doc_key: key("doc"),
            },
            contextra_types::AwaitLevel::Gated,
        )
        .await
        .unwrap();
        assert!(texts(&col, "doc").await.is_none());
        drop(col);
        engine.close().await.unwrap();
    }
    let (engine, col) = reopen(disk_cfg(dir.path())).await;
    assert!(texts(&col, "doc").await.is_none());
    assert!(text_hits(&col, "neu").await.is_empty());
    assert_eq!(vector_hits(&col).await, vec![key("keep")]);
    drop(col);
    engine.close().await.unwrap();
}

/// I-5: Ein Commit ändert Manifest, Text- und Vektorsicht gemeinsam, beim Einfügen wie beim
/// Löschen, vor und nach dem Neustart.
#[tokio::test]
async fn one_commit_updates_every_view() {
    let dir = tempfile::tempdir().unwrap();
    {
        let (engine, col) = open_with(disk_cfg(dir.path())).await;
        col.insert(write("a", "neu", 2, ExpectedVersion::Absent))
            .await
            .unwrap();
        col.insert(write("b", "neu", 2, ExpectedVersion::Absent))
            .await
            .unwrap();
        assert_eq!(text_hits(&col, "neu").await, vec![key("a"), key("b")]);
        assert_eq!(vector_hits(&col).await, vec![key("a"), key("b")]);
        col.delete(&key("a"), ExpectedVersion::Any).await.unwrap();
        assert_eq!(text_hits(&col, "neu").await, vec![key("b")]);
        assert_eq!(vector_hits(&col).await, vec![key("b")]);
        drop(col);
        engine.close().await.unwrap();
    }
    let (engine, col) = reopen(disk_cfg(dir.path())).await;
    assert!(texts(&col, "a").await.is_none());
    assert_eq!(text_hits(&col, "neu").await, vec![key("b")]);
    assert_eq!(vector_hits(&col).await, vec![key("b")]);
    drop(col);
    engine.close().await.unwrap();
}

/// EX-23: Upsert mit nachgereichtem Vektor bei gleichem Inhalt darf nicht `Unchanged` sein.
#[tokio::test]
async fn late_vector_is_not_noop() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;

    let mut w = write("doc", "inhalt ohne vektor", 1, ExpectedVersion::Absent);
    w.chunks[0].vector = None;
    let first = col.insert(w.clone()).await.unwrap();
    assert!(matches!(
        first,
        contextra_engine::WriteOutcome::Committed { .. }
    ));
    assert!(vector_hits(&col).await.is_empty());

    w.expected_version = ExpectedVersion::Any;
    w.chunks[0].vector = Some(vec![1.0, 0.0]);
    let second = col.upsert(w).await.unwrap();
    assert!(
        matches!(second, contextra_engine::WriteOutcome::Committed { .. }),
        "nachgereichter Vektor darf kein NoOp sein: {second:?}"
    );
    assert_eq!(vector_hits(&col).await, vec![key("doc")]);

    drop(col);
    engine.close().await.unwrap();
}

/// EX-25: `delete`/`upsert` parallel zu `compact_collection` mit `ExpectedVersion::Any`
/// liefert nie `Conflict` ohne echten Schreibkonflikt.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn delete_races_cutover() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    for i in 0..10 {
        col.insert(write(&format!("d{i}"), "text", 2, ExpectedVersion::Absent))
            .await
            .unwrap();
    }
    for i in 5..10 {
        col.delete(&key(&format!("d{i}")), ExpectedVersion::Any)
            .await
            .unwrap();
    }

    let storage = Arc::clone(engine.storage());
    let tenant = col.tenant();
    let col_id = col.col_id();
    let compact = tokio::spawn(async move {
        for _ in 0..5 {
            match storage.compact_collection(tenant, col_id).await {
                Ok(_) | Err(ContextraError::Conflict(_)) => {}
                Err(e) => panic!("unerwarteter Compact-Fehler: {e}"),
            }
        }
    });
    let d0_key = key("d0");
    let del = col.delete(&d0_key, ExpectedVersion::Any);
    let ups = col.upsert(write("d1", "aktualisiert", 2, ExpectedVersion::Any));
    let (c_res, d_res, u_res) = tokio::join!(compact, del, ups);
    c_res.unwrap();
    d_res.expect("delete parallel zu compact darf nicht scheitern");
    u_res.expect("upsert parallel zu compact darf nicht scheitern");

    assert!(texts(&col, "d0").await.is_none());
    assert!(texts(&col, "d1").await.is_some());
    drop(col);
    engine.close().await.unwrap();
}
