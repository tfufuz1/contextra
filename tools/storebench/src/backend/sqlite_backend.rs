//! Backend B: `rusqlite` (bundled, FTS5, WAL, synchronous=FULL, Vektoren als BLOB).

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use contextra_text::{analyze, analyze_query, Analysis, AnalyzerConfig, Lang};
use contextra_types::ContextraError;
use rusqlite::{params, Connection, OpenFlags};

use super::{Backend, ChunkInput, SearchHit};

const DB_FILENAME: &str = "storebench.sqlite";

/// Backend B über `rusqlite` mit FTS5 auf demselben `contextra-text`-Analyzer.
pub struct SqliteBackend {
    db_path: PathBuf,
    writer: Mutex<Connection>,
    readers: Mutex<Vec<Connection>>,
    analyzer_cfg: AnalyzerConfig,
}

fn map_sql_err(e: rusqlite::Error) -> ContextraError {
    ContextraError::Internal(format!("sqlite: {e}").into())
}

fn configure_connection(conn: &Connection, read_only: bool) -> Result<(), ContextraError> {
    if !read_only {
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = FULL;
             PRAGMA secure_delete = ON;",
        )
        .map_err(map_sql_err)?;
    }
    conn.busy_timeout(std::time::Duration::from_secs(30))
        .map_err(map_sql_err)?;
    Ok(())
}

fn encode_vector(vec: &[f32]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(vec.len() * 4);
    for &v in vec {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    bytes
}

fn decode_cosine(blob: &[u8], query: &[f32], query_norm: f64) -> Option<f64> {
    if blob.len() != query.len().saturating_mul(4) || query.is_empty() {
        return None;
    }
    let mut dot = 0.0_f64;
    let mut norm_b = 0.0_f64;
    for (chunk_bytes, &q) in blob.chunks_exact(4).zip(query.iter()) {
        let Ok(arr): Result<[u8; 4], _> = chunk_bytes.try_into() else {
            return None;
        };
        let val = f32::from_le_bytes(arr);
        let vf = f64::from(val);
        let qf = f64::from(q);
        dot += vf * qf;
        norm_b += vf * vf;
    }
    let denom = query_norm * norm_b.sqrt();
    if denom <= 1e-12 {
        Some(0.0)
    } else {
        Some(dot / denom)
    }
}

fn build_fts5_query(text: &str, cfg: &AnalyzerConfig) -> Result<Option<String>, ContextraError> {
    let terms = analyze_query(text, cfg)
        .map_err(|e| ContextraError::Internal(format!("text analyze_query: {e}").into()))?;
    if terms.is_empty() {
        return Ok(None);
    }
    let mut parts = Vec::with_capacity(terms.len());
    for t in terms {
        let escaped = t.as_str().replace('"', "\"\"");
        parts.push(format!("\"{escaped}\""));
    }
    Ok(Some(parts.join(" OR ")))
}

impl SqliteBackend {
    fn acquire_reader(&self) -> Result<Connection, ContextraError> {
        {
            let mut guard = self
                .readers
                .lock()
                .map_err(|_| ContextraError::Internal("sqlite reader pool poisoned".into()))?;
            if let Some(conn) = guard.pop() {
                return Ok(conn);
            }
        }
        let conn = Connection::open_with_flags(
            &self.db_path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .map_err(map_sql_err)?;
        configure_connection(&conn, true)?;
        Ok(conn)
    }

    fn release_reader(&self, conn: Connection) {
        if let Ok(mut guard) = self.readers.lock() {
            guard.push(conn);
        }
    }

    fn search_fts(
        &self,
        conn: &Connection,
        fts_query: &str,
        k: usize,
    ) -> Result<Vec<SearchHit>, ContextraError> {
        let limit =
            i64::try_from(k).map_err(|_| ContextraError::InvalidInput("k overflow".into()))?;
        let mut stmt = conn
            .prepare_cached(
                "SELECT c.doc_key, c.chunk_index, -bm25(chunks_fts) AS score
                 FROM chunks_fts
                 JOIN chunks c ON c.id = chunks_fts.rowid
                 WHERE chunks_fts MATCH ?1
                 ORDER BY bm25(chunks_fts) ASC
                 LIMIT ?2",
            )
            .map_err(map_sql_err)?;
        let rows = stmt
            .query_map(params![fts_query, limit], |row| {
                let doc_key: String = row.get(0)?;
                let chunk_index: u32 = row.get(1)?;
                let score: f64 = row.get(2)?;
                Ok(SearchHit {
                    doc_key,
                    chunk_index,
                    score,
                })
            })
            .map_err(map_sql_err)?;

        let mut hits = Vec::with_capacity(k);
        for r in rows {
            hits.push(r.map_err(map_sql_err)?);
        }
        Ok(hits)
    }

    fn search_vector(
        &self,
        conn: &Connection,
        query: &[f32],
        k: usize,
    ) -> Result<Vec<SearchHit>, ContextraError> {
        let query_norm = query
            .iter()
            .map(|&v| {
                let f = f64::from(v);
                f * f
            })
            .sum::<f64>()
            .sqrt();
        if query_norm <= 1e-12 {
            return Ok(Vec::new());
        }
        let mut stmt = conn
            .prepare_cached(
                "SELECT doc_key, chunk_index, vector FROM chunks WHERE vector IS NOT NULL",
            )
            .map_err(map_sql_err)?;
        let mut rows = stmt.query([]).map_err(map_sql_err)?;
        let mut scored: Vec<SearchHit> = Vec::new();
        while let Some(row) = rows.next().map_err(map_sql_err)? {
            let doc_key: String = row.get(0).map_err(map_sql_err)?;
            let chunk_index: u32 = row.get(1).map_err(map_sql_err)?;
            let blob: Vec<u8> = row.get(2).map_err(map_sql_err)?;
            if let Some(score) = decode_cosine(&blob, query, query_norm) {
                scored.push(SearchHit {
                    doc_key,
                    chunk_index,
                    score,
                });
            }
        }
        scored.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(Ordering::Equal));
        scored.truncate(k);
        Ok(scored)
    }
}

impl Backend for SqliteBackend {
    fn open(dir: &Path, _dim: u32) -> Result<Self, ContextraError> {
        std::fs::create_dir_all(dir)?;
        let db_path = dir.join(DB_FILENAME);
        let writer_conn = Connection::open(&db_path).map_err(map_sql_err)?;
        configure_connection(&writer_conn, false)?;
        writer_conn
            .execute_batch(
                "CREATE TABLE IF NOT EXISTS chunks (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    doc_key TEXT NOT NULL,
                    chunk_index INTEGER NOT NULL,
                    raw_text TEXT NOT NULL,
                    tokenized_text TEXT NOT NULL,
                    vector BLOB
                );
                CREATE INDEX IF NOT EXISTS idx_chunks_doc_key ON chunks(doc_key);
                CREATE VIRTUAL TABLE IF NOT EXISTS chunks_fts USING fts5(
                    tokenized_text,
                    content='chunks',
                    content_rowid='id',
                    tokenize='unicode61'
                );
                CREATE TRIGGER IF NOT EXISTS chunks_ai AFTER INSERT ON chunks BEGIN
                    INSERT INTO chunks_fts(rowid, tokenized_text) VALUES (new.id, new.tokenized_text);
                END;
                CREATE TRIGGER IF NOT EXISTS chunks_ad AFTER DELETE ON chunks BEGIN
                    INSERT INTO chunks_fts(chunks_fts, rowid, tokenized_text) VALUES ('delete', old.id, old.tokenized_text);
                END;",
            )
            .map_err(map_sql_err)?;

        let analyzer_cfg = AnalyzerConfig {
            lang: Lang::De,
            ..Default::default()
        };

        Ok(Self {
            db_path,
            writer: Mutex::new(writer_conn),
            readers: Mutex::new(Vec::new()),
            analyzer_cfg,
        })
    }

    fn insert_doc(&self, doc_key: &str, chunks: &[ChunkInput]) -> Result<(), ContextraError> {
        let mut analysis = Analysis::default();
        let mut tokenized = Vec::with_capacity(chunks.len());
        for c in chunks {
            analyze(&c.text, &self.analyzer_cfg, &mut analysis)
                .map_err(|e| ContextraError::Internal(format!("text analyze: {e}").into()))?;
            let joined = analysis
                .terms
                .iter()
                .map(|t| t.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            tokenized.push(joined);
        }

        let mut writer = self
            .writer
            .lock()
            .map_err(|_| ContextraError::Internal("sqlite writer lock poisoned".into()))?;
        let tx = writer.transaction().map_err(map_sql_err)?;
        tx.execute("DELETE FROM chunks WHERE doc_key = ?1", params![doc_key])
            .map_err(map_sql_err)?;
        {
            let mut ins = tx
                .prepare_cached(
                    "INSERT INTO chunks (doc_key, chunk_index, raw_text, tokenized_text, vector)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                )
                .map_err(map_sql_err)?;
            for (idx, (c, tok)) in chunks.iter().zip(tokenized.iter()).enumerate() {
                let chunk_index = u32::try_from(idx)
                    .map_err(|_| ContextraError::InvalidInput("chunk_index overflow".into()))?;
                let vec_blob = c.vector.as_deref().map(encode_vector);
                ins.execute(params![doc_key, chunk_index, c.text, tok, vec_blob])
                    .map_err(map_sql_err)?;
            }
        }
        tx.commit().map_err(map_sql_err)?;
        Ok(())
    }

    fn search(
        &self,
        text: Option<&str>,
        vector: Option<&[f32]>,
        k: usize,
    ) -> Result<Vec<SearchHit>, ContextraError> {
        if k == 0 {
            return Ok(Vec::new());
        }
        let conn = self.acquire_reader()?;
        let res = match (text, vector) {
            (Some(q), None) => match build_fts5_query(q, &self.analyzer_cfg)? {
                Some(fts_q) => self.search_fts(&conn, &fts_q, k),
                None => Ok(Vec::new()),
            },
            (None, Some(v)) => self.search_vector(&conn, v, k),
            (Some(q), Some(v)) => {
                let candidate_k = k.saturating_mul(4).max(40);
                let text_hits = match build_fts5_query(q, &self.analyzer_cfg)? {
                    Some(fts_q) => self.search_fts(&conn, &fts_q, candidate_k)?,
                    None => Vec::new(),
                };
                let vec_hits = self.search_vector(&conn, v, candidate_k)?;
                let mut rrf: BTreeMap<(String, u32), f64> = BTreeMap::new();
                for (rank, h) in text_hits.into_iter().enumerate() {
                    let score = 1.0 / (60.0 + (rank as f64) + 1.0);
                    *rrf.entry((h.doc_key, h.chunk_index)).or_insert(0.0) += score;
                }
                for (rank, h) in vec_hits.into_iter().enumerate() {
                    let score = 1.0 / (60.0 + (rank as f64) + 1.0);
                    *rrf.entry((h.doc_key, h.chunk_index)).or_insert(0.0) += score;
                }
                let mut fused: Vec<SearchHit> = rrf
                    .into_iter()
                    .map(|((doc_key, chunk_index), score)| SearchHit {
                        doc_key,
                        chunk_index,
                        score,
                    })
                    .collect();
                fused.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(Ordering::Equal));
                fused.truncate(k);
                Ok(fused)
            }
            (None, None) => Ok(Vec::new()),
        };
        self.release_reader(conn);
        res
    }

    fn delete_doc(&mut self, doc_key: &str) -> Result<(), ContextraError> {
        let mut writer = self
            .writer
            .lock()
            .map_err(|_| ContextraError::Internal("sqlite writer lock poisoned".into()))?;
        writer
            .execute_batch("PRAGMA secure_delete = ON;")
            .map_err(map_sql_err)?;
        let tx = writer.transaction().map_err(map_sql_err)?;
        tx.execute("DELETE FROM chunks WHERE doc_key = ?1", params![doc_key])
            .map_err(map_sql_err)?;
        tx.commit().map_err(map_sql_err)?;
        // Bestehende Reader schließen, damit wal_checkpoint(TRUNCATE) und VACUUM greifen.
        if let Ok(mut guard) = self.readers.lock() {
            guard.clear();
        }
        writer
            .execute_batch("PRAGMA wal_checkpoint(TRUNCATE); VACUUM;")
            .map_err(map_sql_err)?;
        Ok(())
    }

    fn close(self) -> Result<(), ContextraError> {
        if let Ok(mut guard) = self.readers.lock() {
            guard.clear();
        }
        let writer = self
            .writer
            .into_inner()
            .map_err(|_| ContextraError::Internal("sqlite writer lock poisoned".into()))?;
        writer.close().map_err(|(_, e)| map_sql_err(e))?;
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod durability_tests {
    use super::*;

    /// Der Vergleich ist nur fair, wenn auch SQLite jeden Commit mit fsync abschließt.
    #[test]
    fn writer_laeuft_mit_wal_und_synchronous_full() {
        let dir = tempfile::tempdir().unwrap();
        let be = SqliteBackend::open(dir.path(), 4).unwrap();
        let conn = be.writer.lock().unwrap();
        let mode: String = conn
            .query_row("PRAGMA journal_mode", [], |r| r.get(0))
            .unwrap();
        let sync: i64 = conn
            .query_row("PRAGMA synchronous", [], |r| r.get(0))
            .unwrap();
        assert_eq!((mode.as_str(), sync), ("wal", 2));
    }
}
