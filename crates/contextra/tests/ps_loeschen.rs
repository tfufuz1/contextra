//! Abnahme G-DEL (PS §6.4, `D-158`): Nach `delete_source` bzw. `purge` und Neustart steht
//! der Inhalt in keiner Datei des Datenordners mehr.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use std::path::Path;

use contextra::{CollectionName, ContextraError, EraseStage};

fn name() -> CollectionName {
    CollectionName::try_new("notizen".to_string()).unwrap()
}

/// Vorkommen von `needle` (ohne Groß-/Kleinschreibung) in allen Dateien unter `dir`.
fn occurrences(dir: &Path, needle: &str) -> usize {
    let needle = needle.to_ascii_lowercase().into_bytes();
    let mut found = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found += occurrences(&path, std::str::from_utf8(&needle).unwrap());
        } else {
            let bytes = std::fs::read(&path).unwrap().to_ascii_lowercase();
            found += bytes.windows(needle.len()).filter(|w| *w == needle).count();
        }
    }
    found
}

const CANARY: &str = "zyxcanary7f3qmarke";
const ALT: &str = "qwvaltfassung9k2mmarke";

#[tokio::test]
async fn delete_source_entfernt_auch_alte_fassungen() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let datei = docs.path().join("geheim.txt");
    std::fs::write(&datei, format!("Erste Fassung mit {ALT} im Text.")).unwrap();
    std::fs::write(docs.path().join("bleibt.txt"), "Dieser Inhalt bleibt.").unwrap();

    let db = contextra::open(data.path()).await.unwrap();
    db.ingest_path(&name(), docs.path()).await.unwrap();
    std::fs::write(&datei, format!("Zweite Fassung mit {CANARY} im Text.")).unwrap();
    db.ingest_path(&name(), docs.path()).await.unwrap();

    let report = db
        .delete_source(&name(), datei.to_str().unwrap(), false)
        .await
        .unwrap();
    assert_eq!(report.stage, EraseStage::Purged, "{report:?}");
    assert_eq!(report.occurrences, 0, "{report:?}");
    assert!(report.files_scanned > 0, "{report:?}");
    db.close().await.unwrap();

    assert_eq!(occurrences(data.path(), CANARY), 0);
    assert_eq!(occurrences(data.path(), ALT), 0);

    // Dieselbe Quelle lässt sich danach wieder aufnehmen.
    let db = contextra::open(data.path()).await.unwrap();
    let report = db.ingest_path(&name(), docs.path()).await.unwrap();
    assert_eq!((report.added, report.unchanged), (1, 1), "{report:?}");
    let hits = db.search_text(&name(), CANARY, 5).await.unwrap().hits;
    assert_eq!(hits.len(), 1);
    db.close().await.unwrap();
}

#[tokio::test]
async fn weiches_loeschen_bleibt_bis_purge() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let datei = docs.path().join("geheim.txt");
    std::fs::write(&datei, format!("Notiz mit {CANARY} im Text.")).unwrap();

    let db = contextra::open(data.path()).await.unwrap();
    db.ingest_path(&name(), docs.path()).await.unwrap();
    let report = db
        .delete_source(&name(), datei.to_str().unwrap(), true)
        .await
        .unwrap();
    assert_eq!(report.stage, EraseStage::Retired, "{report:?}");
    let hits = db.search_text(&name(), CANARY, 5).await.unwrap().hits;
    assert!(hits.is_empty(), "{hits:?}");
    db.close().await.unwrap();
    assert!(occurrences(data.path(), CANARY) > 0, "weich: bleibt liegen");

    // Der Status überlebt den Neustart.
    let db = contextra::open(data.path()).await.unwrap();
    let report = db.purge().await.unwrap();
    assert_eq!(report.stage, EraseStage::Purged, "{report:?}");
    assert_eq!((report.chunks, report.occurrences), (1, 0), "{report:?}");
    db.close().await.unwrap();
    assert_eq!(occurrences(data.path(), CANARY), 0);
}

#[tokio::test]
async fn unbekannte_quelle_ist_not_found() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    std::fs::write(docs.path().join("a.txt"), "Alpha").unwrap();
    let db = contextra::open(data.path()).await.unwrap();
    db.ingest_path(&name(), docs.path()).await.unwrap();
    let err = db
        .delete_source(&name(), "/gibt/es/nicht.txt", false)
        .await
        .unwrap_err();
    assert!(matches!(err, ContextraError::NotFound(_)), "{err:?}");
    db.close().await.unwrap();
}

#[tokio::test]
async fn ingest_retire_und_purge_entfernen_alle_bytes() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let datei = docs.path().join("retire.txt");
    let canary = "wp2-ingest-retire-canary-9f8e7d6c";
    std::fs::write(&datei, format!("Inhalt mit {canary} fuer ingest-retire.")).unwrap();
    std::fs::write(docs.path().join("bleibt.txt"), "Bleibt im Bestand.").unwrap();

    let db = contextra::open(data.path()).await.unwrap();
    db.ingest_path(&name(), docs.path()).await.unwrap();
    // Quelle auf Platte entfernen und erneut ingesten -> Retire.
    std::fs::remove_file(&datei).unwrap();
    let ing = db.ingest_path(&name(), docs.path()).await.unwrap();
    assert_eq!(ing.removed, 1, "{ing:?}");

    let report = db.purge().await.unwrap();
    assert_eq!(report.stage, EraseStage::Purged, "{report:?}");
    assert_eq!(report.occurrences, 0, "{report:?}");
    db.close().await.unwrap();

    assert_eq!(occurrences(data.path(), canary), 0);
}
