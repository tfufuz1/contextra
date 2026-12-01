# `contextra-rank` — Interne Schnittstellen- & Design-Spezifikation (`SPEC.md`)

> Normative Basis: [`docs/SPEC.md`](../../docs/SPEC.md) (MSA v3.1, §3.1, §3.2, §4, §7.2, §9) · Stand: 2026-12-01

## 1. Architektur-Entscheidungen (`DEC-xx`)

| ID | Entscheidung | Begründung / Referenz |
| --- | --- | --- |
| **DEC-RK-01** | **Rückbau ungenutzter Ranking-Subsysteme (`D-33`, `WP R0.3b`):** `dibud/`, `explain.rs`, `metrics.rs`, `fusion/global.rs`, `calibration/conformal.rs`, `calibration/platt.rs`, `drift.rs` und `local_types.rs` (~2.275 LOC) werden entfernt. Der Fokus liegt zu 100 % auf `fusion/` (RRF, Normalisierung, Resonance, Top-k, Provenance) und `calibration/isotonic.rs`. | `docs/SPEC.md` §3.2 Nr. 4 (`D-33`) |
| **DEC-RK-02** | **Normative gewichtete RRF-Defaults (`WP R2.4`):** `k_rrf = 60.0`, `w_vec = 1.0`, `w_text = 0.65`, `w_graph = 0.35` (per Query überschreibbar). | `docs/SPEC.md` §7.2 |
| **DEC-RK-03** | **Keine OS-Zeit in Ring 0 (`R-3`):** `calibration::isotonic::SystemClock` wird entfernt bzw. darf nicht im Produktionspfad genutzt werden. | `docs/SPEC.md` §4 R-3 |
| **DEC-RK-04** | **Bit-exakte Kommutativität & Endlichkeits-Guard:** Alle Fusions- und Kalibrierungs-Einstiegspunkte lehnen `NaN`/`Inf` mit `RankError::InvalidInput` ab; `rrf_fuse` sortiert Ränge je Dokument vor `f64`-Summation. | `src/fusion/rrf.rs`, `src/calibration/mod.rs` |
| **DEC-RK-05** | **Test-Konsolidierung (`R-9`):** Integrationstests (`> 5` Dateien) werden über `autotests = false` in `Cargo.toml` auf ≤ 4–8 Binaries konsolidiert. | `docs/SPEC.md` §4 R-9 |

---

## 2. Modul- & Abhängigkeitsgraph

### Ziel-Struktur (nach `WP R0.3b`)
```text
lib.rs
 ├── error.rs                  ──► thiserror, contextra_types::ContextraError (types-compat)
 ├── fusion/
 │    ├── mod.rs
 │    ├── types.rs             ──► serde, serde_json, contextra_types::{DocId, ContextChunk}
 │    ├── signal.rs            ──► (reine Enums/Structs für Signal-Metadaten)
 │    ├── topk.rs              ──► (BoundedTopK partielle Selektion)
 │    ├── provenance.rs        ──► fusion::types::{ProvenanceRecord, SignalContribution}
 │    ├── resonance.rs         ──► fusion::{types, signal}
 │    ├── normalized.rs        ──► fusion::{types, signal, topk, provenance}
 │    └── rrf.rs               ──► fusion::{normalized, provenance, resonance, signal, topk, types}, error
 └── calibration/
      ├── mod.rs               ──► calibration::isotonic, error
      └── isotonic.rs          ──► error (PAVA-Algorithmus)
```

*(Alt-Module vor `R0.3b`, zum Löschen vorgemerkt: `dibud/`, `explain.rs`, `metrics.rs`, `drift.rs`, `local_types.rs`, `fusion/global.rs`, `calibration/conformal.rs`, `calibration/platt.rs`.)*

- **Verbotene Abhängigkeiten:**
  - Kein `tokio` im Produktionspfad (nur `[dev-dependencies]`).
  - Keine Abhängigkeiten auf `contextra-store`, `contextra-vector`, `contextra-text`, `contextra-graph`, `contextra-engine`.
  - Keine Zyklusimporte zwischen `fusion` und `calibration`.

---

## 3. Daten-Ownership & Zustandsmaschinen

1. **Zustandslose Fusions-Pipeline:**
   - Eingabe: `&[Vec<ScoredItem>]` bzw. signal-typierte Listen (`Vector`, `Text`, `Graph`, `Rerank`).
   - Ownership: `BoundedTopK` hält maximal `k` (begrenzt durch `MAX_SEARCH_K`) Kandidaten in einem Min-Heap; überzählige Elemente werden sofort verworfen.
   - Ausgabe: Sortierter `Vec<SearchResult>` / `Vec<ScoredItem>` inkl. optionalem `ProvenanceRecord`.
2. **Kalibrierungs-Zustandsmaschine (`Calibrator`):**
   - `Calibrator::{Isotonic, ...}` trägt `format_version: u8`.
   - `calibrate_score` validiert `!raw.is_finite()` → `Err(RankError::InvalidInput)` und `format_version == 1` → sonst `Err(RankError::Calibration)`.
   - `IsotonicCalibrator`: Monoton steigende Stufenfunktion `(threshold, calibrated_value)` berechnet via PAVA (Pool-Adjacent Violators Algorithm).

---

## 4. Concurrency-, Lock- & Durability-Modell

- **Concurrency:** Vollständig lock-frei (`0` Mutexe, `0` RwLocks, `0` Atomics im Zielkern). Alle Operationen arbeiten auf unveränderlichen Referenzen oder lokalen Stack-/Heap-Puffern.
- **Durability:** Nicht zuständig (reine In-Memory-Berechnung; `ProvenanceRecord` und `Calibrator` sind lediglich `Serialize + Deserialize` über `serde`).
- **Determinismus-Hinweis:** `rrf.rs` und `types.rs` verwenden intern noch `ahash::AHashMap` für temporäre Lookups. Um `R-3` („keine nicht-deterministische Iterationsreihenfolge“) strikt zu erfüllen, müssen Ausgaben vor Rückgabe deterministisch nach `(Reverse(OrderedFloat(score)), doc_id)` sortiert werden (oder `AHashMap` durch `BTreeMap` ersetzt werden).

---

## 5. Interne Schnittstellen-Tabelle

| Komponente | Datei | Signatur / Typ | Invarianten | Aufrufer im Crate |
| --- | --- | --- | --- | --- |
| `estimate_tokens` | `src/fusion/types.rs` | `pub(super) fn estimate_tokens(text: &str) -> usize` | Clamped `[0, usize::MAX]`, nie negativ/NaN | `TryFrom<SearchResult> for ContextChunk` |
| `BoundedTopK` | `src/fusion/topk.rs` | `pub struct BoundedTopK` | Kapazität fest auf `k`, `O(n log k)` | `rrf.rs`, `normalized.rs` |
| `ProvenanceBuilder` | `src/fusion/provenance.rs` | `pub struct ProvenanceBuilder` | Aggregiert Beiträge je `SignalKind` | `rrf.rs`, `normalized.rs` |
| `FusedEntry` / `SignalKey` | `src/fusion/signal.rs` | Interne Akkumulations-Structs | Eindeutig je `(SignalKind, DocId)` | `rrf.rs` |
| `g` | `src/fusion/rrf.rs` | `pub fn g(x: f32) -> f32` | Ergebnis in `(-1.0, 1.0)`, `0.0` bei NaN/Inf | `rrf.rs` (mRRF), `resonance.rs` |
