//! Persistente hybride Contextra-RAG-Engine für Entwicklung & Benchmarking.
//!
//! Kombiniert die produktiven Ring-0/1-Bausteine von Contextra:
//! - [`contextra_store::LsmStorage`] (WAL + CRC32 + MemTable + SSTable V4) als Single Source of Truth
//! - [`contextra_text::Bm25Scorer`] (persistenter invertierter Index mit deutscher Morphologie)
//! - [`contextra_vector::VectorIndex`] (exakte Cosine-Suche im RAM, aus dem Store aufgebaut)
//! - Reciprocal Rank Fusion mit deterministischem Tie-Break (`contextra_types::RRF_K`)

use crate::thermal::ThermalGuard;
use anyhow::{anyhow, bail, Context, Result};
use contextra_ports::{Clock, EmbeddingProvider, StorageEngine, SystemClock};
use contextra_store::{LsmConfig, LsmStorage};
use contextra_text::Bm25Scorer;
use contextra_types::{ChunkSlot, DocId, TxId, RRF_K};
use contextra_vector::{DistanceMetric, RoaringBitmap, SearchRequest, VectorIndex};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, PoisonError, RwLock};

const META_DIM_KEY: &[u8] = b"meta:dim";
const META_NEXT_DOC_ID_KEY: &[u8] = b"meta:next_doc_id";
const META_NEXT_TX_ID_KEY: &[u8] = b"meta:next_tx_id";
const FILE_PREFIX: &str = "file:";
const DOC_PREFIX: &str = "doc:";
const VEC_PREFIX: &str = "vec:";

/// Persistierter Dokument-/Code-Abschnitt mit Zeilenherkunft.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredChunk {
    pub doc_id: u64,
    pub rel_path: String,
    pub start_line: usize,
    pub end_line: usize,
    pub kind: String,
    pub title: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct FileManifestEntry {
    blake3_hex: String,
    doc_ids: Vec<u64>,
}

/// Einzelner Treffer der hybriden Contextra-Suche inkl. Signal-Provenienz.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HybridHit {
    pub chunk: StoredChunk,
    pub rrf_score: f32,
    pub bm25_rank: Option<usize>,
    pub bm25_score: Option<f32>,
    pub vector_rank: Option<usize>,
    pub vector_score: Option<f32>,
}

/// Zusammenfassung eines Indizierungslaufs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IndexSummary {
    pub scanned_files: usize,
    pub updated_files: usize,
    pub unchanged_files: usize,
    pub indexed_chunks: usize,
    pub total_active_chunks: usize,
    pub elapsed_ms: f64,
}

/// Statusübersicht der Engine.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineStatus {
    pub db_path: String,
    pub dimension: usize,
    pub active_chunks: usize,
    pub tracked_files: usize,
    pub lsm_segments: usize,
    pub lsm_total_bytes: u64,
    pub lsm_memtable_bytes: u64,
    pub hnsw_vectors: usize,
}

/// Hybride Contextra-Engine auf Basis von `LsmStorage`, `Bm25Scorer`, `HnswIndex` und `rrf_fuse`.
pub struct ContextraDevEngine {
    db_path: PathBuf,
    dimension: usize,
    storage: Arc<LsmStorage>,
    bm25: Bm25Scorer<LsmStorage>,
    vectors: RwLock<Vectors>,
    next_doc_id: AtomicU64,
    next_tx_id: AtomicU64,
}

impl ContextraDevEngine {
    /// Öffnet oder initialisiert eine persistente Contextra-Instanz unter `db_path`.
    pub async fn open(db_path: impl AsRef<Path>, dimension: usize) -> Result<Self> {
        if dimension == 0 {
            bail!("Embedding-Dimension muss > 0 sein");
        }
        let db_dir = db_path.as_ref().to_path_buf();
        let lsm_dir = db_dir.join("lsm");
        fs::create_dir_all(&lsm_dir).with_context(|| {
            format!(
                "Konnte Datenbankverzeichnis {} nicht anlegen",
                lsm_dir.display()
            )
        })?;

        let lsm_cfg = LsmConfig {
            path: lsm_dir,
            ..Default::default()
        };
        let storage = Arc::new(
            LsmStorage::open(lsm_cfg)
                .await
                .map_err(|e| anyhow!("LsmStorage::open fehlgeschlagen: {e}"))?,
        );

        // Prüfe oder initialisiere gespeicherte Vektordimension
        let stored_dim = match storage
            .get(META_DIM_KEY)
            .await
            .map_err(|e| anyhow!("{e}"))?
        {
            Some(bytes) if bytes.len() == 4 => {
                let arr: [u8; 4] = bytes
                    .as_ref()
                    .try_into()
                    .map_err(|_| anyhow!("Ungültiges meta:dim Format"))?;
                Some(u32::from_le_bytes(arr) as usize)
            }
            _ => None,
        };

        if let Some(existing_dim) = stored_dim {
            if existing_dim != dimension {
                bail!(
                    "Dimensionskonflikt in {}: Datenbank hat Dimension {existing_dim}, angefordert wurde {dimension}",
                    db_dir.display()
                );
            }
        } else {
            let init_tx = TxId(1);
            let dim_u32 = u32::try_from(dimension).context("Dimension zu groß")?;
            storage
                .put(init_tx, META_DIM_KEY, &dim_u32.to_le_bytes())
                .await
                .map_err(|e| anyhow!("{e}"))?;
            storage.commit(init_tx).await.map_err(|e| anyhow!("{e}"))?;
        }

        let init_doc_id = read_u64_meta(&storage, META_NEXT_DOC_ID_KEY)
            .await?
            .unwrap_or(1);
        let last_store_tx = storage.last_tx_id().await.map(|t| t.0).unwrap_or(1);
        let init_tx_id = read_u64_meta(&storage, META_NEXT_TX_ID_KEY)
            .await?
            .unwrap_or(2)
            .max(last_store_tx.saturating_add(1));

        let bm25 = Bm25Scorer::new(Arc::clone(&storage), "ctxdev");

        let mut vectors = Vectors::new();

        // Baue den Vektorindex deterministisch aus den in LsmStorage persistierten Vektoren
        let stored_vecs = storage
            .scan_prefix(VEC_PREFIX.as_bytes())
            .await
            .map_err(|e| anyhow!("{e}"))?;
        for (k, v) in stored_vecs {
            if let Some(doc_id) = parse_prefixed_u64(&k, VEC_PREFIX) {
                if let Some(vec_f32) = decode_f32_vec(&v, dimension) {
                    vectors.insert(doc_id, &vec_f32)?;
                }
            }
        }

        Ok(Self {
            db_path: db_dir,
            dimension,
            storage,
            bm25,
            vectors: RwLock::new(vectors),
            next_doc_id: AtomicU64::new(init_doc_id),
            next_tx_id: AtomicU64::new(init_tx_id),
        })
    }

    fn alloc_tx(&self) -> TxId {
        TxId(self.next_tx_id.fetch_add(1, Ordering::SeqCst))
    }

    fn alloc_doc_id(&self) -> u64 {
        self.next_doc_id.fetch_add(1, Ordering::SeqCst)
    }

    /// Speichert eine Menge vorab eingebetteter Chunks transaktional in LSM, BM25 und HNSW.
    pub async fn insert_embedded_chunks(
        &self,
        chunks: &[(StoredChunk, Vec<f32>, Option<String>)],
    ) -> Result<()> {
        if chunks.is_empty() {
            return Ok(());
        }
        let tx = self.alloc_tx();
        for (chunk, embedding, bm25_override) in chunks {
            if embedding.len() != self.dimension {
                bail!(
                    "Embedding-Dimension {} passt nicht zu Index-Dimension {}",
                    embedding.len(),
                    self.dimension
                );
            }
            let doc_key = format_u64_key(DOC_PREFIX, chunk.doc_id);
            let vec_key = format_u64_key(VEC_PREFIX, chunk.doc_id);
            let doc_bytes = serde_json::to_vec(chunk)?;
            let vec_bytes = encode_f32_vec(embedding);

            self.storage
                .put(tx, doc_key.as_bytes(), &doc_bytes)
                .await
                .map_err(|e| anyhow!("{e}"))?;
            self.storage
                .put(tx, vec_key.as_bytes(), &vec_bytes)
                .await
                .map_err(|e| anyhow!("{e}"))?;

            let text_for_bm25 = match bm25_override {
                Some(t) => t.clone(),
                None => format!("{}\n{}\n{}", chunk.rel_path, chunk.title, chunk.content),
            };
            self.bm25
                .insert(tx, DocId::from(chunk.doc_id), &text_for_bm25)
                .await
                .map_err(|e| anyhow!("{e}"))?;
        }

        let next_doc = self.next_doc_id.load(Ordering::SeqCst).max(
            chunks
                .iter()
                .map(|(c, _, _)| c.doc_id.saturating_add(1))
                .max()
                .unwrap_or(1),
        );
        self.next_doc_id.store(next_doc, Ordering::SeqCst);
        let next_tx = self.next_tx_id.load(Ordering::SeqCst);

        self.storage
            .put(tx, META_NEXT_DOC_ID_KEY, &next_doc.to_le_bytes())
            .await
            .map_err(|e| anyhow!("{e}"))?;
        self.storage
            .put(tx, META_NEXT_TX_ID_KEY, &next_tx.to_le_bytes())
            .await
            .map_err(|e| anyhow!("{e}"))?;

        self.bm25.commit(tx).await.map_err(|e| anyhow!("{e}"))?;
        self.storage.commit(tx).await.map_err(|e| anyhow!("{e}"))?;
        let mut vectors = self.vectors.write().unwrap_or_else(PoisonError::into_inner);
        for (chunk, embedding, _) in chunks {
            vectors.insert(chunk.doc_id, embedding)?;
        }
        Ok(())
    }

    /// Indiziert das Contextra-Repository inkrementell (überspringt unveränderte Dateien per BLAKE3-Hash).
    pub async fn index_workspace(
        &self,
        repo_root: &Path,
        embedder: &dyn EmbeddingProvider,
    ) -> Result<IndexSummary> {
        let clock = SystemClock::new();
        let t0_ns = clock.monotonic_nanos();
        let mut thermal = ThermalGuard::default();
        let files = collect_workspace_files(repo_root)?;
        let mut summary = IndexSummary {
            scanned_files: files.len(),
            ..Default::default()
        };

        for abs_path in files {
            thermal.ensure_safe("index_workspace").await?;
            let rel_path = abs_path
                .strip_prefix(repo_root)
                .unwrap_or(&abs_path)
                .to_string_lossy()
                .replace('\\', "/");

            let raw = match fs::read_to_string(&abs_path) {
                Ok(s) => s,
                Err(_) => continue,
            };
            if raw.trim().is_empty() {
                continue;
            }
            let hash_hex = blake3::hash(raw.as_bytes()).to_hex().to_string();
            let file_key = format!("{FILE_PREFIX}{rel_path}");

            let existing = match self
                .storage
                .get(file_key.as_bytes())
                .await
                .map_err(|e| anyhow!("{e}"))?
            {
                Some(b) => serde_json::from_slice::<FileManifestEntry>(&b).ok(),
                None => None,
            };

            if let Some(ref entry) = existing {
                if entry.blake3_hex == hash_hex {
                    summary.unchanged_files += 1;
                    continue;
                }
                // Entferne veraltete Chunks dieser Datei vor Neuindizierung
                let del_tx = self.alloc_tx();
                for &old_id in &entry.doc_ids {
                    let dk = format_u64_key(DOC_PREFIX, old_id);
                    let vk = format_u64_key(VEC_PREFIX, old_id);
                    self.storage
                        .delete(del_tx, dk.as_bytes())
                        .await
                        .map_err(|e| anyhow!("{e}"))?;
                    self.storage
                        .delete(del_tx, vk.as_bytes())
                        .await
                        .map_err(|e| anyhow!("{e}"))?;
                    self.bm25
                        .delete(del_tx, DocId::from(old_id))
                        .await
                        .map_err(|e| anyhow!("{e}"))?;
                }
                self.bm25.commit(del_tx).await.map_err(|e| anyhow!("{e}"))?;
                self.storage
                    .commit(del_tx)
                    .await
                    .map_err(|e| anyhow!("{e}"))?;
                let mut vectors = self.vectors.write().unwrap_or_else(PoisonError::into_inner);
                for &old_id in &entry.doc_ids {
                    vectors.delete(old_id)?;
                }
            }

            let raw_chunks = chunk_source_file(&rel_path, &raw);
            if raw_chunks.is_empty() {
                continue;
            }

            let mut stored_chunks = Vec::with_capacity(raw_chunks.len());
            let mut embed_inputs = Vec::with_capacity(raw_chunks.len());
            for (start_line, end_line, kind, title, content) in raw_chunks {
                let doc_id = self.alloc_doc_id();
                embed_inputs.push(format!(
                    "Datei: {rel_path} (Zeile {start_line}-{end_line}) | {title}\n{content}"
                ));
                stored_chunks.push(StoredChunk {
                    doc_id,
                    rel_path: rel_path.clone(),
                    start_line,
                    end_line,
                    kind,
                    title,
                    content,
                });
            }

            // Batch-Embedding in Gruppen zu 4 Chunks (thermisch & speicherschonend für Vega 8 iGPU)
            let mut all_vecs: Vec<Vec<f32>> = Vec::with_capacity(embed_inputs.len());
            for batch_slice in embed_inputs.chunks(4) {
                thermal.ensure_safe("embed_batch").await?;
                let refs: Vec<&str> = batch_slice.iter().map(String::as_str).collect();
                let batch_vecs = embedder
                    .embed_batch(&refs)
                    .await
                    .map_err(|e| anyhow!("Embedding fehlgeschlagen für {rel_path}: {e}"))?;
                all_vecs.extend(batch_vecs);
            }

            let mut doc_ids = Vec::with_capacity(stored_chunks.len());
            let mut pairs = Vec::with_capacity(stored_chunks.len());
            for (chunk, vec) in stored_chunks.into_iter().zip(all_vecs) {
                doc_ids.push(chunk.doc_id);
                pairs.push((chunk, vec, None));
            }
            summary.indexed_chunks += pairs.len();
            self.insert_embedded_chunks(&pairs).await?;

            let manifest_tx = self.alloc_tx();
            let entry_bytes = serde_json::to_vec(&FileManifestEntry {
                blake3_hex: hash_hex,
                doc_ids,
            })?;
            self.storage
                .put(manifest_tx, file_key.as_bytes(), &entry_bytes)
                .await
                .map_err(|e| anyhow!("{e}"))?;
            self.storage
                .commit(manifest_tx)
                .await
                .map_err(|e| anyhow!("{e}"))?;
            summary.updated_files += 1;
        }

        self.storage.flush().await.map_err(|e| anyhow!("{e}"))?;

        let status = self.status().await?;
        summary.total_active_chunks = status.active_chunks;
        summary.elapsed_ms = clock.monotonic_nanos().saturating_sub(t0_ns) as f64 / 1_000_000.0;
        Ok(summary)
    }

    /// Führt eine reine BM25-Suche aus.
    pub async fn search_bm25_only(&self, query: &str, k: usize) -> Result<Vec<HybridHit>> {
        let hits = self
            .bm25
            .search(query, k)
            .await
            .map_err(|e| anyhow!("{e}"))?;
        let mut out = Vec::with_capacity(hits.len());
        for (idx, h) in hits.into_iter().enumerate() {
            if let Some(chunk) = self.load_chunk(h.doc_id.inner()).await? {
                out.push(HybridHit {
                    chunk,
                    rrf_score: h.score,
                    bm25_rank: Some(idx + 1),
                    bm25_score: Some(h.score),
                    vector_rank: None,
                    vector_score: None,
                });
            }
        }
        Ok(out)
    }

    /// Führt eine reine HNSW-Vektorsuche aus.
    pub async fn search_vector_only(
        &self,
        query_embedding: &[f32],
        k: usize,
    ) -> Result<Vec<HybridHit>> {
        let hits = self.search_vectors(query_embedding, k)?;
        let mut out = Vec::with_capacity(hits.len());
        for (idx, h) in hits.into_iter().enumerate() {
            let (doc_id, score) = h;
            if let Some(chunk) = self.load_chunk(doc_id).await? {
                out.push(HybridHit {
                    chunk,
                    rrf_score: score,
                    bm25_rank: None,
                    bm25_score: None,
                    vector_rank: Some(idx + 1),
                    vector_score: Some(score),
                });
            }
        }
        Ok(out)
    }

    /// Hybride Contextra-Suche: BM25 + HNSW + Reciprocal Rank Fusion (`RRF_K`).
    pub async fn search_hybrid(
        &self,
        query: &str,
        embedder: &dyn EmbeddingProvider,
        k: usize,
    ) -> Result<Vec<HybridHit>> {
        let query_vec = embedder
            .embed(query)
            .await
            .map_err(|e| anyhow!("Query-Embedding fehlgeschlagen: {e}"))?;
        self.search_hybrid_with_embedding(query, &query_vec, k)
            .await
    }

    /// Hybride Suche bei bereits berechnetem Query-Vektor (für latenzisolierte Benchmarks).
    pub async fn search_hybrid_with_embedding(
        &self,
        query: &str,
        query_vec: &[f32],
        k: usize,
    ) -> Result<Vec<HybridHit>> {
        let candidate_k = (k.saturating_mul(4)).clamp(16, 100);
        let bm25_docs = self
            .bm25
            .search(query, candidate_k)
            .await
            .map_err(|e| anyhow!("{e}"))?;
        let vec_docs = self.search_vectors(query_vec, candidate_k)?;

        let mut bm25_meta: BTreeMap<String, (usize, f32)> = BTreeMap::new();
        let mut bm25_ids = Vec::with_capacity(bm25_docs.len());
        for (idx, d) in bm25_docs.into_iter().enumerate() {
            let id_str = d.doc_id.inner().to_string();
            bm25_meta.insert(id_str.clone(), (idx + 1, d.score));
            bm25_ids.push(id_str);
        }

        let mut vec_meta: BTreeMap<String, (usize, f32)> = BTreeMap::new();
        let mut vec_ids = Vec::with_capacity(vec_docs.len());
        for (idx, d) in vec_docs.into_iter().enumerate() {
            let (doc_id, score) = d;
            let id_str = doc_id.to_string();
            vec_meta.insert(id_str.clone(), (idx + 1, score));
            vec_ids.push(id_str);
        }

        let mut scores: BTreeMap<String, f64> = BTreeMap::new();
        let rrf_k = f64::from(RRF_K);
        for list in [&bm25_ids, &vec_ids] {
            let mut seen = std::collections::BTreeSet::new();
            for (rank0, id) in list.iter().enumerate() {
                if seen.insert(id) {
                    *scores.entry(id.clone()).or_insert(0.0) +=
                        1.0 / (rrf_k + (rank0 as f64 + 1.0));
                }
            }
        }
        let mut fused: Vec<(String, f32)> =
            scores.into_iter().map(|(id, s)| (id, s as f32)).collect();
        fused.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

        let mut out = Vec::with_capacity(k);
        for (id, score) in fused.into_iter().take(k) {
            if let Ok(doc_id) = id.parse::<u64>() {
                if let Some(chunk) = self.load_chunk(doc_id).await? {
                    let bm = bm25_meta.get(&id).copied();
                    let vc = vec_meta.get(&id).copied();
                    out.push(HybridHit {
                        chunk,
                        rrf_score: score,
                        bm25_rank: bm.map(|x| x.0),
                        bm25_score: bm.map(|x| x.1),
                        vector_rank: vc.map(|x| x.0),
                        vector_score: vc.map(|x| x.1),
                    });
                }
            }
        }
        Ok(out)
    }

    /// Liefert `(doc_id, Ähnlichkeit)`, beste Treffer zuerst.
    fn search_vectors(&self, query: &[f32], k: usize) -> Result<Vec<(u64, f32)>> {
        self.vectors
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .search(query, k)
    }

    pub async fn load_chunk(&self, doc_id: u64) -> Result<Option<StoredChunk>> {
        let key = format_u64_key(DOC_PREFIX, doc_id);
        match self
            .storage
            .get(key.as_bytes())
            .await
            .map_err(|e| anyhow!("{e}"))?
        {
            Some(bytes) => {
                let parsed: StoredChunk = serde_json::from_slice(&bytes)?;
                Ok(Some(parsed))
            }
            None => Ok(None),
        }
    }

    pub async fn status(&self) -> Result<EngineStatus> {
        let lsm_stats = self.storage.stats().await.map_err(|e| anyhow!("{e}"))?;
        let docs = self
            .storage
            .scan_prefix(DOC_PREFIX.as_bytes())
            .await
            .map_err(|e| anyhow!("{e}"))?;
        let files = self
            .storage
            .scan_prefix(FILE_PREFIX.as_bytes())
            .await
            .map_err(|e| anyhow!("{e}"))?;
        Ok(EngineStatus {
            db_path: self.db_path.display().to_string(),
            dimension: self.dimension,
            active_chunks: docs.len(),
            tracked_files: files.len(),
            lsm_segments: lsm_stats.num_segments,
            lsm_total_bytes: lsm_stats.total_size_bytes,
            lsm_memtable_bytes: lsm_stats.memtable_size_bytes,
            hnsw_vectors: self
                .vectors
                .read()
                .unwrap_or_else(PoisonError::into_inner)
                .live_count(),
        })
    }
}

/// Vektorindex samt der Menge lebender Slots. `doc_id`s werden nie wiederverwendet,
/// daher dient die `doc_id` direkt als Slot.
struct Vectors {
    index: VectorIndex,
    live: RoaringBitmap,
}

impl Vectors {
    fn new() -> Self {
        Self {
            index: VectorIndex::with_default_threshold(DistanceMetric::Cosine),
            live: RoaringBitmap::new(),
        }
    }

    fn insert(&mut self, doc_id: u64, vector: &[f32]) -> Result<()> {
        let slot = u32::try_from(doc_id).context("doc_id übersteigt den Slot-Bereich")?;
        self.index
            .insert(ChunkSlot(slot), vector)
            .map_err(|e| anyhow!("{e}"))?;
        self.live.insert(slot);
        Ok(())
    }

    fn delete(&mut self, doc_id: u64) -> Result<()> {
        let slot = u32::try_from(doc_id).context("doc_id übersteigt den Slot-Bereich")?;
        if self.live.remove(slot) {
            self.index
                .delete(ChunkSlot(slot))
                .map_err(|e| anyhow!("{e}"))?;
        }
        Ok(())
    }

    fn search(&self, query: &[f32], k: usize) -> Result<Vec<(u64, f32)>> {
        let hits = self
            .index
            .search(&SearchRequest::new(query, k, &self.live))
            .map_err(|e| anyhow!("{e}"))?;
        Ok(hits
            .into_iter()
            .map(|(slot, distance)| (u64::from(slot.as_u32()), 1.0 - distance))
            .collect())
    }

    fn live_count(&self) -> usize {
        self.live.len() as usize
    }
}

async fn read_u64_meta(storage: &LsmStorage, key: &[u8]) -> Result<Option<u64>> {
    match storage.get(key).await.map_err(|e| anyhow!("{e}"))? {
        Some(b) if b.len() == 8 => {
            let arr: [u8; 8] = b
                .as_ref()
                .try_into()
                .map_err(|_| anyhow!("Ungültiges u64-Metadatenformat"))?;
            Ok(Some(u64::from_le_bytes(arr)))
        }
        _ => Ok(None),
    }
}

fn format_u64_key(prefix: &str, id: u64) -> String {
    format!("{prefix}{id:016x}")
}

fn parse_prefixed_u64(key: &[u8], prefix: &str) -> Option<u64> {
    let s = std::str::from_utf8(key).ok()?;
    let hex_part = s.strip_prefix(prefix)?;
    u64::from_str_radix(hex_part, 16).ok()
}

fn encode_f32_vec(vec: &[f32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(vec.len() * 4);
    for &v in vec {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

fn decode_f32_vec(bytes: &[u8], expected_dim: usize) -> Option<Vec<f32>> {
    if bytes.len() != expected_dim * 4 {
        return None;
    }
    let (chunks, rem) = bytes.as_chunks::<4>();
    if !rem.is_empty() {
        return None;
    }
    let mut out = Vec::with_capacity(expected_dim);
    for &arr in chunks {
        out.push(f32::from_le_bytes(arr));
    }
    Some(out)
}

/// Sammelt die normativen Spezifikationen, Agent-Regeln und Rust-Quellen des Contextra-Repos.
/// Überspringt generierte Großdateien gemäß `CLAUDE.md` §2 (`CONTEXTRA_INTERFACE_SPECIFICATION*`, `crate-coupling-report.md`).
fn collect_workspace_files(repo_root: &Path) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for top in [
        "AGENTS.md",
        "CLAUDE.md",
        "capabilities.toml",
        "clippy.toml",
        "deny.toml",
    ] {
        let p = repo_root.join(top);
        if p.is_file() {
            out.push(p);
        }
    }
    walk_selected(&repo_root.join("docs"), &mut out)?;
    walk_selected(&repo_root.join("crates"), &mut out)?;
    walk_selected(&repo_root.join("benchmarks"), &mut out)?;
    out.sort();
    Ok(out)
}

fn walk_selected(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return Ok(()),
    };
    for entry_res in entries {
        let entry = match entry_res {
            Ok(e) => e,
            Err(_) => continue,
        };
        let path = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();

        if path.is_dir() {
            if matches!(
                name_str.as_ref(),
                "target"
                    | ".git"
                    | "node_modules"
                    | "results_old"
                    | "fuzz"
                    | "fixtures"
                    | "__pycache__"
            ) {
                continue;
            }
            walk_selected(&path, out)?;
            continue;
        }

        // Überspringe generierte Berichte > 180 KB gemäß CLAUDE.md §2
        if name_str.starts_with("CONTEXTRA_INTERFACE_SPECIFICATION")
            || name_str == "crate-coupling-report.md"
        {
            continue;
        }
        let meta = match fs::metadata(&path) {
            Ok(m) => m,
            Err(_) => continue,
        };
        if meta.len() > 180_000 {
            continue;
        }

        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        let keep = match ext {
            "md" | "toml" => true,
            "rs" => {
                // Indiziere Kern-Quelldateien (`src/`), überspringe riesige Testsuiten für kompakten Dogfooding-Index
                let path_str = path.to_string_lossy();
                (path_str.contains("/src/") || path_str.contains("\\src\\"))
                    && !name_str.ends_with("tests.rs")
            }
            _ => false,
        };
        if keep {
            out.push(path);
        }
    }
    Ok(())
}

/// Zerlegt Markdown-, TOML- und Rust-Dateien zeilengenau in semantische Abschnitte (~90 Zeilen / ~2.800 Zeichen).
fn chunk_source_file(rel_path: &str, text: &str) -> Vec<(usize, usize, String, String, String)> {
    let kind = if rel_path.ends_with(".rs") {
        "rust"
    } else if rel_path.ends_with(".md") {
        "markdown"
    } else {
        "config"
    }
    .to_string();

    let lines: Vec<&str> = text.lines().collect();
    if lines.is_empty() {
        return Vec::new();
    }

    let max_lines = 75usize;
    let max_chars = 2_600usize;
    let overlap_lines = 8usize;

    let mut chunks = Vec::new();
    let mut idx = 0usize;
    let mut current_heading = rel_path.to_string();

    while idx < lines.len() {
        let start_idx = idx;
        let mut char_count = 0usize;
        let mut end_idx = idx;
        let mut chunk_title = current_heading.clone();

        while end_idx < lines.len() {
            let line = lines.get(end_idx).copied().unwrap_or("");
            let trimmed = line.trim();

            if kind == "markdown" && trimmed.starts_with('#') {
                if end_idx > start_idx + 12 {
                    break;
                }
                current_heading = trimmed.trim_start_matches('#').trim().to_string();
                chunk_title = current_heading.clone();
            } else if kind == "rust"
                && (trimmed.starts_with("pub struct ")
                    || trimmed.starts_with("pub enum ")
                    || trimmed.starts_with("pub trait ")
                    || trimmed.starts_with("pub fn ")
                    || trimmed.starts_with("pub async fn ")
                    || trimmed.starts_with("impl ")
                    || trimmed.starts_with("impl<"))
            {
                if end_idx > start_idx + 20 && char_count > 900 {
                    break;
                }
                chunk_title = trimmed.trim_end_matches('{').chars().take(80).collect();
            }

            char_count += line.len() + 1;
            end_idx += 1;

            if (end_idx - start_idx) >= max_lines || char_count >= max_chars {
                break;
            }
        }

        let slice = lines.get(start_idx..end_idx).unwrap_or(&[]);
        let body = slice.join("\n");
        if !body.trim().is_empty() {
            chunks.push((start_idx + 1, end_idx, kind.clone(), chunk_title, body));
        }

        if end_idx >= lines.len() {
            break;
        }
        idx = end_idx.saturating_sub(overlap_lines).max(start_idx + 1);
    }

    chunks
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn chunk(doc_id: u64, content: &str) -> (StoredChunk, Vec<f32>, Option<String>) {
        let mut vec = vec![0.0; 4];
        vec[doc_id as usize % 4] = 1.0;
        let chunk = StoredChunk {
            doc_id,
            rel_path: "a.rs".into(),
            start_line: 1,
            end_line: 2,
            kind: "fn".into(),
            title: content.into(),
            content: content.into(),
        };
        (chunk, vec, None)
    }

    #[tokio::test]
    async fn suche_nach_einfuegen_und_neu_oeffnen() {
        let dir = tempfile::tempdir().unwrap();
        let engine = ContextraDevEngine::open(dir.path(), 4).await.unwrap();
        engine
            .insert_embedded_chunks(&[chunk(1, "speicherkern"), chunk(2, "vektorsuche")])
            .await
            .unwrap();
        let hits = engine
            .search_vector_only(&[0.0, 0.0, 1.0, 0.0], 1)
            .await
            .unwrap();
        assert_eq!(hits[0].chunk.doc_id, 2);
        assert!((hits[0].vector_score.unwrap() - 1.0).abs() < 1e-5);
        assert_eq!(
            engine.search_bm25_only("speicherkern", 5).await.unwrap()[0]
                .chunk
                .doc_id,
            1
        );
        assert_eq!(engine.status().await.unwrap().hnsw_vectors, 2);
        drop(engine);

        let engine = ContextraDevEngine::open(dir.path(), 4).await.unwrap();
        let hits = engine
            .search_vector_only(&[0.0, 1.0, 0.0, 0.0], 1)
            .await
            .unwrap();
        assert_eq!(hits[0].chunk.doc_id, 1);
        assert_eq!(engine.status().await.unwrap().hnsw_vectors, 2);
    }
}
