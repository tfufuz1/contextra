# D-192 — Einsatzprofile, RAM-/Flash-Budgets, Platzreserve und Threads

**Status:** Angenommen, revidiert 2026-12-17 (`D-207`), Umsetzung `B-50`, Durchsetzung im Store `B-534` · **Ergänzt:** `D-176`, `D-201` · **SPEC:** §2.5, §5

## Kontext
Im früheren Entwurf summierten sich fixe Komponenten-Kappen (`MemTable`, `TxBuffer`, `Compaction`, `f32`-HNSW) auf über 1 GiB und sprengten das 512-MiB-Edge- sowie das 128-MiB-Micro-Budget. Zudem war eine 16-MiB-Platzreserve mathematisch zu klein, um bei vollem Datenträger (`ENOSPC`) eine 64-MiB-Datei umzuschreiben, und Copy-on-Write-Dateisysteme (`btrfs`, `ZFS`) können selbst `unlink()` mit `ENOSPC` scheitern lassen.

## Entscheidung
1. **Vier Profile in `DeploymentProfile` (`contextra-types`):** `Micro`, `Edge`, `Standard` (alias `Base` für B2B-/Basisstationen) und `Regulated`. `ContextraBuilder::profile(...)` setzt geprüfte Vorgaben; explizite Überschreibungen werden in `build()` fail-closed gegen die Profil-Invarianten geprüft (`INV-CFG-1`, nie stille Degradation).
2. **Strenge RAM-Budget-Invariante:** Für jedes Profil gilt $\sum \text{Teilbudgets} \le 0{,}88 \cdot \text{max\_ram\_mb}$, überwacht durch einen zentralen `MemoryGovernor` auf Basis von `BudgetLedger` (`D-201`).
3. **Harte ENOSPC-Kopplung (`INV-ENOSPC-1`, `D-201`):** Jede Ausgabedatei wird hart bei `MAX_FILE_BYTES` geteilt. Es gilt zwingend $\text{erase\_reserve\_bytes} \ge \lceil 1{,}33 \cdot B_{\min} \rceil$ mit $B_{\min} = \lceil 1{,}15 \cdot (\text{MAX\_FILE\_BYTES} + \text{LOG\_SEGMENT\_BYTES} + 4\text{ MiB}) \rceil$.

| Eigenschaft | `Micro` (1.1+) | `Edge` | `Standard` / `Base` | `Regulated` |
| --- | --- | --- | --- | --- |
| Referenzhardware | R0 (Cortex-A, 1 GB, eMMC) | R2 (Jetson Orin NX 16 GB, NVMe) | R1 (x86_64 IPC, ≥ 16 GB, NVMe) | R1 / R2 (Pflege, Klinik, öffentl. Raum) |
| Hartes `max_ram_mb` | `128 MiB` (`97` geplant, `112` Grenze) | `512 MiB` (`332` geplant, `450` Grenze) | `4.096 MiB` (`2.232` geplant, `3.604` Grenze) | wie `Standard` |
| Zeigertabelle (aktiv + eingefroren) | `2 MiB` | `8 MiB` | `64 MiB` | `64 MiB` |
| Umlagern und Indexbau, Spitze | `8 MiB` | `32 MiB` | `128 MiB` | `128 MiB` |
| S3-FIFO Cache (`O_DIRECT`) | `16 MiB` (`2` Shards) | `64 MiB` (`8` Shards) | `512 MiB` (`32` Shards) | `512 MiB` (`32` Shards) |
| Vektor-RAM-Kappe (nur SQ8 + Topologie) | Flat SQ8 (`≤ 28 MiB`, Ziel `≤ 50k×384d ≈ 18,3 MiB`) | SQ8 + ACORN-1 (`≤ 72 MiB`, `100k×384d`) | SQ8 + ACORN-γ (`≤ 512 MiB`, `≤ 500k×384d`) | wie `Standard` |
| `MAX_FILE_BYTES` / `LOG_SEGMENT_BYTES` / `MAX_RECORD_BYTES` | `4 MiB` / `2 MiB` / `256 KiB` | `16 MiB` / `8 MiB` / `1 MiB` | `64 MiB` / `32 MiB` / `4 MiB` | `64 MiB` / `32 MiB` / `4 MiB` |
| `erase_reserve_bytes` | `≥ 16 MiB` | `≥ 64 MiB` (Default `128 MiB`) | optional (`≥ 192 MiB` wenn aktiv) | **`≥ 192 MiB`** (Pflicht) |
| Durability & Log-Schutz | `Synced` + Kette | `Synced` + Kette (opt. AEAD) | `Synced` + Kette + AEAD | **`Synced` + Kette + AEAD (Pflicht)** |
| Verschlüsselung & Argon2id | Opt. (`19 MiB, t=3, p=1`) | Empf. (`64 MiB, t=3, p=4`/TPM2) | Standard (`64 MiB, t=3, p=4`) | **Pflicht** (TPM2 Signed PCR + Recovery) |
| `SameDevicePolicy` (`D-191`) | `Warn` | `Warn` | `Allow` | **`Reject`** |
| Offline-Frist für Höchstfristen | 7 Tage Boot-Zeit | 7 Tage Boot-Zeit | 7 Tage Boot-Zeit | **0 Tage** |
| Löschfrist nach Rückzug [P] | 7 Tage | 7 Tage | 7 Tage | **24 Stunden** |
| CoW-FS (`btrfs`/`ZFS`) | fail-closed abgelehnt | fail-closed abgelehnt | abgelehnt (Ausnahme `allow_cow_fs`) | **fail-closed abgelehnt** |
| Suchthreads (`ComputePool`) | `1` | `≤ 2` | automatisch | `≤ 2` |
| Hintergrund-I/O-Limit | `8 MiB/s` [P] | `32 MiB/s` [P] | `None` | `32 MiB/s` [P] |
| WA-Alarm / TBW-Schutz | `WA > 4` + Tages-TBW | `WA > 6` + Tages-TBW | `WA > 8` | `WA > 8` |
| Löschmodus & Nachweis | Physisch (`Purged`) | Physisch + opt. Subject-DEK | Subject-DEK + Physisch | **Subject-DEK + Ed25519-Proof + Audit** |

4. **Harte Prüfmatrix in `build()` für `Regulated`:** Verletzt eine Überschreibung `DurabilityMode::Synced`, `erase_reserve_bytes >= 192 MiB`, `KeyProvider`, Verschlüsselung, `SameDevicePolicy::Reject`, `deletion-proof` oder `crypto-shred`, bricht `build()` fail-closed mit benanntem Fehler ab.
5. `Standard` erhält die bestehende B2B-Abwärtskompatibilität (Beobachtungspfad standardmäßig aus, `try_observe` liefert `Rejected(Disabled)`).
6. **Durchsetzung im Typ (`D-207`):** Der Store wird als `Store<P: Profile>` übersetzt und hat keine Vorgabe ohne Profil. `mmap` ist in keinem Profil wählbar. Überschreibungen dürfen Grenzen nur verschärfen.
7. Die Teilbudgets je Pool stehen in `D-207` Abschnitt 3.8 und werden durch M4 bestätigt.

## Abnahme
Voller Datenträger im Profil `Edge` und `Regulated` auf echtem kleinem `ext4`-Dateisystem: `erase` bis `Purged` gelingt trotz 100 % Füllstand, danach kehrt der Store nach Freigabe in den Normalbetrieb zurück. CoW-FS-Erkennung in `contextra-sys` lehnt `btrfs`/`ZFS` fail-closed ab.
