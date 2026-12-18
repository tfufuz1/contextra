# Backlog: `contextra-sys`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-sys --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-sys`).
- **Änderungen wirken auf:** `store`, `vector`, `crypto`.
- **Neue Kennungen:** `B-200` bis `B-249`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-202` | P2 | `mlock`-Vault aus Git-Anker `4e4d6e915` (`src/vault.rs`) per EPAG wiederherstellen: selektives Pinning ausschließlich für Schlüsselmaterial und Krypto-Scratchpads (`≤ 512 KiB`, passt sicher in `RLIMIT_MEMLOCK = 8 MiB`), niemals `mlockall`. | — | `D-200`, `D-203`, `D-208` | Soll |
| `B-203` | P2 | Linux-Hardware-Diagnose für `contextra doctor`: `/proc/mounts` (`barrier=1`, `data=ordered`), `/sys/block/<dev>/queue/fua`, NVMe-VWC-Status und `fsync`-Latenzprobe (`< 20 µs`-Warnung). | — | `D-201` | Soll |
| `B-200` | P4 | Windows- und macOS-Pfade sind gebaut, aber nie ausgeführt worden. Befunde aus dem CI-Lauf von `B-33` hier beheben (Tier-2-CI ab erstem Windows-Pilot / 1.2). | `B-33` | `R-4`, `D-195` | Ungeprüft |
| `B-204` | P1 | Vorbelegung & WAL-Direct-I/O für Log-Segmente: `preallocate` mit den Arten genullt und `fallocate` (1-MiB-Schritte), `pwrite_dsync_aligned` auf strikten `4-KiB`-Grenzen (`IO_ALIGN = 4_096`, `INV-LOG-1`, entschieden durch `EXP-1`/`EXP-2`), dazu Kurzschreib- und `EIO`-Pfade. | `B-539` (Neubau) | `D-207`, `D-208` | Soll |

## Spezifikationen

### `B-202`: `mlock`-Vault (`4e4d6e915`)

- **Zieldateien:** `src/vault.rs`, `src/lib.rs`.
- **Umsetzung (EPAG):** `LockedRegion::new(len)` (`mlock` + `MADV_DONTDUMP` + `ZeroizeOnDrop`, `RLIMIT_MEMLOCK`-Prüfung, ≤ 512 KiB, niemals `mlockall`) aus Commit `4e4d6e915` extrahieren, zero-panic härten (`R-1`) und `// SAFETY:` je Syscall ergänzen.

## Wissen für Änderungen

- Eine der Unsafe-Inseln (`INV-UNSAFE-1`): jeder `unsafe`-Block trägt einen `// SAFETY:`-Kommentar.
- Einzige Stelle für `sync_all`, `fdatasync`, `sync_dir`, `rename`, `O_DIRECT`, `posix_fadvise`, `CLOCK_BOOTTIME` und `mlock`.
