<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-ingest`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-ingest` (`crates/contextra-ingest`) |
| Ring/Klasse | 2 / A |
| Disposition | umbauen (`D-139`) |
| Stand | 11.12.2026, `HEAD 246e8fd` |
| Messbasis | Rust 1.97.0 statt des gepinnten 1.89.0 (Download im Prüfumfeld gesperrt). `cargo test --features all-formats` grün. IG-1 und IG-4 mit einem Wegwerf-Programm nachgestellt (Release-Build, nicht eingecheckt). Nicht ausgeführt: Fuzz, Benchmarks, Windows/macOS. |
| Reifegrad | Extraktion läuft; kein Abnehmer im Workspace; Ressourcengrenzen und Chunker weichen von SPEC §7.2/§7.3 ab |
| Entscheidungen | D-139, D-50, D-51, D-61, E-57 |
| Befunde | `W-124`, `BX-01`, `FA-03`, `A-19`, IG-1…IG-11 |
| SPEC | §7.2, §7.3 |

## 2. Zweck und Abgrenzung

Aus Dateibytes werden deterministisch Chunks: Format erkennen, Text und Struktur extrahieren (Text, PDF, DOCX, E-Mail), normalisieren, schneiden. Das Crate besitzt den **einzigen** Chunker und den Protokollteil des Worker-Prozesses `contextra ingest-worker`.

**Nicht Aufgabe dieses Crates:**

- Dateisystem, Verzeichnislauf, Fortschritt, Fehlerliste, Wiederaufnahme (Fassade und CLI)
- Embedding, Schreiben in den Store
- Redigieren und Richtlinien für Prompt-Injection-Funde (`mcp`). Hier liegt nur die reine Erkennung (`taint.rs`, aus `mcp/src/prompt_injection/` übernommen), weil weder Fassade noch Ingest von `mcp` abhängen dürfen.
- HTML, MSG, Tabellenkalkulation, Präsentationen, ODF, OLE vor 1.0
- Sandbox (nach 1.0)

## 3. Ist-Stand

Nach Schritt 6: 12 198 Zeilen unter `src/`, 102 `pub fn`, 16 Testdateien unter `tests/`, 8 Fuzz-Targets (eigener Workspace ohne Lockfile). Chunk-Strategien: `prose`, `paged`, `email`.

**Fähigkeiten** (`D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| Baut im Workspace | ✔ | ✔ | ✔ | – | Member und `default-members` |
| Text, PDF, DOCX, E-Mail | ✔ | ◐ | ◐ | ✗ | `formats/`; PDF ohne Speichergrenze (IG-1) |
| Grenzen nach SPEC §7.2 | ✔ | ◐ | ◐ | – | IG-2, IG-3 |
| Normalisierung NFC, Sprache | ✔ | ✗ | ✗ | – | nur Steuerzeichenfilter (`canonical.rs`) |
| Chunker v1 (Wörter, `heading_path`, `section_id`) | ✔ | ✗ | ✗ | ✗ | IG-4, IG-5 |
| Worker-Prozess | ✔ | ✗ | ✗ | – | kein Modul |
| PII-Markierung (Feature `pii`) | ✔ | ✗ | ✗ | – | `D-50` |
| Abnehmer im Workspace | ✔ | ✗ | ✗ | – | kein Crate hängt davon ab (`FA-03`) |

**Befunde** (Sev: P1 Sicherheit/Datenverlust, P2 falsches Verhalten, P3 Wartbarkeit):

| ID | Sev | Befund | Beleg |
| --- | --- | --- | --- |
| IG-1 | P1 | Eine PDF von 612 KB (ein Flate-Stream mit 600 MiB) treibt den Prozess auf 1,34 GB RSS, bevor „kein Text“ gemeldet wird. `max_decompressed_bytes` gilt für PDF nicht. | `formats/pdf/mod.rs` (`load_mem`, `extract_text`); Probe |
| IG-2 | P2 | `validate_zip_archive` (Verhältnis, Pfade, Eintragszahl) hat keinen Produktionsaufrufer. `SafeArchive::new` prüft nur eine fest eingebaute Zahl 10 000 und ignoriert `IngestLimits`; `max_compression_ratio` wirkt nie. Entkomprimierte Bytes werden vor dem Lesen nach deklarierter Größe verbucht; `zip` weist gefälschte Größen ab (geprüft). | `safe/archive.rs`, `safe/opc.rs` |
| IG-3 | P2 | Startwerte weichen von SPEC §7.2 ab: Eingabe 16 MiB statt 256, entpackt 128 MiB statt 1 GiB, Tiefe 3 statt 8, Chunks 4 096 statt 50 000. Die SPEC widerspricht sich selbst: Eingabe 256 MiB, Worker-Rahmen höchstens 64 MiB. | `limits.rs`, `docs/spec/04-ingest-abruf.md` |
| IG-4 | P2 | Fensterbreite = `hard_limit × 4` Zeichen. Bei CJK (1 Zeichen = 1 geschätztes Token) entstehen Chunks mit 2 457 Token bei Obergrenze 614. | `chunking/prose/split.rs`, `paged/page.rs`; Probe |
| IG-5 | P2 | Chunker misst geschätzte Token (512/50, 20 % Überlappung) statt Wörter nach UAX #29 (300/450/60, 40 Wörter). Es gibt `breadcrumb`-Text statt `heading_path`, keine `section_id`; die Engine erwartet beides (`IngestChunk.section_id`). | `chunking/config.rs`, `meta.rs` |
| IG-6 | P2 | `draft_block_range` findet Positionen per `canon.text.find`: Wiederholt sich ein Absatz, zeigt der Beleg auf die erste Fundstelle. Geteilte Codeblöcke tragen alle die Spanne des ganzen Blocks. | `chunking/mod.rs`, `prose/split.rs` |
| IG-7 | P2 | Verschluckte Fehler: nicht dekodierbarer XML-Text wird verlustbehaftet übernommen; defekte `docProps/core.xml` verschwindet ohne Warnung. | `safe/xml.rs`, `formats/docx/mod.rs` |
| IG-8 | P2 | `catch_unwind` ist die einzige Isolation. Die Profile `release-dist`/`release-abort` bauen mit `panic = "abort"`; Stapelüberlauf und Speichermangel fängt es nie. | `registry.rs`, Wurzel-`Cargo.toml` |
| IG-9 | P3 | Eigene Typen `DocId`, `ContextChunk` neben denen in `types`; `types`-Kante laut `capabilities.toml` erlaubt, nicht genutzt. | `chunking/types.rs` |
| IG-10 | P3 | **behoben (Schritt 6)** · Fünf Chunk-Strategien, davon `Tabular` und `Structured` ohne 1.0-Format; Strategiemodule werden per `#[path]` aus `stubs.rs` geladen; zwei Typen `ProseChunker`; zwei ZIP-Leser (`SafeZipReader` ohne Aufrufer); `FallbackChunker` nur im Test. | `chunking/`, `safe/archive.rs` |
| IG-11 | P3 | **behoben (Schritt 6)** · Kopfkommentare nennen Ring 4 und „kein `types`“; `README.md` und `MODULE.md` beschreiben „~30 Formate“; `tests/ole_support/` ohne Nutzer. | `lib.rs`, `README.md`, `MODULE.md` |

Weiter offen aus `docs/fehlerinventar.md` §5: `ttf-parser` (unmaintained, über `lopdf`) und das `serde_json`-Update.

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | – | `types`; `sys` nur nach Freigabe | `ContextraError`, `ErrorClass`; Speicherlimit im Worker |
| Nutzer | – | `contextra` (Feature `ingest`) | `D-141`; `cli` erreicht den Worker über die Fassade |

**Extern:** `serde`, `serde_json`, `thiserror`, `blake3`, `unicode-segmentation`; je Feature `lopdf`, `zip`, `quick-xml`, `mail-parser`, `encoding_rs`. Neu: `unicode-normalization` (NFC, SPEC §7.2).

**Kantenfragen:** `cli` darf nicht von `ingest` abhängen; `ingest-worker` ruft deshalb eine Funktion der Fassade, die an `worker::serve` weiterreicht. Die Kante `contextra` → `ingest` steht im Soll (Register Teil 9), aber noch nicht in `capabilities.toml`. `setrlimit` braucht `unsafe` und liegt in `contextra-sys`; weder `ingest` noch Fassade noch `cli` dürfen `sys` heute nutzen. Vorschlag: neue Kante `ingest` → `sys` (Ring 2 → Ring 0), das Kind begrenzt sich beim Start selbst. Das ändert `capabilities.toml` und braucht eine Rückfrage vor Schritt 4.

## 5. Zielarchitektur

```
src/
  lib.rs        chunk_document(), IngestLimits, ChunkConfig
  detect.rs     Magic Bytes + Endung
  limits.rs     ein Satz Grenzen, ein Budget (&mut, ohne Atomics)
  formats/      text.rs, pdf.rs, docx/, email/  -> DocumentIr
  safe/         zip.rs (ein Leser), xml.rs (ein Leser)
  normalize.rs  NFC, Steuerzeichen, Sprache de|en|und
  chunk.rs      chunk(&DocumentIr, &ChunkConfig) -> Vec<Chunk>
  worker.rs     serve(reader, writer), call(child, request)
```

Regeln:

1. **Grenze vor Arbeit.** Jede Grenze wird geprüft, bevor der Speicher belegt wird. Für PDF heißt das: Streams werden mit begrenztem Leser entpackt, oder die Extraktion läuft ausschließlich im Worker mit `RLIMIT_AS`. Schritt 2 setzt beides: Vorprüfung der Stream-Größen und Worker.
2. **Binärformate nie im Hauptprozess.** PDF, DOCX und E-Mail gehen nur über den Worker; Text läuft direkt. Die Fassade bietet keinen Weg daran vorbei.
3. **Ein Chunker, eine Einheit (Wörter).** Eine harte Obergrenze gilt für jeden Chunk, auch ohne Wortzwischenräume: Danach wird an Graphemgrenzen geteilt, und Schriften ohne Leerzeichen zählen nach UAX #29 je Wortsegment.
4. **Spannen entstehen beim Schneiden**, nie durch nachträgliche Textsuche.
5. **Löschen vor Bauen.** `Tabular`/`Structured`, `stubs.rs`, `fallback.rs`, `SafeZipReader`, `ResourceBudget`-Atomics entfallen.

Ablauf im Worker:

```
Eltern: Anfrage (Länge u32 LE ≤ 64 MiB, JSON-Kopf, Bytes) -> stdin
Kind:   setrlimit, extract, Antwort (Länge u32 LE, JSON DocumentIr | Fehler) -> stdout
Eltern: Zeitlimit 60 s; bei Ablauf kill + wait; Rahmenlänge vor Allokation prüfen
```

## 6. Datenformate und Persistenz

Keine Plattendateien. Zwei Werte wirken wie Formate, weil die Engine sie speichert:

- `chunk_cfg_version` (Start 1): Jede Änderung, die Chunk-Grenzen verschiebt, erhöht sie (SPEC §7.3). Golden-Tests frieren die Grenzen ein.
- `section_id`: deterministisch aus `heading_path` und laufender Nummer gleicher Pfade; höchstens `u16::MAX` Bytes (Grenze in `store/src/record.rs`).

Das Worker-Protokoll ist nicht persistent; Eltern und Kind sind dasselbe Binary.

## 7. Fehlerverhalten

| Fall | Verhalten | Test |
| --- | --- | --- |
| Grenze überschritten | `LimitExceeded { kind }`, kein Teilergebnis | je Grenze ein Test |
| Worker stirbt (Signal, OOM, Abort) | Fehler für dieses Dokument | `worker_killed_marks_document_failed` |
| Zeitlimit | Kind wird beendet **und** eingesammelt | `worker_timeout_reaps_child` |
| Antwort kaputt oder zu lang | `Protocol`, keine Allokation nach Fremdlänge | `oversized_frame_rejected` |
| Verschlüsselt, ohne Text | `Encrypted`, `NoExtractableText` | vorhanden |
| Teil defekt (Anhang, Seite, Metadaten) | Warnung im Ergebnis, nie still | `broken_core_xml_warns` |
| Panik im Textpfad | `ParserPanic` (nur bei `panic = "unwind"`) | vorhanden |

## 8. Invarianten und Garantiegrenzen

1. **I-ING-1** Gleiche Bytes und gleiche `ChunkConfig` ⇒ gleiche Chunks.
2. **I-ING-2** Kein Chunk überschreitet die Wort-Obergrenze, für jede Schrift.
3. **I-ING-3** Jeder Chunk trägt `heading_path` (≤ 6) und `section_id`; seine Spanne zeigt auf seinen Text.
4. **I-ING-4** Binärformate werden nur im Worker geparst; der Worker erhält Bytes, nie einen Pfad.
5. **I-ING-5** Verworfener Inhalt erzeugt eine Warnung.

**Garantiegrenzen:** Der Worker isoliert Abstürze und Speicherexplosionen, nicht die Ausnutzung eines Parserfehlers (`W-124`). Unter Windows gilt nur das Zeitlimit, kein Speicherlimit. Unsichtbarer PDF-Text (Render-Modus 3, weiß auf weiß) wird nicht erkannt.

## 9. Öffentliche API

```rust
pub fn chunk_document(req: &IngestRequest<'_>, cfg: &IngestConfig) -> Result<IngestOutput, IngestError>;
pub struct Chunk { pub index: u32, pub section_id: String, pub heading_path: Vec<String>,
                   pub page: Option<u32>, pub span: Range<usize>, pub text: String }
pub mod worker { pub fn serve<R: Read, W: Write>(r: R, w: W) -> Result<(), IngestError>;
                 pub fn call(exe: &Path, req: &IngestRequest<'_>, limits: &IngestLimits)
                     -> Result<IngestOutput, IngestError>; }
```

Dazu `pub fn detect_injection(text: &str) -> bool`. Alle übrigen Module werden `pub(crate)`. Ziel höchstens 15 `pub fn` (HEAD 111).

## 10. Umsetzungsschritte

### Vorrang: Rev. 14 (Produktspezifikation, 13.12.2026)

Diese Schritte gehen den übrigen Schritten in §10 vor (`D-168`, SPEC §11). Test zuerst. Status: alle offen.

- **Phase 3.** `D-159`: Schritt 2 auf PS §6.3 umstellen (Überschriften 1–3 hart, Ziel 1.000, Maximum 2.000, Zusammenlegen unter 200 Zeichen). Golden-Tests. **Erledigt 13.12.2026.**
- **Phase 3.** Reihenfolge TXT/Markdown, PDF, DOCX; Größenlimits (IG-1) vor dem Anbinden an CLI und MCP; eine Quelle je Commit-Batch.
- **Phase 3.** E-Mail, RST, LaTeX, Archive, PII und Hintergrund-Worker ruhen.

Ein Schritt = ein Commit, Test zuerst. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen.

Erledigte Schritte (1, 6) stehen nur in §15; die Tabelle listet ausschließlich offene Schritte.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe |
| --- | --- | --- | --- | --- | --- |
| 2 | `F0.4` | Chunker v1 in `chunk.rs` (IG-4, IG-5, IG-6): Wörter, `heading_path`, `section_id`, echte Spannen; `engine/src/chunker` existiert nicht mehr | `cjk_chunk_respects_max` (rot: 2 457 Token), `repeated_paragraph_span` (rot: erste Fundstelle) | Golden grün, `chunk_cfg_version = 1` | L |
| 7 | `F0.6` | `types`-Kante, `DocId`/`ContextChunk` ersetzen (IG-9), `IngestError -> ContextraError` mit `ErrorClass` | Übersetzungstest je Variante (rot: fehlt) | keine Doppeltypen | M |
| 8 | `F2.1` | Grenzen (IG-1, IG-2, IG-3, IG-7): ein ZIP-Leser mit allen Limits, PDF-Stream-Vorprüfung, Warnungen statt `if let Ok` | `pdf_flate_bomb_is_limit_error` (rot: `NoExtractableText` nach 1,3 GB), `zip_ratio_enforced` (rot: angenommen) | Grenzwerte nach SPEC oder Registeränderung freigegeben | M |
| 4 | `F2.1` | Worker-Protokoll (IG-8) mit Zeit- und Speicherlimit | `worker_killed_marks_document_failed`, `worker_timeout_reaps_child` (rot: Modul fehlt) | grün auf drei OS | M |
| 9 | `F2.1` | Normalisierung NFC und Sprache `de\|en\|und`; Feature `pii` mit Prüfziffern; Injection-Erkennung aus `mcp` übernehmen | `nfc_and_nfd_give_same_chunks` (rot), IBAN/Luhn-Tabellentest (rot) | SPEC §7.2 erfüllt | M |
| 5 | `F2.1` | Fuzz-Lockfile, nur Targets der vorhandenen Parser, CI baut sie | CI-Job `fuzz-build` (rot: fehlt) | baut | S |
| 3 | `F2.1` | Abnahme PDF/DOCX über die Fassade | `E2E-0` (rot: `BX-01`) | grün | S |

Reihenfolge: 2, 7, 8, 4, 9, 5, 3. Schritt 8 (IG-1) muss vor jedem Anschluss an `mcp` oder `cli` liegen. Die Nummern 1 bis 5 behalten ihre Bedeutung, weil andere Pläne sie nennen.

## 11. Teststrategie

- Golden-Tests für Chunk-Grenzen je Format.
- Property-Tests: Obergrenze je Chunk über beliebige Unicode-Eingaben; Spanne zeigt auf den Text; Determinismus.
- Bomben-Tests mit kleinen Grenzen (Sekunden statt Gigabytes).
- Worker-Tests mit einem Test-Binary, das absichtlich abstürzt, hängt oder Müll sendet.
- Fuzz: Build in CI, Laufzeit nächtlich.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| Tests | `cargo test -p contextra-ingest --locked --features all-formats` | grün | grün (1.97.0) |
| Bombe | Schritt 8, einmal ohne Prüfung rot laufen lassen (R-12) | `LimitExceeded` | rot (IG-1) |
| Ingest Markdown | Bench auf R1 | ≥ 2 000 Chunks/s (Ziel) | ungemessen |
| Ingest PDF-Text | Bench auf R1 | ≥ 200 Seiten/s (Ziel) | ungemessen |
| `E2E-0` | Release-Binary | grün | nicht ausgeführt |
| Advisories | `cargo deny check advisories` | grün | rot laut Inventar §5, nicht nachgeprüft |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| `lopdf` erlaubt keine Vorprüfung der Stream-Größe | IG-1 nur durch Worker-Limit gedeckt | PDF nur unter Unix freigeben, bis ein Job Object existiert |
| Neue Chunk-Grenzen ändern Bestände | Neu-Chunking beim nächsten `upsert` | vor 1.0 gewollt (`D-92`) |
| Worker-Start je Datei bremst | Durchsatz sinkt | messen; erst dann Wiederverwendung je N Dokumente |
| Grenzen nach SPEC (1 GiB entpackt) über Worker-Limit 512 MiB | Abbruch durch OOM statt typisiertem Fehler | Registereintrag mit abgestimmten Werten |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-engine` | `IngestChunk.section_id` wird aus `Chunk.section_id` gefüllt; `heading_path` für Packer und BM25-Feld (Schritt 2) | `crates/contextra-engine/PLAN.md` §14 |
| `contextra` | Feature `ingest`, Weiterreichen von `worker::serve`, Re-Export der Erkennung (Schritte 2, 4, 9) | `crates/contextra/PLAN.md` §14 |
| `contextra-mcp` | übernimmt die Erkennung statt eigener Muster (Schritt 9) | `crates/contextra-mcp/PLAN.md` §14 |
| `contextra-cli` | `ingest-worker` und `ingest` über die Fassade (Schritt 4) | `crates/contextra-cli/PLAN.md` §14 |
| `contextra-types` | `ContextraError`, `ErrorClass`, Kennungen (Schritt 7) | `crates/contextra-types/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 11.12.2026 | `246e8fd` | Implementierungsspezifikation neu gefasst: Befunde IG-1…IG-11, Schritte 6…9, Reihenfolge; Gegenzeilen in `engine` und `types` §14; kein Code geändert | D-139, D-50 |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-139 |
| 11.12.2026 | – | Schritt 6 (`F0.6`): `Tabular`/`Structured`-Chunker samt Optionen, `stubs.rs` mit `#[path]`, `FallbackChunker`, `SafeZipReader`, `tests/ole_support`, Strukturfixtures, CSV/JSON-Benches und `MODULE.md` entfernt; Formate ohne Strategie fallen auf `prose`; Kopfkommentare Ring 2; `README.md` neu (netto −3 000 Zeilen) | D-139 |
| 10.12.2026 | `bf3383491` | Schritt 1 (`F0.6`): Member, Ring 2, Nicht-1.0-Formate samt Tests und Fuzz-Targets entfernt; `zip`/`lopdf` auf gepatchte Versionen; verschluckte Fehler und `allow(indexing_slicing)` im Produktionscode beseitigt | D-139, D-108 |
| 2026-12-13 | c66c4cdf1 | Abschnitt „Vorrang: Rev. 14“ in §10 ergänzt (`docs/PRODUKTSPEZIFIKATION.md`); nur Planänderung, kein Code. | `D-168` |
| 13.12.2026 | – | `D-159`: neues Modul `sections` (zeichenbasiert, PS §6.3) als Produktpfad, Golden-Tests `sections_golden`. Die tokenbasierten Strategien `prose`/`paged`/`email` haben keinen Produktaufrufer mehr; Entfernen ist offen | D-159 |
