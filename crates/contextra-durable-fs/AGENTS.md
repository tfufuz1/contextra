# `contextra-durable-fs` — Sync- & Governance-Regeln (`AGENTS.md`)

> **ACHTUNG (`D-27` / `WP R0.2`):** Dieses Crate ist zur **vollständigen Entfernung** vorgesehen (`git rm -r crates/contextra-durable-fs/`). **Keine neuen Features oder Abhängigkeiten hinzufügen.**
> Ergänzt [`/AGENTS.md`](../../AGENTS.md). Maßgeblich ist [`docs/SPEC.md`](../../docs/SPEC.md) §2.

| Merkmal | Wert |
| --- | --- |
| Pfad | `crates/contextra-durable-fs` *(Löschung in `R0.2`)* |
| Ring / Klasse | Ring 0 / `A` |
| Unsafe | Verboten (`#![forbid(unsafe_code)]`) |
| Workspace-Abhängige | `0` |
| Testbefehl | `cargo test -p contextra-durable-fs --locked` |

---

## 1. Kontextschonende Lesereihenfolge für Agents

1. `crates/contextra-durable-fs/AGENTS.md` (dieses Dokument — Freeze-Hinweis beachten!)
2. `crates/contextra-durable-fs/STATUS.md` (Löschstatus `WP-DFS-01`)
3. `crates/contextra-durable-fs/PLAN.md` (exakte Decommissioning-Schritte für `WP R0.2`)
4. `API.md` / `SPEC.md` nur lesen, falls vor der Löschung noch Migrationsdetails zu `contextra-sys` (`R1.1`) abgeglichen werden müssen.

---

## 2. Harte Crate-Regeln

- **Feature-Freeze (`D-27`):** Keine neuen Funktionen, keine neuen Abhängigkeiten, keine Einbindung in andere Crates.
- **Kein Rückport von `scrub.rs` (`D-34`):** `scrub.rs` entfällt ersatzlos.
- **Ziel-Crate für OS-Primitiven (`R-4`):** `contextra-sys` (`DirLock`, `write_atomic`, `sync_dir`, `PlatformCaps`, `INV-FSYNC-1`).

---

## 3. Synchronisations-Trigger-Matrix

| Änderung | Pflicht-Update |
| --- | --- |
| Ausführung von `WP-DFS-01` (`WP R0.2`) | Gesamtes Crate löschen + `Cargo.toml` & `capabilities.toml` synchron aktualisieren |
| Vorab-Änderung an Scope/Blocker | `PLAN.md` + `STATUS.md` |

---

## 4. Definition of Done (DoD)

Für dieses Crate bedeutet „fertig“ die **vollständige Entfernung in `WP R0.2`**:
1. `git rm -r crates/contextra-durable-fs/`
2. `Cargo.toml` und `capabilities.toml` bereinigt
3. `cargo clippy --workspace --all-targets -- -D warnings` und `cargo test --workspace --locked` grün.
