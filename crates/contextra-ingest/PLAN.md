<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-ingest`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-ingest` (`crates/contextra-ingest`) |
| Ring/Klasse | 2 / A |
| Disposition | umbauen und in den Workspace aufnehmen (`D-139`) |
| Stand | 08.12.2026, `HEAD ec076072c` |
| Reifegrad | Workspace-Member, baut und testet mit allen 1.0-Features (Schritt 1) |
| Entscheidungen | D-139, D-50, D-61, E-57 |
| Befunde | `W-39`, `W-64`, `W-65`, `W-78`, `BX-01` |
| SPEC | §7.2, §7.3, §10.4 |

## 2. Zweck und Abgrenzung

Dateien lesen, Text und Struktur extrahieren (Text, PDF, DOCX, E-Mail), normalisieren, in Chunks schneiden (einziger Chunker). Parser fremder Binärformate laufen im Worker-Prozess `contextra ingest-worker`.

**Nicht Aufgabe dieses Crates:**

- Embedding (Engine/`infer-http`)
- Schreiben in den Store
- HTML, MSG, Office-Tabellen, Präsentationen, ODF, OLE vor 1.0
- Sandbox (nach 1.0)

## 3. Ist-Stand

Zählung am HEAD (`rg --files -t rust`, `wc -l`, `rg -c 'pub fn'`): **122** Rust-Dateien, **29792** Zeilen gesamt, davon **21039** unter `src/`, **151** `pub fn`. 28 Testdateien, 1 Bench, Fuzz vorhanden.

**Module:** Features `fmt-text`, `fmt-web`, `fmt-docx`, `fmt-pptx`, `fmt-odf`, `fmt-sheets`, `fmt-pdf`, `fmt-ole`, `fmt-email`, `fmt-structured`, `zip-container`, `xml`, `all-formats`

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| Baut im Workspace | ✔ | ✔ | ✔ | – | Member und `default-members`; `cargo test -p contextra-ingest --locked` grün mit Default, `all-formats` und `--no-default-features` |
| Text-Formate | ✔ | ◐ | ✔ | ✗ | Archivcode; Tests grün, Zero-Panic-Gate ohne `allow` |
| PDF/DOCX/E-Mail | ✔ | ◐ | ◐ | ✗ | Archivcode baut mit `zip 9`/`lopdf 0.42`/`mail-parser 0.11`; Fixture-Tests grün, `E2E-0` offen (Schritt 3) |
| Worker-Prozess mit Limits | ✔ | ✗ | ✗ | – | `D-139` |
| Chunker strukturorientiert | ✔ | ◐ | ✗ | – | Archiv `chunking/prose`; Engine hat eigenen |

**Bekannte Defekte und Abweichungen:**

- Keine `types`-Kante im Manifest: erst mit Schritt 2 (Chunk-Typen aus `types`), eine Abhängigkeit ohne Nutzer wäre tot.
- `FormatId` kennt weiter alle Archivformate; nicht registrierte liefern typisiert `UnsupportedFormat`.
- `cargo deny check advisories` rot: `ttf-parser` (unmaintained, über `lopdf 0.42`) und `serde_json` (Workspace); Anfragen in `docs/fehlerinventar.md` §5.
- Fuzz-Workspace `fuzz/` hat kein Lockfile und baut noch nicht in CI (Schritt 5).

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | – (baut nicht) | `types` | Chunk-Typen |
| Nutzer | – | `contextra` (Feature `ingest`), `cli` (`ingest-worker`) | `D-141`, `D-143` |

**Externe Abhängigkeiten:** 1.0: `lopdf` (≥ 0.42, RUSTSEC-2026-0187), `zip` (≥ 9.0.5, RUSTSEC-2026-0367 ff.), `quick-xml`, `mail-parser`, `encoding_rs`, `unicode-segmentation`. `csv` entfällt mit `fmt-sheets` (kein Nutzer). Entfallen: `html5ever`, `markup5ever_rcdom`, `calamine`, `cfb`, `yaml-rust2`.

## 5. Zielarchitektur

```
contextra-ingest/src/
  detect.rs     Formaterkennung (Magic Bytes, Endung)
  limits.rs     IngestLimits (SPEC §7.2)
  formats/      text.rs, pdf.rs, docx.rs, email.rs  -> Ir (Blöcke mit Überschrift, Absatz, Tabelle, Seite)
  normalize.rs  NFC, Steuerzeichen, Sprache de|en|und
  chunk.rs      chunk(&Ir, &ChunkConfig) -> Vec<Chunk>  (rein, deterministisch, SPEC §7.3)
  worker.rs     Protokoll: Anfrage = u32 LE Länge + JSON {format, bytes_len} + Bytes; Antwort = u32 LE + JSON Ir | Fehler
```
Worker: ein Dokument je Aufruf; Eltern-Prozess setzt Zeit (60 s) und Speicher (512 MiB, Unix `setrlimit`) und erhält nie den Pfad des Datenverzeichnisses im Kind.

## 6. Datenformate und Persistenz

Keine Plattenformate. `chunk_cfg_version` wird mit dem Dokument gespeichert (Engine); eine Änderung von `ChunkConfig` erhöht sie (SPEC §7.3).

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| Parser-Absturz im Worker | nur dieses Dokument scheitert, Eintrag in Fehlerliste | Worker-Kill-Test |
| Grenze überschritten | `LimitExceeded`, nichts geschrieben | Unit-Tests je Grenze |
| Abbruch durch Nutzer | laufender Worker wird beendet; kein Commit | `E2E-3` |
| EIO beim Lesen der Quelle | Fehlerliste, Lauf geht weiter | Unit-Test |

## 8. Invarianten und Garantiegrenzen

1. **I-ING-1** `chunk` ist deterministisch (Golden-Tests).
2. **I-ING-2** Jeder Chunk trägt `heading_path` (≤ 6 Ebenen) und `section_id`.
3. **I-ING-3** Der Worker sieht keinen Pfad des Datenverzeichnisses.
4. **I-ING-4** Jeder Parser hat ein Fuzz-Target, das in CI baut.

**Garantiegrenze:** Der Worker isoliert Abstürze, nicht die Ausnutzung von Parserfehlern (SPEC §7.2, `W-124`).

## 9. Öffentliche API

`detect`, `extract(bytes, format, limits) -> Result<Ir>`, `chunk`, `ChunkConfig`, `worker::{serve, call}`. Ziel ≤ 60 `pub fn` (HEAD 151).

## 10. Umsetzungsschritte

Ein Schritt = ein PR. Der Test des Schritts wird zuerst geschrieben und ist rot aus dem genannten Grund; danach die einfachste korrekte Umsetzung. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. „Rückbau“ = Anteil gelöschter Zeilen.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `F0.6` | Member machen: Metadaten Ring 2, Kante `types`, nur Text-Abhängigkeiten (`encoding_rs`, `unicode-segmentation`, `csv`) in `[workspace.dependencies]`; Nicht-1.0-Formate und ihre Features entfernen | `cargo build -p contextra-ingest --locked` (rot: Abhängigkeiten fehlen) | baut, Tests der Text-Formate grün | L | 50 % |
| 2 | `F0.4` | `chunk.rs` als einziger Chunker (Gegenstück `engine` Schritt 7) | Golden-Tests Chunker (rot: Engine-Chunker liefert andere Grenzen) | Golden grün | M | 0 % |
| 3 | `F2.1` | PDF, DOCX, E-Mail mit Abhängigkeiten `lopdf`, `zip`, `quick-xml`, `mail-parser` | Fixtures je Format (rot: Feature fehlt im Build) | `E2E-0` mit PDF/DOCX | L | 10 % |
| 4 | `F2.1` | Worker-Protokoll und Limits (Gegenstück `cli` Schritt 3) | `worker_killed_marks_document_failed` (rot) | grün auf drei OS | M | 0 % |
| 5 | `F2.1` | Fuzz-Targets je Parser in CI bauen | CI-Job `fuzz-build` (rot) | baut | S | 0 % |

## 11. Teststrategie

- Golden-Tests Chunker und Extraktion.
- Fuzz je Parser (Build in CI, Laufzeit nightly).
- Worker-Kill-Test.
- Bench Ingest ohne Embedding.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| Ingest Markdown | Bench R1 | ≥ 2 000 Chunks/s (Ziel) | ungemessen |
| Ingest PDF-Text | Bench R1 | ≥ 200 Seiten/s (Ziel) | ungemessen |
| `E2E-0` | Release-Binary | grün | rot (`BX-01`) |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| `lopdf` scheitert an realen PDFs | Fehlerliste wächst | Fehlerquote im Pilot messen; Alternative nur per Registereintrag |
| Worker auf Windows ohne Speicherlimit | Speicherexplosion möglich | Zeitlimit; Job Object nach 1.0 |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-engine` | einziger Chunker (ingest Schritt 2) | `crates/contextra-engine/PLAN.md` §14 |
| `contextra` | Nutzer `contextra` über Feature | `crates/contextra/PLAN.md` §14 |
| `contextra-cli` | Worker-Protokoll (ingest Schritt 4) | `crates/contextra-cli/PLAN.md` §14 |
| `contextra-types` | Chunk- und Kennungstypen | `crates/contextra-types/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-139 |
| 10.12.2026 | `bf3383491` | Schritt 1 (`F0.6`): Member, Ring 2, Nicht-1.0-Formate samt Tests und Fuzz-Targets entfernt; `zip`/`lopdf` auf gepatchte Versionen (API `name() -> Result`); verschluckte Fehler (`.ok()`, `unwrap_or_default`) und alle `allow(indexing_slicing)` im Produktionscode beseitigt. Abweichung: PDF/DOCX/E-Mail-Abhängigkeiten schon hier, weil Cargo `workspace = true` auch für inaktive optionale Abhängigkeiten auflösen muss | D-139, D-108 |
