<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-graph`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-graph` (`crates/contextra-graph`) |
| Ring/Klasse | 0 / A |
| Disposition | zurückstellen nach 1.0 (`D-134`) |
| Stand | 08.12.2026, `HEAD ec076072c` |
| Reifegrad | groß, ohne Eval-Nachweis |
| Entscheidungen | D-134, D-58, D-73, D-33, D-64 |
| Befunde | `W-71`, `PA-40`, `Spez. P-03`, `AU-N06`, `AU-N07` |
| SPEC | §3.1, §8.7 |

## 2. Zweck und Abgrenzung

CSR-Graph und Personalized PageRank als optionales drittes Suchsignal. Nach 1.0 nur mit Eval-Gewinn wieder Default-Kandidat.

**Nicht Aufgabe dieses Crates:**

- Ersetzungen (`supersedes`) – Metadaten der Engine
- Community-Erkennung, Perkolation, PathRAG, Hyperkanten, Kaskaden (entfallen)

## 3. Ist-Stand

Zählung am HEAD (`rg --files -t rust`, `wc -l`, `rg -c 'pub fn'`): **92** Rust-Dateien, **22550** Zeilen gesamt, davon **16342** unter `src/`, **177** `pub fn`. 36 Testdateien, 3 Benches, Fuzz vorhanden.

**Module:** `csr/` (7 320 Zeilen, `graph_persist.rs`), `ppr`, `community/`, `percolation`, `path_rag`, `hyperedge.rs`, `cascade`, `erasure`

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| CSR + PPR | ✔ | ✔ | ✔ | ◐ | Hyperedge-Insert 515 µs/Kante |
| ohne Fremdmodule | ✔ | ✗ | ✗ | – | `community/`, `percolation`, `path_rag`, `hyperedge`, `cascade` (`W-71`) |
| ohne `bincode`, `arc-swap` | ✔ | ✗ | ✗ | – | `csr/graph_persist.rs`, `hyperedge.rs` |
| nicht in `default-members` | ✔ | ✗ | – | – | `Cargo.toml` |

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | `ports`, `types` (opt.) | unverändert | – |
| Nutzer | `engine` (Pflicht) | `engine` (Feature `graph`, aus) | `D-73` |

## 5. Zielarchitektur

Nach `F1.7`: `csr/`, `ppr.rs`, `erasure.rs`, `lib.rs`. Kein Persistenzformat in 1.0 (Feature aus). `bincode` durch eigenen Kodierer, `arc-swap` durch `parking_lot::RwLock<Arc<_>>`.

## 6. Datenformate und Persistenz

Kein Format in 1.0 (Feature aus). Bei Wiederaufnahme: eigenes Segment unter `store_format` mit Versionsbyte.

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| alle Fälle | nur relevant mit Feature `graph`; Fehler degradieren die Suche (`BestEffortDegrade`) | Engine-Tests mit Feature |

## 8. Invarianten und Garantiegrenzen

1. **I-GRA-1** `contextra-cli` im Release-Build enthält `contextra-graph` nicht (`cargo tree`).
2. **I-GRA-2** PPR ist deterministisch bei gleichem Seed.

## 9. Öffentliche API

CSR und PPR; Ziel ≤ 60 `pub fn` nach Rückbau (HEAD 177).

## 10. Umsetzungsschritte

Ein Schritt = ein PR. Der Test des Schritts wird zuerst geschrieben und ist rot aus dem genannten Grund; danach die einfachste korrekte Umsetzung. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. „Rückbau“ = Anteil gelöschter Zeilen.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `F1.7` | `community/`, `percolation`, `path_rag`, `hyperedge`, `cascade` entfernen; Feature `graph-connectivity-health` entfernen | `tests/arch` Entfernungsliste (rot) | Workspace baut mit/ohne `graph` | L | 100 % |
| 2 | `F1.5` | `bincode`, `arc-swap` ersetzen | `cargo tree -p contextra-graph` ohne beide (rot) | grün | M | 10 % |
| 3 | `V5` | aus `default-members`; Engine-Kante optional (Gegenstück `engine` Schritt 11) | `cargo tree -p contextra-cli -e normal | rg graph` leer (rot) | grün | S | 0 % |

## 11. Teststrategie

- Bestehende CSR/PPR-Tests bleiben.
- Build-Matrix mit/ohne Feature `graph` in `engine`.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| Build ohne `graph` | `cargo tree` | kein Treffer | rot bis `V5` |
| Wiederaufnahme | Eval Multi-Hop-Teilset + Profil (`PA-40`) | ≥ +0,02 nDCG@10 | nach 1.0 |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| Rückbau entfernt Code, der später gebraucht wird | Mehraufwand nach 1.0 | Git-Historie; Wiederaufnahme nur mit Eval |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-engine` | Engine-Kante optional (graph Schritt 3) | `crates/contextra-engine/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-134 |
