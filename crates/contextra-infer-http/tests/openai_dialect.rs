//! Dialekt `openai` gegen einen Fake-Server (`D-48`).
#![cfg(feature = "client")]
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use contextra_infer_http::{Dialect, OllamaClient, OllamaConfig};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// Beantwortet genau eine Anfrage; liefert die Anfragezeile zurück.
async fn serve_once(body: &'static str) -> (String, tokio::task::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/v1", listener.local_addr().unwrap());
    let handle = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut buf = [0u8; 4096];
        let n = socket.read(&mut buf).await.unwrap();
        let reply = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        socket.write_all(reply.as_bytes()).await.unwrap();
        String::from_utf8_lossy(&buf[..n])
            .lines()
            .next()
            .unwrap()
            .to_string()
    });
    (url, handle)
}

fn client(base_url: String) -> OllamaClient {
    OllamaClient::with_config(OllamaConfig {
        base_url,
        dialect: Dialect::OpenAi,
        max_retries: 1,
        ..Default::default()
    })
}

#[tokio::test]
async fn batch_uses_v1_embeddings_and_restores_order() {
    let (url, server) =
        serve_once(r#"{"data":[{"index":1,"embedding":[2.0]},{"index":0,"embedding":[1.0]}]}"#)
            .await;
    let out = client(url).embed_batch("m", &["a", "b"]).await.unwrap();
    assert_eq!(out, vec![vec![1.0], vec![2.0]]);
    assert_eq!(server.await.unwrap(), "POST /v1/embeddings HTTP/1.1");
}

#[tokio::test]
async fn single_embed_rejects_gap_in_indices() {
    let (url, _server) = serve_once(r#"{"data":[{"index":3,"embedding":[1.0]}]}"#).await;
    assert!(client(url).try_embed("m", "a").await.is_err());
}
