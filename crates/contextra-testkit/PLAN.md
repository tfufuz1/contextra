<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-testkit`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-testkit` (`crates/contextra-testkit`) |
| Ring/Klasse | T |
| Disposition | behalten (`D-145`) |
| Stand | 08.12.2026, `HEAD ec076072c` |
| Reifegrad | stabil |
| Entscheidungen | D-145, D-127, D-102 |
| Befunde | `BX-09` |
| SPEC | §10.3 |

## 2. Zweck und Abgrenzung

Testwerkzeuge für alle Crates: `CrashVfs`, `FaultVfs`, Mocks (`Clock`, `Rng`, Provider), Referenzmodell, Erasure-Konformanz, Port-Vertragstests, Crash-Matrix als Tabelle, Positivkontroll-Fixtures für den Scanner.

**Nicht Aufgabe dieses Crates:**

- Produktionscode
- Benchmarks

## 3. Ist-Stand

Zählung am HEAD (`rg --files -t rust`, `wc -l`, `rg -c 'pub fn'`): **36** Rust-Dateien, **11128** Zeilen gesamt, davon **8285** unter `src/`, **109** `pub fn`. 8 Testdateien, 1 Bench.

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| `CrashVfs`/`FaultVfs` | ✔ | ✔ | ✔ | – | – |
| Referenzmodell | ✔ | ✔ | ◐ | – | – |
| Crash-Matrix als Tabelle | ✔ | ✗ | ✗ | – | `crash_matrix.rs` neu |
| Port-Vertragstests | ✔ | ✔ | ◐ | – | `contract/` aus `ports` übernommen (ports Schritt 2); Lauf gegen Store-Impl offen (Schritt 3) |
| Scanner-Positivkontrolle | ✔ | ✗ | ✗ | – | `D-102` |

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | `ports`, `types` | `ports`, `types` | – |
| Nutzer | alle als dev-dependency | unverändert | – |

## 5. Zielarchitektur

```
contextra-testkit/src/
  vfs/{crash,fault}.rs
  model/            Referenzmodell Dokumentoperationen
  crash_matrix.rs   pub const MATRIX: &[CrashCase { point, op, expect }]
  contract/         Port-Vertragstests (aus ports)
  erasure/          Konformanz + Kanarien-Fixtures mit echter Positivkontrolle
```

## 6. Datenformate und Persistenz

Fixtures (Golden-Dateien) unter `tests/fixtures/`; Format = `store_format` 6.

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| Injektion EIO/ENOSPC/Kill | deterministisch je Absturzpunkt | Matrixzeilen |

## 8. Invarianten und Garantiegrenzen

1. **I-TK-1** Kein Feature von `testkit` im Release-Baum von `contextra`.
2. **I-TK-2** Jede Zeile der Crash-Matrix hat genau einen Test in einem Crate.

## 9. Öffentliche API

Testwerkzeuge; keine Stabilitätszusage.

## 10. Umsetzungsschritte

Ein Schritt = ein PR. Der Test des Schritts wird zuerst geschrieben und ist rot aus dem genannten Grund; danach die einfachste korrekte Umsetzung. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. „Rückbau“ = Anteil gelöschter Zeilen.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `V0` | `crash_matrix.rs` aus SPEC §10.3 | Meta-Test: jede Zeile hat einen Test (rot: Tabelle fehlt) | Matrix vollständig | M | 0 % |
| 2 | `V0` | Kanarien-Fixtures mit Positivkontrolle für `T-SCAN-1` (Gegenstück `store` Schritt 7) | Scanner findet Kanarie in Fixture (rot) | grün | S | 0 % |
| 3 | `F1.3` | Port-Vertragstests aus `ports` übernehmen (Gegenstück `ports` Schritt 2) | Vertragstests laufen gegen Store-Impl (rot: fehlen) | grün | M | 50 % (Module übernommen in `19d03dde0`; Lauf gegen Store-Impl offen) |

## 11. Teststrategie

- Selbsttests der Mocks.
- Meta-Test der Crash-Matrix.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| Test-Features nicht im Release | CI | 0 | ✔ |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| Matrix und SPEC laufen auseinander | Lücken | `docs_consistency.py` vergleicht Anzahl Zeilen (nach `V0`) |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-store` | Matrix und Kanarien (testkit Schritt 1–2) | `crates/contextra-store/PLAN.md` §14 |
| `contextra-ports` | übernimmt Vertragstests (testkit Schritt 3) | `crates/contextra-ports/PLAN.md` §14 |
| `contextra-graph` | Konformanz `GraphIndex` ohne `CommunityResolver` (✔ graph `G2`), ✔ `in_memory_graph` synchron, Konformanzsuite synchron mit Mutant-Selbsttest (graph `G4`); Fall `source_scope` mit Mutante `ScopeBlindGraphIndex`, Double filtert nach Herkunft (graph `G5`) | `crates/contextra-graph/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-145 |
| 09.12.2026 | `plan/store-s1` | Gegenstück `store` Schritt 1 (`V0`): `T-13`/`T-SCAN-1` Rot-Tests und `MFW5`-Golden-Fixtures in `contextra-store` verankert | D-145, D-102 |
| 09.12.2026 | `plan/crypto-s6` | `CrashVfs`/`FaultVfs`: `write_atomic_private` leitet auf `write_atomic` (Rechte nicht simuliert) | D-123 |
| 10.12.2026 | `HEAD` | Gegenstück graph `G5`: Konformanzfall `source_scope` (Rot-Probe durch Mutante), `in_memory_graph` liest über `SourceScope` | D-150 |
| 10.12.2026 | `HEAD` | Gegenstück ports Schritt 2: `contract::{conformance, seal}` übernommen; `mint_witness_for_tests` prägt über `LayerScanner::scan` statt Port-Feature `testkit` und liefert `Result` | D-127 |
| 11.12.2026 | `19d03dde0` | Schritt 3 zur Hälfte: Module liegen in `contract/`; offen ist nur der Lauf von `conformance::run_*_suite` gegen die Store-Implementierung (braucht dev-Kante zu `contextra-store`, Lockfile beachten) | D-127 |
