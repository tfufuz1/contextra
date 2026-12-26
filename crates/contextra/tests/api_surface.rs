//! Snapshot der öffentlichen Fassadenoberfläche (`B-31`-Vorarbeit, `I-FAS-2`).
//!
//! Jede Änderung der `pub fn`-Liste muss hier bewusst nachgezogen werden; sie ist die
//! Grundlage für die spätere C-ABI-/Python-/Node-Fassade.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

fn pub_fns(source: &str) -> Vec<String> {
    let prod = source.split("#[cfg(test)]").next().unwrap_or(source);
    prod.lines()
        .filter_map(|l| {
            let t = l.trim_start();
            let rest = t
                .strip_prefix("pub async fn ")
                .or_else(|| t.strip_prefix("pub fn "))?;
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            Some(name)
        })
        .collect()
}

#[test]
fn contextra_oberflaeche_ist_eingefroren() {
    let lib = include_str!("../src/lib.rs");
    let mut got = pub_fns(lib);
    got.sort();
    let mut want: Vec<String> = [
        "builder",
        "change_passphrase",
        "close",
        "collection",
        "collections",
        "compact",
        "compact_now",
        "create_collection",
        "delete_source",
        "doctor",
        "erase_batch",
        "healthy",
        "ingest_path",
        "open",
        "open_report",
        "provider",
        "purge",
        "quiesce",
        "recall",
        "resume_erasures",
        "search_text",
        "tenant",
        "verify_erased",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect();
    want.sort();
    assert_eq!(got, want, "öffentliche Fassadenoberfläche geändert");
}

#[test]
fn contextra_hat_hoechstens_20_methoden() {
    // `I-FAS-2`: Methoden von `Contextra` ohne die freien Funktionen `builder`/`open` und ohne
    // `DoctorReport::healthy`, das in derselben Datei steht.
    let n = pub_fns(include_str!("../src/lib.rs"))
        .iter()
        .filter(|n| !matches!(n.as_str(), "builder" | "open" | "healthy"))
        .count();
    assert!(n <= 20, "{n} Methoden");
}

#[test]
fn bytesuche_ist_frei_exportiert_und_sagt_keine_loeschung_zu() {
    // Die freie Funktion `verify_erased` bescheinigte `Purged`, sobald eine Bytefolge fehlte,
    // auch für nie vorhandene Ziele. Der Nachweis braucht den Store (`Contextra::verify_erased`).
    let erase = pub_fns(include_str!("../src/erase.rs"));
    for name in [
        "scan_bytes",
        "store_id",
        "proof_verifying_key",
        "deletion_proof",
        "verify_deletion_proof",
        "drop_collection",
        "erase_tenant",
    ] {
        assert!(
            erase.iter().any(|n| n == name),
            "freie Funktion {name} fehlt in erase.rs"
        );
    }
    let _: fn(&std::path::Path, &str) -> _ = contextra::scan_bytes;
    let _: fn(&contextra::Contextra) -> [u8; 16] = contextra::store_id;
    // `B-823`: für `mcp`, das über `CollectionHandle` sucht.
    let _: fn(&contextra::Contextra) -> bool = contextra::text_index_incomplete;
    let _: fn(&[u8], &[u8; 32], &[u8; 16]) -> _ = contextra::verify_deletion_proof;
}

#[test]
fn wal_inspect_ist_frei_exportiert() {
    assert_eq!(
        pub_fns(include_str!("../src/wal.rs")),
        ["wal_inspect", "wal_repair"]
    );
}

#[test]
fn wal_repair_ist_frei_exportiert() {
    let dir = tempfile::tempdir().unwrap();
    let report = contextra::wal_repair(dir.path(), contextra::WalTailPolicy::Quarantine).unwrap();
    assert_eq!(report.frames_replayed, 0);
    let _: fn(&std::path::Path) -> _ = contextra::wal_inspect;
}
