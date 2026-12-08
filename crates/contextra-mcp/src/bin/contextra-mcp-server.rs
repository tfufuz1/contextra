// FILE-CONTEXT
// STAND:       2026-09-10T19:25:24Z (SESSION: ae8c2fb9)
// ZWECK:       Binary Entry Point for Contextra MCP Stdio JSON-RPC Server
// INVARIANTEN: Logs exclusively to stderr; stdout strictly reserved for JSON-RPC transport
// HOTSPOTS:    main()
// SIEHE AUCH:  ADR-010, crates/contextra-mcp/src/lib.rs

use contextra::{Contextra, ContextraConfig};
use contextra_mcp::{EmbeddingConfig, McpServer, NoEmbedder};
use std::sync::Arc;

// Runtime explizit statt `#[tokio::main]`: das Makro erzeugt `allow(clippy::expect_used)`,
// das mit dem Zero-Panic-Gate (`-F`) kollidiert.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?
        .block_on(run())
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    // MCP-Protokoll: stdout ist für JSON-RPC reserviert — Logs ausschließlich nach stderr.
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .init();

    let args: Vec<String> = std::env::args().collect();
    let db_path = args
        .iter()
        .position(|a| a == "--db-path")
        .and_then(|i| args.get(i + 1))
        .cloned()
        .unwrap_or_else(|| "./contextra_data".to_string());

    let mut config = EmbeddingConfig::from_env();

    if let Some(i) = args.iter().position(|a| a == "--provider") {
        if let Some(val) = args.get(i + 1) {
            config.provider = val.clone();
        }
    }

    let allow_write = if args.iter().any(|a| a == "--read-only") {
        false
    } else if args.iter().any(|a| a == "--allow-write") {
        true
    } else {
        contextra_mcp::is_write_allowed_by_env()
    };

    // D-48: ohne Provider degradiert starten; ein unbekannter Name bleibt ein Fehler.
    let (db, embedder) = if config.provider_opt().is_some() {
        let db = Contextra::open(&db_path).await?;
        (db, config.build_provider()?)
    } else {
        tracing::warn!("Kein Embedding-Provider konfiguriert, degradierter Modus (BM25)");
        let db = Contextra::open_text_only(&db_path, ContextraConfig::default()).await?;
        (db, NoEmbedder::shared())
    };
    let db = Arc::new(db);
    let server = Arc::new(McpServer::with_write_permission(db, embedder, allow_write)?);

    tracing::info!(
        db_path,
        allow_write,
        provider = %config.provider,
        "Contextra MCP-Server gestartet (stdio transport)"
    );
    server.run_stdio().await?;
    Ok(())
}
