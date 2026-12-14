<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-store`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-store` (`crates/contextra-store`) |
| Ring/Klasse | 1 / B |
| Disposition | umbauen (WAL, LSM, Aktor, Löschkern) |
| Stand | 11.12.2026 16:11, `HEAD 744c63ce1`, Schritte 1–3 erledigt (Übergabe: `HANDOFF.md`) |
| Messbasis | `cargo test -p contextra-store --locked` mit **Rust 1.97.0** (die gepinnte 1.89.0 war nicht ladbar): 608 bestanden, 2 rot (§3). Target `fault` mit `--features fault-injection`: 19/19. Nicht ausgeführt: clippy, Loom, Fuzz, Benchmarks |
| Entscheidungen | D-63, D-67, D-83, D-86, D-89, D-90, D-91, D-92, D-98, D-99, D-102, D-149 |
| Befunde | `SB-19`, `SB-20`, `SB-22`, `SB-23`, `SB-24`, `SB-27`; Wurzel `RP-4`, `RP-7`, `RP-8`, `RP-9`, `RP-10` |
| SPEC | §4 R-1, R-4, R-5, R-10, §5, §6, §6.9, §10 |

Offene Wurzel-Rückfragen, die dieses Crate betreffen: **RF-1** (`store_format` 6 laut `spec/02` und `spec/03`, 7 im Code), **RF-7** (`sys`-API), **RF-9** (Verschlüsselungsumfang in der SPEC). Die Nutzerfreigabe der Store-Entscheidungen vom 10.12.2026 (Format 7, AEAD für abgeleitete Dateien, Cutover-Protokoll, Fehlervariante, `restore`-Port, redaktionelle Änderungen) steht im Protokoll; die SPEC ist bei Format 7 noch nicht nachgezogen.

## 2. Zweck und Abgrenzung

Einziger dauerhafter Schreibpfad: `MFW5`-WAL mit Aktor und Gruppen-Commit, LSM (MemTable, SST, Compaction), Manifest, Segmentcontainer `CSG2` für abgeleitete Sichten, Snapshot-Pins, Löschkern (Journal, Gate, Purge, Scanner), Sync-Fassade.

**Nicht Aufgabe:** Semantik der Sichten (BM25, HNSW, Ranking: `text`, `vector`, `engine`), Checkpoints (`checkpoint`), Schlüsselhülle (`crypto`), Plattform-I/O (`sys`).

## 3. Ist-Stand

Zählung am HEAD: 89 Dateien und 41 542 Zeilen in `src/`, 26 249 Zeilen `tests/`, 483 `pub`/`pub async`/`pub const fn`, 43 `pub mod` (grep). Größte Module: `lsm/actor.rs` (2 254), `txn/pins.rs` (1 934), `erasure/mod.rs` (1 902), `erasure/journal.rs` (1 900), `wal/mfw5.rs` (1 873), `txn/buffer.rs` (1 459).

| Fähigkeit | E | C | T | M | Anmerkung |
| --- | --- | --- | --- | --- | --- |
| `MFW5`, Aktor, ein Handle je Segment | ✔ | ✔ | ✔ | ✗ | `fsync`-Gate und `sync_data`-Frage offen |
| `CSG2`-Container, Delta-Flush, Kette ≤ 8 | ✔ | ✔ | ✔ | ✗ | Merge läuft inline im Flush |
| `CSG2`-Vektorlayout SQ8 + f32 | ✔ | ✔ | ✔ | – | v2, Schritt 3; Golden `csg2_v2_*` |
| Restore aus Segmenten (`restore(&FrozenViews)`) | ✔ | ◐ | ✔ | ✗ | voller Heap-Aufbau, kein mmap |
| GC abgeleiteter Dateien, `D-99` | ✔ | ✔ | ✔ | – | Open-Inventur kennt WAL und Quarantäne (Schritt 5); `T-GC-2` (Windows) offen |
| G3-Neuschreiben der Segmente, Leases | ✔ | ✔ | ✔ | – | `RESERVE` fehlt (`SB-20`) |
| Replay-Budget, Streaming | ✔ | ✔ | ✔ | ✔ | Stand 10.12.: 35 MiB RSS-Delta bei 256 MiB WAL |
| `keys.hdr`, AEAD abgeleiteter Dateien | ✔ | ✔ | ✔ | ✗ | SST-Metadaten Klartext (`SB-22`); Argon2id nicht gemessen |
| `compact` Phase B (`D-149`) | ✔ | ◐ | ✔ | – | Generation `g` bleibt liegen (`SB-24`) |
| RAM-Budget des Block-Cache | ✔ | ✔ | ✔ | ◐ | 25 % von `max_ram_mb` (SPEC §11), Schritt 2 |
| Altpfad entfernt | ✔ | ✗ | ✗ | – | `commit_internal`, `txn/buffer.rs` |
| API ≤ 250 `pub fn` | ✔ | ✗ | ✗ | – | 483 |

**Befunde dieser Revision:**

- **V-1 (erledigt 11.12., Schritt 3, Entscheidung Nutzer: feste Zeilenbreite) Layout-Widerspruch `CSG2`-Vektor.** `encode_csg2_vector` (`csg2.rs:453`) schreibt je Slot `slot | dim | len | f32…`. Es gibt keine SQ8-Region, keine feste Zeilenbreite und kein `has_vector`-Bitmap. Der Doku-Kommentar an `Csg2Kind::Vector` und der `vector`-Plan (dort „CSG2 hat SQ8 und f32“) nehmen das Gegenteil an. Folge: Zero-copy-Scan und `VectorSource::Segment` sind mit dem Ist-Format nicht baubar. Entscheidung vor `Q3` (Formatänderung, Rückfrage).
- **V-2 (erledigt 11.12., Schritt 2) `SB-19` bestätigt.** `lsm/recovery.rs:447` übergibt fest `64` MiB, `sstable/block_cache.rs:358` klemmt auf mindestens 512 MiB. `max_ram_mb` wirkt nicht.
- **V-3 (erledigt 11.12., Schritt 1) Zwei Tests messen prozessweite Größen** und waren im parallelen `cargo test` rot, einzeln 3 von 3 grün: `proc_resource_leaks::test_file_descriptor_leak_on_repeated_open_close` (Baseline 21, Ende 12: der Betrag der Differenz zählt auch **weniger** Deskriptoren als Leck) und `differential::…memory_pressure_large_values` (RSS aus `/proc/self/statm` bei parallelen Nachbartests). Beide gehören in die nextest-Gruppe `heavy` oder in einen Kindprozess.
- **V-4** Die 19 Tests des Targets `fault` laufen nur mit `--features fault-injection`; ein nacktes `cargo test` überspringt sie still.
- **V-5** `lsm/recovery.rs` hat 1 041 Zeilen, davon `open_full` ab Zeile 196 (rund 845 Zeilen). Sieben Konstruktoren (`recovery.rs:159–196`, `engine.rs:78–97`).

### SPEC-HO (Einarbeitung 14.12.2026)

Original: `docs/research/spec-haertung-optimierung.md` (informativ, Rang 7).

| Paket | E | C | T | M |
| --- | --- | --- | --- | --- |
| A4 (16) | ✔ | ✗ | ✗ | – |
| B4 (17, 18) | – (wartet auf Entscheidung) | ✗ | ✗ | – |
| C0, Fuzz (19) | ✔ | ✗ | ✗ | – |

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel |
| --- | --- | --- |
| intern | `types`, `ports`, `sys`, `crypto` | unverändert |
| extern | `ahash`, `bytes`, `blake3`, `crc32fast`, `parking_lot`, `twox-hash`, `serde`, `tokio`, `tokio-util`, `tracing`, `thiserror`, `rand` | `rand` prüfen (nur Temp-Namen und Nonce-Präfix?) |
| dev | `testkit`, `proptest`, `criterion`, `redb`, `tempfile`, `futures`, `libc`, `serde_json` | unverändert |
| Features | `test-hooks`, `memory-only-storage`, `fault-injection`, `docid-128` | `docid-128` entfällt mit `types` |

## 5. Zielarchitektur

```
open(LsmConfig, LsmOpenOptions)
  1 Verzeichnissperre  2 preflight (Format, keys.hdr)  3 Manifest ⇒ S, SegmentRef
  4 Segmente prüfen    5 applier.restore               6 WAL-Frames > S  7 Inventur  8 Aktorstart

submit_commit ─► Aktor ─► MFW5-Frame ─► 1× fsync ─► Applier ─► visible_seq
flush ─► freeze_delta(since,S) ─► CSG2-Deltas ─► ein Manifest-Eintrag(applied_seq=S) ─► GC
```

Zielschnitt der öffentlichen Typen:

```rust
pub struct LsmOpenOptions {
    pub applier: Option<Arc<dyn CommitApplier>>,
    pub merge_operator: Option<Arc<dyn MergeOperator>>,
    pub recovery_policy: RecoveryPolicy,
}
impl LsmStorage {
    pub async fn open(config: LsmConfig) -> Result<Self>;
    pub async fn open_with(config: LsmConfig, opts: LsmOpenOptions) -> Result<Self>;
}
```

`open_full` wird in die acht Phasen als private Funktionen mit eigenem Ein- und Ausgabetyp zerlegt, ohne Verhaltensänderung. Lock-Ränge bleiben nach R-5.

## 6. Datenformate und Persistenz

| Format | Stand | Regel |
| --- | --- | --- |
| `MFW5` | stabil, Golden vorhanden | nur nach Rückfrage |
| SST V5 | stabil, Golden vorhanden | Klartext-Index in verschlüsselten Stores: `SB-22`, Formatänderung |
| Manifest, `store_format` 7 | Code | SPEC sagt 6 (RF-1) |
| `CSG2` Version 1 | Writer, Proptest, Fuzz | **keine Golden-Fixtures**; V-1 vor dem Einfrieren entscheiden |
| `CSB1` (`actor_state`, `time_index`) | AEAD | ohne Golden |

Vorschlag zu V-1 (Entscheidung beim Nutzer): Vektor-Payload auf feste Zeilen umstellen: `has_vector`-Bitmap über `[slot_lo, slot_hi)`, dann SQ8-Region (`codes[dim] | scale:f32 | min:f32` je Slot), dann f32-Region. `ver` auf 2, Version 1 ⇒ `UnsupportedStoreVersion` (vor 1.0 keine Migration, `D-92`). Alternative: Ist-Layout als endgültig erklären, `vector` quantisiert beim Restore (kostet Kaltstartzeit, widerspricht dem Ziel B-7). Empfehlung: umstellen, solange kein Release Daten bindet.

Durability: jeder Pfad, der WAL-Segmente entfernt, sichert vorher die Sichten bis zum Schnitt als Segmente (`SB-29`, Test `T-SEG-4`).

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg |
| --- | --- | --- |
| `fsync`-EIO | `DurabilityOutcomeUnknown`, Aktor `Poisoned`, kein zweiter `fsync` | `T-OUT-1…4` |
| Folgegruppe scheitert vor Publikation der dauerhaften Vorgruppe | Soll: Vorgruppe erhält `Committed`. Ist: `DurabilityOutcomeUnknown` (`SB-23`) | Test fehlt |
| Schlüssel, Wert (15 MiB) oder Frame (64 MiB) über der Grenze | `Rejected(InvalidInput)` vor Budget, Katalog und `CommitSeq` | `SB-31`, `input_limits` |
| Alt-WAL mit nicht flushbarem Eintrag | `UnsupportedStoreVersion`, WAL unverändert | `sb31_legacy_wal_…` |
| Schreibbudget voll | Commit wartet bis 2 s (`write_deadline`) und weckt den Flush, dann `Overloaded` | `SB-32`, `backpressure` |
| Anfrage größer als der Schreibanteil | sofort `InvalidInput` | `SB-32` |
| ENOSPC bei Flush oder Compaction | `ReadOnlyDegraded`; Rückkehr ohne Neustart, sobald `erase_reserve_bytes` + `memtable_size_limit` frei sind (Prüfung alle 5 s) | `SB-33`, `enospc_recovery` |
| ENOSPC beim WAL-Anhang | Poison (weicht von `R-10` ab) | offen, `SB-37` |
| ENOSPC beim Purge | `Pending { blocker: NoSpace }`, nie `Sealed`; Reserve fehlt (`SB-20`) | `wps_erase_segments` |
| Segment beschädigt | `SegmentCorrupt { file, block }`, fail-closed | `T-SEG-3` |
| Replay über Budget | `ReplayBudgetExceeded { needed, limit }` | `T-APPLY-3` |
| Fremdes Format, verschlüsselt ohne `keys.hdr` | `UnsupportedStoreVersion`, Verzeichnis bitgleich | `T-ENC-2` |
| Abbruch der Aufrufer-Future | Schreiben, Anwenden, Publizieren laufen weiter | `commit_cancellation_atomicity` |

## 8. Invarianten und Garantiegrenzen

| ID | Aussage | Beleg |
| --- | --- | --- |
| I-STO-7 | Jede Datei gehört nach `open` und Flush zu genau einer Klasse (Manifested, Wal, Pending, Quarantine, Temp, Lock) | `T-INV-1` (Teilumfang) |
| I-STO-8 | Restore aus Segmenten plus Tail ≡ reines Replay | `T-SEG-1`, `T-SEG-4` |
| I-STO-9 | Kein Segment enthält Nutzbytes G1-gesperrter Slots | `T-GATE-1` |
| I-STO-10 | Σ Segmentbytes ≤ 2 × Live-Bytes | `T-GC-1` |
| I-STO-11 | Je Segment ≤ 1 Handle, je Batch ≤ 1 `fsync` | `T-WAL-1` (`open`-Zähler; `fsync`-Zähler offen) |
| I-STO-12 | Replay-Budgetverletzung ist ein Fehler, nie nur `warn!` | `T-APPLY-3` |
| I-STO-13 (neu) | Prozessspeicher des Block-Cache ≤ konfiguriertes Budget | `block_cache_respects_budget` (neu, rot) |

`I-STO-1…6` sind im Repo nicht definiert (`SB-27`); sie werden nicht erfunden. Garantiegrenzen: `delete` ist keine physische Löschung (`D-101`); Vektoren gelten als Klartext (`D-125`); SST-Schlüsselgrenzen sind trotz Verschlüsselung lesbar (`SB-22`).

SPEC-HO: Schritt 18 berührt die Recovery-Regeln `D-81`, `D-91`, `D-96` (Torn gegen sauberes Ende); Wächter `zero_tail_is_clean_eof`, Crash-Matrix und Fuzz-Ziel.

## 9. Öffentliche API

Soll-Fassade: `LsmStorage::{open, open_with, submit_commit, pin_current, watch_visible_seq, resolve_time_at, multi_get_at, scan_*, flush, close, health, open_report, erasure_kernel, file_leases, discard_quarantine, set_clock, set_metrics_sink}`, `LsmConfig`, `StoreEnv` und `RealFs` (Test-Naht), `StoreErasureKernel`, `StoreErasureConfig`, `BootReport`, `inspect_wal_dir`, `repair_wal_dir`. Alles andere wird `pub(crate)`. Obergrenze 250 mit sinkender Ratsche.

## 10. Umsetzungsschritte

### Vorrang: Rev. 14 (Produktspezifikation, 13.12.2026)

Diese Schritte gehen den übrigen Schritten in §10 vor (`D-168`, SPEC §11). Test zuerst. Offen ist, was nicht als erledigt markiert ist.

- **Phase 0.** Feature-Freeze (`D-155`): nur Fehlerbehebungen und Tests. Die offenen Refactoring-Schritte 4 und 7–15 ruhen.
- **Phase 0.** `PS-F13`: Zeitfenster in `t_flush_2_chain_merge_keeps_chain_le_8` beheben (Hintergrund-Merge darf zwischen Auflisten und Überschreiben keine Datei löschen). Abnahme: 50 Läufe grün. **Erledigt 13.12.2026.**
- **Phase 1.** `PS-F04`: `open` auf nicht existierendem Pfad (`a/b/c`) gelingt; `classify_filesystem`/`preflight` nach `create_dir_all` oder fehlendes Verzeichnis als leer behandeln, ohne bei Ablehnung etwas zu verändern. Test zuerst. **Erledigt 13.12.2026.**
- **Phase 4.** `D-158`: Quellendatensatz mit Status `aktiv | retired | purged` persistieren (PS §6.8). Neues Plattenformat: `store_format` erhöhen (`D-92`); vor Umsetzung Freigabe einholen.
- **Phase 5.** G-DUR: `kill -9`-Test und Loom in CI; Rückfall-Kriterien aus PS §6.1 messen.

Schritte 1–3, 5 und 6 sind erledigt (11.12.2026, §15, `HANDOFF.md`) und hier entfernt; die Nummern bleiben stabil.

Ein Schritt = ein Commit auf `main`. Test zuerst, rot aus dem genannten Grund. S ≤ 200, M ≤ 600, L ≤ 1 500 Zeilen. Abschluss je Schritt nach `CLAUDE.md` (fmt, beide clippy-Läufe, Tests `--locked`, bei Nebenläufigkeit ≥ 50 Läufe und Loom, Rot-Probe).

| Nr. | Wurzel | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Stopp |
| --- | --- | --- | --- | --- | --- | --- |
| 4 | P3.2/3 | `Q4`: Open ohne `scan_prefix` über Inhalte, mmap-Weitergabe, HNSW-Snapshot beim Restore, `T-13` mit Sichten | Zähler-VFS (rot: Zahl der Scans > 0 bzw. Volllesen) | Kaltstart 100k ≤ 1 s gemessen oder als offen geführt | L | Port-Änderung mit `ports` |
| 7 | P4 | `Q7`/`SB-20`: `RESERVE` anlegen, beim G3 nutzen und auffüllen | ENOSPC-Zeile erwartet Fortschritt aus der Reserve | nie `Sealed` ohne Nachweis | L | bei Abweichung von `D-98` |
| 8 | P3.4 | Rest von `Q8`: Messung `E-ST1` (Flush-Latenz mit und ohne Merge-Job) in `evidence/`; Job selbst erledigt (§15) | Messwert in `evidence/` (**erledigt 14.12.2026**) | S | – |
| 9 | RP-4 | `pub mod` auf `pub(crate)`, `dead_code` lesen; je Symbol löschen, `cfg(test)`, verdrahten oder begründen; Reste `SB-16` (`let _ =` in `actor.rs:916/1543`) | Ratsche `STORE_PUBLIC_MODULES` | 43 → Fassade nach §9; `cargo check --workspace --all-targets` ohne neue Brüche | M×3 | `capabilities.toml` unberührt |
| 10 | RP-7 | Leser auf `types`-Codec: `lsm/catalog_state`, `record`, `erasure/journal`, zuletzt `wal/mfw5` | Golden aus **altem** Code je Format | byte-identisch; WAL-Bench Abweichung ≤ 3 % | M je Format | `types`-Schritt 7 ✔ (11.12.2026, `contextra_types::codec`) |
| 11 | RP-8 | 9 Einträge `SYNC_AUSNAHMEN` einzeln auf `sys`; `RealFs` delegiert | Zähler „kein zweiter `fsync`“, Crash-Matrizen | Store ohne Ausnahme | M je Pfad | RF-7; nach `sys`-Schritt 6 |
| 12 | RP-10 | `LsmOpenOptions`, `open_full` in Phasen, Aliase löschen | Differenzialtest über Crash-Präfixe: gleicher `OpenReport`, gleiche Sichten | ein Einstieg | L | nach 4, 5 |
| 13 | RP-9 | Altpfad löschen: `txn/buffer.rs`, `commit_internal`, Schreibmethoden des Ports | Arch-Zähler Aufrufer außerhalb `store`/`testkit` = 0 | `TxBuffer` existiert nicht mehr; `loom_txn` grün | L | blockiert: 16 Treffer `begin_transaction` in Engine-Tests, `text`, `checkpoint` |
| 14 | P7.1 | API ≤ 250 | Zähltest (rot: 483) | grün | M | nach 9, 12, 13 |
| 15 | `Q10`, `Q11` | Vorlagen zu `SB-22` und `SB-24` | – | Entscheidung liegt vor | S | **nur Vorlage, kein Code** |
| 16 | SPEC-HO A4 | Aktor übernimmt und prüft die Generation aus `StagedOp::Retire` (`MFW5` `Retire` trägt `gen` bereits, `wal/mfw5.rs`; kein Formatwechsel). Umgesetzt nach `ports` Schritt 17 (**erledigt 14.12.2026**) | `retire_with_stale_generation_is_rejected` (grün) | `cargo test -p contextra-store --locked` | M | – |
| 17 | SPEC-HO B4/0 | Baseline messen: realer Pfad `write_wal_batch` (`lsm/actor.rs`) über `StoreIo`/`VfsFile`, wachsende Datei + `sync_all` gegen vorab gefüllte + `sync_data` (die frühere Messung lief über `io_seam/append_file.rs`, falscher Pfad). Nur Messung, kein Produktionscode | Bench in `wal_bench.rs` (**erledigt 14.12.2026**) | Ergebnis in `evidence/`, Faktor `2.58×` (5,46 ms → 2,11 ms) | S | Go/No-Go: wartet auf Entscheidung (Vorschlag der SPEC-HO: Faktor ≥ 1,3 auf ext4 ohne Rückschritt auf macOS `F_FULLFSYNC` und Windows, als Hypothese) |
| 18 | SPEC-HO B4 | Go nach `B4/0` (Faktor `2,58×`): schrittweise Null-Vorabfüllung (`1 MiB`-Chunks, explizite Nullen, kein `fallocate`) + `sync_data` innerhalb der Vorabfüllung (`sync_all` bei Wachstum), `inspect_frame_slice` wertet „Nullen bis EOF“ als `CleanEof` ohne Zähler, Streaming-Leser (`Mfw5SegmentStream`, `scan_segment_readonly`, `inspect_wal_dir`) prüfen Null-Tail bis EOF (**erledigt 14.12.2026**) | `zero_tail_is_clean_eof`, `zero_hole_followed_by_valid_frame_is_corruption` (grün) | Crash-Matrix und Fuzz aus Schritt 19 grün | L | – |
| 19 | SPEC-HO C | C0: vorhandene Loom-Tests (`loom_txn`, `loom_gate`, `loom_budget`) und die volle Testsuite einmal laufen lassen, Lücken benennen; Fuzz-Ziel für `inspect_frame_slice` | `fuzz_inspect_frame_slice` (**erledigt 14.12.2026**) | `loom_txn` (10/10), `loom_gate` (2/2), `loom_budget` (1/1), `loom_sync_facade` (1/1) grün; 60 s Fuzz 1,31 Mio. Läufe ohne Fund | M | keiner (Tests, mit D-155 vereinbar) |

Reihenfolge: 4 → 5 → 8; 7 unabhängig; 9 nach 7; 10 und 11 frei (6 erledigt); 12 bis 14 zuletzt.

## 11. Teststrategie

Property: Restore ≡ Replay, Live ≡ Replay über Insert/Retire/Cutover, Segment-Roundtrip. Crash-Matrix je Absturzpunkt (Flush, Purge, Cutover, `keys.hdr`), Restore-Tests mit `drop` ohne `close` (`close` verdeckt Lücken). Differenzial gegen `redb`. Fuzz: `MFW5`, SST, Manifest, `CSG2`. Loom `loom_gate`, `loom_txn`, `loom_sync_facade`. CI muss `fault` mit Feature ausführen (V-4).

## 12. Gates und Messungen

| Gate | Schwelle | Status am 11.12. |
| --- | --- | --- |
| `cargo test -p contextra-store --locked` | grün | V-3 behoben; `differential` und `proc_resource_leaks` 3× parallel grün |
| Target `fault` mit Feature | grün | 19/19 |
| `fsync` je Batch | ≤ 1 | nicht gemessen |
| Block-Cache im Budget | ≤ Budget | grün (`block_cache_respects_budget`) |
| `SYNC_AUSNAHMEN` Store | 9 → 0 | offen |
| `pub fn` | ≤ 250 | 483 |
| Kaltstart 100k, `open_close` ≤ 5 ms, `range_scan` ≤ 1,2 × `redb` | Ziel mit Messgate (`D-117`) | nicht gemessen |
| Replay-RSS | < 64 MiB | Stand 10.12.: grün |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| `CSG2` v1 friert ohne SQ8 ein | Migrationspflicht ab 1.0 | erledigt: v2 seit Schritt 3; v1-Segmente lehnt der Leser ab (Datenverzeichnisse vor dem 11.12. neu aufbauen) |
| Kleinerer Block-Cache verlangsamt Lesen | Bench-Regress | Budget-Default messen, Wert konfigurierbar |
| Codec-Umstellung ändert Bytes | Datenverlust | Golden aus altem Code, Revert je Format |
| Umstellung auf `sys` ändert `fsync`-Reihenfolge | Verlust bei Crash | Crash-Matrix zuerst, ein Pfad je Commit |
| Zerlegen von `open_full` | Recovery-Fehler | Differenzialtest, kein Verhaltenswechsel im selben Commit |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-vector` | Vektorlayout in `CSG2` (V-1); dortige Annahme „SQ8 vorhanden“ korrigieren | `crates/contextra-vector/PLAN.md` §14 |
| `contextra-engine` | `restore`, Altpfad-Aufrufer in Tests (Schritt 13) | `crates/contextra-engine/PLAN.md` §14 |
| `contextra-types` | Codec (Schritt 10; `types` Schritt 7 ✔: `ByteReader`, `ByteWriter`, `seal_crc`/`open_crc`, `CodecFault`; Abbildung per `map_err` auf `ContextraError`), `docid-128` entfernt | `crates/contextra-types/PLAN.md` §14 |
| `contextra-ports` | `CommitApplier`, Rückbau der Schreib-API | `crates/contextra-ports/PLAN.md` §14 |
| `contextra-sys` | Durable-Pfad (Schritt 11) | `crates/contextra-sys/PLAN.md` §14 |
| `contextra-crypto` | `keys.hdr`, `derive_file_key`, `SB-22` | `crates/contextra-crypto/PLAN.md` §14 |
| `contextra-checkpoint` | `file_leases()`, Schicht `Checkpoints` | `crates/contextra-checkpoint/PLAN.md` §14 |
| `contextra-text` | letzter Produktionsnutzer des Altpfads | `crates/contextra-text/PLAN.md` §14 |
| `contextra-testkit` | Crash-Matrix-Tabelle | `crates/contextra-testkit/PLAN.md` §14 |
| `contextra-ports` | SPEC-HO A4: Schritt 16 nach `ports` 17 | `crates/contextra-ports/PLAN.md` §14 |

## 15. Änderungsprotokoll

- 2026-12-13 Fehlerbehebung `PS-F06`: `close()` gibt die Verzeichnissperre frei, auch wenn noch Referenzen auf den Store leben (`lsm/lifetime.rs`, `release_lock`). `PS-F04` war mit `c2f89109f` bereits behoben (Test `ps_kernfehler::f04`).
- 2026-12-11 Schritt 8 (`Q8`, Job-Teil): Segment-Zusammenführung aus dem Flush gelöst. Neues Modul `lsm/ops/segment_merge.rs`: Schleife `run_merge_loop` (über `StoreSpawner`), ausgelöst nach jedem erfolgreichen Flush; schreibt ohne Sperre, committet unter `flush_mutex` per `replace_artifacts_entries` (kein neues Plattenformat), verwirft das neue Segment, wenn sich das Fenster geändert hat (Flush hängt nur an, Erase-Rewrite benennt um) oder ein Löschauftrag sperrt (`D-99`); Drosselung über `TokenBucket` mit `max_io_bytes_per_second`; alte Segmente über `PendingDelete`. Zähler `merged_segment_windows`/`failed_segment_merges`, Naht `set_segment_merge_paused`. `T-FLUSH-2` neu: pausierter Job → Kette wächst über 8, Zähler 0 (kein Merge im Flush-Pfad); `force_segment_merge` → ≤ 8, Sichten nach Reopen gleich. Store-Suite 615/615. Offen: Messung `E-ST1`; Loom und 50-Läufe-Wiederholung nicht gelaufen; Fehler im Job nur gezählt/geloggt (nächster Flush wiederholt), noch nicht in `health()`.
- 2026-12-11 Schritt 5 (`Q5`, vor Schritt 4 gezogen: Schritt 4 braucht Port-Änderungen in `ports`/`engine`, die `scan_prefix`-Aufrufe beim Open liegen in `contextra-engine`): Open-Inventur erweitert. WAL-Segmente unter `min_replay_seg_id` werden beim Öffnen entfernt (best-effort, Fehler nur geloggt, der nächste Flush wiederholt es; `recovery_pending_delete_ordering` fordert dieses Verhalten), `OpenReport.stale_wal_deleted` zählt erfolgreiche Löschungen. `quarantine/` und `wal.quarantine/` bleiben unangetastet (`D-91`), `OpenReport.quarantine_files` macht sie sichtbar. Tests `t_inv_1_open_removes_wal_segments_below_checkpoint`, `t_inv_1_open_reports_quarantine_files`. Rot-Probe nur über fehlende Felder (Kompilierfehler), keine Verhaltens-Rot-Probe. Offen: `T-GC-2` (Windows-`Weak`-Register), Quarantäne-Frist wird nur im Speicher ab erster Beobachtung gemessen (`quarantine_first_seen`) und beginnt nach Neustart neu (Befund für `docs/fehlerinventar.md`).

- 2026-12-11 Partnerschritt `sys` 6 (`RP-8` 8.3): `RealFs::sync_dir` delegiert an `contextra_sys::sync_dir`, kein eigenes `File::open(..).sync_all()` mehr; `NotFound` bleibt `ContextraError::NotFound`, Windows `UnsupportedOnPlatform` gilt als Erfolg (vorher scheiterte Windows am Öffnen des Verzeichnisses, `B-9`). Test `real_fs_sync_dir_delegates_and_keeps_notfound`. Vergiftung nach Verzeichnis-Sync-Fehler bleibt im Store bis Schritt 11 offen (`DurabilityState::sync_dir` steht in `sys` bereit). `SYNC_AUSNAHMEN` für `real_fs.rs` bleibt (`write_atomic_with`, `RealFsFile`).

- 2026-12-11 Schritt 6 (`Q6`/`SB-23`): Der Applier-Task verweigert Batches nur noch nach einem **eigenen** Anwendungsfehler (`apply_broken`, gesetzt bei `TimeIndex`- oder `apply_batch`-Verletzung), nicht mehr bei jedem Poison. Bereits per `fsync` dauerhafte Gruppen werden so `Committed` quittiert, auch wenn die Folgegruppe beim Append ausfällt. Test `durable_group_reports_committed_when_next_fails` (`tests/fault/group_commit_actor.rs`, blockierender Applier, deterministisch), rot ohne Korrektur (B: `DurabilityOutcomeUnknown`), 50× grün. `fsync`-Zähler nicht eingeführt (kein Bedarf für diese Korrektur; `sync_data` unverändert).

- 2026-12-11 Schritt 3, Nachtrag: SQ8-Parameter an `contextra-vector` (VEC-WP-20, Kalibrierung **je Vektor**) angeglichen, bevor Daten darauf liegen. Region 2 jetzt je Zeile `lo | step | csum | norm_sq` (16 B) mit denselben Formeln wie `flat.rs::quantize_into`; nicht endliche Werte werden abgelehnt. Die erst am selben Tag angelegten v2-Fixtures wurden einmalig neu erzeugt (kein Release, keine Daten). Fuzz 600 s, 9,3 Mio. Läufe, kein Fund; Abdeckung weiter 181 Kanten.

- 2026-12-11 Schritt 3 (V-1/`Q3`, Nutzerfreigabe für feste Zeilenbreite): `CSG2_VERSION` 1→2. Vektor-Nutzlast dicht über `[slot_lo, slot_hi)`: `has_vector`-Bitmap, SQ8-Parameter (`min`/`max` je Dimension), SQ8-Codes, f32-Region, je 64 B ausgerichtet (`VectorLayout`). Encoder lehnt gemischte Dimensionen und doppelte Slots ab; Decoder prüft Länge, Bitmap gegen `count` und Bits jenseits `rows`. v1-Segmente: `UnsupportedStoreVersion` (keine Migration, vor 1.0). Golden `csg2_v2_{vec,txt,vis}_{plain,aead}.csg` mit `CHECKSUMS.blake3`, Klartext-Schreiber byte-identisch geprüft. `fuzz_csg2_decode` 601 s, 1,16 Mio. Läufe, kein Fund; Abdeckung nur 181 Kanten (Footer-BLAKE3 blockt), Fuzzer mit gültigem Rahmen offen. Partner `contextra-vector` §14 angepasst.

- 2026-12-11 Schritt 2 (V-2/`SB-19`): `create_block_cache_with_shards` ohne 512-MiB-Boden und ohne 8-GiB-Deckel; Recovery übergibt 25 % von `max_ram_mb` (SPEC §11). Neu `BlockCache::capacity_bytes`, Test `block_cache_respects_budget`. `sstable_bench` vorher/nachher (3 s, Maschine parallel belastet, nur Hinweis): `point_lookup_with_cache` 1,50→1,27 µs, `multi_get_at_k10` 19,9→8,8 µs, `get_x10` 34,0→33,4 µs (Criterion meldet +23 % gegen eine verrauschte Basis). Baselines nicht geändert. Replay-RSS-Wachstum aus `SB-19` (offene L0-Reader) bleibt offen.

- 2026-12-11 Schritt 1 (V-3): `proc_resource_leaks` serialisiert alle Tests über `PROCESS_METRICS` (auch `t_replay_rss_1`, dessen Kindprozess Pipes hält); der FD-Assert zählt nur Zuwachs. `differential_redb_under_memory_pressure_large_values` führt den Proptest-Körper allein in einem Kindprozess aus. Grenzwerte unverändert. Unter nextest ohnehin je Test ein Prozess, keine Gruppenänderung nötig.

- 2026-12-11 (HEAD fefea00): Neufassung als Implementierungsspezifikation nach Wurzel-PLAN Rev. 2. Ist-Stand neu gezählt, Tests ausgeführt (Rust 1.97.0), Befunde V-1…V-5, Schritte 1…15 (ersetzen die offenen WPS/Q-Schritte; WPS-00…10 bleiben als Historie unten und im Fehlerinventar).

### Frühere Einträge (unverändert übernommen)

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
- 2026-12-10 Übergabe: Queue-Stand Q0–Q2 erledigt, nächster Schritt **Q3 (⚠ Rückfrage zum `CSG2`-Layout vor jeder Änderung)**, danach Q4–Q12, Q13 blockiert (Altpfad-Aufrufer in Engine-Tests). Offen aus Q2: Altbestände mit Restore-Lücke nicht heilbar; SST-Waise eines abgebrochenen Purge-Flushs blockiert `Sealed` bis Fristablauf (`D-91`); Crash-Zeilen aus Q2 in die testkit-Crash-Matrix (Q12). Arbeitsstand, Reihenfolge, Stolpersteine (gemeinsamer Arbeitsbaum, Bau in HEAD-Kopie) und Hinweise damals in `UEBERGABE.md`, heute in `HANDOFF.md`.

- 2026-12-11 Partnerschritt `types` 7 (`RP-7`): `contextra_types::codec` liegt vor (Fuzz 10 Min. grün). Schritt 10 ist entsperrt. Reihenfolge je Format: Golden aus dem **alten** Leser, dann Umstellung, `CodecFault` → `ContextraError` per `map_err`. `seal_crc` entspricht der Konvention `body ‖ crc32(body) LE` aus `catalog_state.rs`. Der Codec kennt nur `u8/u16/u32/u64` LE, `str_u16`, `bytes_u32`; andere Breiten (`i64`, `f32`, `u128`) über `u64_le().cast_signed()`, `f32::from_bits(u32_le)` bzw. zwei `u64_le`, nicht über Erweiterung von `types` (`pub fn`-Budget 150). Weitere Dateien mit handgebautem `from_le_bytes` (`csg2`, `segments`, `time_index`, `vis_table`, `sstable/*`, `manifest/*`, `erasure/pending`, `lsm/pins`, `lsm/validate`, `util`) sind nicht Teil von Schritt 10; Inventur offen, vor Aufnahme Rückfrage nach Größe.
- 2026-12-12 AP-0 (Gates): `fault` (20 Tests, `required-features`) lief in keinem CI-Job; `ci.yml` führt es jetzt als eigenen Schritt aus (Rot-Probe mit kaputtem Assert: 19 grün, 1 rot, Exit 101; lokal mit dem CI-Befehl, nicht auf GitHub). `T-REPLAY-RSS-1` war bei einem Test-Thread rot (`Messzeile fehlt`, `taskset -c 0`), die Marke wird jetzt innerhalb der Zeile gesucht, Grenzwert 64 MiB unverändert. Neuer Workflow `store-loom.yml`: Store-Loom bei PR und Push auf `main`, wenn `actor`, `txn`, `erasure` oder Loom-Ziele berührt sind. Loom lokal 1/1, 10/10, 2/2.
- 2026-12-12 AP-1 (`SB-31`): Grenzen in `src/limits.rs`; eine Prüfung in `admit_request` über die fertigen `WalOp`s samt abgeleiteter Schlüssel und exakter Frame-Größe. Neues Wert-Limit 15 MiB (Nutzerentscheidung; `MAX_VALUE_SIZE` war 128 MiB). Befund `SB-35` dabei: Werte knapp unter 16 MiB und darüber wurden committet, der Leser nimmt aber keine Blöcke > 16 MiB an, `flush` scheiterte dauerhaft. Alt-WALs mit Schlüssel > 65 535 B oder Wert über `MAX_STORED_VALUE_SIZE` werden beim Öffnen abgelehnt. Rot zuerst: 4 Tests in `input_limits`; Rot-Probe für den Alt-WAL-Test. Offen: `SB-36`. Partner `engine`: Werte > 15 MiB werden jetzt abgelehnt.
- 2026-12-12 AP-2 (`SB-32`): Die Budget-Reservierung liegt in `Mfw5PipelineHandle::submit`, außerhalb des Aktors, und wartet dort bis `write_deadline` (2 s, Konstante; Frist über `Clock`). Flush-Schwelle = min(`memtable_size_limit`, Schreibanteil/2). Verbucht wird der echte MemTable-Zuwachs statt der Schätzung (vorher blieb die Differenz für immer belegt); `purge_memtables` gibt jetzt auch das `BudgetLedger` frei. Das fest verdrahtete 5-ms-Sleep bei 24 % entfällt. Rot zuerst: 3 Tests in `backpressure`. `chaos_memory_pressure` Teil A verlangt jetzt, dass alle Commits unter Druck gelingen (vorher: `Overloaded`). Kein Mindestbudget beim Öffnen nötig, die Untergrenze 256 KiB bleibt. Offen: `write_deadline` ist nicht konfigurierbar; `health()` zeigt den Druck nicht (AP-4).
- 2026-12-12 AP-2, Nachtrag (`SB-32`): Das neue Loom-Modell `loom_budget` war rot: Zwischen `in_flight -= n` und `memtable += n` ließ das Ledger zu viel zu. Jetzt entscheidet ein Atomic `write_used` über die Zulassung; `in_flight` ist Anzeige. Läuft in `store-loom.yml`. Die Warteschleife in `submit` selbst hat kein Loom-Modell (Polling, kein verlorener Weckruf möglich).
- 2026-12-12 AP-3 (`SB-33`): `run_space_recovery` (`lsm/flush.rs`) läuft über den `StoreSpawner` und hebt `ReadOnlyDegraded` auf; die Flush-Schleife endet bei „Platte voll“ nicht mehr. Freier Platz kommt aus `StoreEnv::free_space` (neu, injizierbar). Rot zuerst: `enospc_recovery` (keine Prüfung). Der Manifest-Anhang rollt Teilschreibungen bereits zurück, Weiterschreiben ist deshalb sicher. Offen: `SB-37` (WAL-Anhang), `health()` (AP-4), `RESERVE` (AP-5).
- 2026-12-12 AP-4 (`SB-34`): `lsm/health.rs` führt je Ursache ein eigenes Bit; kein Erfolg überschreibt mehr den Fehler einer anderen Quelle. Neu: `StorageHealth::DiskFull` (`DEC-38`); Segment-Merge-Fehler erscheinen als `FlushFailing`, ENOSPC im Merge setzt `ReadOnlyDegraded` (`R-10`). Rot zuerst: 3 Tests (`erasure_kernel_e2e`, `enospc_recovery`, `wps_flush_delta`). Offen: Fehler der SSTable-Compaction-Schleife und Budgetdruck erscheinen nicht in `health()`. Partner `engine`: liest `health()` noch nicht.
- 2026-12-12 Übergabe: Paketstand AP-0…AP-14 und die offene Rückfrage zu `SB-37` (nicht ohne Zustimmung umsetzen) stehen in `HANDOFF.md` §0. Nächstes Paket: AP-5 (`RESERVE`, `SB-20`).
- 2026-12-13: Abschnitt „Vorrang: Rev. 14“ in §10 ergänzt (`docs/PRODUKTSPEZIFIKATION.md`); nur Planänderung, kein Code.
- 14.12.2026: Einarbeitung SPEC-HO (nur Plan, kein Code): neue Schritte 16–19, §3, §8, §14; „Vorrang: Rev. 14“ unverändert.
- 14.12.2026: Schritte 8 (`E-ST1`), 17 (`SPEC-HO B4/0`) und 19 (`SPEC-HO C0`) abgeschlossen: `fuzz_inspect_frame_slice` (`#[cfg(feature = "test-hooks")]`, 61 s / 1 313 372 Läufe ohne Fund), `wal_bench` `MFW5_VfsFile_Sync_Baseline` (ext4: 5,46 ms → 2,11 ms, Faktor `2,58×`) und `E_ST1_Flush_Latency` (86,7 ms vs. 90,4 ms) in `evidence/2026-12-14-store-b4-0-and-e-st1/REPORT.md` dokumentiert, Dead-Code in `lsm/actor.rs` (`prepare_segment_rotation` ungenutzter Parameter, redundantes `need_header`) bereinigt.
- 14.12.2026: Schritte 16 (`SPEC-HO A4`) und 18 (`SPEC-HO B4`, Go nach `2,58×` in `B4/0`) umgesetzt: `StagedOp::Retire` trägt `gen: GenerationId` (`ports` 17, `engine`-Aufrufer angepasst), `lsm/actor.rs` reicht `gen` direkt in `WalOp::Retire` durch (`retire_with_stale_generation_is_rejected` grün). `write_wal_batch` nutzt schrittweise `1 MiB`-Null-Vorabfüllung (ohne `fallocate`) + `sync_data` innerhalb der Vorabfüllung; `inspect_frame_slice` und alle Streaming-/Inspektionsleser (`Mfw5SegmentStream`, `scan_segment_readonly`, `inspect_wal_dir`) werten Nullen bis EOF als `CleanEof` ohne Zähler (`zero_tail_is_clean_eof` und `zero_hole_followed_by_valid_frame_is_corruption` grün).
- 14.12.2026 Partnerstand `sys` (F-1…F-10, ES-1…ES-10), relevant für Schritt 11: `DurableFile` sperrt sich jetzt auch nach einem fehlgeschlagenen `write_all` (z. B. `ENOSPC`), nicht nur nach `fsync`; der WAL-Pfad darf das Handle dann nicht weiterverwenden (`ReadOnlyDegraded`, R-10). `AtomicFileWriter::commit` verweigert nach Schreibfehlern. `DurableFile`, `durable_flush_file`, `write_all_durable`, `atomic_rename_durable` bleiben als Bausteine. Entfernt: `reopen_and_dup2`, `fsmeta`, `map` (hier ungenutzt). Windows (nur Cross-`clippy`): `available_space` liefert `Err` statt `u64::MAX`, die ACL-Prüfung akzeptiert nur Allow-Einträge. Keine Codeänderung in `store` nötig.

- 14.12.2026 (Partnerstand `contextra-vector`, Entscheidung `E-3`): `VSEG` v2 ist gestrichen; `CSG2` (`store/src/csg2.rs`) bleibt das einzige Plattenformat für Vektorsegmente. `contextra-vector` liefert dafür `VectorWriter::freeze(skip: &RoaringBitmap) -> FrozenVectors` (streaming ohne G1-gesperrte Slots) und `VectorWriter::from_frozen(config, entries)` für den Kaltstart ohne HNSW-Neuaufbau.
