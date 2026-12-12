# Contextra — Retrieval Accuracy Benchmark Report

Hinweis: Diese Zahlen messen nur Speicher- und Indexlatenz bzw. Retrieval-Genauigkeit auf dem genannten Testkorpus. Embedding-Inferenz addiert 10 bis 500 ms. Der Testkorpus umfasst 50 Chunks und 410 Abfragen; die Zahlen sind nicht auf größere Bestände extrapolierbar.

**Stand / Zeitstempel**: `2026-12-11T23:03:46Z`
**Testkorpus**: 50 Dokument-Chunks, 410 Testabfragen

## Zusammenfassung der Messergebnisse

| Szenario | Modus | Recall@1 (95% CI) | Recall@3 (95% CI) | Recall@5 (95% CI) | MRR | Fehlerrate@1 | Delta (Recall@1) | Delta (Fehler) |
|---|---|---|---|---|---|---|---|---|
| **Szenario A**: Kontext-Präfix | Baseline (Ohne) | 99.5% [97.3, 99.9] | 99.5% [97.3, 99.9] | 99.5% [97.3, 99.9] | 0.995 | 0.5% | - | - |
| | Mit Kontext-Präfix | 99.5% [97.3, 99.9] | 99.5% [97.3, 99.9] | 99.5% [97.3, 99.9] | 0.995 | 0.5% | **+0.0%** | **-0.0%** |
| **Szenario B**: Reranking | SKIPPED: Capability unsupported: onnx-reranker - Cross-Encoder Reranking benchmark is unavailable because ONNX inference crates have been removed. | - | - | - | - | - | - | - |
