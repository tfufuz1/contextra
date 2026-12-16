# D-192 — Einsatzprofile, RAM-/Flash-Budgets, Platzreserve und Threads

**Status:** Angenommen, revidiert 2026-12-16, Umsetzung `B-50` · **Ergänzt:** `D-176`, `D-201` · **SPEC:** §2.5, §5, §8.7

## Kontext
Im früheren Entwurf summierten sich fixe Komponenten-Kappen (`MemTable`, `TxBuffer`, `Compaction`, `f32`-HNSW) auf über 1 GiB und sprengten das 512-MiB-Edge- sowie das 128-MiB-Micro-Budget. Zudem war eine 16-MiB-Platzreserve mathematisch zu klein, um bei vollem Datenträger (`ENOSPC`) eine 64-MiB-SSTable atomar umzuschreiben, und Copy-on-Write-Dateisysteme (`btrfs`, `ZFS`) können selbst `unlink()` mit `ENOSPC` scheitern lassen.

## Entscheidung
1. **Vier Profile in `DeploymentProfile` (`contextra-types`):** `Micro`, `Edge`, `Standard` (alias `Base` für B2B-/Basisstationen) und `Regulated`. `ContextraBuilder::profile(...)` setzt geprüfte Vorgaben; explizite Überschreibungen werden in `build()` fail-closed gegen die Profil-Invarianten geprüft (`INV-CFG-1`, nie stille Degradation).
2. **Strenge RAM-Budget-Invariante:** Für jedes Profil gilt $\sum \text{Teilbudgets} \le 0{,}88 \cdot \text{max\_ram\_mb}$, überwacht durch einen zentralen `MemoryGovernor` auf Basis von `BudgetLedger` (`D-201`).
3. **Harte ENOSPC-Kopplung (`INV-ENOSPC-1`, `D-201`):** Jede Ausgabedatei (SSTable V5 / `CSG2`) wird hart bei `MAX_FILE_BYTES` gesplittet. Es gilt zwingend $\text{erase\_reserve\_bytes} \ge \lceil 1{,}33 \cdot B_{\min} \rceil$ mit $B_{\min} = \lceil 1{,}15 \cdot (\text{MAX\_FILE\_BYTES} + \text{WAL\_SEGMENT\_BYTES} + 4\text{ MiB}) \rceil$.

| Eigenschaft | `Micro` (1.1+) | `Edge` | `Standard` / `Base` | `Regulated` |
| --- | --- | --- | --- | --- |
| Referenzhardware | R0 (Cortex-A, 1 GB, eMMC) | R2 (Jetson Orin NX 16 GB, NVMe) | R1 (x86_64 IPC, ≥ 16 GB, NVMe) | R1 / R2 (Pflege, Klinik, öffentl. Raum) |
| Hartes `max_ram_mb` | `128 MiB` (`112` Summe) | `512 MiB` (`400` Summe) | `4.096 MiB` (`2.304` Summe) | `4.096 MiB` (`2.304` Summe) |
| MemTable (Active + Imm) | `4 + 4 = 8 MiB` | `32 + 32 = 64 MiB` | `128 + 128 = 256 MiB` | `128 + 128 = 256 MiB` |
| Compaction-Streaming-Peak | `16 MiB` | `48 MiB` | `256 MiB` | `256 MiB` |
| S3-FIFO Cache (`O_DIRECT`) | `16 MiB` (`2` Shards) | `64 MiB` (`8` Shards) | `512 MiB` (`32` Shards) | `512 MiB` (`32` Shards) |
| Vektor-RAM-Kappe | Flat SQ8 (`≤ 28 MiB`, Ziel `≤ 50k×384d ≈ 19,1 MiB`) | SQ8-in-RAM + ACORN-1 + Disk-`f32` (`≤ 72 MiB`, `100k×384d`) | SQ8/`f32` + ACORN-γ (`≤ 512 MiB`) | wie `Standard` |
| `MAX_FILE_BYTES` / `WAL` / `MAX_RECORD_BYTES` | `4 MiB` / `2 MiB` / `256 KiB` | `16 MiB` / `8 MiB` / `1 MiB` | `64 MiB` / `32 MiB` / `4 MiB` | `64 MiB` / `32 MiB` / `4 MiB` |
| `erase_reserve_bytes` | `≥ 16 MiB` | `≥ 64 MiB` (Default `128 MiB`) | optional (`≥ 192 MiB` wenn aktiv) | **`≥ 192 MiB`** (Pflicht) |
| Durability & WAL-Schutz | `Synced` | `Synced` (opt. AEAD) | `Synced` (AEAD) | **`Synced` + AEAD + `prev_tag`-Kette** |
| Verschlüsselung & Argon2id | Opt. (`19 MiB, t=3, p=1`) | Empf. (`64 MiB, t=3, p=4`/TPM2) | Standard (`64 MiB, t=3, p=4`) | **Pflicht** (TPM2 Signed PCR + Recovery) |
| `SameDevicePolicy` (`D-191`) | `Warn` | `Warn` | `Allow` | **`Reject`** |
| `use_mmap` (`D-196`) | verboten | aus (schaltbar) | aus (schaltbar) | **verboten** |
| CoW-FS (`btrfs`/`ZFS`) | fail-closed abgelehnt | fail-closed abgelehnt | Warnung | **fail-closed abgelehnt** |
| Suchthreads (`ComputePool`) | `1` | `≤ 2` | automatisch | `≤ 2` |
| Compaction-I/O-Limit | `8 MiB/s` [P] | `32 MiB/s` [P] | `None` | `32 MiB/s` [P] |
| WA-Alarm / TBW-Schutz | `WA > 4` + Tages-TBW | `WA > 6` + Tages-TBW | `WA > 8` | `WA > 8` |
| Löschmodus & Nachweis | Physisch (`Purged`) | Physisch + opt. Subject-DEK | Subject-DEK + Physisch | **Subject-DEK + Ed25519-Proof + Audit** |

4. **Harte Prüfmatrix in `build()` für `Regulated`:** Verletzt eine Überschreibung `DurabilityMode::Synced`, `erase_reserve_bytes >= 192 MiB`, `KeyProvider`, `use_mmap == false`, `SameDevicePolicy::Reject`, `deletion-proof`, `crypto-shred` oder `wal-hmac`/`prev_tag`, bricht `build()` fail-closed mit benanntem Fehler ab.
5. `Standard` erhält die bestehende B2B-Abwärtskompatibilität (Beobachtungspfad standardmäßig aus, `try_observe` liefert `Rejected(Disabled)`).

## Abnahme
Voller Datenträger im Profil `Edge` und `Regulated` auf echtem kleinem `ext4`-Dateisystem: `erase` bis `Purged` gelingt trotz 100 % Füllstand, danach kehrt der Store nach Freigabe in den Normalbetrieb zurück. CoW-FS-Erkennung in `contextra-sys` lehnt `btrfs`/`ZFS` fail-closed ab.
