# AGENTS.md — `contextra-mcp`

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`/TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Crate-spezifische Governance. Ergänzt `/AGENTS.md`. Bei Widerspruch gilt `docs/SPEC.md` §2: `docs/SPEC.md` → `docs/ENTSCHEIDUNGEN.md` → `capabilities.toml` → Code am `HEAD` → Crate-Doku.

| Merkmal | Wert |
|---|---|
| Pfad | `crates/contextra-mcp` |
| Ring / Klasse / Status | Ring 4 / C / **beta** |
| Unsafe | verboten (`#![forbid(unsafe_code)]`) |
| Erlaubte interne Abhängigkeiten | `contextra`, `contextra-ports`, `contextra-rank`, `contextra-types` (ab `F0.4` opt. `contextra-infer-http`; `contextra-infer-onnx` entfernt, `E-52`) |
| Implementierungsspezifikation (verbindlich, disjunktiv) | [PLAN.md](PLAN.md) *(Sub-Spezifikation aus `docs/SPEC.md` MSA v3.2, `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` & `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md`)* |
| Testbefehl | `cargo test -p contextra-mcp --locked` |

## 1. Kontextschonende Lesereihenfolge
1. `AGENTS.md` (diese Datei)
2. `PLAN.md` (Invarianten `MC-1`..`MC-5`, Arbeitspakete, Stand & Blocker)
3. `API.md` (externe Tool-Surface, Features & Importe)
4. Paket in `/TASKS.md`, Normen in `docs/SPEC.md` §8.8/§8.9
5. Erst danach gezielt betroffene `src/`-Dateien per `rg`/`read_file` lesen.

## 2. Harte Regeln
- **Stdio-exklusiv (ADR-010, `DEC-01`):** Niemals HTTP/Axum/TCP-Listener hinzufügen. Alle Nachrichten durch `MAX_RPC_BYTES` (`4 MiB`), `MAX_JSON_DEPTH` (`32`) und `MAX_BATCH_SIZE` (`100`) begrenzen.
- **Fail-Closed Sicherheit (`DEC-06`):** Prompt-Injection-Verdacht (`PromptInjectionGuard`) und unbekannte/unerlaubte Tools (`McpSandbox`) werden im Zweifel blockiert.
- **Tool-Registry-Synchronität:** Jede Tool-Änderung aktualisiert `TOOL_REGISTRY` (`sandbox.rs`) und die Tabelle in `src/lib.rs`; Tests `tool_registry_classification` und `confirm_required_semantics` sind Pflicht.
- **Einheitlicher Tenant (`DEC-02`):** Alle Tools nutzen denselben `TenantId` (Default `TenantId::DEFAULT == TenantId(1)`).
- **Python-Launcher (`python/contextra_mcp/_download.py`):** Herkunft, Versionsbindung und Prüfsumme geladener Binaries vor Änderungen prüfen.

## 3. Synchronisations-Trigger-Matrix
| Änderung | Pflicht-Update |
|---|---|
| Änderung an Tools, `pub`-API, Features (`http`/`onnx`) oder `Cargo.toml` | `API.md` (§2, §3) + `src/lib.rs` (Tool-Tabelle) |
| Änderung an internen Modulen, Sandbox-/Guard-Invarianten oder neue Entscheidung | `PLAN.md` (Invarianten) und `docs/SPEC.md` §8.8/§8.9 bei Normänderung |
| Start, Abschluss, Split oder Scope-Änderung eines WP / neue Schwachstelle | `PLAN.md` (Arbeit, Stand) und, bei Paketwechsel, `/TASKS.md` |

## 3a. Performance-Regeln (Rev. 7, Erratum `E-43`)

- **Overhead-Budget:** Der Stdio-Pfad fügt `contextra_search` p50 ≤ 0,5 ms hinzu; Trefferlisten werden direkt serialisiert (`to_writer`), ohne Zwischen-`serde_json::Value`.

## 4. Definition of Done (DoD)
Kein Task/PR ist abgeschlossen ohne:
1. `./scripts/verify.sh -p contextra-mcp` (Exit-Code `0`, inkl. `clippy`, `fmt`, `tool_registry_classification`)
2. Bei Änderungen am Python-Launcher: `cd crates/contextra-mcp/python && python3 -m pytest tests/`
3. Synchron aktualisierte `API.md` und `PLAN.md` (sowie `docs/SPEC.md`, falls Normen berührt sind).
