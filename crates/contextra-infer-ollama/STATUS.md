# STATUS.md — `contextra-infer-ollama` (Live-Board)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.2 – Final, inkl. Erratum `E-34`, Basis-HEAD `7c4f50b80`, §3.1, §3.2 `D-32`, §4 `R-6`/`R-7`, §7.6, §8.3, §9 `R3.1`).
> Pflege-Regeln → `AGENTS.md` §2. Plan & Details → `PLAN.md`.

## 1. Gesamtstand
- **Phase:** Klasse-A-Adapter implementiert (`client`, `ports-compat`); **0/4 WPs** abgeschlossen; Workspace- & `capabilities.toml`-Aufnahme in `R3.1` ausstehend (`B-05`).
- **Letzter verifizierter Stand:** Statische Prüfung der Codebasis am HEAD `7c4f50b80` durchgeführt (`PLAN.md` §1). Kein Cargo-Workspace-Lauf am Root möglich, da das Crate noch in Root-`Cargo.toml` `members` fehlt.
- **Aktive Blocker:**
  - `WP-01` (`R3.1` / `B-05`): Aufnahme in Root-`Cargo.toml` (`members`, `[workspace.dependencies]`; exkl. `default-members`) & `capabilities.toml` (Ring 2 / Klasse A) sowie `futures-util`/`tokio`-Fix.
  - `WP-02` (`R1.1` / `R-6`): `From<OllamaError> for ContextraError` (`src/error.rs:49-93`) wartet auf `Box<str>`-Umstellung in `contextra-types`.
  - `WP-04` (`R3.1`): Compile-Drift in `src/embedding.rs:148-210, 443-485` (`Ports*`-Bezeichner, fehlendes `EmbeddingError`-Mapping, doppelte `impl Embedder`) blockiert `--features client,ports-compat` für `contextra-mcp`.

## 2. Work-Package-Board
| WP-ID | Titel | Status | Owner/Lock | Berührte Dateien (Kurz) | Abhängigkeiten | Nächster Schritt |
| --- | --- | --- | --- | --- | --- | --- |
| `WP-01` | Workspace-, `capabilities.toml`-Integration & `futures-util`/`tokio`-Fix (`R3.1`) | **TODO** | – | `Cargo.toml` (Crate & Root), `capabilities.toml`, `capabilities.fragment.toml` | `R2.4` | In `members` (exkl. `default-members`) & `capabilities.toml` aufnehmen; `futures-util` fixen |
| `WP-02` | `ContextraError` `Box<str>`-Sync (`R1.1` / `R-6`) | **TODO** | – | `src/error.rs` | `WP-01`, `R1.1` | Nach `R1.1` in `contextra-types` auf `Box<str>` umstellen |
| `WP-03` | `EndpointPolicy`-Feature-Parität ohne `client`-Feature | **TODO** | – | `src/client/config.rs`, `src/client/policy.rs` | `WP-01` | Einheitliches `EndpointPolicy`-Struct + Serde-Test |
| `WP-04` | `OllamaEmbedder` `ports-compat`-Fix & `embed_batch`-Concurrency (`R3.1`) | **TODO** | – | `src/embedding.rs` | `WP-01` (und `WP-02` für `--all-features`) | `Ports*`-Drift & doppelte `impl Embedder` bereinigen; Batch-Concurrency + Mock-Tests |

## 3. Offene Übergaben / Handoff-Notizen
- `[2026-12-01] [principal-eng] [MSA-v3.2]`: `PLAN.md` und `STATUS.md` auf Basis `docs/SPEC.md` (MSA v3.2, Erratum `E-34`) und HEAD `7c4f50b80` synchronisiert; veraltete Referenzen entfernt und beobachteten `ports-compat`-Compile-Drift in `src/embedding.rs:148-210, 443-485` als `WP-04` isoliert.
- `[2026-12-01] [WP-01/WP-04 → contextra-mcp]`: Nach Abschluss von `WP-01` und `WP-04` erfolgt die Anbindung in `crates/contextra-mcp` (`WP-03`, Feature `ollama`, `contextra_ports::EmbeddingProvider`) sowie das Dogfooding-Eval (`contextra-dev`, `§7.6`, `§8.3`).
