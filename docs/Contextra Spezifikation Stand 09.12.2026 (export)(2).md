> **Überholt seit 13.12.2026.** Nicht normativ. Es gilt `docs/PRODUKTSPEZIFIKATION.md`; die Aussage dieses Exports, alleinige Grundlage zu sein, ist aufgehoben.

# Contextra – Spezifikation

Stand Dec 9, 2026 · Ersetzt alle früheren Spezifikations-, Entscheidungs-, Widerspruchs- und Befundsdokumente vollständig · Normativ; Werte ohne Messung sind als Ziel gekennzeichnet.

## 1. Geltung, Stand und Grenzen

**Geltung.** Dieses Dokument ist die einzige normative Quelle für Contextra. Bei Widerspruch zwischen Dokument und Code gilt das Dokument; Code, der davon abweicht, ist ein Befund (Abschnitt 12). Eine Festlegung ist verbindlich, wenn sie hier steht. Umsetzungsschritte sind Abschnitt 11, Prüfregeln Abschnitt 10.

**Stand der Prüfung.** Grundlage ist eine Lesung des Quellcodes eines Klons (HEAD `4f76d28`). Die Planungsdateien im Repository nennen einen anderen Stand (`5b38220`); dieser Unterschied ist offen. Es wurde nicht gebaut und nicht getestet: Der vorgesehene Rust-Toolchain 1.89.0 war im Prüfumfeld nicht installierbar (HTTP 403 vom Netz-Proxy). Alle Aussagen über Code sind deshalb statisch (Lesen, `grep`, Skripte) und müssen vor einer Änderung durch Kompilieren und Tests bestätigt werden.

**Ausgeführte Prüfungen.**

| Prüfung | Ergebnis |
| --- | --- |
| Klon, flach, ohne LFS-Objekte | bestanden |
| Installation Toolchain 1.89.0 | nicht möglich (HTTP 403) |
| `cargo fmt`, `clippy`, `test`, `deny` | nicht ausgeführt |
| Dokumentprüfung (Selbsttest) | bestanden |
| Dokumentprüfung (Volllauf) | rot: 49 Meldungen, davon 18 zur Partner-Planung (siehe 12.1) |
| Löschprüfung und Prüfung auf globale Fehlerinjektion (Selbsttests) | bestanden |
| Löschprüfung und globale Fehlerprüfung (Vollläufe), Benchmark-Inventar, Git-Hygiene, Loom | nicht ausgeführt |

**Grenzen.** Befundstatus aus der Befundliste wurde nur für die in Abschnitt 12 genannten Stellen am Code nachgeprüft; alles andere gilt als Angabe der Befundliste. Die Herleitung einzelner Entscheidungen aus Forschungsberichten ist nicht übernommen. Begründungen stehen dort, wo sie eine Festlegung tragen.

**Begriffe und Status.** *Gate* ist eine prüfbare Schwelle, die einen Lauf rot macht. *Ziel* ist ein Startwert ohne Messung und wird durch ein Experiment ersetzt. Der Status einer Komponente ist **E** entschieden, **C** Zielbild im Code, **T** durch Test belegt, **M** durch Messung belegt.

**Sprache und Arbeitsweise.** Code-Kommentare, Dokumentation und Commit-Texte sind auf Deutsch. Es werden keine Branches und Worktrees angelegt; Änderungen gehen direkt auf `main`. Änderungen an diesem Dokument und an den Repository-Regeln brauchen eine Freigabe durch den Auftraggeber.

## 2. Produktauftrag und Ziele

**Auftrag.** Contextra ist die lokale, nachvollziehbare Wissensschicht für LLMs und Agenten in Unternehmen. Dokumente werden eingelesen, mit Quellenangabe gefunden, unter einem Token-Budget als Kontext geliefert, nach Zugriffsrechten gefiltert, nachweisbar gelöscht und in ihrer Trefferqualität gemessen. Auslieferung: eine Rust-Bibliothek `contextra` und ein Binary `contextra` (CLI und Stdio-MCP-Server). Später folgt ein Python-Paket.

**Zielgruppe.** Unternehmen mit eigenem IT-Team, die LLMs mit eigenen Daten auf eigener Hardware betreiben.

**Referenzgeräte.**

- **R1 (Mindestanforderung und Messhost):** AMD Ryzen 5 3500U, 4 Kerne / 8 Threads, 8–9,6 GiB RAM, SSD mit ext4, keine GPU.
- **Zielgerät des Auftraggebers:** Asus-Gerät mit AMD-Prozessor. Modell und Betriebssystem sind offen (Abschnitt 14). R1 gilt als Untergrenze; größere Systeme sind zulässig, aber nicht Maßstab.

**Nicht-Ziele.**

- kein Agenten-Framework, keine eigene LLM-Inferenz, kein KV-Cache-Speicher
- kein gelernter Modell-Router und kein Routing per Bandit-Verfahren
- keine Git-artige Versionierung (Branches, Merges, Prolly-Trees)
- kein Krypto-Shredding als Löschmittel und keine signierten Löschbeweise
- kein Netzwerk-Listener im MCP-Server
- keine Rechtsberatung und keine Generatoren für AVV oder Verarbeitungsverzeichnisse
- kein Einsatz in Nachrichtendiensten oder Behörden
- keine Nachweise, die nur auf Selbstauskunft beruhen
- keine Komplexität, die über den Nutzen hinausgeht

**Prioritäten.**

1. **P0 Benutzbarkeit.** Auf einem frischen Rechner: Programm starten, Ordner einlesen, Frage stellen, Treffer mit Quelle erhalten, Dokument löschen, Treffer verschwinden. Prüfung: Abnahmetest E2E-0 gegen das Release-Binary ohne Testfunktionen.
2. **P1 Trefferqualität und Latenz.** Hybrid-Suche mindestens so gut wie das beste Einzelsignal auf dem Prüfsatz. Genau eine Nachladung der Treffertexte nach der Fusion. Ziel auf R1 (100k Chunks, 384 Dimensionen, ohne Embedding): Hybrid-Anfrage p50 ≤ 2 ms, p99 ≤ 8 ms.
3. **P2 Ressourcen.** Fester Speicherrahmen mit Buchführung statt Speicherfehler. Gate: 100k Chunks à 384 Dimensionen ≤ 512 MiB RSS ohne Modell. Der Kontext-Packer spart LLM-Tokens. Ein Text wird nie doppelt eingebettet.
4. **P3 Absturzsicherheit.** Kein stiller Verlust. Im Modus `Synced` bleibt jeder quittierte Commit erhalten. Einzige Ausnahme: der letzte Frame eines Segments ist nach einem Absturz nicht von einer teilweisen Schreibung unterscheidbar; dann sichert `open()` die Rohbytes und meldet den Verlust (siehe 6.3). Im Modus `Buffered` können quittierte Commits seit dem letzten `fsync` fehlen; `open()` meldet das als `RecoveredWithLoss`. Im Modus `MemoryOnly` gibt es keine Dauerhaftigkeitszusage.
5. **P4 Ehrliche Löschung.** Löschen entfernt alle Chunks eines Dokuments in einer Transaktion. Physisches Entfernen ist eine eigene Stufe mit Nachweis (Abschnitt 5). Die Garantiegrenze steht in 5.5.
6. **P5 Produktionsreife.** Keine Panics im Produktionscode, erzwungen durch Compiler-Lints. `unsafe` nur in den Crates `sys` und `simd`. Keine Sicherheitsausnahmen in der Abhängigkeitsprüfung. CI grün auf Linux, macOS und Windows.

## 3. Architektur

### 3.1 Ringe und Klassen

Abhängigkeiten zeigen nur nach unten. Ring 0 ist frei von `tokio`. Test-Abhängigkeiten dürfen die Test-Bibliothek und niedrigere Ringe nutzen.

- **Klasse A:** austauschbarer Baustein
- **Klasse B:** Fundament mit Format- oder Typvertrag
- **Klasse C:** Komposition, verbindet andere Crates
- **Klasse T:** Test und Messung

### 3.2 Crate-Karte

Die Namen sind die Crate-Namen des Repositorys. „Abhängigkeiten“ sind die erlaubten internen Kanten im Zielzustand; die Kanten, die `capabilities.toml` heute zusätzlich nennt, sind in 3.4 aufgeführt.

| Crate | Ring / Klasse | Zweck | Abhängigkeiten (Ziel) | Disposition |
| --- | --- | --- | --- | --- |
| `contextra-types` | 0 / B | Grundtypen: `CommitSeq`, `ChunkSlot`, `GenerationId`, `CollectionId`, `DocId`, Herkunftsdaten; `ContextraError` ≤ 24 Byte; `ErrorClass` | keine | umbauen |
| `contextra-ports` | 0 / B | Traits. Synchron für Speicher und Index: `Clock`, `Rng`, `Vfs`, `StorageEngine`, `CommitApplier`. Asynchron für Netz: `EmbeddingProvider`, `Reranker` | `types` | umbauen |
| `contextra-sys` | 0 / A | Einziger Pfad für dauerhafte Schreibvorgänge: `fsync`, Verzeichnis-Sync mit `DirSyncStatus`, `write_atomic`, `DirLock`, `pread`, Dateisystem-Klassen, Windows-Rename | keine | behalten; einzige `unsafe`-Insel neben `simd` |
| `contextra-simd` | 0 / A | Distanzkerne: AVX2, NEON; AVX-512 nur hinter Feature, standardmäßig aus | `types` (optional) | behalten |
| `contextra-crypto` | 0 / A | Schlüsselverwaltung (Argon2id, HKDF), AEAD für WAL-Frames, `install_key` | `ports`, `types` | umbauen |
| `contextra-store` | 1 / B | LSM-Speicher, WAL, Schreib-Aktor, Applier, Sichtbarkeitstabelle, Katalog, Snapshot-Register, Löschkern, Synchronisations-Hilfen (vormals eigenes Crate) | `crypto`, `ports`, `sys`, `types` | umbauen |
| `contextra-vector` | 0 / A | Flacher Scan über SQ8-Codes mit Rescoring; HNSW als Beschleuniger; Vektorsegmente | `simd`, `ports`, `sys`, `types` | umbauen |
| `contextra-text` | 0 / A | BM25 mit deutscher Analyse, BM25F mit Abschnittsfeld, Statistik über den erlaubten Bereich | `ports`, `types` | umbauen |
| `contextra-graph` | 0 / A | CSR-Graph, personalisierter PageRank; optional, standardmäßig aus | `ports`, `types` | nach 1.0 zurückstellen |
| `contextra-checkpoint` | 1 / B | Sicherung und Wiederherstellung; Index-Neuaufbau nach Wiederherstellung | `ports`, `sys`, `types` | umbauen |
| `contextra-infer-http` | 2 / A | Embeddings über OpenAI-kompatible und Ollama-Schnittstellen; Anbieter-Fabrik; Fingerprint; degradierter Modus | `ports`, `types` | umbauen |
| `contextra-ingest` | 2 / A | Formatextraktion (Text, PDF, DOCX, E-Mail), Normalisierung, einziger Chunker, Worker-Protokoll | `types` | aufnehmen und umbauen |
| `contextra-engine` | 3 / C | Collections, Dokumentmodell, Commit über `submit_commit`, Sichten, Hybrid-Suche mit `QueryScope`, Fusion, Kontext-Packer, Löschkette | `checkpoint`, `crypto`, `graph` (optional), `ports`, `store`, `text`, `types`, `vector` | umbauen; nimmt `rank` auf |
| `contextra` | 4 / C | Fassade (≤ 20 öffentliche Funktionen) und Composition Root (`ContextraBuilder`) | `engine`, `ports`, `types`, `infer-http` und `ingest` (optional) | umbauen |
| `contextra-mcp` | 4 / C | MCP über Stdio mit drei Rechtestufen | `contextra`, `types` | umbauen |
| `contextra-cli` | 4 / C | Binary `contextra` (Unterbefehle siehe 10.3) | `contextra`, `mcp` | ausbauen |
| `contextra-gui` | 4 / C | lokale Oberfläche | `contextra`, `types` | nach 1.0, außerhalb des Workspace |
| `contextra-testkit` | T | Mocks, `CrashVfs`, `FaultVfs`, Referenzmodell, Crash-Matrix, Vertragstests für Ports | `ports`, `types` | behalten |
| `tests/arch`, `tests/e2e`, `contextra-bench` | T | Architektur- und Kanten-Prüfung; Produkt-Abnahme gegen das Release-Binary; Benchmarks und Experimente | je nach Prüfung | behalten |

### 3.3 Rückbau

Diese Teile werden entfernt, weil sie einen zweiten Schreibpfad, Altformate oder Abhängigkeiten mit offenen Sicherheitslücken bilden:

- Engine-Altpfad für Transaktionen (`engine/src/transaction/`) bis auf den Baustein, der den Commit vorbereitet
- Versionsprotokoll im HNSW (`seq_log`) und seine Kompaktierung
- Text-Schlüssel `pl:`, `plb:`, `dl:`, `fw:`, `tbs:`; Dokumente als JSON (`StoredDocument`); `load_index`
- Intent-Wiederherstellung, Beobachter (`WalObserver` und Umgebung), SSI-Prüfung, `commit_mutex`, `LeaderCancelGuard`, `truncate_epoch`
- Auswertung von Altformaten `MFW2` bis `MFW4` und `WalHmac`
- partieller HNSW-Neuaufbau, Kompatibilitätsmodule
- Hardlink-Checkpoints
- Fremdmodule in `engine` (`chunker/`, `extraction/`, `decay_controller`, `orchestration/`), in `infer-http` (`query_rewriter`, `importance`, `context_prefixer`) und in `mcp` (`forget`, `cloud_query`, `consolidate`, Python-Teil)
- Graph-Module `community`, `percolation`, `path_rag`, `hyperedge`, `cascade`
- Abhängigkeiten `bincode`, `sha2`, Feature `docid-128`
- `contextra-gui` aus dem Workspace

### 3.4 Kanten im Zielzustand

Die Zielkanten gelten nach Abschluss der jeweiligen Meilensteine (Abschnitt 11). Abweichungen zum heutigen Stand sind in 12.1 aufgeführt. `contextra-sync` wird in `store` aufgenommen, `contextra-rank` in `engine`; damit entfallen deren Kanten.

### 3.5 Parser aus früheren Ständen

Aus dem früheren Ingest-Stand übernommen werden: Grenzwerte, Zwischenformat, Extraktor, Format-Registrierung, Pipeline, Format-Erkennung, Textformat, Prosa-Chunking, Abschnittsschutz, PDF, DOCX, E-Mail, zugehörige Tests und Fuzz-Ziele, sowie der Erkenner für personenbezogene Daten als Feature `pii`. Alles andere aus dem früheren Archiv wird nicht übernommen.

### 3.6 Aufnahme neuer Crates

Ein Crate wird Workspace-Mitglied nur, wenn im selben Schritt gilt: (1) die Kantenliste der Architekturprüfung und diese Tabelle stimmen überein; (2) jeder Parser fremder Daten hat ein Fuzz-Ziel, das in der CI baut; (3) mindestens ein Benchmark mit Schwelle existiert; (4) die CI auf Linux, macOS und Windows ist grün; (5) optionale Abhängigkeiten liegen hinter Features; (6) eine überschrittene Zeilenzahl ist im Schritt begründet; (7) ein Crate-Plan mit festgelegten Pflichtabschnitten existiert (Abschnitt 14, Punkt 4); (8) das Crate baut mit `--locked`.

## 4. Engineering-Regeln

Jede Regel ist entweder ein Lint, ein Test oder eine Architekturprüfung. Eine Regel ohne Prüfung gilt nicht.

**R1 Keine Panics, kein stilles Verwerfen.**

- Die Lints `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `unreachable`, `indexing_slicing` und `await_holding_lock` sind `deny`.
- Prüfung im Produktionscode mit `-F` für die Lints aus dem ersten Punkt. `-F` lehnt jedes `#[allow]` ab; Ausnahmen laufen nur über `#[expect(<lint>, reason = „…“)]` mit einer Kategorie aus einer festen Liste. Eine Architekturprüfung zählt die Ausnahmen je Crate, und die Zahl darf nur sinken.
- Verworfene Ergebnisse sind verboten: `let _ =` auf Ergebnissen mit `must_use`, `Result::ok` und `Result::unwrap_or_default` sind über `clippy.toml` verboten. Die Prüfung läuft mit `-D clippy::let_underscore_must_use -D clippy::disallowed_methods`.
- Fehler werden nie nur protokolliert. Eine Erfolgsmeldung kommt erst, wenn die Daten dauerhaft sind.

**R2 `unsafe` nur in Inseln.** `#![forbid(unsafe_code)]` gilt überall außer in `contextra-sys` und `contextra-simd`. Jeder `unsafe`-Block hat einen Kommentar `// SAFETY:`. Typen mit Schlüsselmaterial (Schlüsselverwaltung, Teilschlüssel, Datenschlüssel, Schlüsselumschlüssel) implementieren weder `Clone`, `Default` noch `Serialize`; ihr `Debug` ist geschwärzt, und sie löschen den Speicher beim Freigeben. Eine Prüfung listet diese Typen.

**R3 Determinismus.**

- Zeit kommt nur über den Port `Clock`, Zufall nur über `Rng`. `std::env::var` ist im Kern verboten.
- Keine `HashMap` und `HashSet` in Entscheidungslogik; dauerhafte Strukturen verwenden `BTreeMap` und `BTreeSet`.
- Hash-Verfahren: BLAKE3 für Inhalte und Vollintegrität; CRC-32 (IEEE) für Rahmen, Blöcke und Kopfdaten; XXH3 nur für nicht-kryptografische Hashes im heißen Pfad.

**R4 Dauerhafte Schreibvorgänge.**

- Die Sperre `DirLock` nutzt `File::try_lock` ohne Löschen beim Freigeben.
- `write_atomic` schreibt zuerst in eine temporäre Datei `.{ziel}.{pid}.{zähler}.tmp`, dann per Umbenennung.
- Schlägt `sync_all`, `sync_data` oder der Verzeichnis-Sync mit einem echten Ein-/Ausgabefehler fehl, ist das Handle vergiftet (`Poisoned`). Ein zweiter `fsync` wird nicht versucht.
- Der Verzeichnis-Sync liefert `Synced` oder `UnsupportedOnPlatform`. Windows nutzt `MoveFileExW` mit `MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH`, meldet `UnsupportedOnPlatform`, vergiftet aber nicht. Der Gesundheitsstatus zeigt `dir_sync = Unproven`, bis ein Absturztest auf NTFS es belegt. Eine strikte Einstellung `require_proven_dir_sync` macht daraus einen Fehler.

**R5 Sperrordnung.** Kein `.await` unter einer synchronen Sperre. Die Sperrenränge des Speichers (unter `debug_assertions` geprüft): `100 FLUSH_MUTEX` → `150 ERASURE_KERNEL` → `350 CATALOG_MUTEX` → `400 STATE_RWLOCK` → `600 SSTABLES_RWLOCK` → `700 MEMTABLE_SHARDS` → `800 MANIFEST_MUTEX` → `950 BLOCK_CACHE` → `960 ERASURE_GATE` → `970 SNAPSHOT_REGISTRY`. Eine neue Sperre bekommt im selben Schritt einen Rang im Code und in dieser Spezifikation. Das Budget-Register ist ohne Sperre (atomare Zähler).

**R6 Fehlerdesign.** `ContextraError` ist höchstens 24 Byte groß (über `const`-Assertion). Neue Varianten werden nur am Ende angehängt. Festgelegte Varianten:

- `Poisoned { reason }`, `DurabilityOutcomeUnknown { reason }`, `DirSyncUnavailable { path }`
- `Overloaded { retry_after_ms }`, `ReadOnlyDegraded`
- `ModelMismatch(detail)`, `UnsupportedFilesystem { class }`, `UnsupportedStoreVersion { found }`
- `WalTailAmbiguous(detail)`, `WalApplyFailed { seq }`, `SnapshotExpired { seq }`

Jede Variante hat über ein vollständiges `match` eine Klasse (`ErrorClass`). Die Variante `NeedsMigration` entfällt. Antworten an LLMs enthalten Klasse, Code, Ursache und nächsten Schritt, nie Dokumenttext und keine Geheimnisse.

**R7 Lieferkette.** Ab Meilenstein M4 gibt es keine Ausnahmen in der Abhängigkeitsprüfung; die Prüfung kontrolliert Ablaufdaten befristeter Ausnahmen. Verboten sind `bincode`, `flatbuffers`, `sled`, `scc`, `lru` und `ed25519-dalek`. Neue schwere Abhängigkeiten (Parser, HTTP-Client) nur hinter Features in Ring 2.

**R8 Build-Profile.** `release`: `lto = „thin“`, `overflow-checks = true`. `bench` erbt die Overflow-Prüfung unverändert, damit Messungen die Produktionssemantik treffen. `release-dist`: `lto = „fat“`, `codegen-units = 1`, `panic = „abort“`. Panic-Isolierung ist kein Sicherheitsmerkmal; die Sicherheit kommt aus R1 und aus Worker-Prozessen (7.2). Je Crate höchstens acht Test-Binaries.

**R9 I/O-Fehlerpfad.**

- Ein `fsync`-Fehler im WAL setzt alle Commits des Stapels auf `DurabilityOutcomeUnknown`; die Engine wird `Poisoned`; es gibt keinen Wiederholungsversuch.
- Kein Speicherplatz (`ENOSPC`) bei Flush, Verdichtung oder WAL-Anhang: der Auftrag bricht mit Aufräumen ab, die Engine geht in `ReadOnlyDegraded`. Lesen funktioniert, Schreiben liefert den Fehler, `erase` bleibt möglich.
- Die Neuschreib-Reserve `RESERVE` hat `erase_reserve_bytes` = 2 × `max_rewrite_file_bytes` (Standard 128 MiB) und wird beim Öffnen mit echten Nullbytes angelegt. Reicht sie nicht, bleibt der Löschauftrag `Pending { blocker: NoSpace }`, nie `Sealed`. Auf Copy-on-Write-Dateisystemen ist die Reserve `Unproven`.
- Ein CRC-Fehler mitten im Protokoll führt zu einem Abbruch (`WalCorruption { segment, offset }`). Es gibt keine stille Verkürzung.

**R10 Abnahme gegen das Produkt.** Jedes Produktversprechen aus Abschnitt 2 hat einen Test gegen das Release-Binary ohne Testfunktionen (10.3). Tests mit Attrappen ersetzen ihn nicht.

**R11 Rot-Probe.** Jedes neue Gate wird einmal absichtlich gebrochen; der rote Lauf wird im Prüfbericht festgehalten. Tests werden nie abgeschwächt, übersprungen oder Gates angehoben, damit sie grün werden. Ignorierte Tests tragen `#[ignore = „<Meilenstein>: <Grund>“]`; das Ziel ist null bei Release.

## 5. Dokumentmodell und Löschung

### 5.1 Dokumente, Chunks, Manifest

- **Dokument:** Schlüssel `DocKey` (vom Aufrufer vergeben, ≤ 256 Byte UTF-8). Es gehört zu einer Collection und besteht aus 1 bis n **Chunks**.
- **Collection:** Name `CollectionName` mit 1 bis 64 ASCII-Zeichen aus `[a-zA-Z0-9_-]`. Im Katalog wird er dicht auf `CollectionId(u32)` je Mandant abgebildet. Die Namensregel gilt an einer einzigen Stelle.
- **Manifest** je Dokument (Schlüssel `t:{tenant}:c:{col}:dm:{doc}`): Inhalts-Hash (BLAKE3 über den normalisierten Volltext), Chunk-Anzahl, Liste der Chunk-Slots, Generation, Herkunft (Pfad oder URI, Medientyp, Seiten), `acl_labels` (≤ 32), Embedding-Fingerprint, Aufnahmezeit, Version (`u64`).

**Regeln.**

- Einfügen, Ersetzen und Löschen eines Dokuments sind genau eine Transaktion. Ersetzen schreibt die neuen Chunks und setzt die alten, nicht wiederverwendeten Chunks auf `Retire`. Ein Abbruch hinterlässt die alte oder die neue Fassung, nie eine Mischung.
- **Idempotenz:** `upsert` mit gleichem Inhalts-Hash, gleichem Fingerprint und gleichen Manifest-Feldern ist ein No-op und liefert die bestehende Version. Weichen nur Manifest-Felder ab (Herkunft, Zugriffslabels), schreibt der Commit nur das Manifest.
- **Chunk-Identität:** Extern ist `(doc_key, chunk_index)` stabil; der Index kommt deterministisch aus dem Chunker. Intern trägt jeder Chunk einen dichten, anhängenden `ChunkSlot(u32)` je `(Mandant, Collection, Generation)`.
- **Slot-Wiederverwendung:** Ein Slot der Vorfassung bleibt nur dann, wenn die kanonische Kodierung des neuen Datensatzes byte-gleich ist, der Fingerprint gleich ist und der Vektor vorhanden ist (`has_vector`). Hash-IDs mit Kollisionsprüfung gibt es nicht.
- **Datensatz:** Schlüssel `t:{tenant}:c:{col}:g:{gen}:r:{slot_be32}` (Big-Endian, damit Bereichsscans slot-geordnet sind). Wert: Kopf (Formatversion, `doc_key`, `chunk_index`, `section_id`, Flags), kompakt kodierte Metadaten in sortierter Reihenfolge, Chunk-Text genau einmal. Kein JSON und kein Vektor im Datensatz. Die Flags tragen das Markierungsbit für verdächtige Inhalte und die Version des Erkenners.
- **Zugriffslabels** stehen nur im Manifest. Der Applier setzt beim Schreiben des Manifests die Label-Bitmaps für alle Slots des Dokuments neu.

### 5.2 Altbestände und Formatstand

- `open()` liest den Formatmarker `store_format = 6` aus dem Manifest. Fehlt er oder weicht er ab, liefert `open()` `UnsupportedStoreVersion { found }` und schreibt nichts außer der Sperrdatei. Ein leeres Verzeichnis wird neu angelegt.
- Bis zur Freigabe 1.0 gibt es keine Migration; Altbestände werden aus den Quelldokumenten neu eingelesen. Ab 1.0 ist für jeden Formatwechsel ab Format 6 eine Migration Pflicht.
- **Formatbestand:** WAL-Frames `MFW5`; Aktor-Snapshot `ACT6`; Datensatz-, Manifest- und Generationsschlüssel wie oben (Generationswert `gen_le64 ‖ next_slot_le32`); Tabellenformat SSTable V5; Schlüsseldatei `keys.hdr`; Installationsschlüssel `install.key`. Jede Änderung eines dieser Bestandteile erhöht `store_format`.

### 5.3 Löschstufen

**`delete(doc_key)` ist ein Retire.** Das Manifest wird unter dem Snapshot der Transaktion gelesen. Ein einziger Stapel enthält `Retire{slot}` für jeden Chunk und das Löschen des Manifests. Der Applier setzt `ret_seq[slot]` in der Sichtbarkeitstabelle. Ab diesem `CommitSeq` ist das Dokument in allen Suchsignalen unsichtbar, ohne Tombstone-Schlüssel und ohne Index-Mutation. Vektor- und Textdaten bleiben bis zu `erase` oder `compact()` physisch vorhanden. Nach einem Absturz gibt es keinen Zwischenzustand: Der Stapel ist vollständig im WAL oder gar nicht.

**`erase(ziel, optionen)` mit den Zielen Dokument, Collection und Mandant.**

- **G1 (sofort logisch unsichtbar, Stufe `gated`).** Der Slot ist in `QueryScope.allowed` ausgeschlossen. Direkte Lesewege (`get`, `include_superseded`, `explain`, `export`) prüfen zusätzlich. Eine Schranke (`StoreGate`, im Normalfall ein Prüfschritt ohne Sperre) schützt die Rohschlüssel. Ein Dokument-Ziel löst über das Manifest alle Slots auf.
- **G3 (physische Bereinigung aktiver Dateien, Stufe `purging`, danach `purged`).** Der Löschdienst erzwingt: (1) Flush, WAL-Segment-Rotation und Entfernen der alten Segmente; (2) Neuschreiben betroffener Tabellen, Vektorsegmente, Textsegmente und HNSW-Snapshots ohne die gelöschten Slots (Schnitt pro Generation). Solange ein Leser eine Datei noch hält, bleibt sie `Pending`; erst nach Freigabe, Entfernen und Verzeichnis-Sync gilt sie als `purged`.
- **Kosten.** Der Flush schreibt für G1-gesperrte Slots keine Nutzdaten. Je Datei gibt es höchstens ein Neuschreiben je Fenster `erase_rewrite_window` (Standard 5 s; `urgent` sofort). Eine Verdichtung, die die Datei ohnehin schreibt, erledigt die Aufträge mit. Der HNSW-Snapshot wird bei G3 verworfen statt neu geschrieben. Eine Datei, die G3 neu schreibt, ist höchstens 64 MiB groß; größere Segmente werden in Teildateien je Slot-Bereich geschnitten.
- **Nachweis.** `purged` setzt je Schicht einen Prüfnachweis voraus. Die Prüfroutine muss eine Kontrolleinheit, die mit dem Produktions-Encoder erzeugt wurde, sicher erkennen (Positivkontrolle). Die Anzahl geprüfter Dateien muss der Manifest-Aufzählung entsprechen. Der Nachweis nennt seine Messart: `Complete`, `Sample`, `Declared` oder `NotMeasured`. Schlüssel- und Slot-Prüfung müssen `Complete` sein. Die Prüfung vergleicht Schlüssel und Wertbytes, nicht nur Schlüssel.
- **Quarantäne.** Die Verzeichnisse `wal.quarantine/` und `quarantine/` (nicht eindeutig lesbare Tabellen) gehören zur Löschkette. Liegt dort eine Datei, bleibt jeder Löschauftrag vor `purged` in `Pending { blocker: Quarantine }`, bis die Datei verworfen wird (`contextra wal repair --discard-quarantine`) oder die Aufbewahrungsfrist abläuft (Standard 7 Tage, über `Clock`).
- **Wiederherstellung.** Beim Wiederherstellen einer Sicherung wird das Löschprotokoll (Ledger) abgespielt. Die Sperre für gelöschte Schlüssel ist im Produktionspfad verdrahtet. Enthält eine Sicherung gelöschte Schlüssel, schlägt die Wiederherstellung fehl (fail-closed).

**`drop_collection`** läuft über den Löschkern. Der Name kann erst nach `Completed` wiederverwendet werden. Das alte Ledger-Verzeichnis wird protokolliert und ignoriert.

### 5.4 Verdichtung (`compact`)

- **Auslösung:** Verhältnis gelöschter Slots zu allen Slots ≥ 0,2 (Startwert; Messung 10–30 %) **und** gelöschte Slots ≥ 4 096. Je Collection läuft nur eine Verdichtung. `erase` (G3) löst unabhängig aus.
- **Phase A (Hintergrund, blockiert Schreiber nicht):** An einem Snapshot `S_base` werden für alle lebenden Slots kompaktierte Vektor- und Textsegmente, die Sichtbarkeitstabelle, der HNSW und die Abbildung `old_to_new` der Generation `g + 1` geschrieben.
- **Phase B (Umschaltung in der Pipeline):** Die Schreibmarke `CompactCutover` überträgt das Delta `(S_base, S_cut]` dicht in die neue Generation. Die lebenden Manifeste werden mit neuen Slots geschrieben. Die Generation `g + 1` wird in **einem** Manifest-Eintrag aktiviert (`applied_seq = S_cut`). Alte Segmente der Generation `g` werden nach dem letzten Lesezugriff entfernt.

### 5.5 Garantiegrenze der Löschung

Dies ist die einzige Fassung der Garantie. Antworten zu `delete` und `erase` nennen nur die Stufe, die tatsächlich erreicht ist.

1. **`delete`** ist ein Retire: Ab der `CommitSeq` ist das Dokument in allen Suchwegen unsichtbar. Die Bytes bleiben bis `erase` oder `compact()` vorhanden.
2. **`erase` gated:** sofort unsichtbar auf allen Lesewegen, auch für ältere Snapshots.
3. **`erase` purged:** entfernt aus allen aktiven Dateien (WAL-Segmente, Tabellen, Vektor- und Textsegmente, HNSW-Snapshot, Sichtbarkeitstabelle, Sicherungen, Quarantäne-Verzeichnisse). Belegt durch den Prüfnachweis aus 5.3.
4. **Datenträger.** Auf SSDs verlagert der Controller Schreibvorgänge; Überschreiben und Löschen erreicht die Flash-Zellen nicht zuverlässig. Gegen forensische Untersuchung des Datenträgers wirkt nur die Verschlüsselung im Ruhezustand zusammen mit der Vernichtung des Schlüssels. Vektoren gelten für die Löschbetrachtung als gleichwertig mit dem Text, denn aus ihnen lässt sich Text teilweise zurückgewinnen.
5. **Nicht erfasst und nicht zugesagt:** Dateisystem-Journal, Copy-on-Write-Snapshots, Flash-Reste, Auslagerungsspeicher, Speicherabbilder, Prozessspeicher bis zur Freigabe, externe Sicherungen und Kopien, Prompt- und Cache-Speicher des Inferenzdienstes, vom Nutzer weitergegebene Texte.
6. **Wortwahl.** Antworten tragen die Stufe `retired`, `gated`, `purging` oder `purged`. Stärkere Formulierungen sind in Dokumentation, Oberfläche und Antworten verboten; eine Prüfung sucht nach der Liste verbotener Wendungen.

## 6. Speicher, Commit und Sichtbarkeit

### 6.1 Dauerhaftigkeitsmodi

`Synced` (Standard), `Buffered` oder `MemoryOnly`. Die Modi haben die Zusagen aus Abschnitt 2, P3.

### 6.2 WAL-Format `MFW5`

Das Format bleibt unverändert. Eine Erweiterung auf einen 64-Byte-Kopf („MFW6“) mit Zeitlinien-Kennung wird verworfen, weil sie keinen Gewinn bringt, den der Prüfanker im Manifest nicht schon liefert. Eine Änderung ist eine Formatentscheidung (Abschnitt 14).

- **Dateikopf (24 Byte):** `„MFW5“ | Version u8 (1) | Flags u8 | reserviert u16 | erste_Sequenz u64 | Kopf-CRC u32 | Segment-ID u32`. Bit 0 der Flags: verschlüsselt.
- **Unverschlüsselter Frame:** `Sync u32 (0xC7F5_A5C7) | Länge u32 | CRC-32 u32 | Nutzlast | Ende u32 (= !Länge)`.
- **Verschlüsselter Frame:** `Sync | Länge | Nonce [12] | AES-256-GCM-SIV(Nutzlast, AAD = [Segment-ID u32 | Frame-Offset u64 | vorheriges Tag [16]]) | Tag [16] | Ende`.
- **Nonce:** `Zufallsanteil [8] ‖ Frame-Zähler u32 (little endian)`. Der Zufallsanteil wird bei jedem Öffnen des WAL neu erzeugt, damit eine Wiederverwendung auch nach Absturz und Abschneiden am selben Offset ausgeschlossen ist. Der Zähler läuft bis `u32::MAX`; dann wird der Zufallsanteil erneuert. Ein Test prüft die Eindeutigkeit über Neustarts und Abschneiden.
- **Nutzlast:** `commit_seq u64 | commit_unix_ms u64 | op_count u32 | Operationen`. Eine `CommitSeq` und ein monoton geklemmter Zeitstempel je Stapel.
- **Operationen,** immer mit `(Mandant, Collection)`: `PutRecord`, `PutVector`, `Retire`, `PutManifest { expected_version }`, `KvPut`, `KvDelete`.
- **Lückenlos:** `commit_seq` aufeinanderfolgender Frames im selben Segment steigt um genau 1. Nach einem Fehler wird keine Sequenz wiederverwendet; der Schreiber ist dann vergiftet.
- **Manifest-Prüfanker:** Vor dem Löschen eines versiegelten Segments speichert das Manifest `WalCheckpoint { min_replay_seg_id, min_replay_offset, anchor_tag, retired_hwm_seq }`. Endet das Abspielen unterhalb von `retired_hwm_seq` oder stimmt `anchor_tag` nicht, bricht `open()` mit `WalTruncationDetected` oder `WalCorruption` ab.
- **Verschlüsselung:** Ist sie aktiv, werden unverschlüsselte Segmente abgelehnt.
- **Abspielen:** nur über einen Strom mit 1-MiB-Puffer. Das gesamte WAL wird nie in den Speicher geladen. Segmentwechsel ab 64 MiB (Standard).

### 6.3 Diagnose des letzten Frames

Beim Abspielen wird jeder Frame klassifiziert:

- **`Torn`** (Dateiende mitten im Frame, reine Nullbytes oder `Ende != !Länge`): still abschneiden und zählen.
- **`Ambiguous`** (Frame vollständig, aber CRC oder AEAD falsch, kein gültiger lückenloser Folgeframe): Standardpolitik `Quarantine` sichert die Rohbytes nach `wal.quarantine/<segment>-<offset>.bin`, schneidet ab und setzt zwingend `OpenReport.wal_tail_loss`. Politik `Fail` bricht mit `WalTailAmbiguous` ab; Reparatur mit `--accept-tail-loss`.
- **`Corrupt`** (gültiger lückenloser Folgeframe nach einem defekten Frame): immer Abbruch mit `WalCorruption { segment, offset }`. Reparatur nur als Präfix (`--to-last-valid`), nie durch Überspringen von Lücken.
- Im Modus `Buffered` werden `Torn` und `Ambiguous` als `RecoveredWithLoss` gemeldet; `Corrupt` bleibt Abbruch.
- **Garantiegrenze:** Ob ein Mehrblock-Teilschreiben oder ein Bitfehler am letzten Frame vorliegt, ist physisch nicht unterscheidbar. Das ist eine dokumentierte Grenze.

### 6.4 Schreib-Aktor

Ein einziger Schreib-Aktor im Speicher führt den Gruppen-Commit ohne Leerlauf-Timer aus. Schreiben und `fsync` laufen in einem Blockier-Aufruf. Der Schreibpfad nutzt durchgehend `bytes::Bytes`.

### 6.5 Commit-Pipeline

1. **Vorbereiten** (ohne Sperre, außerhalb des Aktors): Embedding oder Markierung `pending` ohne Vektor; Prüfung (Dimension, endliche Werte, Textgröße, Fingerprint, Collection-Name); Tokenisierung; SQ8-Kodierung; Abgleich des Inhalts-Hashs unter einem Snapshot. Ergebnis ist ein Commit **ohne Slots**.
2. **Zulassen und Anhängen** (Schreib-Aktor): atomare Prüfung der Manifest-Version (erster Commit gewinnt, `expected_version`); Vergabe von `CommitSeq`, monotonem Zeitstempel und dichten `ChunkSlot`s je `(Mandant, Collection)` in WAL-Reihenfolge; Kodierung des Frames; ein `fsync`; Weitergabe an den Applier über einen begrenzten Kanal (Gegendruck). Vor dem Anhängen werden alle Fehlerquellen des Anwendens geprüft und die Kosten im Budget reserviert.
3. **Anwenden** (Applier, einziger Schreiber der Sichten): synchron, ohne Ein-/Ausgabe. Zuerst Speicher-Tabelle und Zeitindex, dann `CommitApplier::apply_batch` für Sichtbarkeit, Vektor-Bitmap, Vektor-Rest, Text-Segment im Speicher, Filterindex, Zugriffs- und Markierungs-Bitmaps. Ein Fehler hier ist eine Invariantenverletzung: Live wird vergiftet; beim Abspielen bricht `open()` mit `WalApplyFailed { seq }` ab. Es wird nie übersprungen.
4. **Veröffentlichen:** `visible_seq` wird mit Release-Semantik gesetzt, danach wird eine Watch-Nachricht gesendet. Aufrufer warten, bis `veröffentlicht ≥ seq`.

**Ergebnis je Anfrage (genau eines):** `Rejected(err)` nur, solange der Auftrag in keinem Schreibpuffer liegt; danach `Committed(seq)` nach der Veröffentlichung oder `DurabilityOutcomeUnknown`. Ein Antwortkanal, der ohne Antwort endet, ergibt `DurabilityOutcomeUnknown`. Das Abbrechen der Aufrufer-Zukunft bricht Schreiben, Anwenden und Veröffentlichen nicht ab.

**Fehler.** Scheitert das Schreiben vor dem Anhängen, ist nichts geschehen. Bei einem Ein-/Ausgabefehler wird der Schreiber endgültig vergiftet; kein Weiterveröffentlichen und kein kompensierendes Löschen. Beim nächsten Start stellt das Abspielen den konsistenten Zustand wieder her.

**Nicht vorgesehen:** Kompensation, Intent-Marker, Stufenmarker, Beobachter, Serialisierbarkeit über Dokumentgrenzen hinweg (SSI).

### 6.6 Snapshots und Transaktionen

- Lesen ist immer an eine `CommitSeq` gebunden. Der Wert `u64::MAX` darf im Lesepfad nicht vorkommen. Umwandlungen aus `u64` gibt es nicht; `from_wire` ist nur für WAL und Manifest erlaubt.
- Der Zeitindex bildet `commit_unix_ms` auf `CommitSeq` ab (für `as_of` und Lebensdauer), beim Flush gespeichert, beim Start aus dem WAL rekonstruiert.
- `SnapshotRegistry::pin_current` lädt `visible` innerhalb der Registersperre; `gc_horizon` berechnet das Minimum unter derselben Sperre. Das Modell ist mit Loom zu prüfen.
- **Höchstalter:** jede Registrierung (Pin, offene Transaktion, Sicht) hat höchstens 60 s (über `Clock`). Ein Takt von 1 s widerruft abgelaufene Registrierungen. Ein Zugriff danach liefert `SnapshotExpired { seq }`, nie Daten und nie ein leeres Ergebnis.
- Lange Exporte setzen mit neuem Snapshot ab `(doc_key, chunk_index)` fort.
- **Konsistenz zwischen Transaktionen:** erster Commit gewinnt je Dokument-Manifest (über `expected_version`). Serialisierbarkeit über mehrere Dokumente ist kein Ziel.

### 6.7 Sichtbarkeitstabelle

- `ins_seq[slot]` und `ret_seq[slot]` in `Box<[OnceLock<Box<VisPage>>; 1024]>` mit je 4 096 Slots pro Seite (lockfrei bis rund 4,19 Mio. Slots), darüber eine Liste mit Lese-Schreib-Sperre.
- Sichtbar ist ein Slot bei Sequenz `s`, wenn `ins_seq ≤ s < ret_seq`.
- Beide Felder starten mit dem internen Wert `NEVER = u64::MAX`, der das Modul nie verlässt. Öffentliche Schnittstellen liefern `Option<CommitSeq>`.
- Je Collection gibt es eine Bitmap `has_vector`. Kein Index führt eigene Tombstones.

### 6.8 Flush

Ein Flush ist eine einzige Persistenzeinheit: Eine Schreibmarke `FlushBarrier` durchläuft die Pipeline (WAL-Rotation bei `S`, Einfrieren bei `S` im Applier). Danach werden geschrieben: Tabelle, Vektorsegment (f32 und SQ8, nach Slots geordnet), Textsegment (Lexikon, Postings, Längen), Sichtbarkeitstabelle und optional der HNSW-Snapshot mit Abdeckung. Alles wird in **einem** Manifest-Eintrag mit `applied_seq = S` referenziert: temporäre Datei, `sync_all`, Umbenennung, Verzeichnis-Sync.

- Slots, die zum Flush-Zeitpunkt durch einen offenen Löschauftrag gesperrt sind, bekommen keine Nutzdaten.
- **Auslösung:** Ein automatischer Flush bei Überschreiten des Speicherbudgets oder nach Zeit. Ohne Auslösung wüchse der Speicher unbegrenzt.
- Vektorsegmente liegen außerhalb der Verdichtung.
- **Manifest-Generationen (Vorschlag):** Es bleiben die zwei jüngsten gültigen Generationen `MANIFEST-<n>` erhalten. Beim Öffnen gewinnt die höchste vollständig geprüfte Generation. Das macht die Wiederherstellung auch dort robust, wo der Verzeichnis-Sync nicht belegt ist (Windows). Der Nachweis ersetzt das nicht. Dieser Vorschlag ist eine Formatentscheidung (Abschnitt 14).

### 6.9 Start

Manifest lesen, Segmente öffnen (Prüfsumme je Block beim ersten Zugriff), WAL-Frames nach `S` als Strom abspielen, dann Lesen freigeben. Kein Durchlauf über Inhalte, kein JSON-Parsen, kein Aufbau des HNSW vor der ersten Antwort. Ein defekter Datensatz oder Segment führt zu einem typisierten Fehler oder zur Quarantäne mit Zähler, nie zu stillem Auslassen.

### 6.10 Lesepfad

- **`pread` statt `mmap`** für Tabellen und Segmente. Begründung: Eine externe Änderung einer abgebildeten Datei ist undefiniertes Verhalten im Rust-Modell; Abschneiden oder ein Ein-/Ausgabefehler führt zu einem Signal (SIGBUS); Windows kann abgebildete Dateien nicht löschen; abgebildete Seiten entgehen der Speicherbuchhaltung. Ein `mmap` nur lesend, hinter Feature, ist für sehr große Bestände nach Messung zulässig.
- **Zwischenspeicher:** ein scanresistenter Cache S3-FIFO mit Bytegrenze für Blöcke, Postings, Rescoring-Vektoren und Zugriffsstatistik. Hintergrundarbeit (Verdichtung, Sicherung) umgeht den Cache ausdrücklich.
- **Tabellen (Version 5):** Blöcke mit Prüfsumme XXH3-128 je Block und Bloom-Filter je Tabelle.
- Dateien werden erst nach dem letzten Lesezugriff gelöscht.

### 6.11 Sicherung und Wiederherstellung

- Kopiert werden Tabellen, Vektor- und Textsegmente, Sichtbarkeitstabelle, optional HNSW und das Manifest, nie temporäre Dateien oder Quarantäne. Schreiben nur über die Schreibfunktionen der Systemschicht; keine Hardlinks.
- Während des Kopierens hält eine Leihgabe die Quelldateien. Sie ist vom Höchstalter ausgenommen, wird in der Diagnose angezeigt und macht betroffene Löschaufträge `Pending`.
- Sicherungen gehören zur Löschkette und werden beim Löschen mitgelöscht. Eine Rechtssperre hält sie zurück und blockiert die Löschung sichtbar. Eine Sicherung enthält daher nie zugleich Inhalt und einen erfolgten Löschnachweis.
- Wiederherstellung öffnet wie ein Start (6.9) ohne Neuaufbau der Indizes. Fehlt der HNSW-Snapshot, sucht das System flach, bis der Hintergrundaufbau fertig ist. Nach einem physischen Löschen wird der HNSW-Snapshot verworfen.
- Befehle: `contextra backup <ziel>` und `contextra restore <quelle>`.

### 6.12 Verschlüsselung im Ruhezustand

- Ein zufälliger Datenschlüssel (256 Bit) wird mit einem Umschlüsselungsschlüssel umhüllt. Der Umschlüsselungsschlüssel kommt aus der Passphrase mit Argon2id und einem Salt von 16 Byte.
- Datei `keys.hdr`: `„CKH1“ | kdf_id u8 | m_kib u32 | t u32 | p u8 | salt [16] | nonce [12] | umhüllter Schlüssel [48] | CRC-32 u32`. Schreiben über die atomare Schreibfunktion.
- Standardwerte: Speicher 64 MiB, `t = 3`, `p = 4` (Ziel: Ableitung ≤ 1 s auf R1; ist das nicht erreichbar, `p = 1`). Der Wert wird nach Messung festgelegt.
- Passphrasenwechsel umhüllt nur den Schlüssel neu; Daten bleiben unverändert. Teilschlüssel je Datei werden mit HKDF abgeleitet.
- Ein verschlüsselter Speicher ohne `keys.hdr` ergibt `UnsupportedStoreVersion`.
- Schlüsselmaterial wird beim Freigeben gelöscht (Zeroize); das ist für Speicher und Systemschicht noch zu ergänzen.
- Ein Mandanten-eigener Schlüssel ist nicht vorgesehen, solange es nur einen Mandanten gibt (Abschnitt 14).
- AES-GCM-SIV ist gegen Nonce-Wiederverwendung robust; eine Wiederverwendung verrät nur Gleichheit der Klartexte. Der Nonce-Aufbau aus 6.2 ist deshalb vertretbar, sein Test ist Pflicht.

## 7. Ingest und Inferenz

### 7.1 Embedding-Anbindung

- **Anbieter-Auswahl:** `--embedder {ollama | openai | none}`, Umgebungsvariable `CONTEXTRA_EMBEDDER`, dazu `--embed-url` und `--embed-model`. `openai` deckt OpenAI-kompatible Server ab (llama.cpp, vLLM, LM Studio, LocalAI). Einbettung im Prozess (ONNX) ist in 1.0 nicht vorgesehen.
- **Standard-Adresse:** nur Loopback-Adressen. Andere Ziele brauchen eine ausdrückliche Option.
- **Fingerprint je Collection:** `{Anbieter, Modell, Dimension, Normalisierung, Modell-Digest (optional)}` wird beim ersten Einfügen festgeschrieben. Abweichung beim Öffnen oder Einfügen ergibt `ModelMismatch`. Ein Wechsel nur per `contextra reembed`; der Text bleibt, nur die Vektoren werden neu gebaut.
- **Kontextlänge:** Die maximale Eingabelänge des Modells ist Konfiguration. Zu lange Chunks werden vor dem Senden geteilt, nie stillschweigend abgeschnitten.
- **Zeitlimits:** Einbettung 10 s je Stapel, Reranking 10 s, höchstens ein Wiederholungsversuch, Schutzschalter bei wiederholten Fehlern.
- **Degradierter Betrieb:** Ohne Anbieter startet der Server trotzdem. Die Suche läuft nur mit Volltext und meldet `degraded: [„vector“]`. Einfügungen schreiben Datensatz und Manifest ohne Vektor (`has_vector = false`). Ausstehende Chunks werden nachgeholt durch `contextra reembed --pending`, beim nächsten Start mit Anbieter oder wenn der Anbieter während der Sitzung zurückkehrt. Das geschieht append-only: neuer Slot mit Vektor, `Retire` des alten Slots.

### 7.2 Ingest-Pipeline

`Datei → Erkennung → Extraktion (Worker-Prozess bei Binärformaten) → Normalisierung → Chunking → Inhalts-Abgleich → Stapel-Einbettung → eine Transaktion je Dokument`

- **Formate 1.0:** Text (TXT, Markdown, Quellcode, CSV, JSON) im Prozess nach Längen- und Kodierungsprüfung; PDF (nur Textebene, kein OCR), DOCX und E-Mail (EML, MBOX) im Worker. Nach 1.0: HTML, MSG, XLSX, PPTX, ODF und OLE-Formate.
- **Worker-Prozess:** dasselbe Binary, Aufruf `contextra ingest-worker`. Ein- und Ausgabe über Standardein- und -ausgabe mit längenpräfixierten Rahmen (u32 little endian, ≤ 64 MiB), ein Dokument je Aufruf. Der Worker erhält die Dateibytes über Standardeingabe, nie einen Pfad des Datenverzeichnisses. Grenzen: 60 s Zeit je Datei; Speicher 512 MiB (Ziel) über `setrlimit` unter Unix. Unter Windows gibt es nur die Zeitgrenze; das ist eine dokumentierte Lücke.
- **Grenze der Isolation:** Der Prozess fängt Abstürze und Speicherexplosionen ab, nicht die Ausnutzung eines Parserfehlers. Eine Sandbox (Landlock, seccomp) folgt nach 1.0.
- **WASM-Sandbox (wasmtime):** nicht in 1.0. Begründung: große zusätzliche Abhängigkeit und Lieferkettenfläche; die Prozessisolation deckt die genannten Fehlerfälle ab. Neubewertung nach der Messung der Windows-Lücke.
- **Grenzen:** Eingabe 256 MiB; entpackt 1 GiB; Kompressionsverhältnis 100:1; 10 000 Archiv-Einträge; Verschachtelung 8; XML-Tiefe 256; 60 s; 50 000 Chunks je Dokument. Verletzung ergibt `LimitExceeded`; es wird nichts geschrieben.
- **Normalisierung:** Unicode NFC; Steuerzeichen entfernen; unsichtbare Tag-Zeichen (U+E0000 bis U+E007F), BiDi-Überschreibungen (U+202A bis U+202E, U+2066 bis U+2069), Nullbytes und bekannte Steuerzeichen von Sprachmodellen entfernen; offene Codeblock-Zeilen schließen. Spracherkennung `de`, `en` oder `und`. Die Version der Normalisierung fließt in den Inhalts-Hash ein.
- **Personenbezogene Daten (Feature `pii`):** deterministische Erkennung mit Prüfziffern (IBAN nach ISO 7064 Mod 97-10, Luhn, deutsche Steuer-ID, E-Mail, Telefon). Ergebnis als Metadatum je Chunk. Nutzen: Filter, gezieltes Löschen, Hinweis im Packer. Keine Pseudonymisierung in 1.0.
- **Markierung verdächtiger Inhalte:** Ein Erkenner für Anweisungen in Dokumenten setzt `taint: suspicious`. Der Packer kennzeichnet solche Blöcke. Das ist eine Markierung, kein Schutzversprechen; ein blockierender Klassifikator ist nicht vorgesehen.
- **Fehlerliste:** Dokumente, die an Grenzen, Parsern oder Einbettung scheitern, landen mit Ursache und Zähler im Speicher; `contextra ingest --retry-failed` versucht sie erneut. Ein einzelner Fehler stoppt nie den Lauf.

### 7.3 Chunking

- Ein einziger Besitzer: `contextra-ingest`. Reine Funktion `(Text, ChunkConfig) → Vec<Chunk>`, deterministisch, mit Golden-Tests.
- **Größen in Tokens** (Startwerte, Messung im Experiment CTX-3): Ziel 250, Maximum 400, Minimum 60. Gezählt wird mit der konservativen Schätzung aus 8.6, bis der Tokenizer des Modells gemessen ist. Der frühere Ansatz in Wörtern und Zeichen je 4 wird aufgegeben.
- **Überlappung:** 0 an strukturierten Grenzen (Überschrift, Absatz, Paragraph, Tabelle, Codeblock). Nur bei unstrukturierter Prosa oberhalb des Maximums genau ein Satz.
- **Schnittpriorität:** Codeblock > Überschrift > Absatz oder Klausel (§, Art., nummerierte Absätze) > Tabelle (zeilenweise, Kopfzeile wiederholt) > Listengruppe > Satzgrenze (mit deutscher Abkürzungsliste: Abs., Nr., z. B., gem., vgl., Dr., GmbH, Mio., Ordnungszahlen) > Wort.
- **Metadaten je Chunk:** `heading_path` (höchstens 6 Ebenen), `section_id`, Seite (falls bekannt), Vorgänger- und Nachfolger-Slot. Der Abschnittspfad wird dem Einbettungstext vorangestellt und im Volltext mit Gewicht 2,0 indiziert; im gespeicherten Text wird er nicht wiederholt.
- **Kopfzeile für Einbettung:** `[Dokumenttitel | Datum | Abschnittspfad]`.
- Eine Änderung der Chunk-Konfiguration erhöht `chunk_cfg_version` und erzwingt beim nächsten `upsert` neues Chunking.
- **Explizite Verweise** (z. B. „§ 433 Abs. 2 BGB“) sind als optionales Feature `struct-links` vorgesehen, standardmäßig aus, nur für explizite Strukturkanten, nie für semantische Nachbarschaften.

### 7.4 Embedding-Ökonomie

- **Stapel:** Standard 32 Chunks je Anfrage, eine Anfrage gleichzeitig je Anbieter.
- **Ableitungs-Zwischenspeicher:** Schlüssel `blake3(normalisierter Text ‖ Abschnittspfad) ‖ Fingerprint`. Unveränderte Chunks werden beim erneuten Einlesen nicht neu eingebettet; ihr Vektor wird aus dem bestehenden Slot übernommen.
- **Exakte Dubletten** innerhalb einer Collection teilen sich einen Vektor; die zweite Fundstelle ist ein Alias, und das Ergebnis nennt alle Quellen.
- **Zwischenspeicher für Anfragen:** 256 Einträge, Schlüssel normalisierte Anfrage und Fingerprint.
- **Bulk-Ingest:** Commits bündeln bis 64 Dokumente oder 4 MiB; jedes Dokument bleibt atomar. Begründung: Ein `fsync` kostet auf R1 rund 5,8 ms; ein Commit je Chunk begrenzte den Durchsatz auf etwa 170 Chunks je Sekunde.
- **Wiederaufnahme:** Fortschritt je Datei (Pfad, Änderungszeit, Größe, Inhalts-Hash) liegt im Speicher. Ein abgebrochener Lauf setzt fort; unveränderte Dateien werden übersprungen. Fortschritt ist sichtbar (Standardfehler oder MCP-Fortschrittsmeldung).

## 8. Abruf

### 8.1 Mandanten-Schlüsselraum

Standardmandant `1`, System `0`. Alle Schlüssel liegen unter `t:{tenant}:…`. Es gibt eine Collection-Registrierung.

### 8.2 Hybrid-Pipeline

1. **Snapshot festhalten** (Pin) auf eine veröffentlichte `CommitSeq`, bevor ein Signal läuft.
2. **`QueryScope`:** `{seq, tenant, allowed, exclude_tainted}`. `allowed` = Metadatenfilter ∩ Zugriffsfilter des Anfragenden ∖ gesperrte Slots (G1) ∖ Markierung (optional). Alle Signale und die Nachladung nehmen nur `&QueryScope`. Es gibt keine Varianten ohne Scope. Jedes Signal prüft die Sichtbarkeit in O(1).
3. **Signale parallel** (Rechen-Pool): Vektor und Volltext; der Graph nur mit Feature und gesetzten Ankern. Kandidatenpool je Signal `max(4 · k, 50)`.
4. **Fusion:** gewichtete Reciprocal Rank Fusion (RRF) mit `k = 60` und Gewichten Vektor 1,0 / Volltext 0,65 / Graph 0,35 (dieselbe Relation wie 0,5 / 0,325 / 0,175; eine Konstante). Kalibrierbar je Collection über `contextra eval --calibrate`. Experiment E-F1: konvexe Kombination mit beschränkter Normalisierung (nicht Min-Max) als einzige Alternative. Entfällt: mRRF, Resonanzbonus, Routing per Anfrage. Teilausfälle: Standard `BestEffortDegrade` mit Feld `degraded`; `FailFast` und `RequirePrimarySignal` je Anfrage wählbar. Top-k deterministisch (`total_cmp`, Tie-Break über Slot), per `select_nth_unstable`.
5. **Optionales Reranking** (Feature `rerank`, standardmäßig aus): Cross-Encoder mit INT8 auf den besten `max(rerank_k, 4 · k)` Kandidaten, feste Frist, Umgehung bei reinen Kennungsanfragen. Ziel: p50 ≤ 100 ms für 50 Paare (Experiment E-R1); sonst bleibt es aus.
6. **Genau eine Nachladung** der Top-k-Slots unter derselben `seq`. Ersetzte Fassungen werden unter derselbe `seq` ausgewertet. Unsichtbare Kandidaten erreichen die Nachladung nie.

**Gates (R1, 100k Chunks, 384 Dimensionen, ohne Einbettung):** Hybrid-Anfrage p50 ≤ 2 ms, p99 ≤ 8 ms, Heap ≤ 256 KiB.

### 8.3 Vektorindex

- **Normalisierung beim Einfügen:** L2 mit f64-Akkumulation. Abgelehnt werden NaN, Unendlich, Subnormalwerte und Nullvektoren (Norm < 10⁻¹²).
- **Quantisierung:** affines SQ8 je Vektor (8 Byte Metadaten plus 1 Byte je Dimension) mit Mittelwertzentrierung. Die besten `max(2 · k, 64)` Kandidaten werden in voller Genauigkeit (f32) nachbewertet, geladen per `pread` über den Cache. RaBitQ ist in 1.0 nicht vorgesehen; Wiederaufnahme nur, wenn Messungen bei ≥ 768 Dimensionen oder eine Speicherverletzung es verlangen.
- **Flacher Schwanz:** Neue Commits landen im flachen Schwanz `[abgedeckt, nächster Slot)` mit 4 096 bis 8 192 Slots. Suche = HNSW auf `[0, abgedeckt)` vereinigt mit flachem Scan auf dem Schwanz, jeweils geschnitten mit `allowed ∩ has_vector`. Commits warten nie auf den Graphen.
- **Grenze flach gegen HNSW als Bytes, nicht als Anzahl:** Schwelle = 16 MiB SQ8-Nutzlast (Startwert; Experiment E-V1). Das ergibt grob 42 800 Vektoren bei 384 Dimensionen, 21 600 bei 768 und 16 300 bei 1024. Unterhalb der Schwelle gibt es keinen Graphen. Oberhalb baut ein Hintergrundauftrag den Graphen; bis zur Veröffentlichung bleibt der flache Scan aktiv. Fallen nach Löschungen unter die Hälfte der Schwelle, wird der Graph bei der Verdichtung verworfen.
- **HNSW-Parameter (Startwerte):** `M = 16`, `M0 = 32`, `ef_construction = 200`, `ef_search = 64–96`, mindestens `2 · k`. Die Suche ist rein lesend; Telemetrie wird stichprobenartig mit `try_write` erfasst; Suchzustand je Thread mit Epochen-Besuchsmenge.
- **Löschen ohne Neuaufbau:** gelöschte Knoten werden per Nachbelegung repariert (Eingangsnachbarn bekommen Kandidaten aus der Zwei-Schritt-Umgebung; Diversitätsauswahl; deterministischer Nachfolger des Einstiegspunkts). Der Knotengrad je Knoten wird gezählt, um isolierte Knoten in O(1) zu finden. Erreicht der Anteil gelöschter Knoten 20 % (Startwert; Experiment E-V2), baut ein Hintergrundauftrag neu. Der partielle Neuaufbau entfällt; er senkte bei 50 % gelöschten Knoten den Recall auf 0,436.
- **Gefilterte Suche:** (A) Ist `|allowed|` unterhalb der Schwelle, exakter Scan über `allowed`. (B) Sonst Traversierung mit Nachfüllen bis `k`. Liefert (B) nach `ef` Schritten weniger als `k` Treffer, fällt die Anfrage auf (A) zurück. Die Umschaltgrenze misst E-V3 (Selektivität 0,1 %, 1 %, 5 %, 20 %).

### 8.4 Volltext

- **Segmentmodell:** Postings über `ChunkSlot` in unveränderlichen Segmenten (Lexikon, delta-kodierte Slots, Termhäufigkeit, Längen) plus einem Speicher-Schwanz, der beim Flush zum Segment wird. Hintergrundverschmelzung. Löschen nur über die Sichtbarkeitstabelle; es gibt keine Umschreibung je Term. Das beseitigt die quadratische Umschreibung, das Verlustrisiko bei nebenläufigen Aktualisierungen und den Lesezugriff je Anfrage.
- **Analyse (Deutsch):** Unicode NFC, Kleinschreibung, `ß` zu `ss`, Umlautfaltung im Feld `body_de`. Das Feld `body_exact` bewahrt Kennungen unverändert (Paragraphen, Aktenzeichen, Normen, IBAN, Versionsnummern, Pfade, `camelCase`, `snake_case`). Bindestrichwörter erzeugen zusätzlich ihre Teile. Komposita werden zerlegt (Score-Schwelle 0,5, Mindestlänge 8 Zeichen, das Vollwort bleibt erhalten); nur im Volltextpfad, nie vor der Einbettung. Prüfung: Golden-Test mit mindestens 500 Komposita. Eine leichte Stammformreduktion nach Savoy wird per E-T1 geprüft; ein aggressiver Stemmer ist ausgeschlossen.
- **Felder und Gewichte:** `heading` 2,0; `body_exact` 1,5; `body_de` 1,0.
- **Parameter (Startwerte):** `k1 = 1,5`, `b = 0,75`; Experiment E-T1 mit `k1 ∈ {0,9; 1,2; 1,5}` und `b ∈ {0,4; 0,75}`.
- **IDF nicht negativ:** `IDF(t) = ln(1 + (N − df + 0,5) / (df + 0,5))`.
- **Ausführung:** Bis 250 000 Chunks je Segment wird exhaustiv (TAAT) mit einem Fenster von 16 000 Dokumenten und 64 KiB Akkumulator gewertet; darüber Block-Max MaxScore. Der WAND-Pfad bleibt nur, wenn LEX-4 einen Gewinn zeigt. Der frühere Fehler in WAND (Verwendung von `max_doc_len`) besteht im Code nicht: Dort wird korrekt `min_doc_len` verwendet.
- **Statistik je Anfrage über den erlaubten Bereich:** `N = |allowed|`, `df(t) = |postings(t) ∩ allowed|`, mittlere Länge über `allowed`. Ohne Einschränkung gelten inkrementelle Zähler je Generation; mit Einschränkung ein Zwischenspeicher unter einem Schlüssel aus Label-Hash, Markierungsflag, Generation und sichtbarer Sequenz. Nicht zugängliche Dokumente beeinflussen keine Werte.

### 8.5 Zugriffsfilter

- Jedes Dokument trägt bis zu 32 Zugriffslabels. Ein Anfragender trägt eine Menge Labels. Erlaubt ist ein Dokument ohne Label oder mit mindestens einem gemeinsamen Label. Je Label gibt es eine Bitmap.
- Der Filter wirkt **vor** dem Ranking; die Nachladung prüft das Label erneut.
- **Grenze:** Die Antwortzeit hängt von der Größe des erlaubten Bereichs ab. Wer Mengen- und Zeitverhalten trennen muss, nutzt getrennte Collections oder Mandanten.
- Der MCP-Server setzt die Labels aus seiner Startkonfiguration (`--principal-labels`). Er authentifiziert keine Nutzer.

### 8.6 Kontext-Packer `recall`

`recall(anfrage, Optionen { budget_tokens, tokenizer, max_chunks_per_doc = 3, neighbor_expand = 0, mmr = aus, order = StableFirst, render = Compact })`

1. **Kandidaten:** Hybrid-Suche mit `k = 50`.
2. **Vielfalt:** höchstens 3 Chunks je Dokument; byte-gleiche Chunks werden zusammengefasst.
3. **Nachbarn:** standardmäßig aus. Ist es an, werden Nachbarn desselben Abschnitts mit überlappenden Spannen vereinigt.
4. **Auswahl:** gierig nach Ergebnis je Tokenkosten bis `budget_tokens` mit 3 % Sicherheitsreserve. Passt ein Block nicht ganz, wird er auf das Satzfenster mit der höchsten Dichte von Anfragebegriffen gekürzt, nie mitten im Satz. Ein einzelner Block über dem Budget wird nur so aufgenommen (Fortschrittsgarantie).
5. **Reihenfolge `StableFirst`:** nach `(doc_key, chunk_index)`. Gleiche Treffer ergeben byte-gleiche Präfixe und nutzen den Präfix-Zwischenspeicher des Inferenzservers. Alternative `EdgesFirst` nur zur Messung.
6. **Darstellung:** `[n] Titel › Abschnitt (Seite) …Text…`. Jeder Belegblock ist mit einer Marke eingefasst: `hex16(BLAKE3-keyed(installationsschlüssel, Blocktext))`. Kommt die Marke im Belegtext vor, wird mit einem Zähler neu gebildet. Steuerzeichen werden aus Belegen entfernt. Die Antwort enthält die Belegliste (Handle, Dokumentschlüssel, Quelle, Seite, Abschnittspfad, Ergebnis, Markierung, personenbezogene Daten) und `omitted` (Anzahl und Handles der weggelassenen Kandidaten). Handles sind kurz und gelten nur je Antwort.
7. **Determinismus:** Gleiche Anfrage ergibt byte-gleichen Kontext.
8. **Zeichen je Token (Startwert 2,5):** Gezählt wird `ceil(utf8_zeichen / zeichen_je_token)`. Der früher verwendete Wert 3,0 ist für Deutsch zu optimistisch: Ein größerer Teiler liefert weniger geschätzte Tokens. Der Wert wird je Modell gemessen (E-P1).
9. **Zusicherung (optional, E-A1):** Eine Vertrauensstufe `High`, `Medium` oder `Low` aus der Form der Trefferwerte (bester Wert, Abstände zwischen den besten Werten, Abdeckung der Anfragebegriffe, Überlappung der Signale), auf dem Prüfsatz kalibriert. Bei `Low` wird `abstain_recommended` gesetzt. Standardmäßig aus, bis kalibriert; keine starre Kosinusschwelle.

### 8.7 Graph und Ersetzungen

- **Graph** (Feature `graph`, standardmäßig aus). Einschaltkriterium: Hybrid mit Graph schlägt Hybrid ohne Graph auf dem Prüfsatz um mindestens 0,02 nDCG@10 und erfüllt die Graph-Gates. Personalisierter PageRank, Gemeinschaftserkennung, Hyperkanten und Zusammenfassungsbäume sind nicht Teil von 1.0.
- **Ersetzungen** (unabhängig vom Feature): Verweise zwischen Dokumenten sind Metadaten. Vier Regeln:
  1. Eigenschaft des Bestands, nicht der Trefferliste: Ein unter `seq` ersetztes Dokument ist in keinem Signal Kandidat, unabhängig davon, wie gut die neue Fassung passt. Der Ausschluss wirkt vor dem Top-k.
  2. Das Löschen der Quelle belebt nichts. Nur das ausdrückliche Entfernen des Verweises hebt die Ersetzung auf. Das Löschen des Ziels entfernt seinen Eintrag.
  3. Die Sichtrechte der Quelle zählen nicht; die Mandantengrenze zählt. Eine für den Anfragenden unsichtbare Fassung desselben Mandanten verdrängt trotzdem.
  4. Ersetzt ist nicht gelöscht: `ret_seq` bleibt unberührt; `include_superseded` und direkter Zugriff sehen das Dokument weiter. Trefferzustände: `Current`, `Superseded`, `Historical`.
- **Strukturmetadaten** (Vorgänger, Nachfolger, Abschnitt) sind in 1.0 Teil der Chunks.
- **Automatische Extraktion** von Beziehungen ist standardmäßig aus und nur nach einem Nachweis im Prüfsatz einzuschalten.

### 8.8 MCP-Oberfläche

Drei Rechtestufen, insgesamt höchstens 8 Werkzeuge; `tools/list` zeigt nur die freigegebenen.

- **Stufe 1 (Standard, nur Lesen):** `contextra_search`, `contextra_recall`, `contextra_get`, `contextra_collections`, `contextra_explain`.
- **Stufe 2 (`--allow-write`):** zusätzlich `contextra_write` (Einfügen oder Ersetzen per Parameter) und `contextra_delete`.
- **Stufe 3 (`--allow-erase`):** zusätzlich `contextra_erase` mit Modus `dry_run`, `execute` oder `status`. Ausführung nur mit `confirm: true`.
- Nicht im MCP: Anlegen und Entfernen von Collections, Verdichtung (CLI und Hintergrund). Entfallen: `forget`, `cloud_query`, `consolidate` und das Python-Paket.
- Stdio, kein Netzwerk-Listener. Fehler sind lesbar: Klasse, Code, Ursache, nächster Schritt; nie Dokumenttext oder Geheimnisse.

## 9. Ressourcen, Plattformen, Betrieb

### 9.1 Speicherbuchhaltung und Lastkontrolle

Ein einziger sperrfreier Zähler (atomarer Wert) verwaltet alle Speicherklassen. Es gibt zwei Profile mit demselben Code:

| Klasse | Standard (Gate 512 MiB RSS, 100k × 384) | Skalierung (bis 1 Mio. × 1024, bis 2,0 GiB) |
| --- | --- | --- |
| Zwischenspeicher S3-FIFO (Tabellen, Postings, Rescoring, Zugriffsstatistik) | 45 % | 40 % |
| Vektorkern (SQ8-Codes, HNSW-Schicht 0) | 35 % | 45 % |
| Speicher-, Vektor- und Textschwanz | 10 % | 10 % |
| Abfrage-Arbeitsspeicher und Anfragen in Bearbeitung | 10 % | 5 % |

Weil Lesen über `pread` läuft, zählt jede Dateilesung in der Buchhaltung; das schließt die frühere Abweichung zwischen Budget und RSS-Gate.

**Schreibseite.** Überschreitet der Speicher- und Anhangbedarf seinen Anteil, wartet ein Commit bis zu 2 s und erhält danach `Overloaded { retry_after_ms }`.

**Leseseite.** Semaphor mit `max_concurrent_queries` (Standard: Anzahl Kerne), Wartezeit bis 1 s, danach `Overloaded`.

**Einbettungswarteschlange.** 1 024 Chunks; darüber `Overloaded`.

**Verdichtung drosseln.** Leerlauf 32 MiB/s; bei mindestens einer laufenden Vordergrundanfrage 8 MiB/s. Arbeit in Schritten von 1 MiB mit Abbruchpunkten, Hintergrundpriorität des Betriebssystems. Gate: Anfrage-p99 während Verdichtung ≤ 2 × p99 im Leerlauf.

**Speicher voll (`ENOSPC`).** Zustand `ReadOnlyDegraded`. Lesen läuft, Schreiben liefert den Fehler, `erase` nutzt die Reserve. Rückkehr in den Normalbetrieb, sobald der freie Platz mindestens `erase_reserve_bytes` plus Speicheranteil beträgt; Prüfung alle 5 s. Die Rückkehr ist automatisch zu implementieren; heute fehlt sie.

**Lesehalter.** Höchstalter 60 s (Abschnitt 6.6); `max_active_snapshots` begrenzt die Anzahl (`Overloaded`).

### 9.2 Plattformen

- **Stufe 1:** Linux auf `x86_64` und `aarch64` (glibc); macOS auf `aarch64` und `x86_64`; Windows 10 22H2 oder neuer sowie Windows 11 auf `x86_64` (MSVC).
- Ziel: Die CI baut und testet alle drei Betriebssysteme bei jedem Schritt und blockiert bei Fehlern. Heute blockiert nur Linux; macOS und Windows laufen nicht blockierend.

### 9.3 Dateisysteme und Besonderheiten

- Die Dateisystemklasse wird beim Start bestimmt. **Abgelehnt** (`UnsupportedFilesystem`): Netzlaufwerke (SMB, NFS), FUSE, Synchronisationsordner (OneDrive, Dropbox, iCloud Drive, Google Drive), exFAT und FAT32.
- **Mit Hinweis erlaubt:** btrfs, ZFS, APFS, ReFS. Auf Copy-on-Write-Dateisystemen bedeutet „purged“ nur „nicht mehr in aktiven Dateien“.
- **Windows:** Umbenennen über `MoveFileExW` mit Ersetzen und Schreiben bis zum Datenträger. Der Verzeichnis-Sync meldet `UnsupportedOnPlatform` und vergiftet nicht. Der Gesundheitsstatus `dir_sync` bleibt `Unproven`, bis ein Absturztest auf NTFS es belegt. Die Manifest-Generationen (6.8) verbessern die Lage, ersetzen den Nachweis aber nicht.
- **Abgebildete Dateien:** In 1.0 gibt es keine, außer hinter einem Feature. Dateien werden erst nach dem letzten Lesezugriff entfernt.
- **Pfade:** Die Bibliothek rät keine Pfade. Standardverzeichnisse bestimmt nur die CLI (Konvention je Betriebssystem).

### 9.4 Betrieb und Diagnose

`contextra doctor` prüft:

- Plattform und Dateisystemklasse, freien Platz, Reserve für Neuschreiben (`Ok`, `Missing`, `Unproven`)
- Auslagerungsspeicher (aktiv, verschlüsselt, unbekannt) und Speicherabbild-Einstellung (nur Diagnose)
- Verzeichnissperre, Erreichbarkeit des Anbieters, Fingerprint-Konsistenz, ausstehende Einbettungen
- `wal_tail_loss`, Quarantäne mit Alter und blockierten Löschaufträgen
- Speicherformat (`UnsupportedStoreVersion` mit Hinweis auf Neueinlesen)
- Laufzustand: `Running`, `ReadOnlyDegraded`, `Poisoned`

**WAL-Werkzeuge:** `contextra wal inspect` und `contextra wal repair` (mit `--to-last-valid`, `--accept-tail-loss`, `--truncate-from-seq <seq>`, `--discard-quarantine`).

**Sicherung:** `contextra backup <ziel>` und `contextra restore <quelle>`.

**Protokoll.** Nur auf dem Standardfehlerkanal. Keine Inhalte, keine Suchtexte; nur Kennungen, Längen und Hashes.

**Ausgang ins Netz.** Eine Zulassungsliste prüft die aufgelöste Adresse, nicht nur den Namen (Schutz gegen DNS-Umlenkung). Das Ausgangsprotokoll ist standardmäßig an.

## 10. Prüfung, Gates und Messwerte

### 10.1 Prüfkette (CI)

**Auf allen drei Betriebssystemen, blockierend:** Formatierung (`fmt --check`); Lint-Gate im Produktionscode mit `-F` (Zero-Panic, Abschnitt 4 R1); `clippy --all-targets -D warnings`; Gate „kein stilles Verwerfen“; `test --workspace --locked`; Architekturprüfung (Abhängigkeiten inkl. Build- und Dev-Abhängigkeiten, `benchmarks/`, Gates für `u64::MAX` und `from_wire`, Kategorien und Obergrenzen der Ausnahmen, Liste der Schlüsseltypen).

**Nur Linux:** `cargo deny` mit Prüfung der Ablaufdaten; `cargo audit`; Löschprüfung; Wortwahlprüfung mit Selbsttest; Prüfung der Feature-Grenzen (Testfunktionen nie im Release-Baum); Release ohne Fehlerinjektion; `cargo fuzz build` für alle Ziele; Dokumentationsprüfung mit Selbsttest; Git-Hygiene.

**Nightly:** Loom-Modelle für Snapshot-Register (L1), WAL-Schreib-Aktor (L2) und Applier mit `visible_seq` (L3); Miri für Systemschicht, SIMD-Fallback und die Parser von WAL, Manifest und Vektorsegmenten; Fuzz-Smoke 60 s (JSON-RPC und Erkenner für Anweisungen); Abnahme E2E-0 auf allen drei Betriebssystemen.

**Abschlussprüfung** gibt Erfolg nur aus, wenn alle Pflicht-Gates grün sind.

**Regeln.** Gates werden nur verschärft. Ignorierte Tests tragen Meilenstein und Grund; das Ziel bei Release ist null. Ein Test wird nie abgeschwächt, um grün zu werden.

### 10.2 Absturz- und Fehlermatrix

Pflicht bei jeder Änderung an WAL, Flush, Manifest, atomarem Schreiben, `fsync`, Dokumenttransaktion und Ingest-Fortschritt:

- deterministische Tests mit `CrashVfs` und `FaultVfs` an jedem Absturzpunkt; die Matrix ist eine echte Datei im Testkit, und der Status „grün“ ist nur mit erzeugtem Nachweis erlaubt
- Klassifikation des letzten Frames: `Torn`, `Ambiguous` unter `Quarantine` und `Fail`, `Corrupt`
- Zeugenprotokoll bei Unterprozessen: Der Elternprozess prüft mindestens eine Bestätigung, bevor er beendet
- Fixtures für `MFW5` mit und ohne Verschlüsselung
- Ablehnung von Altbeständen (alte WAL-Versionen, Intent-Schlüssel, Speicher ohne `keys.hdr`) mit `UnsupportedStoreVersion`; das Verzeichnis bleibt bitgleich
- Ergebnistests für `CommitOutcome`; Fehler beim Abspielen ergibt `WalApplyFailed`; Quarantäne blockiert `erase`
- Speicherprobe beim Abspielen: 1 GiB WAL unter 64 MiB RSS
- Abbruchtest des Ingest-Workers
- Speicher-voll-Test: `ReadOnlyDegraded`, danach `erase` mit Reserve bis `purged`; Absturz zwischen Verkleinern der Reserve und Umbenennen
- Rot-Probe je Schicht: Eine blinde Prüfroutine macht den Nachweis ungültig
- Absturz zwischen Anhängen und Sichtbarkeit: das Dokument ist in allen Signalen oder in keinem
- Absturz an jedem Schritt des zusammengeführten Flush: das Manifest zeigt alt oder neu, nie gemischt
- Neustart nach `kill -9` ist äquivalent zum Vorher
- korrupter Datensatz oder Segment ergibt einen typisierten Fehler oder Quarantäne

### 10.3 Produkt-Abnahme (gegen das Release-Binary ohne Testfunktionen)

- **E2E-0:** frisches Verzeichnis; Einlesen eines Testordners (Markdown, PDF, DOCX); Suche findet das Kennwort mit Quelle; `delete`; Suche leer; Neustart; weiterhin leer. Alle drei Betriebssysteme.
- **E2E-1:** MCP über Stdio: `initialize`, Einfügen eines langen Dokuments (mindestens 3 Chunks), Suche, später `recall` mit Budget, `delete`, danach nichts auffindbar. Alle Betriebssysteme.
- **E2E-2:** Start ohne Anbieter: BM25-only mit `degraded`; Start mit Anbieter holt ausstehende Vektoren nach. Linux.
- **E2E-3:** `kill -9` während Bulk-Ingest; Neustart setzt fort; kein halbes Dokument sichtbar. Linux und Windows.
- Oberfläche (später): Start ohne Anbieter; Herunterfahren innerhalb der Zeitgrenze, Sperre frei; Löschen über die Oberfläche; Probelauf stimmt mit der tatsächlich gelöschten Anzahl überein.

**Unterbefehle des Binarys (verbindlich):** `ingest`, `search` (mit `--json`), `delete`, `erase`, `doctor`, `wal inspect|repair`, `backup`, `restore`, `reembed`, `eval`, `mcp`, `ingest-worker`. Umgebungsvariablen: `CONTEXTRA_EMBEDDER` und weitere, je Hilfe.

### 10.4 Benchmarks (Referenzhost R1)

**Messregeln.** Kein Swap; Temperatur unter 85 °C; Streuung unter 15 %; keine Einzelläufe; eine ungültige Messung zählt als Fehlschlag. Absolute Werte gelten nur auf R1; auf anderen Rechnern gelten nur Verhältnis- und Skalierungsgates. Gates werden nur verschärft.

| Bereich | Gemessen auf R1 | Gate |
| --- | --- | --- |
| Fusion (RRF), 2 × 10 000 | 11,46 ms | ≤ 600 µs |
| Speicher-Tabelle, gleichzeitige Schreibvorgänge | 2,89 ms | ≤ 1,8 ms |
| Tabellen-Punktzugriff ohne Zwischenspeicher | 9,4 µs | ≤ 2 µs |
| Bereichsscan gegen Vergleichsspeicher | 3,83× | ≤ 1,2× |
| Gemischte Last gegen Vergleichsspeicher | 1,83× | ≤ 1,3× |
| Zufallslesen gegen Vergleichsspeicher | 0,93× | ≤ 0,8× |
| Öffnen und Schließen des Speichers | 50,5 ms | ≤ 5 ms |
| HNSW-Suche, k = 10, 100k × 384, p50 | 28,4 µs (kleiner Index) | ≤ 150 µs |
| Gefilterte Suche, 1 % | 809 µs | ≤ 150 µs |
| Recall@10 auf echten Einbettungen, ef = 64 | 0,604 (nur Zufallsdaten) | ≥ 0,95 (Fixture 5 000 × 384 f16; auf R1 ≥ 25 000 Chunks) |
| Flacher Scan 20 000 × 384, SQ8 mit Rescoring, p50 | – | ≤ 1 ms |
| Hybrid-Anfrage 100k × 384 | nicht gemessen | p50 ≤ 2 ms, p99 ≤ 8 ms, ≤ 256 KiB Heap |
| Packer `recall` über 50 Kandidaten | – | ≤ 0,5 ms zusätzlich |
| Analyse kurzer deutscher Text | 3,68 µs | ≤ 2,5 µs |
| Einlesen ohne Einbettung | – | ≥ 2 000 Chunks/s Markdown; ≥ 200 Seiten/s PDF-Text |
| Erneutes Einlesen unveränderter Ordner | – | 0 Einbettungsaufrufe; ≥ 10× schneller als Erstlauf |
| Speicher 100k Chunks × 384, ohne Modell | – | ≤ 512 MiB RSS |
| Anfrage-p99 während Verdichtung | – | ≤ 2 × Leerlauf-p99 |
| Kaltstart bis zur ersten Antwort (100k) | – | ≤ 1 s ohne Modellladen |
| Schlüsselableitung (Argon2id) | – | ≤ 1 s |
| `fsync` je Commit | 4–5 je Dokument | ≤ 1 je Commit-Stapel (gemessen mit `strace -c`) |
| Bytes je Chunk, 384 Dimensionen | rund 4 KB JSON-Vektor, Text doppelt | Text einmal, Vektor nur im Segment |
| Snapshot-Suche gegen Suche, 10⁶ Retires | O(Kandidaten × Protokoll) | ≤ 1,2× |
| Einfüge-p99, 10k gegen 100k | HNSW synchron im Commit | ≤ 1,5× |
| Speicherzuweisungen je Anfrage | Kopie des Versionsprotokolls | nicht proportional zur Indexgröße |

### 10.5 Werte mit Messvorbehalt

Jeder Wert ist ein Startwert, bis das Experiment auf R1 einen Messwert liefert; dann ersetzt der Messwert den Startwert.

| Wert | Startwert | Experiment | Ersatz, falls nicht bestätigt |
| --- | --- | --- | --- |
| Schwelle flach gegen HNSW (Bytes) | 16 MiB SQ8 | E-V1: N ∈ {5k, 10k, 20k, 40k} × d ∈ {384, 768}; größte N mit p50 flach ≤ p50 HNSW bei Recall ≥ 0,95 | gemessener Übergang |
| Neuaufbau-Anteil HNSW | 20 % gelöschte Knoten | E-V2: Takt 10, 15, 20, 25 %; vier Seeds; 500 Anfragen | letzter Punkt mit Recall ≥ 0,95 |
| Umschaltgrenze gefilterte Suche | Bytegrenze wie oben | E-V3: Selektivität 0,1 / 1 / 5 / 20 %; 500 Anfragen | gemessene Grenze |
| Fusion | RRF k = 60; 1,0 / 0,65 / 0,35 | E-F1: konvex α ∈ {0,3 … 0,8}; RRF k ∈ {10, 20, 60} | RRF bleibt |
| BM25 k1 / b | 1,5 / 0,75 | E-T1 (Raster wie in 8.4) | Bestand |
| Gewicht Abschnittsfeld | 2,0 | E-T1 | 1,0 |
| Zeichen je Token | 2,5 | E-P1: 1 000 deutsche Chunks; Tokenizer aus ≥ 3 Modellfamilien; p95-Überlauf ≤ 5 % | Tabelle je Modell |
| MMR, Nachbarn | aus | E-P2: 350 Fragen bei 1 500 und 3 000 Tokens; nur bei Gewinn ≥ 0,02 | aus |
| Zwischenspeicher | S3-FIFO | E-S1: Spurwiederholung (50k Anfragen, 20 % Scans, 64 und 128 MiB); 5–15 % weniger Fehlzugriffe bei mindestens gleichem Durchsatz | S3-FIFO bleibt |
| Verdichtungsschwelle | 0,2 | Messung 10–30 %; größter Wert mit p99 ≤ 2 × Leerlauf | 0,2 |
| Fenster Neuschreiben bei Löschung | 5 s | Messung | 5 s |
| Argon2id Parallelität | p = 4 | Ableitung ≤ 1 s auf R1 | p = 1 |
| Speichergrenze Worker | 512 MiB | 95. Perzentil des PDF-Korpus | 1 GiB |
| Rerank-Latenz | p50 ≤ 100 ms, 50 Paare | E-R1 | Rerank bleibt aus |
| Zusicherung (Abstention) | aus | E-A1 auf Prüfsatz kalibriert | aus |
| Komposita-Zerlegung | an | Golden-Test ≥ 500 Komposita | aus |

### 10.6 Prüfsatz und Freigabe

- **Pflichtdatensätze:** (a) deutscher Unternehmenskorpus mit 450 Fragen, davon mindestens 20 % ohne Antwort, auf mindestens 25 000 echten Chunks; (b) Repositorykorpus mit mindestens 60 Fragen.
- **Messgrößen:** Recall@k, MRR, nDCG@10, p50 / p95 / p99; zu melden sind N und Teststärke.
- **Freigabe (Nichtunterlegenheit gegen den letzten Stand):** Δ nDCG@10 ≥ −0,02 und Δ Recall@10 ≥ −0,02, einseitiger gepaarter t-Test, α = 0,05, auf dem zusammengelegten Satz; p95 höchstens +20 %.
- **Verbesserung (neuer Standard):** Δ ≥ +0,02 mit gepaartem t-Test und Benjamini-Hochberg-Korrektur über alle Varianten.
- **Stichprobe:** Unter 450 Fragen ist das Ergebnis `INVALID`. Für Δ = 0,02 mit 80 % Trennschärfe sind rund 640 Fragen nötig; bis dahin gilt der Test als Regressionsgate und nicht als Nachweis einer Verbesserung.
- **Recall-Gates** laufen auf eingefrorenen echten Einbettungen; Zufallsvektoren nur als Belastungstest.

## 11. Arbeitsplan

Reihenfolge nach Nutzen und Abhängigkeit. Ein Meilenstein endet an seinem Gate. Einzelne Schritte innerhalb eines Meilensteins sind PR-große Änderungen mit eigenem Test. Der Fortschritt wird über Gates geführt, nicht über Dokumentstatus.

| Meilenstein | Inhalt | Gate |
| --- | --- | --- |
| **M0 Stabilisieren** | Rot-Tests für jede Befundklasse aus 12.2 (Ursache rot, nicht Zufall); Formatfixtures `store_format = 6`; Lint- und Gate-Prüfungen aktiv; Absturzmatrix als echte Datei; Dokumentprüfung und Wortliste reparieren (Formatabweichungen der Planzeilen, fehlende Crate-Pläne, Tabelle in 10.3); Nightly-Jobs Loom, Miri und Fuzz wieder lauffähig | Tests rot aus dem richtigen Grund; Prüfung auf Linux grün bis auf die dokumentierten Rot-Tests |
| **M1 Ein Commit-Pfad** | Engine schreibt nur über `submit_commit` mit `expected_version`; Applier für Vektor, Text und Zeit; Altpfad entfernt; Ein-/Ausgabe-Vorgänge ohne Zwischen-Commits (behebt die Befunde zu vier Commits je Transaktion, zu Vektoren nach `close()` und zu verlorenen Zwischenständen) | Dokument vollständig entfernt nach Neustart; Ergebnistests; Architekturprüfung: kein Transaktionspuffer außerhalb des Speichers; E2E-1 mit Suche |
| **M2 Durchstich** | Anbieter-Fabrik, degradierter Modus, Ingest-Crate mit Textformaten, CLI `ingest`, `search`, `delete`, `doctor`; einziger Chunker; Kontextlängen-Schutz | E2E-0 (Textformate) und E2E-2 grün auf Linux |
| **M3 Sichere Löschung** | Restore mit Sperre fail-closed; vollständiges Entfernen je Dokument; Prüfnachweis mit Positivkontrolle und Wertbytes; Stufen in allen Antworten; Wortliste | Dokumentlöschung dreimal stabil; Scanner-Rot-Probe grün |
| **M4 Härten** | Fehlerklassen; echte Dateisystem-Klassen; `DirSyncStatus`; `SnapshotExpired`; NaN-Prüfung an der Grenze; Tabellen Version 5 und `pread`-Lesepfad; ENOSPC mit Reserve und automatischer Rückkehr; `wal inspect` und `repair`; Abhängigkeiten bereinigen (`bincode`, `sha2`, Feature `docid-128`, Hardlinks); Schlüsselableitung mit Zeroize; Graph-Module entfernen; MCP-Stufen; Packer `recall`; Zugriffsfilter; Volltext über den erlaubten Bereich; Worker für PDF, DOCX, E-Mail mit Grenzen; Einbettungsökonomie und `reembed`; automatischer Flush; Manifest-Generationen (nach Entscheidung) | Abnahme aus 10.3 für alle Formate; Fuzz baut; Worker-Abbruchtest grün |
| **M5 Leistung und Messung** | zusammengeführter Flush, Segmente, Start ohne Neuaufbau; Prüfsatz und Experimente aus 10.5; Speicherprofile; Vollmessung auf R1 | 0 FAIL, 0 INVALID; Gates aus 10.4 erfüllt oder mit gemessenem Ersatz festgelegt |
| **Pilot** | Einsatz mit echten Daten nach M0 bis M4 | Pilot ohne Datenverlust; Fehlerliste ausgewertet |
| **M6 Freigabe 1.0** | Pakete je Betriebssystem; Software-Stückliste; Sicherung und Wiederherstellung; Freigabe-Checkliste | Release-Checkliste vollständig |

**Nach 1.0 (je nach Aufnahmekriterien aus 3.6):** Python-Paket, `privacy-lite`, Graph als Standard, Oberfläche (`contextra-gui`, mit Advisory-freier Abhängigkeit), weitere Formate, Sandbox für den Worker, strukturähnliche Verweise, eine zeitliche Gültigkeit je Chunk (nur nach Produktentscheidung, Abschnitt 14).

**Kriterium Abhängigkeitsprüfung für die Oberfläche:** Vor einer Freigabe darf `cargo deny` keine Ausnahme benötigen. Das Paket `eframe` in der bisherigen Version erzeugte eine offene Sicherheitsmeldung in der Schriftbibliothek und Lizenzen ohne Freigabe; deshalb bleibt die Oberfläche hinter einem Feature und außerhalb der Freigabe.

## 12. Befunde

Dieser Abschnitt hält fest, was am Code geprüft wurde und was offen ist. Die Stellen sind nach Inhalt benannt, nicht nach Kennung.

### 12.1 Prüfbefunde dieser Lesung (statisch, nicht kompiliert)

| Nr. | Befund | Auswirkung | Maßnahme (Meilenstein) |
| --- | --- | --- | --- |
| 1 | **Wiederherstellung umgeht die Löschsperre.** Die Sperre für gelöschte Schlüssel wird nur in Tests gesetzt; im Produktionspfad gibt es keinen Aufrufer. | Eine Sicherung kann gelöschte Daten wieder einspielen. Größter Befund. | Verdrahten, fail-closed (M3) |
| 2 | **Richtung der Annahme zu Zeichen je Token falsch.** Der Startwert von 3,0 Zeichen je Token wird als konservativ bezeichnet. Die Richtung ist falsch: Ein größerer Teiler liefert weniger Tokens. Für Deutsch zu optimistisch. | Zu große Kontexte, Kontextfenster des Modells überschritten | Startwert 2,5, messen (M5) |
| 3 | **Flache Grenze zählt Vektoren, nicht Bytes.** Bei 20 000 Vektoren mit 3 072 Dimensionen sind das rund 245 MB Rohdaten; die Grenze ist vom Modell abhängig. | Speicherverletzung bei hoher Dimension | Bytegrenze (M4/M5) |
| 4 | **Obergrenze der Werkzeuge widersprüchlich.** Eine Festlegung nennt 8, die Stufenregel ergibt 14. | Oberfläche zu groß | Stufen mit insgesamt 8 Werkzeugen (8.8) |
| 5 | **Entfernte Werkzeuge sind noch im Code.** Werkzeuge für Vergessen und Cloud-Abfrage sind vorhanden. | Unbeabsichtigte Oberfläche | Entfernen (M4) |
| 6 | **Nachweis für die Absturzmatrix fehlt.** Eine Festlegung verweist auf eine Datei, die es nicht gibt, und setzt den Status „grün“. | Abdeckung nur vorgetäuscht | Datei anlegen oder Festlegung streichen (M0) |
| 7 | **Tote Tests.** Zwei Testdateien rufen Methoden auf, die es nicht gibt, und sind in keinem Modul eingebunden. | Abdeckung nur vorgetäuscht | Einbinden oder löschen (M0) |
| 8 | **Argon2id mit einer Parallelität.** Der Standard nutzt nur eine Lane (`p = 1`); die 4 Kerne von R1 bleiben ungenutzt. | Schwächerer Schutz gegen parallele Angriffe als möglich | `p = 4` nach Zeitmessung (M4) |
| 9 | **Speicherbudget und RSS-Gate messen verschiedenes.** Abgebildete Seiten sind im Budget nicht enthalten, im Gate aber doch. | Gate und Budget widersprüchlich | einheitliche Buchhaltung (9.1) |
| 10 | **Größen der Abschnitte widersprüchlich.** Festlegung in Wörtern (300/450, Abweichungen je Formattyp), Code in Tokens (512, Obergrenze 614, 20 % Überlappung) mit Zeichen je 4. | Stilles Abschneiden bei 512-Token-Modellen (Hypothese) | Tokens, Startwerte 250 / 400 / 60 (7.3) |
| 11 | **Konfiguration verschluckt Fehler.** In der Chunk-Konfiguration wird ein Serialisierungsfehler mit `unwrap_or_default` verschluckt, ohne Ausnahmevermerk. | Verletzung der eigenen Regel R1; Prüfung am Code offen | Prüfen und beheben (M0) |
| 12 | **Verdichtung verdrängt den Lese-Zwischenspeicher.** Die Verdichtung nutzt denselben Cache ohne Umgehung. | Latenzspitzen während Verdichtung (Messung ausstehend) | Umgehung (M4) |
| 13 | **Abgebildete Dateien im Lesepfad.** Tabellen werden per Abbildung gelesen. | Nicht budgetiert, Probleme bei Abschneiden und unter Windows | `pread` (6.10) |
| 14 | **Dokumentfehler.** Eine Tabelle im Betriebsteil wird nicht als Tabelle dargestellt (Erklärungstext zwischen Kopf und Zeilen). | gering | in dieser Fassung nicht übernommen |

**Prüfung der Dokumentkonsistenz (Volllauf):** 49 Meldungen. Davon sind 18 Meldungen zu fehlenden Crate-Plänen: 3 sind echt (der Crate `contextra-rank` hat keinen Plan und wird verschmolzen; betroffen sind Abhängigkeiten von `mcp`, `types` und `bench`). 15 sind Fehlalarme: Die Prüfung erwartet eine andere Kopfzeile als die vorhandenen Dateien tragen. Die übrigen 31 Meldungen (Kennungen ohne Definition, Verweise auf fehlende Dateien, Pflichtabschnitte, Kanten-Spalten) wurden nicht einzeln bestätigt. Maßnahme: Format vereinheitlichen; die Prüfung danach neu bewerten (M0).

**Stand des Repositorys:** Die Planungsdateien nennen den Stand `5b38220`, der geprüfte HEAD ist `4f76d28`. Maßgeblich für Zeilenangaben ist der HEAD; die Abweichung ist zu klären.

### 12.2 Offene Befunde aus der Befundliste (Stand laut Liste)

Die Befundliste ist am HEAD teilweise veraltet. Der Status unten ist: **offen** = in dieser Lesung bestätigt oder nicht widerlegt; **erledigt laut Liste** = dort als behoben markiert, am HEAD nicht einzeln nachgeprüft.

**Kritisch (P0), offen:**

- Vier dauerhafte Schreibvorgänge je Transaktion; etwa 23 ms je Dokument bei `Synced`; das Ziel von 2 000 Chunks je Sekunde ist damit nicht erreichbar; Daten werden vor der Commit-Markierung sichtbar (M1).
- Nach `SIGKILL` öffnete der Speicher in 7 von 12 Läufen nicht; Stand am HEAD unbekannt (Zeugenprotokoll, M0).
- Kein automatischer Flush: Der Speicher wächst im Dauerbetrieb unbegrenzt (M4).
- Quadratische Umschreibung der Volltextlisten bei Einfügen; Lauf mit 100 000 Dokumenten scheitert unter 10 000 (M4).
- Nebenläufiger Test von Abschneiden und Leeren des WAL ist in mehreren Läufen rot; Ursache vermutlich Zustand außerhalb des Aktors (M1).
- Beim Neustart nach `close()` sind Vektoren verloren; es gibt keinen Wiederherstellungsweg im Applier (M1).
- Verlustbehaftete Segmentliste: Bei zwei Collections bleibt nur der Graph der zweiten referenziert (M4).
- Die Teilneuerstellung des HNSW senkt den Recall (0,436 nach 50 % gelöschten Knoten); wird entfernt (M5).
- Die CLI kennt den Unterbefehl `ingest` nicht; die Abnahme E2E-0 ist deshalb rot (M2).
- Das Freigabe-Gate (0 Fehler, 0 Zeitüberschreitungen, 0 ungültig) wurde in keinem Lauf erreicht (M5).
- Keine Loom-, Miri-, Speicher- und Fuzz-Läufe seit Anfang Dezember; Fuzz-Ziele waren nicht lauffähig (M0).
- Nicht geprüft: die Aufrufe der Lastkontrolle. Überlast-Fehler (`Overloaded`) nicht geprüft.

**Kritisch (P0), laut Liste erledigt:** Snapshot-Frist mit falschem Zeitbezug (monotone Stempel gegen Unix-Zeit); Lesepfade ohne Fristprüfung; Replay-Flush ohne Checkpoint; Flush nach Vergiftung; Dopplung von Schreibvorgängen auf denselben Schlüssel; zweites Entfernen desselben Slots; Vektor ohne Fingerprint und `NaN`; `next_slot` nicht im WAL; Löschsperre im Befehl `submit_commit` umgangen; leeres WAL-Segment nach Absturz; Altschlüssel nach Umstellung. Diese Punkte sind am HEAD nicht einzeln geprüft.

**Wichtig (P1), offen (Auswahl):**

- zwei Uhren (Engine-Transaktion gegen Speicher-Sequenz); nach jedem Neustart gleicher Einfügezeitpunkt aller Vektoren
- Snapshot-Suche kopiert das gesamte Versionsprotokoll
- Textstapel in einem fünften Commit; Kommentar „atomar“ falsch
- Kompensation löscht Indexeinträge, statt den Vorzustand herzustellen; Fehler beim Löschen nur protokolliert
- Fehler beim Schreiben von Markierungen verschluckt; Erfolg gemeldet
- Checkpoint-Aufbewahrung und Löschgarantie schließen sich aus
- Konsistenz des Katalogs nur prozesslokal
- `upsert` ohne Wirkung, auch wenn sich nur Zugriffslabels ändern
- beschädigter letzter Frame wird pauschal als abgeschnitten behandelt, nur protokolliert
- Abspielen liest die ganze WAL-Datei in den Speicher
- `let _ = ack.send(...)` an etwa 20 Stellen ohne Zähler; bei abreissendem Kanal erhält der Aufrufer einen Fehler nach erfolgtem Schreiben
- Abspielen lädt den ganzen WAL in die Speicher-Tabelle; Budgetüberschreitung nur als Warnung
- Quarantäne-Verzeichnis nicht in der Löschkette
- `ReadOnlyDegraded` ist nur als Variante definiert, wird nicht gesetzt; Budget nicht bindend
- Schreibverstärkung je Dokument (Vektor als JSON, Text doppelt, eine Transaktion je Einzelchunk)
- Laden des Vektorindex als Ganzes beim Start; überspringt Fehler still
- Abfangen von Panics wirkt (`catch_unwind`) nur bei `panic = unwind`; Profil setzt `abort`
- synchrones Warten im Commit-Pfad; Beobachter kopieren Einträge je Commit
- Stresstest mit Wanduhr-Schwellen flackert
- Flacher Scan fehlt im Code
- Hydration dreimal vor der Fusion
- MCP-Ingest je Chunk eine Transaktion
- Hyperkanten kopieren Abbildungen je Mutation; Kosten steigen superlinear
- Synchrone Vollverdichtung im Aufruferpfad
- Verdichtung des Graphen bei 100k Kanten: rund 645 s je Durchlauf (Ursache offen)
- Recall-Tests laufen in Zeitüberschreitung
- Verlorene Aktualisierung: zwei überlappende Transaktionen ändern dasselbe Dokument, beide melden Erfolg – offen
- Reinigung schreibt eine leere Artefaktliste; die Manifest-Historie übernimmt sie
- Kein `Zeroize` in Speicher und Systemschicht
- 192 verschluckte Fehler im Produktionscode (81 `let _` auf `must_use`, 86 `ok`, 25 `unwrap_or_default`)
- zwei Python-Prüfer mit Testcode-Heuristik; Ausschnitte verdecken etwa 5 900 Produktionszeilen
- CI nur auf Linux; 16 `#[ignore]` ohne Gate
- Der Scanner für Löschnachweise vergleicht nur Schlüssel, nicht Wertbytes
- kein Herzschlag bei Messläufen; ungültige Ergebnisse führen nicht zu einem Fehlschlag
- Messqualität: Auslagerung in großem Umfang, Temperatur weit über dem Ziel
- Laufzeitvergleich mit Vergleichsspeicher: nicht gleichwertige Schreibvergleiche
- Scan-Ergebnis „Schlüssel vorhanden“ ohne Prüfung der Werte
- Ein hartes 30-Sekunden-Zeitlimit bei der Reparatur beim Öffnen: das Öffnen scheitert, die Wiederherstellung beginnt neu

**Wichtig (P1), laut Liste erledigt:** Argon2id statt HKDF für die Passphrase; Kontrolle der Löschscanner (Positivkontrolle) als echte Prüfung.

**P2/P3 (Qualitäts- und Prozessmängel, Auswahl):** Sicherheit der Ausgangskontrolle (DNS-Umlenkung; Ausgangsprotokoll standardmäßig aus); Projektdatei ohne Lizenztext; Feature `test-utils` nicht definiert; Binary `contextra-measure` fehlt; ein Fuzz-Ziel für Graph-Persistenz baut nicht; fester persönlicher Pfad in Werkzeugen; leeres Feature `encryption-at-rest`, das acht Krypto-Tests abschaltet; Kommentare mit „verifiziert“-Aussagen ohne Beleg; `io_seam`-Prüfung mit verschluckter Ausnahme; Tests ohne Prüfung der Rechte (als `root` rot); Lauf auf geändertem Arbeitsstand (11 Schritte ungültig); Gates ohne Benchmarks gelten als bestanden; Reifegradangaben ohne Beleg.

### 12.3 Widerlegte Behauptungen

- **„WAND nutzt `max_doc_len`“:** falsch. Der Code nutzt `min_doc_len`.
- **„Verzeichnissperre über POSIX `F_SETLK`“:** falsch. Der Code nutzt `File::try_lock`.
- **„Nonce-Wiederverwendung macht die Verschlüsselung unsicher“:** übertrieben. AES-GCM-SIV leakt bei Wiederverwendung nur die Gleichheit von Klartexten; der Aufbau ist mit Test vertretbar.
- **„Rust-Verhalten bei abgebildeten Dateien“:** zutreffend als Risiko bei externen Änderungen; daher `pread` als Standard.

## 13. Bewertung der Vorschläge aus externen Entwürfen

Zwei externe Entwürfe (ohne Kenntnis des Projekts erstellt) enthielten eigene Vorschläge. Jeder wurde am Code oder an einer Rechnung geprüft. Maßstab: Ein Vorschlag wird übernommen, wenn er einen belegten Befund löst oder eine Messung verbessert; er wird abgelehnt, wenn er Komplexität ohne Nutzen bringt.

### 13.1 Übernommen

| Vorschlag | Entscheidung und Grund |
| --- | --- |
| Lesen über `pread` mit Zwischenspeicher statt Abbildung | Übernommen (6.10). Die Begründung ist belastbar: undefiniertes Verhalten, Signale beim Abschneiden, Windows-Sperre, fehlende Budgetierung. |
| Scanresistenter Zwischenspeicher S3-FIFO; Verdichtung umgeht ihn | Übernommen (6.10); Auswahl gegen SIEVE per Spurwiederholung (E-S1). |
| Flache Grenze in Bytes statt Anzahl | Übernommen (8.3), Startwert 16 MiB, gemessen. |
| Festes Neuaufbau-Kriterium mit Knotengrad und Nachbelegung | Übernommen (8.3). |
| Argon2id mit `p = 4` | Übernommen nach Zeitmessung (6.12). |
| Zwei Generationen des Manifests | Übernommen als Vorschlag (6.8); Formatentscheidung, Abschnitt 14. |
| Chunks in Tokens; keine Überlappung an strukturierten Grenzen | Übernommen (7.3). |
| Kennungs-Feld (`body_exact`) und Komposita-Zerlegung mit Golden-Test | Übernommen (8.4). Stammformreduktion nur als Experiment. |
| Begrenzte Normalisierung statt Min-Max als einzige Alternative zu RRF | Übernommen als Experiment E-F1 (8.2). |
| Bereinigung unsichtbarer Steuerzeichen und BiDi-Zeichen beim Einlesen | Übernommen (7.2). |
| Zwei Speicherprofile mit gleichem Code | Übernommen (9.1). |
| Verdichtung mit Drosselung je nach Last | Übernommen (9.1), Werte 32 und 8 MiB/s. |
| Marke je Belegblock: inhaltsgebunden | Ein Entwurf schlug eine Marke pro Sitzung vor. Verworfen: Die inhaltsgebundene Marke ist deterministisch und schützt gegen gefälschte Grenzen im Dokument (8.6). |
| Strukturmetadaten (Vorgänger, Nachfolger, Abschnitt) | Übernommen (7.3). Explizite Verweise bleiben optional. |
| Zustände `Current`, `Superseded`, `Historical` bei Anzeige | Übernommen (8.7). |
| Prüfsatz: gepaarter t-Test, Benjamini-Hochberg, Stichprobe 640 für 80 % Trennschärfe | Übernommen (10.6); bis 640 als Regressionsgate gekennzeichnet. |
| Werkzeuge der Oberfläche auf 8 begrenzt | Übernommen (8.8). |
| Erweiterter Speicher-Prüfanker im Manifest (Wiederherstellung) | bereits Bestand; beibehalten (6.2). |
| Abbruch der Verdichtung bei Schreibfehlern, Zustandsrollen | übernommen im Rahmen von R9. |

### 13.2 Zurückgestellt oder abgelehnt

| Vorschlag | Entscheidung und Grund |
| --- | --- |
| Sandbox für Parser mit WASM (wasmtime) in 1.0 | Zurückgestellt (7.2). Die Prozessisolation deckt die genannten Fehlerfälle ab; WASM bringt eine große Abhängigkeit. Die Aussage, die Grenze sei auf allen Betriebssystemen identisch, ist nicht belegt. |
| Zeitliche Gültigkeit je Chunk (gültig ab, gültig bis, Datumsextraktion) | Zurückgestellt. Das ändert die Aufnahme grundlegend; Produktentscheidung (Abschnitt 14). Das Zeitformat wäre ein 64-Bit-Zeitstempel in Millisekunden. |
| Episodisches Gedächtnis (Gesprächszüge, Sitzungsaggregation) | Nicht Teil von 1.0. Ausdrücklich umsetzbar als Dokumentmuster mit vorhandenen Bausteinen, ohne neue Komponente. |
| Neues Kopfformat `MFW6` mit Zeitlinien-Kennung | Abgelehnt für jetzt (6.2). Kein Gewinn gegen den Prüfanker. |
| RaBitQ als Quantisierung | Bedingt zurückgestellt; Auslöser: ≥ 768 Dimensionen oder Speicherverletzung nach Messung (8.3). |
| Gelernter Anfrage-Router | Abgelehnt (in beiden Entwürfen und in der Spezifikation ausgeschlossen). |
| Reranking standardmäßig an | Abgelehnt; Feature, standardmäßig aus (8.2). |
| Auto-Verkettung von Fassungen per MinHash | Abgelehnt. Nur als Vorschlag beim Einlesen oder als Soft-Dedup im Packer denkbar (ohne automatische Ersetzung). |
| Kaltstart-Prüfung mit eigenem Vektor-Snapshot per Lesen | Übernommen als Ziel: Kaltstart ≤ 1 s ohne Modellladen (10.4). |
| Ein-Thread-Verdichtung mit Leerlauf-Priorität | Übernommen (9.1). |
| Kryptografisches Löschen (Schlüsselvernichtung je Datensatz) | Abgelehnt (Abschnitt 2, Nicht-Ziele). |
| Mandanten-eigener Datenschlüssel | Zurückgestellt, bis es mehr als einen Mandanten gibt (Abschnitt 14). |
| Teilweiser Neuaufbau des HNSW | Abgelehnt (8.3). |
| Umfangreiche Speicherschicht mit Kostenplaner, Hardlink-Sicherungen, WASM-Verschmelzung | Abgelehnt: überkomplex (3.3). |
| Umwandlung von Zeilenfeldern beim Lesen | Abgelehnt. |

### 13.3 Widersprüche der Entwürfe und Auflösung

- **Abbildung oder `pread`:** aufgelöst zugunsten `pread` (6.10).
- **Scan-Geschwindigkeit für die Flach-Grenze:** Die Angaben streuen um den Faktor 6 bis 10. Es gibt keine übernommene Zahl; die Grenze wird gemessen (E-V1).
- **Neuaufbau bei 10 bis 20 %:** Ein Entwurf zitiert widerrufene Ergebnisse; übernommen wird das feste Kriterium 20 %, gemessen.
- **Zeichen je Token:** Die Entwürfe belegen keinen Wert am Embedder. Startwert 2,5 bis zur Messung.
- **Größe der Abschnitte:** Die Entwürfe nennen 120 bis 450 Wörter oder 256 bis 400 Tokens; umgerechnet liegen die meisten bei etwa 250 bis 400 Tokens. Gewählt: Ziel 250, Maximum 400, gemessen.
- **Reranker-Modell:** nicht auf R1 gemessen; Feature, standardmäßig aus.
- **Ort der Einbettung:** Auslagerung als Standard; Einbettung im Prozess nur, wenn eine Messung auf dem Zielgerät den Vorteil zeigt.

## 14. Offene Entscheidungen

Diese Punkte brauchen eine Entscheidung des Auftraggebers, weil sie Produktverhalten, Datenformate oder geschützte Dateien berühren. Zu jedem Punkt steht eine Empfehlung.

1. **Zielgerät.** Welches Asus-Modell und welches Betriebssystem? Empfehlung: Windows als Pflichtpfad führen, weil dort die Verzeichnis-Sicherung unbelegt ist (9.3).
2. **Mandanten.** Gibt es nur einen Nutzer und einen Mandanten? Empfehlung: ja. Dann entfällt der Schlüssel je Mandant; die Mandantenkennung bleibt im Schlüsselraum.
3. **Formatwechsel Manifest.** Zwei Generationen des Manifests (6.8) verändern das Format auf der Platte. Empfehlung: ja, mit Formatstand 7 und Neueinlesen der Altbestände, da es in 1.0 keine Migration gibt.
4. **Planungsdateien je Crate.** Erhalten oder in dieses Dokument überführen? Empfehlung: überführen; das vermeidet die Dopplung, die die Prüfung als Fehler gemeldet hat.
5. **Zeitliche Gültigkeit je Chunk.** Gewünscht? Empfehlung: erst nach dem Pilotbetrieb entscheiden.
6. **Zusicherung (Abstention).** Empfehlung: nur einschalten, wenn E-A1 auf dem Prüfsatz kalibriert ist.
7. **Schreibzugriff auf das Repository.** Der Klon ist nur lesbar; die Regeln des Repositorys verlangen Push auf `main`. Empfehlung: bis zur Klärung Patches liefern.
8. **Ersetzen der alten Dokumente.** Dieses Dokument soll die bisherigen Dateien unter `docs/` ersetzen. Das braucht eine Freigabe, weil die Pfade geschützt sind. Empfehlung: Freigabe, dann Ersetzen und Entfernen in einem Schritt.
9. **Mindestspeicher.** Gilt R1 mit 8 GB RAM als Untergrenze für das Gate 512 MiB, oder soll das Gate auf 4 GB Geräten gelten? Empfehlung: R1 als Untergrenze beibehalten.

## 15. Glossar

- **Chunk:** ein Textabschnitt eines Dokuments, Grundeinheit der Suche.
- **ChunkSlot:** dichte, anhängende Nummer eines Chunks je Mandant, Collection und Generation.
- **CommitSeq:** fortlaufende Nummer eines Commits; Grundlage aller Sichtbarkeitsprüfungen.
- **Retire:** Markierung eines Slots als entfernt ab einer Sequenz; die Daten bleiben bis zur Bereinigung.
- **Gate:** prüfbare Schwelle, bei deren Verletzung ein Lauf rot wird.
- **G1 / G3:** Stufen der Löschung: sofort unsichtbar (G1) bzw. physisch aus aktiven Dateien entfernt (G3).
- **Garantiegrenze:** die Zusage zur Löschung, einschließlich dessen, was ausdrücklich nicht zugesagt wird (5.5).
- **Reserve (`RESERVE`):** vorab angelegter Speicherplatz, damit eine Löschung auch bei vollem Datenträger gelingt.
- **FCW (erster Commit gewinnt):** Konfliktregel über die erwartete Manifest-Version.
- **WAL:** Schreibprotokoll vor den Daten; Grundlage der Wiederherstellung.
- **Frame:** ein Eintrag im WAL, ein Commit je Stapel.
- **Tail (Torn, Ambiguous, Corrupt):** Klassen des letzten, gegebenenfalls beschädigten Eintrags.
- **fsync:** Anweisung an das Betriebssystem, Daten dauerhaft auf den Datenträger zu schreiben.
- **pread:** Lesen an einer Position ohne Abbildung der Datei in den Speicher.
- **mmap:** Abbildung einer Datei in den Adressraum; hier nur hinter Feature.
- **SQ8:** Quantisierung je Dimension auf 8 Bit mit Skalierung je Vektor.
- **HNSW:** Graphindex für näherungsweise Nachbarsuche.
- **ACORN:** gefilterte Graphsuche, die Filter beim Durchlaufen berücksichtigt.
- **RRF:** Reciprocal Rank Fusion, Zusammenführung von Rangfolgen.
- **BM25 / TAAT / WAND / MaxScore:** Bewertungsverfahren für Volltext; TAAT ist term-weise exhaustiv.
- **S3-FIFO:** scanresistente Verdrängungsstrategie des Zwischenspeichers.
- **AEAD (AES-256-GCM-SIV):** verschlüsselnde und prüfende Verschlüsselung mit Nonce-Toleranz.
- **Argon2id:** speicherintensive Schlüsselableitung aus einer Passphrase.
- **HKDF:** Ableitung von Teilschlüsseln aus einem Hauptschlüssel.
- **R1:** Referenzgerät (AMD Ryzen 5 3500U, 8 GB RAM, SSD).
- **Klassen A, B, C, T:** Rollen der Crates (austauschbar, Fundament, Komposition, Test).
- **Stufen (MCP):** Rechtestufen des Servers: lesen, schreiben, löschen.
