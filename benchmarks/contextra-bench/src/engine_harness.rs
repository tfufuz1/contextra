//! Schmaler Adapter der Benchmarks auf die V3E-Engine-API (`Engine`/`CollectionHandle`, `D-141`).
//!
//! Ersetzt die Alt-API `Contextra::open_with_config(..).collection(..)` (Befund `FA-01`).
//! Jedes Benchmark-Dokument wird als genau ein Chunk geschrieben.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use contextra_engine::{
    CollectionHandle, DocumentWrite, Engine, EngineConfig, ExpectedVersion, IngestChunk,
    SearchQuery,
};
use contextra_store::record::{ManifestSource, RecordFlags};
use contextra_store::LsmConfig;
use contextra_types::{CollectionName, ContextraError, DocKey, TenantId};

/// Mandant aller Benchmark-Collections.
pub const BENCH_TENANT: TenantId = TenantId(1);

const BENCH_FINGERPRINT: &[u8] = b"contextra-bench";

/// Öffnungszeit nach Phasen und Recovery-Zähler (B-1063).
#[derive(Debug, Clone, Copy)]
pub struct OpenTimings {
    /// `Engine::open` gesamt (WAL-Replay, Schlüssel, Manifeste, Indexladen).
    pub engine_open_ms: f64,
    /// `Engine::collection` (Katalog-Lookup).
    pub collection_ms: f64,
    /// Beim Start eingespielte WAL-Frames.
    pub frames_replayed: u64,
    /// Beim Start geladene Segmente.
    pub segments_loaded: u64,
}

/// Geöffnete Engine mit genau einer Collection.
pub struct BenchStore {
    engine: Engine,
    col: CollectionHandle,
}

impl BenchStore {
    /// Öffnet eine Engine unter `path` und legt die Collection `name` mit Dimension `dim` an.
    ///
    /// # Errors
    ///
    /// Fehler beim Öffnen des Stores, ungültiger Collection-Name oder Katalogfehler.
    pub async fn open(path: &Path, name: &str, dim: u32) -> Result<Self, ContextraError> {
        let config = LsmConfig {
            path: path.to_path_buf(),
            ..LsmConfig::default()
        };
        Self::open_with_config(config, name, dim).await
    }

    /// Wie [`Self::open`] mit eigener Store-Konfiguration.
    ///
    /// # Errors
    ///
    /// Wie [`Self::open`].
    pub async fn open_with_config(
        config: LsmConfig,
        name: &str,
        dim: u32,
    ) -> Result<Self, ContextraError> {
        let engine = Engine::open(EngineConfig::new(config)).await?;
        let col = engine
            .create_collection(
                BENCH_TENANT,
                CollectionName::try_new(name)?,
                dim,
                BENCH_FINGERPRINT,
            )
            .await?;
        Ok(Self { engine, col })
    }

    /// Öffnet eine bestehende Engine unter `path` neu und holt die vorhandene Collection `name`.
    ///
    /// # Errors
    ///
    /// Fehler beim Öffnen des Stores, ungültiger Name oder Collection nicht vorhanden.
    pub async fn reopen(path: &Path, name: &str) -> Result<Self, ContextraError> {
        Ok(Self::reopen_timed(path, name).await?.0)
    }

    /// Wie [`Self::reopen`], liefert zusätzlich die Öffnungszeit nach Phasen (B-1063).
    ///
    /// `Engine::open` umfasst WAL-Replay, Schlüsselmaterial und Laden der Manifeste/Indizes;
    /// `collection()` ist nur der Katalog-Lookup. Zähler stammen aus dem `OpenReport`.
    ///
    /// # Errors
    ///
    /// Fehler beim Öffnen des Stores, ungültiger Name oder Collection nicht vorhanden.
    pub async fn reopen_timed(
        path: &Path,
        name: &str,
    ) -> Result<(Self, OpenTimings), ContextraError> {
        #[allow(clippy::disallowed_methods)] // Benchmark misst Wandzeit
        let t0 = std::time::Instant::now();
        let engine = Engine::open(EngineConfig::new(LsmConfig {
            path: path.to_path_buf(),
            ..LsmConfig::default()
        }))
        .await?;
        let engine_open_ms = t0.elapsed().as_secs_f64() * 1000.0;
        #[allow(clippy::disallowed_methods)] // Benchmark misst Wandzeit
        let t1 = std::time::Instant::now();
        let col = engine
            .collection(BENCH_TENANT, &CollectionName::try_new(name)?)
            .await?;
        let collection_ms = t1.elapsed().as_secs_f64() * 1000.0;
        let report = engine.open_report();
        let timings = OpenTimings {
            engine_open_ms,
            collection_ms,
            frames_replayed: report.frames_replayed,
            segments_loaded: report.segments_loaded,
        };
        Ok((Self { engine, col }, timings))
    }

    /// Fügt ein Dokument mit einem Chunk ein (Text und Vektor).
    ///
    /// # Errors
    ///
    /// Ungültiger Schlüssel, falsche Dimension oder Commit-Fehler.
    pub async fn insert(
        &self,
        key: &str,
        vector: &[f32],
        text: String,
    ) -> Result<(), ContextraError> {
        self.col
            .insert(self.document(key, vector, text)?)
            .await
            .map(|_| ())
    }

    /// Fügt mehrere Dokumente mit je einem Chunk in einem Commit ein (`upsert_batch`).
    ///
    /// # Errors
    ///
    /// Ungültiger Schlüssel, falsche Dimension, zu großer Batch oder Commit-Fehler.
    pub async fn insert_batch(
        &self,
        docs: &[(String, Vec<f32>, String)],
    ) -> Result<(), ContextraError> {
        let writes = docs
            .iter()
            .map(|(key, vector, text)| self.document(key, vector, text.clone()))
            .collect::<Result<Vec<_>, _>>()?;
        self.col.upsert_batch(writes).await.map(|_| ())
    }

    fn document(
        &self,
        key: &str,
        vector: &[f32],
        text: String,
    ) -> Result<DocumentWrite, ContextraError> {
        Ok(DocumentWrite {
            collection: self.col.name().clone(),
            doc_key: DocKey::try_new(key.as_bytes().to_vec())?,
            chunks: vec![IngestChunk {
                chunk_index: 0,
                section_id: "s0".to_string(),
                text,
                vector: Some(vector.to_vec()),
                metadata: BTreeMap::new(),
                flags: RecordFlags::new(false, 0),
            }],
            source: ManifestSource {
                uri: format!("bench://{key}"),
                mime: "text/plain".to_string(),
                pages: 1,
            },
            acl_labels: BTreeSet::new(),
            expected_version: ExpectedVersion::Absent,
            embedding_fingerprint: BENCH_FINGERPRINT.to_vec(),
            ingested_at_ms: 0,
        })
    }

    /// Hybrid-Suche; liefert die Dokumentschlüssel der Treffer in Rangfolge.
    ///
    /// # Errors
    ///
    /// Fehler der Suche (z. B. falsche Vektordimension).
    pub async fn search(
        &self,
        text: Option<&str>,
        vector: Option<&[f32]>,
        k: usize,
    ) -> Result<Vec<String>, ContextraError> {
        let mut query = SearchQuery::new(BENCH_TENANT, k);
        query.text = text.map(str::to_string);
        query.vector = vector.map(<[f32]>::to_vec);
        let res = self.col.search(query).await?;
        Ok(res
            .hits
            .into_iter()
            .map(|h| String::from_utf8_lossy(h.doc_key.as_bytes()).into_owned())
            .collect())
    }

    /// Hybrid-Suche mit eigenen Fusionsgewichten (`vector`, `text`) statt der Standardwerte.
    ///
    /// # Errors
    ///
    /// Fehler der Suche.
    pub async fn search_weighted(
        &self,
        text: &str,
        vector: &[f32],
        k: usize,
        weights: (f64, f64),
    ) -> Result<Vec<String>, ContextraError> {
        let mut query = SearchQuery::new(BENCH_TENANT, k);
        query.text = Some(text.to_string());
        query.vector = Some(vector.to_vec());
        (query.vector_weight, query.text_weight) = weights;
        let res = self.col.search(query).await?;
        Ok(res
            .hits
            .into_iter()
            .map(|h| String::from_utf8_lossy(h.doc_key.as_bytes()).into_owned())
            .collect())
    }

    /// Wie [`Self::search`], liefert aber je Treffer die Nutzlastgröße in Bytes
    /// (Text, Schlüssel, Abschnitt und Quelle) für die Top-1-Nutzlastmessung (B-34).
    ///
    /// # Errors
    ///
    /// Fehler der Suche.
    pub async fn search_payload(
        &self,
        text: Option<&str>,
        vector: Option<&[f32]>,
        k: usize,
    ) -> Result<Vec<(String, usize)>, ContextraError> {
        let mut query = SearchQuery::new(BENCH_TENANT, k);
        query.text = text.map(str::to_string);
        query.vector = vector.map(<[f32]>::to_vec);
        let res = self.col.search(query).await?;
        Ok(res
            .hits
            .into_iter()
            .map(|h| {
                let bytes =
                    h.text.len() + h.doc_key.as_bytes().len() + h.section_id.len() + h.source.len();
                (
                    String::from_utf8_lossy(h.doc_key.as_bytes()).into_owned(),
                    bytes,
                )
            })
            .collect())
    }

    /// Der Vektorindex ist eingeschwungen (kein HNSW-Aufbau läuft oder ist fällig).
    pub fn vector_index_idle(&self) -> bool {
        self.col.vector_index_idle()
    }

    /// Löscht ein Dokument (`doc_key`) bis zur angegebenen Stufe.
    ///
    /// # Errors
    ///
    /// Ungültiger Schlüssel, unbekanntes Dokument, Fehler des Löschkerns oder eine niedrigere
    /// Stufe als verlangt: Sonst würde eine unvollständige Löschung als Messwert gezählt.
    pub async fn erase(
        &self,
        doc_key: &str,
        level: contextra_types::AwaitLevel,
    ) -> Result<(), ContextraError> {
        let target = contextra_engine::EraseTarget::Document {
            doc_key: DocKey::try_new(doc_key.as_bytes().to_vec())?,
        };
        let outcome = self.col.erase(target, level).await?;
        if !stage_reached(level, outcome.stage) {
            return Err(ContextraError::Internal(
                format!("Loeschung {level:?} erreichte nur {:?}", outcome.stage).into(),
            ));
        }
        Ok(())
    }

    /// Schließt die Engine sauber.
    ///
    /// # Errors
    ///
    /// Fehler beim Herunterfahren des Stores.
    pub async fn close(self) -> Result<(), ContextraError> {
        drop(self.col);
        self.engine.close().await
    }
}

/// `Restricted` ist keine Löschung und erfüllt deshalb keine verlangte Stufe außer `Accepted`.
fn stage_reached(level: contextra_types::AwaitLevel, stage: contextra_types::EraseStage) -> bool {
    use contextra_types::{AwaitLevel, EraseStage};
    match level {
        AwaitLevel::Accepted => true,
        AwaitLevel::Gated => matches!(
            stage,
            EraseStage::Gated | EraseStage::CryptoErased | EraseStage::Purging | EraseStage::Purged
        ),
        AwaitLevel::CryptoErased => {
            matches!(stage, EraseStage::CryptoErased | EraseStage::Purged)
        }
        AwaitLevel::Purged => stage == EraseStage::Purged,
    }
}

#[cfg(test)]
mod erase_stage_tests {
    use super::stage_reached;
    use contextra_types::{AwaitLevel, EraseStage};

    #[test]
    fn niedrigere_stufe_erfuellt_die_verlangte_nicht() {
        for stage in [
            EraseStage::Retired,
            EraseStage::Gated,
            EraseStage::CryptoErased,
            EraseStage::Purging,
            EraseStage::Restricted,
        ] {
            assert!(!stage_reached(AwaitLevel::Purged, stage), "{stage:?}");
        }
        assert!(stage_reached(AwaitLevel::Purged, EraseStage::Purged));
        assert!(!stage_reached(AwaitLevel::Gated, EraseStage::Retired));
        assert!(!stage_reached(AwaitLevel::Gated, EraseStage::Restricted));
    }
}
