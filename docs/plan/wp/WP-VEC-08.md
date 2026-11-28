---
title: "WP-VEC-08 Teststruktur und CI-Gates (FND-VEC-09)"
kind: wp
status: offen
id: WP-VEC-08
verified_at: null
spec_basis: d9ebd1192
source: Vector-Spez.
---

# WP-VEC-08 — Teststruktur und CI-Gates (FND-VEC-09)

- **Umbenennen/Konsolidieren:** `campaign_j23_*`, `campaign_j24_*`, `campaign_j41_*`, `k02_*` nach Verhalten (`hnsw_insert_delete_search.rs`, `hnsw_snapshot_determinism.rs`, …). Dubletten-Paare (siehe FND-VEC-09) zusammenführen. Jede Datei bekommt einen Kommentar „Invariante: …“.
- **Crash-Harness:** Trait `FsOps` (create, write, sync, rename, dir\_sync) mit `RealFs` und `FaultFs`. `FaultFs` modelliert Stromausfall: Es hält pro Datei den zuletzt gesyncten Präfix vor und verwirft beim „Crash“ alles andere. Das Szenario läuft für alle Schreiber exhaustiv über jeden Fehlerpunkt und prüft INV-VEC-ATOMIC-1.
- **Format-Tests:** Bitflip- und Truncation-Matrix (bestehend: `persistence_mutation_matrix_test`, erweitern auf v3), Goldene Fixtures, Fuzz-Seeds.
- **Determinismus:** `hnsw_seed_determinism` und `k02_*` laufen mit festem Seed auf Linux/macOS, Ergebnis-Hashes als Golden-Files.
- **CI-Matrix (blockierend):**
  1. `cargo hack check --each-feature -p contextra-vector` und `--no-default-features --features std`
  2. `cargo clippy -p contextra-vector --all-features --all-targets -- -D warnings`
  3. `cargo test -p contextra-vector --all-features`
  4. `RUSTFLAGS="--cfg loom" cargo test -p contextra-vector --test loom_* --release`
  5. `cargo miri test` auf den reinen Parser-/Format-Modulen (ohne mmap)
  6. `cargo deny check`, `cargo mutants` für `persistence/` und `hnsw/deletion.rs` (Konfiguration `.cargo/mutants.toml` besteht)
  7. Fuzz Smoke-Run (60 s je Target)
  8. Doc-Tests inklusive README
