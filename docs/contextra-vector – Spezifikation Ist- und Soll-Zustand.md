# contextra-vector – Spezifikation Ist- und Soll-Zustand

*Principal-Rust-Engineer-Review, Stand 29.11.2026. Repo `tfufuz1/contextra` (Ausgangs-HEAD `137898c00`; Verifikation mit den Änderungen dieses Arbeitspakets), Crate `crates/contextra-vector`. Ersetzt als Ist-Stand das Dokument `docs/contextra-vector – Implementierungsspezifikation.md` (27.11.2026), das hinter dem Code zurückliegt.*

## 0. Methodik und Beleg-Stufen

Durchgeführt: Klon, Rust 1.89 (conda-forge), Builds, Code-Audit (Greps und Lesen von `durable.rs`, `persistence/*`, `hnsw/types.rs`, `vector_index_impl.rs`, `deletion.rs`, `compat/erasure.rs`, `diskann/{build,persistence}.rs`), drei Probe-Tests (temporär, wieder entfernt; Quelltext siehe Anhang A).

Jeder Befund trägt eine Stufe:

- **\[B\]** Build oder Test ausgeführt, Ergebnis reproduzierbar.
- **\[E\]** Experiment (Probe-Test) ausgeführt.
- **\[C\]** Code gelesen, Zeile genannt, nicht ausgeführt.
- **\[N\]** nicht geprüft.

**Nicht geprüft \[N\]:** Loom/Miri/Fuzz, Contention-Benchmarks, Windows, `cargo mutants`, vollständige Integrationstest-Suite (siehe 1.3), Algorithmik (Insert/Search-Heuristik, ACORN, RaBitQ).

## 1. Ist-Zustand

### 1.1 Architektur

- Ring 0, Klasse A (autark). Kern: `hnsw/` (RAM-Graph plus optionale mmap-Basis), `persistence/` (Format v1–v3, `durable.rs`, `mmap.rs`), `diskann/` (experimental), `quantize*` (SQ8, RaBitQ experimental), `compat/` (Adapter auf `contextra-ports/-types`, Feature `ports-compat`).
- Lints: `forbid(unsafe_code)` im Crate, Zero-Panic-Lints (`unwrap/expect/panic/indexing_slicing`) deny; `allow(unwrap…)` in `src/` steht ausschließlich unter `cfg(test)` \[C\].
- Zwei `DocId`-Typen: `contextra_vector::types::DocId` und `contextra_types::DocId`, verbunden über `compat/ids.rs` \[B\].
- Hot/Cold-Zustand: `HnswHotCore` (`nodes`, `doc_to_node`, `write_mutex`, `rebuild_mutex`, Atomics, `needs_repair`) und `HnswColdCore` (`quantizer`, `sq8_bias`, `mmap_index`, `durability`, `save_mutex`, `seq_log`, `deleted_nodes`, `erased_docs`, `clock`, `metrics_sink`).
- Insert ist zweiphasig (`compute_insert*` → `apply_insert`) unter `write_mutex`, Transaktionen werden über `tx_buffer` gestaged \[C\].

### 1.2 Seit der Altspezifikation erledigt

| Bereich | Stand |
| --- | --- |
| Autarkie (WP-1) | `cargo check --no-default-features --features std` baut grün, 12 Dead-Code-Warnungen \[B\]. README-Hinweis „noch nicht grün“ ist veraltet. |
| Durable-Write (WP-2) | `persistence/durable.rs`: `FsOps`-Naht, `AtomicFileWriter` (`create_new`, eindeutiger Temp-Name pid/seq/rand), Fehler pro Schritt (`DurableStep`), `DurabilityState` mit Poisoning, `sweep_stale_tmp`, Windows-Dir-Sync als dokumentiertes No-op \[C\]. HNSW-`save` nutzt es. |
| Format v3 (Teil von WP-3) | Trailer 48 B (`commit_magic`, `file_len`, `blake3_full`); `MmapIndex::open` prüft ihn bei v3 \[C\]. Ein-Byte-Truncation und Vektor-Bitflip bei intaktem v3 werden erkannt \[E\]. |
| Save ohne Writer-Stall (WP-5.2) | `save_sync`: `save_mutex` (L1), `write_mutex` nur für die In-Memory-Serialisierung \[C\]. |
| `MmapIndex` | Felder privat, `open_async` deprecated \[C\]. |
| Typisiertes Fehlermodell (Teil WP-6) | `VectorError::{Corrupt{section,offset,kind}, Format(..), Io(String), …}` existiert, `Io` bleibt aber String-basiert \[C\]. |

### 1.3 Verifizierte Test-/Build-Lage

| Prüfung | Ergebnis |
| --- | --- |
| `cargo check --no-default-features --features std` | grün \[B\] |
| `cargo test -p contextra-vector --lib` (Default-Features) | 71 bestanden, 0 fehlgeschlagen \[B\] |
| `cargo check -p contextra-vector --all-features --locked` | grün \[B\] |
| `cargo test -p contextra-vector --all-features --locked --no-run` | alle Testtargets kompilieren \[B\] |
| `cargo test -p contextra-vector --all-features --locked` | Laufzeitsuite noch nicht grün: 114/115 Lib-Tests bestanden; `test_hnsw_rebuild_exponential_backoff_and_alarm` scheiterte mit „rapid rebuild must fail due to backoff“ \[B\]. |
| Isolierte Wiederholung von `test_hnsw_rebuild_exponential_backoff_and_alarm` | gleicher Fehler \[B\]; die Integrationstest-Suite wurde dadurch im Gesamtlauf nicht gestartet |
| `cargo test -p contextra-vector --all-features --test docid_128_hnsw` | 2 bestanden \[B\] |
| `cargo test -p contextra-vector --all-features --test diskann_docid128_tombstones` | 1 bestanden \[B\] |
| `cargo test -p contextra-types --locked` | 120 Unit- und 77 Integrationstests bestanden \[B\] |
| `cargo test -p contextra-types --features docid-128 --locked` | 119 Unit- und 77 Integrationstests bestanden \[B\] |
| `cargo check --workspace --locked` | grün \[B\] |

Die Compilefehler unter `docid-128` und in den betroffenen Testtargets sind behoben. Der All-Features-Lauf ist als Laufzeit-Gate noch offen; die vollständige Integrationstest-Suite hat wegen des Lib-Testfehlers noch nicht gelaufen.

## 2. Befunde

Schwere: **P0** = Datenverlust, falsche Zusicherung oder Integritätslücke; **P1** = Robustheit/Durability; **P2** = Wartbarkeit/Performance; **P3** = Hygiene.

### BF-1 (P0) Save nach `load_mmap` verliert die mmap-Knoten \[E\]

**Experiment:** 50 Dokumente speichern, per `load_mmap` laden, 10 einfügen, `save`, neu laden: Suche findet 1 statt 60 Dokumente. **Ursache \[C\]:** `serialize_snapshot` (`hnsw/types.rs`, ab Z. 858) schreibt `node_count = alive_ram_indices.len()`. Die mmap-Basisknoten werden weder als Knoten noch als Vektoren geschrieben. Nachbarlisten behalten aber IDs `< mmap_count` bei (Remap-Zweig `if conn < mmap_count`). Der Eintrittspunkt kann auf einen mmap-Knoten zeigen. Die Datei referenziert damit Knoten, die nicht existieren. **Folge:** stiller Datenverlust bei jedem Save eines Index, der aus Datei geladen und danach geändert wurde.

### BF-2 (P0) Erasure greift bei mmap-Dokumenten nicht \[E\]

**Experiment:** Dokument 5 in mmap-geladenem Index, `erase_and_persist(5)`: `Ok`, `ram_zeroized: false`, `on_disk_rewritten: true`, Dokument bleibt in der Suche auffindbar, Datei wurde ohne alle mmap-Knoten neu geschrieben (Zusammenhang mit BF-1). **Ursache \[C\]:** `remove` (`hnsw/deletion.rs` ab Z. 403) findet mmap-Dokumente nicht über `doc_to_node` (Ergebnis `Ok(false)`) und überspringt außerdem das Zeroize für `idx < mmap_count`. `erase_and_persist` wertet den Rückgabewert nicht aus und meldet `on_disk_rewritten: true` unbedingt. **Folge:** falsche Löschzusicherung (Compliance-Risiko). Zusätzlich verletzt die Reihenfolge Zeroize → `doc_id = DocId::MIN` → `do_delete(..)?` die Atomarität: scheitert `do_delete`, bleibt ein genullter Knoten in `doc_to_node` zurück.

### BF-3 (P0) Versionsbyte ungeschützt, Integrität abschaltbar \[E\]

**Experiment:** Datei mit Vektor-Bitflip und Versionsbyte 3→2 (ein Bit) öffnet fehlerfrei. Nur Version 3→2 ohne weitere Änderung öffnet ebenfalls fehlerfrei. Derselbe Vektor-Bitflip bei Version 3 wird erkannt. **Ursache \[C\]:** `MmapIndex::open` ruft `verify_v3_trailer` nur auf, wenn das (ungeprüfte) Versionsfeld 3 sagt. v1/v2 werden ohne jede Integritätsprüfung akzeptiert (Downgrade). Das Header-Layout von v3 ist identisch mit v2; die Headergröße wird weiter geraten (`SIZE` → 76 → 64).

### BF-4 (P0) `ExternalId(u128)` wird abgeschnitten \[C\]

`contract::Index::insert/remove` bilden `DocId::from(id.0 as u64)`. Zwei IDs, die sich nur in den oberen 64 Bit unterscheiden, kollidieren still (Überschreiben/Löschen fremder Dokumente). Das ist der Kern der Inkonsistenz mit `docid-128` (BF-6).

### BF-5 (P1) `needs_repair`/`MutationGuard` sind Attrappen \[C\]

- `MutationGuard` wird nirgends instanziiert; `needs_repair` wird nirgends gelesen; `VecError::Poisoned` existiert nicht. INV-VEC-REPAIR-1 der Altspezifikation ist nicht umgesetzt.
- `tests/poisoning.rs` testet NaN-Eingaben, keine Panic-Safety. Die Fehlerinjektion (`fault_injection_insert_*`) ist `cfg(test)` und löst in der reinen Prepare-Phase aus, nicht mitten in der Graphmutation.

### BF-6 (P1) `docid-128` / All-Features-Buildfehler \[B\]

Der ursprüngliche Befund (fehlende `DocId`-Konvertierungen, doppelte Moduldeklaration und gemischte lokale/Workspace-ID-Typen in Tests) ist für den All-Features-Build behoben: `cargo check` sowie `cargo test --no-run` mit `--all-features` sind grün. Die Konvertierungen zwischen den unabhängig konfigurierbaren lokalen und Workspace-IDs sind fallibel; Überläufe werden nicht abgeschnitten. Regressionstests decken die Breitenkonvertierung sowie HNSW-/DiskANN-IDs mit gesetzten hohen Bits ab.

Die frühere Produktentscheidung ist umgesetzt: `docid-128` bleibt erhalten. Separat offen bleibt die Persistenzformat-Frage: Die ID-Breite ist im HNSW-Header nicht explizit markiert. Eine Formatänderung ist nicht Teil dieses Build-Fixes und benötigt Migration, Fixture und Kompatibilitätsnachweis.

### BF-7 (P1) `commit_core` ist nicht atomar \[C\]

`hnsw/vector_index_impl.rs:243–370`:

1. `tx_buffer.drain(tx)` erfolgt vor der Validierung. Bei Fehler sind die gestagten Operationen verloren, ohne Rollback.
2. Quantizer-Training mutiert alle `nodes` in einer Schleife mit `?` (`q.quantize(v)?`). Ein Fehler hinterlässt gemischte F32/U8-Knoten.
3. `do_delete(..)?` läuft in einer Schleife vor `apply_insert`. Ein Fehler beim zweiten Delete lässt den ersten angewendet, Inserts nicht.
4. `last_tx_id` wird erst am Ende per `fetch_max` gesetzt; `contract::Index::insert` nutzt dagegen `fetch_add` auf demselben Zähler und vermischt interne und externe Transaktions-IDs.

### BF-8 (P1) Durability-Lücken außerhalb des HNSW-Save-Pfads \[C\]

- DiskANN (`build.rs:728`, `persistence.rs:77`) nutzt `publish`/`sync_and_publish` ohne `DurabilityState::observe`: Sync-Fehler vergiften dort nichts, ein Retry bleibt möglich.
- WAL-Dateien (`pending.wal`, `tombstone.wal`) werden nach dem Publish mit `let _ = remove_file` gelöscht, ohne Verzeichnis-Sync; Crash dazwischen kann alte WAL-Einträge auf den neuen Index erneut anwenden (Idempotenz nicht belegt \[N\]).
- `sweep_stale_tmp` löscht per Präfix `.{stem}` und Suffix `.tmp` jede passende Datei, auch Temp-Dateien eines gleichzeitig schreibenden Prozesses und Dateien mit längerem Stem (z. B. `index` vs. `index2`).
- Temp-Dateien entstehen mit Default-Umask; kein `0600`. `sync_and_publish` öffnet die Datei nur lesend (unter Windows kein gültiger Flush).
- Kein Prozess-Lock: zwei Prozesse können denselben Pfad beschreiben (Last-Writer-Wins ohne Erkennung).

### BF-9 (P2) Performance- und Ressourcenmuster \[C\]

- `serialize_snapshot`: `erased.iter().any(..)` je Knoten ist O(N·E). `BTreeSet::contains` bzw. Bitset genügt.
- Der gesamte Snapshot liegt als `Vec<u8>` im RAM (plus Trailer-Hash-Pass); Spitzen-RAM ≈ Indexgröße. `write_mutex` blockiert Writer für die gesamte Serialisierung.
- `MmapIndex::open` hasht bei v3 immer die komplette Datei (O(n)); der Vorteil von mmap geht beim Öffnen verloren.
- `HnswConfig::validate` kennt keine Obergrenzen für `dimension`, `m`, `ef_*`; die Builder-Caps (`ef_construction ≤ 4000`) lassen sich über die öffentlichen Felder umgehen. Das Format begrenzt implizit: Knoten-IDs `u32`, `max_layer` `u8`.

### BF-10 (P2) Sentinel- und Typ-Hygiene \[C/B\]

- `DocId::MIN == DocId(0)` dient als Tombstone-Sentinel (`node.doc_id = DocId::MIN`), ist aber eine gültige Nutzer-ID.
- Doppelte `DocId`-Typen verursachen Test-Kompilierfehler (BF-6, 1.3).
- Contract-Fehler werden flach gedrückt (`StateConflict("HNSW insert failed")`, Ursache verworfen).
- `Io(String)` verhindert typisierte Wiederherstellungsentscheidungen.

### BF-11 (P3) Doku und Tests

`lib.rs`/README: veraltete Aussagen (Autarkie, `simd`, „nur RAM“); README wird nicht als Doctest ausgeführt; Prozess-Artefakt-Testnamen (`campaign_j23/j24/j41`, `k02_*`) und mutmaßliche Dubletten; Crash-Harness (`FsOps`-Fault) existiert nur als Unit-Test in `durable.rs`, nicht als Konsistenz-Suite über alle Writer.

### Korrigierte Altbefunde

- **F-10 (Altspec)** `allow(unwrap)` außerhalb Tests: False Positive, alle unter `cfg(test)`.
- **F-02 / F-05 (Altspec)** Atomic-Write und Save-Stall: für HNSW behoben (siehe 1.2), für DiskANN offen (BF-8).
- Vermuteter rekursiver Read-Lock in `serialize_snapshot` über `get_ram_node_connections`: nicht bestätigt, die Methode nutzt die Arena, nicht `nodes`.

## 3. Soll-Zustand

### 3.1 Invarianten

| ID | Aussage | Status Ist |
| --- | --- | --- |
| INV-VEC-SNAPSHOT-1 | Ein Snapshot enthält exakt die Menge der lebenden Dokumente des Index (RAM und Basis); Laden und erneutes Speichern ist verlustfrei: `search(load(save(I))) ≡ search(I)` bezüglich der Dokumentmenge. | verletzt (BF-1) |
| INV-VEC-ERASE-1 | `erase(d)` liefert `Erased` nur, wenn `d` weder suchbar noch im RAM lesbar ist; fehlende Dokumente liefern `NotFound`; `on_disk_rewritten` ist wahr nur nach erfolgreichem Commit einer Generation ohne `d`. | verletzt (BF-2) |
| INV-VEC-INTEGRITY-1 | Jedes Byte einer persistierten Datei, einschließlich Version und Header, ist durch eine Prüfsumme gedeckt. Version und Format werden vor jeder Interpretation validiert. Kein Downgrade ohne explizites Opt-in. | verletzt (BF-3) |
| INV-VEC-ID-1 | Externe IDs werden nie verlustbehaftet abgebildet. Breite ist Teil des Formats und beim Öffnen geprüft. | verletzt (BF-4) |
| INV-VEC-ATOMIC-1 | Nach Crash existiert die vollständig alte oder vollständig neue Generation. | HNSW erfüllt, DiskANN offen |
| INV-VEC-FSYNC-1 | Fehler aus fsync/rename/dir-sync werden propagiert und vergiften den Schreiber bis zum Neuladen. | HNSW erfüllt, DiskANN verletzt |
| INV-VEC-TX-1 | `commit` ist atomar: entweder alle Operationen sichtbar oder keine, und gestagte Operationen bleiben bei Fehler erhalten oder werden explizit verworfen. | verletzt (BF-7) |
| INV-VEC-REPAIR-1 | Eine unterbrochene Mutation setzt `needs_repair`; alle Folgeoperationen liefern `Poisoned`, bis `repair()` oder Neuladen. | nicht umgesetzt (BF-5) |
| INV-VEC-NOPANIC-1 | Kein Pfad aus Eingabedaten kann panicken. | erfüllt per Lint \[C\], nicht per Fuzz belegt \[N\] |
| INV-VEC-LOCK-1 | Lock-Reihenfolge ist im Code kodiert und in Debug-Builds geprüft. | nicht umgesetzt |
| INV-VEC-NOAWAIT-1 | Kein Guard über `.await`, auch nicht in Tests. | zu prüfen \[N\] |
| INV-VEC-AUTARK-1 | `--no-default-features --features std` baut ohne Workspace-Crates. | erfüllt \[B\] |
| INV-VEC-BUILD-1 | Jede dokumentierte Featurekombination baut und besteht ihre Tests. | Build für `--all-features` erfüllt; Laufzeit-Gate wegen eines fehlgeschlagenen Backoff-Tests offen |

### 3.2 Verbindliche Entscheidungen (zur Schließung von Widersprüchen)

1. **Snapshot-Modell (BF-1):** Ein Save schreibt immer einen *vollständigen* Snapshot (Basis ∪ RAM, abzüglich gelöschter/erased). Delta-Snapshots sind kein Format-Bestandteil. Begründung: das Format hat weder Basis-Referenz noch Merge-Semantik; ein Delta wäre ohne beides nicht ladbar. Die mmap-Basis wird beim Schreiben über `MmapIndex::node/vector/connections` gelesen und mit neu vergebenen IDs remapped.
2. **ID-Modell (BF-4/6):** `DocId` ist ein einziger Kerntyp im Crate. Die Breite (64/128) ist ein Compile-Time-Feature; ein Header-Flag (`flags.docid128`) mit Prüfung beim Öffnen bleibt das Soll gemäß D-14, ist aber noch nicht umgesetzt (siehe BF-6). `ExternalId→DocId` ist `TryFrom` und liefert bei Überlauf einen Fehler statt Truncation. `compat` konvertiert zu `contextra_types::DocId` an einer Stelle, mit `TryFrom` in beide Richtungen. Die Produktentscheidung zu `docid-128` ist getroffen: Feature beibehalten (siehe 6).
3. **Format v4 statt Flickwerk (BF-3):** Neues Layout mit Header-CRC über alle Header-Felder inklusive Version, `min_reader_version`, `required_flags`, expliziter Headergröße, Section-Table und Trailer (blake3 über alles inklusive Header). Version wird *zuerst* gegen eine Whitelist geprüft; der Trailer wird für alle Versionen ≥ 3 erzwungen, und „Version 3 mit fehlendem Trailer“ ist ein Fehler, kein Fallback. v1/v2 werden nur über `OpenOptions::allow_legacy(true)` und `migrate()` gelesen und nie als mmap-Basis für Schreibvorgänge verwendet.
4. **Verify-Modi (BF-9):** `Verify::Header` (O(1): Header-CRC, Trailer-Magic, `file_len`, Section-Bounds) ist Default für mmap; `Verify::Full` (O(n), gestreamt) ist Default beim Laden in den Heap, bei `repair()`, `migrate()` und im Inspect-Pfad. Die Wahl ist explizit im API, nie implizit.
5. **Erasure-Semantik (BF-2):** Die Suche filtert ausschließlich über *einen* Maskenpfad (`erased_docs` plus `deleted_nodes`) *vor* der Rückgabe. `doc_to_node` enthält auch Basisknoten (aus dem Dateiheader/ID-Sektion beim Laden aufgebaut oder lazy per ID-Index). Zeroize betrifft Heap-Vektoren; für die mmap-Basis gilt: nach `erase_and_persist` ist die Basis nach dem Commit der neuen Generation per Drop ersetzt (`wait_readers_drained`). Bis dahin liefert `ErasureReceipt` `base_zeroized: false` ehrlich zurück.
6. **Transaktionsmodell (BF-7):** `commit` arbeitet als reiner Plan→Apply: Plan (Training, Inserts, Deletes) wird ohne Mutation berechnet; Apply ist infallibel oder läuft unter `MutationGuard`. Der Quantizer wird neu trainiert und die Knotenumwandlung auf einem *Klon des Knotenvektors* durchgeführt und per Swap eingesetzt. `tx_buffer` wird erst nach erfolgreichem Plan geleert. `last_tx_id` hat einen einzigen Besitzer-Pfad (`TxId` extern vorgegeben), die Contract-API vergibt keine interne ID auf demselben Zähler.
7. **Lock-Ordnung (BF-5):** Verbindlich, aus dem Ist-Code abgeleitet (nicht aus der Altspec): `save_mutex → rebuild_mutex → write_mutex → quantizer/sq8_bias → mmap_index → nodes → doc_to_node → deleted_nodes → erased_docs → seq_log → clock/metrics_sink`. Das Audit-Ergebnis für `rebuild_mutex` vs. `write_mutex` ist vor Implementierung per Lock-Rang-Wrapper zu bestätigen \[N\]. Umsetzung: `Ordered<const L: u8, T>` mit Debug-Thread-Local.
8. **Durability für alle Schreiber (BF-8):** Ein Writer-Typ (`AtomicFileWriter`) plus ein `DurabilityState` pro Index, auch für DiskANN. WAL-Löschung: `remove_file` mit propagiertem Fehler und Verzeichnis-Sync, und Reihenfolge „WAL erst nach Dir-Sync der neuen Generation“. WAL-Replay ist idempotent über Generationsnummer im WAL-Header.
9. **Tmp-Hygiene:** Temp-Namen enthalten ein festes Marker-Präfix `.cvtmp.` plus Ziel-Stem-Länge/-Hash; `sweep_stale_tmp` matcht exakt und löscht nur Dateien, deren pid nicht mehr lebt oder die älter als `stale_after` sind. Dateirechte `0600` (konfigurierbar). Single-Writer-Lock pro Indexverzeichnis (Advisory-Lock über `contextra-sys`, Feature `mmap`/`fs-lock`).
10. **Fehlermodell:** `VecError` ohne String-Varianten für Recovery-relevante Fälle: `Io{step,kind}`, `Format`, `Corrupt{section,offset,kind}`, `Config`, `Limit`, `DurabilityPoisoned`, `Poisoned`, `NotFound`. `is_recoverable_by_rebuild()` ist die einzige Fallback-Entscheidung.

## 4. Arbeitspakete

Reihenfolge: **WP-A → WP-B → WP-C → WP-D → WP-E → WP-F → WP-G → WP-H**. Jedes WP ist erst abgeschlossen, wenn seine Regressionstests grün sind *und* in der CI blockieren.

### WP-A Sofort-Fixes mit Regressionstest (P0: BF-1, BF-2, BF-3, BF-4)

1. **BF-1:** `serialize_snapshot` liest Basisknoten und schreibt sie mit. Regressionstest `snapshot_roundtrip_after_load_mmap` (Probe 1 als Test, erwartet 60/60 und identische Top-k).
2. **BF-2:** `remove` findet Basisdokumente (ID-Index für die Basis). `erase_and_persist` bricht bei `Ok(false)` mit `NotFound` ab und setzt `on_disk_rewritten` aus dem Commit-Ergebnis. Regressionstest `erase_mmap_doc_not_searchable` (Probe 3). Byte-Muster-Test: Vektorbytes des erased Dokuments in keiner Datei des Verzeichnisses.
3. **BF-3:** Version wird vor der Trailer-Prüfung gegen Whitelist validiert; Trailer wird ab v3 zwingend; Legacy-Pfad nur per Opt-in. Regressionstest `version_flip_does_not_bypass_integrity` (Probe 2) und Bitflip-Matrix über *alle* Byte-Positionen einer kleinen Fixture (jede Position muss `Err` liefern oder bewusst ungeprüft dokumentiert sein; Soll: keine).
4. **BF-4:** `TryFrom<ExternalId> for DocId`, Truncation entfernt. Test mit zwei IDs, die sich nur in Bit 64 unterscheiden.

**Abnahme:** Die drei Probe-Tests aus Anhang A laufen als normale Tests und sind grün.

### WP-B Build-Gates reparieren (BF-6, BF-10)

- Entscheidung aus Abschnitt 6 (docid-128 beibehalten oder streichen) umsetzen.
- Einen `DocId`-Kerntyp; `compat/ids.rs` mit `TryFrom`. `diskann/predicate_augmented.rs`-Tests und `diskann_docid128_tombstones` reparieren. Doppeltes Einbinden von `contract.rs` beseitigen.
- CI: `cargo hack check --each-feature`, `--feature-powerset` über die dokumentierte Featuremenge, `cargo test` je Featuremenge, Clippy `-D warnings` auf `--all-targets`.

**Abnahme:** Alle Featurekombinationen der Dokumentation bauen und testen grün (INV-VEC-BUILD-1).

### WP-C Transaktions-Atomarität und Repair (BF-5, BF-7)

- Plan→Apply-Trennung in `commit_core`, Quantizer-Umstellung per Swap, `tx_buffer`-Drain nach erfolgreichem Plan.
- `MutationGuard` an jeder mehrstufigen Mutation (`apply_insert`, `do_delete`, Rebuild-Swap, Quantizer-Swap); `needs_repair` wird in jeder öffentlichen Operation geprüft, `VecError::Poisoned` eingeführt, `repair()` baut aus lebenden Knoten neu.
- Fault-Injection auch in der Apply-Phase (nicht `cfg(test)`-only, sondern `cfg(any(test, feature = "fault-injection"))`).

**Abnahme:** Test „Panic mitten in apply → `Poisoned` → `repair()` → Recall gleich Referenz“; Test „Fehler im Plan lässt Index und `tx_buffer` unverändert“.

### WP-D Format v4 und Verify-Modi (BF-3, BF-9)

- Layout nach 3.2 Nr. 3; Parser pro Version getrennt, keine Größenraterei. Header-CRC, Section-Table, O(1)-Connections-Tabelle.
- `Verify::{Header, Full}`, gestreamter Full-Check ohne Voll-Allokation.
- Streaming-Save: Serialisierung direkt in den `AtomicFileWriter` (kein Zwischen-`Vec`), blake3 inkrementell.
- Goldene Fixtures v1/v2/v3/v4 (quantized/unquantized, 64/128 Bit) im Repo.

**Abnahme:** Bitflip auf jeder Position jeder Fixture → `Err` in `Verify::Full`; Truncation an jeder Byte-Grenze → `Err(Truncated)`; Fuzz-Target `fuzz_hnsw_persistence` mit Fixture-Seeds, 0 Crashes in 10 Minuten.

### WP-E Durability vereinheitlichen (BF-8)

- DiskANN auf `AtomicFileWriter` und `DurabilityState`; WAL-Löschung mit Fehler- und Dir-Sync-Behandlung; WAL-Generationsprüfung.
- Exakter Tmp-Sweep, `0600`, Single-Writer-Lock, `sync_and_publish` mit Schreib-Handle.
- `clippy.toml disallowed-methods` für `rename`/`sync_all`/`sync_data` außerhalb `durable.rs`.

**Abnahme:** Crash-/Fault-Suite über *alle* Schreiber (HNSW, DiskANN-Build, DiskANN-Incremental, WAL) mit `FaultFs`, die jeden Schritt `create/write/sync/rename/dir-open/dir-sync` einzeln fehlschlagen lässt: Ergebnis ist immer `Err` plus alte Datei oder neue Datei, nie Mischzustand, nie verbleibende Temp-Datei (außer nach simuliertem Crash, dort räumt der Sweep exakt auf). Zwei parallele Prozesse auf demselben Pfad: der zweite bekommt `Locked`.

### WP-F Concurrency (BF-5, BF-9, INV-VEC-LOCK-1/NOAWAIT-1)

- `Ordered`-Lock-Wrapper mit Debug-Rangprüfung und Reihenfolge nach 3.2 Nr. 7.
- `erased_docs`-Prüfung O(1) (Bitset/Hash) im Snapshot- und Suchpfad.
- Audit auf `await_holding_lock` auch in Tests; Entfernen der Test-`allow`s.
- Loom-Modelle: `insert ∥ search`, `rebuild-swap ∥ search`, `save ∥ insert`, `delete ∥ search`, `erase ∥ save`. Invarianten: nie gelöschter Treffer nach Rückkehr von `delete`; nie Index ≥ `nodes.len()`; `save` schreibt einen Präfix der Transaktionsfolge.
- Contention-Benchmark (1/4/8 Writer) vor/nach WP-C/D als Abnahme, Zielwerte aus ENTSCHEIDUNGEN D-15 (p99 ≤ 1,5× Einzel-Writer).

### WP-G Grenzen und Fehlermodell (BF-9, BF-10)

- `HnswConfig::validate`: Obergrenzen (`dimension ≤ 65 536`, `m ≤ 256`, `ef_* ≤ 4000`, Knotenzahl ≤ `u32::MAX − 1`, Layer ≤ 255), harte Prüfung bei jedem `try_new` und `load`; Felder privat oder `#[non_exhaustive]`.
- `DocId::MIN`-Sentinel ersetzen durch ein separates `tombstone`-Bit pro Knoten.
- `VecError` nach 3.2 Nr. 10; `compat` bildet auf `ContextraError` ab; Contract-Fehler behalten die Ursache.

### WP-H Tests, Doku, CI (BF-11)

- Tests nach Verhalten umbenennen (`campaign_*`, `k02_*`), Dubletten zusammenführen, jede Datei mit Kommentar „Invariante: …“.
- README als Doctest (`#![doc = include_str!]`), `lib.rs`-Kommentare korrigieren, Deprecated-Re-Exports mit Entfernungsplan (0.2).
- Blockierende CI: Feature-Powerset, Clippy, Tests je Featuremenge, Loom, Miri auf Parser/Format, `cargo deny`, `cargo mutants` (`persistence/`, `hnsw/deletion.rs`), Fuzz-Smoke 60 s je Target, `cargo semver-checks`.

## 5. Widersprüche und blinde Flecken (Register)

| # | Widerspruch / Lücke | Auflösung |
| --- | --- | --- |
| W-1 | Altspec nennt `--all-features` als Gate; Code baut damit nicht | BF-6, WP-B |
| W-2 | Altspec-Invariante INV-VEC-REPAIR-1 gilt als „offen“, Code enthält scheinbar fertige Bausteine (`MutationGuard`, `needs_repair`) | BF-5: Attrappen, WP-C |
| W-3 | Altspec-Lock-Ordnung (nodes vor quantizer) widerspricht Ist-Code (quantizer vor nodes) | 3.2 Nr. 7, aus dem Ist-Code abgeleitet |
| W-4 | v3 = „Format mit Integrität“, aber Version selbst ungeschützt und v1/v2 prüfsummenfrei | BF-3, WP-A/D |
| W-5 | `erase_and_persist` zusichert Persistenz-Löschung, Rückgabewert von `remove` wird ignoriert | BF-2 |
| W-6 | `ExternalId` ist u128 (E-05: „erhält Fähigkeit“), Kern ist u64 | BF-4, 3.2 Nr. 2 |
| W-7 | Altspec Windows-Tier-2 (D-10): `DirSyncUnavailable` ist im Code nicht vorhanden | `DurableStep`/`VecError` um Zustand `DirSyncUnavailable` ergänzen; *Regulated* verweigert |
| W-8 | `diskann`-Feature ist „experimental“, wird aber vom `ports-compat`-Default-Pfad (VectorIndex-Impl) und Tests mitgezogen | Experimental strikt aus Default-Pfaden und `--all-features`-Gate trennen oder stabilisieren |
| W-9 | `last_tx_id`: externe `TxId` vs. interner Zähler (Contract-API) | 3.2 Nr. 6 |
| B-1 | Crash-Konsistenz-Test nur als Unit-Test in `durable.rs`, nicht über reale Schreiber | WP-E |
| B-2 | Kein Test, der Save/Load/Save-Zyklen mit Mischzuständen (Basis + RAM) abdeckt | WP-A (BF-1-Test) und Property-Test `save∘load` |
| B-3 | Page-Cache/SSD-Remanenz nach Erasure nicht adressiert | Doku: Best-Effort; optional `secure_wipe_old_generation` |
| B-4 | Mehrprozess-Zugriff ungeschützt | WP-E Single-Writer-Lock |
| B-5 | RAM-Spitze beim Save und beim Rebuild (zwei Cores) ungemessen | WP-D Streaming-Save, WP-F Benchmark |
| B-6 | NaN/Inf nur an API-Eingängen geprüft; geladene Vektoren aus Datei nicht | `Verify::Full` und Header-Modus: Stichprobe/Validierung beim Laden \[N\] |

## 6. Offene Entscheidungen (für den Auftraggeber)

1. **`docid-128`: Entscheidung getroffen, Feature beibehalten.** Der All-Features-Build ist repariert; die explizite Persistenzformat-Kennung der ID-Breite bleibt als migrationspflichtige Folgeaufgabe offen.
2. **Legacy-Formate:** Wie lange v1/v2 lesen (Altspec: bis 0.3)? Empfehlung: nur über `migrate()`.
3. **DiskANN:** stabilisieren (WP-E gilt dann voll) oder hinter einem separaten Crate abtrennen.
4. **Erasure-Versprechen:** „nicht mehr in Dateien dieses Index“ (erreichbar) oder „physisch nicht mehr auf dem Medium“ (nicht garantierbar)? Empfehlung: erstere formulieren, zweitere dokumentiert als Best Effort.

## 7. Milestones

| MS | Inhalt | Exit |
| --- | --- | --- |
| M0 | WP-A | Drei Probe-Regressionstests grün; BF-1…4 geschlossen |
| M1 | WP-B, WP-C | Alle Featuresets bauen; Plan→Apply, `Poisoned`/`repair()` |
| M2 | WP-D, WP-E | Format v4, Fixtures, Fault-Suite über alle Schreiber |
| M3 | WP-F, WP-G | Lock-Rang-Prüfung, Loom-Modelle, Konfig-Limits, `VecError` final |
| M4 | WP-H | Tests konsolidiert, alle CI-Gates blockierend |

## 8. Risiken

- Format v4 berührt Writer, Reader, DiskANN-Fallback und `compat`; Fixtures und Fuzzing vor dem Merge.
- BF-1/BF-2 verändern `doc_to_node`-Semantik für die mmap-Basis (Speicher für ID-Index): im Benchmark gegen `ram_reduction` messen.
- Plan→Apply erhöht kurzfristig den Speicherbedarf bei Quantizer-Neutraining (Klon der Knotenvektoren): inkrementelle Umstellung vorsehen.
- Alle mit **\[N\]** markierten Punkte sind vor dem jeweiligen WP durch Lauf zu bestätigen.

## Anhang A – Probe-Tests (Reproduktion)

Datei `crates/contextra-vector/tests/zz_probe.rs` (temporär, nach dem Lauf gelöscht). Aufruf: `cargo test -p contextra-vector --test zz_probe -- --nocapture --test-threads=1`.

- **Probe 1** `probe_save_after_load_mmap_keeps_nodes`: Index mit 50 Dokumenten (IDs 1–50, Dimension 4) speichern; neuen Index per `load_mmap` laden; 10 Dokumente (IDs 1000–1009) einfügen und committen; `save` in neue Datei; dritten Index laden; `search(.., 100)`. Beobachtet: vor Insert 50, nach Insert 60, nach Save+Reload **1**.
- **Probe 2** `probe_version_flip_bypasses_trailer`: v3-Datei (5650 Byte, Versionsbyte 3). (a) Bitflip in der Dateimitte: `open` → `Err`. (b) zusätzlich Byte 4 ^= 1 (3→2): `open` → `Ok`. (c) nur Byte 4 ^= 1: `open` → `Ok`. (d) letztes Byte abgeschnitten: `open` → `Err`.
- **Probe 3** `probe_erase_mmap_node_zeroize`: 20 Dokumente speichern, per `load_mmap` laden, `erase_and_persist(DocId(5), pfad)`. Beobachtet: `Ok(ErasureReceipt{ generation: 1, ram_zeroized: false, on_disk_rewritten: true })`, Dokument 5 weiter in `search`, Vektorbytes nicht mehr in der Datei (weil alle mmap-Knoten fehlen).

Alle Probes liefen im Zustand HEAD `56f2fd43b` mit Rust 1.89, Default-Features.
