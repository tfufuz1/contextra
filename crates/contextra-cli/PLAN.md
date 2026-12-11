<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-cli`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-cli` (`crates/contextra-cli`) |
| Ring/Klasse | 4 / C |
| Disposition | ausbauen (`D-143`) |
| Stand | 11.12.2026, `HEAD 50a3ef406` (Übergabe: `UEBERGABE.md`) |
| Reifegrad | Grundgerüst (`gui`, `mcp`) |
| Entscheidungen | D-143, D-141, D-144, D-147 |
| Befunde | `BX-01`, `W-89` |
| SPEC | §9.4, §10.4 |

## 2. Zweck und Abgrenzung

Binary `contextra`: Unterbefehle für Menschen (CLI) und Agenten (`mcp`), Worker-Modus `ingest-worker`, Auflösung von Standardpfaden je OS.

**Nicht Aufgabe dieses Crates:**

- Komposition (macht `contextra`)
- GUI (nach 1.0)

## 3. Ist-Stand

Zählung am HEAD (`rg --files -t rust`, `wc -l`, `rg -c 'pub fn'`): **3** Rust-Dateien, **345** Zeilen gesamt, davon **345** unter `src/`, **2** `pub fn`. keine Testdateien im Crate; Abnahme über `tests/e2e`.

**Stand 11.12.2026 (`FA-01`):** `src/mcp.rs` nutzt die neue Fassade (`contextra::open`); `cargo build --release --locked -p contextra-cli` ist grün. Der Crate liegt weiter außerhalb von `default-members` (Grund: `FA-05` in `contextra-mcp`). Der Start-Abgleich gegen gebundene Fingerprints fehlt bis `FA-02`. Die Kante `cli → infer-http` besteht noch (Schritt 1).

**Module:** `src/lib.rs` (Zeilen 38–58: Befehle `gui`, `mcp`), `src/main.rs`

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| `mcp` | ✔ | ✔ | ◐ | – | `E2E-1`; baut wieder (`FA-01`), Fingerprint-Abgleich beim Start fehlt (`FA-02`) |
| `ingest`, `search --json`, `delete`, `doctor` | ✔ | ✗ | ✗ | – | `BX-01` |
| `ingest-worker` | ✔ | ✗ | ✗ | – | `F2.1` |
| ohne `gui`-Feature | ✔ | ✗ | – | – | `F1.9` |

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | `contextra`, `gui` (opt.), `infer-http`, `mcp`, `ports` | `contextra`, `mcp` | `D-141`, `D-144` |

**Externe Abhängigkeiten:** `dirs` (Standardpfade), keine Parser-Bibliothek (Handanalyse).

## 5. Zielarchitektur

Unterbefehle und WP: `mcp` (vorhanden) · `ingest <ordner>` · `search <frage> --json` · `delete <quelle>` · `doctor` (`F0.4`) · `ingest-worker` (`F2.1`) · `reembed` (`F2.2`) · `recall` (`F2.3`) · `erase` (`F1.2`) · `wal inspect|repair` (`F1.4`) · `eval` (`F2.5`) · `backup`, `restore` (`F4.2`). Globale Flags: `--data-dir <pfad>`; Provider über `CONTEXTRA_EMBEDDING_PROVIDER`, `CONTEXTRA_EMBEDDING_BASE_URL` (Vertrag `tests/e2e/README.md`). Exit-Codes aus `ErrorClass`: 0 ok, 2 `Input`, 3 `NotFound`, 4 `Conflict`, 5 `Overloaded`, 6 `Degraded`, 7 `Integrity`/`OutcomeUnknown`, 1 sonst.

## 6. Datenformate und Persistenz

JSON-Ausgabe von `search --json`: `{"results": [{"source", "text", "score", "metadata"}], "degraded": [..]}` (Vertrag `tests/e2e/README.md`).

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| Fehler aus der Bibliothek | Meldung auf stderr mit Klasse und nächstem Schritt, Exit-Code nach Tabelle | E2E |
| SIGKILL während `ingest` | Neustart setzt fort, kein halbes Dokument | `E2E-3` |
| Datenverzeichnis auf Netzlaufwerk | `UnsupportedFilesystem` | `doctor`-Test |

## 8. Invarianten und Garantiegrenzen

1. **I-CLI-1** Jeder Unterbefehl ist ein neuer Prozess ohne verborgenen Zustand außer dem Datenverzeichnis.
2. **I-CLI-2** Logs nur auf stderr, ohne Dokumentinhalt.

## 9. Öffentliche API

Binary-Vertrag (siehe Ziel). Bibliotheks-API nur `run(args) -> ExitCode`.

## 10. Umsetzungsschritte

Ein Schritt = ein PR. Der Test des Schritts wird zuerst geschrieben und ist rot aus dem genannten Grund; danach die einfachste korrekte Umsetzung. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. „Rückbau“ = Anteil gelöschter Zeilen.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `F0.2` | Provider über `ContextraBuilder` statt direkter `infer-http`-Nutzung | Arch-Gate `cli`-Kanten (rot) | `E2E-2` grün | S | 20 % |
| 2 | `F0.4` | `ingest`, `search --json`, `delete`, `doctor` | `E2E-0` (Text) (rot: `BX-01`) | grün auf Linux | M | 0 % |
| 3 | `F2.1` | `ingest-worker` (Gegenstück `ingest` Schritt 4) | Worker-Kill-Test (rot) | grün | S | 0 % |
| 4 | `F1.9` | Feature `gui`/`gui-demo` und Befehl `gui` entfernen (Gegenstück `gui` Schritt 1) | `cargo tree -p contextra-cli` ohne `eframe` (rot) | grün | S | 30 % |
| 5 | `F2.2`…`F4.2` | übrige Befehle in WP-Reihenfolge | je Befehl ein E2E- oder Integrationstest (rot) | SPEC §9.4 | M | 0 % |

## 11. Teststrategie

- Abnahme ausschließlich über `tests/e2e` gegen das Release-Binary (R-11).
- Unit-Tests der Argumentanalyse.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| `E2E-0`…`E2E-3` | `cargo test -p contextra-e2e --features acceptance` | grün | rot (`BX-01`; `E2E-1` zusätzlich `FA-03`, `E2E-2` zusätzlich `FA-04`); Binary baut seit `50a3ef406` |
| Release-Build | `cargo build --release --locked -p contextra-cli` | grün | grün (11.12.2026) |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| Handanalyse der Argumente wird unübersichtlich | Fehlbedienung | Tabelle aller Flags im Test; Wechsel zu einem Parser nur per Registereintrag |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra` | baut nur über `ContextraBuilder` (cli Schritt 1) | `crates/contextra/PLAN.md` §14 |
| `contextra-mcp` | Unterbefehl `mcp` mit `--allow-write`/`--allow-erase`; Fingerprint-Bytes `anbieter:modell:dim` über `with_embedding_fingerprint` | `crates/contextra-mcp/PLAN.md` §14 |
| `contextra-engine` (über `contextra`) | Start-Abgleich braucht Lesezugriff auf den gebundenen Fingerprint (`FA-02`) | `crates/contextra-engine/PLAN.md` Änderungsprotokoll |
| `contextra-ingest` | `ingest-worker` (cli Schritt 3) | `crates/contextra-ingest/PLAN.md` §14 |
| `contextra-gui` | Feature `gui` entfällt (cli Schritt 4) | `crates/contextra-gui/PLAN.md` §14 |
| `contextra-e2e` | Binary-Vertrag (cli Schritt 2) | `tests/e2e/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-143 |
| 11.12.2026 | `d30be6a5f` | `src/mcp.rs` auf neue Fassade (`contextra::open`, Fingerprint als Bytes) portiert; Start-Abgleich der Fingerprints entfällt bis `FA-02` | D-141, FA-01 |
