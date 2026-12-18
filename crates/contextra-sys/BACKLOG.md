# Backlog: `contextra-sys`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-sys --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-sys`).
- **Änderungen wirken auf:** `store`, `vector`, `crypto`.
- **Neue Kennungen:** `B-200` bis `B-249`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-205` | P0 | Linux-I/O-Primitive für Welle 1/2: `fallocate(0)`-Wrapper für `EraseReserve::fill()` (< 5 ms statt 128-MiB-Nullung, mit Fallback bei fehlender FS-Unterstützung), `pwritev2(RWF_DSYNC)` mit dynamischem Sektor-Padding (`512 B` / `4 KiB`) sowie Linux-6.14-`RWF_DONTCACHE` (mit sauberem `EINVAL`/`EOPNOTSUPP`-Fallback). | — | `D-208` | Soll |
| `B-202` | P2 | `mlock`-Vault aus Git-Anker `4e4d6e915` (`src/vault.rs`) per EPAG wiederherstellen: selektives Pinning ausschließlich für Schlüsselmaterial und Krypto-Scratchpads (`≤ 512 KiB`, passt sicher in `RLIMIT_MEMLOCK = 8 MiB`), niemals `mlockall`. | — | `D-200`, `D-203`, `D-208` | Soll |
| `B-203` | P2 | Linux-Hardware-Diagnose für `contextra doctor`: `/proc/mounts` (`barrier=1`, `data=ordered`), `/sys/block/<dev>/queue/fua`, NVMe-VWC-Status und `fsync`-Latenzprobe (`< 20 µs`-Warnung). | — | `D-201` | Soll |
| `B-200` | P2 | Windows- und macOS-Pfade sind gebaut, aber nie ausgeführt worden. Befunde aus dem CI-Lauf von `B-33` hier beheben. | `B-33` | `R-4` | Ungeprüft |
| `B-204` | P1 | Vorbelegung für Log-Segmente: `preallocate` mit den Arten genullt und `fallocate`, in Schritten von 1 MiB, dazu Kurzschreib- und `EIO`-Pfade. M1 entscheidet je Profil über die Art. | `B-539` (Neubau) | `D-207` | Soll |

## Spezifikationen

### `B-201`: `O_DIRECT`, `posix_fadvise` & `statfs`-Klassifikation

- **Zieldateien:** `src/fs.rs`, `src/direct_io.rs` (neu), `src/lib.rs`.
- **Umsetzung:**
  1. `AlignedBuffer` (4.096-Byte-Ausrichtung über `std::alloc::Layout::from_size_align(len, 4096)` + `Drop`-Deallokation + `// SAFETY:`-Kommentar) sowie `open_direct_readonly(path)` (`O_RDONLY | O_DIRECT` unter Linux; Fehler mit `Unsupported` wenn das Dateisystem `O_DIRECT` mit `EINVAL` ablehnt).
  2. `fadvise_dontneed(fd, offset, len)` und `fadvise_random(fd)` via `libc::posix_fadvise` auf seitenausgerichteten Bereichen.
  3. `classify_filesystem(path)` verifizieren, dass `btrfs`, `ZFS`, `FAT/exFAT`, `NFS/SMB` und `FUSE` eindeutig als `SysFsClass::CowWithHint` / `Network` / `Fuse` / `FatExfat` erkannt werden.
- **Tests:** Alignment- und `O_DIRECT`-Lesetest auf echtem `ext4`-Tempdir (mit Fallback-Nachweis auf `tmpfs`); Miri-Prüfung auf `AlignedBuffer` (Stacked/Tree Borrows).

### `B-202`: `mlock`-Vault (`4e4d6e915`)

- **Umsetzung (EPAG):** `vault.rs` (`LockedRegions::is_strict`, `mlock`/`munlock` mit `RLIMIT_MEMLOCK`-Prüfung) aus Commit `4e4d6e915` extrahieren, zero-panic härten (`R-1`) und `// SAFETY:` je Syscall ergänzen.

## Wissen für Änderungen

- Eine der Unsafe-Inseln (`INV-UNSAFE-1`): jeder `unsafe`-Block trägt einen `// SAFETY:`-Kommentar.
- Einzige Stelle für `sync_all`, `fdatasync`, `sync_dir`, `rename`, `O_DIRECT`, `posix_fadvise`, `CLOCK_BOOTTIME` und `mlock`.
