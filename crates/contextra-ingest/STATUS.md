# STATUS.md — `contextra-ingest` (Live-Board)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.1, §3.2 Nr. 1, §9 `R0.3`, `D-32`, HEAD `a4dfa1e79`).
> Pflege-Regeln → `AGENTS.md`.

## 1. Gesamtstand
- **Phase:** **DEPRECATED / ZUR LÖSCHUNG FREIGEGEBEN (`D-32`, `WP R0.3`)**.
- **Letzter verifizierter Build-/Test-Stand:** Kompiliert am HEAD **nicht** (12 fehlende Parser-Dependencies in Root-`Cargo.toml`; nicht in `members` enthalten).
- **Aktive Blocker:** Bewusst ungefixt — Crate wird in `WP R0.3` per `git rm -r crates/contextra-ingest/` entfernt (`WP-01`).

## 2. Work-Package-Board
| WP-ID | Titel | Status | Owner/Lock | Berührte Dateien (Kurz) | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|
| `WP-01` | Rückbau `crates/contextra-ingest/` (`D-32` / `R0.3`) | **TODO** | – | `crates/contextra-ingest/**` (Delete) | `R0.2` | `git rm -r crates/contextra-ingest/` in `R0.3` |

## 3. Offene Übergaben / Handoff-Notizen
- `[2026-12-01] [principal-eng] [D-32]`: `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md` und `AGENTS.md` an `docs/SPEC.md` (MSA v3.1) angepasst. Keine neuen Features oder Build-Fixes in `contextra-ingest` beginnen; Ersatz-Chunker (`<= 300 LOC`) wird direkt in `crates/contextra` umgesetzt.
