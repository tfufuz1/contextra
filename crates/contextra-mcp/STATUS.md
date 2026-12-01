# STATUS.md — `contextra-mcp` (Live-Board)

> Stand: 2026-12-01 · Basis-HEAD: `7c4f50b80` · Normbasis: `docs/SPEC.md` (MSA v3.2 – Final, inkl. Erratum `E-34`), `docs/ENTSCHEIDUNGEN.md` (Rev. 6).
> Pflege: 1:1 synchron mit `PLAN.md` (`WP-01`…`WP-04`); Regeln in `AGENTS.md`.

## 1. Gesamtstand

| Feld | Wert |
|---|---|
| **Phase** | Planung auf MSA v3.2 (inkl. `E-34`) & `HEAD 7c4f50b80` konsolidiert; Umsetzung **0/4 WPs** abgeschlossen |
| **Basis-HEAD** | `7c4f50b80` |
| **Letzter verifizierter Build/Test** | Statische Code- und Spec-Prüfung am `HEAD 7c4f50b80` (`docs/SPEC.md` §0 + direkt verifizierte `src/`/`tests/`-Zeilen); kein neuer `./scripts/verify.sh`-Lauf nach Doku-Sync |
| **Aktive Blocker** | `B-01`: `WP-01` wartet auf `R0.2` in `contextra` (`collection_profile` raus) & `contextra-ports` (`plugin` raus) · `B-02`: `WP-03` wartet auf `R2.4` (`contextra-engine`: `Contextra::compact()`, echte `ProvenanceRecord`-Rückgabe, `TenantId::DEFAULT = TenantId(1)`) · `B-03`: `WP-04` wartet auf `R3.1` (`contextra-infer-ollama` & `contextra-infer-onnx` im Workspace) |
| **Offene Cross-Crate-Hinweise** | `Cargo.toml:22` & `capabilities.toml:113` führen noch `contextra-crypto` wegen ungenutztem `VolatileToolResult` in `src/sandbox.rs:257-319` (`WP-02` räumt dies auf `docs/SPEC.md` §3.1 auf) · `src/server_tools.rs:238` nutzt `contextra::chunker::MarkdownChunker` (Signaturstabilität mit `contextra` `D-32` abstimmen) |

## 2. Work-Package-Board

| WP-ID | Globale Phase | Titel | Status | Owner/Lock | Berührte Dateien (Kurz) | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|---|
| `WP-01` | `R0.2` | Rückbau `scc`, `plugin_registry`, `contextra_forget` & `DeploymentTier` (`tools_erase.rs` bleibt) | **TODO** | – | `Cargo.toml`, `src/{lib,server,server_dispatch,server_tools,tools_crud,sandbox,tests}.rs`, `tests/*` | `contextra`/`ports` `R0.2` | `scc`, `plugin_registry`, `contextra_forget`, `DeploymentTier` & `campaign_j42_mcp_audit.rs` entfernen |
| `WP-02` | `R0.3a` / `R-9` | `contextra-crypto`-Abbau, `tools_erase`-Sync & Test-Konsolidierung | **TODO** | – | `Cargo.toml`, `src/{sandbox,tools_erase}.rs`, `tests/*`, `ext:capabilities.toml` | `WP-01`, `types`/`engine` `R0.3a` | `VolatileToolResult`/`CryptoKey` & `HashMap` bereinigen, `tools_erase` auf `R0.3a` syncen, Tests auf ≤ 4 Binaries konsolidieren |
| `WP-03` | `R3.1` | `contextra_upsert`, `contextra_compact`, `contextra_explain` & einheitlicher `TenantId::DEFAULT` | **TODO** | – | `src/{lib,server,server_dispatch,server_tools,tools_crud,sandbox,explain}.rs`, `tests/*` | `WP-02`, `R2.4` (`engine`/`contextra`) | Rote Tests schreiben; `col.upsert()`, `compact`, `ProvenanceRecord`, `tools/list`-Gen & `TenantId(1)` verdrahten |
| `WP-04` | `R3.1` | Optionale Features `ollama` & `onnx` (`default = []`) in `config.rs` & Binary | **TODO** | – | `Cargo.toml`, `src/config.rs`, `src/bin/contextra-mcp-server.rs`, `ext:capabilities.toml` | `WP-02`, `R3.1` (`infer-*`) | Features `ollama`/`onnx` & CLI/Env-Provider-Auswahl anbinden; Feature-Matrix prüfen |

## 3. Offene Übergaben / Handoff-Notizen

- `[2026-12-01] [Implementer] [HEAD 7c4f50b80 / MSA v3.2 + E-34]:` `PLAN.md` und `STATUS.md` vollständig auf `HEAD 7c4f50b80` und `docs/SPEC.md` (MSA v3.2, inkl. `E-34`) abgeglichen. Verifizierte Abweichungen am Code dokumentiert: `tools_crud.rs:35-87` koppelt noch an `DeploymentTier` (muss mit `R0.2` raus), `server_tools.rs:101,216,289` ruft bei `contextra_upsert` noch `col.insert()` auf, `contextra_compact` fehlt sowohl im MCP-Crate als auch als Fassaden-Methode in `contextra-engine`, und `sandbox.rs:257-319` hält noch die einzige (produktionsseitig ungenutzte) `contextra-crypto`-Referenz. Startpunkt ist `WP-01` in `R0.2`.
