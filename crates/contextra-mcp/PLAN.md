<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-mcp`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-mcp` (`crates/contextra-mcp`) |
| Ring/Klasse | 4 / C |
| Disposition | umbauen (`D-142`) |
| Stand | 11.12.2026, `HEAD 5f49e9d` |
| Messbasis | Rust 1.97.0 statt des gepinnten 1.89.0 (Download im Prüfumfeld gesperrt): `cargo test -p contextra-mcp --locked` 163 grün, 0 rot. MC-1, MC-2, MC-3, MC-5, MC-6 am Release-Binary `contextra mcp` über Stdio nachgestellt (Skripte nicht eingecheckt). MC-8 nur gelesen. |
| Reifegrad | Lesen und Schreiben funktionieren; Server endet bei Leerlauf; Rechte-Stufen und Werkzeugliste weichen von SPEC §8.8 ab |
| Entscheidungen | D-142, D-141, D-110, D-125 |
| Befunde | `FA-01`…`FA-05`, MC-1…MC-12 |
| SPEC | §7.2 (Markierung), §8.8 |

## 2. Zweck und Abgrenzung

MCP-Server (Model Context Protocol: Werkzeugschnittstelle für LLM-Agenten) über Stdio: Anfrage prüfen, Fassade aufrufen, Ergebnis als untrusted markieren, Fehler lesbar zurückgeben.

**Nicht Aufgabe dieses Crates:**

- Netzwerk-Listener, Cloud-Egress
- Chunking, Embedding-Wahl, Nachholen von Embeddings (Fassade)
- Erkennung von Injection-Mustern beim Ingest: zieht nach `contextra-ingest`, damit auch die CLI sie nutzt
- Python-Paket (`contextra-py` nach 1.0)

## 3. Ist-Stand

23 Rust-Dateien unter `src/`, 5 851 Zeilen, rund 70 `pub fn`; 12 Werkzeuge; ein zweites Binary `contextra-mcp-server`.

**Fähigkeiten** (`D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| Stdio-JSON-RPC mit Größen-, Tiefen- und Batch-Grenze | ✔ | ✔ | ✔ | – | `io.rs`, `protocol.rs` |
| Werkzeugliste nach SPEC §8.8 | ✔ | ◐ | ◐ | – | `recall`, `compact` fehlen (MC-4) |
| Rechte-Stufen | ✔ | ◐ | ◐ | – | MC-2, MC-3 |
| Dokumente mit mehreren Chunks | ✔ | ✗ | ✗ | – | `FA-03` |
| Fehler mit `ErrorClass` | ✔ | ✗ | ✗ | – | MC-9 |
| Untrusted-Markierung der Ausgabe | ✔ | ◐ | ◐ | – | MC-5 |

**Befunde** (Sev: P1 Sicherheit/Datenverlust/Ausfall, P2 falsches Verhalten, P3 Wartbarkeit):

| ID | Sev | Befund | Beleg |
| --- | --- | --- | --- |
| MC-1 | P1 | Nach 30 s ohne Anfrage beendet sich der Server mit Exit 1 („stdio idle timeout“). Ein Agent, der nachdenkt, verliert seine Werkzeuge. | `server.rs` `run_stdio`; Probe: Ping nach 35 s unbeantwortet |
| MC-2 | P2 | `tools/list` zeigt ohne Flag 12 Werkzeuge inklusive aller Schreib- und Löschwerkzeuge. Die Liste ist ein zweites, handgepflegtes JSON neben `TOOL_REGISTRY`. | `server_dispatch.rs`; Probe |
| MC-3 | P2 | Löschen ist unerreichbar: `allow_erase` hat in keinem Binary einen Schalter („erase disabled“). Die Kategorie `DatabaseErase` prüft in der Sandbox nichts. | `sandbox.rs`, `contextra-cli/src/lib.rs`; Probe |
| MC-4 | P2 | Erfolg vorgetäuscht oder leeres Angebot: `create_collection` meldet `auto_extraction: "enabled"`, ohne etwas zu tun; `drop_collection`, `erase_status`, `erase_dry_run` antworten immer `CapabilityUnsupported`, stehen aber in der Liste. Die Beschreibungen versprechen „graph“ und „auto-chunking“. | `tools_crud.rs`; Probe |
| MC-5 | P1 | Der Guard prüft nur `metadata.text`. Eine Anweisung in einem anderen Metadatenfeld kommt bei `get` unmarkiert und ungekürzt beim Agenten an. | `guard.rs` `process_result`; Probe mit `metadata.note` |
| MC-6 | P2 | Eine fehlende oder kaputte Guard-Konfiguration wird still durch Standardwerte ersetzt (`if let Ok`). | `guard.rs` `from_source`; Probe |
| MC-7 | P2 | Geschriebene Chunks haben nie ein Taint-Kennzeichen (`RecordFlags::new(false, 0)`) und `ingested_at_ms: 0`. Aufbewahrungsfristen und Zeitfilter sehen 1970. | `store_access.rs` `single_chunk_write` |
| MC-8 | P2 | Jeder Werkzeugaufruf wird nach 5 s per `tokio::time::timeout` abgebrochen, auch Schreib- und Löschaufrufe. Der Client erhält `Internal`, der Commit kann trotzdem stattgefunden haben; bei `erase` kann die Sperre im Speicher stehen, ohne dass der Commit läuft. Der Embedder darf allein 10 s je Versuch brauchen. | `sandbox.rs` `execute_with_timeout`, `engine/src/collection/mod.rs` `erase` |
| MC-9 | P2 | Fehlerbild uneinheitlich: `tools/call` liefert nur Text; nur `InvalidInput`/`NotFound` werden `-32602`. `search` liefert mit Vektor ein Array, sonst ein Objekt. | `protocol.rs`, `server_tools.rs` |
| MC-10 | P3 | `config.rs` (643 Zeilen) baut ausschließlich Mock-Provider und einen LLM-Generator; das Binary `contextra-mcp-server` kann ohne Testfeature keinen Embedder starten. `classify_method` ist veraltet markiert. | `config.rs`, `bin/` |
| MC-11 | P3 | Direkte Methodenaufrufe (`method: "contextra_search"`) bilden einen zweiten Dispatch-Weg neben `tools/call`. `initialize` meldet eine fest eingetragene Version. | `server_dispatch.rs` |
| MC-12 | P3 | Textgrenze 10 MiB ist unerreichbar, weil die Nachricht bei 4 MiB endet; `id` darf bei `erase` 4 096 Bytes haben, sonst 256. | `server_tools.rs`, `tools_erase.rs` |

`FA-05` (Wanduhr-Test) trat in diesem Lauf nicht auf.

### SPEC-HO (Einarbeitung 14.12.2026)

Original: `docs/research/spec-haertung-optimierung.md` (informativ, Rang 7).

| Paket | E | C | T | M |
| --- | --- | --- | --- | --- |
| A3/2 (11) | – (wartet auf Entscheidung) | ✗ | ✗ | – |

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | `contextra`, `ports`, `types` | `contextra`, `types` | `D-141`, Register Teil 9 |
| Nutzer | `cli` | `cli` | – |

**Extern:** `tokio`, `serde`, `serde_json`, `thiserror`, `tracing`. `tracing-subscriber` entfällt mit dem zweiten Binary; `unicode-normalization` bleibt nur, solange der Guard hier liegt.

## 5. Zielarchitektur

```
src/
  lib.rs       serve(), ServerOptions
  server.rs    Stdio-Schleife, JSON-RPC, initialize, ein Dispatch (tools/call)
  registry.rs  eine Tabelle: Name, Stufe {Read, Write, Erase}, Schema, Handler
  args.rs      eine Stelle für collection, id, k, text, metadata
  tools/       read.rs, write.rs, erase.rs
  render.rs    Ergebnis -> JSON, alle Textfelder markiert/redigiert
  error.rs     ContextraError -> {class, code, cause, next_step}
```

Regeln:

1. **Eine Tabelle.** `tools/list`, Rechteprüfung und Dispatch lesen dieselbe `registry`. Ein Werkzeug ohne Handler existiert nicht.
2. **Nur anbieten, was geht.** Fähigkeiten ohne Fassadenmethode stehen nicht in der Tabelle; sie kommen mit der Methode.
3. **Kein Leerlauf-Ende.** Ende ist EOF auf stdin oder ein Signal.
4. **Zeitlimit nur für Lesen.** Schreib- und Löschaufrufe laufen als eigene Task bis zum Ende; dauert es länger als das Limit, antwortet der Server „läuft noch“ nicht, sondern wartet. Abbruch durch Drop eines Commit-Futures gibt es nicht.
5. **Ausgabe vollständig prüfen.** `render.rs` prüft jeden String aus gespeicherten Daten (Text, Metadatenschlüssel und -werte, `section_id`, `id`).
6. **stdout nur Protokoll**, Logs nach stderr ohne Inhalte.

Eine Anfrage nach der anderen je Verbindung; ein Batch wird nacheinander abgearbeitet.

## 6. Datenformate und Persistenz

Keine eigenen Dateien außer dem optionalen Sicherheitsprotokoll (JSON je Zeile; enthält `doc_id`, Collection, Muster, nie Dokumenttext). Werkzeugschemas und Antwortformen sind öffentliche API: je Werkzeug eine Fest-Antwort als Test. Der Fingerprint kommt als Bytes aus `ServerOptions`; sein Aufbau gehört `infer-http`.

## 7. Fehlerverhalten

| Fall | Verhalten | Test |
| --- | --- | --- |
| Leerlauf | Server läuft weiter | `idle_does_not_terminate` |
| Werkzeug ohne Freigabe | nicht gelistet; Aufruf: Klasse `Input`, nennt das Flag | `tools_list_per_tier` |
| Engine-Fehler | `isError` mit `class`, `code`, `cause`, `next_step` | `error_has_class_and_next_step` |
| Langsames Schreiben | Antwort nach Abschluss, nie „Fehler, aber geschrieben“ | `slow_commit_reports_outcome` |
| Embedder fällt aus | Schreiben gelingt mit `degraded: ["vector"]` | vorhanden |
| Guard-Konfiguration defekt | Start schlägt fehl | `broken_guard_config_aborts` |
| stdin geschlossen | laufender Schreibaufruf endet, dann `close()` der Fassade | `eof_waits_for_commit` |
| Zeile zu lang, kein UTF-8 | `-32700`, Verbindung bleibt | vorhanden |

## 8. Invarianten und Garantiegrenzen

1. **I-MCP-1** Ohne Flag listet und erlaubt der Server genau die Lese-Werkzeuge.
2. **I-MCP-2** Kein Netzwerk-Socket (Arch-Gate auf `TcpListener`/`UdpSocket`).
3. **I-MCP-3** Fehler und Logs enthalten keinen Dokumenttext und keine Geheimnisse.
4. **I-MCP-4** Eine Fehlerantwort auf einen Schreibaufruf heißt: nichts geschrieben.
5. **I-MCP-5** Jeder ausgegebene gespeicherte String wurde geprüft.

**Garantiegrenzen:** Der Guard ist eine Mustererkennung, kein Schutz gegen Prompt-Injection. `delete` ist ein Retire; physisches Entfernen bestätigt erst `erase` mit Stufe `Purged`, die die Engine noch nicht anbietet. `--allow-write` gibt dem Agenten volle Schreibrechte im Mandanten.

## 9. Öffentliche API

```rust
pub struct ServerOptions { pub allow_write: bool, pub allow_erase: bool,
                           pub principal_labels: Vec<String>, pub guard: GuardConfig }
pub async fn serve<R: AsyncBufRead + Unpin, W: AsyncWrite + Unpin>(
    db: Arc<Contextra>, opts: ServerOptions, input: R, output: W) -> Result<(), ContextraError>;
```

Umgebungsvariablen liest nur die CLI und füllt `ServerOptions`. Ziel höchstens 10 `pub fn` (HEAD rund 70).

## 10. Umsetzungsschritte

### Vorrang: Rev. 14 (Produktspezifikation, 13.12.2026)

Diese Schritte gehen den übrigen Schritten in §10 vor (`D-168`, SPEC §11). Test zuerst. Offen ist, was nicht als erledigt markiert ist.

- **Phase 0.** `D-166`: in `default-members` aufnehmen (Root-`Cargo.toml`). **Erledigt 13.12.2026.**
- **Phase 1.** `PS-F14`: NUL und ungültiges UTF-8 ablehnen. `PS-F15`: `notifications/initialized` ohne Antwort und ohne WARN.
- **Phase 3.** Trefferformat nach PS §6.5 mit Quelle, Abschnittspfad, Chunk-Index, Seite, `degraded`; `k` ≤ 50, Standard 10. Kein `contextra_ingest`.
- **Phase 4.** `D-158`: `contextra_delete` meldet `state: "retired"`, `physically_erased: false`; `contextra_erase` nur mit `--allow-write --allow-erase` und `confirm: true`.
- **Phase 4.** `D-162`: Sitzungsbegrenzer (≥ 128 Bit, Hex), Ablehnung bei Vorkommen im Inhalt, Angriffsset PS §9.4 (G-INJ).

Ein Schritt = ein Commit, Test zuerst. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen.

Erledigt: Kante zu `rank` entfernt (früher Schritt 5), Portierung auf `CollectionHandle`.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe |
| --- | --- | --- | --- | --- | --- |
| 6 | `F1.8` | MC-1: Leerlauf-Ende und `CONTEXTRA_MCP_IDLE_TIMEOUT_SECS` entfernen | `idle_does_not_terminate` mit pausierter Tokio-Uhr (rot: Schleife endet) | grün | S |
| 7 | `F1.8` | MC-5, MC-6: alle Strings prüfen; defekte Konfiguration ist Startfehler | `injection_in_metadata_is_flagged`, `broken_guard_config_aborts` (rot) | grün | S |
| 1 | `F1.8` | Rückbau (MC-10, MC-11): `config.rs`, Mock-Provider, zweites Binary, `pyproject.toml`, direkter Dispatch; Tests auf `tools/call` umstellen | Arch-Entfernungsliste (rot: Symbole vorhanden) | netto weniger Zeilen, Abdeckung erhalten | L |
| 2 | `F1.8` | Eine `registry` mit Stufen; `serve`/`ServerOptions` mit `allow_erase` (MC-2, MC-3, MC-4) | `tools_list_per_tier` (rot: 12 ohne Flag) | nur ausführbare Werkzeuge sichtbar | M |
| 8 | `F1.8` | MC-8: Zeitlimit nur für Lesen, `close()` nach EOF | `slow_commit_reports_outcome` mit verzögertem Store (rot: `Internal` trotz Commit) | grün | M |
| 3 | `F1.3` | MC-9, MC-12: `ErrorClass`, eine Antwortform, eine Argumentprüfung; Kante `ports` entfällt | `error_has_class_and_next_step`, `search_shape_is_stable` (rot) | grün | M |
| 9 | `F0.6` | `FA-03`, MC-7: Schreiben über die Fassade mit Chunker, Zeit aus `Clock`, Taint aus der Erkennung | `insert_long_document_has_many_chunks`, `ingested_at_is_nonzero` (rot) | `E2E-1` kommt über den Chunk-Zähler | M |
| 4 | `F2.3` | `contextra_recall` | `E2E-1` auf `recall` (rot) | grün | M |
| 10 | `F1.2` | `drop_collection`, `erase_status`, `erase_dry_run`, `compact`, sobald die Fassade sie anbietet | je ein Dispatch-Test (rot: nicht gelistet) | 5/10/14 Werkzeuge je Stufe | M |
| 11 | SPEC-HO A3/2 | **wartet auf Entscheidung**: nur falls `DocumentWrite.collection` entfällt (`contextra` Schritt 5): `store_access.rs` anpassen | Kompilierprobe `cargo check -p contextra-mcp --locked` | `cargo test -p contextra-mcp --locked` | S |

Reihenfolge: 6, 7, 1, 2, 8, 3, 9, 4, 10. Die Schritte 6 und 7 hängen von nichts ab.

## 11. Teststrategie

- `serve` über Speicher-Puffer statt Prozess; je Werkzeug eine Fest-Antwort.
- Zeitverhalten mit pausierter Tokio-Uhr, nie mit `sleep` auf der Wanduhr.
- Fuzz auf JSON-RPC-Eingang und Guard (vorhanden).
- `E2E-1`, `E2E-2` gegen das Release-Binary.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| Tests | `cargo test -p contextra-mcp --locked` | grün | 163/0 (1.97.0) |
| `default-members` | Wurzelplan P0.7 | `mcp`, `cli` aufgenommen | Tests grün, Eintrag prüfen |
| Kein Netzwerk | `tests/arch` | 0 Socket-Typen | Gate fehlt |
| `E2E-1` | Release-Binary | grün | nicht ausgeführt; wegen `FA-03` rot erwartet |
| `tools/list` je Stufe | Test | exakt | fehlt |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| Clients nutzen direkte Methodenaufrufe | `-32601` nach Schritt 1 | MCP verlangt `tools/call`; im Änderungsprotokoll nennen |
| Hängender Schreibaufruf blockiert die Verbindung | Agent wartet | Zeitlimit im Embedder-Client begrenzt die Hauptursache |
| Prüfung aller Strings kostet Zeit | höhere Latenz bei großen Treffern | messen; Muster einmal vorkompilieren |
| Werkzeuge verschwinden aus der Liste | Clients vermissen sie | kehren mit Schritt 10 zurück |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-cli` | `serve`/`ServerOptions`, `--allow-erase`, Umgebungswerte, Fingerprint-Bytes (Schritte 2, 7) | `crates/contextra-cli/PLAN.md` §14 |
| `contextra` | Schreiben mit Chunker, `recall`, Nachholen (`FA-04`), `close()`, Erkennung als Re-Export (Schritte 4, 8, 9, 10) | `crates/contextra/PLAN.md` §14 |
| `contextra-ingest` | reine Erkennungsfunktion für Injection-Muster (Schritt 9) | `crates/contextra-ingest/PLAN.md` §14 |
| `contextra-types` | `ErrorClass`, `MAX_SEARCH_K` und `HybridQuery::validate()` (Schritt 3 ✔) | `crates/contextra-types/PLAN.md` §14 |
| `contextra-engine` | Löschstufen und Collection-Löschung über die Fassade (Schritt 10) | `crates/contextra-engine/PLAN.md` §14 |
| `contextra-e2e` | `E2E-1` (`FA-03`), `E2E-2` (`FA-04`) | `tests/e2e/PLAN.md` §14 |
| `contextra` | SPEC-HO A3/2: Schritt 11 zusammen mit `contextra` 5 | `crates/contextra/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 11.12.2026 | `5f49e9d` | Implementierungsspezifikation neu gefasst: Befunde MC-1…MC-12, Schritte 6…10; Partner `rank` entfernt; kein Code geändert | D-142, D-125 |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-142 |
| 10.12.2026 | `15b2aa8a7` | Portierung auf V3E-API (`CollectionHandle`), Lücken als `CapabilityUnsupported`; Ein-Chunk-Schreiben | FA-01…FA-05 |
| 11.12.2026 | `50a3ef406` | Partner `cli` portiert, baut wieder; `mcp`/`cli` außerhalb von `default-members` | FA-01, FA-04, FA-05 |
| 11.12.2026 | `HEAD` | Partner `engine` Schritt 1: `erase` mit `AwaitLevel`; `await=purged` freigeschaltet (Löschkern), Stufen `retired/gated/purging/purged`, `gated` aus der erreichten Stufe statt fest `true` | D-101, EN-1 |
| 2026-12-13 | c66c4cdf1 | Abschnitt „Vorrang: Rev. 14“ in §10 ergänzt (`docs/PRODUKTSPEZIFIKATION.md`); nur Planänderung, kein Code. | `D-168` |
| 14.12.2026 | `707c2a3ab` | Einarbeitung SPEC-HO (nur Plan, kein Code): neuer Schritt 11, §3, §14. | – |
