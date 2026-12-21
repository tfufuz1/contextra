# Contextra: Wurzelkorrektur von 20 Schwachstellen eines Physical-AI-Speicherkerns

> **Korrekturstand (Prüfung am 2026-12-20 gegen `tfufuz1/contextra`, HEAD `9ffe4f13b`):** Behauptungen, die im aktuellen Code, in der Git-Historie oder im repo-eigenen Statusregister `docs/entscheidungen/D-208-…` widerlegt sind, wurden ersetzt. Befunde, die weiter bestehen, bleiben stehen und sind mit Status und Beleg (Datei:Zeile bzw. Commit) versehen. Die Statuslabels lauten **Behoben**, **Teilbehoben**, **Offen**. Nicht erneut ausgeführt wurden Tests, Benchmarks und Hardwaremessungen (R0/R1/R2); Messzahlen gelten als historische Messwerte des Messstands `f9e595156`.

## 1. Executive Summary

Die quellenbasierte Code-Auditierung von Contextra (Audit-HEAD `96cf9c860`, im Klon nicht auffindbar; Prüfung hier gegen HEAD `9ffe4f13b`, Messlauf `bench-20261217T164344Z-f9e595156` auf Format 8) und der Abgleich mit dem Stand der Systemforschung korrigieren das ursprüngliche Fehlerbild grundlegend. Fünf prominente Fehlschläge — die gemeldete Write Amplification von `38,78×` (P01), die Einzel-Commit-Latenz von `7,34 ms` in `wal_bench` (P03), der ASan-RSS-Spike von `+83,2 MiB` (P07), der `dot`-Proptest bei `n = 385` (P11) sowie der `7–13×`-NaN-Validierungs-Overhead (P12) — sind ganz oder überwiegend **Mess-, Benchmark- oder Test-Orakel-Artefakte**. Gleichzeitig legt die direkte Code-Prüfung **echte strukturelle Defekte** offen, die das Dossier teils fehlverortet oder unterschätzt hat: ein nicht-atomares Cutover-Fenster in `build_scope`/`explain` (P09), komplett fehlende `aarch64`-NEON-`u8`-Kerne und eine Fehlinterpretation von `hnsw_bench` (P06), eine doppelte Vektorhaltung (`f32` + `SQ8` in `FlatIndex` plus Vollkopie im HNSW-Rebuild, P05/P07), ein nicht an `O_DIRECT` angebundener `SstableReader` (P13), ein O(N)-Segment-Rewrite mit abgeschnittenem Fehlerkontext beim DSGVO-Löschen (P08) sowie eine Rechenlücke in SPEC §5.7 (`36,6 MiB` erfassen bei `100k × 384 d` nur rohe SQ8-Codes ohne HNSW-Topologie und Parameter; real sind es `56,5 MiB`).

  

**Die 5 wirkungsvollsten Maßnahmen (höchster Hebel pro Personenwoche):**

  

1. **Korrektur der Mess- und Gate-Basis (P01, P03, P07, P11, P19, P20; ~3,5 PW):** Umstellung der WA-Messung von `/proc/self/io write_bytes` (verfälscht durch ext4-Large-Folios ab Linux 6.16) auf `/sys/block/*/stat`, cgroup-v2 `io.stat` und NVMe-SMART/eMMC-EXT_CSD; Beseitigung der 6 Hygienefehler, zählender `GlobalAlloc` statt ASan-RSS-Gates sowie `f64`/Higham-Orakel für P11.
    
2. **Atomarer Snapshot-Zeiger & Katalog-Commit (P09, P10; 1,5 PW):** Atomare Publikation von `(CommitSeq, GenerationId, Arc<CollectionView>)` mit gebundener Vorgänger-Generation ohne globale Lesesperre sowie Verschmelzung von `CreateCollection` + `BindFingerprint` zu einem atomaren WAL-Frame.
    
3. **Echte SQ8-SIMD-Kerne (AVX2/VNNI + NEON** **`sdot`****/****`vmull`****) und segmentiertes HNSW (P05, P06, P07; 7,0 PW):** Umsetzung der fehlenden ARM64-`u8`-Kerne (`B-250`), Entfernung der `f32`-Rohvektoren aus dem `FlatIndex`-RAM (~70 % weniger Vektor-RAM) und Ablösung des single-threaded HNSW-Voll-Rebuilds (Settle `105,9 s`) durch LSM-segmentiertes HNSW mit deterministischem Batch-Parallel-Build und ACORN-1.
    
4. **FADE-basiertes Löschen, Subject-DEK-CryptoShred & Fehlertransparenz (P08; 3,0 PW):** Bewahrung PII-freier `ErasureIoStage`-Ursachen, Synchronisation von `PendingDelete` gegen `segment_merge`, kleinere Segmente (`2–8 MiB`) und zweistufiges Löschen (O(1)-CryptoShred + gebündelter FADE-Rewrite).
    
5. **Geordneter Übergang auf Format 9 (P02, P04, P13, P15, P17; ~14 PW integriert in Welle 2):** Ablösung der `40.644 LoC` Doppelpersistenz (`SSTable V5` + `CSG2` + `MANIFEST` + `tokio`) durch einen synchronen Value-Log-Kern mit Ping-Pong-Superblock, flachen Binär-Index-Caches (`Open ≤ 50 ms` clean / `≤ 500 ms` nach 10k Frames) und echter DST-/Loom-/Miri-Prüfbarkeit.
    

**Härten-vs.-Neubau-Empfehlung (D-207):** **Welle-1-Stabilisierung & faire Zielhardware-Abnahme (7,0 PW), gefolgt vom kontrollierten Neubau auf Format 9 (~14 PW für den Store-Kern) statt dauerhaftem Härten von Format 8.** Formal lösen bereits mehrere verifizierte strukturelle Defekte (`B-511` Manifest-Fehldatei, `P08` O(N)-Segment-Erase/`scale-100k`-Abbruch, `tokio`-Kopplung im Store) das erste Abbruchkriterium aus D-207 §1.5 aus. Vor dem Umbau muss Welle 1 dennoch zuerst eine valide Zielhardware-Baseline (R0/R2/R1) erzeugen. Der **Hybrid-Ansatz** wurde im Repo-Register `D-208` verworfen (Stage-Gate `B-539`); er bleibt nur Ausweichoption, falls das Gate verfehlt wird, und war mit ~8–10 PW (ursprünglich bei knappem Budget < 10 PW) veranschlagt (Format-9 Value-Log + `redb` über `StorageBackend` als reiner, PII-freier Hash-Zeigerindex, ~8–10 PW).

  

**Korrigierte Diagnosen (Überblick):**

  

|**ID**|**Ursprüngliche Diagnose**|**Code-/Evidenz-Korrektur (verifiziert)**|**Klassifikation**|
|---|---|---|---|
|**P01**|`38,78×` WA durch Schreibmuster/Journal|Messstand: `prezero` schrieb in `64 KiB`-Schritten; ab Linux 6.16 erzeugte ext4 Large Folios, `write_bytes` buchte je Commit `64 KiB` (16× Artefakt). Seit `9f7752f15` (`B-544`) prezeroed der WAL-Pfad mit `4 KiB` (`actor.rs:1415`). Reale Geräte-WA des Messstands: **~2,96×** (WAL-Writes), inkl. Prezero & Format-8-Flush **~6,0–6,1×**. Offen: WA-Messung über `/sys/block` (`B-1060`/`EXP-1`), Batching (`B-751`).|Messartefakt (behoben) + Resthebel (offen)|
|**P03**|Single-Commit `7,34 ms` = `3,3×` Roh-`fdatasync`|`wal_bench` erstellt `LsmStorage::new` **in** `iter_custom`; Erst-Commit zahlt `prezero` + `sync_all` + `sync_dir`. Stationär liegen `engine_core_bench` bei `2,34 ms` (`1,06×`) und `lsm_commit_probe_bench` bei `2,43 ms` (`1,10×`).|Benchmark-Artefakt + Prezero-Spike|
|**P06**|`flat_sq8_k10` ≈ `flat_20k_384_scratch` (f32) wegen `asymmetric_dist`|Beide `hnsw_bench`-Fälle testen denselben SQ8-`FlatIndex` (~`5 GB/s` statt `19 GB/s` RAM-Limit). `euclidean_distance_sq_f32_u8` ist in `contextra-vector` und `contextra-simd` weiterhin nur skalar. Die ARM64-`u8`-NEON-Kerne sind dagegen vorhanden (`dot_product_u8_neon`, `kernels/neon.rs:240`, Dispatch `dispatch.rs:211/218`, `B-250`), aber nur statisch geprüft.|Benchmark-Missdeutung (offen) + SIMD-Lücke (offen); ARM64-Defekt behoben, Hardware-Test offen|
|**P07**|ASan-RSS-Spike `+83,2 MiB` = Leak; SPEC `36,6 MiB` SQ8+HNSW|ASan-Quarantäne (`256 MiB` Default) entwertet RSS-Gates. `36,6 MiB` decken bei `100k×384 d` nur rohe SQ8-Codes (real `56,5 MiB` mit HNSW `M=16`), und `FlatIndex` hält heute `f32 + SQ8` doppelt (`184,6 MiB`).|Messfehler + SPEC-Rechenfehler + Produktdefekt|
|**P09**|Test rot durch Cutover-Race|Der Rotlauf entstand, weil `pin_view_hook::fire()` im Messstand nur in `explain()` stand. Im HEAD liegt der Hook in `acquire_consistent_snapshot()` (`collection/mod.rs:1092`) und wird von `build_scope()`, `explain()` und einem weiteren Lesepfad genutzt (`B-714`, `bc555b32c`). Offen: Loom-Modell des Cutovers und der Konflikt bei ≥ 2 überlappenden Cutovern (`MAX_CUTOVER_RETRIES = 64`).|Test-Mismatch (behoben) + Produktdefekt (teilbehoben)|
|**P10**|Collection-Durability gebrochen (`e2e_3`)|Im Messstand tötete der Test blind nach `400 ms`. `e2e_3` pollt jetzt auf den ersten WAL-Frame (`4f5755268`, `tests/e2e/tests/e2e.rs:253-300`). Die Zwei-Commit-Lücke zwischen `CreateCollection` und `BindFingerprint` ist im Code geschlossen: Katalog und Bindung liegen in einem WAL-Frame (`engine.rs:236`, `B-55`). Offen: Nachweis per `e2e_kill_discriminator` (`EXP-5`).|Test-Race (behoben) + Atomaritätsdefekt (im Code behoben, Nachweis offen)|
|**P11**|Flakiger AVX2-`dot`-Kernel bei `n = 385`|AVX2 (`0,0338020`) ist 3,5× genauer als die naive Skalar-Referenz (`0,0335884`; exakt `0,0338880`, $\kappa \approx 2,63\times 10^5$). Orakel-Toleranz `1e-4` ignoriert Konditionszahl; Cross-ISA-Determinismus fehlt.|Test-Orakel-Fehler + SPEC-Widerspruch|
|**P12**|`7–13×` NaN-Validierungs-Overhead im Produkt|`compute_distance` wird produktiv nur in `acorn/naive_reference.rs` genutzt; Hotpaths nutzen `compute_distance_trusted`. Real bleiben skalare Grenzprüfung und ~40 % Einsparpotenzial durch L2-Normalisierung.|Benchmark-Artefakt + Optimierungschance|
|**P13**|`O_DIRECT` + S3-FIFO aktiv aber langsam|`sstable/reader.rs` öffnet seit `B-546` (`9a5bb4323`) per `O_DIRECT` (`reader.rs:253-290`); `mmap` nur auf ausdrücklichen Wunsch. `sys_bench` verglich warmen Page-Cache (`1,03 µs`) mit rohem NVMe-QD1 (`103 µs`). Offen: Kalt-/Warm-Matrix, `RWF_DONTCACHE`, QD4 und S3-FIFO-Vergleich (`EXP-3`, `B-1064`).|Messlücke (teilweise behoben) + Restmatrix (offen)|
|**P18**|`loom__store` komplett Attrappe|`loom_erasure` ist entfernt (Testkit: `fe6f36292`, `B-902`; Store-Variante `loom_erasure_gate.rs`: `ef3fb9071`). Verbleibend im Store: `loom_gate` (3 Tests, `GateModel` → produktiver Gate-Code), `loom_budget` (1) und `loom_sync_facade` (1). Offen: Loom für `LsmStorage`/`actor.rs` (`B-714`).|Attrappe behoben; Architekturlücke offen|

---

## 2. Tiefenanalyse und Wurzelkorrekturen (P01–P20)

### P01 – Write Amplification 38,8× (Messartefakt vs. echte Geräte-WA)

> **Status am HEAD `9ffe4f13b`: Teilbehoben.** 4-KiB-Prezero umgesetzt (`9f7752f15`, `B-544`; `WAL_ZERO_BUF_BYTES = 4 * 1024`, `actor.rs:1415`). Das 64-KiB-Artefakt ist damit im WAL-Pfad entfallen. Offen: WA-Messung über Blockgeräte-Zähler (`B-1060`, `EXP-1`) und `upsert_batch` (`B-751`).

#### 1. Diagnose-Prüfung

**Status: Korrigiert (Kernel-Accounting-Messartefakt experimentell und rechnerisch belegt; echte Geräte-WA bei Einzel-Commits ohne Batching liegt dennoch oberhalb des R1-Ziels von** **`≤ 3,5×`****).**

  

Im Messlauf `r1_measure` (`10.000` Chunks, `dim = 384`, `17,84 MiB` = `18,71 MB` Nutzlast, `10.002` Commits) meldet `benchmarks/contextra-bench/src/bin/r1_measure.rs:200-211` eine `write_amplification` von `38,78×` (clean: `725,6 MB` `write_bytes`) bzw. `37,22×` (WAL-Rest: `696,4 MB`), während `wchar` nur `3,83×` bzw. `2,26×` beträgt. In `scale_100k.rs:471-480` steigt die gemeldete WA bei kleineren Frames (`dim = 128`, ~~`572 B`~~ ~~Nutzlast) auf~~ ~~`110,36–116,96×`~~ ~~und im Smoke-Test~~ ~~`r1_measure_smoke`~~ ~~(~~`365 B` Nutzlast) auf `179,76×`.

  

Im Messstand lauteten die Code-Stellen `crates/contextra-store/src/lsm/actor.rs:1194-1207` (`prezero`), `1330-1331` (`WAL_PREZERO_CHUNK_BYTES = 1 MiB`, `WAL_ZERO_BUF_BYTES = 64 KiB`) und `1405-1413` (`write_wal_batch`). Im HEAD `9ffe4f13b` steht `WAL_ZERO_BUF_BYTES = 4 * 1024` (`actor.rs:1415`, `B-544`). Das Modell unten beschreibt deshalb den historischen Stand. Die Kontrollrechnung über die drei Messläufe bestätigt das Large-Folio-Modell mit `< 3 %` Abweichung: `65.536 B` pro Commit (inkl. Folio-Grenzkreuzung) ergeben `36,20×` bei `1.870,3 B` Nutzlast (gemessen WAL-Rest: `37,22×`), `116,10×` bei `572 B` (gemessen `scale-100k`: `116,0×`) und `181,37×` bei `365 B` (gemessen `r1_measure_smoke`: `179,76×`). Das Experiment `tools/wa_probe/wa_probe.py` (Addendum v2, Linux 6.18, ext4 auf virtio) weist direkt nach: `z64 + fdatasync` zeigt `67.633 B/Commit` (`32,2×`) in `/proc/self/io write_bytes`, aber nur `6.219 B/Commit` (`2,96×`) auf Blockgeräte-Ebene (`/sys/block/vda/stat`) — identisch zu `z4 + fdatasync` (`6.192 B` `write_bytes` / `6.219 B` Gerät).

  

Die frühere Dossier-Aussage, doppelte Persistenz spiele keine Rolle, gilt jedoch nur für den WAL-Rest-Fall. Addiert man zur realen WAL-Geräte-WA bei `grp = 1` — bestehend aus im Mittel `1,51 × 4 KiB = 6.195 B` je Commit plus `2.100 B` einmaligem Prezero-Anteil plus ~~`40 B`~~ ~~Journal-Overhead =~~ ~~`8.335 B / 1.870 B = 4,46×`~~ ~~— den Format-8-Flush (~~~~`SSTable V5 + CSG2`~~ ~~=~~ ~~`29,2 MB / 18,71 MB = 1,56×`~~ ~~Netto-Space-Amp plus ~`0,08×~~~~`Manifest-/Temp-Overhead ≈`~~~~1,64×~~~~`), landet Format 8 bei **`~~6,02–6,10×`** realer Host-zu-Gerät-WA und verfehlt damit selbst nach Bereinigung des Messartefakts das R1-Ziel (`≤ 3,5×`) deutlich.

  

#### 2. Wurzelursache

Auf Messebene ruft der Linux-Kernel in `mm/page-writeback.c::folio_account_dirtied()` beim Dirty-Setzen eines Folios `task_io_account_write(nr * PAGE_SIZE)` für die gesamte Folio-Größe auf. Weil `lsm/actor.rs::prezero` im Messstand in `64 KiB`-Schritten schrieb (HEAD: `4 KiB`, `B-544`), erzeugt ext4 ab Linux 6.16 Order-4-Folios (`64 KiB`, `nr = 16`); jeder einzelne 2,1-KiB-Commit samt `fdatasync` markiert das komplette 64-KiB-Folio erneut dirty und addiert `65.536 B` auf `/proc/self/io write_bytes`, obwohl nur die betroffenen `4 KiB`-Blöcke das Blockgerät erreichen. Auf physischer Ebene entsteht die verbleibende echte WA (~~`4,46×`~~ ~~im WAL + `~~1,56–1,64×`im Format-8-Flush bei`grp = 1`) durch einmaliges Prezeroing (+`1,12×`), wiederholtes Überschreiben halb gefüllter` 4 KiB`-Seiten bei ungepolsterten 2,1-KiB-Commits (im Mittel 1,51 Seiten je Commit), doppelte Persistenz in` SSTable V5`+`CSG2` sowie FTL-Garbage-Collection auf Flash-Medien.

  

#### 3. Stand der Technik

1. **Linux Kernel** **`mm/page-writeback.c`** **&** **`/proc/<pid>/io`** **Docs (Mainline 6.x–7.x)** — `https://github.com/torvalds/linux/blob/master/mm/page-writeback.c` & `https://docs.kernel.org/filesystems/proc.html` _(Primärquelle)_: Belegt, dass `write_bytes` zur _page-dirtying time_ mit `nr * PAGE_SIZE` gebucht wird, nicht beim Block-Submit (`submit_bio`). _Was daraus folgt:_ `/proc/self/io write_bytes` ist auf Kerneln ≥ 6.16 mit Large Folios als WA-Gate unbrauchbar.
    
2. **Zhang Yi,** **`[PATCH v2 0/8] ext4: enable large folio for regular files`** **(LWN.net / LKML, Mai 2025, Linux 6.16)** — `https://lwn.net/Articles/1020982/` & `https://lkml.iu.edu/2505.2/02226.html` _(Primärquelle)_: Aktiviert Large Folios für reguläre ext4-Dateien im gepufferten Schreibpfad (außer `data=journal`, `fscrypt`, `fsverity`). _Was daraus folgt:_ Gepufferte `64 KiB`-Schreibvorgänge in `prezero` erzeugen gezielt Order-4-Folios; Umstieg auf `O_DIRECT` oder `4 KiB`-Puffer verhindert Large-Folio-Accounting-Verzerrungen.
    
3. **Linux** **`fallocate(2)`** **& Kernel-Internals (****`FALLOC_FL_KEEP_SIZE`****, Unwritten Extents, 2025/2026)** — `https://man7.org/linux/man-pages/man2/fallocate.2.html` & `https://kernel-internals.org/io/fallocate/` _(Primär-/Sekundärquelle)_: `fallocate` legt `EXT_UNWRITTEN`-Extents ohne Nullen an, verlangt beim ersten Schreiben jedoch eine Extent-Konvertierung im Dateisystem-Journal. _Was daraus folgt:_ Bei kleinen Einzel-Commits (`grp = 1`) ist `fallocate` auf ext4 real teurer als Prezeroing (`8.322 B` vs. `6.219 B`, `1,52` vs. `1,01` IOs/Commit in `wa_probe.py`).
    
4. **Linux** **`pwritev2(2)`** **(****`RWF_DSYNC`** **≥ Linux 4.7,** **`RWF_ATOMIC`** **≥ Linux 6.11)** — `https://man.archlinux.org/man/pwritev2.2.en` & `https://kernel-internals.org/io/pread-pwrite/` _(Primär-/Sekundärquelle)_: Bündelt Schreiben und Daten-Sync in einem Syscall (auf FUA-fähiger NVMe/eMMC mit `O_DIRECT` als `REQ_FUA` ohne extra `fdatasync`-Syscall). _Was daraus folgt:_ Mit `O_DIRECT` + `RWF_DSYNC` auf `512e`-Geräten sinkt die kleinste Schreib-Einheit von `4 KiB` auf `512 B`.
    
5. **Linux Block-Statistiken, cgroup v2** **`io.stat`****,** **`nvme-cli`** **&** **`mmc-utils`** — `https://www.kernel.org/doc/Documentation/block/stat.txt`, `https://docs.kernel.org/admin-guide/cgroup-v2.html`, `https://stackharbor.com/en/knowledge-base/nvme-cli-drive-health-wear-monitoring/`, `https://docs.kernel.org/driver-api/mmc/mmc-tools.html` _(Primär-/Sekundärquellen)_: Zählen reale Block-Sektoren (`wbytes`, Feld 7 × 512 B) sowie geräteseitige Host-/NAND-Verschleißzähler (`Data Units Written`, `EXT_CSD_DEVICE_LIFE_TIME_EST`). _Was daraus folgt:_ Nur diese dreistufige Messkette liefert ehrliche WA-Werte.
    
6. **Ext4 Fast Commits (Linux 5.10, LWN 2021) & F2FS (****`flush_merge`****, Kernel-Doku / ArchWiki)** — `https://lwn.net/Articles/842385/`, `https://docs.kernel.org/filesystems/f2fs.html`, `https://wiki.archlinux.org/title/F2FS` _(Primär-/Sekundärquellen)_: Ext4 `fast_commit` senkt Journal-Overhead bei `fsync`; F2FS senkt Random-Write-WA, weist laut ArchWiki aber historisch eine schwache `fsck`-Crash-Bilanz nach Stromausfall auf (ohne eigene Power-Loss-Abnahme für Physical AI nicht freigeben). _Hinweis:_ Issue-Berichte wie `telcoin-network#1802` und `lavinmq#2176` sind Einzelbeobachtungen aus der Praxis, bestätigen aber dieselbe Divergenz zwischen Page-Dirty-Accounting und Block-Writes.
    

#### 4. Lösungsoptionen

|**Option**|**Mechanismus**|**Latenz p50 / p99**|**Geräte-WA (WAL / Gesamt F9)**|**RAM**|**Code-Komplexität**|**Risiko Invarianten**|**Eignung R0 / R2 / R1**|
|---|---|---|---|---|---|---|---|
|**O1: Buffered Prezero 4 KiB + Adaptives Group Commit**|`WAL_ZERO_BUF_BYTES = 4096`, adaptives Group Commit (`grp = 4..16`)|`2,3–6 ms` / `15–35 ms`|`grp=1`: `4,46× / 4,91×`; `grp=4`: `2,80× / 3,25×`; `grp=16`: `2,38× / 2,83×`|Neutral|Sehr niedrig|Null (`INV-LOG-1` unverändert)|R0: mittel, R2/R1: gut (bei Batching)|
|**O2:** **`O_DIRECT`** **+** **`pwritev2(RWF_DSYNC)`** **mit Sektor-/Block-Padding (****`512 B`** **oder** **`4 KiB`****)**|Ausgerichteter Userspace-Puffer, Alignment-Probe (`512 B` → `4096 B`), Hintergrund-Prezero per `O_DIRECT`, keine Page-Cache-Pollution|`1,5–4 ms` / `8–20 ms` (mit FUA teils niedriger)|`512 B` (`grp=1`): **`2,76× / 3,21×`**; `grp=4`: **`2,33× / 2,78×`**; `4 KiB` (`grp=8`): **`2,74× / 3,19×`**|`+64 KiB` aligned Buf|Mittel (Alignment + `EINVAL`-Fallback)|Gering; striktes `INV-LOG-1` (bestätigte Sektoren nie überschrieben!)|R0 (eMMC): **hoch** (falls 512 B), R2/R1: **sehr hoch**|
|**O3:** **`O_DIRECT`** **+** **`fallocate(0)`** **ohne Prezeroing**|Kein Prezeroing (`z = 1`), Unwritten-Extent-Konvertierung amortisiert über Group Commit (XFS / ext4 `fast_commit`)|`2,5–5 ms` / `15–30 ms`|`grp=1`: `4,44×` (ext4 Journal); `grp=8`: `~1,9× / 2,35×`|Neutral|Mittel|Mittel (Torn-Write auf ungenullten Extents erfordert strikte Kette+CRC)|R0: schlecht (eMMC Meta-Sync), R2/R1: gut auf XFS|
|**O4:** **`io_uring`** **+** **`O_DIRECT`** **+** **`RWF_DSYNC`**|Asynchrone Kernel-Submission-Queue|`1,5–3,5 ms`|Wie O2|`+Ring-RAM`|Hoch (`unsafe` + Fallback)|**Hoch in Containern/Regulated:** Docker/Android/RHEL blockieren `io_uring` per Default|**Ungeeignet als Pflichtpfad**|

#### 5. Empfehlung und Rust-Design

**Empfehlung: Option O2 (****`O_DIRECT`** **+** **`pwritev2(RWF_DSYNC)`** **mit dynamischer Sektor-Alignment-Erkennung** **`512 B`****/****`4096 B`** **und sauberem Fallback auf O1** **`4 KiB`****-Buffered) kombiniert mit korrekter Blockgeräte-/cgroup-WA-Messung.** `io_uring` wird als Pflichtpfad verworfen, weil Docker-Default-Seccomp (`io_uring_setup`/`enter`/`register`), Android und RHEL ≥ 9.3 es standardmäßig sperren und bei `fdatasync`-dominierten Millisekunden-Commits (~~`1–5 ms`~~~~) der `~~1 µs`-Syscall-Overhead irrelevant ist.

  

Jeder Commit-Batch wird auf ein ganzzahliges Vielfaches der effektiven Schreib-Einheit `A` (`512 B` auf `512e`-NVMe/eMMC mit `O_DIRECT`, sonst `4096 B`) mit Null-Padding abgeschlossen. Dadurch wird keine bestätigte Sektor-/Seiten-Einheit jemals erneut überschrieben (`INV-LOG-1` strikt erfüllt, kein Read-Modify-Write auf bereits bestätigten Daten). Auf `512e`-Geräten drückt dies die reale Gesamt-WA im Format 9 bereits bei `grp = 1` auf `3,21×` und bei `grp = 4` auf `2,78×`; auf `4Kn`-Geräten wird das Ziel `≤ 3,5×` über adaptives Group Commit (`grp ≥ 6`, P03) erreicht.

  

**Syscalls, Flags und Kernel-Mindestversionen:** `open(path, O_RDWR | O_CREAT | O_DIRECT)` (Linux ≥ 2.6, Fallback auf buffered bei `EINVAL` auf `tmpfs`); Sektor-Alignment-Ermittlung über `/sys/block/<dev>/queue/logical_block_size` bzw. Runtime-Probe `512 B` → `4096 B` bei `EINVAL`; `pwritev2(fd, iov, iovcnt, offset, RWF_DSYNC)` (**Linux ≥ 4.7**).

  

```rust
// crates/contextra-sys/src/direct_io.rs (Ring 0, Unsafe-Insel)
#[derive(Debug, Clone, Copy)]
pub struct DirectAlign {
    pub mem_align: usize,    // 512 oder 4096 Byte
    pub offset_align: usize, // 512 oder 4096 Byte
}

/// Ausgerichteter Puffer ohne `tokio`, über `BudgetLedger` reserviert.
pub struct AlignedWalBuf {
    ptr: std::ptr::NonNull<u8>,
    len: usize,
    align: usize,
}

/// Atomarer Daten-Sync-Schreibaufruf via `pwritev2(RWF_DSYNC)` (Linux >= 4.7).
pub fn pwrite_dsync_aligned(
    file: &std::fs::File,
    buf: &AlignedWalBuf,
    padded_len: usize,
    offset: u64,
) -> std::io::Result<usize>;
```

**Betroffene Dateien & Migration:** `crates/contextra-sys/src/{direct_io,durability}.rs`, `crates/contextra-store/src/lsm/actor.rs`, `benchmarks/contextra-bench/src/{r1.rs,bin/r1_measure.rs,bin/scale_100k.rs}`. Migrationsschritte: (1) Sofort in Welle 1 `WAL_ZERO_BUF_BYTES` im gepufferten Pfad auf `4096` senken und WA-Harnesses auf cgroup-v2 `io.stat wbytes` + `/sys/block/*/stat` umstellen (`/proc/self/io write_bytes` nur noch als diagnostisches `proc_dirty_bytes`); (2) `AlignedWalBuf` + `pwritev2(RWF_DSYNC)` in `contextra-sys` ergänzen; (3) `write_wal_batch` auf `O_DIRECT` + Sektor-Padding umstellen.

  

**Konfidenz:** **Hoch** für das Large-Folio-Artefakt; **Mittel–Hoch** für `512 B`-`O_DIRECT`-Einsparungen. _Was die Empfehlung ändern würde:_ Wenn Experiment E1 auf R0 (eMMC) oder R2 (Orin NVMe) zeigt, dass der Flash-Controller `512 B`-`O_DIRECT`-Writes intern über `4 KiB`-RMW ausführt oder `EINVAL` liefert, wird auf `4096 B`-Alignment + adaptives Group Commit (`grp ≥ 6`) umgeschaltet.

  

#### 6. Verifikationsplan

Ausführung von **Experiment E1** (`wa_probe_v2.py`, Abschnitt 5) auf R0 (eMMC), R2 (Orin NX NVMe) und R1 (x86_64 NVMe) mit paralleler Erfassung von `/proc/self/io`, cgroup-v2 `io.stat`, `/sys/block/*/stat` und `nvme smart-log` / `mmc extcsd`. Zielwerte: `device_wa ≤ 3,5×` (R1/R2), `≤ 4,0×` (R0), `≤ 6,0×` (Pflicht unbatched); alle 5 `p6_full_*`-Tests und `dm-log-writes`-Replay nach jeder `REQ_FUA`/`REQ_PREFLUSH`-Barriere grün.

  

#### 7. Aufwand, Risiko und Abhängigkeiten

- **Aufwand:** 1,5 PW (0,5 PW Mess-Harness + 4-KiB-Prezero in Welle 1; 1,0 PW `O_DIRECT` + `pwritev2(RWF_DSYNC)` in Welle 2).
    
- **Risiko:** Mittel (`O_DIRECT`-Alignment und FTL-Verhalten bei 512 B sind geräteabhängig).
    
- **Abhängigkeiten:** Entblockt P02 (AB-5), P03 (Prezero aus Hotpath) und P19 (valide WA-Gates).
    

---

### P02 – Doppelte Persistenz (SSTable V5 + CSG2 + WAL) und Entscheidung Härten vs. Neubau

> **Status: Offen.** Die Doppelpersistenz `SSTable V5` + `CSG2` + WAL besteht fort (`crates/contextra-store/src/sstable/builder.rs:15`). Die Hybrid-Abkürzung ist im Repo-Register `D-208` verworfen; die Entscheidung läuft über das Stage-Gate `B-539` (`B-527`–`B-537`).

#### 1. Diagnose-Prüfung

**Status: Bestätigt.**

  

Der Code belegt die doppelte Datenhaltung eindeutig: Beim Flush (`crates/contextra-store/src/lsm/ops/compaction.rs:313-384, 498-511`) werden dieselben Nutzdaten sowohl als `SSTable V5` (`crates/contextra-store/src/sstable/builder.rs:12-13, 598-613`) als auch als `CSG2`-Segmente (`crates/contextra-store/src/csg2.rs:405-727`: `vec-*.csg`, `txt-*.csg`, `vis-*.csg`) persistiert und gemeinsam in `ManifestEntry::FusedFlush` (`manifest/entry.rs:710-726`) eingetragen. Nach `r1_measure` (`10k × 384 d`, `18,71 MB` Nutzlast) liegen `29,2 MB` auf der Platte (`sst-*.sst` `5,88 MB`, `vec-*.csg` `19,37 MB`, `txt-*.csg` `3,14 MB`, `vis-*.csg` `0,20 MB`, `actor_state` `0,49 MB`, `time_index` `0,16 MB`, Space-Amp `1,56×`) plus `22 MB` aktives WAL. Die Wartungslast beträgt `40.644` Zeilen Rust im Store gegen `363` Zeilen im SQLite-Adapter. Ferner dokumentiert `crates/contextra-store/BACKLOG.md:50-52`, dass `B-511` (_Manifest nennt eine fehlende Datei bei 100k Dokumenten_) im alten Kern ungelöst fortbesteht.

  

#### 2. Wurzelursache

Format 8 entstand durch schrittweises Aufpfropfen eines domänenspezifischen Segment-Layers (`CSG2`) und eines separaten Erasure-Kernels (`purge_lsm`, `purge_segments`, `pending-delete.list`) auf einen generischen, `tokio`-gekoppelten Key-Value-LSM (`SSTable V5` + `MANIFEST` + `TxBuffer`). Weil zwei getrennte Dateigraphen über ein append-only Manifest und vier konkurrierende Hintergrund-Tasks (`flush`, `compaction`, `segment_merge`, `erasure`) über 10 Lock-Ränge (`lsm/lock_order.rs:17-28`) synchronisiert werden, entstehen redundante Flush-WA (+`1,56–1,64×`), komplexe Race-Fenster (`B-511`) und fehlende Loom-/Miri-Testbarkeit des eigentlichen Kerns.

  

#### 3. Stand der Technik

1. **WiscKey (Lu, Pillai, Arpaci-Dusseau & Arpaci-Dusseau, USENIX FAST '16 & ACM TOS '17)** — `https://files.usenix.org/s3fs-public/cdn/fast16-papers-lu.pdf` & `https://research.cs.wisc.edu/wind/Publications/joint/tos17-lu.pdf` _(Primärquelle)_: Trennt Schlüssel (im kleinen LSM) von Werten (im append-only Value Log `vLog`), senkt WA für 1-KB-Werte auf `1,14×` und beschleunigt Laden `2,5–111×` ggü. LevelDB. _Was daraus folgt:_ Value-Separation ist für Contextras ~2-KB-Text+Vektor-Records der entscheidende WA-Hebel.
    
2. **Bitcask (Sheehy & Smith, Basho, Apr 2010)** — `https://riak.com/assets/bitcask-intro.pdf` _(Primärquelle)_: Append-only Datendateien + kompaktes Keydir + Hint-Files für schnellen Start. _Was daraus folgt:_ O(1)-Point-Read und simples Segment-Merging; weil ein reines RAM-Keydir Micro-Budgets sprengt, braucht Format 9 on-disk Key-Runs.
    
3. **`redb`** **(Christopher Berner, pure Rust, v2/v3, 2023–2026)** — `https://github.com/cberner/redb` & `https://docs.rs/redb/latest/redb/` _(Primärquelle)_: CoW-B+Tree, ACID-MVCC, Zero-Copy-Reads, 1PC+C, `no_std`, austauschbares `StorageBackend`. _Was daraus folgt:_ Eignet sich im Hybrid-Modell als gebatchter Zeiger-Index (ohne PII!), aber wegen CoW-WA und fehlender sofortiger Freelist-Nullung nicht als alleiniger Value-Store.
    
4. **LMDB (Symas, CoW B+Tree mit Dual-Root-Seiten 0/1)** — `https://www.symas.com/post.php?slug=getting-down-and-dirty-with-lmdb` & `http://lmdb.tech/media/20130329-devox-MDB.pdf` _(Primärquelle)_: Belegt die Crash-Robustheit von alternierenden Root-Seiten 0/1 ohne Manifest-Log; scheidet wegen `mmap` (D-196) und C-Code direkt aus, liefert aber das Ping-Pong-Superblock-Muster für `store.sb`.
    
5. **Fjall 3.0 / 3.1 (****`fjall-rs`****, Jan/März 2026, MIT/Apache-2.0)** — `https://fjall-rs.github.io/` _(Primärquelle)_: Reine, synchrone Rust-LSM-Engine (`lsm-tree`, `byteview`, Compaction Filters seit 3.1). _Was daraus folgt:_ Belegt die Wartbarkeit eines synchronen Rust-Kerns ohne `tokio`; bietet jedoch keine integrierte Vektor-/BM25-/Subject-DEK-Fused-Architektur.
    
6. **TigerBeetle Storage Engine (Single-Thread, Static Allocation,** **`O_DIRECT`****, Superblock, 2024–2026)** — `https://docs.tigerbeetle.com/concepts/safety/` & `https://docs.tigerbeetle.com/single-page/` _(Primärquelle)_: Hash-verkettetes WAL, statische Speicherallokation, `O_DIRECT`, striktes Storage-Fault-Modell gegen `fsyncgate`. _Was daraus folgt:_ Vorbild für einen `tokio`-freien, deterministischen, VOPR-simulationsfähigen Speicherkern.
    
7. **FASTER / F2 (SIGMOD '18 / PVLDB '25) & SlateDB (v0.18, 2026)** — `https://www.microsoft.com/en-us/research/wp-content/uploads/2018/03/faster-sigmod18.pdf`, `https://www.vldb.org/pvldb/vol18/p4910-kanellis.pdf`, `https://slatedb.io/` _(Primärquellen)_: FASTER unterstützt keine geordneten Range-Scans; SlateDB zielt auf Cloud-Object-Storage und erzwingt `tokio` — beide verletzen Contextras Randbedingungen.
    
8. **SQLite WAL + FTS5 +** **`sqlite-vec`** **& Tantivy** — `https://www.sqlite.org/wal.html`, `https://sqlite.org/fts5.html`, `https://github.com/asg017/sqlite-vec`, `https://www.paradedb.com/learn/tantivy/introduction` _(Primär-/Sekundärquellen)_: SQLite zeigt `10,17 ms` Kaltstart und `9,4 MiB` RSS, hinterlässt im `storebench`-Löschnachweis aber `2` Byte-Residuen bei `3×` langsamerem durablem Schreiben (`121,1` vs. `352,5 Docs/s`); Tantivys unveränderliche Segmente dienen als Blaupause für abgeleitete Index-Caches.
    

#### 4. Lösungsoptionen

|**Option**|**Beschreibung**|**Latenz p50 / p99**|**Geräte-WA (10k, dim 384)**|**RAM (100k × 384)**|**Code-Umfang & Wartung**|**Risiko Invarianten**|**Eignung R0 / R2 / R1**|
|---|---|---|---|---|---|---|---|
|**O1: Format 8 dauerhaft härten**|`B-511` schließen, `O_DIRECT` nachrüsten, `CSG2` kleiner schneiden, `tokio` behalten|Gut (`~2,3 ms` Write)|`4,0–6,1×` (Doppelflush bleibt)|`~240 MiB` (nach SQ8-Fix)|**Sehr hoch:** `40,6k LoC` Altlast|**Hoch:** `B-511` systemisch, Loom/Miri blockiert|R0: schlecht, R2/R1: mittel|
|**O2: Neubau Format 9 (D-207 voll)**|Value-Log `.cseg`, eigener Key-Run-Zeigerindex, Ping-Pong-Superblock `store.sb`, sync (2 Threads), Index-Caches|**Optimal** (`~2,0 ms` Write, `<50 ms` Open)|**`2,4–3,2×`**|**`~192 MiB`** (Edge) / **`56 MiB`** (Micro 20k)|**Niedrig langfristig:** `~12,4k LoC` (`-70 %`)|**Niedrig** (1 Publikationspunkt, volle DST/Loom-Prüfung)|R0 / R2 / R1: **optimal**|
|**O3: Hybrid (Format-9 Value-Log +** **`redb`** **als Pointer-Index via** **`StorageBackend`****)**|Value-Log & Superblock wie D-207, Schlüssel→`RecordPtr`-Mapping gebatcht je Checkpoint in `redb` (nur Hashes, keine PII!)|Sehr gut (Range-Scan `~80 µs`)|**`2,6–3,4×`** (B-Tree nur je Checkpoint)|`~200 MiB`|**Minimal:** `~7,5k LoC` + `redb`|**Mittel:** Synchronisation von 2 Commit-Dateien; `redb`-Freelist nur für Hashes|R0: gut, R2/R1: **sehr gut**|
|**O4: SQLite + FTS5 +** **`sqlite-vec`** **/ Qdrant-Edge**|Vollständiger Ersatz des Eigenbaus|Schwächer bei Write (`121 Docs/s`)|`~4–8×`|Minimal (`~10–30 MiB`)|Minimal (`~1k LoC`)|**Verletzt harte Anforderungen:** Byte-Residuen (`2` Treffer), kein Subject-DEK-Shred, kein `INV-ROB-2`-P0-Ring|**Verworfen** als alleiniger Kern|

#### 5. Empfehlung und Rust-Design

**Empfehlung: Zweistufig — sofortige Welle-1-Stabilisierung auf Format 8 für faire Abnahme (AB-1..AB-6), gefolgt von Option O2 (Neubau Format 9 nach D-207) als Release-1.0+-Zielarchitektur (mit O3** **`redb`****-Hybrid als Rückfalloption bei < 10 PW Store-Budget).** Selbst nach Bereinigung des P01-Messartefakts greift D-207 §1.5 eindeutig: `B-511`, O(N)-Segment-Erase/`scale-100k`-Abbruch, `tokio`-Kopplung im Store und die `40,6k LoC` Doppelpersistenz erfüllen das Kriterium für den Neubau. Format 9 löst P01, P02, P04, P07, P08, P13, P15 und P18 über drei einfache Bausteine: (1) versiegelte Value-Log-Segmente (`log-<id>.cseg`, Text + `f32` in einem AEAD-Record mit `Subject-DEK`/`Store-DEK`), (2) kompakte Key-Runs (`48 B/Eintrag`, Inline-Werte ≤ `128 B` nur bei `subject_id == 0`, `INV-INLINE-1`) und (3) den atomaren Ping-Pong-Superblock `store.sb` (2 × `4 KiB`-Slots, BLAKE3-256 + keyed MAC) ohne `MANIFEST` und ohne `rename` zur Publikation.

  

```rust
// crates/contextra-store/src/kern9/mod.rs (Ring 1, #![forbid(unsafe_code)], kein tokio)
pub struct StoreCore<P: DeploymentProfileSpec> {
    superblock: SuperblockAnchor,         // 2 x 4 KiB Ping-Pong (store.sb)
    commit_tx: crossbeam_channel::Sender<CommitMsg>,
    view: arc_swap::ArcSwap<StoreView>,   // Lock-freier atomarer Lesestand (löst P09 mit)
    budget: Arc<BudgetLedger>,            // Erzwingt <= 0,88 * max_ram_mb
    cache: Arc<S3FifoBlockCache>,         // O_DIRECT / RWF_DONTCACHE gespeist
    _profile: PhantomData<P>,
}

/// Einziger Zeiger vom Schlüsselindex ins unveränderliche Wert-Log.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RecordPtr {
    pub segment_id: u64,
    pub offset: u32,      // Sektor-/Block-aligned Offset innerhalb <= 64 MiB Segment
    pub len: u32,
    pub subject_id: u64,  // 0 = keine PII (darf inline), >0 = Subject-DEK Pflicht
    pub commit_seq: u64,
}
```

**Betroffene Dateien & Migration:** Aufbau unter Feature `kern9` nach D-207 §6.1 (Welle 0 Codecs `~2,6k LoC` → Welle 1 Vertikalschnitt `~6,2k LoC` → Welle 2 FADE-Relocation & Erasure `~2,7k LoC` → Welle 3 Umschalten und Entfernen von `~41,4k LoC` Altcode inkl. `StorageEngine` und `tokio` in `contextra-store`).

  

**Konfidenz:** **Hoch**. _Was die Empfehlung ändern würde:_ Falls Welle-1-Fixes wider Erwarten `B-511` vollständig aufklären, AB-1..AB-6 auf R0/R2/R1 komplett grün bestehen _und_ das Gesamtbudget unter 8 PW liegt, wäre Option O3 (`redb`-Hybrid) vorzuziehen.

  

#### 6. Verifikationsplan

Format-9-Golden-Files, `cargo-fuzz`, Kani-Proofs für Superblock-Slot-Auswahl und Frame-Parser, Differentialtests (`10^6` Operationen gegen Format 8 und `redb` mit festem Seed, `B-532`) sowie `dm-log-writes`, LazyFS (≥ 300 Zyklen) und `1.000` harte Stromtrennungen auf R0/R2 (`B-40`).

  

#### 7. Aufwand, Risiko und Abhängigkeiten

- **Aufwand:** `12–14 PW` integriert für O2 (bündelt die Kern-Anteile von P01, P03, P04, P08, P13, P15); `8–10 PW` für O3 (`redb`-Hybrid).
    
- **Risiko:** Mittel (abgesichert über paralleles `kern9`-Feature, Differentialtests und P6/DST).
    
- **Abhängigkeiten:** Fundament für die gemeinsame Wurzelkorrektur von P01, P04, P07, P08, P13, P15 und P18.
    

---

### P03 – Commit-Latenz (7,34 ms vs. 2,21 ms Roh-`fdatasync` und Group-Commit-Kurve)

> **Status: Teilbehoben.** `wal_bench` legt den Store außerhalb von `iter_custom` an (`crates/contextra-store/benches/wal_bench.rs:94-101`, `B-548`); das Pre-Warming gegen den Erst-Commit-Stall ist mit `9f7752f15` umgesetzt. Die Stationärwerte (`2,34 ms`) sind historische Messwerte.

#### 1. Diagnose-Prüfung

**Status: Korrigiert (Hauptursache der** **`7,34 ms`** **ist ein Benchmark-Artefakt in** **`wal_bench`** **und** **`lsm_concurrency_bench`****; im Produkt bleibt ein echter p99-Latenz-Defekt durch Prezeroing im Commit-Hotpath).**

  

Das Dossier sah einen ungeklärten Widerspruch zwischen `wal_bench` (`7,34 ms` für 1 Writer, `10,1 ms` für 8, `11,3 ms` für 32) bzw. `lsm_concurrency_bench` (`7,87 ms` für 1 Writer) einerseits und `engine_core_bench` (`2,34 ms`) sowie der Roh-Baseline `prezeroed_write_at_sync_data` (`2,21 ms`) andererseits. Die Code-Prüfung klärt diesen Widerspruch vollständig auf:

  

1. In `crates/contextra-store/benches/wal_bench.rs:93-129` wird innerhalb jedes Criterion-`iter_custom`-Blocks ein **frisches** **`TempDir`** **samt** **`LsmStorage::new()`** erzeugt. Der erste Commit auf einer neuen WAL-Datei zahlt in `crates/contextra-store/src/lsm/actor.rs:1405-1436`: (a) `prezero()` über `1 MiB` (~~`1,5 ms`~~~~), (b)~~ ~~`sync_written(file, grew = true)`~~ ~~→~~ ~~`fsync()`~~ ~~(~~~~`5,02–5,71 ms`~~ ~~statt~~ ~~`2,21 ms`~~ ~~`fdatasync`~~~~) und (c)~~ ~~`need_header = true`~~ ~~→~~ ~~`sync_dir(parent)`~~ ~~(~~`5,0 ms`), insgesamt ~`12,2 ms`. Bei kurzen Laptop-Messblöcken (`1,5 s`,` sample_size(20)`) werden diese Erst-Allokationskosten nur über sehr wenige Iterationen amortisiert (illustrative Modellrechnung: bei` iters = 2`ergibt`(12,2 + 2,34) / 2 = 7,27 ms/Commit`).
    
2. Dasselbe Muster gilt für `crates/contextra-store/benches/lsm_concurrency_bench.rs:61-86`, das zudem den Legacy-`TxBuffer`-Pfad (`put` + `commit`) statt `submit_commit` nutzt.
    
3. Dagegen wärmt `benchmarks/contextra-bench/benches/engine_core_bench.rs:208-225` den Store _außerhalb_ der Messschleife auf (`2,34 ms`), und `lsm_commit_probe_bench` (Setup außerhalb, 1.000 Einzel-Commits) misst `2,43 s` gesamt = **`2,43 ms/Commit`** (`1,10×` Roh-`fdatasync`). Im stationären Zustand erfüllt Contextra das `≤ 1,2×`-Medianziel also bereits heute. _(Nebenbefund:_ _`sys_bench::write_all_durable_4k`_ _mit_ _`25,2 µs`__, CV_ _`37 %`__, ist physikalisch zu schnell für echtes_ _`fsync`_ _und deutet auf einen fehlenden/unwirksamen Sync-Pfad im Mikrobenchmark hin — im E2-Harness prüfen!)_
    

Als **echte Produktprobleme** bleiben: (1) synchrones `prezero()` + `sync_all()` alle `1 MiB` WAL-Wachstum im kritischen Pfad (`actor.rs:1405-1426`), was periodische p99-Spitzen erzeugt; (2) ein `tokio::task::spawn_blocking`-Hop je Batch (`actor.rs:1586`); (3) fehlendes adaptives Koaleszierungsfenster (`commit_siblings`) in `run_wal_writer_actor` (`actor.rs:1502-1522`) auf Non-PLP-Flash (Append p99 `30,88 ms`, Median `5,48 ms` auf Laptop-NVMe).

  

#### 2. Wurzelursache

Im Benchmark-Code vermengt `LsmStorage::new()` innerhalb von `iter_custom` die Erst-Segment-Anlage (`prezero` + `fsync` + `sync_dir`) mit stationären Commits; im Produktionscode löst synchrones 1-MiB-Nachwachsen im Commit-Pfad (`actor.rs:1405-1426`) regelmäßige `fsync`-Latenzstufen aus, während der `spawn_blocking`-Hop und fehlendes adaptives Batching auf Consumer-NVMe/eMMC ohne Power-Loss-Protection unnötige `NVMe FLUSH`-/`CACHE_FLUSH`-Zyklen erzwingen.

  

#### 3. Stand der Technik

1. **PostgreSQL WAL-Konfiguration (****`wal_sync_method`****,** **`commit_delay`****,** **`commit_siblings`****, aktuelle Doku)** — `https://www.postgresql.org/docs/current/runtime-config-wal.html` & `https://www.postgresql.org/docs/current/wal-configuration.html` _(Primärquelle)_: Vorallokiert ganze 16-MB-Segmente vorab, sodass `fdatasync` keine Inode-Größe synchronisiert, und aktiviert `commit_delay` erst ab `≥ commit_siblings` parallelen Transaktionen. _Was daraus folgt:_ Segment-Pre-Warming außerhalb des Hotpaths und adaptives Delay nur bei Concurrency ≥ 2 (niemals für P0).
    
2. **PostgreSQL** **`pg_test_fsync`** **Mailingliste (****`open_datasync`** **vs.** **`fdatasync`** **vs.** **`fsync`****, Juni 2020)** — `https://www.postgresql.org/message-id/CAFpL5Vx8KQ4sdH5Bp%3Dnq-uLwsr7N2rHiD%2BosMaMRzmRADqFVtA%40mail.gmail.com` _(Primär-Einzelmessung)_: `fdatasync`/`open_datasync` (`1,14 ms`) sind doppelt so schnell wie `fsync` (`2,31 ms`) auf vorallokierten Dateien. _Was daraus folgt:_ Jedes `grew = true` → `sync_all()` verdoppelt die Commit-Latenz.
    
3. **Mark Callaghan (****`smalldatum`****, Jan 2026) —** **_SSDs, power loss protection and fsync latency_** — `http://smalldatum.blogspot.com/2026/01/ssds-power-loss-protection-and-fsync.html` _(Sekundär / Einzel-Hardware-Benchmark)_: Consumer-NVMe ohne PLP (z. B. Samsung 990 Pro) zeigen hohe `fsync`-Latenz und Varianz ggü. PLP-Drives (~`1 ms`Crucial T500 / Enterprise NVMe). *Was daraus folgt:* Auf Non-PLP-Hardware liegt die physikalische Untergrenze bei`1–5 ms`(NVMe) bzw.`3–15 ms` (eMMC); hoher Durchsatz erfordert Group Commit.
    
4. **RocksDB Pipelined Write & Leaderless Write Path Analysis (Wiki & Issue #14627, 2025/2026)** — `https://github.com/meta/rocksdb/wiki/Pipelined-Write` & `https://github.com/facebook/rocksdb/issues/14627` _(Primärquelle)_: Belegt, dass I/O innerhalb der Queue-Sperre und Thread-Handoffs die p99-Latenz dominieren. _Was daraus folgt:_ Ein fester synchroner OS-Commit-Thread schlägt `tokio::spawn_blocking` pro Batch.
    
5. **Thomas-Krenn Wiki (PLP) & NVMe FLUSH-Mechanik (Madala, 2025/2026)** — `https://www.thomas-krenn.com/de/wiki/SSD_Power_Loss_Protection` & `https://medium.com/@sagarmadala/fsync-barriers-and-the-hardware-durability-contract-e7efae9ca2f4` _(Sekundärquellen)_: Erklärt die `NVMe FLUSH`-Kette und das VWC-Bit (`nvme id-ctrl`). _Was daraus folgt:_ `VWC`/FUA beim Start protokollieren und bei Non-PLP-Geräten konsequent auf Group Commit für P2/P3 setzen.
    
6. **Qdrant Edge** **`WalOptions::segment_queue_len`** **(2026)** — `https://qdrant.tech/documentation/edge/edge-api/configuration/` _(Primärquelle)_: Hält vorerzeugte WAL-Segmente in einer Queue bereit, damit Appends niemals auf Segment-Anlage warten.
    

#### 4. Lösungsoptionen

|**Option**|**Mechanismus**|**Einzel-Commit p50**|**p99 / p50 Ratio**|**Durchsatz (32 Writer)**|**Komplexität**|**Risiko Invarianten**|**Eignung R0 / R2 / R1**|
|---|---|---|---|---|---|---|---|
|**O1: Benchmark-Fix + Hintergrund-Segment-Pre-Warming**|Setup in `wal_bench` vor Messung; Wartungs-Thread hält stets ein voll genulltes + `sync_all` + `sync_dir`-persisted Nachfolge-Segment bereit (`grew` immer `false` im Hotpath!)|`1,05×` Roh-`fdatasync`|**`≤ 2,0`** (keine 1-MiB-Stufen)|`~3.000/s`|Niedrig|Null (`unstarted_segment` in `recovery.rs:424` räumt leere Vorab-Segmente auf)|R0 / R2 / R1: **sehr gut**|
|**O2: O1 + Dedizierter Sync-Commit-Thread + Lane-sensitives Adaptives Group Commit**|Entfernt `spawn_blocking`-Hop; P0 flusht sofort (`delay = 0`), P2/P3 koaleszieren adaptiv `min(500 µs, ewma/8)` nur ab `waiters ≥ 2`|P0: **`1,02×`** Roh-`fdatasync`; P2/P3: `+0,3 ms`|**`≤ 1,8`**|**`5.000–12.000/s`**|Mittel|Gering (P0 unverzögert, `INV-COMMIT-1` unberührt)|R0 (eMMC) / R2 / R1: **optimal**|
|**O3: Deferred Async Sync (****`DurabilityMode::Relaxed`****)**|Bestätigung vor `fdatasync`, periodischer Sync alle 10 ms|`< 50 µs`|`< 2`|`> 50.000/s`|Mittel|**Verletzt** **`INV-COMMIT-1`****/****`INV-DURABILITY-1`** im Standard-/Regulated-Profil|Nur für nicht-durable P3-Telemetrie zulässig|

#### 5. Empfehlung und Rust-Design

**Empfehlung: Option O2 (Benchmark-Bereinigung + Hintergrund-Segment-Pre-Warming + dedizierter OS-Commit-Thread + lane-sensitives Group Commit).** Der Wartungs-Thread erzeugt das Nachfolge-Segment `wal_next_<id>.cseg` vollständig vorab (`O_DIRECT`-Nullen + `fsync` + `sync_dir`), sodass der Commit-Thread beim Rollover nur den bereits offenen FD tauscht und ausschließlich `pwritev2(RWF_DSYNC)` (Linux ≥ 4.7) bzw. `fdatasync` ohne Metadaten-Wachstum ruft.

  

```rust
// crates/contextra-store/src/lsm/actor.rs (bzw. kern9/commit_thread.rs)
pub struct AdaptiveBatchPolicy {
    ewma_sync_us: u64,   // Exponentiell geglättete Sync-Dauer
    max_delay_us: u64,   // Micro/eMMC: 1500 us, Edge/Std: 300 us
    min_siblings: usize, // Analog PostgreSQL commit_siblings = 2
}

impl AdaptiveBatchPolicy {
    pub fn coalesce_deadline(&self, has_p0: bool, active_waiters: usize) -> Option<Duration> {
        if has_p0 || active_waiters < self.min_siblings {
            return None; // P0 oder Einzel-Writer: 0 us Wartezeit!
        }
        Some(Duration::from_micros((self.ewma_sync_us / 8).clamp(50, self.max_delay_us)))
    }
}
```

**Betroffene Dateien & Migration:** `crates/contextra-store/src/lsm/actor.rs` (`prefill_wal`, `write_wal_batch`, `run_wal_writer_actor`), `crates/contextra-store/benches/{wal_bench,lsm_concurrency_bench}.rs`. In Welle 1 Benchmarks korrigieren und Pre-Warming aktivieren; in Welle 2 den `spawn_blocking`-Aktor durch den synchronen Commit-Thread ablösen.

  

**Konfidenz:** **Hoch**. _Was die Empfehlung ändern würde:_ Sollte auf einer Ziel-eMMC `pwritev2(RWF_DSYNC)` (FUA) langsamer als `pwrite` + `fdatasync` sein (messbar in Experiment E2), schaltet der Commit-Thread per Runtime-Flag auf `pwrite` + `fdatasync` zurück.

  

#### 6. Verifikationsplan

**Experiment E2** (`commit_latency_isolator`, Abschnitt 5) auf R0/R2/R1: 5.000 stationäre Einzel-Commits über 2 Segment-Rotationen + 1/4/8/16/32 parallele Writer. Akzeptanz: `single_commit_p50 ≤ 1,15×` Roh-`fdatasync`; 0 Latenzstufen an 1-MiB-Grenzen; `p99/p50 ≤ 3,0`; P0-Latenz unabhängig von P2/P3-Batching.

  

#### 7. Aufwand, Risiko und Abhängigkeiten

- **Aufwand:** 1,0 PW (0,5 PW Welle 1 Benchmark-Fix + Pre-Warming; 0,5 PW Welle 2 Commit-Thread).
    
- **Risiko:** Niedrig.
    
- **Abhängigkeiten:** Koppelt an P01 (`RWF_DSYNC`), P02 (Format-9-Commit-Thread) und P17 (P0-Latenz).
    

---

### P04 – Kaltstart (WAL-Replay 2,76 s, Clean Open 301–490 ms, RSS 101 MiB)

> **Status: Offen.** Am Code des Kaltstarts wurde nichts geändert: `Engine::open` ruft weiterhin `reload_manifests` (`crates/contextra-engine/src/engine.rs:135`, `:401`) und darin `load_records` (`:416`) auf. Offen laut `D-208`: `B-43e`, `B-547`, `B-1063`.

#### 1. Diagnose-Prüfung

**Status: Bestätigt.**

  

Die Messwerte und der Code stimmen vollständig überein: In `r1_measure` (`10k × 384 d`) benötigt Clean Open `301,20 ms` (3 Segmente, 0 WAL-Frames) und Open mit `22 MiB` WAL-Rest (`10.002` Frames) **`2.758,12 ms`** (`~245 µs/Frame`, verfehlt R1-Ziel `≤ 1,5 s`). In `storebench` liegt Contextras Kaltstart bei `490,64 ms` (`open`: `485,54 ms`, RSS `101,1 MiB`) gegen SQLite `10,17 ms` (`open`: `0,88 ms`, RSS `9,4 MiB`). Der Code in `crates/contextra-engine/src/engine.rs:111-142` (`Engine::open`) und `crates/contextra-store/src/lsm/recovery.rs:191-663` (`open_full`) zeigt die exakten Engpässe: (1) Beim WAL-Replay wird jeder Frame streng sequenziell durch `EngineApplier::apply_batch` (inkl. `GermanMorphTokenizer`) getrieben, und es fehlt ein periodischer WAL-Checkpoint-Cap; (2) beim Clean Open lädt `load_frozen_views` (`csg2.rs`) alle Segmente vollständig in Heap-Strukturen (`BTreeMap`/`Vec`) **und** anschließend durchläuft `reload_manifests` → `load_records` (`engine.rs:441-498`) zusätzlich alle SSTable-Records neu, um `MetadataIndex`, `RelationIndex` und `tainted`-Bitmap im RAM aufzubauen.

  

#### 2. Wurzelursache

Die hohen Startzeiten entstehen durch zwei getrennte Mechanismen: eine unbegrenzte WAL-Länge kombiniert mit streng sequenziellem Frame-für-Frame-Textanalyse-Replay nach Crash (`2,76 s`) sowie die vollständige Heap-Deserialisierung aller `CSG2`-Segmente plus redundanten SSTable-Volldurchlauf (`load_records`) beim sauberen Öffnen (`301–490 ms`) mangels flacher, binärer, on-demand lesbarer Index-Caches.

  

#### 3. Stand der Technik

1. **RocksDB** **`max_total_wal_size`** **& WAL-Recovery-Modi (Wiki, aktuell)** — `https://github.com/meta/rocksdb/wiki/MemTable` & `https://github.com/meta/rocksdb/wiki/WAL-Recovery-Modes` _(Primärquelle)_: Erzwingt einen Flush der ältesten MemTable, sobald das WAL `max_total_wal_size` erreicht, und deckelt damit die maximale Recovery-Dauer hart. _Was daraus folgt:_ Profilabhängiger WAL-Checkpoint-Trigger (z. B. `1k/2k/4k` Frames bzw. `2/4/8 MiB`).
    
2. **SQLite WAL Auto-Checkpoint (1.000 Seiten Default, aktuelle Doku)** — `https://www.sqlite.org/wal.html` & `https://www.bartoszsypytkowski.com/db-backup-point-in-time-recovery/` _(Primär-/Sekundärquelle)_: Hält den WAL-Tail kurz und lädt beim Öffnen nur Metadaten statt des ganzen Datensatzes (`0,88 ms`). _Was daraus folgt:_ Clean Open `< 50 ms` verlangt Lazy-Loading für Postings und `f32`-Vektoren.
    
3. **Tantivy & BurntSushi** **`fst`** **(Finite State Transducers, Rust)** — `https://www.paradedb.com/learn/tantivy/introduction`, `https://github.com/burntsushi/fst`, `https://burntsushi.net/transducers/` _(Primär-/Sekundärquellen)_: Startet Indizes in `< 10 ms` über kompakte Byte-FST-Termwörterbücher und block-komprimierte Postings. _Was daraus folgt:_ Selbst ohne `mmap` (D-196) lässt sich ein `~0,8 MiB`-FST-Wörterbuch in `< 2 ms` per sequenziellem `read` laden; Postings folgen on-demand aus dem S3-FIFO-Cache.
    
4. **USearch** **`metadata()`** **&** **`restore_view()`** **(v2/v3 Rust)** — `https://docs.rs/usearch/latest/usearch/struct.Index.html` & `https://www.unum.cloud/docs/usearch/rust` _(Primärquelle)_: Trennt Header-Metadaten von flachen Byte-Slabs; das `mmap`-Backing widerspricht D-196, aber das flache, kopierarme Array-Layout ist direkt auf `pread` + Block-Cache übertragbar.
    
5. **Aerospike Fast Restart & Index Checkpoints (v8.2+, 2025/2026)** — `https://aerospike.com/docs/database/manage/database/fast-start/` & `https://aerospike.com/docs/database/manage/database/cold-start/` _(Primärquelle)_: Persistiert fertige binäre Primärindex-Snapshots gegen teure Kaltstart-Fullscans. _Was daraus folgt:_ `MetadataIndex`, `RelationIndex` und `VisTable` als fertige Binär-Snapshots im Index-Cache speichern → `load_records` entfällt beim Clean Open komplett.
    

#### 4. Lösungsoptionen

|**Option**|**Mechanismus**|**Clean Open (10k)**|**Crash Open (10k WAL)**|**RSS nach Open (10k)**|**Komplexität**|**Risiko Invarianten**|**Eignung R0 / R2 / R1**|
|---|---|---|---|---|---|---|---|
|**O1: WAL-Checkpoint-Cap + Pipelined Parallel Replay**|Auto-Flush alle `2k` Frames / `4 MiB`; sequenzielles Decode/Verify + parallele Rayon-Textanalyse (Batch 256) + deterministisches Seq-Apply|`~180 ms` (ohne `load_records`-Fix)|**`280–450 ms`** (10k Frames) / **`< 120 ms`** (Realbetrieb)|Unverändert (~`63 MiB`)|Niedrig|Null (CommitSeq-Reihenfolge streng gewahrt)|R0 / R2 / R1: gut (halbe Lösung)|
|**O2: O1 + Flache Binär-Index-Caches (FST + Lazy Block-Postings + SQ8-Blob + Metadata/Relation-Snapshot) ohne** **`mmap`**|Clean Open lädt nur kompakte Header, `VisTable`, `MetadataIndex`-Roaring-Bitmaps, SQ8-Byte-Blob (`3,8 MiB`) und FST (`< 1 MiB`) sequenziell via `pread`; Postings & `f32` liegen on-demand im S3-FIFO-Cache|**`15–40 ms`** (R1/R2) / **`60–150 ms`** (R0 eMMC)|**`250–450 ms`** (10k Frames) / **`< 80 ms`** (mit 2k-Cap)|**`18–28 MiB`** (≤ `1,5×` SQLite + `3,8 MiB` SQ8)|Mittel|Null (`INV-CACHE-1`: fehlender Cache wird deterministisch aus Log nachgebaut; `D-196` gewahrt)|R0 / R2 / R1: **optimal**|
|**O3:** **`mmap`****-Indexdateien (Tantivy/USearch-Stil)**|Direktes `mmap` aller Segmente|`< 5 ms`|`~350 ms`|`< 15 MiB` (Rest Page-Cache)|Niedrig|**Verboten nach D-196** (`SIGBUS`, Orin-UMA-Unkontrollierbarkeit)|**Verworfen**|

#### 5. Empfehlung und Rust-Design

**Empfehlung: Option O2 (WAL-Checkpoint-Cap + Pipelined Parallel Replay + flache Binär-Index-Caches ohne** **`mmap`****).** Da `mmap` durch D-196 aus guten Gründen (CIDR '22, P13) ausgeschlossen ist, erreicht O2 `< 40 ms` Clean Open rein über sequenzielles Laden von ~~`6 MiB`~~ ~~fertiger Binär-Blobs (~~~~`3,8 MiB`~~ ~~SQ8 +~~ ~~`0,8 MiB`~~ ~~FST +~~ ~~`0,6 MiB`~~ ~~Roaring-Metadata/Vis) ohne~~ ~~`BTreeMap`~~~~-Aufbau und ohne den redundanten~~ ~~`load_records`~~~~-SSTable-Scan (~~~~`engine.rs:441-498`~~~~, geschätzte Einsparung `~~150–220 ms`, per Timing-Breakdown zu verifizieren).

  

```rust
// crates/contextra-engine/src/apply/replay_pipeline.rs (Ring 3, #![forbid(unsafe_code)])
const REPLAY_BATCH_FRAMES: usize = 256;

/// Dekodiert WAL-Frames sequenziell (AEAD-Tag-Kette + CommitSeq-Prüfung),
/// analysiert Text + SQ8-Quantisierung parallel im ComputePool und wendet
/// Ergebnisse streng in CommitSeq-Ordnung deterministisch an.
pub fn replay_batches_pipelined(
    batches: &[DurableBatch],
    pool: &ComputePool,
    applier: &EngineApplier,
) -> Result<()> {
    for chunk in batches.chunks(REPLAY_BATCH_FRAMES) {
        let prepared: Vec<Result<PreparedBatch>> = pool.install(|| {
            chunk.par_iter().map(prepare_batch_pure).collect()
        });
        for item in prepared {
            applier.apply_prepared(item?)?;
        }
    }
    Ok(())
}
```

**Betroffene Dateien & Migration:** `crates/contextra-store/src/lsm/{recovery,actor}.rs`, `crates/contextra-engine/src/{engine.rs,apply/mod.rs}`, `crates/contextra-text/src/memory_index.rs` (FST-Export via `fst` Crate). In Welle 1 Pipelined Replay + WAL-Checkpoint-Cap (`max_wal_frames`: Micro `1.000`, Edge `2.000`, Standard `4.000`); in Welle 2 flache `IndexCache`-Dateien (`idx-*.cseg`) in Format 9.

  

**Konfidenz:** **Hoch**. _Was die Empfehlung ändern würde:_ Falls ein Profiling von `Engine::open` zeigt, dass Krypto-Entschlüsselung oder `InstallKey`/Argon2 statt `load_records` + Tokenisierung dominiert, müsste zusätzlich ein paralleler Block-Decrypt-Schritt vorgeschaltet werden.

  

#### 6. Verifikationsplan

`r1_measure` Clean Open (`10k × 384 d`) **mit geleertem Page-Cache** (`fadvise(DONTNEED)` / `drop_caches`): `oeffnen_ms ≤ 50 ms` (R1/R2), `≤ 150 ms` (R0); `r1_measure --start-mit-wal-rest` (`10.002` Frames): `≤ 500 ms` (R1/R2), `≤ 1.500 ms` (R0); `storebench` RSS nach Open `≤ 28 MiB`; Determinismustest: serieller vs. pipelined Replay liefert bytegleichen Indexzustand.

  

#### 7. Aufwand, Risiko und Abhängigkeiten

- **Aufwand:** 3,0 PW (1,0 PW Pipelined Replay + WAL-Cap; 2,0 PW flacher Index-Cache für Metadata/FST/SQ8-Blob + Lazy Postings).
    
- **Risiko:** Niedrig–Mittel (`INV-CACHE-1` schützt fail-safe durch Log-Rebuild).
    
- **Abhängigkeiten:** Verknüpft mit P02 (`IndexCache`-Port), P06 (SQ8-Array) und P07 (kein `f32` im RAM).
    

---

### P05 – HNSW als Voll-Rebuild (Settle 60–106 s, Latenzklippe 20k → 30k)

> **Status: Teilbehoben.** Die Latenzklippe ist behoben: die Schwelle nutzt `>=` (`crates/contextra-vector/src/index.rs:513`), `finish_build` ruft `calibrate_ef(64, …)` auf (`crates/contextra-engine/src/apply/views.rs:123`), und `RECALL_EF_FLOOR` ist `128` (`crates/contextra-types/src/constants.rs:46`; `c04fc47a4`, `B-358`). Offen: Parallelisierung des Aufbaus und Ablösung des Voll-Rebuilds (`B-359`).

#### 1. Diagnose-Prüfung

**Status: Bestätigt (mit vier konkreten Code-Bremsen in** **`core_insert.rs`** **und** **`index.rs`** **präzisiert).**

  

In `scale-100k` (`dim = 128`) steigt `search_p50` bis `20k` linear (`188 µs` bei 1k → `935 µs` bei 10k → `1,70 ms` bei 20k); ab `20k` löst der HNSW-Build **`60,23 s`** (`20k`) bzw. **`105,86 s`** (`30k`) `settle_secs` aus, `search_p50` springt klippengleich auf **`6,15 ms`** (`p99 = 6,88 ms`) und RSS wächst auf `131,4 MiB`. Der Code in `crates/contextra-engine/src/apply/views.rs:17-20, 116-154` (`HNSW_MIN_VECTORS = 20_000`, `HNSW_MIN_TAIL = 8_192`, `due()`, `maybe_spawn_hnsw_build`) und `crates/contextra-vector/src/index.rs:90-118` (`BuildJob::run`) bestätigt: Jeder fällige Build konstruiert ab Slot 0 einen komplett leeren `HnswIndex` und fügt alle `0..upto` Vektoren in einer **single-threaded** **`for`****-Schleife** via `hnsw.insert_sync(slot, vector)` ein.

  

Die Inspektion von `crates/contextra-vector/src/hnsw/core_insert.rs:237-347, 473-510` und `hnsw/types.rs:65-96` erklärt die extremen `~3,5 ms/Insert` (bei nur `dim = 128`): (1) Bei jedem Backlink-Update (`core_insert.rs:285-337`) werden Nachbarlisten allokierend kopiert und paarweise Distanzen neu ausgewertet; (2) jeder einzelne Insert holt mehrfach `RwLock`-Guards (`nodes`, `mmap_index`, `doc_to_node` sowie fünf interne `HnswArena`-Locks); (3) der Build rechnet mit `f32`-Distanzen statt SQ8-Integer-Dot; (4) `BuildJob::run` nutzt nur einen Thread.

  

#### 2. Wurzelursache

Die Kombination aus globalem Wegwerf-Rebuild ab Slot 0 (`views.rs:116-122`, `index.rs:90-118`), wiederholtem feingranularem `RwLock`-Locking und allokierender Backlink-Neuberechnung in `core_insert.rs` auf nur einem Thread sowie `f32`-Graph-Routing macht den Aufbau ~`100×`langsamer als den Stand der Technik, sodass sich ab`20k`Vektoren ein`105,9 s`-Rückstau und eine` 6,15 ms`-Latenzklippe aufbauen.

  

#### 3. Stand der Technik

1. **HNSW (Malkov & Yashunin, IEEE TPAMI 2018 / arXiv:1603.09320) & HNSW-Bibliotheksvergleich (TechRxiv Preprint 2025)** — `https://arxiv.org/pdf/1603.09320` & `https://www.techrxiv.org/doi/pdf/10.36227/techrxiv.175321947.71782908` _(Primärquelle / Einzelbenchmark-Preprint)_: Für `10.000 × 500 d` (`M=16, ef_construction=150`) berichten die Autoren `0,30 s` (NMSLIB) und `0,37 s` (FAISS-HNSW, ~~`30–37 µs/Insert`~~~~, `~~100×` schneller als Contextra). _Was daraus folgt:_ Das Problem liegt in Contextras Lock-/Allokations-Overhead, nicht im HNSW-Algorithmus.
    
2. **FreshDiskANN / FreshVamana (Singh et al., Microsoft Research & CMU, arXiv:2105.09613, Mai 2021)** — `https://arxiv.org/html/2105.09613v1` _(Primärquelle)_: Kombiniert kleines In-Memory-`TempIndex` + großes `LTI` + `DeleteList` über 3-Phasen-`StreamingMerge` (Delete → Insert mit gepufferter `Δ`-Backlink-Struktur → datenparalleles Patching) in ~10 % der Voll-Rebuild-Zeit (`1.800` Inserts/s + `1.800` Deletes/s). _Was daraus folgt:_ Gepufferte Backlinks und inkrementelles Merging statt Voll-Rebuild.
    
3. **Qdrant Segment-Optimizer & PiPNN (2025/2026)** — `https://qdrant.tech/documentation/ops-optimization/optimizer/` & `https://qdrant.tech/qdrant-vector-database/` _(Primär-Doku / Hersteller-Benchmark auf Ryzen 5 9600X)_: Zerlegt Collections in unveränderliche HNSW-Segmente + kleines Appendable-Flat-Segment; Qdrants Hersteller-Benchmark meldet für PiPNN 5× schnellere Builds (`1M sift-128` in `5,4 s` vs. `26,5 s`). _Was daraus folgt:_ LSM-artiges Segment-HNSW verhindert globale Rebuilds und vereinfacht P08-Löschungen.
    
4. **ACORN-1 vs. ACORN-γ (Patel et al., SIGMOD 2024, arXiv:2403.04871) & Qdrant v1.18.2 ACORN-Benchmark (Aug 2026)** — `https://petereliaskraft.net/res/acorn.pdf` & `https://qdrant.tech/articles/filtered-vector-search-acorn/` _(Primärquelle / Hersteller-Einzelmaschinen-Benchmark)_: ACORN-γ kostet `8,8×–33,1×` HNSW-Build-Zeit; **ACORN-1** (2-Hop-Expansion auf einem Standard-Graphen) verursacht **null Build-Overhead** und erreicht im Qdrant-Planner (mit Pre-Filter-Flat-Fallback bei niedriger Selektivität) `99,9–100 %` Recall@10 über Selektivitäten von `20 %` bis `0,012 %`. _Was daraus folgt:_ Standard-HNSW + ACORN-1 + SQ8-Flat-Fallback (`|allowed| ≤ 5.000`) schlägt ACORN-γ auf Edge klar.
    
5. **ParlayANN (Deterministic Parallel Graph-Based ANN, 2024)** — `https://www.researchgate.net/publication/378349101_ParlayANN_Scalable_and_Deterministic_Parallel_Graph-Based_Approximate_Nearest_Neighbor_Search_Algorithms` _(Primärquelle)_: Führt graph-basierte Konstruktion in deterministischen parallelen Batches aus, sodass Mehrkern-Parallelität und bit-reproduzierbare Graph-Topologie vereinbar bleiben. _Was daraus folgt:_ Erfüllt Produktversprechen 4 trotz Parallel-Build!
    
6. **Weaviate Dynamic Index & HFresh (SPFresh, 2026)** — `https://docs.weaviate.io/weaviate/starter-guides/managing-resources/indexing` _(Primär-Doku)_: Wechselt bei `10.000` Objekten von Flat auf HNSW und setzt bei sehr knappem RAM auf Cluster-Posting-Listen (`HFresh`). _Was daraus folgt:_ Bestätigt `5.000–10.000` als sinnvollen Crossover statt `20.000`.
    

#### 4. Lösungsoptionen

|**Option**|**Mechanismus**|**Settle (30k×384d, 4C)**|**Search p50 (100k, R@10 ≥ 0,95)**|**RAM (100k×384d)**|**Determinismus**|**Eignung R0 / R2 / R1**|
|---|---|---|---|---|---|---|
|**O1: Lock-armes In-Place-HNSW (****`hnswlib`****-Stil)**|Per-Node-Spinlocks, direkter Insert beim Commit|`< 0,1 s`|`0,6–1,1 ms`|`~56 MiB` (SQ8+Graph)|**Schwierig** (Race-abhängige Topologie bei parallelem Insert)|R0: mittel, R2/R1: gut|
|**O2: Segmentiertes HNSW + deterministischer Batch-Parallel-Build (ParlayANN-Muster, SQ8-Routing, ACORN-1)**|Unveränderliche HNSW-Segmente (Tiered `4k → 8k → 16k → 32k`, max. 4 Segmente) + kleines SQ8-Flat-Delta (`≤ 4.096`); Lock-freier Build auf owned Flat-Arrays im `ComputePool`|**`1,5–4,0 s`** (30k, 4C) / **`~0,4 s`** je 4k-Delta|**`0,5–1,2 ms`** (monoton, keine Klippe)|**`~56,5 MiB`** (Edge) / **`~7,6 MiB`** (Micro 20k Flat)|**100 % deterministisch** (feste Batch-Größe & sortiertes Backlink-Patching)|R0 / R2 / R1: **optimal**|
|**O3: IVF-RaBitQ / SPFresh (Cluster-Postings + Zentroid-HNSW)**|K-Means-Zentroide im RAM + 1-/4-Bit-Postings|`1,0–3,0 s`|`0,8–1,8 ms` (NVMe) / `15–35 ms` (eMMC Disk)|**`~15–25 MiB`** (auch bei 1M Vektoren)|Hoch (fester Seed)|R0: exzellent ab `> 100k`; R2/R1: sinnvoll ab `> 250k`|

#### 5. Empfehlung und Rust-Design

**Empfehlung: Option O2 (LSM-segmentiertes HNSW mit Lock-freiem, deterministischem Batch-Parallel-Build auf SQ8-Codes, ACORN-1-Suche und** **`EXACT_SQ8_SCAN_THRESHOLD = 5.000`****) für** **`20k–500k`** **Vektoren; ab** **`> 500k`** **bzw. engem R0-RAM optional Option O3 (IVF-RaBitQ).** Durch das Entfernen aller `RwLock`s im Build-Pfad (Aufbau auf owned `Vec<u32>`-Flat-Adjazenzlisten statt `HnswArena`), den Einsatz von SQ8-Integer-Distanzen im Graph-Bau, deterministische `ComputePool`-Batches (z. B. `B = 512`, parallele Suche gegen den bestehenden Präfix, danach deterministisch nach `(target, source)` sortiertes Backlink-Patching) und die Segment-Kappung (`MAX_HNSW_SEGMENT_VECTORS = 32_768`, `FLAT_TAIL_FLUSH_THRESHOLD = 4_096`) sinkt die Build-Zeit voraussichtlich um Faktor `20–40×` (von `106 s` auf `~2–4 s` für 30k auf 4C). Ist `allowed.cardinality() <= 5_000`, umgeht der Planer alle Graphen und führt direkt den SIMD-SQ8-Flat-Scan aus.

  

```rust
// crates/contextra-vector/src/segmented_hnsw.rs (Ring 0, #![forbid(unsafe_code)], kein tokio)
pub struct ImmutableHnswSegment {
    pub slot_range: Range<u32>,        // Disjunkt zwischen Segmenten
    pub sq8_codes: Vec<u8>,            // Kontiguierlich, 32-B-aligned je Slot
    pub sq8_params: Vec<Sq8Params>,    // 16 B/Vektor (oder 12 B bei L2-Norm)
    pub l0_neighbors: Vec<u32>,        // Festes Stride-Array: n * (M0 + 1) [len, n0, ...]
    pub upper_layers: Vec<LayerGraph>, // Kompakte CSR-Darstellung
    pub entry_point: u32,
}

pub struct VectorViewSnapshot {
    pub segments: Vec<Arc<ImmutableHnswSegment>>, // Max. 4 Segmente (LSM-Tiering)
    pub flat_tail: Arc<Sq8FlatTail>,              // <= 4.096 Slots, nur SQ8 im RAM
}
```

**Betroffene Dateien & Migration:** `crates/contextra-vector/src/index.rs`, `crates/contextra-vector/src/hnsw/{types,core_insert,core_rebuild,core_search}.rs`, `crates/contextra-engine/src/apply/views.rs`. Migration: (1) Lock-freien Segment-Builder neben `HnswIndex` einführen; (2) `VectorState` in `views.rs` auf `VectorViewSnapshot` umstellen; (3) `HNSW_MIN_VECTORS` auf `5_000` (SPEC `EXACT_SQ8_SCAN_THRESHOLD`) und `HNSW_MIN_TAIL` auf `4_096` senken.

  

**Konfidenz:** **Hoch**. _Was die Empfehlung ändern würde:_ Falls auf dem 1-Kern-Micro-Profil (`ComputePool = 1`) selbst 4k-Segment-Builds das Hintergrund-CPU-Budget sprengen, bleibt `Micro` bis `20k` rein auf SQ8-/4-Bit-Flat-Scan (wie in SPEC §5.7 vorgesehen).

  

#### 6. Verifikationsplan

`scale-100k` (`dim = 384`, **echte Embeddings** aus GermanQuAD/BGE-M3 statt Zufallsvektoren): `settle_secs(30k, 4C) ≤ 10 s` (Ziel `≤ 4 s`), `search_p50` monoton `≤ 1,5 ms` bis `100k` bei `Recall@10 ≥ 0,95`; Filter-Selektivitäts-Matrix (`100 %`, `20 %`, `10 %`, `1 %`, `0,1 %`) mit `Recall@10 ≥ 0,95`; Determinismustest: 1 vs. 4 Threads erzeugen bit-identische Segment-Bytes.

  

#### 7. Aufwand, Risiko und Abhängigkeiten

- **Aufwand:** 3,5 PW (2,0 PW Lock-freier Batch-Segment-Builder + CSR; 1,0 PW LSM-Tiering in `views.rs`; 0,5 PW ACORN-1 + Planer).
    
- **Risiko:** Mittel (Segment-Merge sauber gegen P08-Erase synchronisieren).
    
- **Abhängigkeiten:** Benötigt P06 (SQ8-SIMD) und P16 (echte Embedding-Fixtures).
    

---

### P06 – Linearer Flat-Scan und nicht beschleunigte SQ8-Kernel

> **Status: Teilbehoben.** ARM64-`u8`-NEON-Kerne sind vorhanden (`kernels/neon.rs:240`, `B-250`); der Hardware-Differenztest ist offen. Offen bleiben: `euclidean_distance_sq_f32_u8` ist skalar, der `hnsw_bench`-Vergleich (`B-360`), der 4×-Batch-Kern (`B-252`) und der Cross-ISA-Determinismus (`B-58a`).

#### 1. Diagnose-Prüfung

**Status: Korrigiert (drei direkte Widersprüche zwischen Dossier und Code aufgedeckt — der echte ARM64- und SIMD-Defekt ist gravierender als gemeldet).**

  

Das Dossier folgerte aus `hnsw_bench` (`flat_sq8_k10` `1,62 ms` ≈ `flat_20k_384_scratch` `1,61 ms`), dass SQ8 gegenüber `f32` keinen Vorteil bringe, und berechnete `30,7 MB / 1,61 ms ≈ 19 GB/s = RAM-limitiert`. Die direkte Code-Inspektion deckt drei Fehler dieser Analyse auf:

  

1. **Benchmark-Missdeutung (****`crates/contextra-vector/benches/hnsw_bench.rs`****,):** **Beide** Benchmarks (`flat_sq8_k10` und `flat_20k_384_scratch`) durchsuchen exakt denselben **`FlatIndex`** **mit SQ8-Grobscan** (`flat.rs:110-135, 268-378`)! Keiner ruft `Sq8Quantizer::asymmetric_dist` auf, und `flat_20k_384_scratch` scannt _keine_ `30,7 MB f32`, sondern lediglich **`8,0 MB`** **SQ8-Codes** (`20.000 × 400 B`). Die tatsächlich erreichte Durchsatzrate betrug also nur **`~5,0 GB/s`** — fast **4× langsamer** als die `19 GB/s` DRAM-Bandbreite!
    
2. **Warum erreicht** **`FlatIndex`** **SQ8 nur** **`~5 GB/s`****?** Pro einzelnem Vektor zahlt `flat.rs:111-135, 293-364`: einen indirekten Dispatch-Aufruf (`try_dot_product_u8`, `dispatch.rs:513-528`), ein nicht-VNNI AVX2-Kernel mit `unpacklo/hi + madd_epi16` (`avx2.rs:562-616`), ein skalares `sqrt()` pro Vektor für Cosine (`flat.rs:127`), Page-Sprünge über 128-Slot-Strukturen mit beiliegendem `raw: Vec<f32>` (`flat.rs:149-155`) und einzelne `BinaryHeap`-Checks statt geblocktem 4-Vektor-Batching.
    
3. **Zwei gravierende, im Dossier unerkannte SIMD-Lücken:** Erstens existiert `euclidean_distance_sq_f32_u8` in `contextra-simd` **ausschließlich skalar** (`crates/contextra-simd/src/kernels/scalar.rs:362-372`, kein AVX2/AVX-512/NEON). Zweitens existieren auf **ARM64 (`aarch64`, Zielplattformen R0 und R2)** die `u8`-NEON-Kerne `dot_product_u8_neon` und `dot_product_u8_neon_dotprod` (`crates/contextra-simd/src/kernels/neon.rs:240`, `:268`; Dispatch `dispatch.rs:211/218`, `B-250`). **Status:** Der frühere Befund „fehlt komplett“ ist widerlegt. Offen ist, dass die Differenztests auf aarch64-Hardware oder unter qemu nicht ausgeführt wurden (`B-250`, `EXP-4`), und dass `euclidean_distance_sq_f32_u8` weiterhin nur skalar (`scalar.rs:367`) vorliegt.
    

#### 2. Wurzelursache

Auf x86_64 verschenkt `FlatIndex` ~75 % der realen Speicherbandbreite durch Per-Vektor-Dispatch, fehlendes `vpmaddubsw`/VNNI-4-Way-Batching, redundante Cosine-`sqrt()`-Berechnungen und skalare `Sq8Quantizer::asymmetric_dist`-Schleifen (`quantize/mod.rs:548-593`), während auf ARM64 jegliche NEON-`u8`-Kerne (`sdot`/`udot`/`vmull_u8`) fehlen und SQ8 komplett skalar läuft.

  

#### 3. Stand der Technik

1. **Qdrant Scalar Quantization (INT8 & 4-Bit TurboQuant, 2023–2026)** — `https://qdrant.tech/articles/scalar-quantization/` & `https://qdrant.tech/documentation/manage-data/quantization/` _(Primär-Doku / Hersteller-Benchmark)_: Reduziert den Scan auf 1 Integer-Dot + vorgeberechnete affine Terme (`0,964` Recall@10 mit Rescoring = Baseline `0,962`, 4× weniger RAM); 4-Bit TurboQuant erreicht `0,965` bei 8× Kompression. _Was daraus folgt:_ L2-Normalisierung + `u8 × i8`-Integer-Dot eliminiert `sqrt()` vollständig.
    
2. **Intel AVX-512 VNNI / AVX-VNNI** **`vpdpbusd`** **& AVX2** **`vpmaddubsw`** **(Rust** **`core::arch::x86_64`****)** — `https://doc.rust-lang.org/core/arch/x86_64/index.html`, `https://arxiv.org/html/2605.06485v1`, `https://github.com/lxe/inference-optimization/blob/main/techniques/cpu-kernels/vnni-int8-dot-runtime-isa-dispatch.md` _(Primär-/Sekundärquellen)_: `vpdpbusd` rechnet 32 (AVX-VNNI) bzw. 64 (AVX-512 VNNI) `u8 × i8`-MACs pro Instruktion; auf Zen 1/2/3 ohne VNNI ist `vpmaddubsw` (`u8 × i8 → i16`) + `vpmaddwd` doppelt so dicht wie `unpacklo/hi + madd_epi16`. _Was daraus folgt:_ Query in `i8`, Datenbank-Codes in `u8` schaltet auf x86 alle schnellen Integer-Kerne frei.
    
3. **ARM NEON** **`UDOT`****/****`SDOT`** **(****`+dotprod`** **ab ARMv8.2-A) &** **`I8MM`** **(****`smmla`****) & ARMv8.0-Fallback (****`vmull_u8`****)** — `https://doc.rust-lang.org/core/arch/aarch64/index.html`, `https://discourse.llvm.org/t/rfc-aarch64-ternary-select-accumulate-to-sdot-lowering/91742`, `https://developer.arm.com/community/arm-community-blogs/b/ai-blog/posts/optimize-llama-cpp-with-arm-i8mm-instruction` _(Primärquellen)_: `vdotq_s32`/`vdotq_u32` liefert 16 MACs/Instruktion (`4,3×` Speedup im LLVM-RFC-Benchmark auf ARMv9.2); `vmull_u8` + `vpadalq_u16` deckt ARMv8.0-Cortex-A53 (R0) bit-exakt ab.
    
4. **RaBitQ (Gao & Long, SIGMOD 2024, arXiv:2405.12497) & Multi-Bit RaBitQ (arXiv:2409.09913)** — `https://arxiv.org/abs/2405.12497` & `https://arxiv.org/pdf/2409.09913` _(Primärquellen)_: Orthogonale Rotation + 1-Bit- (`32×`) oder 4-Bit-Quantisierung mit scharfer theoretischer Fehlerschranke ohne K-Means-Training. _Was daraus folgt:_ Physikalisch notwendig, um `10k × 384 d ≤ 150 µs` auch auf bandbreitenarmen CPUs (`19 GB/s` Laptop / `6 GB/s` R0) zu erreichen.
    
5. **PQ FastScan / Quicker ADC (André et al., VLDB '15 & TPAMI '21) & Faiss FastScan** — `http://www.vldb.org/pvldb/vol9/p288-andre.pdf` & `https://github.com/facebookresearch/faiss/wiki/Fast-accumulation-of-PQ-and-AQ-codes-(FastScan)` _(Primärquellen)_: Hält 4-Bit-LUTs in SIMD-Registern (`vpshufb`/`vqtbl1q_u8`) für geblockte 32-Vektor-Streifen (`4–6×` schneller als PQ Scan).
    

#### 4. Lösungsoptionen

|**Option**|**Mechanismus**|**10k×384d Scan (Roofline-Schätzung Laptop 19 / R1 40 / R2 102 / R0 6 GB/s)**|**Recall@10 (nach Top-64-Rescore)**|**RAM (100k×384d)**|**Komplexität**|**Eignung R0 / R2 / R1**|
|---|---|---|---|---|---|---|
|**O1: SQ8 Batch-Kernel (****`u8 × i8`****) +** **`vpmaddubsw`****/VNNI + NEON** **`sdot`****/****`vmull`** **+ L2-Norm**|1 Dispatch pro Page, 4 Vektoren simultan gegen Query-Register, kein `sqrt()`, `raw: Vec<f32>` aus `FlatIndex` entfernt|`~240 µs` (Laptop, BW-Limit `211 µs`) / **`~115 µs`** (R1) / **`~50 µs`** (R2) / `~720 µs` (R0)|**`≥ 0,995`**|`38,2 MiB`|Niedrig–Mittel|R1/R2: **erfüllt ≤ 150 µs**; Laptop/R0 bandbreitenlimitiert|
|**O2: O1 + 4-Bit-RotSQ / RaBitQ-4 (FastScan-Streifen,** **`vpshufb`****/****`vqtbl1q`****)**|Deterministische Fast-Walsh-Hadamard-Rotation + 4-Bit-Packed-Codes (`192 B/Vektor`), 32-Vektor-Streifen|**`~115 µs`** (Laptop) / **`~55 µs`** (R1) / **`~25 µs`** (R2) / `~350 µs` (R0)|**`≥ 0,99`**|**`19,2 MiB`**|Mittel–Hoch|**Erfüllt ≤ 150 µs auf Laptop, R1 und R2!**|
|**O3: 1-Bit RaBitQ (XOR/Popcount) + Top-128-Rescore**|`48 B/Vektor` (`32×` Kompression), `vpopcntq` / NEON `vcntq_u8`|**`~45 µs`** (Laptop) / **`~20 µs`** (R1) / **`~12 µs`** (R2) / **`~120 µs`** (R0)|`0,96–0,99` (bei `384 d` modellabhängig schwächer)|**`6,0 MiB`**|Mittel|R0: einzige Option `≤ 150 µs` bei `6 GB/s`; Recall auf 384 d erst messen!|

#### 5. Empfehlung und Rust-Design

**Empfehlung: Option O1 sofort in Welle 2 (SQ8** **`u8 × i8`****-Batch-Kerne für AVX2** **`vpmaddubsw`****, AVX-512 VNNI** **`vpdpbusd`****, NEON** **`sdot`****/****`udot`** **und ARMv8.0** **`vmull_u8`****, Entfernung von** **`raw: Vec<f32>`** **aus** **`FlatIndex`** **und L2-Normalisierung beim Insert), ergänzt um Option O2 (4-Bit-RotSQ/RaBitQ-4) in Welle 3 für R0 und bandbreitenarme CPUs.** Physikalisch gilt die Bandbreitengrenze (): Bei `5.000 × 384 d` (`EXACT_SQ8_SCAN_THRESHOLD`, `2,0 MB` SQ8) erreicht schon O1 `~115 µs` auf dem Laptop, `~55 µs` auf R1 und `~25 µs` auf R2; für `10k × 384 d` erreicht O1 `≤ 150 µs` auf R1/R2, während O2 diese Grenze auch auf dem Laptop bricht.

  

```rust
// crates/contextra-simd/src/dispatch.rs (Ring 0, Unsafe-Insel)
/// Bewertet 4 Datenbank-Vektoren (u8) simultan gegen einen quantisierten Query (i8) mit EINEM Dispatch.
/// - x86_64 avx512vnni: `_mm512_dpbusd_epi32` (64 MACs/Instr)
/// - x86_64 avx2:       `_mm256_maddubs_epi16` + `_mm256_madd_epi16` (Query in [-63, 63]
///                      oder Zwischenreduktion alle 128 Elem gegen i16-Sättigung)
/// - aarch64 dotprod:   `vdotq_s32` / `vdotq_u32` (16 MACs/Instr, Rust 1.89 std::arch)
/// - aarch64 neon:      `vmull_u8` + `vpadalq_u16` (ARMv8.0 Cortex-A53 Fallback, bit-identisch)
pub fn batch_dot_u8_i8_x4(
    query_i8: &[i8],
    vecs_u8: [&[u8]; 4],
    out_i32: &mut [i32; 4],
) -> Result<()>;
```

**Betroffene Dateien & Migration:** `crates/contextra-simd/src/{dispatch.rs,kernels/{avx2,avx512,neon,scalar}.rs}`, `crates/contextra-vector/src/{flat.rs,quantize/mod.rs}`. In `quantize/mod.rs:548-593` werden `asymmetric_dist` und `symmetric_dist` auf `dot_u8_i8` / `euclidean_sq_u8` umgestellt (einmalige Query-Quantisierung pro Suche statt skalarer Schleife pro Vektor).

  

**Konfidenz:** **Sehr hoch** für O1; **Mittel–Hoch** für O2 (Recall-Verhalten auf realen `384 d`-Embeddings muss durch E4/E6 verifiziert werden). _Was die Empfehlung ändern würde:_ Verliert 4-Bit-RotSQ auf `384 d`-Embeddings nach Top-64-Rescoring mehr als `0,01` Recall@10, bleibt SQ8 + HNSW ab `5.000` der Standard auf allen Profilen.

  

#### 6. Verifikationsplan

**Experiment E4** (`sq8_arm_x86_roofline`, Abschnitt 5) auf x86_64 (AVX2 & VNNI) und ARM64 (R0 Cortex-A53/55 & R2 Orin NX): Differentialtest prüft **bit-identische** **`i32`****-Ausgaben** über alle 5 Backends; Speedup SQ8-Batch vs. `f32`-Flat `≥ 4×`; `10k × 384 d ≤ 150 µs` (R1/R2 mit SQ8, Laptop mit RotSQ4); `Recall@10 ≥ 0,99` nach Top-64-Rescoring auf echten Embeddings.

  

#### 7. Aufwand, Risiko und Abhängigkeiten

- **Aufwand:** 2,0 PW für O1; +1,5 PW optional für O2 (RotSQ4).
    
- **Risiko:** Niedrig (`unsafe` gekapselt in `contextra-simd`, bit-exakte Ganzzahlarithmetik).
    
- **Abhängigkeiten:** Ermöglicht P05 (schneller HNSW-Build/Tail), P07 (-70 % Vektor-RAM), P11 (bit-identischer Scan) und P12 (L2-Norm).
    

---

### P07 – RAM-Footprint, ASan-Spike und Speicherflake

> **Status: Teilbehoben.** Der ASan-RSS-Guard und `quarantine_size_mb=16` sind umgesetzt (`404ab9346`, `6a0c70380`). Offen: `FlatIndex` hält weiterhin `f32`-Rohseiten neben den SQ8-Codes (`crates/contextra-vector/src/flat.rs:164-179`, Struct `Page` mit `raw: Vec<f32>` und `codes`); `CountingAlloc` (`B-904`) und `ps_speicher` (`B-752`) sind offen.

#### 1. Diagnose-Prüfung

**Status: Bestätigt + Korrigiert (drei verschiedene Ursachen — echte Doppelhaltung im Produkt, methodisch ungültiges ASan-RSS-Gate, glibc-Arena-Retention im Parallel-Flake — plus Rechenfehler in SPEC §5.7).**

  

Die Befunde lassen sich am Code sauber trennen:

  

1. **Echte Produkt-Aufblähung (****`scale-100k`** **`131,4 MiB`** **bei** **`30k × 128 d`** **=** **`14,6 MiB`** **Vektoren;** **`storebench`** **`101,1 MiB`** **vs. SQLite** **`9,4 MiB`****):** `crates/contextra-vector/src/flat.rs:149-156` speichert in jedem `Page` **sowohl** **`raw: Vec<f32>`** **als auch** **`codes: Vec<u8>`** gleichzeitig im RAM. Während des HNSW-Voll-Rebuilds liegt zusätzlich der gesamte Graph samt Vektorkopie im Speicher — bis zu `2,5–3×` Vektorvolumen plus `BlockCache` (`25 %` von `max_ram_mb`, `lsm/recovery.rs:344`) und `bytes.clone()` ganzer Segmente in `purge_segments::plan` (`purge_segments.rs:154`).
    
2. **SPEC-§5.7-Rechenfehler aufgedeckt:** SPEC §5.7 beziffert `SQ8-Codes + Topologie` bei `100k × 384 d` auf `36,6 MiB`. Exakte Nachrechnung (): `100.000 × 384 B = 36,62 MiB` sind allein die nackten Codes; mit `Sq8Params` (`1,53 MiB`) und HNSW-Kanten (`M=16, M0=32`, ~40 Nachbarn × 4 B + 32 B Header = `18,31 MiB`) benötigt SQ8 + HNSW real **`56,46 MiB`** (passt aber weiterhin ins Edge-Vektor-Budget von `72 MiB`).
    
3. **ASan-Messartefakt (****`san__asan__store`****):** `crates/contextra-store/tests/differential/redb_operation_sequence.rs:782` setzt `max_allowed_growth = cumulative_payload_bytes * 3 + 64 MiB` (`71.505.364 B` bei `1,40 MiB` Payload). Unter ASan (`quarantine_size_mb = 256M` Default, 1:8 Shadow-Memory, Redzones) misst `/proc/self/statm` freigegebenen Quarantäne-Speicher statt Live-Leaks — der `+83,22 MiB`-Ausreißer ist ein Testfehler.
    
4. **Parallel-Flake (****`contextra::ps_speicher::f01`****):** `crates/contextra/tests/ps_speicher.rs:75-89` misst prozessweites RSS mit `20 MiB`-Schwelle im Multi-Thread-Tokio-Lauf. glibc `malloc` behält unter Multi-Thread-Churn fragmentierte Arenen ohne automatisches `malloc_trim` im RSS (`+46.336 KiB` in 1/3 Läufen).
    

#### 2. Wurzelursache

Produktseitig treibt die mehrfache Haltung derselben Vektoren (`f32` + `SQ8` in `FlatIndex` plus Voll-Rebuild-Kopie) sowie das Klonen ganzer Segmente im Erase-Pfad den Live-Speicherbedarf um den Faktor 3–9× hoch; testseitig verwechseln RSS-basierte Assertions (`/proc/self/statm`) Allokator-Retention (ASan-256-MiB-Quarantäne, glibc-Arenen) mit echten Speicherlecks.

  

#### 3. Stand der Technik

1. **Rust** **`std::alloc::GlobalAlloc`** **(Standard-Bibliothek)** — `https://doc.rust-lang.org/std/alloc/trait.GlobalAlloc.html` _(Primärquelle)_: Erlaubt einen lock-freien zählenden Allocator-Wrapper (ohne Unwind/Rekursion) für deterministische Live-/Peak-Byte-Gates.
    
2. **`tikv-jemallocator`** **(jemalloc 5.4,** **`background_thread:true`****,** **`dirty_decay_ms`****,** **`muzzy_decay_ms:0`****)** — `https://github.com/tikv/jemallocator`, `https://github.com/jemalloc/jemalloc/issues/2688`, `https://micromegas.info/docs/admin/memory-allocator/` _(Primär-/Sekundärquellen)_: Kontrollierte OS-Seitenrückgabe über Decay-Threads plus `mallctl("stats.allocated")`-Introspektion; nicht auf Windows/MSVC unterstützt.
    
3. **`mimalloc`** **v3.7.2 (Microsoft Research, Nov 2026,** **`MIMALLOC_PURGE_DELAY`****,** **`MIMALLOC_PURGE_DECOMMITS=1`****)** — `https://github.com/microsoft/mimalloc` & `https://microsoft.github.io/mimalloc/environment.html` _(Primärquelle)_: Kompakt (`~12k LoC`), cross-platform (Linux/ARM64/Windows), decommitted ungenutzte Seiten aktiv via `MADV_DONTNEED` für unmittelbare RSS-Senkung.
    
4. **glibc** **`mallopt(3)`** **(****`M_ARENA_MAX`****),** **`malloc_trim(0)`** **& Cross-Thread-Fragmentierung** — `https://man7.org/linux/man-pages/man3/mallopt.3.html`, `https://github.com/prestodb/presto/issues/8993`, `http://www.include.gr/writing/rust-heap-fragmentation.html` _(Primär-/Sekundärquellen)_: Cross-Thread-Freeing (Work-Stealing) erhöht den zurückgehaltenen Speicher selbst bei jemalloc um `1,97×`; unbegrenzte glibc-Arenen (`8 × Cores`) führen zu RSS-Flakes (`MALLOC_ARENA_MAX=2` dämmt dies stark ein).
    
5. **`bumpalo`** **Arena-Allokation & Meilisearch Memory-Leak-Analyse (2025/2026)** — `https://docs.rs/bumpalo` & `https://www.meilisearch.com/blog/memory-leak-investigation` _(Primär-/Sekundärquelle)_: Phasengebundene Index-Bau-Allokationen in einer `Bump`-Arena geben am Phasenende 100 % fragmentierungsfrei zurück.
    
6. **Clang AddressSanitizer Design (****`quarantine_size_mb=256M`****, Shadow 1:8)** — `https://clang.llvm.org/docs/HardwareAssistedAddressSanitizerDesign.html` & `https://mitjafelicijan.com/using-address-sanitizer-with-clang.html` _(Primär-/Sekundärquelle)_: Belegt, warum RSS-Schwellen unter ASan strukturell fehlschlagen.
    

#### 4. Lösungsoptionen

|**Option**|**Mechanismus**|**RSS-Reduktion (100k×384d)**|**Flake-/ASan-Eliminierung**|**Komplexität**|**Eignung R0 / R2 / R1**|
|---|---|---|---|---|---|
|**O1: Nur Allocator-Tuning (****`mimalloc`****/****`MALLOC_ARENA_MAX=2`****) + ASan-Skip**|Reduziert Fragmentierung, behält aber `f32`-Doppelhaltung im RAM|Gering (`-15–25 %`)|Ja|Sehr niedrig|**Unzureichend für R0 (****`128 MiB`****)**|
|**O2: SQ8-Only-RAM + Streaming-Rewrite +** **`bumpalo`****-Build-Arena +** **`CountingAlloc`** **+** **`mimalloc`** **im CLI-Binary**|Entfernt `f32` aus `FlatIndex`-RAM, streamt `purge_segments` ohne `bytes.clone()`, nutzt `bumpalo` im Index-Bau, `CountingAlloc` in Tests & `mimalloc` im Binary (nicht in Lib!)|**`-65 bis -72 %`** (`184,6 → 56,5 MiB` Vektoren; 30k×128 `131 → ~42 MiB`)|**100 % deterministisch** (Live-Bytes in Tests; RSS nur isoliert ohne ASan)|Mittel|R0 / R2 / R1: **optimal**|
|**O3: O2 mit** **`tikv-jemallocator`** **+** **`mallctl`****-Budget-Abfrage**|Wie O2, nutzt aber `jemalloc` (`dirty_decay_ms:1000,muzzy_decay_ms:0,background_thread:true`) statt `mimalloc`|Wie O2|100 % deterministisch|Mittel|Stark auf Linux R1/R2, aber kein Windows/MSVC-Support|

#### 5. Empfehlung und Rust-Design

**Empfehlung: Option O2** (`mimalloc` als `#[global_allocator]` nur im `contextra-cli`/Daemon-Binary — niemals in Library-Crates — plus optionalem `jemalloc`-Feature für Linux-Server-Deployments; im Kern SQ8-Only-`FlatIndex`, Streaming-Erase ohne `bytes.clone()`, `bumpalo`-Arenen für Bauphasen und `CountingAlloc` in Speichertests).

  

```rust
// crates/contextra-testkit/src/counting_alloc.rs
pub struct CountingAlloc<A: GlobalAlloc> {
    inner: A,
    live: AtomicUsize,
    peak: AtomicUsize,
}

impl<A: GlobalAlloc> CountingAlloc<A> {
    pub fn snapshot(&self) -> (usize, usize) {
        (self.live.load(Ordering::Acquire), self.peak.load(Ordering::Acquire))
    }
    pub fn reset_peak(&self) {
        self.peak.store(self.live.load(Ordering::Acquire), Ordering::Release);
    }
}
```

In `ps_speicher::f01` und `differential_redb_under_memory_pressure_large_values` prüft das Primär-Gate deterministisch `live_bytes` über `CountingAlloc` (immun gegen ASan-Quarantäne und glibc-Arenen). Ein ergänzender OS-RSS-Test läuft außerhalb von ASan/TSan (`#[cfg(not(sanitize))]`) im isolierten Kindprozess mit `MALLOC_ARENA_MAX=2` bzw. `mimalloc`. Under ASan werden `ASAN_OPTIONS=detect_stack_use_after_return=1:quarantine_size_mb=32` und das `CountingAlloc`-Orakel genutzt. SPEC §5.7 wird ehrlich auf `56,5 MiB` (`100k × 384 d` SQ8+HNSW) korrigiert.

  

**Konfidenz:** **Hoch**. _Was die Empfehlung ändern würde:_ Zeigt `mimalloc` auf R0 (ARM64, `128 MiB`) unter hohem Cross-Thread-Churn höhere RSS-Retention als `jemalloc`, wird auf Linux-Targets `tikv-jemallocator` mit `dirty_decay_ms:500,muzzy_decay_ms:0,background_thread:true` als Binary-Default gewählt.

  

#### 6. Verifikationsplan

`ps_speicher::f01` (`CountingAlloc`): `live_growth ≤ 2 MiB` über 20/20 parallele Läufe (0 Flakes) + isolierter Nicht-ASan-RSS-Check `≤ 20 MiB`; `san__asan__store` 100 % grün; `scale-100k` (`100k × 384 d`, Edge): `RSS ≤ 220 MiB` (`< 450 MiB` Limit); `Micro` (`20k × 384 d`): `RSS ≤ 70 MiB` (`< 112 MiB` Limit).

  

#### 7. Aufwand, Risiko und Abhängigkeiten

- **Aufwand:** 2,0 PW (0,5 PW `CountingAlloc` + ASan/f01-Bereinigung + `mimalloc` in Welle 1; 1,5 PW `FlatIndex`-SQ8-Only + `bumpalo` + Streaming-Erase in Welle 2).
    
- **Risiko:** Niedrig.
    
- **Abhängigkeiten:** Koppelt direkt an P06 (`FlatIndex`), P04 (Index-Cache) und P08 (Streaming-Rewrite).
    

---

### P08 – Erase: O(N)-Segment-Rewrite, verlorener Fehlerkontext, `scale-100k`-Abbruch

> **Status: Teilbehoben.** ENAMETOOLONG beim wiederholten Erase ist behoben (`1bc76992e`, `erase_replacement_name`). `ErasureIoStage` ist PII-frei (`514c8a1c8`, `crates/contextra-types/src/erasure.rs:647`), und `erase_segments_cost` läuft unter `flush_mutex` (`3c768ac10`, `crates/contextra-store/src/erasure/purge_segments.rs:199-210`, `B-56b`). Offen: das O(N)-Segmentumschreiben und der Subject-DEK-CryptoShred (`B-535`).

#### 1. Diagnose-Prüfung

**Status: Bestätigt (und Fehlerpfad in** **`erasure/pending.rs`****,** **`segment_merge.rs`** **und** **`types/erasure.rs`** **am Code präzisiert).**

  

Alle drei Defekte sind direkt am Quellcode belegt:

  

1. **Verlorener Fehlerkontext (****`crates/contextra-types/src/erasure.rs:737-760`****,):** `From<ErasureError> for ContextraError` mappt `ErasureError::Io(_)` pauschal auf `ContextraError::Storage("erasure io error".into())` und verwirft die exakte Ursache. Dadurch bricht `benchmarks/contextra-bench/src/bin/scale_100k.rs:516-540` (`col.erase(..., AwaitLevel::Purged).await?`) ohne jede Fehlerdiagnose ab.
    
2. **O(N)-Segment-Rewrite (****`crates/contextra-store/src/erasure/purge_segments.rs:143-273`****,):** `plan()` liest für _jeden einzelnen_ `erase`-Aufruf alle Nicht-`Vis`-Segmente vollständig ein (`read_checked_segment`), klont die kompletten Bytes (`bytes.clone()`) und schreibt betroffene Segmente (z. B. `19,4 MB` `vec-*.csg`) komplett neu. Bei `100` Einzellöschungen in `scale-100k` werden Großsegmente bis zu `100`-mal umgeschrieben (`~2 GB` Schreibvolumen für 100 Chunks).
    
3. **Auslöser des** **`scale-100k`****-Abbruchs (****`erasure/pending.rs:206-308`****,** **`purge_segments.rs:260-268`****,** **`lsm/ops/segment_merge.rs`****,):** `erase_segments_inner` bricht mit `ErasureError::Io("segment cleanup: old segments still pending deletion")` ab, sobald `pending.any_outstanding(&obsolete)` wahr bleibt (z. B. wegen `LeaseCheck::PendingBackupLease` oder `remove_file`/`sync_dir`-Fehlschlag in `drain_pending`), oder schon früher in `plan()`, wenn paralleles `segment_merge` bzw. `B-511` eine Manifest-Segmentreferenz verändert hat. Erst nach Sichtbarmachung der genauen Ursache in `ContextraError` lässt sich der konkrete `scale-100k`-Auslöser eindeutig identifizieren.
    

#### 2. Wurzelursache

Format 8 packt Tausende Dokumente monolithisch in große, unpartitionierte `CSG2`-Segmente (`~20 MB`) und erzwingt pro Einzellöschung einen synchronen Voll-Rewrite ganzer Segmente (`O(N)` statt `O(betroffene Bytes)`), während `From<ErasureError>` interne Fehlerursachen wegschneidet und `PendingDelete` fehlgeschlagene bzw. verzögerte Cleanups ohne sauber getrennte Retry-/Lease-Semantik als generischen I/O-Fehler abbricht.

  

#### 3. Stand der Technik

1. **Lethe & FADE (Sarkar, Papon, Staratzis & Athanassoulis, ACM SIGMOD 2020)** — `https://subhadeep.net/assets/fulltext/Building_Deletion-Compliant_Data_Systems.pdf` & `https://subhadeep.net/publications/` _(Primärquelle)_: FADE garantiert eine harte _Delete-Persistence-Latency_-Schranke $D$ über delete-bewusste Compaction statt sofortiger Voll-Rewrites. _Was daraus folgt:_ Sofortige Sperre + Krypto-Shredding (ms) trennen von gebündeltem, fristgebundenem FADE-Segment-Rewrite.
    
2. **NIST SP 800-88 Rev. 2 (Final Sept 2025 & FAQ Juli 2026)** — `https://csrc.nist.gov/pubs/sp/800/88/r2/final` & `https://csrc.nist.gov/files/pubs/sp/800/88/r2/final/docs/sp800-88r2-faq.pdf` _(Primärquelle)_: Bestätigt Cryptographic Erase (CE) als Purge-Verfahren (mit _Key Zeroization_ sowie getrennter _Verification_ und _Validation_), mahnt aber für langlebige Hochsicherheitsdaten ergänzende physische Bereinigung gegen künftige Quantenangriffe an.
    
3. **Wei, Grupp, Spada & Swanson (USENIX FAST '11) —** **_Reliably Erasing Data from Flash-Based SSDs_** — `https://www.usenix.org/event/fast11/tech/full_papers/Wei.pdf` & `https://www.usenix.org/events/lisa11/tech/slides/wei.pdf` _(Primärquelle)_: Nach einfachem Dateisystem-Löschen blieben auf getesteten SSDs `4,3–91,3 %` der Daten durch FTL-Out-of-Place-Updates im NAND wiederherstellbar; nur _SAFE_ (Verschlüsselung + Key-Vernichtung, dann Block-Erase) schützt zuverlässig. _Was daraus folgt:_ Per-Subject-AEAD + CryptoShred ist auf Flash zwingend; die SSD-FTL/TRIM-Garantiegrenze gehört explizit in den `DeletionProof`.
    
4. **Pebble Deletion-Only Compactions (#720) & RocksDB** **`CompactOnDeletionCollector`** — `https://github.com/cockroachdb/pebble/issues/720` & `https://stackoverflow.com/questions/73294390/rocksdb-when-does-compactondeletioncollector-trigger-compaction` _(Primär-/Sekundärquelle)_: Vollständig gelöschte Dateien werden in O(1) ohne Rewrite gedroppt (`6×` schneller in Pebble: `79 s` vs. `484 s`). _Was daraus folgt:_ Kleine Segmente (`2–8 MiB`) + Subject-Affinität ermöglichen O(1)-Segment-Drops.
    
5. **Vec2Text (Morris et al., EMNLP 2023) & EDPB Guidelines 02/2025 (Art. 17 DSGVO)** — `https://arxiv.org/html/2402.12784v2` & `https://www.edpb.europa.eu/system/files/2026-07/edpb_guidelines_202502_blockchain_v2_en.pdf` _(Primärquellen)_: Embeddings erlauben Textrekonstruktion; daher müssen Vektorsegmente und transitive Ableitungen in Art.-17-Löschungen zwingend eingeschlossen bleiben.
    
6. **`fallocate(FALLOC_FL_PUNCH_HOLE | FALLOC_FL_KEEP_SIZE)`** — `https://man7.org/linux/man-pages/man2/fallocate.2.html` & `https://kernel-internals.org/io/fallocate/` _(Primär-/Sekundärquelle)_: Blockgranulares Ausstanzen (`4 KiB`) ohne Voll-Rewrite; erzeugt aber bei Sub-4-KiB-Records Extent-Fragmentierung und lohnt daher nur für reine ≥ `4 KiB`-Opferblöcke.
    

#### 4. Lösungsoptionen

|**Option**|**Mechanismus**|**Dauer 100 Erases (30k)**|**0-Byte-Nachweis**|**SSD-FTL-Schutz**|**Komplexität**|**Eignung R0 / R2 / R1**|
|---|---|---|---|---|---|---|
|**O1: Feine Segmente (****`1–2 MiB`****) +** **`erase_batch`** **+ Streaming-Rewrite**|Keine 20-MB-Segmente mehr; `erase_batch` bündelt Löschungen in 1 Pass ohne `bytes.clone()`|`1,0–3,5 s` (Batch `< 0,8 s`)|Ja (sofort)|Nur mit Encryption|Niedrig–Mittel|R0 / R2 / R1: gut|
|**O2: Subject-DEK-CryptoShred (****`keys/subjects.kdb`****-Ratchet) + FADE-Relocation kleiner Segmente (****`2–8 MiB`****) + 2-Slot-Superblock (Format 9)**|(1) `CryptoShred`: O(1) Key-Vernichtung (`~3–10 ms`); (2) `Purged`: Streaming-FADE-Rewrite betroffener Kleinstsegmente, doppelter Superblock-Switch (`INV-DELETE-4`), `unlink` + `sync_dir` + 2-stufiges `verify-erased`|CryptoShred: **`< 0,5 s`**; `Purged` (gebatcht / 2-MiB-Seg.): **`0,8–3,5 s`**|**Ja** (0 Byte-Treffer + Krypto-Unlesbarkeit)|**Vollständig (SAFE / NIST 800-88r2)**|Mittel|R0 / R2 / R1: **optimal**|
|**O3: Reines** **`FALLOC_FL_PUNCH_HOLE`** **In-Place**|Stanzt 4-KiB-Blöcke aus Segmenten|`< 0,2 s`|Nur bei 4-KiB-Record-Isolation|Schwach (Extent-Fragmentierung)|Mittel|**Ungeeignet** für gemischte 2-KB-Records|

#### 5. Empfehlung und Rust-Design

**Empfehlung: Option O2 (sofortige Fehlerprojektion +** **`pending.rs`****/Merge-Fix +** **`erase_batch`** **+ Streaming-Decode in Welle 1; vollständiges Subject-DEK-CryptoShred + FADE-Relocation kleiner** **`.cseg`****-Segmente in Welle 2 / Format 9).**

  

```rust
// crates/contextra-types/src/erasure.rs (PII-freie, diagnosetaugliche Fehlerprojektion)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErasureIoStage {
    SegmentRead,
    SegmentRewrite,
    ManifestCommit,
    PendingCleanupLease,
    PendingCleanupUnlink,
    PendingCleanupSyncDir,
    WalCut,
}
// ErasureError::Io { stage: ErasureIoStage, os_errno: Option<i32>, detail: &'static str }
// -> Enthält niemals Dateinamen oder doc_keys (0 PII), aber immer exakte Stage & errno!
```

In `erasure/pending.rs` und `purge_segments.rs` werden `LeaseCheck::PendingBackupLease` (wiederholbarer Zustand `Pending { blocker: Lease }`) und echte OS-Fehler sauber getrennt; `segment_merge.rs` und `purge_segments.rs` synchronisieren über eine gemeinsame `segment_epoch` unter `flush_mutex`. Im `DeletionProof` v4 wird die Garantiegrenze explizit dokumentiert: _Dateisystem-Ebene = 0 Byte-Treffer verifiziert; Flash/FTL-Ebene = kryptografisch geschützt via Subject-DEK-Zeroization (NIST SP 800-88 Rev. 2 CE), physische NAND-Bereinigung erfolgt asynchron über FTL-GC/TRIM._

  

**Konfidenz:** **Hoch**. _Was die Empfehlung ändern würde:_ Zeigt `ErasureIoStage` im ersten `scale-100k`-Lauf nach dem Patch, dass `SegmentRead` (durch `B-511`) statt `PendingCleanup` der Auslöser war, rückt der Format-9-Superblock-Übergang noch weiter nach vorn.

  

#### 6. Verifikationsplan

`scale-100k` (`2k`, `10k`, `30k`, `100k`): 100 Erases (`AwaitLevel::Purged`) laufen ohne Abbruch in `≤ 5 s` bei `30k` (`≤ 1,5 s` mit Batch), `reopen` grün, `verify-erased` meldet `0` Byte-Treffer; `ENOSPC`-Test bei 100 % voller Platte mit `erase_reserve_bytes` grün (`INV-ENOSPC-1`); TSan-Paralleltest (`segment_merge` ∥ `erase` ∥ `search`) 0 Fehler.

  

#### 7. Aufwand, Risiko und Abhängigkeiten

- **Aufwand:** 3,0 PW (0,5 PW Welle 1 Fehlerprojektion + `pending.rs`/Merge-Fix + Streaming-Decode; 1,0 PW `erase_batch` + Segment-Cap; 1,5 PW Subject-DEK-Ratchet + FADE in Format 9).
    
- **Risiko:** Mittel (`INV-DELETE-1..5`, geprüft durch `c1–c7`-Konformität).
    
- **Abhängigkeiten:** Koppelt an P02 (Format-9-Superblock & kleine `.cseg`), P05 (HNSW-Segment-Drop) und P07 (kein `bytes.clone()`).
    

---

### P09 – Cutover-Race: Pin (`CommitSeq`) und View (`Generation`) nicht atomar

> **Status: Teilbehoben.** Die Pin/View-Konsistenz läuft über `acquire_consistent_snapshot()` (`crates/contextra-engine/src/collection/mod.rs:1077-1100`, `bc555b32c`, `B-714`). Offen: Loom-Nachweis für den Cutover und der Konflikt bei ≥ 2 überlappenden Cutovern.

#### 1. Diagnose-Prüfung

**Status: Bestätigt + Korrigiert (Test-Bug UND echtes Produktions-Race beide am Code belegt).**

  

Im Messstand war `pin_view_hook::fire()` ausschließlich in `explain()` verankert, nicht in `build_scope()`. Der Hook feuerte daher nie, `compact_now()` lief nicht, und der Test scheiterte. **Status im HEAD (Teilbehoben):** `build_scope()` (`collection/mod.rs:1063`), `explain()` (`:700`) und ein weiterer Lesepfad (`:590`) nutzen dieselbe Methode `acquire_consistent_snapshot()` (`:1077-1100`), in der `fire()` bei `:1092` steht. Das Pin→View-Race ist damit über `ViewSlot { current, previous }` und begrenzte Retries behandelt (`B-714`, `bc555b32c`). Offen bleiben der Loom-Nachweis des Cutovers sowie der Fall von zwei überlappenden Cutovern, der weiterhin `Conflict` liefert.

  

#### 2. Wurzelursache

Die Snapshot-Sequenznummer im `LsmStorage` und die Generations-Sicht (`Arc<CollectionView>`) im `EngineApplier` werden getrennt publiziert und nicht-atomar nacheinander gelesen, sodass ein zwischenzeitlicher `CompactCutover` eine alte `CommitSeq` mit einer neuen Slot-Nummerierung kombiniert.

  

#### 3. Stand der Technik

1. **`arc-swap`** **(****`ArcSwap::load`****/****`load_full`****/****`rcu`****, Rust)** — `https://docs.rs/arc-swap/latest/arc_swap/type.ArcSwap.html` & `https://docs.rs/arc-swap/latest/arc_swap/docs/performance/index.html` _(Primärquelle)_: Wait-freie Leser auf atomar getauschten `Arc<T>`-Snapshots; alte Versionen werden automatisch erst beim Drop des letzten Lesers freigegeben.
    
2. **RocksDB** **`SuperVersion`** **(Issue #4765)** — `https://github.com/facebook/rocksdb/issues/4765` _(Primärquelle)_: Bündelt alle konsistent zusammengehörigen Lesestrukturen in einem unveränderlichen Snapshot-Objekt.
    
3. *_Linux_ _`seqlock.h`_ _& Hans Boehm (2012,_ __Can Seqlocks Get Along with Programming Language Memory Models?___)_* — `https://github.com/torvalds/linux/blob/master/include/linux/seqlock.h`, `https://pdfs.semanticscholar.org/ac35/455b128baf4e280f2571160c242b67b3f85e.pdf`, `https://docs.rs/seqlock` _(Primärquellen)_: Seqlocks erfordern in Safe Rust `Copy`-Typen und taugen daher nicht direkt für `Arc<CollectionView>`.
    
4. **`crossbeam-epoch`** **(v0.9.21)** — `https://docs.rs/crossbeam-epoch` _(Primärquelle)_: Lock-freie Epoch-Reklamation, erfordert aber `unsafe`-Dereferenzierung (unzulässig in Ring 3 `#![forbid(unsafe_code)]`).
    
5. **`left-right`** **(Jon Gjengset)** — `https://docs.rs/left-right/latest/left_right/` _(Primärquelle)_: Wait-freie Leser, verdoppelt jedoch den gesamten RAM-Bedarf (unvereinbar mit Micro/Edge-Budgets).
    
6. **`loom`** **(v0.7.3)** — `https://docs.rs/loom/latest/loom/` _(Primärquelle)_: Erschöpfende Verifikation des Pin+View-Protokolls gegen echte Produktions-Typen unter `cfg(contextra_loom)`.
    

#### 4. Lösungsoptionen

|**Option**|**Mechanismus**|**Lesepfad-Overhead**|**Warten auf Cutover?**|**RAM-Overhead**|**`#![forbid(unsafe_code)]`?**|**Loom-Prüfbar?**|
|---|---|---|---|---|---|---|
|**O1: Atomar publiziertes** **`ArcSwap<PublishedState>`**|Ein `ArcSwap` publiziert `(seq, views)` gemeinsam; `pin` wird konsistent zur geladenen Generation registriert|`~15–25 ns`|**Nein (****`0 µs`****)**|1× alte `CollectionView` nur während Cutover|Ja (`arc-swap`)|Ja (mit Shim)|
|**O2: Generations-validierter** **`ViewSlot { current, previous }`** **+ gemeinsame** **`acquire_consistent_snapshot()`**|Hält aktuelle + Vorgänger-Generation im `Arc`, solange Pins `< cutover_seq` offen sind; liest `pin`, wählt passende Generation (Retry nur bei ≥ 2 Cutovern im selben Aufruf)|`~30 ns` (lock-frei)|**Nein (****`0 µs`****)**|1× Vorgänger-`Arc` bis Pin-Drain|**100 % Safe Rust (0 neue Crates)**|**Ja (trivial mit** **`loom::sync`****)**|
|**O3: Globales** **`RwLock`** **über Cutover und** **`build_scope`**|Exklusives Write-Lock beim Cutover|Cache-Line-Contention|**Ja (blockiert Leser)**|Null|Ja|Ja, aber verletzt Echtzeit-Ziel|

#### 5. Empfehlung und Rust-Design

**Empfehlung: Option O2 (im HEAD umgesetzt, `B-714`; in Format 9 zusätzlich Bündelung in** **`ArcSwap<StoreView>`****).** Sowohl `build_scope()` (`collection/mod.rs:1054`), `explain()` (`collection/mod.rs:692`) als auch `get()` rufen eine einzige gemeinsame Methode `acquire_consistent_snapshot()` auf. Damit greift `pin_view_hook::fire()` in beiden Pfaden, `compact_now()` schaltet `applier.view` auf `GenerationId(1)` um, und der laufende Leser erhält konsistent `previous` (Generation 0 passend zu `pin.seq()`) mit `allowed.len() == 3` — völlig ohne Blockieren.

  

```rust
// crates/contextra-engine/src/apply/mod.rs (Ring 3, #![forbid(unsafe_code)])
pub struct ConsistentSnapshot {
    pub pin: SnapshotGuard,
    pub view: Arc<CollectionView>, // Invariante: view.cutover_seq() <= pin.seq()
}

pub struct ViewSlot {
    current: Arc<CollectionView>,
    previous: Option<Arc<CollectionView>>, // Gedroppt, sobald oldest_active_seq >= current.cutover_seq()
}

// Pseudocode `CollectionHandle::acquire_consistent_snapshot()`:
// loop {
//     let pin = self.storage.pin_current();
//     #[cfg(test)] pin_view_hook::fire();
//     let slot = self.applier.view_slot(self.tenant, self.col);
//     if pin.seq() >= slot.current.cutover_seq() {
//         return ConsistentSnapshot { pin, view: Arc::clone(&slot.current) };
//     }
//     if let Some(prev) = &slot.previous {
//         if pin.seq() >= prev.cutover_seq() {
//             return ConsistentSnapshot { pin, view: Arc::clone(prev) };
//         }
//     }
//     // Retry nur bei >= 2 vollständigen Cutovern zwischen pin_current() und view_slot()
// }
```

**Konfidenz:** **Sehr hoch**. _Was die Empfehlung ändern würde:_ Nur wenn mehr als zwei gleichzeitige Langläufer-Generationen benötigt würden — dann wird `previous: Option<Arc<CollectionView>>` auf einen kleinen `SmallVec<[Arc<CollectionView>; 4]>`-Ring erweitert.

  

#### 6. Verifikationsplan

`cutover_zwischen_pin_und_sicht_leert_scope_nicht` für `build_scope` UND `explain` (mit `AtomicBool`-Assert, dass der Hook tatsächlich gefeuert hat!) deterministisch grün; neuer **Loom-Test gegen echte Produktions-Typen** (`crates/contextra-engine/tests/loom_cutover_snapshot.rs`, Reader ∥ 2× Cutover-Writer); `san__tsan__engine` 100 % grün.

  

#### 7. Aufwand, Risiko und Abhängigkeiten

- **Aufwand:** 1,0 PW.
    
- **Risiko:** Niedrig.
    
- **Abhängigkeiten:** Schließt `INV-SEARCH-1`-Verletzung sofort in Welle 1; nahtlos kompatibel mit Format 9 (P02).
    

---

### P10 – Bulk-Ingest-Kill (`collection not found: default`) und Atomarer Doppelcommit

> **Status: Behoben im Code, Nachweis offen.** `e2e_3` pollt auf den ersten WAL-Frame (`4f5755268`). Katalog und Bindung der Collection liegen in einem WAL-Frame (`crates/contextra-engine/src/engine.rs:236`, `B-55`). Offen: Lauf des Kill-Diskriminators (`EXP-5`).

#### 1. Diagnose-Prüfung

**Status: Korrigiert (E2E-Fehler ist ein Test-Race + CLI-Semantikfrage; der echte Produktdefekt ist die nicht-atomare Zwei-Commit-Anlage in** **`Engine::create_collection`****).**

  

Im Messstand sendete `tests/e2e/tests/e2e.rs` (`e2e_3_kill_during_bulk_ingest`) blind nach `sleep(400 ms)` `SIGKILL`. **Status (Teilbehoben/Behoben im Code):** Der Test wartet jetzt bis `wal_has_written_frame` wahr ist (`e2e.rs:271-296`, `4f5755268`). Der Produktdefekt aus der Zwei-Commit-Anlage ist im HEAD geschlossen: `Engine::create_collection` schreibt `CreateCollection` mit `expected_dim` und `fingerprint_bytes` in einem einzigen Commit (`crates/contextra-engine/src/engine.rs:236`, `B-55`). `reembed_bind_fingerprint` (`collection/mod.rs:1014`) ist davon getrennt und bleibt ein eigener, bewusst separater Vorgang (`AP-11`).

  

#### 2. Wurzelursache

Die frühere Aufspaltung einer logischen DDL-Operation in zwei unverkettete WAL-Commits verletzte `INV-COMMIT-1`. Im HEAD ist sie geschlossen (ein Frame, `engine.rs:236`). Offen bleibt der Nachweis per `e2e_kill_discriminator` und `p6_ingest_create_collection_prefix_matrix` (`EXP-5`, `B-55`).

  

#### 3. Stand der Technik

1. **ALICE (Pillai et al., USENIX OSDI '14 & CACM '15)** — `https://research.cs.wisc.edu/adsl/Publications/alice-osdi14.pdf` & `https://research.cs.wisc.edu/wind/Publications/alc-cacm15.pdf` _(Primärquelle)_: Zeigt, dass mehrstufige Update-Protokolle ohne atomare Bündelung systematisch Crash-Schwachstellen schaffen. _Was daraus folgt:_ Collection-Anlage und Fingerprint-Bindung gehören in einen einzigen WAL-Frame.
    
2. **SQLite Atomic Commit (****`atomiccommit.html`****)** — `https://www.sqlite.org/atomiccommit.html` _(Primärquelle)_: DDL-Anlage samt Schema erfolgt strikt atomar innerhalb einer Transaktion.
    
3. **TigerBeetle Linked Events & End-to-End Idempotency** — `https://docs.tigerbeetle.com/concepts/safety/` & `https://docs.tigerbeetle.com/single-page/` _(Primärquelle)_: Verknüpft zusammengehörige Zustandsübergänge atomar und macht Bulk-Wiederaufnahme idempotent.
    
4. **CrashMonkey & ACE (Mohan et al., EuroSys '18 / VAULT '19)** — `https://github.com/utsaslab/crashmonkey` & `https://www.usenix.org/conference/vault19/presentation/mohan` _(Primärquelle)_: Deterministisches Record-and-Replay von Crash-Zuständen an Barriere-Grenzen statt zeitabhängiger `sleep`-Kills.
    
5. **LazyFS (PVLDB 2024)** — `https://github.com/dsrhaslab/lazyfs` _(Primärquelle)_: Injiziert deterministische Crashes exakt nach dem `N`-ten `fsync` im Userspace.
    

#### 4. Lösungsoptionen

|**Option**|**Mechanismus**|**Schließt Zwei-Commit-Lücke?**|**`search`-Semantik bei fehlender Collection**|**Test-Determinismus**|**Komplexität**|
|---|---|---|---|---|---|
|**O1: Atomares** **`CreateCollection`** **(inkl.** **`expected_dim`** **&** **`fingerprint`****) + deterministischer E2E-Kill-Poll**|Ein einziger WAL-Frame; `search` behält fail-closed `NotFound`; `e2e_3` wartet auf WAL-Wachstum > `64 KiB` vor `SIGKILL`|**Ja (100 % atomar)**|Ehrlich fail-closed (`NotFound`)|**100 % deterministisch**|Niedrig|
|**O2: O1 +** **`search`** **liefert leeres Ergebnis bei fehlender Collection**|Wie O1, zusätzlich Semantikänderung|Ja|**Schlecht:** verdeckt Tippfehler/Fehlkonfigurationen still, bricht bestehende Katalog-Tests|Deterministisch|Niedrig|
|**O3: Nur Recovery-Workaround (****`rebind`** **bei** **`dim == 0`****)**|Repariert nachträglich, lässt Zwei-Commit-Lücke bestehen|**Nein (Symptombehandlung)**|Unverändert|Unverändert|Niedrig|

#### 5. Empfehlung und Rust-Design

**Empfehlung: Option O1.** `NotFound` auf nicht existenter Collection muss als Fail-Closed-Vertrag bestehen bleiben (sonst fallen auch `catalog::unknown_collection_is_not_found`). Stattdessen wird `CommitRequest::CreateCollection` um `expected_dim: u32` und `fingerprint_bytes: Bytes` erweitert und in **einem** `MFW5`-Frame (bzw. Format-9-Record) atomar verbucht. Im E2E-Test `e2e_3_kill_during_bulk_ingest` wird das `sleep(400 ms)` durch ein deterministisches Poll auf `wal_*.wal`-Dateiwachstum (`> 64 KiB`) ersetzt, ergänzt um einen P6-Crash-Enumeration-Test exakt über die Collection-Anlage.

  

```rust
// crates/contextra-ports/src/wal.rs
pub enum CommitRequest {
    CreateCollection {
        tenant: TenantId,
        name: CollectionName,
        expected_dim: u32,
        fingerprint_bytes: Bytes, // Leer gdw. expected_dim == 0
    },
    // ...
}
```

**Betroffene Dateien:** `crates/contextra-ports/src/wal.rs`, `crates/contextra-store/src/lsm/{actor,catalog_state}.rs`, `crates/contextra-engine/src/engine.rs:188-236`, `tests/e2e/tests/e2e.rs:210-275`.

  

**Konfidenz:** **Sehr hoch**. _Was die Empfehlung ändern würde:_ Liefert **Experiment E5** im `mid_ingest`-Modus dennoch Exit 3 (`NotFound`), liegt zusätzlich ein Katalog-Replay-Defekt in `recovery.rs` vor, der separat behoben werden muss.

  

#### 6. Verifikationsplan

**Experiment E5** (`e2e_kill_discriminator.sh`, Abschnitt 5) trennt `before_commit` (Exit 3) von `mid_ingest` (Exit 0); neuer P6-Crash-Test `create_collection_with_binding_is_atomic_at_every_crash_point`; `e2e_3_kill_during_bulk_ingest` 20/20 Läufe grün.

  

#### 7. Aufwand, Risiko und Abhängigkeiten

- **Aufwand:** 0,5 PW.
    
- **Risiko:** Niedrig.
    
- **Abhängigkeiten:** Sofort in Welle 1 umsetzbar; stärkt P18.
    

---

### P11 – SIMD-Numerik (`dot` n = 385 Orakel-Fehler) und Cross-ISA-Determinismus

> **Status: Erledigt.** Der `dot`-Proptest prüft gegen ein exaktes `f64`-Orakel mit Higham-Schranke und 0-ULP-Tail-Test (`372ff672c`, `B-251`, `crates/contextra-simd/tests/kernel_ulp_randlaengen.rs`). Offen bleibt der Cross-ISA-Determinismus (`B-58a`).

#### 1. Diagnose-Prüfung

**Status: Widerlegt (Kernel-Bug) / Korrigiert (Test-Orakel-Fehler bewiesen; SPEC-Widerspruch zum Cross-ISA-Bitdeterminismus bestätigt).**

  

Addendum v2 und die Nachrechnung () zeigen für den persistierten Proptest-Seed (`crates/contextra-simd/tests/kernel_ulp_randlaengen.proptest-regressions`, Zeile 8, `idx = 6`, `n = 385`): Der exakte Wert (`f64`) beträgt `0,0338880` bei $\sum |a_i b_i| = 8.928$ (Konditionszahl $\kappa \approx 2,63 \times 10^5$, starke Auslöschung). Der AVX2+FMA-Kernel (`dot_product_avx2`, 32 FMA-Lanes, effektive Tiefe $k \approx 18$) liefert `0,0338020` (Fehler `8,60e-5`), die naive skalare Referenz (`dot_product_scalar`, 4 Akkumulatoren ohne FMA, Tiefe $k = 99$) liefert `0,0335884` (Fehler `3,00e-4` — **3,5× ungenauer** als AVX2!). Ihre Differenz `2,14e-4` verletzt die fehlkonstruierte Testtoleranz `1e-4 * max(\|a\|, \|b\|, 1.0) = 1,00e-4`. Nach Higham liegt die Worst-Case-Schranke $\gamma_{385}\sum|a_i b_i| = 2,05 \times 10^{-1}$ und selbst die probabilistische Higham-Mary-Schranke $\sqrt{385}\,u\sum|a_i b_i| = 1,04 \times 10^{-2}$ um Größenordnungen höher. **Realer SPEC-Widerspruch:** Produktversprechen 4 fordert bytegleiche Ergebnisse, während AVX-512, AVX2+FMA, NEON und Scalar unterschiedliche `f32`-Reduktionsbäume verwenden.

  

#### 2. Wurzelursache

Der Differentialtest `kernel_ulp_randlaengen.rs` vergleicht zwei verschiedene `f32`-Summationsordnungen direkt gegeneinander mit konstanter absoluter Toleranz `1e-4` ohne Berücksichtigung der Konditionszahl $\sum |a_i b_i|$; produktseitig erzeugen unterschiedliche SIMD-Lane-Breiten divergierende `f32`-Rundungen zwischen x86_64 und ARM64.

  

#### 3. Stand der Technik

1. **Nicholas J. Higham (2002),** **_Accuracy and Stability of Numerical Algorithms_****, 2. Aufl. (SIAM)** — `http://ftp.demec.ufpr.br/CFD/bibliografia/Higham_2002_Accuracy%20and%20Stability%20of%20Numerical%20Algorithms.pdf` _(Primärquelle)_: Standard-Vorwärtsfehler für Skalarprodukte: $|\hat{s} - x^T y| \le \gamma_n \sum |x_i y_i|$ mit $\gamma_n = \frac{n u}{1 - n u}$ ($u = 2^{-24}$ für `f32`).
    
2. **Higham & Mary (SIAM J. Sci. Comput., 2019) —** **_A New Approach to Probabilistic Rounding Error Analysis_** — `https://epubs.siam.org/doi/10.1137/20M1334796` & `https://www.lip6.fr/Theo.Mary/doc/StochRound.pdf` _(Primärquellen)_: Probabilistische Schranke $\propto \sqrt{n}\,u\sum |x_i y_i|$ für realistische, scharfe Testorakel.
    
3. **Siegfried M. Rump (2012) —** **_Error Estimation of Floating-Point Summation and Dot Product_** — `https://www.researchgate.net/publication/227009772_Error_estimation_of_floating-point_summation_and_dot_product` _(Primärquelle)_: Scharfe `ufp`-Fehlerschranken ohne asymptotische Terme.
    
4. **David Goldberg (ACM Computing Surveys, 1991) —** **_What Every Computer Scientist Should Know About Floating-Point Arithmetic_** — `https://www.karlin.mff.cuni.cz/~hron/NMMO403/What_every_computer_scientist_should_know_about_floating-point_arithmetic-Goldberg-1991.pdf` _(Primärquelle)_: Analyse katastrophaler Auslöschung bei Skalarprodukten.
    
5. **ReproBLAS (Demmel & Nguyen, ARITH21 2013 & ACM TOMS 2020)** — `https://www.acsel-lab.com/arithmetic/arith21/papers/p54.pdf` & `https://www.siam.org/publications/siam-news/articles/reproducible-blas-make-addition-associative-again/` _(Primärquellen)_: Reihenfolgeunabhängige, bit-reproduzierbare Gleitkommasummation (~`2–3×` Rechenkosten).
    
6. **ExBLAS (Collange et al., HAL 2015)** — `https://hal.science/hal-01202396v3/document` _(Primärquelle)_: Korrekt gerundete, plattformübergreifend bit-identische Skalarprodukte via Floating-Point-Expansions + Superakkumulatoren (für kurze Vektoren `d = 384` allerdings ~`3–5×` Overhead).
    

#### 4. Lösungsoptionen

|**Option**|**Mechanismus**|**Cross-ISA Bit-Identität (x86 == ARM)**|**Latenz-Overhead (`384 d`)**|**Komplexität**|**Eignung**|
|---|---|---|---|---|---|
|**O1: Nur** **`f64`****/Higham-Orakel im Test + lokale ISA-Determinismus-Zusicherung**|Test prüft gegen `f64` mit $\sqrt{n}\,u\sum \|a_i b_i\|$; Produkt bleibt bei `f32` je ISA|Nein (nur pro ISA gleich)|`0 %`|Sehr niedrig|Schwächt Produktversprechen 4 über x86/ARM-Flotten|
|**O2: Bit-exaktes Integer-SQ8 (****`i32`****) für Bulk-Scan + feste IEEE-754-****`f64`****-Reduktion (ohne implizites FMA) für Top-3k-Rescoring**|Grobscan rechnet rein ganzzahlig (`u8×i8 → i32`, exakt assoziativ!); finale Nachbewertung von `≤ 64` Kandidaten rechnet in fester 4-Lane-`f64`-Summe|**100 % bit-identisch über AVX-512, AVX2, NEON und Scalar!**|Scan: **`0 %`** (`i32` schneller als `f32`!); Rescore (64 Vecs): **`~10–12 µs`** gesamt|Niedrig|**Optimal — volle Speed + striktes Produktversprechen 4**|
|**O3: ReproBLAS / ExBLAS auf jedem** **`f32`****-Scan**|Superakkumulator im Bulk-Kernel|100 % bit-identisch|**`+200 bis +400 %`**|Hoch|Unwirtschaftlich für den Hotpath|

#### 5. Empfehlung und Rust-Design

**Empfehlung: Option O2 (Higham-****`f64`****-Orakel für** **`f32`****-SIMD-Tests + exaktes** **`i32`****-SQ8-Scoring + feste, FMA-freie IEEE-754-****`f64`****-Reduktion im Top-3k-Rescoring).** Da Integer-Addition mathematisch assoziativ ist, liefert `dot_u8_i8` auf allen ISAs bit-identische Ergebnisse; im finalen Rescoring (max. `64` Vektoren) kostet eine feste 4-Lane-`f64`-Akkumulation mit expliziter IEEE-754-Multiplikation und Addition (Rust kontrahiert `a * b + c` nicht implizit in FMA) unter `12 µs` pro Suche und garantiert bitgleiche Scores und Tie-Breaks zwischen x86_64, ARM64 und Scalar.

  

```rust
// crates/contextra-simd/tests/kernel_ulp_randlaengen.rs
fn exact_dot_f64(a: &[f32], b: &[f32]) -> (f64, f64) {
    let (mut sum, mut abs_sum) = (0.0f64, 0.0f64);
    for (&x, &y) in a.iter().zip(b.iter()) {
        let p = f64::from(x) * f64::from(y);
        sum += p;
        abs_sum += p.abs();
    }
    (-sum, abs_sum)
}

fn within_higham_bound(got: f32, exact: f64, abs_sum: f64, n: usize) -> bool {
    const U_F32: f64 = 5.960_464_477_539_063e-8; // 2^-24
    // Probabilistische Higham-Mary-Schranke (~100x enger als Worst-Case gamma_n)
    let bound = 4.0 * (n as f64).sqrt() * U_F32 * abs_sum + 2.0 * U_F32 * exact.abs() + 1e-6;
    (f64::from(got) - exact).abs() <= bound
}
```

**Konfidenz:** **Sehr hoch**. _Was die Empfehlung ändern würde:_ Nur falls ein künftiger Anwender auch für reine `f32`-Brute-Force-Suchen ohne SQ8 Cross-ISA-Bit-Identität fordert — dann ließe sich ein fester 4-Lane-Baum über alle ISAs (Verzicht auf 8/16-Lane-Akkumulatoren) gegen ~15–20 % Leistungsverlust zuschalten.

  

#### 6. Verifikationsplan

Persistierter Proptest-Seed (`n = 385`) besteht deterministisch auf AVX2, AVX-512, NEON und Scalar; Mutanten-Kontrolltest (absichtlicher Tail-Bug bei `n = 385`) wird vom neuen Orakel sofort abgefangen; Cross-ISA-Golden-Test (x86_64 CI + ARM64 CI) prüft SHA-256-identische Top-k-Ergebnislisten.

  

#### 7. Aufwand, Risiko und Abhängigkeiten

- **Aufwand:** 0,5 PW.
    
- **Risiko:** Sehr niedrig.
    
- **Abhängigkeiten:** Koppelt an P06 (`dot_u8_i8`); schließt sofort `stress__simd` (5/6 FAIL) und `san__asan__simd` (FAIL).
    

---

### P12 – NaN/Inf-Validierung (Benchmark-Artefakt) und Normalisierung

> **Status: Offen.** Hotpaths nutzen bereits `compute_distance_trusted` (`crates/contextra-vector/src/flat.rs:23`, `crates/contextra-vector/src/hnsw/core_rebuild.rs:66`); der Benchmark misst den validierenden Pfad `compute_distance`. Offen laut `D-208`: die fusionierte Endlichkeitsprüfung mit `ValidatedVec` (`B-252`).

#### 1. Diagnose-Prüfung

**Status: Korrigiert (der 7–13×-Overhead ist überwiegend ein Benchmark-Artefakt; zwei gezielte Optimierungen bleiben produktiv sinnvoll).**

  

Der Quellcode in `crates/contextra-vector/src/distance.rs:28-39, 111-125` und Addendum v2 belegen: `compute_distance` (ruft `validate_vector(a)` + `validate_vector(b)` bei jedem Paarvergleich auf → `1,53 µs` vs. `179 ns` bei `768 d`) wird produktiv nirgendwo genutzt (nur in `acorn/naive_reference.rs`). Alle produktiven Pfade validieren einmal an der API-Grenze und rufen `compute_distance_trusted` auf. Real bleiben: (1) `validate_vector` nutzt eine nicht-vektorisierte early-exit-Schleife `vec.iter().all(|x| x.is_finite())` (`~0,9 ns/Elem`); (2) Cosine (`174 ns` bei `768 d`) ist `~1,69×` langsamer als Dot (`103 ns`) — L2-Normalisierung beim Insert spart ~`40 %` Distanzkosten.

  

#### 2. Wurzelursache

`distance_bench` vergleicht eine unbenutzte, doppelt validierende Referenzfunktion gegen den produktiven `trusted`-Kernel; zugleich fehlen branchlose SIMD-Finite-Prüfung, statische Typgrenzen (`FiniteSlice`/`UnitVec`) sowie Vorab-Normalisierung für Cosine-Vektoren.

  

#### 3. Stand der Technik

1. **Alexis King (2019),** **_Parse, don't validate_** — `https://lexi-lambda.github.io/blog/2019/11/05/parse-don-t-validate/` _(Sekundärquelle)_: Verschiebt Validierung an die Systemgrenze und verankert Invarianten im Typsystem.
    
2. **Eli Bendersky (2026),** **_Rusty thoughts on "Parse, don't validate"_** — `https://eli.thegreenplace.net/2026/rusty-thoughts-on-parse-dont-validate/` _(Sekundärquelle)_: Zero-Cost-Newtype-Muster in idiomatischem Rust.
    
3. **Rust API Guidelines (****`C-NEWTYPE`****,** **`C-VALIDATE`****)** — `https://rust-lang.github.io/api-guidelines/type-safety.html` _(Primärquelle)_: Empfiehlt Newtypes mit privatem Feld und Smart-Konstruktor (`try_new`).
    
4. **Rust** **`std::arch`** **Intrinsics & IEEE-754 Exponentenmaske (Rust 1.87–1.89)** — `https://doc.rust-lang.org/std/arch/index.html` & `https://github.com/sebastian-software/ferrisma/blob/main/docs/adr/0020-kernel-crate-and-isa-dispatch.md` _(Primär-/Sekundärquelle)_: Nicht-endliche `f32`-Werte (NaN/±Inf) sind exakt durch `(bits & 0x7F80_0000) == 0x7F80_0000` charakterisiert, was eine branchlose SIMD-Bitmasken-Akkumulation ohne Abbruchzweig erlaubt.
    
5. **BGE-M3 Embedding-Normalisierung** — `https://github.com/Fulton-Engineering-Services/bge-m3-embedding-server/blob/main/docs/bge-m3-model.md` _(Sekundärquelle)_: Für L2-Einheitsvektoren sind Cosine-Ähnlichkeit und inneres Produkt mathematisch identisch.
    

#### 4. Lösungsoptionen

|**Option**|**Mechanismus**|**Kosten Validierung (`768 d`)**|**Cosine-Speedup**|**Auswirkung API-Budget (`pub fn`)**|
|---|---|---|---|---|
|**O1: Nur Benchmark bereinigen + branchlose SIMD-****`is_all_finite`**|Bitmaske `0x7F80_0000` in `contextra-simd`; `compute_distance` intern (`pub(crate)`)|`~20–35 ns` (geschätzt; statt `~700 ns`)|`0 %`|`-1 pub fn`|
|**O2: O1 +** **`FiniteSlice<'a>`** **& Vorab-L2-Normalisierung beim Insert**|Typisierte Grenze + einmalige Normalisierung für `DistanceMetric::Cosine` → Suchpfad nutzt reines `DotProduct`|`~20–35 ns`|**`+40 %`** (`174 → 103 ns` bei `f32`, plus kein `sqrt()` in SQ8)|Neutral / `-1 pub fn`|
|**O3: Normalisierung erst bei Query-Zeit**|Speichert unnormalisierte Vektoren, berechnet Norm bei jeder Suche|`~20–35 ns`|`0 %` (behält `sqrt()` pro Datenbankvektor)|Neutral|

#### 5. Empfehlung und Rust-Design

**Empfehlung: Option O2.** In `contextra-simd` wird ein branchloser SIMD-Kernel `is_all_finite` ergänzt (`_mm256_and_si256` mit `0x7F80_0000`, `_mm256_cmpeq_epi32`, Akkumulation mit `_mm256_or_si256`, ein `_mm256_testz_si256` am Ende; auf NEON analog `vandq_u32` + `vceqq_u32` + `vorrq_u32`). `crates/contextra-vector/src/distance.rs` kapselt das Ergebnis in `FiniteSlice<'a>`, normalisiert bei `DistanceMetric::Cosine` einmalig beim Insert (lehnt Nullvektoren mit `InvalidInput` ab) und macht das ungenutzte `compute_distance` `pub(crate)`.

  

```rust
// crates/contextra-vector/src/distance.rs (Ring 0, Safe)
#[repr(transparent)]
pub struct FiniteSlice<'a>(&'a [f32]);

impl<'a> FiniteSlice<'a> {
    pub fn try_new(raw: &'a [f32]) -> Result<Self> {
        if contextra_simd::is_all_finite(raw) {
            Ok(Self(raw))
        } else {
            Err(VectorError::InvalidInput("NaN or Infinity detected in vector".into()))
        }
    }
    #[inline]
    pub fn as_slice(&self) -> &'a [f32] { self.0 }
}
```

**Konfidenz:** **Sehr hoch**. _Was die Empfehlung ändern würde:_ Nur falls Kunden für `DistanceMetric::Cosine` exakt unnormalisierte Originalvektoren bei `get_raw_vector` zurückfordern — dann bleibt der Original-`f32` unverändert im Value-Log und nur die abgeleitete SQ8-/Index-Repräsentation wird L2-normalisiert.

  

#### 6. Verifikationsplan

Property-/Edge-Case-Tests für `is_all_finite` (`0.0`, `-0.0`, Subnormals, `±INF`, qNaN/sNaN an jedem Offset `0..385`), Miri-Prüfung für Scalar, Criterion-Nachweis `validate_vector(768 d) ≤ 40 ns`.

  

#### 7. Aufwand, Risiko und Abhängigkeiten

- **Aufwand:** 0,5 PW.
    
- **Risiko:** Sehr niedrig.
    
- **Abhängigkeiten:** Verstärkt P06 (kein `sqrt()` im SQ8-Cosine) und P20 (`pub fn`-Reduktion).
    

---

### P13 – I/O-Strategie: `O_DIRECT` + S3-FIFO vs. Page-Cache vs. `RWF_DONTCACHE`

> **Status: Teilbehoben.** `SstableReader` liest per `O_DIRECT` (`B-546`, `9a5bb4323`). Offen: Kalt-/Warm-Matrix mit `RWF_DONTCACHE`, QD4 und S3-FIFO-Vergleich (`EXP-3`, `B-1064`).

#### 1. Diagnose-Prüfung

**Status (HEAD `9ffe4f13b`): Teilbehoben.** Die ursprünglich entdeckte Lücke (kein `O_DIRECT` im Lesepfad) ist mit `B-546` behoben; offen sind die Messmatrix und Cache-Strategie (`EXP-3`).

  

In `sys_bench` wurden `buffered_fadvise_point_read_4k` (`1,03 µs`) und `buffered_fadvise_rerank_30x4k` (`30,9 µs`) mit **warmem Page-Cache** gemessen, während `o_direct_point_read_4k` (`103 µs`) und `o_direct_rerank_30x4k` (`3,11 ms`) echte NVMe-QD1-Zugriffe darstellten — der `100×`-Faktor ist ein reiner Warm-vs.-Cold-Vergleich. **Status im HEAD (Teilbehoben):** `SstableReader` öffnet seit `B-546` (`9a5bb4323`, `D-196`) standardmäßig per `O_DIRECT` (`crates/contextra-store/src/sstable/reader.rs:253-290`, `DirectReadFile` in `io_seam/real_fs.rs:254`). `mmap` ist nur bei ausdrücklichem Wunsch aktiv; ein gepuffertes `pread` bleibt Fallback für `tmpfs` und Testdateisysteme. Offen bleibt, dass der Kaltpfad nicht gegen eine Kalt-/Warm-Matrix mit `RWF_DONTCACHE` und QD4 gemessen ist (`EXP-3`, `B-1064`). Der `30 × 4 KiB`-Rerank im Kaltpfad (`3,11 ms` auf NVMe seriell) bleibt als Schätzwert zu bewerten.

  

#### 2. Wurzelursache

Format 8 betreibt Double Buffering (OS Page-Cache + ungetesteter S3-FIFO-Cache ohne `O_DIRECT`), während die SPEC-Entscheidung D-196 bislang weder auf Kaltcache gegen `RWF_DONTCACHE` vermessen wurde noch eine parallele Batch-I/O-Strategie (`QD4`) gegen serielle `30 × 103 µs`-Rerank-Latenz enthält.

  

#### 3. Stand der Technik

1. **Crotty, Leis & Pavlo (CIDR 2022) —** **_Are You Sure You Want to Use MMAP in Your DBMS?_** — `https://db.cs.cmu.edu/papers/2022/p13-crotty.pdf` _(Primärquelle)_: Belegt experimentell die vier Kernprobleme von `mmap` (fehlende Flush-Kontrolle, unvorhersehbare Page-Fault-Stalls, `SIGBUS` statt Fehlerbehandlung, teure TLB-Shootdowns). _Was daraus folgt:_ Das `mmap`-Verbot (D-196) ist voll gerechtfertigt.
    
2. **Umbra (Neumann & Freitag, CIDR 2020) & LeanStore (Leis et al., ICDE 2018)** — `https://db.in.tum.de/~freitag/papers/p29-neumann-cidr20.pdf` _(Primärquelle)_: Zeigen die Überlegenheit kontrollierter Userspace-Buffer-Pools mit `O_DIRECT` unter RAM-Druck.
    
3. **Jens Axboe / Linux 6.14** **`RWF_DONTCACHE`** **(Uncached Buffered I/O, LWN Dez 2024 / Phoronix 2025)** — `https://lwn.net/Articles/1000617/` & `https://www.phoronix.com/news/Uncached-Buffered-IO-Linux-6.14` _(Primär-/Sekundärquelle)_: Per-I/O-Flag für `preadv2`/`pwritev2` (ext4, XFS, btrfs ab Linux 6.14); verwirft neu erzeugte Page-Cache-Folios sofort nach I/O-Abschluss ohne `O_DIRECT`-Alignment-Zwang und ohne Orin-UMA-Cache-Aufblähung.
    
4. **S3-FIFO (Yang et al., SOSP '23) & SIEVE (Zhang et al., NSDI '24)** — `https://www.cs.cmu.edu/~rvinayak/papers/s3-fifo-sosp-2023-fifo-queues-are-all-you-need-for-cache-eviction.pdf` & `https://www.usenix.org/system/files/nsdi24-zhang-yazhuo.pdf` _(Primärquellen)_: S3-FIFO reduziert Miss-Ratios auf Web/KV-Traces um bis zu 72 % ggü. LRU; für Contextras Block-Cache-Traces steht der Vergleich S3-FIFO vs. SIEVE vs. CLOCK aber noch aus (siehe CTX-03-Vorbehalt).
    
5. **ScyllaDB / Seastar (****`O_DIRECT`** **+ Internal Cache) & Direct I/O Monograph (2026)** — `https://www.scylladb.com/2024/01/08/inside-scylladbs-internal-cache/` & `https://primitives.pub/databases/monographs/direct-io-bypassing-os-cache` _(Primär-/Sekundärquelle)_: `O_DIRECT` verhindert Double Buffering und Page-Cache-Pollution durch Compaction (lebenswichtig auf Jetson Orin UMA!).
    
6. **LWN.net (2024) —** **_Dropping the page cache for filesystems_** **(Brauner/Kara/Chinner)** — `https://lwn.net/Articles/977486/` _(Primär-Bericht)_: **Wichtiger DSGVO-Befund:** `unlink` und `posix_fadvise(DONTNEED)` trennen Seiten vom Inode, **nullen aber den DRAM-Inhalt der Page-Cache-Seiten nicht!** Nur `O_DIRECT` (mit `ZeroizeOnDrop` im Userspace) oder Encryption-at-Rest (Page-Cache enthält nur Chiffretext) verhindert Klartext-Residuen im Kernel-RAM!
    
7. **Docker Seccomp &** **`io_uring`** **Hardening** — `https://docs.docker.com/engine/security/seccomp/` & `https://www.systemshardening.com/articles/linux/io-uring-hardening/` _(Primär-/Sekundärquelle)_: `io_uring` wird in Containern/RHEL/Android standardmäßig blockiert und ist daher als Default-Kern-I/O ungeeignet.
    

#### 4. Lösungsoptionen

|**Option**|**Mechanismus**|**Kalt-Read (4K / 30×4K)**|**Warm-Hit**|**RAM-Kontrolle (Orin UMA / R0)**|**DSGVO-DRAM-Schutz**|**Komplexität**|**Eignung R0 / R2 / R1**|
|---|---|---|---|---|---|---|---|
|**O1: Gepuffertes** **`pread`** **+** **`fadvise(DONTNEED)`** **+ cgroup-v2**|OS Page-Cache ohne eigenen Cache|`~100 µs` / `~3 ms` (QD1)|`~1 µs`|**Schlecht** (Library kann keine cgroup erzwingen)|Nur mit Encryption-at-Rest|Sehr niedrig|Ungeeignet für Embedded-R2-UMA|
|**O2:** **`O_DIRECT`** **für versiegelte Dateien + S3-FIFO-Cache (64** **`CachePadded`** **Shards) + QD4-Rerank-Batching +** **`RWF_DONTCACHE`** **für Scans/Compaction**|Versiegelte Segmente via `O_DIRECT` in `BudgetLedger`-Cache (mit `ZeroizeOnDrop` bei Eviction); Rerank liest Cache-Misses offset-sortiert parallel (`QD4`); Compaction nutzt `RWF_DONTCACHE` (≥ 6.14) mit Fallback `fadvise`|`~105 µs` / **`0,8–1,2 ms`** (QD4 NVMe)|**`~0,3–0,6 µs`** (ohne Syscall!)|**Exakt (****`≤ 0,88×`****, 0 Double Buffering)**|**Maximal** (0 Klartext im Page-Cache)|Mittel|R0 / R2 / R1: **optimal**|
|**O3:** **`io_uring`** **+** **`O_DIRECT`** **+ Registered Buffers (SQPOLL)**|30 Rerank-Reads in 1 Syscall|`~95 µs` / **`0,35–0,5 ms`**|`~0,3 µs`|Exakt|Maximal|Hoch (Seccomp-Blockade, SQPOLL verbrennt 1 CPU-Kern auf R0!)|**Verworfen als Default** (höchstens optionales R1-Feature)|

#### 5. Empfehlung und Rust-Design

**Empfehlung: Option O2 (****`O_DIRECT`** **+ Userspace-S3-FIFO-Cache + offset-sortiertes QD4-Rerank-Batching +** **`RWF_DONTCACHE`****-Probe ab Linux 6.14 für Streaming-Pfade;** **`mmap`** **bleibt verboten,** **`io_uring`** **bleibt aus dem Default-Kern draußen).** Für `L1`-Schnellabrufe (`≤ 20 ms`) erfolgt die Suche rein im RAM auf SQ8 + BM25 ohne Disk-Rerank; für `L2`-Deliberation (`≤ 100 ms`) holt der Reranker nur echte S3-FIFO-Misses sortiert nach `(segment_id, offset)` über `4` parallele `pread`-Worker (`~0,8–1,2 ms` auf NVMe, `~4–8 ms` auf eMMC). `BlockSource::open` (`sstable/reader.rs:206-224`) bindet `contextra_sys::direct_io::open_direct_readonly` mit `EINVAL`-Fallback für `tmpfs` an; `contextra-sys` ergänzt eine einmalige Runtime-Probe für `preadv2(..., RWF_DONTCACHE)` (Linux ≥ 6.14, Fallback `posix_fadvise(POSIX_FADV_DONTNEED)` bei `EINVAL`/`EOPNOTSUPP`).

  

**Konfidenz:** **Hoch** für R2 (Orin UMA) und R1; **Mittel** für R0 eMMC. _Was die Empfehlung ändern würde:_ Zeigt **Experiment E3** auf R0 eMMC, dass `O_DIRECT` QD4 keinen Vorteil gegenüber `RWF_DONTCACHE` bringt oder `O_DIRECT` wegen unaligned Kleinstblöcken in Format 8 zu hohe Read-Amp erzeugt, wird `O_DIRECT` auf R0 erst mit den 4-KiB-aligned Format-9-Segmenten aktiviert.

  

#### 6. Verifikationsplan

**Experiment E3** (`cold_io_matrix`, Abschnitt 5) auf R0/R2/R1 mit geleertem Page-Cache (`drop_caches = 3` / `fadvise(DONTNEED)`) + `/proc/meminfo Cached`-Protokollierung; A/B-Eviction-Trace (S3-FIFO vs. SIEVE vs. CLOCK) auf realen 100k-Query-Traces. Akzeptanz: Warm-Hit `≤ 1,0 µs`; Kalt-Rerank `30×4K ≤ 1,5 ms` (R1/R2), `≤ 10 ms` (R0); Page-Cache-Wachstum bei 100k-Compaction `≤ 4 MiB`.

  

#### 7. Aufwand, Risiko und Abhängigkeiten

- **Aufwand:** 2,5 PW (1,0 PW `O_DIRECT` + Aligned-Slab-Pool; 0,5 PW `RWF_DONTCACHE`-Probe; 0,5 PW QD4-Rerank; 0,5 PW Kaltcache-Matrix & Eviction-Trace).
    
- **Risiko:** Mittel (in Format 9 durch 4-KiB-Segment-Alignment strukturell sauber gelöst).
    
- **Abhängigkeiten:** Essentiell für P02, P04, P07 (0 Double Buffering) und P19 (Kaltcache-Benchmarks).
    

---

### P14 – Concurrency-Skalierung, `rayon`-in-`tokio`, Lock-Contention

> **Status: Teilbehoben.** `BlockCache`-Shards und `BudgetLedger` sind mit 128-Byte-Padding versehen (`9af012a9d`, `B-545`). Offen: die `rayon`-Kopplung in `contextra-engine` (`crates/contextra-engine/src/compute_pool.rs`) und die Lock-Contention-Messung (`B-50b`).

#### 1. Diagnose-Prüfung

**Status: Bestätigt (gering–mittel auf 4C/8T-Laptop, aber kritisch für Tail-Latenz auf 1–2-Kern-Edge/Micro-Profilen).**

  

Auf 4C/8T skaliert `engine_core_bench` ordentlich (`720 µs` bei 1 Caller = `1.389 QPS` → `3,40 ms/Caller` bei 16 Callern = `4.706 QPS`, `3,39×` Durchsatz); `storebench` misst `3,22 ms` (1T) vs. `11,90 ms` (8T, p99 `18,56 ms`) und `load_p99.9 = 7,022 ms` unter Schreiblast. Im Code (`crates/contextra-engine/src/collection/mod.rs:430-480`, `engine.rs:125-139`) schachtelt `CollectionHandle::search` jedoch `tokio::task::spawn_blocking` mit dem globalen `rayon::join` (`B-50b` für einen begrenzten `ComputePool` mit `L1_PERMITS`/`L2_PERMITS` ist offen) — auf 1–2 Kernen (R0/Micro, Edge) führt dies zu Thread-Oversubscription. Zusätzlich liegen in `crates/contextra-store/src/sstable/block_cache.rs:14-25` 64 `RwLock`-Shards und in `crates/contextra-store/src/budget.rs:13-21` fünf heiße `AtomicU64`-Zähler ungepolstert nebeneinander (False Sharing).

  

#### 2. Wurzelursache

Die unkoordinierte Kombination von Tokio-Blocking-Pool und globalem Rayon-Pool führt auf kernlimitierten Systemen zu Oversubscription und Scheduler-Jitter, während ungetrennte L1-/L2-Such-Permits sowie fehlendes 128-Byte-Cache-Line-Padding für Cache-Shards und `BudgetLedger`-Atomics vermeidbare Tail-Latenz unter Parallellast erzeugen.

  

#### 3. Stand der Technik

1. **Alice Ryhl (Tokio Maintainer, Dez 2020) —** **_Async: What is blocking?_** — `https://ryhl.io/blog/async-what-is-blocking/` _(Primärquelle)_: Kanonisches Muster `rayon::spawn` + `tokio::sync::oneshot` statt `spawn_blocking` für CPU-Lasten; `10–100 µs`-Yield-Regel auf Tokio-Workern.
    
2. **PostHog Engineering (2025/2026) —** **_Untangling Rayon and Tokio_** — `https://posthog.com/blog/untangling-rayon-and-tokio` _(Sekundär / Produktions-Fallstudie)_: Belegt p99-Spikes bis 2,5 s durch gleichzeitige Default-Threadpools unter CPU-Caps; gelöst durch explizite Thread-Budgetierung + dedizierten Rayon-Pool + `oneshot`.
    
3. **Crossbeam** **`CachePadded`** **(128 B Alignment auf** **`x86_64`** **und** **`aarch64`****)** — `https://docs.rs/crossbeam/latest/crossbeam/utils/struct.CachePadded.html` & `https://timmastny.com/blog/false-sharing/` _(Primär-/Sekundärquelle)_: Verhindert False Sharing über 128-Byte-L2-Prefetch-Paare und zwischen ARM big.LITTLE-Clustern.
    
4. **Linux Capacity-Aware Scheduling & ARM EAS (****`SD_ASYM_CPUCAPACITY`****)** — `https://docs.kernel.org/scheduler/sched-capacity.html` & `https://developer.arm.com/dev2/tools-and-software/eas-mainline-and-scheduling` _(Primärquellen)_: Auf heterogenen ARM-SoCs verhindert Kern-Pinning das Abdriften von L1-Suchen auf langsame LITTLE-Kerne.
    
5. **AWS Graviton Rust Guide (****`outline-atomics`** **/ Armv8.1 LSE)** — `https://github.com/aws/aws-graviton-getting-started/blob/main/rust.md` _(Primärquelle)_: Armv8.1-LSE-Atomics (Standard in Rust ≥ 1.57) reduzieren Atomic-Contention auf ARM64 (z. B. Orin NX Cortex-A78AE) um bis zu eine Größenordnung.
    
6. **S3-FIFO (SOSP '23, lock-freier 2-Bit-Hit-Zähler)** — `https://www.cs.cmu.edu/~rvinayak/papers/s3-fifo-sosp-2023-fifo-queues-are-all-you-need-for-cache-eviction.pdf` _(Primärquelle)_: Erlaubt reine Read-Lock-Hits ohne Queue-Umordnung.
    

#### 4. Lösungsoptionen

|**Option**|**Mechanismus**|**p99.9 unter Schreiblast**|**Verhalten auf 1–2 Kernen (R0/R2)**|**Komplexität**|**Eignung R0 / R2 / R1**|
|---|---|---|---|---|---|
|**O1: Dedizierter** **`ComputePool`** **(****`1`****/****`2`****/****`N`** **Threads) +** **`L1_PERMITS`****/****`L2_PERMITS`** **+** **`oneshot`** **+** **`CachePadded`** **Shards/Ledger**|Kein globaler Rayon-Pool, kein `spawn_blocking` für Suche; 1-Thread-Pfad (`Micro`) führt Vektor & Text direkt sequenziell ohne `rayon::join` aus|**`2–4 ms`** (statt `7,0 ms`)|**Optimal** (0 Oversubscription, L1-Isolation)|Niedrig–Mittel|R0 / R2 / R1: **optimal**|
|**O2: Zweite Tokio-CPU-Runtime (InfluxDB/DataFusion-Muster)**|Eigene Tokio-Runtime für CPU-Jobs|`2–4 ms`|Gut, aber `rayon`-Parallel-Iteratoren für HNSW-Build fehlen|Mittel|Schwächer für datenparallelen Index-Bau|
|**O3: Nur** **`search_slots`****-Tuning ohne Pool-Split**|Reduziert parallele `spawn_blocking`-Tasks|`4–6 ms`|Schlecht (globales `rayon` oversubscribiert weiter, keine L1/L2-Trennung)|Sehr niedrig|Unzureichend für Physical AI|

#### 5. Empfehlung und Rust-Design

**Empfehlung: Option O1 (****`B-50b`** **/ D-198 / D-204).**

  

```rust
// crates/contextra-engine/src/compute_pool.rs (Ring 3, #![forbid(unsafe_code)])
pub struct ComputePool {
    pool: rayon::ThreadPool,
    threads: usize, // Micro: 1, Edge/Regulated: <= 2, Standard: available_parallelism
    l1_permits: Arc<tokio::sync::Semaphore>,
    l2_permits: Arc<tokio::sync::Semaphore>,
}

impl ComputePool {
    pub async fn run<F, R>(&self, class: LatencyClass, f: F) -> Result<R>
    where
        F: FnOnce() -> Result<R> + Send + 'static,
        R: Send + 'static,
    {
        let sem = match class {
            LatencyClass::L1Fast => Arc::clone(&self.l1_permits),
            LatencyClass::L2Deliberate => Arc::clone(&self.l2_permits),
        };
        let _permit = sem.acquire_owned().await.map_err(|_| ContextraError::Closed)?;
        let (tx, rx) = tokio::sync::oneshot::channel();
        self.pool.spawn(move || { let _ = tx.send(f()); });
        rx.await.map_err(|_| ContextraError::Closed)?
    }
}
```

Auf 1-Kern-Profilen (`self.threads == 1`) umgeht `run_signals_parallel` `rayon::join` komplett; `S3FifoCacheBackend`-Shards (`sstable/block_cache.rs:21`) und `BudgetLedger`-Zähler (`budget.rs:13-21`) werden in `crossbeam_utils::CachePadded` (128 B Alignment) gepolstert.

  

**Konfidenz:** **Sehr hoch**. _Was die Empfehlung ändern würde:_ Keine grundsätzliche Änderung; lediglich die optimale Aufteilung zwischen `L1_PERMITS` und `L2_PERMITS` sollte auf 2-Kern-R0/R2-Boards unter Mischlast feinjustiert werden.

  

#### 6. Verifikationsplan

`storebench` unter Schreiblast (`25 Docs/s` + 8 Reader): `load_p99.9 ≤ 4,5 ms` (4C NVMe), `0` Anfragen `> 20 ms`; L1-vs.-L2-Fairness-Test (16 parallele L2-Queries verzögern L1 um `< 2 ms`); `block_cache_bench` (32T, Swap-frei) `CV < 5 %` + `perf c2c` ohne False-Sharing-Hotspots.

  

#### 7. Aufwand, Risiko und Abhängigkeiten

- **Aufwand:** 1,0 PW.
    
- **Risiko:** Niedrig.
    
- **Abhängigkeiten:** Genutzt von P05 (Batch-HNSW-Build), P17 (L1/L2-Isolation) und P07 (weniger Threads/Arenen).
    

---

### P15 – Range-Scan und Zero-Copy-Lesepfad gegen `redb`

> **Status: Offen.** Der Range-Scan liefert weiterhin `Vec<KvPair>` (`crates/contextra-store/src/engine/memory_only.rs:213`, `:237`, `:257`; `tenant_codec.rs:144`). Offen: `B-549` (Format 8) und `B-530` (Format 9).

#### 1. Diagnose-Prüfung

**Status: Bestätigt (****`redb_comparative_bench`****;** **`competitive_kv`** **war wegen 8.589 Swap-Seiten INVALID).**

  

In `crates/contextra-store/benches/redb_comparative_bench.rs:304-409` liegt Contextra bei 500-Key-Range-Scans bei `119 µs` gegenüber `redb` `80 µs` (Zero-Copy) und `162 µs` (kopiert), während Contextra bei Random Reads (`1,28 µs` vs. `1,71 µs`) und Sequential Writes (`437 ms` vs. `587 ms`) bereits schneller ist. Der Code in `crates/contextra-store/src/sstable/cursor.rs:61-72, 132-169` (`next_raw`, `load_next_block`) und `crates/contextra-store/src/lsm/scan.rs:111-121` belegt die Ursache der `39 µs`-Differenz: `LsmStorage::scan` materialisiert alle Treffer in einen `Vec<(Bytes, Bytes)>` mit zwei atomaren `Bytes::slice`-Refcount-Operationen pro Eintrag, und `SstableCursor` lädt Blöcke einzeln ohne sequenziellen Prefetch und ohne Prefix-Kompression mit Restart-Punkten.

  

#### 2. Wurzelursache

Die Materialisierung einer allokierenden `Vec<(Bytes, Bytes)>`-Seite mit atomarem Refcounting je Eintrag plus fehlendes Auto-Readahead und fehlende Prefix-Kompression verursachen ~`40–50 µs`vermeidbaren CPU- und Cache-Overhead gegenüber`redb`s leihenden Page-Referenzen.

  

#### 3. Stand der Technik

1. **Rust GATs Stabilization (****`LendingIterator`****, Okt 2022)** — `https://blog.rust-lang.org/2022/10/28/gats-stabilization/` _(Primärquelle)_: Ermöglicht leihende Zero-Copy-Cursor (`Option<(&[u8], &[u8])>`) direkt in den gepinnten Cache-Block.
    
2. **RocksDB** **`BlockBasedTable`** **(Prefix Compression + Restart Interval 16) & Iterator Auto-Readahead (****`8 → 256 KiB`****)** — `https://github.com/facebook/rocksdb/wiki/Rocksdb-BlockBasedTable-Format/413416ac52479003471652f4ef1df6aedd8b77e4` & `https://github.com/facebook/rocksdb/wiki/Iterator/e91fea5a2a7d31cdab95cd4ae8c291cab6576ea6` _(Primärquellen)_: Halbiert Blockgrößen bei präfix-reichen Schlüsseln und reduziert Kalt-I/Os bei sequenziellen Scans drastisch.
    
3. **`redb`** **Zero-Copy B+Tree (****`AccessGuard<'a>`****)** — `https://docs.rs/redb/latest/redb/` _(Primärquelle)_: Belegt durch den Direktvergleich (`80 µs` vs. `162 µs` kopiert), dass Vermeiden von Allokationen den Hauptanteil ausmacht.
    
4. **Fjall** **`byteview`** **(Feb 2025 / 2026)** — `https://fjall-rs.github.io/` _(Primärquelle)_: Inlinet kurze Schlüssel ohne Heap-Allokation und vermeidet `Arc`-Atomics.
    
5. **LMDB** **`mdb_cursor_get`** — `https://docs.rs/lmdb-master-sys/latest/lmdb_master_sys/fn.mdb_cursor_get.html` _(Primärquelle)_: Klassische Referenz für Zero-Copy-Cursor-Iteration.
    

#### 4. Lösungsoptionen

|**Option**|**Mechanismus**|**Range-Scan 500 Keys (Ziel `≤ 80 µs`)**|**Block-Effizienz**|**Format-Bruch?**|**Komplexität**|
|---|---|---|---|---|---|
|**O1: Leihender** **`BorrowingCursor`** **+ Upper-Bound-Pruning + Auto-Readahead**|Hält aktuelles Block-Handle im Cursor, liefert `(&[u8], &[u8])` mit 0 Allokationen / 0 `Arc`-Clones; exponentielles Readahead ab Block 2|**`55–75 µs`** (schlägt `redb` `80 µs`)|Unverändert|**Nein**|Niedrig|
|**O2: O1 + Prefix-Kompression mit Restart-Punkten (****`interval = 16`****) in Format 9**|Zusätzlich Prefix-Delta-Kodierung für strukturierte Keys (`t:..:c:..:g:..`) + 4-KiB-Block-Layout|**`40–60 µs`**|**`-40 bis -55 %`** Key-Block-Volumen|Ja (Teil von Format 9)|Mittel|
|**O3:** **`redb`** **direkt als Key-Index-Backend (Hybrid P02-O3)**|Nutzt `redb`-B+Tree-Cursor direkt|`~80 µs`|Hoch (B+Tree)|Ja (Hybrid)|Mittel|

#### 5. Empfehlung und Rust-Design

**Empfehlung: Option O1 sofort auf Format 8 (schließt die Lücke zu** **`redb`** **ohne Formatbruch) und Option O2 (Prefix-Kompression + 16er-Restart-Punkte) in den Format-9-Key-Runs.**

  

```rust
// crates/contextra-store/src/sstable/cursor.rs & kern9/cursor.rs (Ring 1, Safe)
pub trait BorrowingCursor {
    /// Leihende Zero-Copy-Iteration direkt in den gepinnten Cache-Block (0 Allokationen).
    fn advance(&mut self) -> Result<Option<(&[u8], &[u8])>>;
    fn seek(&mut self, key: &[u8]) -> Result<()>;
}
```

**Konfidenz:** **Hoch** (durch `redb`s eigenen `80 µs` vs. `162 µs`-Abstand direkt gestützt). _Was die Empfehlung ändern würde:_ Bei Multi-Run-Merge-Scans über ≥ 5 SSTables kann das Heap-Merging dominieren; dort bringt die Begrenzung auf max. 4 Delta-Runs + 1 Basis in Format 9 den restlichen Gewinn.

  

#### 6. Verifikationsplan

Swap-freie Wiederholung von `redb_comparative_bench` und `competitive_kv` (5 Läufe, P19): `contextra_store_range_scan_borrowed ≤ 80 µs`; `CountingAlloc` weist **`0`** **Heap-Allokationen** während des 500-Key-Scans im warmen Block-Cache nach.

  

#### 7. Aufwand, Risiko und Abhängigkeiten

- **Aufwand:** 1,0 PW für O1; +1,0 PW für O2 in Format 9.
    
- **Risiko:** Niedrig.
    
- **Abhängigkeiten:** Profitiert von P13 (`O_DIRECT`-Readahead) und P19 (Swap-freie Messungen).
    

---

### P16 – Hybrid-Retrieval-Qualität ungemessen (Echte Embeddings, Fusion, Kalibrierung)

> **Status: Offen.** Die Retrieval-Qualität ist ungemessen. `EXP-6` (`german_hybrid_eval`) existiert nur als Spezifikation (`benchmarks/contextra-bench/BACKLOG.md`). Offen: `B-715`, `B-710`, `B-1069`; die Lizenzpolicy ist verbindlich.

#### 1. Diagnose-Prüfung

**Status: Bestätigt als kritische Messlücke.**

  

Alle skalierten Benchmarks (`r1_measure`, `scale-100k`, `harness_ann_synthetisch`) arbeiten mit **Zufallsvektoren**; Szenario B (Cross-Encoder) wurde wegen `Capability unsupported: onnx-reranker` übersprungen; `storebench` testet nur 320 Paraphrasen (`Recall@10 = 0,9719` vs. SQLite `0,9688`, `+0,003` unter Signifikanzschwelle `+0,02`). Im Code (`crates/contextra-engine/src/search/fusion.rs:8-18`) stehen `RRF_K = 60.0`, `DEFAULT_VECTOR_WEIGHT = 1.0`, `DEFAULT_TEXT_WEIGHT = 0.65`, `DEFAULT_TERTIARY_WEIGHT = 0.35`, während `calibration/{platt,isotonic,conformal}.rs` und `dibud.rs` zwar kompiliert, laut `crates/contextra-engine/BACKLOG.md` (`B-710`) aber noch **nicht in die Suchpipeline verdrahtet** sind.

  

#### 2. Wurzelursache

Die Test- und Benchmark-Infrastruktur nutzt mangels Offline-Embedding-Fixtures ausschließlich synthetische Zufallsvektoren und Kleinkorpora, sodass weder echte deutsche Retrieval-Qualität (nDCG@10), noch Quantisierungsverluste (SQ8/4-Bit), noch Fusionsstrategien (RRF vs. Convex Combination) oder die Kalibrierungs-Pipeline (`ECE ≤ 0,05`, `AUROC ≥ 0,80`) empirisch validiert sind.

  

#### 3. Stand der Technik

1. **BGE-M3 (Chen et al., ACL 2024 Findings / arXiv:2402.03216v5 Dez 2025, MIT)** — `https://arxiv.org/abs/2402.03216` & `https://aclanthology.org/2024.findings-acl.137/` _(Primärquelle)_: `568M` Parameter, `1024 d`, `8.192` Tokens Kontext, 100+ Sprachen, Dense + Sparse + Multi-Vector; erzielt `57,59` nDCG@10 auf MIRACL-de. _(Einzel-Hardware-Benchmark ONNX INT8: ~`30 ms_ _`CPU auf Ryzen 7 7800X3D / ~`__7 ms` GPU auf RTX 4080 SUPER)._
    
2. **Deutsche Embedding-Vergleiche (Stand Sept–Nov 2026: Qwen3-Embedding, Nomic v2 MoE, E5, Jina v3/v5)** — `https://wz-it.com/en/blog/best-embedding-models-german/`, `https://christophkind.de/blog/embedding-modelle-deutsch-vergleich`, `https://arxiv.org/abs/2502.07972`, `https://jina.ai/de/news/jina-embeddings-v3-a-frontier-multilingual-embedding-model/` _(Primär-/Sekundärquellen, MTEB-Datenstand Sept 2026)_:
    
    - **Kritische Lizenz-Falle:** `jina-embeddings-v3` und `jina-v5` stehen unter **CC-BY-NC 4.0** (nicht-kommerziell!) — für Contextra B2B ausgeschlossen.
        
    - **MIRACL-de (nDCG@10):** `Qwen3-Embedding-4B` (`62,98`, Apache-2.0, `2,5 GB`), `BGE-M3` (`57,59`, MIT, `1,2 GB`), `Qwen3-Embedding-0.6B` (`54,21`, Apache-2.0, Matryoshka, `< 1,3 GB`), `multilingual-e5-large-instruct` (`43,37`, MIT — schwach auf Deutsch trotz hohem MMTEB-Schnitt!). Für sehr kleine CPUs bleiben `multilingual-e5-small` (`118M`, `384 d`, MIT, `512` Tokens, `47,80` auf RTEB-deu) und `nomic-embed-text-v2-moe` (`305M` aktiv, Matryoshka `256–768 d`, `512` Tokens, Open Source).
        
3. **Vespa Embedding- & Quantisierungs-Studie (2025/2026)** — `https://blog.vespa.ai/embedding-tradeoffs-quantified/` _(Hersteller-Benchmark)_: CPU-INT8-Modellgewichte laufen `2,7–3,4×` schneller bei `94–98 %` Qualität (E5-small-v2 INT8 `2,5 ms` auf Graviton3); 1-Bit-Quantisierung ist stark modellabhängig (`GTE ModernBERT` `98 %` vs. `E5-small` nur `87 %` auf NanoBEIR); Hybrid-Retrieval liefert `+3 bis +5` Prozentpunkte nDCG@10 über rein semantischer Suche.
    
4. **Cormack et al. (SIGIR '09) vs. Bruch, Gai & Ingber (ACM TOIS 2023, arXiv:2210.11934)** — `https://research.google/pubs/reciprocal-rank-fusion-outperforms-condorcet-and-individual-rank-learning-methods/` & `https://arxiv.org/abs/2210.11934` _(Primärquellen)_: RRF (`k = 60`) ist ein robuster Zero-Shot-Default, aber **Convex Combination (****`α · norm(dense) + (1-α) · norm(bm25)`****) schlägt RRF In-Domain und Out-of-Domain konsistent**, sobald `α` auf ~`50–100` Paaren kalibriert wird.
    
5. **PLAID / ColBERTv2 (CIKM '22) & ColBERT-serve (ECIR '25)** — `https://arxiv.org/pdf/2205.09707` & `https://www.antoniomallia.it/uploads/ECIR25c.pdf` _(Primärquellen)_: Selbst mit 2-Bit-Residualkompression (`34,25 B/Token`) benötigen `100k Chunks × 120 Tokens` **`389 MiB`** (2-Bit) bzw. **`206 MiB`** (1-Bit) — Voll-PLAID sprengt Micro (`128 MiB`) und Edge (`512 MiB`) und taugt nur als Stage-2-Reranker auf Top-50-Kandidaten!
    
6. **Evaluationssätze & Kalibrierung:** GermanQuAD & GermanDPR (arXiv:2104.12741), MIRACL-de (TACL 2023), BEIR (NeurIPS 2021), MMTEB (ICLR 2025); ECE (Guo et al., ICML 2017), Platt vs. Isotonic/PAVA (Niculescu-Mizil & Caruana, ICML 2005), Split-Conformal-Prediction (Angelopoulos & Bates, arXiv:2107.07511).
    

#### 4. Lösungsoptionen

|**Option**|**Embedding-Stack (R0 / R2 / R1)**|**Fusion & Rerank**|**Kalibrierung & Abstention**|**RAM-Budget**|**Qualität (erwartet)**|
|---|---|---|---|---|---|
|**O1: Nur RRF (****`k=60`****) ohne Kalibrierung +** **`e5-small`**|`e5-small` überall|Festes RRF|Keine|Minimal|Verfehlt SPEC (`ECE ≤ 0,05`), `512`-Token-Grenze|
|**O2: Profil-gestaffelte Apache/MIT-Modelle + RRF-Default &** **`FusionMode::Convex`** **+ Rohfeature-Platt/PAVA + Split-Conformal**|**R0:** `multilingual-e5-small` (INT8, `384 d`) / `nomic-v2` (`256 d` MRL); **R2:** `Qwen3-0.6B` (`512 d` MRL) / `BGE-M3` (`1024 d` SQ8); **R1:** `BGE-M3` / `Qwen3-4B` (kein Jina wegen CC-BY-NC!)|Zero-Shot: RRF (`k=60`); kalibriert (`≥100` Labels): **Convex Combination**; optional Top-30 ONNX-Reranker nur in L2/Standard|**Platt** (`< 500` Labels) / **PAVA** (`≥ 1.000` Labels) streng auf **Rohsignal-Features** (nie RRF!) + **Split-Conformal** `τ_abstain`|**100 % im Budget**|**Optimal:** `+3–5 Pp` Hybrid-Lift, `ECE ≤ 0,05`, `AUROC ≥ 0,80`|
|**O3: Voll-PLAID Multi-Vector-Index + Cross-Encoder**|`BGE-M3` Multi-Vector (`128 d`/Token)|PLAID + Cross-Encoder|Platt auf MaxSim|**Sprengt R0 & R2** (`389 MiB` bei 100k Chunks)|Höchste Qualität, aber nur im `Standard`-Server-Profil tragbar|

#### 5. Empfehlung und Rust-Design

**Empfehlung: Option O2 (Offline-Evaluations-Suite auf GermanQuAD + MIRACL-de + BEIR, Verdrahtung von** **`calibration/*`** **in** **`CollectionHandle::search`** **(****`B-710`****) und** **`FusionMode::Convex`** **neben RRF).** RRF-Ränge liegen unabhängig von der tatsächlichen Trefferqualität stets im schmalen Band `0,016–0,033` und sind daher grundsätzlich nicht kalibrierbar — die Kalibrierung rechnet ausschließlich auf Rohsignal-Features. Eine Umstellung der RRF-Gewichte gemäß D-206 (`0,65` Text / `0,35` Vektor) erfolgt **erst** nach statistisch signifikantem Nachweis in Experiment E6 (`N ≥ 500` gepaarte Anfragen, 95-%-BCa-CI + Benjamini-Hochberg).

  

```rust
// crates/contextra-engine/src/search/calibration/features.rs (Ring 3, Zero-Panic)
#[derive(Debug, Clone, Copy)]
pub struct RetrievalConfidenceFeatures {
    pub dense_top1_cos: f32,    // [-1.0, 1.0]
    pub dense_margin_1_2: f32,  // top1 - top2
    pub bm25_top1_norm: f32,    // bm25_top1 / (bm25_top1 + 10.0) in [0, 1)
    pub signal_agreement: f32,  // Überlappung Top-5 zwischen Dense und BM25
}

pub enum FusionMode {
    WeightedRrf { k: f64, w_vec: f64, w_text: f64 },
    /// Bruch et al. (ACM TOIS 2023): alpha * norm_vec + (1 - alpha) * norm_text
    ConvexCombination { alpha: f64, bm25_scale: f64 },
}
```

**Konfidenz:** **Hoch** für Methodik, Lizenz-Ausschluss (Jina NC) und PLAID-RAM-Grenze; **Mittel** für die optimalen Gewichte/Modelle auf kundenspezifischen Robotik-Fachtexten. _Was die Empfehlung ändern würde:_ Experiment E6 entscheidet empirisch über `α` (Convex) bzw. RRF-Gewichte und darüber, ob `Qwen3-0.6B` (512 d MRL) auf R2 `BGE-M3` bei halbem Speicher schlägt.

  

#### 6. Verifikationsplan

**Experiment E6** (`german_hybrid_eval.py`, Abschnitt 5) auf GermanQuAD (`2.044` Queries), MIRACL-de, BEIR-Subsets und 200 Abstention-Negativfragen: `ΔnDCG@10 ≥ +0,03` (Hybrid vs. Einzelsignal, gepaarter Bootstrap), Quantisierungsverlust `ΔnDCG@10 ≤ 0,005` nach Top-3k-Rescoring, `ECE ≤ 0,05` (15 Bins), `AUROC ≥ 0,80`.

  

#### 7. Aufwand, Risiko und Abhängigkeiten

- **Aufwand:** 2,5 PW (1,0 PW Offline-Eval-Suite + Vektor-Fixtures; 1,0 PW Verdrahtung `FusionMode::Convex` + Rohfeature-Kalibrierung/Split-Conformal; 0,5 PW optionaler ONNX-Reranker-Adapter).
    
- **Risiko:** Niedrig.
    
- **Abhängigkeiten:** Liefert reale Embeddings für P05, P06 und P19.
    

---

### P17 – Physical-AI-Echtzeit: Tail-Latenz, Jitter, `mlock`, Schreibpfad P0

> **Status: Offen.** Im Code gibt es keinen `mlock`-Vault und keine `rtrb`- oder `try_observe`-Implementierung; `mlock` taucht nur als Konstante in `crates/contextra-types/src/constants.rs` auf. Offen: `B-202`, `B-46`, `B-1070` (`EXP-7`).

#### 1. Diagnose-Prüfung

**Status: Bestätigt (wichtige Code-Lücke verifiziert: weder** **`mlock`****-Vault** **`B-202`** **noch** **`try_observe`** **`B-46`** **sind am HEAD implementiert!).**

  

Die Messlage (`fsync`-Append p99 `30,88 ms`, Thermik `94,2 °C`, `RLIMIT_MEMLOCK = 8 MiB`, Search `p99.9 = 7,02 ms`) trifft auf zwei noch offene Kernbausteine: `crates/contextra-sys/src/memory.rs` fragt bislang nur physischen Gesamtspeicher ab, während der `mlock`-Vault (`B-202`, `crates/contextra-sys/BACKLOG.md:14, 30-31`) ebenso noch nicht gebaut ist wie der lock-freie P0-Ingest-Ringpuffer `try_observe` (`B-46`/`B-47e`, `crates/contextra/BACKLOG.md`). Positiv bestätigt im Code ist der kooperative Anytime-Fristpfad (`find_paths_stoppable_deadline_stride`: `22,0 µs` vs. `399 µs` voll).

  

#### 2. Wurzelursache

Auf einem nicht-isolierten Linux-Kernel ohne Trennung von RT-Regelkreiskernen und Housekeeping-Kernen, ohne vorallokierte lock-freie Ingest-Brücke und ohne feingranulares `mlock`-Schlüsselmanagement (innerhalb des `8 MiB`-`RLIMIT_MEMLOCK`) übertragen sich `fdatasync`-Stalls, `kswapd`/Page-Faults, DVFS-Taktwechsel und Heap-Allokationen als unvorhersehbarer Millisekunden-Jitter in zeitkritische Robotik-Pfade.

  

#### 3. Stand der Technik

1. **Linux 6.12 Mainline** **`PREEMPT_RT`****,** **`cyclictest`** **&** **`rtla timerlat`** **(Bootlin, 2024/2025)** — `https://bootlin.com/blog/linux-real-time-performance-enabling-preempt_rt-and-investigating-latency-spikes/` & `https://www.bitshift-dynamics.com/en/blog/real-time-linux-preempt-rt/` _(Sekundär / Praxismessung)_: `CONFIG_PREEMPT_RT=y` ist seit Linux 6.12 Mainline für `x86_64` und `ARM64` (`58–95 µs` Max-Latenz unter Last auf 6-Core-Systemen). Wichtiges Praxis-Beispiel: `rtla timerlat` entlarvte auf einem i.MX8QM einen **`1,17 ms`****-Spike** durch `rtc_set_time`-SMC-Firmware-Calls! _Was daraus folgt:_ Jitter muss unter Volllast mit `cyclictest` + `rtla timerlat` auf den Ziel-SoCs gemessen werden.
    
2. **Linux** **`SCHED_DEADLINE`** **& CPU Isolation (****`isolcpus=managed_irq`****,** **`nohz_full`****,** **`irqaffinity`****,** **`rcu_nocbs`****)** — `https://www.kernel.org/doc/html/v6.9/scheduler/sched-deadline.html` & `https://docs.kernel.org/admin-guide/cpu-isolation.html` _(Primärquellen)_: Isoliert L0-Regelkreiskerne physisch von OS-Ticks, IRQs und Contextra-Threads.
    
3. **ROS 2 Echtzeit-Design,** **`mlockall`** **& Lock-Free RT Bridge (****`cactus-rt`****)** — `https://design.ros2.org/articles/realtime_background.html`, `https://ros-realtime.github.io/ros2-realtime-examples/minimal_memory_lock/`, `https://robocloud-dashboard.vercel.app/learn/blog/real-time-ros2-thread-lock-free-bridge-cactus-rt` _(Primär-/Sekundärquellen)_: 1-kHz-RT-Loops berühren niemals Disk-I/O, Allokatoren oder Mutexe, sondern schreiben in vorallokierte lock-freie Ringpuffer; bei `mlockall` müssen Thread-Stacks (Linux-Default `8 MiB` pro Thread!) verkleinert und vorgefaultet werden.
    
4. **Linux** **`mlock(2)`****/****`mlockall(2)`** **(****`RLIMIT_MEMLOCK`****,** **`CAP_IPC_LOCK`****) &** **`sync_file_range(2)`** — `https://man7.org/linux/man-pages/man2/mlock.2.html` & `https://man7.org/linux/man-pages/man2/sync_file_range.2.html` _(Primärquellen)_: Gezieltes `mlock` für Schlüssel/Scratchpad (`≤ 512 KiB`) passt problemlos in `RLIMIT_MEMLOCK = 8 MiB`; `sync_file_range(SYNC_FILE_RANGE_WRITE)` taugt **niemals** für Durability, aber zur Glättung großer Writebacks (wo `O_DIRECT` nicht greift).
    
5. **LMAX Disruptor (Thompson et al., 2011) &** **`rtrb`** **(Wait-Free SPSC Ring Buffer in Rust)** — `https://lmax-exchange.github.io/disruptor/disruptor.html` & `https://crates.io/crates/rtrb/0.3.3` _(Primärquellen)_: Vorallokierte, cache-line-gepolsterte Ringpuffer liefern allokationsfreie Sub-Mikrosekunden-Übergaben (`< 1 µs`, weit unter `100 µs` p99.9).
    
6. **NVIDIA Jetson Orin NX (JetPack 6 / L4T R36.4, PREEMPT_RT + NVMe + UMA)** — `https://forums.developer.nvidia.com/t/testing-the-rt-kernel-and-troubleshooting-rt-kernel-package-dependencies-on-orin-nx-8gb-jetpack-6-2-l4t-36-4/333802` & `https://forums.developer.nvidia.com/t/orin-nano-dev-kit-rt-kernel-ota-on-r36-4-w-jetpack-6-1and-nvme-ssd/319735` _(Sekundär / Entwickler-Praxis)_: Erfordert `nvpmodel -m 0` + `jetson_clocks` gegen DVFS-Jitter, eigenen RT-Kernel-Build bei NVMe-Rootfs sowie strenge RAM-Begrenzung wegen CPU/GPU-Unified-Memory (UMA).
    

#### 4. Lösungsoptionen

|**Option**|**Mechanismus**|**`try_observe` p99.9**|**Schutz gegen `fdatasync`-Jitter**|**`mlock` bei `8 MiB` RLIMIT**|**Komplexität**|**Eignung R0 / R2 / R1**|
|---|---|---|---|---|---|---|
|**O1:** **`tokio::mpsc`** **+ prozessweites** **`mlockall(MCL_CURRENT)`**|Async-Ingest + gesamter Prozess gepinnt|`0,5–5 ms` (Allokation + Wakeup)|Schlecht|**Scheitert fail-closed** (`65 MiB > 8 MiB`)|Niedrig|**Ungeeignet**|
|**O2: Viersäulen-Topologie + selektives** **`mlock`****-Vault + vorallokierter wait-freier Ring (****`rtrb`****-Stripes + P0-Coalescing) + Housekeeping-CPU-Pinning**|Key-Vault pinnt gezielt `≤ 512 KiB` (`mlock` + `MADV_DONTDUMP`); optionales RT-`mlockall` getrennt mit `CAP_IPC_LOCK`; `try_observe` komplett allokations-/lock-frei; alle Store-/Compute-Threads auf Housekeeping-Kernen|**`≤ 10–30 µs`** (`0` Allokationen)|**100 % isoliert** (`fdatasync` nie auf RT-Kern)|**Immer grün** (`≤ 512 KiB ≪ 8 MiB`)|Mittel|R0 / R2 / R1: **optimal**|
|**O3:** **`SCHED_DEADLINE`** **für gesamten Contextra-Prozess + HugeTLB**|Echtzeit-Scheduling auch auf I/O-Threads + 2-MiB-Hugepages|Unkalkulierbar bei `fdatasync`-Blockade|Riskant (Prioritätsinversion bei Kernel-I/O)|Schlecht (`2 MiB`-Hugepage-Granularität frisst `8 MiB`-Limit auf)|Hoch|**Verworfen** (`SCHED_DEADLINE` gehört nur auf L0-Regelkreis, nicht auf DB-I/O!)|

#### 5. Empfehlung und Rust-Design

**Empfehlung: Option O2 (strikte Viersäulen-Echtzeit-Topologie gemäß SPEC §8.1 / D-198 / D-204 mit harter RT-Grenze zwischen L0-Regelkreis und Housekeeping-Kernen).**

  

Die Architektur trennt die vier Säulen physisch über CPU-Affinität (`isolcpus=managed_irq,<rt_cores> nohz_full=<rt_cores> irqaffinity=<hk_cores> rcu_nocbs=<rt_cores>`) und einen vorallokierten, lock-freien Ringpuffer als einzige Schnittstelle:

  

|**Säule / Zone**|**CPU-Zuordnung**|**Erlaubte Primitiven**|**Harte Verbote**|**Aufgabe & Budget**|
|---|---|---|---|---|
|**Säule 1: L0 Steuerebene**|Isolierte RT-Kerne (`PREEMPT_RT`, `SCHED_FIFO`/`SCHED_DEADLINE`)|Nur Roboter-Regelkreis + wait-freies `try_observe`|**Kein Contextra-Code im Regelkreis (****`INV-ROB-1`****)**, kein `malloc`, kein `Mutex`, kein `fdatasync`, kein `tokio`|`≤ 1 ms` Regelkreis; `try_observe` `p99.9 ≤ 50 µs`|
|**Brücke: Preallocated Ringpuffer**|Shared Lock-Free Cache-Padded Speicher (`8 MiB` am `BudgetLedger`)|Vorallokierte `1 KiB`-Slots (`rtrb`-SPSC-Stripes je RT-Producer) + fixe Open-Addressing-P0-Coalescing-Tabelle|Keine Laufzeit-Allokation; kein Blockieren (`INV-ROB-2`)|`50 %` reserviert für P0-Coalescing je `(source_id, event_code)`, bei Sättigung sofort `CTX_ERR_P0_OVERFLOW` (`INV-ROB-9`); `50 %` P1–P3|
|**Säule 2: Tokio I/O Runtime**|Housekeeping-Kerne (`ContextraBuilder::pin_housekeeping_cpus`)|Async API, MCP/HTTP-Adapter, Hydration|Keine langen CPU-Loops (`≤ 100 µs` zwischen `.await`)|Entkoppelt Netzwerk/IPC von CPU & Disk|
|**Säule 3:** **`ComputePool`**|Housekeeping-Kerne (`Micro: 1`, `Edge/Regulated: ≤ 2`)|Eigener Rayon-Pool mit getrennten `L1_PERMITS` / `L2_PERMITS` + `DeadlineGuard` alle 64 Schritte|Kein globaler Rayon-Pool, kein Disk-Sync|`L1 ≤ 20 ms`, `L2 ≤ 100 ms`, Anytime-Abbruch|
|**Säule 4: Sync Store Threads**|Housekeeping-Kerne (2 OS-Threads: Commit + Wartung)|`O_DIRECT`, `pwritev2(RWF_DSYNC)`, FADE-Relocation, I/O-Drossel (`8 / 32 MiB/s`)|Niemals auf RT-Kernen; kein `tokio`|Durabler Commit & unterbrechbare Wartung (`INV-ROB-6`)|

Parallel wird der selektive `mlock`-Vault (`crates/contextra-sys/src/vault.rs`, `B-202`) wiederhergestellt: Im Compliance-/Regulated-Profil sperrt `LockedRegion::new(len)` ausschließlich DEKs, KEKs und `ClmScratchpad` (`≤ 512 KiB`, passt sicher in `RLIMIT_MEMLOCK = 8 MiB`) per `libc::mlock` + `madvise(MADV_DONTDUMP)` + `ZeroizeOnDrop`. Prozessweites `mlockall(MCL_CURRENT | MCL_FUTURE)` bleibt ein explizites Deployment-Opt-in (`CAP_IPC_LOCK` + reduzierte Thread-Stacks `512 KiB`).

  

**Konfidenz:** **Hoch**. _Was die Empfehlung ändern würde:_ Sollte `rtla timerlat` auf einem konkreten R0-/R2-Board Firmware-/SMC-Spikes (wie den `1,17 ms`-RTC-Spike auf i.MX8QM) zeigen, muss die OS-/BSP-Konfiguration (z. B. RTC-Sync-Entkopplung, NVMe-IRQ-Pinning) außerhalb von Contextra nachgeschärft werden.

  

#### 6. Verifikationsplan

**Experiment E7** (`rt_jitter_probe.sh`, Abschnitt 5): 1-Stunden-`cyclictest -m -S -p 80 --policy=fifo` auf isolierten RT-Kernen unter Contextra-Dauerlast (Ingest + Search + Erase) auf Housekeeping-Kernen + `rtla timerlat -a 200`; Akzeptanz `Max Latency ≤ 150 µs` (R2) / `≤ 250 µs` (R0), `0` Page-Faults im RT-Thread. `CountingAlloc` auf `100.000` `try_observe`-Aufrufen: **`0`** **Heap-Allokationen**, `p99.9 ≤ 50 µs`. `mlock`-Vault unter `ulimit -l 8192` grün (`VmLck` in `/proc/self/status`), unter `ulimit -l 64` fail-closed.

  

#### 7. Aufwand, Risiko und Abhängigkeiten

- **Aufwand:** 2,5 PW (0,5 PW `mlock`-Vault `B-202`; 1,5 PW wait-freier `try_observe`-Ring + P0-Coalescing `B-46`; 0,5 PW CPU-Affinitäts-API + `cyclictest`/`rtla`-Harness).
    
- **Risiko:** Mittel (BSP-/Hardware-Jitter auf echten Boards erst mit E7 quantifiziert).
    
- **Abhängigkeiten:** Hängt von P03 (kein Prezero-Stall), P13 (`O_DIRECT`) und P14 (`ComputePool`) ab.
    

---

### P18 – Verifikationsarchitektur: Loom-Attrappen, Miri-Timeout, TSan-Fehler, DST

> **Status: Teilbehoben.** Die Attrappe `loom_erasure` ist entfernt (Testkit: `fe6f36292`, `B-902`; Store-Variante `loom_erasure_gate.rs`: `ef3fb9071`). Im Store verbleiben `loom_gate` (3 Tests, `GateModel` → produktiver Gate-Code), `loom_budget` (1) und `loom_sync_facade` (1). Offen: Loom für `LsmStorage`/`actor.rs` (`B-714`) und die Miri-Partition (`B-542`).

#### 1. Diagnose-Prüfung

**Status: Bestätigt + Präzisiert (wichtige Korrektur bei** **`loom__store`****; exakte Ursachen bei TSan und Miri am Code lokalisiert).**

  

1. **`loom__testkit`** **(****`crates/contextra-testkit/tests/loom_erasure.rs`****):** Echte Attrappe — importiert keinen Produktionscode und modelliert die Regeln nur abstrakt.
    
2. **`loom__store`** **(Präzisierung!):** Alle vier Loom-Dateien in `crates/contextra-store/tests/` (`loom_budget.rs`, `loom_gate.rs`, `loom_sync_facade.rs`, `txn/loom_snapshot_registry.rs`) importieren echten Produktionscode (`BudgetLedger`, `GateModel` → `StoreGate`, `sync`, `SnapshotRegistry`/`TxBuffer`). Die Einstufung als `ATTRAPPE` durch `tools/bench/bench_all.py:1753` war ein Regex-False-Positive auf die lokale Hilfsstruktur `struct FsModel` in `loom_gate.rs:105`. Der **echte strukturelle Mangel** liegt in `crates/contextra-store/src/lib.rs:42-70`: `lsm`, `manifest`, `compaction` und `erasure` sind unter `#[cfg(not(contextra_loom))]` komplett ausgeblendet, weil sie an `tokio` hängen!
    
3. **`miri__store__sb`** **(TIMEOUT 20 min) &** **`miri__store__tb`** **(PARTIAL):** `crates/contextra-sys/src/durability.rs:89` (`raw_os_sync_file`) ruft `libc::fsync`/`fdatasync` auf, was Miri auf nicht-file-backed FDs abbricht; zudem laufen unskalierte Store-Tests (tausende Iterationen) im Miri-Interpreter in das 20-Minuten-Limit.
    
4. **`san__tsan__store`** **(****`crates/contextra-store/tests/stress/chaos_power_cut.rs:31-48`****):** `get_chaos_writer_bin()` parst den Cargo-Profilnamen aus dem Pfad von `std::env::current_exe()` und ruft `cargo build --example chaos_writer --profile <dir>` auf — unter TSan (`-Zbuild-std`) ist `<dir>` der Hash `b01ac59838ebdade`, was mit `profile is not defined` scheitert.
    
5. **`contextra-ingest`****-Fuzzer (8 Targets FAIL) &** **`contextra-adapt`** **(0 Tests):** Fehlende `[package.metadata]\ncargo-fuzz = true` in `crates/contextra-ingest/fuzz/Cargo.toml` () bzw. feature-gated Tests in `contextra-adapt` ohne `--all-features` ().
    

#### 2. Wurzelursache

Die `tokio`-Kopplung im Speicherkern schließt LSM, Manifest und Compaction von Loom, Miri und deterministischer Simulation aus; flankiert wird dies durch fragile Test-Harnesses (Subprozess-`cargo build` unter TSan, reale `fsync`-Aufrufe und unskalierte Schleifen unter Miri, Regex-basierte Attrappen-Heuristik und fehlende Fuzz-Metadaten).

  

#### 3. Stand der Technik

1. **`loom`** **(v0.7.3) & AWS** **`shuttle`** **(****`PctScheduler`****,** **`ReplayScheduler`****)** — `https://docs.rs/loom/latest/loom/`, `https://github.com/tokio-rs/loom`, `https://github.com/awslabs/shuttle`, `https://crates.io/crates/shuttle-schedulers` _(Primärquellen)_: Loom prüft 2-Thread-Protokolle erschöpfend (`cfg(loom)`-Shims), explodiert aber ab ≥ 3 Threads; **Shuttle** ergänzt Loom für 3–4+ Threads mittels _Probabilistic Concurrency Testing_ (`PctScheduler`) und deterministischem Replay.
    
2. **FoundationDB DST (SIGMOD '21), TigerBeetle Protocol-Aware DST / VOPR (Aug 2026) & Martin Fowler DST** — `https://www.foundationdb.org/files/fdb-paper.pdf`, `https://tigerbeetle.com/blog/2026-08-20-protocol-aware-dst`, `https://martinfowler.com/articles/deterministic-simulation-testing.html`, `https://pierrezemb.fr/posts/learn-about-dst/` _(Primär-/Sekundärquellen)_: Deterministische Einzelprozess-Simulation von Produktionscode gegen simulierte Zeit, Disk-Reordering, Torn-Writes, `EIO` und `ENOSPC` samt internen Speicher-Checksummen (_Inside-Out Protocol-Aware DST_).
    
3. **Miri (Rust UB Interpreter,** **`cfg!(miri)`****-Skalierung, Stacked/Tree Borrows)** — `https://github.com/rust-lang/miri` & `https://www.ralfj.de/blog/2020/09/28/miri.html` _(Primärquellen)_: Miri prüft `unsafe`-Code und In-Memory-VFS-Pfade deterministisch mit `if cfg!(miri) { 16 } else { 2_000 }`; OS-`fsync` gehört abstrahiert in den VFS-Port.
    
4. **Kani Model Checker for Rust (ASE '26, arXiv:2607.01504) & Verus (SOSP '24)** — `https://arxiv.org/html/2607.01504v1` & `https://www.chajed.io/papers/verus:sosp2024.pdf` _(Primärquellen)_: Kani beweist bit-präzise Panic-Freiheit und Format-Invarianten für binäre Parser und Superblock-Logik in Sekunden (produktiv in AWS Firecracker und `s2n-quic`); Verus adressiert unbeschränkte Zustandsmaschinen-Beweise bei höherem Spezifikationsaufwand.
    
5. **LazyFS (PVLDB '24), Linux** **`dm-log-writes`** **&** **`cargo-mutants`** — `https://github.com/dsrhaslab/lazyfs`, `https://docs.kernel.org/admin-guide/device-mapper/log-writes.html`, `https://mutants.rs/output.html` _(Primärquellen)_: Verifizieren Page-Cache-Verlust (LazyFS), Block-Layer-Reordering bis `REQ_FUA`/`REQ_PREFLUSH` (`dm-log-writes`) und Teststärke (`cargo-mutants`).
    

#### 4. Lösungsoptionen

|**Option**|**Mechanismus**|**Produktions-Abdeckung**|**CI-Laufzeit**|**Aufwand**|
|---|---|---|---|---|
|**O1: Nur Reparatur der 4 roten Verifikations-Schritte**|`chaos_writer` per `current_exe()`-Self-Dispatch (kein Sub-`cargo`); Miri gegen `InMemoryVfs` + `cfg!(miri)`; `loom_erasure` durch echte `StoreGate`-Tests ersetzen; Fuzz-Metadata + `adapt --all-features`|Mittel (LSM bleibt ohne Loom/DST)|`< 15 min`|1,0 PW|
|**O2: O1 + Shuttle + Protocol-Aware DST (auf** **`CrashVfs`****) + Kani für Parser/Superblock +** **`dm-log-writes`****/LazyFS**|Ergänzt O1 um 4-Thread-Shuttle-Tests, einen VOPR-artigen DST-Runner für Format 9 (`CrashVfs` + `ManualClock` + `SeededRng`), Kani-Harnesses für WAL/Superblock sowie `dm-log-writes`/LazyFS-Nightly|**Maximal** (echte Concurrency, UB, Crash-Reordering & Parser-Panic-Freiheit)|PR `< 12 min`; Nightly `~45 min`|3,0 PW|
|**O3: Vollständige formale Verifikation des Stores in Verus**|Beweis des gesamten Speicherkerns mit SMT-Annotationen|Maximal theoretisch|Sehr lang|`> 20 PW` (unverhältnismäßig)|

#### 5. Empfehlung und Rust-Design

**Empfehlung: Option O2 (O1 sofort in Welle 1; Shuttle, Kani, VOPR-DST und** **`dm-log-writes`****/LazyFS in Welle 3 auf dem synchronen Format-9-Kern).** Konkret in Welle 1: (1) `chaos_power_cut.rs:31-48` startet den Kindprozess über `std::env::current_exe()` + Umgebungsvariable (`CHAOS_CHILD=1`, exakt wie `ISOLATED_CHILD_ENV` in `redb_operation_sequence.rs:888`) statt über `Command::new("cargo build")` — funktioniert unter TSan, ASan und `-Zbuild-std`; (2) Miri-Store-Tests laufen gegen `InMemoryVfs` (0 `libc::fsync`-Aufrufe) mit `cfg!(miri)`-skalierten Schleifen; (3) `contextra-testkit/tests/loom_erasure.rs` wird gelöscht und durch echte Produktions-Loom-Tests gegen `StoreGate` + `ConsistentSnapshot` (P09) ersetzt, und die Regex in `bench_all.py:1753` prüft semantisch auf Produktions-Importe statt auf den Hilfsnamen `FsModel`. In Welle 3 werden Kani-Proof-Harnesses für `MFW5`-/Format-9-Superblock-Decoder und der VOPR-DST-Runner auf `CrashVfs` aktiviert.

  

**Konfidenz:** **Sehr hoch**. _Was die Empfehlung ändern würde:_ Sollte Format 8 wider Erwarten dauerhaft bleiben (mit `tokio`), müsste für `tokio`-gesteuerte DST-Tests zusätzlich `madsim`/`turmoil` eingebunden werden; der Wechsel auf den synchronen Format-9-Kern macht dies überflüssig.

  

#### 6. Verifikationsplan

`loom__store`/`engine`/`vector`: 100 % echte Produktions-Typen, 0 Attrappen; `miri__store__sb`/`tb`: `< 3 min`, 0 UB, 0 Timeouts; `san__tsan__store`: 100 % grün; `27/27` Fuzz-Targets starten sauber; `cargo kani` (Nightly): `≥ 6` Proof-Harnesses `VERIFIED`; `cargo-mutants` auf `contextra-crypto` & `erasure`/`wal`: `≥ 85 %` gekillte Mutanten; VOPR-DST: `10.000` Seeds/Nacht, 0 Invariantenverletzungen.

  

#### 7. Aufwand, Risiko und Abhängigkeiten

- **Aufwand:** 3,0 PW (1,0 PW O1 in Welle 1; 2,0 PW Shuttle + Kani + VOPR-DST + `dm-log-writes`/LazyFS in Welle 3).
    
- **Risiko:** Niedrig.
    
- **Abhängigkeiten:** Format 9 (P02) ohne `tokio` schaltet die volle DST- und Loom-Tiefe frei.
    

---

### P19 – Messmethodik und Referenzhardware

> **Status: Teilbehoben.** Messhygiene-Werkzeuge existieren (`tools/bench/bench_lib/hygiene.py`, `tools/cc/iso.sh`). Offen: die vollständige Messhygiene-Regelung und das Gate (`B-1071`).

#### 1. Diagnose-Prüfung

**Status: Bestätigt.**

  

Die Rohdaten in `evidence/bench-20261217T164344Z-f9e595156/env.txt` und `summary.md` belegen alle Mängel: `competitive_kv` hat `12` INVALID-Messungen (`8.589` Swap-Seiten, `447` Major Faults bei `750 MiB` belegtem Swap); `8` weitere Targets sind DEGRADED; Thermik-Spitze `94,2 °C ≥ 88,0 °C`; `harness_storebench` lief nur `3`-mal (`bench_micro.py:37`); `write_all_durable_4k` zeigte `CV = 37,07 %`; es fehlen Kaltcache-Messungen (`drop_caches` nie gesetzt), echte Embeddings, ARM64/NEON, Zielhardware (`r1_confirmed = false`) und SMART/EXT_CSD-Flash-Verschleißdaten; Gesamtlaufzeit `515,7 min` für `286` Schritte (`233 PASS`, `50 FAIL`, `1 TIMEOUT`, `1 PARTIAL`, `1 INFO`, `0 SKIPPED`).

  

#### 2. Wurzelursache

Die Messungen laufen auf einem nicht-isolierten 9-GiB-Desktop-Laptop mit aktivem Swap, aktivem CPU-Boost, 3-Lauf-Kurzprofilen, warmem Page-Cache und ohne statistische Change-Point-Gates oder dedizierte R0/R2/R1-Referenzhardware.

  

#### 3. Stand der Technik

1. **Mytkowicz, Diwan, Hauswirth & Sweeney (ASPLOS '09) —** **_Producing Wrong Data Without Doing Anything Obviously Wrong!_** — `https://users.cs.northwestern.edu/~robby/courses/322-2013-spring/mytkowicz-wrong-data.pdf` _(Primärquelle)_: Zeigt systematische Messfehler `> 10 %` durch unkontrollierte Umgebungs- und Layoutfaktoren.
    
2. **Georges et al. (OOPSLA '07) & Kalibera & Jones (ISMM '13)** — `http://petertsehsun.github.io/soen691/current/papers/reasonable_benchmarking.pdf` _(Primärquelle)_: Belegt, dass `< 5` unabhängige Ausführungen statistisch unzureichend sind.
    
3. **Daly et al. (ICPE '20), Hunter (ICPE '23, arXiv:2301.03034) & Apache Otava / Nyrkiö (2025, arXiv:2505.06758)** — `https://arxiv.org/pdf/2301.03034` & `https://arxiv.org/html/2505.06758v1` _(Primärquellen)_: E-Divisive Means Change-Point Detection (deterministischer Student-t-Test) trennt echte Regressionen (`≥ 5 %`) sauber von CI-Rauschen.
    
4. **Linux Benchmark-Isolation (****`pyperf`****,** **`easyperf`****, Brendan Gregg** **`perf`****)** — `https://pyperf.readthedocs.io/en/latest/system.html`, `https://easyperf.net/blog/2019/08/02/Perf-measurement-environment-on-Linux`, `https://www.brendangregg.com/perf.html` _(Primär-/Sekundärquellen)_: `swapoff`, `governor=performance`, **Turbo-Boost AUS** (`no_turbo=1`/`cpb=0` gegen Thermik-Drosselung), CPU-Pinning (`taskset`/`cpuset`), `/dev/cpu_dma_latency=0`, `perf stat` und explizites Cache-Drop-Protokoll.
    
5. **ANN-Benchmarks, Big-ANN-Benchmarks & VIBE (2025, arXiv:2505.17810v3)** — `https://ann-benchmarks.com/`, `https://github.com/harsha-simhadri/big-ann-benchmarks`, `https://arxiv.org/html/2505.17810v3` _(Primärquellen)_: Standardisierte Recall-vs.-QPS-Evaluation auf modernen Embeddings inkl. Filtered- und Streaming-Tracks.
    
6. **GitHub Actions ARM64 Runners & Flash-Verschleiß (****`nvme-cli`** **/** **`mmc-utils`****)** — `https://blog.github.com/news-insights/product-news/arm64-on-github-actions-powering-faster-more-efficient-build-systems/`, `https://stackharbor.com/en/knowledge-base/nvme-cli-drive-health-wear-monitoring/`, `https://docs.kernel.org/driver-api/mmc/mmc-tools.html` _(Primär-/Sekundärquellen)_: Native ARM64-CI (`ubuntu-24.04-arm`) + dedizierte Hardware-SMART-/EXT_CSD-Messung.
    

#### 4. Lösungsoptionen

|**Option**|**Mechanismus**|**Messqualität (CV)**|**Zielhardware-Aussage**|**Laufzeit (PR / Nightly)**|**Aufwand**|
|---|---|---|---|---|---|
|**O1: Nur Laptop-Skript härten (****`swapoff`****,** **`no_turbo`****, 5 Läufe)**|Verbessert lokale Reproduzierbarkeit, keine Zielhardware|Lokal `CV < 5 %`|**Keine** (`r1_confirmed = false`)|~3 h lokal|0,5 PW|
|**O2: Zweistufige Pyramide (PR-CI + ARM64-Runner + 3-Board-Zielhardware-Lab mit Apache Otava & SMART/EXT_CSD)**|PR (`< 10 min`): Build/Test auf x86_64 + `ubuntu-24.04-arm`; Nightly-Lab (1× R0 Cortex-A/eMMC, 1× R2 Orin NX, 1× R1 IPC): Swap-Verbot, Boost-Lock, `fadvise(DONTNEED)`-Kaltcache, `≥ 5` Läufe, `perf stat`, SMART/EXT_CSD, Apache Otava Change-Point-Gate|**Sehr hoch (****`CV ≤ 2–3 %`****)**|**100 % (****`r0/r1/r2_confirmed = true`****)**|PR `< 10 min`; Lab `< 45 min`|1,5 PW (+ ~1.200 € Lab-Hardware)|
|**O3: Cloud-only CI (Graviton + x86-VMs)**|Virtualisierte Instanzen ohne lokale Boards|Mittel (Noisy Neighbor, virtuelles EBS)|**Unzureichend** (kein eMMC 5.1, kein Orin UMA, kein echter Power-Cut)|`< 30 min`|1,0 PW (+ laufende Cloud-Kosten)|

#### 5. Empfehlung und Rust-Design

**Empfehlung: Option O2.** In `tools/bench/bench_lib/hardware.py` wird ein fail-closed Pre-Flight-Gate ergänzt (Abbruch bei `swap_used > 0` oder `load_before > 0.25` in Benchmark-Profilen); `tools/bench/bench_micro.py:35-41` setzt `repeat = 5` als Standard (nur `smoke` bleibt bei `1`), pinnt Prozesse via `taskset` und protokolliert `perf stat`-Counter. Für echte Kaltcache-Messungen auch ohne Root-Rechte ruft `r1_measure` vor dem `open`-Timer `posix_fadvise(fd, 0, 0, POSIX_FADV_DONTNEED)` auf jede Store-Datei auf und prüft anschließend `read_bytes > 0` aus `/proc/self/io`. Die Zeitreihen-Auswertung erfolgt über **Apache Otava** (`min_magnitude = 5 %`, `max_pvalue = 0.001`). Portable Builds (Runtime-SIMD-Dispatch) bleiben Standard für CI, ergänzt um `target-cpu`-Checks auf ARM64-Runnern.

  

**Konfidenz:** **Sehr hoch**. _Was die Empfehlung ändern würde:_ Falls zunächst kein eigenes R0/R2/R1-Lab beschafft werden kann, bildet GitHub `ubuntu-24.04-arm` + ein dedizierter Bare-Metal-NVMe-Runner die Übergangsbrücke für R1/ARM64 (ersetzt jedoch R0-eMMC und Power-Cut-Tests nicht).

  

#### 6. Verifikationsplan

Kompletter R1-Referenzlauf mit `0` INVALID- und `0` DEGRADED-Schritten (`≥ 5` Läufe, `CV < 5 %`, `thermal_peak < 80 °C`); erfolgreicher ARM64-CI-Lauf mit protokolliertem NEON-`sdot`-Dispatch; Kaltcache-Nachweis `read_bytes ≥ 0,8 × disk_bytes` bei Clean Open.

  

#### 7. Aufwand, Risiko und Abhängigkeiten

- **Aufwand:** 1,5 PW (0,7 PW Welle 1 Skript-Fixes & Kaltcache; 0,8 PW Welle 3 ARM64-CI, Lab-Runner & Apache Otava).
    
- **Risiko:** Niedrig.
    
- **Abhängigkeiten:** Ermöglicht valide Abnahme für P01, P03, P04, P06, P13, P15, P16 und P17.
    

---

### P20 – Sechs Hygienefehler und API-Budget-Governance (Goodhart-Gate)

> **Status: Teilbehoben.** Laut `D-208` sind 4 von 6 Gate-Blockern erledigt (`ac0346e3b`, `0067b28bc`). Eine grep-Zählung ergibt 125 `pub fn` in `crates/contextra-vector/src`; das Budget ≤ 120 ist nicht bestätigt. Offen: `B-57`, `B-1152`, `B-357`, `B-952`.

#### 1. Diagnose-Prüfung

**Status: Bestätigt — alle 6 Defekte am exakten Quellcode verifiziert (inkl. Selbstwiderspruch in** **`r1_measure_smoke.rs`****).**

  

|**#**|**Defekt**|**Code-Anker**|**Befund**|
|---|---|---|---|
|1|Clippy D-93 `.ok()`-Verstoß|`crates/contextra-text/src/memory_index.rs:219`|`let target_raw = DocIdRaw::try_from(key.0).ok();` verwirft `Err` still statt explizitem `match`/`let Ok(...) else`.|
|2|`pub fn`-Zähl-Gate (`126 > 120`)|`crates/contextra-vector/tests/registration_gate.rs:73-99`|String-Match auf `pub fn` in `src/**/*.rs` zählt auch intern unerreichbare `pub fn` in privaten Modulen (Goodhart-Gate; blockiert 6/6 Stressläufe + ASan + TSan).|
|3|8 `ingest`-Fuzzer starten nicht|`crates/contextra-ingest/fuzz/Cargo.toml:3-22`|`[package.metadata]\ncargo-fuzz = true` fehlt (`rc = 1` nach `0,2 s`).|
|4|`r1_measure_smoke` `16 != 15`|`benchmarks/contextra-bench/tests/r1_measure_smoke.rs:28, 36` & `r1_measure.rs:282-350`|Selbstwiderspruch: Zeile 28 prüft `metrics.len() == 15`, Zeile 36 verlangt aber `pss_anon_nach_oeffnen` (die 16. Metrik!).|
|5|`csr_traversal_bench` Panic (`EntityId 0`)|`crates/contextra-graph/benches/csr_traversal_bench.rs:32` & `crates/contextra-types/src/types/domain/ids.rs:305`|`pub struct EntityId(pub u64);` erlaubt den verbotenen Zustand `0` statt `NonZeroU64`; Bench iteriert `0..n_nodes`.|
|6|`contextra-adapt` 0 Tests (`FAIL`)|`crates/contextra-adapt/Cargo.toml` & `tools/bench/bench_all.py:1423`|Alle Module feature-gated (`default = []`), sodass Standard-Testlauf 0 Tests findet und als FAIL wertet.|

#### 2. Wurzelursache

Die sechs Befunde entstehen durch unzureichende Typkodierung (`EntityId(u64)` statt `NonZeroU64`), fehlende Tooling-Metadaten (`cargo-fuzz`, Feature-Flags) sowie spröde Proxy-Zähl-Gates (`pub fn <= 120`, `metrics.len() == 15`), die Implementierungsdetails statt echter externer API-Verträge prüfen und nach Goodharts Gesetz Fehlanreize erzeugen.

  

#### 3. Stand der Technik

1. **`std::num::NonZeroU64`** **(Rust Standard-Bibliothek)** — `https://doc.rust-lang.org/core/num/type.NonZeroU64.html?search=` _(Primärquelle)_: Schließt `0` zur Compilezeit aus und ermöglicht die Niche-Optimierung (`size_of::<Option<EntityId>>() == 8 B`).
    
2. **`cargo-public-api`** **(Rustdoc JSON Public-API-Snapshot & Diff)** — `https://github.com/cargo-public-api/cargo-public-api` _(Primärquelle)_: Erfasst exakt die von außen erreichbare öffentliche API in `tests/public-api.txt` und schlägt bei jeder unbeabsichtigten API-Änderung an.
    
3. **`cargo-semver-checks`** **(Rust Project Goal 2025H2)** — `https://crates.io/crates/cargo-semver-checks` & `https://goals.rust-lang.org/2025h2/cargo-semver-checks.html` _(Primärquelle)_: Automatisches Linting auf Breaking Changes über Rustdoc JSON.
    
4. **Rust API Guidelines (****`C-NEWTYPE`****,** **`C-STRUCT-PRIVATE`****,** **`C-SEALED`****)** — `https://rust-lang.github.io/api-guidelines/checklist.html` _(Primärquelle)_: `pub(crate)` als Default und gezielte Re-Export-Fassaden statt Funktionszähler.
    
5. **`cargo-fuzz`** **Manifest-Spezifikation** — `https://fuzze.rs/blog/fuzzing-rust-end-to-end` & `https://rust-fuzz.github.io/book/cargo-fuzz/tutorial.html` _(Primär-/Sekundärquelle)_: Verlangt `[package.metadata]\ncargo-fuzz = true` im `fuzz/Cargo.toml`.
    
6. **Goodhart's Law in Engineering Metrics** — `https://codepulsehq.com/guides/goodharts-law-engineering-metrics` _(Sekundärquelle)_: Starre Proxy-Zähler fördern God-Functions statt sauberer Kapselung.
    

#### 4. Lösungsoptionen

|**Option**|**Mechanismus**|**Wurzelkorrektur aller 6 Fälle?**|**Verhindert Goodhart-Fehlanreize?**|**Aufwand**|
|---|---|---|---|---|
|**O1: Schwellen anheben (****`120 → 140`****,** **`15 → 16`****)**|**Symptombehandlung — verboten laut Auftrag!**|Nein (`EntityId(0)` bleibt darstellbar, Zähl-Gate bleibt defekt)|**Nein**|— _(verworfen)_|
|**O2: Sechs Wurzelkorrekturen +** **`pub(crate)`****-Audit +** **`cargo-public-api`** **Snapshot-Gate**|(1) `let Ok(target_raw) = DocIdRaw::try_from(key.0) else { return 0; }`; (2) `EntityId(NonZeroU64)` + `csr_traversal_bench` `1..=n_nodes`; (3) `cargo-fuzz = true` ergänzen; (4) `r1_measure_smoke` prüft vollständige Menge der Pflichtmetrik-Namen (`BTreeSet`) + bedingte Prüfung für `pss_anon_nach_oeffnen`; (5) `contextra-adapt` erhält Basis-Test + `--all-features` im Runner; (6) `contextra-vector` stuft rein interne `pub fn` auf `pub(crate)` herab und ersetzt das Zähl-Gate durch `tests/public-api.txt` (`cargo-public-api`) + `cargo-semver-checks`|**Ja (100 %)**|**Ja** (prüft echte externe API-Fläche)|0,8 PW|
|**O3: O2 + separate Facade-Crate** **`contextra-vector-api`**|Zusätzliche Wrapper-Crate für öffentliche Symbole|Ja|Ja, aber unnötiger Workspace-Crate-Overhead|1,5 PW|

#### 5. Empfehlung und Rust-Design

**Empfehlung: Option O2.**

  

```rust
// crates/contextra-types/src/types/domain/ids.rs (Illegal State Unrepresentable)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(transparent)]
pub struct EntityId(NonZeroU64);

impl EntityId {
    #[inline]
    pub const fn new(id: NonZeroU64) -> Self { Self(id) }
    #[inline]
    pub fn try_new(id: u64) -> Result<Self> {
        NonZeroU64::new(id)
            .map(Self)
            .ok_or_else(|| ContextraError::InvalidInput("EntityId 0 is reserved".into()))
    }
    #[inline]
    pub const fn inner(self) -> u64 { self.0.get() }
}

// crates/contextra-text/src/memory_index.rs:219 (explizit statt `.ok()`, D-93)
let Ok(target_raw) = DocIdRaw::try_from(key.0) else {
    return 0;
};
```

In `contextra-vector` reduziert das Herabstufen rein interner `pub fn` auf `pub(crate)` die echte öffentliche API sofort drastisch (ohne die Grenze künstlich anzuheben), und `tests/public-api.txt` (via `cargo-public-api`) friert die öffentliche Oberfläche explizit ein.

  

**Konfidenz:** **Sehr hoch**. _Was die Empfehlung ändern würde:_ Falls `cargo-public-api` wegen des Nightly-Rustdoc-JSON-Bedarfs in einer strikt Offline-CI ohne Nightly-Toolchain stört, läuft der `cargo-public-api`-Snapshot-Check im bereits vorhandenen Nightly-Deep-Job (`env.txt`: `nightly (deep): nightly`), während im Stable-PR-Gate ein echter AST-Check (`syn`) nur öffentlich re-exportierte `pub` Items prüft.

  

#### 6. Verifikationsplan

`cargo clippy --workspace --all-targets --locked -- -D warnings` und Zero-Panic-Gate: `0` Fehler; `csr_traversal_bench` läuft durch (`rc = 0`) + Compile-Fail-Test für `EntityId::new(0)`; alle 8 `ingest`-Fuzzer laufen im 30-s-Smoke-Test; `r1_measure_smoke`, `stress__vector` (inkl. ASan/TSan) und `stress__adapt` (`--all-features`) 100 % grün.

  

#### 7. Aufwand, Risiko und Abhängigkeiten

- **Aufwand:** 0,8 PW (eliminiert auf einen Schlag ~35 der 50 FAIL-Schritte).
    
- **Risiko:** Niedrig (`EntityId`-Call-Sites in `contextra-graph` und `contextra-testkit` migrieren).
    
- **Abhängigkeiten:** Unabhängig; idealer Startpunkt für Welle 1.
    

---

## 3. Querschnittsfragen

### Q1. Zielarchitektur und Entscheidungsmatrix (Härten vs. Neubau vs. Hybrid)

Eine konsistente Gesamtarchitektur — **Format 9 (D-207) mit den Präzisierungen aus P01–P18** — löst P01–P08 und P13–P15 an einer gemeinsamen Wurzel: Ein einziges Wahrheits-Log aus versiegelten Value-Log-Segmenten (`log-<id>.cseg`, `2/8/32 MiB`, vorab im Hintergrund genullt und gesynct) trägt Text, `f32`-Vektor und Metadaten gemeinsam in AEAD-geschützten Records (`Subject-DEK`/`Store-DEK`). Ein dedizierter, synchroner OS-Commit-Thread schreibt per `O_DIRECT` + `pwritev2(RWF_DSYNC)` mit dynamischem Sektor-Padding (`512 B` oder `4 KiB`) und lane-sensitivem Group Commit (`P0` sofort, `P2/P3` adaptiv) → **Geräte-WA** **`2,4–3,2×`** **(****`≤ 3,5×`****-Ziel)** und **Einzel-Commit** **`≤ 1,1×`** **Roh-****`fdatasync`**. Ein kompakter Zeigerindex (4 Delta-Runs + Basis mit Prefix-Kompression, 16er-Restart-Punkten und leihenden Zero-Copy-Cursorn `≤ 70 µs`, ohne PII-Inline-Werte `INV-INLINE-1`) sowie ein Ping-Pong-Superblock (`store.sb`, 2 × `4 KiB`-Slots, BLAKE3-256 + keyed MAC) ersetzen `MANIFEST` und `rename`-Publikation → **`B-511`** **strukturell unmöglich**. Alle Sekundärindizes (LSM-segmentiertes HNSW mit SQ8-Codes im RAM + ACORN-1, FST-Wörterbuch + Lazy-Postings, Metadata-/Vis-Snapshots) sind abgeleitete, flach serialisierte Binär-Caches (`INV-CACHE-1`, ohne `mmap`, gespeist über `O_DIRECT` + `CachePadded`-S3-FIFO + `RWF_DONTCACHE`) → **Clean Open** **`15–40 ms`** **(****`≤ 50 ms`****), Crash Open (10k Frames)** **`≤ 450 ms`** **(****`≤ 500 ms`****), RSS** **`56 MiB`** **Micro (20k) /** **`192 MiB`** **Edge (100k)**. DSGVO-Löschen kombiniert sofortiges O(1)-`Subject-DEK`-Shredding (`keys/subjects.kdb`) mit fristgebundener FADE-Relocation kleiner Segmente und doppeltem Superblock-Wechsel (`INV-DELETE-4`), während der Wegfall von `tokio` im Store volle Loom-, Shuttle-, Miri- und VOPR-DST-Verifikation freischaltet.

  

**Entscheidungsmatrix gegen die zwei Abbruchkriterien aus D-207 §1.5:**

  

|**Bewertungskriterium**|**Härten (Format 8 behalten)**|**Hybrid (Format-9 Value-Log + `redb` Zeiger-Index via `StorageBackend`)**|**Neubau (Format 9 / D-207 voll)**|
|---|---|---|---|
|**D-207 Kriterium 1:** `≥ 2` strukturelle Defekte in AB-1..AB-4?|**Ausgelöst:** `B-511` + `P08` O(N)-Erase/`scale-100k` + `tokio`-Kopplung + Doppelpersistenz|Behebt alle Defekte, erfordert aber 2-Datei-Koordination|**Behebt alle Defekte an der Wurzel**|
|**D-207 Kriterium 2:** WA (AB-5) UND Löschen (AB-6) verfehlt?|AB-5 mit `O_DIRECT` knapp lösbar (`~4,4×`), aber **AB-6 (100k Erase + 100 % Disk + O(Bytes)) strukturell verfehlt**|Erfüllt AB-5 (`2,6–3,4×`) und AB-6 (nur Hashes in `redb`, 0 PII)|**Erfüllt AB-5 (****`2,4–3,2×`****) und AB-6 sauber**|
|**Aufwand Store-Kern (PW)**|`6–9 PW` (hinterlässt `40,6k LoC` Altlast)|**`8–10 PW`** (`~7,5k LoC` + `redb`)|**`12–14 PW`** integriert (`~12,4k LoC`, löscht `41,4k LoC`)|
|**Migrationspfad**|In-Place|Feature `kern9` + Differentialtest|Feature `kern9` (Wellen 0–3, D-207 §6.1)|
|**Langfrist-Risiko**|**Hoch** (`40,6k LoC`, `B-511`, kein DST)|**Mittel** (`redb`-CoW-WA bei schlechtem Batching, externe Abhängigkeit)|**Niedrig** nach Welle 2 (volle Kontrolle über Budget, `O_DIRECT`, DST)|
|**Entscheidung**|**Nur als Welle-1-Brücke** zur Gate-Bereinigung|**Pragmatische Rückfalloption** bei `< 10 PW` Store-Budget|**Klare Zielarchitektur für Release 1.0+**|

---

### Q2. Latenz-Budget für Physical AI (R0 / R2 / R1)

Die Zielbudgets basieren auf realen Hardware-Charakteristika (`eMMC 5.1` Random-Read `~0,5–1,5 ms`, `CACHE_FLUSH` `3–15 ms`; Non-PLP-`NVMe` `fdatasync` `1,5–5 ms`, QD4-Read `~0,25 ms`; DRAM-Bandbreite R0 `6 GB/s`, R2 `102 GB/s`, R1 `40 GB/s`) und müssen durch die Experimente E1–E7 auf den Zielboards verifiziert werden:

  

|**Pfad / Operation**|**Latenzklasse**|**R0 Micro (Cortex-A55, 1 GB, eMMC) p50 / p99 / p99.9**|**R2 Edge (Jetson Orin NX, 16 GB, NVMe) p50 / p99 / p99.9**|**R1 Standard (x86_64 IPC, NVMe) p50 / p99 / p99.9**|**Architekturentscheidung**|
|---|---|---|---|---|---|
|**L0 Reflex / Regelkreis**|**L0** (`INV-ROB-1`)|**Niemals Contextra!** (`≤ 1 ms` isoliert)|**Niemals Contextra!**|**Niemals Contextra!**|Harte OS-Kern-Isolation (`isolcpus`, `PREEMPT_RT`)|
|**Beobachtung einreihen (****`try_observe`****, P0–P3)**|**RT-Brücke** (`INV-ROB-2`)|**5 / 25 / 80 µs**|**2 / 12 / 40 µs**|**1 / 10 / 30 µs**|Vorallokierter wait-freier Ringpuffer, 0 `malloc`, 0 `Mutex`, 0 `tokio`, P0-Coalescing|
|**Durabler Commit (****`submit_commit`****, P0 sofort / P2 Batch)**|**Commit-Thread**|**8 / 25 / 60 ms** (eMMC Flush)|**2,0 / 8,0 / 20 ms**|**1,5 / 6,0 / 15 ms**|Dedizierter OS-Commit-Thread, Segment-Pre-Warming, `O_DIRECT\|RWF_DSYNC`, adaptives Batching nur P2/P3|
|**Top-k Schnellabruf (SQ8 + BM25, RAM-only)**|**L1** (`≤ 20 ms`)|**2,5 / 8,0 / 15 ms** (20k Flat SQ8)|**0,6 / 2,0 / 4,5 ms** (100k Seg-HNSW)|**0,5 / 1,8 / 4,0 ms** (500k Seg-HNSW)|Eigener `L1_PERMIT` im `ComputePool`, reine RAM-SQ8/FST-Suche, `DeadlineGuard` alle 64 Schritte|
|**Top-k Volle Hybridsuche +** **`f32`****-Rerank + Hydrate**|**L2** (`≤ 100 ms`)|**12 / 35 / 70 ms** (eMMC QD4)|**2,5 / 8,0 / 18 ms**|**2,0 / 6,5 / 15 ms**|`L2_PERMIT`, offset-sortiertes QD4-`O_DIRECT`-Rerank-Batching, S3-FIFO-Cache|
|**Erase (****`CryptoShred`** **/** **`Purged`** **1 Dok.)**|**Compliance / L3**|**12 / 35 ms** (Shred) / **0,4–1,5 s** (2-MiB-Purge)|**4 / 12 ms** (Shred) / **0,1–0,5 s** (Purge)|**3 / 10 ms** (Shred) / **0,08–0,4 s** (Purge)|Subject-DEK-Ratchet synchron O(1); FADE-Rewrite unterbrechbar & I/O-gedrosselt (`8 / 32 MiB/s`)|
|**Kaltstart Clean Open (10k, Kaltcache)**|**Boot**|**60 / 110 / 150 ms**|**15 / 30 / 45 ms**|**12 / 25 / 40 ms**|Flacher Binär-Index-Cache (SQ8-Blob + FST + Metadata), kein `load_records`-Fullscan|
|**Crash-Open (10k WAL-Frames)**|**Recovery**|**0,9 / 1,3 / 1,5 s**|**250 / 400 / 480 ms**|**200 / 350 / 450 ms**|Pipelined Parallel Replay + WAL-Checkpoint-Cap (`1k–4k` Frames → Real-Crash `< 150 ms`)|

**Pfade, die niemals blockieren dürfen (****`INV-ROB-1`****,** **`INV-ROB-2`****):** (1) `ObservationHandle::try_observe` (wait-free O(1), bei P0-Sättigung sofort `CTX_ERR_P0_OVERFLOW` ohne Warten); (2) `L1`-Schnellabrufe dürfen nie auf `fdatasync`, Compaction, HNSW-Build, `erase`-Purge oder `L2`-Permits warten; (3) `Drop`-Implementierungen auf Steuerebenen-Handles dürfen niemals blockierendes I/O oder `fsync` ausführen.

  

---

### Q3. Abhängigkeitsgraph und Umsetzungsreihenfolge in 3 Wellen

Die Umsetzungsreihenfolge verläuft streng kausal (Korrektheit und valide Messbasis → Vektor- und Speicherkern-Umbau → Qualitäts-, Echtzeit- und formale Feldfreigabe). Dabei werden Überschneidungen zwischen den Einzelproblemen im Format-9-Kern _integriert_ statt doppelt implementiert, wodurch der Gesamtaufwand über alle 20 Probleme bei **`~37,0 PW`** (`~30–33 PW` im `redb`-Hybrid-Pfad) liegt:

  

1. **Welle 1 — Sofort-Stabilisierung & ehrliche Gates (Wochen 1–3,** **`7,0 PW`****):** P20 (`0,8 PW`) + P11 (`0,5 PW`) + P12 (`0,5 PW`) + P09 (`1,0 PW`) + P10 (`0,5 PW`) + P01-Messung/4K (`0,5 PW`) + P03-Bench/Pre-Warming (`0,5 PW`) + P07-`CountingAlloc`/ASan (`0,5 PW`) + P08-Fehlerprojektion/`pending`/Batch (`0,5 PW`) + P18-TSan/Miri/Loom/Fuzz (`1,0 PW`) + P19-Swap/5-Läufe/Kaltcache (`0,7 PW`). _Effekt auf Gates:_ CI-Pass-Rate steigt von `81,5 %` (`50 FAIL`) auf **`> 98 %`**; valide Zielhardware-Messwerte (E1/E2) fundieren den Go-Entscheid für Welle 2.
    
2. **Welle 2 — Leistungs- und Kern-Umbau (Wochen 4–14,** **`22,0 PW`****, parallel in 2 Spuren):** _Spur A (Vektor/Concurrency,_ _`8,0 PW`__):_ P06-O1 (`2,0 PW`) → P05 (`3,5 PW`) + P07-FlatSQ8 (`1,5 PW`) + P14 (`1,0 PW`). _Spur B (Format-9-Speicherkern integriert,_ _`14,0 PW`__):_ P02-Kern + P01-`O_DIRECT|RWF_DSYNC` + P03-Sync-Commit-Thread + P04-Index-Caches/Pipelined-Replay + P08-Subject-DEK-Ratchet/FADE + P13-`O_DIRECT`/S3-FIFO/`RWF_DONTCACHE`/QD4-Rerank + P15-Zero-Copy-Cursor/Prefix-Kompression. _Effekt auf Gates:_ Alle R1-/Edge-/Micro-Ziele (`WA ≤ 3,5×`, `Open ≤ 50 ms / 500 ms`, `Settle ≤ 10 s`, `Search p50 ≤ 1,5 ms`, `RSS < 0,88×`, `100 Erases ≤ 5 s`, Range-Scan `≤ 80 µs`) erreicht; Store schrumpft von `40,6k` auf `~12,4k LoC`.
    
3. **Welle 3 — Physical-AI-Qualität, Echtzeit & Feldfreigabe (Wochen 15–20,** **`7,8–9,3 PW`****):** P16 (`2,5 PW`) + P17 (`2,5 PW`) + P18-DST/Shuttle/Kani/`dm-log-writes` (`2,0 PW`) + P19-ARM64-CI/Lab/Otava (`0,8 PW`) + optional P06-RotSQ4 (`1,5 PW`). _Effekt auf Gates:_ Nachgewiesene deutsche Retrieval-Qualität (`ECE ≤ 0,05`, `AUROC ≥ 0,80`), verifizierter `PREEMPT_RT`-Jitter (`≤ 150–250 µs`), `1.000` Power-Cuts (`B-40`) und `r0/r1/r2_confirmed = true`.
    

---

### Q4. Konkurrenz-Check und Build-vs.-Buy-Grenze (Stand Ende 2026)

|**System**|**Lizenz**|**Reife (Ende 2026)**|**Footprint & Binary**|**Edge-/ARM64-Tauglichkeit**|**Harte Lücken ggü. Contextra-SPEC**|
|---|---|---|---|---|---|
|**SQLite + FTS5 +** **`sqlite-vec`**|Public Domain + MIT/Apache-2.0|SQLite: sehr hoch; `sqlite-vec`: Pre-1.0 (`v0.1.x`), nur Brute-Force|Sehr klein (`9,4 MiB` RSS, `~1 MB`)|Sehr gut (C, 0 Deps)|**2 Byte-Residuen nach Löschen (****`storebench`****)**, kein ANN-Index (`> 100k` zu langsam), kein Subject-DEK-CryptoShred, `3×` langsamerer durabler Write (`121` vs. `353 Docs/s`), C-Code (`unsafe`-Grenze)|
|**Turso / Limbo (Rust SQLite)**|MIT|Jung (`v0.8–0.9`, aktiv 2026)|Klein (reines Rust)|Gut (Async I/O)|Noch keine nachgewiesene P6-Power-Loss-/DSGVO-`verify-erased`-Reife, keine Physical-AI-Kognition|
|**Qdrant Edge**|Apache-2.0 (VC-backed Risiko)|Neu (Beta 2025, v1.18–1.20 2026)|Kompakt (`Memory::Cold`/`Cached`/`Pinned`), Rust-Lib|**Sehr gut** (`search_pool_core`, `optimize_with_budget`)|Kein Hintergrund-Optimizer (blockierendes `optimize()`), `mmap`-basiert (verletzt D-196), kein Subject-DEK-CryptoShred + Ed25519-Proof, kein P0-Coalescing-Ring|
|**LanceDB Embedded**|Apache-2.0|Hoch (`v0.40–0.42`, Arrow)|Mittel–Groß (Arrow/DataFusion)|Mittel (`mmap`, manuelles `optimize()`)|Kolumnarer Lakehouse-Fokus, ungünstig für `25–300 Docs/s` OLTP-Observations, `tokio`-Abhängigkeit, kein DSGVO-0-Byte-Nachweis bei Versionierung|
|**`usearch`** **+** **`redb`**|Apache-2.0 + MIT/Apache-2.0|Hoch (`redb` v2/v3, `usearch` v2/v3-rc)|Klein|Sehr gut (`redb` `no_std`, `usearch` SIMD)|`usearch` ist C++11 via C-ABI (bricht Ring-0-`unsafe`-Insel) + `mmap`-Views (D-196); `redb` nullt Freelist nicht sofort (DSGVO) + hohe CoW-WA bei Einzel-Commits; kein BM25|
|**Fjall (****`lsm-tree`****)**|MIT/Apache-2.0|Hoch (`v3.1`, März 2026)|Klein (reines Rust)|**Sehr gut** (synchron, kein `tokio`)|Generischer KV-LSM ohne integrierte Vektor-/BM25-/Subject-DEK-/Superblock-Fused-Snapshots|

**Wo Eigenbau gerechtfertigt ist — und wo nicht:** Eigenbau bleibt zwingend gerechtfertigt für den **integrierten Single-Truth-Speicherkern (Format 9)** mit verifizierbarem DSGVO-Löschen (0 Byte-Treffer + Subject-DEK-Shred + Ed25519-Proof), die **Physical-AI-Echtzeit-Semantik** (`INV-ROB-1/2/9`, wait-freier P0-Ring, monotone Boot-Zeit, L1/L2-Deadlines) und das **Pre-Scope-Hybrid-Retrieval** auf einem einzigen `CommitSeq` ohne `mmap` und ohne `tokio` in Ring 0 — kein verfügbares System erfüllt diese Kombination 2026 gleichzeitig. Eigenbau ist dagegen **nicht** gerechtfertigt für Embedding-/Reranker-Inferenz (lokales ONNX/`llama.cpp`), Krypto-/Kompressions-/Bitmap-/FST-Primitiven (`blake3`, `aes-gcm-siv`, `argon2`, `roaring`, `fst`), eigene Change-Point-Statistik (Apache Otava) sowie einen eigenen B-Tree, falls unter `< 10 PW` Store-Budget der `redb`-Hybrid gewählt wird.

  

---

### Q5. Risiken des Kontexts: Veraltete, falsche oder unbelegte Annahmen

1. **SPEC §5.7 Vektor-RAM (****`36,6 MiB`****) ist rechnerisch unvollständig:** `100k × 384 B = 36,62 MiB` zählt nur rohe SQ8-Codes; mit `Sq8Params` (`1,53 MiB`) und HNSW-Kanten (`M=16`, `18,31 MiB`) sind es **`56,46 MiB`**.
    
2. **CTX-03 Anspruch „10 Mio. Records inkl. 5M 768-d-Vektoren in** **`112 MiB`** **RAM“ ist unbelegt und extrem optimistisch:** Selbst 1-Bit-RaBitQ belegt für 5M × 768 d `~515 MiB` (muss also vollständig auf Disk bleiben); ob `33,2 ms` auf eMMC 5.1 bei `Recall@10 ≥ 0,92` damit erreichbar sind, ist ohne Zielhardware-Experiment nicht belegt.
    
3. **CTX-03 Eviction-Annahme (****`S3-FIFO`****/****`SIEVE`****):** Weder `S3-FIFO` noch `SIEVE` wurden auf Contextras realen Block-Cache-Traces gegen `CLOCK` gemessen; ein in CTX-03 zitiertes Stanford-Projekt sah `SIEVE` auf Block-Traces hinter `FIFO`.
    
4. **Mehrere Dossier-Diagnosen widersprachen dem Code:** P01 (`38,8×` Large-Folio-Artefakt), P03 (`wal_bench` `LsmStorage::new` in `iter_custom`), P06 (`flat_20k_384_scratch` scannt SQ8 mit `~5 GB/s`, nicht `f32` mit `19 GB/s`; `euclidean_distance_sq_f32_u8` nur skalar; `dot_product_u8_neon` fehlt komplett), P11 (AVX2 3,5× genauer als Skalar-Orakel), P12 (`compute_distance` produktiv ungenutzt), P13 (`SstableReader` nutzt gar kein `O_DIRECT`) und P18 (`loom__store` importiert echten Code).
    
5. **Keine Zielhardware-Evidenz (****`r1_confirmed = false`****):** Alle Messwerte stammen von einem 9-GiB-Laptop mit `750 MiB` Swap und warmem Page-Cache — für R0 (Cortex-A/eMMC), R2 (Orin NX/NVMe) und R1 (IPC) liegen bislang null Messungen vor.
    
6. **CTX-03 ARM64-SIMD-Annahme (****`vmull_u8`** **auf Cortex-A78AE):** Auf Cortex-A78AE (Jetson Orin NX, ARMv8.2-A) ist **`SDOT`****/****`UDOT`** **(****`+dotprod`****)** deutlich überlegen (`vmull_u8` ist nur der ARMv8.0-Fallback für R0 Cortex-A53).
    
7. **Veraltete Embedding-Empfehlungen:** `jina-embeddings-v3`/`v5` sind wegen **CC-BY-NC 4.0** für kommerzielle B2B-Produkte gesperrt; `multilingual-e5-large-instruct` fällt auf MIRACL-de (`43,37`) deutlich hinter `BGE-M3` (`57,59`) und `Qwen3-Embedding-0.6B` (`54,21`) zurück.
    

---

## 4. Umsetzungsplan in 3 Wellen mit Abnahmekriterien

|**Welle & Zeitraum**|**Arbeitspakete**|**Aufwand**|**Abnahmekriterien je Welle**|
|---|---|---|---|
|**Welle 1: Sofort-Stabilisierung & valide Messbasis** _(Wochen 1–3)_|**1.1 Hygiene & Typen (P20):** `.ok()`-Fix (`memory_index.rs:219`), `EntityId(NonZeroU64)`, `ingest/fuzz/Cargo.toml`, `r1_measure_smoke`, `adapt --all-features`, `pub(crate)`-Audit + `cargo-public-api`.<br><br>**1.2 Correctness (P09, P10, P11, P12):** `ConsistentSnapshot` + `previous`-Generation + Loom-Test; atomares `CreateCollection` + E2E-WAL-Poll; Higham-`f64`-Orakel; branchlose SIMD-Finite-Prüfung.<br><br>**1.3 Mess-/Verify-Fixes (P01, P03, P07, P08-Sofort, P18-Sofort, P19):** `4 KiB`-Prezero + Block/cgroup-WA; `wal_bench`-Setup + Pre-Warming; `CountingAlloc` + ASan-Fix; `ErasureIoStage` + `pending.rs`/Merge-Fix + `erase_batch`; `chaos_writer` per `current_exe()`; Miri auf `InMemoryVfs`.|**7,0 PW**|1. `clippy --workspace --all-targets -- -D warnings` & Zero-Panic-Gate: **0 Fehler**.<br><br>2. Stress-/Sanitizer-Suiten (`simd`, `engine`, `vector`, `store` ASan/TSan, `e2e`, `adapt`, `27/27` Fuzzer): **100 % PASS**.<br><br>3. `miri__store__sb`/`tb`: `< 3 min`, 0 Timeouts.<br><br>4. `scale-100k` Erase läuft ohne Abbruch.<br><br>5. **E1 & E2** auf Zielhardware abgeschlossen → Go-Entscheid für Welle 2.|
|**Welle 2: Vektor- & Speicherkern-Umbau (Format 9)** _(Wochen 4–14)_|**2.1 Vektor & Concurrency (****`8,0 PW`****):** P06-O1 (AVX2 `vpmaddubsw`/VNNI + NEON `sdot`/`vmull_u8` + `FlatIndex` SQ8-Only) → P05 (segmentiertes HNSW, deterministischer Batch-Parallel-Build, ACORN-1, Crossover `5.000`) + P07 (`bumpalo`/Streaming) + P14 (`ComputePool` L1/L2 + `CachePadded`).<br><br>**2.2 Speicherkern Format 9 integriert (****`14,0 PW`****):** P02 (Value-Log `.cseg`, Key-Runs, Superblock `store.sb`, sync ohne `tokio`) + P01 (`O_DIRECT\|RWF_DSYNC`) + P03 (Sync-Commit-Thread) + P04 (FST/SQ8/Metadata-Index-Caches + Pipelined Replay) + P08 (Subject-DEK-Ratchet + FADE) + P13 (`O_DIRECT` + S3-FIFO + `RWF_DONTCACHE` + QD4-Rerank) + P15 (Zero-Copy-Cursor + Prefix-Kompression), Alt-Store (`41,4k LoC`) entfernen.|**22,0 PW** _(~10–11 Wochen bei 2–3 Engineers)_|1. Geräte-WA: **`≤ 3,5×`** (R1/R2), `≤ 4,0×` (R0).<br><br>2. Clean Open (10k, Kaltcache): **`≤ 50 ms`** (R1/R2), `≤ 150 ms` (R0); Crash-Open (10k Frames): **`≤ 500 ms`** (R1/R2), `≤ 1,5 s` (R0).<br><br>3. `Settle(30k, 384 d, 4C) ≤ 10 s`; `Search p50 ≤ 1,5 ms` monoton bis `100k` bei `Recall@10 ≥ 0,95` (echte Embeddings); `10k×384d` Flat `≤ 150 µs` (R1/R2).<br><br>4. `RSS` (`100k×384d` Edge): `≤ 250 MiB`; Micro (`20k`): `≤ 80 MiB` (`< 0,88×`).<br><br>5. `100 Erases` (30k): `≤ 5 s`, `0` Byte-Treffer, grün bei 100 % Disk.<br><br>6. Range-Scan Zero-Copy `≤ 80 µs` (`0` Allokationen); Differentialtest `10^6` Ops gegen `redb` grün.|
|**Welle 3: Physical-AI-Qualität, Echtzeit & Feldfreigabe** _(Wochen 15–20)_|**3.1 Qualität (P16,** **`2,5 PW`****):** GermanQuAD/MIRACL-de/BEIR-Suite, `BGE-M3`/`Qwen3-0.6B`/`E5-small`, `FusionMode::Convex`, Rohfeature-Kalibrierung + Split-Conformal-Abstention.<br><br>**3.2 Echtzeit (P17,** **`2,5 PW`****):** `mlock`-Vault (`B-202`), wait-freier `try_observe`-P0-Ring (`B-46`), CPU-Affinitäts-API, `PREEMPT_RT`-Abnahme.<br><br>**3.3 Härtung & Lab (P18, P19, opt. P06-RotSQ4,** **`2,8–4,3 PW`****):** VOPR-DST (`10.000` Seeds/Nacht), Shuttle (4T), Kani-Proofs, LazyFS/`dm-log-writes`, `1.000` Power-Cuts (`B-40`), ARM64-CI + 3-Board-Lab + Apache Otava.|**7,8–9,3 PW**|1. `ΔnDCG@10 ≥ +0,03` (Hybrid vs. Einzelsignal), `ECE ≤ 0,05`, `AUROC ≥ 0,80`, Cross-ISA SHA-256 bitgleich.<br><br>2. `try_observe` `p99.9 ≤ 50 µs`, `0` Allokationen; `cyclictest` Max-Jitter auf RT-Kern unter Contextra-Volllast `≤ 150 µs` (R2) / `≤ 250 µs` (R0).<br><br>3. `1.000` Stromtrennungen (R0/R2) + `dm-log-writes`: `0` verlorene Commits, `doctor` 10/10 grün.<br><br>4. `r0/r1/r2_confirmed = true`, `CV ≤ 5 %`, Apache Otava aktiv.|

---

## 5. Experiment- und Messkatalog

### Zielhardware-Matrix

|**Plattform**|**Hardware & OS**|**Speicher / Dateisystem**|**Kern-Features**|**Zu fahrende Experimente**|
|---|---|---|---|---|
|**R0 (Micro)**|ARM Cortex-A53/A55 (4C), 1 GB RAM, Linux ≥ 6.12 (`PREEMPT_RT`)|32 GB eMMC 5.1 (`ext4`, `noatime`)|NEON (evtl. ohne `dotprod`), `~6 GB/s` DRAM|E1, E2, E3, E4, E7, Power-Cut|
|**R2 (Edge)**|NVIDIA Jetson Orin NX 16 GB (8× Cortex-A78AE), JetPack 6/7 (`PREEMPT_RT`, `nvpmodel -m 0`, `jetson_clocks`)|M.2 NVMe (`ext4`, `noatime`)|NEON + `dotprod`, UMA `~102 GB/s`|E1, E2, E3, E4, E6, E7, Power-Cut|
|**R1 (Standard)**|Industrial x86_64 IPC (4–8C), ≥ 16 GB RAM, Linux ≥ 6.14|Enterprise NVMe (PLP) + Consumer NVMe (ohne PLP), `ext4` + `xfs`|AVX2 + AVX-512 VNNI, `~40+ GB/s`|E1, E2, E3, E4, E5, E6, E7|

### Experiment E1 (P01): Geräte-WA, Large-Folio-Nachweis & `O_DIRECT`-Sektor-Sweep (`wa_probe_v2.py`)

```python
#!/usr/bin/env python3
"""E1: Reale Geräte-WA auf R0 (eMMC), R2 (Orin NVMe) und R1 (x86 NVMe).
Aufruf: sudo python3 wa_probe_v2.py <dir_auf_ziel_fs> [commits=3000] [frame=2100]
"""
import ctypes, json, mmap, os, subprocess, sys, time

DIR = sys.argv[1]
N = int(sys.argv[2]) if len(sys.argv) > 2 else 3000
FRAME = int(sys.argv[3]) if len(sys.argv) > 3 else 2100
WAL = max(32 * 1024 * 1024, (N * ((FRAME + 4095) // 4096 * 4096)) + 4096)
RWF_DSYNC = 0x00000002
libc = ctypes.CDLL("libc.so.6", use_errno=True)

class Iovec(ctypes.Structure):
    _fields_ = [("iov_base", ctypes.c_void_p), ("iov_len", ctypes.c_size_t)]

def block_info(path):
    st = os.stat(path)
    maj, min_ = os.major(st.st_dev), os.minor(st.st_dev)
    link = os.path.realpath(f"/sys/dev/block/{maj}:{min_}")
    if os.path.exists(os.path.join(link, "partition")):
        link = os.path.dirname(link)
    dev_name = os.path.basename(link)
    fua = open(f"{link}/queue/fua").read().strip() if os.path.exists(f"{link}/queue/fua") else "?"
    lss = int(open(f"{link}/queue/logical_block_size").read())
    pss = int(open(f"{link}/queue/physical_block_size").read())
    return dev_name, f"{link}/stat", fua, lss, pss

DEV, STAT_PATH, FUA, LSS, PSS = block_info(DIR)

def read_dev_bytes():
    f = open(STAT_PATH).read().split()
    return int(f[6]) * 512, int(f[4])

def read_proc_io():
    return {k: int(v) for k, v in (l.split(":") for l in open("/proc/self/io"))}

def nvme_units_written():
    if not DEV.startswith("nvme"):
        return None
    ctrl = DEV.split("n")[0] + "n" + DEV.split("n")[1].split("p")[0]
    try:
        out = subprocess.check_output(["nvme", "smart-log", f"/dev/{ctrl}", "-o", "json"], text=True)
        return int(json.loads(out)["data_units_written"]) * 512_000
    except Exception:
        return None

def align_up(n, a):
    return (n + a - 1) // a * a

def prezero_direct(fd, total):
    chunk = 64 * 1024
    buf = mmap.mmap(-1, chunk)
    for off in range(0, total, chunk):
        os.pwrite(fd, buf, off)
    os.fsync(fd)
    buf.close()

def run_case(name, direct, pad_align, grp, use_falloc=False, prezero_bs=4096):
    path = os.path.join(DIR, "e1_probe.wal")
    if os.path.exists(path):
        os.unlink(path)
    flags = os.O_RDWR | os.O_CREAT | (os.O_DIRECT if direct else 0)
    fd = os.open(path, flags, 0o644)
    if use_falloc:
        os.posix_fallocate(fd, 0, WAL)
        os.fsync(fd)
    elif direct:
        prezero_direct(fd, WAL)
    else:
        buf = b"\0" * prezero_bs
        for off in range(0, WAL, prezero_bs):
            os.pwrite(fd, buf, off)
        os.fsync(fd)
    time.sleep(0.5)
    io0, (d0, ios0), nv0 = read_proc_io(), read_dev_bytes(), nvme_units_written()
    batch_raw = FRAME * grp
    write_len = align_up(batch_raw, pad_align) if pad_align else batch_raw
    mbuf = mmap.mmap(-1, max(4096, write_len))
    mbuf[:batch_raw] = b"A" * batch_raw
    addr = ctypes.addressof(ctypes.c_char.from_buffer(mbuf))
    iov = Iovec(addr, write_len)
    t0 = time.perf_counter()
    off, iters = 0, N // grp
    for _ in range(iters):
        if direct:
            rc = libc.pwritev2(fd, ctypes.byref(iov), 1, ctypes.c_longlong(off), ctypes.c_int(RWF_DSYNC))
            if rc != write_len:
                raise OSError(ctypes.get_errno(), f"pwritev2 failed: rc={rc}")
        else:
            os.pwrite(fd, mbuf[:write_len], off)
            os.fdatasync(fd)
        off += write_len
    dt = time.perf_counter() - t0
    time.sleep(0.5)
    io1, (d1, ios1), nv1 = read_proc_io(), read_dev_bytes(), nvme_units_written()
    payload_total = iters * grp * FRAME
    wb_wa = (io1["write_bytes"] - io0["write_bytes"]) / payload_total
    dev_wa = (d1 - d0) / payload_total
    nv_str = f"{(nv1 - nv0) / payload_total:5.2f}x" if (nv0 is not None and nv1 is not None) else "n/a"
    print(f"{name:38s} proc_io={wb_wa:5.2f}x  dev={dev_wa:5.2f}x  nvme_host={nv_str}  IO/c={(ios1-ios0)/iters:4.2f}  us/c={dt/iters*1e6:7.0f}")
    mbuf.close()
    os.close(fd)
    os.unlink(path)

print(f"Device=/dev/{DEV} FUA={FUA} logical_bs={LSS}B physical_bs={PSS}B commits={N} frame={FRAME}B")
run_case("buf prezero-64K unaligned grp=1", False, 0, 1, prezero_bs=65536)
run_case("buf prezero-4K  unaligned grp=1", False, 0, 1, prezero_bs=4096)
run_case("buf fallocate   unaligned grp=1", False, 0, 1, use_falloc=True)
run_case("buf prezero-4K  unaligned grp=4", False, 0, 4, prezero_bs=4096)
run_case("buf prezero-4K  unaligned grp=16", False, 0, 16, prezero_bs=4096)
for a in sorted({LSS, 4096}):
    for g in (1, 4, 8):
        try:
            run_case(f"O_DIRECT|RWF_DSYNC {a}B-pad grp={g}", True, a, g)
        except OSError as e:
            print(f"O_DIRECT {a}B grp={g} nicht unterstützt: {e}")
```

**Erwartete Ergebnisse je Hypothese:** (H1 Large-Folio-Artefakt) Auf Kerneln ≥ 6.16 zeigt `prezero-64K` `proc_io ≈ 30–35×` bei `dev ≈ 3,0×`, identisch zu `prezero-4K`; (H2 `512e`-Gerät) `O_DIRECT|RWF_DSYNC 512B-pad grp=1` erzielt `dev ≈ 1,2–1,4×` (plus `~1,1×` Prezero = `~2,5×`, unter `3,5×` schon bei `grp = 1`); (H3 `4Kn`-Gerät) `512 B` liefert `EINVAL`, `4096 B` erreicht `≤ 2,5×` ab `grp = 4`.

  

### Experiment E2 (P03): Commit-Latenz-Isolator

Eigenständiges Rust-Binary (`--release`) auf validiertem `ext4`/`xfs`-Verzeichnis (`BENCH_DATA_DIR`) mit `hdrhistogram` (p50/p95/p99/p99.9) über vier Phasen: (A) Roh-`fdatasync` auf vorab genullter 8-MiB-Datei (2.000 Writes à 2 KiB); (B) stationäres `LsmStorage::submit_commit` (2.000 Commits _nach_ 100 Warmup-Commits, ohne Rotation); (C) 6.000 Commits über 2 Segment-Rotationen mit vs. ohne Hintergrund-Pre-Warming; (D) 1/4/8/16/32 parallele Writer mit `commit_delay = 0` vs. adaptivem P2-Delay (`300 µs`, `min_siblings = 2`). _Erwartet:_ Phase B `p50 ≤ 1,15×` Phase A; Phase C mit Pre-Warming `p99 ≤ 2,5× p50`; Phase D `P0`-Latenz unabhängig von P2/P3-Batching.

  

### Experiment E3 (P13): Kalt- vs. Warm-I/O-Matrix

Erzeuge eine `1 GiB`-Testdatei (`262.144 × 4 KiB`) auf R0 (eMMC), R2 (Orin NVMe) und R1 (IPC). Leere vor jedem Kaltlauf den Page-Cache (`sync; echo 3 > /proc/sys/vm/drop_caches` bzw. `posix_fadvise(DONTNEED)`) und protokolliere `/proc/meminfo Cached` davor/danach. Vergleiche: (1) `pread` buffered, (2) `pread` + `fadvise(DONTNEED)`, (3) `preadv2(RWF_DONTCACHE)` (Linux ≥ 6.14), (4) `O_DIRECT` QD1, (5) `O_DIRECT` QD4 (30 × 4 KiB offset-sortiert), (6) S3-FIFO-Cache-Hit. _Erwartet:_ (1)–(4) kalt innerhalb ±10 % der Gerätelatenz; (5) QD4 beschleunigt 30×4K-Rerank um `2,5–3,5×`; (3)–(5) erzeugen `~0 MiB` Page-Cache-Wachstum.

  

### Experiment E4 (P06): SQ8 / RotSQ4 SIMD-Roofline (x86_64 & ARM64)

Criterion-Benchmark (5 Läufe, `taskset -c 0`, `no_turbo=1`) auf `5k` und `10k × 384 d` (reale L2-normalisierte `BGE-M3`/`E5-small`-Vektoren): vergleicht `f32`-Flat, Ist-`FlatIndex`, `batch_dot_u8_i8_x4` (AVX2 `vpmaddubsw`, AVX-512 VNNI `vpdpbusd`, NEON `sdot`, NEON `vmull_u8`, Scalar) und `RotSQ4` FastScan. Metriken: `µs/Query` (p50/p99), effektive Bandbreite (`GB/s` via `perf stat`), `Recall@10` vor/nach Top-64-Rescoring und Bit-Gleichheit der `i32`-Scores über alle ISAs.

  

### Experiment E5 (P10): Deterministische Kill-Diskriminierung (`e2e_kill_discriminator.sh`)

```bash
#!/usr/bin/env bash
set -euo pipefail
BIN="./target/release/contextra"
CORPUS="$(mktemp -d)"
for i in $(seq -w 0 1999); do
  printf "# Dok %s\nkopf%s %s ende%s\n" "$i" "$i" "$(yes 'Messwert protokolliert.' | head -n 60 | tr '\n' ' ')" "$i" > "$CORPUS/doc$i.md"
done

for mode in before_commit mid_ingest; do
  DATA="$(mktemp -d)"
  "$BIN" --data-dir "$DATA" ingest "$CORPUS" >/dev/null 2>&1 &
  PID=$!
  if [ "$mode" = "before_commit" ]; then
    sleep 0.05
  else
    for _ in $(seq 1 200); do
      WAL_SZ=$(stat -c%s "$DATA"/wal_*.wal 2>/dev/null | awk '{s+=$1} END {print s+0}')
      [ "$WAL_SZ" -gt 65536 ] && break
      sleep 0.05
    done
  fi
  kill -9 "$PID" 2>/dev/null || true
  wait "$PID" 2>/dev/null || true
  set +e
  "$BIN" --data-dir "$DATA" search kopf0000 --json >/dev/null 2>&1
  RC=$?
  set -e
  echo "mode=$mode search_exit_code=$RC (erwartet: before_commit=3 NotFound, mid_ingest=0 OK)"
  rm -rf "$DATA"
done
rm -rf "$CORPUS"
```

### Experiment E6 (P16): Offline-Hybrid-Qualitäts- und Kalibrierungs-Evaluation (Deutsch)

Offline-Evaluation auf `mteb/germanquad-retrieval` (`2.044` Queries), `MIRACL-de` und 200 unbeantwortbaren Negativ-Queries mit `multilingual-e5-small` (MIT, `384 d`), `BAAI/bge-m3` (MIT, `1024 d`), `Qwen3-Embedding-0.6B` (Apache-2.0, `512 d` MRL) und `nomic-embed-text-v2-moe` (`256/768 d`). Matrix: BM25-only vs. Dense (`f32`/`SQ8`/`RotSQ4`) vs. RRF (`1,0/0,65` & `0,35/0,65`) vs. Convex (`α ∈ {0.3, 0.5, 0.7}`), Platt vs. PAVA + Split-Conformal (`1 - α = 0,90`). Statistik: gepaarter Bootstrap (`10.000` Resamples, 95-%-BCa-CI) + Benjamini-Hochberg; Akzeptanz `ΔnDCG@10 ≥ +0,03`, `ECE ≤ 0,05`, `AUROC ≥ 0,80`.

  

### Experiment E7 (P17): Real-Time-Jitter-Abnahme auf R0 & R2 (`rt_jitter_probe.sh`)

```bash
#!/usr/bin/env bash
set -euo pipefail
RT_CPUS="${RT_CPUS:-2,3}"
HK_CPUS="${HK_CPUS:-0,1}"
DURATION="${DURATION:-3600s}"
THRESH_US="${THRESH_US:-200}"

echo "PREEMPT_RT=$(cat /sys/kernel/realtime 2>/dev/null || echo 0)"
taskset -c "$HK_CPUS" ./target/release/scale-100k --total-docs 30000 --dim 384 --out /tmp/e7_scale.json &
CTX_PID=$!

sudo cyclictest -m -p 80 --policy=fifo -a "$RT_CPUS" -t 2 -i 500 -h 400 -D "$DURATION" > /tmp/e7_cyclictest.txt &
CYC_PID=$!

sudo timeout "$DURATION" rtla timerlat top -P f:80 -c "$RT_CPUS" -a "$THRESH_US" > /tmp/e7_rtla.txt || true

wait "$CYC_PID" || true
kill "$CTX_PID" 2>/dev/null || true
grep -E "^T:|# Max Latencies" /tmp/e7_cyclictest.txt
```

**Akzeptanz:** `Max Latency ≤ 150 µs` auf R2 (Jetson Orin NX `PREEMPT_RT`), `≤ 250 µs` auf R0 (Cortex-A `PREEMPT_RT`), `0` Page-Faults (`minflt = 0`, `majflt = 0`) im RT-Thread.

---

## 6. Quellenverzeichnis

|**#**|**Quelle (Titel / Projekt)**|**URL**|**Datum / Version**|**Typ**|**Stützt Problem(e)**|
|---|---|---|---|---|---|
|1|Linux Kernel `mm/page-writeback.c` (`folio_account_dirtied` / `task_io_account_write`)|`https://github.com/torvalds/linux/blob/master/mm/page-writeback.c`|Mainline 6.x–7.x|Primär|P01|
|2|Linux Kernel Documentation: `/proc/<pid>/io` (`write_bytes` at page-dirtying time)|`https://docs.kernel.org/filesystems/proc.html`|Kernel 7.x Docs|Primär|P01|
|3|Zhang Yi, `[PATCH v2 0/8] ext4: enable large folio for regular files` (LWN.net)|`https://lwn.net/Articles/1020982/`|12. Mai 2025 (Linux 6.16)|Primär|P01|
|4|Zhang Yi, LKML Benchmarks zu ext4 Large Folios|`https://lkml.iu.edu/2505.2/02226.html`|18. Mai 2025|Primär|P01|
|5|Linux man-pages: `fallocate(2)` (`FALLOC_FL_KEEP_SIZE`, `PUNCH_HOLE`)|`https://man7.org/linux/man-pages/man2/fallocate.2.html`|Linux 6.17|Primär|P01, P08|
|6|Kernel Internals: `fallocate()` & Unwritten Extent Conversion|`https://kernel-internals.org/io/fallocate/`|2025/2026|Sekundär|P01, P08|
|7|Linux man-pages: `pwritev2(2)` (`RWF_DSYNC` ≥ 4.7, `RWF_ATOMIC` ≥ 6.11)|`https://man.archlinux.org/man/pwritev2.2.en`|POSIX.1-2024 / Linux 6.11|Primär|P01, P03|
|8|Kernel Internals: `preadv2` / `pwritev2` & `RWF_*` Flags|`https://kernel-internals.org/io/pread-pwrite/`|2025/2026|Sekundär|P01, P03|
|9|Linux Kernel Documentation: Block Layer Statistics (`/sys/block/*/stat`)|`https://www.kernel.org/doc/Documentation/block/stat.txt`|Mainline Docs|Primär|P01, P19|
|10|Linux Kernel Documentation: Control Group v2 (`io.stat`, `memory`)|`https://docs.kernel.org/admin-guide/cgroup-v2.html`|Mainline Docs|Primär|P01, P13|
|11|Linux Kernel Documentation: Ext4 (`data=ordered`, `dioread_nolock`)|`https://www.kernel.org/doc/html/v5.4/admin-guide/ext4.html`|Kernel 5.4+|Primär|P01|
|12|LWN.net: Fast commits for ext4 (Linux 5.10)|`https://lwn.net/Articles/842385/`|15. Jan 2021|Sekundär|P01|
|13|Linux Kernel Documentation: F2FS (`flush_merge`) & ArchWiki F2FS|`https://docs.kernel.org/filesystems/f2fs.html` / `https://wiki.archlinux.org/title/F2FS`|Mainline / 2025|Primär/Sekundär|P01|
|14|Lu et al., _WiscKey: Separating Keys from Values in SSD-conscious Storage_ (USENIX FAST '16 / ACM TOS '17)|`https://files.usenix.org/s3fs-public/cdn/fast16-papers-lu.pdf`|Feb 2016 / 2017|Primär|P02|
|15|Sheehy & Smith, _Bitcask: A Log-Structured Hash Table_ (Basho)|`https://riak.com/assets/bitcask-intro.pdf`|Apr 2010|Primär|P02|
|16|`redb`: Embedded CoW B+Tree Key-Value Store in Pure Rust|`https://github.com/cberner/redb` / `https://docs.rs/redb/latest/redb/`|v2 / v3 (2025/2026)|Primär|P02, P15, Q4|
|17|Symas LMDB Architecture & Dual-Root CoW B+Tree|`https://www.symas.com/post.php?slug=getting-down-and-dirty-with-lmdb` / `http://lmdb.tech/media/20130329-devox-MDB.pdf`|2013–2025|Primär|P02, P15|
|18|Fjall 3.0 / 3.1 (`lsm-tree`, `byteview`, Compaction Filters)|`https://fjall-rs.github.io/`|Jan / März 2026|Primär|P02, P15, Q4|
|19|SlateDB (Object-Storage LSM in Rust)|`https://github.com/slatedb/slatedb` / `https://slatedb.io/`|v0.18 (2026)|Primär|P02|
|20|Chandramouli et al., _FASTER_ (SIGMOD '18) & Kanellis et al., _F2_ (PVLDB '25)|`https://www.microsoft.com/en-us/research/wp-content/uploads/2018/03/faster-sigmod18.pdf` / `https://www.vldb.org/pvldb/vol18/p4910-kanellis.pdf`|2018 / 2025|Primär|P02|
|21|TigerBeetle Safety, Storage Engine & Protocol-Aware DST (VOPR)|`https://docs.tigerbeetle.com/concepts/safety/` / `https://tigerbeetle.com/blog/2026-08-20-protocol-aware-dst`|Aug 2026|Primär|P02, P10, P18|
|22|SQLite WAL, FTS5 & Atomic Commit Documentation|`https://www.sqlite.org/wal.html` / `https://sqlite.org/fts5.html` / `https://www.sqlite.org/atomiccommit.html`|3.x (aktuell)|Primär|P02, P04, P10, Q4|
|23|`sqlite-vec` (Alex Garcia, C SQLite Extension)|`https://github.com/asg017/sqlite-vec` / `https://alexgarcia.xyz/blog/2024/sqlite-vec-stable-release/index.html`|v0.1.x (2024–2026)|Primär|P02, Q4|
|24|Turso / Limbo (Rust SQLite Rewrite)|`https://dbdb.io/db/turso/revisions/3`|Juni / Nov 2026|Sekundär|Q4|
|25|PostgreSQL WAL Configuration (`wal_sync_method`, `commit_delay`, `commit_siblings`)|`https://www.postgresql.org/docs/current/runtime-config-wal.html`|PostgreSQL Current|Primär|P03|
|26|PostgreSQL `pg_test_fsync` Mailing List Benchmarks (`fdatasync` vs. `fsync`)|`https://www.postgresql.org/message-id/CAFpL5Vx8KQ4sdH5Bp%3Dnq-uLwsr7N2rHiD%2BosMaMRzmRADqFVtA%40mail.gmail.com`|Juni 2020|Primär|P03|
|27|Mark Callaghan (`smalldatum`), _SSDs, Power Loss Protection and fsync Latency_|`http://smalldatum.blogspot.com/2026/01/ssds-power-loss-protection-and-fsync.html`|Jan 2026|Sekundär|P03|
|28|Thomas-Krenn Wiki: _SSD Power Loss Protection_ & Sagar Madala NVMe FLUSH|`https://www.thomas-krenn.com/de/wiki/SSD_Power_Loss_Protection` / `https://medium.com/@sagarmadala/fsync-barriers-and-the-hardware-durability-contract-e7efae9ca2f4`|2025/2026|Sekundär|P03|
|29|RocksDB Pipelined Write, `max_total_wal_size`, WAL Recovery & BlockBasedTable|`https://github.com/meta/rocksdb/wiki/WAL-Recovery-Modes` / `https://github.com/meta/rocksdb/wiki/MemTable` / `https://github.com/facebook/rocksdb/issues/14627`|2024–2026|Primär|P03, P04, P15|
|30|Tantivy & BurntSushi `fst` (Finite State Transducers in Rust)|`https://www.paradedb.com/learn/tantivy/introduction` / `https://github.com/burntsushi/fst` / `https://burntsushi.net/transducers/`|2017–2026|Primär/Sekundär|P02, P04|
|31|USearch for Rust (`Index::view`, `restore_view`, SIMD)|`https://docs.rs/usearch/latest/usearch/struct.Index.html` / `https://www.unum.cloud/docs/usearch/rust`|v2.21 / v3.0-rc (2026)|Primär|P04, Q4|
|32|Aerospike Fast Restart & Index Checkpoints (v8.2+)|`https://aerospike.com/docs/database/manage/database/fast-start/`|2025/2026|Primär|P04|
|33|Malkov & Yashunin, _HNSW Graphs_ (IEEE TPAMI / arXiv:1603.09320) & TechRxiv HNSW Study|`https://arxiv.org/pdf/1603.09320` / `https://www.techrxiv.org/doi/pdf/10.36227/techrxiv.175321947.71782908`|2018 / 2025|Primär/Sekundär|P05|
|34|Singh et al., _FreshDiskANN_ (Microsoft Research / CMU, arXiv:2105.09613)|`https://arxiv.org/html/2105.09613v1`|Mai 2021|Primär|P05|
|35|Subramanya et al., _DiskANN / Vamana_ (NeurIPS 2019)|`https://papers.nips.cc/paper/9527-rand-nsg-fast-accurate-billion-point-nearest-neighbor-search-on-a-single-node`|Dez 2019|Primär|P05|
|36|Patel et al., _ACORN_ (SIGMOD 2024, arXiv:2403.04871)|`https://petereliaskraft.net/res/acorn.pdf`|März 2024|Primär|P05|
|37|Qdrant Optimizer, ACORN-1 Benchmark (v1.18.2), Quantization & Qdrant Edge|`https://qdrant.tech/articles/filtered-vector-search-acorn/` / `https://qdrant.tech/documentation/edge/edge-api/configuration/` / `https://qdrant.tech/articles/scalar-quantization/`|Aug–Dez 2026|Primär|P05, P06, Q4|
|38|ParlayANN (Deterministic Parallel Graph-Based ANN)|`https://www.researchgate.net/publication/378349101_ParlayANN_Scalable_and_Deterministic_Parallel_Graph-Based_Approximate_Nearest_Neighbor_Search_Algorithms`|2024|Primär|P05|
|39|Weaviate Dynamic Index, HFresh & Rotational Quantization|`https://docs.weaviate.io/weaviate/starter-guides/managing-resources/indexing`|v1.36–1.41 (2026)|Primär|P05|
|40|Gao & Long, _RaBitQ_ (SIGMOD '24, arXiv:2405.12497) & Extended RaBitQ (arXiv:2409.09913)|`https://arxiv.org/abs/2405.12497` / `https://arxiv.org/pdf/2409.09913`|Mai / Sept 2024|Primär|P06|
|41|André, Kermarrec & Le Scouarnec, _PQ FastScan_ (VLDB '15) & _Quicker ADC_ (TPAMI '21) + Faiss Wiki|`http://www.vldb.org/pvldb/vol9/p288-andre.pdf` / `https://github.com/facebookresearch/faiss/wiki/Fast-accumulation-of-PQ-and-AQ-codes-(FastScan)`|2015 / 2021|Primär|P06|
|42|Rust `core::arch::{x86_64, aarch64}` (`vpdpbusd`, `vdot_s32`) & ARM NEON `I8MM`|`https://doc.rust-lang.org/core/arch/x86_64/index.html` / `https://doc.rust-lang.org/core/arch/aarch64/index.html` / `https://developer.arm.com/community/arm-community-blogs/b/ai-blog/posts/optimize-llama-cpp-with-arm-i8mm-instruction`|Rust 1.89 / 2025|Primär|P06, P12|
|43|LLVM RFC: AArch64 `SDOT` Lowering & AVX-VNNI Int8 Kernels|`https://discourse.llvm.org/t/rfc-aarch64-ternary-select-accumulate-to-sdot-lowering/91742` / `https://arxiv.org/html/2605.06485v1`|2025 / 2026|Primär|P06|
|44|Rust `std::alloc::GlobalAlloc` & `bumpalo` Arena Allocator|`https://doc.rust-lang.org/std/alloc/trait.GlobalAlloc.html` / `https://docs.rs/bumpalo`|Rust 1.89|Primär|P07|
|45|`tikv-jemallocator` (jemalloc 5.4, Issue #2688) & `mimalloc` v3.7.2|`https://github.com/tikv/jemallocator` / `https://github.com/jemalloc/jemalloc/issues/2688` / `https://github.com/microsoft/mimalloc`|2024–Nov 2026|Primär|P07|
|46|glibc `mallopt(3)` / `MALLOC_ARENA_MAX` & Rust Heap Fragmentation Analysis|`https://man7.org/linux/man-pages/man3/mallopt.3.html` / `http://www.include.gr/writing/rust-heap-fragmentation.html`|2025/2026|Primär/Sekundär|P07|
|47|Clang AddressSanitizer Design (`quarantine_size_mb=256M`, Shadow Memory)|`https://clang.llvm.org/docs/HardwareAssistedAddressSanitizerDesign.html` / `https://mitjafelicijan.com/using-address-sanitizer-with-clang.html`|Aktuell|Primär/Sekundär|P07|
|48|Sarkar et al., _Lethe & FADE_ (ACM SIGMOD 2020)|`https://subhadeep.net/assets/fulltext/Building_Deletion-Compliant_Data_Systems.pdf`|2020 / 2022|Primär|P08|
|49|NIST SP 800-88 Rev. 2 (_Guidelines for Media Sanitization_, Final & FAQ)|`https://csrc.nist.gov/pubs/sp/800/88/r2/final` / `https://csrc.nist.gov/files/pubs/sp/800/88/r2/final/docs/sp800-88r2-faq.pdf`|Sept 2025 / Juli 2026|Primär|P08|
|50|Wei et al., _Reliably Erasing Data from Flash-Based SSDs_ (USENIX FAST '11)|`https://www.usenix.org/event/fast11/tech/full_papers/Wei.pdf`|Feb 2011|Primär|P08|
|51|Pebble Deletion-Only Compactions (#720) & EDPB Guidelines 02/2025 (Art. 17 DSGVO)|`https://github.com/cockroachdb/pebble/issues/720` / `https://www.edpb.europa.eu/system/files/2026-07/edpb_guidelines_202502_blockchain_v2_en.pdf`|2020 / Juli 2026|Primär|P08|
|52|`arc-swap`, `crossbeam-epoch`, `left-right`, `seqlock` & Linux `seqlock.h`|`https://docs.rs/arc-swap/latest/arc_swap/type.ArcSwap.html` / `https://docs.rs/crossbeam-epoch` / `https://docs.rs/left-right/latest/left_right/` / `https://github.com/torvalds/linux/blob/master/include/linux/seqlock.h`|Aktuell|Primär|P09|
|53|Pillai et al., _ALICE: All File Systems Are Not Created Equal_ (OSDI '14 / CACM '15)|`https://research.cs.wisc.edu/adsl/Publications/alice-osdi14.pdf`|Okt 2014|Primär|P10|
|54|Mohan et al., _CrashMonkey & ACE_ (EuroSys '18 / VAULT '19) & LazyFS (PVLDB '24)|`https://github.com/utsaslab/crashmonkey` / `https://github.com/dsrhaslab/lazyfs`|2018 / Juli 2024|Primär|P10, P18|
|55|Higham (2002), Higham & Mary (SIAM '19), Rump (2012) & Goldberg (1991)|`http://ftp.demec.ufpr.br/CFD/bibliografia/Higham_2002_Accuracy%20and%20Stability%20of%20Numerical%20Algorithms.pdf` / `https://epubs.siam.org/doi/10.1137/20M1334796` / `https://www.karlin.mff.cuni.cz/~hron/NMMO403/What_every_computer_scientist_should_know_about_floating-point_arithmetic-Goldberg-1991.pdf`|1991–2019|Primär|P11|
|56|Demmel & Nguyen, _ReproBLAS_ (ARITH21 / TOMS '20) & Collange et al., _ExBLAS_|`https://www.acsel-lab.com/arithmetic/arith21/papers/p54.pdf` / `https://hal.science/hal-01202396v3/document`|2013–2020|Primär|P11|
|57|Alexis King, _Parse, don't validate_ (2019) & Eli Bendersky (2026)|`https://lexi-lambda.github.io/blog/2019/11/05/parse-don-t-validate/` / `https://eli.thegreenplace.net/2026/rusty-thoughts-on-parse-dont-validate/`|2019 / 2026|Sekundär|P12, P20|
|58|Crotty, Leis & Pavlo, _Are You Sure You Want to Use MMAP in Your DBMS?_ (CIDR '22) & Umbra (CIDR '20)|`https://db.cs.cmu.edu/papers/2022/p13-crotty.pdf` / `https://db.in.tum.de/~freitag/papers/p29-neumann-cidr20.pdf`|Jan 2022 / 2020|Primär|P13|
|59|Yang et al., _S3-FIFO_ (SOSP '23) & Zhang et al., _SIEVE_ (NSDI '24)|`https://www.cs.cmu.edu/~rvinayak/papers/s3-fifo-sosp-2023-fifo-queues-are-all-you-need-for-cache-eviction.pdf` / `https://www.usenix.org/system/files/nsdi24-zhang-yazhuo.pdf`|Okt 2023 / 2024|Primär|P13, P14|
|60|Jens Axboe, _Uncached Buffered I/O (__`RWF_DONTCACHE`__, Linux 6.14)_ & Page-Cache-Drop LWN|`https://lwn.net/Articles/1000617/` / `https://lwn.net/Articles/977486/`|2024 / 2025|Primär|P13|
|61|ScyllaDB `O_DIRECT` / Internal Cache & Docker Seccomp `io_uring` Block|`https://www.scylladb.com/2024/01/08/inside-scylladbs-internal-cache/` / `https://docs.docker.com/engine/security/seccomp/` / `https://www.systemshardening.com/articles/linux/io-uring-hardening/`|2024–2026|Primär/Sekundär|P01, P13|
|62|Alice Ryhl, _Async: What is blocking?_ & PostHog, _Untangling Rayon and Tokio_|`https://ryhl.io/blog/async-what-is-blocking/` / `https://posthog.com/blog/untangling-rayon-and-tokio`|2020 / 2025|Primär/Sekundär|P14|
|63|Crossbeam `CachePadded` (128 B), Linux Capacity Scheduling & AWS Graviton LSE|`https://docs.rs/crossbeam/latest/crossbeam/utils/struct.CachePadded.html` / `https://docs.kernel.org/scheduler/sched-capacity.html` / `https://github.com/aws/aws-graviton-getting-started/blob/main/rust.md`|Aktuell|Primär|P14, P19|
|64|Rust GATs Stabilization (`LendingIterator`) & RocksDB Iterator Readahead|`https://blog.rust-lang.org/2022/10/28/gats-stabilization/` / `https://github.com/facebook/rocksdb/wiki/Iterator/e91fea5a2a7d31cdab95cd4ae8c291cab6576ea6`|2022–2026|Primär|P15|
|65|Chen et al., _BGE-M3_ (ACL '24 / arXiv:2402.03216v5) & Nomic v2 MoE (arXiv:2502.07972)|`https://arxiv.org/abs/2402.03216` / `https://arxiv.org/abs/2502.07972`|2024–Dez 2025|Primär|P16|
|66|German Embedding Comparisons (MIRACL-de Sept–Nov 2026) & Vespa Quantization Study|`https://wz-it.com/en/blog/best-embedding-models-german/` / `https://christophkind.de/blog/embedding-modelle-deutsch-vergleich` / `https://blog.vespa.ai/embedding-tradeoffs-quantified/`|2025–Nov 2026|Sekundär|P16|
|67|Cormack et al. (SIGIR '09 RRF) & Bruch, Gai & Ingber (ACM TOIS '23 Convex Combination)|`https://research.google/pubs/reciprocal-rank-fusion-outperforms-condorcet-and-individual-rank-learning-methods/` / `https://arxiv.org/abs/2210.11934`|2009 / 2023|Primär|P16|
|68|Santhanam et al., _PLAID ColBERTv2_ (CIKM '22) & _ColBERT-serve_ (ECIR '25)|`https://arxiv.org/pdf/2205.09707` / `https://www.antoniomallia.it/uploads/ECIR25c.pdf`|2022 / 2025|Primär|P16|
|69|GermanQuAD/DPR (arXiv:2104.12741), BEIR (NeurIPS '21), MIRACL (TACL '23), MMTEB (ICLR '25)|`https://arxiv.org/abs/2104.12741` / `https://arxiv.org/abs/2104.08663` / `https://aclanthology.org/2023.tacl-1.63/`|2021–2025|Primär|P16|
|70|Guo et al. (ICML '17 ECE), Niculescu-Mizil & Caruana (ICML '05) & Angelopoulos & Bates (Conformal)|`https://proceedings.mlr.press/v70/guo17a.html` / `https://www.cs.cornell.edu/~alexn/papers/calibration.icml05.crc.rev3.pdf` / `https://arxiv.org/abs/2107.07511`|2005–2026|Primär|P16|
|71|Bootlin _PREEMPT_RT (Linux 6.12),_ _`cyclictest`_ _&_ _`rtla timerlat`_ & Kernel `SCHED_DEADLINE` / `cpu-isolation`|`https://bootlin.com/blog/linux-real-time-performance-enabling-preempt_rt-and-investigating-latency-spikes/` / `https://www.kernel.org/doc/html/v6.9/scheduler/sched-deadline.html` / `https://docs.kernel.org/admin-guide/cpu-isolation.html`|2024/2025|Primär/Sekundär|P17|
|72|ROS 2 Real-Time Design, `mlock(2)`, `sync_file_range(2)`, LMAX Disruptor & `rtrb`|`https://design.ros2.org/articles/realtime_background.html` / `https://man7.org/linux/man-pages/man2/mlock.2.html` / `https://man7.org/linux/man-pages/man2/sync_file_range.2.html` / `https://lmax-exchange.github.io/disruptor/disruptor.html` / `https://crates.io/crates/rtrb/0.3.3`|2011–2026|Primär|P17|
|73|NVIDIA Jetson Orin NX JetPack 6 / RT-Kernel Documentation & Forum|`https://docs.nvidia.com/jetson/archives/r39.2/DeveloperGuide/HR/JetsonModuleAdaptationAndBringUp/JetsonOrinNxNanoSeries.html` / `https://forums.developer.nvidia.com/t/testing-the-rt-kernel-and-troubleshooting-rt-kernel-package-dependencies-on-orin-nx-8gb-jetpack-6-2-l4t-36-4/333802`|2025/2026|Primär/Sekundär|P17|
|74|`loom`, AWS `shuttle`, FoundationDB DST (SIGMOD '21) & Miri|`https://docs.rs/loom/latest/loom/` / `https://github.com/awslabs/shuttle` / `https://www.foundationdb.org/files/fdb-paper.pdf` / `https://github.com/rust-lang/miri`|2021–2026|Primär|P09, P18|
|75|Kani Model Checker (ASE '26, arXiv:2607.01504), Verus (SOSP '24), `dm-log-writes` & `cargo-mutants`|`https://arxiv.org/html/2607.01504v1` / `https://www.chajed.io/papers/verus:sosp2024.pdf` / `https://docs.kernel.org/admin-guide/device-mapper/log-writes.html` / `https://mutants.rs/output.html`|2024–2026|Primär|P18|
|76|Mytkowicz et al. (ASPLOS '09), Kalibera & Jones (ISMM '13), Hunter (ICPE '23) & Apache Otava (2025)|`https://users.cs.northwestern.edu/~robby/courses/322-2013-spring/mytkowicz-wrong-data.pdf` / `https://arxiv.org/pdf/2301.03034` / `https://arxiv.org/html/2505.06758v1`|2009–2025|Primär|P19|
|77|`pyperf` Linux Isolation, `perf`, VIBE (2025), GitHub ARM64 Runners, `nvme-cli` & `mmc-utils`|`https://pyperf.readthedocs.io/en/latest/system.html` / `https://arxiv.org/html/2505.17810v3` / `https://blog.github.com/news-insights/product-news/arm64-on-github-actions-powering-faster-more-efficient-build-systems/` / `https://docs.kernel.org/driver-api/mmc/mmc-tools.html`|2024–2026|Primär/Sekundär|P01, P19|
|78|`std::num::NonZeroU64`, `cargo-public-api`, `cargo-semver-checks`, Rust API Guidelines & `cargo-fuzz`|`https://doc.rust-lang.org/core/num/type.NonZeroU64.html?search=` / `https://github.com/cargo-public-api/cargo-public-api` / `https://crates.io/crates/cargo-semver-checks` / `https://rust-lang.github.io/api-guidelines/checklist.html` / `https://fuzze.rs/blog/fuzzing-rust-end-to-end`|2025/2026|Primär|P20|
|79|LanceDB Embedded Rust Architecture & Benchmarks (v0.40–0.42)|`https://docs.rs/lancedb` / `https://docs.lancedb.com/enterprise/v1-16-1/basics/embedded-vs-enterprise` / `https://balazscsorba.com/blog/lancedb`|Sept–Okt 2026|Primär/Sekundär|Q4|

---

## Anhang K — Korrekturprotokoll (Prüfung gegen HEAD `9ffe4f13b`)

| Stelle | Vorher | Nachher (verifiziert) | Beleg |
|---|---|---|---|
| Kopf | HEAD `96cf9c860` | Commit im Klon nicht vorhanden; Prüfung gegen `9ffe4f13b` | `git cat-file -t 96cf9c860` ohne Treffer |
| P01 Prezero | `64 KiB` | `4 KiB` (Behoben) | `crates/contextra-store/src/lsm/actor.rs:1415`, `9f7752f15` |
| P02 Hybrid | als Abkürzung empfohlen | verworfen (Repo-Register) | `docs/entscheidungen/D-208…`, Zeile zu P02 |
| P03 `wal_bench` | `LsmStorage::new` in `iter_custom` | außerhalb, stationär (Teilbehoben) | `wal_bench.rs:94-101`, `B-548` |
| P05 Klippe | `>` ohne Kalibrierung, `RECALL_EF_FLOOR = 800` | `>=`, `calibrate_ef` in `finish_build`, `RECALL_EF_FLOOR = 128` (Behoben) | `index.rs:513`, `views.rs:123`, `constants.rs:46`, `c04fc47a4` |
| P06 ARM64 | `dot_product_u8_neon` fehlt | vorhanden, nur statisch geprüft (Behoben, HW offen) | `kernels/neon.rs:240`, `dispatch.rs:211/218`, `B-250` |
| P07 ASan | ungeprüfter Quarantäne-Spike | `quarantine_size_mb=16` + Guard (Teilbehoben) | `404ab9346` |
| P09 Hook | `fire()` nur in `explain()` | in `acquire_consistent_snapshot()` (Teilbehoben) | `collection/mod.rs:1092`, `bc555b32c` |
| P10 Test | `sleep(400 ms)` | WAL-Frame-Poll (Behoben) | `tests/e2e/tests/e2e.rs:271-296`, `4f5755268` |
| P10 Atomarität | zwei Commits | ein WAL-Frame (Behoben) | `crates/contextra-engine/src/engine.rs:236`, `B-55` |
| P11 Orakel | Toleranz `1e-4` | exaktes `f64`-Orakel (Erledigt) | `372ff672c`, `B-251` |
| P13 `O_DIRECT` | nicht genutzt | Standard-Pfad (Teilbehoben) | `reader.rs:253-290`, `9a5bb4323`, `B-546` |
| P18 Loom | 4 Attrappen-Tests | `loom_erasure` entfernt, 5 Tests in 3 Dateien (Teilbehoben) | `fe6f36292`, `crates/contextra-store/tests/loom_*.rs` |

**Nicht geprüft oder nicht ausgeführt:** Tests, Benchmarks und Hardwaremessungen wurden nicht erneut laufen gelassen. Der Rekey-Befund in `rekey_view` (`crates/contextra-engine/src/apply/mod.rs:209`) wurde nicht verifiziert und steht deshalb als Prüfauftrag.
