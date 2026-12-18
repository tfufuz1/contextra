#![allow(clippy::expect_used)] // Testcode
                               // ZWECK: Rauchtest der B-34-Harness: Ablauf läuft, Bericht vollständig, und ohne echten
                               // R1-Host trägt jeder Wert „Ungeprüft auf R1“ (auch mit --r1-bestaetigt).

use contextra_bench::r1::{R1Report, UNCHECKED_ON_R1};
use std::process::Command;

fn run(extra: &[&str]) -> R1Report {
    let out = tempfile::NamedTempFile::new().expect("Temp-Datei");
    let st = Command::new(env!("CARGO_BIN_EXE_r1-measure"))
        .args(["--docs", "200", "--dim", "8", "--queries", "30", "--out"])
        .arg(out.path())
        .args(extra)
        .status()
        .expect("r1-measure startet");
    assert!(st.success());
    let json = std::fs::read_to_string(out.path()).expect("Bericht lesbar");
    serde_json::from_str(&json).expect("Bericht ist gültiges JSON")
}

#[test]
fn bericht_vollstaendig_und_ohne_r1_ungeprueft() {
    let r = run(&[]);
    assert!(!r.r1_confirmed);
    assert!(r.questions >= 50);
    assert!(!r.start_mit_wal_rest);
    assert_eq!(r.queries, 30);
    assert_eq!(r.metrics.len(), 16);
    assert!(r.metrics.iter().any(|m| m.name == "rss_nach_ingest"));
    assert!(r.metrics.iter().any(|m| m.name == "rss_nach_oeffnen"));
    assert!(r.metrics.iter().any(|m| m.name == "rss_nach_abfragen"));
    assert!(r.metrics.iter().any(|m| m.name == "oeffnen_ms"));
    assert!(r.metrics.iter().any(|m| m.name == "oeffnen_engine_ms"));
    assert!(r.metrics.iter().any(|m| m.name == "erste_suche_ms"));
    assert!(r.metrics.iter().any(|m| m.name == "write_amplification"));
    assert!(r.metrics.iter().any(|m| m.name == "space_amplification"));
    assert!(r.metrics.iter().any(|m| m.name == "pss_anon_nach_oeffnen"));
    assert!(r.open_ms > 0.0);
    assert!(r.logical_payload_bytes > 0);
    assert!(r.disk_bytes_after_build > 0);
    assert!(r.metrics.iter().all(|m| m.status == UNCHECKED_ON_R1));
    let acc = r.metrics.iter().find(|m| m.name == "top1_trefferquote");
    assert!(acc.is_some_and(|m| m.value >= 0.95), "{acc:?}");
}

#[test]
fn start_mit_wal_rest_hat_wal_bytes_im_bericht() {
    // Build ohne sauberes close(): der Start im Messlauf sieht WAL-Reste auf der Platte.
    let r = run(&["--mit-wal-rest"]);
    assert!(r.start_mit_wal_rest);
    assert!(
        r.wal_rest_bytes > 0,
        "kein WAL-Rest gefunden: {}",
        r.wal_rest_bytes
    );
    assert!(r.metrics.iter().all(|m| m.status == UNCHECKED_ON_R1));
}

#[test]
fn behauptung_ohne_r1_hardware_wird_abgelehnt() {
    // Die Testumgebung ist (praktisch sicher) kein R1-Host mit ext4 auf tmp.
    let r = run(&["--r1-bestaetigt"]);
    if !r.host.is_r1() {
        assert!(!r.r1_confirmed);
        assert!(r.metrics.iter().all(|m| m.status == UNCHECKED_ON_R1));
    }
}
