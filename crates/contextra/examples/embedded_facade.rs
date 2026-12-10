//! Beispiel: Fassade öffnen, Collection anlegen, Dokument schreiben und lesen.

use std::collections::{BTreeMap, BTreeSet};

use contextra::{
    CollectionName, DocKey, DocumentWrite, ExpectedVersion, IngestChunk, ManifestSource, Principal,
    RecordFlags, ScopeOpts,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let db = contextra::open(dir.path()).await?;

    let name = CollectionName::try_new("notizen".to_string())?;
    let col = db.create_collection(name.clone(), 4, b"demo-fp").await?;

    let key = DocKey::try_new(b"doc-1".to_vec())?;
    let outcome = col
        .upsert(DocumentWrite {
            collection: name,
            doc_key: key.clone(),
            chunks: vec![IngestChunk {
                chunk_index: 0,
                section_id: "s0".to_string(),
                text: "Contextra ist eine lokale Wissensschicht.".to_string(),
                vector: Some(vec![0.1, 0.2, 0.3, 0.4]),
                metadata: BTreeMap::new(),
                flags: RecordFlags::new(false, 0),
            }],
            source: ManifestSource {
                uri: "mem://doc-1".to_string(),
                mime: "text/plain".to_string(),
                pages: 1,
            },
            acl_labels: BTreeSet::new(),
            expected_version: ExpectedVersion::Any,
            embedding_fingerprint: b"demo-fp".to_vec(),
            ingested_at_ms: 0,
        })
        .await?;
    println!("Schreiben: {outcome:?}");

    let doc = col
        .get(
            &key,
            &Principal::for_tenant(db.tenant()),
            ScopeOpts::default(),
        )
        .await?;
    println!(
        "Gelesen: {} Chunk(s), Version {}",
        doc.chunks.len(),
        doc.version
    );

    db.close().await?;
    Ok(())
}
