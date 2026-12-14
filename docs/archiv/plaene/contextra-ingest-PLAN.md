<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-ingest`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-ingest` (`crates/contextra-ingest`) |
| Ring/Klasse | 2 / A |
| Disposition | umbauen (`D-139`), Chunker neu gefasst durch `D-159`, Anbindung durch `D-160` |
| Stand | 13.12.2026, `HEAD 84b1f1294` |
| Messbasis | **Gepinnte Toolchain Rust 1.89.0** (`rustc 29483883e`). Installiert über conda-forge, weil `static.rust-lang.org` gesperrt ist (Weg in §12). `cargo test -p contextra-ingest --locked --features all-formats`: **137 Tests grün** (40 Unit, 97 Integration). `cargo fmt --check` sauber. Zero-Panic-Gate (`--lib`, `-F` auf die sieben Lints) sauber. Eine Wegwerf-Probe (nicht eingecheckt) belegt IG-12 und IG-14. |
| Nicht ausgeführt | `clippy --all-targets`, `tests/arch`, Fuzz, Benchmarks, Abdeckungsmessung, Mutationstests, Windows/macOS, `E2E-0`, `cargo deny`. IG-1 stammt aus der Messung vom 11.12.2026 (Rust 1.97.0) und wurde heute nicht wiederholt. |
| Reifegrad | Extraktion läuft; die Fassade ruft das Crate (`contextra::ingest_path`), aber **parst PDF und DOCX im Hauptprozess**; Ressourcengrenzen greifen für PDF nicht |
| Entscheidungen | D-139, D-159, D-160, D-50, D-51, D-61, E-57; neue Vorschläge ED-ING-01…09 (§10) |
| Befunde | `W-124`, `BX-01`, `FA-03`, `A-19`, IG-1…IG-19 |
| SPEC | §7.2, §7.3, §11 |

## 2. Zweck und Abgrenzung

Aus Dateibytes werden deterministisch **Abschnitte** (Chunks): Format erkennen, Text und Struktur extrahieren (TXT, Markdown, PDF, DOCX; E-Mail ruht), normalisieren, nach PS §6.3 schneiden. Das Crate besitzt den **einzigen** Chunker und den Protokollteil des Worker-Prozesses `contextra ingest-worker`.

**Nicht Aufgabe dieses Crates:**

- Dateisystem, Verzeichnislauf, Fortschritt, Fehlerliste, Wiederaufnahme, Hash-Vergleich je Datei (Fassade, `crates/contextra/src/ingest.rs`)
- Embedding, Schreiben in den Store, Commit-Batches
- Richtlinien für Prompt-Injection-Funde (`mcp`); hier nur reine Erkennung, und erst nach Phase 3
- HTML, MSG, Tabellenkalkulation, Präsentationen, ODF, OLE vor 1.0
- Sandbox (nach 1.0, `W-124`)

## 3. Ist-Stand

Gemessen am `HEAD 84b1f1294`: `src/` 12 399 Zeilen in 49 Dateien, 105 `pub fn`, `tests/` 4 322 Zeilen, 8 Fuzz-Targets (eigener Workspace ohne Lockfile).

**Zwei Chunker leben nebeneinander.** Der Produktpfad ist `sections::sections()` (zeichenbasiert, PS §6.3; 200 Zeilen, 8 Golden-Tests). `pipeline::ingest()` und der gesamte Baum `chunking/{prose,paged,email}` (rund 3 100 Zeilen ohne `markdown_parse` und `sentence`, grob aus Dateigrößen geschätzt) messen noch geschätzte Token und haben **keinen Produktaufrufer** mehr. `sections` leiht sich `markdown_parse` und `sentence` aus dem alten Baum.

**Fähigkeiten** (`D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| Baut im Workspace, gepinnte Toolchain | ✔ | ✔ | ✔ | – | heute gebaut und getestet (1.89.0) |
| Text, Markdown | ✔ | ✔ | ✔ | ✗ | `formats/text/` |
| PDF (Textebene) | ✔ | ◐ | ◐ | ✗ | ohne Speichergrenze (IG-1), im Hauptprozess (IG-13) |
| DOCX | ✔ | ◐ | ✔ | ✗ | `formats/docx/`; Grenzen nur teilweise wirksam (IG-2) |
| Abschnitts-Chunker PS §6.3 | ✔ | ◐ | ✔ | ✗ | `sections.rs`; Überschriftenlänge unbegrenzt (IG-12), Pfad nicht eindeutig (IG-14) |
| Grenzen nach SPEC §7.2 | ✔ | ◐ | ◐ | – | IG-2, IG-3 |
| Normalisierung NFC, Sprache | ✔ | ✗ | ✗ | – | kein `unicode-normalization` im Crate; nur Steuerzeichenfilter |
| Worker-Prozess | ✔ | ✗ | ✗ | – | kein Modul; `cli` kennt nur den Plan |
| PII-Markierung, Injection-Erkennung | ✔ | ✗ | ✗ | – | ruht bis nach Phase 3 (`D-168`) |
| Fuzz in CI | ✔ | ✗ | ✗ | – | Targets existieren, `ci.yml` baut sie nicht |

**Befunde** (Sev: P1 Sicherheit/Datenverlust, P2 falsches Verhalten, P3 Wartbarkeit). IG-1…IG-11 stammen aus dem Plan vom 11.12.2026; IG-4…IG-6 sind durch `D-159` überholt.

| ID | Sev | Befund | Beleg |
| --- | --- | --- | --- |
| IG-1 | P1 | Eine PDF von 612 KB (ein Flate-Stream mit 600 MiB) treibt den Prozess auf 1,34 GB RSS, bevor „kein Text“ gemeldet wird. `max_decompressed_bytes` gilt für PDF nicht; `lopdf::Document::load_mem` läuft ohne Grenze. | `formats/pdf/mod.rs:71`; Probe 11.12. |
| IG-2 | P2 | `validate_zip_archive` hat keinen Produktionsaufrufer. `SafeArchive::new` prüft fest 10 000 Einträge (`archive.rs:39`) und ignoriert `IngestLimits`; `max_compression_ratio` wirkt nie. | `safe/archive.rs`, `safe/opc.rs` |
| IG-3 | P2 | Startwerte weichen von SPEC §7.2 ab: Eingabe 16 MiB statt 256, entpackt 128 MiB statt 1 GiB, Tiefe 3 statt 8, Chunks 4 096 statt 50 000. Die SPEC widerspricht sich selbst (Eingabe 256 MiB bei Worker-Rahmen höchstens 64 MiB; entpackt 1 GiB bei Worker-Speicher 512 MiB). | `limits.rs`, `docs/spec/04-ingest-abruf.md` |
| IG-4 | überholt | Fensterbreite im Token-Chunker. Der Produktpfad zählt Zeichen; Probe E: 5 000 CJK-Zeichen ergeben 5 Abschnitte, der größte hat 1 000 Zeichen. Der Fehler bleibt nur im toten Alt-Baum. | `sections.rs` `hard_split`; Probe |
| IG-5 | überholt | Wörter 300/450/60 sind durch Zeichen 1 000/2 000/200 ersetzt (`D-159`). | `D-159`, `sections.rs` |
| IG-6 | entfällt | Spannen per Textsuche gehören zum Alt-Chunker; `Section` trägt keine Spanne (ED-ING-02). | `chunking/mod.rs` |
| IG-7 | P2 | Verschluckte Fehler: nicht dekodierbarer XML-Text wird verlustbehaftet übernommen; defekte `docProps/core.xml` verschwindet ohne Warnung. | `safe/xml.rs`, `formats/docx/mod.rs` |
| IG-8 | P2 | `catch_unwind` ist die einzige Isolation. Die Profile `release-dist`/`release-abort` bauen mit `panic = "abort"`; Stapelüberlauf und Speichermangel fängt es nie. | `registry.rs:85`, `formats/pdf/mod.rs:71`, Wurzel-`Cargo.toml` |
| IG-9 | P3 | Eigene Typen `DocId`, `ContextChunk` neben `types`; die Kante ist erlaubt, wird nicht genutzt. | `chunking/types.rs` |
| IG-10, IG-11 | – | behoben (Schritt 6) | §15 |
| IG-12 | P2 | **Überschriften sind unbegrenzt lang.** Eine Überschrift mit 100 000 Byte ergibt einen `heading_path` von 100 000 Byte (Probe B). Die Fassade macht daraus die `section_id`; der Store lehnt Werte über `u16::MAX` ab (`record.rs:288-290`). In der Fassade steht `col.upsert(write).await?` ohne Einzelfall-Behandlung: **eine Datei bricht den ganzen Lauf ab** (aus dem Code gelesen, Ende-zu-Ende nicht nachgestellt). | Probe B; `contextra/src/ingest.rs`; `store/src/record.rs` |
| IG-13 | P2 | **Die Fassade parst PDF und DOCX im Hauptprozess** (`registry.extract` in `ingest.rs::extract`). Das verletzt I-ING-4 und macht IG-1 und IG-8 über `ingest_path` erreichbar. Die Fassade kennt außerdem `ExtractorRegistry`, `ExtractContext`, `ResourceBudget`, zweimal `IngestLimits::default()` und `CHUNKER_VERSION`. | `contextra/src/ingest.rs` |
| IG-14 | P3 (latent) | **Gleiche Überschrift zweimal unter demselben Elternpfad** ergibt zwei Abschnitte mit identischem `heading_path` (Probe D) und damit dieselbe `section_id` (`heading_path.join(" > ")`). Heute folgt daraus kein falsches Ergebnis: `engine/src` reicht `section_id` nur durch (`grep`), das „Zusammenführen derselben `section_id`“ aus `D-52` ist nicht implementiert. Sobald es kommt, würde es fremde Abschnitte verbinden. | Probe D; `ingest.rs::document`; `D-52` |
| IG-15 | P3 | `MAX_CHARS = 2 000` wirkt im Produktpfad nur als Zusammenlegungsgrenze (Teilung schneidet bei 1 000). Gewollt, aber ohne Property-Test. | `sections.rs::emit`; Probe B, E |
| IG-16 | P3 | **Kommentar-Hygiene.** 34 von 49 Dateien tragen denselben inhaltsleeren Kopf („Komponente von `contextra-ingest` … Stellt Parser-, Extraktions- oder Hilfsfunktionen … bereit“). 46 Dateien haben `FILE-CONTEXT` mit `STAND: TS:2026-10-31`, 30 den Marker `WP M2/M3`, 46 ASCII-Umschrift („fuer“, „unvollstaendig“). | `grep` über `src/` |
| IG-17 | P3 | `CHUNKER_VERSION` liegt in der Fassade, nicht beim Chunker, der sie erhöhen muss. Kein Test macht eine Grenzänderung ohne Versionssprung rot. | `ingest.rs:29` |
| IG-18 | P3 | Fehler erreichen die Fassade als `String` (`e.to_string()`); es gibt keine stabilen Ursachencodes für `SkippedFile.reason`. | `ingest.rs::extract` |
| IG-19 | P3 | Kein Abdeckungsmaß, kein Mutationstest für `sections`, `limits`, `canonical`; `mutants-guarantees.toml` hat keinen Ingest-Eintrag; Fuzz-Targets werden in CI nicht gebaut. | `ci.yml`, `mutants-guarantees.toml` |

Weiter offen aus `docs/fehlerinventar.md` §5: `ttf-parser` (unmaintained, über `lopdf`) und das `serde_json`-Update; heute nicht nachgeprüft.

### SPEC-HO (Einarbeitung 14.12.2026)

Original: `docs/research/spec-haertung-optimierung.md` (informativ, Rang 7).

| Paket | E | C | T | M |
| --- | --- | --- | --- | --- |
| A3/3 (15) | – (wartet auf Entscheidung) | ✗ | ✗ | – |

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | – | `types`; `sys` nur nach Freigabe | `ContextraError`, `ErrorClass`; Speicherlimit im Worker |
| Nutzer | `contextra` (Features `fmt-pdf`, `fmt-docx` fest an) | `contextra` | `D-141`, `D-160`; `cli` erreicht den Worker über die Fassade |

**Extern:** `serde`, `serde_json`, `thiserror`, `blake3`, `unicode-segmentation`; je Feature `lopdf`, `zip`, `quick-xml`, `mail-parser`, `encoding_rs`. Neu: `unicode-normalization` (steht in `[workspace.dependencies]`, fehlt in diesem Manifest).

**Kantenfragen (alle brauchen eine Rückfrage, §10):**

- `cli` darf nicht von `ingest` abhängen. `ingest-worker` ruft deshalb eine Fassadenfunktion, die an `worker::serve` weiterreicht.
- `setrlimit` braucht `unsafe` und liegt in `contextra-sys` (`posix.rs` nutzt `getrlimit`/`setrlimit` heute nur für `RLIMIT_NOFILE`). Es fehlt eine Funktion für `RLIMIT_AS`. Vorschlag: neue Kante `ingest` → `sys` (Ring 2 → Ring 0, abwärts); das Kind begrenzt sich beim Start selbst. Das ändert `capabilities.toml` (`may_depend_on = ['contextra-types']` heute).
- Die Kante `contextra` → `ingest` steht bereits in `capabilities.toml` (Zeile 21).

## 5. Zielarchitektur

```
src/
  lib.rs          extract_sections(), CHUNKER_VERSION, IngestLimits, Section, IngestError, worker
  detect.rs       Magic Bytes + Endung
  limits.rs       ein Satz Grenzen, ein Budget (&mut, ohne Atomics)
  formats/        text/, pdf/, docx/, (email/ ruht)  -> DocumentIr
  safe/           archive.rs (ein Leser, alle Limits), xml.rs
  normalize.rs    NFC, Steuerzeichen, Sprache de|en|und
  sections/       mod.rs (Builder), markdown.rs, sentence.rs   (aus chunking/prose übernommen)
  worker.rs       serve(reader, writer), call(exe, request, limits)
```

Regeln:

1. **Grenze vor Arbeit.** Jede Grenze wird geprüft, bevor der Speicher belegt wird. PDF läuft **nur im Worker** mit `RLIMIT_AS`: `lopdf` erlaubt keine Vorprüfung der Stream-Größe (§13), die Worker-Grenze trägt.
2. **Binärformate nie im Hauptprozess.** PDF, DOCX und E-Mail gehen nur über den Worker; Text und Markdown laufen direkt. Die Fassade bietet keinen Weg daran vorbei.
3. **Ein Chunker, eine Einheit (Zeichen).** Harte Obergrenze 2 000 Zeichen je Abschnitt, auch ohne Leerzeichen.
4. **Jeder Abschnitt ist eindeutig adressierbar:** `heading_path` begrenzt, `ordinal` je harter Grenze (ED-ING-03).
5. **Löschen vor Bauen.** Der Token-Baum `chunking/{prose,paged,email}`, `pipeline.rs`, die `ResourceBudget`-Atomics, die Doppeltypen und alle nicht erreichbaren `pub fn` entfallen (Schritt 2).

Ablauf im Worker:

```
Eltern: Anfrage (Länge u32 LE, JSON-Kopf ≤ 64 KiB, dann Bytes) -> stdin
Kind:   RLIMIT_AS setzen, extract, Antwort (Länge u32 LE, JSON DocumentIr | Fehler) -> stdout
Eltern: Zeitlimit 60 s über recv_timeout (kein Instant::now); bei Ablauf kill + wait; Rahmenlänge vor Allokation prüfen
```

## 6. Datenformate und Persistenz

Keine Plattendateien. Zwei Werte wirken wie Formate, weil die Fassade und die Engine sie speichern:

- **`CHUNKER_VERSION`** (Start 1, künftig in diesem Crate, ED-ING-04): Jede Änderung, die Abschnittsgrenzen oder -texte verschiebt, erhöht sie; die Fassade liest alle Quellen neu ein (heute `"{CHUNKER_VERSION}:{blake3}"` als `source_hash`). Ein Golden-Test koppelt die Version an den BLAKE3 der Golden-Ausgabe: Wer die Ausgabe ändert, ohne die Version zu erhöhen, bekommt einen roten Test.
- **`heading_path` und `ordinal`** (ED-ING-03): höchstens 3 Ebenen (nur Überschriften 1 bis 3 setzen Grenzen), je Überschrift höchstens 200 Zeichen (an Zeichengrenze gekappt, Warnung), zusammen höchstens 1 024 Byte. Damit bleibt die Fassade weit unter `u16::MAX` (`store/src/record.rs`). `ordinal` zählt die harten Grenzen im Dokument (Überschrift, Seitenwechsel) ab 0.

Das Worker-Protokoll ist nicht persistent; Eltern und Kind sind dasselbe Binary.

## 7. Fehlerverhalten

| Fall | Verhalten | Test |
| --- | --- | --- |
| Grenze überschritten | `LimitExceeded { kind }`, kein Teilergebnis | je Grenze ein Test |
| Worker stirbt (Signal, OOM, Abort) | Fehler für dieses Dokument, Lauf geht weiter | `worker_killed_marks_document_failed` |
| Zeitlimit | Kind wird beendet **und** eingesammelt | `worker_timeout_reaps_child` |
| Antwort kaputt oder zu lang | `Protocol`, keine Allokation nach Fremdlänge | `oversized_frame_rejected` |
| Binärformat, kein Worker verfügbar | `WorkerRequired`, nie stilles Parsen im Hauptprozess | `binary_without_worker_is_refused` |
| Verschlüsselt, ohne Text | `Encrypted`, `NoExtractableText` | vorhanden |
| Teil defekt (Anhang, Seite, Metadaten, gekappte Überschrift) | Warnung im Ergebnis, nie still | `broken_core_xml_warns`, `long_heading_warns` |
| Panik im Textpfad | `ParserPanic` (nur bei `panic = "unwind"`) | vorhanden |
| Eine Datei scheitert beim Schreiben (Fassade) | Eintrag in `skipped`, Lauf läuft weiter | `one_bad_file_does_not_abort_run` |

## 8. Invarianten und Garantiegrenzen

1. **I-ING-1** Gleiche Bytes und gleiche Grenzen ⇒ gleiche Abschnitte, byte-identisch.
2. **I-ING-2** Kein Abschnitt überschreitet 2 000 Zeichen, für jede Eingabe und jede Schrift.
3. **I-ING-3** Jeder Abschnitt trägt `heading_path` (≤ 3 Ebenen, ≤ 1 024 Byte) und `ordinal`; sein Text ist nicht leer, frei von Steuerzeichen und in NFC.
4. **I-ING-4** Binärformate werden nur im Worker geparst; der Worker erhält Bytes, nie einen Pfad.
5. **I-ING-5** Verworfener oder gekappter Inhalt erzeugt eine Warnung.
6. **I-ING-6** Die Reihenfolge der Abschnitte folgt der Reihenfolge der Blöcke; `page` ist nie kleiner als bei dem Abschnitt davor.
7. **I-ING-7** Ein Dokument ohne Text ergibt eine leere Liste, keinen Fehler.

**Garantiegrenzen:** Der Worker isoliert Abstürze und Speicherexplosionen, nicht die Ausnutzung eines Parserfehlers (`W-124`). Unter Windows gilt nur das Zeitlimit, kein Speicherlimit. Unsichtbarer PDF-Text (Render-Modus 3, weiß auf weiß) wird nicht erkannt. Die Prozessisolation ersetzt keine Sandbox.

## 9. Öffentliche API

Ziel: höchstens 15 `pub fn` (HEAD 105). Alles andere wird `pub(crate)`; `#![deny(missing_docs)]` gilt für den Rest.

```rust
pub const CHUNKER_VERSION: u32 = 1;

pub struct SourceInput<'a> { pub bytes: &'a [u8], pub filename: Option<&'a str> }
pub enum WorkerMode { Process { exe: PathBuf }, Unavailable }          // Unavailable: nur Text und Markdown
pub struct IngestConfig { pub limits: IngestLimits, pub policy: ExtractPolicy, pub worker: WorkerMode }

pub struct Section { pub ordinal: u32, pub heading_path: Vec<String>, pub page: Option<u32>, pub text: String }
pub struct Extracted { pub format: FormatId, pub mime: &'static str, pub sections: Vec<Section>,
                       pub warnings: Vec<Warning> }

pub fn extract_sections(input: &SourceInput<'_>, cfg: &IngestConfig) -> Result<Extracted, IngestError>;

pub mod worker {
    pub fn serve<R: Read, W: Write>(r: R, w: W) -> Result<(), IngestError>;
    pub fn call(exe: &Path, input: &SourceInput<'_>, limits: &IngestLimits) -> Result<Extracted, IngestError>;
}

impl IngestError { pub fn code(&self) -> &'static str; }   // stabil, für SkippedFile.reason
```

`IngestError → ContextraError` mit `ErrorClass` in Schritt 7. Die Erkennung (`detect_injection`) kommt erst mit Schritt 9.

## 10. Umsetzungsschritte

Ein Schritt = ein Commit, Test zuerst, jeden neuen Test einmal absichtlich rot laufen lassen (R-12). Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. Phase 3 hat Vorrang (`D-168`): TXT/Markdown, PDF, DOCX; Größenlimits (IG-1) vor dem Anbinden an CLI und MCP. E-Mail, RST, LaTeX, Archive, PII und Hintergrund-Worker ruhen.

Erledigte Schritte (1, 6) stehen nur in §15; die Tabelle listet ausschließlich offene Schritte. Die Nummern behalten ihre Bedeutung, weil andere Pläne sie nennen; **Schritt 2 hat einen neuen Inhalt** (`D-159` hat den alten überholt), 10 bis 14 sind neu.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe |
| --- | --- | --- | --- | --- | --- |
| 10 | `F0.6` | **Ein Einstieg `extract_sections`** (ED-ING-05, IG-13 Teil, IG-17, IG-18): `CHUNKER_VERSION` und Limits wandern ins Crate; Fassade kennt keine Registry mehr; `IngestError::code()` | `facade_has_no_registry_knowledge` (Arch-Test, rot: `ingest.rs` importiert `registry`, `extractor`), `chunker_version_bound_to_golden` (rot: Konstante fehlt) | Verhalten unverändert (alle bisherigen Tests und Fassadentests grün) | S |
| 11 | `F2.1` | **Abschnitts-Härtung** (IG-12, IG-14, IG-15): Kappung der Überschriften, `ordinal`, Einzelfehler in der Fassade statt Laufabbruch | `huge_heading_is_capped` (rot: 100 000 Byte), `duplicate_heading_gets_distinct_ordinal` (rot: gleicher Pfad, kein Ordinal), `one_bad_file_does_not_abort_run` (rot: `?` bricht ab), `section_never_exceeds_max_chars` (Proptest) | I-ING-2, I-ING-3 durch Tests gedeckt | S |
| 4 | `F2.1` | **Worker-Protokoll** (IG-1, IG-8, IG-13): `worker.rs`, `sys::limit_address_space`, PDF/DOCX/E-Mail nur über `worker::call`; Fassade reicht `serve` weiter | `worker_killed_marks_document_failed`, `worker_timeout_reaps_child`, `oversized_frame_rejected`, `worker_never_receives_path`, `pdf_flate_bomb_is_limit_error` (rot: `NoExtractableText` nach 1,3 GB), `binary_without_worker_is_refused` | grün unter Linux; macOS ohne Speicherlimit; Windows nur Zeitlimit; **Rückfragen R-1, R-2 beantwortet** | L |
| 8 | `F2.1` | **Grenzen** (IG-2, IG-3, IG-7): ein ZIP-Leser mit allen Limits aus `IngestLimits`, ein Budget (`&mut`, ohne Atomics), Warnungen statt `if let Ok` | `zip_ratio_enforced` (rot: angenommen), `zip_entry_limit_from_limits` (rot: fest 10 000), `broken_core_xml_warns` (rot), `undecodable_xml_text_warns` (rot) | Grenzwerte nach Freigabe **R-3** | M |
| 2 | `F0.6` | **Rückbau Alt-Chunker** (ED-ING-01): `chunking/{prose,paged,email}`, `pipeline.rs`, `DocId`/`ContextChunk`, `fuzz_pipeline` und `bm_ingest` auf `extract_sections` umstellen; `markdown_parse` und `sentence` nach `sections/` | `ing_alt_chunker_absent` (Arch-Test nach dem Muster `ig10_…`, rot, solange die Pfade existieren) | `pub fn` ≤ 15; Golden unverändert; `CHUNKER_VERSION` unverändert | M (netto rund −3 100 Zeilen) |
| 7 | `F0.6` | **`types`-Kante**: `IngestError → ContextraError` mit `ErrorClass` (IG-9 Rest) | Übersetzungstest je Variante (rot: fehlt) | keine Doppeltypen | M |
| 14 | `F2.1` | **NFC** (ED-ING-08): `unicode-normalization` in das Manifest, Normalisierung vor dem Schneiden | `nfc_and_nfd_give_same_sections` (rot: Probe A, NFC und NFD ergeben verschiedene Abschnitte; aus dem Code gelesen, Lauf nicht abgewartet), Proptest über zufällige Kombinationszeichen | I-ING-3 | S |
| 12 | – | **Kommentar-Hygiene** (IG-16, ED-ING-09), kein Verhalten | `ing_no_comment_boilerplate` (Arch-Test, rot: 34 Dateien) | 0 Treffer; `missing_docs` auf `deny` | M |
| 13 | `F2.5` | **Abdeckung und Mutation** (IG-19, §11): Messweg, Schwellen, Ingest-Einträge in `mutants-guarantees.toml`, Realdateien-Korpus | Gate `ingest_coverage` (rot: unter Schwelle, einmal absichtlich) | Schwellen erreicht | M |
| 5 | `F2.1` | **Fuzz-Lockfile**, nur Targets vorhandener Parser, CI baut sie | CI-Job `fuzz-build` (rot: fehlt) | baut | S |
| 3 | `F2.1` | **Abnahme PDF/DOCX** über die Fassade | `E2E-0` (rot: `BX-01`) | grün | S |
| 9 | `F2.1` | **Ruht bis nach Phase 3:** Sprache `de\|en\|und`, Feature `pii` mit Prüfziffern, Injection-Erkennung aus `mcp` | `language_detects_de_en_und`, IBAN/Luhn-Tabellentest (rot) | SPEC §7.2 erfüllt | M |
| 15 | SPEC-HO A3/3 | **wartet auf Entscheidung**: je nach `contextra` Schritt 6 liefert der Chunker den Index aus der Position bzw. über `Chunks::try_new`; die Chunk-ID hängt von `chunk_index` ab (`chunking/meta.rs`), bestehende IDs dürfen sich nicht ändern | `chunk_ids_stay_stable` (Golden), `chunk_index_is_dense` | `cargo test -p contextra-ingest --locked` | S |

**Reihenfolge: 10, 11, 4, 8, 2, 7, 14, 12, 13, 5, 3, 9.** Begründung: Schritt 11 ist klein, unabhängig und behebt einen echten Laufabbruch (IG-12). Schritt 4 schließt den P1-Befund IG-1 und braucht Schritt 10 (ein Einstieg). Schritt 8 ist unabhängig von den Rückfragen R-1 und R-2. Schritt 2 vor 12 und 13, damit weder Kommentare noch Abdeckung auf Code zielen, der gelöscht wird.

### Entscheidungen und Rückfragen

**Entscheidungen dieses Plans.** Sie stehen hier als Vorschläge mit Begründung. Eine Kennung im Register (`docs/entscheidungen/`) vergibt das Register selbst; der Eintrag braucht eine Rückfrage (R-4), weil die Dateien geschützt sind.

| Nr. | Entscheidung | Begründung in einfachen Worten | Verworfen |
| --- | --- | --- | --- |
| ED-ING-01 | **`sections` ist der einzige Chunker.** Der Token-Baum und `pipeline.rs` entfallen samt ihren Tests. | `D-159` hat die Regeln ersetzt; der Alt-Baum hat keinen Aufrufer, kostet rund 3 100 Zeilen Pflege und trägt den toten Fehler IG-4. | Beide behalten: zwei Wahrheiten, ein Fehler wird im falschen gefixt. |
| ED-ING-02 | **Keine Spanne im Abschnitt.** | PS §6.3 verlangt Pfad, Index, Seite, Quelle, Hash, keine Byte-Position. Abschnitte entstehen aus Überschriftenzeilen plus Absätzen mit `\n\n` und bereinigtem Text; eine Spanne in die Quelle wäre eine Behauptung ohne Beleg. IG-6 entfällt damit. | Spannen nachträglich per Textsuche: falsch bei Wiederholungen. |
| ED-ING-03 | **Abschnitte bekommen `ordinal`; Überschriften und Pfad sind begrenzt** (200 Zeichen, 3 Ebenen, 1 024 Byte). | Ohne Grenze bricht eine Datei mit riesiger Überschrift den Lauf (IG-12); ohne Ordinal sind gleich benannte Abschnitte nicht unterscheidbar (IG-14). `section_id` bleibt der Pfad, weil die Engine ihn als Anzeige nutzt. | `ordinal` in die `section_id`: verschmutzt Anzeige und BM25-Feld. |
| ED-ING-04 | **`CHUNKER_VERSION` lebt im Ingest-Crate und ist an die Golden-Ausgabe gebunden.** | Wer die Grenzen ändert, muss die Version erhöhen; sonst bleiben alte Bestände still falsch. Ein Test erzwingt das. | Version in der Fassade: der Änderer sieht sie nicht. |
| ED-ING-05 | **Ein Einstieg `extract_sections`, Fassade ohne Kenntnis von Registry und Budget.** | Weniger Oberfläche (Ziel ≤ 15 `pub fn`), eine Stelle für Limits, eine Stelle, die den Worker erzwingt. | Registry weiter exportieren: die Fassade kann den Worker umgehen. |
| ED-ING-06 | **Binärformate nur im Worker; Speicherlimit über `contextra-sys`.** | Nur ein eigener Prozess kann einen 600-MiB-Stream abfangen; in-process gibt es keine Grenze (`lopdf`). Ohne Kante zu `sys` bleibt nur Sperren. | Prozessgröße von außen abfragen: zu langsam. |
| ED-ING-07 | **Fehler haben stabile Codes** (`IngestError::code()`), die Fassade zeigt sie in `skipped`. | Die Fassade parst heute Text; Meldungen ändern sich, Codes nicht. | `to_string()` weiterreichen. |
| ED-ING-08 | **NFC im Crate vor dem Schneiden (Phase 3); Sprache, PII, Injection ruhen.** | NFD-Dateien (macOS, manche PDF) sonst nicht auffindbar mit NFC-Anfrage. Der Rest ist laut `D-168` zurückgestellt. | Alles in Phase 3: widerspricht dem Vorrang. |
| ED-ING-09 | **Test- und Kommentarregeln aus §11 sind Gates** (Arch-Test, `missing_docs`, Abdeckung). | Regeln ohne Gate verfallen; der Boilerplate entstand ohne eines. | Nur Richtlinie. |

**Rückfragen vor dem betroffenen Schritt** (CLAUDE.md: Produktentscheidung, Datenverlustrisiko, geschützte Dateien):

| Nr. | Frage | Empfehlung | Betrifft |
| --- | --- | --- | --- |
| R-1 | Soll `ingest_path` PDF **bis zum Worker** ablehnen (typisierter Hinweis in `skipped`), obwohl `D-160` PDF vorsieht? DOCX bliebe erlaubt, weil Eingabegrenze und deklarierte Größe greifen. | Ja, PDF sperren. Ein präparierter Ordner kann sonst den Prozess mit 1,3 GB belasten (IG-1). | Schritt 10/4, Produktverhalten |
| R-2 | Kante `ingest` → `sys` in `capabilities.toml` und neue `unsafe`-Funktion in `sys` für `RLIMIT_AS`? | Ja; Ring 2 → Ring 0 zeigt nach unten, `unsafe` bleibt in der Insel. | Schritt 4, `capabilities.toml` |
| R-3 | SPEC §7.2 festlegen (heute widersprüchlich): Eingabe 32 MiB (Rahmen 64 MiB), entpackt 256 MiB, Chunks 50 000, Verhältnis 100:1, Einträge 10 000, Verschachtelung 8, XML-Tiefe 256, Zeit 60 s, Worker-Adressraum aus Messung (Start 1 GiB statt 512 MiB). **Alle Zahlen sind H**, Schritt 4 und 8 messen sie. | Zustimmen und nach der Messung im Register festschreiben | Schritt 8, `docs/spec/04-ingest-abruf.md` |
| R-4 | ED-ING-01…09 als Einträge im Register führen? | Ja, nach R-1 bis R-3 | `docs/entscheidungen/` |

**Bericht (CLAUDE.md, „Berichten“).** *Geändert:* nur diese Datei. *Geprüft:* Build, 137 Tests, `fmt`, Zero-Panic-Gate unter 1.89.0; Probe zu `sections` (Fälle B bis H). *Nicht geprüft:* siehe §1 „Nicht ausgeführt“. *Offen:* alle Schritte in §10, R-1 bis R-4.

## 11. Teststrategie

**Schichten.** Jede Schicht prüft etwas, das die darüber nicht prüft:

1. **Unit-Tests** je Modul im `#[cfg(test)]`-Block (heute 40): Grenzfälle, Fehlerpfade, jede `LimitKind`-Variante.
2. **Golden-Tests** für Abschnittsgrenzen je Format (`sections_golden`, 8 Tests). Die Golden-Ausgabe ist an `CHUNKER_VERSION` gebunden (ED-ING-04).
3. **Property-Tests** (`proptest`): I-ING-1 (Determinismus über zwei Läufe), I-ING-2 (Obergrenze, beliebiges Unicode inklusive CJK ohne Leerzeichen, 100-KB-Überschriften), I-ING-3 (NFC, keine Steuerzeichen), I-ING-6 (Reihenfolge, Seite monoton), Verlustfreiheit (jedes Nicht-Leerzeichen der IR taucht in genau einem Abschnitt auf, außer bei Warnung).
4. **Limit-Tests** mit kleinen Grenzen (Sekunden statt Gigabytes), je Grenze ein Test, einmal ohne Prüfung rot (R-12).
5. **Worker-Tests** mit einem Test-Binary, das absichtlich abstürzt, hängt, Müll oder eine überlange Länge sendet. Das Binary ist ein `[[bin]]` mit `required-features = ["test-utils"]` (Name steht bereits in `check-cfg`); das Feature darf nie in den Release-Baum der Fassade gelangen (CI prüft das).
6. **Realdateien**: Heute entstehen Fixtures zum Teil im Test (`tests/docx_support/mod.rs`, `tests/fixtures/chunk_prose/mod.rs`). PS §6.3 verlangt für PDF und DOCX „eigene Tests mit echten Dateien“. Korpus `tests/fixtures/real/`, klein und lizenzfrei: je drei PDF (Fließtext, mehrseitig mit Gliederung, verschlüsselt) und DOCX (Überschriften, Tabelle, Fußnote) aus echten Erzeugern, mit Golden-Ausgabe.
7. **Fuzz**: Build in CI (Schritt 5), Laufzeit nächtlich. `fuzz_pipeline` und `fuzz_support` folgen dem Einstieg (Schritt 2).
8. **Abnahme**: `E2E-0` gegen das Release-Binary.

**Abdeckung und Mutation (Schritt 13).** Es gibt heute kein Maß. Vorschlag (H, nach der ersten Messung anpassen): Zeilenabdeckung des Produktionscodes ≥ 85 % je Modul, `sections`, `limits`, `safe/*`, `worker` ≥ 95 %. Messweg: `cargo llvm-cov` (Verfügbarkeit in dieser VM nicht geprüft; braucht die `llvm-tools` der Toolchain, die conda-forge getrennt führt). Mutationstests mit `cargo-mutants` für `sections`, `limits`, `safe/archive`, `worker` über Einträge in `mutants-guarantees.toml` (heute kein Ingest-Eintrag). Ein überlebender Mutant in einer Grenzprüfung ist ein fehlender Test.

**Regeln für Tests.**

- Kein Test wird abgeschwächt, ignoriert oder in seinen Grenzen angehoben, damit er grün wird. Die Tests des Alt-Chunkers (`chunk_prose_*`, `chunk_paged_*`, `chunk_email_tests`, Teile von `contract_tests`) entfallen **zusammen mit dem Code, den sie prüfen**, nicht durch Abschwächen. Vor dem Löschen wird je Datei geprüft, ob sie auch `sections` oder die Extraktoren berührt; solche Fälle wandern in `sections_golden` oder die Extraktor-Tests.
- Test-Namen beschreiben das Verhalten (`huge_heading_is_capped`), nicht die Funktion.
- `#![allow(...)]` nur im Testmodul und nur für `unwrap`, `expect`, `indexing_slicing`, `panic`.

**Kommentar-Hygiene (Schritt 12, ED-ING-09).**

- Moduldoc (`//!`): 1 bis 3 Sätze Zweck, danach nur Invarianten, die **dieses** Modul betreffen. Keine Sätze, die für jede Datei gelten („Zero-Panic“ steht in `lib.rs` und im Workspace-Lint).
- Entfernen: den Kopf „Komponente von …“ (34 Dateien), `FILE-CONTEXT`, `STAND: TS:`, `WP M2/M3` (Historie gehört in Git und §15), `// ZWECK`/`// INVARIANTEN`-Doppelungen.
- Sprache Deutsch mit echten Umlauten (ä, ö, ü, ß) statt „ae/oe/ue“ (46 Dateien).
- Jedes `pub`-Element trägt `///` mit *Was* und, wo nicht offensichtlich, *Warum*; Kommentare im Code erklären das Warum, nie das Was. Der Verweis auf Normstellen (`D-159`, `PS §6.3`) steht dort, wo die Zahl herkommt (`TARGET_CHARS`).
- Gate: `ing_no_comment_boilerplate` im Arch-Test (Muster `ig10_…`) verbietet die genannten Marker; `#![deny(missing_docs)]` nach Schritt 2.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| Tests | `cargo test -p contextra-ingest --locked --features all-formats` | grün | **grün (1.89.0)**, 137 Tests |
| Format | `cargo fmt -p contextra-ingest -- --check` | sauber | sauber |
| Zero-Panic | `cargo clippy -p contextra-ingest --lib --locked --features all-formats -- -F clippy::unwrap_used -F clippy::expect_used -F clippy::panic -F clippy::indexing_slicing -F clippy::todo -F clippy::unimplemented -F clippy::unreachable` | sauber | **sauber** |
| Clippy | `cargo clippy -p contextra-ingest --all-targets --locked --features all-formats -- -D warnings` | sauber | nicht ausgeführt |
| Arch | `cargo test -p contextra-arch-tests --locked` | grün | nicht ausgeführt |
| Bombe | Schritt 4, einmal ohne Prüfung rot (R-12) | `LimitExceeded` | rot (IG-1), Messung 11.12. |
| Ingest Markdown | Bench auf R1 (`bm_ingest`, nach Schritt 2 auf `extract_sections`) | ≥ 2 000 Chunks/s (Ziel) | ungemessen |
| Ingest PDF-Text | Bench auf R1 | ≥ 200 Seiten/s (Ziel) | ungemessen |
| Abdeckung | Schritt 13 | ≥ 85 % (H) | ungemessen |
| Fuzz-Build | CI-Job `fuzz-build` (Schritt 5) | baut | fehlt |
| `E2E-0` | Release-Binary | grün | nicht ausgeführt |
| Doku | `python3 tools/docs_consistency.py` | grün | siehe §15, Lauf nach dieser Änderung |
| Advisories | `cargo deny check advisories` | grün | rot laut Inventar §5, nicht nachgeprüft |

**Toolchain ohne `static.rust-lang.org`** (heute so gebaut; `crates.io` und `conda.anaconda.org` sind in der Allowlist):

```sh
curl -sSL -o mm.tar.bz2 https://conda.anaconda.org/conda-forge/linux-64/micromamba-2.10.0-0.tar.bz2
mkdir mm && tar -xjf mm.tar.bz2 -C mm
MAMBA_ROOT_PREFIX=/tmp/mamba mm/bin/micromamba create -y -n rust -c conda-forge "rust=1.89"
export PATH=/tmp/mamba/envs/rust/bin:$PATH CARGO_HOME=/tmp/cargo-home
rustc --version   # rustc 1.89.0 (29483883e 2025-08-04)
```

`current_repodata.json` führt nur die jeweils neueste Version; die Version 1.89 findet nur `micromamba` über den vollen Index. Die VM hat einen Kern und 4 GB RAM: der erste Testbau brauchte hier rund fünf Minuten (zwei Aufrufe). Ein Bash-Aufruf endet nach 300 Sekunden und beendet Hintergrundprozesse, daher `timeout 285 cargo …` wiederholen; Cargo setzt dort fort, wo es stand. `rust-toolchain.toml` bleibt unberührt; es zählt die `rustc`-Version auf dem `PATH`.

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| `lopdf` erlaubt keine Vorprüfung der Stream-Größe | IG-1 nur durch Worker-Limit gedeckt | PDF nur unter Linux freigeben, bis ein Job Object (Windows) und ein macOS-Pfad existieren |
| Kante `ingest` → `sys` wird abgelehnt | Kein Speicherlimit im Kind | PDF dauerhaft aus `ingest_path` sperren (R-1) statt Limit per `/proc`-Abfrage: ein Abfrageintervall ist gegen einen 600-MiB-Stream in Millisekunden wirkungslos |
| Worker-Start je Datei bremst | Durchsatz sinkt | messen; erst dann Wiederverwendung je N Dokumente (`D-139`: ein Dokument je Aufruf bleibt Vorgabe) |
| `RLIMIT_AS` zählt reservierten Adressraum, nicht RSS | Worker bricht bei harmlosen Dokumenten ab | Wert aus Messung ableiten (Schritt 4), nicht aus der SPEC-Zahl 512 MiB, die dort als Ziel steht |
| Grenzen nach SPEC (1 GiB entpackt) über Worker-Limit | Abbruch durch OOM statt typisiertem Fehler | R-3 |
| Rückbau löscht Tests, die auch Neues schützen | Lücke in der Abdeckung | Prüfung je Datei vor dem Löschen (§11); Abdeckung vor und nach Schritt 2 vergleichen |
| Ein Zeichen als Einheit passt nicht zu allen Schriften | Chunks mit sehr unterschiedlicher Token-Zahl | gewollt (`D-159`); R@10 und Median-Nutzlast werden gemessen (Gate in `D-159`) |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra` | Fassade ruft nur `extract_sections`; Einzelfehler je Datei (Schritte 10, 11); Feature `ingest`, Weiterreichen von `worker::serve` (Schritt 4) | `crates/contextra/PLAN.md` §14 |
| `contextra-engine` | `IngestChunk.section_id` heute = Überschriftenpfad (in `collection/mod.rs:489` als `heading_path` zurückgegeben). `ordinal` als Metadatum `section_ordinal`; Gruppierung nach `D-52` müsste `(section_id, section_ordinal)` nutzen. **Ungeprüft:** ob die Engine den Inhalts-Hash je Abschnitt selbst bildet (PS §6.3 Regel 4) | `crates/contextra-engine/PLAN.md` §14 |
| `contextra-cli` | `ingest-worker` über die Fassade (Schritt 4) | `crates/contextra-cli/PLAN.md` §14 |
| `contextra-sys` | neue Funktion für `RLIMIT_AS` (Schritt 4, R-2) | `crates/contextra-sys/PLAN.md` §14 |
| `contextra-types` | `ContextraError`, `ErrorClass` (Schritt 7) | `crates/contextra-types/PLAN.md` §14 |
| `contextra-mcp` | übernimmt später die Erkennung (Schritt 9, ruht) | `crates/contextra-mcp/PLAN.md` §14 |
| `contextra` | SPEC-HO A3/3: Schritt 15 zusammen mit `contextra` 6 | `crates/contextra/PLAN.md` §14 |

Diese Sitzung hat die Partner-Pläne **nicht** geändert; die Gegenzeilen entstehen mit dem jeweiligen Schritt.

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 13.12.2026 | `84b1f1294` | Plan vollständig neu gefasst: Messung unter der gepinnten Toolchain 1.89.0 (137 Tests grün); `D-159`/`D-160` eingearbeitet (IG-4…IG-6 überholt); neue Befunde IG-12…IG-19; Schritte 10 bis 14 neu, Schritt 2 neu gefasst, Reihenfolge 10, 11, 4, 8, 2, 7, 14, 12, 13, 5, 3, 9; Entscheidungsvorschläge ED-ING-01…09 und Rückfragen R-1…R-4 (§10); Teststrategie, Abdeckung und Kommentar-Hygiene ausgearbeitet; kein Code geändert | D-139, D-159, D-160 |
| 13.12.2026 | – | `D-159`: neues Modul `sections` (zeichenbasiert, PS §6.3) als Produktpfad, Golden-Tests `sections_golden`. Die tokenbasierten Strategien `prose`/`paged`/`email` haben keinen Produktaufrufer mehr | D-159 |
| 2026-12-13 | c66c4cdf1 | Abschnitt „Vorrang: Rev. 14“ in §10 ergänzt (`docs/PRODUKTSPEZIFIKATION.md`); nur Planänderung, kein Code | `D-168` |
| 11.12.2026 | `246e8fd` | Implementierungsspezifikation neu gefasst: Befunde IG-1…IG-11, Schritte 6…9; Gegenzeilen in `engine` und `types` §14; kein Code geändert | D-139, D-50 |
| 11.12.2026 | – | Schritt 6 (`F0.6`): `Tabular`/`Structured`-Chunker samt Optionen, `stubs.rs` mit `#[path]`, `FallbackChunker`, `SafeZipReader`, `tests/ole_support`, Strukturfixtures, CSV/JSON-Benches und `MODULE.md` entfernt; Formate ohne Strategie fallen auf `prose`; Kopfkommentare Ring 2; `README.md` neu (netto −3 000 Zeilen) | D-139 |
| 10.12.2026 | `bf3383491` | Schritt 1 (`F0.6`): Member, Ring 2, Nicht-1.0-Formate samt Tests und Fuzz-Targets entfernt; `zip`/`lopdf` auf gepatchte Versionen; verschluckte Fehler und `allow(indexing_slicing)` im Produktionscode beseitigt | D-139, D-108 |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-139 |
| 14.12.2026 | `707c2a3ab` | Einarbeitung SPEC-HO (nur Plan, kein Code): neuer Schritt 15, §3, §14. | – |
