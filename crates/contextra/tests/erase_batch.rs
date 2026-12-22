//! Fassade: Stapel-Löschen (F-04) und `quiesce` (B-750).
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use std::time::Duration;

use contextra::{CollectionName, ContextraError, EraseStage};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn erase_batch_und_quiesce() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let paths: Vec<String> = (0..3)
        .map(|i| {
            let path = docs.path().join(format!("d{i}.txt"));
            std::fs::write(&path, format!("kanarie-{i}-ab12cd34")).unwrap();
            path.canonicalize().unwrap().to_str().unwrap().to_string()
        })
        .collect();
    let db = contextra::open(data.path()).await.unwrap();
    let name = CollectionName::try_new("default".to_string()).unwrap();
    db.ingest_path(&name, docs.path()).await.unwrap();
    let report = db.quiesce(Duration::from_secs(30)).await.unwrap();
    assert!(report.is_quiescent(), "{report:?}");

    let mut sources = paths.clone();
    sources.push(paths[0].clone());
    let batch = db.erase_batch(&name, sources, false).await.unwrap();
    assert_eq!(batch.report.stage, Some(EraseStage::Purged));
    assert_eq!(batch.report.occurrences, 0);
    assert!(batch.sources[..3].iter().all(|s| s.outcome.is_ok()));
    assert!(matches!(
        batch.sources[3].outcome,
        Err(ContextraError::NotFound(_))
    ));

    // L-06: Alles schon gelöscht oder unbekannt: keine Stufe, erst recht kein `Purged`.
    let gescheitert = db.erase_batch(&name, paths, false).await.unwrap();
    assert_eq!(gescheitert.report.stage, None, "{gescheitert:?}");
    assert!(gescheitert.sources.iter().all(|s| s.outcome.is_err()));
    db.close().await.unwrap();
}

/// L-06: Ein gemischter Stapel löscht die bekannten Quellen, meldet aber nie `Purged`.
#[tokio::test]
async fn gemischter_stapel_meldet_keine_stufe() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let a = docs.path().join("a.txt");
    std::fs::write(&a, "kanarie-gemischt-55aa").unwrap();
    let db = contextra::open(data.path()).await.unwrap();
    let name = CollectionName::try_new("default".to_string()).unwrap();
    db.ingest_path(&name, docs.path()).await.unwrap();
    let batch = db
        .erase_batch(
            &name,
            vec![
                a.to_str().unwrap().to_string(),
                "/gibt/es/nicht".to_string(),
            ],
            false,
        )
        .await
        .unwrap();
    assert!(batch.sources[0].outcome.is_ok());
    assert_eq!(batch.report.stage, None, "{batch:?}");
    db.close().await.unwrap();
}
