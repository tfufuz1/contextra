# PLAN — `contextra-sys`

> Rev. 9 · Stand 2026-12-05 · HEAD `ad9f3cd99` · Ring 0/A · **Unsafe-Insel**
> Norm: `docs/SPEC.md` §4 `R-4`, §6.2, §6.9; `D-27`, `D-30`, `D-42`, `D-69`.
> Alte Fassung (`WP-01`…`WP-04`, Miri-Evidenz): `git show ad9f3cd99:crates/contextra-sys/PLAN.md`.

## Auftrag

Die OS-Schicht: `mmap`/`SealedMap`, `DirLock`, `write_atomic`, `sync_dir`, `FsClass`, `PlatformCaps`. Mit Rev. 9 öffnet sie zusätzlich die Vektor- und Text-Segmente (`V4`).

## Invarianten

- **SY-1** Schreibpfad: Temp → `write_all` → `sync_all` → `rename` → `sync_dir`; jeder Schritt hat einen Fehlerinjektionspunkt (`fault-injection`).
- **SY-2** `SealedMap` gibt nur unveränderliche Dateien frei. `advise` ist ein Hinweis ohne Korrektheitsfolge.
- **SY-3** Jede `unsafe`-Stelle ist mit `// SAFETY:` begründet und unter Miri isoliert testbar.

## Arbeit

| ID | Inhalt | Gate |
| --- | --- | --- |
| `WP-02` | Durability-Primitiven zentral, `DirLock`, Miri-Isolation (`F1.3`) | Fehlerinjektion je Schritt |
| `WP-04` | `SealedMap::advise`, `AsRef<[u8]>` für Zero-Copy-SST- und Segment-Reads | Punktzugriff ungecacht ≤ 2 µs (mit `store` `WP-P2`) |
| `V4-SY` | Segmentdateien über `SealedMap`; Prüfsumme je Block lazy beim ersten Zugriff | B-7 |
| `F1.3` | echte FS-Erkennung `FsClass` (Cloud-Sync-Pfade, Netzlaufwerke), Windows | Test je Klasse |
| `WP-03` | `sys_bench` ohne Panic (typisierter Skip), Miri-Smoke | `sys_bench` grün |

Erledigt: `WP-01` (`vault.rs`/`mlock.rs` entfernt, `D-30`).
