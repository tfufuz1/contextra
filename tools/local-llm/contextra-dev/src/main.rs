//! `contextra-dev` — Lokaler Entwicklungs-, MCP- und Benchmark-Begleiter für Contextra.
//!
//! Nutzt Contextra selbst (`contextra-store`, `contextra-text`, `contextra-vector`, `contextra-rank`,
//! `contextra-ports`) in Kombination mit der lokalen Vulkan-beschleunigten Ollama-Instanz, um
//! Contextra weiterzuentwickeln und reproduzierbar zu benchmarken.

mod bench;
mod engine;
mod mcp;
mod ollama;
mod thermal;

use anyhow::Result;
use clap::{Parser, Subcommand};
use engine::ContextraDevEngine;
use mcp::{answer_with_contextra_rag, format_hits_markdown, DevMcpServer, RagQueryOptions};
use ollama::{known_embedding_dim, LocalOllamaClient, LocalOllamaEmbedder};
use std::path::PathBuf;
use thermal::ThermalGuard;

#[derive(Parser, Debug)]
#[command(
    name = "contextra-dev",
    version = "0.1.0",
    about = "Contextra Dogfooding-Engine, stdio-MCP-Server und lokales LLM-Benchmark-Werkzeug"
)]
struct Cli {
    /// Pfad zum Contextra-Repository-Wurzelverzeichnis.
    #[arg(long, default_value = "/home/freddy/Projekte/contextra")]
    repo: PathBuf,

    /// Pfad zum persistenten Contextra-Dogfooding-Index.
    #[arg(
        long,
        default_value = "/home/freddy/Projekte/contextra/target/local-llm/contextra-repo-db"
    )]
    db: PathBuf,

    /// Optionale explizite Ollama-Loopback-URL (Standard: Auto-Erkennung `http://127.0.0.1:11435` Vulkan).
    #[arg(long)]
    ollama_url: Option<String>,

    /// Zu nutzendes lokales Embedding-Modell.
    #[arg(long, default_value = "nomic-embed-text:latest")]
    embed_model: String,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Indiziert Spezifikation, AGENTS.md und Rust-Quellcode von Contextra in LsmStorage + BM25 + HNSW.
    Index,
    /// Hybride Contextra-Suche (BM25 + HNSW + RRF) über das indizierte Repository.
    Search {
        /// Suchanfrage.
        query: String,
        /// Anzahl der Treffer.
        #[arg(short, long, default_value_t = 6)]
        k: usize,
    },
    /// Beantwortet eine Entwicklungs- oder Architekturfrage lokal über Contextra-RAG + Ollama.
    Ask {
        /// Frage an den lokalen Contextra-Assistenten.
        question: String,
        /// Lokales Sprachmodellprofil (`contextra-coder`, `contextra-architect`, `contextra-fast`).
        #[arg(short, long, default_value = "contextra-coder")]
        model: String,
        /// Anzahl abzurufender Contextra-Quellen.
        #[arg(short, long, default_value_t = 6)]
        k: usize,
        /// Aktiviert mehrstufiges Query-Rewriting über den QueryRewriter-Port.
        #[arg(long)]
        rewrite: bool,
    },
    /// Zeigt den Status des Contextra-Index und der lokalen Vulkan-Ollama-Laufzeit.
    Status,
    /// Startet den stdio JSON-RPC 2.0 MCP-Server für Antigravity / Claude / IDEs (ADR-010-konform).
    Mcp {
        /// Standard-Sprachmodell für `contextra_dev_ask`.
        #[arg(long, default_value = "contextra-coder")]
        model: String,
    },
    /// Führt die reproduzierbare End-to-End-Benchmarksuite (Embeddings, Retrieval, Contextual LLM, Coding) aus.
    Bench {
        /// Ausgabeverzeichnis für `local_llm_contextra_bench.{json,md}`.
        #[arg(
            long,
            default_value = "/home/freddy/Projekte/contextra/benchmarks/results"
        )]
        output_dir: PathBuf,
        /// Abkühlschwelle in °C (Standard: 86 °C).
        #[arg(long, default_value_t = 86.0)]
        soft_temp_c: f64,
        /// Zieltemperatur für Weiterlauf nach Abkühlung in °C (Standard: 78 °C).
        #[arg(long, default_value_t = 78.0)]
        resume_temp_c: f64,
        /// Harte Abbruchschwelle in °C zum Schutz vor BIOS-Not-Aus (Standard: 94 °C).
        #[arg(long, default_value_t = 94.0)]
        abort_temp_c: f64,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    // Wichtig für MCP-Kompatibilität: sämtliche Logs gehen ausschließlich nach stderr.
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn")),
        )
        .with_writer(std::io::stderr)
        .init();

    let cli = Cli::parse();
    let ollama = LocalOllamaClient::auto_detect(cli.ollama_url.as_deref()).await?;
    let dim = known_embedding_dim(&cli.embed_model);
    let embedder = LocalOllamaEmbedder::new(ollama.clone(), &cli.embed_model, dim);

    match cli.command {
        Commands::Index => {
            let engine = ContextraDevEngine::open(&cli.db, dim).await?;
            let summary = engine.index_workspace(&cli.repo, &embedder).await?;
            println!("{}", serde_json::to_string_pretty(&summary)?);
        }
        Commands::Search { query, k } => {
            let engine = ContextraDevEngine::open(&cli.db, dim).await?;
            let hits = engine.search_hybrid(&query, &embedder, k).await?;
            println!("{}", format_hits_markdown(&query, &hits));
        }
        Commands::Ask {
            question,
            model,
            k,
            rewrite,
        } => {
            let engine = ContextraDevEngine::open(&cli.db, dim).await?;
            let answer = answer_with_contextra_rag(
                &engine,
                &ollama,
                &embedder,
                RagQueryOptions {
                    question: &question,
                    chat_model: &model,
                    rewriter_model: "contextra-fast",
                    k,
                    use_rewrite: rewrite,
                },
            )
            .await?;
            println!("{answer}");
        }
        Commands::Status => {
            let engine = ContextraDevEngine::open(&cli.db, dim).await?;
            let status = engine.status().await?;
            let running = ollama.list_running().await.unwrap_or_default();
            let installed = ollama.list_models().await.unwrap_or_default();
            let sensors = ThermalGuard::read_sensors();
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "contextra_engine": status,
                    "ollama_endpoint": ollama.base_url(),
                    "thermal_sensors": sensors,
                    "active_models": running,
                    "installed_models": installed,
                }))?
            );
        }
        Commands::Mcp { model } => {
            let engine = ContextraDevEngine::open(&cli.db, dim).await?;
            let server = DevMcpServer::new(
                cli.repo,
                engine,
                ollama,
                embedder,
                model,
                "contextra-fast".to_string(),
            );
            server.run_stdio().await?;
        }
        Commands::Bench {
            output_dir,
            soft_temp_c,
            resume_temp_c,
            abort_temp_c,
        } => {
            let thermal = ThermalGuard {
                soft_limit_c: soft_temp_c,
                resume_temp_c,
                hard_abort_c: abort_temp_c,
                ..Default::default()
            };
            let report =
                bench::run_full_benchmark(&ollama, &cli.repo, &output_dir, thermal).await?;
            println!(
                "Benchmark erfolgreich abgeschlossen (Peak-Temp: {:.1} °C, Cooldowns: {}).\n- JSON:     {}/local_llm_contextra_bench.json\n- Markdown: {}/local_llm_contextra_bench.md",
                report.peak_temp_c,
                report.thermal_cooldown_events,
                output_dir.display(),
                output_dir.display()
            );
        }
    }

    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::ollama::{known_embedding_dim, LocalOllamaClient};

    #[test]
    fn loopback_policy_blocks_external_hosts() {
        assert!(LocalOllamaClient::new("http://127.0.0.1:11435").is_ok());
        assert!(LocalOllamaClient::new("http://localhost:11434").is_ok());
        assert!(LocalOllamaClient::new("http://example.com:11434").is_err());
        assert!(LocalOllamaClient::new("https://api.openai.com").is_err());
    }

    #[test]
    fn embedding_dimensions_match_models() {
        assert_eq!(known_embedding_dim("nomic-embed-text:latest"), 768);
        assert_eq!(known_embedding_dim("qwen3-embedding:0.6b"), 1024);
    }
}
