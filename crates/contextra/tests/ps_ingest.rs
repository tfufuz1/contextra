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
        .map(|h| {
            let name = Path::new(&h.source).file_name().unwrap();
            name.to_string_lossy().into_owned()
        })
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

/// Regressionstest (WP4): Text mit 20 Absätzen wird in >= 2 Chunks zerlegt;
/// Treffer enthält nur den passenden Abschnitt, Quelle und Seite bleiben erhalten.
#[tokio::test]
async fn mehr_abschnitte_treffer_nur_passender_abschnitt_quelle_und_seite_erhalten() {
    let body: String = (0..20)
        .map(|i| {
            let fueller = "Die Anlage wird planmaessig gewartet und geprueft. ".repeat(4);
            format!("## Kapitel {i:02}\n\nAbsatzmarke{i:02} {fueller}\n\n")
        })
        .collect();
    let chunks = contextra::chunk_text(&body);
    assert!(
        chunks.len() >= 2,
        "erwartet >= 2 Chunks, bekam {}",
        chunks.len()
    );

    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let datei = docs.path().join("handbuch.md");
    std::fs::write(&datei, &body).unwrap();

    let db = contextra::open(data.path()).await.unwrap();
    let report = ingest(&db, docs.path()).await;
    assert_eq!(report.added, 1);

    let hits = db
        .search_text(&name(), "Absatzmarke13", 5)
        .await
        .unwrap()
        .hits;
    assert_eq!(hits.len(), 1);
    let hit = &hits[0];
    assert!(hit.text.contains("Absatzmarke13"));
    assert!(!hit.text.contains("Absatzmarke00"));
    assert!(!hit.text.contains("Absatzmarke19"));
    assert!(hit.source.ends_with("handbuch.md"), "source={}", hit.source);

    // Seite wird bei seitenbasierten Chunks ebenfalls durchgereicht.
    let col = db.collection(&name()).await.unwrap();
    let write = contextra::DocumentWrite {
        collection: name(),
        doc_key: contextra::DocKey::try_new(b"paged-doc".to_vec()).unwrap(),
        chunks: vec![
            contextra::IngestChunk {
                chunk_index: 0,
                section_id: "s0".to_string(),
                text: "Erster Seitenabschnitt mit seitemarkealpha.".to_string(),
                vector: None,
                metadata: std::collections::BTreeMap::from([(
                    "page".to_string(),
                    contextra::MetadataScalar::Int(1),
                )]),
                flags: contextra::RecordFlags::new(false, 0),
            },
            contextra::IngestChunk {
                chunk_index: 1,
                section_id: "s1".to_string(),
                text: "Zweiter Seitenabschnitt mit seitemarkebeta.".to_string(),
                vector: None,
                metadata: std::collections::BTreeMap::from([(
                    "page".to_string(),
                    contextra::MetadataScalar::Int(7),
                )]),
                flags: contextra::RecordFlags::new(false, 0),
            },
        ],
        source: contextra::ManifestSource {
            uri: "paged.pdf".to_string(),
            mime: "application/pdf".to_string(),
            pages: 7,
        },
        acl_labels: std::collections::BTreeSet::new(),
        expected_version: contextra::ExpectedVersion::Any,
        embedding_fingerprint: Vec::new(),
        ingested_at_ms: 0,
    };
    col.upsert(write).await.unwrap();
    let paged_hits = db
        .search_text(&name(), "seitemarkebeta", 5)
        .await
        .unwrap()
        .hits;
    assert_eq!(paged_hits.len(), 1);
    assert_eq!(paged_hits[0].source, "paged.pdf");
    assert_eq!(paged_hits[0].page, Some(7));
    assert_eq!(paged_hits[0].chunk_index, 1);
    db.close().await.unwrap();
}

/// `B-753`: Jedes freigeschaltete Format ist nach `ingest_path` auffindbar.
#[cfg(feature = "ingest-office")]
#[tokio::test]
async fn weitere_formate_sind_auffindbar() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let dateien = [
        ("a.rtf", r"{\rtf1\ansi Kennwort rtfkanarie.\par}", "rtfkanarie"),
        ("a.tex", "\\section{Fristen}\nKennwort texkanarie.\n", "texkanarie"),
        ("a.rst", "Fristen\n=======\n\nKennwort rstkanarie.\n", "rstkanarie"),
        ("a.adoc", "= Fristen\n\nKennwort adockanarie.\n", "adockanarie"),
        (
            "a.eml",
            "From: a@example.com\r\nTo: b@example.com\r\nSubject: Frist\r\n\r\nKennwort emlkanarie.\r\n",
            "emlkanarie",
        ),
        (
            "a.mbox",
            "From a@example.com Mon Jan 5 09:30:00 2026\nFrom: a@example.com\nSubject: Frist\n\nKennwort mboxkanarie.\n",
            "mboxkanarie",
        ),
    ];
    for (name, inhalt, _) in dateien {
        std::fs::write(docs.path().join(name), inhalt).unwrap();
    }
    let col = contextra::CollectionName::try_new("formate".to_string()).unwrap();
    let db = contextra::open(data.path()).await.unwrap();
    let report = db.ingest_path(&col, docs.path()).await.unwrap();
    assert_eq!((report.added, report.skipped.len()), (6, 0), "{report:?}");
    for (name, _, kennwort) in dateien {
        let hits = db.search_text(&col, kennwort, 5).await.unwrap().hits;
        assert!(hits.iter().any(|h| h.source.ends_with(name)), "{name}");
    }
    db.close().await.unwrap();
}

/// `B-609`: Was die Extraktion auslässt, steht im Bericht.
#[cfg(feature = "ingest-office")]
#[tokio::test]
async fn warnungen_der_extraktion_stehen_im_bericht() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    std::fs::write(
        docs.path().join("a.eml"),
        "Subject: t\r\n\r\nOben\r\n--\r\nUnten steht noch mehr\r\n",
    )
    .unwrap();
    let db = contextra::open(data.path()).await.unwrap();
    let report = ingest(&db, docs.path()).await;
    assert_eq!(report.added, 1, "{report:?}");
    assert!(
        report
            .warnings
            .iter()
            .any(|w| w.path.ends_with("a.eml") && w.detail.contains("Signatur")),
        "{report:?}"
    );
    db.close().await.unwrap();
}

/// `B-778`: Verschwindet die Datei, verschwinden alle Dokumente, die sie als Quelle nennen.
#[tokio::test]
async fn entfernte_datei_zieht_alle_dokumente_der_quelle_zurueck() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let datei = docs.path().join("a.txt");
    std::fs::write(&datei, "Kennwort dateikanarie.").unwrap();
    let db = contextra::open(data.path()).await.unwrap();
    ingest(&db, docs.path()).await;

    let col = db.collection(&name()).await.unwrap();
    let principal = contextra::Principal::for_tenant(db.tenant());
    let (_, source) = col.sources(&principal).unwrap().pop().unwrap();
    col.upsert(contextra::DocumentWrite {
        collection: name(),
        doc_key: contextra::DocKey::try_new(b"zweites-dokument".to_vec()).unwrap(),
        chunks: vec![contextra::IngestChunk {
            chunk_index: 0,
            section_id: "s0".to_string(),
            text: "Kennwort zweitkanarie.".to_string(),
            vector: None,
            metadata: std::collections::BTreeMap::new(),
            flags: contextra::RecordFlags::new(false, 0),
        }],
        source,
        acl_labels: std::collections::BTreeSet::new(),
        expected_version: contextra::ExpectedVersion::Any,
        embedding_fingerprint: Vec::new(),
        ingested_at_ms: 0,
    })
    .await
    .unwrap();

    std::fs::remove_file(&datei).unwrap();
    let report = ingest(&db, docs.path()).await;
    assert_eq!(report.removed, 1, "{report:?}");
    assert!(sources(&db, "dateikanarie").await.is_empty());
    assert!(sources(&db, "zweitkanarie").await.is_empty());
    db.close().await.unwrap();
}
