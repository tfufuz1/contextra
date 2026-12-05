# PLAN.md — `contextra-vector` (Implementierungs- & Stabilisierungsspezifikation, Rev. 10)

> **Basis:** Clone `e038727` (Repo `tfufuz1/contextra`), Toolchain 1.89.0, Normen `docs/SPEC.md` MSA v4.0, `docs/ENTSCHEIDUNGEN.md` Rev. 8.
> **Ersetzt:** `PLAN.md` Rev. 9 (HEAD `7cf9fa82f`). Dieser Stand wurde gegen den Code am Basis-Commit abgeglichen; erledigte Pakete sind entfernt, neue Befunde ergänzt.
> **Rolle:** Principal Rust Engineer. Alle offenen Fragen sind in §5 entschieden; Normabweichungen stehen als Errata-Entwürfe in §5.3 (Regel 1).

## 0. Evidenzklassen

| Klasse | Bedeutung |
| --- | --- |
| **[G]** | Gate wurde ausgeführt, Exit-Code und Dauer sind in §1 protokolliert |
| **[C]** | Aus dem Code gelesen (`Datei`, Funktion), nicht per Test reproduziert. Jeder [C]-Befund beginnt in seinem WP mit einem roten Test |
| **[S]** | Entscheidung bzw. Soll-Zustand, kein Befund |

Zeilennummern stehen nur dort, wo sie per `rg`/`sed` bestätigt wurden; sonst Funktionsnamen.

---

## 1. Ist-Stand am Basis-Commit

### 1.1 Gates [G]

| Gate | Exit | Dauer |
| --- | --- | --- |
| `cargo fmt -p contextra-vector -- --check` | 0 | < 1 s |
| `cargo check -p contextra-vector --all-targets --locked` | 0 | 54 s |
| `cargo clippy -p contextra-vector --all-targets --locked -- -D warnings` | 0 | 10 s |
| `cargo test -p contextra-vector --locked --no-fail-fast`, Unit-Tests (`src/lib.rs`) | 0 | 79 passed, 0.38 s |
| dito, `tests/integration.rs` | **rot** | Stand §1.3 |

Nicht ausgeführt: `--all-features`, `--no-default-features --features std`, `--features docid-128`, Miri, Loom, Fuzz, Benches, `cargo deny` (je ein eigenes Gate in `WP-V01`/`WP-V13`).

### 1.2 Abgleich mit PLAN Rev. 9

| Rev.-9-Punkt | Ist am Basis-Commit |
| --- | --- |
| `diskann/`, `quantize_rabitq.rs`, `compat/purge.rs` entfernen | **erledigt** |
| Default-Features, `docid-128`-Forwarding, `autotests = false` (5 `[[test]]` + `integration`) | **erledigt** |
| `compact_or_unlink_disk_sync`, `erased_docs`-Bereinigung in `purge` | **vorhanden**, aber mit Defekten (V-05, V-06) |
| Read-only Suche, Scratch-Buffer | **offen** (V-03) |
| `compute_distance` fusionieren | **offen** (V-12) |
| Flat-Modus, Filter A/B/C, Delete-and-Backfill (SPEC v4.0 §8.3) | **nicht vorhanden**; Rev. 9 kennt sie nicht |
| `partial_rebuild`-Recall-Fix (`0,514`-Gate) | **überholt** durch SPEC v4.0: Standardpfad ist Delete-and-Backfill; `partial-index-rebuild` bleibt opt-in (VETO-F02) |

### 1.3 Rote Tests [G]

Beobachtet im laufenden Integrationslauf (Ursache nur dort genannt, wo gelesen):

1. `durable_gate::raw_durability_calls_only_in_durable_rs` — Ursache [C]: `src/hnsw/types.rs:1198`, `dir_handle.sync_all()` in `compact_or_unlink_disk_sync`.
2. `mmap_malformed_data_test::test_mmap_connection_len_overflow_returns_err` — Ursache laut Rev. 9: Fixture-Offset 84 statt `HnswHeader::SIZE` 85.
3. `mmap_neighbor_validation::corrupt_neighbor_id_is_skipped` — Ursache laut Rev. 9: V4-Trailer nach Mutation nicht neu berechnet.
4. `hnsw_rebuild_search_consistency::test_hnsw_rebuild_snapshot_consistency_during_concurrent_search` — **Ursache offen bis `WP-V01`**; Hypothese [C]: Konflikt zwischen sofortiger Nullung beim Löschen und Snapshot-Sichtbarkeit (V-07).

`WP-V01` ergänzt die Tabelle um den Endstand des Laufs und die Ursachen.

---

## 2. Befundregister

Prio: **P0** = Korrektheit/Sicherheit/Deadlock, **P1** = Performance-Gate oder Wartbarkeit mit Gate-Bezug, **P2** = Hygiene.

| ID | Ort | Defekt | Kl. | Prio | WP |
| --- | --- | --- | --- | --- | --- |
| **V-01** | `core_insert.rs` `apply_insert`; `arena.rs` `allocate_node`; `config.rs` | `allocate_node(..).ok()` und `update_backlink(..).ok()` verschlucken Fehler; der Knoten wird trotzdem angehängt. Der von `allocate_node` gelieferte Slot-Index wird verworfen. `validate()` begrenzt `m` nicht (Builder klemmt 4..=256), `allocate_node` lehnt `2m > 255` ab ⇒ bei `m` ≥ 128 erfolgreicher Insert ohne Arena-Eintrag | C | P0 | V03 |
| **V-02** | `apply_insert` | Reihenfolge: Arena-Backlinks werden publiziert, **bevor** der Knoten in `nodes` steht. Ein Leser kann auf `new_idx` stoßen; `resolve_dist` liefert für fehlende Knoten still `Ok(f32::MAX)` (Sentinel statt Fehler) | C | P0 | V03 |
| **V-03** | `core_search.rs` `search_layer_with_context` | Lesepfad mutiert: `try_relink_pruned_neighbors` (überschreibt Nachbarliste aus veraltetem Snapshot ⇒ verlorene Backlinks), `fetch_add` auf geteiltes `visited_dead_nodes`, `traversal_tracker.write()` (Feature `partial-index-rebuild`). Je Query neu allozierter `HashSet`/Heaps, je besuchtem Knoten ein `Vec<u32>` (`resolve_connections`, `get_ram_node_connections`) | C | P0 | V04 |
| **V-04** | `vector_index_impl.rs` `search_core`; `core_search.rs` `search_adaptive_with_stats` | **Rekursive Read-Locks**: `search_core` hält `mmap_index.read()` über `search_layer`, das denselben Lock erneut nimmt; `search_adaptive_with_stats` hält `nodes.read()` und `deleted_nodes.read()` über `search_layer`. Mit `parking_lot` blockiert ein wartender Writer neue Leser ⇒ Deadlock möglich | C | P0 | V01 (Repro), V04 (Fix) |
| **V-05** | `types.rs` `serialize_snapshot`; `deletion.rs:435`; `compat/erasure.rs` `on_gate`/`purge` | `erased_docs` (`Arc<BTreeSet>`): (a) `HnswIndex::remove` klont das Set bei **jedem** Aufruf (O(n²)) und trägt dauerhaft ein (Leak); (b) die Suche liest die Maske **nie** — nur `serialize_snapshot` (`types.rs:894`), dort per `erased.iter().any(..)` O(N·E); (c) G1-Maskierung aus `on_gate` wirkt daher nicht im Vektorpfad | C | P0 | V05 |
| **V-06** | `types.rs:1198` `compact_or_unlink_disk_sync` | Unlink: `remove_file` + `sync_all` auf Verzeichnis außerhalb `persistence/durable.rs`, Fehler nur `debug!` geloggt ⇒ verletzt `INV-VEC-FSYNC-1`/R-4 (kein Poisoning) und das `durable_gate` | C/G | P0 | V02 |
| **V-07** | `deletion.rs` `remove_with_graph_repair`; `core_search.rs` (`min_retention_seq`/`kept`); `seq_log.rs` | Sofortige Nullung beim Löschen widerspricht der Retention-Logik für Snapshot-Leser (`deletion_seq`, `min_retention_seq`). SPEC §5.2: „ab `seq > commit_seq` unsichtbar" (ältere Snapshots sehen das Dokument) **und** „Nullung nach dem Commit". Rotes Symptom vermutlich Test 4 aus §1.3 | C | P0 | V06 |
| **V-08** | `compat/erasure.rs` `scrub_ram_slots_and_backlinks`, `matching_global_indices`, `doc_has_non_zero_mmap_record`, `purge` | `nodes.write()` wird über einen Vollscan des Graphen gehalten (Stop-the-World für alle Leser); je Dokument lineare Scans über mmap und RAM (O(D·N)); `purge` filtert mit `nodes.iter().any(..)` je Dokument | C | P1 | V05 |
| **V-09** | `deletion.rs` `remove_with_graph_repair` | O(N·Layer) Vollscan je Löschung nach eingehenden Kanten, je Nachbar ein `Vec`; `deleted_nodes.read()` in der inneren Schleife; mmap-Nachbarn werden nicht repariert; `unwrap_or(f32::MAX)` und `unwrap_or(remaining.clone())` verschlucken Fehler; `&mut self` im Trait | C | P1 | V11 |
| **V-10** | `search_filtered_internal`, `search_adaptive_with_stats` | Mit Filter wird **jeder Knoten rückwärts** gescannt, um Einstiegspunkte zu finden (O(N) je Query; Ursache der 809 µs bei 1 % Selektivität). Kein Flat-Pfad A, kein Overfetch C. Ergebnisliste wird nach Filter/Tombstones nicht aufgefüllt (stiller Recall-Verlust) | C | P1 | V08 |
| **V-11** | `search_core`, `search_filtered_internal`, `search_adaptive_with_stats` | **Drei Kopien** des Suchalgorithmus (≈170/270/230 Zeilen) mit divergenter Semantik: adaptive Suche ignoriert `snapshot_seq`; `ef`-Faktor 2/4 in zwei Kopien, 1/4 in der dritten; Rescoring unterschiedlich | C | P1 | V04 |
| **V-12** | `distance.rs` `compute_distance`; `quantize/mod.rs` `asymmetric_dist` | (a) `compute_distance` = 2× `validate_vector` + trusted (Rev. 9 `P-06`); (b) SQ8-ADC: Einzelakkumulator (nicht vektorisierbar), `norm_q_sq` je Kandidat neu, Dequantisierung je Element; `contextra-simd` hat für f32×u8 nur Scalar-Kernels | C | P1 | V07 |
| **V-13** | `types.rs` `HnswNode.vector` (`U8` bei `quantize`) | Kein exaktes f32-Rescoring möglich (SPEC §8.3/D-43 fordern es); `asymmetric_dist` auf Codes ist kein Rescoring | C | P1 | V10 |
| **V-14** | `persistence/mmap.rs` `MmapIndex::open` | `verify_v3_trailer` hasht bei **jedem** Öffnen die ganze Datei (BLAKE3) und liest sie damit komplett ein ⇒ Kaltstart-Gate (≤ 1 s bei 100k Chunks, D-53) gefährdet; `DocIdWidth` wird als Sammelfehler für jede Layout-Abweichung gemeldet | C | P1 | V02 |
| **V-15** | `hnsw/*` Lock-Reihenfolge (Doku `types.rs` L1–L9) | Verletzungen: `search_layer_with_context` nimmt L6/L7 vor L5; `remove_with_graph_repair` hält L3+L6 und nimmt L5; `all_doc_ids_and_layers` nimmt L4 vor L3. Keine automatische Rangprüfung | C | P0 | V01, V04 |
| **V-16** | `arena.rs` | 7 getrennte `RwLock`s; jede Nachbarabfrage nimmt bis zu 4. `free_node` hat **keinen** Aufrufer in `src/` ⇒ Free-List, `alive`, `slot_layer_count`, Wiederverwendungspfad sind toter Code (und enthalten den Index-Mismatch aus V-01) | C | P1 | V04 |
| **V-17** | `batch.rs` `get_neighbor_conns_in_batch` | Für mmap-Nachbarn `Vec::new()` ⇒ RAM-Knoten erhalten nie Backlinks von mmap-Knoten; RAM-Tier ist nur über `ram_entry_point` erreichbar. Recall von RAM-Knoten im Hybridzustand ungemessen | C | P1 | V04 |
| **V-18** | `unwrap_or_default()` auf `mmap.get_connections` (`core_rebuild`, `deletion`, `types`); `.and_then(.. .ok()).unwrap_or(0)` für `mmap_node_count` an ≈ 25 Stellen | Korrupte mmap-Daten werden zur leeren Nachbarliste (stille Recall-Degradation, maskiert Korruption); ≈ 25 Kopien derselben Zählerlogik; `mmap_node_count` wird teils getrennt vom Guard gelesen (TOCTOU) | C | P1 | V04 |
| **V-19** | `core_rebuild.rs` `rebuild_sync_with_clock` | Rate-Limit liefert `Err(VectorError::Index(..))` — eine erwartete Wartungsentscheidung als Fehler | C | P2 | V11 |
| **V-20** | `search_*` | `tracing::warn!("HNSW index degraded")` und `connectivity_score()` bei **jeder** Query unterhalb der Schwelle (Log-Flut im Hot Path); Endlichkeitsprüfung des Query per Schleife statt `contextra_simd::validate_vector` | C | P2 | V04 |
| **V-21** | `types.rs` `GenericHnswIndex<K: DistanceKernel>`; `distance.rs` `ScalarKernel`/`DistanceKernel` (≈ 500 Zeilen); `contract.rs` | `K` wird nicht für Dispatch genutzt (`PhantomData`); `ScalarKernel` dupliziert Scalar-Kernels aus `contextra-simd`; `contract.rs` ist eine dritte API-Fläche (`Index`, `Maintain`, `Clock`, `Rng`, `DistanceFn`, `BlockTransform`) neben `ports::VectorIndex` und der nativen API; mehrere Fehler-Enums (`VectorError`, `VecError`, `ContractError`, `compat/error.rs`); veraltete Kopfkommentare (DiskANN, „Adapter“) in `lib.rs`/`distance.rs` | C | P2 | V12 |
| **V-22** | `Cargo.toml` | Leere Features `serde`, `tracing`, `inspect`, `graph`, `experimental-predicate-augmented-search`; `subtle`, `zeroize`, `loom`, `criterion`, `proptest`, `tempfile` nicht aus `[workspace.dependencies]`; `tokio` mit `full` als Dev-Dependency; `ahash`/`rand` im Produktionspfad trotz R-3 (Verwendung zu prüfen: `fixed_hasher.rs`) | C | P2 | V12 |
| **V-23** | `tests/loom_*`, Struktur | Loom-Tests modellieren nur den Quantizer; das Graph-Lock-Protokoll ist nicht unter Loom; kein Test erzwingt die Lock-Reihenfolge | C | P1 | V01 |
| **V-24** | `fuzz/Cargo.toml` | Laut `TASKS.md` Rev. 8 `[lints] workspace = true` ohne `[workspace.lints]` ⇒ Fuzz-Targets bauen nicht; **an diesem Commit nicht geprüft** | – | P2 | V13 |
| **V-25** | `core_search.rs`, `core_rebuild.rs` (= `N9-VECTOR-2`) | Rebuild-Tausch nummeriert Knoten neu, während eine Suche Indizes hält (`candidate node missing`). Im Arbeitsverzeichnis behoben (`hot.layout_lock`), Gate noch rot; siehe §9 | G | P0 | V04 (in `ReadView` übernehmen) |
| **V-26** | `core_search.rs` `search_filtered_internal` (= `N9-VECTOR-3`) | `nodes.get(c.index)` mit globalem Index; andere Suchpfade rechnen `c.index - mmap_node_count`. Mit geladenem mmap Fehler oder falsche Dokumente zu erwarten, auch in `search_at` | G | P0 | erledigt (§9.1a) |

> **Rückbau-Stand (Basis `da0d3a48f`):** V-16 Free-List-Pfad entfernt (die Zusammenlegung der Arena-Locks bleibt offen). V-21 `contract.rs`, `GenericHnswIndex`, Distanz-Kernel-Schicht, `VecError` und Klasse-A-Impl entfernt (`compat/error.rs` bleibt). V-22 leere Features, `subtle` und `bincode` entfernt (Umstellung auf `[workspace.dependencies]` und `tokio`-Features offen).

---

## 3. Zielarchitektur [S]

### 3.1 Modulstruktur (Soll)

```text
src/
  lib.rs                 # nur Re-Exports + Crate-Doku
  config.rs              # HnswConfig (privat), Builder, validate() mit Obergrenzen
  error.rs               # EIN Fehler-Enum VectorError (+ From-Impls), kein VecError/ContractError
  sync.rs                # crate-interne RwLock/Mutex-Aliasse: parking_lot | loom; Rang-Wächter (debug)
  engine.rs              # VectorEngine { Flat | Hnsw } + Übergang (D-53), implementiert ports::VectorIndex
  flat/                  # FlatIndex: SQ8-Codes zeilenweise, ADC-Scan, Top-k
  hnsw/
    mod.rs
    view.rs              # ReadView: Guards in fester Reihenfolge, genau einmal je Suche
    scratch.rs           # SearchScratch (thread_local), VisitedSet (Epoch), Heaps
    search.rs            # EINE Suchimplementierung (SearchRequest -> SearchOutcome)
    plan.rs              # Filterplan A/B/C
    insert.rs  delete.rs  compact.rs  rebuild.rs
    arena.rs             # eine Struktur, ein Lock, Zero-Copy-Leser
    visibility.rs        # VisibilityMask { retired, gated }
  quantize/              # SQ8 + AdcQuery
  persistence/           # header (V5), mmap (Fast/Full-Open), durable, node
  compat/                # einzige Brücke zu ports/types (INV-VEC-AUTARK-1)
```

Entfernt: `contract.rs`, `distance::{DistanceKernel, ScalarKernel}`, `GenericHnswIndex`, `partial_rebuild`-Telemetrie aus dem Suchpfad (Modul bleibt hinter Feature, ruft aber nur noch gesampelt).

### 3.2 Lock-Modell (verbindlich)

Rangfolge, strikt aufsteigend, jeder Lock höchstens **einmal** je Operation:

| Rang | Lock |
| --- | --- |
| L1 | `save_mutex` |
| L2 | `write_mutex` |
| L3 | `nodes` |
| L4 | `doc_to_node` |
| L5 | `visibility` (`VisibilityMask`) |
| L6 | `mmap_index` |
| L7 | Blatt-Locks: `quantizer`, `sq8_bias`, `seq_log` |
| L8 | `arena` (**ein** Lock statt sieben) |
| L9 | Blatt-Locks: `clock`, `metrics_sink`, `traversal_tracker` |

Regeln:

1. **Leser** bauen einmal ein `ReadView` (L3 → L5 → L6 → L7 → L8) und reichen `&ReadView` an alle Funktionen weiter. Kein Hilfsaufruf nimmt einen Lock erneut (beseitigt V-04).
2. **Schreiber** (Insert-Publikation): `nodes.write` → Arena schreiben (Slot **muss** `ram_idx` entsprechen, sonst `Err`) → Backlinks → `doc_to_node` → Entry-Points. Leser sehen Backlinks nie vor dem Knoten (beseitigt V-02).
3. Keine Sync-Locks über I/O oder `.await`. Schreib-Mutex nie über `fsync`.
4. `crate::sync` stellt unter `debug_assertions` einen Rang-Wächter (thread-lokaler Rang-Stack, `debug_assert!`) bereit; in Release kostenlos, kein Panic im Produktionspfad (R-1).
5. Unter `cfg(loom)` zeigt `crate::sync` auf `loom::sync` (Wrapper mit identischer Signatur). So prüft Loom den echten Code. Kein neuer interner Crate-Pfad nötig (`contextra-sync` bleibt außen vor).

### 3.3 Suchpfad

- `SearchRequest { query, k, ef: Option<usize>, filter: Option<&dyn DocFilter>, snapshot: Option<u64> }` → `SearchOutcome { hits, stats }`. `search_core`, `search_filtered_internal`, `search_adaptive_*` werden dünne Adapter auf **eine** Funktion.
- `ef_eff = max(ef_search, 2·k)` (D-43), kein versteckter Faktor 2/4.
- `SearchScratch` (`thread_local!` + `RefCell`): `VisitedSet` als `Vec<u32>` mit Epoche (Reset = `epoch += 1`, bei Überlauf einmal `fill(0)`), Kandidaten-/Ergebnis-Heaps, Nachbarpuffer. Steady State: 0 Allokationen.
- Nachbarn als `Neighbors<'a>`-Iterator über `&[u32]` (RAM, Zero-Copy aus dem Arena-Guard) oder über `chunks_exact(4)` der mmap-Bytes. Kein `Vec` je Knoten.
- Fehler beim Lesen (fehlender Knoten, korrupte mmap-Nachbarliste) sind `Err(Corrupt{..})`, außer die Nachbar-ID liegt `≥ node_count`: dann wird die **Kante übersprungen** und `stats.skipped_corrupt_edges` erhöht (INV-VEC-NOPANIC-1; bestehendes Testverhalten `corrupt_neighbor_id_is_skipped`). Kein `f32::MAX`-Sentinel.
- Telemetrie: `query_counter.fetch_add(1, Relaxed) & 31 == 0` ⇒ `try_write()`, bei Konkurrenz verwerfen. `visited_dead_nodes` wird thread-lokal gezählt und beim `SearchScratch`-Flush (alle 32 Queries) addiert.
- Degradations-Warnung: höchstens einmal je 60 s (`AtomicU64` letzter Zeitpunkt über `Clock`), `connectivity_score()` nur dann berechnet.
- Sync-Kern `search_sync`; die `async`-Ports rufen ihn direkt auf (keine `spawn`, Ring 0 ist `tokio`-frei).

### 3.4 Filterausführung (D-53)

```rust
pub trait DocFilter: Send + Sync {
    fn allows(&self, doc: DocId) -> bool;
    fn cardinality(&self) -> Option<u64>;                       // |allowed|, wenn bekannt
    fn for_each_allowed(&self, f: &mut dyn FnMut(DocId) -> bool); // false = abbrechen
}
```

Implementiert für `RoaringTreemap` (ohne `docid-128`), sortierte `&[DocId]` und beliebige `Fn(DocId)->bool` (dann `cardinality = None`, `for_each_allowed` nicht verfügbar ⇒ nur Plan B/C).

Plan nach σ = |allowed| / N:

- **A (Flat über `allowed`)** wenn `|allowed| ≤ flat_filter_threshold` mit Default `max(4096, 2·ef·m)`: Iteration über `for_each_allowed`, `doc_to_node`, ADC-/f32-Distanz, Top-k per Heap.
- **C (Overfetch)** wenn σ ≥ 0,5: ungefilterte Suche mit `k' = ⌈k/σ⌉·1,2`, Nachfilter.
- **B (ACORN)** sonst; liefert B nach `ef` Pops weniger als `k` Treffer, Fallback auf A (nur wenn `cardinality` bekannt, sonst Verdopplung von `ef` bis `ef_max`).
- Der Rückwärts-Scan aller Knoten entfällt vollständig (V-10).

### 3.5 Flat-Modus und Übergang (D-53)

- `FlatIndex`: Codes zeilenweise `Vec<u8>` (`n × dim`), parallele `Vec<DocId>`, `VisibilityMask`. Suche = ADC-Scan über alle Zeilen, Top-`max(2·k, 64)` per Heap, danach f32-Rescoring (V10).
- `VectorEngine::Flat` bis `flat_threshold` (Default 20 000). Beim Überschreiten baut ein Job auf der `ComputePool` den HNSW-Graphen aus dem Flat-Inhalt (Snapshot per `Arc`); bis zur Veröffentlichung läuft Flat weiter, danach atomarer Tausch (`ArcSwap`-frei: `RwLock<Arc<..>>`, Tausch unter L2). Inserts während des Baus werden in einem Delta-Puffer gehalten und nach dem Tausch nachgezogen (deterministisch nach `TxId`).
- Rückfall: bei `compact()` mit `live < 0,5 · flat_threshold` wird der Graph verworfen.

### 3.6 SQ8-ADC (Kernlogik)

`AdcQuery` wird einmal je Suche aus `(query, quantizer, metric)` gebaut:

- Euclidean: `t_i = q_i − min_i`; Distanz² = `Σ (t_i − u_i·inv_s_i)²`.
- DotProduct: `qs_i = q_i·inv_s_i`, `C = Σ q_i·min_i`; Skalarprodukt = `Σ qs_i·u_i + C`.
- Cosine: Vektoren werden beim Insert **L2-normiert** gespeichert (Header-Flag `normalized`), Distanz = `1 − dot(q̂, d̃)`; exakte Norm erst beim Rescoring. Für nicht normierte Eingaben bleibt der Normierungsschritt im Insert, nicht im Suchpfad.
- Kernel: `contextra_simd::adc_*` mit 8 unabhängigen Akkumulatoren (`chunks_exact(8)`) in Scalar, AVX2, AVX-512, NEON (Cross-Crate-Arbeit, §6 `WP-V07`).

### 3.7 Rescoring-Sidecar und Header V5

- Zweck: SQ8 im RAM (4× weniger), f32-Originale nur im Page-Cache.
- Header **V5**: `rescore_offset: u64` (0 = keine), `flags` (`quantized`, `normalized`, `rescore`), je Abschnitt CRC-32 (R-8). V2–V4 bleiben lesbar (Regel 3: Migrationstest mit Fixtures `hnsw_v3_64.hnsw`, `hnsw_v3_128.hnsw` und neuen V4/V5-Fixtures).
- RAM-Knoten halten `pending_f32` bis zum nächsten Save/Mmap-Load; Metrik `stats().pending_rescore_bytes`. Ohne Sidecar (V2–V4) liefert die Suche approximative Reihenfolge und setzt `stats.rescored = false`.
- Rescoring: Top-`max(2·k, ef)` Kandidaten, exakte f32-Distanz über SIMD (`*_trusted`), Gleichstand `score desc, doc asc`.

### 3.8 Persistenz

- `MmapIndex::open(path, OpenMode)`: `Fast` prüft Header-CRC, Trailer-Magic und Dateilänge (O(1)); `Full` zusätzlich BLAKE3 über die Datei. `verify_integrity()` ist separat aufrufbar. Standard in `load_mmap` ist `Fast`; `Full` bei Wiederanlauf nach unsauberem Ende und in `doctor` (Engine-Vertrag, in `API.md` dokumentiert).
- Layout-Fehler werden typisiert gemeldet (`FormatError::{HeaderSize, DocIdWidth, OffsetOrder, SectionBounds}`) statt als `DocIdWidth` für alles.
- `durable::unlink_durable(path)`: `remove_file` + `sync_dir`; Fehler ⇒ `DurabilityState` vergiftet (`DurabilityPoisoned`), kein zweiter `fsync`. Einzige Stelle mit rohen Durability-Aufrufen bleibt `durable.rs` (V-06).
- `compact_or_unlink_disk_sync` ruft nur noch `save` + `load_mmap` bzw. `unlink_durable`; Reihenfolge Save → atomarer Rename → Re-Mmap → altes Mapping freigeben (§9.3 Windows: Datei gilt erst nach Freigabe der letzten Map als gelöscht).

### 3.9 Löschen

- **Retire (`delete`)**, zweiphasig (Entscheidung E-V1, §5.3): beim Commit wird der Knoten in `retired` mit `retired_seq` eingetragen; Vektor-Payload und Nachbarlisten bleiben, solange ein gepinnter Snapshot `< retired_seq` existiert. Beim letzten `unpin_snapshot`/`compact_seq_log` wird deterministisch genullt (Zeroize) und die Maske bleibt bis `compact()`.
- **Erase (`erase`/`on_gate`/`purge`)**: `on_gate` setzt Bits in `gated` (sofort unsichtbar, Snapshot-unabhängig); `purge` nullt sofort und überschreibt Nachbarlisten, `compact_or_unlink` entfernt physisch, danach `gated` leeren. Erase überschreibt MVCC (Regel 8 dokumentiert).
- **Reparatur**: `remove_batch(&[DocId])` — **ein** Scan über alle Knoten und Layer, Bitmap-Test auf die Löschmenge, 2-Hop-Backfill mit der Diversitätsheuristik für RAM-Knoten (Entry-Point-Nachfolge deterministisch: lebender Knoten höchster Ebene, kleinster Index). Mmap-Knoten sind unveränderlich: ihre eingehenden Kanten auf Gelöschte werden beim Suchen übersprungen und bei `compact()` im Serialisierungslauf mit 2-Hop-Backfill repariert (ein Pass über den ganzen Graphen).
- Zeroize-Umfang unverändert: `VectorData`, `pending_f32`, Arena-Nachbarlisten, `doc_id = DocId::MIN`.

### 3.10 Konfiguration

- `HnswConfig` mit privaten Feldern, `#[non_exhaustive]`, nur über `HnswConfigBuilder` (öffentliche Struct-Literale entfallen; `Default` bleibt).
- `validate()` (einzige Quelle, der Builder klemmt nicht mehr still, sondern liefert `Err`): `dimension ∈ 1..=65_536`, `m ∈ 4..=127`, `ef_construction ∈ m..=4000`, `ef_search ∈ 1..=4000`, `max_elements ∈ 1..=50_000_000`, Schwellwerte `0.0..=1.0` und endlich.
- `validation_error: Option<String>` in `HnswColdCore` entfällt (Konstruktoren sind fallibel).

---

## 4. Arbeitspakete

Regel 10: ein Paket = ein PR im angegebenen Datei-Scope. Jedes Paket beginnt mit roten Tests (Regel R-12: jedes neue Gate wird einmal absichtlich gebrochen, der rote Lauf steht im PR-Bericht).

```text
WP-V01 ──► WP-V02
   ├────► WP-V03
   └────► WP-V04 ──► WP-V05 ──► WP-V11
              ├────► WP-V06 ──┘
              └────► WP-V08 ──► WP-V09 ──► WP-V10 ──► WP-V12 ──► WP-V14
WP-V07 (parallel zu V04; nötig für V08/V09/V10)       WP-V13 (laufend, schließt vor V14)
```

### WP-V01 — Sicherheitsnetz: rote Tests, Lock-Rang-Wächter, Loom-Shim
- **Scope:** `src/sync.rs` (neu), `Cargo.toml`, `tests/` (neue Binaries `loom_graph`, `concurrency_stress`).
- **Schritte:**
  1. `crate::sync` mit Alias-Typen und Rang-Wächter (`RankedRwLock<const RANK: u8, T>`); alle bestehenden `parking_lot`-Verwendungen im Crate darauf umstellen (mechanisch, kein Verhaltenswechsel). Rang-Verletzungen aus V-15 zeigen sich als roter Debug-Test.
  2. Roter Test V-04 (Deadlock): Leser hält Read-Lock, Schreiber `write()` blockiert, Leser nimmt erneut `read()`; Zeitlimit 5 s ⇒ rot. Je Aufrufpfad `search_core` (mit geladenem mmap) und `search_adaptive_with_stats`.
  3. Roter Test V-02/V-01: `m = 128` ⇒ heute gültige Konfiguration und Suche ohne Nachbarn, Soll `InvalidInput`; paralleler Insert/Suche-Stresstest (Fehler `HNSW candidate node missing` oder Distanz `f32::MAX` ⇒ rot).
  4. Loom-Modell des Graphen (`loom_graph`, kleine Instanz: 3 Knoten, 1 Insert gegen 1 Suche) auf der echten `ReadView`-/Arena-Logik (läuft erst grün nach V03/V04; bis dahin `#[ignore]` mit Verweis).
  5. Ursachen der vier roten Tests aus §1.3 klären und in `KNOWLEDGE.md` eintragen (Test falsch vs. Produktcode falsch).
- **Gate:** `cargo test -p contextra-vector --locked` mit **genau** den erwarteten roten Tests; `cargo clippy --all-targets -D warnings`; Test-Binaries ≤ 8.

### WP-V02 — Durability und Mmap-Öffnung (V-06, V-14, rote Tests 1–3)
- **Scope:** `src/persistence/{durable,mmap,header}.rs`, `src/hnsw/types.rs` (`compact_or_unlink_disk_sync`), `tests/{durable_gate,mmap_malformed_data_test,mmap_neighbor_validation,persistence_mutation_matrix_test,durable_save}.rs`.
- **Schritte:**
  1. `durable::unlink_durable`, Poisoning bei Fehler; `compact_or_unlink_disk_sync` darauf umstellen; `durable_gate` grün ohne Test-Ausnahme.
  2. Crash-/Fault-Tests (Regel 4): Fehlerinjektion an `remove_file` und `sync_dir` ⇒ `DurabilityPoisoned`, kein zweiter `fsync`, alte Datei konsistent lesbar.
  3. `OpenMode::{Fast, Full}`, typisierte `FormatError`-Varianten, Header-Fallback-Kette `SIZE/84/76/64` durch Versionsfeld-basierte Größenwahl ersetzen.
  4. Mmap-Tests: Fixture nutzt `HnswHeader::SIZE` und berechnet den V4-Trailer nach Mutation neu (Hilfsfunktion `testkit::rewrite_trailer`); `open` weist Overflow/Out-of-Bounds mit `Err(Corrupt{..})` ab, bevor ein Slice gebildet wird.
- **Messung:** `bench open_100k_fast` (Gate: `Fast`-Öffnung ≤ 5 ms ohne Seitenfehler-Last, `Full` linear in Dateigröße, Wert wird protokolliert).
- **Gate:** `./scripts/verify.sh -p contextra-vector`; `durable_gate`, beide Mmap-Tests grün.

### WP-V03 — Transaktionale Insert-Publikation und Config-Härtung (V-01, V-02)
- **Scope:** `src/config.rs` (aus `hnsw/config.rs`), `src/hnsw/{insert.rs,arena.rs,batch.rs}`, Aufrufer in `vector_index_impl.rs`.
- **Schritte:** §3.10 umsetzen; `apply_insert` liefert `Result`; Reihenfolge nach §3.2 Regel 2; Rückgabe-Slot von `allocate_node` wird mit `ram_idx` verglichen (`Err(Index)` bei Abweichung); Fehlerpfad hinterlässt keinen Knoten (Rollback-Test mit Fehlerinjektion in `update_backlink`).
- **Tests:** `m ∈ {3,4,127,128,256}`; Slot-Konsistenz (`ram_idx` ↔ `doc_id`) nach Insert/Delete/Insert; Proptest „kein Leser sieht Backlink ohne Knoten" (Stress, 8 Threads).
- **Gate:** `./scripts/verify.sh -p contextra-vector`; `loom_graph` Insert-gegen-Suche grün.

### WP-V04 — `ReadView`, einheitliche Suche, Arena, Scratch (V-03, V-04, V-11, V-15–V-18, V-20)
- **Scope:** `src/hnsw/{view,scratch,search,arena}.rs`, `src/hnsw/{core_search,vector_index_impl}.rs` (Reduktion auf Adapter), `src/persistence/mmap.rs` (`MmapView`, `Neighbors`).
- **Schritte:**
  1. `ReadView` (Rang L3→L8), `MmapView` kapselt Zähler und Zugriff (die ≈ 25 Kopien entfallen).
  2. Arena als ein Lock, Zero-Copy-Leser `neighbors(ram_idx, layer) -> &[u32]`; Free-List/`alive`/Wiederverwendung **löschen**; `try_relink_pruned_neighbors` löschen.
  3. Eine `search`-Funktion (§3.3); die drei bisherigen Pfade werden Adapter; `snapshot_seq` gilt in **allen** Varianten.
  4. `SearchScratch`, `VisitedSet`; Telemetrie gesampelt; Warnungen gedrosselt.
  5. Fehlerpfade statt Sentinels und `unwrap_or_default()` (§3.3).
  6. Hybridzustand (V-17): Recall-Test mmap 10k + 2k RAM-Inserts (geclustert, Seed 42): Recall@10 der RAM-Dokumente ≥ 0,90; sonst Auto-Merge: `ram_nodes > max(1024, 10 % mmap)` ⇒ Hinweis `needs_merge` in `stats()` (Engine ruft `save`+`load_mmap`).
- **Tests:** Differentialtest alte vs. neue Suche auf identischen Daten (bis zur Löschung der alten Pfade in diesem PR als Orakel in einem Test-Modul), Deadlock-Tests aus V01 grün, `dhat`-Test (eigenes Binary `alloc_gate`): 0 Allokationen je Suche nach Warm-up (je Metrik, mit/ohne SQ8, mit Filter).
- **Gate:** `search_k10` (10k×128 geclustert) ohne Regression gegenüber dem Messlauf vor dem WP; `hnsw_search_concurrent` 8 Threads ≥ 5,5× von 1 Thread (R1); `loom_graph` vollständig grün.

### WP-V05 — `VisibilityMask` und Löschkette (V-05, V-08)
- **Scope:** `src/hnsw/visibility.rs`, `src/hnsw/types.rs` (`erased_docs` entfällt), `src/compat/{erasure,scanner}.rs`.
- **Schritte:**
  1. `VisibilityMask { retired: RoaringTreemap, gated: RoaringTreemap }` hinter L5, Suche prüft **beide** in einem Lock.
  2. `on_gate`: Dokument → Knotenindizes über `doc_to_node` (mmap-Dokumente über einen beim Laden aufgebauten `BTreeMap<DocId, u32>` — ersetzt die Linearscans), Bits setzen. Kein Klonen von Mengen.
  3. `purge`: Batch über alle Dokumente der Scheibe, **ein** Scan für Nullung und Backlink-Bereinigung, ohne `nodes.write()` über den Scan zu halten (Kopie der Ziel-Indizes, kurze Schreibabschnitte je Knotenblock ≤ 256 Knoten, `ReadView` zwischen den Blöcken freigeben).
  4. Nach Compact: `gated` leeren, `bytes_freed` aus Vorher/Nachher.
  5. `serialize_snapshot` filtert per Bitmap-Test (O(N)).
- **Tests:** 10 000 `erase`-Zyklen, Speicher beschränkt (kein Wachstum, `len()` der Masken); G1: nach `on_gate` liefert die Suche das Dokument nicht mehr (sofort); Canary-Bytes nach `purge` weder im RAM-Dump der Strukturen noch in der Datei; `HnswScanner::remaining() == 0`.
- **Gate:** `./scripts/verify.sh -p contextra-vector` + `cargo test -p contextra-engine --test tx_recovery_and_erasure --locked`.

### WP-V06 — Retire-Semantik und Snapshot-Sichtbarkeit (V-07, rot Test 4)
- **Scope:** `src/hnsw/{deletion,seq_log,commit}.rs`, Test 4 aus §1.3.
- **Schritte:** Entscheidung E-V1 umsetzen (§3.9); Nullung beim letzten Unpin; `seq_log` liefert `min_pinned_seq`; Test 4 bleibt inhaltlich bestehen (Snapshot 1 sieht gelöschte Dokumente) und wird grün. Errata-Entwurf E-V1 (§5.3) im selben PR in `docs/SPEC.md` Anhang A.
- **Tests:** Property-Test gegen Referenzmodell (Insert/Delete/Pin/Unpin/Search at seq); Zeroize-Test: nach letztem Unpin sind Payloads genullt; `erase` nullt trotz Pin sofort.
- **Gate:** `./scripts/verify.sh -p contextra-vector`.

### WP-V07 — Distanz und SQ8-ADC (V-12, V-21 Teil)
- **Scope:** `crates/contextra-simd` (neue Kernels, **separater PR**, Regel 10), `src/distance.rs`, `src/quantize/mod.rs`.
- **Schritte:**
  1. `contextra-simd`: `all_finite` fusioniert in `compute_distance`; `adc_dot_f32_u8`, `adc_l2sq_f32_u8` in Scalar/AVX2/AVX-512/NEON; Differentialtests gegen Scalar (inkl. Längen 0/1/15/16/17, Subnormals).
  2. `contextra-vector::distance::compute_distance` delegiert direkt; unfehlbare `u8`-Legacy-Wrapper und `ScalarKernel`/`DistanceKernel` löschen; Aufrufer auf `try_*`/`contextra_simd` migrieren.
  3. `AdcQuery` (§3.6); Cosine-Normierung beim Insert mit Header-Flag (Format ⇒ V10).
- **Gates (R1):** `compute_distance` (untrusted, 1536 d, alle Metriken) ≤ 1,2× `simd_auto`; ADC-Scan 20k×384 ≥ 2× schneller als der heutige skalare Pfad (Messung vor/nach im selben Bench).
- **Abhängigkeit:** Die Vector-Änderungen in Schritt 2/3 warten auf den `contextra-simd`-PR.

### WP-V08 — Filterausführung A/B/C (V-10)
- **Scope:** `src/hnsw/plan.rs`, `src/hnsw/acorn_filtered.rs`, `src/compat` (Adapter `DocFilter` für Port-Filter).
- **Schritte:** §3.4; Rückwärts-Scan löschen; Auffüllen bei zu wenigen Treffern; `DocFilter`-Implementierungen.
- **Tests:** Recall und Latenz je σ ∈ {0,1 %, 1 %, 5 %, 20 %, 50 %, 90 %}; Property-Test „Ergebnis ⊆ allowed"; Plan-Auswahl deterministisch (Test je Grenzwert).
- **Gate (R1):** gefilterte Suche 1 % ≤ 150 µs und Latenz monoton fallend mit kleinerer Selektivität (D-43/D-53).

### WP-V09 — Flat-Modus und Übergang (D-53)
- **Scope:** `src/flat/`, `src/engine.rs`, `compat/vector_index.rs` (Port-Impl auf `VectorEngine`).
- **Schritte:** §3.5; Übergangs-Job, Delta-Puffer, atomarer Tausch; Rückfall bei `compact()`.
- **Tests:** Flat-Recall = 1,0 gegen Brute-Force (ohne Rescoring-Grenze); Übergang unter Last (Inserts + Suchen während des Aufbaus, kein Treffer geht verloren, deterministisch bei fester Seed); Crash-Test beim Tausch (Regel 4).
- **Gate (R1):** Flat-Scan 20k×384 SQ8 + Rescoring p50 ≤ 1 ms (D-53).

### WP-V10 — Rescoring-Sidecar und Header V5 (V-13)
- **Scope:** `src/persistence/{header,mmap,node}.rs`, `src/hnsw/{search,save}.rs`, Fixtures.
- **Schritte:** §3.7; V2–V4 weiter lesbar; Migrationstest je Version; `stats.rescored`.
- **Tests:** Recall SQ8 mit Rescoring ≥ Recall f32 − 0,01 (geclustert); Datei-Roundtrip; Crash-Test beim Schreiben (Regel 4).
- **Gate:** Recall@10 geclustert 10k×128, `ef = 64`: ≥ 0,95 (D-43); keine Regression gegen `benchmarks/contextra-bench/baseline_recall.json` (Regel 6).

### WP-V11 — Batch-Löschung und Compact-Backfill (V-09, V-19)
- **Scope:** `src/hnsw/{delete,compact,rebuild}.rs`, `partial_rebuild.rs`.
- **Schritte:** §3.9 Reparatur; `rebuild_sync` liefert `RebuildOutcome::{Done, Suppressed{cooldown}}` statt `Err`; `partial-index-rebuild` unverändert opt-in (VETO-F02).
- **Gates (R1):** Recall@10 nach 50 % Löschung (geclustert 10k×128, `ef = 64`) ≥ 0,93 **ohne** Neuaufbau (SPEC §10.2); Löschung von 1 000 Dokumenten als Batch ≥ 20× schneller als 1 000 Einzellöschungen (vorher/nachher im selben Bench).

### WP-V12 — API-Konsolidierung und Rückbau (V-21, V-22)
- **Scope:** `src/{lib,contract,error,types}.rs`, `Cargo.toml`, `API.md`.
- **Schritte:** `contract.rs` und `GenericHnswIndex` löschen (Engine nutzt `ports::VectorIndex`); ein Fehler-Enum; leere Features entfernen; Dependencies auf Workspace-Versionen; Kopfkommentare bereinigen; `ahash`/`rand`-Verwendung gegen R-3 prüfen und entfernen, falls nur Hashing; `tokio` Dev-Features auf `rt,macros,test-util`.
- **Gate:** `rg -n "DiskANN|DistanceKernel|contextra-index" crates/contextra-vector` = 0; Workspace-`cargo check --all-targets`; `cargo tree` ohne neue interne Kanten; `cargo deny check`.

### WP-V13 — Mess- und Gate-Infrastruktur (laufend)
- **Scope:** `benches/`, `benches/common/datasets.rs`, `fuzz/`, `scripts/` (nur Aufrufe), CI.
- **Inhalt:**
  1. Datensätze nach D-38: Gauß-Mischung (64 Cluster, σ = 0,1, `Rng`-Seed 42, L2-normiert, Cosine) für 10k×128 und 100k×384; Brute-Force-Ground-Truth einmalig unter `target/bench-data/` gecacht. Zufallsdaten nur als `*_uniform` (Diagnose).
  2. Neue Benches: `hnsw_search_concurrent` (1/2/4/8 Threads), `flat_scan`, `open_fast_full`, `adc_kernels`, `filtered_by_selectivity`, `delete_batch`.
  3. `contention_bench` auf ≥ 8 dedizierten Kernen; Umbau auf `Arc<CoreSnapshot>` nur bei Reader-p99 > 1,5× (D-35).
  4. Fuzz: Manifest reparieren (V-24), Targets `fuzz_hnsw_persistence`, `hnsw_insert_search` + 60-s-Smoke; neues Target `mmap_open_bytes`.
  5. Miri-Lauf (`--features` ohne mmap) für `quantize`, `arena`, `visibility`.
- **Messregeln:** D-38 (Swap 0, CV < 15 %, kein Einzellauf); absolute Werte nur auf R1, sonst Verhältnisgates; jeder neue Gate-Test wird einmal absichtlich gebrochen (R-12).

### WP-V14 — Synchronisation und Abschluss
- **Scope:** `PLAN.md`, `TASKS.md`, `API.md`, `AGENTS.md` (Crate), `capabilities.toml`, `docs/SPEC.md` Anhang A.
- **Inhalt:** Dokumente 1:1 mit dem Code, Errata E-V1/E-V2 eingetragen, `capabilities.toml` ohne `contextra-crypto`/`contextra-sync` (0 Nutzungen) und ohne `diskann-index`, Evidenz unter `evidence/` abgelegt.

---

## 5. Entscheidungen

### 5.1 Technik

| ID | Entscheidung | Begründung |
| --- | --- | --- |
| **E-1** | Ein `ReadView` je Suche, Locks genau einmal in fester Reihenfolge | beseitigt rekursive Read-Locks (V-04) und Rangverletzungen (V-15) |
| **E-2** | Arena = ein Lock, Leser per Zero-Copy-Slice; Free-List entfällt | `free_node` ist toter Code; spart 3 von 4 Lock-Akquisitionen und alle Allokationen je Knoten |
| **E-3** | Reader-Contention-Umbau (`Arc<CoreSnapshot>`, Chunked-Payload-Arena) nur nach 8-Kern-Messung | D-35 |
| **E-4** | `VisibilityMask` mit Bitmaps statt `Arc<BTreeSet<DocId>>` | O(1)-Test in der Suche, kein Klonen, kein Leak |
| **E-5** | Rescoring über f32-Sidecar im Page-Cache, nicht im RAM | hält P2 (4× weniger RAM) und D-43 gleichzeitig |
| **E-6** | Cosine speichert normierte Vektoren (Header-Flag) | Distanz = ein Skalarprodukt, ADC ohne Normberechnung |
| **E-7** | Mmap-Knoten werden nie mutiert; Reparatur ihrer Kanten bei `compact()` im Serialisierungslauf | vereinfacht Nebenläufigkeit, hält Zero-Copy |
| **E-8** | `crate::sync` mit Loom-Shim statt Abhängigkeit auf `contextra-sync` | Ring-0-Klasse A bleibt ohne neue interne Kante (Regel 2) |
| **E-9** | `search_sync` als Kern, `async` nur Port-Adapter | Ring 0 ist `tokio`-frei; kein verstecktes Blockieren durch `spawn` |
| **E-10** | `contextra-mvcc` wird nicht eingebunden | erlaubt (SPEC §3.1), aber ohne Nutzen: Sichtbarkeit läuft über `seq_log`/`TxId` der Ports |

### 5.2 Verbindliche Gates (Zusammenfassung)

| Gate | Wert | Ort |
| --- | --- | --- |
| Recall@10 geclustert 10k×128, `ef = 64` | ≥ 0,95 | V10 |
| Recall@10 nach 50 % Löschung ohne Neuaufbau | ≥ 0,93 | V11 |
| `search_k10` 100k×384, p50 | ≤ 150 µs | V04/V13 (R1) |
| `hnsw_search_concurrent`, 8 Threads | ≥ 5,5× | V04 (R1, ≥ 8 Kerne) |
| Gefilterte Suche 1 % | ≤ 150 µs, monoton | V08 (R1) |
| Flat-Scan 20k×384 SQ8 + Rescoring, p50 | ≤ 1 ms | V09 (R1) |
| `compute_distance` untrusted 1536 d | ≤ 1,2× `simd_auto` | V07 (R1) |
| Allokationen je Suche (Steady State) | 0 | V04 (`alloc_gate`) |
| Deadlock-/Rangtests | 0 Verstöße | V01/V04 |
| `Fast`-Open 100k | ≤ 5 ms | V02 |
| Test-Binaries | ≤ 8 | alle |
| Kaltstart 100k Chunks bis erste Antwort | ≤ 1 s | V02/V09 (R1) |

Absolute Werte gelten nur auf R1 (SPEC §10.2); auf anderen Hosts nur Verhältnis- und Skalierungsgates.

### 5.3 Errata-Entwürfe (Regel 1)

- **E-V1 (SPEC §5.2):** „Nach dem Commit markiert der Vektorindex die Slots als gelöscht und überschreibt die Vektor-Slots im RAM mit Nullen" wird präzisiert zu: „… sobald kein gepinnter Snapshot mit `seq < commit_seq` existiert; `erase()` nullt sofort und hebt die Snapshot-Sichtbarkeit auf." Begründung: SPEC §5.2 verlangt gleichzeitig Sichtbarkeit für ältere Snapshots und Nullung (V-07). Beleg: Test 4 in §1.3.
- **E-V2 (`docs/SPEC.md` §8.3 / `API.md`):** `MmapIndex::open` kennt `Fast`/`Full`; der Engine-Vertrag fordert `Full` nach unsauberem Ende und in `doctor`.
- Beide Errata erfordern einen expliziten Beschluss (Regel 1 und Human-in-the-Loop) und sind bis dahin **Entwurf**; die WPs V06 und V02 enthalten sie als Teil des PR und können ohne Freigabe nicht gemergt werden.

---

## 6. Test- und Messbarkeitskonzept

| Ebene | Mittel | Inhalt |
| --- | --- | --- |
| Unit | `src/**/tests` | Arena, `VisitedSet`, `AdcQuery`, `VisibilityMask`, Header-Parser |
| Integration | `tests/integration.rs` (gebündelt) | Recall, Persistenz, Erasure, Determinismus |
| Eigenes Binary | `alloc_gate` | `dhat`, `#[global_allocator]` |
| Eigenes Binary | `concurrency_stress` | Insert/Suche/Delete/Save parallel, Zeitlimit |
| Eigenes Binary | `loom_graph`, `loom_quantizer_*` | echte Lock-Logik unter Loom |
| Property | `proptest` | Referenzmodell (Insert/Delete/Pin/Search), Distanz-Differential, Filter ⊆ allowed |
| Fault | `FaultVfs`/`fault-injection` | `unlink_durable`, Save, Tausch Flat→HNSW |
| Fuzz | `cargo fuzz` | Header, Mmap-Bytes, Insert/Search |
| Bench | `criterion` | §WP-V13, Gates §5.2 |

Test-Binaries: `integration`, `mmap_toctou_test`, `docid_128_hnsw`, `loom_quantizer_race_test`, `concurrency_quantizer_test`, `loom_graph`, `alloc_gate`, `concurrency_stress` = **8** (R-9-Grenze erreicht; neue Tests wandern in `integration`).

Gate je Paket: `./scripts/verify.sh -p contextra-vector` (+ `--nextest`), zusätzlich `cargo test --all-features`, `--no-default-features --features std`, `--features docid-128` mit Exit-Code 0.

## 7. Definition of Done

1. `cargo fmt --all --check`, `cargo clippy -p contextra-vector --all-targets -- -D warnings` (auch `--all-features`, `--no-default-features --features std`) grün.
2. `./scripts/verify.sh -p contextra-vector -p contextra-simd` Exit 0; 0 rote Tests; `rg -n "bincode|DiskANN|DistanceKernel" crates/contextra-vector` = 0.
3. Alle P0-Befunde (V-01–V-07, V-15) geschlossen, je mit rotem Test im Verlauf.
4. Gates aus §5.2 auf R1 gemessen und unter `evidence/` protokolliert; keine Baseline-Änderung ohne Messbeleg (Regel 6).
5. `API.md`, `PLAN.md`, `TASKS.md`, `AGENTS.md`, `capabilities.toml`, SPEC-Errata synchron.

## 8. Grenzen dieser Spezifikation

- Alle [C]-Befunde sind Codelesung am Basis-Commit; ihre Bestätigung ist der erste Schritt des jeweiligen WP.
- Nicht gelesen: `partial_rebuild.rs`, `compute_pool.rs`, `acorn/`, `seq_log.rs` im Detail, `fuzz/`, `benches/`. Sie sind in `WP-V04`, `WP-V06`, `WP-V08`, `WP-V13` im Scope und werden dort vor Änderung gelesen.
- Performance-Zahlen aus Rev. 9 stammen von älteren Commits und gelten als unbestätigt, bis `WP-V13` sie auf R1 neu misst.

## 9. Prüfvermerk 2026-12-04 (HEAD `218a3f80f` + Arbeitsverzeichnis)

### 9.1 Stand seit dem Basis-Commit

- Für `contextra-vector` besteht zwischen `e038727` und `218a3f80f` kein Code-Unterschied. `e038727` ist allerdings älter als das oben genannte Rev.-9-HEAD `7cf9fa82f`.
- `N9-VECTOR-1`: V-01 teilweise erledigt (`apply_insert` liefert `Result`, `m ≤ 127`, Publikation unter `nodes.write`). Offen: §3.10.
- `N9-VECTOR-2` (V-25): `layout_lock`, Rang nach `write_mutex`, vor `nodes`. Suchen halten sie lesend, Rebuild-Tausch und mmap-Laden/-Entfernen schreibend. Nicht rekursiv: ein Suchfilter darf nicht erneut in denselben Index suchen. §3.2 muss diesen Rang aufnehmen oder `ReadView` muss dieselbe Garantie geben.
- Test `hnsw::tests::test_rebuild_cannot_renumber_nodes_during_search` rot → grün; Lasttest `k02` 160 Läufe ohne `candidate node missing` (unveränderter HEAD: 87/160 rot). Die mmap-Pfade haben keinen eigenen Test.
- `verify.sh -p contextra-vector` Exit 101: Lib 83/83, Integration 150 grün, 5 rot (`durable_gate`, zwei Mmap-Tests, `proof_no_deadlock_concurrent_delete_search`, `k02`). Gates danach nicht gelaufen. `k02` scheitert jetzt an `Rebuild rate limited by backoff cooldown`; der Contention-Test ist einzeln 5/5 grün.

### 9.1a Nachtrag (HEAD `694efdd27` + Arbeitsverzeichnis): Gate grün

- `N9-VECTOR-3` (V-26) behoben: `search_filtered_internal` (auch `search_at`) bildet Kandidaten `< mmap_node_count` über `resolve_doc_id`/`resolve_dist` ab, RAM-Kandidaten über `index - mmap_node_count`. Test `test_filtered_search_resolves_mmap_and_ram_candidates` rot (`candidate node missing at index 5`) → grün.
- V-06 behoben (WP-V02 Schritt 1+2): `durable::unlink_durable`/`unlink_with` (`remove_file` → `sync_dir`, neuer Schritt `DurableStep::Remove`, vergiftet); `compact_or_unlink_disk_sync` prüft `is_poisoned` und ruft `observe`. Fehlerinjektion je Schritt (`unlink_fault_at_every_step_surfaces_and_poisons`). `durable_gate` grün ohne Ausnahme.
- WP-V02 Schritt 4: Mmap-Fixtures nutzen `HnswHeader::SIZE` (85 B); `corrupt_neighbor_id_is_skipped` berechnet die Trailer-Prüfsumme nach der Mutation neu, damit der Reader selbst prüft.
- `k02`: Der Commit mit 160 Löschungen startet bereits einen Hintergrund-Rebuild; der explizite Aufruf darf an der Abkühlzeit scheitern, wenn `rebuild_count() > 0`. Die eigentliche API-Frage (`RebuildOutcome::Suppressed` statt `Err`) bleibt in WP-V11.
- Contention-Test: kein Deadlock (12 parallele Instanzen unter Last liefen alle durch, 20–38 s). Zeitlimit umschließt jetzt nur die parallele Phase (60 s); das Setup mit 500 Debug-Inserts liegt außerhalb.
- Neuer Bench `hnsw_bench` Gruppe `hnsw_search_concurrent` (1/2/4/8 Threads, 10k×128 geclustert); Vorher/Nachher über `--save-baseline`/`--baseline`.
- `verify.sh -p contextra-vector` **Exit 0**: Lib 86/86, Integration 155/155, übrige Binaries grün. Nicht gelaufen: `--all-features`, `--features docid-128`, Loom, Miri, Fuzz.

### 9.1b Nachtrag: WP-V02 Schritt 3 (`OpenMode`, Headerlänge aus Versionsfeld)

- Rot zuerst: `tests/mmap_open_mode_test.rs` (9 Tests); 7 rot gegen die API-Hülle mit altem Verhalten. Befunde: V4-Datei mit `nodes_offset` innerhalb des Headers öffnete **erfolgreich**; historisches V2-Layout (76 B Felder + 4 B Füllung, Knoten ab 80) las NodeRecord-Bytes als `sq8_bias_variance`; Layoutfehler kamen als `Io`-Text.
- `HnswHeader::encoded_len`: V1 = 64, V2 = 84 bei `nodes_offset ≥ 84` sonst 76, V3 = 84, V4 = 85. Die Fallback-Kette `SIZE/84/76/64` ist entfernt; kürzere Datei ⇒ `Corrupt{Header, Truncated}`.
- `OpenMode::Fast` = Trailer-Rahmen (`verify_v3_trailer_frame`, O(1)); `Full` = zusätzlich BLAKE3. `open()` bleibt `Full`, `load_mmap` unverändert `Full`. Header-CRC aus §3 existiert im Format nicht; sie einzuführen wäre eine Formatänderung (Regel 3) und ist nicht Teil dieses Schritts.
- `validate_layout` vor jedem Slice: `HeaderSize` (Knoten im Header), `OffsetOrder` (`connections` vor Knotenende; V2/V3 weiterhin `DocIdWidth`), `SectionBounds` (Knoten, `connections`, Kalibrierung über Nutzdatenende).
- Messung `hnsw_bench` Gruppe `mmap_open` (synthetische V4-Datei 100k × 128 f32, 54 MB, Seitencache warm, Host-Last ≈ 5): `open_100k_fast` 49 µs (Gate ≤ 5 ms erfüllt), `open_100k_full` 65 ms ≈ 800 MiB/s. Linearität nur aus der Durchsatzzahl abgeleitet, nicht über mehrere Größen gemessen.

### 9.2 Korrekturbedarf an Rev. 10 (nur Stichproben geprüft)

- Bestätigt: V-04 (`search_adaptive_with_stats`), V-05 (Suche liest die Maske nicht), V-06 (rohes `sync_all`).
- §1.3 ergänzen: `k02` und der Contention-Timeout fehlen. Test 4 (`hnsw_rebuild_search_consistency`) war in unseren vollen Läufen nicht rot und taugt bis zur Reproduktion nicht als Beleg für E-V1.
- V-16: `free_node` wird von `zeroize_and_free_node` gerufen; erst dieses hat keinen Aufrufer.
- DoD `rg bincode` = 0 braucht einen Arbeitsschritt (Dev-Dependency, in zwei Tests genutzt).
- Das Gate von WP-V01 (erwartet rote Tests) widerspricht der Regel „fertig nur bei Exit 0“.
- Die Zuordnung der `V`-IDs zu den `WP-`/`N9-`IDs in `TASKS.md` fehlt.

