# PLAN.md — `contextra-ingest` (Rückbau- & Migrationsspezifikation)

> Stand: 2026-12-01 · HEAD: 7c4f50b80 · Normative Basis: docs/SPEC.md (MSA v3.2, E-34), docs/ENTSCHEIDUNGEN.md (Rev. 6), TASKS.md · STATUS: DECOMMISSIONING / AUFLÖSUNG
> Entscheidungen `DEC-xx` → `SPEC.md` §1 · Live-Status → `STATUS.md`.

---

## §1 Verifizierte Ist-Baseline (HEAD `7c4f50b80`)

- **LOC-Inventar (gemessen via `wc -l`):**
  - `src/**/*.rs`: **21.039 LOC** (identisch zu `docs/SPEC.md` §3.2 Nr. 1 & `D-32`):
    - `src/formats/` (10 Formatfamilien: `docx`, `email`, `odf`, `ole`, `pdf`, `pptx`, `sheets`, `structured`, `text`, `web`): **11.741 LOC**
    - `src/chunking/` (`prose/`, `tabular/`, `paged/`, `email/`, `structured/`, `common.rs`, `config.rs`, `fallback.rs`, `meta.rs`, `stubs.rs`, `types.rs`): **5.839 LOC**
    - `src/safe/` (`archive.rs`, `opc.rs`, `xml.rs`, `mod.rs`): **1.029 LOC**
    - `src/detect/` (`mod.rs`): **768 LOC**
    - Top-Level `src/*.rs` (`canonical.rs` 323, `ir.rs` 253, `format.rs` 250, `extractor.rs` 223, `pipeline.rs` 177, `registry.rs` 164, `error.rs` 106, `limits.rs` 94, `fuzz_support.rs` 37, `lib.rs` 35): **1.662 LOC**
  - `tests/**/*.rs`: **8.269 LOC** (28 Rust-Dateien inkl. Support-Module + Fixtures).
  - `benches/bm_ingest.rs` (118 LOC) + `examples/extract_and_chunk.rs` (71 LOC) + `fuzz/fuzz_targets/*.rs` (14 Targets, 295 LOC) = **484 LOC**.
  - **Rust-Dateien gesamt:** **29.792 LOC** (insgesamt 142 Dateien in `crates/contextra-ingest/`).
- **Build-Status (`B-04`):**
  - Kompiliert am HEAD `7c4f50b80` **nicht**. `crates/contextra-ingest/Cargo.toml` deklariert 12+ optionale bzw. Dev-Parser-Dependencies über `{ workspace = true }` (`zip`, `quick-xml`, `encoding_rs`, `html5ever`, `markup5ever_rcdom`, `calamine`, `csv`, `lopdf`, `cfb`, `mail-parser`, `yaml-rust2`, `toml`, sowie `unicode-segmentation`), die in Root-`Cargo.toml` `[workspace.dependencies]` nicht vorhanden sind (`B-04`).
  - Das Crate ist am HEAD **weder** in Root-`Cargo.toml` (`members` / `default-members`) **noch** in `capabilities.toml` eingetragen.
- **Workspace-Abhängige (verifiziert via `rg "contextra[-_]ingest"`):**
  - **0 Treffer** in `Cargo.toml`, `capabilities.toml`, `deny.toml`, `crates/**` (außerhalb `crates/contextra-ingest/**`), `benchmarks/**`, `tests/**`, `tools/**` und `.github/**`.

---

## §2 Rückbau- & Migrationsmatrix

| Modul / Pfad (`crates/contextra-ingest/`) | LOC | Schicksal | Ziel / Begründung (`D-32`, `B-04`, `R0.3b`) |
|---|---|---|---|
| `src/chunking/` (`prose/`, `common.rs`, `types.rs`, `config.rs`, `meta.rs`, `fallback.rs`, `paged/`, `tabular/`, `structured/`, `email/`, `stubs.rs`) | 5.839 | **Funktional abgelöst durch Neuentwicklung in `crates/contextra`** | Die Alt-Implementierung entfällt komplett; als schlanker Ersatz entsteht ein deterministischer **UTF-8-/Markdown-/Code-Chunker (`<= 300 LOC`) direkt in `crates/contextra/src/chunker.rs`** ohne externe Parser-Dependencies und ohne Slice-Indexierung (`D-32`, `crates/contextra/PLAN.md` `WP-03`). |
| `src/formats/**` (`pdf`, `ole`, `docx`, `pptx`, `odf`, `sheets`, `web`, `email`, `structured`, `text`) | 11.741 | **Ersatzlos gelöscht** | Schweres Office-/PDF-/HTML-/E-Mail-Parsing entfällt zugunsten wartbarem Soloentwickler-Scope (`D-32`, `B-04`). |
| `src/safe/**` (`archive.rs`, `opc.rs`, `xml.rs`, `mod.rs`) | 1.029 | **Ersatzlos gelöscht** | Zip-/XML-Container-Guards ohne Format-Parser ungenutzt (`D-32`). |
| `src/detect/mod.rs` | 768 | **Ersatzlos gelöscht** | Magic-Byte-/Format-Erkennung entfällt (`D-32`). |
| `src/{lib,error,limits,format,ir,extractor,registry,pipeline,canonical,fuzz_support}.rs` | 1.662 | **Ersatzlos gelöscht** | Pipeline-/IR-/Registry-Gerüst hat 0 Konsumenten (`D-32`). |
| `tests/**`, `benches/bm_ingest.rs`, `examples/extract_and_chunk.rs`, `fuzz/**`, `Cargo.toml`, `DEAD_CODE_INVENTORY.md`, Doku | 8.753+ | **Ersatzlos gelöscht** | Vollständige Bereinigung des verwaisten Verzeichnisses in `WP R0.3b`. |

---

## §3 Vorbedingungen & Cross-Crate-Abhängigkeiten

1. **Abhängigkeit in `TASKS.md` (`R0.3b`):** Hängt formal von `R0.2` ab (kein technischer Blocker in anderen Crates, da `0` Workspace-Abhängige und nicht in Root-`Cargo.toml` `members` gelistet).
2. **Kein Blockieren des `contextra`-Chunkers:** Der Ersatz-Chunker (`<= 300 LOC`, UTF-8/Markdown/Code) wird unabhängig direkt in `crates/contextra/src/chunker.rs` (`crates/contextra/PLAN.md` `WP-03`) gebaut und übernimmt weder Code noch Dependencies aus `crates/contextra-ingest/`.
3. **Abgrenzung innerhalb `D-32`:** Von den drei ehemals verwaisten Crates wird **nur** `crates/contextra-ingest/` entfernt; `crates/contextra-infer-ollama/` und `crates/contextra-infer-onnx/` bleiben erhalten und werden in `R3.1` in Root-`Cargo.toml` und `capabilities.toml` integriert.
4. **Auflösung von Blocker `B-04`:** Mit `git rm -r crates/contextra-ingest/` (zusammen mit der `diskann`-Entfernung in `R0.3b`) wird der `B-04`-Build-Bruch endgültig aus dem Repository entfernt.

---

## §4 Chirurgische Arbeitspakete (`WP-xx`)

### `WP-ING-01` — Vollständiger Rückbau von `crates/contextra-ingest/` (`TASKS.md`: `R0.3b` / `D-32` / `B-04`)
- **Depends on:** `R0.2` · **Unblocks:** `R1.1` (bereinigtes Repository für Fundament-Phase)
- **Scope:**
  - **Delete:** `crates/contextra-ingest/` (alle 142 Dateien per `git rm -r`)
  - **Verify-Only:** `Cargo.toml`, `capabilities.toml`, `deny.toml`, `.github/workflows/`, `tools/` (keine Anpassung nötig, sofern `rg` 0 Treffer bestätigt)
- **Exakte Ausführungsschritte:**
  1. Verifizieren, dass keine Referenz außerhalb des Crate-Verzeichnisses existiert:
     ```bash
     rg -n "contextra[-_]ingest" Cargo.toml capabilities.toml deny.toml crates/ benchmarks/ tests/ tools/ .github/
     ```
  2. Verzeichnis rückstandsfrei entfernen:
     ```bash
     git rm -r crates/contextra-ingest/
     ```
  3. Prüfen, dass `Cargo.lock` sauber bleibt (Crate war nicht in `members`).
- **Post-Removal-Gate (`R0.3b`, gemeinsam mit den weiteren `R0.3b`-Entfernungen):**
  ```bash
  rg -n "contextra[-_]ingest" Cargo.toml capabilities.toml deny.toml crates/ benchmarks/ tests/ tools/ .github/   # erwartet: 0 Treffer
  ./scripts/verify.sh --workspace --nextest
  ```

---

## §5 Abnahmekriterien (DoD nach Entfernung)

1. `crates/contextra-ingest/` existiert im Repository nicht mehr (`test ! -d crates/contextra-ingest`).
2. `rg "contextra[-_]ingest"` über alle Code-, Config-, Tool- und CI-Dateien liefert **0 Treffer**.
3. Blocker `B-04` (nicht-kompilierendes Crate wegen 12 fehlender Parser-Dependencies) ist behoben.
4. `./scripts/verify.sh --workspace --nextest` läuft mit Exit-Code `0` durch.
5. Übergabe an `crates/contextra` (`WP-03`): Anforderungen an den internen `<= 300 LOC` UTF-8/Markdown/Code-Chunker sind in `crates/contextra/{SPEC,PLAN,STATUS}.md` verankert.
