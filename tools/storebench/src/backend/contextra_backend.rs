//! Backend A: `contextra` über die öffentliche Fassade (`crates/contextra`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use contextra::{
    CollectionHandle, CollectionName, Contextra, ContextraError, DocKey, DocumentWrite,
    ExpectedVersion, IngestChunk, ManifestSource, RecordFlags, SearchQuery, WriteOutcome,
};
use contextra_types::AwaitLevel;
use tokio::runtime::{Builder, Runtime};

use super::{Backend, ChunkInput, SearchHit};

const COLLECTION_NAME: &str = "bench";
const EMBEDDING_FINGERPRINT: &[u8] = b"storebench-v1";

/// Backend A über die unveränderte `contextra`-Fassade (identisch zum Release-Binary).
pub struct ContextraBackend {
    rt: Runtime,
    db: Contextra,
    handle: CollectionHandle,
}

impl Backend for ContextraBackend {
    fn open(dir: &Path, dim: u32) -> Result<Self, ContextraError> {
        let rt = Builder::new_multi_thread()
            .enable_all()
            .build()
            .map_err(|e| ContextraError::Internal(format!("tokio runtime: {e}").into()))?;

        let (db, handle) = rt.block_on(async {
            let db = contextra::open(dir).await?;
            let col_name = CollectionName::try_new(COLLECTION_NAME.to_string())?;
            let handle = match db.collection(&col_name).await {
                Ok(h) => h,
                Err(ContextraError::NotFound(_)) => {
                    let fp = if dim > 0 { EMBEDDING_FINGERPRINT } else { b"" };
                    db.create_collection(col_name, dim, fp).await?
                }
                Err(e) => return Err(e),
            };
            Ok::<_, ContextraError>((db, handle))
        })?;

        Ok(Self { rt, db, handle })
    }

    fn insert_doc(&self, doc_key: &str, chunks: &[ChunkInput]) -> Result<(), ContextraError> {
        let col = CollectionName::try_new(COLLECTION_NAME.to_string())?;
        let key = DocKey::try_new(doc_key.as_bytes().to_vec())?;
        let mut ingest_chunks = Vec::with_capacity(chunks.len());
        let mut has_vec = false;
        for (idx, c) in chunks.iter().enumerate() {
            let chunk_index = u32::try_from(idx)
                .map_err(|_| ContextraError::InvalidInput("chunk_index overflow".into()))?;
            if c.vector.is_some() {
                has_vec = true;
            }
            ingest_chunks.push(IngestChunk {
                chunk_index,
                section_id: format!("s{chunk_index}"),
                text: c.text.clone(),
                vector: c.vector.clone(),
                metadata: BTreeMap::new(),
                flags: RecordFlags::new(false, 0),
            });
        }
        let write = DocumentWrite {
            collection: col,
            doc_key: key,
            chunks: ingest_chunks,
            source: ManifestSource {
                uri: format!("bench://{doc_key}"),
                mime: "text/plain".to_string(),
                pages: 1,
            },
            acl_labels: BTreeSet::new(),
            expected_version: ExpectedVersion::Any,
            embedding_fingerprint: if has_vec {
                EMBEDDING_FINGERPRINT.to_vec()
            } else {
                Vec::new()
            },
            ingested_at_ms: 0,
        };
        let out = self.rt.block_on(self.handle.upsert(write))?;
        match out {
            // `Unchanged`: identischer Inhalt ist bereits committet. Der Crash-Writer
            // wiederholt eine Sequenz, wenn SIGKILL zwischen Commit und `ACK` traf.
            WriteOutcome::Committed { .. } | WriteOutcome::Unchanged { .. } => Ok(()),
        }
    }

    fn search(
        &self,
        text: Option<&str>,
        vector: Option<&[f32]>,
        k: usize,
    ) -> Result<Vec<SearchHit>, ContextraError> {
        let mut query = SearchQuery::new(self.db.tenant(), k);
        query.text = text.map(str::to_string);
        query.vector = vector.map(<[f32]>::to_vec);
        let resp = self.rt.block_on(self.handle.search(query))?;
        let mut hits = Vec::with_capacity(resp.hits.len());
        for h in resp.hits {
            let doc_key = String::from_utf8_lossy(h.doc_key.as_bytes()).into_owned();
            hits.push(SearchHit {
                doc_key,
                chunk_index: h.chunk_index,
                score: h.score,
            });
        }
        Ok(hits)
    }

    fn delete_doc(&mut self, doc_key: &str) -> Result<(), ContextraError> {
        let key = DocKey::try_new(doc_key.as_bytes().to_vec())?;
        let outcome = self.rt.block_on(self.handle.erase(
            contextra::EraseTarget::Document { doc_key: key },
            AwaitLevel::Purged,
        ))?;
        // Gemessen wird physisches Löschen; eine niedrigere Stufe ist kein Erfolg.
        if outcome.stage != contextra::EraseStage::Purged {
            return Err(ContextraError::Storage(
                format!("erase erreichte nur {:?}, nicht Purged", outcome.stage).into(),
            ));
        }
        Ok(())
    }

    fn close(self) -> Result<(), ContextraError> {
        let db = self.db;
        self.rt.block_on(db.close())
    }

    fn doctor_check(&self) -> Result<String, ContextraError> {
        let rep = self.rt.block_on(self.db.doctor())?;
        if !rep.healthy() {
            return Err(ContextraError::Storage(
                format!(
                    "doctor unhealthy: recovered_with_loss={}, wal_torn_tail={}, cleanup_failed={}, wal_issues={}",
                    rep.open_report.recovered_with_loss,
                    rep.open_report.wal_torn_tail_total,
                    rep.open_report.cleanup_failed_total,
                    rep.wal.iter().filter(|w| w.error.is_some() || w.tail_issue).count()
                )
                .into(),
            ));
        }
        Ok(format!("collections={}", rep.collections))
    }
}
