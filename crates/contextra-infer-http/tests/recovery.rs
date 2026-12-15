//! B-09 (Mitdiagnose): Fehlerklassifikation und Wiederkehr nach Ausfall (ohne echtes Netz).
#![cfg(all(feature = "client", feature = "ports-compat"))]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use contextra_infer_http::{OllamaClient, OllamaConfig, OllamaEmbedder, OllamaError};
use contextra_ports::{Clock, EmbeddingError, EmbeddingProvider};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// Von Hand vorgerückte Uhr: Breaker-Reset ohne echte Wartezeit.
struct ManualClock(AtomicU64);
impl Clock for ManualClock {
    fn now_unix_nanos(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
    fn monotonic_nanos(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

/// Liefert eine lokale Adresse, auf der garantiert niemand lauscht.
async fn toter_port() -> String {
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    drop(l);
    format!("http://{addr}")
}

async fn serve_embedding(listener: TcpListener) {
    while let Ok((mut s, _)) = listener.accept().await {
        let mut buf = [0u8; 4096];
        let _ = s.read(&mut buf).await;
        let body = r#"{"embedding":[0.1,0.2,0.3],"embeddings":[[0.1,0.2,0.3]]}"#;
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        let _ = s.write_all(resp.as_bytes()).await;
    }
}

fn cfg(url: String) -> OllamaConfig {
    OllamaConfig {
        base_url: url,
        max_retries: 0,
        failure_threshold: 2,
        circuit_reset_timeout: Duration::from_secs(30),
        ..Default::default()
    }
}

#[tokio::test]
async fn verbindungsfehler_ist_unavailable_nicht_computation_failed() {
    let emb = OllamaEmbedder::with_config(cfg(toter_port().await));
    let err = EmbeddingProvider::embed(&emb, "x").await.unwrap_err();
    assert!(
        matches!(err, EmbeddingError::Unavailable(_)),
        "Verbindungsfehler muss als vorübergehend (Unavailable) gelten, war: {err:?}"
    );
}

#[tokio::test]
async fn offener_breaker_ist_unavailable() {
    let clock = Arc::new(ManualClock(AtomicU64::new(1)));
    let client = OllamaClient::with_config(cfg(toter_port().await)).with_clock(clock);
    for _ in 0..2 {
        assert!(client.embed("m", "x").await.is_err());
    }
    let err = client.embed("m", "x").await.unwrap_err();
    assert_eq!(err, OllamaError::CircuitBreakerOpen);
    let ports: EmbeddingError = err.into();
    assert!(matches!(ports, EmbeddingError::Unavailable(_)), "{ports:?}");
}

#[tokio::test]
async fn wiederkehr_nach_ausfall_meldet_sich_nach_breaker_reset() {
    // Port reservieren, zunächst nicht bedienen (Ausfall), später Server dort starten.
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    drop(l);
    let url = format!("http://{addr}");

    let clock = Arc::new(ManualClock(AtomicU64::new(1)));
    let client = OllamaClient::with_config(cfg(url)).with_clock(clock.clone());
    for _ in 0..2 {
        assert!(client.embed("m", "x").await.is_err());
    }
    assert_eq!(
        client.embed("m", "x").await.unwrap_err(),
        OllamaError::CircuitBreakerOpen
    );

    // Server kehrt zurück; solange der Breaker offen ist, bleibt der Client fail-closed.
    let listener = TcpListener::bind(addr).await.unwrap();
    tokio::spawn(serve_embedding(listener));
    assert_eq!(
        client.embed("m", "x").await.unwrap_err(),
        OllamaError::CircuitBreakerOpen
    );

    // Nach Ablauf des Reset-Timeouts: Probe-Anfrage gelingt, Breaker schließt.
    clock.0.fetch_add(31_000_000_000, Ordering::SeqCst);
    let v = client.embed("m", "x").await.unwrap();
    assert_eq!(v.len(), 3);
    assert!(client.embed("m", "y").await.is_ok());
}
