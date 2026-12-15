//! `B-703` (`D-197`): `erase` und `purge_retired` finden alle Fassungen, auch die Datensätze
//! älterer Generationen nach einer Verdichtung, ohne Vollscan mit Texten im Speicher.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use contextra_engine::{CollectionHandle, Engine, EraseStage, ExpectedVersion};
use contextra_store::lsm::SourceState;
use contextra_types::{AwaitLevel, TenantId};
use support::*;

const ALT: &str = "zzaltfassung4711";
const NEU: &str = "zzneufassung4712";
const DRITTE: &str = "zzdrittefassung4713";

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

async fn compact(engine: &Engine, col: &CollectionHandle) {
    engine
        .storage()
        .compact_collection(TenantId::SYSTEM, col.col_id())
        .await
        .unwrap();
}

fn assert_clean(dir: &std::path::Path, needles: &[&str]) {
    for n in needles {
        let hits = files_containing(dir, n.as_bytes());
        assert!(hits.is_empty(), "{n} noch in {hits:?}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn erase_nach_verdichtung_entfernt_alte_generation() {
    let dir = tempfile::tempdir().unwrap();
    {
        let (engine, col) = open_with(disk_cfg(dir.path())).await;
        col.insert(write("doc", ALT, 1, ExpectedVersion::Absent))
            .await
            .unwrap();
        col.upsert(write("doc", NEU, 1, ExpectedVersion::Any))
            .await
            .unwrap();
        compact(&engine, &col).await;
        let (out, marks) = col
            .erase_with_marks(key("doc"), AwaitLevel::Purged)
            .await
            .unwrap();
        assert_eq!(out.stage, EraseStage::Purged);
        // Zwei Datensätze in Generation 0 (alt, neu) und die Kopie in Generation 1.
        assert_eq!(out.affected_slots, 3);
        assert!(!marks.is_empty());
        drop(col);
        engine.close().await.unwrap();
        let (_, _, hits) = marks.scan_dir(dir.path()).unwrap();
        assert_eq!(hits, 0, "Marken noch auf der Platte");
    }
    assert_clean(dir.path(), &[ALT, NEU]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn erase_nach_delete_vor_verdichtung() {
    let dir = tempfile::tempdir().unwrap();
    {
        let (engine, col) = open_with(disk_cfg(dir.path())).await;
        col.insert(write("doc", ALT, 1, ExpectedVersion::Absent))
            .await
            .unwrap();
        col.insert(write("rest", "bleibt", 1, ExpectedVersion::Absent))
            .await
            .unwrap();
        col.delete(&key("doc"), ExpectedVersion::Any).await.unwrap();
        compact(&engine, &col).await;
        let (out, _) = col
            .erase_with_marks(key("doc"), AwaitLevel::Purged)
            .await
            .unwrap();
        assert_eq!(out.stage, EraseStage::Purged);
        assert!(out.affected_slots >= 1);
        assert_eq!(texts(&col, "rest").await.unwrap(), ["bleibt 0"]);
        drop(col);
        engine.close().await.unwrap();
    }
    assert_clean(dir.path(), &[ALT]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn erase_nach_zwei_verdichtungen() {
    let dir = tempfile::tempdir().unwrap();
    {
        let (engine, col) = open_with(disk_cfg(dir.path())).await;
        col.insert(write("doc", ALT, 1, ExpectedVersion::Absent))
            .await
            .unwrap();
        col.upsert(write("doc", NEU, 1, ExpectedVersion::Any))
            .await
            .unwrap();
        compact(&engine, &col).await;
        col.upsert(write("doc", DRITTE, 1, ExpectedVersion::Any))
            .await
            .unwrap();
        compact(&engine, &col).await;
        let (out, _) = col
            .erase_with_marks(key("doc"), AwaitLevel::Purged)
            .await
            .unwrap();
        assert_eq!(out.stage, EraseStage::Purged);
        drop(col);
        engine.close().await.unwrap();
    }
    assert_clean(dir.path(), &[ALT, NEU, DRITTE]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn erase_nach_neustart_zwischen_verdichtung_und_erase() {
    let dir = tempfile::tempdir().unwrap();
    {
        let (engine, col) = open_with(disk_cfg(dir.path())).await;
        col.insert(write("doc", ALT, 1, ExpectedVersion::Absent))
            .await
            .unwrap();
        col.upsert(write("doc", NEU, 1, ExpectedVersion::Any))
            .await
            .unwrap();
        compact(&engine, &col).await;
        drop(col);
        engine.close().await.unwrap();
    }
    {
        let (engine, col) = reopen(disk_cfg(dir.path())).await;
        let (out, _) = col
            .erase_with_marks(key("doc"), AwaitLevel::Purged)
            .await
            .unwrap();
        assert_eq!(out.stage, EraseStage::Purged);
        drop(col);
        engine.close().await.unwrap();
    }
    assert_clean(dir.path(), &[ALT, NEU]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn purge_retired_nach_verdichtung_entfernt_alte_generation() {
    let dir = tempfile::tempdir().unwrap();
    {
        let (engine, col) = open_with(disk_cfg(dir.path())).await;
        col.insert(write("doc", ALT, 1, ExpectedVersion::Absent))
            .await
            .unwrap();
        col.insert(write("rest", "bleibt", 1, ExpectedVersion::Absent))
            .await
            .unwrap();
        col.delete(&key("doc"), ExpectedVersion::Any).await.unwrap();
        compact(&engine, &col).await;
        let (out, _) = col.purge_retired_with_marks().await.unwrap();
        assert_eq!(out.stage, EraseStage::Purged);
        assert_eq!(texts(&col, "rest").await.unwrap(), ["bleibt 0"]);
        drop(col);
        engine.close().await.unwrap();
    }
    assert_clean(dir.path(), &[ALT]);
}

/// Nach `erase` meldet der Quellendatensatz `Purged` ohne Slots; danach geht Neuanlegen,
/// Löschen und erneutes Entfernen.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn quelle_nach_erase_purged_und_wieder_loeschbar() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    col.insert(write("doc", ALT, 2, ExpectedVersion::Absent))
        .await
        .unwrap();
    let (_erased, _marks) = col
        .erase_with_marks(key("doc"), AwaitLevel::Purged)
        .await
        .unwrap();
    let rec = engine
        .storage()
        .source_record(TenantId::SYSTEM, col.col_id(), &key("doc"))
        .await
        .unwrap()
        .expect("Quellendatensatz fehlt");
    assert_eq!(rec.state, SourceState::Purged);
    assert!(rec.slots.is_empty(), "Slots nach erase: {:?}", rec.slots);

    col.insert(write("doc", NEU, 1, ExpectedVersion::Any))
        .await
        .unwrap();
    col.delete(&key("doc"), ExpectedVersion::Any).await.unwrap();
    let (out, _) = col
        .erase_with_marks(key("doc"), AwaitLevel::Purged)
        .await
        .unwrap();
    assert_eq!(out.stage, EraseStage::Purged);
    drop(col);
    engine.close().await.unwrap();
    assert_clean(dir.path(), &[ALT, NEU]);
}
