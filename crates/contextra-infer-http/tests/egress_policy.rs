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

use contextra_infer_http::{
    Dialect, EgressAuditSink, EndpointPolicy, OllamaClient, OllamaConfig, OllamaError, PayloadGate,
};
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
        "http://[::ffff:169.254.169.254]:80",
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

/// Ruft jeden Endpunkt auf, der etwas sendet, und liefert Name und Fehler.
async fn alle_endpunkte(client: &OllamaClient) -> Vec<(&'static str, OllamaError)> {
    let c = client;
    vec![
        ("availability", c.check_availability().await.unwrap_err()),
        ("list_models", c.list_models().await.unwrap_err()),
        ("ensure", c.ensure_model_available("m").await.unwrap_err()),
        (
            "validate",
            c.validate_model_available("m").await.unwrap_err(),
        ),
        ("show_model", c.show_model("m").await.unwrap_err()),
        ("embed", c.embed("m", "GEHEIM").await.unwrap_err()),
        ("batch", c.embed_batch("m", &["GEHEIM"]).await.unwrap_err()),
        ("text", c.generate_text("m", "GEHEIM").await.unwrap_err()),
        ("generate", c.generate("m", "GEHEIM").await.unwrap_err()),
        (
            "stream",
            c.generate_text_stream("m", "GEHEIM", |_| async { true })
                .await
                .unwrap_err(),
        ),
        (
            "rag",
            c.chat_with_rag_streaming("m", "frage", "GEHEIM", |_| {})
                .await
                .unwrap_err(),
        ),
    ]
}

#[tokio::test]
async fn jeder_endpunkt_lehnt_unzulaessige_ziele_ab() {
    let (url, hits) = serve("200 OK", "{}".into()).await;
    // Der Kern leitet 0.0.0.0 an den lokalen Server; ohne Prüfung zählte er Treffer.
    let url = url.replace("127.0.0.1", "0.0.0.0");
    for dialect in [Dialect::Ollama, Dialect::OpenAi] {
        let client = OllamaClient::with_config(OllamaConfig {
            dialect,
            ..config(&url)
        });
        for (name, err) in alle_endpunkte(&client).await {
            assert!(
                matches!(err, OllamaError::EgressViolation(_)),
                "{name}: {err:?}"
            );
        }
    }
    assert_eq!(*hits.lock().unwrap(), 0);
}

#[tokio::test]
async fn weiterleitungen_werden_nicht_verfolgt() {
    let (target, hits) = serve("200 OK", r#"{"embedding":[1.0]}"#.into()).await;
    for status in ["302 Found", "307 Temporary Redirect"] {
        let location: &'static str =
            Box::leak(format!("{status}\r\nLocation: {target}/x").into_boxed_str());
        let (url, redirects) = serve(location, String::new()).await;
        let client = OllamaClient::with_config(OllamaConfig {
            max_retries: 3,
            ..config(&url)
        });
        for (name, err) in alle_endpunkte(&client).await {
            assert!(
                matches!(err, OllamaError::EgressViolation(_)),
                "{name}: {err:?}"
            );
        }
        // Elf Endpunkte, je eine Anfrage: keine Wiederholung, kein Rückfall.
        assert_eq!(*redirects.lock().unwrap(), 11);
    }
    assert_eq!(*hits.lock().unwrap(), 0);
}

/// Weist jeden Text ab, der `GEHEIM` enthält.
#[derive(Debug)]
struct Gate;

impl PayloadGate for Gate {
    fn check_payload(&self, payload: &str) -> Result<(), OllamaError> {
        if payload.contains("GEHEIM") {
            return Err(OllamaError::EgressViolation("gate".into()));
        }
        Ok(())
    }
}

#[tokio::test]
async fn nutztexte_laufen_immer_durch_das_payload_gate() {
    let (url, hits) = serve("500 Internal Server Error", String::new()).await;
    let client = OllamaClient::with_config(OllamaConfig {
        failure_threshold: 100,
        ..config(&url)
    })
    .with_payload_gate(Arc::new(Gate));
    for (name, err) in alle_endpunkte(&client).await {
        let mit_text = !matches!(
            name,
            "availability" | "list_models" | "ensure" | "validate" | "show_model"
        );
        assert_eq!(
            matches!(err, OllamaError::EgressViolation(_)),
            mit_text,
            "{name}: {err:?}"
        );
    }
    assert_eq!(*hits.lock().unwrap(), 5);
}

#[test]
fn freigabe_gilt_nicht_fuer_verbotene_adressen() {
    let sink = Sink::default();
    for (host, erlaubt) in [
        ("169.254.169.254", false),
        ("[::ffff:169.254.169.254]", false),
        ("0.0.0.0", false),
        ("[fe80::1]", false),
        ("192.168.1.10", true),
    ] {
        let url = format!("http://{host}:80");
        let normalisiert = url.replace("[::ffff:169.254.169.254]", "[::ffff:a9fe:a9fe]");
        let policy = EndpointPolicy {
            allow_remote: true,
            allowed_remote_hosts: vec![normalisiert.trim_start_matches("http://").to_string()],
            ..Default::default()
        };
        assert_eq!(policy.check_endpoint(&url, &sink).is_ok(), erlaubt, "{url}");
    }
}

#[tokio::test]
async fn zugangsdaten_stehen_in_keiner_ausgabe_des_clients() {
    for url in [
        "http://nutzer:geheim@127.0.0.1:1",
        "http://127.0.0.1:1/geheim/v1?key=geheim",
    ] {
        let sink = Arc::new(Sink::default());
        let client = OllamaClient::with_config(config(url)).with_audit_sink(sink.clone());
        for (name, err) in alle_endpunkte(&client).await {
            assert!(
                !format!("{err} {err:?}").contains("geheim"),
                "{name}: {err}"
            );
        }
        assert!(!format!("{client:?}").contains("geheim"), "{client:?}");
        assert!(!sink.0.lock().unwrap().join(" ").contains("geheim"));
    }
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

#[tokio::test]
async fn antwort_ohne_laengenangabe_ist_begrenzt() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut buf = vec![0u8; 65536];
        let _ = socket.read(&mut buf).await;
        // Gültiger Vektor: Ohne die Grenze gelänge der Aufruf.
        let reply = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n{{\"embedding\":[{}1.0]}}",
            "1.0,".repeat(500)
        );
        let _ = socket.write_all(reply.as_bytes()).await;
    });
    let client = OllamaClient::with_config(OllamaConfig {
        max_response_bytes: 1_000,
        ..config(&url)
    });
    let err = client.try_embed("m", "a").await.unwrap_err();
    assert!(
        matches!(&err, OllamaError::InvalidInput(m) if m.contains("cumulative")),
        "{err:?}"
    );
}

/// Die Basis-URL nennt den Socket, der API-Pfad folgt dahinter (`B-652`).
#[cfg(unix)]
#[tokio::test]
async fn freigegebener_unix_socket_wird_angesprochen() {
    let pfad = std::env::temp_dir().join(format!("cx-{}.sock", std::process::id()));
    if pfad.exists() {
        std::fs::remove_file(&pfad).unwrap();
    }
    let listener = tokio::net::UnixListener::bind(&pfad).unwrap();
    let server = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut anfrage = Vec::new();
        let mut teil = [0u8; 1024];
        while !String::from_utf8_lossy(&anfrage).contains("\"prompt\":\"a\"}") {
            let n = socket.read(&mut teil).await.unwrap();
            assert!(n > 0, "Anfrage unvollständig");
            anfrage.extend_from_slice(&teil[..n]);
        }
        let body = r#"{"embedding":[1.0]}"#;
        let antwort = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        socket.write_all(antwort.as_bytes()).await.unwrap();
        String::from_utf8_lossy(&anfrage).into_owned()
    });

    let client = OllamaClient::with_config(OllamaConfig {
        base_url: format!("unix://{}/", pfad.display()),
        policy: EndpointPolicy {
            allowed_unix_sockets: vec![pfad.clone()],
            ..Default::default()
        },
        max_retries: 1,
        ..Default::default()
    });
    assert_eq!(client.try_embed("m", "a").await.unwrap(), [1.0]);
    let anfrage = server.await.unwrap();
    assert!(
        anfrage.starts_with("POST /api/embeddings HTTP/1.1"),
        "{anfrage}"
    );
    std::fs::remove_file(&pfad).unwrap();
}

#[tokio::test]
async fn nicht_freigegebener_unix_socket_wird_abgelehnt() {
    let client = OllamaClient::with_config(OllamaConfig {
        base_url: "unix:///run/fremd.sock".into(),
        ..Default::default()
    });
    let err = client.try_embed("m", "a").await.unwrap_err();
    #[cfg(unix)]
    assert!(matches!(err, OllamaError::EgressViolation(_)), "{err:?}");
    #[cfg(not(unix))]
    assert!(matches!(err, OllamaError::InvalidInput(_)), "{err:?}");
}
