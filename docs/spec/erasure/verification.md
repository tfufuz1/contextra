---
title: "Löschkette: Abnahme und Gates"
kind: spec
status: normativ
source: MSA v2.0 §5.8, §8.2
---

### 5.8 Abnahme und Tests der Löschkette

**Globale DoD.** (1) Jede Invariante I-1…I-12 hat einen rot werdenden Test; Mutationstests über `mutants-guarantees.toml`. (2) Crash-Matrix CP-1…CP-18 (`03` §9) und CP-19…CP-30 (`14` §5) über `CrashVfs`: nach `accept`, Gate-Intent, Layer-Seiteneffekt ohne Fortschritt, Ledger ohne `Sealed`, Floor-Aufbau, WAL-Schnitt, Verifikation, Ledger-Torn-Tail, Wurzel-Erstanlage, Layer-Datei-Rewrite, Checkpoint-Halbzustand, zweiter Crash in Recovery. (3) Loom (`loom_erasure`): Schreiber ∥ Gate-Veröffentlichung, `complete` ∥ Lese-Epoche, Layer-`purge` ∥ `restore_checkpoint`. (4) Canary `T-DEL-1` (`crates/contextra/tests/deletion_e2e.rs`): eindeutige Bytefolge schreiben, `erase(Document)`, alle Dateien durchsuchen, 0 Treffer, in **Klartext- und verschlüsseltem WAL-Modus**. (5) Leerlauf-CPU des Workers 0; Lesepfad ohne aktive Gates = ein Acquire-Load. (6) Matrix §5.7 Zeilen 1–16 geschlossen. (7) Gates G-1…G-9 grün, Baseline ohne Eintrag für `engine/src/erasure/`. (8) Ohne Pflicht-Layer nie `purged = true`.

**Neue Rot-Grün-Tests (`14` §6):** `TST-DRV-ORDER-1`, `-FAIL-1`, `-FAIL-2`, `-RESET-1`, `-GATEERR-1`, `-SCHED-1` · `TST-ENG-WIRE-1`, `-NOTREADY-1`, `-ID-1` · `TST-JRN-ENC-1` · `TST-STORE-WIT-1`, `-WIT-2` · `TST-STORE-ROOT-1…5` · `TST-CKPT-RESTORE-3` · `TST-OBS-REPLAY-1` · `TST-GATES-ENC-1`. Treibertests laufen gegen `MockErasureKernel` **und** den echten `StoreErasureKernel` (Differential-Test `TST-MODEL-DIFF-1`).

---

### 8.2 Erasure-Gates G-1 … G-9

G-1 kein `block_on` in Erase/Purge · G-2 kein `let _ =`, `unwrap_or_default()`, `.ok();` (Ausnahme nur `// gate-allow: G-2 <Begründung>`; Pfade: Löschpfade plus `crypto/src/dek.rs`) · G-3 `instrument` ohne `skip` bei `id`/`key`/`target` (`crates/*/src/*`) · G-4 kein `std::fs`/`tokio::fs` in `store/src/erasure/`, `engine/src/erasure/` und den neuen Layer-Dateien (Ausnahme DEC-012) · G-5 kein `Instant::now`/`SystemTime::now`/`HashMap`/`HashSet` in Löschpfaden · G-6 `ReadGate` ohne Default-Methoden · **G-7** kein `tokio::spawn` ohne `TaskTracker` in `engine/src/erasure/` · **G-8** `Result` von `fail`/`record_layer`/`on_gate` nicht verworfen · **G-9** kein `_ =>` in den Encodern von `store/src/erasure/journal.rs`. Jedes Gate hat einen Rot- und einen Grün-Test.

**Ratsche** `tools/erasure_gates_baseline.txt` (Stand HEAD, 9 Einträge): G-2 `crypto/dek.rs` 1, `engine/erasure/driver.rs` 5, `engine/erasure/mod.rs` 1; G-3 `insert.rs` 5, `kv.rs` 3, `read.rs` 2, `update.rs` 1, `contextra_impl/crud.rs` 10, `text/inverted/index_struct.rs` 1 (zusammen 22). Sie darf **nur schrumpfen**: mehr Verstöße ⇒ Fehler, weniger ⇒ Eintrag senken. `dek.rs` ist laut `14` FND-ERA-40 behoben, steht aber noch in der Baseline: `python3 tools/erasure_gates.py` ausführen und angleichen.
