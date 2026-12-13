//! Abnahme von `ingest_path` und `search_text` (PS §6.3, `D-160`) über die öffentliche API.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use contextra::{CollectionName, Contextra, IngestReport};
use std::path::Path;

fn name() -> CollectionName {
    CollectionName::try_new("docs".to_string()).unwrap()
}

async fn ingest(db: &Contextra, root: &Path) -> IngestReport {
    db.ingest_path(&name(), root).await.unwrap()
}

async fn sources(db: &Contextra, query: &str) -> Vec<String> {
    let response = db.search_text(&name(), query, 10).await.unwrap();
    response
        .hits
        .into_iter()
        .map(|h| h.source.rsplit('/').next().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn ordner_wird_idempotent_eingelesen() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let root = docs.path();
    std::fs::create_dir(root.join("sub")).unwrap();
    std::fs::write(
        root.join("a.md"),
        "# Mietvertrag\n\n## Fristen\n\nDie Kündigungsfrist beträgt drei Monate.\n",
    )
    .unwrap();
    std::fs::write(
        root.join("sub/b.txt"),
        "Die Heizung wird jährlich gewartet.",
    )
    .unwrap();
    std::fs::write(root.join("c.bin"), [0u8, 159, 146, 150]).unwrap();
    std::fs::write(root.join(".geheim.txt"), "Kündigungsfrist").unwrap();

    let db = contextra::open(data.path()).await.unwrap();
    let report = ingest(&db, root).await;
    assert_eq!((report.added, report.updated, report.removed), (2, 0, 0));
    assert_eq!(report.skipped.len(), 1, "{report:?}");
    assert!(report.skipped[0].path.ends_with("c.bin"));
    assert_eq!(sources(&db, "Kündigungsfrist").await, ["a.md"]);
    let hit = &db.search_text(&name(), "Fristen", 1).await.unwrap().hits[0];
    assert_eq!(hit.section_id, "Mietvertrag > Fristen");

    let again = ingest(&db, root).await;
    assert_eq!((again.added, again.updated, again.unchanged), (0, 0, 2));
    db.close().await.unwrap();

    let db = contextra::open(data.path()).await.unwrap();
    std::fs::write(root.join("a.md"), "Die Kaution beträgt zwei Mieten.").unwrap();
    std::fs::remove_file(root.join("sub/b.txt")).unwrap();
    let report = ingest(&db, root).await;
    assert_eq!((report.added, report.updated, report.removed), (0, 1, 1));
    assert!(sources(&db, "Kündigungsfrist").await.is_empty());
    assert!(sources(&db, "Heizung").await.is_empty());
    assert_eq!(sources(&db, "Kaution").await, ["a.md"]);
    db.close().await.unwrap();
}

/// Ein fehlender Ordner ist ein Fehler und entfernt nichts; das Datenverzeichnis wird
/// nie mit eingelesen; eine einzelne Datei lässt ihre Nachbarn stehen.
#[tokio::test]
async fn ingest_entfernt_nur_im_eingelesenen_bereich() {
    let docs = tempfile::tempdir().unwrap();
    let root = docs.path();
    std::fs::write(root.join("a.txt"), "Alpha Vertrag").unwrap();
    std::fs::write(root.join("b.txt"), "Beta Vertrag").unwrap();
    let db = contextra::open(root.join("daten")).await.unwrap();
    assert_eq!(ingest(&db, root).await.added, 2);

    assert!(db.ingest_path(&name(), root.join("fehlt")).await.is_err());
    let report = ingest(&db, &root.join("a.txt")).await;
    assert_eq!((report.unchanged, report.removed), (1, 0));
    assert_eq!(sources(&db, "Beta").await, ["b.txt"]);
    db.close().await.unwrap();
}
