# Übergabe `contextra-vector` (Stand 11.12.2026)

Für die nächsten Implementierer. Maßgeblich bleiben `PLAN.md` (§8 Arbeitspakete, §10 Entscheidungsfragen, §15 Protokoll) und `CLAUDE.md`. Dieses Dokument ersetzt sie nicht. Es fasst zusammen, wo der Crate steht und was man wissen muss, bevor man weitermacht.

## 1. Erledigt

| WP | Ergebnis | Gate (Arch bzw. Test) |
| --- | --- | --- |
| 00 | Tests reaktiviert, Registrierungs-Gate | `tests/registration_gate.rs` |
| 01 | Kein `#[allow]` und keine Wanduhr im Produktionscode | `vec_wp01_kein_allow_im_produktionscode` |
| 10a/b | Port-Typen aus `contextra_ports` und `contextra_types`. Index-IDs sind `ChunkSlot` (u32). | `vec_wp10_no_local_port_types` |
| 10c | Dichte `SlotTable` (`hnsw/slot_table.rs`) statt `BTreeMap`. Die Wachstumsgrenze `MAX_SLOT_GAP` = 2^20 wird vor jeder Mutation geprüft. | `test_far_slot_rejected_before_mutation` |
| 11 | Der Kern ist synchron (kein `async`, `.await` oder `block_on`). `ComputePool` ist entfernt (E-2). `staging` gibt es nur noch unter `cfg(test)`. | `vec_wp11_kein_async_im_kern` und Rot-Probe |
| B-10 | `test_hnsw_rebuild_exponential_backoff_and_alarm` hing endlos: Er wartete auf den nach WP-11 entfernten Hintergrund-Rebuild. Prüft jetzt „Commit startet keinen Rebuild“ (E-2). Suite in ≈ 30 s grün. | `d30be6a5f` |

Jedes Gate liegt in `tests/arch/src/lib.rs` (Prüffunktion) und in `tests/arch/tests/arch.rs` (Test plus Rot-Probe).

## 2. Nächste Schritte (Reihenfolge laut Auftrag)

1. **WP-12** `VectorReader`/`VectorWriter` mit atomarer Veröffentlichung. Vor dem Start **Rückfrage K-2** an den Nutzer. Dabei die Staging-Testschicht (`hnsw/staging.rs`, `tx_buffer`, Test-Shim `vector_index_impl.rs`) ganz entfernen.
2. **WP-13**: Tail-Grenze und Backpressure. Vor dem Start **Rückfrage E-5** (wo die Konfiguration liegt).
3. Danach in dieser Reihenfolge: **WP-14**, **WP-22**, **WP-31**, **WP-30** (vor dem Start **Rückfrage E-1**), **WP-32a**, **WP-23**, **WP-24** (vor dem Start **Rückfrage E-6**).
4. WP-20 kommt vor jeder Flat-Messung. Welle 4 (Persistenz, E-3) wartet, bis K-1 geklärt ist. WP-53 kommt ganz zuletzt.

## 3. Offene Punkte

- Es gibt 260 `pub fn` in `src`. Das Zwischenziel aus WP-11 (≤ 200) ist nicht erreicht und wird mit dem API-Abbau in WP-12 und WP-53 nachgeholt.
- `tokio` in den dev-dependencies ist noch zu prüfen. `src` braucht es nicht mehr. Tests und Benches sind noch nicht geprüft.
- `contextra-ports` hat noch einen eigenen Default `trigger_rebuild_async`. Dieser gehört nicht zu diesem Crate und wird über die Ports-`PLAN.md` geklärt.
- `hnsw/core_rebuild.rs` (≈ 1 700 Zeilen) und `hnsw/types.rs` (≈ 1 100 Zeilen) sind zu groß. Sie werden zusammen mit WP-12 und WP-14 aufgeteilt, nicht nebenbei.

## 4. Fallstricke

- **Parallele Sitzungen:** An `contextra-graph` und `contextra-store` arbeiten andere Sitzungen. Deren Dateien nicht anfassen.
  - Nur mit expliziten Pfaden committen: `git commit -- <pfade>`.
  - **Nie `git stash`.** Fremde Stashes nicht löschen.
- **Clippy:** Mit `-D` statt `-F` laufen lassen. Mit `-F` scheitert der Lauf schon in den Abhängigkeiten. Ausnahmen nur über `#[expect(…, reason = "…")]`.
- **Produktionscode:** `.ok()` ist verboten. Stattdessen `match` oder typisierte Fehler verwenden.
- **Determinismus:**
  - Gleichstände deterministisch auflösen.
  - Zufall nur über `SeededRng` (`layer_rng`). Der Goldtest `layer_rng_folge_unveraendert` muss bitgleich bleiben.
- **Plattenformat:** `doc_id` steht als u64 im Node-Record. Änderungen am Format (VSEG v2) sind erst nach E-3 erlaubt.
- **Rebuilds plant die Engine (E-2):** Kein Test darf auf einen Rebuild nach `commit` warten; sonst hängt die Suite (B-10).
- **Vorher kaputt, nicht durch Vector verursacht:** Tests von mcp, bench und engine, fmt und clippy von graph sowie `docs_consistency`.

## 5. Prüfbefehle

```sh
cargo fmt --all -- --check
cargo clippy -p contextra-vector --all-targets --locked -- -D warnings
cargo clippy -p contextra-vector --lib --locked -- -D clippy::unwrap_used -D clippy::expect_used -D clippy::panic -D clippy::indexing_slicing -D clippy::todo -D clippy::unimplemented -D clippy::unreachable
cargo test -p contextra-vector --locked -q
cargo test -p contextra-arch-tests --locked -q vec_wp
```
