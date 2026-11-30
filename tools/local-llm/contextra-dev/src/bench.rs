//! Reproduzierbares End-to-End Benchmark-Harness für Contextra + lokale Vulkan-LLMs.
//!
//! Prüft ohne Verwendung personenbezogener Daten (`CLAUDE.md` §6):
//! 1. Hardware- & Radeon-Vega-8-Vulkan-Speichertelemetrie
//! 2. Embedding-Latenz & Durchsatz (`nomic-embed-text` 768d vs. `qwen3-embedding:0.6b` 1024d)
//! 3. Contextra Retrieval-Qualität mit echten lokalen Embeddings: BM25 vs. HNSW vs. Hybrid-RRF
//! 4. Szenario A (Contextual Retrieval) mit echtem lokalem LLM-Präfixgenerator (`contextra-fast`)
//! 5. Lokaler Coding- & Architektur-LLM-Benchmark inkl. automatisierter Zero-Panic-Regelprüfung

use crate::engine::{ContextraDevEngine, StoredChunk};
use crate::ollama::{known_embedding_dim, LocalOllamaClient, LocalOllamaEmbedder};
use crate::thermal::ThermalGuard;
use ahash::AHashSet;
use anyhow::{Context, Result};
use contextra_ports::{Clock, EmbeddingProvider, SystemClock};
use contextra_rank::{mean_reciprocal_rank, recall_at_k};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use tempfile::TempDir;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareSnapshot {
    pub cpu_model: String,
    pub mem_total_mib: u64,
    pub mem_available_mib: u64,
    pub vram_total_mib: u64,
    pub vram_used_mib: u64,
    pub gtt_total_mib: u64,
    pub gtt_used_mib: u64,
    pub ollama_endpoint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddingBenchResult {
    pub model: String,
    pub dimension: usize,
    pub single_median_ms: f64,
    pub batch8_total_ms: f64,
    pub batch8_per_doc_ms: f64,
    pub docs_per_sec: f64,
    pub vram_residency_mib: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetrievalModeMetrics {
    pub mode: String,
    pub recall_at_1: f64,
    pub recall_at_3: f64,
    pub recall_at_5: f64,
    pub mrr: f64,
    pub p50_search_us: f64,
    pub p95_search_us: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetrievalModelEvaluation {
    pub embed_model: String,
    pub dimension: usize,
    pub corpus_chunks: usize,
    pub queries: usize,
    pub index_build_ms: f64,
    pub bm25_only: RetrievalModeMetrics,
    pub vector_only: RetrievalModeMetrics,
    pub hybrid_rrf: RetrievalModeMetrics,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextualPrefixBenchResult {
    pub prefix_llm_model: String,
    pub embed_model: String,
    pub ambiguous_docs: usize,
    pub queries: usize,
    pub prefix_generation_total_ms: f64,
    pub baseline_recall_at_1: f64,
    pub baseline_mrr: f64,
    pub contextual_recall_at_1: f64,
    pub contextual_mrr: f64,
    pub recall_at_1_gain_pct_points: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmProfileBenchResult {
    pub model: String,
    pub task_name: String,
    pub prompt_tokens: u64,
    pub prompt_tok_per_sec: f64,
    pub eval_tokens: u64,
    pub eval_tok_per_sec: f64,
    pub wall_ms: f64,
    pub vram_mib: u64,
    pub zero_panic_compliant: bool,
    pub output_excerpt: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalLlmBenchmarkReport {
    pub timestamp_utc: String,
    pub git_head: String,
    pub hardware: HardwareSnapshot,
    pub peak_temp_c: f64,
    pub thermal_cooldown_events: usize,
    pub embedding_benchmarks: Vec<EmbeddingBenchResult>,
    pub retrieval_evaluations: Vec<RetrievalModelEvaluation>,
    pub contextual_retrieval_llm_scenario: ContextualPrefixBenchResult,
    pub llm_profile_benchmarks: Vec<LlmProfileBenchResult>,
}

struct CorpusItem {
    doc_id: u64,
    key: &'static str,
    title: &'static str,
    text: &'static str,
}

struct QueryItem {
    query: &'static str,
    expected_key: &'static str,
}

pub async fn run_full_benchmark(
    ollama: &LocalOllamaClient,
    repo_root: &Path,
    output_dir: &Path,
    mut thermal: ThermalGuard,
) -> Result<LocalLlmBenchmarkReport> {
    fs::create_dir_all(output_dir)
        .with_context(|| format!("Konnte Ergebnisordner {} nicht erstellen", output_dir.display()))?;

    let git_head = read_git_head(repo_root);
    let hardware = collect_hardware_snapshot(ollama.base_url());
    let start_temp = thermal.ensure_safe("benchmark_start").await?;
    eprintln!(
        "[ThermalGuard] Starttemperatur: {:.1} °C (Soft-Cooldown >= {:.0} °C -> {:.0} °C, Hard-Abort >= {:.0} °C)",
        start_temp.max_c, thermal.soft_limit_c, thermal.resume_temp_c, thermal.hard_abort_c
    );

    eprintln!("[1/4] Messreihe: Lokale Embedding-Modelle auf Radeon Vega 8 (Vulkan)...");
    let mut embedding_benchmarks = Vec::new();
    for emb_model in ["nomic-embed-text:latest", "qwen3-embedding:0.6b"] {
        thermal.ensure_safe(emb_model).await?;
        let res = bench_embedding_model(ollama, emb_model).await?;
        eprintln!(
            "  -> {} ({}d): Einzel={:.1} ms | Batch-8={:.1} ms/Dok ({:.1} Dok/s) | VRAM={} MiB",
            res.model, res.dimension, res.single_median_ms, res.batch8_per_doc_ms, res.docs_per_sec, res.vram_residency_mib
        );
        ollama.unload_model(emb_model).await;
        embedding_benchmarks.push(res);
    }

    eprintln!("[2/4] Messreihe: Hybride Contextra Retrieval-Qualität (LsmStorage + BM25 + HNSW + RRF)...");
    let mut retrieval_evaluations = Vec::new();
    for emb_model in ["nomic-embed-text:latest", "qwen3-embedding:0.6b"] {
        thermal.ensure_safe(&format!("retrieval:{emb_model}")).await?;
        let eval = bench_retrieval_quality(ollama, emb_model).await?;
        eprintln!(
            "  -> {}: BM25 R@1={:.1}% | HNSW R@1={:.1}% | Hybrid-RRF R@1={:.1}% (MRR={:.3}, p50={:.0} µs)",
            eval.embed_model,
            eval.bm25_only.recall_at_1 * 100.0,
            eval.vector_only.recall_at_1 * 100.0,
            eval.hybrid_rrf.recall_at_1 * 100.0,
            eval.hybrid_rrf.mrr,
            eval.hybrid_rrf.p50_search_us
        );
        ollama.unload_model(emb_model).await;
        retrieval_evaluations.push(eval);
    }

    eprintln!("[3/4] Messreihe: Contextual Retrieval (Szenario A) mit echtem lokalem LLM (`contextra-fast`)...");
    thermal.ensure_safe("contextual_prefix").await?;
    let contextual = bench_contextual_prefix_with_llm(ollama, &mut thermal).await?;
    ollama.unload_model("contextra-fast").await;
    ollama.unload_model("nomic-embed-text:latest").await;
    eprintln!(
        "  -> Ohne LLM-Präfix R@1={:.1}% (MRR={:.3}) => Mit LLM-Präfix R@1={:.1}% (MRR={:.3})",
        contextual.baseline_recall_at_1 * 100.0,
        contextual.baseline_mrr,
        contextual.contextual_recall_at_1 * 100.0,
        contextual.contextual_mrr
    );

    eprintln!("[4/4] Messreihe: Lokale Sprachmodelle (`contextra-fast`, `contextra-coder`, `contextra-architect`)...");
    let llm_profiles = bench_llm_profiles(ollama, &mut thermal).await?;
    for p in &llm_profiles {
        eprintln!(
            "  -> {}: Prompt={:.1} tok/s | Gen={:.1} tok/s | VRAM={} MiB | Zero-Panic={}",
            p.model, p.prompt_tok_per_sec, p.eval_tok_per_sec, p.vram_mib, p.zero_panic_compliant
        );
    }

    let report = LocalLlmBenchmarkReport {
        timestamp_utc: current_iso_timestamp(),
        git_head,
        hardware,
        peak_temp_c: thermal.peak_observed_c,
        thermal_cooldown_events: thermal.cooldown_events,
        embedding_benchmarks,
        retrieval_evaluations,
        contextual_retrieval_llm_scenario: contextual,
        llm_profile_benchmarks: llm_profiles,
    };

    let json_path = output_dir.join("local_llm_contextra_bench.json");
    let md_path = output_dir.join("local_llm_contextra_bench.md");
    fs::write(&json_path, serde_json::to_string_pretty(&report)?)?;
    fs::write(&md_path, render_markdown_report(&report))?;

    Ok(report)
}

async fn bench_embedding_model(
    ollama: &LocalOllamaClient,
    model: &str,
) -> Result<EmbeddingBenchResult> {
    let dim = known_embedding_dim(model);
    let embedder = LocalOllamaEmbedder::new(ollama.clone(), model, dim);

    // Warm-up (lädt Gewichte in den Vulkan-Speicher)
    let _ = embedder
        .embed("Contextra Warmup für reproduzierbare Latenzmessung")
        .await
        .map_err(|e| anyhow::anyhow!("{e}"))?;

    let clock = SystemClock::new();
    let mut single_times = Vec::with_capacity(5);
    let sample_texts = [
        "Write-Ahead-Logging sichert Haltbarkeit durch CRC-32-Prüfsummen und fsync vor dem MemTable-Eintrag.",
        "Hierarchical Navigable Small World Graphen beschleunigen die approximative Kosinus-Nachbarschaftssuche.",
        "Das ReadGate blockiert gesperrte Schlüssel in G1 fail-closed vor dem physischen Purge in G3.",
        "Reciprocal Rank Fusion kombiniert BM25- und Vektor-Ranglisten ohne fragile Score-Normierung.",
        "Strikte Lock-Rangordnung verhindert Verklemmungen zwischen Commit-Mutex, Flush und Manifest.",
    ];
    for text in sample_texts {
        let t0_ns = clock.monotonic_nanos();
        let _ = embedder
            .embed(text)
            .await
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        single_times.push(clock.monotonic_nanos().saturating_sub(t0_ns) as f64 / 1_000_000.0);
    }
    single_times.sort_by(|a, b| a.total_cmp(b));
    let single_median_ms = single_times.get(2).copied().unwrap_or(0.0);

    let batch8 = [
        "Contextra Ring 0 isoliert reine Algorithmen ohne Aufwärtsabhängigkeiten.",
        "SSTable V4 speichert sortierte Schlüsselblöcke unveränderlich auf dem Blockgerät.",
        "Der deutsche Komposita-Zerleger verbessert den BM25-Recall bei Fachbegriffen wie Löschkette.",
        "MVCC Snapshot-Isolation erlaubt lesende Abfragen ohne Schreibtransaktionen zu blockieren.",
        "Durable Writes schreiben zuerst in eine eindeutige Temp-Datei, rufen sync_all und danach sync_dir.",
        "Platt-Scaling und isotonische Regression kalibrieren Roh-Scores zu Wahrscheinlichkeiten.",
        "Der MCP-Server kommuniziert gemäß ADR-010 ausschließlich über zeilenbasiertes stdio JSON-RPC.",
        "Zeroize überschreibt kryptographisches Schlüsselmaterial deterministisch beim Verlassen des Scopes.",
    ];

    let mut batch_totals = Vec::with_capacity(3);
    for _ in 0..3 {
        let t0_ns = clock.monotonic_nanos();
        let _ = embedder
            .embed_batch(&batch8)
            .await
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        batch_totals.push(clock.monotonic_nanos().saturating_sub(t0_ns) as f64 / 1_000_000.0);
    }
    batch_totals.sort_by(|a, b| a.total_cmp(b));
    let batch8_total_ms = batch_totals.get(1).copied().unwrap_or(1.0);
    let batch8_per_doc_ms = batch8_total_ms / 8.0;
    let docs_per_sec = if batch8_per_doc_ms > 0.0 {
        1000.0 / batch8_per_doc_ms
    } else {
        0.0
    };

    let running = ollama.list_running().await.unwrap_or_default();
    let base_prefix = model.split(':').next().unwrap_or(model);
    let vram_residency_mib = running
        .iter()
        .find(|m| m.name.starts_with(base_prefix))
        .map(|m| m.size_vram_bytes / (1024 * 1024))
        .unwrap_or(0);

    Ok(EmbeddingBenchResult {
        model: model.to_string(),
        dimension: dim,
        single_median_ms,
        batch8_total_ms,
        batch8_per_doc_ms,
        docs_per_sec,
        vram_residency_mib,
    })
}

fn build_realistic_corpus() -> (Vec<CorpusItem>, Vec<QueryItem>) {
    let docs = vec![
        CorpusItem {
            doc_id: 1,
            key: "store_wal_crc",
            title: "WAL Integrität und CRC32",
            text: "Jeder Frame im Write-Ahead-Log von contextra-store wird mit CRC-32 IEEE (crc32fast) geschützt und vor Sichtbarkeit per fsync auf das Medium geschrieben.",
        },
        CorpusItem {
            doc_id: 2,
            key: "store_lock_order",
            title: "Globale Lock-Rangordnung im Store",
            text: "Die Sperr-Hierarchie erzwingt aufsteigende Ränge: 100 DOCUMENT_INTENT, 150 ERASURE_KERNEL, 200 COMMIT_MUTEX, 300 FLUSH_MUTEX, 350 CATALOG_MUTEX bis 960 ERASURE_GATE.",
        },
        CorpusItem {
            doc_id: 3,
            key: "durable_write_r8",
            title: "Atomares Durable-Write-Protokoll R-8",
            text: "Persistente Dateien entstehen über create_new einer Temp-Datei im Zielordner, gefolgt von write_all, sync_all, atomarem rename und sync_dir des Elternverzeichnisses.",
        },
        CorpusItem {
            doc_id: 4,
            key: "erasure_state_machine",
            title: "Zustandsautomat der Löschkette",
            text: "Physisches Vergessen durchläuft Requested, Planned, Gating, Gated, Purging, Verifying, Sealed und Completed; Quarantined wird nur explizit per resume verlassen.",
        },
        CorpusItem {
            doc_id: 5,
            key: "erasure_read_gate",
            title: "Fail-Closed ReadGate in Stufe G1",
            text: "Sobald ein Ziel den Zustand Gated erreicht, blendet das ReadGate betroffene Schlüssel für alle Lesezugriffe sofort aus und weist Neuschreibungen mit Erased ab.",
        },
        CorpusItem {
            doc_id: 6,
            key: "vector_hnsw_mmap",
            title: "HNSW Graph-Suche und Mmap-Snapshots",
            text: "contextra-vector hält aktive Knoten im RAM-Graphen und bindet persistierte Basis-Snapshots speicherschonend über MmapIndex und Kosinus-Distanz ein.",
        },
        CorpusItem {
            doc_id: 7,
            key: "text_bm25_german",
            title: "BM25 Volltextsuche und Komposita-Zerlegung",
            text: "contextra-text kombiniert einen transaktionalen invertierten Index mit GermanCompoundSplitter, damit zusammengesetzte deutsche Fachwörter zuverlässig gefunden werden.",
        },
        CorpusItem {
            doc_id: 8,
            key: "rank_rrf_fusion",
            title: "Kommutative Reciprocal Rank Fusion",
            text: "rrf_fuse in contextra-rank verschmilzt heterogene Ergebnislisten über 1 / (k + rank) mit bit-exakter Summationsreihenfolge und deterministischem Tie-Breaking.",
        },
        CorpusItem {
            doc_id: 9,
            key: "mcp_stdio_adr010",
            title: "MCP Stdio-Transport und Egress-Sperre",
            text: "Gemäß ADR-010 nutzt contextra-mcp ausschließlich zeilenbasiertes JSON-RPC 2.0 über stdio ohne HTTP-Server, begrenzt durch MAX_RPC_BYTES und PromptInjectionGuard.",
        },
        CorpusItem {
            doc_id: 10,
            key: "mvcc_ssi_snapshots",
            title: "MVCC Snapshot-Isolation und Sequenznummern",
            text: "contextra-mvcc vergibt streng monotone Sequenznummern, verwaltet aktive Lese-Pins in der SnapshotRegistry und prüft Read-Sets für Serializable Snapshot Isolation.",
        },
        CorpusItem {
            doc_id: 11,
            key: "crypto_aes_zeroize",
            title: "Kryptographische Schlüsselableitung und Zeroize",
            text: "contextra-crypto verschlüsselt Daten per AES-256-GCM-SIV, authentifiziert Ketten via HMAC-SHA256 und nullt Geheimnisse beim Drop deterministisch über Zeroize.",
        },
        CorpusItem {
            doc_id: 12,
            key: "checkpoint_blake3",
            title: "Konsistente Checkpoints mit BLAKE3",
            text: "contextra-checkpoint erzeugt wiederherstellbare Datenbanksicherungen und prüft die Vollintegrität aller gesicherten Segmente mittels BLAKE3-Manifest-Hashes.",
        },
        CorpusItem {
            doc_id: 13,
            key: "clippy_p28_determinism",
            title: "Determinismus-Regel P28 in Kernmodulen",
            text: "clippy.toml verbietet Instant::now, SystemTime::now, rand::thread_rng und std::collections::HashMap zugunsten injizierter Clock-, Rng- und IdGen-Ports.",
        },
        CorpusItem {
            doc_id: 14,
            key: "simd_avx2_kernels",
            title: "Isolierte SIMD-Distanzkerne",
            text: "contextra-simd kapselt AVX2- und FMA-beschleunigte Skalarprodukt- und L2-Distanzberechnungen als eng begrenzte Unsafe-Insel mit dokumentierten SAFETY-Invarianten.",
        },
        CorpusItem {
            doc_id: 15,
            key: "rank_calibration_conformal",
            title: "Score-Kalibrierung und Konforme Prädiktion",
            text: "PlattScaler, IsotonicCalibrator (PAVA) und AdaptiveConformalCalibrator überführen unkalibrierte Retrieval-Scores in belastbare Konfidenzintervalle.",
        },
        CorpusItem {
            doc_id: 16,
            key: "facade_builder_presets",
            title: "Fassade ContextraBuilder und Deployment-Profile",
            text: "Die Ring-4-Fassade validiert Konfigurationen früh beim Bauen und bietet abgestimmte Presets wie EdgeMinimal, PowerUserLocal und EnterpriseRegulated.",
        },
    ];

    // Mischung aus semantischen Paraphrasen (DE/EN) und exakten technischen Bezeichnern
    let queries = vec![
        QueryItem {
            query: "How does Contextra prevent data corruption in the write-ahead log before memtable apply?",
            expected_key: "store_wal_crc",
        },
        QueryItem {
            query: "Reihenfolge der Mutex-Sperren zwischen COMMIT_MUTEX, FLUSH_MUTEX und ERASURE_GATE",
            expected_key: "store_lock_order",
        },
        QueryItem {
            query: "Why must parent directory fsync happen after atomic temp file rename?",
            expected_key: "durable_write_r8",
        },
        QueryItem {
            query: "Übergänge von Requested über Gated bis Sealed und Umgang mit Quarantined",
            expected_key: "erasure_state_machine",
        },
        QueryItem {
            query: "Was passiert beim Lesen oder Überschreiben eines bereits gesperrten Schlüssels in Phase G1?",
            expected_key: "erasure_read_gate",
        },
        QueryItem {
            query: "Memory-mapped vector snapshots combined with in-memory approximate nearest neighbor search",
            expected_key: "vector_hnsw_mmap",
        },
        QueryItem {
            query: "Wie zerlegt die Volltextsuche zusammengesetzte deutsche Wörter im invertierten Index?",
            expected_key: "text_bm25_german",
        },
        QueryItem {
            query: "Combining lexical and semantic rankings without score normalization via reciprocal rank",
            expected_key: "rank_rrf_fusion",
        },
        QueryItem {
            query: "Warum darf der Model Context Protocol Server keinen HTTP-Port öffnen (ADR-010)?",
            expected_key: "mcp_stdio_adr010",
        },
        QueryItem {
            query: "Concurrent non-blocking reads using sequence numbers and SnapshotRegistry",
            expected_key: "mvcc_ssi_snapshots",
        },
        QueryItem {
            query: "Sicheres Überschreiben von Schlüsseln im RAM und authentifizierte Verschlüsselung",
            expected_key: "crypto_aes_zeroize",
        },
        QueryItem {
            query: "Cryptographic hash verification of backup snapshots and segment manifests",
            expected_key: "checkpoint_blake3",
        },
        QueryItem {
            query: "Warum sind HashMap und SystemTime::now im Workspace per Lint gesperrt?",
            expected_key: "clippy_p28_determinism",
        },
        QueryItem {
            query: "Hardware vectorization with AVX2 instructions for cosine and euclidean distance",
            expected_key: "simd_avx2_kernels",
        },
        QueryItem {
            query: "PAVA isotonic regression and distribution-free coverage guarantees for retrieval scores",
            expected_key: "rank_calibration_conformal",
        },
        QueryItem {
            query: "Frühe Validierung von Speicherpfaden und Profilen wie PowerUserLocal beim DB-Start",
            expected_key: "facade_builder_presets",
        },
    ];

    (docs, queries)
}

async fn bench_retrieval_quality(
    ollama: &LocalOllamaClient,
    embed_model: &str,
) -> Result<RetrievalModelEvaluation> {
    let dim = known_embedding_dim(embed_model);
    let embedder = LocalOllamaEmbedder::new(ollama.clone(), embed_model, dim);
    let (corpus, queries) = build_realistic_corpus();

    let tmp = TempDir::new()?;
    let engine = ContextraDevEngine::open(tmp.path(), dim).await?;

    let clock = SystemClock::new();
    let t_build_ns = clock.monotonic_nanos();
    let texts: Vec<String> = corpus
        .iter()
        .map(|d| format!("{}: {}", d.title, d.text))
        .collect();
    let mut vecs = Vec::with_capacity(texts.len());
    for batch in texts.chunks(8) {
        let refs: Vec<&str> = batch.iter().map(String::as_str).collect();
        let part = embedder
            .embed_batch(&refs)
            .await
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        vecs.extend(part);
    }

    let mut to_insert = Vec::with_capacity(corpus.len());
    for (item, emb) in corpus.iter().zip(vecs) {
        to_insert.push((
            StoredChunk {
                doc_id: item.doc_id,
                rel_path: item.key.to_string(),
                start_line: 1,
                end_line: 10,
                kind: "spec".to_string(),
                title: item.title.to_string(),
                content: item.text.to_string(),
            },
            emb,
            None,
        ));
    }
    engine.insert_embedded_chunks(&to_insert).await?;
    let index_build_ms = clock.monotonic_nanos().saturating_sub(t_build_ns) as f64 / 1_000_000.0;

    // Berechne Query-Embeddings vorab, um die reine Index-Suchlatenz sauber zu trennen
    let q_texts: Vec<&str> = queries.iter().map(|q| q.query).collect();
    let mut q_vecs = Vec::with_capacity(q_texts.len());
    for batch in q_texts.chunks(8) {
        let part = embedder
            .embed_batch(batch)
            .await
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        q_vecs.extend(part);
    }

    let mut bm25_runs = Vec::with_capacity(queries.len());
    for q in &queries {
        let t0_ns = clock.monotonic_nanos();
        let hits = engine.search_bm25_only(q.query, 5).await?;
        let us = clock.monotonic_nanos().saturating_sub(t0_ns) as f64 / 1_000.0;
        let keys = hits.into_iter().map(|h| h.chunk.rel_path).collect();
        bm25_runs.push((keys, q.expected_key, us));
    }
    let bm25_only = compute_retrieval_metrics("BM25 (contextra-text)", &bm25_runs);

    let mut vec_runs = Vec::with_capacity(queries.len());
    for (idx, q) in queries.iter().enumerate() {
        let qv = q_vecs.get(idx).map(Vec::as_slice).unwrap_or(&[]);
        let t0_ns = clock.monotonic_nanos();
        let hits = engine.search_vector_only(qv, 5).await?;
        let us = clock.monotonic_nanos().saturating_sub(t0_ns) as f64 / 1_000.0;
        let keys = hits.into_iter().map(|h| h.chunk.rel_path).collect();
        vec_runs.push((keys, q.expected_key, us));
    }
    let vector_only = compute_retrieval_metrics("HNSW-Vektor (contextra-vector)", &vec_runs);

    let mut hyb_runs = Vec::with_capacity(queries.len());
    for (idx, q) in queries.iter().enumerate() {
        let qv = q_vecs.get(idx).map(Vec::as_slice).unwrap_or(&[]);
        let t0_ns = clock.monotonic_nanos();
        let hits = engine.search_hybrid_with_embedding(q.query, qv, 5).await?;
        let us = clock.monotonic_nanos().saturating_sub(t0_ns) as f64 / 1_000.0;
        let keys = hits.into_iter().map(|h| h.chunk.rel_path).collect();
        hyb_runs.push((keys, q.expected_key, us));
    }
    let hybrid_rrf = compute_retrieval_metrics(
        "Contextra Hybrid RRF (BM25 + HNSW + rrf_fuse)",
        &hyb_runs,
    );

    Ok(RetrievalModelEvaluation {
        embed_model: embed_model.to_string(),
        dimension: dim,
        corpus_chunks: corpus.len(),
        queries: queries.len(),
        index_build_ms,
        bm25_only,
        vector_only,
        hybrid_rrf,
    })
}

fn compute_retrieval_metrics(
    mode_name: &str,
    runs: &[(Vec<String>, &'static str, f64)],
) -> RetrievalModeMetrics {
    let mut r1_sum = 0.0f64;
    let mut r3_sum = 0.0f64;
    let mut r5_sum = 0.0f64;
    let mut latencies_us = Vec::with_capacity(runs.len());
    let mut rel_sets: Vec<AHashSet<&str>> = Vec::with_capacity(runs.len());

    for (retrieved, expected, us) in runs {
        latencies_us.push(*us);
        let mut rel = AHashSet::new();
        rel.insert(*expected);
        r1_sum += f64::from(recall_at_k(retrieved, &rel, 1));
        r3_sum += f64::from(recall_at_k(retrieved, &rel, 3));
        r5_sum += f64::from(recall_at_k(retrieved, &rel, 5));
        rel_sets.push(rel);
    }

    let mrr_inputs: Vec<(&[String], &AHashSet<&str>)> = runs
        .iter()
        .zip(rel_sets.iter())
        .map(|((ret, _, _), rel)| (ret.as_slice(), rel))
        .collect();
    let mrr = f64::from(mean_reciprocal_rank(&mrr_inputs));

    let n = runs.len().max(1) as f64;
    latencies_us.sort_by(|a, b| a.total_cmp(b));
    let p50_idx = latencies_us.len() / 2;
    let p95_idx = (latencies_us.len().saturating_mul(95) / 100)
        .min(latencies_us.len().saturating_sub(1));

    RetrievalModeMetrics {
        mode: mode_name.to_string(),
        recall_at_1: r1_sum / n,
        recall_at_3: r3_sum / n,
        recall_at_5: r5_sum / n,
        mrr,
        p50_search_us: latencies_us.get(p50_idx).copied().unwrap_or(0.0),
        p95_search_us: latencies_us.get(p95_idx).copied().unwrap_or(0.0),
    }
}

/// Szenario A (Contextual Retrieval) mit ECHTER lokaler LLM-Präfixgenerierung:
/// Die Chunks selbst sind absichtlich fast wortgleich ("§4 Timeout & Wiederholung"),
/// stammen aber aus unterschiedlichen Dokumentkontexten, aus denen `contextra-fast`
/// ein präzises Kontext-Präfix generiert.
async fn bench_contextual_prefix_with_llm(
    ollama: &LocalOllamaClient,
    thermal: &mut ThermalGuard,
) -> Result<ContextualPrefixBenchResult> {
    let prefix_model = "contextra-fast";
    let embed_model = "nomic-embed-text:latest";
    let dim = 768;
    let embedder = LocalOllamaEmbedder::new(ollama.clone(), embed_model, dim);

    let ambiguous_cases = [
        (
            1u64,
            "mod_wal",
            "Subsystem: contextra-store Write-Ahead-Log (Ring 1, lokale NVMe-Persistenz, fsync-Fehlerbehandlung).",
            "§4 Fehlerbehandlung & Wiederholung: Schlägt der Schreibvorgang fehl, gilt das Handle sofort als vergiftet (Poisoned). Ein erneuter Aufruf auf demselben Deskriptor ist unzulässig; die Wiederholung erfolgt ausschließlich in eine neu angelegte Datei.",
        ),
        (
            2u64,
            "mod_ollama_http",
            "Subsystem: Lokaler Ollama-Inferenz-Client (Loopback HTTP/1.1, transiente 5xx-Serverfehler, Circuit-Breaker).",
            "§4 Fehlerbehandlung & Wiederholung: Schlägt der Aufruf fehl, greift exponentieller Backoff mit Jitter für bis zu drei Versuche. Nach Überschreiten der Fehlerschwelle öffnet die Schutzschaltung für 30 Sekunden.",
        ),
        (
            3u64,
            "mod_erasure_driver",
            "Subsystem: Löschketten-Treiber in contextra-engine (Stufe G3 physischer Layer-Purge und Quarantäne).",
            "§4 Fehlerbehandlung & Wiederholung: Schlägt der Schritt mehrfach fehl, wechselt der Auftrag nach Erreichen von quarantine_after_attempts in den Zustand Quarantined und wartet auf einen expliziten Operator-Eingriff via resume.",
        ),
        (
            4u64,
            "mod_mcp_stdio",
            "Subsystem: contextra-mcp JSON-RPC-2.0-Protokolladapter über Standard-Ein-/Ausgabe (stdio).",
            "§4 Fehlerbehandlung & Wiederholung: Schlägt die Verarbeitung wegen Überschreitung des Nachrichtenlimits fehl, antwortet der Dienst sofort mit Fehlercode -32600 ohne Pufferung und liest die nächste Zeile.",
        ),
    ];

    let queries = [
        QueryItem {
            query: "Wie funktioniert §4 Fehlerbehandlung & Wiederholung bei einem vergifteten Dateideskriptor im Write-Ahead-Log von contextra-store?",
            expected_key: "mod_wal",
        },
        QueryItem {
            query: "Was regelt §4 Fehlerbehandlung & Wiederholung für den lokalen Ollama HTTP-Inferenz-Client und dessen Schutzschaltung?",
            expected_key: "mod_ollama_http",
        },
        QueryItem {
            query: "Wann wechselt laut §4 Fehlerbehandlung & Wiederholung ein Löschauftrag in der Engine-Löschkette in die Quarantäne?",
            expected_key: "mod_erasure_driver",
        },
        QueryItem {
            query: "Wie reagiert §4 Fehlerbehandlung & Wiederholung beim MCP stdio JSON-RPC-Adapter auf überlange Nachrichten?",
            expected_key: "mod_mcp_stdio",
        },
    ];

    // 1. Baseline: Nur der mehrdeutige Rumpftext ohne Dokument-Kontextpräfix
    let tmp_base = TempDir::new()?;
    let eng_base = ContextraDevEngine::open(tmp_base.path(), dim).await?;
    let mut base_items = Vec::new();
    for (id, key, _doc_meta, raw_chunk) in ambiguous_cases {
        let emb = embedder
            .embed(raw_chunk)
            .await
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        base_items.push((
            StoredChunk {
                doc_id: id,
                rel_path: key.to_string(),
                start_line: 1,
                end_line: 5,
                kind: "spec".into(),
                title: "§4 Fehlerbehandlung".into(),
                content: raw_chunk.to_string(),
            },
            emb,
            Some(raw_chunk.to_string()),
        ));
    }
    eng_base.insert_embedded_chunks(&base_items).await?;

    let mut base_runs = Vec::with_capacity(queries.len());
    for q in &queries {
        let hits = eng_base.search_hybrid(q.query, &embedder, 4).await?;
        let keys = hits.into_iter().map(|h| h.chunk.rel_path).collect();
        base_runs.push((keys, q.expected_key, 0.0));
    }
    let base_eval = compute_retrieval_metrics("Baseline", &base_runs);

    // 2. Mit echtem lokalem LLM (`contextra-fast`) erzeugten Kontext-Präfixen
    let clock = SystemClock::new();
    let tmp_ctx = TempDir::new()?;
    let eng_ctx = ContextraDevEngine::open(tmp_ctx.path(), dim).await?;
    let t_prefix_ns = clock.monotonic_nanos();
    let mut ctx_items = Vec::new();
    for (id, key, doc_meta, raw_chunk) in ambiguous_cases {
        thermal.ensure_safe("contextual_prefix_llm").await?;
        let prompt = format!(
            "Erzeuge genau EINEN kurzen deutschen Satz (maximal 25 Wörter), der diesen Textabschnitt im Gesamtdokument verortet.\nGesamtdokument: {doc_meta}\nAbschnitt: {raw_chunk}"
        );
        let gen = ollama
            .chat_with_metrics(prefix_model, None, &prompt, 64, 0.0, false)
            .await?;
        let enriched = format!("[Kontext: {}] {}", gen.response, raw_chunk);
        let emb = embedder
            .embed(&enriched)
            .await
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        ctx_items.push((
            StoredChunk {
                doc_id: id,
                rel_path: key.to_string(),
                start_line: 1,
                end_line: 5,
                kind: "spec".into(),
                title: "§4 Fehlerbehandlung".into(),
                content: enriched.clone(),
            },
            emb,
            Some(enriched),
        ));
    }
    let prefix_generation_total_ms =
        clock.monotonic_nanos().saturating_sub(t_prefix_ns) as f64 / 1_000_000.0;
    eng_ctx.insert_embedded_chunks(&ctx_items).await?;

    let mut ctx_runs = Vec::with_capacity(queries.len());
    for q in &queries {
        let hits = eng_ctx.search_hybrid(q.query, &embedder, 4).await?;
        let keys = hits.into_iter().map(|h| h.chunk.rel_path).collect();
        ctx_runs.push((keys, q.expected_key, 0.0));
    }
    let ctx_eval = compute_retrieval_metrics("Contextual", &ctx_runs);

    Ok(ContextualPrefixBenchResult {
        prefix_llm_model: prefix_model.to_string(),
        embed_model: embed_model.to_string(),
        ambiguous_docs: ambiguous_cases.len(),
        queries: queries.len(),
        prefix_generation_total_ms,
        baseline_recall_at_1: base_eval.recall_at_1,
        baseline_mrr: base_eval.mrr,
        contextual_recall_at_1: ctx_eval.recall_at_1,
        contextual_mrr: ctx_eval.mrr,
        recall_at_1_gain_pct_points: (ctx_eval.recall_at_1 - base_eval.recall_at_1) * 100.0,
    })
}

async fn bench_llm_profiles(
    ollama: &LocalOllamaClient,
    thermal: &mut ThermalGuard,
) -> Result<Vec<LlmProfileBenchResult>> {
    let tasks = [
        (
            "contextra-fast",
            "Query-Rewrite & Kompakt-Code",
            "Schreibe eine Rust-Funktion `pub fn safe_ratio(num: u64, den: u64) -> Option<f64>`, die bei `den == 0` `None` liefert, ohne unwrap/expect/panic. Antworte nur mit dem Rust-Codeblock.",
            96u32,
        ),
        (
            "contextra-coder",
            "Zero-Panic Rust-Implementierung (Contextra-Konformität)",
            "Implementiere in Rust eine Funktion `pub fn decode_u64_le(slice: &[u8]) -> Result<u64, &'static str>`, die ohne direkte Indexierung `slice[..]` und ohne `unwrap`/`expect`/`panic`/`unsafe` die ersten 8 Bytes als Little-Endian `u64` liest. Nur Rust-Code.",
            128u32,
        ),
        (
            "contextra-architect",
            "Architektur- & Invarianten-Prüfung",
            "Erkläre in 4 prägnanten Stichpunkten auf Deutsch, warum in Contextra beim Durable-Write-Protokoll (R-8) nach `rename` zwingend `sync_dir` auf dem Elternverzeichnis folgen muss und wie bei Fehlern fail-closed reagiert wird.",
            140u32,
        ),
    ];

    let mut out = Vec::new();
    for (model, task_name, prompt, max_tok) in tasks {
        thermal.ensure_safe(model).await?;
        // Kurzer Warm-up-Aufruf, damit Modellladezeit von reiner Inferenz getrennt ist
        let _ = ollama
            .chat_with_metrics(model, None, "Bereit?", 4, 0.0, false)
            .await?;

        thermal.ensure_safe(&format!("{model}:eval")).await?;
        let metrics = ollama
            .chat_with_metrics(model, None, prompt, max_tok, 0.1, false)
            .await?;

        let running = ollama.list_running().await.unwrap_or_default();
        let vram_mib = running
            .iter()
            .find(|m| m.name.starts_with(model))
            .map(|m| m.size_vram_bytes / (1024 * 1024))
            .unwrap_or(0);

        // Sofort entladen, damit VRAM frei wird und die Vega-8-iGPU abkühlt
        ollama.unload_model(model).await;

        let resp_clean = &metrics.response;
        let zero_panic_compliant = !resp_clean.contains(".unwrap(")
            && !resp_clean.contains(".expect(")
            && !resp_clean.contains("panic!(")
            && !resp_clean.contains("unsafe ");

        let excerpt: String = resp_clean
            .replace('\n', " ")
            .chars()
            .take(180)
            .collect();

        out.push(LlmProfileBenchResult {
            model: model.to_string(),
            task_name: task_name.to_string(),
            prompt_tokens: metrics.prompt_tokens,
            prompt_tok_per_sec: metrics.prompt_tok_per_sec,
            eval_tokens: metrics.eval_tokens,
            eval_tok_per_sec: metrics.eval_tok_per_sec,
            wall_ms: metrics.wall_ms,
            vram_mib,
            zero_panic_compliant,
            output_excerpt: excerpt,
        });
    }
    Ok(out)
}

fn render_markdown_report(r: &LocalLlmBenchmarkReport) -> String {
    let mut md = String::new();
    md.push_str("# Contextra — Lokaler LLM- & Hybrid-Retrieval-Benchmarkbericht\n\n");
    md.push_str(&format!("- **Zeitstempel (UTC):** `{}`\n", r.timestamp_utc));
    md.push_str(&format!("- **Doku-/Code-Stand (HEAD):** `{}`\n", r.git_head));
    md.push_str(&format!(
        "- **Hardware:** `{}` | RAM gesamt: `{} MiB` (frei/verfügbar vor Lauf: `{} MiB`) | Radeon Vega 8 VRAM: `{} MiB` + GTT: `{} MiB`\n",
        r.hardware.cpu_model,
        r.hardware.mem_total_mib,
        r.hardware.mem_available_mib,
        r.hardware.vram_total_mib,
        r.hardware.gtt_total_mib
    ));
    md.push_str(&format!(
        "- **Inferenz-Endpunkt:** `{}` (Vulkan GPU aktiv, Cloud-Egress deaktiviert)\n",
        r.hardware.ollama_endpoint
    ));
    md.push_str(&format!(
        "- **Thermik-Überwachung:** Spitzentemperatur `{:.1} °C`, ausgelöste Abkühlpausen: `{}`\n\n",
        r.peak_temp_c, r.thermal_cooldown_events
    ));

    md.push_str("## 1. Lokale Embedding-Modelle (Radeon Vega 8 Vulkan)\n\n");
    md.push_str("| Modell | Dimension | Einzel-Latenz (Median) | Batch-8 gesamt | Pro Dokument (Batch-8) | Durchsatz | GPU-Speicher |\n");
    md.push_str("| --- | ---: | ---: | ---: | ---: | ---: | ---: |\n");
    for e in &r.embedding_benchmarks {
        md.push_str(&format!(
            "| `{}` | {} | {:.1} ms | {:.1} ms | {:.1} ms | {:.1} Dok/s | {} MiB |\n",
            e.model,
            e.dimension,
            e.single_median_ms,
            e.batch8_total_ms,
            e.batch8_per_doc_ms,
            e.docs_per_sec,
            e.vram_residency_mib
        ));
    }

    md.push_str("\n## 2. Reale Contextra Retrieval-Qualität (`LsmStorage` + `Bm25Scorer` + `HnswIndex` + `rrf_fuse`)\n\n");
    md.push_str("| Embedding-Modell | Retrieval-Modus | Recall@1 | Recall@3 | Recall@5 | MRR | Suchlatenz p50 | Suchlatenz p95 |\n");
    md.push_str("| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |\n");
    for ev in &r.retrieval_evaluations {
        for m in [&ev.bm25_only, &ev.vector_only, &ev.hybrid_rrf] {
            md.push_str(&format!(
                "| `{}` ({}d) | {} | {:.1}% | {:.1}% | {:.1}% | {:.3} | {:.0} µs | {:.0} µs |\n",
                ev.embed_model,
                ev.dimension,
                m.mode,
                m.recall_at_1 * 100.0,
                m.recall_at_3 * 100.0,
                m.recall_at_5 * 100.0,
                m.mrr,
                m.p50_search_us,
                m.p95_search_us
            ));
        }
    }

    let c = &r.contextual_retrieval_llm_scenario;
    md.push_str("\n## 3. Szenario A: Contextual Retrieval mit echtem lokalem LLM (`contextra-fast`)\n\n");
    md.push_str("| Variante | Präfix-Generator | Embedding | Recall@1 | MRR | Gewinn (Recall@1) |\n");
    md.push_str("| --- | --- | --- | ---: | ---: | ---: |\n");
    md.push_str(&format!(
        "| Baseline (ohne Kontext-Präfix) | – | `{}` | {:.1}% | {:.3} | – |\n",
        c.embed_model,
        c.baseline_recall_at_1 * 100.0,
        c.baseline_mrr
    ));
    md.push_str(&format!(
        "| Mit lokalem LLM-Kontext-Präfix | `{}` ({:.0} ms für {} Chunks) | `{}` | {:.1}% | {:.3} | **+{:.1} Prozentpunkte** |\n",
        c.prefix_llm_model,
        c.prefix_generation_total_ms,
        c.ambiguous_docs,
        c.embed_model,
        c.contextual_recall_at_1 * 100.0,
        c.contextual_mrr,
        c.recall_at_1_gain_pct_points
    ));

    md.push_str("\n## 4. Lokale Contextra-Sprachmodelle (Durchsatz & Regelkonformität)\n\n");
    md.push_str("| Profil | Aufgabe | Prompt-Eval | Generierung | Wandzeit | GPU-Speicher | Zero-Panic-konform |\n");
    md.push_str("| --- | --- | ---: | ---: | ---: | ---: | :---: |\n");
    for p in &r.llm_profile_benchmarks {
        md.push_str(&format!(
            "| `{}` | {} | {:.1} tok/s ({} Tok) | {:.1} tok/s ({} Tok) | {:.0} ms | {} MiB | {} |\n",
            p.model,
            p.task_name,
            p.prompt_tok_per_sec,
            p.prompt_tokens,
            p.eval_tok_per_sec,
            p.eval_tokens,
            p.wall_ms,
            p.vram_mib,
            if p.zero_panic_compliant { "Ja" } else { "Nein" }
        ));
    }

    md
}

fn collect_hardware_snapshot(endpoint: &str) -> HardwareSnapshot {
    let cpuinfo = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    let cpu_model = cpuinfo
        .lines()
        .find(|l| l.starts_with("model name"))
        .and_then(|l| l.split_once(':'))
        .map(|(_, v)| v.trim().to_string())
        .unwrap_or_else(|| "Unbekannte CPU".to_string());

    let meminfo = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let mem_total_mib = parse_meminfo_kib(&meminfo, "MemTotal:") / 1024;
    let mem_available_mib = parse_meminfo_kib(&meminfo, "MemAvailable:") / 1024;

    let vram_total_mib = read_sysfs_bytes("/sys/class/drm/card0/device/mem_info_vram_total") / (1024 * 1024);
    let vram_used_mib = read_sysfs_bytes("/sys/class/drm/card0/device/mem_info_vram_used") / (1024 * 1024);
    let gtt_total_mib = read_sysfs_bytes("/sys/class/drm/card0/device/mem_info_gtt_total") / (1024 * 1024);
    let gtt_used_mib = read_sysfs_bytes("/sys/class/drm/card0/device/mem_info_gtt_used") / (1024 * 1024);

    HardwareSnapshot {
        cpu_model,
        mem_total_mib,
        mem_available_mib,
        vram_total_mib,
        vram_used_mib,
        gtt_total_mib,
        gtt_used_mib,
        ollama_endpoint: endpoint.to_string(),
    }
}

fn parse_meminfo_kib(meminfo: &str, key: &str) -> u64 {
    meminfo
        .lines()
        .find(|l| l.starts_with(key))
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|n| n.parse::<u64>().ok())
        .unwrap_or(0)
}

fn read_sysfs_bytes(path: &str) -> u64 {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0)
}

fn read_git_head(repo_root: &Path) -> String {
    std::process::Command::new("git")
        .arg("-C")
        .arg(repo_root)
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}

fn current_iso_timestamp() -> String {
    std::process::Command::new("date")
        .args(["-u", "+%Y-%m-%dT%H:%M:%SZ"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "2026-11-30T00:00:00Z".to_string())
}
