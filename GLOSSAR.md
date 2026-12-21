# GLOSSAR: Contextra

Dieses Glossar erklärt die Fachbegriffe der Contextra-Codebasis: Datenhaltung, Nebenläufigkeit, Löschung, Suche, Ingest, Sicherheit und Prüfwerkzeuge. Es richtet sich an Entwickler, die den Code lesen oder ändern. Jeder Eintrag nennt, wo der Begriff im Code oder in der Spezifikation vorkommt.

**Stand:** SPEC v10.2, Register Rev. 25 (`D-180` bis `D-211`, 2026-12-21). Bei Abweichungen gelten SPEC und Register (`D-211` / [`docs/SPEC-IMPL-8R.md`](docs/SPEC-IMPL-8R.md)); danach der Code am HEAD.

## Lesehilfe

**Status** zeigt, wie der Begriff im Code verankert ist:

| Status | Bedeutung |
|---|---|
| **Ist** | Der Begriff oder Typ ist im Code vorhanden. |
| **Teilweise** | Ein Teil ist umgesetzt, der Rest steht nur in der Spezifikation. |
| **Soll** | Der Begriff steht in der Spezifikation (`docs/`), im Code habe ich dazu keine Entsprechung gefunden. |

**Normative Quellen** (Rangfolge SPEC §1): `docs/SPEC.md`, dann `docs/ENTSCHEIDUNGEN.md` mit den Einzelentscheidungen unter `docs/entscheidungen/`, dann `capabilities.toml`, dann `BACKLOG.md`, dann der Code. Verweise wie `D-85` sind Entscheidungen aus dem Register, `E-xx` sind Errata, `R-1` bis `R-12` sind Engineering-Regeln aus SPEC §4.

**Hinweis zu Mehrdeutigkeiten:** Die Wörter „Manifest“ und „Tombstone“ bezeichnen in Contextra je nach Kontext verschiedene Dinge. Die Einträge dazu sind jeweils markiert.

---

## 1. Grundbegriffe des Systems

| Begriff | Bedeutung | Fundort | Status |
|---|---|---|---|
| **Contextra** | Lokales Gedächtnis für KI-Assistenten. Es speichert Texte, findet passende Stellen per Suche und reicht sie als Kontext an ein Sprachmodell weiter. Läuft vollständig auf dem eigenen Rechner. | `README.md`, `CLAUDE.md` | Ist |
| **Mandant** (`TenantId`) | Ein strikt getrennter Datenbereich, etwa ein Projekt oder Kunde. `TenantId::DEFAULT` hat den Wert 1, `TenantId(0)` ist `SYSTEM`. Alle Schlüssel beginnen mit `t:{tenant}:`. | `crates/contextra-types`, SPEC §8.1 | Ist |
| **Collection** | Benannte Sammlung von Dokumenten innerhalb eines Mandanten. Der Name (`CollectionName`) hat 1 bis 64 ASCII-Zeichen aus `[a-zA-Z0-9_-]`. Intern wird er auf eine dichte `CollectionId(u32)` abgebildet. | SPEC §5.1 | Ist |
| **Dokument** (`DocKey`) | Vom Aufrufer vergebene Kennung eines Dokuments, höchstens 256 Byte UTF-8. Ein Dokument besteht aus einem oder mehreren Chunks. | SPEC §5.1 | Ist |
| **Chunk** | Ein Textabschnitt eines Dokuments, wie er für Suche und Embedding verwendet wird. Die Grenzen richten sich nach Überschriften, Absätzen und Sätzen. | SPEC §7.3 | Ist |
| **Chunk-Index** | Position eines Chunks innerhalb seines Dokuments. Zusammen mit `DocKey` ist er die stabile externe Identität eines Chunks. | SPEC §5.1 (`D-68`) | Ist |
| **Heading-Pfad** (`heading_path`) | Liste der Überschriften, unter denen ein Chunk steht (höchstens 6 Ebenen). Er wird dem Embedding-Text vorangestellt und im Volltextindex gesondert gewichtet. Im Chunker gibt es bisher nur die Überschriftenebene (`heading_level`), den vollen Pfad noch nicht. | SPEC §7.3, `crates/contextra-ingest/src/chunking/prose/split.rs` | Teilweise |
| **Abschnitt** (`section_id`) | Kennung eines Abschnitts. Chunks mit derselben `section_id` können beim Abruf zusammengeführt werden. | SPEC §7.3, §8.6 | Teilweise |
| **Dokument-Manifest** | Metadaten eines Dokuments unter dem Schlüssel `t:{tenant}:c:{col_id}:dm:{doc_key}`. Enthält Inhalts-Hash, Chunk-Anzahl, Slots, Generation, Quelle, ACL-Labels, Fingerprint und Version. **Nicht zu verwechseln mit dem Store-Manifest** (siehe unten). | `crates/contextra-engine`, SPEC §5.1 | Ist |
| **Store-Manifest** (`MANIFEST`) | Datei, in der der Store seinen Zustand festhält: aktive SSTables mit `BLAKE3`-Digests, `visible_seq`, `erased_through_seq`, Format-Marker (`STORE_FORMAT = 8`, `MANIFEST` v3 in `Single-Truth-8R`) und WAL-Checkpoints. Wird atomar ersetzt (`DurableFileWitness`). | SPEC §5.1, `D-211` | Ist / Teilweise |
| **Single-Truth-8R (`O7`)** | Verbindliche 1.0-Speicherkern-Architektur (`D-211`): `MFW5`-WAL + `SSTable V5` + `MANIFEST` v3 als alleinige Wahrheit (ohne `CSG2`/`ACT7`), Lethe/FADE-Compaction, ersetzbare `IndexCache`-Dateien (`Kind 4`, `Z-9`), synchroner `0-tokio`-Kern. | `D-211`, `docs/SPEC-IMPL-8R.md` | Soll |
| **`IndexCache` (`Kind 4`)** | Ersetzbare, aus `SSTable V5` neu bildbare Index-Cache-Dateien (`idx-{id:016x}.cseg`) mit `Z-9`-Sichtklassentrennung (`MandatorySync`: Vis/Meta/Relation vs. `RankingAsync`: Text/Vektor). | SPEC §5.2, `D-211` | Soll |
| **Lethe / FADE** | Tombstone-Compaction mit geometrischen Level-TTLs und 10-Bit-Blocked-`subject_bloom` je SSTable, die Art.-17-Löschfristen (24 h `Regulated`, 7 d sonst) ohne Vollkompaktierung einhält. | `D-211`, `docs/SPEC-IMPL-8R.md §7.3` | Soll |
| **Content-Hash** (`content_hash`) | BLAKE3-Hash über den normalisierten Volltext eines Dokuments. Dient der Erkennung unveränderter Dokumente. | SPEC §5.1, R-8 | Ist |
| **Fingerprint** (`embedding_fingerprint`) | Beschreibung des verwendeten Embedding-Modells (Anbieter, Modell, Dimension, Normalisierung). Wird beim ersten Einfügen festgeschrieben. Eine Abweichung führt zu `ModelMismatch`. | SPEC §7.1 (`D-48`) | Ist |
| **Embedding** | Numerischer Vektor, der die Bedeutung eines Textes repräsentiert. Ermöglicht die Suche nach Sinn statt nach Wortlaut. | `contextra-infer-http`, `contextra-vector` | Ist |
| **Inferenz-Anbindung** (`contextra-infer-http`) | Adapter für lokale Modellserver (Ollama und OpenAI-kompatible Server wie llama.cpp, vLLM oder LM Studio). | SPEC §7.1 | Ist |
| **ONNX-Adapter** | Ursprünglich geplanter In-Process-Adapter für Embeddings. Entfernt durch `E-52`. | SPEC §3.1 | Entfernt |

---

## 2. Crate-Architektur und Ringe

Contextra ist als Workspace aus vielen Crates aufgebaut. Die Crates sind in Ringe geschichtet. Abhängigkeiten zeigen nur nach unten. Die Regel steht in `capabilities.toml` und wird durch `tests/arch` geprüft.

| Begriff | Bedeutung | Fundort | Status |
|---|---|---|---|
| **Ring** | Schicht der Architektur. Ring 0 sind Bausteine ohne `tokio`, Ring 1 der Speicher, Ring 2 die Inferenz und der Ingest, Ring 3 die Engine, Ring 4 Fassade, MCP und CLI. Ein Crate darf nur Crates aus niedrigeren Ringen nutzen. | SPEC §3.1, `CLAUDE.md` | Ist |
| **Klasse** (A, B, C, T) | Zusatzeinstufung je Crate. `T` steht für Testwerkzeuge. | SPEC §3.1 | Ist |
| **`capabilities.toml`** | Verbindliche Liste, welches Crate in welchem Ring liegt und von welchen internen Crates es abhängen darf (`may_depend_on`). | Projektwurzel | Ist |
| **`contextra-types`** | Grundtypen wie `CommitSeq`, `ChunkSlot`, `CollectionId`, `GenerationId` und der Fehlertyp `ContextraError`. | Ring 0 | Ist |
| **`contextra-ports`** | Trait-Definitionen (Schnittstellen), zum Beispiel `Clock`, `Rng`, `Vfs`, `StorageEngine`, `CommitApplier`, `EmbeddingProvider`. | Ring 0 | Ist |
| **Port** | Trait, der eine austauschbare Abhängigkeit beschreibt, etwa Zeit oder Dateisystem. Der Kern spricht nur mit Ports, nie direkt mit Betriebssystemfunktionen. | `contextra-ports` | Ist |
| **`contextra-sys`** | Betriebssystem-Schicht: `mmap`, `DirLock`, `write_atomic`, `sync_dir`, Dateisystemerkennung. Eine der beiden Crates mit `unsafe`-Code. | Ring 0, R-2 | Ist |
| **`contextra-simd`** | Distanzfunktionen (L2, Skalarprodukt, Cosinus) mit SIMD-Kernen für AVX2, AVX-512 und NEON. Die zweite Crate mit `unsafe`-Code. | Ring 0, R-2 | Ist |
| **`contextra-sync`** | *Aufgelöst (`D-128`):* heute Modul `crates/contextra-store/src/sync.rs` (`parking_lot` / `cfg(contextra_loom)`). | Ring 1 (`store`) | Erledigt |
| **`contextra-crypto`** | Verschlüsselung at rest: Schlüsselverwaltung, Frame-Verschlüsselung für das WAL. | Ring 0 | Ist |
| **`contextra-vector`** | Vektorindex: Flat-Scan, HNSW, SQ8-Quantisierung, Vektorsegmente. | Ring 0 | Ist |
| **`contextra-text`** | Volltextsuche mit BM25, WAND und deutschem Analyzer. | Ring 0 | Ist |
| **`contextra-graph`** | *Archiviert (`archive/graph-adapt-checkpoint-20261221`):* frühere Graph-Schicht (CSR, Personalized PageRank). Nicht mehr im Workspace. | Ring 0 | Archiviert |
| **`contextra-rank`** | *Aufgelöst (`D-135`):* Fusion liegt in `crates/contextra-engine/src/search/fusion.rs`, `ProvenanceRecord` und `RRF_K` in `contextra-types`. | Ring 3 (`engine`) | Erledigt |
| **`contextra-store`** | LSM-Speicherengine mit WAL, SSTables, Manifest, Löschkern und MVCC-Modul `txn/`. | Ring 1 | Ist |
| **`contextra-checkpoint`** | *Archiviert (`archive/graph-adapt-checkpoint-20261221`):* früheres Backup- und Restore-Crate. Nicht mehr im Workspace. | Ring 1 | Archiviert |
| **`contextra-ingest`** | Dateiformat-Extraktion, Normalisierung und strukturbewusstes Chunking. Im Workspace, aber noch ohne Aufrufer. | Ring 2 | Teilweise |
| **`contextra-engine`** | Kern der Datenbank: Collections, Dokumentmodell, Batch-Commit, Hybrid-Suche, Kontext-Packer, Löschkette. | Ring 3 | Ist |
| **`contextra`** | Öffentliche Fassade und Builder für Einbettung in eigene Software. | Ring 4 | Ist |
| **`contextra-mcp`** | MCP-Server über Standard-Ein- und Ausgabe, ohne Netzwerk-Listener. | Ring 4 | Ist |
| **`contextra-cli`** | Binary `contextra` mit Unterbefehlen. | Ring 4 | Teilweise |
| **`contextra-gui`** | Lokale Oberfläche (`eframe`), zurückgestellt nach 1.0 (`D-144`, aus dem Workspace ausgeschlossen). | Ring 4, `D-65`/`D-144` | Zurückgestellt |
| **`contextra-testkit`** | Testwerkzeuge: Mocks, `CrashVfs`, `FaultVfs`, Referenzmodell. | T | Ist |
| **Unsafe-Insel** | Die beiden Crates `contextra-sys` und `contextra-simd`, in denen `unsafe` erlaubt ist. Jeder Block braucht einen `// SAFETY:`-Kommentar. | R-2 | Ist |
| **Aufnahmekriterien** | Sechs Bedingungen, die ein neues Crate erfüllen muss, etwa Fuzz-Target, Benchmark und CI auf drei Betriebssystemen. | SPEC §3.3 | Ist |
| **Composition Root** | Stelle, an der konkrete Implementierungen zusammengesteckt werden. Bei Contextra ist das die Fassade `contextra`. | SPEC §3.1 | Ist |

---

## 3. Durability: Datenhaltung und Absturzsicherheit

| Begriff | Bedeutung | Fundort | Status |
|---|---|---|---|
| **Durability** (Dauerhaftigkeit) | Garantie, dass ein bestätigter Commit einen Absturz überlebt. Contextra erreicht sie über `fsync`, also das Erzwingen des Schreibens auf den Datenträger. | SPEC §6.3, R-4 | Ist |
| **WAL** (Write-Ahead Log) | Protokoll aller Änderungen, das vor der eigentlichen Datenänderung geschrieben wird. Nach einem Absturz wird es erneut abgespielt (Replay). | `crates/contextra-store/src/wal/` | Ist |
| **MFW5** | Aktuelles Frame-Format des WAL. Jeder Batch ist ein Frame mit Synchronisationsmarke, Länge, CRC-32 und Endmarke. Ein verschlüsselter Frame trägt zusätzlich eine AEAD-Prüfsumme. Ältere Formate `MFW2` bis `MFW4` werden abgelehnt. | `crates/contextra-store/src/wal/mfw5.rs`, SPEC §6.3 | Ist |
| **Frame** | Ein einzelner, in sich geprüfter Datensatz im WAL. Jeder Frame entspricht genau einem Commit-Batch. | SPEC §6.3 | Ist |
| **Segment** | Eine WAL-Datei. Ist sie voll (Standard: 64 MiB), wird auf ein neues Segment umgeschaltet (Rotation). | SPEC §6.3 | Ist |
| **Replay** | Wiedereinspielen der WAL-Frames nach dem letzten gültigen Stand beim Start. Der Replay liest als Stream mit 1-MiB-Puffer. | SPEC §6.3 | Ist |
| **Streaming-Replay** | Replay, der das WAL schrittweise liest und nicht als Ganzes in den Speicher lädt. | SPEC §6.3 | Ist |
| **Gapless-Invariante** (`I-WAL-1`) | Die `CommitSeq` aufeinanderfolgender Frames im selben Segment steigt strikt um 1. Eine Lücke gilt als Beschädigung. | SPEC §6.3 (`D-81`) | Ist |
| **Torn Write** | Unvollständiger Schreibvorgang am Dateiende, etwa durch einen Stromausfall. Wird als Tail-Klasse `Torn` behandelt. | SPEC §6.3 | Ist |
| **Tail-Klassifikation** | Einteilung des letzten Frames beim Start in `Torn` (wird gekürzt), `Ambiguous` (wird quarantänisiert oder führt zum Abbruch, je nach `WalTailPolicy`) und `Corrupt` (führt immer zum Abbruch). | SPEC §6.3 (`D-56`) | Ist |
| **`WalTailPolicy`** | Einstellung für mehrdeutige Frames am Ende. `Quarantine` sichert die Rohbytes und kürzt das WAL. `Fail` bricht den Start ab. | `crates/contextra-store` | Ist |
| **Quarantäne** (`wal.quarantine/`) | Ablageort für Rohbytes, die nicht sicher verarbeitet werden können. Der Vorgang wird gezählt und gemeldet, nie still ausgeführt. | SPEC §6.3 | Ist |
| **`WalCorruption`** | Fehler, wenn mitten im Log ein beschädigter Frame steht. Der Store bricht ab (fail-stop) und kürzt nie still. | R-10 | Ist |
| **`DurabilityMode`** | Schreibmodus: `Synced` (Standard, `fsync` vor jeder Bestätigung), `Buffered` (kein `fsync` je Commit, Verlust möglich und gemeldet), `MemoryOnly` (nur im Speicher). | `crates/contextra-types/src/durability.rs` | Ist |
| **Group-Commit** | Mehrere Commits werden zu einem Batch gebündelt und mit einem einzigen `fsync` geschrieben. Das senkt die Kosten pro Commit. | SPEC §6.3, `D-04` | Ist |
| **WAL-Writer-Aktor** | Einziger Schreiber des WAL. Er vergibt `CommitSeq`, prüft Versionen und führt Write und `fsync` durch. Löst die frühere Commit-Mutex-Lösung ab. | SPEC §6.9 (`D-80`) | Ist |
| **`DirLock`** | Exklusive Sperre auf ein Datenverzeichnis, damit nur ein Prozess es ändert. Basiert auf `File::try_lock`. | `contextra-sys`, R-4 | Ist |
| **`write_atomic`** | Schreibt über eine temporäre Datei, `sync_all` und ein `rename`. Ein Leser sieht entweder den alten oder den neuen Stand. | `contextra-sys`, R-4 | Ist |
| **`sync_dir`** | Erzwingt das Festschreiben eines Verzeichnisses, damit ein `rename` dauerhaft ist. Unter Windows gibt es dafür eine andere Umsetzung. | `contextra-sys`, R-4 | Ist |
| **`Poisoned`** | Fehlerzustand, in den ein Handle nach einem echten I/O-Fehler beim `fsync` übergeht. Es wird nie erneut `fsync` versucht. Der Store nimmt keine weiteren Commits an. | `ContextraError::Poisoned`, R-4, R-10 | Ist |
| **`DurabilityOutcomeUnknown`** | Fehler, wenn unklar ist, ob ein Commit durchgegangen ist, etwa nach einem `fsync`-Fehler. Der Aufrufer darf nicht davon ausgehen, dass nichts geschrieben wurde. | `ContextraError`, R-10 | Ist |
| **`ReadOnlyDegraded`** | Betriebszustand bei Platzmangel (ENOSPC). Lesen funktioniert weiter, Schreiben liefert den Fehler, `erase` bleibt möglich. | `ContextraError`, R-10 | Ist |
| **Erase-Reserve** (`RESERVE`) | Vorab reservierter Speicher, damit `erase` auch bei 100 % vollem Datenträger neu schreiben kann (`INV-ENOSPC-1`): **`20 / 72 / 264 MiB`** (`Micro / Edge / Standard+Regulated`, `B-8`). | SPEC §2.5, Anh. A, `D-211` | Teilweise |
| **Crash-Test** | Test, der einen Absturz an festgelegten Stellen künstlich auslöst und danach den Zustand prüft. Siehe `CrashVfs` und `fault`-Tests in `contextra-store`. | `contextra-testkit`, `crates/contextra-store/tests/` | Ist |
| **Fail-stop** | Verhalten, bei dem der Store bei einer Beschädigung sofort abbricht, statt weiterzuarbeiten oder etwas zu überspringen. | R-10 | Ist |

---

## 4. Speicherengine (LSM)

| Begriff | Bedeutung | Fundort | Status |
|---|---|---|---|
| **LSM-Tree** (Log-Structured Merge Tree) | Speicherstruktur, die Schreibvorgänge zuerst im Speicher sammelt und später in sortierte Dateien auf die Platte schreibt. Die Dateien werden im Hintergrund zusammengeführt (Compaction). | `crates/contextra-store` | Ist |
| **MemTable** | Sortierte Schreibpuffer im Arbeitsspeicher. Sie ist auf 16 Shards aufgeteilt. | SPEC §6.2 | Ist |
| **SSTable** (Sorted String Table) | Unveränderliche, sortierte Datei auf der Platte. Enthält einen Bloom-Filter, damit nicht jede Datei gelesen werden muss. | `crates/contextra-store/src/sstable/` | Ist |
| **Flush** | Schreiben der MemTable in eine SSTable und Eintrag im Store-Manifest. Ein Flush bis zu einem Stand `S` ist eine Persistenzeinheit. | SPEC §6.9 (`D-69`) | Ist |
| **FlushBarrier** | Mechanismus, der einen Flush durch die Commit-Pipeline synchronisiert, damit der Stand konsistent ist. | SPEC §6.9 | Teilweise |
| **Compaction** | Hintergrundprozess, der mehrere SSTables zu einer zusammenführt und dabei gelöschte Einträge entfernt. | SPEC §5.4 | Ist |
| **`compact()`** (öffentliche Operation) | Entfernt retirierte Chunks aus Segmenten und Index. Läuft zweiphasig mit einer neuen `GenerationId`. | SPEC §5.4 (`D-86`) | Teilweise |
| **Block-Cache** | Speicher für häufig gelesene Blöcke. Verwendet die scan-resistente **S3-FIFO**-Verdrängungsstrategie mit 128-B-`CachePadded`-Shards (ersetzt früheres SIEVE, `D-196`). | `crates/contextra-store/src/sstable/block_cache.rs`, `D-196` | Ist |
| **S3-FIFO** | Scan-resistentes Cache-Verdrängungsverfahren (SOSP 2023), das One-Hit-Wonders und Compaction-Scans über eine kleine Eingangs-Queue abfiltert (`D-196`). | `block_cache.rs`, SPEC §5.7 | Ist |
| **`O_DIRECT`** | Direkter 4-KiB-ausgerichteter Dateizugriff ohne Linux Page Cache (verhindert Doppelpufferung und Jetson-UMA-GPU-Verdrängung); `mmap` ist dauerhaft ausgeschlossen (`D-196`). | `contextra-sys`, `D-196`, `D-211` | Teilweise |
| **Sequenzierung** (`CommitSeq`) | Jeder Commit-Batch bekommt eine streng wachsende Nummer. Sie ist die einzige Zeitachse der Datenbank. | `contextra-types/src/ids.rs` | Ist |
| **`TimeIndex`** | Zuordnung von Commit-Zeitpunkten zu `CommitSeq`. Wird für Abfragen nach Zeitpunkt (`as_of`) benutzt. | SPEC §6.9 (`T-15`) | Teilweise |
| **Checkpoint** | Konsistente Kopie des Datenbestands (Sicherung). Das frühere Crate `contextra-checkpoint` ist unter Tag `archive/graph-adapt-checkpoint-20261221` archiviert. Kopien außerhalb des Datenverzeichnisses erfasst `erase` nicht (SPEC §5.5). | `D-137`, `D-207` | Archiviert |
| **Restore** | Wiederherstellung aus einem Checkpoint. Der Start erfolgt wie ein normaler Start, ohne Neuaufbau des Index. | SPEC §6.7 | Ist |

---

## 5. Transaktionen und Sichtbarkeit (MVCC)

MVCC (Multi-Version Concurrency Control) bedeutet: Leser sehen einen festen Stand, während Schreiber gleichzeitig neue Versionen anlegen.

| Begriff | Bedeutung | Fundort | Status |
|---|---|---|---|
| **MVCC** | Mehrversionen-Nebenläufigkeitssteuerung. Leser blockieren Schreiber nicht und umgekehrt. | `crates/contextra-store/src/txn/` | Ist |
| **Snapshot** | Fester Stand der Datenbank zu einer `CommitSeq`. Eine laufende Anfrage arbeitet immer auf einem Snapshot. | SPEC §6.9 | Ist |
| **Snapshot-Isolation** | Ein Leser sieht alle Commits bis zu seinem Snapshot und keine späteren. Ab Version `V3` ist das die einzige Isolationsstufe. | SPEC §6.6 (`D-83`) | Teilweise |
| **`SnapshotRegistry`** | Verwaltet die aktiven Snapshots. Berechnet den Horizont, unterhalb dessen alte Versionen entfernt werden dürfen. | `crates/contextra-store/src/txn/` | Ist |
| **`PinGuard`** | RAII-Wächter, der einen Snapshot offenhält, solange er lebt. Beim Verwerfen gibt er den Snapshot frei. | `crates/contextra-store/src/txn/` | Ist |
| **`gc_horizon`** | Älteste `CommitSeq`, die noch von einem aktiven Leser benutzt werden könnte. Versionen darunter sind freigebbar. | SPEC §6.9 | Ist |
| **`visible_seq`** | Zuletzt veröffentlichte `CommitSeq`. Erst wenn ein Commit hier steht, sehen Leser ihn. | SPEC §6.9 | Ist |
| **Veröffentlichung** (Publish) | Schritt, in dem ein angewendeter Commit für Leser sichtbar wird. Die Aufrufer warten, bis ihr `seq` veröffentlicht ist. | SPEC §6.9 | Ist |
| **Sichtbarkeitstabelle** (`VisTable`) | Tabelle mit `ins_seq[slot]` und `ret_seq[slot]`. Ein Slot ist sichtbar, wenn `ins_seq ≤ s < ret_seq` gilt. Sie ist die einzige Quelle für Sichtbarkeit in allen Suchsignalen. | `crates/contextra-store`, SPEC §6.9 | Ist |
| **`NEVER`** | Interner Platzhalter `u64::MAX` für „noch nie“. Er verlässt das Modul `vis_table.rs` nie. | SPEC §6.9 (`D-94`) | Ist |
| **First-Committer-Wins** (FCW) | Konfliktregel: Schreibt ein Commit auf einen Stand, der sich seit dem Lesen geändert hat, scheitert er. Hier über die `expected_version` des Dokument-Manifests. | SPEC §6.6 | Ist |
| **`expected_version`** | Versionsnummer, die ein Schreiber erwartet. Stimmt sie nicht, wird der Commit abgelehnt. | SPEC §5.1, §6.6 | Ist |
| **SSI** (Serializable Snapshot Isolation) | Früherer Validator für vollständige Serialisierbarkeit. Ab `V3` entfernt und durch Snapshot-Isolation ersetzt. | SPEC §6.6 (`D-83`) | Entfernt |
| **Chunk-Retire** (Tombstone) | Markierung eines Slots als entfernt, durch Setzen von `ret_seq`. Der Text bleibt physisch erhalten, bis `erase` oder `compact` ihn entfernt. **Der Begriff „Tombstone“ bezeichnet hier keinen eigenen Schlüssel**, sondern den Eintrag in der Sichtbarkeitstabelle. | SPEC §5.2 (`D-01`, `D-68`) | Ist |
| **Pin** | Gehaltener Snapshot, der nicht freigegeben werden darf, solange er genutzt wird. | `PinGuard` | Ist |

---

## 6. Ablauf eines Commits

| Begriff | Bedeutung | Fundort | Status |
|---|---|---|---|
| **Commit** | Eine atomare Änderung, die aus einem oder mehreren Operationen besteht und entweder ganz oder gar nicht gilt. | SPEC §6.9 | Ist |
| **Batch** | Gruppe von Operationen, die gemeinsam in einen WAL-Frame geschrieben werden. | SPEC §6.3 | Ist |
| **`PreparedCommit`** | Vorbereiteter Commit ohne vergebene Slots, der außerhalb des Aktors erstellt wird. Die Slot-Vergabe passiert erst im WAL-Writer. | SPEC §6.9 | Soll |
| **`DurableBatch`** | Batch, der bereits im WAL steht und an den Applier übergeben werden kann. | SPEC §6.9 | Teilweise |
| **Applier-Task** | Einziger Schreiber der In-Memory-Strukturen. Er wendet die Batches in WAL-Reihenfolge an. | SPEC §6.9 (`D-79`) | Teilweise |
| **`CommitApplier`** | Port-Trait, über das der Store die Engine über angewendete Commits informiert. Er ist die Brücke zwischen Ring 1 und Ring 3, ohne dass Ring 1 Engine-Typen kennen muss. | `contextra-ports`, SPEC §6.5 | Ist |
| **Backpressure** | Gegendruck: Ist ein Puffer voll, wartet der Erzeuger, statt weiter Daten anzuhäufen. | SPEC §6.9 (`D-55`) | Ist |
| **`BudgetLedger`** | Lock-freie Buchhaltung über den Speicherbedarf der Anwendung eines Batches. | SPEC §6.9 (`D-90`) | Teilweise |
| **Invariante** | Eigenschaft, die immer gelten muss, etwa die lückenlose Zählung der `CommitSeq`. Verletzungen führen zu Abbruch oder Poison. | R-5, SPEC §6.3 | Ist |

---

## 7. Löschung (Erase und Delete)

Contextra unterscheidet strikt zwischen „nicht mehr sichtbar machen“ und „physisch entfernen“. Die Stufen und ihre Grenzen stehen in SPEC §5.5.

| Begriff | Bedeutung | Fundort | Status |
|---|---|---|---|
| **`delete`** | Entfernt ein Dokument aus allen Suchwegen, indem seine Slots `Retire` erhalten. Die Bytes bleiben bis zu einem `erase` oder `compact` physisch erhalten. | SPEC §5.2 (`D-01`) | Ist |
| **`erase`** | Physische Löschung mit Stufen. Die Operation nimmt Ziele `Document`, `Collection` oder `Tenant`. | SPEC §5.3 (`D-34`) | Ist |
| **`EraseTarget`** | Angabe, was gelöscht werden soll: ein Dokument, eine Collection oder ein Mandant. | `crates/contextra-types/src/erasure.rs` | Ist |
| **`AwaitLevel`** | Wie weit der Aufrufer auf eine `erase`-Operation warten möchte: `Accepted` (eingeplant), `Gated` (nicht mehr lesbar), `Purged` (physisch entfernt). Standard ist `Gated`. | `crates/contextra-types/src/erasure.rs` | Ist |
| **`ErasureState`** | Zustand eines Löschauftrags, etwa `Requested`, `Planned`, `Gating`, `Gated`, bis `Sealed` und `Completed`. | `crates/contextra-types/src/erasure.rs` | Ist |
| **Stufen** (`retired`, `gated`, `purging`, `purged`) | Begriffe, mit denen MCP- und CLI-Antworten den Stand einer Löschung beschreiben. Eine Löschung darf nur mit der tatsächlich erreichten Stufe benannt werden. | SPEC §5.5 | Teilweise |
| **G1-Gate** (sofortige Unsichtbarkeit) | Die betroffenen Slots werden sofort aus allen Leseweglen ausgeblendet, auch für ältere Snapshots. | SPEC §5.3 | Ist |
| **G3-Bereinigung** (physisch) | Physisches Entfernen aus WAL-Segmenten, SSTables, Vektor- und Textsegmenten, HNSW-Snapshots und Checkpoints. Erst danach gilt der Vorgang als `Sealed`. | SPEC §5.3 | Teilweise |
| **`erased_bitmap`** | Bitmap der gerade gesperrten Slots, die jede Suche mit ausschließt. | SPEC §5.3 | Teilweise |
| **`StoreGate`** | Schnelle Prüfung (etwa 1 ns) auf Roh-Schlüssel, ob ein Eintrag gesperrt ist. | `crates/contextra-store` | Ist |
| **`erasure_worker`** | Hintergrundaufgabe, die G3 ausführt. | `crates/contextra-engine/src/background_workers/erasure_worker.rs` | Ist |
| **Garantiegrenze** (`Declared`) | Liste dessen, was Contextra nicht zusagt: Dateisystem-Journal, Copy-on-Write-Snapshots, Flash-Reste, Swap, Core-Dumps, externe Backups, Caches des Modellservers, vom Nutzer weitergegebene Texte. | SPEC §5.5 (`D-101`) | Ist |
| **`LegalHold`** | Sperre, die verhindert, dass Checkpoints gelöscht werden. Die Löschung wird dann sichtbar blockiert. | `crates/contextra-store` | Ist |
| **`drop_collection`** | Löscht eine ganze Collection. Ihr Name kann erst wieder verwendet werden, wenn die Löschung abgeschlossen ist. | SPEC §5.4 (`D-06`) | Ist |
| **Erase-Ledger** | Protokoll der Löschvorgänge. Das alte Format `erasure/ledger.log` wird nur noch protokolliert und ignoriert. | SPEC §5.4 | Teilweise |

---

## 8. Suche und Abruf

| Begriff | Bedeutung | Fundort | Status |
|---|---|---|---|
| **Hybrid-Suche** | Kombination von Vektorsuche, Volltextsuche und optional Graph-Suche. Die Treffer werden in einer gemeinsamen Rangliste zusammengeführt. | `crates/contextra-engine/src/collection/search/hybrid/` | Ist |
| **Signal** | Eine einzelne Suchquelle innerhalb der Hybrid-Suche, etwa Vektor, Text oder Graph. | SPEC §8.2 | Ist |
| **`QueryScope`** | Eingeschränkter Suchbereich mit Snapshot, Mandant, erlaubten Slots und Taint-Ausschluss. Jedes Signal nimmt ausschließlich diesen Typ entgegen. | SPEC §8.2 (`D-71`) | Soll |
| **RRF** (Reciprocal Rank Fusion) | Verfahren, das Trefferlisten nach Rang zusammenführt: Ein Treffer bekommt pro Liste den Wert `1 / (k + Rang)`. Der Standardwert `k` ist 60 (`contextra_types::RRF_K`). | `crates/contextra-engine/src/search/fusion.rs`, SPEC §8.2 | Ist |
| **Gewichtete RRF** | RRF mit einem Gewicht je Signal (Standard: Vektor 1,0, Text 0,65, Graph 0,35). Im Code als `weighted_reciprocal_rank_fusion`. Der in der Spezifikation genannte Name `fuse_weighted` existiert im Code nicht. | `rrf.rs`, SPEC §8.2 (`D-59`) | Teilweise |
| **mRRF** und **Resonanz-Bonus** | Varianten der Fusion. Sie werden nur Standard, wenn sie in der Auswertung besser abschneiden. | `rrf.rs`, `fusion/resonance.rs` | Ist |
| **Kandidatenpool** | Anzahl Treffer, die jedes Signal liefert, bevor die Fusion sie kürzt. Die Spezifikation nennt die Formel `max(4·k, 50)`. Im Code gibt es einen Overfetch-Faktor für Kandidatenlimits, die exakte Formel habe ich dort nicht gefunden. | SPEC §8.2, `crates/contextra-engine/src/collection/search/hybrid/mod.rs` | Teilweise |
| **Hydration** | Laden der vollständigen Texte erst für die endgültigen Top-k-Treffer. So wird nicht für jeden Kandidaten der volle Text gelesen. | SPEC §8.2 | Teilweise |
| **`multi_get_at`** | Port-Methode, die mehrere Schlüssel unter einem Snapshot liest. | `contextra-store` (`lsm/ops/read.rs`) | Ist |
| **nDCG@10** | Gütemaß der Suche: Wie gut stehen die relevanten Treffer in den ersten zehn Plätzen? Schwellwerte in der Spezifikation beziehen sich darauf. | SPEC §8.2, §10 | Ist |
| **Auswertung** (`contextra eval`) | Werkzeug, das die Suchqualität gegen Goldsets misst und Gewichte kalibriert (`--calibrate`). | SPEC §8.2 (`D-59`) | Soll |
| **Degradierter Betrieb** | Betriebsweise, wenn ein Signal ausfällt oder kein Embedder da ist. Die Suche läuft mit den übrigen Signalen weiter und meldet `degraded`. | SPEC §7.1 (`D-48`) | Teilweise |
| **`BestEffortDegrade`** | Standardstrategie für Teilausfälle: liefert, was verfügbar ist. Die Alternativen sind `FailFast` und `RequirePrimarySignal`. | SPEC §8.2 | Soll |
| **`has_vector`** | Bitmap, die je Slot angibt, ob ein Vektor existiert. Fehlt er, nimmt der Vektorpfad den Slot nicht auf. | SPEC §7.1 (`D-86`) | Ist |
| **`pending`-Slot** | Chunk, der ohne Vektor gespeichert wurde, weil kein Embedder verfügbar war. Er wird später nachberechnet. | SPEC §7.1 | Teilweise |
| **Flat-Scan** | Exakte Suche, die alle Vektoren einer Menge durchgeht. Sie ist der Grundpfad. | SPEC §8.3 (`D-70`) | Teilweise |
| **HNSW** (Hierarchical Navigable Small World) | Graphbasierter Näherungsindex für schnelle Vektorsuche. Er wird im Hintergrund aufgebaut, sobald eine Collection groß genug ist. | `crates/contextra-vector/src/hnsw/`, SPEC §8.3 | Ist |
| **`flat_threshold`** | Schwellwert (Standard 20 000 Vektoren), unterhalb dessen kein HNSW-Graph gebaut wird. | SPEC §8.3 | Teilweise |
| **`covered`** | Anzahl der Slots, die bereits im HNSW-Graphen stehen. Alles darüber wird per Flat-Scan durchsucht. | SPEC §6.9 | Teilweise |
| **Tail** | Der Teil der Slots, den der HNSW noch nicht abdeckt. | SPEC §8.3 | Teilweise |
| **ACORN** | Verfahren für gefilterte HNSW-Suche, bei dem der Filter während der Graphtraversierung wirkt. | `contextra-vector`, SPEC §8.3 (`D-70`) | Teilweise |
| **Selektivität** σ | Anteil der erlaubten Slots an allen Slots. Sie entscheidet, welches Suchverfahren gewählt wird. | SPEC §8.3 | Soll |
| **SQ8** (Skalare 8-Bit-Quantisierung) | Komprimiert jede Vektor-Dimension auf ein Byte. Die Suche arbeitet mit diesen Codes und korrigiert die besten Treffer mit den vollen f32-Werten nach (Rescoring). | `contextra-vector`, SPEC §8.3 | Ist |
| **Rescoring** | Nachberechnung der Ergebnisse mit den genauen Werten, um Fehler der Komprimierung auszugleichen. | SPEC §8.3 | Ist |
| **BM25** | Klassisches Relevanzmaß für Volltext, das Worthäufigkeit und Dokumentlänge berücksichtigt. | `crates/contextra-text` | Ist |
| **WAND** | Verfahren, das beim Volltext nur Kandidaten prüft, die das Ergebnis überhaupt verändern können. | `crates/contextra-text` | Ist |
| **Postings** | Zuordnung eines Wortes zu den Chunks, in denen es vorkommt. | SPEC §8.4 | Ist |
| **Lexikon** | Liste aller Wörter eines Volltext-Segments. | SPEC §8.4 | Ist |
| **Deutscher Analyzer** | Textverarbeitung mit Umlaut- und Schreibvarianten (etwa „Straße“ und „Strasse“) sowie Zerlegung langer Komposita. | `crates/contextra-text` | Ist |
| **Graph-Suche** (CSR, PPR) | Suche über Beziehungen zwischen Entitäten. CSR (Compressed Sparse Row) ist das Speicherformat, PPR (Personalized PageRank) das Verfahren. Früheres Crate `contextra-graph` ist archiviert (`archive/graph-adapt-checkpoint-20261221`). | SPEC §8.7 | Archiviert |
| **`SUPERSEDES`** | Verknüpfung, mit der eine neuere Fassung eine ältere ersetzt. Ersetzte Fassungen fallen aus der Suche heraus, bleiben aber abrufbar. | SPEC §8.7 (`E-53`) | Teilweise |
| **Stichtag** (`as_of`) | Abfrage des Wissensstands zu einem früheren Zeitpunkt. | SPEC §6.9, §8 | Teilweise |
| **Kontext-Packer** (`recall`) | Baut aus Treffern einen Textblock für das Sprachmodell. Er wählt nach Relevanz und Vielfalt (MMR), begrenzt die Anzahl je Dokument, fasst Nachbarn zusammen und hält das Token-Budget ein. | `crates/contextra-engine`, `crates/contextra/src/lib.rs`, SPEC §8.6 | Teilweise |
| **MMR** (Maximal Marginal Relevance) | Auswahlverfahren, das relevante Treffer wählt, die sich untereinander möglichst wenig wiederholen. Der Parameter `mmr_lambda` steuert die Abwägung. | SPEC §8.6 | Soll |
| **Token-Budget** | Obergrenze für die Länge des Kontexts in Tokens, die das Sprachmodell verarbeiten kann. Der Port `TokenCounter` ist im Code noch nicht vorhanden. | SPEC §8.6 | Soll |
| **Belegblock** | Textabschnitt im Kontext mit Quellenangabe. Jeder Block ist durch eine zufällige Marke begrenzt, damit eingebetteter Text ihn nicht fälschen kann. | SPEC §8.6 | Soll |
| **Lost in the Middle** | Beobachtung, dass Sprachmodelle Informationen in der Mitte eines langen Kontexts schlechter nutzen. Die Option `EdgesFirst` ordnet Treffer daher an den Rändern an. | SPEC §8.6 | Soll |
| **Zugriffsfilter** (`acl_labels`) | Jedes Dokument trägt Berechtigungs-Labels. Ein Anfragender sieht ein Dokument nur, wenn es kein Label hat oder mindestens eines teilt. | SPEC §8.5 (`D-54`) | Teilweise |
| **`Principal`** | Identität des Anfragenden mit seinen Labels. Der MCP-Server setzt sie aus seiner Startkonfiguration (`--principal-labels`). | SPEC §8.5 | Soll |

---

## 9. Ingest: Dokumente einlesen

| Begriff | Bedeutung | Fundort | Status |
|---|---|---|---|
| **Ingest** | Vorgang, der Dateien einliest, in Text umwandelt, zerlegt, einbettet und speichert. | `crates/contextra-ingest`, SPEC §7.2 | Teilweise |
| **Extraktion** | Auslesen des Texts aus einem Dateiformat, etwa PDF, DOCX oder E-Mail. | `crates/contextra-ingest/src/formats/` | Ist |
| **Normalisierung** | Vereinheitlichung des Textes: Unicode NFC, Entfernen von Steuerzeichen, Spracherkennung (`de`, `en`, `und`). | `crates/contextra-ingest/src/canonical.rs`, SPEC §7.2 | Teilweise |
| **Ingest-Worker** (`contextra ingest-worker`) | Eigener Prozess, der fremde Binärformate auspackt. Stürzt er ab oder überschreitet er die Zeit, betrifft das nur dieses eine Dokument. | SPEC §7.2 (`D-50`) | Soll |
| **Landlock** und **seccomp** | Linux-Mechanismen, die den Ingest-Worker einschränken: kein Dateisystemzugriff außer Ein- und Ausgabe, und nur erlaubte Systemaufrufe. | SPEC §7.2 (`E-57`) | Soll |
| **`IngestLimits`** | Obergrenzen gegen Missbrauch und Angriffe, etwa Eingabe 256 MiB, dekomprimiert 1 GiB, Kompressionsverhältnis 100:1 und 10 000 Archiv-Einträge. Überschreitung führt zu `LimitExceeded`, und es wird nichts geschrieben. | `crates/contextra-ingest/src/limits.rs`, SPEC §7.2 | Ist |
| **Archivbombe** | Komprimierte Datei, die beim Auspacken unverhältnismäßig groß wird. Gegen sie wirken die `IngestLimits`. | `tests/inv_ingest_archive_bomb_tests.rs` | Ist |
| **OLE** | Altes Binärformat von Microsoft Office (DOC, PPT). Kein Ziel für Version 1.0. | `crates/contextra-ingest/src/formats/ole/` | Teilweise |
| **ODF** | OpenDocument-Format, etwa für LibreOffice-Dateien. | `crates/contextra-ingest/src/formats/odf/` | Ist |
| **Chunker** | Reine Funktion, die Text deterministisch in Chunks zerlegt. Sie folgt der Grenzpriorität: Überschrift, Absatz, Listengruppe, Satz, Wort. | `crates/contextra-ingest/src/chunking/`, SPEC §7.3 | Ist |
| **`ChunkConfig`** | Einstellungen des Chunkers. Standard: Ziel 300, Maximum 450, Minimum 60 Wörter, Überlappung 40 Wörter nur bei unstrukturiertem Text. | `crates/contextra-ingest/src/chunking/config.rs` | Ist |
| **UAX #29** | Unicode-Regel zur Wortgrenzenerkennung, auf der die Wortzählung des Chunkers beruht. | SPEC §7.3 | Ist |
| **Golden Test** | Test, der die Ausgabe gegen eine gespeicherte Referenz vergleicht. Änderungen am Ergebnis fallen so sofort auf. | `crates/contextra-ingest/tests/*golden*` | Ist |
| **PII-Markierung** | Erkennung personenbezogener Daten über Prüfziffern: IBAN (ISO 7064 Mod 97-10), Luhn für Kartennummern, deutsche Steuer-ID, E-Mail und Telefon. Der Fund wird als Metadatum am Chunk vermerkt. | SPEC §7.2 (Feature `pii`) | Teilweise |
| **Taint** (`taint: suspicious`) | Markierung eines Chunks, der beim Ingest als verdächtig auffällt (möglicher Prompt-Injection-Text). Eine Markierung, kein Schutzversprechen. | SPEC §7.2 | Teilweise |
| **Embedding-Ableitungs-Cache** | Speichert Vektoren nach Inhalts-Hash. Unveränderte Chunks werden beim erneuten Einlesen nicht neu berechnet. | SPEC §7.4 (`D-51`) | Teilweise |
| **Exakte Dublette** | Zwei Chunks mit identischem Inhalt teilen sich einen Vektor. Die zweite Fundstelle wird als Alias gespeichert. | SPEC §7.4 | Soll |
| **Fehlerliste** (`ingest_failed`) | Liste der Dokumente, die nicht eingelesen werden konnten, mit Ursache und Zähler. Sie kann mit `--retry-failed` erneut versucht werden. Im Code noch nicht gefunden. | SPEC §7.2 | Soll |
| **Wiederaufnahme** | Ein abgebrochener Ingest setzt dort fort, wo er stoppte. Unveränderte Dateien werden übersprungen. | SPEC §7.4 | Teilweise |
| **`reembed`** | Berechnet alle Vektoren einer Collection neu, etwa nach einem Modellwechsel. Der Text bleibt erhalten. | SPEC §7.1 | Soll |
| **Prompt-Injection** | Angriff, bei dem im Dokumenttext versteckte Anweisungen an das Sprachmodell gerichtet sind. Der Guard in `contextra-mcp/src/prompt_injection/` erkennt solche Muster. | `crates/contextra-mcp/src/prompt_injection/`, SPEC §7.2 | Ist |

---

## 10. Schnittstellen: MCP und CLI

| Begriff | Bedeutung | Fundort | Status |
|---|---|---|---|
| **MCP** (Model Context Protocol) | Offener Standard, über den KI-Assistenten Werkzeuge externer Programme nutzen. Contextra stellt darüber seine Suche und Speicherung bereit. | `crates/contextra-mcp/` | Ist |
| **Stdio-Transport** | Kommunikation über Standard-Ein- und Ausgabe statt über einen Netzwerkport. Contextra nutzt nur diesen Weg. | `contextra-mcp`, `CLAUDE.md` | Ist |
| **`--allow-write`** | Startoption, ohne die der MCP-Server keine Schreibwerkzeuge anbietet. | SPEC §8.8 | Ist |
| **`allow_erase` und `confirm`** | Zwei Schutzmechanismen, die `contextra_erase` erst freigeben. | SPEC §8.8 | Ist |
| **`contextra_recall`** | MCP-Werkzeug, das den Kontext-Packer aufruft. | SPEC §8.8 | Ist |
| **`contextra_explain`** | MCP-Werkzeug, das zu einem Treffer erklärt, woher er kommt und wie er eingeordnet wurde. | SPEC §8.8 | Ist |
| **`contextra_erase_dry_run`** | Zeigt, was eine Löschung betreffen würde, ohne sie auszuführen. | SPEC §8.8 | Ist |
| **Stichtag-Parameter** | Optionaler Zeitpunkt, mit dem eine Abfrage den Stand zu diesem Datum abruft. | SPEC §8.8 | Teilweise |
| **`contextra`** (Binary) | Kommandozeilenprogramm mit Unterbefehlen, unter anderem `mcp`, `ingest`, `search`, `recall`, `delete`, `erase`, `doctor`, `backup`, `restore`, `reembed`, `wal`. | `crates/contextra-cli/` | Teilweise |
| **`doctor`** | Unterbefehl zur Prüfung der Installation und des Datenbestands. | SPEC §3.1 | Teilweise |
| **Feature** (Cargo-Feature) | Optionaler Teil eines Crates, der beim Bauen aktiviert werden kann. Beispiele: `graph`, `gui`, `pii`, `sandbox`. | `Cargo.toml` je Crate | Ist |
| **Test-Features** (`test-hooks`, `fault-injection`, `memory-only-storage`, `test-utils`) | Features nur für Tests. Sie dürfen nie in den Release-Abhängigkeitsbaum von `contextra` gelangen. Die CI prüft das. | `CLAUDE.md` | Ist |
| **Release-Binary** | Das Programm ohne Test-Features, gegen das die Produktabnahme läuft. | R-11, `CLAUDE.md` | Ist |
| **Produktabnahme** (`E2E-0` bis `E2E-3`) | Tests gegen das Release-Binary, die jedes Produktversprechen prüfen. | R-11, `tests/e2e/` | Teilweise |

---

## 11. Sicherheit und Verschlüsselung

| Begriff | Bedeutung | Fundort | Status |
|---|---|---|---|
| **Verschlüsselung at rest** | Verschlüsselung der gespeicherten Dateien auf dem Datenträger. | `crates/contextra-crypto`, SPEC §6.8 | Ist |
| **DEK** (Data Encryption Key) | Zufälliger Schlüssel, mit dem die Daten verschlüsselt werden. | SPEC §6.8 (`D-63`) | Ist |
| **KEK** (Key Encryption Key) | Schlüssel, der den DEK umhüllt. Er wird aus der Passphrase abgeleitet. | SPEC §6.8 | Ist |
| **Argon2id** | Verfahren, das aus einer Passphrase einen Schlüssel ableitet. Es ist speicherintensiv und damit gegen Raten geschützt. | `crates/contextra-crypto`, SPEC §6.8 | Ist |
| **HKDF** (HMAC-based Key Derivation) | Verfahren, das aus einem Hauptschlüssel viele Teilschlüssel ableitet, etwa je Datei. | `crates/contextra-crypto`, SPEC §6.8 | Ist |
| **AES-256-GCM-SIV** | Verschlüsselungsverfahren mit Authentifizierung. Es ist robust, wenn eine Nonce doch einmal wiederverwendet wird. | `crates/contextra-crypto`, SPEC §6.3 | Ist |
| **AEAD** (Authenticated Encryption with Associated Data) | Verschlüsselung, die zugleich Manipulation erkennt. | SPEC §6.3 | Ist |
| **Nonce** | Einmalige Zahl je Verschlüsselungsvorgang. Im WAL setzt sie sich aus einem Zufallsteil je Öffnen und einem Zähler zusammen. | SPEC §6.3 | Ist |
| **`keys.hdr`** | Datei mit dem umhüllten DEK und den Argon2id-Parametern. Im Code noch nicht gefunden. | SPEC §6.8 | Soll |
| **Passphrasenwechsel** | Nur der DEK wird neu umhüllt. Die Daten selbst bleiben unverändert. | SPEC §6.8 | Teilweise |
| **Schlüsselmaterial-Typen** | Typen, die Schlüssel enthalten, implementieren weder `Clone`, `Default` noch `Serialize`. Ihr `Debug`-Ausdruck ist geschwärzt. | R-2, `E-57` | Ist |
| **Crypto-Erase** | Löschen durch Vernichten des Schlüssels, sodass die verschlüsselten Daten unlesbar werden. | `contextra-crypto` (Crate-Beschreibung) | Teilweise |
| **Hash-Verfahren** | Festgelegt in R-8: CRC-32 für Frames und Blöcke, BLAKE3 für Vollintegrität und Inhalts-Hashes, XXH3 nur für schnelle, nicht-kryptografische Zwecke. | R-8 | Ist |
| **Taint-Ausschluss** (`exclude_tainted`) | Option, die markierte Chunks aus der Suche herausnimmt. | SPEC §8.2 | Soll |

---

## 12. Nebenläufigkeit und Laufzeit

| Begriff | Bedeutung | Fundort | Status |
|---|---|---|---|
| **Tokio** | Asynchrone Laufzeit für Rust. Ring 0 benutzt sie nicht. | `CLAUDE.md`, R-5 | Ist |
| **`spawn_blocking`** | Tokio-Funktion, die blockierende Arbeit auf einen eigenen Thread verschiebt, damit der Executor nicht hängt. | SPEC §6.3 | Ist |
| **`StoreSpawner`** | Zentrale Stelle, über die der Store Hintergrundaufgaben startet. Andere Tasks im Store sind nicht erlaubt. | `CLAUDE.md` | Ist |
| **Lock-Rangordnung** | Festgelegte Reihenfolge, in der Sperren genommen werden müssen, um Verklemmungen zu verhindern. Sie wird unter `debug_assertions` geprüft. | R-5 | Ist |
| **`FLUSH_MUTEX`, `CATALOG_MUTEX`, `STATE_RWLOCK`, `MANIFEST_MUTEX` und weitere** | Benannte Sperren des Stores mit festem Rang, etwa `100 FLUSH_MUTEX`, `800 MANIFEST_MUTEX`. | R-5 | Ist |
| **`.await` unter Lock** | Verboten, weil die Sperre dabei über einen Wartepunkt hinaus gehalten würde. Der Lint `await_holding_lock` verhindert es. | R-1, R-5 | Ist |
| **Loom** | Werkzeug, das alle möglichen Ausführungsreihenfolgen eines nebenläufigen Tests durchprüft. Läuft mit `RUSTFLAGS="--cfg loom"`. | `crates/contextra-testkit/tests/loom_erasure.rs`, `CLAUDE.md` | Ist |
| **`loom_gate`** und **`loom_txn`** | Loom-Tests für Store-Sperren und Transaktionen. | `CLAUDE.md` | Ist |
| **Mutationstest** | Werkzeug, das absichtlich Fehler in den Code einbaut, um zu prüfen, ob die Tests sie finden. | `mutants-guarantees.toml` | Ist |
| **Fuzzing** | Zufällige oder gezielt erzeugte Eingaben gegen Parser, um Abstürze zu finden. Jeder Parser fremder Daten braucht ein Fuzz-Target. | `crates/*/fuzz/` | Ist |
| **Proptest** | Property-Testing: Zufällige Eingaben werden gegen eine Eigenschaft geprüft, z. B. Rundreise-Konsistenz. | `tests/*proptest*` | Ist |
| **`nextest`** | Testrunner, der Tests parallel startet und Zeitlimits sowie Testgruppen (`heavy`) kennt. | `.config/nextest.toml`, `CLAUDE.md` | Ist |
| **Determinismus** | Gleiche Eingaben liefern immer dasselbe Ergebnis. Erreicht wird das über den `Clock`-Port für Zeit, den `Rng`-Port für Zufall und `BTreeMap` statt `HashMap`. | R-3 | Ist |
| **`ManualClock`** | Testuhr, die die Zeit nur auf Befehl weiterstellt. | `contextra-testkit` | Ist |

---

## 13. Fehler und Robustheit

| Begriff | Bedeutung | Fundort | Status |
|---|---|---|---|
| **`ContextraError`** | Zentraler Fehlertyp. Er ist höchstens 24 Byte groß, was zur Compile-Zeit geprüft wird. | `crates/contextra-types`, R-6 | Ist |
| **Neue Fehlervarianten** | Dürfen nur am Ende der Aufzählung angefügt werden, damit bestehende Zuordnungen stabil bleiben. | R-6 | Ist |
| **`UnsupportedStoreVersion`** | Fehler, wenn der Store in einem alten oder unbekannten Format vorliegt. Es gibt keine Migration; Altbestände werden neu eingelesen. | SPEC §5.1 (`D-92`) | Ist |
| **`ModelMismatch`** | Fehler, wenn das Embedding-Modell nicht zu dem der Collection passt. | `ContextraError`, SPEC §7.1 | Ist |
| **`UnsupportedFilesystem`** | Fehler bei einem Dateisystem, das Contextra nicht sicher beschreiben kann. | `ContextraError`, R-6 | Ist |
| **`WalApplyFailed`** | Fehler, wenn das Anwenden eines Batches an einer Invariante scheitert. Im Replay bricht der Start ab. | SPEC §6.9 (`D-90`) | Ist |
| **`SnapshotExpired`** | Fehler, wenn ein Snapshot nicht mehr verfügbar ist, weil seine Versionen bereits bereinigt wurden. | `ContextraError`, R-6 | Ist |
| **`Overloaded`** | Fehler bei Überlast. Der Aufrufer soll nach der angegebenen Zeit erneut versuchen. | `ContextraError`, R-6 | Ist |
| **Zero-Panic** | Produktionscode darf nicht panisch abbrechen: kein `unwrap`, `expect`, `panic!`, `todo!` oder direkte Indexierung. Das wird durch Clippy mit `-F` erzwungen. | R-1, `CLAUDE.md` | Ist |
| **Stilles Verwerfen** | Verboten. Fehler dürfen nicht mit `let _ =`, `.ok()` oder bloßem Logging verschluckt werden, besonders beim Schreiben. | R-1 (`D-93`) | Ist |
| **`#[expect]`-Ausnahme** | Einzige zulässige Abschwächung einer Lint-Regel, mit Begründung und Kategorie aus der Liste in `D-93`. | R-1 | Ist |
| **Degradierter Zustand** | Betriebszustand, in dem ein Teil ausgefallen ist, der Rest aber weiterläuft. Der Zustand wird gemeldet. | SPEC §7.1 | Teilweise |

---

## 14. Qualitätssicherung und Prüfwerkzeuge

| Begriff | Bedeutung | Fundort | Status |
|---|---|---|---|
| **Gate** | Automatische Prüfung, die den Build bei Verstoß rot färbt. | `tools/cc/gate.sh`, `CLAUDE.md` | Ist |
| **R-12 (Rot-Probe)** | Jedes neue Gate wird einmal absichtlich gebrochen, damit man weiß, dass es wirklich prüft. | R-12 | Ist |
| **`tests/arch`** | Architekturtests: prüfen Ringe, Abhängigkeiten, Unsafe-Inseln und Lint-Ausnahmen. | `tests/arch`, R-2 | Ist |
| **`cargo deny`** | Prüft Lizenzen und bekannte Sicherheitslücken der Abhängigkeiten. Ab Version 1.0 sind keine Ausnahmen erlaubt. | `deny.toml`, R-7 | Ist |
| **Advisory** | Meldung über eine bekannte Sicherheitslücke in einer Abhängigkeit (`RUSTSEC-…`). | R-7 | Ist |
| **Benchmark** | Zeitmessung mit `criterion`. Ein Ergebnis gilt nur als belegt, wenn es mit einer festen Schwelle verglichen wird. | `benchmarks/`, `evidence/` | Ist |
| **`evidence/`** | Verzeichnis mit den archivierten Messergebnissen. | Projektwurzel | Ist |
| **Baseline** | Vergleichsmessung vor einer Änderung, um Verbesserungen oder Verschlechterungen zu belegen. | `CLAUDE.md` | Ist |
| **Golden Tests** | Siehe Abschnitt 9. | `tests/` | Ist |
| **Backlog** (`BACKLOG.md`) | Offene Arbeit mit Kennungen `B-xx`, je Crate eine Datei, Übergreifendes in der Wurzel. Ältere Befundkennungen (`ST-xx`, `AU-xx` …) kommen nur noch in Code und Tests vor. | `D-194` | Ist |
| **Entscheidungsregister** (`D-xx`) | Nummerierte Entscheidungen mit Begründung, etwa `D-85` für den Zero-Panic-Compiler-Gate. | `docs/ENTSCHEIDUNGEN.md` | Ist |
| **Errata** (`E-xx`) | Korrekturen zu früheren Festlegungen. Der verbindliche Wortlaut steht im Register. | `docs/entscheidungen/00-historische-kennungen.md` | Ist |
| **Arbeitspaket** (`F0.x`, `F1.x`, `V1` bis `V4`) | Einheiten des Umbauplans. `V` steht für die Versionen des internen Umbaus, `F` für Funktionspakete. | SPEC §3.2, §9 | Ist |
| **Phase R4** | Umbauphase für die abschließende Gesamtmessung der Qualität. | `README.md` | Ist |
| **MSA** | Frühere Bezeichnung der Spezifikation (bis v5.0). Aktuell ist SPEC v7.2. | `docs/SPEC.md` | Historisch |
| **Freigabe 1.0** | Der Zeitpunkt, zu dem die Schnittstellen und das Speicherformat festgeschrieben werden. | SPEC §3.3 | Ist |
| **Archiv** (`b0ec208dc`) | Frühere Crate-Sammlung, die im Dezember 2026 gelöscht wurde. Sie bleibt über Git abrufbar. | SPEC §3.4 (`D-62`) | Entfernt |

---

## 15. Abkürzungen

| Kürzel | Ausgeschrieben | Bedeutung im Projekt |
|---|---|---|
| ACL | Access Control List | Berechtigungs-Labels eines Dokuments |
| AEAD | Authenticated Encryption with Associated Data | Verschlüsselung mit Manipulationsschutz |
| BM25 | Best Matching 25 | Relevanzmaß für Volltext |
| CRC | Cyclic Redundancy Check | Prüfsumme für Frames und Blöcke |
| CSR | Compressed Sparse Row | Speicherformat des Graphen |
| DEK | Data Encryption Key | Datenschlüssel |
| FCW | First-Committer-Wins | Konfliktregel bei Schreibvorgängen |
| HNSW | Hierarchical Navigable Small World | Graphbasierter Vektorindex |
| KEK | Key Encryption Key | Schlüssel, der den DEK umhüllt |
| LSM | Log-Structured Merge | Speicherstruktur der Engine |
| MCP | Model Context Protocol | Schnittstelle für KI-Assistenten |
| MMR | Maximal Marginal Relevance | Auswahl vielfältiger Treffer |
| MVCC | Multi-Version Concurrency Control | Mehrversionen-Nebenläufigkeit |
| PPR | Personalized PageRank | Graph-Rangverfahren |
| RRF | Reciprocal Rank Fusion | Zusammenführung von Trefferlisten |
| SQ8 | Scalar Quantization 8-bit | Komprimierung von Vektoren |
| SSI | Serializable Snapshot Isolation | Früher verwendete Konfliktprüfung (entfernt) |
| SSTable | Sorted String Table | Unveränderliche, sortierte Datei |
| WAL | Write-Ahead Log | Protokoll vor der Datenänderung |
| PII | Personally Identifiable Information | Personenbezogene Daten |
| RAG | Retrieval-Augmented Generation | Verfahren: relevante Texte suchen und dem Modell als Kontext geben |

---

## 16. Begriffe aus Register Rev. 13

| Begriff | Bedeutung | Fundort | Status |
|---|---|---|---|
| **Disposition** | Entscheidung, was mit einem Crate geschieht: behalten, umbauen, verschmelzen, zurückstellen, ausbauen. | SPEC §3.1, `D-126`…`D-148` | Ist |
| **Statusmarker E/C/T/M** | Vier getrennte Häkchen je Fähigkeit: **E** entschieden, **C** im Code, **T** durch Test belegt, **M** durch Messung auf dem Referenzgerät belegt. | `D-107` | Ist |
| **Ziel / Messwert** | Eine Zahl ohne Messung auf R1 heißt „Ziel“. „Messwert“ nur mit Messprotokoll in `evidence/`. | `D-107`, SPEC §10.6 | Ist |
| **Brückenregel** | Bis die Engine über `submit_commit` schreibt, dürfen keine neuen Aufrufer des alten Transaktionspfads entstehen. | `D-118` | Ist |
| **`QueryScope`** | Eine Sicht je Suchanfrage: `CommitSeq`, Mandant, erlaubte Slots, Ausschluss belasteter Einträge. Alle Signale und die Hydration bekommen dieselbe Instanz. | `D-140`, SPEC §8.1 | Soll |
| **`ErrorClass`** | Grobe Fehlerklasse (`Input`, `NotFound`, `Conflict`, `Overloaded`, `Degraded`, `Expired`, `Integrity`, `OutcomeUnknown`, `Internal`) über `ContextraError::class()`. Bestimmt Exit-Code und MCP-Antwort. | `D-110` | Soll |
| **Provider-Fabrik** | Funktion in `contextra-infer-http`, die aus einer Konfiguration den Embedding-Provider baut; Ersatz für den Aufbau im `cli`. | `D-138` | Soll |
| **Worker-Prozess** | `contextra ingest-worker`: eigener Prozess, der fremde Dateiformate liest, damit ein Parserabsturz nur ein Dokument trifft. | `D-139` | Soll |
| **Datei-Lease** | Markierung, dass eine Sicherung Dateien gerade liest; `erase` bleibt so lange `Pending`. | `D-137`, `W-90` | Soll |
| **Evidenzgrad A–D** | Bewertung einer Forschungsquelle: A repliziert, B plausibel/peer-reviewed, C Einzelquelle, D Herstellerangabe. | `docs/research/INDEX.md` | Ist |
| **Rückholkatalog** | Liste früher verworfener Verfahren mit Entscheidung, ob sie zurückkommen, als Experiment laufen oder verworfen bleiben. | `D-124` | Ist |
| **Experiment `E-*`** | Messauftrag mit Datensatz, Gerät und Schwelle (z. B. `E-F1` Fusion), ausgeführt in `contextra-bench`. Nicht zu verwechseln mit Errata `E-xx` im Register. | SPEC §10.6, `D-148` | Soll |

---

## Verwandte Dokumente

- `README.md`: Produktbeschreibung in verständlicher Sprache
- `CLAUDE.md`: Regeln für die Arbeit am Projekt
- `docs/SPEC.md`: Spezifikation (v7.2)
- `BACKLOG.md`: offene Arbeit
- `docs/research/INDEX.md`: Übersicht der Forschungsberichte (informativ)
- `docs/ENTSCHEIDUNGEN.md`: Index des Entscheidungsregisters
- `capabilities.toml`: Ringe und erlaubte Abhängigkeiten je Crate
