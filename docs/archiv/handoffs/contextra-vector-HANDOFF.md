# Handoff `contextra-vector` (Stand 12.12.2026)

Für den Nachfolger in einer neuen Sitzung. Maßgeblich bleiben `CLAUDE.md`, SPEC, Register und `PLAN.md` (§13 Reihenfolge, §15 Protokoll). Auftrag: `contextra-vector` (Ring 0, Klasse A) produktionsreif machen. Er ist **nicht** abgeschlossen.

## 1. Erledigt und gepusht

| Commit | Paket | Inhalt |
| --- | --- | --- |
| `728316880` | V0, H1 | `D-43`: effektives `ef = max(ef, 2·k)`; Recall-Gate auf geclusterter Fixture (`tests/hnsw_recall_probe.rs`, nur Release) |
| `fa0a007eb` | G-05 | `retire` verändert den veröffentlichten Graphen nicht mehr (`I-VEC-6`) |
| `255f91dac` | G-05 | Loom `L-VEC-2` (`tests/loom_publish.rs`), `deletion_ghost_pointer_proptest` (`tests/retire.rs`) |
| `b61d7c3ca` | WP-24 (Teil) | `k = 0`, `k > MAX_SEARCH_K`, NaN/Inf ⇒ `InvalidInput`; falsche Dimension ⇒ `DimensionMismatch` |

Messwerte: D-43-Gate (10k×128, `ef=64`) Recall@10 = 1,0000; Rot-Probe mit `m: 1` = 0,0150. `G-01` ist widerlegt: `hnswlib` ist auf denselben Zufallsdaten ähnlich schwach (`evidence/2026-12-12-hnsw-recall/`). Zufallsdaten sind Diagnose, nie Gate. Latenz und Durchsatz wurden nicht gemessen.

**Nicht geprüft:** `cargo deny check`, `cargo test --workspace`, Workspace-`clippy`. Nach den Änderungen an Löschschwelle und Anfrageprüfung liefen `engine`-Tests und `tests/arch` nicht erneut.

## 2. Heutiges Verhalten

- Sichtbarkeit regelt auf Flat- und HNSW-Pfad allein `allowed`. `retire` ist reine Buchführung; `retire_sync` gibt es nur noch für Graph-Tests (`cfg(test)`).
- `plan_build` plant, wenn der Tail `>= tail_limit/2` oberhalb von `flat_threshold` liegt oder `retired_in_graph >= 20 %` der Graphknoten ist. `HnswIndex::is_rebuild_required` (Konnektivität, Quantizer-Drift) wertet der Writer nicht mehr aus.
- `BuildJob` lässt beim Planen zurückgezogene Slots weg. Retires während des Aufbaus bleiben als Knoten im neuen Graphen und zählen für die Schwelle.
- `VectorIndex::delete` = `retire`, ohne Neuaufbau im Aufruf.
- `RECALL_EF_FLOOR = 800` bleibt absichtlich, bis eine echte Embedding-Fixture vorliegt (E-4).

## 3. Offen

Reihenfolge: Sperrtabelle (`G-06`), WP-23, Rest WP-24/WP-21 und `G-08` (`SearchHit`, braucht `engine`), `G-04` + WP-32, `G-03`, `G-07`, `G-10`, Vorarbeit `G-02` (eine SQ8-Formel mit `store/src/csg2.rs`, Golden-Test), `G-09`, `G-11`, `G-12`, WP-40…44 (erst nach E-3), WP-50…53.

Befunde:

- **Engine-Kante:** `candidate_k = 4·k` überschreitet `MAX_SEARCH_K` ab `k > 2500`; das Vektorsignal degradiert dann. Die Engine soll begrenzen. `MAX_SEARCH_K` ist in `vector`/`text` (10 000) und `types` (1 000) verschieden. Noch nicht in `docs/fehlerinventar.md`.
- **`target-vec/` ist versioniert** (REPO-01, über 11 000 Dateien). Nie dorthin bauen.
- `PLAN.md` §14 behauptet, `engine/src` nutze `contextra_vector` nicht; das ist falsch (`G-12`).
- `PLAN.md` §3 ist nur teilweise nachgezogen.

## 4. Offene Rückfragen an den Nutzer (noch keine Antwort)

1. **E-1:** Bereits so umgesetzt (Sichtbarkeit nur über `allowed`, keine Nachbarreparatur beim `retire`). Die Zustimmung und der Eintrag in `D-122` fehlen.
2. **E-3:** Persistenzformat. Empfehlung: `VSEG` streichen. Blockiert WP-40…44.
3. **E-4:** Quelle und Lizenz der Embedding-Fixture.
4. **REPO-01:** `git rm --cached` für `target-vec/` und `.gitignore` ergänzen.

Später nötig: Gate-Werte nach `G-01`, `mutants-guarantees.toml`, `capabilities.toml` (`flat-scan`, `retire-repair`, `build-job`), Workspace-Versionspins.

## 5. Arbeitsweise und Fallstricke

- Parallele Sitzungen arbeiten in `store`, `engine`, `text`, `docs/fehlerinventar.md` und `Cargo.lock`. Nur eigene Dateien per `git add <pfad>` aufnehmen; `git status` vorher lesen.
- Neue Testdateien brauchen `[[test]]` in `Cargo.toml` (`autotests = false`).
- Determinismus: Gleichstände über `(distance, slot)`, Zufall nur über `SeededRng`/`layer_rng`.
- Format des HNSW-Snapshots erst nach E-3 ändern.
- Eine Deny-Regel verbietet `cp` aus `target/`.
- Diagnosen des Language Servers zu `engine`/`text` waren teils veraltet; mit `cargo` gegenprüfen.

## 6. Prüfbefehle (vom Repo-Root)

```sh
export TMPDIR=$PWD/target/vec/tmp CARGO_TARGET_DIR=target/vec
cargo fmt -p contextra-vector -- --check
cargo clippy -p contextra-vector --all-targets --locked -- -D warnings
cargo clippy -p contextra-vector --all-targets --no-default-features --locked -- -D warnings
cargo clippy -p contextra-vector --lib --locked -- -F clippy::unwrap_used -F clippy::expect_used -F clippy::panic -F clippy::indexing_slicing -F clippy::todo -F clippy::unimplemented -F clippy::unreachable
cargo test -p contextra-vector --locked
cargo test -p contextra-vector --release --locked --test hnsw_recall_probe
RUSTFLAGS="--cfg contextra_loom" CARGO_TARGET_DIR=target/loom-vec cargo test -p contextra-vector --release --locked --test loom_publish
cargo test -p contextra-engine --locked
cargo test -p contextra-arch-tests --locked
```
