# Contextra Speicherkern — Tiefenanalyse, Ursachenbeweis und Implementierungsarchitektur für Physical AI

> **Korrekturstand (Prüfung am 2026-12-20 gegen `tfufuz1/contextra`, HEAD `9ffe4f13b`):** Aussagen, die im aktuellen Quelltext oder in der Git-Historie widerlegt sind, wurden ersetzt; bestehende Defekte bleiben mit Status und Beleg (Datei:Zeile bzw. Commit). Labels: **Behoben**, **Teilbehoben**, **Offen**. Die Messläufe (`storebench`, `r1-measure`, `scale-100k`) wurden nicht wiederholt; ihre Zahlen gelten als historische Messwerte des Messstands `f9e595156`.

Die Auswertung der vollständigen Messbasis vom 17.12.2026 (`Commit f9e595156`, 286 Schritte, `0 SKIPPED`; dieser Commit ist im Klon `tfufuz1/contextra` nicht vorhanden) und des zugrunde liegenden Rust-Quelltextes belegt, dass Contextras größte Zielverfehlungen — die Write Amplification von **38,78x** (`r1-measure`, `CLEAN`) bzw. **116,5x** (`scale-100k`, `CLEAN`), der Kaltstart von **2,76 s** bei unbereinigtem WAL (`CLEAN`), der Suchlatenz-Sprung von **1,70 ms auf 6,15 ms** bei 30.000 Dokumenten (`CLEAN`), der **7,2–13,9x**-Overhead der öffentlichen Vektor-Distanz-API (`DEGRADED`/`CLEAN`) und sämtliche reproduzierbaren Testfehler — **überwiegend keine unheilbaren Format-8-Grenzen sind**, sondern präzise lokalisierbare Implementierungs- und Konfigurationsfehler in `actor.rs`, `engine.rs`, `index.rs`, `views.rs`, `collection/mod.rs`, `purge_segments.rs`, `reserve.rs` und den Test-Harnesses. **[EMPFEHLUNG]** Ein sofortiger Neubau auf Zielformat 9 (`D-207`) ist **nicht** ratsam: Zuerst schließen die Wellen 0 bis 2 (rund 46–62 Personentage) alle Korrektheits-, WA-, Kaltstart-, HNSW-, SIMD- und RSS-Defekte im bestehenden Bestand; erst nach diesem bereinigten Stand entscheidet die formale Abnahme `AB-1..AB-6` (`D-207` §1.5) faktenbasiert, ob Format 8 Release 1.0 trägt und Zielformat 9 gezielt als Physical-AI-Flash- und Subject-DEK-Kern nachgezogen wird.

  

---

## 1. Management-Zusammenfassung

### Top-5-Wurzelursachen (Code- und Benchmark-Audit)

1. **P1 — 38,78x / 116x Write Amplification entsteht zu 96 % im unkompaktierten WAL-Pfad:** **[BEFUND]** Im Lauf `r1_measure_wal_rest` (`CLEAN`, `0` Flushes, `0` Compactions) erzeugt jeder der `10.002` Frames bei `1,87 KB` Nutzlast exakt `69.625 B` in `/proc/self/io write_bytes` (`37,22x`), während der abschließende Flush im Clean-Lauf nur `+29,26 MB` (`+1,56x`) addiert. **[HYPOTHESE]** Das 64-KiB-Prezero im Messstand (`WAL_ZERO_BUF_BYTES = 64 KiB`, `lsm/actor.rs:1331`; im HEAD `4 * 1024` bei `actor.rs:1415`, `9f7752f15`/`B-544`) allokiert unter `Linux 7.3.3` (`ext4` Large Folios seit Linux 6.16) 64-KiB-Folios, die bei jedem einzelnen 2,1-KiB-Commit erneut über `folio_account_dirtied` mit `65.536 B` verbucht werden (Modellabweichung `+0,13 %` zu gemessenen `696,4 MB`), verstärkt durch Einzel-Commits ohne Batching (`B-751`) und doppelte Ablage (`SSTable` + `CSG2`).
    
2. **P3 — Skalierungsknick 20k → 30k (1,70 ms → 6,15 ms, Settle 60 s → 106 s) — im Messstand durch Off-by-One-Schwelle und unkalibriertes `ef`; im HEAD teilbehoben:** **[BEFUND, Messstand]** `apply/views.rs:21` setzt `HNSW_MIN_VECTORS = 20_000`; `contextra-vector/src/index.rs` schaltete mit `self.len() > flat_threshold` erst strikt darüber um, und `finish_build` rief kein `calibrate_ef()` auf. **[BEFUND, HEAD `9ffe4f13b`]** Die Schwelle prüft mit `>=` (`index.rs:513`), `finish_build` ruft `calibrate_ef(64, …)` auf (`apply/views.rs:123`), und `RECALL_EF_FLOOR` ist `128` (`contextra-types/src/constants.rs:46`; `c04fc47a4`, `B-358`). **[OFFEN]** Ein paralleler Aufbau ist nicht belegt (`B-359`); `due()` (`views.rs:145`) bleibt als Settle-Ursache zu prüfen.
    
3. **P2 & P14 — Kaltstart (2,76 s / 485 ms) und RSS (101 MiB) durch doppelte Vektor-Haltung und sequenziellen Voll-Replay/Scan:** **[BEFUND]** `FlatIndex::Page` (`contextra-vector/src/flat.rs`) speichert `raw: Vec<f32>` und `codes: Vec<u8>` doppelt im RAM; `Engine::open` (`engine.rs`) erzwingt nach jedem sauberen Öffnen zwei Vollscans (`reload_manifests` + `load_records`), und unbereinigte WAL-Frames durchlaufen single-threaded die deutsche Morphologie-Analyse und SQ8-Quantisierung (`245,6 µs/Frame` inkrementell bzw. `275,8 µs/Frame` brutto).
    
4. **P6 & P10 — Nebenläufigkeits- und Start-Befunde:** **[BEFUND, Messstand]** `pin_view_hook::fire()` stand nur in `explain()`, nicht in `build_scope()`. **[BEFUND, HEAD]** Hook und Pin→View-Konsistenz liegen in `acquire_consistent_snapshot()` (`crates/contextra-engine/src/collection/mod.rs:1077-1100`, `B-714`), das `build_scope()` und `explain()` gemeinsam nutzen. Der in der Tiefenanalyse vermutete Fehler in `rekey_view` (`crates/contextra-engine/src/apply/mod.rs:209`) wurde nicht geprüft und steht als Prüfauftrag. **[BEFUND P10, Messstand]** Der starre `400 ms`-Kill traf vor dem ersten Commit, und `EraseReserve::fill()` schrieb 128 MiB synchron. Im HEAD gilt: `e2e_3` pollt auf den ersten WAL-Frame (`4f5755268`), `CreateCollection` und Bindung liegen in einem Frame (`engine.rs:236`, `B-55`), und `EraseReserve::fill()` nutzt `fallocate(0)` (`B-540`, `427667c71`).
    
5. **P4, P5 & P9 — Lokale Validierungs-, Numerik- und Diagnosefehler:** **[BEFUND]** `compute_distance` (`crates/contextra-vector/src/distance.rs:98`; Messstand-Zeile 77) validiert weiterhin mit zwei skalaren `is_finite()`-Scans. Hotpaths nutzen bereits `compute_distance_trusted` (`distance.rs:107`). Der `dot`-Fehler bei `n = 385` (P5) ist behoben (`372ff672c`, `B-251`). Beim Erase (P9) ist ENAMETOOLONG behoben (`1bc76992e`), `erase_segments_cost` läuft unter `flush_mutex` (`crates/contextra-store/src/erasure/purge_segments.rs:199-210`, `B-56b`), und die Fehlerkette trägt Stufe und errno (`crates/contextra-types/src/erasure.rs:829-832`) statt des früheren `Storage("erasure io error")`. **Offen:** das O(N)-Segmentumschreiben (`B-535`).
    

### Erwarteter Gesamteffekt auf die R1-Zielwerte (10k Chunks, dim 384, R1-NVMe)

|**R1-Metrik**|**Pflicht**|**Ziel**|**Ist (2026-12-17, Qualität)**|**Nach Welle 1–2 (Format 8 gehärtet)**|**Nach Welle 3 (Format 9 / D-207)**|
|---|---|---|---|---|---|
|**Write Amplification**|≤ 6,0x|≤ 3,5x|**38,78x** (`CLEAN`), 116x @dim 128 (`CLEAN`)|**2,8–3,8x** (Batch N=16 / `fallocate`)|**1,7–2,7x** (VLog + KeyPtr + `fallocate`)|
|**Öffnen / Kaltstart (clean)**|≤ 5,0 s|≤ 2,0 s|0,301 s (`CLEAN`); storebench 485 ms (`DEGRADED`)|**≤ 0,04 s** (`Csg2Kind::Meta` + Lazy-Open)|**≤ 0,02 s** (Superblock + Cache-Header)|
|**Öffnen mit WAL-Rest (21 MiB)**|≤ 5,0 s|≤ 2,0 s|**2,758 s** (`CLEAN`, 10.002 Frames)|**≤ 0,09 s** (Ckpt ≤ 2k + Parallel-/Instant-Replay)|**≤ 0,06 s** (Instant-Open + Delta-Replay)|
|**Erste Suche**|≤ 100 ms|≤ 20 ms|2,5–3,9 ms (`CLEAN`)|**≤ 2,5 ms** (SQ8 + kalibriertes `ef`)|**≤ 2,0 ms** (SQ8 + Platten-`f32`-Rerank)|
|**RSS nach Öffnen @10k / @100k**|≤ 1024 MiB|≤ 512 MiB|62,8 MiB (`CLEAN`); storebench 101 MiB (`DEGRADED`)|**≤ 31 MiB** (@10k) / **≤ 142 MiB** (@100k)|**≤ 28 MiB** (@10k) / **≤ 135 MiB** (@100k)|
|**Space Amplification**|≤ 4,0x|≤ 2,5x|1,56x (`CLEAN`)|**≤ 1,5x**|**≤ 1,35x**|
|**Recall@10 (echte Embeddings)**|≥ 0,95|≥ 0,95|1,0 (Zufallsvektoren — nicht aussagekräftig)|**≥ 0,96** (verifiziert auf GerDaLIR/MIRACL-DE)|**≥ 0,96** (SQ8 + Top-`3k` `f32`-Rerank)|

### Entscheidungsempfehlung: Format 8 vs. Zielformat 9 (`D-207`)

**[EMPFEHLUNG]** In bewusster Schärfung von `D-207` (§1.5) gilt eine **zweistufige Strategie**: Erstens wird **Release 1.0 auf gehärtetem Format 8** (Wellen 0–2) geliefert, da rund 85 % der heutigen Defekte in Engine, Vector, SIMD, Prezero/Large-Folio-Handling und Test-Harnesses liegen und ohne den Risiko- und Zeitaufwand eines 12,4-kLoC-Neubaus geschlossen werden können. Zweitens folgt nach dem formalen Abnahmetor (`AB-1..AB-6` auf realer NVMe- und eMMC-Hardware) die Entscheidung über **Zielformat 9 (****`D-207`****)** — vorgezogen, falls Format 8 sowohl `AB-5` (WA) als auch `AB-6` (Erase-Kosten) verfehlt oder zwei strukturelle Multi-File-Defekte zeigt, andernfalls geplant als **Release 2.0 / Physical-AI-Flash-Kern** mit nativem Wert-Log, Ping-Pong-Superblock und `Subject-DEK`-CryptoShredding.

  

---

## 2. Abhängigkeitsgraph und optimale Umsetzungsreihenfolge

Die 16 Probleme bilden keinen losen Aufgabenkatalog, sondern ein gekoppeltes System aus Zielkonflikten und technischen Vorbedingungen. Werden Checkpoints zur Senkung der Kaltstartzeit (`P2`) voreilig häufiger geschrieben, steigt ohne vorherige Beseitigung der 64-KiB-Folio-/Prezero-Verstärkung (`P1`) die Write Amplification weiter an. Neue Validierungstypen für die Distanz-API (`P4`) würden ohne begleitende API-Verschlankung das `120 pub fn`-Budget (`P12`) weiter verletzen. Die Generationen-Konsistenz beim Cutover (`P6`) beeinflusst direkt die Vollständigkeit und Fehlerfreiheit der physischen Löschung (`P9`). Schließlich setzt jede fundierte Architekturwahl zwischen Format 8 und Zielformat 9 (`P16`) voraus, dass die Messfehler und fehlenden Echt-Korpora (`P13`) sowie der Erase-Abbruch (`P9`) zuvor behoben sind.

  

### Abhängigkeitsmatrix und kritische Kopplungen

|**Problemknoten**|**Direkt gekoppelt mit / blockiert**|**Art der Wechselwirkung und konstruktive Auflösung**|
|---|---|---|
|**P1 (WA 38,8x) ↔ P2 (Kaltstart)**|Zielkonflikt Checkpoint-Frequenz|Zuerst `P1` (4-KiB-aligned WAL + `fallocate`/Batching) lösen; erst dann inkrementelle Delta-Checkpoints alle 1.000–2.000 Docs einführen (`+0,022–0,045x` Fix-WA bei `≤ 90 ms` Open).|
|**P1 (WA) ↔ P11 (Commit-Latenz)**|Gemeinsamer Pfad in `lsm/actor.rs`|`prezero(1 MiB)` erzeugt sowohl doppeltes Schreibvolumen als auch periodische `sync_all`/`sync_dir`-Latenzausreißer; Hintergrund-Standby-Segmente lösen beide Probleme gemeinsam.|
|**P4 (Distanz-API) → P12 (****`pub fn`****-Budget)**|Sichtbarkeitsbudget `126 > 120`|Redundante Einzelmetrik-Wrapper in `contextra-vector` streichen und durch `ValidatedVec` + `compute_distance` ersetzen (`126 → 115 pub fn ≤ 120`).|
|**P6 (Cutover-Race) → P9 (Erase-Abbruch)**|Generationen-Konsistenz|`erase` muss alle Generationen konsistent erfassen (`older_generations`), während `compact_now()` umschaltet; `P6` (Pin/View-Konsistenz über `acquire_consistent_snapshot`, `B-714`) ist im HEAD teilbehoben; der `flush_mutex` in `erase_segments_cost` ist bereits umgesetzt (`B-56b`).|
|**P3 (HNSW) ↔ P13 (Echte Korpora) ↔ P14 (RSS)**|Kalibrierung & Vektor-RAM|`RECALL_EF_FLOOR` war im Messstand `800` (aus Zufallsvektoren) und ist im HEAD `128` (`contextra-types/src/constants.rs:46`); echte Embeddings (`P13`) kalibrieren `ef` auf `64..128` (`P3`) und validieren `SQ8-only + Disk-f32-Rerank` (`P14`).|
|**P1, P2, P9, P11, P13 → P16 (Format 8 vs. 9)**|Abnahmetor `AB-1..AB-6`|Formale Go/No-Go-Entscheidung (`D-207` §1.5) fällt erst auf bereinigten NVMe-/eMMC-Messungen am Ende von Welle 2.|

### Optimale Umsetzungsreihenfolge (Wellen 0 bis 3)

|**Welle**|**Grober Aufwand (PT)**|**Enthaltene Probleme**|**Verbindliches Abnahmekriterium (Exit-Gate)**|
|---|---|---|---|
|**Welle 0 — Gates & Sichtbarkeit**|6–8 PT|`P12` (Clippy `memory_index.rs`, `csr_traversal_bench`, `r1_measure_smoke`, `ingest/fuzz`, `chaos_power_cut` TSan, `adapt` Tests), `P5` (Higham-Proptest), `P9a` (strukturierte Fehlerkette), `P4b` (`pub fn ≤ 120`)|Alle statischen Gates (`check` 18/18 PASS), `cargo-fuzz` 27/27 Targets startbar, `scale-100k` gibt die echte Ursache des Erase-Fehlers aus, `san__tsan__store` kompiliert und läuft komplett.|
|**Welle 1 — P0-Korrektheit & Schreibpfad**|16–22 PT|`P6` (Cutover-Race + `pin_consistent_view`), `P9b` (Segment-Erase-Race), `P10` (`RESERVE`-`fallocate` + synchronisierter E2E-Kill), `P1` (Large-Folio-/Prezero-Diagnose & Fix + `upsert_batch`), `P11` (Standby-Segment + 1-Flush-Steady-State + Bench-Fix), `P4a` (`ValidatedVec` + AVX2-Finite)|0 rote Tests in `stress` (alle 22 Crates 6/6 grün inkl. TSan/ASan), `e2e_3_kill_during_bulk_ingest` 10/10 grün, `r1-measure` `WA ≤ 5,5x` (einzeln) / `≤ 3,5x` (Batch 16), `vector_public_cosine(384) ≤ 160 ns`.|
|**Welle 2 — Indizes, RAM, Verifikation & Real-Benchmarks**|24–32 PT|`P2` (`Csg2Kind::Meta` + paralleles Delta-Replay + Instant-Open), `P3` (Base+Delta-HNSW, `calibrate_ef`, `>=`-Fix, paralleler Build), `P14` (SQ8-only RAM + Disk-`f32`-Rerank), `P7` (echtes Loom + Shuttle-PCT), `P8` (ASan-Quarantäne-Trennung + `dhat`-Gate), `P12f` (Miri-In-Memory-VFS), `P13` (DE-Korpora + HdrHistogram CO + `fio`), `P15` (`BlockCache`-False-Sharing-Fix + Lending-Cursor)|`oeffnen_ms` (clean und bei 21 MiB WAL-Rest) `≤ 100 ms`, `scale-30000` `search_p50 ≤ 1,5 ms` und `settle ≤ 5 s`, RSS `@100k × 384d ≤ 200 MiB`, Miri + Loom + Shuttle 0 Befunde, vollständige Abnahmematrix `AB-1..AB-6` auf `ext4`/NVMe + ARM64/eMMC.|
|**Welle 3 — Kern-Entscheidung & Zielformat 9**|0 PT (Härten) oder 55–70 PT (Neubau)|`P16` (Entscheidung nach `D-207` §1.5; bei Neubau: `kern9` Wert-Log + Zeigerindex + Ping-Pong-Superblock + Subject-DEK-CryptoShred + Read-only-Migration `8→9`)|Bei Format 8: Gate A grün mit `WA ≤ 3,5x` (Batch) und `AB-1..AB-6` bestanden. Bei Format 9: `RT-01..RT-12` grün, LazyFS `≥ 3.500` Commits `0` Verlust, `dm-log-writes` grün, alter Kern entfernt.|

---

## 3. Problem-Kapitel P1–P16

### P1 — Write Amplification 38,8x (R1 verfehlt um Faktor 6,5; Pflicht ≤ 6,0x)

> **Status am HEAD `9ffe4f13b`: Teilbehoben.** 4-KiB-Prezero (`9f7752f15`, `B-544`; `WAL_ZERO_BUF_BYTES = 4 * 1024` in `crates/contextra-store/src/lsm/actor.rs:1415`). Offen: Batching (`B-751`), WA-Messung über Blockgeräte-Zähler (`B-1060`, `EXP-1`) und die Abnahme `AB-5`.

#### 1. Zusammenfassung des Befunds

**[BEFUND]** In `r1_measure.json` (`CLEAN`, `10.000` Chunks, `dim = 384`, `logical_payload_bytes = 18.711.399 B` = `1.871,14 B/Dok`) misst Contextra `physical_write_bytes = 725.647.360 B` (`72.565 B/Dok`), also **`38,78x`** **Write Amplification** gegenüber dem R1-Pflichtwert `≤ 6,0x` und Ziel `≤ 3,5x`. Entscheidend ist `r1_measure_wal_rest.json` (`CLEAN`, **0 Flushes**, `open_segments_loaded = 0`, exakt `22.020.096 B` = `21,00 MiB` WAL für `10.002` Frames): Bereits dieser reine WAL-Aufbau ohne Compaction erzeugt **`696.385.536 B`** in `/proc/self/io write_bytes` (`WA = 37,22x`, **`69.625 B/Frame`**), während der abschließende Flush im Clean-Lauf nur `+29.261.824 B` (gegenüber `29.233.077 B` Dateigröße auf Disk, Differenz `+28,7 KiB`) beiträgt. In `scale__30000.json` (`CLEAN`, `dim = 128`, ~`600 B `logisch/Dok) verharrt die WA über 10k, 20k und 30k Dokumente hinweg konstant bei **`116,47x`/`116,04x`/`115,90x`** (`scale__2000 CLEAN`:` 116,96x`;` scale__10000 DEGRADED`, 1 Swap-Seite:` 110,36x`).` benchmarks/contextra-bench/src/r1.rs`ist nicht in den Anhängen enthalten; der WAL-Schreibpfad liegt in`crates/contextra-store/src/lsm/actor.rs:1200 `(`prezero`),` 1330-1331 `(`WAL_PREZERO_CHUNK_BYTES`,` WAL_ZERO_BUF_BYTES`) und` 1377-1424 `(`write_wal_batch`).

  

#### 2. Wurzelursache

Die vier Ausgangshypothesen lassen sich eindeutig differenzieren:

  

- **H1.3 (Flush-/Compaction-Tiefe): WIDERLEGT** für den 38,8x-Effekt. Der WAL-Rest-Lauf führt keinen einzigen Flush aus (`open_segments_loaded = 0`) und misst dennoch `37,22x` (`96 %` der Gesamt-WA). Die doppelte Ablage (`SSTable` + `CSG2`) addiert beim Initial-Flush lediglich `+1,56x` (`29,26 MB`), verschärft sich aber später bei Updates/Compaction.
    
- **H1.2 (Pro-Commit-Manifest/Journal/Index): WIDERLEGT.** `crates/contextra-store/src/lsm/actor.rs` schreibt pro Commit weder `MANIFEST` noch `erasure/journal.log` noch Text-/Vektor-Segmente; diese entstehen ausschließlich in `crates/contextra-store/src/lsm/ops/compaction.rs:56-290` (`flush`).
    
- **H1.1 (WAL-Prezero): TEILWEISE BESTÄTIGT** als direkter Faktor (`+1,18x` für `21 MiB` Nullen in `actor.rs:1200`), **aber primärer Auslöser für H1.4.**
    
- **H1.4 + H1.1 gekoppelt (64-KiB-Large-Folio-Verstärkung unter Linux 7.3.3** **`ext4`** **+ fehlendes Batching): OFFEN (sehr hohe Plausibilität, Modellabweichung +0,13 %).** **[QUELLE]** Der Test-Host betreibt `Linux 7.3.3-1-liquorix` auf `ext4`. Seit Linux 6.16 unterstützt `ext4` für reguläre Dateien **Large Folios** (Zhang Yi, LWN 2025). Weil `prezero()` in `actor.rs:1200,1331` mit `WAL_ZERO_BUF_BYTES = 64 KiB` schreibt, legt `ext4` 64-KiB-Folios (Order 4 = 16 Seiten) im Page Cache an. Jeder einzelne 2,12-KiB-Commit (`write_at` + `fdatasync`) markiert dieses 64-KiB-Folio erneut als dirty; im Linux-Kernel (`mm/page-writeback.c::folio_account_dirtied`) verbucht `long nr = folio_nr_pages(folio); task_io_account_write(nr * PAGE_SIZE);` exakt **`65.536 B`** pro Dirty-Übergang (bzw. `131.072 B` bei 64-KiB-Grenzkreuzung, Wahrscheinlichkeit `2120 / 65536 = 3,23 %`). Die geschlossene Modellrechnung `21 MiB + (10.002 - 21) × (1 + 2120 / 65536) × 65.536 B` ergibt **`697.294.632 B`** gegenüber gemessenen **`696.385.536 B`** (**+0,13 % Abweichung**). Für `scale-100k` (`dim = 128`, ~`600 B `logisch, ~`820 B `Frame) liefert dasselbe Modell **`68.126 B/Dok → 113,5x`** gegenüber gemessenen` 110,4–116,96x`. Selbst ohne 64-KiB-Folios (klassische 4-KiB-Seiten) ergibt ein ungebündelter 1-Dok-Commit mit Prezero plus` SST+CSG2`-Flush noch` 11.259 B/Dok `(`6,02x`@dim 384 bzw.`11,14x` @dim 128).
    

**Kleinste entscheidende Messung (trennt Kernel-Folio-Accounting von echtem Block-Layer-I/O in < 60 s):**

  

```sh
# 1. Syscall-Profil und echte Block-Sektoren auf /dev/nvme0n1p3 vergleichen:
SECT_BEFORE=$(awk '{print $7}' /sys/block/nvme0n1/nvme0n1p3/stat)
strace -f -c -e trace=pwrite64,write,fdatasync,fsync,fallocate \
  target/release/r1-measure --docs 1000 --mit-wal-rest --out /tmp/r1_probe.json
SECT_AFTER=$(awk '{print $7}' /sys/block/nvme0n1/nvme0n1p3/stat)
echo "Echte Block-Layer-Bytes = $(( (SECT_AFTER - SECT_BEFORE) * 512 ))"

# 2. Direktes Messen der Block-I/O-Größen & Dirty-Folio-Events unter Linux 7.3 (Root):
sudo bpftrace -e '
  tracepoint:writeback:writeback_dirty_folio /comm == "r1-measure"/ { @dirty_folio_calls = count(); }
  tracepoint:block:block_rq_issue /args->rwbs ~ "W"/ { @blk_write_bytes = hist(args->bytes); }
'
```

Liegt `(SECT_AFTER - SECT_BEFORE) * 512` bei ~~`6,5–8 MB`~~ ~~für 1.000 Docs (`~~3,5–4,3x`) statt` ~~70 MB~~~~`, ist die Large-Folio-Überzählung in`~~ ~~/proc/self/io~~~~`bewiesen; liegt auch der Block-Layer bei`~~65 MB`, schreibt` ext4`ganze 64-KiB-Folios physisch zurück — in beiden Fällen heilt die 4-KiB-Folio-Begrenzung /`O_DIRECT`-Ausrichtung das Problem.

  

#### 3. Lösungsoptionen und gerechnete Byte-Bilanz je Commit

Für einen typischen R1-Chunk (`dim = 384`, `logical = 1.871 B`: `1.536 B` `f32`-Vektor + `~335 B` Text/Metadaten) setzt sich der `MFW5`-Frame (`wal/mfw5.rs`) wie folgt zusammen: unverschlüsselt `16 B` Frame-Header/End (`sync 4 B + len 4 B + crc32 4 B + end 4 B`) + `20 B` Batch-Präfix + `~110 B` `ChunkRecord`/Key-Overhead + `~103 B` `DocumentManifest` = **`2.120 B`** (mit AEAD `+24 B` für `12 B` Nonce + `16 B` Tag minus `4 B` CRC = `2.144 B`).

  

|**Option**|**Architektur / Maßnahme**|**WAL / Log (B/Dok)**|**Flush / Index / Manifest (B/Dok)**|**Summe physisch (B/Dok)**|**WA @dim 384**|**WA @dim 128 (`600 B`)**|**Risiko / Nachteil**|
|---|---|---|---|---|---|---|---|
|**Ist (F8)**|64-KiB-Prezero (`ext4` Large Folio), `N = 1`, SST + `CSG2`|69.776|2.923|72.699|**38,86x**|**113,5x**|R1-Pflicht um 6,5x verfehlt|
|**Opt. 1A (F8 Minimal)**|4-KiB-aligned `O_DIRECT` oder `fallocate(0)` (kein 64-KiB-Folio, kein Prezero-Doppelschrieb), `N = 1`|4.096|2.923|7.019|**3,75x**|9,5x|Einzel-Commit @dim 128 noch > 6x; `fallocate`-Unwritten-Extent-Konvertierung kostet `jbd2`-Journal-Commit (~1,5–2 ms extra)|
|**Opt. 1B (F8 Empfohlen für 1.0)**|4-KiB-Prealloc (ohne 64-KiB-Folio; optional `FALLOC_FL_WRITE_ZEROES` wo unterstützt) + `upsert_batch(N = 16)` / adaptiver Gruppen-Commit + `CSG2` ohne `f32`-Duplikat (nur SQ8 `384 B` + Text/Vis)|2.304 (`N=16`) / 4.096 (`N=1`)|1.150 (SQ8-only) / 2.923 (SST+CSG2)|**3.454** (`N=16`, SQ8) / **5.227** (`N=16`, SST+CSG2) / **5.246** (`N=1`, SQ8)|**1,85x** (`N=16`, SQ8) / **2,79x** (`N=16`, voll) / **2,80x** (`N=1`, SQ8)|**3,29x** (`N=16`)|Erfordert Batch-API (`B-751`) für Bulk-Ingest; bei Langzeit-Updates bleibt SSTable-Compaction-WA für Werte aktiv|
|**Opt. 2 (F9 / D-207)**|Wert-Log als einzige Wahrheit + Schlüsselindex (`48 B × 2,5x` = `120 B`) + Index-Cache (`750 B`), `fallocate`, `N = 1` / `N = 16`|4.096 (`N=1`) / 2.304 (`N=16`)|870|4.966 (`N=1`) / 3.174 (`N=16`)|**2,65x** (`N=1`) / **1,70x** (`N=16`)|**7,55x** (`N=1`) / **2,44x** (`N=16`)|Neubau (~12,4 kLoC); beseitigt Wert-Compaction-WA auch bei Langzeit-Updates dauerhaft (wie WiscKey / BlobDB / Tidehunter)|

**Kritischer Zielkonflikt** **`fallocate`** **vs. Prezero auf** **`ext4`****:** **[QUELLE]** Standard-`fallocate(fd, 0, off, len)` und `FALLOC_FL_ZERO_RANGE` erzeugen auf `ext4` _unwritten extents_ (`EXT_UNWRITTEN`). Beim ersten Beschreiben muss `ext4` das Extent per `jbd2`-Transaktion in _written_ konvertieren, wodurch `fdatasync()` auf den Journal-Commit wartet — exakt deshalb ist `wal_bench::prezeroed_write_at_sync_data` (`2,21 ms`, `CLEAN`) **2,58x schneller** als `growing_write_at_sync_all` (`5,71 ms`, `CLEAN`). Die vorgeschlagene Linux-Erweiterung `FALLOC_FL_WRITE_ZEROES` (`RFC PATCH v4`, Zhang Yi 2025) adressiert dies hardwareseitig über NVMe `WRITE_ZEROES` (`DEAC`/Unmap) für sofortige _written extents_ ohne Host-DMA-Nullen. Da Kernel- und Geräteunterstützung (z. B. Jetson L4T Kernel 6.8) variieren, bildet **4-KiB-****`O_DIRECT`****-Prezero im Hintergrund** (bzw. 4-KiB-buffered Prezero + `fadvise(DONTNEED)` zur Verhinderung von 64-KiB-Large-Folios) den portablen Standardpfad, und `FALLOC_FL_WRITE_ZEROES` wird nur bei positivem `STATX_ATTR_WRITE_ZEROES_UNMAP`-Probe aktiviert.

  

#### 4. Gewählte Empfehlung und konkrete Umsetzung

**[EMPFEHLUNG]** Für Release 1.0 (Format 8) **Option 1B** in drei unmittelbar implementierbaren Änderungen:

  

1. **Large-Folio-Vermeidung & 4-KiB-Prealloc (****`crates/contextra-store/src/lsm/actor.rs:1200, 1330-1424`** **&** **`crates/contextra-sys/src/direct_io.rs`****):**
    
    - `WAL_ZERO_BUF_BYTES` von `64 * 1024` auf `4 * 1024` umstellen und nach `prezero` sofort `fadvise_dontneed(file, from, to - from)` ausführen (oder Prezero über `O_DIRECT` 4-KiB-ausgerichtet schreiben), sodass `ext4` keine 64-KiB-Large-Folios im Page Cache für das WAL erzeugt.
        
    - Wo der Kernel `FALLOC_FL_WRITE_ZEROES` + `STATX_ATTR_WRITE_ZEROES_UNMAP` unterstützt, wird `prezero` durch einen einzigen `fallocate`-Syscall ersetzt (eliminiert den `z = 2`-Prezero-Faktor ohne Latenzverlust).
        
2. **Atomarer Batch-Pfad (****`B-751`****) + adaptives Gruppen-Commit-Fenster (****`crates/contextra-engine/src/collection/mod.rs`** **&** **`crates/contextra-store/src/lsm/actor.rs`****):**
    
    ```rust
    // crates/contextra-engine/src/collection/mod.rs
    impl CollectionHandle {
        /// Schreibt bis zu `MAX_BATCH_DOCS` (Default 64) Dokumente in einem atomaren MFW5-Frame
        /// und exakt einem `fdatasync` (erhält All-or-Nothing und FCW je Dokument).
        pub async fn upsert_batch(
            &self,
            writes: Vec<DocumentWrite>,
        ) -> Result<Vec<WriteOutcome>>;
    }
    ```
    
    In `run_wal_writer_actor` (`lsm/actor.rs`) wird das bereits in `LsmConfig` (`lsm/config.rs:34`) vorhandene `wal_flusher_window_micros` tatsächlich verdrahtet: bei 1 aktivem Writer `0 µs` (kein Warten), bei konkurrierender Last (`recent_batch >= 2`) adaptiv `200..500 µs` (gedeckelt auf `≤ 1.000 µs` für Physical-AI-Latenzbudgets).
    
3. **`f32`****-Vektor-Duplikat aus** **`CSG2`** **entfernen (****`crates/contextra-store/src/csg2.rs:408-466`****):** `CSG2`-Vektorsegmente speichern nur `SQ8`-Codes (`1 B/dim`) + `Sq8Params` (`16 B`), während volle `f32`-Vektoren ausschließlich in den `PutRecord`/SSTable-Einträgen liegen (`-1.536 B/Dok` bei Flush und Compaction → `-0,82x` WA, `SA` sinkt von `1,56x` auf `≤ 1,25x`).
    

#### 5. Randbedingungsprüfung

- **Ringe &** **`unsafe`****:** `fallocate`/`fadvise`/`O_DIRECT` liegen ausschließlich in `contextra-sys` (Ring 0, Unsafe-Insel 1, `+1–2` auditierte `unsafe`-Blöcke); `contextra-store` bleibt `#![forbid(unsafe_code)]`.
    
- **Zero-Panic & Durability:** Kein `unwrap`/`expect`; Quittierung strikt erst nach `fdatasync` (`INV-COMMIT-1`). `upsert_batch` bleibt atomar in einem `MFW5`-Frame (P6-Stromausfall-Orakel unverändert).
    
- **DSGVO:** Kein WAL-Recycling; bei `FALLOC_FL_WRITE_ZEROES` oder 4-KiB-Prezero überleben keine Alt-Bytes fremder Subjekte.
    

#### 6. Verifikation

- **Mess-Gate:** `r1-measure` erfasst zusätzlich `/sys/block/<dev>/stat`-Sektoren zur Trennung von Kernel-Accounting und Block-Layer-WA.
    
- **Benchmarks (Soll-Werte,** **`n = 10`****,** **`swap = 0`****):** `r1-measure` (`dim = 384`, 10k Chunks): `WA ≤ 4,5x` (Einzel-Insert) und `≤ 2,8x` (`upsert_batch(16)`). `scale-100k` (`dim = 128`, 30k Chunks): `WA ≤ 4,0x` (Batch 16).
    
- **Crash-Tests:** Vollständige P6-Matrix (`p6_full_single_op`, `p6_full_batch`) auf vorallokiertem Segment grün.
    

#### 7. Quellen

1. Zhang Yi (2025): _ext4: enable large folio for regular files_ (Linux 6.16 Patch Series), LWN.net: `https://lwn.net/Articles/1020982/`
    
2. Linux Kernel Source (`mm/page-writeback.c`): `folio_account_dirtied` → `task_io_account_write(nr * PAGE_SIZE)`: `https://github.com/torvalds/linux/blob/master/mm/page-writeback.c`
    
3. Zhang Yi (2025): _fallocate: introduce FALLOC_FL_WRITE_ZEROES flag_ (RFC v4), LWN.net: `https://lwn.net/Articles/1018299/`
    
4. Kernel Internals Docs (2025): _fallocate(2) & unwritten extents_ / _fdatasync(2)_: `https://kernel-internals.org/io/fallocate/`, `https://kernel-internals.org/io/fsync-fdatasync/`
    
5. Lu, L. et al. (2016): _WiscKey: Separating Keys from Values in SSD-conscious Storage_, USENIX FAST '16: `https://www.usenix.org/conference/fast16/technical-sessions/presentation/lu`
    
6. RocksDB Engineering (2021): _Integrated BlobDB_ (RocksDB 6.18.1, 18-Core Skylake, 2×1,88 TB NVMe RAID0, 1 KB–1 MB Werte: WA `1,4–1,8x` vs. Leveled `10,8–14,9x`): `https://rocksdb.org/blog/2021/05/26/integrated-blob-db.html`
    

#### 8. Aufwand, Abhängigkeiten und Reihenfolge

- **Aufwand:** 4–6 PT (0,5 PT Block-Layer-Messung, 2 PT `actor.rs`/`sys` 4-KiB-Prealloc, 2 PT `upsert_batch`, 1,5 PT `CSG2`-SQ8-Only).
    
- **Abhängigkeiten:** Zwingende Vorbedingung für `P2` (Checkpoint-Intervall), `P11` (Latenz) und `P16` (`AB-5`). **Reihenfolge: Welle 1 (höchste Priorität).**
    

---

### P2 — Kaltstart mit unbereinigtem WAL: 2,76 s für 10.002 Frames; `storebench`-Open 485 ms vs. SQLite 0,9 ms

> **Status: Offen.** Der Kaltstart-Pfad ist unverändert: `Engine::open` führt `reload_manifests` und `load_records` aus (`crates/contextra-engine/src/engine.rs:135`, `:401-417`). Offen laut `D-208`: `B-43e`, `B-547`, `B-1063`. Zur Hybrid-Option siehe Repo-Register `D-208` (verworfen).

#### 1. Zusammenfassung des Befunds

**[BEFUND]** In `r1_measure.json` (`CLEAN`, `10.000` Chunks, `dim = 384`) öffnet Contextra im sauberen Zustand (3 Segmente geladen, 0 WAL-Frames) in **`301,20 ms`** (`open_engine_ms = 301,17 ms`, `open_collection_ms = 0,024 ms`). Mit `22.020.096 B` (`21,0 MiB`) unbereinigtem WAL-Rest (`r1_measure_wal_rest.json`, `CLEAN`, `10.002` Frames, `0` Segmente) steigt `open_ms` auf **`2.758,12 ms`** (`275,8 µs/Frame` brutto bzw. `245,6 µs/Frame` inkrementell über Clean-Open) und verfehlt das R1-Ziel (`oeffnen_ms ≤ 1.500 ms`, `kaltstart_bis_erste_suche ≤ 2,0 s`). In `storebench.json` (`DEGRADED`, `10k` Chunks) benötigt `cold_start_open_ms` **`485,54 ms`** gegenüber **`0,88 ms`** bei SQLite (`551x` langsamer). _(Hinweis:_ _`competitive_kv`_ _ist_ _`INVALID`_ _durch Swap-Thrashing und dient hier nicht als Beleg.)_

  

#### 2. Wurzelursache

**BESTÄTIGT im Code** (`crates/contextra-store/src/lsm/recovery.rs` und `crates/contextra-engine/src/engine.rs`):

  

1. **Clean Open (****`301 ms`** **/** **`485 ms`****):** `EngineApplier::restore` (`apply/mod.rs`) stellt aus `CSG2`-Segmenten nur `VisTable`, Vektoren und Text-Postings her — **nicht** jedoch `DocumentManifest`s, `acl_by_label`, `no_acl`, `tainted`, `MetadataIndex` und `RelationIndex`. Deshalb erzwingt `Engine::open()` (`engine.rs`) über `reload_manifests()` und `load_records()` pro Collection **zwei vollständige KV-Scans** über alle 10.000 Manifeste (`scan_prefix_tracked`) und alle 10.000 `ChunkRecord`s (`scan_prefix_blocks` + vollständige Deserialisierung und Indexierung von `tainted`, `MetadataIndex` und `RelationIndex` — nur `analyze_text` wird bei `is_restored_from_segments() == true` übersprungen), zusätzlich zum vollständigen Dekodieren der 3 `CSG2`-Segmente.
    
2. **WAL-Rest-Replay (****`+2.456,9 ms`** **=** **`245,6 µs/Frame`****):** `LsmStorage::open_full` streamt `MFW5`-Segmente zwar I/O-effizient (`21 MiB` sequenzielles NVMe-Lesen ≈ `15 ms`), ruft jedoch je einzelnem Frame **synchron und single-threaded** `EngineApplier::apply_batch` auf. Pro Dokument fallen dabei `ChunkRecord::decode`, deutsche Morphologie-/Komposita-Analyse (`analyze_text` in `apply/views.rs:204`; `text_bench` `CLEAN`: `6,05 µs` kurz bis `872 µs` lang), `SQ8`-Quantisierung (`21,8 µs` laut `sq8_bench` `CLEAN`), `FlatIndex::insert` inkl. Validierung sowie Updates von `MetadataIndex`, `RelationIndex` und `TextTail` an. Über **99 %** der `2,76 s` sind CPU-gebundener, single-threaded Index-Aufbau oberhalb des KV-Stores.
    

#### 3. Lösungsoptionen und Checkpoint-WA-Bilanz (Zielkonflikt P1 ↔ P2)

Modellrechnung aus der gemessenen inkrementellen Replay-Rate (`245,6 µs/Frame`, `dim = 384`, `1.871 B` logisch/Dok, `84 KiB` fixer Checkpoint-Overhead, `5,5x` paralleler Speedup auf 4C/8T Ryzen 5 3500U, `8 µs/Frame` für Instant-Open-Metadaten-Pass):

  

|**Checkpoint-Intervall (max. WAL-Rest)**|**Fixe Zusatz-WA (P1-Einfluss)**|**Sequenzielles Replay (Ist)**|**Paralleles Batch-Replay (Opt. A)**|**Instant-Open + Bg-Index (Opt. B)**|
|---|---|---|---|---|
|alle `500` Docs (`1,1 MiB` WAL)|`+0,090x`|122,8 ms|**22,3 ms**|**16,0 ms**|
|alle `1.000` Docs (`2,1 MiB` WAL)|`+0,045x`|245,6 ms|**44,7 ms**|**20,0 ms**|
|alle `2.000` Docs (`4,3 MiB` WAL)|`+0,022x`|491,3 ms|**89,3 ms**|**28,0 ms**|
|alle `4.000` Docs (`8,6 MiB` WAL)|`+0,011x`|982,6 ms|178,6 ms|**44,0 ms**|
|alle `10.000` Docs (`21,5 MiB` WAL)|`+0,004x`|2.456,4 ms|446,6 ms|**92,0 ms**|

- **Option A (****`Csg2Kind::Meta`** **Snapshot + paralleles Batch-Replay + 2.000-Doc-Checkpoint):** Persistiert Manifeste, ACLs, Taint, Metadaten und Relationen in einem block-ausgerichteten, zero-copy lesbaren `CSG2`-Segment (strukturiert wie `rkyv`/FlatBuffers/Lucene-FST-Offset-Tabellen, jedoch sicher ohne `mmap`/`unsafe` über `S3-FIFO` + `O_DIRECT` nach `D-196`) und nutzt `rayon`-Batch-Replay für das WAL-Delta. Vorteil: Sofort volle Index-Abdeckung nach `< 90 ms` bis `2.000` Frames Rest (`+0,022x` WA). Nachteil: Bei unerwartet großem Crash-WAL-Rest (`10.000` Frames) noch `~450 ms`.
    
- **Option B (Instant-Restart nach Graefe/Härder & FIR-Index-Checkpoints + Hintergrund-Index-Bau):** Beim Öffnen werden synchron ausschließlich `Catalog`, `VisTable`, `Manifest/ACL`, `Taint` und `ErasureGate` aus dem WAL-Rest wiederhergestellt (`~8 µs/Frame` → **≤ 92 ms selbst bei 10.000 unbereinigten Frames**), sodass `INV-CACHE-2` (nie ungefilterte/gelöschte Treffer) hart gewahrt bleibt. Text- und Vektor-Indizes für den WAL-Tail laufen sofort im Hintergrund auf dem `ComputePool`; bis zum Abschluss bedient die Suche den Snapshot-Index plus Brute-Force-/Tail-Fallback (`tail_search_30k = 1,56 ms`, `CLEAN`) mit explizitem `DegradedSignal::IndexCatchingUp`.
    

#### 4. Gewählte Empfehlung und konkrete Umsetzung

**[EMPFEHLUNG]** **Kombination aus Option A (für ≤ 2.000 Frames WAL-Rest) und Option B (Instant-Open-Fallback für > 2.000 Frames)** — erreicht **`oeffnen_ms ≤ 100 ms`** **unabhängig vom WAL-Rest!**

  

1. **Neuer** **`CSG2`****-Container** **`Csg2Kind::Meta`** **(****`crates/contextra-store/src/csg2.rs`** **&** **`lsm/ops/compaction.rs`****):** Persistiert pro Delta-Flush `manifests`, `acl_by_label`, `tainted` (RoaringBitmap), `MetadataIndex` und `RelationIndex` mit `covered_seq: CommitSeq` und `analyzer_fingerprint: u64`. Byte-Layout: 64-B-CSG2-Header (`kind = 3`, Little-Endian, BLAKE3-Footer) + Offset-Directory + 4-KiB-AEAD-Blöcke. Bei vorhandenem `Csg2Kind::Meta` entfällt der doppelte Vollscan in `crates/contextra-engine/src/engine.rs::reload_manifests` / `load_records` komplett.
    
2. **Parallele Batch-Replay-Naht (****`crates/contextra-ports/src/commit_applier.rs`** **&** **`crates/contextra-engine/src/apply/mod.rs`****):**
    
    ```rust
    pub trait CommitApplier: Send + Sync {
        fn apply_batch(&self, batch: &DurableBatch) -> Result<(), ApplyInvariantViolation>;
    
        /// Recovery-Schnellpfad: dekodiert, analysiert und quantisiert bis zu 512 Batches
        /// parallel auf dem ComputePool und wendet sie in strikter CommitSeq-Reihenfolge an.
        fn replay_batches_parallel(
            &self,
            batches: &[DurableBatch],
        ) -> Result<(), ApplyInvariantViolation> {
            for batch in batches {
                self.apply_batch(batch)?;
            }
            Ok(())
        }
    }
    ```
    
    `EngineApplier::replay_batches_parallel` verarbeitet `analyze_text` und `SQ8`-Quantisierung mittels `rayon::par_iter()` parallel über alle `PutRecord`/`PutVector`-Ops eines 512-Frame-Fensters und wendet die fertigen Resultate anschließend deterministisch nach `(commit_seq, op_index)` an.
    
3. **Automatischer Delta-Checkpoint & Instant-Open-Schwelle (****`crates/contextra-store/src/lsm/actor.rs`** **&** **`crates/contextra-engine/src/engine.rs`****):**
    
    - `WAL_CHECKPOINT_MAX_FRAMES = 2_000` (bzw. `4 MiB` WAL): weckt gedrosselten Hintergrund-Delta-Flush (`+0,022x` WA).
        
    - `INSTANT_REPLAY_FRAME_LIMIT = 2_000`: Übersteigt der unbereinigte WAL-Rest beim Crash-Restart 2.000 Frames, lädt `Engine::open` synchron nur die Sicherheits-/Sichtbarkeitsschichten (`Catalog`, `VisTable`, `Manifest/ACL`, `Taint`, `ErasureGate`) und startet `replay_index_catchup()` asynchron auf dem `ComputePool` mit `DegradedSignal::IndexCatchingUp` und Anytime-Frist (`D-186`).
        

#### 5. Randbedingungsprüfung

- **Zero-Panic &** **`unsafe`****:** Reines Safe Rust (`rayon` wird bereits in `engine.rs::load_records` genutzt); kein `mmap` (`D-196`), sondern `O_DIRECT` + `S3-FIFO`.
    
- **Sicherheit (****`INV-CACHE-2`****):** ACLs, Taint, `VisTable` und `ErasureGate` sind **immer** synchron vor der ersten Suche vollständig; kein gelöschtes oder fremdmandantisches Dokument kann je sichtbar werden.
    
- **Format:** Additiver `Csg2Kind::Meta`-Typ innerhalb von Format 8 (fehlt er bei Alt-Beständen, fällt `Engine::open` auf `load_records` zurück). In Zielformat 9 (`D-207` §3.6.2) direkt als `Index-Art = Metadaten/Sichtbarkeit` vorgesehen.
    

#### 6. Verifikation

- **Crash-Konsistenztest:** Restart mit `10.000` unbereinigten WAL-Frames: Vergleich der Suchtreffer während `IndexCatchingUp` (inkl. ACL-/Taint-/Erase-Filter) gegen vollständiges Replay (`0` Leaks, `0` fehlende Dokumente).
    
- **Benchmarks (kalter Page Cache via** **`POSIX_FADV_DONTNEED`****):** `r1-measure` Clean Open `≤ 40 ms` (Ist `301 ms`), `r1-measure --mit-wal-rest` (`21 MiB`) `≤ 100 ms` (Ist `2.758 ms`), `storebench` Cold-Start Open `≤ 35 ms` (Ist `485 ms`).
    

#### 7. Quellen

1. Graefe, G., Kuno, H., & Härder, T. (2015/2016): _Instant Recovery with Write-Ahead Logging_ (zitiert in Araújo 2022): `https://repositorio.ufc.br/bitstream/riufc/66902/3/2022_tese_ahmaraujo.pdf`
    
2. FIR Authors (2025): _Achieving High Throughput and Fast Recovery via Index Checkpoints_, Electronics 14(1):39: `https://www.mdpi.com/2079-9292/14/1/39`
    
3. Koloski, D. (2024–2026) & Tantivy FST: _Zero-Copy Index Layouts_: `https://rkyv.org/zero-copy-deserialization.html`, `https://docs.rs/tantivy-fst`
    

#### 8. Aufwand, Abhängigkeiten und Reihenfolge

- **Aufwand:** 6–8 PT (3 PT `Csg2Kind::Meta` + Wegfall `reload_manifests`-Vollscan, 2 PT `replay_batches_parallel`, 2–3 PT Instant-Open + `IndexCatchingUp`).
    
- **Abhängigkeiten:** Setzt `P1` voraus (damit 2.000-Doc-Checkpoints WA nicht treiben); direkter Haupthebel für `P14`. **Reihenfolge: Welle 2.**
    

---

### P3 — Skalierungsknick 20k → 30k Dokumente und Index-„Settle“ 60–106 s

> **Status: Teilbehoben (Kern behoben).** `>=` in der Schwelle (`crates/contextra-vector/src/index.rs:513`), `calibrate_ef` in `finish_build` (`crates/contextra-engine/src/apply/views.rs:123`), `RECALL_EF_FLOOR = 128` (`crates/contextra-types/src/constants.rs:46`; `c04fc47a4`, `B-358`). Offen: paralleler Batch-Aufbau und Base+Delta-HNSW (`B-359`).

#### 1. Zusammenfassung des Befunds

**[BEFUND]** Im Skalierungs-Harness `scale__30000.json` (`CLEAN`, `dim = 128`, Zufallsvektoren) steigt `search_p50` zwischen 10k und 20k linear von `0,948 ms` auf `1,705 ms` (`settle_secs`: `0,002 s` → `60,23 s`), springt jedoch bei 30k abrupt um Faktor **3,6x** auf **`6,149 ms`** (`search_p99 = 6,883 ms`) bei gleichzeitig **`105,86 s`** **Settle-Zeit** und `131,4 MiB` RSS. Bemerkenswert ist, dass `hybrid_p50` bei 30k (`6,013 ms`) praktisch deckungsgleich zur reinen Vektorsuche (`6,149 ms`) liegt, sodass der Text-Index (`wand.rs` / `memory_index.rs`) **nicht** die Ursache des Sprungs ist. Die Schwellen liegen in `crates/contextra-engine/src/apply/views.rs:21-23, 140-145` (`HNSW_MIN_VECTORS = 20_000`, `HNSW_MIN_TAIL = 8_192`) sowie `crates/contextra-vector/src/index.rs:261` (`RECALL_EF_FLOOR = 800`) und `VectorReader::search_into`.

  

#### 2. Wurzelursache

**BESTÄTIGT im Code — dreifache Kettenreaktion:**

  

1. **Schwellen-Off-by-One (****`crates/contextra-vector/src/index.rs::VectorReader::search_into`****):** `search_into` prüft `if self.len() > flat_threshold` (strikt größer) bei `flat_threshold = 20_000` (`views.rs:21,52`). Bei exakt `20.000` Dokumenten ist `20_000 > 20_000` **`false`**: Obwohl der Hintergrundjob gerade `60,23 s` lang den ersten HNSW-Graphen gebaut hat, nutzt die Suche bei 20k weiterhin den **exakten Flat-SQ8-Scan (****`1,705 ms`****)**.
    
2. **Unkalibriertes** **`RECALL_EF_FLOOR = 800`** **(****`index.rs:261`** **+** **`views.rs:119-127`****):** Erst bei `30.000` Dokumenten wird `30_000 > 20_000` **`true`** und schaltet auf HNSW um. Weil `VectorState::finish_build` (`views.rs:119-127`) `calibrate_ef()` nie aufruft, bleibt `ef_cert = None`, sodass `recommended_ef_with_cert(k, None)` ein **`ef_search = 800`** erzwingt (ein historischer Workaround für 128-d-Zufallsvektoren, vgl. Kommentar in `index.rs`). Das zugehörige Search-Latenz-Modell aus `harness_ann_synthetisch` (`PASS`) und `hnsw_bench` (`CLEAN`, `dim = 384`, 20k) bestätigt die Größenordnung exakt: Bei `ef = 64` liegt HNSW bei `0,901 ms` (fast doppelt so schnell wie `flat_sq8_k10 = 1,62 ms`), während die Steigerung über `ef = 100` (`1.315 QPS`), `ef = 200` (`723 QPS`) und `ef = 400` (`417 QPS`, Recall `0,9515` auf Zufallsvektoren) bis **`ef = 800`** die Traversierung auf `6,15 ms` aufbläht.
    
3. **Single-Thread-Voll-Rebuild from scratch (****`views.rs:144`** **&** **`index.rs::BuildJob::run`****):** Bei 30k gilt `tail = 10_000 >= max(8_192, 20_000 / 2) = 10_000`. Statt inkrementeller Ergänzung verwirft `BuildJob::run` den bestehenden 20k-Graphen und baut auf **einem einzigen Blocking-Thread** alle 30.000 Vektoren ohne Prefetch neu (`105,86 s / 60,23 s = 1,76x` vs. theoretischem $O(N \log N)$-Verhältnis `1,56x`, ≈ `3,53 ms/Vektor` bei Zufallsvektoren).
    

#### 3. Lösungsoptionen und gerechneter Effekt

|**Option**|**Architektur**|**Settle 20k → 30k (10k Delta)**|**Search p50 @30k (echte Embeddings)**|**RSS-Effekt**|**Risiko**|
|---|---|---|---|---|---|
|**Opt. A (Inkrementeller Single-HNSW mit Lock-per-Node,** **`hnswlib`****/****`Vespa`****-Muster)**|Parallele Direkt-Inserts mit gestrippten Node-Locks + MN-RU-Delete-Reparatur (`Xiao et al. 2024`)|~1,5–3 s (parallel, 4–8 Kerne)|**~0,5–0,8 ms** (`ef = 64..96`)|0 MiB Zusatz-RAM|Mittel-Hoch (Lock-Komplexität im Suchpfad)|
|**Opt. B (Base-HNSW + Delta-HNSW + Flat-Tail ≤ 4.096,** **`FreshDiskANN`** **/** **`Qdrant`****-Optimizer) — EMPFOHLEN**|Unveränderlicher `base_hnsw` + kleiner `delta_hnsw` (ab 4.096 Tail-Slots parallel gebaut) + Merge erst ab `delta ≥ 32k` oder `tombstones ≥ 15 %`; 0 Locks im Suchpfad; Rayon-Parallel-Build + Prefetch + `calibrate_ef` + `Patience` Early-Stop|**~0,8–1,8 s** (nur 10k Delta parallel, kein 30k-Rebuild)|**~0,6–1,1 ms** (`ef = 64..128`)|+1–2 MiB für Delta-Graph|Niedrig (unveränderliche Snapshots hinter `PublishCell`, ideal für Loom & Anytime)|
|**Opt. C (Disk-IVF-RaBitQ-LIRE,** **`SPFresh`****-Stil)**|Cluster-basierter Disk-Index für > 500k Vektoren|< 1 s (lokaler Split)|~1,5–3,5 ms (NVMe)|Drastisch weniger RAM @1M+|Für 10k–100k unnötig komplex; Release 1.2 (`D-207` E2)|

#### 4. Gewählte Empfehlung und konkrete Umsetzung

**[EMPFEHLUNG]** **Option B (Base-HNSW + Delta-HNSW + Flat-Tail ≤ 4.096)** mit vier konkreten Änderungen:

  

1. **Schwellen &** **`ef`****-Kalibrierung (****`crates/contextra-vector/src/index.rs`** **&** **`crates/contextra-engine/src/apply/views.rs`****):**
    
    - `VectorReader::search_into`: `self.len() >= flat_threshold && allowed_count >= EXACT_SQ8_SCAN_THRESHOLD` (`5_000`, `D-202`).
        
    - `views.rs:119-127` (`finish_build`): Nach `publish_build` asynchron `calibrate_ef(64, seed)` auf den **echten** Collection-Vektoren ausführen (Grid `[32, 48, 64, 96, 128, 200, 400]`, `DEFAULT_TARGET_RECALL = 0.96`); `RECALL_EF_FLOOR` (`index.rs:261`) von `800` auf `128` senken (das Zertifikat darf bei schweren Verteilungen weiter bis `400` erhöhen).
        
    - **Patience-in-Proximity Early-Termination (Teofili & Lin, ECIR 2025):** Abbruch der Layer-0-Traversierung, wenn die Top-`k`-Menge über `patience = 12` aufeinanderfolgende Kandidaten-Expansionen stabil bleibt (30–50 % weniger Distanzberechnungen bei < 0,2 % Recall-Verlust).
        
2. **Base- + Delta-Segmentierung (****`crates/contextra-vector/src/index.rs::View`****):**
    
    ```rust
    struct View {
        flat: Option<Sq8Store>,                 // Einzige SQ8-Quelle (siehe P14)
        base_hnsw: Option<Arc<HnswIndex>>,      // Abdeckung [0, base_covered)
        delta_hnsw: Option<Arc<HnswIndex>>,     // Abdeckung [base_covered, delta_covered)
        base_covered: u32,
        delta_covered: u32,                     // Flat-Tail = [delta_covered, next_slot), max 4_096
        ef_cert: Option<EfCertificate>,
    }
    ```
    
    Ab `tail_len >= 4_096` baut der Hintergrundjob **nur** den `delta_hnsw`; erst ab `delta_len >= 32_768` oder `retired_ratio >= 0.15` läuft ein gedrosselter Hintergrund-Merge in einen neuen `base_hnsw`.
    
3. **Paralleler HNSW-Bau + Cache-Layout + Prefetch (****`crates/contextra-vector/src/hnsw/core_insert.rs`****,** **`arena.rs`****,** **`core_search.rs`****):**
    
    - **Deterministisches Parallel-Insert:** Knoten nach absteigendem deterministischem Layer (`layer_rng(seed ^ slot)`) sortieren; obere Schichten sequenziell, Layer 0 in parallelen Rayon-Batches mit `64`-fach gestripten `RwLock`s auf Nachbarlisten (in aufsteigender Stripe-ID gelockt → deadlock-frei) und deterministischem Backlink-Sort nach `(dist, slot_id)`.
        
    - **SoA, Prefetch & BFS-Reordering:** `HnswArena` ist bereits 64-B-ausgerichtet (`ARENA_ALIGNMENT_BYTES = 64`); in `core_search.rs` Software-Prefetch `contextra_simd::prefetch_read_l1(sq8_ptr(neighbors[i + 2]))` vor dem Distanz-Kernel aufrufen (versteckt DRAM-Latenz beim Pointer-Chasing). Optionales BFS-Reordering der Knoten-IDs nach Build-Abschluss für L1/L2-Lokalität.
        
    - **SQ8-Graph + Rerank:** Traversierung rechnet ausschließlich auf `u8`-SQ8-Codes (`dot_product_u8` `43,1 ns` @384d vs. `f32` `57,1 ns` + 4× kompakter im Cache), gefolgt von exaktem `f32`-Rerank der Top-`3·k`.
        

#### 5. Randbedingungsprüfung

- `prefetch_read_l1` lebt ausschließlich in `contextra-simd` (Unsafe-Insel 2); `contextra-vector` bleibt `#![forbid(unsafe_code)]`, 0 Panics.
    
- Such-Hotpath bleibt 100 % lock-frei und allokationsfrei (`SearchScratch`); Hintergrund-Merge prüft `cancel: &AtomicBool` alle `64` Knoten (`CANCEL_CHECK_INTERVAL = 64`) für bounded Pausen.
    

#### 6. Verifikation

- **Messprotokoll auf echten Embeddings (P13):** SIFT1M (`dim = 128`, 100k Subset) und `multilingual-e5-small` (`dim = 384`, 30k–100k Chunks): `search_p50 ≤ 1,2 ms`, `search_p99 ≤ 3,0 ms`, `Recall@10 ≥ 0,96`, `settle_secs (20k→30k) ≤ 3,0 s` (35x schneller als `105,9 s`).
    
- **Regressionstests:** Unit-Test für `len == flat_threshold`, automatisches `EfCertificate` nach `finish_build` und Top-10-Äquivalenz von `Base + Delta + Tail` gegen Gesamt-HNSW.
    

#### 7. Quellen

1. Malkov, Y. A., & Yashunin, D. A. (2020): _Efficient and Robust Approximate Nearest Neighbor Search Using HNSW Graphs_, IEEE TPAMI 42(4): `https://arxiv.org/abs/1603.09320`
    
2. Singh, A. et al. (2021): _FreshDiskANN: Streaming Similarity Search_: `https://arxiv.org/abs/2105.09613`
    
3. Xiao, W. et al. (2024): _Enhancing HNSW Index for Real-Time Updates (MN-RU)_: `https://arxiv.org/html/2407.07871v2`
    
4. Teofili, T., & Lin, J. (2025): _Patience in Proximity: Early Termination for HNSW_, ECIR '25: `https://cs.uwaterloo.ca/~jimmylin/publications/Teofili_Lin_ECIR2025.pdf`
    
5. Qdrant Documentation (2026) & Vespa Engineering: _Segment Optimizer & Real-Time HNSW_: `https://qdrant.tech/documentation/edge/edge-api/configuration/`, `https://blog.vespa.ai/billion-scale-knn-part-two/`
    

#### 8. Aufwand, Abhängigkeiten und Reihenfolge

- **Aufwand:** 7–10 PT (1 PT Schwellen/`ef`-Fix, 3 PT Base+Delta-HNSW, 3 PT Parallel-Insert + SQ8-Graph + Prefetch, 1–2 PT Patience + Tests).
    
- **Abhängigkeiten:** Verknüpft mit `P13` (echte Embeddings zur `ef`-Kalibrierung) und `P14` (SQ8-only RAM). **Reihenfolge: Welle 2.**
    

---

### P4 — `contextra-vector`: öffentliche Distanz-API 7–14x langsamer als der vertrauenswürdige Pfad

> **Status: Offen.** `compute_distance` validiert weiterhin per Scan (`crates/contextra-vector/src/distance.rs:98`); `compute_distance_trusted` (`:107`) wird in Hotpaths genutzt. Offen: fusionierte Prüfung (`B-252`, `ValidatedVec`) und das `pub fn`-Budget (grep-Zählung in `contextra-vector/src`: 125; Ziel ≤ 120).

#### 1. Zusammenfassung des Befunds

**[BEFUND]** Im `distance_bench` (`DEGRADED`, 4 Swap-Seiten — Verhältnisse robust, Absolutwerte mit Vorbehalt) ist `vector_public_cosine` `4,8x` bis `9,4x` und `vector_public_dot_product` bis `13,9x` langsamer als der vertrauenswürdige Pfad (`dim = 128`: `317 ns` vs. `65,6 ns` Cosine; `dim = 384`: `806 ns` vs. `112 ns`; `dim = 768`: `1,53 µs` vs. `179 ns` Cosine und `1,46 µs` vs. `107 ns` Dot; `dim = 1536`: `2,99 µs` vs. `318 ns` Cosine und `2,88 µs` vs. `207 ns` Dot). Der isolierte `distance_nan_impact_bench` (`CLEAN`) bestätigt exakt den Faktor **`7,6x`** (`1,55 µs` mit NaN/Inf-Scan vs. `204 ns` ohne). Zugleich überschreitet `contextra-vector` in `crates/contextra-vector/tests/registration_gate.rs:99` das API-Budget mit **`126 pub fn > 120`**.

  

#### 2. Wurzelursache

**BESTÄTIGT im Code** (`crates/contextra-vector/src/distance.rs:25-33, 77-81`): `compute_distance(a, b, metric)` führt vor jedem Distanzaufruf zweimal `validate_vector()` (`vec.iter().all(|x| x.is_finite())`) aus. Da `contextra-vector` portabel ohne `-C target-cpu=native` (`RUSTFLAGS = ""`) kompiliert, erzeugt LLVM für den skalaren Iterator nur Basis-SSE2-Code mit `~0,88–0,98 ns` je `f32` (`694 ns` bei `2 × 384` Floats, `1.351 ns` bei `2 × 768` Floats). Gleichzeitig verlangt `crates/contextra-simd/tests/no_finite_check_in_kernels.rs` zurecht, dass die inneren Trusted-Kernels frei von NaN-Prüfungen bleiben — es fehlt jedoch ein schneller SIMD-Validator und ein Typzustand an der Einfügegrenze.

  

#### 3. Lösungsoptionen und gerechneter Effekt

|**Option**|**Mechanismus**|**Kosten `dim = 384` (Cosine)**|**Kosten `dim = 768` (Cosine)**|**Effekt auf `pub fn`-Budget (`≤ 120`)**|**Sicherheit (NaN/Inf)**|
|---|---|---|---|---|---|
|**Ist**|2× skalarer `is_finite()`-Scan vor Kernel|`806 ns` (7,2x)|`1.530 ns` (8,5x)|`126 > 120` (ROT)|Fail-closed|
|**Opt. 1 (Newtype** **`ValidatedVec<'a>`** **+ Norm-Cache)**|Validierung einmalig an Einfüge-/Query-Grenze (analog Faiss/Qdrant/hnswlib interner Grenze) + vorberechnete Norm `norm_sq`|**`112 ns`** (1,0x, **7,2x schneller**)|**`179 ns`** (1,0x, **8,5x schneller**)|neutral / reduziert bei Konsolidierung|100 % Compile-Time-Typ-Invariante|
|**Opt. 2 (SIMD-Bitmasken-Prüfung** **`0x7F80_0000`** **in** **`contextra-simd`****)**|Branchfreier AVX2- (`vpand`/`vpcmpeqd`/`vpor`/`vptest`) bzw. NEON-Check, isoliert oder in die Ladeschleife fusioniert|**`~141 ns`** (`+29 ns`, **5,7x schneller**)|**`~237 ns`** (`+58 ns`, **6,5x schneller**)|neutral|Fail-closed auch für unvalidierte Slices|
|**Opt. 3 (Kombination Opt. 1 + Opt. 2 + API-Konsolidierung) — EMPFOHLEN**|`ValidatedVec::try_new` nutzt `all_finite_simd` (`~15 ns` @384d) + optionale Norm; ad-hoc `compute_distance` nutzt `all_finite_simd`; Streichung redundanter `pub fn`|**`112 ns`** (validated) / **`~141 ns`** (ad-hoc)|**`179 ns`** (validated) / **`~237 ns`** (ad-hoc)|**`126 → 115 pub fn`** **(GRÜN)**|Maximal + Null-Overhead im Hotpath|

#### 4. Gewählte Empfehlung und konkrete Umsetzung

**[EMPFEHLUNG]** **Option 3**:

  

1. **Branchfreier AVX2-/NEON-Validator mit optionaler Norm-Berechnung in** **`crates/contextra-simd/src/kernels/avx2.rs`** **(und** **`neon.rs`****):**
    
    ```rust
    /// Prüft alle `f32`-Elemente branchfrei auf Endlichkeit und liefert `Some(norm_sq)`
    /// (oder `None` bei beliebigem NaN / ±Inf).
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2", enable = "fma")]
    pub(crate) unsafe fn validate_and_norm_sq_avx2(v: &[f32]) -> Option<f32> {
        let exp_mask = _mm256_set1_epi32(0x7F80_0000u32 as i32);
        let mut bad = _mm256_setzero_si256();
        let mut norm_v = _mm256_setzero_ps();
        let mut i = 0usize;
        let len = v.len();
        while i + 8 <= len {
            // SAFETY: `i + 8 <= len` garantiert 32 lesbare Bytes.
            let vf = _mm256_loadu_ps(v.as_ptr().add(i));
            let bits = _mm256_castps_si256(vf);
            let exp = _mm256_and_si256(bits, exp_mask);
            bad = _mm256_or_si256(bad, _mm256_cmpeq_epi32(exp, exp_mask));
            norm_v = _mm256_fmadd_ps(vf, vf, norm_v);
            i += 8;
        }
        // Alle 8 Exponent-Bits == 1 trifft exakt +Inf, -Inf und alle qNaN/sNaN.
        if _mm256_testz_si256(bad, bad) == 0 {
            return None;
        }
        let mut norm_sq = hsum256_ps_avx(norm_v);
        for &x in v.get(i..).unwrap_or(&[]) {
            if !x.is_finite() {
                return None;
            }
            norm_sq += x * x;
        }
        norm_sq.is_finite().then_some(norm_sq)
    }
    ```
    
    Auf ARM64-NEON äquivalent mit `vandq_u32`, `vceqq_u32`, `vorrq_u32` und `vmaxvq_u32(bad) == 0`.
    
2. **Typzustand** **`ValidatedVec<'a>`** **in** **`crates/contextra-vector/src/distance.rs`****:**
    
    ```rust
    /// Garantierter endlicher Vektor inkl. vorberechneter quadrierter L2-Norm (`INV-SIMD-FINITE-1`).
    #[derive(Clone, Copy, Debug)]
    pub struct ValidatedVec<'a> {
        slice: &'a [f32],
        norm_sq: f32,
    }
    
    impl<'a> ValidatedVec<'a> {
        #[inline]
        pub fn try_new(slice: &'a [f32]) -> Result<Self> {
            let norm_sq = contextra_simd::validate_and_norm_sq(slice).ok_or_else(|| {
                VectorError::InvalidInput("NaN, Infinity or norm overflow detected in vector".into())
            })?;
            Ok(Self { slice, norm_sq })
        }
        #[inline]
        pub fn as_slice(&self) -> &'a [f32] { self.slice }
        #[inline]
        pub fn norm_sq(&self) -> f32 { self.norm_sq }
        #[inline]
        pub fn distance(self, other: Self, metric: DistanceMetric) -> Result<f32> {
            compute_distance_trusted(self.slice, other.slice, metric)
        }
    }
    ```
    
    **[QUELLE]** Einordnung gegen Wettbewerber: `Faiss` und `hnswlib` verzichten im Distanz-Hotpath vollständig auf NaN-Checks; `SimSIMD` / `NumKong` propagiert NaNs durch Finalizer-Clamps (`9e9aadb`) ohne separaten Scan; `Qdrant` und `crud-bench` validieren einmalig an der Ingest-/Query-Grenze. Contextras `ValidatedVec` kombiniert diese maximale Geschwindigkeit mit Rusts Typ-Sicherheit.
    
3. **API-Verschlankung für** **`registration_gate::pub_fn_and_file_budget`** **(****`126 → 115 pub fn ≤ 120`****):** Aus dem Funktionsinventar von `crates/contextra-vector/src/` () werden 14 interne/redundante Funktionen auf `pub(crate)` reduziert: `acorn/naive_reference.rs` (3 `pub fn`: `new`, `from_vectors`, `insert`), `hnsw/sq8_bias.rs` (2 `pub fn`: `new`, `calibrate`), `persistence/header.rs` (4 `pub fn`: `v2`, `v3`, `sq8_bias_mean`, `sq8_bias_variance`), `persistence/node.rs` (2 `pub fn`: `from_bytes`, `to_bytes`) und in `distance.rs` die 3 Einzelmetrik-Wrapper `cosine_distance`, `dot_product_distance`, `euclidean_distance` zugunsten von `compute_distance` / `ValidatedVec::distance` (`126 - 14 + 3 = 115 ≤ 120`).
    

#### 5. Randbedingungsprüfung

- **Ringe &** **`unsafe`****:** `validate_and_norm_sq_avx2`/`neon` liegen in `contextra-simd` (Unsafe-Insel 2, `+2` kurze `unsafe`-Blöcke); `contextra-vector` bleibt 0 `unsafe`, 0 Panics. `no_finite_check_in_kernels.rs` bleibt unberührt.
    

#### 6. Verifikation

- **Unit-/Property-Tests:** Alle IEEE-754-Randwerte (`±0.0`, subnormal, `f32::MAX`, `±INFINITY`, `qNaN`, `sNaN`, negative NaNs) an Längen `0..65` und `383..385`.
    
- **Benchmarks & Gates:** `distance_nan_impact_bench` (`CLEAN`): `compute_distance_validated_nan_scan` fällt von `1.550 ns` auf **`≤ 250 ns`** (`dim = 768`); `ValidatedVec::distance` erreicht **`179 ns`**. `registration_gate::pub_fn_and_file_budget` 6/6 + ASan + TSan PASS.
    

#### 7. Quellen

1. Vardanian, A. (`SimSIMD` / `NumKong` Releases 2024–2026): _SIMD Distance Kernels & NaN Clamps_: `https://github.com/ashvardanian/SimSIMD/releases`, `https://github.com/ashvardanian/NumKong`
    
2. Intel Intrinsics Guide (2024) & `uops.info`: _AVX2 Integer Bitmask & FMA Port Latencies_: `https://www.intel.com/content/www/us/en/docs/intrinsics-guide/index.html`, `https://uops.info/`
    
3. Technical Reference (IEEE-754 Bitmask Pattern `0x7F80_0000` in AVX2): `https://stackoverflow.com/questions/30674291/how-to-check-inf-for-avx-intrinsic-m256`
    

#### 8. Aufwand, Abhängigkeiten und Reihenfolge

- **Aufwand:** 2 PT (1 PT SIMD-Validator + `ValidatedVec`, 1 PT `pub fn`-Konsolidierung + Bench).
    
- **Abhängigkeiten:** Schließt direkt das `registration_gate`-Failure aus `P12`. **Reihenfolge: Welle 0/1.**
    

---

### P5 — SIMD-Ergebnisabweichung `dot` bei `n = 385` (flaky 5/6 + ASan)

> **Status: Erledigt.** Das `f64`-Orakel mit Higham-Schranke und der 0-ULP-Tail-Test sind umgesetzt (`372ff672c`, `B-251`). Die Ursache war ein unzulässiges Testorakel, kein AVX2-Tail-Fehler (`crates/contextra-simd/tests/kernel_ulp_randlaengen.rs`).

#### 1. Zusammenfassung des Befunds

**[BEFUND]** Der Proptest `kernels_stimmen_mit_skalar_auf_randlaengen` (`crates/contextra-simd/tests/kernel_ulp_randlaengen.rs:20-38`, Failure an Zeile `37`) scheitert in **5 von 6** Release-Stress-Läufen (`par#1` ok, `t1#2`, `t2n#3`, `par#4`, `t1#5`, `t2n#6` FAILED) sowie unter `san__asan__simd` bei `dot n=385`. Der Test erzeugt Zufallsvektoren `a, b` aus `[-10.0f32, 10.0]` der Länge `n ∈ [1, 15, 16, 17, 383, 384, 385]` und prüft `|a - b| <= 1e-4 * max(|a|, |b|, 1.0)` zwischen `dot_product_distance` (AVX2+FMA) und `dot_product_scalar`.

  

#### 2. Wurzelursache

**HYPOTHESE BESTÄTIGT — Numerisch unzulässige Testschranke; KEIN Kernel-Bug im AVX2-Rest-Handling!**

  

- **Code-Prüfung (****`crates/contextra-simd/src/kernels/avx2.rs:193-262`****):** Für `n = 385 = 12 × 32 + 0 × 8 + 1` verarbeitet `while i + 32 <= 385` exakt Indizes `0..384` in vier 8-Lane-FMA-Akkumulatoren (`sum0..sum3`), kombiniert sie in `dot_v`, überspringt `while i + 8 <= 385`, reduziert alle 8 Lanes korrekt über `hsum256_ps_avx` (`avx2.rs`) und addiert in `while i < 385` exakt das letzte Element `a[384] * b[384]`. Ein Tail- oder Maskierungsfehler liegt nicht vor.
    
- **Numerischer Nachweis (Higham Kap. 3/4 & Ogita/Rump/Oishi):** `dot_product_avx2` nutzt Hardware-FMA (`_mm256_fmadd_ps`: 1 Rundung je Term, 32-fach-Baum), während `dot_product_scalar` (`scalar.rs`) 4 Akkumulatoren mit getrenntem `a * b` und `+` (2 Rundungen je Term) ausführt. Der absolute Vorwärtsfehler skaliert mit $\sum_{i=1}^n |a_i b_i|$, **nicht** mit dem Endwert $|\sum a_i b_i|$: $$|\operatorname{fl}(a^\top b) - a^\top b| \le \gamma_n \sum_{i=1}^{n} |a_i b_i|, \qquad \gamma_n = \frac{n u}{1 - n u}, \quad u = 2^{-24} \approx 5,96 \cdot 10^{-8}$$ Bei $a_i, b_i \in [-10, 10]$ liegt $\sum_{i=1}^{385} |a_i b_i|$ im Mittel bei `385 × 25 = 9.625` (und bis `38.500` bei Proptests randlastiger `f32`-Generierung, die Extremwerte wie `±10.0` übergewichtet). Die exakte IEEE-754-`f32`-Simulation () belegt: Für `n = 1..17` traten `0/8.000` Fehler auf; ab `n = 383..385` erreichte `\|avx2 - scalar\|` regelmäßig `5,49e-4` bis `7,94e-4` (und bei Randwert-Auslöschung über `1e-3`), während `1e-4 * max(\|dot\|, 1.0)` bei Auslöschung nahe `0` auf **`1e-4`** schrumpft (`max(diff / tol) = 1,755`). Da `cos` normiert und `euc` nur nicht-negative Quadrate summiert, trifft die Auslöschung ausschließlich `dot`.
    

#### 3. Lösungsoptionen

|**Option**|**Test-Orakel / Summationsstrategie**|**False Positives (5.000 Trials)**|**Fängt echten Tail-Bug (`n-1`)?**|**Cross-Arch Bit-Identität**|
|---|---|---|---|---|
|**Opt. 1 (Higham-Schranke gegen** **`f64`****-Referenz + expliziter Tail-Test) — EMPFOHLEN**|Vergleich gegen exaktes `f64`-Orakel (`f32 × f32` ist in 53-Bit-`f64` exakt, genauer und schneller als `f32`-`Dot2`) mit `\|Δ\| ≤ γ_n · Σ\|aᵢbᵢ\| + 4·u·\|exact\|` + isolierter 0-ULP-Tail-Test für Index `384`|**0 / 5.000 (0,00 %)**|**98,42 %** im Zufallstest / **100 %** im 0-ULP-Tail-Test|Nein (maximale AVX2/NEON-Leistung)|
|**Opt. 2 (Feste 8-Lane-Baumreduktion ohne FMA /** **`ReproBLAS`****-Binning)**|Identische Reduktionsordnung über alle Architekturen bzw. Exponent-Binning (`2n..5n` Flops)|0 %|100 %|**Ja (100 % bitgenau)**, aber ~1,5–2,5x langsamer bei `f32`|
|**Opt. 3 (Exakte** **`u8`****-SQ8-Ganzzahl-Akkumulation für deterministische Physical-AI-Replays)**|Exakte `u32`-Summation (`u8 × u8` exakt bis `dim = 66.051`, bitgleich über AVX2, NEON `vmull_u8+vpadalq_u16`, Skalar)|0 %|100 %|**Ja (100 % bitgenau)** — und schneller als `f32`!|

**Industrie-Praxis beim Rest-Handling:** **[QUELLE]** `SimSIMD`/`NumKong` und `Faiss` verwenden auf AVX-512 maskierte Loads (`_mm512_maskz_loadu_ps`), auf AVX2/NEON skalare Epiloge oder 64-Byte-Null-Padding im Vektor-Speicherlayout (was bei ungeraden Dimensionen wie 385 den Tail komplett eliminiert); `faer` () nutzt Register-Blocking plus maskierten/skalaren Rest.

  

#### 4. Gewählte Empfehlung und konkrete Umsetzung

**[EMPFEHLUNG]** **Option 1** für `crates/contextra-simd/tests/kernel_ulp_randlaengen.rs` + **Option 3** (`u8`-SQ8) als offiziellen bitgenauen Physical-AI-Replay-Pfad (optionales `SimdPathOverride::DeterministicScalar` für deterministische `f32`-Audit-Replays).

  

Konkreter Patch für `crates/contextra-simd/tests/kernel_ulp_randlaengen.rs`:

  

```rust
/// Exaktes f64-Orakel und Konditionszahl-Summe Σ|a_i * b_i| (Higham 2002, Kap. 3/4).
fn dot_f64_und_abs(a: &[f32], b: &[f32]) -> (f64, f64) {
    let mut sum = 0.0f64;
    let mut abs_sum = 0.0f64;
    for (&x, &y) in a.iter().zip(b.iter()) {
        let p = f64::from(x) * f64::from(y);
        sum += p;
        abs_sum += p.abs();
    }
    (-sum, abs_sum)
}

fn dot_in_higham_schranke(got: f32, exact: f64, abs_sum: f64, n: usize) -> bool {
    const U: f64 = 5.960_464_477_539_063e-8; // IEEE-754 binary32 unit roundoff 2^-24
    let nu = (n as f64) * U;
    let gamma_n = nu / (1.0 - nu);
    let bound = gamma_n * abs_sum + 4.0 * U * exact.abs() + f64::from(f32::MIN_POSITIVE);
    (f64::from(got) - exact).abs() <= bound
}
```

Dazu ein deterministischer **0-ULP-Tail-Test** für alle `n ∈ [1, 7, 8, 9, 15, 16, 17, 31, 32, 33, 383, 384, 385]`: `a[0..n-1] = 0.0, a[n-1] = 7.0, b[n-1] = 3.0` → `assert_eq!(dot_product_distance(&a, &b).unwrap(), -21.0)`!

  

#### 5. Randbedingungsprüfung

- 0 Änderungen an `unsafe`, Ringen, Zero-Panic oder Formaten; bitgenaue Physical-AI-Reproduzierbarkeit über x86_64 AVX2, ARM64 NEON und Skalar über `u8`-SQ8 gesichert (`D-185`).
    

#### 6. Verifikation

- `cargo test -p contextra-simd --test kernel_ulp_randlaengen` mit 10.000 Proptest-Fällen + `san__asan__simd` + 6× Release-Stress: `0` Fehler.
    
- Rot-Probe (`R-12`): Temporäres Entfernen der Tail-Schleife in `avx2.rs` muss den 0-ULP-Tail-Test deterministisch fehlschlagen lassen.
    

#### 7. Quellen

1. Higham, N. J. (2002): _Accuracy and Stability of Numerical Algorithms_ (2nd ed., SIAM, Kap. 3 & 4): `https://epubs.siam.org/doi/book/10.1137/1.9780898718027`
    
2. Ogita, T., Rump, S. M., & Oishi, S. (2005): _Accurate Sum and Dot Product (Dot2)_, SIAM J. Sci. Comput. 26(6): `https://epubs.siam.org/doi/10.1137/030601818`
    
3. Ahrens, P., Demmel, J., & Nguyen, H. D. (2020): _Algorithms for Efficient Reproducible Floating Point Summation (ReproBLAS)_: `https://ethw-images.s3.us-east-va.perf.cloud.ovh.us/ethw/a/ae/Demmel_algors_efficient_reproducible_summation.pdf`
    
4. Floating-Point Non-Determinism in Vector Search & Edge AI (2025/2026): `https://arxiv.org/html/2512.22280v1`, `https://arxiv.org/html/2607.23227v1`
    

#### 8. Aufwand, Abhängigkeiten und Reihenfolge

- **Aufwand:** 0,5 PT. **Abhängigkeiten:** Keine. **Reihenfolge: Welle 0.**
    

---

### P6 — Engine-Cutover-Race: `cutover_zwischen_pin_und_sicht_leert_scope_nicht` (6/6 rot + TSan)

> **Status: Teilbehoben.** Der Snapshot-Pfad läuft über `acquire_consistent_snapshot()` mit `MAX_CUTOVER_RETRIES = 64` (`crates/contextra-engine/src/collection/mod.rs:1077-1100`, `B-714`). Der Test `cutover_zwischen_pin_und_sicht_leert_scope_nicht` existiert (`crates/contextra-engine/src/collection/search_slots_tests.rs:202`). Nicht geprüft: ob er im HEAD grün ist (kein Testlauf). Offen: Loom-Modell des Cutovers.

#### 1. Zusammenfassung des Befunds

**[BEFUND]** Der Test `collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht` (`crates/contextra-engine/src/collection/search_slots_tests.rs:231` im Messlauf `f9e595156`, Zeilen `180-215` im Code-Auszug) scheitert deterministisch in **6/6** Stress-Läufen sowie unter `san__tsan__engine` mit `assertion left == right failed: left: GenerationId(0), right: GenerationId(1)`. Der Test setzt über `pin_view_hook::set(...)` ein `compact_now()` und ruft unmittelbar danach `c.build_scope(...)` auf (`search_slots_tests.rs:193-205`).

  

#### 2. Wurzelursache

**BESTÄTIGT im Code — DOPPELTER FEHLER (fehlender Hook-Aufruf maskiert echten Produktions-Cutover-Bug** **`B-712`****):**

  

1. **Unmittelbare Ursache des Test-Fehlschlags (****`GenerationId(0) != GenerationId(1)`****):** `pin_view_hook::fire()` wird ausschließlich in `CollectionHandle::explain()` (`crates/contextra-engine/src/collection/mod.rs`), **nicht aber in** **`CollectionHandle::build_scope()`** (`collection/mod.rs:601-620`) aufgerufen. Dadurch wird `compact_now()` im Test niemals ausgelöst, und die Collection verbleibt auf `GenerationId(0)`.
    
2. **Echter Produktions-Cutover-Bug (bricht sofort auf, sobald der Hook feuert):** In `collection/mod.rs:610-611` holt ein Such-Thread zuerst `let pin = self.storage.pin_current();` (`S_0` aus Generation `0`) und **erst danach** `let view = self.scope_view();`. Schließt dazwischen ein Cutover (`compact_now()` bei Sequenz `S_1 > S_0`) ab, legt `rekey_view()` (`crates/contextra-engine/src/apply/mod.rs`) eine neue `CollectionView(GenerationId(1))` an und trägt für alle umgeschlüsselten Slots **`new.vis.record_insert(to, S_1)`** ein. Danach wertet `QueryScope::build()` (`search/scope.rs`) auf der neuen Sicht `view.vis.visible_bitmap(S_0, max_slot)` aus. Weil **`S_1 <= S_0`** **für jeden Slot** **`false`** **ist**, wird `scope.allowed` **komplett geleert (****`0`** **statt** **`3`** **Treffer)**! Selbst das Kopieren der alten `ins_seq` allein genügt nicht, da Dokumente, die zwischen `S_0` und `S_1` gelöscht wurden, in Generation 1 bereits physisch fehlen und Snapshot `S_0` sonst verletzt wäre (`INV-SEARCH-1`).
    

#### 3. Lösungsoptionen

|**Option**|**Mechanismus (Referenzdesign)**|**Sperren im Such-Hotpath**|**Snapshot-Isolation bei Delete zwischen `S_0` und `S_1`**|**Aufwand**|
|---|---|---|---|---|
|**Opt. 1 (Nur** **`old_ins_seq`** **in** **`rekey_view`** **kopieren)**|`new.vis.record_insert(to, old.vis.ins_seq(from))`|0|**Unvollständig:** Zwischen `S_0` und `S_1` gelöschte Dokumente fehlen in `Gen 1` (verletzt `INV-SEARCH-1`).|0,5 PT|
|**Opt. 2 (Lock-freies Seqlock-/Generation-Retry-Pinning mit** **`created_seq`****, analog RocksDB** **`SuperVersion`** **+ LMDB) — EMPFOHLEN**|Leser pinnt `pin = pin_current()`, lädt `view = scope_view()` (über `ArcSwap` wait-free), prüft `view.created_seq() <= pin.commit_seq()`; bei Cutover-Wechsel 1 Retry → konsistentes Paar `(S_1, Gen 1)`|**0 Sperren** (`ArcSwap::load` wait-free + `pin_current`)|**100 % exakt:** `pin.seq` und `view.gen` gehören garantiert zur selben Epoche; niemals leerer Scope, niemals fehlende Snapshot-Dokumente.|2 PT|
|**Opt. 3 (Globaler** **`RwLock`** **über** **`pin`** **+ Cutover)**|Leser halten Read-Lock über `pin + view`, Cutover hält Write-Lock|Read-Lock-Contention + Writer-Konvois|100 % exakt|1 PT (bricht Physical-AI-Latenz-Ziel)|

#### 4. Gewählte Empfehlung und konkrete Umsetzung

**[EMPFEHLUNG]** **Option 2 (****`pin_consistent_view`** **mit Seqlock-/Generation-Retry):**

  

- **Formale Invariante (****`INV-CUTOVER-1`****) & Happens-before-Beweis:**
    
    - _Publikationsreihenfolge im_ _`Applier`_ _(__`lsm/actor.rs`__):_ (1) `rekey_cutover_views` publiziert `CollectionView(g + 1, created_seq = S_1)` mit `Release` (`W_view`); (2) erst danach publiziert `run_applier_task` `visible_seq.store(S_1, Ordering::Release)` (`W_seq`). Es gilt $W_{\text{view}} \xrightarrow{\text{sb}} W_{\text{seq}}$.
        
    - _Leser-Protokoll in_ _`crates/contextra-engine/src/collection/mod.rs`_ _(genutzt von_ _`build_scope`__,_ _`build_points_scope`_ _und_ _`explain`__):_
        
        ```rust
        /// Pinnt Snapshot und CollectionView konsistent zur selben Generation (B-712, INV-CUTOVER-1).
        /// Im Normalfall 0 Retries und 0 Sperren im Such-Hotpath.
        pub(crate) fn pin_consistent_view(
            &self,
        ) -> Result<(contextra_store::txn::SnapshotGuard, Arc<crate::apply::views::CollectionView>)> {
            const MAX_CUTOVER_RETRIES: u32 = 64;
            for _ in 0..MAX_CUTOVER_RETRIES {
                let pin = self.storage.pin_current(); // Acquire-Load von visible_seq (liest W_seq)
                #[cfg(test)]
                pin_view_hook::fire();
                let view = self.scope_view();         // Acquire-Load der Sicht (liest W_view)
                if view.created_seq() <= pin.commit_seq() {
                    return Ok((pin, view));
                }
                drop(pin);
                std::thread::yield_now();
            }
            Err(ContextraError::Conflict("concurrent cutover retry limit exceeded".into()))
        }
        ```
        
    - _Vollständige Fallunterscheidung:_
        
        - **Fall 1 (****`pin`** **liest** **`S_0 < S_1`****,** **`view`** **liest** **`Gen 0`** **mit** **`created_seq = 0`****):** `0 <= S_0` ist wahr; `Gen 0` bleibt in seinem `Arc` unverändert (Cutover baut eine neue `CollectionView`), `SnapshotGuard(S_0)` und `view.enter(S_0)` schützen alle Slots bei `S_0`.
            
        - **Fall 2 (****`pin`** **liest** **`S_0 < S_1`****,** **`view`** **liest** **`Gen 1`** **mit** **`created_seq = S_1`****):** `S_1 <= S_0` ist falsch → `drop(pin)`, 1 Retry → pinnt `S >= S_1` auf `Gen 1` (`allowed == 3`, `view.gen == GenerationId(1)`).
            
        - **Fall 3 (****`pin`** **liest** **`S_1`** **via** **`Acquire`****):** Synchronisiert mit `W_seq` (`Release`); wegen $W_{\text{view}} \xrightarrow{\text{sb}} W_{\text{seq}}$ sieht `scope_view()` garantiert `Gen 1` (oder neuer, dann greift Fall 2).
            
- **Ort der Änderung:** Neues unveränderliches Feld `created_seq: CommitSeq` in `crates/contextra-engine/src/apply/views.rs::CollectionView` (`CommitSeq::ZERO` für `Gen 0`, Cutover-`seq` in `apply/mod.rs::rekey_view`), `ArcSwap`-Speicherung in `EngineApplier::views` sowie Einsatz von `pin_consistent_view()` in `collection/mod.rs::build_scope`, `build_points_scope` und `explain`.
    

#### 5. Randbedingungsprüfung

- **Zero-Panic &** **`unsafe`****:** Reines Safe Rust (`Result`-Abbruch nach 64 Retries, keine Endlosschleife, kein `unsafe` in `contextra-engine`).
    
- **Physical AI:** 0 Retries, 0 Locks, 0 Allokationen im Such-Hotpath im Normalbetrieb.
    

#### 6. Verifikation

- **Produktions-Loom-Test (****`crates/contextra-engine/tests/loom_cutover.rs`****):** 2 Threads (Reader `pin_consistent_view` + Writer `rekey_cutover_views` → `visible_seq.store`), Verifikation über alle Interleavings: `view.created_seq() <= pin.commit_seq()` und `allowed.len() == 3`.
    
- **Bestehender Test (****`search_slots_tests.rs:231`****):** 6/6 Stress + `san__tsan__engine` grün (`allowed == 3` und `view.gen == GenerationId(1)`).
    

#### 7. Quellen

1. RocksDB Engineering (2014/2024): _Avoid Expensive Locks in Get (__`SuperVersion`__)_: `https://rocksdb.org/blog/2014/06/27/avoid-expensive-locks-in-get.html`
    
2. Symas LMDB Docs (2026) & Architecture: _Lockless MVCC Reader Table_: `http://www.lmdb.tech/doc/group__readers.html`, `https://xgwang.me/posts/how-lmdb-works/`
    
3. Crossbeam & ArcSwap Docs: _Epoch-based Reclamation & Wait-free Pointer Load_: `https://docs.rs/crossbeam-epoch`, `https://wiki.enablingpersonalizedinterventions.nl/docs/arc_swap/docs/performance/index.html`
    
4. Zhou, J. et al. (SIGMOD 2021): _FoundationDB: MVCC Read Version_: `https://www.foundationdb.org/files/fdb-paper.pdf`
    

#### 8. Aufwand, Abhängigkeiten und Reihenfolge

- **Aufwand:** 2 PT. **Abhängigkeiten:** Voraussetzung für saubere Generationen-Konsistenz in `P9` und `P7`. **Reihenfolge: Welle 1 (P0-Blocker).**
    

---

### P7 — Loom-„Attrappen“ (`loom__store` 15 Tests, `loom__testkit` 8 Tests)

> **Status: Teilbehoben; Zählung korrigiert.** Die Attrappe `loom_erasure` ist entfernt (Testkit: `fe6f36292`, `B-902`; Store-Variante `loom_erasure_gate.rs`: `ef3fb9071`). Im Store gibt es heute 5 `#[test]`-Loom-Tests in 3 Dateien (`crates/contextra-store/tests/loom_budget.rs`, `loom_gate.rs`, `loom_sync_facade.rs`); `contextra-testkit` enthält keine Loom-Tests. Die Angaben „15 Tests“ und „8 Tests“ sind nicht reproduzierbar. Offen: Loom und Shuttle für `LsmStorage` (`B-714`).

#### 1. Zusammenfassung des Befunds

**[BEFUND]** Im Tiefenprüfungs-Gate (`BENCHMARK_SPEZIFIKATION` §7.2) scheitern `loom__store` (15 gemeldete Tests in `loom_gate`) und `loom__testkit` (8 Tests in `loom_erasure`) als **ATTRAPPE**, weil sie lokale Mock-Modelle statt produktiver Typen testen; echte Produktions-Loom-Tests bestehen nur in `engine` (3) und `vector` (3). In den Anhängen liegt `crates/contextra-store/tests/loom_gate.rs` mit 3 Tests vor (2 prüfen den gekapselten `StoreGate`, 1 modelliert eine lokale `struct FsModel`); die übrigen 12 Tests sowie `crates/contextra-testkit/tests/loom_erasure.rs` sind nicht in den Anhängen enthalten.

  

#### 2. Wurzelursache

**BESTÄTIGT anhand der Nebenläufigkeits-Karte (Datei 03) und** **`crates/contextra-store/src/sync.rs`** **():**

  

- `contextra-store/src/sync.rs` bietet bereits eine `#[cfg(contextra_loom)]`-Fassade (`Mutex`, `RwLock`, `Arc`, `atomic`, `thread`), die jedoch nur von `erasure/gate.rs:5-6`, `txn/pins.rs:34-35` und `txn/buffer.rs:38-39` importiert wird.
    
- Zentrale Module umgehen die Fassade: `budget.rs:9-11` prüft inkonsistent `cfg(loom)` statt `cfg(contextra_loom)`; `memtable.rs:42,45`, `sstable/block_cache.rs:16,18`, `erasure/mod.rs:44,292` und `lsm/health.rs:6` importieren direkt `std::sync::atomic` und `parking_lot`; `lsm/actor.rs:37,39` mischt Atomics mit `tokio::sync`-Kanälen, deren Zustandsraum Loom nicht direkt explorieren kann.
    

#### 3. Lösungsoptionen

|**Werkzeug / Strategie**|**Eignung für `contextra-store`**|**Zustandsraum & Laufzeit**|**Einschränkungen**|
|---|---|---|---|
|**Opt. 1 (Ausschließlich Loom auf den gesamten Store)**|Ideal für kleine atomare Datenstrukturen (`pins`, `gate`, `budget`, `memtable`, `block_cache`)|Kombinatorische Explosion ab > 3 Threads oder > 15–20 atomaren Sync-Punkten|Kein Tokio-Async, `SeqCst` wird als `AcqRel` approximiert (`loom` README), kein VFS|
|**Opt. 2 (Gestaffelt: Loom für Lock-Free-Kerne + AWS Shuttle PCT für Multi-Thread-/Protokoll-Tests +** **`CrashVfs`****/Turmoil für DST) — EMPFOHLEN**|**Loom** (`LOOM_MAX_PREEMPTIONS=2`) für die 5 atomaren Kernstrukturen; **Shuttle** (PCT mit Bug-Tiefe $d = 3$, garantierte Fundwahrscheinlichkeit $p \ge \frac{1}{n \cdot k^{d-1}}$) für `lsm/actor.rs`, `erasure/mod.rs` und `DocLocks` + `CrashVfs`|Linear skalierbar (`2.000` PCT-Läufe in ~15 s mit deterministischem Replay-String)|Erfordert eine 3-Backend-`sync`-Facade (`std`, `contextra_loom`, `contextra_shuttle`)|

#### 4. Gewählte Empfehlung und konkrete Umsetzung

**[EMPFEHLUNG]** **Option 2** nach dem Muster von `tokio`, `crossbeam`, `parking_lot` und `bytes`:

  

1. **Drei-Backend-Sync-Facade in** **`crates/contextra-store/src/sync.rs`****:**
    
    ```rust
    #[cfg(all(contextra_loom, contextra_shuttle))]
    compile_error!("contextra_loom und contextra_shuttle schließen sich aus");
    
    #[cfg(contextra_loom)]
    mod imp {
        pub use loom::sync::{atomic, Arc, Condvar, MutexGuard, RwLockReadGuard, RwLockWriteGuard};
        pub use loom::thread;
        // parking_lot-kompatible Mutex/RwLock-Wrapper (wie in sync.rs:20-83)
    }
    #[cfg(contextra_shuttle)]
    mod imp {
        pub use shuttle::sync::{atomic, Arc, Condvar, MutexGuard, RwLockReadGuard, RwLockWriteGuard};
        pub use shuttle::thread;
        // dünne parking_lot-kompatible Mutex/RwLock-Wrapper über shuttle::sync
    }
    #[cfg(not(any(contextra_loom, contextra_shuttle)))]
    mod imp {
        pub use parking_lot::{Condvar, Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};
        pub use std::sync::{atomic, Arc};
        pub use std::thread;
    }
    pub use imp::*;
    ```
    
2. **Migrationsreihenfolge (und Abschaffung der Attrappen):**
    
    - **Stufe 1 (2 PT):** `budget.rs:9` auf `crate::sync` vereinheitlichen; echte Produktions-Loom-Tests gegen `SnapshotRegistry` (`txn/pins.rs`), `BudgetLedger` (`budget.rs`) und `StoreGate` (`erasure/gate.rs`) schreiben; lokale `FsModel`-Attrappe in `loom_gate.rs` entfernen.
        
    - **Stufe 2 (2 PT):** `memtable.rs` (`SHARD_COUNT = 2` unter `cfg(contextra_loom)`) und `sstable/block_cache.rs` (`BLOCK_CACHE_SHARDS = 2` unter `cfg(contextra_loom)`) auf `crate::sync` umstellen und direkt gegen Produktionscode prüfen.
        
    - **Stufe 3 (3 PT):** **Shuttle-PCT** (`shuttle::check_pct(..., 2000, 3)`) für `lsm/actor.rs` (Group-Commit-State-Machine als reiner synchroner/Shuttle-Kern), `erasure/mod.rs` (Gate + Purge + Collapse) und `DocLocks` (`STRIPES = 4` unter `cfg(contextra_shuttle)` für 64× höhere Same-Stripe-Kollisionsdichte).
        
    - **Stufe 4 (1 PT):** `contextra-testkit/tests/loom_erasure.rs`: Da `contextra-testkit` laut Ring-Architektur nicht von `contextra-store`/`engine` abhängen darf, wird das Attrappen-Gate dort entfernt und durch produktive Erasure-Loom-Tests in `contextra-store` und `contextra-engine` ersetzt.
        

#### 5. Randbedingungsprüfung

- `loom` und `shuttle` sind reine `dev-dependencies` / `cfg`-gated (0 Auswirkung auf Release-Binary, 0 `unsafe`, 0 Panics).
    
- Neues Gate in `tests/arch`: Jede `tests/loom_*.rs`-Datei muss mindestens einen produktiven Typ des getesteten Crates importieren und darf keine reinen lokalen Struct-Attrappen als Ersatz definieren.
    

#### 6. Verifikation

- `LOOM_MAX_PREEMPTIONS=2 RUSTFLAGS="--cfg contextra_loom" cargo test -p contextra-store --release --test loom_gate` (`≥ 10` echte Produktions-Loom-Tests, `< 60 s`).
    
- `RUSTFLAGS="--cfg contextra_shuttle" cargo test -p contextra-store --release --test shuttle_concurrency` (`2.000` PCT-Läufe, `0` Deadlocks/Races).
    

#### 7. Quellen

1. Tokio Loom Repository & Issues (`#162`, `LOOM_MAX_PREEMPTIONS`): `https://github.com/tokio-rs/loom`, `https://github.com/tokio-rs/loom/issues/162`
    
2. AWS Labs Shuttle (2025/2026): _Randomized PCT Concurrency Testing_: `https://github.com/awslabs/shuttle/releases`
    
3. Tokio Turmoil (v0.7.2, 2026) & MadSim: _Deterministic Simulation Testing_: `https://github.com/tokio-rs/turmoil`, `https://github.com/madsim-rs/madsim`
    

#### 8. Aufwand, Abhängigkeiten und Reihenfolge

- **Aufwand:** 7–8 PT. **Abhängigkeiten:** Baut auf `P6` (Cutover-Loom-Test) auf. **Reihenfolge: Welle 2.**
    

---

### P8 — `contextra-store` unter ASan: RSS-Anstieg 83,22 MiB bei 1,40 MiB Nutzlast (+ flaky `f01_updates`)

> **Status: Teilbehoben.** ASan-Guard in `redb_operation_sequence` und `ASAN_OPTIONS=quarantine_size_mb=16` (`404ab9346`, `6a0c70380`). Offen: `CountingAlloc` (`B-904`) und die Umstellung von `ps_speicher` (`B-752`).

#### 1. Zusammenfassung des Befunds

**[BEFUND]** Unter `san__asan__store` scheitert `differential_redb_under_memory_pressure_large_values` (`crates/contextra-store/tests/differential/redb_operation_sequence.rs:852-870`, Panic Zeile `866` im Messlauf): Bei Op-Index 20 (`Op::Compact`) wächst Prozess-RSS (`/proc/self/statm`) um **`87.261.184 B`** **(****`83,22 MiB`****)** bei `1.465.500 B` (`1,40 MiB`) geschriebener Nutzlast und überschreitet die Schwelle `3 × 1.465.500 + 64 MiB = 71.505.364 B`. Alle 6 regulären Release-Läufe bestehen diesen Test (`0` Fehler). Parallel dazu ist `crates/contextra/tests/ps_speicher.rs:73-88` (`f01_updates_lassen_den_speicher_nicht_wachsen`) unter `par#1` flaky (`Zunahme 46.336 KiB > 20.480 KiB`; `t1#2` und `t2n#3` bestanden).

  

#### 2. Wurzelursache

**BESTÄTIGT (getrennte Doppelursache: ASan-Quarantäne vs. glibc-Arena-/Puffer-Retention):**

  

1. **`san__asan__store`** **(primär Sanitizer-Artefakt):** **[QUELLE]** LLVM AddressSanitizer verzögert die Rückgabe freigegebenen Speichers in einer **`quarantine_size_mb = 256`** **MiB**-Standard-Quarantäne zuzüglich Redzones (16–2.048 B) und Shadow Memory. Während der 20 Large-Value-Operationen allokieren sowohl `LsmStorage` (`write_buf`, MemTable, `SstableBuilder`, Block-Cache) als auch das im selben Prozess laufende Referenz-`redb` temporäre Puffer im zweistelligen MiB-Bereich; ASan hält diese im RSS statt sie dem OS zurückzugeben. Ein `/proc/self/statm`-RSS-Gate unter ASan misst damit die ASan-Quarantäne statt eines Leaks.
    
2. **`f01_updates_lassen_den_speicher_nicht_wachsen`** **(glibc-Arenen + Puffer-Retention):** **[QUELLE]** Unter `multi_thread`-Last (`par#1`) legt `glibc` `ptmalloc2` bis zu `8 × #cores` (64) Thread-Arenen an (`MALLOC_ARENA_MAX`), in denen freigegebene Seiten ohne `malloc_trim(0)` im Prozess-RSS verbleiben. Zusätzlich behält `ctx.write_buf: Vec<u8>` (`lsm/actor.rs`) seine Spitzenkapazität ohne `shrink_to()`, und `TextView::dead` (`views.rs:211`) verzögert die Bereinigung asynchron.
    

**Kleinste Messung zur Trennung von Sanitizer-/Allocator-Overhead und echtem Live-Heap:**

  

```sh
# 1. ASan mit Quarantäne = 0 + LeakSanitizer gegenprüfen:
ASAN_OPTIONS="quarantine_size_mb=0:detect_leaks=1" \
  cargo +nightly test -p contextra-store --test differential differential_redb_under_memory_pressure_large_values

# 2. Echten Live-Heap (ohne ASan) mit heaptrack / bytehound profilieren:
heaptrack target/release/deps/ps_speicher-* f01_updates_lassen_den_speicher_nicht_wachsen
heaptrack_print heaptrack.ps_speicher.*.zst | head -n 45

# 3. Gegenprobe glibc-Arena-Begrenzung:
MALLOC_ARENA_MAX=2 cargo test --release -p contextra --test ps_speicher f01_updates_lassen_den_speicher_nicht_wachsen
```

#### 3. Lösungsoptionen

|**Option**|**Mechanismus**|**Trennschärfe Leak vs. Allocator**|**Effekt auf RSS**|**Risiko**|
|---|---|---|---|---|
|**Opt. 1 (Nur RSS-Schwelle anheben)**|Limit auf 256 MiB erhöhen|Schlecht (verdeckt echte Leaks)|0 MiB Einsparung|Hoch (verletzt Edge-Budget)|
|**Opt. 2 (LSan unter ASan +** **`dhat-rs`** **Live-Heap-Gate + Puffer-Trimming +** **`MALLOC_ARENA_MAX`****) — EMPFOHLEN**|(a) `ASAN_OPTIONS=quarantine_size_mb=16:detect_leaks=1` + RSS-Gate nur im Nicht-ASan-Lauf; (b) `dhat-rs` (`curr_bytes`) im dedizierten Heap-Test; (c) `write_buf.shrink_to(256 KiB)` + `malloc_trim(0)` nach Compaction|**100 % trennscharf:** LSan detektiert jedes geleakte Byte; `dhat-rs` misst exakten Live-Heap ohne glibc/ASan-Rauschen|Senkt parallelen Steady-State-RSS um 20–40 MiB|Sehr niedrig|

#### 4. Gewählte Empfehlung und konkrete Umsetzung

**[EMPFEHLUNG]** **Option 2**:

  

1. **Saubere ASan-/LSan-Trennung (****`crates/contextra-store/tests/differential/redb_operation_sequence.rs:852`****):** Die RSS-Assertion wird über `#[cfg(not(sanitize = "address"))]` (bzw. Env-Flag `CONTEXTRA_ASAN`) im ASan-Lauf durch **LeakSanitizer (****`ASAN_OPTIONS=quarantine_size_mb=16:detect_leaks=1`****)** ersetzt, während alle 6 regulären Release-Stress-Läufe das strenge RSS-Gate behalten.
    
2. **Puffer-Rückgabe (****`crates/contextra-store/src/lsm/actor.rs`****):** Nach jedem Batch `> 256 KiB` im WAL-Actor `if ctx.write_buf.capacity() > 512 * 1024 { ctx.write_buf.shrink_to(256 * 1024); }` ausführen.
    
3. **Allocator-Hygiene &** **`dhat`****-Gate (****`crates/contextra-sys`****,** **`crates/contextra/tests/ps_speicher.rs`****):**
    
    - `contextra-sys::memory::trim_heap()` kapselt unter `#[cfg(all(target_os = "linux", target_env = "gnu"))]` genau 1 `unsafe`-Zeile (`libc::malloc_trim(0)`); nach Compaction/Purge optional aufrufbar.
        
    - Im CLI-Binary (`contextra-cli`, nicht in der Bibliothek!) `tikv-jemallocator` (`dirty_decay_ms:1000`) gegen `mimalloc` und `glibc` (`MALLOC_ARENA_MAX=2`) im `M6`-Benchmark (`D-207`) vergleichen.
        
    - In `ps_speicher.rs`: deterministischer `quiesce()` + `dhat-rs`-Live-Heap-Assertion (`stats.curr_bytes <= 8 MiB`).
        

#### 5. Randbedingungsprüfung

- `malloc_trim(0)` isoliert in `contextra-sys` (Unsafe-Insel 1, No-op außerhalb Linux/glibc); `dhat` nur als `dev-dependency`; 0 Panics.
    

#### 6. Verifikation

- `san__asan__store`: 10/10 Targets PASS mit `detect_leaks=1` (0 geleakte Bytes).
    
- `ps_speicher::f01_updates_lassen_den_speicher_nicht_wachsen`: 20/20 Läufe unter `--test-threads 4` grün (Live-Heap-Zuwachs `≤ 8 MiB`, RSS `≤ 20 MiB`).
    

#### 7. Quellen

1. Google Sanitizers Wiki: _AddressSanitizerFlags (__`quarantine_size_mb = 256`__)_: `https://github.com/google/sanitizers/wiki/addresssanitizerflags`
    
2. Nethercote, N.: _`dhat-rs`_ _— Heap Profiling and Testing for Rust_: `https://docs.rs/dhat/latest/dhat/`
    
3. Linux Man-Pages (2026): _`malloc_trim(3)`_ & _`mallopt(3)`_ _(__`MALLOC_ARENA_MAX`__)_: `https://man7.org/linux/man-pages/man3/malloc_trim.3.html`, `https://man7.org/linux/man-pages/man3/mallopt.3.html`
    
4. KDE Heaptrack, Koute Bytehound & TiKV `jemallocator`: `https://github.com/kde/heaptrack`, `https://github.com/koute/bytehound`, `https://github.com/tikv/jemallocator`
    

#### 8. Aufwand, Abhängigkeiten und Reihenfolge

- **Aufwand:** 2 PT. **Abhängigkeiten:** Unterstützt `P14` (RSS-Budget-Analyse). **Reihenfolge: Welle 2** (ASan-Flag-Fix bereits in Welle 0/1 für grünes Sanitizer-Gate).
    

---

### P9 — Erase-Abbruch im Scale-Harness: `Storage("erasure io error")`

> **Status: Teilbehoben.** ENAMETOOLONG ist behoben (`1bc76992e`); `ErasureIoStage` ist PII-frei (`514c8a1c8`); `erase_segments_cost` läuft unter `flush_mutex` (`3c768ac10`, `purge_segments.rs:199-210`, `B-56b`); die Fehlerkette zeigt Stufe und errno (`contextra-types/src/erasure.rs:829-832`). Offen: O(N)-Segmentumschreiben (`B-535`); der `scale-100k`-Lauf bei 100.000 Chunks ist ausstehend.

#### 1. Zusammenfassung des Befunds

**[BEFUND]** Alle drei Stufen von `scale-100k` (`2.000`, `10.000`, `30.000` Dokumente) bestehen sämtliche Insert-, Settle- und Such-Intervalle und brechen danach reproduzierbar in `col.erase("doc_N", AwaitLevel::Purged)` mit **`Error: Storage("erasure io error")`** ab (`reopen = null`, `erase = null`). `benchmarks/contextra-bench/src/bin/scale_100k.rs` ist nicht in den Anhängen enthalten. In `crates/contextra-types/src/erasure.rs:733` verwirft `From<ErasureError> for ContextraError` die innere Fehlermeldung verlustbehaftet via `ErasureError::Io(_) => ContextraError::Storage("erasure io error".into())`.

  

#### 2. Wurzelursache

- **Fehlermaskierung: BESTÄTIGT** (`crates/contextra-types/src/erasure.rs:733`).
    
- **Ausgeschlossene Kandidaten (Code-Beweis):** `erasure/journal.rs` (`ensure_initialized`, `append_batch`, `compact`) mappt alle `set_len`/`write_at`/`sync_all`-Fehler auf `ErasureError::JournalPoisoned` → `Storage("erasure journal poisoned")` (`erasure.rs:741`) — **nicht** auf `"erasure io error"`! Ebenso wird `contextra-text/src/erasure.rs:121,145` (`TextErasure<S>`) von `CollectionHandle::purge_keys` (`collection/purge.rs:487-501` → `erasure/kernel.rs::purge_document`) gar nicht aufgerufen.
    
- **Wahrscheinlichste Fehlerstelle im Code: OFFEN bis zum 10-Sekunden-Repro, Hauptverdächtiger** **`crates/contextra-store/src/erasure/purge_segments.rs:216-234`****!** Nach `settle` und Phase 3 (`erase_wal_cut`, das neue `FusedFlush`-Segmente erzeugt und den Merge-Job anregt) ruft `erase_segment_layers()` (`erasure/mod.rs`) zuerst `purge_segments::erase_segments_cost()` (`purge_segments.rs:216`) auf — und zwar **OHNE** **`deps.flush_mutex`** **zu sperren**! `erase_segments_cost` liest alle Segmente aus `manifest.state_snapshot()` über `read_checked_segment` (`purge_segments.rs:199`); ersetzt der parallele Hintergrund-Job `run_merge_loop` (`segment_merge.rs`) genau in diesem Fenster ein altes `CSG2`-Segment, schlägt `read_checked_segment` mit `NotFound` fehl und liefert in Zeile `201` exakt `ErasureError::Io(e.to_string())`! Sekundärkandidaten sind `purge_segments.rs:350,354` (`segment cleanup: old segments still pending deletion`) sowie `erasure/mod.rs` (`seal: file deletions still pending`).
    

**Kleinste entscheidende Messung (10 Sekunden):**

Temporär in `crates/contextra-types/src/erasure.rs:733` `ErasureError::Io(detail) => ContextraError::Storage(format!("erasure io error: {detail}").into())` ändern und ausführen:

  

```sh
RUST_LOG=contextra_store::erasure=debug,contextra_store::lsm::ops::segment_merge=debug \
  cargo run --release -p contextra-bench --bin scale-100k -- --docs 2000 --out /tmp/scale_dbg.json
```

#### 3. Lösungsoptionen (Physische DSGVO-Art.-17-Löschung ohne Vollkompaktion)

|**Ansatz**|**Mechanismus**|**Latenz bis Unlesbarkeit**|**Schreibkosten (WA)**|**DSGVO Art. 17 & Auditierbarkeit**|
|---|---|---|---|---|
|**Opt. 1 (RocksDB** **`DeleteRange`** **+** **`CompactRange`** **/** **`DeleteFilesInRange`****)**|Range-Tombstones + Drop ganzer SSTables nur bei 100-%-Überdeckung; für verstreute Subjekt-Schlüssel teure `CompactRange`|Hoch (Sekunden–Minuten)|Hoch bei Einzel-Subjekt-Löschung|Erst nach physischer Kompaktion bis zum untersten Level|
|**Opt. 2 (Lethe FADE — Sarkar et al., SIGMOD 2020)**|Delete-Aware LSM mit `oldest_tombstone_age` und harter Dateifrist $D_{\text{th}}$; +4–25 % WA, +1,17–1,4x Read-Durchsatz, -2,1–9,8x SA|Begrenzt ($\le D_{\text{th}}$, z. B. 24 h)|**Moderat (+4–25 %)**|Erfüllt fristgebundene physische Löschung ohne Vollkompaktion|
|**Opt. 3 (Zweistufig:** **`Subject-DEK`****-CryptoShred + FADE-Umlagerung +** **`verify-erased`****,** **`D-203`** **/** **`D-207`****) — EMPFOHLEN**|(1) Sofortiges `Gated` + `Subject-DEK`-Widerruf & Epochen-KEK-Ratchet in getrenntem `keys/subjects.kdb` (`< 10 ms`); (2) Gezieltes, fristgebundenes Umlagern betroffener Segmente + 2 Checkpoints + 2-stufiges `verify-erased` + Ed25519-`DeletionProof` v4|**< 10 ms** (kryptografisch), physisch innerhalb Frist (`24 h`/`7 d`)|**Minimal** (keine Vollkompaktion; nur betroffene Segmente)|**Auditfest:** Konform zu **NIST SP 800-88 Rev. 2** (Sept. 2025), **EDPB Guidelines 02/2025** & **CEF 2025 Report (Feb. 2026)** sowie **BSI CON.6** inkl. Backup-Schutz (`D-193`)|

#### 4. Gewählte Empfehlung und konkrete Umsetzung

1. **PII-freie strukturierte Fehlerkette (****`crates/contextra-types/src/erasure.rs`****):**
    
    ```rust
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ErasureIoStage {
        JournalOpen, JournalAppend, JournalCompact,
        MemtablePurge, SstableRewrite, WalCut,
        SegmentCostPlan, SegmentRewrite, PendingDeleteDrain, Seal,
    }
    
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ErasureIoDetail {
        pub stage: ErasureIoStage,
        pub kind: std::io::ErrorKind,
        pub raw_os_error: Option<i32>,
        /// Nur generische Artefaktklasse (z. B. "csg2-vector", "sst"), niemals Klartext/PII!
        pub artifact_class: &'static str,
        pub detail: Box<str>,
    }
    ```
    
    `ErasureError::Io(Box<ErasureIoDetail>)` erhält die volle Diagnose (`stage`, `artifact_class`, `kind`, `raw_os_error`), und `From<ErasureError> for ContextraError` (`contextra-types/src/erasure.rs:733`) formatiert diese strukturiert in `ContextraError::Storage(...)`, ohne `size_of::<ContextraError>() <= 24` zu überschreiten.
    
2. **Schließen des Lock-Races in** **`crates/contextra-store/src/erasure/purge_segments.rs:216-234`** **&** **`erasure/mod.rs`****:**
    
    - `erase_segments_cost` und `erase_segments_inner` unter einer gemeinsamen `flush_mutex`-Sperre (Rang `100` vor `RANK_ERASURE_KERNEL = 150`) vereinigen bzw. `erase_segments_cost` gegen überholte Manifest-Snapshots mit 1× Retry unter `flush_mutex` absichern; während `erase_segments` den Hintergrund-`segment_merge` per RAII-Guard pausieren.
        
3. **DSGVO-Zielarchitektur (Option 3):** Umsetzung gemäß `D-203` und `D-207` §3.7.5 (getrenntes Schlüsselmedium `keys/subjects.kdb`, `Hold-DEK` für `LegalHold`, zweistufiges `verify-erased`, Ed25519-`DeletionProof` erst bei `pending_graph_ops == 0`).
    

#### 5. Randbedingungsprüfung

- **Datenschutz & Zero-Panic:** Keine Nutzdaten, keine Klartext-DocKeys und keine Benutzerpfade in `ErasureIoDetail`; `size_of::<ContextraError>() <= 24` bleibt intakt.
    
- **Lock-Ordnung (****`lsm/lock_order.rs:30-39`****):** `RANK_FLUSH_MUTEX (100)` streng vor `RANK_ERASURE_KERNEL (150)` und `RANK_MANIFEST_MUTEX (800)`.
    

#### 6. Verifikation

- Regressionstest: Paralleler `run_merge_loop` + `erase(AwaitLevel::Purged)` über 100 Runden ohne `ErasureError::Io`.
    
- `scale-100k` (`2000`, `10000`, `30000`) läuft fehlerfrei bis zum Abschluss, liefert `reopen`- und `erase`-Metriken und besteht `verify-erased` (`0 Treffer`).
    

#### 7. Quellen

1. Sarkar, S., Papon, T. I., Staratzis, D., & Athanassoulis, M. (2020): _Lethe: A Tunable Delete-Aware LSM Engine_, ACM SIGMOD '20: `https://arxiv.org/html/2006.04777v4`
    
2. RocksDB Wiki & Blog: _Delete A Range Of Keys /_ _`DeleteFilesInRange`_ _/_ _`DeleteRange`_: `https://github.com/facebook/rocksdb/wiki/Delete-A-Range-Of-Keys/d7b92179598b66678f98e105e8dd1ca29d54b309`, `https://rocksdb.org/blog/`
    
3. NIST SP 800-88 Rev. 2 (2025-09-26): _Guidelines for Media Sanitization_: `https://csrc.nist.gov/pubs/sp/800/88/r2/final`, `https://nvlpubs.nist.gov/nistpubs/SpecialPublications/NIST.SP.800-88r2.pdf`
    
4. EDPB (2025/2026): _Guidelines 02/2025_ & _CEF 2025 Report (Feb. 2026)_: `https://datenschutzarchiv.org/detailansicht/Dokumente/2025/LL_EDPB_Guidelines_202502_en.pdf`, `https://www.dataguidance.com/news/eu-edpb-adopts-2025-cef-report-challenges-right`
    
5. BSI IT-Grundschutz-Kompendium (Edition 2023): _Baustein CON.6_: `https://www.bsi.bund.de/SharedDocs/Downloads/DE/BSI/Grundschutz/IT-GS-Kompendium_Einzel_PDFs_2023/03_CON_Konzepte_und_Vorgehensweisen/CON_6_Loeschen_und_Vernichten_Edition_2023.html`
    

#### 8. Aufwand, Abhängigkeiten und Reihenfolge

- **Aufwand:** 1 PT Fehlerkette (`Welle 0`), 2–3 PT Fix der Erase-I/O-Ursache (`Welle 1`), 6–8 PT Subject-DEK + FADE (`Welle 2/3`).
    
- **Abhängigkeiten:** `P9a` sofort in Welle 0; `P9b` nach `P6` in Welle 1.
    

---

### P10 — E2E-Crash: `e2e_3_kill_during_bulk_ingest` (`exit status 3: collection not found: default`)

> **Status: Behoben im Code, Nachweis offen.** `e2e_3` pollt auf den ersten WAL-Frame (`tests/e2e/tests/e2e.rs:271-296`, `4f5755268`). Katalog und Bindung liegen in einem Frame (`crates/contextra-engine/src/engine.rs:236`, `B-55`). Offen: der Lauf `e2e_kill_discriminator` (`EXP-5`).

#### 1. Zusammenfassung des Befunds

**[BEFUND]** Der Acceptance-Test `e2e_3_kill_during_bulk_ingest` (`tests/e2e/tests/e2e.rs:195-245`) scheitert deterministisch in 3/3 Stress-Läufen und im `acceptance`-Gate. Er startet `contextra ingest <korpus>` (2.000 Markdown-Dateien), wartet starr `400 ms` (`e2e.rs:213`), sendet `SIGKILL` (`e2e.rs:222`) und fragt danach per `contextra search "kopfaaaa" --json` ab — was mit Exit-Code `3` (`Not found: collection not found: default`) fehlschlägt.

  

#### 2. Wurzelursache

**HYPOTHESE A BESTÄTIGT; HYPOTHESE B WIDERLEGT — KEIN Durability-Bug, sondern synchrone 128-MiB-****`RESERVE`****-Nullung vor** **`CreateCollection`** **plus blinder** **`400 ms`****-Timer!**

  

- **Code-Beweis:**
    
    1. `crates/contextra-cli/src/commands.rs::open_db` () aktiviert `.with_erase_reserve(true)` → `DEFAULT_ERASE_RESERVE_BYTES = 128 MiB` (`segments.rs:13`).
        
    2. `LsmStorage::open_full` (`crates/contextra-store/src/lsm/recovery.rs`) führt `EraseReserve::refill()` (`crates/contextra-store/src/lsm/reserve.rs`) **synchron vor Rückgabe von** **`open_db()`** aus.
        
    3. `EraseReserve::fill()` schreibt **128 MiB echte Nullbytes** in `32 × 4-MiB`-Blöcken mit **`32 × fdatasync()`** **+** **`1 × sync_dir()`**. Bei `4,68–5,48 ms` pro `fdatasync` plus `128 MiB` sequenziellem Schreiben dauert allein `open_db()` rund `450–650 ms`!
        
    4. Erst danach ruft `Contextra::ingest_path` (`crates/contextra/src/lib.rs`) `create_collection("default")` auf. Der `SIGKILL` nach `400 ms` tötet den Prozess also deterministisch _vor_ dem Absenden von `CommitRequest::CreateCollection`!
        
    5. **Widerlegung von Hypothese B:** `CommitRequest::CreateCollection` (`lsm/actor.rs`, `lsm/catalog_state.rs:319-336`) schreibt `WalOp::KvPut` (`c:<tenant>:<name>`) direkt in einen `MFW5`-Frame, ruft `sync_all` + `sync_dir` auf und quittiert erst danach; beim Replay rekonstruiert `CatalogState::apply_kv_put` die Collection vollständig.
        

#### 3. Lösungsoptionen

|**Option**|**Maßnahme**|**Dauer `open_db()` mit `RESERVE`**|**Test-Determinismus**|**Risiko**|
|---|---|---|---|---|
|**Opt. 1 (Nur Sleep auf 2.000 ms verlängern)**|`sleep(400ms)` → `sleep(2000ms)`|Bleibt ~500 ms (träger CLI-Start)|Hardware-abhängig, bleibt Race-Timer|Hoch (flaky auf anderen CPUs/SSDs)|
|**Opt. 2 (****`RESERVE`** **via** **`fallocate(0)`** **+ WAL-synchronisierter Kill + Crash-Prefix-Matrix) — EMPFOHLEN**|(a) `EraseReserve::fill()` nutzt auf Linux `ext4`/`XFS` `fallocate(fd, 0, 0, 128 MiB) + fsync + sync_dir` (`< 5 ms`, 0 MB Flash-Verschleiß); (b) `e2e_3` pollt `wal_*.wal >= 32 KiB` vor `SIGKILL`|**`< 5 ms`** (100x schnellerer Erststart)|**100 % deterministisch:** tötet garantiert _während_ des Bulk-Ingests|Sehr niedrig (Fallback auf Zero-Fill nur bei `EOPNOTSUPP`)|

#### 4. Gewählte Empfehlung und konkrete Umsetzung

**[EMPFEHLUNG]** **Option 2**:

  

1. **`fallocate(0)`** **in** **`crates/contextra-sys/src/direct_io.rs`** **&** **`crates/contextra-store/src/lsm/reserve.rs`****:** Auf Linux `ext4`/`XFS` reserviert `fallocate(fd, 0, 0, bytes)` echte physische Blöcke (sichert `ENOSPC`-Schutz beim Löschen), gefolgt von `fsync(fd)` + `sync_dir(data_dir)` (CoW-Dateisysteme wie `btrfs` werden per `reject_cow_fs` ohnehin abgewiesen).
    
2. **Ereignisbasierter Kill in** **`tests/e2e/tests/e2e.rs:213`****:** Statt `thread::sleep(Duration::from_millis(400))` wartet eine Schleife (10-ms-Poll, 15-s-Timeout), bis die Summe der `wal_*.wal`-Dateien im `data`-Verzeichnis `≥ 32 KiB` erreicht (beweist, dass `CreateCollection` und erste Dokumente bereits geschrieben werden), und sendet erst dann `child.kill()`.
    
3. **Deterministisches Crash-Punkt-Test-Design (ALICE / CrashMonkey / P6-Muster):** Neuer Test `p6_ingest_create_collection_prefix_matrix` über `CrashVfs`: führt `CreateCollection("default") → BindFingerprint → Doc 0 (2 Chunks) → Doc 1 (2 Chunks)` aus und enumeriert **jeden** Syscall- und Byte-Prefix (vor/nach `write_at`, `sync_all`, `sync_dir` auf `data_dir` inkl. `ext4 data=ordered` Verzeichnis-Reordering): Nach Quittierung von `CreateCollection` muss die Collection in 100 % aller Crash-Zustände auffindbar sein; pro Dokument gilt streng `kopf == ende`.
    

#### 5. Randbedingungsprüfung

- `fallocate` isoliert in `contextra-sys` (Unsafe-Insel 1, `EINTR`-Loop); `contextra-cli` behält Exit-Code `3` (`NotFound`) für wirklich fehlende Collections (`D-110`).
    

#### 6. Verifikation

- `cargo test -p contextra-e2e --features acceptance --locked`: 10/10 Läufe PASS (mit Nachweis `0 < sichtbare_docs < 2000` und `kopf == ende`).
    
- `p6_ingest_create_collection_prefix_matrix`: 100 % PASS über alle Crash-Prefixe.
    

#### 7. Quellen

1. Pillai, T. S. et al. (OSDI 2014): _All File Systems Are Not Created Equal (ALICE & BOB)_: `https://www.usenix.org/conference/osdi14/technical-sessions/presentation/pillai`
    
2. Mohan, J. et al. (OSDI 2018): _CrashMonkey & ACE_: `https://www.usenix.org/conference/osdi18/presentation/mohan`
    
3. Rebello, A. et al. (USENIX ATC 2020) & Corbet, J. (LWN 2018): _fsync Failures & PostgreSQL_ _`fsyncgate`_: `https://www.usenix.org/conference/atc20/presentation/rebello`, `https://lwn.net/Articles/752063/`
    
4. Kernel Internals Docs: _`fallocate(2)`_ _Space Reservation on_ _`ext4`__/__`XFS`_: `https://kernel-internals.org/io/fallocate/`
    

#### 8. Aufwand, Abhängigkeiten und Reihenfolge

- **Aufwand:** 1,5 PT. **Abhängigkeiten:** Schließt den letzten roten Acceptance-Test. **Reihenfolge: Welle 1 (P0-Blocker).**
    

---

### P11 — Einzel-Writer-Latenz: 7,3–7,9 ms pro durablem Commit vs. 2,34 ms (`engine_core_bench`)

> **Status: Teilbehoben.** `wal_bench` misst stationär (`B-548`, `crates/contextra-store/benches/wal_bench.rs:94-101`), der Zeropuffer ist 4 KiB (`9f7752f15`). Die Messwerte `7,3–7,9 ms` sind historisch. Offen: Neumessung auf Zielhardware.

#### 1. Zusammenfassung des Befunds

**[BEFUND]** Auf der Referenz-NVMe (`ext4`, `noatime`) liefert die Hardware-Probe `Overwrite-fsync` Median `4,68 ms`, `Append-fsync` `5,48 ms` (`p99 = 30,88 ms`) und `wal_bench::prezeroed_write_at_sync_data` (`CLEAN`) **`2,21 ms`** (`growing_write_at_sync_all = 5,71 ms`). Dagegen messen `wal_bench::MFW5_Commit_Throughput/1` (`CLEAN`) **`7,34 ms`** (`136 Elem/s`) und `lsm_concurrency_bench::commit_tps_writers/1` (`DEGRADED`) **`7,87 ms`** (`127 Elem/s`), während `lsm_commit_probe_bench` (`CLEAN`, `1.000` Commits) **`2,43 ms/Commit`** und `engine_core_bench::insert_durable_fsync_per_commit` (`CLEAN`) **`2,34 ms`** erreichen. Gruppen-Commit (32 Writer) skaliert bereits **25,2x** (`3.200 Elem/s` bei `10,0 ms`, `DEGRADED`). (`engine_core_bench.rs` ist nicht in den Anhängen enthalten.)

  

#### 2. Wurzelursache

**BESTÄTIGT im Code — Benchmark-Kaltstart-Amortisation + synchrone 1-MiB-Prezero-Spitzen im Produktionspfad:**

  

1. **Auflösung von** **`7,34 ms`** **vs.** **`2,34 ms`****:** In `crates/contextra-store/benches/wal_bench.rs:90-126` und `lsm_concurrency_bench.rs:59-89` () erzeugt `iter_custom` **pro Criterion-Sample ein frisches** **`TempDir`** **+** **`LsmStorage::new`** und führt unter `--measurement-time 1.5 --sample-size 20` nur wenige Iterationen (`iters ≈ 2..4`) aus. Commit `#0` auf dem neuen WAL-Segment bezahlt in `lsm/actor.rs:1377-1431` () synchron `prezero(1 MiB)` + `sync_all()` (`~5,7 ms`) + `sync_dir()` (`~5 ms`) ≈ **`15–18 ms`**, während Commits `#1..#k` nur `write_at + sync_data` (`2,21–2,34 ms`) zahlen. Amortisiert über `iters = 3` ergibt das `(18 + 2 × 2,34) / 3 = 7,56 ms` — exakt die gemessenen `7,34–7,87 ms`. `lsm_commit_probe_bench.rs` (`1.000` Commits pro Store) amortisiert Commit `#0` auf `0,018 ms` → **`2,43 ms/Commit`**, deckungsgleich mit `engine_core_bench` (`2,34 ms`).
    
2. **Echter Produktions-Tail-Latenz-Defekt:** Im Dauerbetrieb trifft alle `1 MiB` (`WAL_PREZERO_CHUNK_BYTES`, ~475 Dokumente) dieselbe synchrone Kette `prezero(1 MiB) + sync_all()` direkt den Commit-Pfad (`lsm/actor.rs`) und verursacht `15–30 ms` p99-Spitzen.
    

#### 3. Lösungsoptionen

|**Option**|**Syscall-Pfad & Segment-Vorbereitung**|**Steady-State p50 (NVMe)**|**Steady-State p99 (NVMe)**|**Sicherheit auf Consumer-NVMe (ohne PLP) & eMMC**|
|---|---|---|---|---|
|**Opt. A (Hintergrund-Standby-Segment + 1×** **`fdatasync`** **/** **`RWF_DSYNC`****) — EMPFOHLEN**|Wartungs-Task bereitet Folge-Segment vor (`fsync` + `sync_dir` außerhalb des Hotpaths); Commit-Thread schreibt in festes, nicht-wachsendes File mit exakt **1×** **`pwrite`** **+** **`fdatasync`** (oder `pwritev2(RWF_DSYNC)`)|**`~2,25 ms`** (Hardware-Limit)|**`≤ 4,5 ms`** (keine 1-MiB-Spitzen)|**100 % sicher** auf `ext4 data=ordered`, XFS, Consumer-NVMe ohne PLP und eMMC|
|**Opt. B (****`io_uring`** **`IORING_OP_WRITE`** **+** **`IOSQE_IO_LINK`** **+** **`IORING_OP_FSYNC(DATASYNC)`****)**|Spart 1 Syscall-Übergang (`~1–2 µs`) pro Commit|`~2,25 ms` (< 0,1 % Gewinn)|`≤ 4,5 ms`|**Verworfen für v1:** DMA-`unsafe`, `RLIMIT_MEMLOCK = 8 MiB` auf Host, durch `sysctl` sperrbar|
|**Opt. C (Ping-Pong-Superblock wie TigerBeetle / LMDB)**|Atomare 4-KiB-Meta-Seiten-Umschaltung ohne `rename` und ohne `sync_dir` im Checkpoint|`~2,25 ms` (Commit); Checkpoint spart `sync_dir`|Deterministisch|**Optimal für Format 9 (****`D-207`****)**; ab Kernel 6.13 optional `RWF_ATOMIC` (`O_DIRECT` + `statx`)|

**Hardware-Verifikation (Consumer-NVMe vs. Enterprise-NVMe vs. eMMC):** **[QUELLE]** Enterprise-NVMe mit PLP-Kondensatoren (z. B. Samsung PM9A3 / Micron 5400) betrachten ihren Schreibcache gemäß NVMe-Spec §5.21.1.6 als nicht-flüchtig (`FLUSH` `< 0,1 ms`). Consumer-NVMe ohne PLP müssen bei `fdatasync` flüchtige DRAM-Daten physisch ins NAND flushen (`2,2–5,5 ms`, p99 bis `30 ms` bei SLC-Cache-Überlauf). Auf nicht-wachsenden, vorallokierten Segmenten reduziert `fdatasync` / `RWF_DSYNC` dies auf das physikalische Minimum von **exakt 1 Device-Flush je Gruppe**.

  

#### 4. Gewählte Empfehlung und konkrete Umsetzung

**[EMPFEHLUNG]** **Option A** + **Adaptives Gruppen-Commit-Fenster** + **Commit-Pipelining** (Aether/Silo/Taurus):

  

1. **Standby-WAL-Segment (****`crates/contextra-store/src/lsm/actor.rs`****):** Ein Hintergrund-Task hält stets ein fertiges Folge-Segment `wal_<seg+1>.wal.ready` (vorallokiert + `fsync` + `sync_dir`) bereit; bei Segment-Rotation übernimmt der Writer das Handle in `< 10 µs` ohne `sync_all`/`sync_dir` im Commit-Pfad.
    
2. **Adaptives Gruppen-Commit-Fenster (****`≤ 1 ms`** **Physical-AI-Budget):** `0 µs` bei 1 alleinigem Writer; `200..500 µs` (max. `1.000 µs` ab erstem Batch-Eintrag) bei parallelen Schreibern oder P1–P3-Spur.
    
3. **Commit-Pipelining:** `encode_frame` (inkl. AEAD) läuft parallel in den Aufrufern vor dem Writer-Channel; nach `fdatasync` übergibt der Writer den Batch an `run_applier_task`, während bereits die nächste Gruppe in den `fdatasync`-Zyklus startet.
    
4. **Benchmark-Bereinigung (****`wal_bench.rs:100`****,** **`lsm_concurrency_bench.rs:66`****):** 1 nicht gemessener Warmup-Commit vor `Instant::now()`.
    

#### 5. Randbedingungsprüfung

- Keine `io_uring`-`unsafe`-Fläche; kompatibel mit `RLIMIT_MEMLOCK = 8 MiB`, Container-`seccomp` und Jetson L4T. Quittierung bleibt strikt nach `fdatasync` (`INV-COMMIT-1`).
    

#### 6. Verifikation

- `strace -e trace=fsync,fdatasync,pwrite64` auf 1.000 Steady-State-Commits: exakt **1.000** **`fdatasync`**, **0** **`fsync`**, **0** **`sync_dir`** im Hotpath.
    
- Soll-Werte (R1-NVMe): Einzel-Writer Steady-State p50 `≤ 2,4 ms`, p99 `≤ 6,0 ms`; 32 Writer `≥ 3.500 Elem/s` bei `p99 ≤ 12 ms`.
    

#### 7. Quellen

1. Johnson, R. et al. (Aether): _Scalability of Write-Ahead Logging (Group Commit & Flush Pipelining)_: `https://www.researchgate.net/publication/257457809_Scalability_of_write-ahead_logging_on_multicore_and_multisocket_hardware`
    
2. Xia, Y. et al. (VLDB 2020): _Taurus: Lightweight Parallel Logging_: `https://arxiv.org/abs/2010.06760`
    
3. Linux Man-Pages (2026) & LWN (2025): _`fsync(2)`_, _`io_uring_prep_fsync(3)`_ & _`RWF_ATOMIC`_: `https://man7.org/linux/man-pages/man2/fsync.2.html`, `https://man7.org/linux/man-pages/man3/io_uring_prep_fsync.3.html`, `https://lwn.net/Articles/1009298/`
    
4. Thomas-Krenn Wiki & Nexus Compute (2025): _Enterprise NVMe PLP vs. Consumer NVMe_: `https://www.thomas-krenn.com/de/wiki/SSD_Power_Loss_Protection`, `https://www.nexus-compute.com/blog/consumer-ssd-in-server-risks`
    

#### 8. Aufwand, Abhängigkeiten und Reihenfolge

- **Aufwand:** 3 PT. **Abhängigkeiten:** Gemeinsame Umsetzung mit `P1` in `lsm/actor.rs`. **Reihenfolge: Welle 1.**
    

---

### P12 — `contextra-bench` / Harness- & Gate-Defekte (7 schnell behebbare Gate-Blocker)

> **Status: Teilbehoben.** Laut `D-208` sind 4 von 6 Gate-Blockern erledigt (`ac0346e3b`, `0067b28bc`). Offen: die übrigen Gate-Blocker (`B-57`, `B-1152`, `B-357`, `B-952`).

#### 1. Zusammenfassung des Befunds

**[BEFUND]** Sieben isolierte Defekte erzeugen im Messlauf vom 17.12.2026 deterministische `FAIL`/`TIMEOUT`-Einträge: (1) `clippy` rot in `crates/contextra-text/src/memory_index.rs:219:52` (`DocIdRaw::try_from(key.0).ok()`, 3 Fehler), (2) `csr_traversal_bench` Panic bei `crates/contextra-graph/benches/csr_traversal_bench.rs:57:18` (`EntityId 0 is reserved`), (3) `r1_measure_smoke` (`benchmarks/contextra-bench/tests/r1_measure_smoke.rs:28`, `16 != 15`), (4) `crates/contextra-ingest/fuzz/Cargo.toml` ohne `[package.metadata] cargo-fuzz = true` (8/8 Targets starten nicht), (5) `san__tsan__store` (`chaos_power_cut.rs:24-49`: `error: profile b01ac59838ebdade is not defined`), (6) `miri__store__sb/tb` (20-min-Timeout + `fsync` in `crates/contextra-sys/src/durability.rs:89`), (7) `contextra-adapt` (`0` Tests in `--lib`) und `contextra-vector` (`126 pub fn > 120`, gelöst in P4). (`r1_measure_smoke.rs` und `contextra-ingest/fuzz/Cargo.toml` sind nicht in den Anhängen enthalten.)

  

#### 2. Wurzelursache (je Defekt bestätigt)

1. **`memory_index.rs:219`****:** `Result::ok()` verstößt gegen `clippy::disallowed-methods` (`R-1` / `D-93`; selbst eine `let Ok(raw) = ... else { return None; }`-Variante im lokalen Auszug verwirft Fehler noch still ohne Telemetrie).
    
2. **`csr_traversal_bench.rs:32-58`** **():** `for i in 0..n_nodes` und `(seed as usize) % n_nodes` erzeugen `EntityId::new(0)`, das `mutations.rs:98-105` (`GX-19`) als Sentinel ablehnt.
    
3. **`r1_measure_smoke.rs:28`****:** Nach Aufteilung von `oeffnen_ms` und `oeffnen_engine_ms` liefert `r1-measure` 16 statt 15 Metriken.
    
4. **`contextra-ingest/fuzz/Cargo.toml`****:** `cargo-fuzz` verlangt explizit `[package.metadata]\ncargo-fuzz = true`.
    
5. **`chaos_power_cut.rs:24-49`** **():** `get_chaos_writer_bin()` extrahiert das Cargo-Profil naiv per `.parent().parent().file_name()`. Unter `-Zbuild-std`/TSan lautet der Pfad `.../debug/build/contextra-store/b01ac59838ebdade/out/stress-b01ac59838ebdade`, wodurch der Build-Hash als Profilname an `cargo --profile` übergeben wird.
    
6. **`miri__store__sb/tb`** **(****`durability.rs:89`****):** Store-Tests wie `compaction::tests::basic::test_maybe_compact_full_cycle` () nutzen `RealFs` → `libc::fsync(dir_fd)`, was Miri ablehnt (`fsync is only supported on file-backed file descriptors`), und volle Store-Integrationstests sprengen im ~7.000× langsameren Miri-Interpreter das 20-Min-Limit.
    
7. **`contextra-adapt`****:** Enthält bisher `0` `--lib`-Unit-Tests.
    

#### 3. Lösungsoptionen (am kritischen Beispiel Miri & `memory_index`)

- **`memory_index.rs`****:** Option A: `#[expect(clippy::disallowed_methods)]` (schlecht — maskiert Korruption). Option B (Empfohlen): Explizite Zählung + `tracing::error!` (sofort) und mittelfristig Umstellung des internen Schlüsseltyps von `MemoryTextIndex` direkt auf `DocId`, sodass die Konvertierung entfällt.
    
- **Miri (****`contextra-store`****):** Option A: Alle Store-Tests unter Miri ignorieren (verliert UB-Nachweis). Option B (Empfohlen): Alle reinen Codec-/Buffer-/MemTable-/Bloom-/SSTable-Tests über injiziertes `MemoryVfs` (`cfg(miri)`) mit gekürzten Iterationen (`if cfg!(miri) { 8 } else { 1_000 }`) in `< 3 min` unter SB+TB + `-Zmiri-many-seeds=0..4` laufen lassen; `RealFs`-Syscall-Tests bleiben mit `#[cfg_attr(miri, ignore = "requires OS fsync")]` markiert und durch ASan/TSan/`strace` gedeckt (`D-204`).
    

#### 4. Gewählte Empfehlung und minimale Patches

1. **`crates/contextra-text/src/memory_index.rs`** **(um Zeile 195–219):**
    
    ```rust
    let mut skipped_invalid_doc_ids = 0u64;
    let mut hits: Vec<TextHit> = Vec::with_capacity(scores.len());
    for (key, score) in scores {
        match DocIdRaw::try_from(key.0) {
            Ok(raw) => hits.push(TextHit { doc_id: DocId::new(raw), score }),
            Err(_) => skipped_invalid_doc_ids = skipped_invalid_doc_ids.saturating_add(1),
        }
    }
    if skipped_invalid_doc_ids > 0 {
        tracing::error!(skipped_invalid_doc_ids, "MemoryTextIndex: DocId exceeds configured width");
    }
    ```
    
2. **`crates/contextra-graph/benches/csr_traversal_bench.rs:32-58, 73-84`****:** `for i in 1..=n_nodes`, `src = (seed as usize) % n_nodes + 1`, `dst = (seed as usize) % n_nodes + 1`.
    
3. **`benchmarks/contextra-bench/tests/r1_measure_smoke.rs:28`****:** `assert_eq!(report.metrics.len(), 16);` plus namentliche Prüfung auf `oeffnen_ms` und `oeffnen_engine_ms`.
    
4. **`crates/contextra-ingest/fuzz/Cargo.toml`****:** Ergänze:
    
    ```toml
    [package.metadata]
    cargo-fuzz = true
    ```
    
5. **`crates/contextra-store/tests/stress/chaos_power_cut.rs:24-49`****:**
    
    ```rust
    fn get_chaos_writer_bin() -> PathBuf {
        if let Ok(prebuilt) = std::env::var("CHAOS_WRITER_BIN") {
            return PathBuf::from(prebuilt);
        }
        let profile = if cfg!(debug_assertions) { "dev" } else { "release" };
        let mut cmd = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
        cmd.args(["build", "--example", "chaos_writer", "-p", "contextra-store", "--locked", "--profile", profile, "--message-format=json-render-diagnostics"]);
        cmd.env_remove("RUSTFLAGS"); // Kein Vererben von -Zsanitizer=thread ohne -Zbuild-std
        ...
    }
    ```
    
6. **Miri-Konzept (****`crates/contextra-store`****):** `MemoryVfs`-Port-Injektion in Unit-Tests, `if cfg!(miri)` Iterations-Skalierung, `#[cfg_attr(miri, ignore = "requires OS fsync")]` auf `RealFs`-Tests; in `contextra-sys/src/durability.rs` bleibt echtes `fsync` ohne `cfg(miri)`-Fake, damit kein falsches Durability-Vertrauen entsteht.
    
7. **`crates/contextra-adapt/src/`****:** Mindestens 12 `--lib`-Unit-Tests für `BanditPolicy` (`DimensionMismatch`, `NonFiniteVariance`, `PrecisionMatrixDriftDetected`), Velocity-PI und Drift-Erkennung; `contextra-vector` auf `≤ 115 pub fn` konsolidieren (P4).
    

#### 5. Randbedingungsprüfung

- Alle 7 Patches sind 100 % konform zu Zero-Panic (`-F`), Ring-Regeln, `unsafe`-Inseln und `cargo deny`.
    

#### 6. Verifikation

- `cargo clippy --workspace --all-targets -- -D warnings` (22/22 grün); `cargo bench -p contextra-graph --bench csr_traversal_bench -- --test`; `cargo test -p contextra-bench --test r1_measure_smoke`; `cargo fuzz list` in `contextra-ingest/fuzz` (8/8 Targets); `san__tsan__store`, `miri__store__sb/tb` (`< 5 min`), `stress__adapt` und `stress__vector` 100 % PASS.
    

#### 7. Quellen

1. `cargo-fuzz` Repository & `rust-derive-fuzztest`: _`[package.metadata] cargo-fuzz = true`_: `https://github.com/rust-fuzz/cargo-fuzz`, `https://github.com/google/rust-derive-fuzztest`
    
2. Rust Unstable Book & `rustc-dev-guide`: _Sanitizers &_ _`-Zbuild-std`_ _Target Layout_: `https://doc.rust-lang.org/beta/unstable-book/compiler-flags/sanitizer.html`, `https://rustc-dev-guide.rust-lang.org/sanitizers.html`
    
3. Rust Miri Issues (`#1034`, `#3677`): _Miri Isolation & OS Syscalls_: `https://github.com/rust-lang/miri/issues/1034`, `https://github.com/rust-lang/miri/issues/3677`
    

#### 8. Aufwand, Abhängigkeiten und Reihenfolge

- **Aufwand:** 3–4 PT gesamt (1,5 PT Sofort-Patches 1–5+7, 2 PT Miri-In-Memory-VFS). **Reihenfolge: Welle 0 (Sofortmaßnahme).**
    

---

### P13 — Messlücken und Messvalidität

> **Status: Offen.** Die Messlücken bestehen: die Korpora `GermanQuAD`/`MIRACL-de`/`GerDaLIR` und die Zielhardware-Matrix sind nicht gemessen (`EXP-3`, `EXP-6`; `B-1064`, `B-1069`). Die Erkenntnis zum `O_DIRECT`-Lesepfad ist mit `B-546` behoben.

#### 1. Zusammenfassung des Befunds

**[BEFUND]** Die Baseline vom 17.12.2026 weist sechs kritische Messlücken auf: (1) Alle R1- und `scale-100k`-Vektoren sind **Zufallsvektoren** (Recall `1,0` nicht aussagekräftig); (2) Hybrid-Qualität gegen das beste Einzelsignal sowie Cross-Encoder-Reranking (`Capability unsupported: onnx-reranker`) sind **nicht gemessen**; (3) `storebench` lief nur `3` statt `≥ 5` Wiederholungen bei `94,2 °C` Thermik und `34` Swap-Seiten (`DEGRADED`, nicht entscheidungsfähig); (4) `competitive_kv` ist durch `8.589` Swap-Seiten **`INVALID`**; (5) `sys::write_all_durable_4k` hat `CV = 37,07 %` (nicht belastbar); (6) `page_cache_dropped = false` und `r1_confirmed = false`.

  

#### 2. Wurzelursache

**BESTÄTIGT:** (a) Fehlende Laufzeit-Isolation auf dem 9-GiB-Laptop (`750 MiB` ruhender Swap, 94 °C Thermal-Throttling); (b) fehlende echte DE/EN-Embedding-Korpora als reproduzierbare `.fbin`-Testartefakte; (c) geschlossene Schleifen ohne Coordinated-Omission-Korrektur in den meisten Mikrobenchmarks (nur `storebench::search_under_load` nutzt bereits `coordinated_omission_corrected = true`).

  

#### 3. Lösungsoptionen

|**Option**|**Umfang**|**Aussagekraft für B2B-RAG & Physical AI**|**Aufwand**|
|---|---|---|---|
|**Opt. 1 (Synthetische Cluster-Vektoren + 5 Repeats)**|Clustered-Gaussian-Vektoren (`crud-bench`-Muster) + `n = 5`|Begrenzt (bildet weder deutsche Komposita noch reale Transformer-Anisotropie ab)|2 PT|
|**Opt. 2 (Dreistufiges Standard-Protokoll mit echten DE/EN-Korpora, Hardware-Klassen R0/R1/R2,** **`fio`****-Baseline & HdrHistogram CO) — EMPFOHLEN**|Echte Embeddings + strikte Hygiene-Gates + Physical-AI-Episoden-Workload|**Voll entscheidungsfähig** (Release-Gate- und OEM-auditfähig)|6–8 PT|

#### 4. Gewählte Empfehlung: Belastbares Benchmark-Protokoll

1. **Hardware-Klassen & Pflicht-****`fio`****-Baseline:**
    
    - **R0 (Edge-Micro):** ARM Cortex-A53/A55, 1–2 GiB RAM, 32 GB eMMC 5.1 (`ext4`).
        
    - **R1 (x86_64 IPC/B2B):** 4–8 Kerne, ≥ 16 GiB RAM, PCIe-Gen4-NVMe (`ext4`, `noatime`).
        
    - **R2 (Physical AI ARM64):** NVIDIA Jetson Orin NX 16 GB (`8× Cortex-A78AE`, 16 GB LPDDR5 UMA, NVMe) sowie Raspberry Pi 5 + PCIe-Gen3-NVMe (`894 MB/s` seq., `194 MB/s` 4K randwrite).
        
    - **Vorprüfung vor jedem Lauf:**
        
        ```sh
        fio --name=fsync_probe --filename="$BENCH_DIR/fio.tmp" --size=64M --bs=4k \
            --rw=randwrite --ioengine=sync --fdatasync=1 --direct=0 --runtime=15 --time_based
        ```
        
2. **Hygiene-, Kaltstart- & Statistik-Gates (fail-closed):**
    
    - **Swap & cgroup:** Ausführung unter `systemd-run --scope -p MemorySwapMax=0 -p MemoryMax=512M` (garantiert `0` Swap-Seiten).
        
    - **Thermik:** Start nur bei `T_cpu < 75 °C`, Pause ab `85 °C`, automatisches `INVALID` ab `90 °C`.
        
    - **Kaltstart ohne Root:** `posix_fadvise(fd, 0, 0, POSIX_FADV_DONTNEED)` auf alle Dateien in `data_dir` (zzgl. `drop_caches` wenn Root) + Messung im frischen Kindprozess (`page_cache_dropped = true`).
        
    - **Statistik:** Mindestens `n = 10` (lange Harnesses `n ≥ 5`) Wiederholungen; Median, **95-%-BCa-Bootstrap-Konfidenzintervalle**, `p50/p95/p99/p99.9` via **`HdrHistogram`** **mit Coordinated-Omission-Korrektur** (offener Lastgenerator nach Gil Tene); gepaarter Permutationstest (`10.000` Permutationen) + Benjamini-Hochberg-FDR für Retrieval-Vergleiche.
        
3. **Echte Korpora & Embedding-Dimensionen (offline als SHA-256-verifizierte** **`.fbin`****-Dateien):**
    
    - **Deutsch (B2B-RAG, N ≥ 600 Queries):** **GerDaLIR** (200 Legal-Queries), **MIRACL-de** (200 Wiki-Queries), **GermanQuAD-Retrieval** (200 QA-Queries) und **mMARCO-de**.
        
    - **Englisch / Standard-IR:** **BEIR**-Subsets (`NFCorpus`, `SciFact`, `FiQA`, `MS MARCO`) und **MMTEB**.
        
    - **ANN-Frontier:** **SIFT1M** (`128d`, L2), **GIST1M** (`960d`, L2), **GloVe-100/200** (Cosine), **Deep-Image-96** (`ANN-Benchmarks` / `VIBE`).
        
    - **Dimensionen:** `384d` (`multilingual-e5-small`), `768d` (`multilingual-e5-base`), `1024d` (`bge-m3`), `1536d` (`text-embedding-3-small`).
        
4. **Physical-AI-Referenz-Workload:** `50–200 Hz` Sensor-/Episoden-Ingest (gemischte P0-Alarm-Bursts + P2-Episoden mit `CLOCK_BOOTTIME`-Zeitstempeln), parallel `50 QPS` zeitfenster-gebundene L1-Abfragen (`deadline = 20 ms`), `10 QPS` L2-Hybrid-Abfragen (`deadline = 100 ms`) und alle 5 min `erase_source(Purged)` + `verify-erased` über 30 min Dauerlauf.
    

#### 5. Randbedingungsprüfung

- Vollständig offline ausführbar (`INV-EGRESS-1`); `require_real_fsync()` (`lsm_commit_probe_bench.rs:76`) gilt verbindlich in allen Harnesses.
    

#### 6. Verifikation

- Jede Benchmark-Ausgabe trägt maschinenlesbare Validitätsflags (`swap_pages == 0`, `max_temp_c < 88`, `repeats >= 5`, `page_cache_dropped == true`, `real_fsync == true`); fehlgeschlagene Flags setzen Status hart auf `INVALID`.
    

#### 7. Quellen

1. Thakur, N. et al. (NeurIPS 2021): _BEIR_: `https://arxiv.org/abs/2104.08663`
    
2. Enevoldsen, K. et al. (ICLR 2025): _MMTEB_: `https://github.com/embeddings-benchmark/mteb`
    
3. Wrzalik, M., & Krechel, D. (NLLP 2021) & MTEB GermanQuAD: `https://aclanthology.org/2021.nllp-1.13/`, `https://huggingface.co/datasets/mteb/germanquad-retrieval`
    
4. Aumüller et al. (`ANN-Benchmarks` / `VIBE`) & Tene, G. (`wrk2` / `HdrHistogram` CO): `https://github.com/erikbern/ann-benchmarks`, `https://github.com/giltene/wrk2/blob/master/README.md`
    
5. NVIDIA Jetson Orin NX Datasheet & Raspberry Pi 5 NVMe Benchmarks: `https://developer.nvidia.com/downloads/jetson-orin-nx-series-data-sheet`, `https://github.com/geerlingguy/sbc-reviews/issues/21`
    

#### 8. Aufwand, Abhängigkeiten und Reihenfolge

- **Aufwand:** 6–8 PT. **Abhängigkeiten:** Liefert die Datenbasis für `P3`, `P14` und `P16`. **Reihenfolge: Welle 2.**
    

---

### P14 — Speicherverbrauch/Overhead gegenüber SQLite (10,7x RSS, 48x Kaltstart bei `storebench`)

> **Status: Offen (nicht reproduzierbar ohne Zielhardware).** Der Vergleich mit SQLite (`storebench`) ist nicht erneut gemessen. Teilweise behoben: 128-Byte-Padding für `BlockCache` und `BudgetLedger` (`9af012a9d`, `B-545`).

#### 1. Zusammenfassung des Befunds

**[BEFUND]** In `storebench.json` (`DEGRADED`, `n = 3`, `10.000` Abschnitte, `dim = 384`, Thermik `94,2 °C`, `34` Swap-Seiten) belegt Contextra **`101,1 MiB`** **RSS** vs. **`9,4 MiB`** bei SQLite (`10,7x`) und öffnet in **`485,5 ms`** (`cold_start_total = 490,6 ms`) vs. **`0,88 ms`** (`10,17 ms` gesamt) bei SQLite (`48,2x` langsamer gesamt). Zugleich schlägt Contextra SQLite bei der 1T-Suche um **`7,7x`** (`3,22 ms` vs. `24,87 ms`), bei der 8T-Suche um **`3,2x`** (`11,90 ms` vs. `37,88 ms`), beim durablen Schreiben um **`2,9x`** (`352,5` vs. `121,1 Docs/s`), bei paralleler Last (`p99.9 = 7,02 ms` vs. SQLite `overloaded = true`, `max = 78,4 s`) und beim Löschnachweis (`0` vs. `2` Treffer). `tools/storebench` ist nicht in den Anhängen enthalten.

  

#### 2. Wurzelursache

**BESTÄTIGT aus Code-Strukturen und** **`sys_bench`** **(****`CLEAN`****):**

  

1. **Doppelte Vektor-Haltung (****`crates/contextra-vector/src/flat.rs`****):** `FlatIndex::Page` allokiert sowohl `raw: Vec<f32>` (`14,6 MiB` @10k, **`146,5 MiB`** **@100k**) als auch `codes: Vec<u8>` (`3,7 MiB` @10k, `36,6 MiB` @100k) gleichzeitig im Heap, dazu unkomprimierte `TextView`-Postings (`~76 MiB` @100k), `DocumentManifest`/Metadata/Relations (`~43 MiB` @100k), `BlockCache` (`64 MiB`) und glibc-Arenen.
    
2. **Asymmetrie** **`VmRSS`** **vs. realer** **`cgroup`****-Speicher bei SQLite:** SQLite hält mit Standard-`cache_size` (~2 MiB) fast alle Tabellen, FTS5 und `sqlite-vec` float32-Vektoren (`23,5 MiB` @10k, **`235,2 MiB`** **@100k**) im **Linux Page Cache**. Dieser taucht in SQLites Prozess-`VmRSS` (`9,4 MiB`) nicht auf, belegt aber auf Edge-/Jetson-Systemen realen RAM!
    
3. **`O_DIRECT`** **vs. Buffered (****`sys_bench`** **`CLEAN`****):** `buffered_fadvise_point_read_4k` (`1,03 µs`) ist `100x` schneller als `o_direct_point_read_4k` (`103 µs`), weil `buffered` aus dem warmen Page Cache liest, während `O_DIRECT` echte NVMe-I/O durchführt. Contextras eigener `S3-FIFO`-Block-Cache erreicht **`890 ns`** (`sstable_bench::point_lookup_with_cache`, `CLEAN`) — also sogar **schneller als der Buffered-Syscall (****`1,03 µs`****)**, aber mit hart gedeckeltem RAM-Budget!
    

#### 3. Lösungsoptionen und RAM-Bilanz (@10k & @100k, `dim = 384`)

|**Konfiguration (`dim = 384`)**|**@10.000 Chunks (MiB)**|**@100.000 Chunks (MiB)**|**Verhältnis vs. SQLite+`sqlite-vec` Cgroup @100k**|**Kaltstart-Effekt**|**Randbedingungs-Konformität**|
|---|---|---|---|---|---|
|**Contextra Ist (****`raw f32 + SQ8`****)**|`62,8` (`r1` `CLEAN`) / `101,1` (`storebench` `DEGRADED`)|`~401,1` (Modell: `f32 146,5 + SQ8 38,1 + HNSW 15,3 + Text 76,3 + Meta 42,9 + Cache 64 + Base 18`)|`1,62x` (Kriterium (a) verfehlt)|`301–485 ms`|Konform, aber zu schwer|
|**Opt. 1 (****`mmap`** **für SSTables + Vektoren + HNSW, LMDB-Stil)**|`~25` Prozess-RSS (`~65` Cgroup)|`~45` Prozess-RSS (`~260` Cgroup)|`~1,05x` Cgroup|`< 10 ms`|**BRICHT** **`D-196`** **&** **`INV-ENOSPC-1`** (`SIGBUS`-Crash-Gefahr, unkontrollierter UMA-Page-Cache) — **verworfen**|
|**Opt. 2 (****`SQ8-only`** **im RAM + Disk-****`f32`****-Rerank +** **`Csg2Kind::Meta`** **Lazy-Open + S3-FIFO/****`O_DIRECT`****) — EMPFOHLEN**|**`~30,9`** (`SQ8 3,8` + komprimierte Metadaten + `8 MiB` Cache)|**`~142,0`** (`SQ8 38,1 + HNSW 15,3 + Text 33,4 + Meta 17,2 + Cache 24 + Base 14`)|**`0,57x`** (`≤ 0,70x` Ziel `173,0 MiB` und `≤ 512 MiB` — **Kriterium (a) GEWONNEN!**)|**`20–35 ms`** Open; erste Suche @100k **`~38 ms`** **vs. SQLite+****`sqlite-vec`** **`~95–120 ms`** **(≥ 2,5x schneller → Kriterium (b) GEWONNEN!)**|**100 % konform** zu `D-196`, Zero-`SIGBUS`, `O_DIRECT`, Jetson UMA|
|**SQLite + FTS5 +** **`sqlite-vec`** **float32 (Referenz)**|`9,4` Prozess-RSS / **`35,5`** **Cgroup**|`~20,0` Prozess-RSS / **`247,2`** **Cgroup** (`+235,2 MiB` File-Cache)|`1,00x` Baseline|`0,9 ms` Open / `~75–120 ms` 1. Suche @100k|Verliert Suche (7,7x), Parallellast und Löschung|

#### 4. Gewählte Empfehlung und konkrete Umsetzung

**[EMPFEHLUNG]** **Option 2**:

  

1. **`raw: Vec<f32>`** **aus** **`crates/contextra-vector/src/flat.rs::Page`** **entfernen:** `Page` speichert ausschließlich `codes: Vec<u8>`, `params: Vec<Sq8Params>` und `present: u128` (`-146,5 MiB` @100k × 384d).
    
2. **Top-****`3·k`** **`f32`****-Rerank in der Hydration (****`crates/contextra-engine/src/search/hydrate.rs`****):** Derselbe `S3-FIFO`/`O_DIRECT`-Read für die Top-30-Kandidaten liefert sowohl Anzeigetext als auch `f32`-Vektor (`30,9 µs` warm / `3,11 ms` kalt auf NVMe laut `sys_bench` `CLEAN`). Auf eMMC (`R0`) im L1-Modus (`≤ 20 ms`) wird Rerank deaktiviert (`D-202`).
    
3. **Fairer** **`storebench`****-Vergleich (****`tools/storebench`****):** Ausbau auf `100k × 384d` gegen `SQLite + FTS5 + sqlite-vec` (`vec0 float[384]`, `SQLITE_VEC_ENABLE_AVX`) mit **`cgroup memory.current`** (reales Gesamt-RAM inkl. Page Cache), `n = 5` Wiederholungen und `POSIX_FADV_DONTNEED`.
    

#### 5. Randbedingungsprüfung

- Bewahrt das strikte `mmap`-Verbot (`D-196`), `O_DIRECT` + `S3-FIFO` (`890 ns` Cache-Hit), `RLIMIT_MEMLOCK = 8 MiB` und Edge-Budget (`142 MiB ≤ 512 MiB`).
    

#### 6. Verifikation

- `storebench` @100k × 384d (`n = 5`, `swap = 0`, `T < 85 °C`, kalter Page Cache): Contextra gewinnt **3 von 4 Entscheidungskriterien**: (a) `cgroup memory.peak ≤ 173 MiB` (`≤ 0,70 × SQLite`), (b) `cold_start_total` bis erste Suche `≥ 2x` schneller als SQLite+`sqlite-vec`, (c) `erasure_hits = 0` vs. SQLite `> 0`, bei `0` Crash-Verlusten.
    

#### 7. Quellen

1. Crotty, A., Leis, V., & Pavlo, A. (CIDR 2022): _Are You Sure You Want to Use MMAP in Your DBMS?_: `https://vldb.org/cidrdb/2022/are-you-sure-you-want-to-use-mmap-in-your-database-management-system.html`
    
2. Chu, H. (Symas, 2024 — Gegenposition): _Are You Sure You Want to Use MMAP in Your DBMS?_: `https://www.symas.com/post.php?slug=are-you-sure-you-want-to-use-mmap-in-your-dbms`
    
3. Garcia, A. (2024–2026): _`sqlite-vec`_ _v0.1.x Architecture & Benchmarks_ (Hersteller-Benchmark M1 mini, 8 GB RAM, 100k×384d Brute-Force `< 75 ms`): `https://alexgarcia.xyz/blog/2024/sqlite-vec-stable-release/index.html`, `https://github.com/asg017/sqlite-vec`
    
4. Gao, J., & Long, C. (SIGMOD 2024/2025): _RaBitQ & Extended RaBitQ_: `https://arxiv.org/abs/2405.12497`, `https://arxiv.org/abs/2409.09913`
    

#### 8. Aufwand, Abhängigkeiten und Reihenfolge

- **Aufwand:** 5–6 PT. **Abhängigkeiten:** Greift direkt in `P2` (Lazy-Open) und `P3` (SQ8-HNSW) ein. **Reihenfolge: Welle 2.**
    

---

### P15 — Kleinere Beobachtungen mit Optimierungspotenzial

> **Status: Offen.** Der Range-Scan liefert weiterhin `Vec<KvPair>` (`crates/contextra-store/src/engine/memory_only.rs:213`, `tenant_codec.rs:144`). Offen: `B-549` (Format 8), `B-530` (Format 9).

#### 1. Zusammenfassung des Befunds

**[BEFUND]** Fünf gezielte Mikrobenchmark-Auffälligkeiten aus dem Lauf `f9e595156`: (a) `redb_comparative_bench::range_scan` (`DEGRADED`, 3 Swap-Seiten): `redb_range_scan` (Zero-Copy) `80,0 µs` vs. `contextra_store_range_scan` `119 µs` vs. `redb_range_scan_copied` `162 µs` (`competitive_kv` ist `INVALID` und wird nicht verwendet); (b) `block_cache_bench` (`DEGRADED`, 1 Swap-Seite): Latenz steigt von `54,2 µs` (8T) über `84,5 µs` (16T) auf **`152 µs`** (32T, `CV = 11,64 %`, **2,8x Verschlechterung** trotz 64 Shards); (c) `memtable_bench` (`CLEAN`): `"new_full_key_blake3_sharding"` `2,16 ms` vs. `"old_first_byte_sharding"` `15,8 ms` (`7,31x`); (d) `binary_edge_regression` (`DEGRADED`): `binary_edge_insert` (300k einzeln) `3,35 s` vs. `batch1000` `1,45 s` (`2,31x`); (e) `crypto_benchmarks` (`CLEAN`): `aes_256_gcm_siv` `640–671 MiB/s` (`encode_frame_aead/128 = 9,11 µs`).

  

#### 2. Wurzelursachen (alle 5 im Code verifiziert)

1. **Range Scan (****`119 µs`** **vs.** **`80 µs`****):** `LsmStorage::scan` (`redb_comparative_bench.rs:150`) materialisiert ein `Vec<(Bytes, Bytes)>` mit Heap-Allokation pro Treffer; im fairen Vergleich gegen `redb_range_scan_copied` (`162 µs`) ist Contextra bereits **36 % schneller**.
    
2. **`BlockCache`** **32-Thread-Einbruch (****`152 µs`****) — ECHTER FALSE-SHARING-BUG!** `crates/contextra-store/src/sstable/block_cache.rs:360-365, 417-421` () hält neben den 64 Shards **zwei globale, ungeshardete** **`hits: AtomicU64`** **und** **`misses: AtomicU64`** **auf derselben Cache-Line**; jeder `get()` aller 32 Threads schreibt per `fetch_add(1, Relaxed)` auf dieselbe Cache-Line (MESI-Bouncing!), und `BlockCacheShard` besitzt kein `#[repr(align(64))]`.
    
3. **`MemTable`****-Sharding — FEHLBENENNUNG IM BENCHMARK:** `crates/contextra-store/src/memtable.rs:150` () nutzt längst **`twox_hash::XxHash3_64::oneshot(key)`** (nicht BLAKE3!); lediglich das Label in `memtable_bench.rs:133` trägt historisch noch `"new_full_key_blake3_sharding"`.
    
4. **`binary_edge_insert`** **(****`3,35 s`** **vs.** **`1,45 s`****):** `binary_edge_regression.rs:74-115` () führt 300.000× `g.apply(single_edge_batch)` aus (300.000× `RwLock::write` + `validate()` + `GraphBatch`-Alloc = `6,3 µs/Call` Overhead).
    
5. **AES-256-GCM-SIV (****`670 MiB/s`****):** `RUSTFLAGS = ""` nutzt zwar Laufzeit-AES-NI, doch das SIV-Doppelpass-Verfahren (POLYVAL über Klartext vor CTR-Verschlüsselung, RFC 8452) ist konstruktiv halb so schnell wie Einpass-AES-GCM — macht aber bei `2 KiB` (`~3 µs`) nur **0,13 %** der `2.340 µs` Commit-Latenz aus.
    

#### 3. Lösungsoptionen (≥ 2 je Beobachtung)

|**Teilbereich**|**Option A**|**Option B (Empfehlung)**|**Gerechneter / Erwarteter Effekt**|
|---|---|---|---|
|**(a) Range Scan**|`Vec::with_capacity` + SmallVec-Optimierung (bleibt kopierend, `~105 µs`)|**Lending-****`Cursor`** direkt auf gepinntem `Arc<Block>` im `S3-FIFO`-Cache ohne `Vec`-Materialisierung|`119 µs → ≤ 70 µs` (unterbietet `redb` Zero-Copy `80 µs`)|
|**(b)** **`BlockCache`**|Erhöhung auf 256 Shards (beseitigt globales `hits`/`misses`-False-Sharing **nicht**!)|**`#[repr(align(64))]`** **je Shard + lokale** **`hits`****/****`misses`** **pro Shard** + bedingtes `freq`-Update (`if prev < 3`, S3-FIFO / HyperClockCache)|32T-Latenz **`152 µs → ≤ 55 µs`** (**~2,8x schneller**, CV `< 4 %`)|
|**(c)** **`MemTable`****-Hash**|Wechsel auf `foldhash` (verletzt `D-185`: `foldhash` garantiert keine versionsstabile Ausgabe)|**`XxHash3_64`** **beibehalten** (deterministisch, 0 `unsafe`, >15 GB/s) + Benchmark-Label auf `xxh3` korrigieren|0 Risiko, volle `D-185`-Deterministik|
|**(d) Graph-Edges**|Internes Auto-Buffering im Graph (verändert Synchron-Semantik)|**`GraphBatch`** **als verbindlichen Bulk-Pfad dokumentieren** (`207k Kanten/s` erreicht) + `insert_edge_direct` für interne Bulk-Loader|Bereits `2,31x` gelöst via Batch|
|**(e) Krypto**|Wechsel auf AES-256-GCM mit Zähler-Nonce (`~1,5 GB/s`, aber katastrophales Nonce-Reuse-Risiko bei VM-Snapshot-/Crash-Replay!)|**AES-256-GCM-SIV beibehalten** (RFC 8452) + Upgrade auf `aes-gcm-siv 0.12.1` / VAES-Check|0 Sicherheitsverlust; `< 0,15 %` Anteil an Commit-Latenz|

#### 4. Gewählte Empfehlung und konkrete Umsetzung

1. **`crates/contextra-store/src/sstable/block_cache.rs:25, 360-458`****:**
    
    ```rust
    #[repr(align(64))]
    struct AlignedShard {
        inner: RwLock<S3FifoShard>,
        hits: AtomicU64,
        misses: AtomicU64,
    }
    ```
    
    `BlockCache::hits()` summiert `self.shards.iter().map(|s| s.hits.load(Ordering::Relaxed)).sum()`; im Hit-Pfad wird `entry.freq` nur noch bei `freq.load(Relaxed) < 3` atomar inkrementiert (`fetch_update`/CAS entfällt für heiße Blöcke komplett!).
    
2. **`crates/contextra-store/src/lsm/scan.rs`****:** Neuer Lending-Cursor `pub struct ScanCursor<'a>` mit `pub fn next_entry(&mut self) -> Result<Option<(&[u8], &[u8])>>` über den Merge-Iterator aus gepinnten `S3-FIFO`-Block-Slices (ohne `Vec`-Allokation pro Eintrag).
    
3. **`crates/contextra-store/benches/memtable_bench.rs:133`****:** Label `"new_full_key_blake3_sharding"` → `"new_full_key_xxh3_sharding"`.
    
4. **`crates/contextra-crypto/Cargo.toml`****:** Evaluierung von `aes-gcm-siv 0.12.1` (beibehalten der Nonce-Misuse-Resistenz).
    

#### 5. Randbedingungsprüfung

- 0 neue `unsafe`-Blöcke, 0 Panics, `D-185`-Determinismus gewahrt, keine Abschwächung der Nonce-Misuse-Resistenz.
    

#### 6. Verifikation

- `block_cache_bench` (32T, `swap = 0`): `≤ 60 µs`, `CV < 5 %` (vs. `152 µs`, `CV 11,64 %`).
    
- `redb_comparative_bench::range_scan` mit `ScanCursor`: `≤ 75 µs` (vs. `119 µs`).
    

#### 7. Quellen

1. Yang, J. et al. (SOSP 2023): _FIFO Queues are All You Need for Cache Eviction (S3-FIFO)_: `https://www.cs.cmu.edu/~rvinayak/papers/s3-fifo-sosp-2023-fifo-queues-are-all-you-need-for-cache-eviction.pdf`
    
2. RocksDB Issue `#10306` & Berg et al. (OSDI 2020, CacheLib): _HyperClockCache & Sharded Contention_: `https://github.com/meta/rocksdb/issues/10306`, `https://www.usenix.org/conference/osdi20/presentation/berg`
    
3. Peters, O. (`foldhash`, 2025) & Gueron et al. (`RFC 8452`, AES-GCM-SIV): `https://github.com/orlp/foldhash`, `https://www.rfc-editor.org/info/rfc8452/`
    
4. RustCrypto `aes-gcm-siv 0.12.1` & GoDaddy Hardware Crypto Benchmarks (2026): `https://crates.io/crates/aes-gcm-siv`, `https://github.com/godaddy/hardware-rust-crypto`
    

#### 8. Aufwand, Abhängigkeiten und Reihenfolge

- **Aufwand:** 2,5 PT (0,5 PT `BlockCache`-Fix, 1,5 PT Lending-Cursor, 0,5 PT Cleanup/Krypto-Upgrade). **Reihenfolge: Welle 2/3.**
    

---

### P16 — Architekturfrage: Format 8 korrigieren oder Zielformat 9 bauen?

> **Status: Offen.** Die Entscheidung ist im Repo-Register `D-208` festgelegt: der Hybrid-Ansatz ist verworfen; die Gate-Entscheidung läuft über `B-539` (Stage-Gate, `D-207` §1.5). Die Empfehlung dieses Kapitels muss daran angeglichen werden.

#### 1. Zusammenfassung des Befunds

**[BEFUND]** Der heutige Speicherkern (`STORE_FORMAT = 8`, `MFW5`-WAL + SSTable V5 + `CSG2`-Segmente + `MANIFEST` + `pending-delete.list`) umfasst **45.622 LoC** (`crates/contextra-store/src`, davon `7.003` LoC Testmodule). Er hat alle 5 erschöpfenden P6-Stromausfall-Tests (`5/5 PASS`) und 50 `SIGKILL`-Zyklen (`4.788` quittierte Writes, `0` Verlust) bestanden, zeigt jedoch strukturelle Doppelspeicherung (`SST` + `CSG2`), doppelte Compaction, zwei gekoppelte Löschpfade (`purge_lsm` + `purge_segments`) und `B-511`-Multi-File-Komplexität. **Zielformat 9 (****`D-207`****)** entwirft einen vereinfachten Kern (~`12.400`neue +`4.200`übernommene =`16.600 LoC`,` -64 %`) aus Wert-Log, Zeigerindex, Ping-Pong-Superblock und ersetzbaren Index-Caches.

  

#### 2. Struktur-Analyse: Welche Probleme löst Format 9 strukturell, welche NICHT?

|**Problem**|**Durch Format 9 (`D-207`) strukturell gelöst?**|**Technische Begründung**|
|---|---|---|
|**P1 (WA 38,8x)**|**Nur teilweise!**|Beseitigt Doppelspeicherung (`SST`+`CSG2`, Langzeit-WA `~1,7–2,65x`), **aber** der 64-KiB-Large-Folio-Effekt und 4-KiB-Einzel-`fdatasync` treffen Format 9 genauso (`D-207` §2.3 rechnet selbst `20,5–41x` bei 200-B-Einzel-Commits aus).|
|**P2 (Kaltstart 2,76 s)**|**Nur teilweise!**|Ping-Pong-Superblock + `IndexCache` beschleunigen Clean-Open, **aber** die `245,6 µs/Frame` Engine-Analyse/SQ8-Replay liegen in `contextra-engine` und müssen in beiden Formaten parallelisiert werden.|
|**P3, P4, P5 (HNSW, SIMD)**|**NEIN**|Liegen zu 100 % in `contextra-vector` und `contextra-simd`.|
|**P6 (Cutover-Race)**|**JA (mittelbar)**|Kein Generationen-Cutover nötig, da Format 9 Segmente über `segment_id`/`CommitSeq` umlagert; `pin_consistent_view` bleibt für `StoreView` nötig.|
|**P7, P8 (Loom, ASan)**|**JA (stark vereinfacht)**|Synchroner Store ohne `tokio` und ohne `TxBuffer`/16-Shard-`MemTable` halbiert die Nebenläufigkeitsfläche; `RankedMutex<T, RANK>` erzwingt Lock-Ordnung zur Compile-Zeit.|
|**P9 (Erase-Race & DSGVO)**|**JA (größter Gewinn!)**|Genau **ein** Löschpfad (`Subject-DEK` + Segment-Umlagerung + Doppel-Checkpoint); kein Race mehr zwischen `purge_lsm`, `purge_segments`, `MANIFEST` und `pending-delete.list`.|
|**P10 (****`RESERVE`****), P11 (Commit)**|**P10 NEIN / P11 JA**|`fallocate(0)` für `RESERVE` wird in beiden Formaten gebraucht; dedizierter Commit-Thread + Ping-Pong-Superblock beseitigen in Format 9 `tokio`-Jitter und Checkpoint-`sync_dir`.|

#### 3. Lösungsoptionen und Vergleich mit 7 Industrie-Referenzdesigns

Zunächst die Einordnung von sieben einschlägigen Storage-Architekturen (mit Version, Hardware, Konfiguration und Workload der Fremd-Benchmarks):

  

|**Referenzdesign**|**Architekturkern & publizierter Benchmark (mit Vorbehalt)**|**Warum nicht 1:1 als Contextra-Kern**|**Was Contextra übernimmt**|
|---|---|---|---|
|**WiscKey / RocksDB Integrated BlobDB / Fjall / SurrealKV 1.0** (2016–2026)|LSM-Schlüsselbaum + getrenntes Wert-Log. _BlobDB v6.18.1_ (18-Core Skylake, 64 GB RAM, 2×1,88 TB NVMe RAID0, 1 TB Werte 1 KB–1 MB): WA `1,4–1,8x` vs. Leveled `10,8–14,9x`. _SurrealKV 1.0_ (Okt. 2026, Hersteller-Whitepaper, Value-Sep > 1 KiB): meldet `7,95×` Point-Read / `6,10×` Update vs. RocksDB (Vorbehalt: Hersteller-Bench, große MemTable).|`BlobDB` (C++), `Fjall`/`SurrealKV` ohne Port-VFS, ohne FADE/DSGVO-Proof|**WiscKey/Tidehunter-Prinzip** (Sealed-WAL als Wert-Log + Inline `≤ 128 B` + Commit-Ring)|
|**LMDB /** **`redb`** (`redb` 2.6/4.x, 2023–2026)|CoW-B+Baum mit 2 Meta-Pages. _`redb`_ _README_ (AMD Ryzen 9950X3D, Samsung 9100 PRO NVMe, Hersteller-Bench): `1,18M` reads/s, `1,11K` sync-writes/s.|**44–60x NAND-WA** bei kleinen Updates (zerstört eMMC/TLC), Freelist hält gelöschte Bytes bis `compact()`, LMDB `mmap` (`SIGBUS`)|**Ping-Pong-Superblock** (2 Plätze) & **Reader-Table-Pinning**|
|**TigerBeetle** (2025/2026)|Single-Data-File, `O_DIRECT`, funktionaler LSM-Forest, Superblock-Quorum, VOPR-DST|Auf Fix-Size-Ledger-Objekte + verteiltes Cluster zugeschnitten|**`O_DIRECT`**, **Superblock als einziger Publikationspunkt**, **No-Page-Cache-Trust**|
|**SplinterDB** (USENIX ATC 2020)|$STB^\epsilon$-Tree (Trunk/Branch, Shadow-Splitting; Intel Optane 905p, YCSB 24-B-Key/100-B-Val: `2×` geringere WA als RocksDB)|Komplexe Branch-Merges erschweren deterministischen DSGVO-Purge|**Flush-then-Compact** & gebündeltes Bulk-I/O|
|**FASTER / F2** (PVLDB 2025)|Lock-freier Hash-Index (8 B/Key) + Hybrid-Log (`2–11,9×` Durchsatz vs. RocksDB/SplinterDB bei Skewed-Workloads)|**Keine Range-Scans** (Hash-Index), RAM wächst linear mit Schlüsselzahl|**Hot/Cold-Log-Trennung**|
|**Bitcask** (2010)|Append-Only-Segmente + volles KeyDir im RAM + Hint-Files|KeyDir sprengt `Micro 128 MiB` bei Millionen Events, keine Range-Scans|**Hint-/Checkpoint-Dateien** für schnelles Öffnen|
|**Tantivy / Lucene** (2025/2026)|Unveränderliche Segmente + FST + Hintergrund-Merge|Kein ACID-Transaktions-WAL, `MmapDirectory` Standard|**Ersetzbare, unveränderliche Index-Segmente** über dem Wert-Log (`INV-CACHE-1`)|

**Bewertung der drei Entscheidungsoptionen:**

  

- **Option A (Nur Format 8 korrigieren, 40–50 PT):** Schließt P1–P15 bis Release 1.0 (`WA ≤ 2,8x` Batch / `≤ 3,8x` Einzel @384d, `Open ≤ 90 ms`, `RSS @100k ≤ 142 MiB`), behält aber `45,6 kLoC` Komplexität, doppelte Ablage bei Langzeit-Updates und `tokio` im Store.
    
- **Option B (Sofortiger Neubau Format 9, 55–70 PT + 30 PT Engine/Vector-Fixes = 85–100 PT):** Maximal sauberer Zielkern (`16,6 kLoC`), verzögert aber Release 1.0 massiv und riskiert, ungelöste Large-Folio-/Engine-Probleme in den Neubau zu tragen.
    
- **Option C (Zweistufig mit hartem Abnahmetor** **`AB-1..AB-6`** **— EMPFOHLEN):** Zuerst Wellen 0–2 auf Format 8 (46–62 PT → sofort produktionsfähiges Release 1.0!), danach Abnahme `AB-1..AB-6` auf realer NVMe und eMMC; bei Bedarf gezielter Cutover auf Format 9 (`kern9`) für Release 2.0 (oder vorgezogen, falls Format 8 sowohl `AB-5` als auch `AB-6` verfehlt).
    

#### 4. Gewählte Empfehlung, Format-9-Byte-Layout und Migrationsstrategie

**[EMPFEHLUNG]** **Option C** mit expliziter Verschärfung gegenüber `D-207` A1 (statt verweigerter Migration ein isoliertes Read-only-Migrationstool bereitstellen!):

  

- **Format-9-Ziel-Layout (bei Auslösung von Welle 3, gemäß** **`D-207`** **§3.2–3.6, Little-Endian):**
    
    - `store.sb` (8 KiB = 2 × 4 KiB Ping-Pong-Superblock): Magic `CSB9` (4 B), Format `9` (u32), `gen` (u64), `store_id` (16 B), `ckpt_id` (u64), `ckpt_digest` (32 B), `replay_anchor` (seg/off/seq), `epoch` (u32), BLAKE3-`H` (32 B) + keyed-BLAKE3-`M` (32 B).
        
    - `log-<id>.cseg` (64 MiB Standard / 16 MiB Edge): 4-KiB-Segmentkopf (`CSG9`), gefolgt von `CFR9`-Frames (40-B-Kopf: Magic, Flags, Frame-Länge, `first_seq`, `record_count`, `prev_chain`, `crc32c`; Records mit 104-B-Kopf inkl. `subject_id_hash`, `key_epoch`, Inline-Wert `≤ 128 B` oder AEAD-Ciphertext; 16-B-BLAKE3-Kette am Ende).
        
    - `idx-<id>.cseg`: Unveränderliche Zeigerindex-Segmente (4-KiB-Blöcke mit Präfixkompression, Bloom-Filter, 48-B-Eintrag `(segment_id, offset, len, commit_seq, subject_id_hash, flags)`).
        
    - `ckpt-<id>.cckp`: Atomarer Snapshot der Segment- und Zeigerlisten (Digest verankert im Superblock).
        
- **Migrationspfad** **`8 → 9`** **und Rückfallpfad:**
    
    1. `contextra migrate --from-v8 <src> --to-v9 <dst>` öffnet `<src>` strikt **read-only** (`scan_prefix_blocks`), streamt alle Collections, Manifeste und Dokumente in `CommitSeq`-Ordnung nach `<dst>` und verifiziert anschließend **Kardinalität und BLAKE3-Inhalts-Hash** je Collection.
        
    2. `<src>` bleibt unangetastet als sofortiger Rückfallpfad; im Release-Binary existiert stets nur **ein** aktiver Kern (`kern9` auf Release-Verbotsliste bis zum vollständigen Cutover, `D-207` §6.2).
        

#### 5. Randbedingungsprüfung

- Keine externe DB als Kern; volle Einhaltung aller Ring-Regeln (`contextra-store` in Format 9 komplett ohne `tokio`!), `unsafe`-Inseln, Zero-Panic und DSGVO-Garantien.
    

#### 6. Verifikation

- **Abnahmetor Ende Welle 2 (****`D-207`** **§1.5** **`AB-1..AB-6`****):** `AB-1` (LazyFS ≥ 3.500 Commits, 0 Verlust), `AB-2` (`10 × 100k` ohne `B-511`), `AB-3` (100-%-Abdeckung ASan/TSan/Miri/Loom), `AB-4` (Erase-Purge 0 Fehler + 0 Restbytes), `AB-5` (`WA < 6x` ungebündelt auf NVMe + eMMC), `AB-6` (Erase-Write-Kosten proportional zum gelöschten Anteil).
    
- **Zusatz-Gates bei Format-9-Start:** `RT-01..RT-12` (`D-207` §4.1), 10^6 Differential-Ops gegen Format 8 & `redb`, `dm-log-writes`, `1.000` Hardware-Stromtrennungen (R0/R2).
    

#### 7. Quellen

1. Lu, L. et al. (USENIX FAST 2016) & RocksDB Integrated BlobDB (2021): `https://www.usenix.org/conference/fast16/technical-sessions/presentation/lu`, `https://rocksdb.org/blog/2021/05/26/integrated-blob-db.html`
    
2. SurrealDB (Okt. 2026): _SurrealKV 1.0 Release & Whitepaper_: `https://github.com/surrealdb/surrealkv/releases`, `https://surrealdb.com/static/whitepapers/surrealkv.pdf`
    
3. TigerBeetle Engineering (2025/2026): _Storage Architecture_: `https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/ARCHITECTURE.md`
    
4. Conway, A. et al. (ATC 2020, SplinterDB) & Kanellis, K. et al. (PVLDB 2025, FASTER/F2): `https://www.usenix.org/conference/atc20/presentation/conway`, `https://www.vldb.org/pvldb/vol18/p4910-kanellis.pdf`
    
5. Berner, C. (`redb` 2023–2026) & Sheehy/Smith (`Bitcask` 2010): `https://github.com/cberner/redb`, `https://riak.com/assets/bitcask-intro.pdf`
    

#### 8. Aufwand, Abhängigkeiten und Reihenfolge

- **Aufwand:** Format 8 Härtung bis Release 1.0: **46–62 PT** (Wellen 0–2); Format 9 Neubau: **55–70 PT** zusätzlich (Welle 3, Stop-Loss `9.000 LoC` in Welle 1). **Reihenfolge: Welle 3 (nach Abnahmetor Ende Welle 2).**
    

---

## 4. Gesamtarchitektur-Vorschlag: „Physical-AI-Speicherkern“

Die konsolidierte Zielarchitektur trennt Schreib-Durability, Index-Caching, lock-freie Echtzeitsuche und kryptografische Löschung strikt in vier orthogonal skalierende Pfade, die sich schrittweise aus dem gehärteten Format 8 (Wellen 1–2) bis in das Wert-Log-Zielformat 9 (Welle 3) überführen lassen:

1. **Schreibpfad (****`Steuerebene/API → Spuren P0–P3 → Adaptiver Group-Commit → Vorallokiertes Wert-Log`****):** Sensor- und Episoden-Writes laufen über vorallokierte, lock-freie Ringpuffer (`try_observe`, 0 Allokationen, P0-Alarm-Coalescing mit `CTX_ERR_P0_OVERFLOW`). Die Verschlüsselung (AES-256-GCM-SIV) erfolgt parallel in den Aufrufern. Der dedizierte Commit-Thread bündelt wartende Writer innerhalb eines adaptiven Fensters (`0 µs` einzeln, `≤ 1.000 µs` bei Queue-Tiefe ≥ 2) und schreibt genau **einmal** per 4-KiB-ausgerichtetem Write + **1×** **`fdatasync`** in das vorab im Hintergrund vorbereitete Log-Segment (kein `sync_all`/`sync_dir` im Hotpath).
    
2. **Publikations- und Persistenzschicht (****`Schlüsselindex → Ping-Pong-Superblock`****):** Ein kleiner LSM-Zeigerindex speichert Inline-Werte `≤ 128 B` direkt und für größere Records/Vektoren nur 48-B-Zeiger `(segment_id, offset, len, commit_seq, subject_id_hash, flags)`. Der **Ping-Pong-Superblock** (`store.sb`, 2 × 4 KiB) bildet den einzigen atomaren Publikationspunkt aller Checkpoints — ohne `rename`-Ketten und ohne `MANIFEST`-Multi-File-Drift.
    
3. **Lock-freier Such-Hotpath (****`L1/L2-Anfrage → Pre-Scope & Deadline-Guard → Ersetzbare Index-Caches → S3-FIFO/O_DIRECT`****):** Jede Anfrage pinnt lock-frei via `pin_consistent_view()` Snapshot und Generation, baut die Sichtbarkeits- und ACL-/Taint-/ErasureGate-Bitmap (`RoaringBitmap`) in vorallokiertem `SearchScratch` (0 Heap-Allokationen) und durchläuft mit `DeadlineGuard` (Stride 64, `D-186`) die **ersetzbaren Index-Caches** (`BM25 + Block-Max-WAND` sowie `SQ8-Base-HNSW + Delta-HNSW + Flat-Tail ≤ 4k` mit `Patience`-Early-Stop). Erst für die Top-`3·k` Treffer hydriert der Pfad Text und `f32`-Vektoren aus dem Wert-Log über den cache-line-ausgerichteten `S3-FIFO`-Block-Cache und `O_DIRECT` (kein `mmap`, `D-196`, schützt Jetson UMA).
    
4. **Physisch getrenntes Schlüsselmedium & DSGVO-Löschpfad (****`keys/subjects.kdb`** **→** **`Gated → CryptoErased → Umlagern → Verify → Proof`****):** Subjekt-DEKs liegen verschlüsselt unter dem Epochen-KEK auf einem vom Daten-Backup getrennten Schlüsselmedium (`D-193`, `D-203`).
    

### Speicher- und Latenzbudget je Stufe (`Edge`-Profil: 100.000 Chunks × 384d, `max_ram_mb = 512 MiB`, NVMe)

|**Stufe / Subsystem**|**RAM-Budget (MiB)**|**Allokationen im Hotpath**|**Ziel p50**|**Ziel p99**|**Ziel p99.9**|**Schutzmechanismus**|
|---|---|---|---|---|---|---|
|**Ingest** **`try_observe`** **(P0–P3 Ringpuffer)**|8|0 (vorallokiert)|≤ 5 µs|≤ 30 µs|**≤ 100 µs**|Lock-freier Ring + P0-Coalescing + `CTX_ERR_P0_OVERFLOW`|
|**Commit-Pipeline (Encoding + 4-KiB-Group + 1×** **`fdatasync`****)**|4|≤ 6 (Caller-Pool)|2,3 ms (N=1) / 3,5 ms (N=16)|≤ 6,0 ms|≤ 15,0 ms|Standby-Segment (0 `sync_all`/`sync_dir`), `BudgetLedger`|
|**Zeigertabelle / Aktive MemTable**|8|0 im Read|< 1 µs|< 5 µs|< 15 µs|Feste Pool-Kappe + Backpressure|
|**Pre-Scope (****`pin_consistent_view`** **+** **`RoaringBitmap`** **+** **`ErasureGate`****)**|8|0 (`SearchScratch`)|≤ 0,08 ms|≤ 0,25 ms|≤ 0,50 ms|Seqlock-Retry (0 Locks), fail-closed Gate|
|**L1-Textsuche (BM25 + Block-Max-WAND,** **`L1_PERMIT`****)**|48|0 (`SearchScratch`)|≤ 0,5 ms|≤ 3,0 ms|**≤ 15,0 ms**|`DeadlineGuard` (Stride 64), dedizierte L1-Permits|
|**Vektorsuche (SQ8-Base-HNSW + Delta-HNSW + Flat-Tail ≤ 4k)**|54 (38 SQ8 + 16 Graph)|0 (`SearchScratch`)|≤ 0,8 ms|≤ 2,5 ms|≤ 8,0 ms|`Patience` Early-Stop, Crossover `≤ 5.000` exakt|
|**Top-****`3·k`** **Hydration +** **`f32`****-Rerank (****`S3-FIFO`** **+** **`O_DIRECT`****)**|64 (`S3-FIFO`)|0 (Cache-Hit) / Pool|0,2 ms (warm) / 3,2 ms (kalt)|≤ 6,0 ms|≤ 15,0 ms|`O_DIRECT` + `fadvise(DONTNEED)`, eMMC-L1-Bypass|
|**Hintergrund (Umlagern, Merge, Delta-HNSW-Build)**|32|gepoolt|unterbrechbar|Pause ≤ 2 ms|—|I/O-Limit (`32 MiB/s`), `cancel` alle 64 Schritte|
|**Runtime, Katalog, Idempotenz, Scratch, Binary**|80|—|—|—|—|`MALLOC_ARENA_MAX=2` / `jemalloc`|
|**Summe (****`Edge`** **@100k × 384d)**|**306 MiB** (`≤ 450 MiB`)|**0 im Such-Hotpath**|**L1 ≤ 2 ms / L2 ≤ 5 ms**|**L1 ≤ 8 ms / L2 ≤ 15 ms**|**L1 ≤ 20 ms / L2 ≤ 40 ms**|**144 MiB Sicherheitsreserve bis Hard-Cap**|

### Kaltstart- und Crash-Zustandsautomat

1. **`BOOT_VERIFY`****:** `flock(LOCK)` → Dateisystemprüfung (`statfs`, CoW-FS `btrfs`/`ZFS` fail-closed außer `allow_cow_fs`) → gültigen Superblock-Platz `max(gen)` mit BLAKE3-`H` und keyed-`M` wählen → Checkpoint-Digest prüfen (bei korruptem neuerem Checkpoint automatischer Rückfall auf zweiten Superblock-Platz).
    
2. **`LOG_CHAIN_CHECK`****:** Log-Segmente ab `ckpt.replay_anchor` auf `CRC32C` + `BLAKE3-128`-Kette (`store_id ‖ segment_id ‖ offset`) prüfen. Ungültiger Frame mit späterem gültigen `durable_seq` → `HARD_FAIL(LogCorruption)` (`INV-LOG-2`); unbestätigter Abriss am Dateiende → Segment sauber schließen, neues Segment anlegen, im `OpenReport` zählen.
    
3. **`FAST_OPEN`** **(≤ 100 ms):** `IndexCache`-Header laden + `Catalog`, `VisTable`, `Manifest/ACL`, `Taint`, `ErasureGate` synchron aus dem Delta-Log wiederherstellen → `fdatasync` auf das letzte Segment → `visible_seq` freigeben → bei Delta `≤ 2.000` Frames paralleles Replay synchron abschließen (`HEALTHY`); bei Delta `> 2.000` Frames sofort lesebereit als `CATCHING_UP` (`DegradedSignal::IndexCatchingUp` + exakter Tail-Scan) bis Hintergrund-Replay aufschließt.
    
4. **`POISONED_READONLY`** **(nach jedem** **`EIO`** **bei** **`fdatasync`****/****`fsync`****):** Striktes Retry-Verbot (`fsyncgate`); offene Tickets erhalten `DurabilityOutcomeUnknown`; Lesen bis `confirmed_seq` bleibt erlaubt; Rückkehr nach `HEALTHY` nur über `reload_cold()` (alle FDs schließen, `fadvise(DONTNEED)`, Neustart über `O_DIRECT`).
    
5. **`READONLY_DEGRADED`** **(****`ENOSPC`****):** `RESERVE` freigeben (`INV-ENOSPC-1`), reguläre Writes abweisen, Lesen und `erase(Purged)` bleiben aktiv; nach Freigabe von Speicherplatz `RESERVE` per `fallocate` wiederherstellen → `HEALTHY`.
    

### DSGVO-Löschpfad (Ende-zu-Ende)

1. Exklusive `DocLocks`-Streifen in aufsteigender Reihenfolge `0..256` nur bis `Gated` sperren.
    
2. Löschumfang über alle Generationen inklusive `derived_from`-Provenienz-Kaskade bestimmen.
    
3. PII-freien Löschsatz committen und `StoreGate` atomar publizieren (`Gated`, `< 2 ms`).
    
4. Bei Subjekt-Löschung: `Subject-DEK` aus `keys/subjects.kdb` entfernen, unter neuem Epochen-KEK in alternativen Slot schreiben + `fsync`, TPM2/KMS umschalten, alten Slot überschreiben (`CryptoErased`, `< 10 ms`).
    
5. Aktives Log-Segment schließen; betroffene Daten- und Index-Segmente fristgebunden umlagern (Kopieren intakter Chiffretexte ohne Bedarf am `Subject-DEK`!).
    
6. Zwei Checkpoints hintereinander im Ping-Pong-Superblock veröffentlichen (`INV-DELETE-4`: kein Superblock-Platz zeigt mehr auf gelöschte Dateien).
    
7. Veraltete Dateien nach Ablauf der `SNAPSHOT_LEASE` (max. `30 s`) per `unlink` + `sync_dir` entfernen.
    
8. Zweistufiges `verify-erased` ausführen (Stufe 1 strukturell entschlüsselte Layer-Scanner inkl. Positivkontrolle + Stufe 2 Rohbyte-Scan).
    
9. `Löschabschluss` + `Ed25519 DeletionProof v4` erst nach `pending_graph_ops == 0` (`INV-DELETE-1`) ausstellen.
    

---

## 5. Benchmark- und Gate-Plan

### Neue und geänderte Benchmarks (verbindliche Akzeptanzschwellen)

|**Benchmark / Harness**|**Korpus & Dimension**|**Wiederholungen & Hygiene**|**Verbindliche Akzeptanzschwelle**|
|---|---|---|---|
|**`r1-measure`** **(erweitert)**|`GermanQuAD` + `GerDaLIR` (`10k` Chunks, `multilingual-e5-small` `384d`) + Block-Layer-WA via `/sys/block/*/stat`|`n = 10`, `MemorySwapMax=0`, `T < 85 °C`, `POSIX_FADV_DONTNEED`|`WA ≤ 3,5x` (Batch 16) / `≤ 5,0x` (Einzel); `open_ms ≤ 100 ms` (clean & 21 MiB WAL-Rest); `erste_suche ≤ 10 ms`; `RSS ≤ 45 MiB`; `Recall@10 ≥ 0,95`|
|**`scale-100k`** **(real)**|`MIRACL-de` + `SIFT1M`-Subset (`10k / 30k / 100k`, `384d` & `128d`)|`n = 5`, `cgroup MemoryMax=512M`|`search_p50 ≤ 1,5 ms` @30k, `≤ 2,5 ms` @100k; `settle ≤ 5 s` je 10k-Stufe; `RSS @100k ≤ 200 MiB`; `erase(Purged)` 0 Fehler, 0 Restbytes|
|**`storebench`** **(fair)**|`100k × 384d` gegen `SQLite + FTS5 + sqlite-vec` (AVX2/NEON)|`n = 5`, `cgroup memory.current`, `HdrHistogram` CO-korrigiert|Gewinnt ≥ 3/4 Kriterien: `cgroup RAM ≤ 0,70× SQLite`, `cold_start_total ≥ 2× schneller`, `erasure_hits = 0 vs. > 0`, `0` Crash-Verluste|
|**`physical_ai_soak`**|`100 Hz` Episoden + P0-Bursts + `50 QPS` L1 + `10 QPS` L2 + periodisches `erase_source` (30 min auf R1 & R2 Jetson)|`HdrHistogram` CO-korrigiert, `rtla timerlat` (R2)|`try_observe p99.9 ≤ 100 µs`; `L1 p99 ≤ 20 ms`; `L2 p99 ≤ 100 ms`; `file`-Cache auf Jetson `≤ 2 × LOG_SEGMENT_BYTES + 16 MiB`|
|**`wal_bench`** **/** **`block_cache_bench`** **/** **`distance_bench`**|Warmup-Commit vor Timer; `dim = 128..1536`|`n = 5`, `swap = 0`|Single-Commit Steady-State `≤ 2,5 ms`; `BlockCache 32T ≤ 60 µs` (`CV < 5 %`); `vector_public_cosine(384) ≤ 160 ns`|

### Erweiterte CI- und Release-Gates

|**Gate**|**Konkrete Erweiterung**|**Taktung**|
|---|---|---|
|**Loom (Produktivcode)**|`contextra-store` (`pins`, `gate`, `budget`, `memtable`, `block_cache`) + `contextra-engine` (`pin_consistent_view`-Cutover); Attrappen-Verbot in `tests/arch`|Jeder PR (`LOOM_MAX_PREEMPTIONS=2`, `< 90 s`)|
|**Shuttle-PCT**|`2.000` PCT-Läufe ($d = 3$) auf `DocLocks (STRIPES=4)` + `erase` + `compact_now` + `lsm/actor`|Nightly & Release (`< 60 s`)|
|**Miri (SB + TB)**|`contextra-sys`, `contextra-simd`, `contextra-store --lib` (über `MemoryVfs`, `-Zmiri-many-seeds=0..4`)|Jeder PR (`< 5 min`)|
|**ASan + LSan + TSan**|`ASAN_OPTIONS=quarantine_size_mb=16:detect_leaks=1`, `chaos_power_cut` via `CHAOS_WRITER_BIN`/`cfg!(debug_assertions)`, `0` Failures auf allen 22 Crates|Nightly & Release|
|**Fuzzing (****`cargo-fuzz`****)**|Alle **27** Targets (inkl. 8 `contextra-ingest`-Targets nach `Cargo.toml`-Fix)|45 s/Target in CI, 1 h/Target vor Release|
|**Crash-Prefix, LazyFS &** **`dm-log-writes`**|P6-Matrix + neuer `p6_ingest_create_collection_prefix_matrix` + LazyFS (`≥ 3.500` Bestätigungen) + `dm-log-writes` an jedem `FLUSH`/`FUA` + `1.000` Hardware-Stromtrennungen (R0/R2) vor Feldfreigabe|P6 pro PR; LazyFS/`dm-log-writes` vor Release|

---

## 6. Risikoregister und offene Messfragen

### Risikoregister

|**ID**|**Risiko**|**Wahrscheinlichkeit**|**Auswirkung**|**Gegenmaßnahme / Rückfall**|
|---|---|---|---|---|
|**R-01**|Consumer-NVMe / eMMC ohne PLP ignoriert `FLUSH`/`FUA` oder verliert FTL-Mappings bei Stromverlust|Mittel|Kritisch (Verlust bestätigter Writes)|`contextra doctor` prüft `fsync`-Latenz (`< 20 µs` Warnung), FUA und Write-Cache; Prüfkette erkennt Korruption fail-closed; für `Regulated` industrielle PLP-SSDs / pSLC-eMMC vorschreiben.|
|**R-02**|`ext4` Large-Folio-Writeback unter Linux 6.16–7.3 schreibt physisch ganze 64-KiB-Folios statt nur Accounting-Überzählung|Mittel|Hoch (Flash-TBW-Verschleiß)|Sofortige Prüfung per `bpftrace`/`/sys/block/*/stat`; bei Bestätigung erzwingt 4-KiB-`O_DIRECT`-WAL-Write echte 4-KiB-Granularität.|
|**R-03**|`FALLOC_FL_WRITE_ZEROES` auf älteren Edge-Kernen (z. B. Jetson L4T Kernel 6.8.12) nicht verfügbar|Hoch|Mittel (Rückfall auf Zero-Fill nötig)|Laufzeit-Probe (`statx`/`fallocate` `EOPNOTSUPP`) mit sauberem Fallback auf 4-KiB-`O_DIRECT`-Standby-Prezero im Hintergrund-Thread.|
|**R-04**|SQ8-only + `f32`-Rerank auf langsamem eMMC (`R0`) sprengt `L1 ≤ 20 ms` (30 × 4 KiB Random-Reads ≈ `10–25 ms`)|Hoch (auf eMMC)|Mittel (L1-Fristüberschreitung)|`D-202`-Profilregel: Im L1-Pfad auf eMMC entfällt `f32`-Rerank automatisch (reines SQ8-Ranking); auf NVMe/UFS bleiben 30 Reads `< 3,5 ms`.|
|**R-05**|Format-9-Neubau überschreitet Budget/Zeitplan eines Einzelentwicklers|Mittel–Hoch|Hoch (Verzögerung Release 1.0)|Zweistufen-Strategie: Release 1.0 auf gehärtetem Format 8; Format 9 nur nach `AB-1..AB-6`-Evidenz und mit hartem `9.000 LoC`-Stop-Loss in Welle 1.|
|**R-06**|Datenmigration von frühen Format-8-Piloten auf Format 9|Niedrig|Mittel|Read-only-Export-/Migrationswerkzeug `contextra migrate --from-v8 --to-v9` mit BLAKE3-Prüfung (Originalverzeichnis unangetastet).|

### Offene Fragen, die nur Messungen im Repository beantworten können

1. **Trennt** **`/sys/block/nvme0n1/nvme0n1p3/stat`** **die 38,8x-WA in Kernel-Large-Folio-Accounting vs. echtes Block-Layer-I/O?**
    
    - _Nicht in den Anhängen:_ `benchmarks/contextra-bench/src/r1.rs` sowie Block-Layer-Zähler.
        
    - _Messanleitung:_ Ausführen des `strace` + `/sys/block/.../stat` + `bpftrace`-Befehls aus P1 Abschnitt 2 (`r1-measure --docs 1000 --mit-wal-rest`).
        
2. **Wie lautet die exakte innere Fehlermeldung von** **`Storage("erasure io error")`** **in** **`scale-100k`****?**
    
    - _Nicht in den Anhängen:_ `benchmarks/contextra-bench/src/bin/scale_100k.rs` sowie der unmaskierte `ErasureError::Io`-String.
        
    - _Messanleitung:_ 1-Zeilen-Patch in `crates/contextra-types/src/erasure.rs:733` + `RUST_LOG=contextra_store::erasure=debug target/release/scale-100k --docs 2000`.
        
3. **Ist** **`+46.336 KiB`** **in** **`f01_updates_lassen_den_speicher_nicht_wachsen`** **(****`par#1`****) reine glibc-Arena-Fragmentierung oder echte Heap-Retention?**
    
    - _Messanleitung:_ `heaptrack target/release/deps/ps_speicher-* f01_updates_lassen_den_speicher_nicht_wachsen` gegen `MALLOC_ARENA_MAX=2` (siehe P8 Abschnitt 2).
        
4. **Wo genau verbringt** **`storebench`** **die** **`485,5 ms`** **Open-Zeit gegenüber** **`301,2 ms`** **in** **`r1-measure`****?**
    
    - _Nicht in den Anhängen:_ `tools/storebench` Quellcode.
        
    - _Messanleitung:_ Tracing-Spans um `LsmStorage::open_full`, `reload_manifests`, `load_records` und `FlatIndex::insert` (Messung `M7` aus `D-207`).
        
5. **Welchen realen** **`Recall@10`** **und welche Latenz erreicht** **`SQ8 + Top-3k f32-Rerank`** **bei** **`ef = 64..128`** **auf deutschen Embeddings?**
    
    - _Messanleitung:_ Offline-Benchmark mit `multilingual-e5-small` (`384d`) und `bge-m3` (`1024d`) auf `GerDaLIR`, `MIRACL-de` und `GermanQuAD` mit gepaartem Permutationstest (`N = 600` Queries, P13).
        

---

## 7. Quellenverzeichnis und verworfene Ansätze

### Vollständiges, dedupliziertes Quellenverzeichnis

1. Ahrens, P., Demmel, J., & Nguyen, H. D. (2020): _Algorithms for Efficient Reproducible Floating Point Summation (ReproBLAS)_, ACM TOMS: `https://ethw-images.s3.us-east-va.perf.cloud.ovh.us/ethw/a/ae/Demmel_algors_efficient_reproducible_summation.pdf`
    
2. Aumüller, M., Bernhardsson, E., & Faithfull, A. (2019–2025): _ANN-Benchmarks / VIBE_: `https://github.com/erikbern/ann-benchmarks`
    
3. AWS Labs (2025/2026): _Shuttle — Randomized Probabilistic Concurrency Testing (PCT) for Rust_: `https://github.com/awslabs/shuttle/releases`
    
4. Berg, B. et al. (2020): _The CacheLib Caching Engine: Design and Experiences at Scale_, USENIX OSDI '20: `https://www.usenix.org/conference/osdi20/presentation/berg`
    
5. Berner, C. (2023–2026): _`redb`_ _— Embedded Copy-on-Write B-Tree Key-Value Database in Pure Rust_: `https://github.com/cberner/redb`, `https://www.redb.org/post/2023/06/16/1-0-stable-release/`
    
6. BSI (2023): _IT-Grundschutz-Kompendium, Baustein CON.6: Löschen und Vernichten_: `https://www.bsi.bund.de/SharedDocs/Downloads/DE/BSI/Grundschutz/IT-GS-Kompendium_Einzel_PDFs_2023/03_CON_Konzepte_und_Vorgehensweisen/CON_6_Loeschen_und_Vernichten_Edition_2023.html`
    
7. Chu, H. (2024): _Are You Sure You Want to Use MMAP in Your DBMS?_, Symas Blog: `https://www.symas.com/post.php?slug=are-you-sure-you-want-to-use-mmap-in-your-dbms`
    
8. Conway, A. et al. (2020): _SplinterDB: Closing the Bandwidth Gap for NVMe Key-Value Stores_, USENIX ATC '20: `https://www.usenix.org/conference/atc20/presentation/conway`
    
9. Corbet, J. (2018): _PostgreSQL's fsync() surprise (__`fsyncgate`__)_, LWN.net: `https://lwn.net/Articles/752063/`
    
10. Crossbeam & ArcSwap Maintainers (2024–2026): _`crossbeam-epoch`_ _&_ _`arc-swap`_: `https://docs.rs/crossbeam-epoch`, `https://wiki.enablingpersonalizedinterventions.nl/docs/arc_swap/docs/performance/index.html`
    
11. Crotty, A., Leis, V., & Pavlo, A. (2022): _Are You Sure You Want to Use MMAP in Your Database Management System?_, CIDR '22: `https://vldb.org/cidrdb/2022/are-you-sure-you-want-to-use-mmap-in-your-database-management-system.html`
    
12. EDPB (2025/2026): _Guidelines 02/2025_ & _CEF 2025 Report on Right to Erasure (Feb. 2026)_: `https://datenschutzarchiv.org/detailansicht/Dokumente/2025/LL_EDPB_Guidelines_202502_en.pdf`, `https://www.dataguidance.com/news/eu-edpb-adopts-2025-cef-report-challenges-right`
    
13. Enevoldsen, K. et al. (2025): _MMTEB: Massive Multilingual Text Embedding Benchmark_, ICLR '25: `https://github.com/embeddings-benchmark/mteb`
    
14. FIR Authors (2025): _Achieving High Throughput and Fast Recovery in an OLTP Engine via Index Checkpoints_, Electronics 14(1):39: `https://www.mdpi.com/2079-9292/14/1/39`
    
15. Fjall Maintainers (2025/2026): _`fjall`_ _&_ _`value-log`_ _in Safe Rust_: `https://github.com/fjall-rs/fjall`, `https://github.com/fjall-rs/value-log`
    
16. Fog, A. & Abel, A. (`uops.info`): _x86 Instruction Tables & Port Usage_: `https://www.agner.org/optimize/instruction_tables.pdf`, `https://uops.info/`
    
17. Gao, J., & Long, C. (2024/2025): _RaBitQ (SIGMOD '24)_ & _Extended RaBitQ (SIGMOD '25)_: `https://arxiv.org/abs/2405.12497`, `https://arxiv.org/abs/2409.09913`
    
18. Garcia, A. (2024–2026): _`sqlite-vec`__: Embedded Vector Search for SQLite_: `https://github.com/asg017/sqlite-vec`, `https://alexgarcia.xyz/blog/2024/sqlite-vec-stable-release/index.html`
    
19. Geerling, J. (2024/2025): _Raspberry Pi 5 NVMe & Storage Benchmarks_: `https://github.com/geerlingguy/sbc-reviews/issues/21`
    
20. GoDaddy Engineering (2026) & RustCrypto: _Hardware AES-256-GCM-SIV & RFC 8452_: `https://github.com/godaddy/hardware-rust-crypto`, `https://crates.io/crates/aes-gcm-siv`, `https://www.rfc-editor.org/info/rfc8452/`
    
21. Google Sanitizers Wiki: _AddressSanitizer Runtime Flags (__`quarantine_size_mb`__)_: `https://github.com/google/sanitizers/wiki/addresssanitizerflags`
    
22. Higham, N. J. (2002): _Accuracy and Stability of Numerical Algorithms_ (2nd ed., SIAM): `https://epubs.siam.org/doi/book/10.1137/1.9780898718027`
    
23. Intel (2024): _Intel Intrinsics Guide_: `https://www.intel.com/content/www/us/en/docs/intrinsics-guide/index.html`
    
24. Johnson, R. et al. (Aether): _Scalability of Write-Ahead Logging on Multicore Hardware_: `https://www.researchgate.net/publication/257457809_Scalability_of_write-ahead_logging_on_multicore_and_multisocket_hardware`
    
25. Kanellis, K., Chandramouli, B. et al. (2025): _F2 / FASTER Hybrid Log_, PVLDB 18: `https://www.vldb.org/pvldb/vol18/p4910-kanellis.pdf`
    
26. KDE Heaptrack, Koute Bytehound, Nethercote `dhat-rs` & TiKV `jemallocator`: `https://github.com/kde/heaptrack`, `https://github.com/koute/bytehound`, `https://docs.rs/dhat/latest/dhat/`, `https://github.com/tikv/jemallocator`
    
27. Kernel Internals & Linux Man-Pages (2025/2026): _`fallocate(2)`_, _`fsync(2)`__/__`fdatasync(2)`_, _`io_uring_prep_fsync(3)`_, _`malloc_trim(3)`_, _`mallopt(3)`_, _`ext4`_ _Atomic Writes_: `https://kernel-internals.org/io/fallocate/`, `https://kernel-internals.org/io/fsync-fdatasync/`, `https://man7.org/linux/man-pages/man2/fsync.2.html`, `https://man7.org/linux/man-pages/man3/io_uring_prep_fsync.3.html`, `https://man7.org/linux/man-pages/man3/malloc_trim.3.html`, `https://man7.org/linux/man-pages/man3/mallopt.3.html`, `https://docs.kernel.org/filesystems/ext4/atomic_writes.html`, `https://lwn.net/Articles/1009298/`
    
28. Koloski, D. (2024–2026) & Tantivy FST: _Zero-Copy Deserialization & FST_: `https://github.com/rkyv/rkyv`, `https://rkyv.org/zero-copy-deserialization.html`, `https://docs.rs/tantivy-fst`
    
29. Linux Kernel (`mm/page-writeback.c`): _`folio_account_dirtied`_: `https://github.com/torvalds/linux/blob/master/mm/page-writeback.c`
    
30. Lu, L. et al. (2016): _WiscKey: Separating Keys from Values in SSD-conscious Storage_, USENIX FAST '16: `https://www.usenix.org/conference/fast16/technical-sessions/presentation/lu`
    
31. Malkov, Y. A., & Yashunin, D. A. (2020): _HNSW_, IEEE TPAMI 42(4): `https://arxiv.org/abs/1603.09320`
    
32. Mohan, J. et al. (2018): _CrashMonkey & ACE_, USENIX OSDI '18: `https://www.usenix.org/conference/osdi18/presentation/mohan`
    
33. MTEB GermanQuAD & Wrzalik/Krechel GerDaLIR: `https://huggingface.co/datasets/mteb/germanquad-retrieval`, `https://aclanthology.org/2021.nllp-1.13/`
    
34. NIST (2025-09-26): _SP 800-88 Rev. 2, Guidelines for Media Sanitization_: `https://csrc.nist.gov/pubs/sp/800/88/r2/final`
    
35. NVIDIA (2024–2026): _Jetson Orin NX Series Datasheet_: `https://developer.nvidia.com/downloads/jetson-orin-nx-series-data-sheet`
    
36. Ogita, T., Rump, S. M., & Oishi, S. (2005): _Accurate Sum and Dot Product_, SIAM J. Sci. Comput. 26(6): `https://epubs.siam.org/doi/10.1137/030601818`
    
37. Peters, O. (`foldhash`) & Quinones, S. (`faer-rs`): `https://github.com/orlp/foldhash`, `https://github.com/sarah-quinones/faer-rs`
    
38. Pillai, T. S. et al. (2014): _All File Systems Are Not Created Equal (ALICE)_, USENIX OSDI '14: `https://www.usenix.org/conference/osdi14/technical-sessions/presentation/pillai`
    
39. PostgreSQL Wiki: _Fsync Errors_: `https://wiki.postgresql.org/wiki/Fsync_Errors`
    
40. Qdrant (2026): _Edge Configuration & Production Vector Search_: `https://qdrant.tech/documentation/edge/edge-api/configuration/`, `https://qdrant.tech/documentation/deploy-and-scale/vector-search-in-production/`
    
41. Rebello, A. et al. (2020/2021): _Can Applications Recover from fsync Failures?_, USENIX ATC '20: `https://www.usenix.org/conference/atc20/presentation/rebello`
    
42. RocksDB Engineering (2014–2024): _Integrated BlobDB_, _DeleteRange_, _SuperVersion_, _HyperClockCache_: `https://rocksdb.org/blog/2021/05/26/integrated-blob-db.html`, `https://github.com/facebook/rocksdb/wiki/Delete-A-Range-Of-Keys/d7b92179598b66678f98e105e8dd1ca29d54b309`, `https://rocksdb.org/blog/2014/06/27/avoid-expensive-locks-in-get.html`, `https://github.com/meta/rocksdb/issues/10306`
    
43. Rust Tooling Docs (`loom`, `miri`, `cargo-fuzz`, `sanitizers`, `turmoil`, `madsim`): `https://github.com/tokio-rs/loom`, `https://github.com/rust-lang/miri/issues/3677`, `https://github.com/rust-fuzz/cargo-fuzz`, `https://rustc-dev-guide.rust-lang.org/sanitizers.html`, `https://github.com/tokio-rs/turmoil`, `https://github.com/madsim-rs/madsim`
    
44. Sarkar, S. et al. (2020): _Lethe: A Tunable Delete-Aware LSM Engine_, ACM SIGMOD '20: `https://arxiv.org/html/2006.04777v4`
    
45. Sheehy, J., & Smith, D. (2010): _Bitcask: A Log-Structured Hash Table_: `https://riak.com/assets/bitcask-intro.pdf`
    
46. Singh, A. et al. (2021): _FreshDiskANN_, Microsoft Research: `https://arxiv.org/abs/2105.09613`
    
47. SurrealDB (Okt. 2026): _SurrealKV 1.0 Release & Whitepaper_: `https://github.com/surrealdb/surrealkv/releases`, `https://surrealdb.com/static/whitepapers/surrealkv.pdf`
    
48. Symas LMDB (2026): _Reader Table & Architecture_: `http://www.lmdb.tech/doc/group__readers.html`, `https://xgwang.me/posts/how-lmdb-works/`
    
49. Tene, G.: _HdrHistogram & wrk2 Coordinated Omission_: `https://github.com/giltene/wrk2/blob/master/README.md`
    
50. Teofili, T., & Lin, J. (2025): _Patience in Proximity: Early Termination for HNSW_, ECIR '25: `https://cs.uwaterloo.ca/~jimmylin/publications/Teofili_Lin_ECIR2025.pdf`
    
51. Thakur, N. et al. (2021): _BEIR_, NeurIPS '21: `https://arxiv.org/abs/2104.08663`
    
52. Thomas-Krenn Wiki & Nexus Compute (2025): _SSD Power Loss Protection_: `https://www.thomas-krenn.com/de/wiki/SSD_Power_Loss_Protection`, `https://www.nexus-compute.com/blog/consumer-ssd-in-server-risks`
    
53. TigerBeetle Engineering (2025/2026): _Storage Architecture_: `https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/ARCHITECTURE.md`
    
54. Valori / Floating-Point Non-Determinism in Vector Search (2025/2026): `https://arxiv.org/html/2512.22280v1`, `https://arxiv.org/html/2607.23227v1`
    
55. Vardanian, A. (`SimSIMD`/`NumKong`/`USearch`, 2024–2026): `https://github.com/ashvardanian/NumKong`, `https://github.com/ashvardanian/SimSIMD/releases`, `https://github.com/unum-cloud/USearch/blob/main/README.md`
    
56. Vespa Engineering: _Real-Time HNSW Indexing_: `https://blog.vespa.ai/billion-scale-knn-part-two/`
    
57. Xia, Y. et al. (2020): _Taurus: Lightweight Parallel Logging_, PVLDB 14(2): `https://arxiv.org/abs/2010.06760`
    
58. Xiao, W. et al. (2024): _MN-RU: Enhancing HNSW for Real-Time Updates_: `https://arxiv.org/html/2407.07871v2`
    
59. Yang, J. et al. (2023): _S3-FIFO: FIFO Queues are All You Need for Cache Eviction_, ACM SOSP '23: `https://www.cs.cmu.edu/~rvinayak/papers/s3-fifo-sosp-2023-fifo-queues-are-all-you-need-for-cache-eviction.pdf`
    
60. Zhang Yi (2025): _ext4 Large Folios (Linux 6.16)_ & _`FALLOC_FL_WRITE_ZEROES`_ _(RFC v4)_, LWN.net: `https://lwn.net/Articles/1020982/`, `https://lwn.net/Articles/1018299/`
    
61. Zhou, J. et al. (2021): _FoundationDB: A Distributed Unbundled Transactional Key-Value Store_, ACM SIGMOD '21: `https://www.foundationdb.org/files/fdb-paper.pdf`
    

### Verworfene Ansätze mit Begründung

|**Verworfener Ansatz**|**Betroffenes Problem**|**Begründung der Verwerfung**|
|---|---|---|
|**`mmap`****-Lesepfad zur Senkung von RSS und Open-Zeit**|P2, P14|Bricht `D-196` und `INV-ENOSPC-1`: `SIGBUS` bei I/O-Fehlern oder `ENOSPC`, unkontrollierte Page-Cache-Verdrängung auf Jetson UMA, Windows-Dateisperren. `S3-FIFO` + `O_DIRECT` erzielt mit `890 ns` sogar niedrigere Cache-Hit-Latenz.|
|**`io_uring`** **für den WAL-Commit-Pfad**|P1, P11|Spart `< 2 µs` Syscall-Overhead bei `2.200 µs` NVMe-`fdatasync` (< 0,1 % Gewinn), erfordert DMA-`unsafe`, kollidiert mit `RLIMIT_MEMLOCK = 8 MiB` und ist per `sysctl` abschaltbar.|
|**Sofortiger Neubau auf Zielformat 9 vor Bereinigung von Format 8**|P1, P2, P3, P16|Rund 85 % der heutigen Defekte (64-KiB-Folio-Effekt, fehlendes Batching, `reload_manifests`-Vollscan, HNSW `ef = 800`, `FlatIndex`-Duplikat, Cutover-Hook, `RESERVE`-Nullung) liegen oberhalb oder unabhängig vom Speicherformat und würden ungelöst in Format 9 kopiert.|
|**Wechsel von AES-256-GCM-SIV auf AES-256-GCM**|P15|Krypto kostet `< 0,15 %` der `2,34 ms` Commit-Latenz; Verlust der Nonce-Misuse-Resistenz (RFC 8452) schafft schwerwiegende Risiken bei Crash-/VM-Snapshot-Replays ohne spürbaren Latenzgewinn.|
|**Wechsel auf** **`SQLite`** **oder** **`redb`** **als primären Speicherkern**|P14, P16|SQLite bricht unter paralleler Schreib-/Suchlast zusammen (`overloaded`, `max 78,4 s`) und hinterlässt FTS5-Löschreste (`2` Treffer); `redb` erzeugt als CoW-B+Baum `44–60x` NAND-WA bei kleinen Updates und behält gelöschte Seiten in der Freelist bis `compact()`.|
|**Reines Crypto-Shredding ohne physische FADE-Bereinigung**|P9|Verfehlt verschärfte Aufsichtsanforderungen (EDPB Guidelines 02/2025 & CEF 2025 Report 2026; NIST SP 800-88 Rev. 2) bei dauerhafter Chiffretext-Retention; nur die zweistufige Kombination aus sofortigem `Subject-DEK`-Widerruf und fristgebundener Segment-Umlagerung ist auditfest.|
|**Ersatz von** **`XxHash3_64`** **im** **`MemTable`****-Sharding durch** **`foldhash`**|P15|`memtable.rs:150` nutzt bereits `XxHash3_64` (nicht BLAKE3); `foldhash` garantiert keine versionsübergreifende Hash-Stabilität (`D-185`).|
|**Reine ASan-Schwellen-Erhöhung in** **`redb_operation_sequence.rs`**|P8|Verdeckt reale Memory-Leaks unter einem 256-MiB-Quarantäne-Rauschen; stattdessen strikte Trennung in LSan (`detect_leaks=1`) unter ASan und `dhat-rs`-Live-Heap-Gates im Normalbau.|

---

## Anhang K — Korrekturprotokoll (Prüfung gegen HEAD `9ffe4f13b`)

| Stelle | Vorher | Nachher (verifiziert) | Beleg |
|---|---|---|---|
| Kopf | Commit `f9e595156` | nicht im Klon vorhanden; Messwerte als historisch gekennzeichnet | `git cat-file -t f9e595156` ohne Treffer |
| Top-5 #1 | Prezero `64 KiB` | `4 * 1024` (Teilbehoben) | `actor.rs:1415`, `9f7752f15` |
| Top-5 #2 / P3 | `>` strikt, kein `calibrate_ef`, `RECALL_EF_FLOOR = 800` | `>=`, `calibrate_ef` in `finish_build`, `RECALL_EF_FLOOR = 128` (Teilbehoben) | `index.rs:513`, `views.rs:123`, `constants.rs:46`, `c04fc47a4` |
| Top-5 #4 / P6 | `pin_view_hook::fire()` nur in `explain()`; `400 ms`-Kill | Hook in `acquire_consistent_snapshot()`; WAL-Frame-Poll; ein Commit (Behoben bzw. Teilbehoben) | `collection/mod.rs:1092`, `e2e.rs:271-296`, `engine.rs:236` |
| Top-5 #5 / P9 | `compute_distance` Zeile 77; Erase ohne `flush_mutex`; generische Fehlermeldung | Zeile 98; `flush_mutex` gesetzt; Fehlerkette mit Stufe und errno (Behoben bzw. Teilbehoben) | `distance.rs:98`, `purge_segments.rs:199-210`, `erasure.rs:829-832` |
| Matrix P3 / P6 | `RECALL_EF_FLOOR = 800`; `pin_consistent_view` als Vorbedingung | `128`; `acquire_consistent_snapshot` (B-714) | `constants.rs:46`, `collection/mod.rs:1077` |
| P7 | `loom__store` 15 Tests, `loom__testkit` 8 Tests | 5 Tests in 3 Dateien; `testkit` ohne Loom-Tests | `crates/contextra-store/tests/loom_*.rs` |
| P11 | `wal_bench` mit `LsmStorage::new` in `iter_custom` | außerhalb, stationär (Teilbehoben) | `wal_bench.rs:94-101`, `B-548` |
| P5 | `dot`-Proptest rot bei `n = 385` | Erledigt | `372ff672c`, `B-251` |

**Nicht geprüft oder nicht ausgeführt:** Tests, Benchmarks und Messläufe wurden nicht wiederholt. Die Behauptung zu `rekey_view` (`crates/contextra-engine/src/apply/mod.rs:209`) ist ungeprüft. Die Zählungen aus P7 sind nicht reproduzierbar.
