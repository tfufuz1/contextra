# AGENTS.md — `contextra-mcp`

> Crate-spezifische Anweisungen. Ergänzen `/AGENTS.md` und `/CLAUDE.md`. Bei Widerspruch gilt die Rangfolge aus `docs/SPEC.md` §2: Norm → `capabilities.toml` → Code am HEAD → Detaildokumente.

| Merkmal | Wert |
| --- | --- |
| Pfad | `crates/contextra-mcp` |
| Ring / Klasse | Ring 4 / C |
| Reife (Manifest) | beta |
| Unsafe | nein (Workspace-Lint `unsafe_code = deny`) |
| Interne Abhängigkeiten (Obergrenze, Manifest) | `contextra`, `contextra-crypto`, `contextra-ports`, `contextra-rank`, `contextra-types` |
| Features (`Cargo.toml`) | `default`, `test-utils` |
| Detailspezifikation | – (Protokoll: Quelltext und `crates/contextra-mcp/README.md`) |
| Testbefehl | `cargo test -p contextra-mcp --locked` |

## Zweck und Module
`protocol`, `server`, `server_dispatch`, `server_tools`, `tools_crud`, `tools_erase`, `validation`, `prompt_injection` (`guard`, `policy`, `audit`), `sandbox`, `config`, `io`, `explain`. Binary: `contextra-mcp-server`. Python-Launcher unter `python/contextra_mcp/`.

## Harte Regeln
- Der Server verarbeitet untrusted stdio-Input direkt.
- Kein HTTP-Transport und kein Axum (ADR-010). Eine Abweichung ist eine Architekturverletzung.
- Fail-closed bei Prompt-Injection-Verdacht und bei Cloud-Egress. Im Zweifel blockieren.
- `MAX_RPC_BYTES` begrenzt jede Nachricht. Parser puffern nie unbegrenzt.
- Jede Tool-Änderung aktualisiert die Klassifikation in der Tool-Registry und die Tabelle in `src/lib.rs`. Die Tests `tool_registry_classification` und `confirm_required_semantics` sind Pflicht.
- Löschwerkzeuge (`contextra_delete`, `contextra_forget`) verlangen die dokumentierten Bestätigungen.
- Der Launcher `python/contextra_mcp/_download.py` lädt eine Binärdatei nach. Herkunft, Versionsbindung und Prüfsumme müssen vor einer Änderung verifiziert sein.

## Verifikation
- `cargo test -p contextra-mcp --locked`
- Fuzz-Targets `fuzz_jsonrpc_parsing` und `fuzz_prompt_injection_guard` (Verzeichnis `fuzz/`)
- `cd crates/contextra-mcp/python && python3 -m pytest tests/`

## Optimierungsfokus
Parser ohne Zwischenallokation; Guard-Regeln mit geringer Latenz; klare Fehlercodes ohne Informationslecks.

## Bekannte Befunde
- Keine am HEAD offen.
