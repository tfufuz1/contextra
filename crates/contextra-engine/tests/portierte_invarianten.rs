//! Aus dem Altbestand portierte Invarianten auf der V3E-API (`B-05`, engine `PLAN.md` Schritt 7).

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use contextra_engine::{
    CollectionHandle, DegradePolicy, DocumentWrite, Engine, EngineConfig, ExpectedVersion,
    IngestChunk, ManifestSource, RecordFlags, SearchQuery, SearchResponse,
};
use contextra_store::lsm::LsmConfig;
use contextra_types::{CollectionName, ContextraError, DocKey, Result, TenantId};

const FP: &[u8] = b"fp-v1";

fn name() -> Result<CollectionName> {
    CollectionName::try_new("portiert".to_string())
}

fn key(s: &str) -> Result<DocKey> {
    DocKey::try_new(s.as_bytes().to_vec())
}

fn write(k: &str, text: &str, vector: Option<Vec<f32>>) -> Result<DocumentWrite> {
    Ok(DocumentWrite {
        collection: name()?,
        doc_key: key(k)?,
        chunks: vec![IngestChunk {
            chunk_index: 0,
            section_id: "s".to_string(),
            text: text.to_string(),
            vector,
            metadata: BTreeMap::new(),
            flags: RecordFlags::new(false, 0),
        }],
        source: ManifestSource {
            uri: format!("mem://{k}"),
            mime: "text/plain".to_string(),
            pages: 1,
        },
        acl_labels: Default::default(),
        expected_version: ExpectedVersion::Absent,
        embedding_fingerprint: FP.to_vec(),
        ingested_at_ms: 1_700_000_000_000,
    })
}

async fn open(dir: &Path) -> Result<(Engine, CollectionHandle)> {
    let cfg = LsmConfig {
        path: dir.to_path_buf(),
        ..LsmConfig::default()
    };
    let engine = Engine::open(EngineConfig::new(cfg)).await?;
    let col = engine
        .create_collection(TenantId::SYSTEM, name()?, 2, FP)
        .await?;
    Ok((engine, col))
}

fn query(vector: Option<Vec<f32>>, text: Option<&str>) -> SearchQuery {
    let mut q = SearchQuery::new(TenantId::SYSTEM, 10);
    q.vector = vector;
    q.text = text.map(str::to_string);
    q
}

fn ranking(r: &SearchResponse) -> Vec<(DocKey, u64)> {
    r.hits
        .iter()
        .map(|h| (h.doc_key.clone(), h.score.to_bits()))
        .collect()
}

fn temp() -> Result<tempfile::TempDir> {
    tempfile::tempdir().map_err(|e| ContextraError::Internal(e.to_string().into()))
}

/// Alt: `invariant_determinism`, `hybrid_query_fusion`.
#[tokio::test]
async fn gleiche_folge_liefert_bitgleiche_rangfolge() -> Result<()> {
    let mut laeufe = Vec::new();
    for _ in 0..2 {
        let dir = temp()?;
        let (engine, col) = open(dir.path()).await?;
        col.insert(write("beide", "alpha beta", Some(vec![1.0, 0.0]))?)
            .await?;
        col.insert(write("nur-text", "alpha", Some(vec![0.0, 1.0]))?)
            .await?;
        col.insert(write("nur-vektor", "gamma", Some(vec![0.9, 0.1]))?)
            .await?;
        col.delete(&key("nur-text")?, ExpectedVersion::Any).await?;
        col.insert(write("spaet", "alpha alpha", Some(vec![0.0, 1.0]))?)
            .await?;
        let r = col
            .search(query(Some(vec![1.0, 0.0]), Some("alpha beta")))
            .await?;
        laeufe.push(ranking(&r));
        drop(col);
        engine.close().await?;
    }
    assert_eq!(laeufe.first(), laeufe.last());
    let erster = laeufe.first().and_then(|l| l.first()).map(|h| h.0.clone());
    assert_eq!(erster, Some(key("beide")?), "beide Signale gewinnen");
    Ok(())
}

/// Alt: `hybrid_signal_failure_semantics`.
#[tokio::test]
async fn fehlender_vektor_folgt_der_degradationspolitik() -> Result<()> {
    let dir = temp()?;
    let (engine, col) = open(dir.path()).await?;
    col.insert(write("ohne", "alpha", None)?).await?;

    let mut q = query(Some(vec![1.0, 0.0]), Some("alpha"));
    let best = col.search(q.clone()).await?;
    assert!(best.degraded);
    assert_eq!(best.hits.len(), 1, "Textsignal trägt den Treffer");
    for policy in [DegradePolicy::FailFast, DegradePolicy::RequirePrimarySignal] {
        q.degrade_policy = policy;
        assert!(col.search(q.clone()).await.is_err(), "{policy:?}");
    }
    drop(col);
    engine.close().await
}

/// Alt: `pending_embeddings` (`late_vector_never_revives_deleted_or_overwritten_document`).
#[tokio::test]
async fn nachgereichter_vektor_belebt_nichts_wieder() -> Result<()> {
    let dir = temp()?;
    let (engine, col) = open(dir.path()).await?;
    col.insert(write("weg", "alpha", None)?).await?;
    col.insert(write("neu", "beta", None)?).await?;
    let version = |k: &'static str| {
        let col = &col;
        async move {
            let p = contextra_engine::Principal::for_tenant(TenantId::SYSTEM);
            col.get(&key(k)?, &p, Default::default())
                .await
                .map(|d| d.version)
        }
    };
    let (weg_alt, neu_alt) = (version("weg").await?, version("neu").await?);
    col.delete(&key("weg")?, ExpectedVersion::Any).await?;
    let mut ersetzt = write("neu", "gamma", None)?;
    ersetzt.expected_version = ExpectedVersion::Any;
    col.upsert(ersetzt).await?;

    for (k, text, alt) in [("weg", "alpha", weg_alt), ("neu", "beta", neu_alt)] {
        let mut spaet = write(k, text, Some(vec![1.0, 0.0]))?;
        spaet.expected_version =
            ExpectedVersion::Exactly(contextra_types::KeyVersion::try_from(alt)?);
        let got = col.upsert(spaet).await;
        assert!(got.is_err(), "{k}: {got:?}");
    }
    let r = col
        .search(query(Some(vec![1.0, 0.0]), Some("alpha beta")))
        .await?;
    assert!(r.hits.is_empty(), "{:?}", ranking(&r));
    drop(col);
    engine.close().await
}

/// Alt: `tenant_collection_handle_sharing`, `kv_lock_send_and_ordering`.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn handles_teilen_den_stand_unter_nebenlaeufigen_schreibern() -> Result<()> {
    let dir = temp()?;
    let (engine, erst) = open(dir.path()).await?;
    let zweit = engine.collection(TenantId::SYSTEM, &name()?).await?;
    let (a, b) = (Arc::new(erst), Arc::new(zweit));

    // `spawn` verlangt `Send`-Futures.
    let mut schreiber = tokio::task::JoinSet::new();
    for i in 0..16 {
        let w = write(&format!("d{i}"), "alpha", Some(vec![1.0, 0.0]))?;
        let handle = Arc::clone(if i % 2 == 0 { &a } else { &b });
        schreiber.spawn(async move { handle.insert(w).await });
    }
    let alle = async {
        while let Some(fertig) = schreiber.join_next().await {
            fertig.map_err(|e| ContextraError::Internal(e.to_string().into()))??;
        }
        Ok::<_, ContextraError>(())
    };
    tokio::time::timeout(std::time::Duration::from_secs(60), alle)
        .await
        .map_err(|_| ContextraError::Internal("Deadlock zwischen Schreibern".into()))??;
    for handle in [&a, &b] {
        let mut q = query(None, Some("alpha"));
        q.k = 32;
        assert_eq!(handle.search(q).await?.hits.len(), 16);
    }
    drop((a, b));
    engine.close().await
}

/// Alt: `crud_error_robustness`, `hybrid_query_fusion` (Grenze `k = 0`).
#[tokio::test]
async fn fehlerpfade_liefern_typisierte_fehler() -> Result<()> {
    let dir = temp()?;
    let (engine, col) = open(dir.path()).await?;
    let falsch = col
        .insert(write("x", "alpha", Some(vec![1.0, 0.0, 0.0]))?)
        .await;
    assert!(falsch.is_err(), "{falsch:?}");
    let leer = col.search(query(None, Some("alpha"))).await?;
    assert!(
        leer.hits.is_empty(),
        "abgelehnter Schreibvorgang unsichtbar"
    );

    let mut q = query(Some(vec![1.0]), None);
    let got = col.search(q.clone()).await;
    assert!(
        matches!(got, Err(ContextraError::InvalidInput(_))),
        "{got:?}"
    );
    q.vector = None;
    q.k = 0;
    let got = col.search(q).await;
    assert!(
        matches!(got, Err(ContextraError::InvalidInput(_))),
        "{got:?}"
    );
    assert!(DocKey::try_new(Vec::new()).is_err());
    drop(col);
    engine.close().await
}
