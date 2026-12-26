//! Streaming-Ende, Einordnung von HTTP-Status und Randfälle (`B-653`…`B-659`).
//! Nur Attrappen auf Loopback.
#![cfg(all(feature = "client", feature = "ports-compat"))]
#![allow(clippy::unwrap_used, clippy::panic)]

use contextra_infer_http::factory::{build, FactoryError, ProviderConfig, ProviderKind};
use contextra_infer_http::{OllamaClient, OllamaConfig, OllamaError};
use contextra_ports::{EmbeddingError, LlmTextGeneratorStreaming};
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// Anfragezeilen, in der Reihenfolge ihres Eingangs.
type Anfragen = Arc<Mutex<Vec<String>>>;

/// Liest eine Anfrage samt Körper; sonst setzt Windows die Verbindung beim Schließen zurück.
async fn lies(socket: &mut tokio::net::TcpStream) -> String {
    let mut anfrage = Vec::new();
    let mut teil = [0u8; 4096];
    loop {
        let n = socket.read(&mut teil).await.unwrap();
        anfrage.extend_from_slice(teil.get(..n).unwrap());
        let text = String::from_utf8_lossy(&anfrage).into_owned();
        let fertig = text.split_once("\r\n\r\n").is_some_and(|(kopf, rumpf)| {
            let laenge = kopf.lines().find_map(|zeile| {
                let (name, wert) = zeile.split_once(':')?;
                if !name.eq_ignore_ascii_case("content-length") {
                    return None;
                }
                let Ok(laenge) = wert.trim().parse::<usize>() else {
                    return None;
                };
                Some(laenge)
            });
            rumpf.len() >= laenge.unwrap_or(0)
        });
        if n == 0 || fertig {
            return text;
        }
    }
}

/// Antwortet auf jede Anfrage gleich. `laenge` darf größer als der Körper sein (Abbruch).
async fn serve_raw(status: &str, body: &str, laenge: usize) -> (String, Anfragen) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let antwort =
        format!("HTTP/1.1 {status}\r\nContent-Length: {laenge}\r\nConnection: close\r\n\r\n{body}");
    let anfragen = Anfragen::default();
    let gesehen = anfragen.clone();
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let anfrage = lies(&mut socket).await;
            let zeile = anfrage.lines().next().unwrap_or_default().to_string();
            gesehen.lock().unwrap().push(zeile);
            socket.write_all(antwort.as_bytes()).await.unwrap();
        }
    });
    (url, anfragen)
}

async fn serve(status: &str, body: &str) -> (String, Anfragen) {
    serve_raw(status, body, body.len()).await
}

fn zeile(inhalt: &str, done: bool) -> String {
    format!(
        "{}\n",
        serde_json::json!({ "message": { "content": inhalt }, "done": done })
    )
}

#[tokio::test]
async fn abbruch_liefert_das_token_genau_einmal() {
    let body = format!("{}{}", zeile("A", false), zeile("B", true));
    let (url, _) = serve("200 OK", &body).await;
    let mut tokens = Vec::new();
    let antwort = OllamaClient::new(url)
        .generate_text_stream("m", "p", |t| {
            tokens.push(t);
            std::future::ready(false)
        })
        .await
        .unwrap();
    assert_eq!(tokens, ["A"]);
    assert_eq!(antwort, "A");
}

#[tokio::test]
async fn strom_ohne_abschluss_ist_ein_fehler() {
    // Sauber beendete Verbindung, aber nie `done: true`; einmal mit, einmal ohne Zeilenende.
    for body in [zeile("halb", false), zeile("halb", false).trim_end().into()] {
        let (url, _) = serve("200 OK", &body).await;
        let client = OllamaClient::new(url);
        let err = client
            .generate_text_stream("m", "p", |_| std::future::ready(true))
            .await
            .unwrap_err();
        assert!(matches!(err, OllamaError::Server(_)), "{err}");
        let err = client
            .chat_with_rag_streaming("m", "q", "c", |_| {})
            .await
            .unwrap_err();
        assert!(matches!(err, OllamaError::Server(_)), "{err}");
    }
}

#[tokio::test]
async fn letzte_zeile_ohne_zeilenende_zaehlt() {
    let body = format!("\n  \n{}", zeile("ganz", true).trim_end());
    let (url, _) = serve("200 OK", &body).await;
    let mut tokens = Vec::new();
    let antwort = OllamaClient::new(url)
        .chat_with_rag_streaming("m", "q", "c", |t| tokens.push(t))
        .await
        .unwrap();
    assert_eq!(antwort, "ganz");
    assert_eq!(tokens, ["ganz"]);
}

#[tokio::test]
async fn fehlerzeile_im_strom_ist_ein_fehler_ohne_inhalt() {
    let body = format!("{}{{\"error\":\"GEHEIMTEXT\"}}\n", zeile("A", false));
    let (url, _) = serve("200 OK", &body).await;
    let err = OllamaClient::new(url)
        .generate_text_stream("m", "p", |_| std::future::ready(true))
        .await
        .unwrap_err();
    assert!(matches!(err, OllamaError::Server(_)), "{err}");
    assert!(!err.to_string().contains("GEHEIMTEXT"), "{err}");
}

#[tokio::test]
async fn voruebergehende_status_bleiben_nachholbar() {
    for (status, versuche) in [
        ("500 Internal Server Error", 3),
        ("429 Too Many Requests", 1),
        ("408 Request Timeout", 3),
    ] {
        let (url, anfragen) = serve(status, "").await;
        let err = OllamaClient::new(url).embed("m", "a").await.unwrap_err();
        assert!(matches!(err, OllamaError::Server(_)), "{status}: {err}");
        assert_eq!(anfragen.lock().unwrap().len(), versuche, "{status}");
        assert!(matches!(
            EmbeddingError::from(err),
            EmbeddingError::Unavailable(_)
        ));
    }
}

#[tokio::test]
async fn dauerhafte_status_bleiben_dauerhaft() {
    for status in [
        "401 Unauthorized",
        "501 Not Implemented",
        "505 HTTP Version Not Supported",
    ] {
        let (url, anfragen) = serve(status, "").await;
        let err = OllamaClient::new(url).generate("m", "p").await.unwrap_err();
        assert!(matches!(err, OllamaError::Internal(_)), "{status}: {err}");
        assert_eq!(anfragen.lock().unwrap().len(), 1, "{status}");
    }
}

#[tokio::test]
async fn fabrik_haelt_serverfehler_fuer_wiederholbar() {
    let (url, _) = serve("503 Service Unavailable", "").await;
    let mut config = ProviderConfig::new(ProviderKind::Ollama);
    config.base_url = Some(url);
    let err = build(&config).await.unwrap_err();
    assert!(matches!(err, FactoryError::Unreachable(_)), "{err}");
}

#[tokio::test]
async fn ausdrueckliches_tag_muss_passen() {
    let (url, _) = serve(
        "200 OK",
        r#"{"models":[{"name":"llama3:70b"},{"name":"nomic-embed-text:latest"},{"name":"plain"}]}"#,
    )
    .await;
    let client = OllamaClient::new(url);
    for vorhanden in [
        "llama3",
        "LLAMA3:70B",
        "nomic-embed-text:latest",
        "plain:latest",
    ] {
        assert!(client.is_model_available(vorhanden).await, "{vorhanden}");
    }
    for fehlt in ["llama3:8b", "llama3:latest", "llama"] {
        assert!(!client.is_model_available(fehlt).await, "{fehlt}");
    }
}

#[test]
fn strom_ohne_laufzeit_meldet_fehler_statt_panik() {
    use std::task::{Context, Poll, Waker};

    let client = OllamaClient::new("http://127.0.0.1:1");
    let mut strom = client.generate_stream("p");
    let mut cx = Context::from_waker(Waker::noop());
    let Poll::Ready(Some(Err(err))) = strom.as_mut().poll_next(&mut cx) else {
        panic!("Fehler erwartet");
    };
    assert!(err.to_string().contains("Tokio"), "{err}");
    assert!(matches!(
        strom.as_mut().poll_next(&mut cx),
        Poll::Ready(None)
    ));
}

#[tokio::test]
async fn abgebrochener_koerper_zaehlt_fuer_den_breaker() {
    let (url, anfragen) = serve_raw("200 OK", "{\"embedding\":[", 500).await;
    let client = OllamaClient::with_config(OllamaConfig {
        base_url: url,
        failure_threshold: 1,
        ..Default::default()
    });
    let err = client.try_embed("m", "a").await.unwrap_err();
    assert!(matches!(err, OllamaError::Server(_)), "{err}");
    let err = client.try_embed("m", "a").await.unwrap_err();
    assert_eq!(err, OllamaError::CircuitBreakerOpen);
    assert_eq!(anfragen.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn schraegstrich_am_ende_verdoppelt_keinen_pfad() {
    let (url, anfragen) = serve("404 Not Found", "").await;
    let client = OllamaClient::new(format!("{url}/"));
    // Die Ergebnisse sind hier gleichgültig, es zählen die Anfragezeilen.
    client.try_embed("m", "a").await.unwrap_err();
    client.try_embed_batch("m", &["a"]).await.unwrap_err();
    client.try_generate("m", "a").await.unwrap_err();
    client.try_generate_text("m", "a").await.unwrap_err();
    client.list_models().await.unwrap_err();
    client.show_model("m").await.unwrap_err();
    client.check_availability().await.unwrap_err();
    client
        .chat_with_rag_streaming("m", "q", "c", |_| {})
        .await
        .unwrap_err();
    client
        .generate_text_stream("m", "p", |_| std::future::ready(true))
        .await
        .unwrap_err();
    let anfragen = anfragen.lock().unwrap();
    assert_eq!(anfragen.len(), 9);
    for zeile in anfragen.iter() {
        assert!(!zeile.contains("//"), "{zeile}");
    }
}
