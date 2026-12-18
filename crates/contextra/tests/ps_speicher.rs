//! `PS-F01` (PS §6.2): Wiederholtes Ersetzen eines Dokuments lässt den Speicher nicht wachsen.
//! Eigenes Testziel, damit keine parallelen Tests in die Messung einfließen.
#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use contextra::{
    CollectionName, Contextra, DocKey, DocumentWrite, ExpectedVersion, IngestChunk, ManifestSource,
    RecordFlags,
};

/// Belegter Arbeitsspeicher des Prozesses in KiB.
fn rss_kib() -> u64 {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let line = status.lines().find(|l| l.starts_with("VmRSS:")).unwrap();
    line.split_whitespace().nth(1).unwrap().parse().unwrap()
}

/// 10 kB Text; die Version macht jeden Stand unterscheidbar.
fn text(version: u32) -> String {
    let mut text = format!("Stand {version}. ");
    let mut i = 0u32;
    while text.len() < 10_000 {
        text.push_str(&format!("Vertrag{} regelt die Kündigungsfrist. ", i % 97));
        i += 1;
    }
    text
}

fn write(version: u32) -> DocumentWrite {
    DocumentWrite {
        collection: CollectionName::try_new("c".to_string()).unwrap(),
        doc_key: DocKey::try_new(b"doc".to_vec()).unwrap(),
        chunks: vec![IngestChunk {
            chunk_index: 0,
            section_id: "s0".to_string(),
            text: text(version),
            vector: None,
            metadata: Default::default(),
            flags: RecordFlags::new(false, 0),
        }],
        source: ManifestSource {
            uri: "mem://doc".to_string(),
            mime: "text/plain".to_string(),
            pages: 1,
        },
        acl_labels: Default::default(),
        expected_version: ExpectedVersion::Any,
        embedding_fingerprint: Vec::new(),
        ingested_at_ms: 0,
    }
}

async fn open(path: &std::path::Path) -> Contextra {
    contextra::open(path).await.unwrap()
}

/// Ersetzt das Dokument `range`-mal und liefert die Speicherzunahme ab dem 1.000. Update
/// (Baseline nach erzwungener Verdichtung).
async fn churn(db: &Contextra, range: std::ops::RangeInclusive<u32>) -> u64 {
    let name = CollectionName::try_new("c".to_string()).unwrap();
    let col = db.collection(&name).await.unwrap();
    let baseline_at = range.start() + 999;
    let mut baseline = 0;
    for version in range {
        col.upsert(write(version)).await.unwrap();
        if version == baseline_at {
            // Verdichtung und ihr Speicherbedarf (liest alle SSTables) laufen sonst zu
            // einem unbestimmten Zeitpunkt im Hintergrund. Einmal erzwungen, liegt der
            // Einmalaufbau sicher in der Baseline; Wachstum danach bliebe ein echter Befund.
            db.compact_now(&name).await.unwrap();
            baseline = rss_kib();
        }
    }
    rss_kib().saturating_sub(baseline)
}

#[tokio::test(flavor = "multi_thread")]
async fn f01_updates_lassen_den_speicher_nicht_wachsen() {
    let dir = tempfile::tempdir().unwrap();
    let db = open(dir.path()).await;
    let name = CollectionName::try_new("c".to_string()).unwrap();
    db.create_collection(name, 0, b"").await.unwrap();

    let grown = churn(&db, 1..=5_000).await;
    db.close().await.unwrap();
    assert!(grown <= 20 * 1024, "Zunahme {grown} KiB");

    let db = open(dir.path()).await;
    let grown = churn(&db, 5_001..=7_000).await;
    assert!(grown <= 20 * 1024, "Zunahme nach Neustart {grown} KiB");
    db.close().await.unwrap();
}

#[tokio::test]
async fn compact_now_verdichtet_an_der_fassade() {
    let dir = tempfile::tempdir().unwrap();
    let db = open(dir.path()).await;
    let name = CollectionName::try_new("c".to_string()).unwrap();
    db.create_collection(name.clone(), 0, b"").await.unwrap();
    let col = db.collection(&name).await.unwrap();
    for v in 1..=3 {
        col.upsert(write(v)).await.unwrap();
    }
    assert!(db.compact_now(&name).await.unwrap());
    db.close().await.unwrap();
}
