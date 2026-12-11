<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-mcp`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-mcp` (`crates/contextra-mcp`) |
| Ring/Klasse | 4 / C |
| Disposition | umbauen (`D-142`) |
| Stand | 08.12.2026, `HEAD ec076072c` |
| Reifegrad | Protokoll vorhanden; Werkzeugliste weicht von SPEC ab |
| Entscheidungen | D-142, D-110, D-125 |
| Befunde | `W-59`, `W-60` |
| SPEC | §8.8 |

## 2. Zweck und Abgrenzung

MCP-Server über Stdio: Werkzeuge in drei Rechte-Stufen, Fehler mit Klasse und nächstem Schritt, Prompt-Injection-Markierung beim Ingest.

**Nicht Aufgabe dieses Crates:**

- Netzwerk-Listener
- Python-Paket (`contextra-py` nach 1.0)
- Cloud-Egress (`contextra_cloud_query` entfällt)

## 3. Ist-Stand

Zählung am HEAD (`rg --files -t rust`, `wc -l`, `rg -c 'pub fn'`): **35** Rust-Dateien, **8979** Zeilen gesamt, davon **5769** unter `src/`, **70** `pub fn`. 10 Testdateien, Fuzz vorhanden.

**Module:** `sandbox.rs` (Tool-Registry; `ToolCategory::CloudEgress` Zeile 365), `config.rs`, `prompt_injection/`, `tests.rs` (Zeile 950: `contextra_consolidate`, `contextra_cloud_query`), `python/`, `pyproject.toml`

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| Stdio-Protokoll | ✔ | ✔ | ◐ | – | `E2E-1` |
| Werkzeugliste nach SPEC §8.8 | ✔ | ✗ | ✗ | – | 15 Tools im Code; `recall`, `compact` fehlen |
| Rechte-Stufen | ✔ | ◐ | ✗ | – | `--allow-write` vorhanden |
| Fehler mit `ErrorClass` | ✔ | ✗ | ✗ | – | `D-110` |

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | `contextra`, `ports`, `rank`, `types` | `contextra`, `types` | `D-141`, `D-135` |
| Nutzer | `cli` | `cli` | – |

## 5. Zielarchitektur

```
contextra-mcp/src/
  server.rs     Stdio-Schleife, JSON-RPC, initialize
  registry.rs   (aus sandbox.rs) Tool-Tabelle mit Stufe { Read, Write, Erase }
  tools/        search, recall, get, collections, explain, insert, upsert, delete,
                create_collection, drop_collection, erase, erase_status, erase_dry_run, compact
  errors.rs     ContextraError -> { class, code, cause, next_step }  (ohne Dokumenttext)
  prompt_injection/
```
Eine Anfrage nach der anderen je Stdio-Verbindung; lange Läufe (`erase`) liefern Job-IDs.

## 6. Datenformate und Persistenz

Keine Plattenformate. Tool-Schemas sind API (Reversibilität mittel).

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| Tool ohne Freigabe | Fehler Klasse `Input` mit Hinweis auf Flag | `tools_list_per_tier` |
| Engine-Fehler | `class`, `code`, `cause`, `next_step`; nie Inhalt | Kanarien-Test (`D-125`) |
| Abbruch (stdin geschlossen) | laufende Anfrage endet, Pins frei, Store schließt sauber | Unit-Test |

## 8. Invarianten und Garantiegrenzen

1. **I-MCP-1** Ohne Flag listet `tools/list` genau die 5 Lese-Tools.
2. **I-MCP-2** Kein Netzwerk-Socket wird geöffnet (Arch-Gate auf `TcpListener`/`UdpSocket`).
3. **I-MCP-3** Fehlermeldungen enthalten keinen Dokumenttext.

## 9. Öffentliche API

`serve(stdin, stdout, ServerOptions)`, `ServerOptions { allow_write, allow_erase, principal_labels }`. Ziel ≤ 25 `pub fn` (HEAD 70).

## 10. Umsetzungsschritte

Ein Schritt = ein PR. Der Test des Schritts wird zuerst geschrieben und ist rot aus dem genannten Grund; danach die einfachste korrekte Umsetzung. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. „Rückbau“ = Anteil gelöschter Zeilen.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `F1.8` | `contextra_forget`, `contextra_cloud_query` (mit `ToolCategory::CloudEgress`), `contextra_consolidate`, `python/`, `pyproject.toml`, Mock-Provider in `config.rs` entfernen; `sandbox.rs` → `registry.rs` | `tools/list`-Test erwartet SPEC-Liste (rot) | 15 → 14 Tools nach SPEC | M | 40 % |
| 2 | `F1.8` | Rechte-Stufen `Read`/`Write`/`Erase` | `tools_list_per_tier` (rot: keine Erase-Stufe) | 5/10/14 Tools je Stufe | S | 0 % |
| 3 | `F1.3` | Fehler über `ErrorClass` | `error_has_class_and_next_step` (rot) | grün | S | 0 % |
| 4 | `F2.3` | `contextra_recall` | `E2E-1` auf `recall` (rot) | grün | M | 0 % |
| 5 | `V1` | Kante zu `rank` entfernen (Gegenstück `rank` Schritt 1) | `cargo tree -p contextra-mcp` ohne `rank` (rot) | grün | S | 0 % |

## 11. Teststrategie

- Protokolltests mit aufgezeichneten JSON-RPC-Sitzungen.
- Fuzz auf JSON-Eingang.
- `E2E-1` über das Binary.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| `E2E-1` | Release-Binary | grün | rot erwartet: Ein-Chunk-Schreiben (`FA-03`), Test verlangt ≥ 3 Chunks; Binary baut seit `50a3ef406` |
| Kein Netzwerk | `tests/arch` | 0 Socket-Typen | neu |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| MCP-Clients erwarten entfernte Tools | Fehlermeldung beim Client | Fehlertext nennt Ersatz (`erase` statt `forget`) |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-cli` | `ServerOptions` (mcp Schritt 2); liefert Fingerprint-Bytes `anbieter:modell:dim`, ruft `backfill_pending` beim Start mit `--allow-write` | `crates/contextra-cli/PLAN.md` §14 |
| `contextra` | Tools rufen nur die Fassade | `crates/contextra/PLAN.md` §14 |
| `contextra-rank` | Kante entfällt (mcp Schritt 5) | `crates/contextra-rank/PLAN.md` §14 |
| `contextra-types` | Fehler über `ErrorClass` (mcp Schritt 3) | `crates/contextra-types/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-142 |
| 10.12.2026 | `15b2aa8a7` | Portierung auf V3E-API (`CollectionHandle`), Lücken als `CapabilityUnsupported`; Ein-Chunk-Schreiben, Dokument- und Treffertext unter `metadata.text` für den Guard | FA-01…FA-05 |
| 11.12.2026 | `50a3ef406` | Partner `cli` portiert, baut wieder. `cargo test -p contextra-mcp`: 102/103 grün, rot nur `FA-05` (Wanduhr-Test). Deshalb bleiben `mcp`/`cli` außerhalb von `default-members`. Mit Embedder meldet `backfill_pending` beim Start `CapabilityUnsupported` (nur `warn!` im CLI, `FA-04`) | FA-01, FA-04, FA-05 |
