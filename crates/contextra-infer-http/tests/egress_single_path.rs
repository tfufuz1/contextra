//! `INV-EGRESS-1` (B-650): Nur `client/transport.rs` darf ins Netz.
//!
//! Der `reqwest::Client` ist dort privat; das Typsystem verhindert aber nicht, dass ein anderes
//! Modul einen zweiten baut. Diese Prüfung schließt die Lücke am Quelltext.
#![allow(clippy::unwrap_used)]

use std::path::Path;

/// Erlaubt außerhalb des Transports: Typen, die selbst nichts senden.
const HARMLOS: [&str; 4] = ["Error", "StatusCode", "Url", "dns"];
/// Direkter Netzzugang an `reqwest` vorbei.
const NETZ: [&str; 6] = [
    "TcpStream",
    "TcpSocket",
    "UdpSocket",
    "UnixStream",
    "lookup_host",
    "to_socket_addrs",
];

fn verstoesse(datei: &str, quelle: &str) -> Vec<String> {
    let mut funde = Vec::new();
    for (nr, zeile) in quelle.lines().enumerate() {
        let zeile = zeile.split("//").next().unwrap_or_default();
        let fremd = zeile.split("reqwest").skip(1).any(|rest| {
            let name: String = rest
                .strip_prefix("::")
                .unwrap_or_default()
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            // `is_transient_…`, `classify_reqwest_error` u. ä. sind eigene Namen.
            !rest.starts_with('_') && !HARMLOS.contains(&name.as_str())
        });
        let netz = NETZ.iter().any(|n| zeile.contains(n));
        let resolver = datei.ends_with("dns_guard.rs") && zeile.contains("lookup_host");
        if fremd || (netz && !resolver) {
            funde.push(format!("{datei}:{}: {}", nr + 1, zeile.trim()));
        }
    }
    funde
}

fn pruefe(dir: &Path, funde: &mut Vec<String>, dateien: &mut u32) {
    for eintrag in std::fs::read_dir(dir).unwrap() {
        let pfad = eintrag.unwrap().path();
        let name = pfad.display().to_string().replace('\\', "/");
        if pfad.is_dir() {
            pruefe(&pfad, funde, dateien);
        } else if !name.ends_with("client/transport.rs") && !name.ends_with("tests.rs") {
            *dateien += 1;
            funde.extend(verstoesse(&name, &std::fs::read_to_string(&pfad).unwrap()));
        }
    }
}

#[test]
fn nur_der_transport_geht_ins_netz() {
    let (mut funde, mut dateien) = (Vec::new(), 0);
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    pruefe(&src, &mut funde, &mut dateien);
    assert!(dateien > 10, "zu wenige Dateien geprüft: {dateien}");
    assert!(funde.is_empty(), "{}", funde.join("\n"));
}

#[test]
fn pruefung_erkennt_zweiten_weg() {
    for zeile in [
        "let c = reqwest::Client::new();",
        "use reqwest::{Client, Url};",
        "use reqwest as http;",
        "reqwest::get(url).await",
        "let u: reqwest::Url = x; reqwest::blocking::get(u)",
        "tokio::net::TcpStream::connect(addr)",
        "tokio::net::lookup_host(name)",
    ] {
        assert_eq!(verstoesse("src/neu.rs", zeile).len(), 1, "{zeile}");
    }
    for zeile in [
        "use reqwest::Url;",
        "classify_reqwest_error(e)",
        "// reqwest::Client",
    ] {
        assert!(verstoesse("src/neu.rs", zeile).is_empty(), "{zeile}");
    }
}
