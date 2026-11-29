# AGENTS.md — `contextra`

> Crate-spezifische Anweisungen. Ergänzen `/AGENTS.md` und `/CLAUDE.md`. Bei Widerspruch gilt die Rangfolge aus `docs/SPEC.md` §2: Norm → `capabilities.toml` → Code am HEAD → Detaildokumente.

| Merkmal | Wert |
| --- | --- |
| Pfad | `crates/contextra` |
| Ring / Klasse | Ring 4 / C |
| Reife (Manifest) | stable |
| Unsafe | nein (Workspace-Lint `unsafe_code = deny`) |
| Interne Abhängigkeiten (Obergrenze, Manifest) | `contextra-db`, `contextra-ports`, `contextra-types` |
| Features (`Cargo.toml`) | `default`, `embedded` |
| Detailspezifikation | `docs/SPEC.md` (Norm); Fassade: `crates/contextra/API.md` |
| Testbefehl | `cargo test -p contextra --locked` |

## Zweck und Module
Fassade für Endanwender: `builder` (`ContextraBuilder`), `boot`, `collection_profile`, `performance_profile`, `agent_memory`, `query_rewriter`.

## Harte Regeln
- Die öffentliche API ist ein Vertrag. Änderungen laufen über `API.md`, Changelog und semver-Prüfung.
- Der Builder validiert früh: Ungültige Konfigurationen schlagen beim Bauen fehl, nicht beim ersten Schreibzugriff.
- Jedes Tier-Preset ist valide (Test `deployment_tier_presets_valid`, ein Test pro Preset ist Pflicht).
- `regulated_auto_extraction_default` ist sicherheitsrelevant. Änderungen nur mit ausdrücklicher Begründung im PR.
- Löschung (`deletion_e2e`) und Tenant-Isolation (`tenant_isolation_facade`) sind Kernversprechen. Regressionen sind Blocker.
- Höchstens 20 `pub fn` (siehe `src/lib.rs:3`); keine direkte Abhängigkeit auf Ring-0/1-Interna.

## Verifikation
- `cargo test -p contextra --locked`
- `cargo test -p contextra --all-features --locked`
- `cargo doc -p contextra --no-deps`
- `cargo run -p contextra --example embedded_facade`

## Fachliche Schwerpunkte
Einfacher Einstieg mit sinnvollen Defaults; keine versteckten Hintergrund-Tasks ohne Konfiguration; schlanker Standard-Featuresatz (`default`, `embedded`).

## Bekannte Befunde
- Keine am HEAD `d5fa77f` offen. Dokumentationsbefunde siehe `docs/README.md` §4.
