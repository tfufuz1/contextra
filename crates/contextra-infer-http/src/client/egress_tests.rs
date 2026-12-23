//! `INV-EGRESS-1` mit untergeschobener Namensauflösung (B-650). Kein Test verbindet nach außen:
//! Verbindungen gehen nur an 127.0.0.1, fremde Adressen prüft der Resolver allein.

use super::core::OllamaClient;
use super::dns_guard::GuardedResolver;
use super::policy::{AddressRule, EgressAuditSink, EndpointPolicy};
use super::OllamaConfig;
use crate::error::OllamaError;
use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use std::net::{IpAddr, SocketAddr};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpListener;

/// Liefert feste Adressen (`None`: Auflösung scheitert) und zählt die Abfragen.
struct FakeLookup {
    answer: Option<Vec<IpAddr>>,
    calls: AtomicU32,
}

impl FakeLookup {
    fn new(answer: Option<&[&str]>) -> Arc<Self> {
        Arc::new(Self {
            answer: answer.map(|ips| ips.iter().map(|ip| ip.parse().unwrap()).collect()),
            calls: AtomicU32::new(0),
        })
    }
}

impl Resolve for FakeLookup {
    fn resolve(&self, _name: Name) -> Resolving {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let answer = self.answer.clone();
        Box::pin(async move {
            let ips = answer.ok_or_else(|| std::io::Error::other("NXDOMAIN"))?;
            Ok(Box::new(ips.into_iter().map(|ip| SocketAddr::new(ip, 0))) as Addrs)
        })
    }
}

#[derive(Debug, Default)]
struct Sink(parking_lot::Mutex<Vec<(String, bool)>>);

impl EgressAuditSink for Sink {
    fn audit_egress(&self, endpoint: &str, allowed: bool, _reason: &str) {
        self.0.lock().push((endpoint.to_string(), allowed));
    }
}

fn remote_policy() -> EndpointPolicy {
    EndpointPolicy {
        allow_remote: true,
        allowed_remote_hosts: vec!["ollama.intern:11434".into()],
        ..Default::default()
    }
}

/// Zählt Verbindungen und beantwortet jede mit einem gültigen Embedding.
async fn serve() -> (u16, Arc<AtomicU32>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let hits = Arc::new(AtomicU32::new(0));
    let count = Arc::clone(&hits);
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            count.fetch_add(1, Ordering::SeqCst);
            let mut buf = [0u8; 4096];
            let _ = socket.read(&mut buf).await;
            let body = r#"{"embedding":[1.0]}"#;
            let reply = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = socket.write_all(reply.as_bytes()).await;
        }
    });
    (port, hits)
}

fn client(base_url: String, lookup: Arc<FakeLookup>, sink: Arc<Sink>) -> OllamaClient {
    let config = OllamaConfig {
        base_url,
        max_retries: 3,
        failure_threshold: 1,
        connect_timeout: Duration::from_secs(1),
        request_timeout: Duration::from_secs(2),
        ..Default::default()
    };
    let mut client = OllamaClient::with_config(config.clone()).with_audit_sink(sink);
    client.transport.set_lookup(&config, lookup);
    client
}

#[tokio::test]
async fn gemischte_dns_antwort_wird_ganz_abgelehnt() {
    for scheme in ["http", "https"] {
        let (port, hits) = serve().await;
        // 127.0.0.1 zuerst: Ohne Prüfung käme die Verbindung zum lokalen Server zustande.
        let lookup = FakeLookup::new(Some(&["127.0.0.1", "8.8.8.8"]));
        let sink = Arc::new(Sink::default());
        let url = format!("{scheme}://localhost:{port}");
        let client = client(url.clone(), Arc::clone(&lookup), Arc::clone(&sink));

        for _ in 0..2 {
            // Der zweite Durchlauf belegt: Der Breaker (Schwelle 1) zählt Ablehnungen nicht.
            let err = client.embed("m", "GEHEIMTEXT").await.unwrap_err();
            assert!(matches!(err, OllamaError::EgressViolation(_)), "{err:?}");
        }
        assert_eq!(hits.load(Ordering::SeqCst), 0);
        assert_eq!(lookup.calls.load(Ordering::SeqCst), 2, "keine Wiederholung");
        assert_eq!(*sink.0.lock(), vec![(url.clone(), false), (url, false)]);

        // Auch kein Rückfall von `/api/embed` auf Einzelaufrufe.
        let err = client.embed_batch("m", &["a", "b"]).await.unwrap_err();
        assert!(matches!(err, OllamaError::EgressViolation(_)), "{err:?}");
        assert_eq!(lookup.calls.load(Ordering::SeqCst), 3);
    }
}

#[tokio::test]
async fn localhost_auf_loopback_verbindet() {
    let (port, hits) = serve().await;
    let lookup = FakeLookup::new(Some(&["127.0.0.1"]));
    let client = client(format!("http://localhost:{port}"), lookup, Arc::default());
    assert_eq!(client.embed("m", "a").await.unwrap(), vec![1.0]);
    assert_eq!(hits.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn gescheiterte_aufloesung_ist_netzfehler_mit_wiederholung() {
    for answer in [None, Some(&[][..])] {
        let lookup = FakeLookup::new(answer);
        let sink = Arc::new(Sink::default());
        let config = OllamaConfig {
            base_url: "http://localhost:1".into(),
            max_retries: 3,
            failure_threshold: 3,
            ..Default::default()
        };
        let mut client = OllamaClient::with_config(config.clone()).with_audit_sink(sink.clone());
        client.transport.set_lookup(&config, lookup.clone());

        let err = client.embed("m", "a").await.unwrap_err();
        assert!(matches!(err, OllamaError::Network(_)), "{err:?}");
        assert_eq!(lookup.calls.load(Ordering::SeqCst), 3, "Wiederholung");
        assert!(sink.0.lock().is_empty(), "kein Ablehnungs-Audit");
        // Alle drei Fehlschläge zählen: Der Breaker (Schwelle 3) ist offen.
        let err = client.embed("m", "a").await.unwrap_err();
        assert!(matches!(err, OllamaError::CircuitBreakerOpen), "{err:?}");
    }
}

/// Namensauflösung, die nie antwortet: ein Verbindungsaufbau, der hängt, ganz ohne Netz.
#[derive(Default)]
struct HangingLookup(AtomicU32);

impl Resolve for HangingLookup {
    fn resolve(&self, _name: Name) -> Resolving {
        self.0.fetch_add(1, Ordering::SeqCst);
        Box::pin(std::future::pending())
    }
}

/// Angehaltene Tokio-Zeit: Die Fristen der Standardkonfiguration laufen ohne echtes Warten ab.
#[tokio::test(start_paused = true)]
async fn verbindungsaufbau_endet_nach_fuenf_sekunden() {
    let config = OllamaConfig {
        base_url: "http://localhost:1".into(),
        ..Default::default()
    };
    let lookup = Arc::new(HangingLookup::default());
    let mut client = OllamaClient::with_config(config.clone());
    client.transport.set_lookup(&config, lookup.clone());

    let started = tokio::time::Instant::now();
    let err = client.embed("m", "a").await.unwrap_err();
    let elapsed = started.elapsed();

    assert!(matches!(err, OllamaError::Network(_)), "{err:?}");
    assert_eq!(lookup.0.load(Ordering::SeqCst), 3);
    // Dreimal 5 s, dazu zwei Pausen zwischen 100 und 300 ms.
    assert!(
        (Duration::from_secs(15)..Duration::from_secs(16)).contains(&elapsed),
        "{elapsed:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn anfrage_endet_nach_dreissig_sekunden() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        // Verbindung offen halten und nie antworten.
        let _held = listener.accept().await;
        std::future::pending::<()>().await;
    });
    let client = OllamaClient::with_config(OllamaConfig {
        base_url: url,
        // Die Lesefrist darf hier nicht an Stelle der Anfragefrist greifen.
        read_timeout: Duration::from_secs(3600),
        max_retries: 1,
        ..Default::default()
    });

    let started = tokio::time::Instant::now();
    let err = client.embed("m", "a").await.unwrap_err();
    let elapsed = started.elapsed();

    assert!(matches!(err, OllamaError::Timeout(_)), "{err:?}");
    assert!(
        (Duration::from_secs(30)..Duration::from_secs(31)).contains(&elapsed),
        "{elapsed:?}"
    );
}

#[test]
fn nat64_adressen_zaehlen_als_eingebettetes_ipv4() {
    for (ip, erlaubt) in [
        ("64:ff9b::a9fe:a9fe", false),
        ("64:ff9b::7f00:1", false),
        ("64:ff9b::808:808", true),
    ] {
        let ip: IpAddr = ip.parse().unwrap();
        assert_eq!(AddressRule::Remote.check(ip).is_ok(), erlaubt, "{ip}");
        // Über das NAT64-Gateway ist nichts lokal.
        assert!(AddressRule::Loopback.check(ip).is_err(), "{ip}");
    }
}

async fn resolve(policy: EndpointPolicy, lookup: Arc<FakeLookup>, name: &str) -> bool {
    let resolver = GuardedResolver::new(policy, lookup);
    resolver.resolve(name.parse().unwrap()).await.is_ok()
}

#[tokio::test]
async fn resolver_prueft_alle_adressen_in_beiden_betriebsarten() {
    let cases: &[(&str, &[&str], bool)] = &[
        ("localhost", &["::1", "127.0.0.1"], true),
        ("localhost", &["::ffff:127.0.0.1"], true),
        ("localhost", &["8.8.8.8", "127.0.0.1"], false),
        ("localhost", &["10.0.0.5"], false),
        ("localhost", &["0.0.0.0"], false),
        ("ollama.intern", &["10.0.0.5", "8.8.8.8", "fd00::5"], true),
        ("ollama.intern", &["127.0.0.1"], false),
        ("ollama.intern", &["10.0.0.5", "127.0.0.1"], false),
        ("ollama.intern", &["169.254.169.254"], false),
        ("ollama.intern", &["fd00:ec2::254"], false),
        ("ollama.intern", &["::ffff:169.254.169.254"], false),
        ("ollama.intern", &["10.0.0.5", "fe80::1"], false),
        ("ollama.intern", &["0.0.0.0"], false),
        ("ollama.intern", &["::"], false),
        ("ollama.intern", &["224.0.0.1"], false),
        ("ollama.intern", &["255.255.255.255"], false),
    ];
    for (name, ips, expected) in cases {
        let lookup = FakeLookup::new(Some(ips));
        let ok = resolve(remote_policy(), lookup, name).await;
        assert_eq!(ok, *expected, "{name} -> {ips:?}");
    }
}

#[tokio::test]
async fn nicht_freigegebene_namen_werden_nicht_aufgeloest() {
    for (policy, name) in [
        (EndpointPolicy::loopback_only(), "ollama.intern"),
        (remote_policy(), "fremd.example"),
        (remote_policy(), "ollama.intern.fremd.example"),
        (
            EndpointPolicy {
                allow_remote: false,
                ..remote_policy()
            },
            "ollama.intern",
        ),
    ] {
        let lookup = FakeLookup::new(Some(&["127.0.0.1"]));
        assert!(!resolve(policy, Arc::clone(&lookup), name).await, "{name}");
        assert_eq!(lookup.calls.load(Ordering::SeqCst), 0, "{name}");
    }
}

#[test]
fn loopback_regel_erfasst_das_ganze_netz() {
    for (ip, expected) in [("127.8.9.1", true), ("::1", true), ("128.0.0.1", false)] {
        let ip: IpAddr = ip.parse().unwrap();
        assert_eq!(AddressRule::Loopback.check(ip).is_ok(), expected, "{ip}");
    }
}
