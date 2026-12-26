//! Ende-zu-Ende-Ingest-Messung: Extraktion -> Chunking -> deterministisches Test-Embedding ->
//! dauerhafter Commit -> Suche, jeweils unverschlüsselt und verschlüsselt.
//!
//! Kein Sprachmodell und kein Netz: Das Embedding ist eine Feature-Hashing-Funktion über Wörter
//! (`embed_test`), deterministisch und ohne Zufall.
//!
//! Jede Messung prüft ihre Wirkung außerhalb des gemessenen Abschnitts und bricht bei
//! Abweichung ab: Chunkanzahl > 0, `WriteOutcome::Committed`, das Dokument ist nach dem Commit
//! findbar. Die Suchmessung prüft zusätzlich nach Neuöffnung des Stores (Dauerhaftigkeit).
//!
//! Gemessen werden:
//! - `ingest_e2e_{plain,encrypted}/extract_chunk_embed_commit`: je Iteration ein neues Dokument.
//! - `search_e2e_{plain,encrypted}/search_after_reopen`: Suche auf dem neu geöffneten Store.
//!
//! Die Daten liegen in `tempfile`-Verzeichnissen im Messmedium (`BENCH_DATA_DIR` bzw. `target/`)
//! nach erfolgreicher `require_real_fsync_in`-Prüfung, wie `engine_core_bench`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::disallowed_methods
)]

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use contextra::{
    CollectionHandle, CollectionName, Contextra, ContextraError, DocKey, DocumentWrite,
    ExpectedVersion, IngestChunk, ManifestSource, RecordFlags, SearchQuery, SearchResponse,
    TenantId, WriteOutcome,
};
use contextra_ingest::detect::{detect, DetectHints};
use contextra_ingest::extractor::{ExtractContext, ResourceBudget};
use contextra_ingest::limits::{ExtractPolicy, IngestLimits};
use contextra_ingest::registry::ExtractorRegistry;
use contextra_ingest::sections::sections;
use contextra_testkit::bench_support::{bench_data_dir, require_real_fsync_in};
use criterion::{criterion_group, criterion_main, Criterion};
use tempfile::TempDir;

const DIM: usize = 32;
const DIM_U64: u64 = 32;
const DIM_U32: u32 = 32;
const FINGERPRINT: &[u8] = b"contextra-bench-testembedding-v1";
const COLLECTION: &str = "ingest_e2e";
const PASSPHRASE: &str = "contextra-bench-passphrase";
const SECTIONS_PER_DOC: usize = 6;
const SENTENCES_PER_SECTION: usize = 8;
const SENTENCE: &str = "Der Speicherkern schreibt jede Aenderung zuerst in das Protokoll. ";
const SEED_DOCS: usize = 50;
const INGEST_TIMESTAMP_MS: u64 = 1_700_000_000_000;
const INDEX_IDLE_TIMEOUT: Duration = Duration::from_secs(60);

/// Wandelt einen `ContextraError` in einen `anyhow`-Fehler (der Typ ist `Debug`).
fn ctx_err(e: ContextraError) -> anyhow::Error {
    anyhow::anyhow!("{e:?}")
}

/// Messmedium: `BENCH_DATA_DIR` bzw. `target/`, einmal auf echten fsync geprüft.
fn bench_base() -> &'static Path {
    static BASE: OnceLock<PathBuf> = OnceLock::new();
    BASE.get_or_init(|| {
        let base = bench_data_dir().expect("BENCH_DATA_DIR / target nicht auflösbar");
        require_real_fsync_in(&base)
            .expect("ingest_e2e benötigt ein echtes Blockmedium mit wirksamem fsync");
        base
    })
    .as_path()
}

fn bench_tempdir() -> TempDir {
    TempDir::new_in(bench_base()).expect("TempDir im Messmedium")
}

/// FNV-1a über Bytes; deterministisch und ohne Abhängigkeit.
fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Deterministisches Test-Embedding: Feature-Hashing über Wörter, L2-normalisiert.
/// Kein Sprachmodell; gleicher Text ergibt immer denselben Vektor.
fn embed_test(text: &str) -> Vec<f32> {
    let mut v = vec![0.0_f32; DIM];
    for token in text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
    {
        let h = fnv1a(token.to_lowercase().as_bytes());
        let idx = usize::try_from(h % DIM_U64).unwrap_or(0);
        let sign = if (h >> 63) == 1 { -1.0 } else { 1.0 };
        v[idx] += sign;
    }
    let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norm > 0.0 {
        v.iter_mut().for_each(|x| *x /= norm);
    } else {
        v[0] = 1.0;
    }
    v
}

/// Markdown-Dokument `n` mit eindeutiger Kennung in jedem Abschnitt.
fn markdown_doc(n: usize) -> Vec<u8> {
    let mut doc = format!("# Dokument {n}\n\n");
    for sec in 0..SECTIONS_PER_DOC {
        write!(
            doc,
            "## Abschnitt {n}-{sec}\n\nKennung{n} Abschnitt {sec}. "
        )
        .expect("String schreiben");
        for _ in 0..SENTENCES_PER_SECTION {
            doc.push_str(SENTENCE);
        }
        doc.push_str("\n\n");
    }
    doc.into_bytes()
}

fn doc_key_for(n: usize) -> String {
    format!("ingest-e2e/dokument-{n:06}.md")
}

/// Ergebnis eines Commits: Chunkanzahl, Probe-Vektor des ersten Chunks, Schreibergebnis.
struct Committed {
    chunks: usize,
    probe: Vec<f32>,
    outcome: WriteOutcome,
}

/// Produktpfad ohne Dateizugriff: Erkennung, Extraktion, Abschnitte, Embedding, Commit.
/// Die Schritte entsprechen `contextra::ingest` (dort privat), nur mit `embed_test`.
async fn ingest_doc(
    col: &CollectionHandle,
    registry: &ExtractorRegistry,
    n: usize,
    bytes: &[u8],
) -> anyhow::Result<Committed> {
    let key = doc_key_for(n);
    let filename = format!("dokument-{n:06}.md");

    let format = detect(
        bytes,
        &DetectHints {
            filename: Some(&filename),
            mime: None,
        },
    )
    .map_err(|e| anyhow::anyhow!("Erkennung: {e}"))?
    .format;
    let limits = IngestLimits::default();
    let policy = ExtractPolicy::default();
    let budget = ResourceBudget::new(limits.clone());
    let ctx = ExtractContext {
        limits: &limits,
        policy: &policy,
        budget: &budget,
        registry,
        filename: Some(&filename),
    };
    let ir = registry
        .extract(format, bytes, &ctx)
        .map_err(|e| anyhow::anyhow!("Extraktion: {e}"))?;
    let secs = sections(&ir);

    let chunks: Vec<IngestChunk> = secs
        .iter()
        .enumerate()
        .map(|(i, sec)| IngestChunk {
            chunk_index: u32::try_from(i).unwrap_or(u32::MAX),
            section_id: format!("s{i}"),
            text: sec.text.clone(),
            vector: Some(embed_test(&sec.text)),
            metadata: BTreeMap::new(),
            flags: RecordFlags::new(false, 0),
        })
        .collect();
    let probe = chunks
        .first()
        .and_then(|c| c.vector.clone())
        .unwrap_or_default();
    let count = chunks.len();

    let write = DocumentWrite {
        collection: col.name().clone(),
        doc_key: DocKey::try_new(key.clone().into_bytes()).map_err(ctx_err)?,
        chunks,
        source: ManifestSource {
            uri: format!("bench://{key}"),
            mime: "text/markdown".to_string(),
            pages: 1,
        },
        acl_labels: BTreeSet::new(),
        expected_version: ExpectedVersion::Absent,
        embedding_fingerprint: FINGERPRINT.to_vec(),
        ingested_at_ms: INGEST_TIMESTAMP_MS,
    };
    let outcome = col.insert(write).await.map_err(ctx_err)?;
    Ok(Committed {
        chunks: count,
        probe,
        outcome,
    })
}

/// Prüft die Wirkung eines Commits (außerhalb der Messung).
fn verify_commit(out: &Committed, key: &str) -> anyhow::Result<()> {
    anyhow::ensure!(out.chunks > 0, "Dokument {key} ergab 0 Chunks");
    anyhow::ensure!(
        matches!(out.outcome, WriteOutcome::Committed { .. }),
        "Dokument {key} nicht committet: {:?}",
        out.outcome
    );
    Ok(())
}

async fn wait_index_idle(col: &CollectionHandle) -> anyhow::Result<()> {
    let start = Instant::now();
    while !col.vector_index_idle() {
        if start.elapsed() > INDEX_IDLE_TIMEOUT {
            anyhow::bail!("Vektorindex nach {INDEX_IDLE_TIMEOUT:?} nicht eingeschwungen");
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    Ok(())
}

async fn search_probe(col: &CollectionHandle, vector: &[f32]) -> anyhow::Result<SearchResponse> {
    let mut query = SearchQuery::new(TenantId::SYSTEM, 10);
    query.vector = Some(vector.to_vec());
    col.search(query).await.map_err(ctx_err)
}

fn found(res: &SearchResponse, key: &str) -> bool {
    !res.security_index_rebuilding
        && res
            .hits
            .iter()
            .any(|h| h.doc_key.as_bytes() == key.as_bytes())
}

/// Dokument ist nach Index-Einschwingung über seinen Probe-Vektor auffindbar.
async fn assert_findable(col: &CollectionHandle, key: &str, probe: &[f32]) -> anyhow::Result<()> {
    wait_index_idle(col).await?;
    let res = search_probe(col, probe).await?;
    anyhow::ensure!(
        found(&res, key),
        "Dokument {key} nicht auffindbar ({} Treffer)",
        res.hits.len()
    );
    Ok(())
}

async fn open_db(path: &Path, encrypted: bool) -> Result<Contextra, ContextraError> {
    let builder = contextra::builder(path.to_path_buf());
    let builder = if encrypted {
        builder.with_encryption_passphrase(PASSPHRASE)
    } else {
        builder
    };
    builder.build().await
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("tokio runtime")
}

fn bench_ingest(
    c: &mut Criterion,
    rt: &tokio::runtime::Runtime,
    registry: &ExtractorRegistry,
    encrypted: bool,
) {
    let label = if encrypted { "encrypted" } else { "plain" };
    let dir = bench_tempdir();
    let db = rt
        .block_on(open_db(dir.path(), encrypted))
        .expect("open db");
    let name = CollectionName::try_new(COLLECTION).expect("col name");
    let col = rt
        .block_on(db.create_collection(name, DIM_U32, FINGERPRINT))
        .expect("create collection");

    let mut group = c.benchmark_group(format!("ingest_e2e_{label}"));
    group.sample_size(10);
    group.warm_up_time(Duration::from_secs(1));
    group.measurement_time(Duration::from_secs(4));
    let ctr = AtomicUsize::new(0);
    group.bench_function("extract_chunk_embed_commit", |b| {
        b.iter_custom(|iters| {
            let mut total = Duration::ZERO;
            for _ in 0..iters {
                let n = ctr.fetch_add(1, Ordering::Relaxed);
                let bytes = markdown_doc(n);
                let start = Instant::now();
                let out = rt
                    .block_on(ingest_doc(&col, registry, n, &bytes))
                    .expect("ingest");
                total += start.elapsed();
                // Wirkungsprüfung außerhalb des gemessenen Abschnitts.
                let key = doc_key_for(n);
                verify_commit(&out, &key).expect("Wirkung des Commits");
                rt.block_on(assert_findable(&col, &key, &out.probe))
                    .expect("Dokument nach Commit auffindbar");
            }
            total
        })
    });
    group.finish();

    drop(col);
    rt.block_on(db.close()).expect("close");
}

fn bench_search_after_reopen(
    c: &mut Criterion,
    rt: &tokio::runtime::Runtime,
    registry: &ExtractorRegistry,
    encrypted: bool,
) {
    let label = if encrypted { "encrypted" } else { "plain" };
    let dir = bench_tempdir();
    let path = dir.path().to_path_buf();
    let name = CollectionName::try_new(COLLECTION).expect("col name");

    // Vorbereitung: Dokumente committen, Commit-Wirkung prüfen.
    let db = rt.block_on(open_db(&path, encrypted)).expect("open db");
    let col = rt
        .block_on(db.create_collection(name.clone(), DIM_U32, FINGERPRINT))
        .expect("create collection");
    let mut seeded: Vec<(String, Vec<f32>)> = Vec::with_capacity(SEED_DOCS);
    for n in 0..SEED_DOCS {
        let bytes = markdown_doc(n);
        let out = rt
            .block_on(ingest_doc(&col, registry, n, &bytes))
            .expect("seed ingest");
        let key = doc_key_for(n);
        verify_commit(&out, &key).expect("Wirkung des Seed-Commits");
        seeded.push((key, out.probe));
    }
    drop(col);
    rt.block_on(db.close()).expect("close");

    // Neu öffnen: Die Commits müssen den Neustart überleben.
    let db = rt.block_on(open_db(&path, encrypted)).expect("reopen");
    let col = rt
        .block_on(db.collection(&name))
        .expect("collection nach Neuöffnung");
    for (key, probe) in &seeded {
        rt.block_on(assert_findable(&col, key, probe))
            .expect("nach Neuöffnung auffindbar");
    }

    let mut group = c.benchmark_group(format!("search_e2e_{label}"));
    group.sample_size(10);
    group.warm_up_time(Duration::from_secs(1));
    group.measurement_time(Duration::from_secs(3));
    let ctr = AtomicUsize::new(0);
    group.bench_function("search_after_reopen", |b| {
        b.iter_custom(|iters| {
            let mut total = Duration::ZERO;
            for _ in 0..iters {
                let i = ctr.fetch_add(1, Ordering::Relaxed) % SEED_DOCS;
                let (key, probe) = &seeded[i];
                let start = Instant::now();
                let res = rt.block_on(search_probe(&col, probe)).expect("search");
                total += start.elapsed();
                // Wirkungsprüfung außerhalb des gemessenen Abschnitts.
                if !found(&res, key) {
                    panic!(
                        "Suche findet Dokument {key} nicht ({} Treffer)",
                        res.hits.len()
                    );
                }
            }
            total
        })
    });
    group.finish();

    drop(col);
    rt.block_on(db.close()).expect("close");
}

fn bench_all(c: &mut Criterion) {
    let rt = runtime();
    let registry = ExtractorRegistry::with_defaults();
    for encrypted in [false, true] {
        bench_ingest(c, &rt, &registry, encrypted);
        bench_search_after_reopen(c, &rt, &registry, encrypted);
    }
}

criterion_group!(benches, bench_all);
criterion_main!(benches);
