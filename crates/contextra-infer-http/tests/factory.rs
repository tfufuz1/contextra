//! Provider-Fabrik (`D-138`, PLAN §10 Schritte 1 und 2) gegen Fake-Server.
#![cfg(all(feature = "client", feature = "ports-compat"))]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use std::collections::BTreeMap;

use contextra_infer_http::factory::{build, FactoryError, ProviderConfig, ProviderKind};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// Beantwortet beliebig viele Anfragen mit demselben JSON-Körper.
async fn serve(body: &'static str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let mut buf = [0u8; 8192];
            let _read = socket.read(&mut buf).await;
            let reply = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _written = socket.write_all(reply.as_bytes()).await;
        }
    });
    url
}

fn config(kind: ProviderKind, url: String) -> ProviderConfig {
    ProviderConfig {
        base_url: Some(url),
        model: Some("m".into()),
        ..ProviderConfig::new(kind)
    }
}

#[tokio::test]
async fn factory_builds_ollama_and_openai() {
    let url = serve(r#"{"embedding":[0.5,0.25,1.0]}"#).await;
    let ollama = build(&config(ProviderKind::Ollama, url))
        .await
        .unwrap()
        .expect("Provider");
    assert_eq!(ollama.fingerprint.dim, 3);
    assert_eq!(ollama.fingerprint.provider, "ollama");
    assert_eq!(ollama.embedder.embedding_dim(), 3);

    let url = serve(r#"{"data":[{"index":0,"embedding":[1.0,2.0]}]}"#).await;
    let openai = build(&config(ProviderKind::OpenAi, format!("{url}/v1")))
        .await
        .unwrap()
        .expect("Provider");
    assert_eq!(openai.fingerprint.dim, 2);
    assert_eq!(openai.fingerprint.provider, "openai");
    // BLAKE3 über (Dialekt, Modell, Dimension, Normalisierung): Dialekt trennt.
    assert_ne!(ollama.fingerprint.digest, openai.fingerprint.digest);

    assert!(build(&ProviderConfig::new(ProviderKind::None))
        .await
        .unwrap()
        .is_none());
}

#[tokio::test]
async fn unreachable_provider_is_retryable_error() {
    // Port 9 (discard) ist auf Loopback praktisch nie offen.
    let mut cfg = config(ProviderKind::Ollama, "http://127.0.0.1:9".into());
    cfg.max_retries = 0;
    let err = build(&cfg).await.expect_err("Fehler");
    assert!(matches!(err, FactoryError::Unreachable(_)), "{err:?}");
    assert!(err.is_retryable());
}

#[tokio::test]
async fn zero_probe_vector_is_rejected() {
    let url = serve(r#"{"embedding":[0.0,0.0]}"#).await;
    let err = build(&config(ProviderKind::Ollama, url))
        .await
        .expect_err("Fehler");
    assert!(matches!(err, FactoryError::InvalidProbe(_)), "{err:?}");
    assert!(!err.is_retryable());
}

#[tokio::test]
async fn remote_endpoint_requires_opt_in() {
    let cfg = config(ProviderKind::Ollama, "http://192.0.2.10:11434".into());
    let err = build(&cfg).await.expect_err("Fehler");
    assert!(matches!(err, FactoryError::EgressDenied(_)), "{err:?}");
    assert!(!err.is_retryable());
}

#[tokio::test]
async fn zugangsdaten_stehen_nicht_im_fehler() {
    for url in [
        "http://nutzer:geheim@[kaputt",
        "http://nutzer:geheim@127.0.0.1:1",
    ] {
        for allow_remote_endpoint in [false, true] {
            let cfg = ProviderConfig {
                allow_remote_endpoint,
                ..config(ProviderKind::Ollama, url.into())
            };
            let err = build(&cfg).await.expect_err("Fehler");
            assert!(matches!(err, FactoryError::EgressDenied(_)), "{err:?}");
            assert!(
                !format!("{err} {err:?} {cfg:?}").contains("geheim"),
                "{err}"
            );
        }
    }
}

#[test]
fn env_resolution_order() {
    let env = |pairs: &[(&str, &str)]| -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect()
    };
    let cfg = ProviderConfig::from_env(&env(&[
        ("CONTEXTRA_EMBEDDING_PROVIDER", "ollama"),
        ("CONTEXTRA_EMBEDDING_BASE_URL", "http://127.0.0.1:1"),
    ]))
    .unwrap();
    assert_eq!(cfg.kind, ProviderKind::Ollama);
    assert_eq!(cfg.base_url.as_deref(), Some("http://127.0.0.1:1"));
    assert!(!cfg.allow_remote_endpoint);

    let cfg = ProviderConfig::from_env(&env(&[
        ("CONTEXTRA_EMBEDDER", "openai"),
        ("CONTEXTRA_EMBEDDING_PROVIDER", "ollama"),
        ("CONTEXTRA_ALLOW_REMOTE_ENDPOINT", "1"),
    ]))
    .unwrap();
    assert_eq!(cfg.kind, ProviderKind::OpenAi);
    assert!(cfg.allow_remote_endpoint);

    assert_eq!(
        ProviderConfig::from_env(&env(&[])).unwrap().kind,
        ProviderKind::None
    );
    assert!(matches!(
        ProviderConfig::from_env(&env(&[("CONTEXTRA_EMBEDDER", "onnx")])),
        Err(FactoryError::UnknownProvider(_))
    ));
}
