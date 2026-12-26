# Backlog: `contextra-sys`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-sys --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-sys`).
- **Änderungen wirken auf:** `store`, `vector`, `crypto`.
- **Neue Kennungen:** `B-200` bis `B-249`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-202` | P2 | Tresor `vault::LockedRegion` steht (`DR1-05`). Offen: Nutzer in `contextra-crypto`/`store` (`Regulated` wählt `RequireLocked`, Degradierung melden). | — | `D-200`, `D-203`, `D-208`, `D-211` | Verifiziert |
| `B-203` | P2 | Nur lesender Bericht `hardware_diag::diagnose_storage_env` steht (`DR1-06`). Offen: Ausgabe in `contextra doctor` (CLI), `fsync`-Latenzprobe (eine Messung, gehört in den Messpfad). | — | `D-201`, `D-211` | Verifiziert |
| `B-200` | P4 | Windows- und macOS-Pfade sind gebaut, aber nie ausgeführt worden. Befunde aus dem CI-Lauf von `B-33` hier beheben (Tier-2-CI ab erstem Windows-Pilot / 1.2). Dazu gehört die nur übersetzte Win32-Fehlerabbildung in `acl_win32.rs` (`B-216`, `6754691b3`). | `B-33` | `R-4`, `D-195` | Ungeprüft |
| `B-204` | P1 | `capabilities::KernelCapabilities::probe` steht (`DR1-06`). Offen: Store wertet die Tatsachen aus (ablehnen bei `data=journal` oder unbekanntem Modus, `reload_cold()` nur mit `dio_supported`), `preallocate`, `pwrite_dsync_aligned`. | — | `D-196`, `D-207`, `D-208`, `D-211` | Verifiziert |
| `B-208` | P4 | Nach 1.0: `statfs`/`statvfs`, `rlimit`, `fadvise`, `fallocate`, `pwritev2`, `clock_gettime` über `rustix` statt `libc`. `STATX_WRITE_ATOMIC` (`capabilities.rs`) fehlt auch in `rustix` 1.1.7 und bleibt eigen; macOS-Verhalten vorher prüfen. | — | `R-2` | Statisch geprüft |

## Stand der Durchsicht vom 2026-12-26 (`B-209` bis `B-217`)

- **Erledigt.** `B-209`/`B-214` `c42baef95`, `B-210` `435fe0128`, `B-211` bis `B-213` `2298b800d`, `B-215` `d5383729b`, `B-216` `6754691b3`, `B-217` `05f4a9e5a`, Tests `a565a3dfa`.
- **Geprüft.** 81 Tests des Crates und `contextra-store` (889 bestanden, 15 ignoriert); Clippy mit `-D warnings` und Zero-Panic-Lauf; Clippy der Bibliothek für `x86_64-pc-windows-gnu`, `aarch64-unknown-linux-gnu`, `x86_64-apple-darwin`. Rot ohne Fix: `B-209` (`SIGABRT`), `B-210`, `B-212`, `B-213`.
- **Nicht rot zu zeigen.** `B-211` und die Kürzung aus `B-215` wirken nur auf 32-Bit-Zielen.
- **Verhalten.** Der Store lehnt jetzt auch `9p` (WSL2 `/mnt/c`), `ceph`, `afs`, `lustre` und Cloud-Ordner hinter Symlinks oder unter `Library/CloudStorage` ab.
- **Abdeckung (`src` samt Testmodulen).** Zeilen 92,99 % → 95,97 %, Regionen 91,31 % → 94,44 %. Offen bleiben vor allem Zweige, die einen Fehler des Betriebssystems verlangen (`statx`, `mmap`, `madvise`, `/proc` nicht lesbar), ein Dateisystem ohne Sperren (`dirlock.rs`) und eine Datei fremder UID (`acl_win32.rs`). Windows und macOS werden hier nicht ausgeführt (`B-200`).

## Spezifikationen

### `B-202`: `mlock`-Vault

- **Stand.** `src/vault.rs`: `LockedRegion::new(len, VaultPinPolicy)`, `SysVaultError`, `VaultLockStatus`. Linux: `mmap` → `MADV_DONTDUMP` → `MADV_WIPEONFORK` → `mlock`; `Drop` nullt, `munlock`, `munmap`. Andere Plattformen: genullter Heap, immer `DegradedUnlocked`. Die Obergrenze 512 KiB gilt je Prozess in ganzen Seiten, auch ohne Sperre.
- **Konstante.** `may_depend_on = []` bleibt; `tests/arch/tests/safety_kommentare.rs` hält `MAX_LOCKED_VAULT_BYTES` gleich mit `contextra-types`.
- **Grenzen.** `mlockall` wird nie aufgerufen. Kopien des Aufrufers und Suspend-to-Disk schützt die Region nicht.
- **Test.** `tests/vault_memlock.rs` ist ein eigenes Binary, weil `RLIMIT_MEMLOCK = 0` für den ganzen Prozess gilt.

### `B-203`: Linux-Hardware-Diagnose für `contextra doctor`

- **Zweck.** `doctor` soll vor dem ersten Schreiben sagen können, ob das Medium die Dauerhaftigkeitszusagen überhaupt einhalten **kann**.
- **Quellen (nur lesen).** `/proc/mounts` (`barrier=1`, `data=ordered`), `/sys/block/<dev>/queue/` (Scheduler, `write_cache`, `rotational`, `logical_block_size`), `/sys/block/*/stat` für die Schreibverstärkungsmessung.
- **Regeln.** Jede Datei kann fehlen (Container, nicht-Linux, `hidepid`): Ein fehlender Pfad ergibt „unbekannt", nie einen Abbruch und nie eine stillschweigende Zusage. Keine Werte **schreiben** — `doctor` ist ein Diagnosewerkzeug und verändert das System nicht.
- **Abgrenzung.** Die Bewertung der Schreibverstärkung gehört in den Messpfad (`EXP-1`/`EXP-2`), nicht in `doctor`; hier entstehen nur die Rohwerte. `/proc/self/io write_bytes` ist als alleinige Quelle **unzulässig** (`SPEC` §5.4).

## Wissen für Änderungen

- `classify_filesystem`: Der Cloud-Sync-Ordnername schlägt auch `overlayfs` und `tmpfs`; bis 2026-12-25 galt ein `Dropbox`-Pfad im Container als `OverlayFs` und wurde nur gewarnt.

- `counting_alloc` hat zwei Zähler: `CountingAlloc` prozessweit (lebende Bytes, Spitze, Anzahl; Nutzer `contextra-vector/tests/{flat,hnsw}_alloc.rs`) und `ThreadCountingAlloc` je Thread (`thread_snapshot() -> ThreadAllocSnapshot { allocs, deallocs, bytes }`, Differenz über `since`; Nutzer `contextra-text/tests/alloc_profiler.rs`). `realloc` zählt dort als eine Anforderung mit voller neuer Größe plus eine Freigabe. Die Thread-Zähler sind für alle Instanzen gemeinsam; der Zugriff aus dem Allokator darf nie allokieren oder panicken (`const`-`thread_local` ohne Destruktor, `try_with`). Miri: `cargo +nightly miri test -p contextra-sys --lib counting_alloc`.
- `open` mit `O_DIRECT` beweist nichts: `tmpfs` (ab Linux 6.6) und `ext4 data=journal` nehmen es an und puffern. Maßgeblich ist `KernelCapabilities::dio_supported`.
- `/proc/mounts` lässt `data=` weg, wenn es dem Superblock-Standard entspricht; `mounts.rs` liest deshalb auch `/proc/fs/ext4/<gerät>/options`. `None` heißt unbekannt, nicht unbedenklich.
- `probe` liefert bei `ENOSPC`/`EDQUOT`/`EROFS` zurückhaltende Werte (`ProbeOutcome::NoWritableSpace`), damit das Löschen auf voller Platte möglich bleibt; `EIO` wird gemeldet.

- Eine der Unsafe-Inseln (`INV-UNSAFE-1`): jeder `unsafe`-Block trägt einen `// SAFETY:`-Kommentar.
- Einzige Stelle für `sync_all`, `fdatasync`, `sync_dir`, `O_DIRECT`, `posix_fadvise`, `CLOCK_BOOTTIME` und `mlock`.
- `EINTR` wird höchstens `MAX_EINTR_RETRIES`-mal wiederholt (`direct_io::mit_eintr_grenze`); neue Syscall-Schleifen nutzen diese Funktion.
- Sync läuft über `File::sync_all`/`sync_data` (`B-207`); die std 1.89 gibt je Plattform dieselbe Garantie. Die atomare Schreibfolge gehört dem `Vfs`-Adapter in `contextra-store`, nicht `sys`.
