# Archiv-Extrakt — Stand 10.11.2026 (`D-62`)

**Stand:** 2026-12-03 · **Status:** informativ (Rang 5), Quelle für die Pakete in `TASKS.md` · **Ersetzt:** das unversionierte Verzeichnis `crates/archive/` (gelöscht am 2026-12-03)

## 1. Herkunft und Wiederherstellung

Das frühere Verzeichnis `crates/archive/` (35 Crates, 1726 `.rs`-Dateien, 22 MB) war **bitgleich** mit dem Baum `crates/` im Commit **`b0ec208dc`** (2026-11-10 01:48, „Shell-Commit“, auf `main`). Nachweis: Git-Tree-Hash des Archivs `9e4c81d3321cad21c5e673a51b5bec89f74d0a83` = `git rev-parse b0ec208dc:crates`. Dieselben Bäume tragen `aa43fca37` und `ef3364fda`.

Damit geht durch das Löschen nichts verloren. Einzelne Dateien oder Crates holt man so zurück:

```bash
# eine Datei ansehen
git show b0ec208dc:crates/contextra-ingest/src/limits.rs
# ein Crate in ein Arbeitsverzeichnis außerhalb von crates/ entpacken
mkdir -p ../ref && git archive b0ec208dc crates/contextra-ingest | tar -x -C ../ref
# Workspace-Abhängigkeiten des damaligen Stands
git show b0ec208dc:Cargo.toml
```

**Regel:** Übernahmen erfolgen modulweise in ein bestehendes oder neues Crate, nie als Kopie ganzer Crates; jede Übernahme bringt ihre Tests mit und muss die heutigen Lints (`[workspace.lints]`, Zero-Panic) bestehen. Das Archiv wurde **nicht gebaut**; alle Aussagen unten beruhen auf Code-Lesung.

## 2. Übernahmeliste

### 2.1 `contextra-ingest` → neues Crate `contextra-ingest` (WP `F0.4`, `F2.1`)

Ring 2, Klasse A, keine internen Abhängigkeiten. Pfade relativ zu `crates/contextra-ingest/` in `b0ec208dc`.

| Modul | Zeilen | Inhalt | WP | Anpassung |
| --- | ---: | --- | --- | --- |
| `src/limits.rs` | 94 | `IngestLimits` (16 MiB Dokument, 4096 Chunks, 128 MiB entpackt, Ratio 100, 10 000 Einträge, Tiefe 3, XML-Tiefe 256, 20 Mio. XML-Events, 64 MiB Text, 5000 Seiten, Tabellenzellen, Pfadlänge) und `ExtractPolicy` (versteckt, Kommentare, Änderungsverfolgung, Kopf-/Fußzeilen, persönliche Metadaten) | `F0.4` | unverändert übernehmen; Defaults in `contextra.toml` überschreibbar |
| `src/safe/{archive,opc,xml}.rs` | 380 / 259 / 366 | Zip-Bomben-, Pfad- und Verschachtelungsschutz; OPC-Container (DOCX/PPTX/XLSX); XML mit Tiefen- und Eventgrenzen | `F2.1` | Pflicht vor jedem Office-Format |
| `src/detect/mod.rs` | 768 | Formaterkennung über Magic Bytes, Endung, Container-Inhalt | `F0.4` | nur Text-Teil in F0.4 |
| `src/ir.rs`, `src/extractor.rs`, `src/registry.rs`, `src/pipeline.rs`, `src/format.rs`, `src/error.rs`, `src/canonical.rs` | 253 / 223 / 164 / 177 / 250 / 106 / 323 | Zwischenformat `DocumentIr` mit `Block`, `Table`, `Locator` (Seite/Abschnitt), Trait `DocumentExtractor`, `ExtractorRegistry::with_defaults`, `ingest(IngestRequest, IngestConfig)` | `F0.4` | Kern der Schnittstelle; Fehler auf `ContextraError` abbilden |
| `src/formats/text/{txt,markdown,encoding,rst,asciidoc,tex,rtf}.rs` | 79–398 | Textformate mit Kodierungserkennung | `F0.4` | `txt`, `markdown`, `encoding` in F0.4; Rest nach Bedarf |
| `src/formats/pdf/{mod,text_processing}.rs` | 330 / 259 | Textextraktion über `lopdf`, Seitenzuordnung | `F2.1` | Qualität gegen echte Unternehmens-PDFs prüfen (Spalten, Silbentrennung) |
| `src/formats/docx/{document,styles,numbering,notes,mod}.rs` | 609 / 217 / 147 / 212 / 317 | DOCX mit Überschriftenstilen, Nummerierung, Fuß-/Endnoten | `F2.1` | Überschriften liefern `heading_path` |
| `src/formats/email/{eml,mbox,html,mod}.rs` | 391 / 204 / 226 / 57 | E-Mail mit `mail-parser`, HTML-Teile | `F2.1` | Anhänge als verschachtelte Dokumente (`append_nested`) |
| `src/formats/web/{html,epub,encoding}.rs` | 983 / 412 / 129 | HTML über `html5ever`, EPUB | nach 1.0 | HTML-Export aus Wikis ist häufig; Kandidat für F2.1-Erweiterung |
| `src/formats/sheets/`, `pptx/`, `odf/`, `structured/` | je 64–540 | XLSX/CSV, PPTX, ODF, JSON/YAML/TOML/XML | nach 1.0 | `D-50` Reihenfolge |
| `src/formats/ole/` | 151–574 | Altformate `.doc`, `.ppt`, `.msg` | nein (1.0) | `D-50` |
| `src/chunking/prose/{mod,markdown_parse,split,sentence,merge}.rs` | 516 / 856 / 419 / 155 / 163 | Strukturbewusster Fließtext-Chunker mit Satzgrenzen | `F0.4` | auf Chunker v1 (300/450/60 Wörter, `heading_path`, `section_id`) einstellen; Golden-Tests |
| `src/chunking/paged/page.rs` | 810 | Seitenbezogenes Chunking (PDF) | `F2.1` | `page`-Metadatum |
| `src/chunking/tabular/`, `structured/`, `email/` | 780 / 540 / 473 | Tabellen-, Struktur- und Mail-Chunking | `F2.1` (email), danach | Tabellen nie mitten in der Zeile teilen |
| `tests/*` (26 Dateien, inkl. `inv_ingest_archive_bomb_tests.rs`, `inv_ingest_bounded_tests.rs`, `*_golden_*`, `*_proptest.rs`), `tests/fixtures/` (52 KB) | 384 KB | Golden-, Property- und Missbrauchstests | mit dem jeweiligen Format | Tests zuerst übernehmen (rot), dann Code |
| `fuzz/fuzz_targets/*` (14 Targets) | – | `fuzz_detect`, `_docx`, `_email`, `_pdf`, `_pipeline`, `_safe_archive`, `_safe_xml`, `_text`, … | mit dem jeweiligen Format | Fuzz-Manifest nach dem in `F0.5` reparierten Muster |

**Workspace-Abhängigkeiten in `b0ec208dc`** (in `Cargo.toml` des Workspace aufzunehmen, mit `cargo deny`-Prüfung): `unicode-segmentation 1.12`, `encoding_rs 0.8`, `zip =0.6.6` (`default-features = false`, `deflate`), `quick-xml 0.37`, `lopdf 0.35`, `mail-parser 0.9`; nach 1.0 zusätzlich `html5ever 0.29`, `markup5ever_rcdom 0.3`, `calamine 0.30`, `csv 1.3`, `cfb 0.10`, `yaml-rust2 0.9`, `toml 0.8`. Feature-Schema des Archivs (`fmt-text` Default, `fmt-pdf`, `fmt-docx`, `fmt-email`, … `all-formats`) wird übernommen. **Hinweis:** `zip 0.6.6` ist alt; vor Übernahme gegen die aktuelle `zip`-Hauptversion und `cargo deny` prüfen.

### 2.2 `contextra-durable-fs` → `contextra-sys` (WP `F1.3`)

| Quelle | Inhalt | Anpassung |
| --- | --- | --- |
| `crates/contextra-durable-fs/src/lib.rs:50-110` | `enum FsClass { LocalSupported, Network, Fuse, CloudSync, Unknown }`, `fs_class(path)`, Erkennung von Cloud-Sync-Pfaden (OneDrive, Dropbox, iCloud/Mobile Documents, Google Drive, Box Sync, ownCloud, Nextcloud) | **Lücke:** `fs_class` erkennt nur Cloud-Sync per Pfadnamen; `Network` und `Fuse` werden nie geliefert. Ergänzen: Linux `statfs` `f_type` (NFS `0x6969`, SMB/CIFS `0xFF534D42`/`0x517B`, FUSE `0x65735546`), macOS `statfs` `f_fstypename`, Windows `GetDriveTypeW` (`DRIVE_REMOTE`) + `GetVolumeInformationW`. Die `unsafe`-Aufrufe gehören nach `contextra-sys`. |
| `src/platform.rs` | `sync_file`, `sync_dir_path` | heutige `contextra-sys`-Fassung ist neuer; nur Abgleich |

Nicht übernommen: Journal, Scrubbing, Health-State-Machine, Fault-Injector (`D-27`; `CrashVfs`/`FaultVfs` existieren).

### 2.3 `contextra-privacy` → Feature `pii` in `contextra-ingest` (WP `F2.1`)

| Quelle | Inhalt | Anpassung |
| --- | --- | --- |
| `crates/contextra-privacy/src/entity_recognizer.rs` (1398 Zeilen) | Erkenner: `detect_emails` (:400), `detect_ibans` (:484) mit Länderlängen (:549) und Mod-97-Prüfung (:571), `detect_credit_cards` (:607) mit Luhn (:659), `detect_steuer_ids` (:681) mit Prüfziffer (:741), `detect_phone_numbers` (:796), `detect_ip_addresses` (:864), `detect_bics` (:992), `detect_plz_and_license_plates` (:1193), Gazetteer (:1326) | Nur Erkennung und Markierung `pii: [typ]`; PLZ/Kennzeichen und Gazetteer standardmäßig aus (Fehlalarme). Golden-Test mit gültigen und ungültigen Prüfziffern. |

Nicht übernommen: `egress_*`, `bulk_exfiltration_detector`, `context_edit_audit`, `processing_registry`, Vault/Rehydrierung (`D-64`).

### 2.4 `contextra-mcp` → `contextra-cli` (WP `F0.2`)

| Quelle | Inhalt | Anpassung |
| --- | --- | --- |
| `crates/contextra-mcp/src/config.rs:17-60` | `available_compiled_providers()` über `cfg!(feature = …)`, Fehlertexte „keine einkompiliert“ und „nicht einkompiliert“ mit Hinweis auf `CONTEXTRA_EMBEDDING_PROVIDER` | Muster der Provider-Fabrik; `candle` entfällt, `ollama` → `http` |
| `crates/contextra-mcp/Cargo.toml` (Features `ollama`, `onnx` mit optionalen Abhängigkeiten) | Feature-Verdrahtung | in `contextra-cli` und `contextra-mcp` |

### 2.5 `contextra-agent::dlq` → Ingest-Fehlerliste (WP `F2.1`)

| Quelle | Inhalt | Anpassung |
| --- | --- | --- |
| `crates/contextra-agent/src/dlq.rs` (409 Zeilen) | `DeadLetterQueue` über `StorageEngine`, eigener Schlüsselpräfix, Ablage und Abholen mit Löschen, Metrik-Senke | Nur das Muster: Schlüssel `t:{tenant}:ingest_failed:{path_hash}`, Wert `{path, ursache, zähler, zuletzt}`; `contextra ingest --retry-failed` |

### 2.6 Bereits im aktuellen Code vorhanden (keine Übernahme nötig)

| Idee | Ort am HEAD | Folge |
| --- | --- | --- |
| CAS-Budget (`TokenBudget`, `Reservation`, `ResourceBudget`, `ResourceTracker`) | `crates/contextra-types/src/types/budget.rs` (Default 2 GiB) | `F3.6` setzt den Default auf 25 % RAM (≥ 256 MiB) und verdrahtet die Anteile; kein Code aus `contextra-agent` nötig |
| `ModelFingerprint` | `crates/contextra-types/src/model_fingerprint.rs:33` | `F0.2` nutzt ihn für den Embedding-Fingerprint statt eines neuen Typs |
| `embed_batch` | `crates/contextra-infer-ollama/src/embedding.rs:133` | `F0.2` übernimmt es beim Umbau zu `contextra-infer-http` |
| `contextra-infer-ollama`, `contextra-infer-onnx` | `crates/` (keine Workspace-Member) | heutiger Stand ist neuer als das Archiv; Archiv irrelevant |

## 3. Bewusst nicht übernommen

`contextra-adapt`, `-agent` (außer Muster DLQ), `-audit-export`, `-avv-generator`, `-cognition`, `-db` (Archivfassung), `-erasure`, `-infer-candle`, `-kvcache`, `-license`, `-py` (nach 1.0 neu, Archiv als Ausgangspunkt), `-router`, `-sandbox`, `-wire`, `-privacy` (außer Erkenner), `-durable-fs` (außer `FsClass`). Begründungen: `docs/ENTSCHEIDUNGEN.md` `D-46`, `D-61`, `D-64`. Alle übrigen Crates (`store`, `vector`, `text`, `mvcc`, …) sind am HEAD weiterentwickelt; das Archiv ist für sie veraltet.
