<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-bench`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-bench` (`benchmarks/contextra-bench`) |
| Ring/Klasse | T |
| Disposition | behalten (`D-148`) |
| Stand | 08.12.2026, `HEAD ec076072c` |
| Reifegrad | umfangreich; Messläufe nie vollständig grün (`BX-02`) |
| Entscheidungen | D-148, D-38, D-87, D-121 |
| Befunde | `W-41`, `BX-02`, `PA-37`, `PA-38`, `PA-39` |
| SPEC | §10.2, §10.5, §10.6 |

## 2. Zweck und Abgrenzung

Mikro-, Vergleichs- (`redb`) und End-to-End-Benchmarks sowie die Experimente `E-*` aus SPEC §10.6.

**Nicht Aufgabe dieses Crates:**

- Schwellen festlegen (stehen in SPEC §10.2)
- CI-Gates auf geteilten Runnern für absolute Zeiten

## 3. Ist-Stand

Zählung am HEAD (`rg --files -t rust`, `wc -l`, `rg -c 'pub fn'`): **14** Rust-Dateien, **4645** Zeilen gesamt, davon **3680** unter `src/`, **29** `pub fn`. Laufsteuerung `benchmarks/budget.toml` (nur Zeit- und Speichergrenzen je Lauf).

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| Benches §10.2 | ✔ | ◐ | ◐ | ◐ | `evidence/` |
| Experimente `E-*` | ✔ | ✗ | ✗ | ✗ | neu |
| ohne `rank`-Kante | ✔ | ✗ | – | – | `V1` |

### SPEC-HO (Einarbeitung 14.12.2026)

Original: `docs/research/spec-haertung-optimierung.md` (informativ, Rang 7).

| Paket | E | C | T | M |
| --- | --- | --- | --- | --- |
| B Baselines (6, 7) | ✔ | ✗ | ✗ | – |

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | `engine`, `ports`, `rank`, `store`, `text`, `types`, `vector` | ohne `rank` | `D-135` |

**Externe Abhängigkeiten:** `criterion`, `redb` (Vergleich).

## 5. Zielarchitektur

Ein Bench-Ziel je Zeile in SPEC §10.2 und je Experiment in §10.6; Ausgabe nach `evidence/<datum>-<head>/`. Messregeln `D-38` (Swap 0, Thermik < 85 °C, CV < 15 %, kein Einzellauf), sonst `INVALID`.

## 6. Datenformate und Persistenz

Ergebnisdateien `summary.md` und JSON unter `evidence/`.

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| Messregel verletzt | `INVALID` ⇒ `FAIL` | `bench_inventory_gate.py --self-test` |
| tmpfs als Tempdir | `INVALID` (`PA-37`) | Schritt 2 |

## 8. Invarianten und Garantiegrenzen

1. **I-BEN-1** Absolute Gates nur auf R1.
2. **I-BEN-2** Gates werden nur verschärft.

## 9. Öffentliche API

Keine.

## 10. Umsetzungsschritte

### Vorrang: Rev. 14 (Produktspezifikation, 13.12.2026)

Diese Schritte gehen den übrigen Schritten in §10 vor (`D-168`, SPEC §11). Test zuerst. Status: alle offen.

- **Phase 5.** `D-170`: Realkorpus mit ≥ 50 handgeprüften Abfragen, Python-BM25-Referenz, Messung bei 20.000 und 100.000 Chunks, reproduzierbare Skripte (G-RET, G-MEM).
- **Phase 5.** `PS-F16`: Latenz nach Abschnitts-Chunks neu messen.
- **Phase 6.** Hybrid-Messlauf (PS §6.6), falls ein lokales Modell vorhanden ist.

Ein Schritt = ein PR. Der Test des Schritts wird zuerst geschrieben und ist rot aus dem genannten Grund; danach die einfachste korrekte Umsetzung. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. „Rückbau“ = Anteil gelöschter Zeilen.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `V1` | `rank`-Kante entfernen (Gegenstück `rank` Schritt 1) | `cargo tree -p contextra-bench` ohne `rank` (rot) | grün | S | 0 % |
| 2 | `F4.1` | Tempdir-Prüfung (`PA-37`) | Bench auf tmpfs ⇒ `INVALID` (rot) | grün | S | 0 % |
| 3 | `F2.5` | Experimente `E-F1`, `E-P1`, `E-P2`, `E-A1` (Gegenstück `engine` Schritt 12) | `INVALID` ohne Goldset (rot) | Ergebnisse im Register | M | 0 % |
| 4 | `F3.4` | Experimente `E-V1`…`E-V3`, ABBA-Soft-Delete (`PA-38`) | `INVALID` ohne echte Fixture (rot) | Werte in §10.6 ersetzt | M | 0 % |
| 5 | `F3.5` | Experiment `E-T1` | s. o. | Werte im Register | S | 0 % |
| 6 | SPEC-HO B1 | Baseline messen: BM25 (100 000 Chunks, 3 Terme, k = 50; auch kleine Ausschlussmenge) | Bench fehlt | `cargo bench -p contextra-bench` läuft, Ergebnis in `evidence/`; keine Zielzahl vorab | S | – |
| 7 | SPEC-HO B2/B3 | Baseline messen: HNSW Recall@10 und Latenz bei `ef` 800 (strukturierte und gleichverteilte Vektoren), gefiltert bei 10/50/100 %, `f32` gegen SQ8 | Bench fehlt | Ergebnis in `evidence/`; Schwellen der bestehenden Gates unverändert | M | – |

## 11. Teststrategie

- `tools/bench_inventory_gate.py --self-test`.
- Rot-Probe je neuer Schwelle.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| Vollständiger Lauf | R1 | 0 FAIL, 0 INVALID | nie erreicht (`BX-02`) |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| R1 nicht verfügbar | keine Messwerte | Werte bleiben Ziele; Freigabe nur mit Nutzerbestätigung |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-engine` | Experimente laufen hier (bench Schritt 3) | `crates/contextra-engine/PLAN.md` §14 |
| `contextra-vector` | bench Schritt 4 | `crates/contextra-vector/PLAN.md` §14 |
| `contextra-text` | bench Schritt 5 | `crates/contextra-text/PLAN.md` §14 |
| `contextra-rank` | Kante entfällt (bench Schritt 1) | `crates/contextra-rank/PLAN.md` §14 |
| `contextra-text`, `contextra-vector` | SPEC-HO B: Schritt 6 vor `text` S4b, Schritt 7 vor VEC-WP-60…62 | jeweilige `PLAN.md` §14 |
| `contextra-engine` | SPEC-HO: Schritt 6 vor `engine` 30; Schritt 6/7 prüfen `DocumentWrite`-Aufrufe bei `contextra` 5 | `crates/contextra-engine/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-148 |
| 2026-12-13 | c66c4cdf1 | Abschnitt „Vorrang: Rev. 14“ in §10 ergänzt (`docs/PRODUKTSPEZIFIKATION.md`); nur Planänderung, kein Code. | `D-168` |
| 14.12.2026 | `707c2a3ab` | Einarbeitung SPEC-HO (nur Plan, kein Code): neue Schritte 6, 7, §3, §14. | – |
