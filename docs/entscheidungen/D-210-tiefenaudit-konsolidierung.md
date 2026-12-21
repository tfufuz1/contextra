# D-210 — Konsolidierung Tiefenaudit, Audit-Bericht und Dokument-Governance

**Status:** Angenommen 2026-12-19 · **Code-Basis:** `HEAD 0ae4587af` · **Präzisiert:** `D-207` (§3 Byte-Layouts, §1.5 Abnahme), `D-208`, `D-209` · **SPEC:** §4, §5, §9.2

## Kontext

Drei externe Recherche-Berichte (Tiefenaudit, Audit- und Spezifikationsbericht, „Einheitliche Spezifikation v11.0“) wurden am Quelltext geprüft. Die SPEC und `Contextra-Store_Format_9S.md` verweisen auf die Kennungen `D-NEU-1` bis `D-NEU-12`, die bis dahin nirgends als Entscheidung geführt waren. Diese Entscheidung vergibt dafür eine eigene Kennung, legt die Rangfolge der Dokumente fest und trennt, was im heutigen Kern (Format 8) gilt und was erst für Format 9S.

## Festlegung

### 1. Geltungsbereich (aktualisiert durch `D-211`)

- **`Single-Truth-8R` (verbindliche 1.0-Zielarchitektur, `D-211`):** Übernimmt alle formatunabhängigen Härtungen (`B-55c`, `B-548`, `B-549`, `ERASE_RESERVE_MIN = 20/72/264 MiB`, `MandatorySync`/`RankingAsync` + `engine_applied_seq`-Klammerung `Z-9`, `fsyncgate` + `O_DIRECT`-`reload_cold()`, `subjects.kdb`-Altslot-Nachlauf, `INV-LOCK-2` `.dirlock`, `INV-CLOCK-1` Dual-Frist, `INV-BACKUP-1` `ErasureLedger`) auf `MFW5`-WAL + `SSTable V5` + `MANIFEST` v3 + Lethe/FADE-Compaction (ohne `CSG2`/`ACT7`, `0 tokio`).
- **Format 9S (bedingter Fallback `O2`):** Die Format-9S-spezifischen Bausteine (`store.sb`, `CFR9`-Wert-Log, `KeyRunShard`s) gelten erst, wenn eine Umkehrbedingung aus `D-207 §1.5` / `D-211` zum Neubau führt.

### 2. Die zwölf Bausteine (Format 9S)

| Kennung | Festlegung | Invariante |
| --- | --- | --- |
| `D-NEU-1` | Recovery berechnet `X` je Record über alle Rumpfbytes neu. Die Kette `K` bindet `(rec_seq ‖ X)`. | `INV-LOG-4` |
| `D-NEU-2` | Kein Commit-Frame vor dem per `fdatasync` gesicherten `SegmentHeader`. | `INV-LOG-5` |
| `D-NEU-3` | Prüfsummen-Entlastung: `X` nur von `store_id` abhängig, `M_rec` adressgebunden, Recovery prüft vollständig. | `INV-LOG-4` |
| `D-NEU-4` | Log-Abriss wird per `ftruncate` + `fsync` entfernt, `earliest_purge_deadline` persistent. | `INV-DELETE-6` |
| `D-NEU-5` | `O_DIRECT` nur nach Prüfung von `fs_class`, `statx(STATX_DIOALIGN)` und `/proc/mounts`. Nach `EIO` kein zweiter `fsync` (fsyncgate): `Poisoned`. | `INV-ROLLBACK-1` |
| `D-NEU-6` | Superblock-Rückfall nur bei korruptem Slot. Lückenlose `sync_dir`-Kette inkl. `parent(data_dir)`. `subjects.kdb` crashfest. | `INV-PUB-3`, `INV-RECOVER-3` |
| `D-NEU-7` | Idempotenz über Writer-Wasserstand `(writer_id, writer_epoch, writer_seq)`, nicht über einen globalen Ringpuffer. | `INV-IDEM-2` |
| `D-NEU-8` | Ring 1 speichert opake, geordnete Schlüssel. Ring 3 kodiert sie binär und PII-frei. Kein fester `IndexKey` im Store. | `INV-KEY-1` |
| `D-NEU-9` | Harte Kappen für alles, was im RAM wächst (`MAX_LIVE_KEYS`, `KEYRUN_MAX_BASE_SHARDS`, `POINTER_TABLE_HARD_CAP`); `KeyRunSet` ≤ 4 Deltas. | `INV-CAP-1` |
| `D-NEU-10` | Checkpoint `N` und direkt `N+1` über `store.sb`, Aufräumen erst danach. | `INV-DELETE-6` |
| `D-NEU-11` | Hintergrund-Scrubber in `ctx-maint`, gedrosselt, ohne Schreibverschleiß. | `INV-SCRUB-1` |
| `D-NEU-12` | `boot_epoch` bei Wechsel von `boot_id`/Host-Fingerabdruck/`CLOCK_BOOTTIME`-Rücksprung. Migration nur Side-by-Side mit unveränderter Quelle. | `INV-CLOCK-1`, `INV-MIG-1` |

Weitere am Code geprüfte Übernahmen aus dem Audit-Bericht: `KeyVersion` = mutierende `CommitSeq` (`B-4`, ABA-frei), `ERASE_RESERVE_MIN_*` = `20 / 72 / 264 MiB` (`B-8`), Blocked-Bloom (`B-9`), `RecordKind::Pad` (`Z-2`), `engine_applied_seq`-Klammerung (`Z-9`), externes `ErasureLedger` (`B-5`).

### 3. Abgelehnt

- Ein fester 25-Byte-`IndexKey` im Store (`Z-10`): verletzt die Ringgrenze, ersetzt durch `D-NEU-8`.
- Idempotenz über den globalen Ringpuffer (`B-10`): ersetzt durch `D-NEU-7`.
- Die Datei „Einheitliche Spezifikation v11.0“ als SPEC-Ersatz: enthält Chat-Artefakte und die überholte 192-MiB-Reserveformel. Sie liegt unter `docs/research/` und ist rein informativ.

### 4. Dokument-Governance

- Normativ bleiben `docs/SPEC.md` (v10.2), die Entscheidungen (`D-180` bis `D-211`), die technische Implementierungsspezifikation [`docs/SPEC-IMPL-8R.md`](../SPEC-IMPL-8R.md) (verbindlich für 1.0, Rang unter der SPEC), [`docs/Contextra-Store_Format_9S.md`](../Contextra-Store_Format_9S.md) (nur bedingter Fallback `O2`), `capabilities.toml` und die `BACKLOG.md` je Crate.
- Recherche- und Audit-Berichte gehören nach `docs/research/` und werden in [`docs/research/INDEX.md`](../research/INDEX.md) geführt. Sie liefern Thesen, keine Vorgaben.
- Befunde, die am Code nicht belegt sind, bleiben im Backlog als „ungeprüft“ markiert und gelten nicht als Vertrag.

## Abnahme

- `python3 tools/checks/docs_consistency.py` meldet 0 Befunde.
- `python3 tools/extract/generate_workspace_map.py --check` ist grün.
- Offene Code-Arbeit steht ausschließlich in `crates/contextra-store/BACKLOG.md` (`B-55c`, `B-539`).
