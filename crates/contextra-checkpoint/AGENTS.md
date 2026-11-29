# AGENTS.md — `contextra-checkpoint`

> Crate-spezifische Anweisungen. Ergänzen `/AGENTS.md` und `/CLAUDE.md`. Bei Widerspruch gilt die Rangfolge aus `docs/SPEC.md` §2: Norm → `capabilities.toml` → Code am HEAD → Detaildokumente.

| Merkmal | Wert |
| --- | --- |
| Pfad | `crates/contextra-checkpoint` |
| Ring / Klasse | Ring 1 / B |
| Reife (Manifest) | stable |
| Unsafe | nein (Workspace-Lint `unsafe_code = deny`) |
| Interne Abhängigkeiten (Obergrenze, Manifest) | `contextra-ports`, `contextra-types` |
| Features (`Cargo.toml`) | – |
| Detailspezifikation | `docs/contextra-checkpoint – Spezifikation (Ist-Stand und Soll-Zustand).md` |
| Testbefehl | `cargo test -p contextra-checkpoint --locked` |

## Zweck und Module
`store` (Checkpoint-Registry), `guard` (RAII-Rollback), `manifest` (Blake3), `meta`, `orphan`, `hardlink_cloner`.

## Harte Regeln
- Rollbacks sind deterministisch. Bei Panic und Drop greift der `CheckpointGuard`. Ein Guard setzt nie stillschweigend nichts zurück.
- Kein `unwrap` und kein `expect` im Produktionscode.
- Hardlink-Klone prüfen Inodes. Das Verhalten über Dateisystemgrenzen hinweg ist dokumentiert.
- Txid-Monotonie und Tenant-Isolation sind getestet (`txid_monotonicity_and_recovery.rs`, `crash_recovery_and_tenant_isolation.rs`). Diese Tests dürfen nicht abgeschwächt werden.
- Manifest-Änderungen brauchen Fault-Injection (`manifest_fault_injection.rs`).

## Verifikation
- `cargo test -p contextra-checkpoint --locked`
- `cargo bench -p contextra-checkpoint`
- Systematischer Crash-Test: Datei mit `rg -il systematic crates/contextra-checkpoint/tests` finden (Name in dieser Session nicht fixiert verifiziert).

## Optimierungsfokus
Kopierkosten durch Hardlinks minimieren; Blake3-Hashing parallelisieren, wo sicher; Cache-Pinning nur so lange wie nötig.

## Bekannte Befunde
- Keine am HEAD offen.
