//! # Beispiel: Autarke Multi-Signal-Rangfusion
//!
//! Dieses Beispiel demonstriert, wie `contextra-rank` isoliert als reine Bibliothek
//! ohne Datenbank, ohne Netzwerk und ohne Laufzeit für Rangfusion eingesetzt wird.

use contextra_rank::fusion::{reciprocal_rank_fusion, SearchResult};

fn make_result(id: &str, score: f32) -> SearchResult {
    SearchResult {
        id: id.to_string(),
        score,
        metadata: None,
        matched_signals: vec![],
        provenance: None,
    }
}

fn main() {
    println!("=== Contextra-Rank: Multi-Signal Rangfusion ===");

    // 1. Zwei Trefferlisten simulieren (z. B. BM25-Volltextsuche und Dense-Vektorsuche)
    let bm25_results = vec![
        make_result("doc_101", 12.5),
        make_result("doc_102", 9.8),
        make_result("doc_103", 5.2),
    ];

    let vector_results = vec![
        make_result("doc_102", 0.94),
        make_result("doc_104", 0.88),
        make_result("doc_101", 0.72),
    ];

    let result_sets = vec![bm25_results, vector_results];

    // 2. Reciprocal Rank Fusion (RRF) mit Standard-Smoothing k=60
    let top_k = 5;
    let fused = reciprocal_rank_fusion(result_sets, top_k);

    println!("\nTop-{top_k} fusionierte Suchergebnisse (RRF):");
    for (rank, res) in fused.iter().enumerate() {
        println!("  #{}: ID={}, RRF-Score={:.6}", rank + 1, res.id, res.score);
    }

    assert!(!fused.is_empty(), "Fusion muss Ergebnisse liefern");
    assert_eq!(
        fused.first().map(|r| r.id.as_str()),
        Some("doc_102"),
        "doc_102 ist in beiden Listen vorn"
    );
    println!("\nErfolgreich abgeschlossen!");
}
