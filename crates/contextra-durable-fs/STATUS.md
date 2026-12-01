# `contextra-durable-fs` — Status & Entwickler-Kommunikation (`STATUS.md`)

> **STATUS: ABGEKÜNDIGT (`D-27` / `WP R0.2`)** · Normative Basis: [`docs/SPEC.md`](../../docs/SPEC.md) (MSA v3.1) · Stand: 2026-12-01

## 1. Aktueller Gesamtstand

- **Phase:** Zur vollständigen Löschung in `WP R0.2` (`D-27`) vorgesehen.
- **Letzter verifizierter Stand:** Statischer Audit am `HEAD` (`a4dfa1e79`) bestätigt **0 Workspace-Abhängige**.
- **Aktive Blocker:** Keine; `WP-DFS-01` (`WP R0.2`) kann unmittelbar ausgeführt werden.

---

## 2. Work-Package-Board

| WP-ID | Titel | Status | Owner/Lock | Berührte Dateien | Abhängigkeiten | Nächster Schritt |
| --- | --- | --- | --- | --- | --- | --- |
| **WP-DFS-01** | Vollständiger Rückbau (`R0.2` / `D-27`) | `TODO` | – | `crates/contextra-durable-fs/**`, Root-`Cargo.toml`, `capabilities.toml` | – | `rg`-Check auf Restverweise, dann `git rm -r` in `WP R0.2` |

---

## 3. Offene Übergaben / Handoff-Notizen

- `[2026-12-01] [Principal-Eng] [WP-DFS-01]:` `docs/SPEC.md` §3.2 (`D-27`) streicht `contextra-durable-fs` komplett. Keine neuen Änderungen oder Bugfixes mehr in diesem Crate durchführen; alle benötigten OS-Primitiven (`DirLock`, `write_atomic`, `sync_dir`, `PlatformCaps`, `INV-FSYNC-1`) werden in `WP R1.1` zentral in `contextra-sys` verankert.
