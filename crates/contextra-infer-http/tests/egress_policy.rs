//! `INV-EGRESS-1` (B-650): Umgehungen, Antwortprüfung und keine Nutzdaten in Fehlern.
#![cfg(feature = "client")]
// `disallowed_methods`: `Instant::now` misst hier nur die Laufzeit des Tests.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::disallowed_methods
)]

use contextra_infer_http::{Dialect, EgressAuditSink, EndpointPolicy, OllamaClient, OllamaConfig};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// Beantwortet jede Anfrage gleich; liefert URL und Zähler der Verbindungen.
async fn serve(head: &'static str, body: String) -> (String, Arc<Mutex<u32>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let hits = Arc::new(Mutex::new(0));
    let count = Arc::clone(&hits);
    tokio::spawn(async move {
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            *count.lock().unwrap() += 1;
            let mut buf = vec![0u8; 65536];
            let _ = socket.read(&mut buf).await;
            let reply = format!(
                "HTTP/1.1 {head}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = socket.write_all(reply.as_bytes()).await;
        }
    });
    (url, hits)
}

fn config(base_url: &str) -> OllamaConfig {
    OllamaConfig {
        base_url: base_url.to_string(),
        max_retries: 1,
        connect_timeout: Duration::from_millis(500),
        request_timeout: Duration::from_secs(2),
        read_timeout: Duration::from_secs(2),
        ..Default::default()
    }
}

#[derive(Debug, Default)]
struct Sink(Mutex<Vec<String>>);

impl EgressAuditSink for Sink {
    fn audit_egress(&self, endpoint: &str, _allowed: bool, _reason: &str) {
        self.0.lock().unwrap().push(endpoint.to_string());
    }
}

#[test]
fn umgehungsadressen_werden_abgelehnt() {
    let policy = EndpointPolicy::loopback_only();
    let sink = Sink::default();
    for url in [
        "http://0.0.0.0:11434",
        "http://[::]:11434",
        "http://[::ffff:8.8.8.8]:11434",
        "http://localhost.angreifer.example:11434",
        "http://127.0.0.1.nip.io:11434",
        "http://127.0.0.1@angreifer.example:11434",
        "http://localhost.:11434",
        "http://192.168.1.10:11434",
        "http://169.254.169.254",
        "file:///etc/passwd",
    ] {
        assert!(policy.check_endpoint(url, &sink).is_err(), "{url}");
    }
    for url in ["http://127.0.0.1:1", "http://[::1]:1", "http://localhost:1"] {
        assert!(policy.check_endpoint(url, &sink).is_ok(), "{url}");
    }
}

#[test]
fn zugangsdaten_stehen_weder_im_fehler_noch_im_audit() {
    let policy = EndpointPolicy::loopback_only();
    for url in [
        "http://nutzer:geheim@angreifer.example/v1",
        "http://angreifer.example/v1?key=geheim",
        "http://nutzer:geheim@[kaputt",
    ] {
        let sink = Sink::default();
        let err = policy.check_endpoint(url, &sink).unwrap_err().to_string();
        assert!(!err.contains("geheim"), "{err}");
        let seen = sink.0.lock().unwrap().join(" ");
        assert!(!seen.contains("geheim"), "{seen}");
    }
}

#[tokio::test]
async fn show_model_prueft_den_endpunkt() {
    let client = OllamaClient::with_config(config("http://192.0.2.1:11434"));
    let err = client.show_model("m").await.unwrap_err().to_string();
    assert!(err.contains("egress"), "{err}");
}

#[tokio::test]
async fn weiterleitungen_werden_nicht_verfolgt() {
    let (target, hits) = serve("200 OK", r#"{"embedding":[1.0]}"#.into()).await;
    let location: &'static str =
        Box::leak(format!("307 Temporary Redirect\r\nLocation: {target}/x").into_boxed_str());
    let (url, _) = serve(location, String::new()).await;
    let client = OllamaClient::with_config(config(&url));
    assert!(client.embed("m", "GEHEIMTEXT").await.is_err());
    assert_eq!(*hits.lock().unwrap(), 0);
}

#[tokio::test]
async fn unbrauchbare_vektoren_werden_abgelehnt() {
    for body in [
        r#"{"embedding":[1e39,1.0]}"#,
        r#"{"embedding":[]}"#,
        r#"{"embedding":[null]}"#,
    ] {
        let (url, _) = serve("200 OK", body.into()).await;
        let client = OllamaClient::with_config(config(&url));
        assert!(client.embed("m", "a").await.is_err(), "{body}");
    }
    for body in [
        r#"{"embeddings":[[1.0],[1e39]]}"#,
        r#"{"embeddings":[[1.0],[]]}"#,
        r#"{"embeddings":[[1.0],[1.0,2.0]]}"#,
        r#"{"embeddings":[[1.0]]}"#,
    ] {
        let (url, _) = serve("200 OK", body.into()).await;
        let client = OllamaClient::with_config(config(&url));
        assert!(
            client.try_embed_batch("m", &["a", "b"]).await.is_err(),
            "{body}"
        );
    }
    for body in [
        r#"{"data":[{"index":0,"embedding":[1.0]},{"index":0,"embedding":[2.0]}]}"#,
        r#"{"data":[{"index":0,"embedding":[1.0]}]}"#,
    ] {
        let (url, _) = serve("200 OK", body.into()).await;
        let client = OllamaClient::with_config(OllamaConfig {
            dialect: Dialect::OpenAi,
            ..config(&url)
        });
        assert!(
            client.try_embed_batch("m", &["a", "b"]).await.is_err(),
            "{body}"
        );
    }
}

#[tokio::test]
async fn antworttexte_stehen_nicht_in_fehlern() {
    let (url, _) = serve("200 OK", r#"{"embedding":"GEHEIMTEXT"}"#.into()).await;
    let client = OllamaClient::with_config(config(&url));
    let err = client.try_embed("m", "a").await.unwrap_err().to_string();
    assert!(!err.contains("GEHEIMTEXT"), "{err}");

    let (url, _) = serve("500 Internal Server Error", "GEHEIMTEXT".into()).await;
    let client = OllamaClient::with_config(config(&url));
    let err = client.show_model("m").await.unwrap_err().to_string();
    assert!(!err.contains("GEHEIMTEXT"), "{err}");
}

#[tokio::test]
async fn antwortgroesse_und_zeit_sind_begrenzt() {
    let (url, _) = serve(
        "200 OK",
        format!(r#"{{"modelfile":"{}"}}"#, "x".repeat(100_000)),
    )
    .await;
    let client = OllamaClient::with_config(OllamaConfig {
        max_response_bytes: 1_000,
        ..config(&url)
    });
    assert!(client.show_model("m").await.is_err());

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let client = OllamaClient::with_config(OllamaConfig {
        request_timeout: Duration::from_millis(300),
        read_timeout: Duration::from_millis(300),
        ..config(&url)
    });
    let started = std::time::Instant::now();
    assert!(client.try_embed("m", "a").await.is_err());
    assert!(started.elapsed() < Duration::from_secs(3));
}
