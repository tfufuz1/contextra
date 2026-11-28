---
title: "Status: Vector"
kind: status
status: informativ
---

# Status Vector

Normtext: [invariants.md](../spec/vector/invariants.md).

### 7.1 Befundstatus am HEAD

| ID | Befund | Beleg | WP |
| --- | --- | --- | --- |
| FND-VEC-01 | Feature-Modell vs. Klasse A | `default=["std","ports-compat"]`; Feature `simd` fehlt; leere Features `inspect`, `graph` | V1 |
| FND-VEC-02 | Mehrere Atomic-Write-Pfade, ignorierte Fehler | `persistence/atomic.rs`: `if let Ok(dir)`, `let _ = dir.sync_all()`; kein `AtomicFileWriter` | V2 |
| FND-VEC-03 | Dateiformat ohne Integrität | keine `header_crc`/`blake3_full` | V3 |
| FND-VEC-04 | mmap-Lebenszyklus, öffentliche Felder | `persistence/mmap.rs` `pub mmap/header/path` | V4 |
| FND-VEC-05 | Lock-Hierarchie nur Kommentar | kein `Ordered<..>` | V5 |
| FND-VEC-06 | Panic-Safety des Index-Zustands | kein `MutationGuard` | V6 |
| FND-VEC-07 | Stringly-typed Fehler | kein `enum VecError` | V6 |
| FND-VEC-08 | Persistierte Snapshots enthalten erased Vektoren | Lücke dokumentiert | V7 |
| FND-VEC-09 | Testnamen, Dubletten, keine Crash-Tests für HNSW | `campaign_j*` u. a. | V8 |
| FND-VEC-10 | Doku-Drift | README `simd`, `#[allow(deprecated)]` | V1 |


Der Crate hat eine gute Basis: `forbid(unsafe_code)`, deny-Lints für `unwrap`/`indexing`, durchgängig checked arithmetic im mmap-Reader und viele Tests. Die Schwächen liegen in Architektur und Durability, nicht im Algorithmus:

| ID | Schwere | Befund |
| --- | --- | --- |
| FND-VEC-01 | Hoch | Feature-Modell widerspricht der Klasse-A-Behauptung (optionale Deps werden ungegatet genutzt) |
| FND-VEC-02 | Hoch | Vier divergente Atomic-Write-Implementierungen, davon eine mit stillschweigend ignorierten Fehlern |
| FND-VEC-03 | Hoch | HNSW-Datei ohne Integritätsprüfsumme, Formatvarianten werden über Längen-Heuristik erkannt |
| FND-VEC-04 | Mittel-Hoch | mmap-Lebenszyklus: SIGBUS-Risiko, öffentliche Felder, Schein-`async` |
| FND-VEC-05 | Hoch | Concurrency: Save hält den Schreib-Mutex während I/O, Lock-Hierarchie nur als Kommentar, Tests maskieren `await_holding_lock` |
| FND-VEC-06 | Mittel | Panic-Safety des Index-Zustands unter `panic = "unwind"` nicht strukturell abgesichert |
| FND-VEC-07 | Mittel | Stringly-typed Fehler (`ContextraError::Storage(String)`) |
| FND-VEC-08 | Mittel | Persistierte Snapshots widersprechen dem Erasure-Versprechen (Blind Spot) |
| FND-VEC-09 | Mittel | Testlandschaft: Prozess-Artefakt-Namen, Dubletten, keine Crash-Konsistenz-Tests für HNSW |
| FND-VEC-10 | Niedrig | Doku/Kommentare veraltet und teils falsch |


#### FND-VEC-01 Feature- und Abhängigkeitsmodell \[belegt\]

- `Cargo.toml` deklariert `contextra-types`, `-ports`, `-mvcc`, `-sys` als `optional = true` hinter `ports-compat`. Der Code nutzt `contextra_types`/`contextra_sys` aber in rund 40 Dateien ohne Gate (z. B. `persistence/mmap.rs`, `error.rs`, `hnsw/types.rs`); nur 3 Stellen sind mit `cfg(feature = "ports-compat")` versehen. \[zu verifizieren per Build:\] Das README-Beispiel `default-features = false, features = ["std"]` kompiliert damit voraussichtlich nicht. Die Aussage „vollständig entkoppelter autarker Baustein, keine internen Pflichtabhängigkeiten“ ist so nicht haltbar.
- Leere Features ohne Wirkung: `serde`, `tracing`, `inspect`, `mmap`, `graph`. `memmap2`, `serde`, `ahash` sind dagegen unbedingte Dependencies.
- README nennt ein Feature `simd`, das nicht existiert. `lib.rs` behauptet Runtime-Dispatch AVX-512 > AVX2 > Skalar, obwohl `contextra-simd` keine Dependency ist und `forbid(unsafe_code)` gilt.
- `lib.rs` behauptet „HNSW-Graphen liegen exklusiv im RAM“, während `persistence/` und `diskann/` Dateien schreiben und mappen.

#### FND-VEC-02 Vier Atomic-Write-Pfade \[belegt\]

Stellen: `persistence/atomic.rs::write_atomic`, `hnsw/types.rs::save_internal` (ca. Z. 930–950), `diskann/build.rs` (ca. Z. 722–727), `diskann/persistence.rs` (ca. Z. 77–84). Zusätzlich existiert `contextra-durable-fs` im Workspace, wird aber nicht genutzt.

Abweichungen:

- `write_atomic`: `let _ = dir.sync_all()` und `if let Ok(dir) = File::open(parent)` verschlucken Fehler. Das verletzt das eigene Prinzip INV-FSYNC-1 („fail-closed“).
- `save_internal`: Open-Fehler des Elternverzeichnisses wird per `if let Ok` verschluckt, ein Rename-Fehler lässt die Temp-Datei liegen.
- Temp-Name `.{file}.{pid}.tmp` ist nur prozess-, nicht threadeindeutig. Zwei parallele Writer im selben Prozess auf dasselbe Ziel überschreiben sich gegenseitig die Temp-Datei.
- Nach einem fehlgeschlagenen `fsync` gibt es kein Poisoning. Retry nach `fsync`-Fehler ist unsicher (Linux kann Dirty-Pages verwerfen und beim zweiten `fsync` Erfolg melden).
- Keine Aufräumroutine für verwaiste `.tmp`-Dateien nach Crash.

#### FND-VEC-03 Dateiformat ohne Integrität \[belegt/zu verifizieren\]

- Prüfsummen (blake3, keyed) gibt es nur im DiskANN-Pfad (`diskann/integrity.rs`). Für das HNSW-Format sind im Grep von `persistence/` und `hnsw/types.rs` keine CRC/Hash-Treffer vorhanden. Ein Bitflip im Vektorbereich wird von `MmapIndex::open` nicht bemerkt, geprüft werden nur Größen und Record 0.
- `MmapIndex::open` rät die Headergröße (`HnswHeader::SIZE`, sonst 76, sonst 64) und `try_from_bytes` entscheidet über optionale Felder per `bytes.len() >= SIZE`. Das ist implizite Versionierung über Längen und bricht bei jeder Erweiterung.
- Die DocId-Breite (64/128 Bit) ist ein Compile-Time-Feature und steht nicht im Header. Ein Mismatch wird nur indirekt über Record-0-`vector_offset` erkannt.
- Es gibt keinen Commit-Marker/Trailer: eine abgeschnittene Datei mit intaktem Header ist nur über Offsetprüfungen erkennbar.

#### FND-VEC-04 mmap-Lebenszyklus \[belegt\]

- Truncation der Datei durch Dritte während des Mappings führt zu SIGBUS (Prozessabbruch, unabhängig von `panic = unwind`). Der Kommentar „mmap-Reads überleben POSIX file replace“ gilt für Rename, nicht für In-Place-Truncate.
- `MmapIndex` hat `pub`-Felder (`mmap`, `header`, `path`) und bricht die Kapselung.
- `open_async` ist synchron (blockiert den Executor) und trägt nur den Namen.
- `get_connections` läuft pro Aufruf O(Layer) über das Längenpräfix und allokiert pro Hop einen `Vec<u32>`. Nachbar-IDs werden nicht gegen `node_count` validiert.

#### FND-VEC-05 Concurrency \[belegt/zu verifizieren\]

- `save_sync` hält `write_mutex` über den gesamten Schreibvorgang inklusive `sync_all` und Rename. Alle Writer stehen währenddessen still.
- Es gibt mindestens acht RwLocks im Cold-State (`quantizer`, `sq8_bias`, `mmap_index`, `seq_log`, `deleted_nodes`, `erased_docs`, `clock`, `metrics_sink`) plus `nodes`, `doc_to_node`. Die Hierarchie (`write_mutex -> entry_point -> nodes/doc_to_node/deleted_nodes`) steht nur in Kommentaren (`hnsw/mod.rs`, `deletion.rs`). Das Verhältnis von `rebuild_mutex` zu `write_mutex` (`:642`, `:861`) ist dort nicht dokumentiert. \[zu verifizieren\]
- `hnsw/tests.rs` und `persistence/tests.rs` erlauben `clippy::await_holding_lock`; der Lint wird in Tests also bewusst abgeschaltet.
- Search hält `nodes.read()` plus `deleted_nodes.read()` plus `mmap_index.read()` während der Traversierung (`vector_index_impl.rs` Z. 88–90, 148–153). Lange Suchen blockieren Writer; mit parking\_lot-Fairness entstehen Latenzspitzen. \[zu verifizieren per Benchmark\]
- Loom deckt nur den Quantizer ab (`loom_quantizer_*`), nicht Insert/Search/Rebuild/Save.

#### FND-VEC-06 Panic-Safety des Zustands \[zu verifizieren\]

Das Release-Profil nutzt `panic = "unwind"`, parking\_lot vergiftet Locks nicht. Ein Panic (z. B. OOM-nahe Allokation, Bug in einem Dependency) mitten in einer mehrstufigen Graphmutation hinterlässt halb verlinkte Nachbarn ohne Marker. Es gibt `tests/poisoning.rs`; ob es diesen Fall strukturell abdeckt, ist zu prüfen.

#### FND-VEC-07 Fehlermodell \[belegt\]

Die Persistenz meldet überwiegend `ContextraError::Storage(String)`. Aufrufer können Korruption, I/O, Formatversion und Konfigurationsfehler nicht typisiert unterscheiden (nötig für die Fallback-Entscheidung „neu aufbauen vs. abbrechen“).

#### FND-VEC-08 Erasure vs. Persistenz (Blind Spot)

RAM-Zeroize ist implementiert (INV-VEC-ZEROIZE-1). Ein bereits geschriebener Snapshot enthält gelöschte Vektoren aber bis zum nächsten Save weiter, und die alte Generation wird nach dem Rename nur entlinkt. Page-Cache und SSD-Remanenz sind nicht adressiert.

#### FND-VEC-09 Tests \[belegt/zu verifizieren\]

- Prozess-Artefakt-Namen: `campaign_j23_vector_index.rs`, `campaign_j24_test.rs`, `campaign_j41_vector.rs`, `k02_snapshot_rebuild_determinism.rs`.
- Wahrscheinliche Dubletten: `rabitq_recall_calibration.rs` / `rabitq_recall_calibration_test.rs`, `distance_determinism.rs` / `distance_determinism_test.rs`, `nan_validation_policy.rs` / `nan_validation_test.rs`, `loom_quantizer_test.rs` / `loom_quantizer_race_test.rs`, `hnsw_rebuild_connectivity_test.rs` / `connectivity_regression.rs`.
- Crash-Fault-Injection existiert nur für DiskANN (`diskann_fault_injection_test.rs`), nicht für den HNSW-Save-Pfad.

#### FND-VEC-10 Dokumentation

`lib.rs`-Kommentare (siehe FND-VEC-01), `#[cfg_attr(test, allow(...))]` auf einem `pub use` in `lib.rs` ist wirkungslos, der Header-Kommentar „SIMD-Dispatch“ ist veraltet, `#[allow(deprecated)]` auf mehreren Re-Exports (`hnsw_scanner`, `hnsw_purger`, …) ohne Entfernungsplan. Einige `#[allow(clippy::unwrap_used, …)]` stehen auf Items außerhalb klar erkennbarer Test-Module \[zu verifizieren, ob `#[cfg(test)]`\].
