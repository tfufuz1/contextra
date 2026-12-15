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
    assert_eq!(r.metrics.len(), 9);
    assert!(r.metrics.iter().all(|m| m.status == UNCHECKED_ON_R1));
    let acc = r.metrics.iter().find(|m| m.name == "top1_trefferquote");
    assert!(acc.is_some_and(|m| m.value >= 0.95), "{acc:?}");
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
