<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-store`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `crates/contextra-store` (Ring 1, Klasse B, `store_format` 7) |
| Basis | `main` @ `efd67bef8` (10.12.2026; Baseline Q0), SPEC MSA v5.0, Register Rev. 13 (`D-01`…`D-148`) |
| Rang | `PLAN.md` (Rang 4, `D-106`). Widerspruch zu SPEC/Register ⇒ SPEC/Register gelten |
| Methode | Statische Code-Analyse (`grep`, Lesen der Fundstellen) gegen SPEC §5, §6, §9, §11 und `PLAN.md`. **`cargo` ist in der Analyseumgebung nicht installiert: nichts wurde kompiliert oder ausgeführt.** Jede Befundzeile nennt die Prüfbefehle (Anhang A); sie sind vor Beginn der Arbeit zu wiederholen (`CLAUDE.md` „Verstehen“) |
| Statuswerte | ✔ Code = am HEAD gelesen · PLAN = Aussage aus `PLAN.md`/SPEC, nicht reproduziert · Hypothese = ungeprüft |

---

### 1.1 Ergebnis der Analyse (09.12.2026)

`PLAN.md` meldet alle elf Schritte als erledigt. Der Kern (MFW5, Aktor, `CatalogState`, Pins, Löschkern-Journal) ist am Code belegt. **Der verschmolzene Flush (`V4`) ist es nicht:** Der Store schreibt Vektor-, Text-, Sichtbarkeits- und HNSW-Dateien, liest sie aber nirgends, löscht sie nie und schließt sie aus der Löschkette aus. Daraus folgen drei Verstöße gegen normative Zusagen (§6.9 Start, §5.3 G3, §5.5 Nr. 3) und eine unbegrenzte Plattenbelegung.

Fünf Pakete tragen den Hauptnutzen (kritischer Pfad):

1. **WPS-01…WPS-06**: Segment-Lebenszyklus (Format → Lesen → Delta-Schreiben → GC → Löschschichten).
2. **WPS-09**: Schlüsselhülle `keys.hdr` anschließen (`F1.6`, Store-Anteil) und Verschlüsselungsumfang der abgeleiteten Dateien entscheiden.
3. **WPS-07/08**: WAL-Hot-Path (Handle je Batch) und Replay-Budget (`warn!` statt Fehler).
4. **WPS-10**: Generationswechsel (`compact` Phase B) persistent und crashfest.
5. **WPS-12/13**: Altpfad-Rückbau und API-Fläche (371 + 86 öffentliche Funktionen, Ziel ≤ 250).

Sechs Punkte brauchen vor Beginn eine Rückfrage (§9): Formatwechsel `store_format` 7, Verschlüsselungsumfang, SPEC-Lücke §5.4, neue Fehlervariante, Port-Erweiterungen, `capabilities.toml`.

## 2. Zweck und Abgrenzung

`contextra-store` (Ring 1) ist der einzige dauerhafte Schreibpfad: `MFW5`-WAL mit Aktor und Gruppen-Commit, LSM (MemTable, SST, Compaction), Manifest, Segmentcontainer `CSG2` für die abgeleiteten Sichten, Snapshot-Pins und der Löschkern (Journal, Gate, Purge, Scanner). Nicht hier: Semantik der Sichten (BM25, HNSW, Ranking; gehört `text`/`vector`/`engine`), Checkpoints (`checkpoint`), Schlüsselhülle (`crypto`), Plattform-I/O (`sys`). `sync` wird nach Rev. 13 in den Store verschmolzen (`V3R`).

## 3. Ist-Stand

Status je Arbeitspaket (Stand Q0, Baseline 10.12.2026 am HEAD; Details im Änderungsprotokoll §15):

| WPS | Stand |
| --- | --- |
| 00 | Drift behoben (Q0); `HmacChainDiverged` bleibt `deprecated` (R-6) |
| 01 | erledigt |
| 02 | Writer, Proptest, Fuzz fertig; offen: Golden-Fixtures, vec-Layout SQ8/f32, Nonce `Präfix‖Block` (Q3) |
| 03 | Restore über `restore(&FrozenViews)`; offen: Arch-Zähler Open-Pfad, RSS, `T-13` mit Sichten, `hnsw_snapshot` (Q4); Restore-Lücke nach Purge behoben (Q2, `SB-29`) |
| 04 | erledigt, Merge inline statt Hintergrundjob; offen: `E-ST1` (Q8) |
| 05 | erledigt; offen: `T-GC-2`, Quarantäne/WAL in der Inventur (Q5); D-99-Folge geprüft (Q2, `T-SEG-5`) |
| 06 | Store-Anteil erledigt; ausgelagert `SB-20`, `SB-21` |
| 07 | erledigt; offen: `E-ST2`, `strace`-Gate (Q6) |
| 08 | erledigt; `SB-19` (Q9) |
| 09 | A und B erledigt; `SB-22` (Q10), Argon2id-Messung |
| 10 | Store-Anteil erledigt (`D-149`); `SB-24` (Q11) |
| 11 | nicht begonnen |
| 12 | blockiert: Engine-Tests rufen `begin_transaction` |
| 13 | nicht begonnen |
| 14 | nicht begonnen |

### 3.1 Befunde (Soll-Ist-Abgleich)

Schwere nach `docs/fehlerinventar.md`: **P0** blockiert eine Kernzusage · **P1** Korrektheit/fehlender Beleg · **P2** Qualität · **P3** Nebenbefund. Neue Kennungen `SB-xx` (Store-Befund) sind mit dem Fehlerinventar abzugleichen (`CLAUDE.md`: Befunde dort anhängen).

| ID | Sev | Befund | Fundstelle (HEAD) | Soll | Status |
| --- | --- | --- | --- | --- | --- |
| **SB-01** | P0 | Kein Produktionscode liest `.vseg`/`.tseg`/`vis_table`/HNSW-Dateien. `decode_vector_segment`/`decode_text_segment` haben keinen Aufrufer außerhalb `segments.rs`; `latest_fused_artifacts()` wird nur in Tests gerufen. WAL-Segmente unter `min_replay_seg_id` werden beim Flush gelöscht ⇒ Sichten für Daten ≤ `S` sind nach Neustart nicht rekonstruierbar. | `segments.rs:199,369`; `lsm/engine.rs:117`; `lsm/ops/compaction.rs:185,205,420ff` | §6.9 „Start“: Manifest → `mmap` → Replay `> S` | ✔ Code |
| **SB-02** | P1 | Beleg-Lücke zu `ST-02`: `vectors_survive_close_reopen` prüft nur, dass `.vseg` im Manifest steht und nichtleer ist, plus WAL-Tail-Replay. Dass Vektoren ≤ `S` im Applier nach Reopen ankommen, wird nicht assertiert (`applier_after_close` wird nie gelesen). `restart_without_rebuild` prüft nur `actor_state_file`, `time_index_file` und `ChunkSlot(2)`. | `tests/core/st_befunde.rs:1086-1160`; `tests/core/v0_red_store.rs:115-175` | `T-13` über alle Sichten | ✔ Code |
| **SB-03** | P0 | Segmentdateien werden nie gelöscht: `SINGLETON_ARTIFACT_PREFIXES` = `time_index-`, `actor_state-`, `vis_table-` (nur `*.bin`). `vec-*.vseg`, `txt-*.tseg`, `hnsw-*.bin` wachsen je Flush. Jeder Flush schreibt die **ganze** Collection (`FrozenCollectionView` hält alle Vektoren/Postings) ⇒ Plattenbedarf O(N × Flushes). Gelöschte Inhalte bleiben in Alt-Segmenten. | `lsm/ops/compaction.rs:140-240,388-440`; `ports/src/commit_applier.rs:246-265` | §5.5 Nr. 3 (`purged` = aus **allen** aktiven Dateien entfernt) | ✔ Code |
| **SB-04** | P1 | Löschkette kennt Segmente nicht: `WitnessLayer::{VectorSegments, TextSegments, Checkpoints, Quarantine}` sind nur im Journal-Codec kodiert; kein Scanner und kein G3-Neuschreiben im Store referenziert sie (nur `WalAllSegments` in `purge_lsm.rs`). `Sealed` für Segmentschichten ist heute nicht erreichbar oder nicht belegbar. | `erasure/journal.rs:41-112`; `erasure/purge_lsm.rs:884,988` | §5.3 G3 (1)(2), `D-98`, `D-102` | ✔ Code |
| **SB-05** | P1 | `D-99` für Segmente nicht umgesetzt: `let gated_slots = BTreeSet::new()` ist hart leer; der Flush schreibt Nutzbytes G1-gesperrter Slots. | `lsm/ops/compaction.rs:181` | §6.9 „Eine Persistenzeinheit“ | ✔ Code |
| **SB-06** | P1 | Schlüsselhülle nicht angeschlossen: `LsmConfig::encryption_passphrase: Option<String>` (`Clone`+`Deserialize`), Dateien `SALT`+`KDF` statt `keys.hdr`. `contextra-crypto` bietet `KeyManager::create/unlock/change_passphrase` (`keys_file.rs:177-211`) und `SecretString` (ohne `Clone`/`Serialize`). | `lsm/config.rs:32`; `lsm/recovery.rs:63-110,219-290` | §6.8 `D-63`, `F1.6`, R-2 | ✔ Code |
| **SB-07** | P1 | Abgeleitete Dateien (`.tseg` mit Lexikon, `.vseg`, `vis_table`, `actor_state`, `time_index`, HNSW) werden ohne `KeyManager` per `write_atomic` geschrieben. In einem verschlüsselten Store liegt Text (Terme) im Klartext. Nur WAL und SST sind AEAD. | `lsm/ops/compaction.rs:153-240`; `segments.rs` (kein `KeyManager`) | §6.8 „Verschlüsselung at rest“ (Umfang nicht ausgesprochen) | ✔ Code; **Produktentscheidung offen** |
| **SB-08** | P1 | Replay-Budget: Überschreitung wird nur mit `warn!` gemeldet (`R11-02`-Rest). Bei aktivem Erasure-Gate wird je Op ein `DurableBatch` geklont. | `lsm/recovery.rs:780-790, 670-700` | `CLAUDE.md` Anti-Pattern „nur `warn!`“; `D-90`, `D-55` | ✔ Code |
| **SB-09** | P2 | Der Aktor öffnet das WAL-Segment in **jedem** Gruppen-Commit neu (`vfs.open` im `spawn_blocking`) und kopiert Header+Frames in ein neues `Vec`. Gate „`fsync` je Batch ≤ 1“ steht laut PLAN auf „rot bis `V3E`“, der Status ist unbelegt. | `lsm/actor.rs:1100-1235` | §6.3 Aktor, PLAN §12 | ✔ Code; Messung PLAN |
| **SB-10** | P2 | `inspect_wal_dir` liest ganze Segmente (`vfs().read`, bis 64 MiB je Segment) statt zu streamen. | `wal/mfw5.rs:1329` | §6.3 „Einziger Replay-Pfad mit 1-MiB-Puffer“ | ✔ Code |
| **SB-11** | P1 | Altpfad lebt: `StorageEngine` (Port) trägt `put/delete/commit/rollback(TxId)`, `*_tracked`, `supports_ssi_tracking`; `txn/buffer.rs` (1 459 Zeilen) führt `ReadSet`. Die Engine ruft `begin_transaction` an ≥ 10 Stellen und `TxBuffer` in `orphan_workers`. Der Store-Adapter `commit_internal` übersetzt bereits in `CommitRequest::SubmitBatch` (Aktorpfad, keine Parallelwahrheit). | `lsm/ops/write.rs:173-274`; `txn/buffer.rs`; `ports/src/storage.rs:113-181`; `engine/src/collection/*` | `D-83`, `D-118`: Rückbau | ✔ Code |
| **SB-12** | P2 | Öffentliche Fläche: 371 `pub fn` + 86 `pub async fn`, 41 `pub mod`; PLAN-Ziel ≤ 250. | `src/**` | PLAN §9 | ✔ Code (Zählung §A) |
| **SB-13** | P2 | `compact()` Phase B: Aktor-Zulassung für `CompactCutover` existiert (`actor.rs:593-610`, Test `ST-09`). Persistenz des Generationswechsels (Segmente `g+1`, Manifest `applied_seq = S_cut`, GC der Generation `g`) und das Crash-Verhalten zwischen Phase A und B sind weder im Code noch in SPEC §5.4 festgelegt. | `lsm/actor.rs:593,855,865`; `docs/spec/03-dokument-store.md` §5.4 | §5.4, `D-86` | ✔ erledigt im Store (WPS-10, `D-149`); Rest `SB-24` |
| **SB-14** | P2 | Leistungsgates offen (Angaben aus PLAN, nicht reproduziert): `lsm_open_close` 50,5 ms (Soll ≤ 5), `range_scan` 3,83× `redb` (≤ 1,2), `MemTable Concurrent Puts` 2,89 ms (≤ 1,8, `D-41`); `AU-F14`: Recovery-Bench misst kein Replay; `C1`: `collect_sorted` hält 16 Shard-Guards. | PLAN §3/§12; `memtable.rs:509-565` | `D-42`, `D-41`, §10.2 | PLAN |
| **SB-15** | P3 | Test-Binaries: 9 `[[test]]` (+ Unit-Tests der Lib) gegen R-9 „≤ 8 je Crate“. Zählweise von `tests/arch` ist zu prüfen. | `Cargo.toml` | R-9 | Hypothese |
| **SB-16** | P3 | Reste: `PoisonCauseKind::HmacChainDiverged` (WAL-HMAC entfernt, `D-92`); `let _ = key_manager;` in `wal/mfw5.rs:739`; `capabilities.toml` führt `'wal-v3-hmac'` für den Store. | `lsm/actor.rs:447`; `wal/mfw5.rs:739`; `capabilities.toml:198` | `D-92` | ✔ Code |
| **SB-17** | P3 | Dokumentationsdrift: PLAN §9 nennt `Store::open(OpenOptions) -> (Store, OpenReport)`; Code: `LsmStorage::open(LsmConfig)` + `open_report()`. PLAN §4 nennt `xxhash-rust`, `roaring`; `Cargo.toml` führt `twox-hash`, kein `roaring`. SPEC §6.4 nennt „SSTable V5 offen“; `SSTABLE_FORMAT_CURRENT` schreibt V5 (`sstable/builder.rs:365`). PLAN §3-Zählung (277 Dateien, 446 `pub fn`) weicht von der Messung ab (85 Dateien in `src/`, 457 `pub (async) fn`). | siehe Spalte | Konsistenz (R-/Gate `docs_consistency.py`) | ✔ Code |
| **SB-18** | P1 | 43 Testdateien sind in keinem `main.rs` eingebunden und werden nie kompiliert (`tests/fault/*` 19, `tests/core/*` 24), u. a. `wal_lifecycle_crash_point_matrix`, `group_commit_test`, `wal_poison_causes`; viele zielen auf entfernte APIs (WAL-HMAC). WPS-07 setzt sie als „unverändert grün“ voraus. | `tests/fault/main.rs`, `tests/core/main.rs` | Jeder Test läuft oder ist gelöscht (Anti-Pattern „Tests ignorieren“) | ✔ Code (2026-12-10) |

**Bestätigt, keine Arbeit nötig:** Lock-Ränge `lock_order.rs` = SPEC R-5; `MFW5` + 3-Wege-Tail + `Mfw5SegmentReader` (1-MiB-Chunks); `SnapshotRegistry` mit `max_pin_age`; `CompactCutover`-Zulassung; Gate-Filter-Aufrufe im Löschpfad; `test-hooks`-Funktionen hinter `cfg(any(test, feature))`; `forbid(unsafe_code)`; mmap-Muster `SealedFile::new_verified → map_readonly → Bytes::from_owner(MapOwner(Arc<SealedMap>))` (`sstable/reader.rs:246-269`), das WPS-03 wiederverwendet.

## 4. Abhängigkeiten

Normal: `contextra-types`, `contextra-ports`, `contextra-sys`, `contextra-crypto` (erlaubte Kanten nach `capabilities.toml`); extern u. a. `bytes`, `blake3`, `crc32fast`, `parking_lot`, `twox-hash`, `ahash`, `tokio`, `serde`, `thiserror`, `tracing`. Kein `roaring`, kein `xxhash-rust` (SB-17).

## 5. Zielarchitektur

#### 3.1 Dateiklassen (neue Invariante I-STO-7)

Jede Datei im Datenverzeichnis gehört nach `open()` und nach jedem Flush genau einer Klasse an:

| Klasse | Beispiele | Lebensdauer |
| --- | --- | --- |
| `Manifested` | `MANIFEST`, `sst-*.sst`, `*.csg`, `actor_state-*`, `time_index-*`, `hnsw-*` | solange das jüngste Manifest sie referenziert |
| `Wal` | `wal_<id>.wal` mit `id ≥ min_replay_seg_id` | bis Checkpoint |
| `Pending` | ersetzte Datei mit lebendem Halter (`Weak<SealedMap>`) | bis Drop + `unlink` + `sync_dir` (§9.3) |
| `Quarantine` | `quarantine/`, `wal.quarantine/` | `D-91` |
| `Temp` | `.{ziel}.{pid}.{n}.tmp` | beim Öffnen gelöscht (R-4) |
| `Lock` | Sperrdatei, `keys.hdr`, `install.key`, `RESERVE` | dauerhaft |

Alles andere wird beim Öffnen (a) bei **abgeleiteten** Dateien (`*.csg`, `hnsw-*`, `vis`, `actor_state`, `time_index`) gelöscht und gezählt (`OpenReport.orphan_derived_deleted`), da aus WAL/SST reproduzierbar; (b) bei SST nach `D-91` in `quarantine/` verschoben. Test: Verzeichnis-Inventur nach jeder Crash-Matrix-Zeile.

#### 3.3 Segmentkette und Merge

Ein Flush bis `S` schreibt je Collection **ein** Delta-Segment je Art für `[prev_next_slot, next_slot)` plus ein `vis`-Delta. Das Manifest referenziert `SegmentRef { kind, tenant, col, gen, slot_lo, slot_hi, file, blake3_prefix, len }` statt Dateinamen-Strings. Eine **Segment-Compaction** (größenstufig, Faktor 4, Kettenlänge > 8 oder Segment < 1 MiB) verschmilzt Nachbarn zu einer Datei ≤ `max_rewrite_file_bytes` (64 MiB; `D-98`). Sie nutzt denselben Schreibpfad wie G3, damit „Merge = Neuschreiben ohne gesperrte Slots“ ein Code-Pfad ist.

#### 3.4 Open-Reihenfolge (ersetzt `lsm/recovery.rs` Replay-Einstieg)

1. Verzeichnissperre; Formatmarker (`UnsupportedStoreVersion`); `keys.hdr` (WPS-09).
2. Manifest lesen ⇒ `S = applied_seq`, `SegmentRef`-Liste.
3. Je Segment Header + Footer prüfen (O(1)); Blöcke erst beim ersten Zugriff (CRC). Fehler ⇒ `SegmentCorrupt { file, block }` oder Quarantäne mit Zähler, nie Auslassen.
4. `applier.restore(RestoredViews)` **vor** dem Replay.
5. WAL-Frames `> S`: `CatalogState` + `applier.apply_batch` + MemTable. **Frames `≤ S` dürfen nach `restore` nicht mehr durch den Applier laufen** (heute läuft alles ab `min_replay` durch, `recovery.rs:628-640`; sonst Doppelanwendung).
6. Datei-Inventur nach §3.1; Lesefreigabe.

## 6. Datenformate und Persistenz

#### 3.2 Segmentcontainer `CSG2` (Vorschlag, `store_format` 7)

Heute existieren nur Schreiber; es gibt keine Leser und keine Bestandsdaten, die ein Format binden. Ein Wechsel jetzt kostet nichts und vermeidet, dass `CVSG`/`CTSG` v1 (Vollkopie, nicht blockweise geprüft, nicht zero-copy lesbar) zum Vertrag wird.

```
Header (64 B): "CSG2" | kind:u8 (1=vec 2=txt 3=vis) | ver:u8 | flags:u8 (bit0 = AEAD) | rsv:u8
               tenant:u64le | col:u32le | gen:u64le | slot_lo:u32le | slot_hi:u32le   // [lo, hi)
               dim:u32le (vec, sonst 0) | count:u32le | blocks:u32le | block_size:u32le (64 KiB)
               hdr_crc:u32le | pad bis 64
Body:          Blöcke, 64-B-ausgerichtet, je Block crc32 im Blockindex (R-8)
Footer:        block_index[(offset:u64, len:u32, crc32:u32)] | blake3[32] über Header+Index
               | footer_len:u32 | "CSGE"
```

- **vec:** zwei Regionen. (1) SQ8-Region: Zeile = `codes[dim] | scale:f32 | min:f32`, dicht für alle Slots in `[lo,hi)`; (2) f32-Region (nur für Rescoring). Ein Scan berührt nur Region 1. Slots ohne Vektor (`has_vector = false`) belegen eine Nullzeile; die `has_vector`-Bitmap liegt im ersten Block. **Zero-copy ohne `unsafe`:** SQ8 ist `&[u8]`; für Rescoring dekodiert `chunks_exact(4).map(f32::from_le_bytes)` nur die Top-k-Kandidaten.
- **txt:** Lexikon in sortierten Termblöcken (4 KiB, Präfixkodierung), Postings als Delta-Varint `(slot_gap, tf)`, `doc_lengths` als `u32le`-Array über `[lo,hi)`. Der Store liefert Container und Blockleser; Semantik (BM25) gehört `text`.
- **vis:** nur Slots, deren `ins_seq`/`ret_seq` sich seit dem letzten Flush änderten, sortiert `(slot, ins, ret)`. Beide Werte ändern sich je Slot höchstens einmal (`NEVER` → Wert) ⇒ Gesamtvolumen beschränkt. Der Leser legt die Kette neuest→ältest übereinander.
- **hnsw:** eine Datei je `(tenant, col, gen)`, wird als Ganzes ersetzt (abgeleitet, `covered` im Header).
- **Verschlüsselt (Flag):** Blockweise AES-256-GCM-SIV, Nonce `file_prefix[8] ‖ block_idx[4]`, AAD `file_id ‖ block_idx`. Lesen entschlüsselt in einen Heap-Puffer (kein zero-copy). Nur wirksam, wenn die Entscheidung E-2 (§9) „verschlüsseln“ lautet.

Manifest (`store_format` 7, E-1), WAL `MFW5`, SST V5 (`SSTABLE_FORMAT_CURRENT`), Hülle `CSB1` für `actor_state`/`time_index` (WPS-09 B). Jede Formatänderung braucht eine Rückfrage.

## 7. Fehlerverhalten

- Beschädigte Segmente: `SegmentCorrupt { file, block }`, fail-closed, nie Auslassen (WPS-03).
- Replay über Budget: `ReplayBudgetExceeded { needed, limit }` statt `warn!` (E-4, WPS-08).
- Unbekanntes oder altes Format, verschlüsselter Bestand ohne `keys.hdr`: `UnsupportedStoreVersion`, Verzeichnis bitgleich (`D-92`).
- `fsync`-Fehler: kein zweiter `fsync`, Aktor `Poisoned`, Batch `DurabilityOutcomeUnknown` (R-10, `D-89`).
- Löschung: ENOSPC ⇒ `Pending { blocker: NoSpace }`, ausstehender Unlink/`sync_dir` ⇒ kein `Sealed`.

## 8. Invarianten und Garantiegrenzen

| ID | Aussage | Beleg (Test) |
| --- | --- | --- |
| I-STO-1…6 | unverändert (PLAN §8) | vorhanden |
| **I-STO-7** | Dateiklassen-Invariante §3.1 | `T-INV-1` Verzeichnis-Inventur nach jeder Crash-Zeile |
| **I-STO-8** | Restore-Äquivalenz: Sichten nach `open` aus Segmenten + Tail ≡ Sichten aus reinem WAL-Replay (bitgleich über `freeze_at`) | `T-SEG-1` (Property, ≥ 256 Fälle) |
| **I-STO-9** | Kein Segment enthält Nutzbytes eines zum Flush-Zeitpunkt G1-gesperrten Slots | `T-GATE-1` |
| **I-STO-10** | Nach GC: Σ Segmentbytes ≤ `live_bytes × 2`; bei konstantem Bestand wächst das Datenverzeichnis über N Flushes nicht | `T-GC-1` |
| **I-STO-11** | WAL-Pfad hält je Segment ≤ 1 offenes Handle; ≤ 1 `fsync` je Batch (+ 1 `sync_dir` je Segmentanlage) | `T-WAL-1` |
| **I-STO-12** | `open` schlägt bei Replay-Budgetverletzung deterministisch fehl oder flusht vorher; nie nur `warn!` | `T-APPLY-3` |

**Lücke:** I-STO-1…6 sind im Repo nicht definiert (der Verweis „PLAN §8“ zeigte auf eine frühere Fassung dieser Datei). Nicht rekonstruiert; gemeldet im Q0-Bericht.

## 9. Öffentliche API

Einstieg: `LsmStorage::open(LsmConfig)` bzw. `open_with_applier`, Bericht über `open_report()` (nicht `Store::open`, SB-17). Soll-Fassade und Verengung: WPS-13.

### 9.1 Port-Erweiterung `contextra-ports`

`ports` darf nur von `types` abhängen (`capabilities.toml`), daher keine `SealedMap` im Port, sondern `bytes::Bytes` (mmap-gestützt über `Bytes::from_owner`):

```rust
pub struct SegmentBytes { pub bytes: Bytes, pub slot_lo: u32, pub slot_hi: u32 }
pub struct RestoredCollection {
    pub tenant: TenantId, pub col: CatalogColId, pub gen: GenerationId, pub next_slot: u32,
    pub vector: Vec<SegmentBytes>, pub text: Vec<SegmentBytes>, pub vis: Vec<SegmentBytes>,
    pub hnsw: Option<(u32, SegmentBytes)>,
}
pub struct RestoredViews { pub applied_seq: CommitSeq, pub collections: Vec<RestoredCollection> }

pub trait CommitApplier: Send + Sync {
    fn apply_batch(&self, b: &DurableBatch) -> Result<(), ApplyInvariantViolation>;
    fn freeze_at(&self, seq: CommitSeq) -> Result<FrozenViews>;      // Wert: nur Delta, §WPS-04
    fn restore(&self, v: RestoredViews) -> Result<(), ApplyInvariantViolation>; // NEU, ohne Default
}
```

`restore` hat bewusst **keine** Default-Implementierung (Anti-Pattern „Stubs, die Erfolg vortäuschen“); `NoopCommitApplier` implementiert sie ausdrücklich als No-op mit Doku. `FrozenCollectionView` wird zu einem Delta: `slot_lo`, nur neue Vektoren/Postings/`doc_lengths`, `vis_changes`.

Ist (WPS-03): `restore(&FrozenViews)` statt `RestoredViews`/`SegmentBytes`, siehe §15.

## 10. Umsetzungsschritte

Konventionen wie PLAN §10: ein Schritt = ein PR; Test zuerst und rot aus dem genannten Grund; Größe S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. „WP“ = Zuordnung zu SPEC §11. Jeder Schritt schließt mit: `cargo fmt --check`, beide `clippy`-Läufe (`-D warnings`, Zero-Panic `-F`, `D-93`), betroffene Tests mit `--locked`, bei Nebenläufigkeit ≥ 50 Läufe + Loom, **rote Probe je neuem Gate (R-12)** im PR-Bericht, PLAN §3/§15 und §14 des Partners aktualisiert.

#### WPS-00 Baseline und Dokumentationsdrift (S) — WP `V0`/Doku

- **Ziel:** Ausgangsstand belegen, Drift SB-17 beseitigen, Befunde SB-01…17 ins Fehlerinventar übertragen.
- **Schritte:** Baseline laufen lassen (Anhang A, Gruppe 2) und rote Tests notieren; PLAN §3/§4/§9/§12 korrigieren (Zählweise, Deps, `LsmStorage`-Name, V5-Stand); `docs/fehlerinventar.md` um `SB-xx` ergänzen; `PoisonCauseKind::HmacChainDiverged` und `let _ = key_manager` (SB-16) entfernen bzw. als `deprecated` kennzeichnen (Enum-Varianten nur anhängen, R-6).
- **Test zuerst:** `tools/docs_consistency.py` rot, solange PLAN §9 `Store::open` nennt.
- **Fertig, wenn:** `docs_consistency.py` grün; Baseline-Bericht im PR.
- **Rückfrage nötig:** SPEC §6.4 und `capabilities.toml` (geschützt) nur über §9, Punkt R-4.

#### WPS-01 Rot-Tests Segment-Lebenszyklus (M) — WP `V0` → `V4`

- **Ziel:** SB-01…05 als rote Tests festnageln, bevor Code ändert.
- **Tests (jeder rot aus dem genannten Grund):**
  - `T-SEG-1 reopen_restores_views_from_segments` — nach `force_flush` und WAL-Kürzung dazwischen liefert `freeze_at` nach Reopen dieselben Sichten; rot, weil nichts liest Segmente (SB-01). Ersetzt die Beweislast von `vectors_survive_close_reopen` (Assertion auf `applier_after_close` ergänzen).
  - `T-GC-1 data_dir_bounded_after_n_flushes` — 20 Flushes mit konstantem Bestand: Anzahl/Bytes der `.vseg`/`.tseg`/`hnsw` ≤ 2 × Live; rot, weil nie gelöscht (SB-03).
  - `T-GATE-1 gated_slot_has_no_payload_in_segment` — G1-gesperrter Slot, Canary-Vektor im Segment-Rohbyte-Scan; rot wegen `gated_slots = ∅` (SB-05).
  - `T-ERASE-SEG-1 erase_document_purges_vector_and_text_segments` — rot, weil keine Schicht (SB-04).
  - `T-ENC-1 encrypted_store_segments_contain_no_plaintext_terms` — **bedingt** auf Entscheidung E-2; solange offen `#[ignore = "E-2"]` **nicht** zulässig (Anti-Pattern „Tests ignorieren“): stattdessen als Dokumentationstest, der die aktuelle Klartext-Realität als Garantiegrenze festschreibt und bei E-2 = „verschlüsseln“ umgedreht wird.
  - `T-INV-1 data_dir_inventory` — Dateiklassen §3.1 (zunächst rot für Orphans).
- **Fertig, wenn:** Liste vollständig, Rotgründe im PR-Bericht. Größe M. Abhängigkeit: WPS-00.

#### WPS-02 Segmentcontainer `CSG2` und Manifest-`SegmentRef` (L) — WP `V4`

- **Ziel:** §3.2/§3.3 als Format; Schreiber und reiner Dekoder samt Fuzz.
- **Änderungen:** `segments.rs` → `segments/{mod,container,vector,text,vis}.rs`; `manifest/entry.rs`: `FusedFlushArtifacts` führt `Vec<SegmentRef>`; `store_format` 6 → 7 (`manifest/entry.rs:621`); Golden-Fixtures `tests/fixtures/` je Art (Klartext + AEAD-Flag) mit `CHECKSUMS.blake3` (wie `wal_mfw5_*`); `tests/core/format_golden_compat.rs` erweitern; Fuzz-Target `fuzz_csg2_decode`.
- **Test zuerst:** Golden-Roundtrip rot (Format existiert nicht); `UnsupportedStoreVersion` bei `store_format` 6 mit vorhandenen `.vseg` (Verzeichnis bitgleich nach Ablehnung, `D-92`).
- **Fertig, wenn:** Encode→Decode ist identisch für ≥ 256 zufällige Segmente (proptest), jeder Blockfehler (Bitflip je Block) ergibt `SegmentCorrupt { file, block }`, Fuzz ≥ 10 Min. ohne Panic.
- **Risiko:** Format ist Vertrag ab 1.0 (`D-111`). Rückfall: vor Merge Format von zweiter Person reviewen lassen; `ver:u8` im Header.
- **Rückfrage nötig:** E-1 (§9). Abhängigkeit: WPS-01.

#### WPS-03 Segmentleser, `restore`-Port, Open ohne Neuaufbau (L) — WP `V4`/`V3E`

- **Ziel:** SB-01/02 schließen; §3.4 und §3.5.
- **Änderungen:** `ports`: `SegmentBytes`, `RestoredViews`, `CommitApplier::restore` (ohne Default, Noop explizit); Store: `segments::reader` mit `SegmentSet::open(vfs, &[SegmentRef])` nach dem Muster `BlockSource::open` (`SealedFile` → `Bytes::from_owner`), `Weak<SealedMap>`-Register für `Pending`-Logik (§9.3); `lsm/recovery.rs`: Reihenfolge §3.4, Applier nur für Frames `> S`; `OpenReport` um `segments_loaded`, `segments_quarantined`.
- **Test zuerst:** `T-SEG-1` (aus WPS-01) wird grün; `T-13` (`t_13_restart_equivalence_after_abrupt_drop`) um Sichten erweitern; `T-SEG-2 no_double_apply_after_restore` (Zähler im Applier: jede `CommitSeq ≤ S` genau 0×, `> S` genau 1×); `T-SEG-3 corrupt_segment_is_typed_error_or_counted_quarantine`.
- **Fertig, wenn:** Kaltstart ohne `scan_prefix` über Collection-Inhalte (Arch-Zähler: 0 Aufrufe im Open-Pfad), RSS-Delta nach Open ≤ Manifest + Header (kein Vollladen), Loom unverändert grün.
- **Cross-Crate:** `contextra-ports` PLAN §14 (Port), `contextra-engine` PLAN §14 (Applier-`restore`, Engine-Schritt 2 ist das Gegenstück zu `ST-02`/`ST-13`), `contextra-vector`/`-text` (Sichten über `SegmentBytes`). Ohne Engine-Gegenstück bleibt `T-SEG-1` mit Mock-Applier grün; der Produkt-Beweis ist `E2E-1` (SPEC §11 `V3E`).
- **Rückfrage nötig:** E-5. Abhängigkeit: WPS-02.

#### WPS-04 Delta-Freeze, Flush-Pipeline und Segmentkette (L) — WP `V4`

- **Ziel:** SB-03 (Wachstum) und Flush-Kosten: Flush-I/O und -RAM proportional zum Delta, nicht zum Bestand.
- **Änderungen:** `FrozenCollectionView` → Delta (§3.5); `write_fused_artifacts` schreibt je Collection ein Delta-Segment je Art + `vis`-Delta; ein einziger Manifest-Eintrag mit `applied_seq = S` (Temp → `sync_all` → `rename` → `sync_dir`, §6.9); Segment-Compaction (§3.3) als eigener Job unter `io_budget`/Compaction-Drossel (§9.1); HNSW-Snapshot nur bei Änderung von `covered`.
- **Test zuerst:** `T-FLUSH-1 flush_cost_scales_with_delta` — 100 k Bestand, 100 neue Chunks: geschriebene Segmentbytes ≤ 10 × Delta (rot: schreibt 100 k). `T-FLUSH-2 chain_merge_keeps_chain_le_8`.
- **Messung (Messvorbehalt `D-117`):** `E-ST1`: Flush-Dauer und Spitzen-RSS für Bestand N ∈ {10 k, 100 k, 1 M} × Delta ∈ {0,1 %, 1 %, 10 %}, Referenzhost R1; Merge-Faktor 4 und Kettenlänge 8 sind Startwerte ohne Messung.
- **Fertig, wenn:** `T-FLUSH-*` grün, `T-SEG-1` weiter grün, Crash-Zeilen: Absturz nach Segmentschreiben vor Manifest, nach Manifest vor `sync_dir`.
- **Cross-Crate:** `engine` (`freeze_at` liefert Delta). Abhängigkeit: WPS-03.

#### WPS-05 Segment-GC, `D-99`-Sperre, Dateiklassen (M) — WP `F1.2`/`V4`

- **Ziel:** SB-03 (Löschen), SB-05, I-STO-7/10.
- **Änderungen:** `cleanup_obsolete_artifacts` (`lsm/ops/compaction.rs:~420`) von Namenspräfix-Scan auf **Mengendifferenz** „Verzeichnis − Manifest-Referenzen − Pending − Quarantäne − WAL ≥ `min_replay_seg_id`“ umstellen, über `PendingDelete` (Liste, `remove`, `sync_dir`); `gated_slots` aus `ErasureGate` zum Freeze-Zeitpunkt befüllen (`D-99`: für gesperrte Slots Nullzeile/leere Postings, `vis`-Eintrag bleibt); Open-Inventur §3.1 mit `OpenReport.orphan_derived_deleted`.
- **Test zuerst:** `T-GC-1`, `T-GATE-1`, `T-INV-1` (aus WPS-01) werden grün; zusätzlich Windows-Semantik über `Weak`-Register: Datei mit lebendem `Arc<SealedMap>` bleibt `Pending`, wird nach Drop gelöscht (`T-GC-2`, simuliert über `StoreEnv` mit verweigerndem `unlink`).
- **Fertig, wenn:** 50× grün; Zählertest `D-99` (Flush schreibt für gesperrte Slots 0 Nutzbytes).
- **Abhängigkeit:** WPS-04 (Referenzmenge).

#### WPS-06 Löschschichten für Segmente: G3-Neuschreiben und Scanner (L) — WP `F1.2` (Abschluss), `V4`

- **Ziel:** SB-04; `Sealed` für `VectorSegments`/`TextSegments`/`Checkpoints`/`Quarantine` belegbar.
- **Änderungen:**
  - `LayerScanner`-Implementierungen je Schicht in `erasure/` mit Positivkontrolle über denselben Dekoder wie der Produktionsleser (`D-102`); Messart `Complete` für Schlüssel-/Slot-Prüfung.
  - G3-Neuschreiben je Datei ≤ `max_rewrite_file_bytes` über `RESERVE`, gebündelt je `erase_rewrite_window` (5 s, `urgent` sofort); Merge aus §3.3 erledigt offene Jobs mit.
  - HNSW bei G3 verwerfen (`covered = 0`, `D-98`), Suche fällt auf flach zurück.
  - Lease-Kopplung: Dateien unter `FileLeaseGuard` (Checkpoint) machen den Job `Pending { blocker: Lease }` (`W-90`, vorhanden in `file_lease.rs`).
  - `expected_layers` im Journal dynamisch aus den vorhandenen Dateiklassen (SPEC §5.3 „offene Härtungen `F1.2`“).
- **Test zuerst:** `T-ERASE-SEG-1` (WPS-01) grün; `T-SCAN-1`-Variante je Segmentschicht (blinder Scanner erzeugt keinen Nachweis); Crash-Matrix: Absturz zwischen Neuschreiben und Unlink, zwischen Unlink und `sync_dir`; ENOSPC mit Reserve ⇒ `Pending { blocker: NoSpace }`, nie `Sealed`.
- **Fertig, wenn:** `deletion_e2e` 3× stabil (SPEC §11 `F1.2`), keine Datei im Verzeichnis enthält nach `Purged` den Canary (Roh-Scan über alle Dateiklassen inkl. `.csg`).
- **Abhängigkeit:** WPS-05. Gegenstück: `checkpoint` Schritt 3.

#### WPS-07 WAL-Writer Hot Path (M) — WP `F3.2`/`V3E`-Gate

- **Ziel:** SB-09; I-STO-11.
- **Vorbedingung:** SB-18 für `wal_lifecycle_crash_point_matrix` und `group_commit_test` (einbinden und an die Aktor-API anpassen oder durch gleichwertige Tests ersetzen).
- **Änderungen:** Segment-Handle (`Arc<dyn VfsFile>`) im Aktorzustand statt `open` je Gruppe; Rotation öffnet das nächste Segment, schließt das alte nach `fsync`; Puffer wiederverwenden statt `full_write` je Batch neu anlegen; `MAX_BATCH_COMMITS` (128) um Bytegrenze ergänzen (Rückstau `D-55`).
- **Test zuerst:** `T-WAL-1 one_fsync_per_batch_one_open_per_segment` über einen zählenden `Vfs` (Seam `StoreEnv`; `examples/commit_path_counts.rs` als Testfall übernehmen): rot, weil `open` je Gruppe.
- **Messung:** `E-ST2` `sync_all` vs. `sync_data` mit Vorbelegung des Segments (Append ändert die Größe; ob `sync_data` auf R1/ext4 gleichwertig dauerhaft ist, ist **zu messen und gegen R-4/`D-84` zu prüfen**, nicht anzunehmen). `strace -c`-Gate ≤ 1 `fsync` je Batch (PLAN §12).
- **Fertig, wenn:** `T-WAL-1` grün; `T-OUT-1…4` und Crash-Matrix `wal_lifecycle_crash_point_matrix` unverändert grün; `group_commit_test` 50×.
- **Risiko:** Handle-Besitz bei Poison/Shutdown. Rückfall: Handle in `Drop`-Guard, Poison schließt Handle nicht erneut (`R-4`: kein zweiter `fsync`).
- **Stand 10.12.2026 (Code + Test):** `seg_file` im Aktorzustand (einmal je Segment geöffnet, bei Rotation/Fehler verworfen), `write_buf` wiederverwendet, `MAX_BATCH_BYTES` (8 MiB, geschätzt über `estimate_request_bytes`) neben `MAX_BATCH_COMMITS`; Schreiben in `write_wal_batch`. `T-WAL-1` (`tests/core/wps_wal_hot_path.rs`) war rot (20 `open` bei 20 Commits) und ist grün; Store-Suite 616/616 mit `--all-features`, Group-Commit-Tests 50× grün. Vorbedingung SB-18 erledigt (beide Tests prüften nur den entfernten `Wal`-Typ; Ersatz `tests/fault/group_commit_actor.rs` über `submit_commit`, 20× grün). **Offen:** Messung `E-ST2` (`sync_data` vs. `sync_all`), `strace -c`-Gate.

#### WPS-08 Replay-Härtung (M) — WP `V0`/`F3.2`

- **Ziel:** SB-08, SB-10; I-STO-12; Gate „Streaming-Replay 1 GiB < 64 MiB RSS“.
- **Änderungen:** Replay-Flushschwelle `min(write_share_bytes, verbleibendes Budget / 2)`; nach der Schleife keine Budgetverletzung mehr möglich, andernfalls `Err(ContextraError::ReplayBudgetExceeded { needed: u64, limit: u64 })` (neue Variante **am Ende** anhängen, `size_of ≤ 24` bleibt, `class()` ergänzen, R-6); Gate-aktiv-Pfad ohne `DurableBatch`-Klon je Op (`apply_op_to_memtable`); `inspect_wal_dir` über `Mfw5SegmentReader` (SB-10).
- **Test zuerst:** `T-APPLY-3 replay_over_budget_flushes_or_errors` (rot: `warn!`, Erfolg); `T-REPLAY-RSS-1` — 256 MiB WAL, Messung `ru_maxrss` im Kindprozess (Muster `proc_resource_leaks`): RSS-Delta < 64 MiB; Skalierung auf 1 GiB nur in nextest-Gruppe `heavy`.
- **Rückfrage nötig:** E-4 (neue Variante). Unabhängig von WPS-02…06.

#### WPS-09 Schlüsselhülle `keys.hdr` und Verschlüsselungsumfang (L) — WP `F1.6`

- **Ziel:** SB-06, SB-07.
- **Teil A (ohne Produktentscheidung):**
  - `LsmConfig::encryption_passphrase` → `Option<Arc<SecretString>>`, `#[serde(skip)]` (Deserialisierung eines Geheimnisses entfällt; `Arc`, weil `SecretString` kein `Clone` hat und `LsmConfig: Clone` breit genutzt wird).
  - `load_or_create_kdf_params`, `generate_crypto_salt*`, `SALT`/`KDF` entfernen; stattdessen `KeyManager::create` (frisches Verzeichnis) bzw. `unlock` (`keys_file.rs`); `keys.hdr` mit `write_atomic_private` (`0600`, `D-123`), Verzeichnis vorab durabel (`sync_dir`).
  - Verschlüsselter Store ohne `keys.hdr` ⇒ `UnsupportedStoreVersion` (Ablehnungs-Fixture, Verzeichnis bitgleich); falsche Passphrase ⇒ typisierter Fehler ohne Schreiben.
- **Teil B (nach E-2):** AEAD-Flag aus §3.2 für `.csg`, `actor_state`, `time_index`; Schlüsselableitung HKDF je Dateiklasse (R-2: Teilschlüssel ohne `Clone`).
- **Test zuerst:** `T-ENC-2 store_without_keys_hdr_rejected` (rot: SALT/KDF-Pfad); Crash-Test zwischen Header-Schreiben und `sync_dir` (§6.8); `T-ENC-1` je nach E-2 umdrehen; `tests/arch` R-2-Typliste um den neuen Typ ergänzen.
- **Messung:** Argon2id-Ableitung ≤ 1 s auf R1 (`F1.6`).
- **Cross-Crate:** `crypto` Schritte 2/4 (Gegenstück laut PLAN §15), `cli`/`mcp` (Passphrase-Eingabe als `SecretString`).

#### WPS-10 Generationswechsel / `compact` Phase B persistent (L) — WP `V4`/`F3.4`

- **Ziel:** SB-13; SPEC §5.4 crashfest.
- **Vorschlag zum Protokoll (SPEC-Lücke, E-3):** Zwei Manifest-Einträge statt eines Blindflugs:
  1. `GenStage { col, new_gen, files, old_to_new_file, s_base }` — **vor** der Zulassung des `CompactCutover`-Frames durabel (Phase-A-Dateien `fsync`ed).
  2. `CompactCutover`-Frame im WAL (vorhanden, `actor.rs:593`).
  3. `GenActivate { col, new_gen, applied_seq = S_cut }` im nächsten Flush-Manifest.
- **Recovery-Regeln:** Stage ohne Cutover-Frame ⇒ Stage verwerfen und Dateien GC (abgeleitet); Frame ohne `GenActivate` ⇒ Applier stellt `g+1` aus Stage-Dateien + Delta-Frames her; Frame ohne Stage ⇒ fail-stop `WalApplyFailed { seq }` (Invariantenverletzung, `D-90`). Alt-Generation `g` wird nach Drop des letzten `Arc<CollectionView>` und `GenActivate` über `Pending` gelöscht.
- **Test zuerst:** `T-CUT-1…3` (Crash nach Phase A / nach Frame / nach Manifest) in der Crash-Matrix §10.3; Property: Live-Zustand ≡ Replay über beliebige Folgen `Insert|Retire|Cutover` (Erweiterung `proptest_model_based`).
- **Abhängigkeit:** WPS-03, -04, -05. Auslösung (`compact_retired_ratio`, `D-95`) bleibt Engine/Applier; Startwerte ohne Messung bis `F3.4`.
- **Stand 10.12.2026 (Code + Test, `D-149`):** Umgesetzt ohne Formatwechsel statt `GenStage`/`GenActivate`: `LsmStorage::compact_collection` (`lsm/ops/cutover.rs`) hält `flush_mutex`, holt über den Aktor den Mutationsstand (`stage_info`, Barriere über den Applier), schreibt die referenzierten Datensätze dicht unter `g + 1` in `*.stage.sst` (Seq 0, sonst überspränge das Replay nicht geflushte Frames, ST-01) und reicht `CompactCutover { expected_mutation }` ein. Der Aktor weist veraltete Stände (`Conflict`) und Collections mit Erasure-Auftrag (`Erased`) ab. Abgewiesen ⇒ Stage per `commit_swap` ausgetragen; beim Öffnen werden Waisen (Generation über Katalog) und `.stage.`-Dateien ohne Manifest gelöscht; Compaction nimmt gestagete SSTs nicht als Eingabe. Tests `tests/fault/gen_cutover.rs`: T-CUT-1 (Frame scheitert ⇒ `g`, Stage weg), T-CUT-2/3 (Neustart ohne/mit Flush, nicht geflushte `g`-Daten erhalten), veralteter Stand; `ST-09`/`ST-10` und die Property `s2_live_state_equals_replay_state` laufen über den Treiber. Offen (`SB-24`): Generation `g` physisch entfernen, Delta `(S_base, S_cut]` statt Abweisung. Engine-Seite (Sichten umschlüsseln) erledigt im `EngineApplier`, siehe Engine-`PLAN.md`.

#### WPS-11 Lesepfad `D-42` und Recovery-Bench (L) — WP `F3.2`

- **Ziel:** SB-14; erst messen, dann ändern (`CLAUDE.md`: Performance nur mit Messung).
- **Reihenfolge:** (1) `AU-F14`: Bench `bench_recovery_time_1m` neu mit Kill statt `close()` (Kindprozess, `SIGKILL` nach N Commits, dann Open messen); (2) Profil `range_scan` und `lsm_open_close` auf R1 (`perf`/Flamegraph, Ablage `evidence/`); (3) Hypothesen prüfen, nicht annehmen:
  - `range_scan`: Blockdekodierung/Allokation je Eintrag, `KvPair`-Kopien, k-Way-Merge ohne `limit`-Pushdown, `collect_sorted` hält 16 Shard-Guards (`C1`), Blockcache-Verwaltung (`E-S1` SIEVE vs. S3-FIFO).
  - `lsm_open_close`: Manifest-Replay, SST-Öffnen samt Bloom-Laden (ggf. lazy), 64-Shard-Cache-Anlage, `DurablePins::load`, Erasure-Boot, Anlage der 128-MiB-`RESERVE` mit echten Nullbytes (nur beim ersten Öffnen zulässig; prüfen, ob sie je Open geschieht).
- **Test zuerst:** Bench-Schwellen als rotes Gate (R-12) in `contextra-bench`; Baselines nur mit Rückfrage ändern (`.claude/settings.json`).
- **Fertig, wenn:** §10.2-Zeilen Store grün auf R1 (`open_close ≤ 5 ms`, `range_scan ≤ 1,2×`, MemTable ≤ 1,8 ms, Kaltstart 100 k Chunks ≤ 1 s mit WPS-03). Ohne R1-Hardware bleibt der Status „Ziel mit Messgate“ (§10.6), nie „erfüllt“.
- **Abhängigkeit:** WPS-07 (Messbasis), WPS-03 (Kaltstart).

#### WPS-12 Rückbau Altpfad (L, Rückbau ≥ 60 %) — WP `V3E`/`V3R`

- **Ziel:** SB-11, SB-16.
- **Vorbedingung (hart):** `contextra-engine` Schritte 1–3: Engine schreibt nur über `submit_commit`; Arch-Gate „`TxBuffer` = 0 außerhalb `store`“ grün; `begin_transaction` ohne Aufrufer.
- **Löschliste Store:** `txn/buffer.rs`, `TxBuffer`/`ReadSet`/`try_register_read`, `StorageEngine`-Methoden `put*/delete*/commit/rollback*` samt `supports_ssi_tracking` und `*_tracked` (Port-Änderung in `ports`), `lsm/ops/write.rs::commit_internal` und `maintenance::rollback*`, `engine/memory_only.rs` nur wenn `memory-only-storage` keine Nutzer außer Tests hat (vorher `grep` über Workspace), `lsm/validate.rs`-Reste falls nur Altpfad.
- **Test zuerst:** Arch-Gate „Altpfad-Symbole = 0“ (rot bis Löschung); alle Tests, die nur den Altpfad prüfen, werden **gelöscht, nicht abgeschwächt**; Kernlogik-Äquivalenz bleibt über `proptest_model_based` (Orakel `redb`) und `lsm_lifecycle`.
- **Fertig, wenn:** Testbinaries weniger, Loom `loom_txn` grün (SnapshotRegistry bleibt), `cargo deny` unverändert.
- **Rückfrage nötig:** E-6 (`capabilities.toml` `wal-v3-hmac`).

#### WPS-13 API-Fläche (M) — WP `V3R`

- **Ziel:** SB-12; ≤ 250 `pub (async) fn`.
- **Entscheidung:** Typname `LsmStorage` bleibt (Umbenennung in `Store` verursacht Churn in allen Ring-3/4-Crates ohne Nutzen); PLAN §9 wird korrigiert.
- **Öffentliche Fassade (Soll):** `LsmStorage::{open, open_with_applier, submit_commit, pin_current, watch_visible_seq, resolve_time_at, multi_get_at, scan_*, flush, close, health, open_report, erasure_kernel, discard_quarantine, set_clock/metrics_sink}`; Port-Typen aus `ports`; `inspect_wal_dir`/`repair_wal_dir` (CLI). Alles andere `pub(crate)`: `sstable`, `manifest`, `memtable`, `compaction`, `lsm::*`-Innenleben, `io_seam`-Interna, `erasure`-Interna außer `StoreErasureKernel`/`StoreErasureConfig`/`BootReport`.
- **Test zuerst:** Gate `tools/api_surface_gate.py` (existiert nicht, wird neu angelegt) mit sinkender Obergrenze in `.api-baseline.json` (Muster `.panic-baseline.json`/D-93: darf nur sinken), Selbsttest und rote Probe; zusätzlich kompiliert `cargo check --workspace --all-targets` als Beleg, dass Engine/Bench/CLI nur Fassade nutzen.
- **Abhängigkeit:** WPS-12 (sonst Doppelarbeit).

#### WPS-14 Test-Infrastruktur (S)

- **Ziel:** SB-15; Crash-Matrix als Tabelle (`D-145`).
- **Schritte:** Zählweise R-9 in `tests/arch` prüfen; falls 9 > 8: `proc_fd_exhaustion` + `proc_resource_leaks` zu `proc` zusammenführen (Loom-Binaries bleiben getrennt, da eigener `--cfg`); nextest-Gruppe `heavy` für Messtests (RSS, 1 GiB); Crash-Matrix-Tabelle in `contextra-testkit` um die Zeilen aus WPS-04/06/10 erweitern („jede Zeile ein Test“).
- **Fertig, wenn:** `tests/arch` grün; Matrix-Tabelle und Testliste deckungsgleich (Gate).

### 10.1 Reihenfolge und Abhängigkeiten

```
WPS-00 ──► WPS-01 ──► WPS-02 ──► WPS-03 ──► WPS-04 ──► WPS-05 ──► WPS-06
   │                                  │                              │
   │                                  └──────────────► WPS-10 ◄──────┘
   ├──► WPS-07 ──► WPS-11 (auch ◄ WPS-03)
   ├──► WPS-08                         (unabhängig)
   ├──► WPS-09 A                       (unabhängig) ; WPS-09 B ◄ WPS-02 + E-2
   └──► WPS-14
Engine S1–3 ──► WPS-12 ──► WPS-13
```

- **Kritischer Pfad:** 00 → 01 → 02 → 03 → 04 → 05 → 06 → 10 (acht PRs, davon fünf L).
- **Parallel startbar sofort nach WPS-00:** WPS-07, WPS-08, WPS-09 A, WPS-14.
- **Blockiert durch andere Crates:** WPS-03 Produktbeweis (Engine-`restore`), WPS-06 (`checkpoint` Schritt 3), WPS-09 (`crypto` Schritte 2/4), WPS-12 (Engine Schritte 1–3).

### 10.2 Entscheidungen E-1…E-6

| Nr. | Frage | Empfehlung (mit Begründung) |
| --- | --- | --- |
| **E-1** | `store_format` 6 → 7 für `CSG2` und Manifest-`SegmentRef`? | **Ja.** Es gibt keine Leser und keine Bestandsdaten; ein späterer Wechsel wäre ab 1.0 migrationspflichtig. Kein Datenverlustrisiko. |
| **E-2** | Sollen `.tseg` (Terme), `.vseg`, `actor_state`, `time_index`, `vis`, HNSW in verschlüsselten Stores AEAD-geschützt sein? | **Ja.** `.tseg` enthält das Lexikon (Klartextinhalt), SPEC §5.5 Nr. 4 verlangt für forensischen Schutz Verschlüsselung at rest. Kosten: kein zero-copy für verschlüsselte Stores. Alternative „Garantiegrenze dokumentieren“ ist nur zulässig, wenn README/SPEC es ausdrücklich nennen (`tools/check_wording.py`). |
| **E-3** | SPEC §5.4 um Crash-Reihenfolge Phase A/B ergänzen (Protokoll WPS-10) und neuen `D-`Eintrag anlegen? | **Ja.** Ohne Regel ist das Verhalten zwischen Phase A und `CompactCutover` undefiniert. Geschützte Datei ⇒ Rückfrage. |
| **E-4** | Neue Fehlervariante `ReplayBudgetExceeded { needed, limit }` (am Ende von `ContextraError`)? | **Ja.** `Storage(String)` ist nicht maschinell unterscheidbar; `size_of ≤ 24` bleibt erfüllt. |
| **E-5** | Port-Erweiterung `CommitApplier::restore` und Delta-`FrozenViews` in `contextra-ports`? | **Ja, additiv, ohne Default.** Gegenstück Engine Schritt 2 (PLAN §14 beider Crates). |
| **E-6** | `capabilities.toml`: `capabilities = ['wal-v3-hmac', …]` für `store` ersetzen (`mfw5-wal`, `lsm-compaction`, `crash-consistency`, `segments`); SPEC §6.4 „SST V5 offen“ korrigieren? | **Ja**, rein redaktionell; geschützte Dateien ⇒ Rückfrage. |

**Entschieden 2026-12-10 (Nutzer):** E-1 Ja (`store_format` 7) · E-2 Ja (abgeleitete Dateien in verschlüsselten Stores AEAD) · E-3 Ja (SPEC §5.4 + neuer `D-`Eintrag) · E-4 Ja · E-5 Ja · E-6 Ja. Alle Pakete sind damit freigegeben.

## 11. Teststrategie

| Ebene | Inhalt |
| --- | --- |
| Rot zuerst | jeder Schritt benennt den Rotgrund; Nachweis im PR-Bericht |
| Property | I-STO-8 (Restore ≡ Replay), Live ≡ Replay über `Insert/Retire/Cutover`, Segment-Roundtrip |
| Crash-Matrix | Zeilen aus WPS-04 (Segment/Manifest), WPS-06 (Rewrite/Unlink/`sync_dir`, ENOSPC), WPS-10 (A/Frame/Aktivierung), WPS-09 (Header/`sync_dir`); je Zeile ein Test, danach `T-INV-1` |
| Nebenläufigkeit | ≥ 50 Läufe bei WPS-05/06/07/10; Loom L1–L3 unverändert grün; keine neuen Locks ohne Rang in `lock_order.rs` **und** SPEC R-5 |
| Fuzz | `CSG2`-Dekoder (neu), `MFW5`-Dekoder und SST-Leser (vorhanden) |
| Messung | `E-ST1` (Flush-Delta), `E-ST2` (`fsync`-Variante), `E-S1` (Cache), Recovery mit Kill; Werte bleiben „Ziel mit Messgate“, bis R1 gemessen hat (`D-117`, §10.6) |
| Gates | Zero-Panic `-F`, `D-93`, `api_surface_gate`, `docs_consistency`, `erasure_gates`, `cargo deny`; jedes neue Gate einmal absichtlich rot (R-12) |

## 12. Gates und Messungen

Gates und Messvorhaben siehe §11 (Zeilen „Messung“, „Gates“); Messwerte bleiben „Ziel mit Messgate“ bis R1 (`D-117`).

### 12.1 Prüfbefehle

```sh
cd crates/contextra-store/src

# Gruppe 1: Befunde SB-01…SB-17
grep -rn 'decode_vector_segment\|decode_text_segment' . | grep -v 'segments.rs'          # SB-01: leer
grep -rn 'latest_fused_artifacts' ../../ --include=*.rs | grep -v '/tests/'              # SB-01/02
grep -n 'SINGLETON_ARTIFACT_PREFIXES' lsm/ops/compaction.rs                              # SB-03
grep -rn 'WitnessLayer::\(VectorSegments\|TextSegments\|Checkpoints\|Quarantine\)' . \
  | grep -v 'erasure/journal.rs'                                                         # SB-04: leer
grep -n 'gated_slots = ' lsm/ops/compaction.rs                                           # SB-05
grep -rn 'encryption_passphrase\|"KDF"\|"SALT"\|keys\.hdr' . | grep -v tests             # SB-06
grep -n 'warn!' lsm/recovery.rs | grep -i budget                                         # SB-08
grep -n 'vfs.vfs().open' lsm/actor.rs                                                    # SB-09
grep -rn 'vfs().read(&path)' wal/mfw5.rs                                                 # SB-10
grep -rE '^\s*pub fn '        . | wc -l ; grep -rE '^\s*pub async fn ' . | wc -l         # SB-12: 371 / 86
grep -rn 'HmacChainDiverged' .                                                           # SB-16

# Gruppe 2: Baseline (Rust 1.89.0, --locked)
cargo fmt --all -- --check
cargo clippy -p contextra-store --all-targets --locked -- -D warnings
cargo clippy --workspace --lib --bins --locked -- -F clippy::unwrap_used -F clippy::expect_used \
  -F clippy::panic -F clippy::indexing_slicing -F clippy::todo -F clippy::unimplemented -F clippy::unreachable
cargo nextest run -p contextra-store
RUSTFLAGS="--cfg contextra_loom" cargo test -p contextra-store --locked --release --test loom_gate
RUSTFLAGS="--cfg contextra_loom" cargo test -p contextra-store --locked --release --test loom_txn
cargo test -p contextra-arch-tests --locked
python3 tools/docs_consistency.py
```

## 13. Risiken und Rückfall

| Risiko | Wirkung | Gegenmaßnahme |
| --- | --- | --- |
| Segmentformat wird ohne Review Vertrag | Migrationspflicht ab 1.0 | `ver`-Feld, Fixtures, Review, Entscheidung E-1 vor WPS-02 |
| Doppelanwendung von Frames `≤ S` nach `restore` | falsche Sichten, `WalApplyFailed` | `T-SEG-2`, Applier-Zähler |
| `restore` ohne Engine-Gegenstück | Store grün, Produkt rot | Produktbeweis nur über `E2E-1`; PLAN-Status „T“ erst dann |
| Delta-Kette erhöht Leseverstärkung | langsamere Suche | Merge-Schwelle messen (`E-ST1`), `vec`-Scan berührt nur SQ8-Region |
| Verschlüsselte Segmente ohne zero-copy | Kaltstart/Suche langsamer | Heap-Puffer nur bei aktiver Verschlüsselung; Entscheidung E-2 mit Messung |
| Handle-Besitz im Aktor (WPS-07) | Fehlerpfade bei Poison/Rotation | Crash-Matrix + `T-OUT-*`, 50× |
| Löschkette Segmente (WPS-06) übersieht Dateiklasse | falsches `Sealed` | Roh-Scan über alle Klassen im Test, Positivkontrolle `D-102` |

### 13.1 Offene Annahmen

- Alle Aussagen sind statisch aus dem Quelltext abgeleitet; Kompilierung und Testläufe fehlen (siehe Kopf). Insbesondere SB-09 (Gate-Status `fsync`), SB-14 (Messwerte) und SB-15 (Zählweise R-9) sind **nicht** bestätigt.
- Ob der Applier der Engine `freeze_at` heute als Vollkopie liefert, folgt aus dem Port-Typ (`Vec<(ChunkSlot,u32,Vec<f32>)>`); die Engine-Implementierung wurde nicht gelesen.
- `fdatasync` statt `fsync` (WPS-07) ist keine Annahme, sondern Messgegenstand `E-ST2`.
- Die Größenschätzungen (S/M/L) folgen PLAN §10; echte Zeilenzahlen erst nach WPS-01.

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-checkpoint` | Lease statt Pin, `LsmStorage::file_leases()` (checkpoint Schritt 3, WPS-06) | `crates/contextra-checkpoint/PLAN.md` §14 |
| `contextra-crypto` | `keys.hdr`/`KeyManager`, `WalHmac` entfällt (WPS-09) | `crates/contextra-crypto/PLAN.md` §14 |
| `contextra-ports` | `CommitApplier` (`restore`, `freeze_delta`), `StorageEngine`-Rückbau (WPS-03, WPS-12) | `crates/contextra-ports/PLAN.md` §14 |
| `contextra-sys` | einziger Durable-Pfad (`sync_all`, `sync_dir`) | `crates/contextra-sys/PLAN.md` §14 |
| `contextra-testkit` | Crash-Matrix und Kanarien (WPS-14) | `crates/contextra-testkit/PLAN.md` §14 |
| `contextra-engine` | `EngineApplier::restore`, Altpfad-Rückbau (WPS-03, WPS-12) | `crates/contextra-engine/PLAN.md` §14 |

## 15. Änderungsprotokoll

### 15.1 Quellen der Analyse

`CLAUDE.md`; `docs/spec/02-architektur-regeln.md` (§4 R-1…R-12), `03-dokument-store.md` (§5, §6 inkl. §6.9), `05-betrieb-ci-plan.md` (§9–§11); `docs/fehlerinventar.md` (§0, Befunde `A1`…`A9`, `A-13`, `A-14`, `AU-N02/N03`, `AU-F14`, `BX-03`, `C1`, `C2`, `KA-03`, `KA-05`, `R11-02/04`, `D4`); `crates/contextra-store/PLAN.md`; `capabilities.toml`; Quelltext `crates/contextra-store/src/{lib,lsm/{actor,engine,recovery,config,ops/*,lock_order,catalog_state},wal/mfw5,segments,sstable/{reader,builder},manifest/*,erasure/*,txn/*,time_index,file_lease}.rs`, `crates/contextra-ports/src/{commit_applier,storage,scanner/layer}.rs`, `crates/contextra-crypto/src/{crypto,keys_file}.rs`, Tests `tests/core/{st_befunde,v0_red_store}.rs`.
- 2026-12-10 WPS-02 (Teil 2): Writer schreibt CSG2 (`.csg`, Teile ≤ 64 MiB, AEAD bei Schlüssel, E-2), Manifest `FusedFlush.segments: Vec<SegmentRef>`, `STORE_FORMAT` 7 (E-1), Format-Prüfung vor SALT-Prüfung, Altformat `CVSG`/`CTSG` entfernt. Proptests (256 Fälle), Fuzz `fuzz_csg2_decode` 600 s / 9,15 Mio. Läufe ohne Fund, T-ENC-1 grün. Offen: Golden-Fixtures CSG2, vec-Layout SQ8/f32 (§3.2), Nonce aus Präfix‖Block.
- 2026-12-10 WPS-03: Port `CommitApplier::restore(&FrozenViews)` ohne Default (E-5; Abweichung vom Plan: dekodierte `FrozenViews` statt `SegmentBytes`/`RestoredViews`, weil die Sichten heute vollständig im RAM liegen; mmap-Weitergabe folgt mit WPS-04/Vektor-Schritt). Open liest die Segmente des letzten `FusedFlush` (`csg2::load_frozen_views`: Länge, BLAKE3-Präfix, Header-Identität gegen `SegmentRef`), ruft `restore` und gibt dem Applier nur Frames `> S` (§3.4). `ManifestState::restorable_views_seq` verhindert Restore, wenn ein Purge-Eintrag ohne Artefakte `applied_seq` vorgeschoben hat (Lücke bleibt bis WPS-06). `OpenReport.segments_loaded` neu. Beschädigte Segmente: typisierter `SegmentCorrupt`, kein Quarantäne-Zähler (fail-closed). T-SEG-1/2/3 grün, Rot-Probe ohne Restore: alle drei rot. Engine: `EngineApplier::restore` setzt Sicht, Vektoren, Text-Tail aus Postings und `applied_seq`; Manifeste/ACL/`tainted` liegen im KV und werden nicht aus Segmenten wiederhergestellt (Engine-Schritt 2). Offen: Arch-Zähler „0 `scan_prefix` im Open-Pfad“, RSS-Messung, T-13 um Sichten erweitern, `hnsw_snapshot` beim Restore.
- 2026-12-10 WPS-05 (vor WPS-04 gezogen; solange jeder Flush den Vollstand schreibt, ist die Referenzmenge der letzte `FusedFlush`): GC per Mengendifferenz „abgeleitete Dateien (`is_derived_file`: `.csg`, Einzelartefakte, `hnsw-*.bin`, Alt-`.vseg`/`.tseg`) − Manifest-Referenzen (`derived_artifact_names`)“ über `PendingDelete`; Open-Inventur mit `OpenReport.orphan_derived_deleted`; `FusedFlush` ohne Artefakte (Purge-Pfad) ersetzt die Referenzen nicht mehr. `gated_slots` aus dem Gate-Snapshot (Datensatzschlüssel + Einfüge-Seq; bewusst ohne fail-closed-Kurzschluss). T-GC-1, T-INV-1, neuer T-GATE-1 grün (Rot-Probe ohne Gate: Canary-Term im `.csg`), Segmenttests 50× grün, Store-Suite 570/570. Offen: `T-GC-2` (Windows-`Weak`-Register), Quarantäne/WAL-Klassen in der Inventur, D-99-Folge: `Restricted`-Slot verliert nach Restore seine Sicht, falls der Auftrag abgebrochen wird (Nutzdaten bleiben im KV).
- 2026-12-10 WPS-08: Replay-Flushschwelle `min(write_share, Budget/2)` (Untergrenze 64 KiB); Rest über Budget nach der Schleife → `ContextraError::ReplayBudgetExceeded { needed, limit }` statt `warn!` (SB-08). Gate-aktiver Replay-Pfad ohne `DurableBatch`-Klon je Op (`apply_op_to_memtable`). `inspect_wal_dir` liest nur Header und Frame-Längen statt ganzer Segmente (SB-10). T-APPLY-3 grün (Rot-Probe ohne Zwischen-Flush: `ReplayBudgetExceeded { needed: 788352, limit: 262144 }`), Store-Suite 571/571. Offen: `T-REPLAY-RSS-1` (RSS-Messung).
- 2026-12-10 WPS-08 (Nachtrag): `T-REPLAY-RSS-1` (`proc_resource_leaks`, Kindprozess, `VmHWM` = `ru_maxrss`, nextest-Gruppe `heavy`). Erste Messung rot: RSS-Delta 258 MiB bei 256 MiB WAL. Ursache: `Manifest::inspect_store_format` las jedes WAL-Segment vollständig, nur um die Magic zu prüfen; jetzt `mfw5::read_segment_header`. Danach 35 MiB (256 MiB WAL) und 59 MiB (1 GiB, `CONTEXTRA_REPLAY_RSS_MIB=1024`), Gate < 64 MiB grün. Restwachstum ca. 0,7 MiB je Zwischen-Flush und Block-Cache-Untergrenze 512 MiB → `SB-19`.
- 2026-12-10 WPS-04: Flush schreibt nur das Delta `(S, cut]` seit dem letzten vollständigen Segmentstand und hängt es an die Kette in `FusedFlushArtifacts.segments` an; Laden „spätere gewinnt“ je Slot bzw. (Term, Slot) (`csg2::ViewAccumulator`). Port `CommitApplier::freeze_delta(since, seq)` mit Standard = Vollstand (gültige Obermenge); Store schneidet zusätzlich per `ins`/`ret` auf das Delta zu (`restrict_to_delta`), damit die I/O auch bei Standard-Appliern proportional bleibt. Barriere `ViewFreeze { Full, DeltaSince, Skip }` (Purge = `Skip`). Kettenzusammenführung bei > `MAX_SEGMENT_CHAIN` = 8 Segmenten je (Mandant, Collection, Generation, Art): kleinstes Nachbarfenster aus `SEGMENT_MERGE_FACTOR` = 4 mit Summe ≤ 64 MiB, nicht bei aktivem Erasure-Gate (D-99). Voll-`vis_table-*.bin` entfällt (O(Bestand), unverschlüsselt, nie gelesen). Vorbestehender Fehler behoben: Manifest-Rollover schrieb die Artefakte unter `applied_seq` statt `artifacts_seq` (`ManifestState::rollover_fused_entries`). Engine: echtes `freeze_delta` (`CollectionView::freeze(seq, since)`). Tests: T-FLUSH-1 (100 k Bestand, Delta 100: 3,2 KB neu statt 8,8 MB, Rot-Probe 8 812 378 B), T-FLUSH-2 (24 Runden, Kette ≤ 8, Rot-Probe ohne Merge: 9 Segmente), Rot-Probe „frühere gewinnt“ bricht I-STO-8, Crash-Zeilen „nach Segmenten vor Manifest“ und „nach Manifest vor `sync_dir`“ (Sichten = Vorstand, keine Waisen), Rollover-Test. Store-Suite grün. Abweichungen: Zusammenführung läuft inline im Flush statt als eigener `io_budget`-Job; ST-02-Test prüft jetzt `vis_table_file.is_none()`. Offen: Messung E-ST1, Merge als Hintergrundjob, Engine-clippy-Altbefunde (`retired_ratio`, `.ok()` in `parse_manifest_key`, Casts; nicht aus diesem Schritt).
- 2026-12-10 WPS-06 (Teil 1): Purge-Phase 4 „G3-Neuschreiben“ (`erasure/purge_segments.rs`): Je Vektor-/Text-Segment der Kette werden Slots mit Nutzdaten erkannt, deren `record_key` im Scope liegt; betroffene Segmente werden ohne diese Nutzdaten neu kodiert (Vektor: Nullzeile, Text: keine Postings/Dokumentlänge, `D-99`), HNSW-Snapshots der Collection verworfen (`D-98`), Manifest per `ManifestState::replace_artifacts_entries` (Segmentstand bleibt `artifacts_seq`), alte Dateien über `PendingDelete` nach durablem Manifest. Platz-Preflight (Kopie + `reserve_bytes` ⇒ `InsufficientSpace`, nie `Sealed`) und `IoBudget` (`IoClass::Erase`) vor dem Schreiben; Ablauf unter Flush-Lock und `run_to_completion`. Scanner `VectorSegments`/`TextSegments` in `KernelStoreScanner` über denselben Dekoder und `check_segment_ref` (`D-102`), Messart vollständig je Slot; beide Schichten in `default_expected_layers` und `store_scanners`. Tests: `T-ERASE-SEG-1` (Canary-Term und -Vektor in zwei Kettengliedern; nach `Purged` kein Canary-Byte in irgendeiner Datei, Scanner 0, Nachbar unverändert; Rot-Probe ohne Phase 4: Rest in `VectorSegments`), `T-SCAN-1` für beide Schichten (Rest vor Purge sichtbar), KA-01-Blindscanner um beide Schichten erweitert, K51-Vorbedingung auf KV-Schichten beschränkt. Store-Suite grün, Löschtests 3× stabil. `deletion_e2e` (`crates/contextra/tests`) kompiliert nicht (Fassade auf alte Engine-API, vorbestehend). Offen: Bündelung je `erase_rewrite_window`, `max_rewrite_file_bytes`, Lease-Kopplung (`Pending { blocker: Lease }`), dynamische `expected_layers` je Dateiklasse, Schichten `Checkpoints`/`Quarantine`, Crash-Zeilen Neuschreiben/Unlink/`sync_dir`, Purge-`FusedFlush` ohne Segmente (Restore-Lücke aus WPS-03).
- 2026-12-10 WPS-06 (Teil 2a): Crash-Matrix G3 (`tests/core/wps_erase_segments.rs`, Fehler-VFS, Crash per `drop`): ENOSPC beim Neuschreiben, Absturz zwischen Neuschreiben und Manifest, zwischen Manifest und Unlink, zwischen Unlink und `sync_dir`; je Fall Wiederaufnahme bis `Completed`, Scanner 0, Nachbar unverändert, kein Canary-Byte im Verzeichnis. Befund dabei: Schlug Unlink oder `sync_dir` fehl, hielt `PendingDelete` den Eintrag nur per `warn!`, Phase 4 meldete Erfolg und `seal` prüfte die Liste nicht ⇒ möglich falsches `Sealed` mit Canary in einer unreferenzierten Altdatei. Korrektur: Phase 4 liefert wiederholbaren Fehler, solange eigene Altdateien ausstehen (`PendingDelete::any_outstanding`); `seal` arbeitet die Liste ab und verweigert bei Rest (`has_outstanding`); ENOSPC beim Neuschreiben ⇒ `InsufficientSpace` (Pending NoSpace) statt `Io`. Rot-Probe: ENOSPC-, Unlink- und `sync_dir`-Fall rot ohne Korrektur. 50× grün, Store-Suite 585/585. Offen: Bündelung je `erase_rewrite_window`, `max_rewrite_file_bytes`, Lease-Kopplung, dynamische `expected_layers`, Schichten `Checkpoints`/`Quarantine`, `deletion_e2e`.
- 2026-12-10 WPS-06 (Teil 2b): Lease-Kopplung (`W-90`): `FileLeaseRegistry` hängt an `PendingDelete`, `LsmStorage::file_leases()` für das Gegenstück `checkpoint` Schritt 3; geleaste Pfade bleiben in der Liste (`Pending { blocker: Lease }`), Phase 4 und `seal` verweigern bis zur Freigabe (Test `seg_lease_blocks_unlink_until_released`, Rot-Probe ohne Prüfung: geleaste Datei gelöscht). Bündelung `D-99` Nr. 2 (Store-Anteil): Das Neuschreiben entfernt zusätzlich Slots aller Jobs mit begonnenem Purge (`GateSnapshot::discard_rule` mit Seq des letzten `FusedFlush` als Schranke), `Restricted`-Jobs nicht; ein mitbedienter Job schreibt später nichts neu (Test `seg_rewrite_bundles_jobs_with_started_purge`, Rot-Probe ohne Bündelung rot). Zeitfenster `erase_rewrite_window`/`urgent` bleibt beim Treiber (Engine, `D-99` Befund). `max_rewrite_file_bytes`: Flush schneidet Teildateien bereits danach (`compaction.rs` `segment_slot_ranges`), keine Änderung. `Quarantine`: `seal` blockiert bereits per `D-91` (`Busy`), Inhalt nicht dekodierbar ⇒ kein eigener Scanner. `Checkpoints`: Gegenstück `checkpoint`. 50× grün, Store-Suite 587/587. Blockiert/ausgelagert: `RESERVE`-Datei (`SB-20`, `F1.4`), `deletion_e2e` (`SB-21`, Fassade kompiliert nicht). Damit ist WPS-06 im Store-Anteil abgeschlossen.
- 2026-12-10 WPS-09 (Teil A): `SALT`/`KDF` entfallen, `keys.hdr` (`contextra-crypto`) ist einzige Schlüsselquelle. `LsmConfig::encryption_passphrase: Option<Arc<SecretString>>` mit `#[serde(skip)]`. Öffnen: Vorprüfung vor jeder Mutation (verschlüsselter Bestand ohne `keys.hdr` ⇒ `UnsupportedStoreVersion`; `keys.hdr` ohne Passphrase ⇒ `InvalidInput`), dann `KeyManager::unlock` bzw. in datenfreiem Verzeichnis `KeyManager::create` + `sync_dir` vor jedem verschlüsselten Schreiben. `KeyManager::create`/`change_passphrase` schreiben jetzt über `write_atomic_private` (0600, `D-123`), `create` nimmt `&SecretString`. Tests (`encryption_test`): `store_without_keys_hdr_rejected` (T-ENC-2, bit-identisch; Rot-Probe ohne beide Prüfungen rot), `wrong_passphrase_is_typed_and_writes_nothing`, `keys_hdr_is_private_and_no_salt_files`, `crash_between_keys_hdr_write_and_sync_dir_recovers`, `keys_hdr_without_passphrase_rejected`. Entfernt: SALT-Tests (`recovery_salt_dirlock`, `tmp_file_naming_determinism` Kollision, `au_s01_kdf_file_created_and_required`). R-2-Typliste in `tests/arch` enthält `SecretString` bereits. Fassade `builder.rs` nicht angepasst (`SB-21`). Vorbestehend rot in `tests/arch`: `ports_ohne_testfeatures_und_vertragsmodule`, `d109_kein_sync_all_ausserhalb_sys`, `d94_from_wire_allowlist_gilt`.
- 2026-12-10 WPS-09 (Teil B): `actor_state-*` und `time_index-*` in verschlüsselten Stores AEAD-umhüllt (`src/sealed_blob.rs`: `CSB1 | class | nonce | tag | ct`, HKDF-Teilschlüssel je Dateiklasse über `derive_file_key`, AAD = Magic ‖ Klasse; mit Schlüssel wird Klartext abgelehnt). `.csg` war schon in WPS-02 AEAD. T-ENC-1 erweitert (Hülle vorhanden, kein Collection-Name im Klartext, Wiederöffnen); Rot-Probe ohne Hülle rot. Neuer Befund `SB-22`: SST-Index/Metadaten mit Klartext-Schlüsseln (Formatänderung, Rückfrage). Teilschlüssel ohne `Clone` (`KeyManager`). Store-Suite 590/590. Nicht gemessen: Argon2id ≤ 1 s auf R1.
- 2026-12-10 WPS-10: Generationswechsel mit Stage-SST und Zulassung über Mutationsstand (`D-149`, SPEC §5.4 ergänzt). Rot zuerst: T-CUT-1 zeigte Datenverlust nicht geflushter Commits, solange die Stage-SST `max_seq = S_base` trug; behoben mit Seq 0. Store-Suite 632/633 (`test_concurrent_get_and_flush_latency` unter Volllast rot, isoliert 3× grün, Zeitmessung), Cutover-Tests 5× grün. `tests/arch` weiter mit den drei vorbestehenden Fehlern.
- 2026-12-10 Q0/WPS-00 (Baseline am HEAD `efd67bef8`, Rust 1.89.0): `PLAN.md` auf die 15 Pflichtabschnitte umgestellt (Inhalt umgehängt, nicht gekürzt; neu §2, §3-Statustabelle, §4, §7, §14), Basis korrigiert, §9 nennt `LsmStorage::open(LsmConfig)` + `open_report()`. Baseline: `fmt` grün; `clippy -p contextra-store --all-targets -D warnings` grün; Zero-Panic `-F` (store, engine, ports, contextra) grün; `nextest -p contextra-store` 600/600 grün, 7 übersprungen (186 s, inkl. `test_concurrent_get_and_flush_latency`); `loom_gate`/`loom_txn` **kompilieren nicht** (`SB-25`); `tests/arch` 4 rot: `ports_ohne_testfeatures_und_vertragsmodule` (ports), `d109_kein_sync_all_ausserhalb_sys` (ports `conformance.rs`), `d94_from_wire_allowlist_gilt` (engine + store `csg2.rs`, `SB-26`), `vec_wp01_kein_allow_im_produktionscode` (vector, neu); `cargo check --workspace` rot nur in `contextra-mcp` (41 Fehler, Fassaden-API) und `contextra-bench` (`contextra_engine::Contextra` fehlt), `SysFsClass::Tmpfs` kompiliert. Zählung: 389 `pub fn` + 89 `pub async fn`, 11 `[[test]]`. `docs_consistency` Store-Rest: K4 `sync`-Kante (Register Teil 9/`capabilities.toml`, geschützt), K2 `capabilities.fragment.toml` (Register, geschützt), K6 Engine-`PLAN.md` ohne Pflichtform (Engine). Offen: `SB-25`, `SB-26` (Q1), `SB-27`.
- 2026-12-10 Q1 (SB-25, SB-26, SB-28): Loom-Ziele kompilieren wieder (`csg2.rs` Manifest-Pfade unter `cfg(not(contextra_loom))`); Segment-Seq-Kodierung über `vis_table.rs` (`D-94`); `test_concurrent_get_and_flush_latency` in die Wall-Clock-Gruppe `heavy` (`.config/nextest.toml`, Grenzwert 5 ms unverändert). SB-28 (Open-Race): `preflight()` vor und unter der Verzeichnissperre, nur der Befund unter der Sperre gilt; neues MANIFEST atomar über `Manifest::create_fresh` (byte-gleich, kein Formatwechsel). Rot zuerst: `open_preflight_race` (3 Tests: Halbzustand nach Abbruch, verschlüsselter Store ohne Passphrase geöffnet, Open-Inventur übersprungen) und `parallel_open_drop_never_overlaps`. Geprüft: `nextest -p contextra-store` 603/603 (7 übersprungen), Race-Tests 50/50, Loom 2/2, 10/10, 1/1, `clippy -D warnings` und Zero-Panic `-F` grün, `tests/arch` nur die 3 fremden Altbefunde rot (ports, `d109`, `d94` Engine).
- 2026-12-10 Q2 (`SB-29`): Restore-Lücke nach Purge geschlossen. Befund (rot zuerst): Purge, Commit, Absturz ohne `close` ⇒ `restorable_views_seq = None`, Replay ab 0, WAL vor dem Schnitt gelöscht ⇒ Slots 0…35 fehlten still (`I-STO-8`). Lösung (a): Der WAL-Schnitt (`erase_wal_cut`) friert die Sichten wie ein normaler Flush ein (`ChainBase::from_manifest`, Delta seit `S`) und schreibt sie über `write_fused_artifacts` (jetzt `StoreDeps` + `StoreGate` statt `FlushCtx`); gesperrte Slots ohne Nutzdaten (`D-99`), kein Merge bei aktivem Gate. `FusedFlush` trägt damit Artefakte, `artifacts_seq = applied_seq`; kein neues Manifest-Format, kein Doppelanwenden (`T-SEG-2` grün). `ViewFreeze::Skip` entfällt (ohne Aufrufer). Altbestände mit Lücke bleiben unheilbar (Daten schon weg) und fallen wie bisher auf Replay zurück. (b) getrennte `applied_seq` verworfen: hätte das Manifest-Format geändert und die Sichten des Schnittbereichs trotzdem nicht gesichert. Tests: `T-SEG-4` (Crash nach Purge, Sichten ≡ Replay-Stand ohne Opfer, Restore aus Segmenten), `T-SEG-5` (`Restricted`-Auftrag, Flush, Crash: `vis` bleibt, Sperre wirkt, Nachbarn vollständig, Auftrag schließt ab; Rot-Probe ohne Gate-Laden), Crash-Zeilen `purge_flush_crash_after_segments_before_manifest` und `…_after_manifest_before_sync_dir`. Rot-Probe mit HEAD-Quellen: T-SEG-4 und beide Crash-Zeilen rot. 50/50 grün, Store-Suite 607/607, clippy `-D warnings` und Zero-Panic grün, Loom `loom_gate` 2/2, `loom_txn` 10/10. Hinweis: Eine SST-Waise des abgebrochenen Schnitts landet in `quarantine/` und blockiert `Sealed` bis Fristablauf (`D-91`, gewollt). `D-99`-Folge eingegrenzt: Ein `Restricted`-Auftrag kann das Gate nur über `Completed` verlassen (`Gated → Failed` unzulässig, `fail` ⇒ `Quarantined`, gate-aktiv); ein `Failed` aus `Gating` nach Gate-Installation ist nur bei vergiftetem Journal denkbar und dann nicht persistierbar.
- 2026-12-10 Übergabe: Queue-Stand Q0–Q2 erledigt, nächster Schritt **Q3 (⚠ Rückfrage zum `CSG2`-Layout vor jeder Änderung)**, danach Q4–Q12, Q13 blockiert (Altpfad-Aufrufer in Engine-Tests). Offen aus Q2: Altbestände mit Restore-Lücke nicht heilbar; SST-Waise eines abgebrochenen Purge-Flushs blockiert `Sealed` bis Fristablauf (`D-91`); Crash-Zeilen aus Q2 in die testkit-Crash-Matrix (Q12). Arbeitsstand, Reihenfolge, Stolpersteine (gemeinsamer Arbeitsbaum, Bau in HEAD-Kopie) und Hinweise in `UEBERGABE.md`.
