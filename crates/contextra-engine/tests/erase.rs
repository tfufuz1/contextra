//! `erase` über den Löschkern des Stores (engine `PLAN.md` Schritt 1, `EN-1`, SPEC §5.5).
//!
//! Stufen nach `D-101`: `retired` (Retire-Commit), `gated` (für alle Lesewege unsichtbar,
//! auch nach Neustart), `purged` (Bytes aus allen aktiven Dateien entfernt, belegt durch
//! Scanner-Nachweise).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use contextra_engine::{EraseStage, EraseTarget, ExpectedVersion};
use contextra_types::{AwaitLevel, ChunkSlot, ContextraError, GenerationId};
use support::*;

const CANARY: &str = "zzcanary4711";

fn files_containing(dir: &std::path::Path, needle: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                stack.push(p);
            } else if std::fs::read(&p)
                .unwrap()
                .windows(needle.len())
                .any(|w| w == needle)
            {
                out.push(p.display().to_string());
            }
        }
    }
    out
}

/// `EN-1`: Eine Slot-Löschung bleibt nach dem Neustart wirksam (früher nur RAM-Sperre).
#[tokio::test]
async fn erase_slots_survives_reopen() {
    let dir = tempfile::tempdir().unwrap();
    {
        let (engine, col) = open_with(disk_cfg(dir.path())).await;
        col.insert(write("doc", "teil", 3, ExpectedVersion::Absent))
            .await
            .unwrap();
        let out = col
            .erase(
                EraseTarget::Slots {
                    gen: GenerationId(0),
                    slots: vec![ChunkSlot(0)],
                },
                AwaitLevel::Gated,
            )
            .await
            .unwrap();
        assert_eq!(out.stage, EraseStage::Gated);
        assert_eq!(out.affected_slots, 1);
        assert_eq!(texts(&col, "doc").await.unwrap(), ["teil 1", "teil 2"]);
        drop(col);
        engine.close().await.unwrap();
    }
    let (engine, col) = reopen(disk_cfg(dir.path())).await;
    assert_eq!(texts(&col, "doc").await.unwrap(), ["teil 1", "teil 2"]);
    drop(col);
    engine.close().await.unwrap();
}

/// Eine Slot-Löschung auf einen nicht lebenden Slot wird abgewiesen und sperrt nichts.
#[tokio::test]
async fn erase_dead_slot_is_rejected_and_blocks_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    col.insert(write("doc", "teil", 2, ExpectedVersion::Absent))
        .await
        .unwrap();
    let res = col
        .erase(
            EraseTarget::Slots {
                gen: GenerationId(0),
                slots: vec![ChunkSlot(99)],
            },
            AwaitLevel::Gated,
        )
        .await;
    assert!(
        matches!(res, Err(ContextraError::InvalidInput(_))),
        "{res:?}"
    );
    assert_eq!(texts(&col, "doc").await.unwrap().len(), 2);
    drop(col);
    engine.close().await.unwrap();
}

/// `erase(Document, Purged)`: Die Bytes sind aus allen Dateien des Stores entfernt, der
/// Nachbar bleibt unberührt, nach dem Neustart ist nichts mehr auffindbar.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn erase_document_purged_removes_bytes() {
    let dir = tempfile::tempdir().unwrap();
    {
        let (engine, col) = open_with(disk_cfg(dir.path())).await;
        col.insert(write("doc", CANARY, 2, ExpectedVersion::Absent))
            .await
            .unwrap();
        col.insert(write("keep", "nachbar", 1, ExpectedVersion::Absent))
            .await
            .unwrap();
        let out = col
            .erase(
                EraseTarget::Document {
                    doc_key: key("doc"),
                },
                AwaitLevel::Purged,
            )
            .await
            .unwrap();
        assert_eq!(out.stage, EraseStage::Purged);
        assert_eq!(out.affected_slots, 2);
        drop(col);
        engine.close().await.unwrap();
    }
    let hits = files_containing(dir.path(), CANARY.as_bytes());
    assert!(hits.is_empty(), "Canary nach Purged in {hits:?}");
    let (engine, col) = reopen(disk_cfg(dir.path())).await;
    assert!(texts(&col, "doc").await.is_none());
    assert_eq!(texts(&col, "keep").await.unwrap(), ["nachbar 0"]);
    drop(col);
    engine.close().await.unwrap();
}

/// `AwaitLevel::Accepted` meldet ehrlich `retired`: Nur der Retire-Commit ist dauerhaft.
#[tokio::test]
async fn erase_accepted_reports_retired() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    col.insert(write("doc", "teil", 1, ExpectedVersion::Absent))
        .await
        .unwrap();
    let out = col
        .erase(
            EraseTarget::Document {
                doc_key: key("doc"),
            },
            AwaitLevel::Accepted,
        )
        .await
        .unwrap();
    assert_eq!(out.stage, EraseStage::Retired);
    assert!(texts(&col, "doc").await.is_none());
    drop(col);
    engine.close().await.unwrap();
}

async fn erase_gated(col: &contextra_engine::CollectionHandle, slots: &[u32]) {
    col.erase(
        EraseTarget::Slots {
            gen: GenerationId(0),
            slots: slots.iter().map(|&s| ChunkSlot(s)).collect(),
        },
        AwaitLevel::Gated,
    )
    .await
    .unwrap();
}

/// `EX-01`: Nach einer Teil-Löschung bleibt das Dokument ersetzbar, löschbar und erasebar.
#[tokio::test]
async fn erase_slots_then_delete_and_upsert_succeed() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    for doc in ["ersetzen", "loeschen", "erasen"] {
        col.insert(write(doc, "teil", 2, ExpectedVersion::Absent))
            .await
            .unwrap();
    }
    erase_gated(&col, &[0, 2, 4]).await;

    col.upsert(write("ersetzen", "teil", 2, ExpectedVersion::Any))
        .await
        .unwrap();
    assert_eq!(
        texts(&col, "ersetzen").await.unwrap(),
        ["teil 0", "teil 1"],
        "derselbe Inhalt stellt den gelöschten Chunk wieder her"
    );
    col.delete(&key("loeschen"), ExpectedVersion::Any)
        .await
        .unwrap();
    col.erase(
        EraseTarget::Document {
            doc_key: key("erasen"),
        },
        AwaitLevel::Gated,
    )
    .await
    .unwrap();
    assert!(texts(&col, "loeschen").await.is_none());
    assert!(texts(&col, "erasen").await.is_none());
    drop(col);
    engine.close().await.unwrap();
}

/// `EX-01`: Sind alle Slots eines Dokuments gelöscht, gilt das Dokument als gelöscht,
/// auch nach dem Neustart, und der Schlüssel ist wieder frei.
#[tokio::test]
async fn erase_all_slots_leaves_deletable_doc() {
    let dir = tempfile::tempdir().unwrap();
    {
        let (engine, col) = open_with(disk_cfg(dir.path())).await;
        col.insert(write("doc", "alt", 2, ExpectedVersion::Absent))
            .await
            .unwrap();
        erase_gated(&col, &[0, 1]).await;
        assert!(texts(&col, "doc").await.is_none());
        drop(col);
        engine.close().await.unwrap();
    }
    let (engine, col) = reopen(disk_cfg(dir.path())).await;
    assert!(texts(&col, "doc").await.is_none());
    col.insert(write("doc", "neu", 1, ExpectedVersion::Absent))
        .await
        .unwrap();
    assert_eq!(texts(&col, "doc").await.unwrap(), ["neu 0"]);
    drop(col);
    engine.close().await.unwrap();
}

/// `EX-03`: Die Compaction nummeriert die Slots neu. Sperrbits der alten Generation
/// dürfen danach keinen lebenden Slot verbergen.
#[tokio::test]
async fn gate_survives_cutover() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    col.insert(write("a", "teil", 2, ExpectedVersion::Absent))
        .await
        .unwrap();
    col.insert(write("b", "bleibt", 1, ExpectedVersion::Absent))
        .await
        .unwrap();
    erase_gated(&col, &[0]).await;
    engine
        .storage()
        .compact_collection(contextra_types::TenantId::SYSTEM, col.col_id())
        .await
        .unwrap();
    assert_eq!(texts(&col, "a").await.unwrap(), ["teil 1"]);
    assert_eq!(texts(&col, "b").await.unwrap(), ["bleibt 0"]);
    assert_eq!(text_hits(&col, "teil").await, vec![key("a")]);
    drop(col);
    engine.close().await.unwrap();
}

/// `EX-05`: Nach `delete` und Neuanlage darf eine alte Version nicht wieder passen.
#[tokio::test]
async fn version_never_reused_after_delete() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    col.insert(write("doc", "alt", 1, ExpectedVersion::Absent))
        .await
        .unwrap();
    col.delete(&key("doc"), ExpectedVersion::Any).await.unwrap();
    col.insert(write("doc", "neu", 1, ExpectedVersion::Absent))
        .await
        .unwrap();
    let res = col
        .upsert(write(
            "doc",
            "veraltet",
            1,
            ExpectedVersion::Exactly(contextra_types::KeyVersion::try_new(1).unwrap()),
        ))
        .await;
    assert!(matches!(res, Err(ContextraError::Conflict(_))), "{res:?}");
    drop(col);
    engine.close().await.unwrap();
}

/// `EX-05`: Ein nach `delete` neu angelegtes Dokument bleibt änderbar und löschbar.
#[tokio::test]
async fn recreated_doc_stays_writable() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    col.insert(write("doc", "alt", 1, ExpectedVersion::Absent))
        .await
        .unwrap();
    col.delete(&key("doc"), ExpectedVersion::Any).await.unwrap();
    let out = col
        .insert(write("doc", "neu", 1, ExpectedVersion::Absent))
        .await
        .unwrap();
    let contextra_engine::WriteOutcome::Committed { version, .. } = out else {
        panic!("{out:?}");
    };
    col.upsert(write(
        "doc",
        "neuer",
        1,
        ExpectedVersion::Exactly(contextra_types::KeyVersion::try_new(version).unwrap()),
    ))
    .await
    .unwrap();
    col.delete(&key("doc"), ExpectedVersion::Any).await.unwrap();
    drop(col);
    engine.close().await.unwrap();
}

/// Die Compaction schreibt Manifeste neu; danach bleiben die Dokumente änderbar.
#[tokio::test]
async fn doc_stays_writable_after_cutover() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    col.insert(write("doc", "alt", 1, ExpectedVersion::Absent))
        .await
        .unwrap();
    engine
        .storage()
        .compact_collection(contextra_types::TenantId::SYSTEM, col.col_id())
        .await
        .unwrap();
    col.upsert(write("doc", "neu", 1, ExpectedVersion::Any))
        .await
        .unwrap();
    drop(col);
    engine.close().await.unwrap();
}

/// `D-158` & `SPEC-HO A1a/A1b`: `purge_retired` entfernt weich gelöschte Dokumente und
/// überschriebene Fassungen physisch; `erasure_marks` und `erase_with_marks` liefern opake Marken.
#[tokio::test]
async fn purge_retired_removes_soft_deleted_and_overwritten_versions() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;

    col.insert(write("doc-upd", "altfassung", 1, ExpectedVersion::Absent))
        .await
        .unwrap();
    col.upsert(write("doc-upd", "neufassung", 1, ExpectedVersion::Any))
        .await
        .unwrap();
    col.insert(write(
        "doc-del",
        "weichgeloescht",
        1,
        ExpectedVersion::Absent,
    ))
    .await
    .unwrap();
    col.delete(&key("doc-del"), ExpectedVersion::Any)
        .await
        .unwrap();

    let all_retired = col.erasure_marks(None).await.unwrap();
    assert_eq!(all_retired.len(), 2);
    let for_upd = col.erasure_marks(Some(&key("doc-upd"))).await.unwrap();
    assert_eq!(for_upd.len(), 2);

    let outcome = col.purge_retired().await.unwrap();
    assert_eq!(outcome.stage, EraseStage::Purged);
    assert_eq!(outcome.affected_slots, 2);
    assert!(col.erasure_marks(None).await.unwrap().is_empty());
    assert!(texts(&col, "doc-upd").await.is_some());
    assert!(texts(&col, "doc-del").await.is_none());

    // `erase_with_marks` deckt auch kurze Texte (< 8 Byte) ab und sammelt nach Retire.
    col.insert(write("short-doc", "abc", 1, ExpectedVersion::Absent))
        .await
        .unwrap();
    let (erased, marks) = col
        .erase_with_marks(key("short-doc"), AwaitLevel::Purged)
        .await
        .unwrap();
    assert_eq!(erased.stage, EraseStage::Purged);
    // Text, Dokumentschlüssel und URI (`D-222` Nr. 1).
    assert_eq!(marks.len(), 3);
    let (_files, _bytes, occ) = marks.scan_dir(dir.path()).unwrap();
    assert_eq!(occ, 0);

    drop(col);
    engine.close().await.unwrap();
}

/// `SPEC-HO A1b`: Ein `upsert`, das vor dem Retire-Commit noch gewinnt, wird von
/// `erase_with_marks` ebenfalls in den Marken erfasst.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn upsert_between_marks_and_erase_is_covered() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    col.insert(write("race-doc", "erstfassung", 1, ExpectedVersion::Absent))
        .await
        .unwrap();
    // Zweite Fassung direkt vor erase_with_marks -> beide Fassungen müssen in den Marken landen.
    col.upsert(write("race-doc", "zweitfassung", 1, ExpectedVersion::Any))
        .await
        .unwrap();
    let (outcome, marks) = col
        .erase_with_marks(key("race-doc"), AwaitLevel::Purged)
        .await
        .unwrap();
    assert_eq!(outcome.stage, EraseStage::Purged);
    // Beide Fassungen, dazu Dokumentschlüssel und URI (`D-222` Nr. 1).
    assert_eq!(marks.len(), 4, "beide Fassungen müssen markiert sein");
    let (_files, _bytes, occ) = marks.scan_dir(dir.path()).unwrap();
    assert_eq!(occ, 0);
    drop(col);
    engine.close().await.unwrap();
}

/// H1 für `purge`: `purge_retired_with_marks` sammelt die Marken aus demselben Scan
/// wie die zu löschenden Keys, sodass kein dazwischenliegendes `upsert` ungeprüft bleibt.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn purge_retired_with_marks_covers_all_retired_versions() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    col.insert(write(
        "purge-doc",
        "alte-geheime-fassung-1",
        1,
        ExpectedVersion::Absent,
    ))
    .await
    .unwrap();
    col.upsert(write(
        "purge-doc",
        "aktuelle-fassung-2",
        1,
        ExpectedVersion::Any,
    ))
    .await
    .unwrap();

    let (outcome, marks) = col.purge_retired_with_marks().await.unwrap();
    assert_eq!(outcome.stage, EraseStage::Purged);
    assert_eq!(outcome.affected_slots, 1);
    assert_eq!(marks.len(), 1);
    let (_files, _bytes, occ) = marks.scan_dir(dir.path()).unwrap();
    assert_eq!(occ, 0);

    drop(col);
    engine.close().await.unwrap();
}

/// Wartet, bis `doc` für Lesewege verschwunden ist (Retire sichtbar), höchstens 10 s.
async fn bis_ausgeblendet(col: &contextra_engine::CollectionHandle, doc: &str) {
    for _ in 0..10_000 {
        if texts(col, doc).await.is_none() {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(1)).await;
    }
    panic!("{doc} wurde nie ausgeblendet");
}

/// Ein bestätigter `upsert` nach dem Ausblenden darf nicht im Purge verloren gehen (`B-706`, `D-197`).
/// Die Schleife prüft die Nachbedingung: lesbar, und ein weiterer `upsert` gelingt.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn upsert_waehrend_erase_geht_nicht_verloren() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    for i in 0..500 {
        col.insert(write(
            &format!("fuell{i}"),
            "fuell",
            1,
            ExpectedVersion::Absent,
        ))
        .await
        .unwrap();
    }
    for runde in 0..100 {
        let doc = format!("ziel{runde}");
        col.insert(write(&doc, "alt", 2, ExpectedVersion::Absent))
            .await
            .unwrap();
        let eraser = col.clone();
        let k = key(&doc);
        let erase =
            tokio::spawn(async move { eraser.erase_with_marks(k, AwaitLevel::Purged).await });
        bis_ausgeblendet(&col, &doc).await;
        col.upsert(write(&doc, "neu", 2, ExpectedVersion::Any))
            .await
            .unwrap_or_else(|e| panic!("runde {runde}: upsert nach Ausblenden: {e}"));
        let (_, _marks) = erase.await.unwrap().unwrap();
        assert_eq!(
            texts(&col, &doc).await,
            Some(vec!["neu 0".to_string(), "neu 1".to_string()]),
            "runde {runde}: bestätigter upsert ist verloren"
        );
        col.upsert(write(&doc, "dritt", 1, ExpectedVersion::Any))
            .await
            .unwrap_or_else(|e| panic!("runde {runde}: weiterer upsert: {e}"));
    }
    drop(col);
    engine.close().await.unwrap();
    let (engine, col) = reopen(disk_cfg(dir.path())).await;
    col.upsert(write("ziel0", "nach", 1, ExpectedVersion::Any))
        .await
        .unwrap();
    drop(col);
    engine.close().await.unwrap();
}

/// Wie oben, aber der Purge läuft über `purge_retired_with_marks` nach einem `delete`.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn upsert_waehrend_purge_retired_geht_nicht_verloren() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    for i in 0..500 {
        col.insert(write(
            &format!("fuell{i}"),
            "fuell",
            1,
            ExpectedVersion::Absent,
        ))
        .await
        .unwrap();
    }
    for runde in 0..100 {
        let doc = format!("ziel{runde}");
        col.insert(write(&doc, "alt", 2, ExpectedVersion::Absent))
            .await
            .unwrap();
        col.delete(&key(&doc), ExpectedVersion::Any).await.unwrap();
        let purger = col.clone();
        let purge = tokio::spawn(async move { purger.purge_retired_with_marks().await });
        let up = tokio::time::timeout(
            std::time::Duration::from_secs(20),
            col.upsert(write(&doc, "neu", 2, ExpectedVersion::Any)),
        )
        .await
        .unwrap_or_else(|_| panic!("runde {runde}: upsert hängt"));
        up.unwrap_or_else(|e| panic!("runde {runde}: upsert während Purge: {e}"));
        let (_, _marks) = purge.await.unwrap().unwrap();
        assert_eq!(
            texts(&col, &doc).await,
            Some(vec!["neu 0".to_string(), "neu 1".to_string()]),
            "runde {runde}: bestätigter upsert ist verloren"
        );
    }
    drop(col);
    engine.close().await.unwrap();
}
