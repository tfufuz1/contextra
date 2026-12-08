<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-rank`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-rank` (`crates/contextra-rank`) |
| Ring/Klasse | 0 / A |
| Disposition | verschmelzen in `contextra-engine` (`D-135`) |
| Stand | 08.12.2026, `HEAD ec076072c` |
| Reifegrad | RRF vorhanden, viele tote Module |
| Entscheidungen | D-135, D-77, D-120, D-39 |
| Befunde | `A-21`, `P-17`, `M-07` |
| SPEC | §3.1, §3.2, §8.2 |

## 2. Zweck und Abgrenzung

Rangfusion (gewichtetes RRF), Top-k. Geht in `V1` als Modul `engine/src/search/fusion/` auf.

**Nicht Aufgabe dieses Crates:**

- Isotonische Kalibrierung, Resonanz-Bonus, mRRF (entfallen)
- `ProvenanceRecord` (geht nach `types`)

## 3. Ist-Stand

Zählung am HEAD (`rg --files -t rust`, `wc -l`, `rg -c 'pub fn'`): **26** Rust-Dateien, **5030** Zeilen gesamt, davon **3073** unter `src/`, **64** `pub fn`. 12 Testdateien, 1 Bench.

**Module:** `fusion/` (`types.rs:257` RRF-Konstante), `calibration/isotonic.rs`

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| Gewichtetes RRF | ✔ | ✔ | ✔ | ◐ | RRF 2×10k 11,46 ms, Gate ≤ 600 µs |
| eine RRF-Konstante | ✔ | ✗ | ✗ | – | `rank/fusion/types.rs:257` und `types/saos.rs:162` |
| als Engine-Modul | ✔ | ✗ | ✗ | – | `V1` |

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | `ports`, `types` (opt.) | entfällt | – |
| Nutzer | `engine`, `mcp`, `bench` | – | `D-135` |

## 5. Zielarchitektur

In `engine/src/search/fusion/`: `fuse_weighted(signals: &[SignalHits], weights, k_rrf, k) -> Vec<(ChunkSlot, f32)>` mit sort-merge über `ChunkSlot` und `select_nth_unstable`.

## 6. Datenformate und Persistenz

Keine.

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| alle | reine Berechnung | – |

## 8. Invarianten und Garantiegrenzen

1. **I-RNK-1** Fusion ist deterministisch (gleiche Eingabe ⇒ gleiche Ordnung, Gleichstand nach `ChunkSlot`).
2. **I-RNK-2** Genau eine RRF-Konstante im Workspace.

## 9. Öffentliche API

Nach `V1` keine eigene API.

## 10. Umsetzungsschritte

Ein Schritt = ein PR. Der Test des Schritts wird zuerst geschrieben und ist rot aus dem genannten Grund; danach die einfachste korrekte Umsetzung. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. „Rückbau“ = Anteil gelöschter Zeilen.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `V1` | Fusion nach `engine/src/search/fusion/` verschieben, `ProvenanceRecord` nach `types`, Kalibrierung und Resonanz nicht mitnehmen; Crate, Kanten (`mcp`, `bench`) und `capabilities`-Eintrag entfernen | `tests/arch`: `contextra-rank` in Entfernungsliste (rot) | RRF-Bench ≤ 600 µs (Ziel), Tests ziehen mit | M | 60 % |

## 11. Teststrategie

- Bestehende Fusionstests ziehen nach `engine` um.
- RRF-Bench zieht nach `contextra-bench`.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| RRF 2×10k | Bench R1 | ≤ 600 µs | 11,46 ms |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| `mcp` nutzt Rank-Typen | Build rot | Typen über `contextra` re-exportieren (Schritt 1) |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-engine` | geht in `engine` auf (rank Schritt 1) | `crates/contextra-engine/PLAN.md` §14 |
| `contextra-mcp` | Re-Export über `contextra` (rank Schritt 1) | `crates/contextra-mcp/PLAN.md` §14 |
| `contextra-types` | gibt `ProvenanceRecord` ab (rank Schritt 1) | `crates/contextra-types/PLAN.md` §14 |
| `contextra-bench` | rank Schritt 1 | `benchmarks/contextra-bench/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-135 |
