# Handoff `contextra-vector` (Stand 11.12.2026, 17:00)

Für den nächsten Bearbeiter, auch für mich selbst in einer neuen Sitzung. Maßgeblich bleiben `CLAUDE.md`, SPEC und Register sowie `PLAN.md`: §8 nennt die offenen Pakete, §13 die Reihenfolge, §15 das Protokoll mit Messwerten. Dieses Dokument ersetzt `UEBERGABE.md`.

## 1. Stand am HEAD

| Commit | WP | Inhalt in einem Satz |
| --- | --- | --- |
| `406738ab7` | 12 | `VectorReader` (`Clone`, `&self`, `Send + Sync`) / `VectorWriter` mit `PublishCell` (`RwLock<Arc<View>>`); `FlatIndex` seitenweise (`PAGE_SLOTS = 128`, `Arc<Page>` Copy-on-Write) |
| `3cdedbef2` | 13 | `VectorConfig { metric, flat_threshold, tail_limit, build_seed }`, `covered: u32` als Präfix, `InsertOutcome::TailFull` als Rückstau |
| `1fe045e42` | 14 | `plan_build` → `BuildJob::run(&AtomicBool)` → `publish_build` (`Published`/`Stale`); `retire` ohne Inline-Neuaufbau; `delete_sync` entfernt |
| `6ebacafd9` | 20 | F08 bestätigt (Recall 0,028) und behoben: SQ8-Kalibrierung je Vektor (`lo`, `step`, `Σc`, `‖x̂‖²`) |
| siehe `git log` | 22 | ACORN-1-Pre-Filter `HnswIndex::search_acorn` in `search_allowed_sync`; Rückfall nur bei Unterfüllung, Zähler `VectorStats::acorn_fallback_total` |
| `a285bc251` | 21 (teilweise) | Grobscan `u8`×`u8` über den SIMD-Kernel mit Zero-Point-Korrektur; `FlatScratch` + `search_into` ohne Allokationen |

Früher erledigt: WP-00, 01, 10a–c, 11 und B-10. Die Gates dazu stehen in `tests/arch` (`vec_wp*`).

**Grün geprüft (11.12.2026):**
- `fmt`
- `clippy --all-targets -D warnings`, mit und ohne Default-Features
- Zero-Panic-Clippy (`-F …`) auf `--lib`
- alle Tests des Crates
- Loom `loom_publish`
- `contextra-bench` check

**Rot, aber fremd:**
- Arch-Test `d94_from_wire_allowlist_gilt`
- `contextra-engine --all-targets`

Beides kommt von nicht committeten Engine-Änderungen anderer Sitzungen.

## 2. Architektur, die man kennen muss

- **Flat ist der Grundpfad.** Der HNSW deckt das Präfix `[0, covered)` ab, der Rest ist der Flat-Tail. Die Suche vereinigt beide Teile. Sichtbarkeit gibt es nur über `allowed: &RoaringBitmap`, Retire und Tombstones wirken nur auf die Graph-Buchführung.
- **Ein Schreiber, viele Leser.** `VectorWriter` hält den Arbeitsstand `work: View`. `publish()` tauscht einen `Arc` aus, Leser sehen den alten oder den neuen Stand, nie eine Mischung (Loom).
- **Aufbau:**
  - Der `BuildJob` hält einen Snapshot (geteilte Flat-Seiten und `retired`). Er macht kein I/O und ist deterministisch über `build_seed` (`layer_rng`).
  - `publish_build` lehnt mit `Stale` ab, wenn `generation` oder `rewrite_seq` nicht mehr passen. `rewrite_seq` zählt jeden Insert, der kein reines Anhängen ist.
  - Retires nach dem Planen werden beim Übernehmen nachgetragen.
- **Auslöser für `plan_build`:**
  - `len > flat_threshold` und `tail_len >= tail_limit/2`, oder
  - `hnsw.is_rebuild_required()` (20 % gelöscht).
  - Unterhalb von `flat_threshold` gibt es keinen Auto-Plan. Dafür gibt es `build_job(upto)`.
- **Fassade `VectorIndex`** (Tests, Benches, Beispiele):
  - `tail_limit = usize::MAX`;
  - `build_hnsw_upto(upto)` baut im Aufruf;
  - `delete` = `retire` plus synchroner Neuaufbau ab 20 %. Dieser Inline-Pfad ist für die Produktion nicht gedacht; die Engine plant den Aufbau.
- **Gefilterte Suche (`D-122`):**
  - (A) `|allowed| ≤ flat_threshold` oder kein Präfix: exakter Flat-Scan.
  - (B) `HnswIndex::search_acorn` (ACORN-1): nur erlaubte, lebende Knoten betreten Kandidaten- und Ergebnismenge; nicht erlaubte Nachbarn werden einmal je Anfrage 2-Hop aufgeklappt, Expansion ≤ `2·m`. Dazu exakter Tail-Scan.
  - Weniger als `min(k, |allowed ∩ Präfix|)` Treffer ⇒ Rückfall (A), Zähler `acorn_fallback_total`.
  - Messung (unter Last, 50k×384): ACORN schlägt Flat bei 20 %, verliert bei 5 % (2,1 vs. 0,66 ms). Die Umschaltgrenze misst `E-V3` (WP-51).
- **SQ8 im Flat-Pfad:**
  - Codes und Parameter gibt es nur im Speicher. Persistiert werden nur Roh-`f32`, deshalb gab es keine Formatänderung.
  - Schranke im Modulkopf von `src/flat.rs`; das Rescoring der Top `max(2k, 64)` macht die Rangfolge exakt.
  - Der HNSW hat weiter seinen eigenen `ScalarQuantizer` mit Drift-API. Das betrifft den Flat-Pfad nicht.

## 3. Nächste Schritte (Reihenfolge laut `PLAN` §13)

1. **WP-31:**
   - Backoff für `plan_build` über den `Clock`-Port (`ManualClock` im Test).
   - Baut auf WP-14 auf, ohne neue Mechanik.
2. **WP-30:**
   - `rebuild_sync` und `is_rebuild_required` im `HnswIndex` aufräumen; Reparatur nach `D-122`.
   - `deletion_ghost_pointer_proptest` reaktivieren.
3. **WP-23, WP-24, Rest von WP-21:**
   - Bei WP-21 fehlt der Block-Scan über `allowed ∩ present`: Die Iteration mit `page_of` je Slot kostet allein etwa 0,24 ms bei 20k.
   - B-8 auf R1 messen und in `evidence/` ablegen.
4. **WP-32** (`compact_into`, Zeroize).
5. **Blockiert durch Rückfragen:**
   - WP-40…44 brauchen E-3 (Vektor-Segment in `CSG2`).
   - WP-50 braucht E-4 (Quelle der Embedding-Fixture).

## 4. Messwerte (Entwicklerrechner, 8 Kerne, **unter Fremdlast: Load 14…38**)

| Messung | Wert | Anmerkung |
| --- | --- | --- |
| Insert-p99 10k → 100k (d = 384) | 90 → 116 µs, Faktor 1,29 | Grenze 1,5×, Einzellauf |
| Flat 20k×384, k = 10, vor WP-20 | p50 5,5 ms | Codes mit Versatz (falsch) |
| Flat nach WP-20, f32×u8 mit 8 Lanes | 3,0…3,3 ms | |
| `flat_sq8_k10/20000` nach WP-21 (Criterion) | 3,0 ms (CI 2,8…3,2) | B-8-Ziel ≤ 1 ms auf R1 **nicht nachgewiesen** |
| Der u8-Kernel allein, 20k Skalarprodukte | ≈ 1,7 ms | unter Last; der Rechner hat kein AVX-512 |

`flat_20k_384_scratch` ist unter der Last abgebrochen; es gibt noch keinen Wert. Absolute Zahlen nur auf einem ruhigen Rechner bzw. auf R1 vergleichen.

## 5. Notizen für mich selbst

- **Build-Umgebung:** `/tmp` war voll. Vom Repo-Root aus immer mit diesen Variablen bauen:
  - `TMPDIR=$PWD/target-vec/tmp CARGO_TARGET_DIR=target-vec`
  - Für Loom: `RUSTFLAGS="--cfg contextra_loom" CARGO_TARGET_DIR=target-loom-vec cargo test -p contextra-vector --release --test loom_publish`
- **`perf` liefert hier keine Daten** (leere `perf.data`). Teilmessungen macht man mit einem temporären Beispiel in `examples/tmp_*.rs` und löscht es danach.
- **Commits:** Nur eigene Dateien explizit per `git add <pfad>` aufnehmen. Im Arbeitsbaum liegen fremde Änderungen (graph, store, `Cargo.lock`, `capabilities.toml`).
  - Einmal habe ich `git stash push -- src/flat.rs` für eine Vorher-Messung benutzt. Das ging gut, ist aber riskant; künftig die alte Fassung per `git show HEAD:… > tmp` vergleichen.
- **Tests:** Neue Testdateien brauchen einen `[[test]]`-Eintrag in `Cargo.toml` (`autotests = false`, `registration_gate` prüft das).
- **Allokationstests:** Nach dem Muster `tests/flat_alloc.rs` bauen: zählender `GlobalAlloc`, `#![allow(unsafe_code)]` nur im Test-Binary, genau ein Test je Binary.
- **Clippy:** In Produktionscode ist `.ok()` gesperrt. Casts brauchen `#[allow(clippy::cast_…)]` direkt am `let`; das ist nicht von `-F` betroffen.
- **Insert-Ergebnis:** `InsertOutcome` ist `#[must_use]`. In Tests mit `assert_eq!(…, InsertOutcome::Inserted)` prüfen, `PublishOutcome` ebenso.

## 6. Fallstricke (übernommen aus `UEBERGABE.md`, weiter gültig)

- **Parallele Sitzungen:** Dateien in `contextra-graph`, `contextra-store` und `contextra-engine` nicht anfassen.
- **Determinismus:**
  - Gleichstände über `(distance, slot)` auflösen.
  - Zufall nur über `SeededRng`/`layer_rng`; der Goldtest `layer_rng_folge_unveraendert` muss bitgleich bleiben.
- **Plattenformat:** Format des HNSW-Snapshots (u. a. `doc_id` als u64 im Node-Record) erst nach E-3 ändern.
- **Rebuilds plant die Engine (E-2):** Kein Test darf nach `commit` auf einen Rebuild warten; sonst hängt die Suite (B-10).
- **API-Fläche:** Sie ist noch zu groß (≈ 260 `pub fn`). Der Abbau kommt in WP-53, nicht nebenbei.
- **Große Dateien:** `hnsw/core_rebuild.rs` (≈ 1 700 Zeilen) und `hnsw/types.rs` (≈ 1 100 Zeilen) werden mit WP-30/31 aufgeteilt.

## 7. Prüfbefehle

```sh
export TMPDIR=$PWD/target-vec/tmp CARGO_TARGET_DIR=target-vec   # vom Repo-Root
cargo fmt -p contextra-vector -- --check
cargo clippy -p contextra-vector --all-targets --locked -- -D warnings
cargo clippy -p contextra-vector --all-targets --no-default-features --locked -- -D warnings
cargo clippy -p contextra-vector --lib --locked -- -F clippy::unwrap_used -F clippy::expect_used -F clippy::panic -F clippy::indexing_slicing -F clippy::todo -F clippy::unimplemented -F clippy::unreachable
cargo test -p contextra-vector --locked -q
cargo test -p contextra-arch-tests --locked -q vec_wp
cargo bench -p contextra-vector --bench hnsw_bench -- flat   # nur auf ruhigem Rechner
```
