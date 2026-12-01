# STATUS.md — `contextra-infer-onnx` (Live-Board)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.2 – Final, inkl. Erratum `E-34`, Basis-HEAD `7c4f50b80`, §3.1, §3.2 `D-32`, §4 `R-7`, §7.6, §8.3, §9 `R3.1`).
> Pflege-Regeln → `AGENTS.md` §2. Plan & Details → `PLAN.md`.

## 1. Gesamtstand
- **Phase:** Pure-Rust-Kern (`FakeEmbedder`/`FakeReranker`) und `onnx`-Backend implementiert; **0/3 WPs** abgeschlossen; Workspace- & `capabilities.toml`-Aufnahme in `R3.1` ausstehend (`B-05`).
- **Letzter verifizierter Stand:** Statische Prüfung der Codebasis am HEAD `7c4f50b80` durchgeführt (`PLAN.md` §1). Kein Cargo-Workspace-Lauf am Root möglich, da das Crate noch in Root-`Cargo.toml` `members` fehlt.
- **Aktive Blocker:**
  - `WP-01` (`R3.1` / `B-05`): Aufnahme in Root-`Cargo.toml` (`members`, `[workspace.dependencies]`; exkl. `default-members`) & `capabilities.toml` (Ring 2 / Klasse A), `ort` von `download-binaries` auf `load-dynamic`, `ports-compat` (`EmbeddingProvider`) und Entfernen toter Features (`download`/`inspect`/`experimental`/`reqwest`).
  - `WP-02`: `verify_path_safety` (`src/config.rs:71-88`) akzeptiert externe absolute Pfade außerhalb `base`.
  - `WP-03`: Batch-`seq_len`-Bug (`encodings.first()` statt `max` in `src/embedder.rs:109-112` und `src/reranker/mod.rs:88-91`).

## 2. Work-Package-Board
| WP-ID | Titel | Status | Owner/Lock | Berührte Dateien (Kurz) | Abhängigkeiten | Nächster Schritt |
| --- | --- | --- | --- | --- | --- | --- |
| `WP-01` | Workspace, `capabilities.toml`, `load-dynamic`, Cleanup & `ports-compat` (`R3.1`) | **TODO** | – | `Cargo.toml` (Crate & Root), `capabilities.toml`, `capabilities.fragment.toml`, `src/lib.rs`, `src/ports_compat.rs` | `R2.4` | In `members` (exkl. `default-members`) & `capabilities.toml` aufnehmen; `load-dynamic` + `ports-compat` |
| `WP-02` | `verify_path_safety` Härtung gegen externe absolute Pfade | **TODO** | – | `src/config.rs`, `tests/model_security.rs` | `WP-01` | Normalisierung + `starts_with(base)`-Check + Security-Tests |
| `WP-03` | Batch-`seq_len`-Fix (`max` statt `first`) & Padding-Tests | **TODO** | – | `src/embedder.rs`, `src/reranker/mod.rs`, `tests/batch_equiv.rs` | `WP-01` | `max` über alle Encodings + Batch-Äquivalenz-Tests (`[kurz, lang]`) |

## 3. Offene Übergaben / Handoff-Notizen
- `[2026-12-01] [principal-eng] [MSA-v3.2]`: `PLAN.md` und `STATUS.md` auf Basis `docs/SPEC.md` (MSA v3.2, Erratum `E-34`) und HEAD `7c4f50b80` synchronisiert; veraltete Referenzen entfernt.
- `[2026-12-01] [WP-01 → contextra-mcp]`: `OnnxEmbedder` und `OnnxReranker` arbeiten synchron/blockierend (`parking_lot::Mutex<Session>`, kein `tokio` im Crate). Async-Aufrufer in `crates/contextra-mcp` (`WP-03`, Feature `onnx`) müssen Aufrufe zwingend über `tokio::task::spawn_blocking` dispatchen.
