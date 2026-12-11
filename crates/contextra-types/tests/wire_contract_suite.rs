//! PLAN Schritt 9 (`V1`): Draht-Verträge, die MCP, CLI und Engine sehen.
//!
//! Die Golden-Strings sind der heutige Draht. Ändert sich einer, ist das eine Formatänderung
//! für Clients: nicht den String anpassen, sondern Rückfrage und Entscheidung (CLAUDE.md).

use contextra_types::{ContextraError, ContextraErrorDto, ProvenanceRecord, SignalContribution};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn sample_provenance() -> ProvenanceRecord {
    let mut rec = ProvenanceRecord {
        vector_distance: Some(0.25),
        bm25_score: Some(4.5),
        source_collection: Some("docs".into()),
        index_type: Some("hnsw".into()),
        ..Default::default()
    };
    rec.signal_ranks.insert("vector".into(), 1);
    rec.signal_ranks.insert("text".into(), 2);
    rec.signal_contributions.insert(
        "vector".into(),
        SignalContribution {
            raw_score: 0.25,
            rank: 1,
            rrf_contribution: 0.5,
        },
    );
    rec
}

const PROVENANCE_GOLDEN: &str = concat!(
    r#"{"vector_distance":0.25,"bm25_score":4.5,"signal_ranks":{"text":2,"vector":1},"#,
    r#""source_collection":"docs","index_type":"hnsw","#,
    r#""signal_contributions":{"vector":{"raw_score":0.25,"rank":1,"rrf_contribution":0.5}},"#,
    r#""coherence_bonus":0.0}"#
);

/// Serialisieren ergibt exakt den Golden-String (feste Feldreihenfolge, `BTreeMap` sortiert,
/// leere Felder entfallen); Lesen des Golden-Strings ergibt wieder denselben Datensatz.
#[test]
fn provenance_roundtrip() -> TestResult {
    let rec = sample_provenance();
    assert_eq!(serde_json::to_string(&rec)?, PROVENANCE_GOLDEN);
    assert_eq!(
        serde_json::from_str::<ProvenanceRecord>(PROVENANCE_GOLDEN)?,
        rec
    );
    Ok(())
}

/// Ein leerer Datensatz schreibt nur das Pflichtfeld; `{}` liest sich als Default (alte Clients).
#[test]
fn provenance_empty_and_minimal() -> TestResult {
    let empty = ProvenanceRecord::default();
    assert_eq!(serde_json::to_string(&empty)?, r#"{"coherence_bonus":0.0}"#);
    assert_eq!(serde_json::from_str::<ProvenanceRecord>("{}")?, empty);
    Ok(())
}

/// `ErrorDto`-Draht für typische Varianten: `kind`, `message` und `details` exakt.
#[test]
fn error_dto_json_golden() -> TestResult {
    let cases = [
        (
            ContextraError::NotFound("doc 7".into()),
            r#"{"kind":"NotFound","message":"doc 7","details":null}"#,
        ),
        (
            ContextraError::invalid_input("k fehlt"),
            r#"{"kind":"InvalidInput","message":"k fehlt","details":null}"#,
        ),
        (
            ContextraError::wal_corruption(512, "crc"),
            r#"{"kind":"WalCorruption","message":"WAL corruption detected in segment 0 at offset 512: crc","details":{"offset":512,"reason":"crc","segment":0}}"#,
        ),
        (
            ContextraError::checksum_mismatch("a.sst", 3),
            r#"{"kind":"ChecksumMismatch","message":"Checksum mismatch: file=a.sst, block=3","details":{"block_id":3,"path":"a.sst"}}"#,
        ),
        (
            ContextraError::limit_exceeded(10, "k"),
            r#"{"kind":"LimitExceeded","message":"Limit exceeded: k (limit: 10)","details":{"context":"k","limit":10}}"#,
        ),
        (
            ContextraError::capability_unsupported("simd", "no_avx2"),
            r#"{"kind":"CapabilityUnsupported","message":"Capability unsupported: simd - no_avx2","details":{"capability":"simd","reason":"no_avx2"}}"#,
        ),
        (
            ContextraError::Erased,
            r#"{"kind":"ERASED","message":"Operation rejected: target is subject to erasure","details":null}"#,
        ),
    ];
    for (err, golden) in cases {
        let dto = ContextraErrorDto::from(&err);
        assert_eq!(serde_json::to_string(&dto)?, golden, "Draht für {err:?}");
        assert_eq!(serde_json::from_str::<ContextraErrorDto>(golden)?, dto);
    }
    Ok(())
}
