# Backlog: `contextra-sys`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-sys --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-sys`).
- **Änderungen wirken auf:** `store`, `vector`, `crypto`.
- **Neue Kennungen:** `B-200` bis `B-249`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-202` | P2 | `mlock`-Vault (`src/vault.rs`, `LockedRegion` + eigener `SysVaultError`, `may_depend_on = []` bleibt gewahrt, `MAX_LOCKED_VAULT_BYTES = 524_288` per Test gegen `contextra-types` geprüft, Phase 2 `WS-3` `C3.1`): `mmap(MAP_PRIVATE \| MAP_ANONYMOUS)` + `madvise(MADV_DONTDUMP)` + `mlock` (`≤ 512 KiB`, niemals `mlockall`), `write_volatile`-Zeroize + `munlock` + `munmap` im `Drop`; bei knappem `RLIMIT_MEMLOCK` degradieren `Micro`/`Edge`/`Standard` dokumentiert (`VaultUnlocked`), `Regulated` fail-closed. | — | `D-200`, `D-203`, `D-208`, `D-211` | Soll |
| `B-203` | P2 | Linux-Hardware-Diagnose für `contextra doctor`: `/proc/mounts` (`barrier=1`, `data=ordered`, fail-closed Warnung bei `data=journal`/CoW/FUSE), `/sys/block/<dev>/queue/{write_cache,fua,rotational,logical_block_size}`, `O_DIRECT`-Probe, `fsync`-Latenzprobe (`< 20 µs`-Warnung), `RLIMIT_MEMLOCK >= 512 KiB`. | — | `D-201`, `D-211` | Soll |
| `B-200` | P4 | Windows- und macOS-Pfade sind gebaut, aber nie ausgeführt worden. Befunde aus dem CI-Lauf von `B-33` hier beheben (Tier-2-CI ab erstem Windows-Pilot / 1.2). | `B-33` | `R-4`, `D-195` | Ungeprüft |
| `B-204` | P1 | Laufzeit-`KernelCapabilities::probe(data_dir)` (`src/capabilities.rs`, Phase 3 `WS-4` `C4.5`, `D-211`): echte Syscall-Probes ohne `uname`-Parsing für `rwf_dsync`, `rwf_dontcache` (`< 6.14` → `POSIX_FADV_DONTNEED`, JetPack 6.x Linux 5.15 / 7.x Linux 6.8), `rwf_atomic` (`STATX_WRITE_ATOMIC` → sonst Prüfsummen-Frames), `falloc_write_zeroes` (`< 6.17` → `fallocate(0)` + Prezero), `STATX_DIOALIGN` (`4096-B`-Fallback), fail-closed Ablehnung `ext4 data=journal`; dazu `write_all_durable` mit `sync_data()?` (`F-03` `C0.5`), `preallocate` und `pwrite_dsync_aligned` (`4 KiB`, nach `EXP-1`/`EXP-2`). | — | `D-196`, `D-207`, `D-208`, `D-211` | Soll |

## Spezifikationen

### `B-202`: `mlock`-Vault (EPAG-Wiederherstellung aus `4e4d6e915`, Vertrag: Wurzel „Compliance-Krypto")

- **Zieldateien:** `src/vault.rs`, `src/lib.rs`.
- **Umsetzung (EPAG):** `LockedRegion::new(len)` (`mlock` + `MADV_DONTDUMP` + `ZeroizeOnDrop`, `RLIMIT_MEMLOCK`-Prüfung, ≤ 512 KiB, niemals `mlockall`) aus Commit `4e4d6e915` extrahieren, zero-panic härten (`R-1`) und `// SAFETY:` je Syscall ergänzen.

- **Befund (geprüft).** `crates/contextra-sys/src/` enthält **kein** `vault.rs`. `MAX_LOCKED_VAULT_BYTES = 524_288` ist vorhanden (`crates/contextra-types/src/constants.rs:34`, Commit `c49b6d543`). Die Wiederherstellung aus dem Git-Anker `4e4d6e915` ist eine Neuanlage.
- **Übergabe (Stand 2026-12-19, nichts umgesetzt).** Blocker ist die Kante `sys → types`: `capabilities.toml` (`[crates.contextra-sys]`) setzt `may_depend_on = []`, `Cargo.toml` hat keine Abhängigkeit auf `contextra-types`, `fsclass.rs:5` vermeidet sie bewusst. `contextra-types` ist Ring 0 und hängt von keinem Workspace-Crate ab, die Kante schafft also keinen Zyklus. Reihenfolge: (1) `contextra-types` in `capabilities.toml` und `Cargo.toml` eintragen, `python3 tools/extract/generate_workspace_map.py` ausführen, `tools/cc/iso.sh cargo test -p contextra-arch-tests --locked` grün; (2) rote Tests `vault_lehnt_ueber_512_kib_ab`, `vault_ohne_memlock_rechte_meldet_statt_abzubrechen` (unter Miri ignoriert); (3) `LockedRegion`, Re-Export der Konstante aus `lib.rs`. Ist die Kante nicht gewollt, Alternative in einer Entscheidung festhalten: Konstante in `sys` spiegeln und per Test gegen `types` prüfen (widerspricht `R-14`).
- **Umsetzung.** Selektives Pinning **ausschließlich** für Schlüsselmaterial, hart begrenzt auf `MAX_LOCKED_VAULT_BYTES = 524_288` (512 KiB, Konstante in `contextra-types` nach `R-14`, nicht hier). `mlock` scheitert bei knappem `RLIMIT_MEMLOCK` — das ist **kein** Abbruchgrund: Der Vault meldet die Einschränkung, und der Store läuft ohne Pinning weiter. Alles andere würde Contextra auf Standardsystemen unbrauchbar machen.
- **Zwingend.** `ZeroizeOnDrop` auf jedem Puffer; `munlock` **vor** dem Freigeben, sonst bleibt die Seite gepinnt. `unsafe` nur hier (erlaubte Insel), jeder Block mit `// SAFETY:`.
- **Roter Test zuerst.** `vault_lehnt_ueber_512_kib_ab` und `vault_ohne_memlock_rechte_meldet_statt_abzubrechen` (zweiter Test über ein gesenktes `RLIMIT_MEMLOCK`, unter Miri ignoriert).
- **Fallstrick.** Gepinnte Seiten landen nicht im Swap, aber weiterhin in einem Core-Dump. Core-Dumps für den Prozess zu unterdrücken ist Sache des Betreibers und wird dokumentiert, nicht stillschweigend gesetzt.

### `B-203`: Linux-Hardware-Diagnose für `contextra doctor`

- **Zweck.** `doctor` soll vor dem ersten Schreiben sagen können, ob das Medium die Dauerhaftigkeitszusagen überhaupt einhalten **kann**.
- **Quellen (nur lesen).** `/proc/mounts` (`barrier=1`, `data=ordered`), `/sys/block/<dev>/queue/` (Scheduler, `write_cache`, `rotational`, `logical_block_size`), `/sys/block/*/stat` für die Schreibverstärkungsmessung.
- **Regeln.** Jede Datei kann fehlen (Container, nicht-Linux, `hidepid`): Ein fehlender Pfad ergibt „unbekannt", nie einen Abbruch und nie eine stillschweigende Zusage. Keine Werte **schreiben** — `doctor` ist ein Diagnosewerkzeug und verändert das System nicht.
- **Abgrenzung.** Die Bewertung der Schreibverstärkung gehört in den Messpfad (`EXP-1`/`EXP-2`), nicht in `doctor`; hier entstehen nur die Rohwerte. `/proc/self/io write_bytes` ist als alleinige Quelle **unzulässig** (`SPEC` §5.4).

## Wissen für Änderungen

- Eine der Unsafe-Inseln (`INV-UNSAFE-1`): jeder `unsafe`-Block trägt einen `// SAFETY:`-Kommentar.
- Einzige Stelle für `sync_all`, `fdatasync`, `sync_dir`, `rename`, `O_DIRECT`, `posix_fadvise`, `CLOCK_BOOTTIME` und `mlock`.
