# Contextra – Master-Spezifikation (v7.3)

*Stand: 2026-12-15 · Code-Basis: `HEAD a0a5e3b4a` · Entscheidungsregister: [`docs/ENTSCHEIDUNGEN.md`](ENTSCHEIDUNGEN.md) (Rev. 18, aktiv ab `D-180` bis `D-199`)*

*Neu in v7.3: Lebenszyklus, `prepare_shutdown(budget) -> ShutdownReport` und `ObservationHandle<'_>` (`D-199`), zweistufige Freigabe-Gates A/B samt Plattform-Tiers, Edge-Features (`ingest-office`, `domain-vocabs`) und Pilot-Evaluierungslizenz (`D-195`), geschärfte Verträge für Frist/L1-L2-Permits (`D-186`), `BudgetLedger`-Reservierung (`D-187`), `TimeIndex` & `erase_source` (`D-188`), `CallbackKeyProvider` & fd-geprüfte Schlüsseldatei (`D-191`), `DeploymentProfile`-Prüfmatrix (`D-192`), `ACT7`-Berichtigung in §5.1.*

*Neu in v7.2: Freigabe in zwei Stufen (`D-195`), Präzisierungen zu Zeit, Frist, Warteschlange und Schlüsseln (`D-186`, `D-187`, `D-188`, `D-191`), Lesepfad der SSTables berichtigt (`D-196`), Löschweg und Suche am Executor (`D-197`, `D-198`).*

*Neu in v7.1: Einsatz in Robotik und Physical AI (§8), Entscheidungen `D-180`…`D-193`, Ist-Aussagen in §3 bis §7 am HEAD berichtigt.*

> **Evidenz-Legende (verbindlich in allen Dokumenten):**
> - **Verifiziert:** Kompiliert und durch echten Test-/Werkzeuglauf belegt.
> - **Statisch geprüft:** Direkt im Quelltext gelesen, nicht laufzeitgetestet.
> - **Soll / Ziel:** Verbindliches Zielverhalten vor/für 1.0 bzw. 1.1, noch nicht (vollständig) im Code umgesetzt.
> - **Ungeprüft:** Nicht auf dieser Umgebung gelaufen (z. B. Windows-/macOS-Runner, R1-Referenzhost-Benchmarks, R2-ARM-Zielhardware, Nightly-Loom/Miri).

---

## 1. Quellen und Rangfolge (`D-179`, `D-181`)

Contextra nutzt eine schlanke **3-Schichten-Dokumentation**. Bei Widerspruch gewinnt die niedrigere Rangzahl:

1. **`docs/SPEC.md`** (diese Datei) — einziger stabiler Architektur-, Produkt- und Engineering-Vertrag.
2. **`docs/ENTSCHEIDUNGEN.md`** — Index der Einzelentscheidungen unter `docs/entscheidungen/` (ab `D-180`). Ältere Kennungen sind vergeben, ihr Herleitungstext ist entfernt. Für sie gilt der Wortlaut dieser SPEC, Nachweis in [`00-historische-kennungen.md`](entscheidungen/00-historische-kennungen.md).
3. **`capabilities.toml`** — Ringe, Reifegrade und erlaubte Kanten (`may_depend_on`), geprüft durch `tests/arch`.
4. **`BACKLOG.md`** in der Wurzel (Regeln, Verträge über mehrere Crates) und in jedem Crate (dessen offene Arbeit, `D-194`). Keine weiteren Plan-, Übergabe- oder Befunddateien.
5. **Code am HEAD mit grünen Tests** sowie die automatisch generierte **`docs/WORKSPACE_MAP.md`**.
6. **Beschreibend:** `README.md` (Wurzel und je Crate), `CLAUDE.md`, `tools/README.md`.
7. **Informativ:** `docs/langfristig/` (darunter der Robotik-Entwurf „v8“, der trotz höherer Nummer **nicht** normativ ist), `docs/research/` (Index [`docs/research/INDEX.md`](research/INDEX.md)), `evidence/`.

Generierte Detailberichte (z. B. Interface-Spezifikation, Coupling-Report) werden **nicht** eingecheckt, sondern nach `target/reports/` oder in das git-ignorierte `docs/kontext/` geschrieben (`D-119`; `python3 tools/ctx.py doku`).

---

## 2. Produktauftrag, Release-Stufen, Lieferform und Lizenz (`D-171`, `D-172`, `D-180`, `D-195`)

- **Auftrag (`D-153`, `D-171`):** Contextra ist eine lokale, eingebettete, crash-sichere Wissens- und Retrieval-Engine in Rust mit deutscher Volltextsuche, optionalen Vektoren und verifizierbarer physischer Löschung (`Purged`). Vollständig offline betreibbar.
- **Einsatz in Robotik und Physical AI (`D-180`, `D-195` — Soll / Ziel):** Derselbe Kern dient Robotern als lokales, stromausfallsicheres Langzeitgedächtnis. Zusätzliche Verträge stehen in §8. Contextra ist nie Teil eines Regelkreises oder einer Sicherheitsfunktion.
- **Zweistufiger Release-Vertrag (`D-195` — Soll / Ziel):**
  - **Release 1.0 („Verified Core & Edge-Ready Storage“):** Messbar gehärteter B2B- und Edge-Speicherkern auf Linux (`x86_64`, `aarch64`): R1-Benchmarks belegt (`r1-measure`), Stromausfall-Vollmatrix grün (`D-183`), Kaltstart- und RSS-Ziele erreicht (`D-184`), Determinismus gesichert (`D-185`), `pread` ohne `mmap`-Default durchgängig (`D-196`), nebenläufig sicheres und vollständiges Löschen (`D-197`), Suche nicht auf dem Tokio-Executor (`D-198`), unbeaufsichtigter Start über `KeyProvider` (`D-191`), schlanke Edge-Features (`ingest-office`, `domain-vocabs`), gesperrtes Präfix `_ctx.` und `#[non_exhaustive]` an öffentlichen Antworttypen.
  - **Release 1.1 („Physical-AI-Profil & C-ABI“):** Frist- und Anytime-Suche inkl. getrennter L1-/L2-Permits (`D-186`), nicht blockierende `try_observe`-Warteschlange mit `BudgetLedger`-Reservierung (`D-187`), Herkunft/Roboterzeit/`TimeIndex`/atomare Quellen-Löschung (`D-188`), `RetentionPin` (`D-189`), Einsatzprofile `Standard`/`Edge`/`Regulated` (`D-192`), geordnetes Herunterfahren über `prepare_shutdown` (`D-199`) sowie C-ABI `contextra-ffi` (`D-190`) auf eingefrorener Rust-Fassade.
- **Lieferform (`D-171`, `D-195` — Soll / Ziel):**
  - **Kern:** B2B-OEM-Engine als Rust-Bibliothek (`contextra`, **Verifiziert** im Workspace). Optionale Cargo-Features `ingest-office` (`contextra-ingest`) und `domain-vocabs` (`contextra-text`) sind im CLI standardmäßig an und für schlanke Robotik-Builds abwählbar. C-ABI (`contextra-ffi`, `D-190`) folgt in 1.1; Python- und Node-Bindings folgen nach 1.1 auf dieser C-ABI.
  - **Werkzeuge:** Schlankes Binary `contextra` (`contextra-cli`) mit CLI und lokalem Stdio-MCP-Server (`contextra-mcp`, **Verifiziert** im Workspace). Ein dünner, zustandsloser HTTP-/MCP-Wrapper ohne eigene Benutzerverwaltung ist nur optional für Pilot-Demos vorgesehen (**Soll / Ziel**).
- **Lizenzmodell (`D-172`, `D-195`):**
  - **Ist (Statisch geprüft):** `Cargo.toml` deklariert aktuell `MIT OR Apache-2.0`.
  - **Soll / Ziel vor 1.0:** Umstellung auf Dual-Licensing (**AGPLv3 + kommerzielle OEM-Lizenz**), ergänzt um eine gebührenfreie, zeitlich/kommerziell begrenzte **Startup- & Pilot-Evaluierungslizenz** (`D-195`).
- **Nicht-Ziele für 1.0 und 1.1 (`D-61`, `D-153`, `D-178`, `D-179`, `D-180`, `D-195`):** Aktorik und Echtzeit-Regelung, adaptive Schichten (Decay, Habituation, Verdichtung, Bandits, Drift-Wächter, KV-Cache), Profil für Geräte unter 1 GiB RAM, ROS-2-Brücke in diesem Repository, Checkpoint-Funktion, eigene Benutzerverwaltung/Auth-Gateway, GUI (`contextra-gui` ist ausgelagert), `contextra-graph` im Standardbuild, `supersedes`-Dokumentketten, zeitliche Gültigkeit (`valid_from`/`valid_to`; der Beobachtungszeitpunkt nach §8.4 ist davon unberührt), Abstention (`E-A1`), Reranker im Default, eigene Modellinferenz (`contextra-infer-onnx` entfällt), Multi-Key-Umschlag in `keys.hdr` (`STORE_FORMAT` bleibt 8), Rechtsberatung.

---

## 3. Architektur, Ringe und Workspace-Topologie

Die verbindliche, automatisch aus `cargo metadata` erzeugte Übersicht aller 21 Workspace-Mitglieder (15 `default-members`), ihrer echten `[dependencies]` und Cargo-Features steht in **[`docs/WORKSPACE_MAP.md`](WORKSPACE_MAP.md)** (**Verifiziert**).

### 3.1 Ring-Modell (`capabilities.toml`, geprüft durch `tests/arch`)

Abhängigkeiten zeigen ausschließlich in denselben oder einen niedrigeren Ring. Ring 0 ist frei von `tokio` (in normalen `[dependencies]`). `unsafe` ist ausschließlich in den beiden Unsafe-Inseln erlaubt (`contextra-sys`, `contextra-simd`). Mit der Anlage von `contextra-ffi` in 1.1 kommt in Ring 4 eine dritte hinzu (`D-190`, `D-195`, **Soll / Ziel**). Der Systemaufruf für `BootClock` (`D-188`) liegt in `contextra-sys`; `CredentialFileProvider` (`D-191`) prüft Dateirechte und Gerät ohne `unsafe` auf dem offenen Deskriptor in `contextra-crypto`.

| Ring | Crates (Ist-Stand) | Rolle |
| --- | --- | --- |
| **Ring 0** | `contextra-types`, `contextra-ports`, `contextra-sys`, `contextra-simd`, `contextra-crypto`, `contextra-vector`, `contextra-text`, `contextra-graph` *(nicht Default-Member)* | Fundament, Typen, Ports, Unsafe-Inseln, Krypto, synchrone Indizes |
| **Ring 1** | `contextra-store`, `contextra-checkpoint` *(ruht im Produktpfad, `D-179`)* | Persistenz (LSM, `MFW5`-WAL, `CSG2`-Segmente, Aktor, Löschkern), Checkpoints |
| **Ring 2** | `contextra-infer-http` *(nicht Default-Member)*, `contextra-ingest` | Externe Adapter (HTTP-Embeddings) und Format-Extraktion / Chunker |
| **Ring 3** | `contextra-engine` | Collections, Dokumentmodell, `submit_commit`, `EngineApplier`, Hybrid-Suche, Packer, Löschkette |
| **Ring 4** | `contextra`, `contextra-mcp`, `contextra-cli` *(1.1: `contextra-ffi`)* | Fassade & Composition Root (`contextra`), Stdio-MCP-Server, Binary `contextra`, C-ABI |
| **Tooling** | `contextra-testkit`, `contextra-arch-tests`, `contextra-e2e`, `contextra-bench`, `storebench` | Test-Harnesses, Architektur-Gates, E2E-Abnahme, Benchmarks |

### 3.2 Bereinigungen an Schnittstellen (`D-173`, `D-178`)

- **Erledigt (Statisch geprüft):** `TenantId` hat kein `Default`. `DistanceMetric`, `DocId` und `ScoredDocument` sind je einmal in `contextra-types` definiert.
- **Soll / Ziel (1.0):** Ungenutzte async Traits `VectorIndex` und `TextIndex` in `contextra-ports` entfernen (`B-11`).

---

## 4. Engineering-Regeln (R-1 bis R-12)

- **R-1 Zero-Panic & kein stilles Verwerfen (`D-85`, `D-93`):**
  - Workspace-Lints verbieten `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `unreachable`, `indexing_slicing`, `await_holding_lock` (**Verifiziert** in `Cargo.toml`).
  - Verbindliches Zero-Panic-Gate auf Produktionscode: `cargo clippy --workspace --lib --bins --locked -- -F clippy::unwrap_used -F clippy::expect_used -F clippy::panic -F clippy::indexing_slicing -F clippy::todo -F clippy::unimplemented -F clippy::unreachable` (**Verifiziert:** grün am HEAD).
  - Kein stilles Verwerfen (`Result::ok`, `unwrap_or_default` über `clippy.toml` eingeschränkt; `tests/arch` prüft `D-93`-Ausnahmekategorien).
- **R-2 Unsafe-Inseln & Geheimnisse (`E-57`, `D-190`):** `#![forbid(unsafe_code)]` überall außer `contextra-sys` und `contextra-simd` (sowie `contextra-ffi` ab 1.1); jeder `unsafe`-Block trägt `// SAFETY:`. Schlüsseltypen implementieren weder `Clone`, `Default` noch `Serialize` und nur geschwärztes `Debug` (**Verifiziert** durch `tests/arch`).
- **R-3 Determinismus (`D-185`):** Zeit über `Clock` / `BootClock`, Zufall über `Rng` (`OsRng` nur in Allowlist), keine `std::collections::HashMap`/`HashSet` in deterministischer Kernlogik. Hash-Maps nutzen einen festen Seed (`DetMap`/`DetSet` in `contextra-types`). Beeinflusst die Iteration Ausgabe, Persistenz oder Auswahl, gilt `BTreeMap` oder totale Sortierung. Maps mit fremdbestimmten, unbegrenzten Schlüsseln nutzen `BTreeMap`. Gilt auch für `contextra-graph`. **Ist (Statisch geprüft):** `ahash` mit Zufallsseed kommt in `contextra-graph` und `contextra-store` noch vor, das Lint dafür fehlt (`B-44`).
- **R-4 Durable Write (`D-84`, `D-109`):** Einziger Durable-Write-Pfad ist `contextra-sys` (`fsync`, `sync_dir` → `DirSyncStatus`, `write_atomic`, `DirLock`). Nach echtem `sync_*`-Fehler ist der Handle `Poisoned` (kein zweiter `fsync`). Segmentdateien aus Hintergrundläufen werden erst in `staging/` fertig geschrieben und dann unter `flush_mutex` veröffentlicht (`D-182`, **Verifiziert** durch Regressionstests).
- **R-5 Lock-Ordnung (`D-112`):** Ring 0 ohne `tokio`, kein `.await` unter synchronem Lock. Store-Rangordnung (`store/src/lsm/lock_order.rs`, geprüft unter `debug_assertions`): `100 FLUSH_MUTEX → 150 ERASURE_KERNEL → 350 CATALOG_MUTEX → 400 STATE_RWLOCK → 600 SSTABLES_RWLOCK → 700 MEMTABLE_SHARDS → 800 MANIFEST_MUTEX → 950 BLOCK_CACHE → 960 ERASURE_GATE → 970 SNAPSHOT_REGISTRY`.
- **R-6 Fehlerdesign (`D-110`):** `size_of::<ContextraError>() <= 24`, neue Varianten nur am Ende, vollständiges Mapping auf `ErrorClass`.
- **R-7 Supply Chain:** `cargo deny check` als Gate. **Ist (Verifiziert, 2026-12-15):** `advisories`, `bans`, `licenses` und `sources` sind ohne Verstoß, die Ausnahmeliste ist leer.
- **R-8 Prüfsummen:** CRC-32 IEEE (`crc32fast`) für Frames/Blöcke/Header, BLAKE3 für Inhalts-Hashes/Integrität, XXH3 für nicht-kryptografische Hot-Path-Hashes.
- **R-9 Build-Profile:** `[profile.release]` und `[profile.bench]` setzen `overflow-checks = true` (**Verifiziert** in `Cargo.toml`).
- **R-10 I/O-Fehlerpfade (`D-56`, `D-176`):**
  - `fsync`-EIO im WAL ⇒ Batch `DurabilityOutcomeUnknown`, Store `Poisoned`, kein Retry (**Verifiziert** durch `fault`-Tests).
  - ENOSPC bei Flush/Compaction ⇒ `ReadOnlyDegraded`, Reads und `erase` bleiben möglich (**Verifiziert** durch `fault::v3_actor_faults::f14_enospc_on_flush_enters_read_only_degraded_while_reads_and_erase_work`).
  - ENOSPC beim WAL-Anhang (`D-176`): **Ist (mit `LsmConfig::erase_reserve_bytes > 0`, im Produkt-Binary an):** Der Writer füllt das WAL vor jeder Zustandsänderung vor; bei ENOSPC wird `RESERVE` freigegeben, der Write mit `Rejected(ReadOnlyDegraded)` abgelehnt, Löschungen laufen weiter, die Rückkehr legt `RESERVE` neu an (**Verifiziert** durch `CrashVfs`-Tests `wal_reserve`). **Ohne Reserve (Default `0`)** bleibt es bei `Poisoned` (Neustart nötig). Schreibt das Dateisystem schon beim Überschreiben belegter Blöcke ENOSPC (Copy-on-Write), bleibt es ebenfalls `Poisoned`.
- **R-11 Abnahme gegen das Produkt:** E2E-Tests (`tests/e2e --features acceptance`) gegen das Release-Binary ohne Testfeatures. Zusätzlich ist das Stromausfall-Gate (`D-183`) Pflicht für ein Release: Nach einem Abbruch an jedem beschriebenen Byte-Offset des WAL sind genau die vollständig geschriebenen Commits sichtbar. **Ist:** Orakel mit Verlustprüfung umgesetzt, Nachweisstand in `D-183`; die Vollmatrix läuft noch nicht in der Release-Pipeline (`B-42`).
- **R-12 Rot-Probe je Gate:** Jedes neue Gate wird einmal absichtlich rot geprüft.

---

## 5. Daten-, Speicher- und Löschmodell

### 5.1 Persistenz & Format (`D-66`…`D-70`, `D-174`, `D-175`, `D-196`)

- **Commit- und Sichtbarkeitsmodell (Verifiziert / Statisch geprüft):** `contextra-engine` schreibt ausschließlich über `LsmStorage::submit_commit` (kein `begin_transaction` mehr in `crates/contextra-engine/src/`). Ein Commit = ein `MFW5`-WAL-Frame mit atomarer `CommitSeq`, dichtem `ChunkSlot(u32)` je `(TenantId, CollectionId, GenerationId)`, `VisTable` (`ins_seq`/`ret_seq`) und `CSG2`-Segmenten.
- **Speicherformat (`D-175`):**
  - **Ist (Verifiziert):** `STORE_FORMAT = 8` (`crates/contextra-store/src/manifest/core.rs:28`); Altbestände werden rein lesend mit `UnsupportedStoreVersion` abgelehnt. **`STORE_FORMAT = 8` bleibt über 1.0 und 1.1 unverändert.**
  - **Formatübersicht `STORE_FORMAT = 8` (Statisch geprüft):**
    - `MFW5` (WAL v1, `wal/mfw5.rs`, `lsm/actor.rs`): 24-B-Header, Sync `0xC7F5_A5C7`, 1-MiB-Null-Vorabfüllung (`sync_data` im vorabgefüllten Bereich, `sync_all` bei Wachstum); Recovery unterscheidet `CleanEof`, `Torn` (Trunkierung; auch ein abgerissener Header im letzten Segment ohne Inhalt dahinter, `D-183`), `Ambiguous` (`WalTailPolicy`: `Fail` / `Quarantine`) und `Corrupt` (`WalCorruption`).
    - `ACT7` (`lsm/catalog_state.rs:671`): CRC-32-geprüfter Aktor-Snapshot (`actor_state-*.bin`), versiegelt als `CSB1`.
    - `CSG2` v2 (`csg2.rs`): Segmentformat für `Vector`/`Text`/`Vis` (64-B-Header, `CSGE`-Ende, AEAD-Flag, feste Vektor-Layouts); `VSEG` ist aus `contextra-store` entfernt (nur noch lokal in `contextra-vector`).
    - `CSB1` (`sealed_blob.rs`): 33-B-Header + AES-256-GCM-SIV mit HKDF-Subkey je `BlobClass` (`ActorState`, `TimeIndex`, `SstIndex`, `SstBloom`).
    - SSTable V5 (`sstable/builder.rs`): 55-B-Trailer (`SSTABLE_MAGIC_MFSX`) mit `bloom_hash_id` (`Xxh3_128` Default, `Blake3Legacy`).
    - Schlüssel & Dauerhaftigkeit: `keys.hdr` (`CKH1`, Argon2id-KEK-gewrapptes Store-DEK, `contextra-crypto`), `install.key` (32 Zufallsbytes für Context-Packer-Rahmung, `contextra-engine`), `DurabilityMode` (`Synced` Default, `Buffered`, `MemoryOnly`), `erase_reserve_bytes` (`LsmConfig`-Default `0`, CLI/MCP und Profile `Edge`/`Regulated` aktivieren die Reserve).
    - API-Suchgrenze: Vertragswert `MAX_SEARCH_K = 1_000` (`contextra-types`); interne Kandidaten-Obergrenzen in `contextra-text`/`contextra-vector` tragen `LOCAL_MAX_SEARCH_K = 10_000`.
  - **Soll / Ziel:** Ab 1.0 gilt Migrationspflicht für nachfolgende Formatversionen.
- **Mandanten & Verschlüsselung (`D-173`):** Schlüsselraum bleibt unter `t:{tenant}:…`. In 1.0 und 1.1 gibt es genau **einen** Store-DEK (`keys.hdr`); harte kryptografische Mandantentrennung erfolgt durch ein eigenes Store-Verzeichnis je Mandant.
- **Einheitlicher Lesepfad (`D-174`, `D-196`):**
  - **Ist (Statisch geprüft):** SSTables werden auf dem echten Dateisystem immer per `mmap` gelesen, `read_at` ist nur Rückfall und Testpfad. In `contextra-vector` ist `mmap` ein Opt-in-Feature (`default = []`).
  - **Soll / Ziel vor 1.0:** `pread` mit budgetiertem SIEVE-Block-Cache ist überall Standard, `mmap` nur ein Schalter (in `Regulated` und unter Windows unzulässig, `D-192`, `D-196`). Gründe: Löschen unter Windows, `SIGBUS`, ungezähltes RSS.
- **Kaltstart (`D-184`):** **Ist (Statisch geprüft):** Passt der Analyzer-Fingerabdruck, kommt der Textindex aus den Segmenten. Taint und Metadaten entstehen weiter aus einem Vollscan. Nach einem Absturz mit WAL-Rest gilt der Schnellweg nicht. **Soll / Ziel (1.0):** erst auf R1 messen, dann Scan streamen, dann Segmente auch mit WAL-Rest nutzen.

### 5.2 Löschsemantik & Garantiegrenze (`D-01`, `D-34`, `D-101`, `D-158`, `D-197`)

1. **`delete` (Retire):** Blendet ab `CommitSeq` logisch aus allen Suchwegen aus; Bytes bleiben bis `erase`/`compact` vorhanden.
2. **`erase` G1 (`gated`):** Sofortige logische Unsichtbarkeit über alle Lesewege.
3. **`erase` G3 (`purged`/`sealed`):** Physische Entfernung aus aktiven Contextra-Dateien im `data_dir` (MemTables, SSTables, WAL-Segmente, Vektor-/Text-Segmente, HNSW-Snapshot). Kann `Purged` nicht erreicht werden, wird ein Fehler (`DurabilityOutcomeUnknown` / `Degraded`) gemeldet — nie stiller Erfolg.
4. **CLI `contextra delete` & `contextra verify-erased` (Verifiziert durch `ps_loeschen` & `verify_erased`):** Physisches Löschen mit Nachweis (`--report`, ohne Klartext) und byteweisem Plattenscan (`verify-erased`, Exit `7` bei Funden, Exit `0` bei 0 Treffern).
5. **Nebenläufigkeit und Vollständigkeit (`D-197`):** **Soll / Ziel vor 1.0:** Ein gleichzeitiger Schreibvorgang auf dasselbe Dokument geht nie verloren, `Purged` umfasst alle Fassungen aller Generationen, und der Speicherbedarf hängt nicht von der Textmenge der Collection ab. **Ist (Verifiziert, bekannter Fehler `B-706`, P0):** Ein bestätigter `upsert` während `erase` desselben Dokuments geht verloren. Bis zur Behebung dürfen Schreiben und physisches Löschen desselben Dokuments nicht gleichzeitig laufen.
6. **Garantiegrenze (verbindlich für alle Produkttexte, `D-101`, `D-193`):** Die Garantie gilt ausschließlich für aktive Dateien in `data_dir`. **Nicht erfasst** sind Dateisystem-Journals, CoW-Snapshots (ZFS, btrfs, APFS, ReFS), SSD-Wear-Leveling/Flash-Reste, Swap, Core-Dumps, Prozessspeicher bis zur Freigabe, externe Backups/Checkpoints (auch Hardlink-Klone, `D-193`) und Caches externer Inferenzdienste. Unzulässige Löschversprechen werden durch das Sprachgate in `tools/checks/docs_consistency.py` (`K7`) blockiert.

---

## 6. Suche, Ingest, CLI und MCP

### 6.1 Suche, Chunker & Prompt-Injection (`D-156`, `D-157`, `D-159`, `D-177`, `D-195`)

- **Sucheinheit:** Der Chunk (mit Quelle, Abschnittspfad, Chunk-Index, optional PDF-Seite); einziger Chunker ist `contextra-ingest` (**Statisch geprüft**).
- **Volltext & Deutsch:** `contextra-text` mit deutschem Analyzer (Faltung `ß`→`ss`, Umlaute, Komposita-Zerlegung, BM25). Fachwortschätze (`legal`, `medical`) liegen ab 1.0 hinter dem optionalen Feature `domain-vocabs` (`D-195`, **Soll / Ziel**).
- **Office-Ingest:** DOCX-, PDF-, RTF-, LaTeX- und E-Mail-Extraktoren in `contextra-ingest` liegen ab 1.0 hinter dem optionalen Feature `ingest-office` (`D-195`, **Soll / Ziel**).
- **Vektoren:** Optional über `contextra-infer-http` (Feature `http-embeddings` in `contextra`, Ollama/OpenAI-kompatibel) oder vorab berechnete Vektoren; ohne Embedder läuft BM25-only degradiert weiter (**Verifiziert** durch `--no-default-features`-Build).
- **Prompt-Injection-Rahmung (`D-177` — Statisch geprüft / Soll):** Inhaltsgebundene `install.key`-Marke `hex16(BLAKE3-keyed(install_key, Blocktext))` im Kontext-Packer (`recall`) für stabiles LLM-Präfix-Caching; Treffer gelten stets als untrusted Daten; Schreib-/Lösch-Tools im MCP-Server sind standardmäßig aus.

### 6.2 Tatsächliche CLI- und MCP-Oberfläche am HEAD (Statisch geprüft)

- **CLI (`crates/contextra-cli/src/lib.rs` `Command`):** `mcp`, `ingest`, `search`, `delete`, `verify-erased`, `doctor`, `wal inspect`, `--help`, `--version`.
  - `wal repair` und `reembed` sind angemeldet, brechen aber immer mit Fehler ab und ändern nichts (`B-39`, `B-26`). Nicht vorhanden sind `eval` und `ingest-worker` (**Soll / Ziel**).
- **MCP (`crates/contextra-mcp/src/server_dispatch.rs` — 14 Tools):**
  - Lesen (Default): `contextra_search`, `contextra_recall`, `contextra_get`, `contextra_collections`, `contextra_explain`, `contextra_erase_status`, `contextra_erase_dry_run`.
  - Schreiben (`--allow-write`): `contextra_insert`, `contextra_upsert`, `contextra_delete`, `contextra_create_collection`, `contextra_drop_collection`, `contextra_compact`.
  - Löschen (`--allow-erase` + `confirm: true`): `contextra_erase`.
- **Rust-Fassade (`crates/contextra/src/lib.rs`):** `builder`, `open`, `tenant`, `provider`, `create_collection`, `collection`, `collections`, `ingest_path`, `search_text`, `recall`, `compact`, `delete_source`, `purge`, `doctor`, `healthy`, `close` sowie die freien Funktionen `verify_erased` und `wal_inspect`. Die Oberfläche ist in `crates/contextra/tests/api_surface.rs` auf höchstens 20 Methoden auf `Contextra` begrenzt (`I-FAS-2`); die 1.1-Beobachtungs-API wird daher über `ObservationHandle<'_>` (`Contextra::observations()`, `D-199`) gebündelt.

---

## 7. Plattformen, Ressourcenziele und Verifikation (`D-179`, `D-195`)

- **Plattform-Tiers (`D-195`):**
  - **Tier 1 (Pflicht-Gate für 1.0 und 1.1):** Linux `x86_64` und Linux `aarch64` (Server und Robotik-Edge-Hardware).
  - **Tier 2 (Best-Effort in 1.0/1.1, Pflicht-Gate erst bei erstem Windows-Piloten oder 1.2):** Windows `x86_64` und macOS `aarch64`. **Ungeprüft:** Windows- und macOS-CI-Runner laufen aktuell mit `continue-on-error` (`.github/workflows/ci.yml`).
- **Mess-Regel (`D-195`):** Alle R1-Baseline-Werte (`r1-measure`) müssen **vor Beginn der 1.1-Implementierung** real gemessen und protokolliert werden.
- **Ressourcen- und Latenzzielwerte auf Referenzhost R1 (4C/8T, 8–9,6 GiB RAM, ext4 — alles Soll / Ziel, Ungeprüft auf R1):**
  - RSS bei 100.000 Chunks × 384 d: Pflicht ≤ 1 GiB, Ziel ≤ 512 MiB.
  - Kaltstart bis erste Suche (100k Chunks): Pflicht ≤ 5 s, Ziel ≤ 2 s.
  - BM25-Suche (100k Chunks): p50 ≤ 10 ms, p95 ≤ 30 ms.
  - Median-Nutzlast Top-1-Treffer < 2 KB.
- **Qualitäts- und Durability-Gates (Soll / Ziel, `D-153`, `D-179`):** Retrieval-Recall ≥ 0,95 auf realer deutscher Prüf-Fixture (≥ 50 Fragen, Komposita/Umlaute); ≤ 1 `fsync` je Commit-Stapel im Gruppen-Commit.
- **CI-Gates (`.github/workflows/ci.yml`):** `fmt`, `clippy --all-targets`, Zero-Panic-`clippy --lib --bins`, `cargo test --workspace --locked`, `contextra-store --features fault-injection`, `contextra-arch-tests`, `cargo deny check`, `tools/checks/erasure_gates.py`, `tools/checks/check_no_global_faults.py`, `tools/checks/check_git_hygiene.sh`, `tools/checks/bench_inventory_gate.py`, `tools/checks/docs_consistency.py`, `tools/checks/check_release_without_fault_code.sh`, `contextra-simd --features simd-avx512`, `tests/e2e --features acceptance`.

---

## 8. Robotik und Physical AI (`D-180`, `D-195`, `D-199`)

Alle Regeln dieses Abschnitts sind **Soll / Ziel** für **1.1** (Robotik-Profil), sofern nicht ausdrücklich als 1.0 markiert. Schon für 1.0 gelten §8.6, das gesperrte Präfix `_ctx.` (§8.4) und `#[non_exhaustive]` an den öffentlichen Antworttypen. Zahlen mit dem Zusatz „Startwert“ werden durch Messung auf R1/R2 ersetzt.

### 8.1 Sicherheitsgrenze und Latenzklassen

Contextra liefert Daten und entscheidet nichts. Ein Gedächtnisinhalt darf nie ungeprüft eine Bewegung auslösen. Die Steuerung muss ohne Contextra sicher weiterlaufen. Empfohlen ist ein eigener Prozess ohne gemeinsame Locks mit der Steuerung.

| Klasse | Zweck | Budget (Startwert) | Contextra |
| --- | --- | --- | --- |
| **L0** Reflex | Sicherheitsstopp, Regelkreis | ≤ 1 ms | **nie** |
| **L1** Schnellabruf | „Wo liegt X?“ | ≤ 20 ms | nur Textsuche, ohne Embedder, eigener Permit |
| **L2** Planung | Dialog, Ursachenanalyse | ≤ 500 ms | volle Hybridsuche |
| **L3** Hintergrund | Merge, Compaction, Vektor-Backfill | unterbrechbar | gedrosselt (`max_io_bytes_per_second`) |

Die Fristen sind weich. Ein Standard-Linux gibt keine harte Echtzeitgarantie, und Contextra sagt keine zu.

### 8.2 Lesen mit Frist (`D-186`, `D-198`)

- `search_within` und `recall_within` nehmen eine Frist auf der monotonen Uhr (`SearchBudget` in `contextra-types`, Ring 0, ohne `tokio`, `deadline_ns` per `saturating_add`, `signal_deadline_ns` mit 80/20-Aufteilung für Signalsuche vs. Fusion/Hydration).
- Der Timer-Port `DeadlineTimer` liegt in `contextra-ports`; `TokioDeadlineTimer` rechnet über `deadline_ns.saturating_sub(clock.monotonic_nanos())`, `ManualTimer` in `contextra-testkit` weckt über `ManualClock::advance`.
- `SearchLimiter` trennt L1- und L2-Permits, damit langsame L2-Abfragen keine L1-Textabfragen aushungern. Das Warten auf ein Permit zählt in die Frist.
- Antworten tragen `deadline_hit`, `underfilled` (`hits.len() < k` wegen Fristabbruch) und `degraded_signals: BTreeSet<DegradedSignal>` (`AdmissionQueue`, `Scope`, `Text`, `Vector`, `Embedder`, `Hydration`) mit `degraded == (deadline_hit || !degraded_signals.is_empty())`. Ein leeres Ergebnis mit `deadline_hit = true` heißt **unbekannt**, nicht „nicht vorhanden“.
- Rechte-, Taint-, Erasure-Gate- und Sichtbarkeitsprüfung entfallen nie aus Zeitgründen.
- Die Frist gilt ab Aufruf, auch für Sichtbarkeit und jeden Filterknoten in der Vorphase. Läuft sie dort ab, ist `seq = CommitSeq(0)`, `hits = vec![]`, `deadline_hit = true` und `DegradedSignal::Scope`. Mit halb gebautem Filter wird nie gesucht.
- `contextra-text` und `contextra-vector` prüfen alle 256 Kandidaten über `should_stop: &dyn Fn() -> bool`. Nach Fristablauf (+ 2 ms Toleranz) setzt die Fassade `cancel()` und bricht die Suche kooperativ ab; der Blocking-Task behält sein Permit bis zum echten Ende (`D-198`).

**Ist (Statisch geprüft):** `search_text` und `recall` haben keine Frist, Antworten nur `degraded`. Sichtbarkeit und Filter laufen auf dem Tokio-Executor und blockieren ihn (**Verifiziert**, `D-198`, `B-704`).

### 8.3 Schreiben ohne Blockieren (`D-187`, `D-199`)

- `Contextra::observations().try_observe(...)` (`ObservationHandle<'_>`, `D-199`) wartet nicht und macht keine I/O. Vier Prioritäten (`P0Safety`, `P1TaskOutcome`, `P2Observation`, `P3Telemetry`) haben getrennte, feste Kapazitäten nach Anzahl und Bytes, die beim Öffnen am `LsmStorage::budget_ledger()` (zusammen höchstens 8 MiB, Startwert) vorab reserviert werden.
- `try_observe` prüft `LifecycleState`, Store-Health und Payload-Grenzen vor dem Queue-Mutex; `parking_lot::Mutex` wird **nie** über `.await` oder `submit_commit` gehalten (`R-5`).
- `Accepted(ObserveTicket)` heißt **im RAM angenommen, nicht dauerhaft**. Dauerhaft ist erst `ObserveOutcome::Durable(CommitSeq)`. Ticket-Drop bricht den Commit nicht ab.
- Der Leerungs-Task ruft nie einen Embedder auf. Ohne mitgelieferten Vektor ist eine Beobachtung zuerst nur über Text auffindbar.
- `DocKey`-Ableitung: optional `observation_id`, sonst opakes `obs:{hex32(blake3(source_id ‖ clock_id ‖ mono_ns_le ‖ local_seq_le))}`.
- Jede Ablehnung (`ObserveRejectReason`: `QueueFull`, `PayloadTooLarge`, `InvalidInput`, `StoreDegraded`, `StorePoisoned`, `ShuttingDown`, `Disabled`) geht an den Aufrufer und wird in `MetricsSink` gezählt — ohne neue `ContextraError`-Varianten (`R-6`).

### 8.4 Herkunft, Zeit, Schutz und Quellen-Löschung (`D-188`, `D-189`, `D-197`)

- Eine `Observation` ohne Herkunft (`Origin`: `SourceKind`, `source_id`, `clock_id`, `ClockKind`, `mono_ns`, `wall_ms`, `Trust`, `confidence`) lässt sich nicht erzeugen (kein `Default`).
- Gespeichert wird im reservierten Metadaten-Präfix `_ctx.`, `STORE_FORMAT` bleibt 8. Generische Schreibwege lehnen `_ctx.` mit `InvalidInput` ab. `_ctx.mono_ns` und `_ctx.wall_ms` werden als `MetadataScalar::Int(i64)` (`mono_ns >= 0` geprüft) abgelegt; `_ctx.record_kind` unterscheidet `observation`, `clock_offset` und `attestation`.
- Reihenfolge: `mono_ns` innerhalb einer `clock_id` (`BootClock` in `contextra-sys` unter Linux via `CLOCK_BOOTTIME` + `boot_id`, sonst Prozessuhr `ClockKind::Process`), sonst `CommitSeq`. Die Wanduhr ordnet nie.
- **`TimeIndex` im RAM:** Je `clock_id` parallele Arrays (`TimeSeries { ts: Vec<i64>, slots: Vec<u32> }`, 24 Byte je Beobachtung) plus `BTreeSet`-Tail; **Pflicht-Hook `TimeIndex::remap(&moved)` in `rekey_view`** bei Verdichtung. `TimeWindow` (`MonoRange`, `RecentMono`, `WallRange`) filtert exakt auf Ganzzahlen **vor** Score und Top-k, auch ohne Weltzeit.
- **Deadlock-freies Löschen nach Quelle (`erase_source`):** Warteschlange leeren, `erased_through: CommitSeq` festhalten, in begrenzten Stapeln (Startwert 64) die deduplizierten `DocLocks`-Streifen **streng aufsteigend `0..256`** sperren, alle Generationen nach `D-197` erfassen, einen Löschlauf ausführen und `mark_source_purged` setzen.
- `Perceived` wird nie automatisch zu `Verified`.
- Werte mit hoher Vielfalt wie Zeitstempel kommen nicht in den Metadatenindex; ab 10.000 verschiedenen Werten je Feld folgen Warnung und Metrik ohne Schreibverlust.
- `RetentionPin` schützt vor automatischer Entfernung, nie vor einer ausdrücklichen Löschung (Obergrenze je Collection: Startwert 10.000).

### 8.5 C-ABI (`D-190`)

`contextra-ffi` (Ring 4) bietet undurchsichtige Handles, feste `int32_t`-Statuscodes (1:1 aus `ErrorClass`), Eingabestrukturen mit `struct_size` (`CtxOpenOptions`) und eine ABI-Version (`ctx_abi_version`). Umfang: `ctx_open`, `ctx_create_collection`, `ctx_try_observe`, `ctx_flush`, `ctx_search`, `ctx_recall`, `ctx_result_free`, `ctx_erase_source`, `ctx_health`, `ctx_prepare_shutdown`, `ctx_close` (liefert `CTX_ERR_BUSY` bei aktiven Aufrufen), `ctx_abi_version`, `ctx_last_error` (thread-lokal). Jeder wartende Aufruf hat eine Frist. Kein Panic verlässt die Grenze, ausgeliefert wird Profil `release` (`panic = "unwind"`).

### 8.6 Schlüssel, Diebstahl und Löschung (`D-191`, `D-193`)

- `KeyProvider` (`secret(&self, ctx: &KeyResolveContext<'_>) -> Result<SecretString, ContextraError>` in `contextra-crypto`) erlaubt den Start ohne Eingabe. Lieferumfang: `PassphraseProvider`, `CredentialFileProvider` und `CallbackKeyProvider`. Die Hardware-Bindung übernimmt das Betriebssystem, etwa ein TPM2-gebundenes `systemd-creds`-Credential. Das Format von `keys.hdr` bleibt gleich.
- `CredentialFileProvider` prüft fail-closed und TOCTOU-fest auf dem offenen `File`-Deskriptor: reguläre Datei, keine Fremdrechte (`mode & 0o077 == 0`), nicht im `data_dir`, Lesen auf 4 KiB begrenzt, mindestens 32 Zufallsbytes, `SameDevicePolicy` (`Allow`, `Edge`: `Warn`, `Regulated`: `Reject`). Unter Windows liefert `CredentialFileProvider` `CapabilityUnsupported`.
- Geheimniswechsel an der Fassade über `Contextra::change_passphrase(&old, &new)` (`KeyManager::change_passphrase`).
- Notfallzugang ist das offline gesicherte Geheimnis selbst über `PassphraseProvider`, nicht ein zweiter Umschlag.
- Der Schlüssel liegt nie im `data_dir` oder in Logs. Es gibt keinen stillen Rückfall auf unverschlüsselt.
- Die Garantiegrenze aus §5.2 gilt unverändert. 1.0 und 1.1 liefern keine Checkpoint-Funktion.

### 8.7 Einsatzprofile, Lebenszyklus und Betrieb (`D-192`, `D-199`)

- `DeploymentProfile` (`Standard`, `Edge`, `Regulated`) in `contextra-types`. `Standard` ändert nichts am bisherigen Verhalten. `Edge` schaltet 128-MiB-Platzreserve, Beobachtungspfad, `CompactionConfig::max_io_bytes_per_second` (Startwert 32 MiB/s) und Suchthreads (höchstens 2) ein. `Regulated` erzwingt zusätzlich Verschlüsselung (`KeyProvider`), `DurabilityMode::Synced`, `SameDevicePolicy::Reject` und verbietet `use_mmap`.
- `ContextraBuilder` prüft explizite Überschreibungen in `build()` gegen die harte Profil-Matrix; ungültige Kombinationen verhindern den Start fail-closed.
- `LifecycleState` (`Running -> Draining -> Closed`, `D-199`): `prepare_shutdown(budget)` schaltet atomar auf `Draining`, lehnt neue `try_observe` ab, stoppt Hintergrund-Compaction/HNSW-Builds kooperativ, leert die Warteschlange nach Priorität `P0 -> P1 -> P2 -> P3` und liefert `ShutdownReport`. `close()` schließt offene Tickets mit `Failed(Closed)` ab und beendet den Drain-Task vor `Engine::close()`. Ohne `prepare_shutdown` bleibt der Store durch WAL-Recovery konsistent, nur angenommene RAM-Beobachtungen fehlen.

### 8.8 Zweistufige Freigabekriterien (`D-195`)

#### Gate A — Freigabe Release 1.0 (Verified Core & Edge-Ready Storage)

| Kriterium | Pflichtwert | Entscheidung | Backlog |
| --- | --- | --- | --- |
| R1-Baseline-Messung (`r1-measure`) | Vollständig protokolliert (RSS, Kaltstart, Latenz, Recall) | `D-195` | `B-43` |
| Stromausfall-Gate, Vollmatrix mit Verlustprüfung | 0 verlorene, 0 halbe Commits | `D-183` | `B-42`, `B-52` |
| Soak mit 100.000 Dokumenten, Öffnen und `doctor` | 10 von 10 ohne Befund | `D-182` | `B-40` |
| Kaltstart bei 100.000 Chunks, auch mit WAL-Rest | ≤ 5 s (Ziel ≤ 2 s), RSS ≤ 1 GiB (Ziel ≤ 512 MiB) | `D-184` | `B-43` |
| Einheitlicher `pread`-Lesepfad ohne `mmap`-Default | Keine `mmap`-Abbildung mit Vorgabe auf Linux `x86_64`/`aarch64` | `D-196` | `B-501` |
| Determinismus-Gate inkl. `contextra-graph` | Lint einmal rot geprüft, bytegleiche Ergebnisse | `D-185` | `B-44` |
| Nebenläufiges `upsert`/`erase` & vollständige Generationen | 100 Runden ohne Verlust, 0 Textreste nach Compaction | `D-197` | `B-706`, `B-703` |
| Suche blockiert Tokio-Executor nicht | Executor-Timer läuft unter gesperrter Sicht weiter | `D-198` | `B-704` |
| Neustart ohne Eingabe, Schlüssel nicht im `data_dir`/Logs | Alle Rot-Proben grün | `D-191` | `B-49` |

#### Gate B — Freigabe Release 1.1 (Physical-AI-Profil & C-ABI)

| Kriterium | Pflichtwert | Entscheidung | Backlog |
| --- | --- | --- | --- |
| Überschreitung der Suchfrist unter Last (L1 & L2), p99 | ≤ 5 ms, Task-Auslauf ≤ 10 ms, kein L1-Rückstau | `D-186` | `B-45` |
| `try_observe` bei blockiertem `fsync`, p99,9 | ≤ 100 µs, Loom-Modell ohne verlorenes Ticket, `BudgetLedger` | `D-187` | `B-46` |
| Geordnetes Herunterfahren (`prepare_shutdown` / `close`) | Priorisierte Leerung im Budget, 0 hängende Tickets | `D-199` | `B-46` |
| Reihenfolge bei Uhrsprung ±10 Jahre & `TimeIndex` | Reihenfolge unverändert, ≤ 24 B/Eintrag, `remap` bei Cutover | `D-188` | `B-47` |
| Atomare Quellen-Löschung (`erase_source`) | 0 Byte-Reste, 0 Race-Lecks unter parallelem Ingest | `D-188`, `D-197` | `B-47d`, `B-47e` |
| Voller Datenträger im Profil `Edge` & `Regulated` | Lesen, Löschen, Rückkehr auf echtem Dateisystem | `D-192` | `B-50` |
| C-Beispiel (`contextra-ffi`) unter ASan/LSan | ohne Befund, 0 Panics über FFI-Grenze, ABI-Gate | `D-190` | `B-48` |

Referenz ist zunächst R1 (Linux `x86_64`). Ein ARM-Zielgerät (R2, Linux `aarch64`) wird mit dem ersten Pilotpartner festgelegt; bis dahin sind Hardware-Aussagen zu R2 **Ungeprüft**.
