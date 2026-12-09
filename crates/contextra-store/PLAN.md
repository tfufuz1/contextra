<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-store`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-store` (`crates/contextra-store`) |
| Ring/Klasse | 1 / B (Fundament mit Formatvertrag) |
| Disposition | umbauen (`D-136`) |
| Stand | 08.12.2026, `HEAD ec076072c` |
| Reifegrad | Kern am Zielbild V3/V4 (MFW5, Aktor, `CatalogState`); Engine noch nicht angeschlossen |
| Entscheidungen | D-136, D-111, D-112, D-104, D-105, D-79…D-103 |
| Befunde | `ST-02`, `ST-13`, `ST-23`, `BX-03`, `A7`, `W-70`, `W-133` |
| SPEC | §3.1, §4 R-4, R-5, R-10, §5, §6, §6.9, §10.3 |

## 2. Zweck und Abgrenzung

Einzige Wahrheit der Daten: `MFW5`-WAL mit WAL-Writer-Aktor (atomare Vergabe von `CommitSeq`, `ChunkSlot`, FCW), `CatalogState` für Zulassung und Replay, LSM (MemTable, SST V5, Compaction), Sichtbarkeitstabelle, Pins, Löschkern mit Quarantäne und Reserve, Lösch-Scanner.

**Nicht Aufgabe dieses Crates:**

- Dokumentmodell und Suche (Engine)
- Index-Sichten (Engine über `CommitApplier`)
- Sicherungsformat (`checkpoint`)

## 3. Ist-Stand

Zählung am HEAD (`rg --files -t rust`, `wc -l`, `rg -c 'pub fn'`): **277** Rust-Dateien, **71102** Zeilen gesamt, davon **37982** unter `src/`, **446** `pub fn`. 12 Testverzeichnisse/-dateien unter `tests/`, 8 Benches, Fuzz vorhanden; Loom-Tests `loom_gate`, `loom_txn`.

**Module:** `wal/` (`mfw5.rs`, `fault.rs`, `mod.rs`), `lsm/` (`actor.rs` 1 827 Zeilen, `catalog_state.rs` 801, `recovery.rs` 1 005, `engine.rs` mit `submit_commit` Zeile 126, `lock_order.rs`, `ops/`), `txn/` (`buffer.rs`, `pins`, `mod.rs`), `vis_table.rs`, `record.rs`, `segments.rs`, `time_index.rs`, `erasure/`

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| `MFW5` + 3-Wege-Tail | ✔ | ✔ | ✔ | – | `wal/mfw5.rs`, Golden-Fixtures `wal_mfw5_{plain,aead}.wal` |
| Aktor: `CommitSeq` + `ChunkSlot` + FCW atomar | ✔ | ✔ | ◐ | – | `lsm/actor.rs`; Engine nutzt es nicht (`W-48`) |
| `CatalogState` für Zulassung = Replay | ✔ | ✔ | ✔ | – | `s2_live_state_equals_replay_state` |
| Schlüssel mit Generation | ✔ | ✔ | ✔ | – | `st10_record_key_separates_generations` |
| Sichten über `CommitApplier` nach Neustart | ✔ | ✔ | ✔ | – | `ST-02` / `ST-13` (Store-Seite: `open_with_applier`, `freeze_at`, `vectors_survive_close_reopen`, `two_collections_keep_both_hnsw`; Engine-Gegenstück offen) |
| Löschkern G1/G3, Reserve, Scanner mit Positivkontrolle | ✔ | ✔ | ✔ | ✗ | `erasure/`; `T-SCAN-1` & `blind_store_scanner_never_mints_witness` grün, `D-99`-Filter im Flush aktiv |
| Verschmolzener Flush | ✔ | ✔ | ✔ | ✗ | `V4`: `FlushBarrier`, `restart_without_rebuild`, `t_13_restart_equivalence_after_abrupt_drop` grün |
| Lesepfad-Gates `D-42` | ✔ | ◐ | ◐ | ◐ | `range_scan` 3,83× `redb`, `lsm_open_close` 50,5 ms |

**Bekannte Defekte und Abweichungen:**

- `ST-02`: `vis_table`, `.vseg`, `.tseg`, HNSW werden geschrieben, aber nach `close()` nicht gelesen.
- `ST-13`: Segmentliste je Flush ersetzt; Korrektur `ea7ed298f` ohne Rot-Test mit zwei Collections.
- `BX-03`: `wal_truncate_ordering::proof_concurrent_flush_and_truncate_no_panic` zeitweise rot.
- `ST-23`: Observer-Testdateien (`tests/core/wal_observer*.rs`), veraltete Modul-Doku (`W-70`).
- `capabilities.fragment.toml` als zweite Kantenquelle (`W-133`).

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | `crypto`, `ports`, `sys`, `types` | `crypto`, `ports`, `sys`, `types` | `sync` als `src/sync.rs` verschmolzen (`D-128`) |
| Nutzer | `engine`, `bench` | unverändert | – |

**Externe Abhängigkeiten:** `crc32fast`, `blake3`, `xxhash-rust`, `parking_lot`, `tokio` (nur Ring 1+), `roaring`.

## 5. Zielarchitektur

```
contextra-store/src/
  wal/          mfw5.rs (Frame, AEAD über crypto), tail.rs (Torn/Ambiguous/Corrupt), writer.rs
  lsm/          actor.rs (WAL-Writer-Aktor), catalog_state.rs (CatalogTxn::apply), recovery.rs,
                engine.rs (submit_commit, open, close), lock_order.rs, ops/{flush,compaction,read}.rs
  txn/          pins.rs (SnapshotRegistry, max_pin_age), buffer.rs (nur für Store-interne Nutzung)
  vis_table.rs, record.rs, segments.rs, time_index.rs
  erasure/      Kern, Quarantäne, Reserve, Scanner (D-102), ledger
  sync.rs       aus contextra-sync (V3R)
```
Commit-Ablauf (SPEC §6.9): `submit_commit(CommitRequest)` → Zulassung im Aktor (`CatalogTxn::apply` mit Undo) → `MFW5`-Frame anhängen, `fsync` je Batch → `CommitOutcome` → Applier-Task ruft `CommitApplier::apply_batch` → Veröffentlichung von `visible_seq`.

Zustände des Handles: `Running → ReadOnlyDegraded` (ENOSPC, Rückkehr bei freiem Platz) · `Running → Poisoned` (EIO bei `fsync`, Apply-Invariante) · `Poisoned` ist endgültig bis Neustart.

Locks nach R-5 (`D-112`). Rückstau: `write_deadline` 2 s ⇒ `Overloaded` (`D-55`); Apply-Reservierung vor dem Anhängen (`D-90`).

## 6. Datenformate und Persistenz

`store_format` 6 (`D-111`): `MFW5`, `ACT6`, Schlüssel `t:{t}:c:{c}:g:{gen}:r:{slot_be32}`, `t:{t}:c:{c}:dm:{doc_key}`, `t:{t}:c:{c}:gen` = `gen_le64 ‖ next_slot_le32`, SST V5. Altbestände ⇒ `UnsupportedStoreVersion`, Verzeichnis bitgleich (`D-92`). Golden-Fixtures je Bestandteil in `V0`.

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| EIO bei WAL-`fsync` | alle Commits des Batches `DurabilityOutcomeUnknown`, Handle `Poisoned`, kein Retry (R-10) | `T-OUT-1`…`4` |
| ENOSPC bei Flush/Compaction/WAL | Job-Abbruch mit Aufräumen, `ReadOnlyDegraded`; `erase` nutzt Reserve (`D-98`) | ENOSPC-Test §10.3 |
| Abbruch (`async`-Aufrufer fällt weg) | Commit läuft im Aktor weiter; Ergebnis bleibt gültig; kein halber Zustand | Cancel-Test Schritt 2 |
| Poison | `parking_lot`; logische Vergiftung über Handle-Zustand | `T-APPLY-1` |
| CRC-Fehler mitten im Log | fail-stop `WalCorruption { segment, offset }` | Fixtures |
| `D-93` | keine `let _ =` auf `Result` in Schreibpfaden | `tests/arch` |

## 8. Invarianten und Garantiegrenzen

1. **I-STO-1** Ein Commit = genau ein `MFW5`-Frame mit genau einer `CommitSeq`.
2. **I-STO-2** Live-Katalog == Replay-Katalog nach jedem Frame (`s2_live_state_equals_replay_state`).
3. **I-STO-3** Lesepfad sieht nie `NEVER = u64::MAX` (`D-94`).
4. **I-STO-4** Nach `Ok(Committed)` im Modus `Synced` übersteht der Commit jeden Absturz außer `Ambiguous`-Tail (SPEC §1 P3).
5. **I-STO-5** Erasure-Gate gilt für jede Zulassung (`D-105`).
6. **I-STO-6** Lock-Ränge steigen innerhalb eines Threads streng (R-5).

**Garantiegrenze:** SPEC §1 P3 (`Ambiguous`-Tail) und §5.5 (Löschung).

## 9. Öffentliche API

`Store::open(OpenOptions) -> Result<(Store, OpenReport)>`, `submit_commit`, `pin_current`, `multi_get_at`, `erase`, `compact`, `close`, Applier-Registrierung. Ziel ≤ 250 `pub fn` (HEAD 446); interne Typen `pub(crate)`.

## 10. Umsetzungsschritte

Ein Schritt = ein PR. Der Test des Schritts wird zuerst geschrieben und ist rot aus dem genannten Grund; danach die einfachste korrekte Umsetzung. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. „Rückbau“ = Anteil gelöschter Zeilen.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `V0` | Rot-Tests `T-1`, `T-3`, `T-7a`, `T-13`, `T-REUSE-1`, `T-OUT-1`, `T-APPLY-1`, `T-QUAR-1`, `T-RMW-1`, `T-SCAN-1`; Golden-Fixtures `store_format` 6; Zeugenprotokoll für Kill-Tests (`A7`) | jeder Test rot aus dem in SPEC §11 `V0` genannten Grund | Liste vollständig, Gründe im PR-Bericht | L | 0 % |
| 2 | `V3E` | Applier-Registrierung beim Öffnen (`Arc<dyn CommitApplier>`), Sichten nach Neustart über `freeze_at`/Wiederherstellung (`ST-02`); Rot-Test zwei Collections (`ST-13`) | `vectors_survive_close_reopen`, `two_collections_keep_both_hnsw` (rot) | beide grün, Engine-Gegenstück Schritt 2 | L | 10 % |
| 3 | `V3E` | Cancel-Test: Aufrufer bricht `submit_commit` ab | `cancelled_submit_has_defined_outcome` (rot: kein Test) | Ergebnis per `CommitSeq` abfragbar | S | 0 % |
| 4 | `V3R` | `sync` als Modul, Observer-Testreste löschen (`ST-23`), `capabilities.fragment.toml` entfernen, `lib.rs`-Doku (`W-70`) | `tests/arch` Entfernungsliste (rot) | Loom grün, Testbinaries weniger | M | 80 % |
| 5 | `V3R` | `BX-03`: Truncate-Nebenläufigkeit über den Aktor serialisieren | `proof_concurrent_flush_and_truncate_no_panic` 50× ohne Timeout (rot: 4/6 rot) | 50/50 grün | M | 10 % |
| 6 | `V1` | `SnapshotRegistry::pin_current` mit `max_pin_age` (`D-103`) + Loom L1 | `pin_expires_after_60s` mit `MockClock` (rot) | grün, Loom L1 | M | 0 % |
| 7 | `F1.2` | Scanner mit Positivkontrolle und Messart (`D-102`), gebündelte Löschkosten (`D-99`) | `T-SCAN-1` (rot aus `V0`) | grün; Zählertest `D-99` | L | 10 % |
| 8 | `F1.4` | ENOSPC-Pfad mit Reserve (`D-98`), API für `wal inspect\|repair` | ENOSPC-Crash-Test (rot) | Crash-Matrix §10.3 | L | 0 % |
| 9 | `F4.2` | Datei-Lease für Sicherungen (`W-90`) | `lease_blocks_erase_as_pending` (rot) | Gegenstück `checkpoint` Schritt 3 | M | 0 % |
| 10 | `V4` | Verschmolzener Flush (`FlushBarrier`), Segmente, Start ohne Neuaufbau | `restart_without_rebuild` (rot) | B-7, T-13, T-14 | L | 20 % |
| 11 | `F3.2` | Lesepfad `D-42`, Recovery-Bench mit Kill (`PA-39`) | Benches unter Gate (rot) | §10.2 Store-Zeilen | L | 0 % |

## 11. Teststrategie

- Crash-Matrix aus `contextra-testkit` (jede Zeile ein Test).
- Loom L1–L3 (`--cfg contextra_loom`).
- Property-Test Live = Replay.
- Fuzz auf `MFW5`-Dekoder und SST-Leser.
- Nebenläufigkeitstests mehrfach (≥ 50 Läufe) vor jedem Merge.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| `fsync` je Commit-Batch | `strace -c` Linux R1 | ≤ 1 | rot bis `V3E` |
| Streaming-Replay 1 GiB | RSS | < 64 MiB | offen |
| `lsm_open_close` | Bench R1 | ≤ 5 ms | 50,5 ms |
| `range_scan` vs `redb` | Bench R1 | ≤ 1,2× | 3,83× |
| Loom | L1–L3 | grün | L1/L2/L3 ✔ |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| Applier-Fehler nach dem Anhängen | Store vergiftet | Apply-Reservierung (`D-90`); Rot-Test `T-APPLY-1` |
| Formatfehler nach Pilotstart | Pilot muss neu einlesen | `D-92`: Quelldokumente aufbewahren |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-engine` | `V3E`: Applier-Registrierung und Sichten nach Neustart (store Schritt 2) | `crates/contextra-engine/PLAN.md` §14 |
| `contextra-ports` | ruft `apply_batch`/`freeze_at` (store Schritt 2) | `crates/contextra-ports/PLAN.md` §14 |
| `contextra-sync` | übernimmt `sync.rs` (store Schritt 4) | `crates/contextra-sync/PLAN.md` §14 |
| `contextra-sys` | Dauerhaftigkeit nur über `sys` | `crates/contextra-sys/PLAN.md` §14 |
| `contextra-crypto` | `MFW5`-AEAD, `ledger_mac`, `keys.hdr` | `crates/contextra-crypto/PLAN.md` §14 |
| `contextra-testkit` | Crash-Matrix und Scanner-Fixtures (store Schritt 1, 7) | `crates/contextra-testkit/PLAN.md` §14 |
| `contextra-checkpoint` | Datei-Lease (store Schritt 9) | `crates/contextra-checkpoint/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-136 |
| 09.12.2026 | `3a055b970` | Gegenstück crypto Schritt 1: `WalHmac` entfernt; Store hatte keine Code-Nutzer (nur Kommentare) | D-136 |
| 09.12.2026 | `3a055b970` | Gegenstück crypto Schritt 2: `LsmConfig::encryption_passphrase` noch `String`; auf `SecretString` umstellen, dann `try_new*(&str)` löschen | D-136 |
| 09.12.2026 | `3a055b970` | Gegenstück crypto Schritt 4: `KeyManager::create/unlock/change_passphrase` stehen bereit; Store ersetzt `KDF`/`SALT`-Dateien durch `keys.hdr` und legt das Verzeichnis dauerhaft vorab an (`F1.6`) | D-63 |
| 09.12.2026 | `plan/crypto-s6` | `RealFs::write_atomic_private` (Unix `0600` per `OpenOptionsExt`, sonst `sys::set_restrictive_file_acl` vor dem Schreiben); Test `vfs_write_private` | D-123 |
| 09.12.2026 | `plan/store-s1` | Schritt 1 (`V0`): Rot-Tests `T-13` und `T-SCAN-1` in `v0_red_store.rs` ergänzt (übrige `V0`-Tests und `A7`-Zeugenprotokoll am HEAD verifiziert), `MFW5`-Golden-Fixtures (`store_format` 6, Klartext + AEAD) + `CHECKSUMS.blake3` | D-111, D-102, A7 |
| 09.12.2026 | `plan/store-s2` | Schritt 2 (`V3E`): `vectors_survive_close_reopen` (`ST-02`) und `two_collections_keep_both_hnsw` (`ST-13`) über `open_with_applier`/`freeze_at`/`latest_fused_artifacts` grün; Engine-Gegenstück Schritt 2 offen | D-136, ST-02, ST-13 |
| 09.12.2026 | `plan/store-s3` | Schritt 3 (`V3E`): Cancel-Test `cancelled_submit_has_defined_outcome` ergänzt und 50/50 grün | D-89, D-136 |
| 09.12.2026 | `plan/store-s4` | Schritt 4 (`V3R`): `contextra-sync` als `src/sync.rs` verschmolzen (`capabilities.toml`/`Cargo.toml` aktualisiert), 6 Observer-Testreste gelöscht (`ST-23`), `capabilities.fragment.toml` entfernt (`W-133`), `src/lib.rs`-Doku aktualisiert (`W-70`) | D-82, D-128, ST-23, W-70, W-133 |
| 09.12.2026 | `plan/store-s5` | Schritt 5 (`V3R`, `BX-03`): `wal_truncate_ordering::proof_concurrent_flush_and_truncate_no_panic` auf MFW5-Aktor-Serialisierung (`submit_commit` + `force_flush`) umgestellt, in `tests/core/main.rs` eingebunden und 50/50 grün | BX-03, D-80 |
| 09.12.2026 | `plan/store-s6` | Schritt 6 (`V1`): `SnapshotRegistry::pin_current` mit `max_pin_age` (60 s) durch `pin_expires_after_60s` und Loom L1 (`loom_txn`) grün belegt | D-103, D-79 |
| 09.12.2026 | `plan/store-s7` | Schritt 7 (`F1.2`): `T-SCAN-1` (`t_scan_1_blind_scanner_must_not_mint_valid_witness` + `blind_store_scanner_never_mints_witness`) grün; `D-99`-Filter beim Flush verifiziert | D-102, D-99 |
| 09.12.2026 | `plan/store-s8` | Schritt 8 (`F1.4`): `inspect_wal_dir` und `repair_wal_dir` in `wal/mfw5.rs` ergänzt (`f14_wal_inspect_and_repair_handles_torn_tail` grün); ENOSPC/`ReadOnlyDegraded` & Reserve (`D-98`) verifiziert | D-98, F1.4 |
| 09.12.2026 | `plan/store-s9` | Schritt 9 (`F4.2`, `W-90`): `FileLeaseRegistry`/`FileLeaseGuard` in `src/file_lease.rs` implementiert (`lease_blocks_erase_as_pending` grün); Gegenstück `checkpoint` Schritt 3 offen | W-90, D-137 |
| 09.12.2026 | `plan/store-s10` | Schritt 10 (`V4`): `restart_without_rebuild` und `t_13_restart_equivalence_after_abrupt_drop` (`T-13`) über `FlushBarrier` und `FusedFlushArtifacts` grün | D-69, D-80 |
| 09.12.2026 | `plan/store-s11` | Schritt 11 (`F3.2`): Zero-Panic-Clippy-Gate (`-F`, `-D warnings`) auf `contextra-store` grün; R1-Hardware-Messlauf (`D-42`/`PA-39` auf ext4) bleibt für Referenzgerät R1 offen | D-42, PA-39 |
