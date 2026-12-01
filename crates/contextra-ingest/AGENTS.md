# AGENTS.md — `contextra-ingest`

> **STATUS: DEPRECATED / ZUM RÜCKBAU VORGESEHEN (`D-32`, `WP R0.3b`).**
> Norm-Rangfolge (`docs/SPEC.md` §2): `docs/SPEC.md` (MSA v3.1) → `docs/ENTSCHEIDUNGEN.md` (`D-32`) → `capabilities.toml` → Code am HEAD.

| Merkmal | Wert |
|---|---|
| Pfad / Ring / Klasse | `crates/contextra-ingest` / Ring 4 (Altlast) / – (nicht in `capabilities.toml`) |
| Unsafe | nein (`#![forbid(unsafe_code)]`) |
| Status | Kompiliert nicht; **Entfernung in `WP R0.3b`** (`git rm -r crates/contextra-ingest/`) |

## 1. Kontextschonende Lesereihenfolge
1. `AGENTS.md` (diese Datei)
2. `STATUS.md` (bestätigt Rückbau-Status `WP-01`)
3. `PLAN.md` (nur `WP-01` für die Löschung in `R0.3b`)
4. `API.md` / `SPEC.md` (nur bei Migration von UTF-8/Markdown-Chunking-Konzepten nach `crates/contextra`)

## 2. Synchronisations-Trigger-Matrix
| Änderung | Pflicht-Update (im selben PR) |
|---|---|
| Ausführung von `WP-01` (`git rm -r crates/contextra-ingest/`) | Gesamtes Verzeichnis entfällt; Verweise in `crates/contextra/PLAN.md` prüfen |
| Jede sonstige Änderung | **Verboten** — keine Weiterentwicklung dieses Crates (`D-32`) |

## 3. Harte Regeln
- **Keine Reparaturversuche an Parser-Dependencies:** `lopdf`, `cfb`, `html5ever`, `calamine`, `mail-parser` werden **nicht** in Root-`Cargo.toml` ergänzt (`D-32`).
- **Kein neuer Code in `crates/contextra-ingest/`:** Jegliches UTF-8/Markdown/Code-Chunking (`<= 300 LOC`) gehört direkt nach `crates/contextra`.

## 4. Definition of Done (DoD)
`WP-01` gilt als abgeschlossen, wenn:
1. `crates/contextra-ingest/` per `git rm -r` entfernt ist.
2. `rg "contextra-ingest"` im gesamten Repository keine aktiven Referenzen mehr findet.
3. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --locked` und `cargo deny check` grün sind.
