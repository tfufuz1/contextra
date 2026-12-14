<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-cli`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-cli` (`crates/contextra-cli`) |
| Ring/Klasse | 4 / C |
| Disposition | ausbauen (`D-143`) |
| Stand | 14.12.2026, `HEAD 55fa03c27a` (Übergabe: `UEBERGABE.md` veraltet) |
| Messbasis | Rust 1.89.0 (`rust-toolchain.toml`, `--locked`): `cargo fmt --all -- --check` grün; `contextra-cli` aktuell nicht baubar wegen Vorbefunden in `contextra` (`erase.rs`: `marks`/`scan`) und `contextra-engine` (`apply/mod.rs:223`). Nicht ausgeführt: E2E-Abnahme, Windows/macOS. |
| Reifegrad | `mcp`, `ingest`, `search`, `delete` (nur physisch, ohne Bestätigung), `verify-erased` im Code; es fehlen `doctor`, `delete --soft`, `--yes`/Bestätigung, `purge`, `mcp`-`close()` (CL-8), Strukturumbau `args.rs`/`commands/` |
| Entscheidungen | D-143, D-141, D-144, D-147, D-48, D-110 |
| Befunde | `BX-01`, `FA-02`, `FA-04`, CL-1…CL-9 |
| SPEC | §9.4, §10.4 |

## 2. Zweck und Abgrenzung

Binary `contextra`: Argumente und Umgebung lesen, die Fassade oder den MCP-Server aufrufen, Ergebnis ausgeben, Exit-Code setzen. Dazu der Worker-Modus `ingest-worker` und Standardpfade je OS.

**Nicht Aufgabe dieses Crates:**

- Komposition von Store, Engine, Provider (Fassade, `D-141`)
- Verzeichnislauf, Chunking, Fortschrittsdaten, Fingerprint-Aufbau (Fassade, `ingest`, `infer-http`)
- GUI (nach 1.0)

## 3. Ist-Stand

7 Rust-Dateien (`main.rs`, `lib.rs`, `config.rs`, `error.rs`, `commands.rs`, `output.rs`, `mcp.rs`, 1 612 Zeilen) und 1 Integrationstest (`tests/verify_erased.rs`, 130 Zeilen); insgesamt 1 742 Zeilen, 19 Unit-Tests und 1 Integrationstest.

**Fähigkeiten** (`D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| `mcp` | ✔ | ◐ | ✗ | – | ohne `close()` nach EOF (CL-8); ohne `serve`/`ServerOptions` (Schritt 9) |
| `ingest`, `search --json`, `verify-erased` | ✔ | ◐ | ◐ | – | `ingest`/`search`/`verify-erased` vorhanden; `search --json` ohne Golden-Test/`metadata`/`section_path` (CL-19) |
| `delete`, `purge` (`D-158`) | ✔ | ◐ | ◐ | – | `delete` nur physisch ohne `--yes`/Bestätigung; `--soft` und `purge` fehlen |
| `doctor` | ✔ | ✗ | ✗ | – | Fassadenmethode fehlt (`CL-18`) |
| `ingest-worker` und spätere Befehle | ✔ | ✗ | ✗ | – | §5 |
| Exit-Codes aus `ErrorClass` | ✔ | ✔ | ◐ | – | `error.rs` Unit-Test grün; Prozess-Tests fehlen |
| `vars_os`, `--help`, `--version` (CL-4, CL-5) | ✔ | ✔ | ◐ | – | im Code (`main.rs`, `lib.rs`); Prozess-Tests fehlen |
| ohne `gui`-Feature / `gui`-Befehl (CL-6) | ✔ | ✔ | ◐ | – | entfernt; nur Parser-Assert im MCP-Test |
| `default-members` (CL-9) | ✔ | ✔ | – | – | `mcp` und `cli` in Wurzel-`Cargo.toml` entdoppelt |

**Befunde** (Sev: P1 Datenverlust/Ausfall, P2 falsches Verhalten, P3 Wartbarkeit):

| ID | Sev | Befund | Beleg |
| --- | --- | --- | --- |
| CL-1 | P1 | Wird eine Collection ohne Embedder angelegt (auch weil er beim Start nur kurz fehlte), ist sie an Dimension 0 gebunden. Jedes spätere Schreiben mit Embedder scheitert: „Vektordimension 4 != erwartete Dimension 0“. Kein Befehl repariert das. | Probe; `mcp/src/store_access.rs` `open_or_create_collection`, `NoEmbedder::embedding_dim` |
| CL-2 | P2 | Ein Konfigurationsfehler wird zum stillen degradierten Start: Eine entfernte `--embed-url` wird von der Egress-Regel abgewiesen, der Server startet trotzdem (nur `warn!`). Eine Freigabe lässt sich über die CLI nicht erteilen. | `mcp.rs` `serve`; Probe |
| CL-3 | P2 | `with_config`-Client und Fingerprint `anbieter:modell:dim` werden selbst gebaut, an der Fabrik vorbei (`IH-6`). Ohne Start-Abgleich (`FA-02`) können Vektoren eines anderen Modells gleicher Dimension in eine Collection gelangen. | `mcp.rs` `connect`, `UEBERGABE.md` |
| CL-4 | P2 | Eine nicht-UTF-8-Umgebungsvariable beendet `contextra mcp` mit Panik (Exit 101). | `main.rs` `std::env::vars()`; Probe |
| CL-5 | P3 | `--help` und `--version` liefern Exit 2; es gibt keine Version. | `lib.rs` `parse`; Probe |
| CL-6 | P3 | `gui`-Befehl, `GuiArgs` und der einzige Parser-Test betreffen die zurückgestellte GUI. | `lib.rs`, `main.rs` |
| CL-7 | P2 | `--data-dir` ist standardmäßig relativ (`contextra_data`). MCP-Clients starten mit beliebigem Arbeitsverzeichnis; Daten landen verstreut oder „verschwinden“. | `lib.rs` |
| CL-8 | P2 | Nach EOF wird die Datenbank nicht ausdrücklich geschlossen; der Nachhol-Task wird nicht abgewartet. | `mcp.rs` `serve` |
| CL-9 | P3 | Das Paket liegt außerhalb von `default-members`; der Grund (`FA-05`) trat am Stand `5f49e9d` nicht mehr auf (163 MCP-Tests grün). | Wurzel-`Cargo.toml` |

### SPEC-HO (Einarbeitung 14.12.2026)

Original: `docs/research/spec-haertung-optimierung.md` (informativ, Rang 7).

| Paket | E | C | T | M |
| --- | --- | --- | --- | --- |
| A1a Ausgabe (10) | ✔ | ✗ | ✗ | – |

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | `contextra`, `mcp` | `contextra`, `mcp` | `D-141`, Register Teil 9 |
| Nutzer | Endnutzer, MCP-Clients, `tests/e2e` (als Prozess) | – | – |

**Extern:** `tokio`, `tracing`, `tracing-subscriber`. Neu höchstens eine Funktion für Standardpfade: selbst aus `XDG_DATA_HOME`/`HOME`/`APPDATA` lesen, keine Crate `dirs`. Kein Argumentparser (`D-143`).

## 5. Zielarchitektur

```
src/
  main.rs      Runtime, Logging, Exit-Code
  args.rs      Tabelle Befehl -> Flags; ein Parser
  config.rs    Argumente + Umgebung -> Settings (einziger Env-Leser)
  commands/    mcp.rs, ingest.rs, search.rs, delete.rs, doctor.rs, …
  output.rs    JSON und Text; Fehler -> stderr + Exit-Code
```

Befehle in WP-Reihenfolge: `mcp` · `ingest <ordner>` · `search <frage> --json` · `delete <quelle>` · `doctor` (`F0.4`) · `ingest-worker` (`F2.1`) · `reembed` (`F2.2`) · `recall` (`F2.3`) · `erase` (`F1.2`) · `wal inspect|repair` (`F1.4`) · `eval` (`F2.5`) · `backup`, `restore` (`F4.2`).

Regeln:

1. Jeder Befehl ist `Settings -> Fassade öffnen -> eine Operation -> close() -> Ausgabe`.
2. **Degradiert nur bei Nichterreichbarkeit.** Falsche Konfiguration (Egress, unbekanntes Modell, Dimension) ist ein Startfehler.
3. **Datenverzeichnis:** `--data-dir`, sonst `CONTEXTRA_DATA_DIR`, sonst Standardpfad des OS. Liegt im Arbeitsverzeichnis ein altes `contextra_data`, nennt die CLI es und bricht ab, statt still zu wechseln.
4. stdout trägt nur Ergebnisse (bei `mcp` nur Protokoll).

## 6. Datenformate und Persistenz

Keine eigenen Dateien. Zwei Verträge:

- `search --json`: `{"results": [{"source", "text", "score", "metadata"}], "degraded": [..]}` (`tests/e2e/README.md`).
- `source` ist der relative Pfad zum eingelesenen Ordner mit `/` als Trenner; `delete <quelle>` nimmt genau diese Zeichenkette. Dateinamen ohne gültiges UTF-8 landen in der Fehlerliste.

Collections ohne Embedder (CL-1) brauchen eine Festlegung in Fassade und Engine: Dimension erst beim ersten Vektor binden. Das berührt das Katalogformat und braucht eine Rückfrage.

## 7. Fehlerverhalten

| Fall | Verhalten | Test |
| --- | --- | --- |
| Bibliotheksfehler | stderr: Klasse, Ursache, nächster Schritt; Exit nach `ErrorClass`: 2 `Input`, 3 `NotFound`, 4 `Conflict`, 5 `Overloaded`, 6 `Degraded`, 7 `Integrity`/`OutcomeUnknown`, sonst 1 | `exit_code_per_class` |
| Embedder nicht erreichbar | degradiert, Meldung auf stderr | `E2E-2` |
| Embedder falsch konfiguriert | Exit 2 | `remote_url_is_startup_error` |
| Einzelne Datei scheitert beim `ingest` | Fehlerliste, Lauf geht weiter, Exit 1 am Ende | `ingest_continues_after_bad_file` |
| SIGKILL während `ingest` | Neustart setzt fort, kein halbes Dokument | `E2E-3` |
| Zweiter Prozess auf demselben Verzeichnis | Fehler „bereits in Benutzung“ | vorhanden im Verhalten, Test ergänzen |
| Nicht-UTF-8-Umgebung oder -Argument | ignorieren bzw. Exit 2, nie Panik | `non_utf8_env_does_not_panic` |

## 8. Invarianten und Garantiegrenzen

1. **I-CLI-1** Kein verborgener Zustand außer dem Datenverzeichnis.
2. **I-CLI-2** Logs nur auf stderr, ohne Dokumentinhalt, Passphrase oder API-Schlüssel.
3. **I-CLI-3** Exit 0 heißt: Die Operation ist dauerhaft und vollständig.
4. **I-CLI-4** Geheimnisse kommen nie über Argumente (Prozessliste), nur über Umgebung oder Eingabeaufforderung.

**Garantiegrenzen:** `delete` ist ein Retire, kein physisches Löschen. Nur ein Prozess je Datenverzeichnis: Während `contextra mcp` läuft, scheitern andere Befehle auf denselben Daten.

SPEC-HO: I-CLI-3 ist berührt (Exit 0 nur bei vollständiger Operation); Wächter Schritt 10.

## 9. Öffentliche API

Der Binary-Vertrag aus §5 und §6. Die Bibliothek `contextra_cli` bietet nur `run(args, env) -> ExitCode`; alles andere ist `pub(crate)`.

## 10. Umsetzungsschritte

### Vorrang: Rev. 14 (Produktspezifikation, 13.12.2026)

Diese Schritte gehen den übrigen Schritten in §10 vor (`D-168`, SPEC §11). Test zuerst. Offen ist, was nicht als erledigt markiert ist.

- **Phase 0.** `D-166` (erledigt 2026-12-13, Arbeitskopie): `default-members`, `git rm --cached` für `target-vec`/`target-loom-vec`, `.gitignore` `target*`; README-Lizenzsatz (`D-167`). Historie nicht umschreiben ohne Freigabe. **Erledigt 13.12.2026.**
- **Phase 0.** Feature `gui` entfernen (`D-165`). **Erledigt 13.12.2026.**
- **Phase 3.** `ingest`, `search` mit Quelle, `doctor`; Vertrag PS §7.1, Exit-Codes nach `ErrorClass`.
- **Phase 4.** `D-158`: `delete` physisch mit Bestätigung oder `--yes`, `--soft`, `purge`, Ausgabe des Nachweises; Grenze aus PS §6.4 in `--help`.

Ein Schritt = ein Commit, Test zuerst. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. Tests starten das gebaute Binary.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe |
| --- | --- | --- | --- | --- | --- |
| 6 ✔ | `F0.2` | CL-4, CL-5: `vars_os`, `--help`, `--version` | `non_utf8_env_does_not_panic` (rot: Exit 101) | Code umgesetzt (`main.rs`, `lib.rs`); Prozess-Test offen (Schritt 1) | S |
| 4 ✔ | `F1.9` | CL-6: `gui`-Befehl und `GuiArgs` löschen | `gui_is_unknown_command` (rot) | Code umgesetzt; benannter Prozess-Test offen (Schritt 1) | S |
| 7 ◐ | `F0.2` | CL-9: `mcp`/`cli` in `default-members` (Wurzelplan P0.7) | `cargo test --locked` ohne `--workspace` enthält beide (rot) | `default-members` entdoppelt; `FA-05` mehrfach prüfen | S |
| 8 | `F0.2` | CL-1: Dimension erst beim ersten Vektor binden (mit Fassade und Engine) | `degraded_collection_accepts_vectors_later` (rot: Dimensionsfehler) | Rückfrage beantwortet, grün | M |
| 1 ◐ | `F0.2` | CL-2, CL-3: Provider über `ContextraBuilder`; Kanten `infer-http`, `ports` entfallen | `remote_url_is_startup_error` (rot: Exit 0), Arch-Gate Kanten (rot) | `E2E-2` bis auf `FA-04` | M |
| 2 | `F0.4` | `ingest`, `search --json`, `delete`, `doctor`; CL-7, CL-8; Exit-Codes | `E2E-0` Text (rot: `BX-01`), `exit_code_per_class` (rot) | `E2E-0`, `E2E-3` grün auf Linux | L |
| 3 | `F2.1` | `ingest-worker` | Worker-Kill-Test (rot) | grün auf drei OS | S |
| 9 | `F1.8` | `mcp` über `serve`/`ServerOptions`, `--allow-erase` | `allow_erase_lists_erase_tools` (rot) | grün | S |
| 5 | `F2.2`…`F4.2` | übrige Befehle in WP-Reihenfolge, einer je Commit | je Befehl ein Prozess-Test (rot) | SPEC §9.4 | M |
| 10 | SPEC-HO A1a | Ausgabe und Exit-Code aus `disk_check` (`output.rs`, `commands.rs`, `tests/verify_erased.rs`): `Purged` mit `NotPossible` wird nicht als bestandener Nachweis ausgegeben; bestehende JSON-Felder bleiben. Nach `contextra` Schritt 4 | `delete_short_text_reports_not_checkable` (rot: meldet 0 Fundstellen) | `cargo test -p contextra-cli --locked` grün | S |

Reihenfolge: 6, 4, 7, 8, 1, 2, 9, 3, 5. Schritt 2 setzt `ingest` Schritt 2 und die Fassadenmethoden voraus.

## 11. Teststrategie

- Parser-Tabelle: jeder Befehl mit allen Flags, jeder Fehlerfall.
- Prozess-Tests mit temporärem Datenverzeichnis und lokalem Embedder-Stub; Umgebung nur am Kindprozess setzen.
- Abnahme `E2E-0`…`E2E-3` gegen das Release-Binary ohne Testfeatures (R-11).

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| Release-Build | `cargo build --release --locked -p contextra-cli` | grün | grün (1.97.0) |
| `E2E-0`…`E2E-3` | `cargo test -p contextra-e2e --features acceptance --locked` | grün | nicht ausgeführt; rot erwartet (`BX-01`, `FA-03`, `FA-04`) |
| Kanten | `tests/arch` | `cli` → nur `contextra`, `mcp` | offen |
| Kaltstart | `search` bei 100k Chunks | ≤ 1 s (Ziel, `D-53`) | ungemessen |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| Neuer Standardpfad trennt Nutzer von Altdaten | Daten scheinen verloren | Abbruch mit Hinweis (§5 Regel 3) |
| Späte Dimensionsbindung ändert den Katalog | Formatfrage vor 1.0 | bis dahin: ohne Embedder keine Collection anlegen, Fehler mit Hinweis |
| Handparser wächst | Fehlbedienung | Tabelle plus vollständiger Test; Parser-Crate nur per Registereintrag |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra` | `ContextraBuilder` mit Provider, `ingest`, `search`, `delete`, `doctor`, `close`, Worker-Weiterleitung (Schritte 1, 2, 3, 8) | `crates/contextra/PLAN.md` §14 |
| `contextra-mcp` | `serve`/`ServerOptions` (Schritt 9) | `crates/contextra-mcp/PLAN.md` §14 |
| `contextra-engine` | späte Dimensionsbindung (Schritt 8), gebundener Fingerprint (`FA-02`) | `crates/contextra-engine/PLAN.md` §14 |
| `contextra-ingest` | `ingest-worker` (Schritt 3) | `crates/contextra-ingest/PLAN.md` §14 |
| `contextra-checkpoint` | `backup`/`restore` (Schritt 5) | `crates/contextra-checkpoint/PLAN.md` §14 |
| `contextra-e2e` | Binary-Vertrag (Schritt 2) | `tests/e2e/PLAN.md` §14 |
| `contextra` | SPEC-HO A1a: Schritt 10 nach `contextra` 4 | `crates/contextra/PLAN.md` §14 |
| `contextra-e2e` | SPEC-HO: `cli` 10 vor `e2e` 4 | `tests/e2e/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 11.12.2026 | `1dbf2ed` | Implementierungsspezifikation neu gefasst: Befunde CL-1…CL-9, Schritte 6…9; Gegenzeile in `engine` §14; kein Code geändert | D-143, D-141 |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-143 |
| 11.12.2026 | `d30be6a5f` | `src/mcp.rs` auf neue Fassade portiert; Start-Abgleich der Fingerprints entfällt bis `FA-02` | D-141, FA-01 |
| 11.12.2026 | `9bc4ebacf` | Schritt 1 (Code, Tests; `E2E-2` noch nicht gelaufen): `mcp.rs` baut nur `ProviderConfig` und öffnet über `ContextraBuilder::with_provider`; Kanten `infer-http`, `ports` entfernt; Egress-Verstoß ist Startfehler (CL-2), Fingerprint aus der Fabrik (CL-3) | D-141, D-138 |
| 2026-12-13 | c66c4cdf1 | Abschnitt „Vorrang: Rev. 14“ in §10 ergänzt (`docs/PRODUKTSPEZIFIKATION.md`); nur Planänderung, kein Code. | `D-168` |
| 2026-12-13 | Arbeitskopie (nicht committet) | Schritt 6 (`--help`/`--version`, `vars_os`); A3 (`config.rs`: Datenverzeichnis, Plattformpfade, Legacy-Hinweis, Anlegen); A4 (`error.rs`: `CliError`, Exit je `ErrorClass`, zentrales Logging mit `EnvFilter`); A6 (`contextra-mcp`, `contextra-cli` in `default-members`); Facade re-exportiert `ErrorClass`. Befunde CL-10…CL-22 in `docs/fehlerinventar.md`. Offen: A5, Phase B, Phase C, W-1, W-7, Passphrase. | `D-143`, `D-165`, `D-166` |
| 2026-12-13 | Arbeitskopie | Entscheidungen des Auftraggebers: W-1 späte Dimensionsbindung (Formatänderung, Umsetzung in `contextra-engine` über `/deep`, offen); W-7 nur lokale Embedder, Remote bleibt abgewiesen; CL-14 Passphrase `CONTEXTRA_PASSPHRASE`, sonst Eingabe ohne Echo, sonst Exit 2 (Umsetzung offen). | `D-141`, `D-125` |
| 14.12.2026 | `707c2a3ab` | Einarbeitung SPEC-HO (nur Plan, kein Code): neuer Schritt 10, §3, §8, §14. | – |
| 14.12.2026 | `55fa03c27a` (Arbeitskopie) | Schritt 0: `PLAN.md` §1/§3/§10 an Ist-Stand angeglichen (7 Quelldateien, 1 Integrationstest, 1 742 Zeilen; Schritte 6 und 4 erledigt, 7 und 1 Teilstand); doppelte Einträge für `contextra-mcp` und `contextra-cli` in Wurzel-`Cargo.toml` (`default-members`) bereinigt. | D-166 |
