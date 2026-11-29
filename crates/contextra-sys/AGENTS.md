# AGENTS.md — `contextra-sys`

> Crate-spezifische Anweisungen. Ergänzen `/AGENTS.md` und `/CLAUDE.md`. Bei Widerspruch gilt die Rangfolge aus `docs/SPEC.md` §2: Norm → `capabilities.toml` → Code am HEAD → Detaildokumente.

| Merkmal | Wert |
| --- | --- |
| Pfad | `crates/contextra-sys` |
| Ring / Klasse | Ring 0 / A |
| Reife (Manifest) | stable |
| Unsafe | ja (Insel, `// SAFETY:` Pflicht) |
| Interne Abhängigkeiten (Obergrenze, Manifest) | – (keine internen Abhängigkeiten) |
| Features (`Cargo.toml`) | – |
| Detailspezifikation | – |
| Testbefehl | `cargo test -p contextra-sys --locked` |

## Zweck und Module
`durability` (fsync-Familie und Handle-Poisoning über `DurableFile`), `mmap` (`mmap_readonly`, `SealedFile`, `SealedMap`), `mlock` (`MemLockPolicy`), `vault` (`VaultBuffer` mit `write_volatile` und Memory Barrier), `posix`, `acl_win32`, `error` (`#[non_exhaustive]`).

## Fachliche Schwerpunkte
Plattformunterschiede bei fsync (macOS `F_FULLFSYNC`, Linux `fdatasync`, Windows `FlushFileBuffers`), Verzeichnis-Sync, Kernel-Verhalten bei mlock-Limits, FFI-Sicherheit, Auditierbarkeit von Unsafe-Code.

## Harte Regeln
- Jeder `unsafe`-Block hat einen präzisen `// SAFETY:`-Kommentar, der die Invariante nennt. Ohne Kommentar kein Merge.
- Die öffentliche API bleibt vollständig sicher. Unsafe bleibt intern.
- Plattformpfade (`cfg(unix)`, `cfg(windows)`, macOS) müssen auf allen Zielen kompilieren, z. B. `cargo check -p contextra-sys --target x86_64-pc-windows-gnu` (Target vorher mit `rustup target list --installed` prüfen).
- **INV-FSYNC-1:** Fehlgeschlagene fsync-Aufrufe machen das Handle unbrauchbar. Diese Eigenschaft darf nicht aufgeweicht werden.
- Keine Ausgabe sensibler Daten in Logs oder Fehlern.

## Verifikation
- `cargo test -p contextra-sys --locked`
- `cargo clippy -p contextra-sys --all-targets -- -D warnings`
- Miri, sofern ein Nightly-Toolchain mit Miri vorhanden ist (`rustup toolchain list`).

## Optimierungsfokus
Minimierung von Syscalls; korrekte Batch-Strategien bei fsync; keine unnötigen Kopien bei mmap.

## Bekannte Befunde
- **E-DOC-05 (offen):** Die Kopfkommentare in `src/vault.rs`, `posix.rs`, `mmap.rs`, `mlock.rs`, `durability.rs` zitieren `docs/SPEC.md §7.7`. Dieser Abschnitt existiert nicht (§7 endet bei 7.5).
