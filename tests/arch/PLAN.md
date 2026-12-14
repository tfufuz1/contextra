<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-arch-tests`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-arch-tests` (`tests/arch`) |
| Ring/Klasse | T |
| Disposition | behalten und erweitern (`D-146`) |
| Stand | 08.12.2026, `HEAD ec076072c` |
| Reifegrad | stabil, 8 Gates |
| Entscheidungen | D-146, D-93, D-94, D-109, D-110, D-118, D-141 |
| Befunde | `W-41` |
| SPEC | §4, §10.1 |

## 2. Zweck und Abgrenzung

Statische Architektur-Gates als Rust-Tests: Ringe, Unsafe-Inseln, Kanten, `D-93`-Ausnahmen, `D-94`, Umgebungszugriffe, Entfernungsliste.

**Nicht Aufgabe dieses Crates:**

- Laufzeitverhalten
- Dokumentkonsistenz (macht `tools/docs_consistency.py`)

## 3. Ist-Stand

Zählung am HEAD (`rg --files -t rust`, `wc -l`, `rg -c 'pub fn'`): **2** Rust-Dateien, **1287** Zeilen gesamt, davon **1144** unter `src/`, **13** `pub fn`. Tests: `ring_regeln_gelten`, `unsafe_nur_in_inseln`, `capabilities_kanten_gelten`, `d93_expect_kategorien_gelten`, `d94_from_wire_allowlist_gilt`, `v0_red_d94_kein_u64_max_in_seq_pfad`, `st15_store_umgebung_nur_injiziert`, `wp1_abgeschlossene_entfernungen_bleiben_absent` (`tests/arch.rs`).

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| 8 Gates | ✔ | ✔ | ✔ | – | `tests/arch/tests/arch.rs` |
| `capabilities`-Eintrag | ✔ | ✗ | – | – | `W-41` |
| Gates `D-109`, `D-110`, `D-118`, `D-141`, Netz in `mcp` | ✔ | ✗ | ✗ | – | neu |

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | – | – | liest Quelltext und Manifeste |

## 5. Zielarchitektur

Ein Test je Gate in `tests/arch.rs`, Logik in `src/lib.rs`. Ausnahmelisten nur sinkend, mit Datum.

## 6. Datenformate und Persistenz

Keine.

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| Gate verletzt | Test rot mit Fundstelle | Rot-Probe je Gate |

## 8. Invarianten und Garantiegrenzen

1. **I-ARC-1** Jedes Gate hat eine dokumentierte Rot-Probe (R-12).
2. **I-ARC-2** Ausnahmelisten wachsen nicht.

## 9. Öffentliche API

Keine.

## 10. Umsetzungsschritte

### Vorrang: Rev. 14 (Produktspezifikation, 13.12.2026)

Diese Schritte gehen den übrigen Schritten in §10 vor (`D-168`, SPEC §11). Test zuerst. Status siehe je Punkt.

- **Phase 2.** Kante `engine` → `text` erwarten; Gate: kein zweiter Tokenizer in `engine`. **Erledigt 13.12.2026.**
- **Phase 3.** Fassade: ≤ 20 `pub fn`, kein öffentliches `engine()`.
- **Phase 5.** `u64::MAX`-Gate AST-basiert (`syn`) mit Allowlist; `#[ignore]`-Gate mit Befundnummer, Grund, Ablaufdatum (`D-169`). Jedes Gate einmal rot laufen lassen.

Ein Schritt = ein PR. Der Test des Schritts wird zuerst geschrieben und ist rot aus dem genannten Grund; danach die einfachste korrekte Umsetzung. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. „Rückbau“ = Anteil gelöschter Zeilen.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `F0.5` | `capabilities.toml`-Eintrag (Register Teil 9) | `capabilities_kanten_gelten` kennt `tests/arch` (rot) | grün | S | 0 % |
| 2 | `F0.5` | Gate „kein `sync_all` außerhalb `sys`“ (Gegenstück `sys` Schritt 1) | Rot-Probe mit `checkpoint` | Ausnahmeliste dokumentiert | S | 0 % |
| 3 | `V3E` | Gate `TxBuffer`-Nutzer außerhalb `store` (Gegenstück `engine` Schritt 3) | Rot-Probe | 0 nach `V3E` | S | 0 % |
| 4 | `F0.2` | ✔ Gate Fassadenkanten und `pub fn` ≤ 20 (`tests/fassade.rs`, Gegenstück `contextra` Schritt 1) | rot: `contextra-cli → contextra-infer-http`; Selbsttest `fassaden_gate_erkennt_verstoesse` | grün mit Selbsttest | S | 0 % |
| 5 | `F1.3` | Gate `class()` ohne Wildcard (Gegenstück `types` Schritt 1); Netz-Typen in `mcp` | Rot-Probe | grün | S | 0 % |
| 6 | `F1.1` | ✔ Gate „nur eine `clippy.toml`“ (`tests/clippy_konfig.rs`, Gegenstück graph `G0`, `GX-1`) | Rot-Probe: leere `crates/contextra-graph/clippy.toml` (danach wieder gelöscht) | grün mit Selbsttest | S | 0 % |
| 7 | `F1.7` | ✔ Gate „entfallene Graph-Symbole draußen“ (`tests/graph_entfernung.rs`, Gegenstück graph `G1`) | Rot-Probe: `HyperEdge` in `engine/src/lib.rs` | grün mit Selbsttest | S | 0 % |
| 9 | `F1.7` | ✔ Gates `g4_graph_nicht_in_default_members`, `g4_graph_index_synchron` (`I-GRA-4`), Sperrklinke `pub fn` ≤ 60, Ausnahme `graph → tokio` entfernt (graph `G4`) | Rot-Probe vor dem Umbau (Graph in `default-members`, `async` im Trait) | grün mit Selbsttest | S | 0 % |
| 10 | `F3.7` | ✔ Gate `g5_graph_sichtbarkeit_ohne_txid` (`I-GRA-5`, graph `G5`) | Rot-Probe: `TxId` in `csr/visibility.rs` | grün mit Selbsttest | S | 0 % |
| 8 | `F1.7` | ✔ Gates `g2_entfallene_graph_module_fehlen`, `g2_graph_pub_fn_sperrklinke` (graph `G2`) | rot vor dem Rückbau; Rot-Probe `pub fn` in `arc_slice.rs` | grün | S | 0 % |

## 11. Teststrategie

- Jedes Gate mit Rot-Probe im PR-Bericht.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| `cargo test -p contextra-arch-tests --locked` | CI drei OS | grün | ✔ |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| Textsuche erzeugt Fehlalarme | Lärm | Gates auf Token-Ebene (`is_ident_byte`) wie bisher |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-engine` | Gate `TxBuffer` (arch Schritt 3) | `crates/contextra-engine/PLAN.md` §14 |
| `contextra` | Gate Fassade (arch Schritt 4) | `crates/contextra/PLAN.md` §14 |
| `contextra-sys` | Gate `sync_all` (arch Schritt 2) | `crates/contextra-sys/PLAN.md` §14 |
| `contextra-ports` | Gates `wp1_abgeschlossene_entfernungen_bleiben_absent` (LLM-Ports), `f15_ports_ohne_config_fingerprint`; offen: Index-Traits synchron (ports Schritt 6), `StorageEngine` ohne Schreibmethoden (Schritt 7) | `crates/contextra-ports/PLAN.md` §14 |
| `contextra-types` | Gate `class()` (arch Schritt 5); Codec-Regel „keine neue `*Reader`/`*Cursor`-Struktur über Bytes außerhalb `types`“ erst nach Umstellung der Leser in `store` (Schritt 10) und `graph` (Schritt 2), sonst rot; Gate braucht Rot-Probe (R-12), Schrittnummer bei Aufnahme vergeben | `crates/contextra-types/PLAN.md` §14 |
| `contextra-simd` | Kantenprüfung `may_depend_on = []` (simd Schritt 4, erledigt); SAFETY-Gate (simd Schritt 5) | `crates/contextra-simd/PLAN.md` §14 |
| `contextra-crypto` | R-2-Typliste | `crates/contextra-crypto/PLAN.md` §14 |
| `contextra-graph` | Gates `clippy.toml` (graph `G0`), Entfernung (`G1`, `G2`), `default-members` und `I-GRA-4` (`G4`), `I-GRA-5` (`G5`) | `crates/contextra-graph/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-146 |
| 09.12.2026 | `3a055b970` | Schritt 2: Gate `d109_kein_sync_all_ausserhalb_sys` mit Rot-Probe (Unit-Test) und `SYNC_AUSNAHMEN` | D-109 |
| 09.12.2026 | `3a055b970` | Gegenstück crypto Schritt 2: R-2-Typliste `SCHLUESSELTYPEN` mit Gate und Selbsttest | D-131 |
| 10.12.2026 | `2a8ed41d6` | Schritt 6: Gate `g0_nur_eine_clippy_konfiguration` mit Selbsttest (graph `G0`) | D-93 |
| 11.12.2026 | `234c11d04` | Gegenstück engine Schritt 7: Ratsche `ENGINE_TEST_PORTIERUNG` (`tests/engine_test_portierung.rs`) mit Rot-Probe; jede Engine-Testdatei ist Ziel, Modul von `integration` oder gelistet; Liste nur sinkend | RF-6 |
| 10.12.2026 | `HEAD` | Schritt 9: Gates graph `G4` | D-134 |
| 10.12.2026 | `HEAD` | Schritt 7: Gate `g1_entfallene_graph_symbole_bleiben_draussen` (graph `G1`) | D-134 |
| 10.12.2026 | `HEAD` | Schritt 8: G2-Gates; Pfadfilter relativ zum Crate (Rot-Probe deckte Fehler auf) | D-134 |
| 10.12.2026 | `HEAD` | Schritt 10: Gate graph `G5` (`I-GRA-5`); Rot-Probe zeigte zunächst einen Fehler im Gate (Wurzelpfad enthält `tests/`), korrigiert | D-150 |
| 11.12.2026 | `9bc4ebacf` | Schritt 4: Gate Fassade (`tests/fassade.rs`, I-FAS-1, I-FAS-2); rot mit `contextra-cli → contextra-infer-http`, Selbsttest | D-141 |
| 11.12.2026 | `HEAD` | Ratsche `ENGINE_TEST_PORTIERUNG` 39 → 30 (Klassen C und T der Engine portiert) | P0.2 |
| 2026-12-13 | c66c4cdf1 | Abschnitt „Vorrang: Rev. 14“ in §10 ergänzt (`docs/PRODUKTSPEZIFIKATION.md`); nur Planänderung, kein Code. | `D-168` |
| 13.12.2026 | `HEAD` | Gate `engine_hat_keinen_zweiten_tokenizer` (Rot-Probe mit Hilfsdatei) | D-156 |
| 14.12.2026 | `e47b91c19` | Gegenstück simd Schritt 4: Kante `contextra-simd` → `contextra-types` entfällt, `capabilities_kanten_gelten` prüft `[]` | D-130 |
| 14.12.2026 | `683d038c1` | Gegenstück simd Schritt 5: Gate `tests/safety_kommentare.rs` über alle `UNSAFE_ISLANDS`, mit Selbsttests | R-2 |
