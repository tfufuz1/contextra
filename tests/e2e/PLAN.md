<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-e2e`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-e2e` (`tests/e2e`) |
| Ring/Klasse | T |
| Disposition | behalten (`D-147`) |
| Stand | 08.12.2026, `HEAD ec076072c` |
| Reifegrad | Tests vorhanden, rot bis `F0.4` |
| Entscheidungen | D-147, R-11 |
| Befunde | `BX-01` |
| SPEC | §10.4 |

## 2. Zweck und Abgrenzung

Produkt-Abnahme `E2E-0`…`E2E-3` gegen das Release-Binary ohne Testfeatures.

**Nicht Aufgabe dieses Crates:**

- Komponententests
- Tests mit Mock-Embedder als Abnahme

## 3. Ist-Stand

Zählung am HEAD (`rg --files -t rust`, `wc -l`, `rg -c 'pub fn'`): **2** Rust-Dateien, **647** Zeilen gesamt, davon **385** unter `src/`, **13** `pub fn`. `tests/e2e.rs`: `e2e_0_ingest_search_delete_restart`, `e2e_0_pdf_docx`, `e2e_1_mcp_delete_removes_all_chunks`, `e2e_2_degraded_then_backfill`, `e2e_3_kill_during_bulk_ingest`; Stub `FakeOllama` (`src/lib.rs:300`).

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| `E2E-0`…`E2E-3` als Tests | ✔ | ✔ | ✗ | – | rot (`BX-01`); Release-Binary baut wieder seit `50a3ef406` (`FA-01`), Lauf noch nicht ausgeführt |
| CI-Job | ✔ | ✗ | ✗ | – | `F0.5` |

### SPEC-HO (Einarbeitung 14.12.2026)

Original: `docs/research/spec-haertung-optimierung.md` (informativ, Rang 7).

| Paket | E | C | T | M |
| --- | --- | --- | --- | --- |
| A1 Abnahme (4) | ✔ | ✗ | ✗ | – |

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | – | – | startet das Binary als Prozess |

## 5. Zielarchitektur

Unverändert; Vertrag in `tests/e2e/README.md` (normativ über SPEC §10.4).

## 6. Datenformate und Persistenz

Fixtures unter `tests/e2e/fixtures/` (MD, PDF, DOCX).

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| Binary fehlt | Test bricht mit Hinweis auf `cargo build --release` ab | – |

## 8. Invarianten und Garantiegrenzen

1. **I-E2E-1** Kein Test nutzt Testfeatures des Binarys.
2. **I-E2E-2** Jeder Lauf nutzt ein frisches Verzeichnis.

## 9. Öffentliche API

Keine.

## 10. Umsetzungsschritte

### Vorrang: Rev. 14 (Produktspezifikation, 13.12.2026)

Diese Schritte gehen den übrigen Schritten in §10 vor (`D-168`, SPEC §11). Test zuerst. Status: alle offen.

- **Phase 1.** G-BUG: Tests zu `PS-F02`, `PS-F04`…`PS-F07` über die öffentliche API, vorher rot.
- **Phase 3.** `E2E-0`: TXT, MD, PDF, DOCX und unbekannter Typ, 50-seitige Datei (`PS-F09`); G-UX.
- **Phase 4.** G-DEL mit Canary und Neustart; G-INJ.
- **Phase 5.** G-DUR mit `kill -9` in CI auf drei Betriebssystemen.

Ein Schritt = ein PR. Der Test des Schritts wird zuerst geschrieben und ist rot aus dem genannten Grund; danach die einfachste korrekte Umsetzung. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. „Rückbau“ = Anteil gelöschter Zeilen.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `F0.4` | `E2E-0` (Text) grün (Gegenstück `cli` Schritt 2) | läuft rot (`BX-01`) | grün auf Linux | – | 0 % |
| 2 | `F0.5` | CI-Job `e2e` auf drei OS | Job fehlt | blockierend | S | 0 % |
| 3 | `F2.1` | `e2e_0_pdf_docx` grün | rot | grün | – | 0 % |
| 4 | SPEC-HO A1 | Abnahme gegen das Release-Binary: Löschen eines Kurztextes (`PIN 931`) meldet „nicht prüfbar“ oder eine echte Suche, nie ungeprüft „0 Fundstellen“. Nach `cli` Schritt 10 | `e2e_delete_short_text_is_not_silently_clean` (rot am HEAD) | `cargo test -p contextra-e2e --features acceptance --locked` | S | – |

## 11. Teststrategie

- Abnahmetests selbst; keine weiteren.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| `E2E-0`…`E2E-3` | `cargo test -p contextra-e2e --features acceptance --locked` | grün | rot; erwartete Ursachen: `E2E-0`/`E2E-3` fehlende Befehle `ingest`/`search`/`delete` (`BX-01`), `E2E-1` Ein-Chunk-Schreiben in mcp (`FA-03`), `E2E-2` `backfill_pending` mit Embedder nicht unterstützt (`FA-04`) |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| Zeitabhängige Kill-Tests flackern | Fehlalarme | Zeugenprotokoll (Eltern prüfen ≥ 1 ACK vor Kill, `K-020`) |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-cli` | prüft den Vertrag (e2e Schritt 1) | `crates/contextra-cli/PLAN.md` §14 |
| `contextra-infer-http` | `FakeOllama` für `E2E-2` | `crates/contextra-infer-http/PLAN.md` §14 |
| `contextra-mcp` | `E2E-1` braucht Chunking (`FA-03`), `E2E-2` braucht Nachholen mit Embedder (`FA-04`) | `crates/contextra-mcp/PLAN.md` §14 |
| `contextra-cli` | SPEC-HO A1: Schritt 4 nach `cli` 10 | `crates/contextra-cli/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-147 |
| 11.12.2026 | `50a3ef406` | Blocker „Binary baut nicht“ behoben (`cli` auf neue Fassade). Abnahme selbst noch nicht gelaufen; erwartete Rotursachen in §12 | FA-01 |
| 2026-12-13 | c66c4cdf1 | Abschnitt „Vorrang: Rev. 14“ in §10 ergänzt (`docs/PRODUKTSPEZIFIKATION.md`); nur Planänderung, kein Code. | `D-168` |
| 14.12.2026 | `707c2a3ab` | Einarbeitung SPEC-HO (nur Plan, kein Code): neuer Schritt 4, §3, §14. | – |
