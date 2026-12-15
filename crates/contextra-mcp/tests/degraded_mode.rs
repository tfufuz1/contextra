//! `D-48`: ohne Embedder BM25-only, Nachholen mit Embedder. Die Fingerprint-Prüfung hat in der
//! V3E-Engine kein Gegenstück und wird ehrlich abgewiesen (`FA-02`).

use contextra_mcp::protocol::JsonRpcRequest;
use contextra_mcp::{McpServer, NoEmbedder};
use contextra_ports::{BoxFuture, EmbeddingError, EmbeddingProvider};
use contextra_types::ContextraError;
use serde_json::{json, Value};
use std::sync::Arc;
use tempfile::TempDir;

struct FixedEmbedder;

impl EmbeddingProvider for FixedEmbedder {
    fn provider_name(&self) -> &str {
        "fixed"
    }

    fn embed<'a>(&'a self, _text: &'a str) -> BoxFuture<'a, Result<Vec<f32>, EmbeddingError>> {
        Box::pin(async { Ok(vec![0.5; 4]) })
    }

    fn embedding_dim(&self) -> usize {
        4
    }
}

async fn call(server: &McpServer, name: &str, arguments: Value) -> String {
    let request = JsonRpcRequest {
        jsonrpc: "2.0".into(),
        id: Some(json!(1)),
        method: "tools/call".into(),
        params: json!({ "name": name, "arguments": arguments }),
    };
    let response = serde_json::to_value(server.handle(request).await).expect("serialize");
    assert_ne!(response["result"]["isError"], true, "{response}");
    response.to_string()
}

#[tokio::test]
async fn degraded_insert_is_searchable_without_vector() {
    let tmp = TempDir::new().expect("temp dir");
    let db = Arc::new(contextra::open(tmp.path()).await.expect("open"));
    let server = McpServer::with_write_permission(Arc::clone(&db), NoEmbedder::shared(), true)
        .expect("server");
    let inserted = call(
        &server,
        "contextra_insert",
        json!({ "id": "doc", "text": "Quittenmarmelade im Regal" }),
    )
    .await;
    assert!(inserted.contains("degraded"), "{inserted}");
    let found = call(
        &server,
        "contextra_search",
        json!({ "query": "Quittenmarmelade" }),
    )
    .await;
    assert!(found.contains("Regal"), "{found}");
    assert!(found.contains("degraded"), "{found}");
    // Ohne Embedder gibt es nichts nachzuholen.
    assert_eq!(server.backfill_pending().await.expect("noop"), 0);
}

/// Ohne Embedder geschriebene Dokumente bekommen beim nächsten Start ihre Vektoren (`D-48`,
/// `D-73`), ohne Text, Metadaten oder Chunk-Zahl zu ändern.
#[tokio::test]
async fn backfill_embeds_pending_documents_once() {
    let tmp = TempDir::new().expect("temp dir");
    let db = Arc::new(contextra::open(tmp.path()).await.expect("open"));
    let degraded = McpServer::with_write_permission(Arc::clone(&db), NoEmbedder::shared(), true)
        .expect("server");
    call(
        &degraded,
        "contextra_insert",
        json!({
            "id": "doc",
            "text": "# Kapitel\n\nQuittenmarmelade im Regal",
            "metadata": { "ort": "Keller" }
        }),
    )
    .await;
    let before = call(&degraded, "contextra_get", json!({ "id": "doc" })).await;

    let server =
        McpServer::with_write_permission(db, Arc::new(FixedEmbedder), true).expect("server");
    assert_eq!(server.backfill_pending().await.expect("backfill"), 1);
    assert_eq!(server.backfill_pending().await.expect("idempotent"), 0);

    let found = call(
        &server,
        "contextra_search",
        json!({ "query": "Quittenmarmelade" }),
    )
    .await;
    assert!(found.contains("Regal"), "{found}");
    assert!(!found.contains("degraded"), "{found}");
    let after = call(&server, "contextra_get", json!({ "id": "doc" })).await;
    assert!(after.contains("Keller"), "{after}");
    // Nur die Version darf sich ändern.
    let flat = |r: &str| {
        r.replace("\\\"version\\\":1", "")
            .replace("\\\"version\\\":2", "")
    };
    assert_eq!(flat(&before), flat(&after));

    // Die nachträglich gebundene Collection nimmt neue Dokumente mit Vektor an.
    let inserted = call(
        &server,
        "contextra_insert",
        json!({ "id": "neu", "text": "zweite Notiz" }),
    )
    .await;
    assert!(!inserted.contains("degraded"), "{inserted}");
}

/// Eine ohne Embedder angelegte Collection lehnt den ersten Insert mit Embedder nicht ab.
#[tokio::test]
async fn embedder_insert_into_text_only_collection_succeeds() {
    let tmp = TempDir::new().expect("temp dir");
    let db = Arc::new(contextra::open(tmp.path()).await.expect("open"));
    let degraded = McpServer::with_write_permission(Arc::clone(&db), NoEmbedder::shared(), true)
        .expect("server");
    call(
        &degraded,
        "contextra_insert",
        json!({ "id": "a", "text": "erste Notiz" }),
    )
    .await;
    let server =
        McpServer::with_write_permission(db, Arc::new(FixedEmbedder), true).expect("server");
    call(
        &server,
        "contextra_insert",
        json!({ "id": "b", "text": "zweite Notiz" }),
    )
    .await;
}

/// Gate `F0.2c` ist offen (`FA-02`): die Prüfung darf keinen Erfolg vortäuschen.
#[tokio::test]
async fn fingerprint_check_is_rejected_as_unsupported() {
    let tmp = TempDir::new().expect("temp dir");
    let db = Arc::new(contextra::open(tmp.path()).await.expect("open"));
    let plain = McpServer::with_write_permission(Arc::clone(&db), Arc::new(FixedEmbedder), true)
        .expect("server");
    plain
        .check_fingerprints()
        .await
        .expect("ohne Fingerprint nichts zu prüfen");
    let bound = McpServer::with_write_permission(db, Arc::new(FixedEmbedder), true)
        .expect("server")
        .with_embedding_fingerprint(b"fixed:modell-a".to_vec());
    assert!(matches!(
        bound.check_fingerprints().await,
        Err(ContextraError::CapabilityUnsupported(_))
    ));
}

/// Mit Embedder wird die Collection mit dessen Dimension angelegt und vektoriell gefunden.
#[tokio::test]
async fn insert_with_embedder_is_found() {
    let tmp = TempDir::new().expect("temp dir");
    let db = Arc::new(contextra::open(tmp.path()).await.expect("open"));
    let server =
        McpServer::with_write_permission(db, Arc::new(FixedEmbedder), true).expect("server");
    let inserted = call(
        &server,
        "contextra_insert",
        json!({ "id": "a", "text": "erste Notiz" }),
    )
    .await;
    assert!(!inserted.contains("degraded"), "{inserted}");
    let found = call(&server, "contextra_search", json!({ "query": "Notiz" })).await;
    assert!(found.contains("erste"), "{found}");
    assert!(!found.contains("degraded"), "{found}");
}

struct FakeClock {
    mono_ns: std::sync::atomic::AtomicU64,
}

impl FakeClock {
    fn new(start_ns: u64) -> Self {
        Self {
            mono_ns: std::sync::atomic::AtomicU64::new(start_ns),
        }
    }

    fn advance(&self, delta_ns: u64) {
        self.mono_ns
            .fetch_add(delta_ns, std::sync::atomic::Ordering::SeqCst);
    }
}

impl contextra_ports::Clock for FakeClock {
    fn now_unix_nanos(&self) -> u64 {
        1_700_000_000_000_000_000
    }

    fn monotonic_nanos(&self) -> u64 {
        self.mono_ns.load(std::sync::atomic::Ordering::SeqCst)
    }
}

struct ModeEmbedder {
    mode: std::sync::atomic::AtomicU8,
    calls: std::sync::atomic::AtomicUsize,
}

impl ModeEmbedder {
    fn new(mode: u8) -> Self {
        Self {
            mode: std::sync::atomic::AtomicU8::new(mode),
            calls: std::sync::atomic::AtomicUsize::new(0),
        }
    }
}

impl EmbeddingProvider for ModeEmbedder {
    fn provider_name(&self) -> &str {
        "mode-mock"
    }

    fn embed<'a>(&'a self, _text: &'a str) -> BoxFuture<'a, Result<Vec<f32>, EmbeddingError>> {
        self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let m = self.mode.load(std::sync::atomic::Ordering::SeqCst);
        Box::pin(async move {
            match m {
                0 => Err(EmbeddingError::Unavailable("breaker open".into())),
                1 => Err(EmbeddingError::ComputationFailed("nan".into())),
                _ => Ok(vec![0.5; 4]),
            }
        })
    }

    fn embedding_dim(&self) -> usize {
        4
    }
}

#[tokio::test]
async fn backfill_unavailable_haelt_abstand_und_holt_nach_reset_nach() {
    let tmp = TempDir::new().expect("temp dir");
    let db = Arc::new(contextra::open(tmp.path()).await.expect("open"));
    let degraded = McpServer::with_write_permission(Arc::clone(&db), NoEmbedder::shared(), true)
        .expect("server");
    call(
        &degraded,
        "contextra_insert",
        json!({ "id": "doc-u", "text": "Quittenmarmelade" }),
    )
    .await;

    let clock = Arc::new(FakeClock::new(1_000_000_000));
    let embedder = Arc::new(ModeEmbedder::new(0));
    let server = McpServer::with_write_permission(
        db,
        Arc::clone(&embedder) as Arc<dyn EmbeddingProvider>,
        true,
    )
    .expect("server")
    .with_clock(Arc::clone(&clock) as Arc<dyn contextra_ports::Clock>);

    let err = server.backfill_pending().await.unwrap_err();
    assert!(
        matches!(err, ContextraError::EmbeddingUnavailable(_)),
        "erwartet EmbeddingUnavailable, erhalten: {err:?}"
    );
    assert_eq!(embedder.calls.load(std::sync::atomic::Ordering::SeqCst), 1);

    // Innerhalb der 30-s-Abkühlung kein weiterer Embedder-Aufruf (kein Busy-Loop).
    for _ in 0..5 {
        clock.advance(1_000_000_000);
        let err = server.backfill_pending().await.unwrap_err();
        assert!(matches!(err, ContextraError::EmbeddingUnavailable(_)));
    }
    assert_eq!(embedder.calls.load(std::sync::atomic::Ordering::SeqCst), 1);

    // Nach 30 s Reset erholt sich der Embedder und holt den Eintrag nach.
    clock.advance(25_000_000_000);
    embedder.mode.store(2, std::sync::atomic::Ordering::SeqCst);
    assert_eq!(server.backfill_pending().await.expect("backfill"), 1);
    assert_eq!(embedder.calls.load(std::sync::atomic::Ordering::SeqCst), 2);
}

#[tokio::test]
async fn backfill_computation_failed_wird_endgueltig_markiert_und_nicht_wiederholt() {
    let tmp = TempDir::new().expect("temp dir");
    let db = Arc::new(contextra::open(tmp.path()).await.expect("open"));
    let degraded = McpServer::with_write_permission(Arc::clone(&db), NoEmbedder::shared(), true)
        .expect("server");
    call(
        &degraded,
        "contextra_insert",
        json!({ "id": "doc-f", "text": "Quittenmarmelade" }),
    )
    .await;

    let embedder = Arc::new(ModeEmbedder::new(1));
    let server = McpServer::with_write_permission(
        db,
        Arc::clone(&embedder) as Arc<dyn EmbeddingProvider>,
        true,
    )
    .expect("server");

    assert_eq!(server.backfill_pending().await.expect("skip failed"), 0);
    assert_eq!(embedder.calls.load(std::sync::atomic::Ordering::SeqCst), 1);

    // Zweiter Lauf darf den endgültig fehlgeschlagenen Eintrag nicht erneut anfragen.
    assert_eq!(server.backfill_pending().await.expect("no retry"), 0);
    assert_eq!(embedder.calls.load(std::sync::atomic::Ordering::SeqCst), 1);
}
