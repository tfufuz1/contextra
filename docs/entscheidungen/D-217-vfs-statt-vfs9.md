# D-217 — Kein `Vfs9` unter `Single-Truth-8R`: `Vfs` wird erweitert

**Status:** Angenommen 2026-12-22 · **Ergänzt:** `D-207`, `D-211` · **SPEC:** §3 (Ring 0, `contextra-ports`) · **Backlog:** `B-152`

## Kontext

`SPEC §3` führte `Vfs9` als Soll-Port in `contextra-ports`, der `StorageEngine` mit ersetzt. `docs/SPEC-IMPL-8R.md §8.4` nennt dagegen nur die Erweiterung `Vfs::fs_class`, ebenso `D-207` (`Vfs`, `VfsFile` „erweitert"). `Vfs9` stammt aus dem Entwurf Format 9S, der nach `D-211` nur als bedingter Fallback gilt; vor Eintritt einer Umkehrbedingung entsteht kein Format-9S-Code.

Am Code belegt: `contextra-ports/src/vfs.rs` trägt `open_direct`, `advise_dontneed`, `advise_random`, `fs_class` und auf `VfsFile` `write_at_dontcache` und `preallocate`, jeweils mit Standardumsetzung. Ein zweiter Trait `Vfs9` hätte keinen Nutzer und doppelte jede Umhüllung (`CrashVfs`, `FaultVfs`, `RealFs`).

## Festlegung

1. `Single-Truth-8R` kennt genau einen Dateisystem-Port: `Vfs` mit `VfsFile`. Fehlende Fähigkeiten kommen als Methoden mit Standardumsetzung dazu. Eine nicht unterstützte Fähigkeit mit Wirkung meldet `Unsupported`; nur reine Hinweise dürfen folgenlos sein.
2. `Vfs9` wird nicht angelegt. Er gehört zum Fallback Format 9S (`docs/Contextra-Store_Format_9S.md`) und entsteht erst, wenn dieser eintritt.
3. `SPEC §3` führt `Vfs9` nicht mehr als Soll-Port.

## Abnahme

`rg 'Vfs9' crates/ --glob '*.rs'` liefert keinen Treffer; `tests/vfs_io_hinweise.rs` in `contextra-ports` ist grün.
