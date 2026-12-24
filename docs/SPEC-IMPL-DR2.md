# SPEC-IMPL-DR2: Implementierungsspezifikation Retrieval-Engine, Indizes, SIMD, Edge-Security, Benchmarks und 1.0/1.1-Produktreife

Diese Implementierungsspezifikation (`SPEC-IMPL-DR2`) definiert die verbindliche, entscheidungsreife Zielarchitektur für den oberen Stack von **Contextra** (Teil 2 der Release-1.0-Produktionsreife, Bezugsstand Git HEAD `557a91ed5` vom 2026-12-22, Rust `1.89.0` stabil, `--locked`) über die Crates `contextra-simd`, `contextra-vector`, `contextra-text`, `contextra-engine`, `contextra-ingest`, `contextra-infer-http`, `contextra`, `contextra-mcp`, `contextra-cli`, `benchmarks/contextra-bench`, `tools/storebench`, `tests/e2e` und `tests/arch` `[V][cite: 1, 2]. Sie setzt strikt auf dem Port-Vertrag aus` contextra-ports `(`KvRead`,` KvCursor`,` BorrowingScan`,` CommitSink`,` CommitTicket`,` IndexCache`,` BackupSource`,` BootClock`,` DeadlineTimer`,` ReadGate`) sowie` contextra-types `auf und bildet das unmittelbare Gegenstück zur unteren Store-/Plattform-Spezifikation DR-1 (`Single-Truth-8R`)` [V]. Alle offenen Entwurfsentscheidungen der Workstreams `WS-0`, `WS-1`, `WS-2`, `WS-5`-Oberteil, `WS-7` und `WS-8` sind ohne Interpretationsspielraum bis auf Byte-Layouts, Rust-`1.89.0`-Quelltext, Lock-Grenzen und topologische Commit-Folgen festgelegt `[D]`.

  

Vier am Live-Quelltext verifizierte Befunde korrigieren bestehende Backlog-Annahmen unmittelbar vor der Umsetzung: Erstens speichert `HnswNode` in `crates/contextra-vector/src/hnsw/types.rs` derzeit noch ein eigenes `vector: VectorData`, wodurch ein bloßes Abschalten von `FlatIndex::store_raw` den HNSW-Aufbau entweder seiner Vektoren berauben oder SQ8-Codes doppelt im RAM halten würde — erst die hier festgelegte **Zero-Duplication-Shared-SQ8-Architektur** senkt den Vektor-RAM bei 100k × 384d rechnerisch auf `55,81 MiB` (unter `60 MiB` Gate A-5) und den modellierten Edge-Gesamtspeicher auf `199,56 MiB <= 220 MiB`, wobei die nicht-vektoriellen Pool-Anteile empirisch durch `M4` (`B-1062`) abzusichern sind `[V][D][cite: 1, 3, 5]. Zweitens wurde` core::arch::aarch64::vdotq_u32 `erst in Rust **`1.98.0`** stabilisiert` [Q], sodass Rust `1.89.0` zwingend den stabilen Inline-Assembler-Wrapper `udot_u32` beibehalten muss `[V][D][cite: 5]. Drittens bietet` lopdf 0.48 `(bereits in Root-`Cargo.toml`verankert) native Decompression-Bomb-Schranken über`LoadOptions::with_max_decompressed_size`und`extract_text_with_limit`, die` PdfExtractor`bisher ungenutzt lässt`[V][Q]. Viertens schließt `rtrb >= 0.3.6, < 0.4.0` die Speicherlücke `RUSTSEC-2026-0274` (MSRV `1.38`) ohne den `is_abandoned()`-Verhaltensbruch von `0.4.0` und wird per Compile-Time-`!needs_drop`-Gate doppelt abgesichert `[Q][D].

  

Die Umsetzung gliedert sich in 20 topologisch geordnete Commits (`DR2-01` bis `DR2-20`) mit expliziten Abhängigkeiten zu drei DR-1-Meilensteinen (`DR1-M1` `B-545`/`B-203`, `DR1-M2` `B-152`/`B-536`, `DR1-M3` `B-537`/`B-153`), verbindlichen `tools/cc/iso.sh`-Prüfbefehlen und mindestens einer verpflichtenden Rot-Probe (`R-12`) je Commit `[D]`. Alle Produktions-Codeblöcke dieser Spezifikation sind frei von Panics, Array-Indexing und `.ok()`-Verstößen (`-F unwrap_used -F expect_used -F panic -F indexing_slicing -F todo -F unimplemented -F unreachable -F await_holding_lock -F await_holding_refcell_ref -F string_slice`) und halten `#![forbid(unsafe_code)]` außerhalb von `contextra-simd` strikt ein `[V][D].

  

---

## 1. Architektur-Ausgangslage, Nahtstellenvertrag zu DR-1 und Ist-Befunde am HEAD

### 1.1 Verifizierte Ist-Abweichungen am HEAD `557a91ed5`

Gemäß Backlog-Regel 3 (`BACKLOG.md`) ist vor jedem Umbau der tatsächliche Quelltextzustand gegen ältere Befundlisten abzugleichen `[V][cite: 1]. Der Abgleich aller zehn Kontextdateien am HEAD` 557a91ed5 `zeigt, dass mehrere im früheren Stand (`4ae26bae6`/`82611d4e0`) als offen geführte Einzelmaßnahmen bereits im Code gelandet sind, während die verbleibenden strukturellen Defizite exakt eingegrenzt werden können` [V].

  

|**Bereich / ID**|**Stand am HEAD `557a91ed5` (verifiziert im Quelltext)**|**Verbleibende verbindliche DR-2-Lücke**|
|---|---|---|
|`ctx.py checks` (`WS-0`)|`4/6 PASS`; rot: `check-doku` (`contextra-store/BACKLOG.md:68` nennt `D-91` und unbekannte Evidenz `Kein Scrub im Store`) sowie `karte --check` (`WORKSPACE_MAP.md` veraltet) `[V][cite: 1]. \|` WORKSPACE_MAP.md`regenerieren; DR-1 bereinigt`contextra-store/BACKLOG.md`; alle DR-2-Arch-Gates in` tests/arch`grün halten`[D]`.||
|`FlatIndex` / `HnswNode` (`B-350`, `B-360`, `B-717`)|`FlatIndex::new` setzt `store_raw: true` (`flat.rs:315`); `new_sq8_only` ist `pub(crate)` (`flat.rs:323`); `HnswNode` hält eigenes `vector: VectorData` (`hnsw/types.rs`) und dupliziert Vektoren `[V][cite: 5]. \|` store_raw`und`raw: Vec`entfernen;`vector: VectorData`aus`HnswNode `entfernen (Shared-`Arc`);` StoreRescoreReader`auf`0x05`/`KvRead`verdrahten`[D]`.||
|`contextra-simd` (`B-250`, `B-252`)|`validate_and_norm_sq` existiert in `validate.rs` (`AVX2`/`NEON`/`Scalar`) und wird in `distance.rs:35` genutzt; `dispatch.rs:195` leitet fehlende AVX-512-SQ8-Pfade auf `avx2_table()` um; `neon.rs` führt `cosine_parts_*_scaled_neon` bereits FMA-frei in `f64` aus, aber `batch_dot_u8_u8_x4_neon*` ruft viermal seriell `dot_product_u8_neon` auf und `euclidean_distance_sq_f32_u8_neon` nutzt `vfmaq_f32` `[V][cite: 5]. \| Alle 5 nativen AVX-512-Kernels implementieren (`0`Scalar-Fallbacks); 4-fach fusioniertes`batch_dot_u8_u8_x4_neon*`;` vfmaq_f32`aus`euclidean_distance_sq_f32_u8_neon`entfernen;`validate_and_norm_sq_avx512`;` ValidatedVec`in`Query::prepare`; 17` // SAFETY:`-Stellen und` EXP-4`QEMU-Matrix`[D]`.||
|`contextra-engine` Concurrency (`F-11`, `B-718`)|`maybe_spawn_hnsw_build` (`views.rs:160`) nutzt bereits `pool.try_spawn_background` (`L2`) und `cascade_plan` (`relations.rs:130`) nutzt bereits `acquire_consistent_snapshot()`; aber `CollectionHandle::search` (`collection/mod.rs:760`), `TextRebuild::spawn` (`engine.rs:181`) und `change_passphrase` (`engine.rs:455`) nutzen weiter `tokio::task::spawn_blocking`, und `ViewSlotCell` (`view_slot.rs:84`) nutzt `RwLock` statt `ArcSwap` `[V][cite: 13, 14]. \|` search`auf`ComputePool::run(WorkClass::L1, ...)`,` TextRebuild`auf`ComputePool::try_spawn_background `(`L2`) und` change_passphrase`auf`ComputePool::run(WorkClass::L2, ...)`umstellen;`ViewSlotCell`auf lock-freies`ArcSwap`+`Overloaded`-Gegendruck umbauen;` rekey_view`auf`remapped(&moved)`umstellen;`eff_seq`-Klammerung und` SearchBudget`verdrahten`[D]`.||
|`F-01` & `IndexCache` (`B-43e`)|`Engine::open` (`engine.rs:265`) fragt `storage.derived_rebuild_needed()` bereits ab und führt 1 `BorrowingScan` aus; `IndexCache`-Persistenz (`Kind 4`, `idx-{id:016x}.cseg`) fehlt vollständig, sodass jeder Clean Open noch einen Vollscan erfordert `[V][cite: 14]. \|` IndexCache`-`Kind 4`-Binärformat +` Z-9`-Lade-/Schreibpfad implementieren, sodass Clean Open kalt` <= 50 ms`ohne`BorrowingScan`erreicht`[D]`.||
|Test-`unsafe` & `pub fn`-Gate (`B-952`)|`vector/tests/{flat_alloc,hnsw_alloc}.rs` sind auf `CountingAlloc` umgestellt (`0 unsafe`); `crates/contextra-text/tests/alloc_profiler.rs:47-68` trägt die letzten 5 Test-`unsafe`; `registration_gate.rs` nutzt String-Matching (`119` nicht-optionale + `6` `rabitq` = `125` `pub fn`) `[V][cite: 1, 13]. \|` alloc_profiler.rs`auf`CountingAlloc `umstellen (`0 `Test-`unsafe`gesamt);`syn`-AST-Gate inkl.` pub use`-Auflösung + Nightly` cargo-public-api`/`cargo-semver-checks`; interne` pub fn`in`vector`auf`<= 112`(nach`B-356 <= 96`) zurückstufen` [D]`.||
|`contextra-infer-http` (`B-650`)|`EndpointPolicy::check_endpoint` (`policy.rs`) prüft den Host-String (`host_str == "localhost"`), setzt kein `.no_proxy()` in `reqwest::ClientBuilder` und prüft keine aufgelöste `SocketAddr` vor `connect()` `[V][cite: 7]. \| Transport-Layer-`reqwest::dns::Resolve `(`PolicyDnsResolver`) +` IpAddr::to_canonical()`+`.no_proxy()`+`Policy::none()`+ IP-Literal-Vorprüfung`[D]`.||
|`contextra-ingest` (`B-600`–`602`)|`PdfExtractor` (`pdf/mod.rs`) ruft unbegrenztes `lopdf::Document::load_mem` und `doc.extract_text` auf; `Cargo.toml` führt Einzel-Features (`fmt-pdf`/`fmt-docx`/`fmt-email`) ohne Bündel-Feature `ingest-office`; `ChunkLimits::for_profile` fehlt `[V][cite: 7]. \|` LoadOptions::with_max_decompressed_size`+`extract_text_with_limit`+`ResourceBudget`; Feature` ingest-office`;` ChunkLimits::for_profile `(`256 KiB`/`1 MiB`/`4 MiB`)` [D]`.||

### 1.2 Verbindlicher Schnittstellenvertrag zu DR-1 (`contextra-ports` & `contextra-types`)

DR-2 importiert zu keinem Zeitpunkt Store-Interna und umgeht niemals die Port-Grenze (`capabilities.toml`, `INV-LAYER-1/2`) `[V][cite: 2]. Jede Interaktion mit dem Speicherkern verläuft über die in` crates/contextra-ports`und`crates/contextra-types`verankerten Verträge`[V]:

  

1. **Lese-Port (****`crates/contextra-ports/src/kv_read.rs:18-64`****):** `KvRead::{seq, get, get_many_sorted, cursor}` und `KvCursor::{advance, seek}` bilden den alleinigen synchronen Lesezugang für `StoreRescoreReader`, `Engine::open` und `contextra-text` `[V][cite: 4].` KvRead::get_many_sorted`akzeptiert streng aufsteigend sortierte Schlüssel`&[&[u8]]`und befüllt wiederverwendbare Aufrufer-Puffer`(buf: &mut Vec, ranges: &mut Vec<Option<Range>>)`allokationsfrei; DR-1 bedient diesen Aufruf intern über`SstableReader::get_blocks_sync_with_qd(..., max_qd = 4) [V][D].
    
2. **Cache-Port (****`crates/contextra-ports/src/index_cache.rs:12-43`****):** `IndexCache::{load, store, invalidate}` mit `IndexCacheMeta { covered_seq: CommitSeq, fingerprint: [u8; 32] }` ist die einzige Persistenzschnittstelle für abgeleitete Indizes (`contextra-vector`, `contextra-text`, `contextra-engine`). Alle Datei-I/O-, `O_DIRECT`- und `fsync`-Mechanismen verbleiben jenseits dieser Port-Grenze in DR-1 `[V].
    
3. **Schreib- und Apply-Port (****`crates/contextra-ports/src/commit_applier.rs`** **+** **`B-152`****):** Bis zum Abschluss von DR-1 Meilenstein `DR1-M2` (`B-152`) nutzt `contextra-engine` `LsmStorage::submit_commit` und `CommitApplier::{apply_batch, apply_view, apply_batches_replay}`; ab `DR1-M2` schaltet `contextra-engine` im `D-194`-Dreischritt auf `CommitSink::submit_opaque(lane, ops) -> Result<Box<dyn CommitHandle>>` um (`CommitTicket` implementiert `core::future::Future` ohne Tokio-Worker-Blockade) `[V][D].
    
4. **Zeit-, Frist- und Gate-Ports (****`clock.rs`****,** **`gate.rs`****):** `BootClock::{now, boot_uuid}`, `DeadlineTimer::sleep_until_mono_ns` und `ReadGate::{is_active, epoch, check, check_version, check_prefix, check_doc}` `[V].
    

---

### 1.3 Korrekturen nach dem Code-Audit vom 2026-12-22 (gehen dem Rest dieses Dokuments vor)

Evidenz, wo nichts anderes steht: **Statisch geprüft**. Vor jeder Umsetzung zuerst den roten Test schreiben. Korrekturen zum Speicherkern stehen in `SPEC-IMPL-DR1.md` §1.3.

**Reihenfolge:** `DR2-05` → `B-545` (DR1) → Batch-Lesen und Flush ohne `raw` → `DR2-07` → `DR2-06`. `DR2-06` vor `DR2-07` übersetzt nicht und verliert Vektoren nach dem Kürzen des WAL. `DR2-07` braucht eine Produkt-Implementierung von `KvRead`, also auch `DR1-M2`. Die Vektorablage aus §2.3 (Vektor im `ChunkRecord`) ist durch DR1 §1.3 ersetzt.

| Commit | Falsch oder fehlend | Es gilt |
|---|---|---|
| `DR2-03` | Fehlende AVX-512-Pfade fallen auf AVX2 zurück, nicht auf Skalar; die genannte Rot-Probe gibt es nicht | `avx512_table_never_skips_an_avx2_kernel` gegen `avx2_table` erweitern. Auf dem Entwicklungsrechner (ohne AVX-512) bleibt die Ausführung **Ungeprüft**; Cosine in `f64` erst nach Messung bevorzugen |
| `DR2-04` | Die `// SAFETY:`-Stellen in `dispatch.rs:99-132` sind erledigt; `validate_and_norm_sq` summiert je ISA mit anderer Lane-Zahl, das Ergebnis landet in gespeicherten Vektoren | Zuerst eine feste Lane-Zahl für alle ISAs, dann `validate_and_norm_sq_avx512`. `EXP-4` braucht `qemu-aarch64` und einen aarch64-Linker (fehlen hier) |
| `DR2-05` | Ein SQ8-only-Index ohne Reader liefert 0 Treffer; `rescore_k` würde auf `candidate_k` angewandt (150 statt 32 Lesezugriffe bei `k = 10`) | Ohne Reader SQ8-Ränge liefern; `rescore_k` am End-`k` festmachen |
| `DR2-06` | `max_layer: usize` (nur Tests) macht `HnswNode` 24 B groß | `u32`; Recall mit SQ8-Graphbau vorher messen, Crossover-Schwelle nicht im selben Commit ändern |
| `DR2-09` | Die Codecs setzen weder das 4-KiB-Layout noch die fünf Kinds aus §4.1 um; `store_id`, `segment_id` und AEAD sind hinter dem Port `IndexCache` nicht bekannt | Es gilt §4.0: Nutzlastkopf in `contextra-ports`, Rümpfe in `vector` und `text`, Dateilayout bei der Umsetzung des Ports im Store (`B-43e`) |
| `DR2-08` | Der L1-Pool hat keinen `panic_handler`: eine Panik in der Suche beendet den Prozess. `try_spawn_background` lehnt bei belegtem Permit ab, Text-Rebuilds gingen verloren. L2 hat nur einen Thread | Zuerst den Handler; `run(L2)` statt `try_spawn_background`; L2-Threads vor dem parallelen Bau erhöhen |
| `DR2-10` | `Overloaded` nach dem dauerhaften Commit vergiftet den Store | Prüfung in `compact_collection` unter `flush_mutex` vor `submit`, auf `retained.len()` |
| `DR2-12` | Auch `flush_segment`/`open_segment` und `DurabilityState` hängen daran | In die Dateiliste aufnehmen; Voraussetzung für `DR1-18` |
| `DR2-13` | Die `tokio`-Ausnahme in `tests/arch/src/lib.rs` fehlt in der Liste | Im selben Commit entfernen |
| `DR2-16` | `show_model` läuft ohne Prüfung und liest unbegrenzt; Fehler und Audit enthalten URLs samt Zugangsdaten; im Allowlist-Modus prüft der Resolver nichts; Resolver-Fehler würden wiederholt | Alle vier beheben; eigener Fehlertyp für `EgressViolation` über die `source()`-Kette. Die `..`-Härtung für `unix://` entfällt |
| `DR2-17` | `lopdf` begrenzt je Strom auf 256 MiB, aber nicht in Summe; Limitfehler werden zur Warnung. Der DOCX-Pfad fehlt: `gridSpan` wird ungeprüft alloziert, `archive.rs` verbucht nur die deklarierte Größe. Eine riesige Markdown-Überschrift wird in jeden Abschnitt kopiert | **DOCX zuerst**, dann Archiv, Überschriften, PDF. `ChunkLimits` wirkt im Produktpfad nicht, weil `sections()` genutzt wird; Profil durchreichen oder dort begrenzen |

### 1.4 Addendum: Stand vom 2026-12-24

- Diese Spezifikation wurde am HEAD `557a91ed5` geschrieben; der Code steht bei `ee6071576` (rund 200 Commits weiter). Zeilennummern, Ist-Befunde und LoC-Angaben sind vor Gebrauch neu zu prüfen.
- Normativ ist `docs/SPEC.md` v10.3, das Entscheidungsregister reicht bis `D-228`. Bei Widerspruch gehen sie vor.
- Stand je Commit und Wellenplan: Wurzel-`BACKLOG.md`, „Wellen-Protokoll“ und „Stand der Arbeitspakete“. Die Löschkette (`D-224`) geht der Reihenfolge in §8 vor; Arbeitsbäume nach `D-228`.

---
## 2. Paket A: Spur A RAM (SQ8-only Zero-Duplication), StoreRescoreReader auf SSTable V5 und Ring-0-Entkopplung

### 2.1 Vergleichende Recherche: SQ8-only mit Disk-Rescoring vs. Alternativen

Unkomprimierte `f32`-Embeddings dominieren den Arbeitsspeicher eingebetteter Retrieval-Systeme überproportional mit steigender Dimension: Bei `100.000` Vektoren belegen reine Rohvektoren `146,48 MiB` (`384d`), `292,97 MiB` (`768d`) bzw. `585,94 MiB` (`1536d`), während 8-Bit-Skalarquantisierung (SQ8) diese Nutzdaten genau um Faktor `4×` auf `36,62 MiB` (`384d`), `73,24 MiB` (`768d`) bzw. `146,48 MiB` (`1536d`) reduziert `[V][D][cite: 5, 15]. In Produktions-Vektor-Engines (Qdrant v1.1–v1.20, Apache Lucene` Lucene99ScalarQuantizedVectorsFormat`) sowie in Contextras eigener Entwicklungsgeschichte konkurrieren drei Speicherarchitekturen` [Q]:

  

|**Option**|**RAM @100k×384d (Vektor+Graph)**|**Recall@10 auf realen Embeddings (384d/768d/1536d)**|**Latenz-Overhead NVMe (`R1`/`R2`) vs. eMMC 5.1 (`R0`)**|**Architekturbewertung für Contextra**|
|---|---|---|---|---|
|**1. Dual-RAM** **`f32 + SQ8`** **(Ist-Stand)**|`202,4 MiB` (Flat `f32`+SQ8) bis `349,0 MiB` (+ HNSW `f32`) `[V][cite: 5] \| Referenz (`1,000`Flat /`>= 0,97`HNSW) \|`0 ms `Disk-I/O \| **Verworfen:** überschreitet das Edge-Gesamtbudget (`220 MiB`) allein durch Vektordaten` [V].||||
|**2. SQ8-only + separate Raw-Vector-Datei (****`CSG2`** **/** **`.vec`****)**|`55,81 MiB` (bei Zero-Duplication)|Identisch zu Option 3|Wie Option 3, verursacht aber Doppelpersistenz (`+1,56×` strukturelle WA), extra Datei-Handles und monolithisches Erase-Rewrite `[V][cite: 1, 2] \| **Verworfen:** bricht` Single-Truth-8R `(`D-211`) und erzeugt` B-511`-Split-Brain` [V].||
|**3. SQ8-only (Shared** **`FlatIndex`****) +** **`StoreRescoreReader`** **auf** **`SSTable V5`** **(****`QD = 4`****)**|**`55,81 MiB`** (`36,66 MiB` SQ8-Codes + `1,61 MiB` `Sq8Params`/Pages + `17,55 MiB` vektorfreie HNSW-Topologie) `[D]`|Laut Qdrant-Herstellerdokumentation liegt der SQ8-Fehler typischerweise `< 1 %`, und in Qdrants Gist-960-Herstellerbenchmark (v1.19.2, `m=16, ef=128`) landete SQ8 mit Rescoring innerhalb `0,003` der `f32`-Baseline (bei `0,008` Build-Varianz); höhere Dimensionen (`768d`/`1536d`) komprimieren verlustärmer als `384d` `[Q][cite: 15, 19]. *Evidenzlücke:* Unabhängige Benchmarks zu Top-`3k `vs. Top-`5k`speziell auf`SSTable V5`fehlen und werden in`EXP-6`gemessen`[D]`. \| **Analytisches I/O-Modell (zu verifizieren in` EXP-3`):** Bei` ~~130 µs~~~~`/QD4-Runde auf PCIe-NVMe (`~~~~160k+~~~~`4K-IOPS`~~~~[Q]) kosten~~ ~~`30`~~ ~~Reads (~~~~`Top-3k`~~~~,~~ ~~`8`~~ ~~Runden)~~ ~~`p50 ~1,04 ms`~~ ~~/~~ ~~`p99 ~1,87 ms`~~~~,~~ ~~`50`~~ ~~Reads (~~~~`Top-5k`~~~~,~~ ~~`13`~~ ~~Runden)~~ ~~`p50 ~1,69 ms`~~ ~~/~~ ~~`p99 ~3,04 ms`~~~~. Auf halbduplexem eMMC 5.1 (~~~~`R0`~~~~, `~~2,0 ms`/QD4-Runde` [Q][cite: 21]) kosten `30` Reads `p50 ~16,0 ms` / `p99 ~27,2 ms` (bricht das `20 ms`-L1-Budget!). \| **Verbindlich gewählt `[D]`:** Einzige Datenwahrheit in `SSTable V5`; Text und `f32`-Vektor liegen im selben `ChunkRecord`, sodass der Rescore-Read den S3-FIFO-Block-Cache direkt für die nachfolgende Hydration vorwärmt `[V][D].|||

Die Hersteller-Benchmarks von Qdrant belegen zudem die zentrale Eigenschaft von Disk-Rescoring (`When Your Collection Outgrows RAM`, `[Q][cite: 17]): Solange die Original-Vektoren im Cache liegen, kostet Rescoring nur Bruchteile einer Millisekunde (`0,3 ms `bei 12 GiB Cap), während kalte Disk-Zugriffe den dominierenden Latenzanteil bestimmen (`39,1 ms`bei 4 GiB Cap), und oberhalb moderater Oversampling-Faktoren sinkt der Recall-Zuwachs je zusätzlichem Disk-Read rapide`[Q]. Ein unabhängiger Blog-Vergleich auf Qdrant bestätigt für SQ8 ohne Rescoring ~`0,90`Recall bei`4×`kleinerem RAM und Median-Suchzeiten auf oder unter`f32`-Niveau` [Q][cite: 22]. Da im Repository noch keine realen `SSTable V5`-QD4-Messwerte auf NVMe `R1` und eMMC `R0` vorliegen, bleiben die obigen Latenzwerte eine **analytische Modellabschätzung**, die in `EXP-3` (`B-1064`) und `EXP-6` (`B-1069`) empirisch zu bestätigen ist `[V][D].

  

**Verbindliche Festlegung** **`[D]`****:**

  

- In den Profilen `Edge`, `Standard` und `Regulated` gilt verbindlich **`rescore_factor = 3`** (`rescore_k = k.saturating_mul(3).max(32)`, sodass `k = 10` exakt `32` Reads = `8` QD4-Runden statt unnötiger `64` Reads auslöst). Über `RescoreConfig::HighPrecision` ist **`rescore_factor = 5`** (`50` Reads = `13` QD4-Runden) typisiert aktivierbar und wird genau dann Standard für `384d` in `Standard`/`Regulated`, wenn `EXP-6` für `rescore_factor = 3` einen Recall-Verlust `> 0,01` nachweist.
    
- Im Profil **`Micro`** **(eMMC** **`R0`****)** ist Disk-Rescoring im L1-Suchpfad (`<= 20 ms`) verbindlich abgeschaltet (`rescore_factor = 0`, `rescore = None`), weil `8` eMMC-Random-Read-Runden das `20 ms`-L1-Budget sprengen würden; im L2-Suchpfad (`<= 500 ms`) auf eMMC ist `rescore_factor = 3` zugelassen `[V][D].
    

### 2.2 Feinspezifikation `FlatIndex` (SQ8-only) und vektorfreie `HnswNode`-Architektur

Die Code-Prüfung von `crates/contextra-vector/src/flat.rs:149-326`, `src/hnsw/types.rs` und `src/index.rs:515-540` deckte eine doppelte Rohvektor-Haltung auf: `FlatIndex` hält heute `store_raw: true` mit `raw: Vec<f32>`, **und** jeder `HnswNode` hält zusätzlich `vector: VectorData::F32(Vec<f32>)` `[V][cite: 5]. Beide Rohvektor-Felder werden ersatzlos gestrichen, sodass` FlatIndex `als einzige SQ8-Datenquelle (`Arc`) fungiert und alle HNSW-Segmente vektorfrei bleiben` [D]`.

  

#### Rechnerische Speicherbudget-Bilanz bei `100.000 × 384d` (Profil `Edge`, `O_DIRECT` aktiv)

Die Vektor-Zahlen berechnen sich deterministisch aus den verifizierten Struct-Layouts: `PAGE_SLOTS = 128` (`ceil(100.000 / 128) = 782` Seiten = `100.096` allozierte Slots), `Sq8Params = 4 × f32 = 16 B/Slot`, `Page` + `Arc`-Header `112 B/Seite` sowie `HnswArena` mit `M = 16` und 64-Byte-Ausrichtung (`128 B + 64 B / 15 = 132,27 B/Knoten` Nachbarlisten plus `16 B` `HnswNode` und `~36 B` `offsets`/`counts`/`SlotTable` = `~184 B/Knoten` gemäß `D-208`) `[V][cite: 3, 5]. Die vier nicht-vektoriellen Zeilen (`TextView`,` MandatorySync`,` MemTable+WAL`,` Runtime`) sind verbindliche Plan-Budgets (`[D]`/`[S]`), deren reale Ist-Werte erst der` M4`-DHAT-Lauf (`B-1062`) bestätigt` [V].

  

|**Speicher-Pool (`100.000 × 384d`, Profil `Edge`)**|**Evidenz**|**Ist-Stand (Dual-RAM `f32 + SQ8`)**|**Ziel-Stand (Zero-Duplication SQ8-only)**|**Einsparung / Grenze**|
|---|---|---|---|---|
|`FlatIndex` SQ8-Codes (`100.096 × 384 B`)|`[V][D]`|`36,66 MiB`|`36,66 MiB`|geteilt via `Arc<Page>` mit allen HNSW-Segmenten|
|`FlatIndex` `Sq8Params` (`16 B/Slot`) + `Page`-Overhead|`[V][D]`|`1,61 MiB`|`1,61 MiB`|`FlatIndex` SQ8 gesamt: `38,27 MiB`|
|`FlatIndex` `raw: Vec<f32>` (`100.096 × 1.536 B`)|`[V][D]`|`146,62 MiB`|**`0,00 MiB`**|**`-146,62 MiB`** **entfernt**|
|`HnswNode` `VectorData::F32` (`100.000 × 1.536 B`)|`[V][D]`|`146,48 MiB`|**`0,00 MiB`**|**`-146,48 MiB`** **entfernt** (Topologie vektorfrei)|
|`HnswArena` + `SlotTable` + `HnswNode` (`~184 B/Knoten`)|`[V][D]`|`17,55 MiB`|`17,55 MiB`|**Vektor-Gesamt:** **`55,81 MiB`** (`<= 60 MiB` Gate A-5, `<= 72 MiB` Edge) `[V]|
|`TextView` (`SegmentPostings` `PL\x02\x00` + `TextTail`)|`[D]` _(M4)_|`22,00 MiB`|`22,00 MiB`|blockweise dekodiert ohne Heap-Allokation `[V]|
|`MandatorySync` (`VisTable` `1,53 MiB` + `Metadata` + `Relations` + `Manifests/ACL`)|`[D]` _(M4)_|`19,50 MiB`|`19,50 MiB`|flach aus `IndexCache` Kind 4 ladbar|
|`S3-FIFO` Block-Cache (`Edge`-Kappe `64 MiB`, `O_DIRECT`)|`[V]`|`64,00 MiB`|`64,00 MiB`|`0` Kernel-Page-Cache-Doppelpufferung|
|Aktive + eingefrorene `MemTable` (`2 × 8 MiB`) + `WAL write_buf` (`256 KiB` Cap)|`[V][D]`|`16,25 MiB`|`16,25 MiB`|`write_buf.shrink_to(256 KiB)`|
|Runtime (Tokio `2W` + `ComputePool` `2L1+1L2` + Store `2T` + Allokator)|`[D]` _(M4)_|`22,00 MiB`|`22,00 MiB`|`<= 25 MiB` inkl. Fragmentierung|
|**Gesamt-Speicher (****`cgroup memory.current`****)**|`[D]` _(M4)_|**`492,67 MiB`** _(FAIL)_|**`199,56 MiB`** _(PASS)_|**Reserve** **`20,44 MiB`** **unter** **`220 MiB`** **Ziel (****`<= 250 MiB`** **Hard-Gate)** `[V]|

Die folgenden verbindlichen Rust-`1.89.0`-Datenstrukturen in `crates/contextra-vector/src/flat.rs` und `crates/contextra-vector/src/hnsw/types.rs` entfernen `store_raw`, `raw: Vec<f32>` und `HnswNode.vector` vollständig und ersetzen Einzelabrufe durch den Batch-Trait `RescoreReader::read_vectors_batch` `[D]`:

  

```rust
// crates/contextra-vector/src/flat.rs — SQ8-only ohne `store_raw` / `raw: Vec<f32>` (`B-350`, `B-360`)

use std::sync::Arc;
use zeroize::Zeroize;

use crate::error::{Result, VectorError};
use crate::types::{ChunkSlot, DistanceMetric};

/// Eine Seite fester Größe: ausschließlich SQ8-Codes und `Sq8Params` für `PAGE_SLOTS` (128) Slots.
/// Keine `f32`-Rohvektoren im RAM (`B-350`, `B-360`).
#[derive(Debug, Clone)]
struct Page {
    codes: Vec<u8>,
    params: Vec<Sq8Params>,
    /// Bit `i` gesetzt ⇔ Slot `page_start + i` trägt einen SQ8-Code.
    present: u128,
}

impl Page {
    fn new(dimension: usize) -> Self {
        Self {
            codes: vec![0u8; PAGE_SLOTS.saturating_mul(dimension)],
            params: vec![Sq8Params::default(); PAGE_SLOTS],
            present: 0,
        }
    }

    #[inline]
    fn has(&self, off: usize) -> bool {
        off < PAGE_SLOTS && ((self.present >> off) & 1) == 1
    }
}

impl Drop for Page {
    fn drop(&mut self) {
        self.codes.zeroize();
        for p in &mut self.params {
            p.lo.zeroize();
            p.step.zeroize();
            p.csum.zeroize();
            p.norm_sq.zeroize();
        }
        self.present.zeroize();
    }
}

/// Austauschbare Batch-Quelle für Vollpräzisions-`f32`-Vektoren beim Top-`3·k`-Rescoring (`B-350`, `B-717`).
///
/// `read_vectors_batch` ist die primäre Batch-Methode für `StoreRescoreReader` (sortiert nach
/// kanonischem `0x05`-Key, QD4-Batch via `KvRead::get_many_sorted`). `out` wird geleert und
/// erhält für jeden Slot in `slots` (in Eingabereihenfolge) entweder `Some(Vec<f32>)` oder `None`.
pub trait RescoreReader: Send + Sync {
    /// Lädt Vollpräzisions-`f32`-Vektoren für alle `slots` in einem Batch-I/O-Durchlauf.
    fn read_vectors_batch(
        &self,
        slots: &[ChunkSlot],
        out: &mut Vec<Option<Vec<f32>>>,
    ) -> Result<()>;

    /// Einzelabruf (Tests / Punktprüfung); delegiert direkt an den Batch-Pfad.
    fn read_vector(&self, slot: ChunkSlot) -> Result<Option<Vec<f32>>> {
        let mut buf = Vec::with_capacity(1);
        self.read_vectors_batch(&[slot], &mut buf)?;
        Ok(buf.into_iter().next().flatten())
    }
}

/// Öffentlicher SQ8-only-`FlatIndex` (einziger Modus ab Release 1.0, `B-360`).
#[derive(Debug, Clone)]
pub struct FlatIndex {
    dimension: usize,
    metric: DistanceMetric,
    pages: Vec<Option<Arc<Page>>>,
    len: usize,
    next_slot: u32,
}

impl FlatIndex {
    /// Erzeugt einen leeren SQ8-only-`FlatIndex` (`B-360`, öffentlich für Engine & Tests).
    pub fn new(dimension: usize, metric: DistanceMetric) -> Result<Self> {
        if dimension == 0 {
            return Err(VectorError::InvalidInput(
                "FlatIndex dimension must be greater than 0".into(),
            ));
        }
        Ok(Self {
            dimension,
            metric,
            pages: Vec::new(),
            len: 0,
            next_slot: 0,
        })
    }

    /// Expliziter Konstruktor-Alias (`B-360`, `D-211`).
    pub fn new_sq8_only(dimension: usize, metric: DistanceMetric) -> Result<Self> {
        Self::new(dimension, metric)
    }

    /// Liefert `(code_slice, params)` eines belegten Slots ohne Kopie (Zero-Duplication für HNSW).
    #[inline]
    pub(crate) fn get_sq8(&self, slot: ChunkSlot) -> Option<(&[u8], Sq8Params)> {
        let (page, off) = self.page_of(slot.0)?;
        let range = span(off, self.dimension)?;
        let code = page.codes.get(range)?;
        let params = page.params.get(off).copied()?;
        Some((code, params))
    }

    /// Liefert `true`, wenn `slot` belegt ist (ersetzt `get_raw_vector(slot).is_some()`).
    #[inline]
    pub fn contains_slot(&self, slot: ChunkSlot) -> bool {
        self.page_of(slot.0).is_some()
    }
}
```

```rust
// crates/contextra-vector/src/hnsw/types.rs — Vektorfreier Knoten (16 B statt 40 B + 1.536 B Heap)

/// Schlanker HNSW-Topologieknoten ohne Vektordaten (`B-350`, `B-359`).
/// SQ8-Codes und `Sq8Params` liegen einmalig im geteilten `FlatIndex` (`Arc<Page>`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HnswNode {
    pub(crate) doc_id: ChunkSlot,
    pub(crate) committed_tx: u64,
}

const _: () = assert!(core::mem::size_of::<HnswNode>() <= 16);
```

Für die Distanzauflösung in `HnswIndexCore::resolve_dist` und `compute_insert_with_layer_override` wird `SearchContext` um `pub(super) sq8_source: &'a FlatIndex` erweitert `[D]`. Beim **Graphbau (****`insert_batch_sync`****)** liest der Worker den SQ8-Code des neu einzufügenden Slots direkt aus `sq8_source.get_sq8(slot)` und bewertet Nachbarkandidaten in 4er-Batches über `contextra_simd::batch_dot_u8_u8_x4` (exakte `u32`-Akkumulation) — dies vervierfacht die Cache-Dichte im Graphbau und macht die Graph-Konstruktion bit-deterministisch über alle ISAs `[D]`. Bei der **Suche (****`VectorReader::search_into`****)** trägt `SearchRequest<'a>` die Felder `pub rescore: Option<&'a dyn RescoreReader>` und `pub rescore_factor: u8` (Standard `3`; `0` = kein Disk-Rescoring). `View::search_into` sammelt aus allen HNSW-Segmenten und dem SQ8-Tail bis zu `rescore_k = k.saturating_mul(usize::from(req.rescore_factor)).max(32)` eindeutige Kandidaten-Slots, ruft genau einmal `rescore.read_vectors_batch(&cand_slots, &mut vec_buf)` auf, berechnet für jeden gelieferten Vollvektor `canonical_distance_f64(query, &full, metric)` und sortiert stabil nach `(distance.total_cmp, slot)` `[D]`.

  

### 2.3 Feinspezifikation `StoreRescoreReader` auf `SSTable V5` (`B-717`)

Am HEAD `557a91ed5` ist `B-717` durch `B-545` (DR-1: `ChunkRecord` v2 mit `vector: Option<Vec<f32>>` und binärem `0x05`-Präfix) sowie `B-360` blockiert `[V][cite: 1, 4]. Zwischen DR-2 (`crates/contextra-engine/src/search/rescore.rs`) und DR-1 (`contextra-ports::KvRead`) gilt folgender exakter Algorithmus` [D]`:

  

1. **Kanonischer 17-Byte-Key (****`SPEC-IMPL-8R §7.1`****):** `0x05 |
    

| col_id.to_be_bytes() |

| gen_id.to_be_bytes() |

| slot.to_be_bytes() [V]. Weil `col_id` und `gen_id` innerhalb einer Collection-Generation konstant sind, entspricht die lexikografische Big-Endian-Sortierung der Keys exakt der aufsteigenden Sortierung nach `slot.0: u32`. (Vor Abschluss von `DR1-M2` abstrahiert `encode_rescore_key` über den bisherigen Big-Endian-ASCII-Key `t:{tenant}:c:{col}:g:{gen}:r:{slot_be32}` `[V][cite: 4], der dieselbe` slot.0`-Monotonie besitzt.) 2. **Deduplizierung und QD4-Batch-Read:**` read_vectors_batch`extrahiert die aufsteigend sortierten, eindeutigen Slots, kodiert alle 17-Byte-Keys per Destrukturierung ohne Indexing und ruft genau einmal`self.kv.get_many_sorted(&key_refs, &mut value_buf, &mut ranges)`auf. Der Store bündelt die Schlüssel im selben SST-Datenblock und liest über`SstableReader::get_blocks_sync_with_qd(..., 4) [V][D].

3. **Dekodierung, Fehlersemantik und kanonisches Rescoring:** Ein durch `ReadGate`/G1-Erase gesperrter oder fehlender Eintrag ergibt `None` und wird ohne Panic übersprungen; ein abgeschnittener oder korrupter `ChunkRecord` liefert fail-closed `Err(VectorError::Index(...))`; eine Dimensionsabweichung liefert `Err(VectorError::DimensionMismatch { expected, actual })` `[D]`.

  

```rust
// crates/contextra-engine/src/search/rescore.rs — Zero-Indexing `StoreRescoreReader` (`B-717`)

use std::ops::Range;
use std::sync::Arc;

use contextra_ports::KvRead;
use contextra_store::record::ChunkRecord;
use contextra_types::{CatalogColId, ChunkSlot, GenerationId};
use contextra_vector::error::{Result as VecResult, VectorError};
use contextra_vector::flat::RescoreReader;

/// Kanonisches Präfix für `ChunkRecord`-Einträge in `SSTable V5` (`SPEC-IMPL-8R §7.1`).
pub const CHUNK_RECORD_KEY_PREFIX: u8 = 0x05;
/// Exakte Schlüssellänge: `1 B Prefix + 4 B col_id BE + 8 B gen_id BE + 4 B slot_id BE`.
pub const CHUNK_RECORD_KEY_LEN: usize = 17;

/// Kodiert den kanonischen 17-Byte-`ChunkRecord`-Schlüssel allokations- und indexing-frei.
#[inline]
pub const fn encode_chunk_record_key_v5(
    col: CatalogColId,
    gen: GenerationId,
    slot: ChunkSlot,
) -> [u8; CHUNK_RECORD_KEY_LEN] {
    let [c0, c1, c2, c3] = col.as_u32().to_be_bytes();
    let [g0, g1, g2, g3, g4, g5, g6, g7] = gen.as_u64().to_be_bytes();
    let [s0, s1, s2, s3] = slot.as_u32().to_be_bytes();
    [
        CHUNK_RECORD_KEY_PREFIX,
        c0, c1, c2, c3,
        g0, g1, g2, g3, g4, g5, g6, g7,
        s0, s1, s2, s3,
    ]
}

/// Synchroner `RescoreReader` direkt auf `KvRead` (`SSTable V5`, QD4-Batch, `B-717`).
pub struct StoreRescoreReader {
    kv: Arc<dyn KvRead>,
    col: CatalogColId,
    gen: GenerationId,
    expected_dim: usize,
}

impl StoreRescoreReader {
    /// Erzeugt einen Leser für `(col, gen)` auf einem konsistenten `KvRead`-Snapshot.
    pub fn new(
        kv: Arc<dyn KvRead>,
        col: CatalogColId,
        gen: GenerationId,
        expected_dim: usize,
    ) -> Self {
        Self {
            kv,
            col,
            gen,
            expected_dim,
        }
    }
}

impl RescoreReader for StoreRescoreReader {
    fn read_vectors_batch(
        &self,
        slots: &[ChunkSlot],
        out: &mut Vec<Option<Vec<f32>>>,
    ) -> VecResult<()> {
        out.clear();
        if slots.is_empty() {
            return Ok(());
        }
        out.resize(slots.len(), None);

        // 1. Aufsteigend nach `slot.0` (= Big-Endian `0x05`-Ordnung) sortieren und eindeutige Keys bilden.
        let mut order: Vec<(ChunkSlot, usize)> = slots
            .iter()
            .copied()
            .enumerate()
            .map(|(idx, slot)| (slot, idx))
            .collect();
        order.sort_unstable_by_key(|&(slot, orig_idx)| (slot.0, orig_idx));

        let mut unique_slots: Vec<ChunkSlot> = Vec::with_capacity(order.len());
        for &(slot, _) in &order {
            if unique_slots.last().copied() != Some(slot) {
                unique_slots.push(slot);
            }
        }

        let encoded_keys: Vec<[u8; CHUNK_RECORD_KEY_LEN]> = unique_slots
            .iter()
            .map(|&slot| encode_chunk_record_key_v5(self.col, self.gen, slot))
            .collect();
        let key_refs: Vec<&[u8]> = encoded_keys.iter().map(|k| k.as_slice()).collect();

        // 2. Genau ein QD4-Batch-Read über `KvRead::get_many_sorted` (S3-FIFO + O_DIRECT).
        let mut value_buf: Vec<u8> = Vec::with_capacity(unique_slots.len().saturating_mul(2_560));
        let mut ranges: Vec<Option<Range<usize>>> = Vec::with_capacity(unique_slots.len());
        self.kv
            .get_many_sorted(&key_refs, &mut value_buf, &mut ranges)
            .map_err(|e| VectorError::Io(format!("StoreRescoreReader get_many_sorted: {e}")))?;

        // 3. Dekodierung der eindeutigen `ChunkRecord`-Einträge und Rückverteilung auf `out`.
        let mut unique_vecs: Vec<Option<Vec<f32>>> = Vec::with_capacity(unique_slots.len());
        for range_opt in &ranges {
            let Some(range) = range_opt.clone() else {
                unique_vecs.push(None);
                continue;
            };
            let Some(raw_record) = value_buf.get(range) else {
                return Err(VectorError::Index(
                    "StoreRescoreReader: Bereich außerhalb des Wertpuffers".into(),
                ));
            };
            let record = ChunkRecord::decode(raw_record)
                .map_err(|e| VectorError::Index(format!("ChunkRecord corrupt: {e}")))?;
            match record.vector {
                Some(vec_f32) => {
                    if vec_f32.len() != self.expected_dim {
                        return Err(VectorError::DimensionMismatch {
                            expected: self.expected_dim,
                            actual: vec_f32.len(),
                        });
                    }
                    unique_vecs.push(Some(vec_f32));
                }
                None => unique_vecs.push(None),
            }
        }

        let mut u_idx = 0usize;
        for &(slot, orig_idx) in &order {
            while unique_slots.get(u_idx).is_some_and(|&u| u.0 < slot.0) {
                u_idx = u_idx.saturating_add(1);
            }
            if unique_slots.get(u_idx).copied() == Some(slot) {
                if let (Some(src), Some(dst)) = (unique_vecs.get(u_idx), out.get_mut(orig_idx)) {
                    *dst = src.clone();
                }
            }
        }
        Ok(())
    }
}
```

### 2.4 Ring-0-Entkopplung: `contextra-vector` (`B-356`) und `contextra-text` (`B-405`)

Beide Index-Crates gehören zu **Ring 0 (Klasse A)** `[V][cite: 2] und müssen vollständig frei von OS-Dateizugriffen,` mmap`und Async-Runtimes sein`[V].

  

#### Entkopplung `contextra-vector` (`0 contextra-sys`, `0 MmapIndex`, `0 unsafe`)

Sämtliche `contextra_sys`- und `MmapIndex`-Bezüge am HEAD `557a91ed5` liegen in `Cargo.toml` (`contextra-sys`, Feature `mmap`), `src/persistence/` (vollständiges Verzeichnis), `src/error.rs:176-178`, `src/index.rs:1390`, `src/lib.rs:5,65` und den `mmap`-Verzweigungen in `src/hnsw/{batch,config,core_insert,core_rebuild,core_search,types,view,tests}.rs` `[V][cite: 5, 13]. Der Abbau erfolgt im verbindlichen` D-194`-Dreischritt` [D]`:

  

1. **`[Add]`** **Cache-Port-Adapter (****`crates/contextra-vector/src/cache_codec.rs`****):** Bindet den am HEAD bereits existierenden `src/codec.rs` (`CTXF`, `CTXG`, `CTXV`, `BLAKE3`-Prüfsumme, `0 unsafe` `[V][cite: 5]) direkt an` contextra_ports::IndexCache `(`store_snapshot`und`load_snapshot`).
    
2. **`[Switch]`** **Engine-Umstellung:** `contextra-engine` persistiert und lädt Vektor-Snapshots ausschließlich über `IndexCache` (`index_kind = 5`, `RankingAsync`).
    
3. **`[Remove]`** **Bereinigung von** **`contextra-vector`****:** Vollständiges Löschen von `src/persistence/`, Entfernung von `#[cfg(feature = "mmap")]`, Streichung des `mmap`-Features und der Produktionsabhängigkeit `contextra-sys` aus `crates/contextra-vector/Cargo.toml` (verbleibt allein unter `[dev-dependencies]` für `CountingAlloc`) sowie Streichung von `contextra-sys` aus `may_depend_on` von `contextra-vector` in `capabilities.toml` (`['contextra-ports', 'contextra-simd', 'contextra-types']`), Streichung aller `mmap`/`mmap_index`/`mmap_node_count`-Felder in `src/hnsw/*.rs` sowie `From<DurableError>` in `src/error.rs:176` und `write_atomic_bytes` in `src/index.rs:1390`.
    

#### Entkopplung `contextra-text` (`0 futures`, `0 async fn`, `0 tokio`)

Am HEAD `557a91ed5` sind bereits **14 von 19 Modulen** (ohne das mit `B-410` entfernte Codec-Modul) in `crates/contextra-text/src/` rein synchron (`analyzer.rs`, `bm25.rs`, `posting_list.rs` mit `PostingBlocks`, `search.rs` mit `search_stoppable`, `tail.rs` mit `TextTail`/`SegmentPostings`, `tokenizer.rs`, `morphology/`, `domain/`, `memory_index.rs`, `wire.rs`, `wand::block_max_wand_search_bytes`) `[V][cite: 23]. Sämtliche 69` async fn`(37 in`src/`, 32 in Inline-Tests) und` futures::executor::block_on `(`inverted/scanner.rs:33`) liegen ausschließlich im veralteten` StorageEngine`-Pfad:` inverted/index_struct.rs`,` inverted/scanner.rs`,` erasure.rs`,` stream.rs`,` wand.rs:269 `(`block_max_wand_search`) und den Wrappern in` lib.rs:142-213 [V].

  

Der Umbau nach `DR1-M2`/`DR1-M3` (`B-405`, `B-153`) erfolgt in drei Schritten `[D]`:

  

1. **`[Add]`** **Synchroner Cache- und** **`Micro`****-Lese-Adapter (****`src/cache_codec.rs`****):** Kodiert `SegmentPostings` (Doc-Lengths + `PL\x02\x00`-Posting-Listen + 64-Bit-`analyzer_fingerprint`) für `IndexCache::store` (`index_kind = 4`, `RankingAsync`). Im Profil `Micro` liest `search_micro_kv(&dyn KvRead, ...)` die `PL\x02\x00`-Bytes der angefragten Terme bedarfsgesteuert über `KvRead::get` in einen wiederverwendbaren Puffer und wertet sie über `wand::block_max_wand_search_bytes` + stack-gepuffertes `PostingBlocks<'a>` (`BLOCK_SIZE = 64`, 0 Posting-Heap-Allokationen) aus `[V][D].
    
2. **`[Switch]`** **Engine-Umstellung:** `contextra-engine` nutzt ausschließlich `TextView` (`TextTail` + `SegmentPostings` + `cache_codec` + `search_stoppable`).
    
3. **`[Remove]`** **Streichung des Async-Altpfads:** Mit Wegfall von `StorageEngine` (`B-153`) entfallen `inverted/index_struct.rs`, `inverted/scanner.rs`, `erasure.rs`, `stream.rs`, `wand::block_max_wand_search` und die `async fn`-Wrapper in `lib.rs`. `futures = "0.3"` wird aus `[dependencies]`, `tokio` aus `[dev-dependencies]` entfernt, die `TRANSITION E29`-Ausnahme für `contextra-text` in `deny.toml` gestrichen und das Arch-Gate `text_kein_async_im_kern` in `tests/arch` aktiviert `[V][D].
    

---

## 3. Paket B: Segmentiertes ParlayANN-HNSW, ACORN-1, Pre-Scope-Retrieval und ComputePool L2

### 3.1 Vergleichende Recherche: Segmentiertes HNSW und ACORN-1 vs. Alternativen

Die Live-Messung vom 2026-12-20 belegte beim single-threaded Voll-Rebuild `settle_secs = 109,15 s` bei 30k Dokumenten (`10,9×` über dem `10 s`-Ziel) sowie einen Recall-Abfall auf `0,755` `[V][cite: 1]. Gleichzeitig verlangt Contextra strenge Vorab-Filterung für Mandanten-, ACL-, Taint-, Erasure-, Metadaten- und Relations-Prädikate (`INV-SEARCH-3`)` [V].

  

#### Vergleich 1: Segmentiertes LSM-HNSW vs. In-Place Dynamisches HNSW

|**Kriterium**|**In-Place Dynamisches HNSW + Tombstone-Repair (HNSWLIB / IP-DiskANN)**|**Segmentiertes LSM-HNSW (`4k -> 8k -> 16k -> 32k`, `MAX_SEGMENTS = 4` + `Sq8FlatTail`)**|
|---|---|---|
|**Concurrency und Mutationen**|Mutiert Nachbarlisten in-place unter Knoten-Locks; benötigt Rückwärtskanten oder O(R^2) Pruning-Kaskaden bei Löschungen (`IP-DiskANN`, 2025) `[Q][cite: 24]. \| Segmente sind 100 % unveränderlich (`Arc`); Leser erhalten lock-freie Snapshots; Writes landen in O(1) im` Sq8FlatTail [V][D].||
|**Determinismus (Bit-Identität)**|Lock-Reihenfolge bei parallelen Updates erzeugt nicht-deterministische Graph-Topologien.|Jedes Segment entsteht deterministisch über ParlayANN-Batchbau (`B = 512`) unabhängig von der Threadzahl (`1/2/8`) `[V][Q].|
|**Amortisierte Baukosten & Settle @30k**|Langstreckenkanten degradieren unter fortlaufenden Löschungen und Updates `[Q][cite: 24]. \| Geometrisches Tier-Merging (`4k → 8k → 16k → 32k`) begrenzt Bau-Amplifikation auf O(log₂ N) und eliminiert Voll-Rebuilds ab Slot 0` [V][D].||
|**Lösch- und Cutover-Handling**|Gefahr unerreichbarer Knoten (`unreachable points`) bei fehlerhafter Reparatur `[Q][cite: 26]. \| Isolierter Neubau eines einzelnen Segments ab` SEGMENT_TOMBSTONE_REBUILD_RATIO = 0,10`; Cutover via O(n)-`remapped(&moved)`ohne Distanzberechnung`[V].||
|**Such-Overhead**|1 Graph-Einstieg.|Höchstens 4 Segmente + Tail (`<= 4.096` SQ8-Vektoren); flache Cache-lokale SQ8-Graphen halten p50 `<= 1,5 ms` bis 100k `[D]`.|

**Verbindliche Festlegung** **`[D]`****:** **Segmentiertes LSM-HNSW** (`MAX_HNSW_SEGMENTS = 4`, Tiers `4.096 → 8.192 → 16.384 → 32.768`, Tier-5-Kappe `65.536` oberhalb `131.072` Vektoren, `Sq8FlatTail <= 4.096`).

  

#### Vergleich 2: ACORN-1 vs. Post-Filtering vs. Filtered-DiskANN / Filterable HNSW

|**Strategie**|**Index-Bauzeit und RAM-Overhead**|**Verhalten bei selektiven / kombinierten `AND`- & Range-Filtern**|**Primärquellen-Evidenz**|
|---|---|---|---|
|**Post-Filtering**|`1×` Standard-HNSW|**Verhungert (****`0`** **Treffer / Recall-Kollaps)** bei `< 5 %` Selektivität; erwartete Suchkomplexität O(log n + K/s) bei gleichverteilten Prädikaten `[Q][cite: 27]. \| Patel et al., SIGMOD 2024` [Q].||
|**Filtered-DiskANN / Filterable HNSW** (Gollapudi et al., WWW 2023; Qdrant Payload-Edges)|Im Qdrant-Herstellerbenchmark (v1.18.2, `1M deep-image-96`): **`4,4×–5,6×`** **längere Bauzeit** (`507–652 s` statt `116 s`); erfordert vorab bekannte Einzel-Felder `[Q][cite: 29]. \| Stark bei vorindizierten Einzel-Gleichheits-Labels, verliert seine Konnektivitätskanten bei beliebigen` AND`-Schnitten, Zeitfenstern, ACLs und dynamischem` ErasureGate [Q].|Gollapudi et al. (WWW 2023) `[Q][cite: 26]; Qdrant-Benchmark` [Q].||
|**ACORN-γ** (Patel et al., SIGMOD 2024)|`8,8×–33,1×` höhere Bauzeit im Paper, `γ·M` Kanten im RAM `[Q][cite: 29, 30]. \|` 2×–1.000×`höherer QPS bei festem Recall als Pre-/Post-Filtering, sprengt aber das`60 MiB`-Vektor-RAM-Budget im` Edge`-Profil` [Q].|Patel et al., SIGMOD 2024 `[Q].||
|**Kostenbasierter SQ8-Crossover (****`<= 5.000`****) + ACORN-1 (****`> 5.000`****)**|**`1×`** **Standard-HNSW** (`M = 16`, `0` Zusatzkanten, `9×–53×` kürzere Bauzeit als ACORN-γ) `[Q][cite: 27]. \| Bei hoher Selektivität (`|allowed|<= 5.000`): **100 % exakter SQ8-SIMD-Scan** ohne Graph-Fragmentierung; darüber prädikatsagnostische 2-Hop-Expansion (ACORN-1) über beliebige` RoaringBitmap`-Schnitte` [V][Q].|

**Verbindliche Festlegung** **`[D]`****:** Kostenbasierter **SQ8-Crossover (****`EXACT_SQ8_SCAN_THRESHOLD = 5_000`****) kombiniert mit ACORN-1** auf Standard-HNSW (`M = 16`, 2-Hop-Expansion begrenzt auf `2·m = 32`) für `Edge`, `Standard` und `Regulated`. Im Profil `Micro` bleibt der gesamte Bestand bis `50.000` Vektoren auf reinem Flat-SQ8 (`0` HNSW-Segmente) `[V][D].

  

### 3.2 Feinspezifikation `VectorViewSnapshot`, Tier-Merge-Policy und `rekey_view`

Die bestehende Implementierung in `crates/contextra-vector/src/segmented_hnsw.rs` und `src/index.rs` wird auf die Zero-Duplication-Shared-SQ8-Architektur umgestellt `[V][D]:

  

```rust
// crates/contextra-vector/src/segmented_hnsw.rs — Zero-Duplication Snapshot-Vertrag (`B-359`)

/// Unveränderliche Sicht auf die ungedeckten Tail-Slots `[covered, sq8.next_slot())`.
/// Teilt die SQ8-Seiten per `Arc<FlatIndex>` ohne Vektor-Kopie mit allen HNSW-Segmenten.
#[derive(Debug, Clone)]
pub struct Sq8FlatTail {
    pub(crate) sq8: Arc<FlatIndex>,
    pub(crate) start_slot: u32,
}

impl Sq8FlatTail {
    #[inline]
    pub fn len(&self) -> usize {
        self.sq8.slots_from(self.start_slot).count()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Unveränderliche Gesamtsicht für Leser (`B-359`): `1×` Shared SQ8 + höchstens `4` vektorfreie Segmente.
#[derive(Clone)]
pub struct VectorViewSnapshot {
    pub(crate) sq8: Arc<FlatIndex>,
    pub(crate) segments: Vec<Arc<ImmutableHnswSegment>>,
    pub(crate) flat_tail: Sq8FlatTail,
    pub(crate) covered: u32,
    pub(crate) metric: DistanceMetric,
    pub(crate) generation: u64,
}
```

Die Tier-Merge- und Tombstone-Regeln in `BuildJob::plan_units` (`src/index.rs:542-605`) bleiben verbindlich `[V]:

  

1. Jedes bestehende Segment in `[0, prev_covered)` wird als `BuildUnit::Keep` unverändert übernommen, solange `retired_in_seg / seg.len <= SEGMENT_TOMBSTONE_REBUILD_RATIO` (`0,10`); bei Überschreitung wird ausschließlich dieses Segment aus den lebenden Slots seiner Spanne `slot_min..=slot_max` neu gebaut.
    
2. Der ungedeckte Tail `[prev_covered, upto)` wird ab `FLAT_TAIL_FLUSH_THRESHOLD = 4_096` als `BuildUnit::Build` (Tier `4.096`) hinzugefügt.
    
3. `plan_adjacent_merge(&sizes)` verschmilzt iterativ benachbarte Segmente desselben Tiers (`4k+4k → 8k`, `8k+8k → 16k`, `16k+16k → 32k`) bis `MAX_HNSW_SEGMENT_VECTORS = 32_768`; bei `units.len() > MAX_SEGMENTS (4)` wird das kleinste benachbarte Paar verschmolzen (bevorzugt bis `MAX_HNSW_TIER5_VECTORS = 65_536`) `[V].
    
4. **Umschlüsselung in** **`rekey_view`** **(****`crates/contextra-engine/src/apply/mod.rs`****):** Am HEAD iteriert `rekey_view` noch über `old_st.vectors.raw(from)`, was ohne `raw: Vec<f32>` alle Vektoren verlöre `[V][cite: 14]. Stattdessen exponiert` VectorWriter::remapped(&self, old_to_new: &[u32]) -> Result`eine nicht-mutierende Umschlüsselung, die`FlatIndex::remapped(old_to_new)`(bit-identische Kopie von SQ8-Codes +`Sq8Params`ohne Neuquantisierung) sowie`ImmutableHnswSegment::remapped(old_to_new)`(Topologie-Klon, entfernte Slots als`deleted_nodes`+`ChunkSlot(u32::MAX)`mit`Zeroize`,` 0`Distanzberechnungen) ausführt`[V][D]. `rekey_view` baut `old_to_new: Vec<u32>` (`len = old.next_slot`, Default `u32::MAX`, gemappte Slots gesetzt) und ruft einmalig `st.vectors = old_st.vectors.remapped(&old_to_new)?` auf `[D]`.
    

### 3.3 Deterministischer ParlayANN-Parallelbau ausschließlich auf `ComputePool` L2

Die deterministische Graph-Konstruktion folgt **ParlayANN** (Manohar et al., ACM PPoPP 2024 `[Q]):

  

1. **Sequenzieller Bootstrap (****`0..64`** **Knoten):** Verhindert Stern-Graphen zu Beginn.
    
2. **Prefix-Doubling gekappt bei** **`PARLAY_BATCH_SIZE = 512`****:** Jeder Batch hat Größe `sub_len = rest.len().min(cur_len.max(1)).min(PARLAY_BATCH_SIZE)` und sieht deterministisch exakt den eingefrorenen Vor-Batch-Snapshot (`cur_len` Knoten), völlig unabhängig von der Worker-Zahl `[V][Q].
    
3. **Vorab gezogene Level (****`layers[0..sub_len]`****):** Sequenziell aus `layer_rng(seed)` gezogen, bevor Aufgaben an den Executor gehen `[V].
    
4. **Phase 1 (Parallel lesend) & Phase 2 (Deterministischer Apply):** Worker berechnen `PreparedInsert` parallel gegen den Vor-Batch-Stand ohne gemeinsame Mutation; Phase 2 pflegt neue Knoten und `(target, source)`-Rückkanten in streng deterministischer Index-Reihenfolge `0..sub_len` ein — der resultierende Graph ist für `threads ∈ {1, 2, 4, 8}` **bit-identisch** `[V][Q].
    

#### Audit und Beseitigung aller `tokio::spawn_blocking`-Stellen in `contextra-engine/src`

Die vollständige Auswertung der 15 `tokio::spawn*`-Fundstellen in `crates/contextra-engine/src` aus Kontextdatei `10` `[V][cite: 13] ergibt exakt 11 reine` #[cfg(test)]`-Spawns, 1 I/O-Hintergrund-Task (`engine.rs:281 PendingDeleteWorker::start`, legitim auf Tokio-I/O) und **genau 3 Produktions-`tokio::task::spawn_blocking`-Aufrufe**, die alle drei beseitigt werden` [D]`:

  

1. `crates/contextra-engine/src/collection/mod.rs:760` (`CollectionHandle::search`) → umstellen auf `self.compute_pool.run(WorkClass::L1, ...)`.
    
2. `crates/contextra-engine/src/engine.rs:181` (`TextRebuild::spawn`) → umstellen auf `self.compute_pool.try_spawn_background(...)` (`WorkClass::L2`).
    
3. `crates/contextra-engine/src/engine.rs:455` (`Engine::change_passphrase`) → umstellen auf `self.compute_pool.run(WorkClass::L2, ...)` (Argon2id-CPU-Arbeit + atomares `keys.hdr`-Schreiben blockieren weder Tokio noch L1-Suchen).
    

Zusätzlich ersetzt `maybe_spawn_hnsw_build` (`views.rs:160`) den Aufruf `job.run(&target.hnsw_cancel)` (der bislang intern fremde OS-Threads via `ScopedThreads` erzeugte `[V][cite: 5]) durch` job.run_on(&target.hnsw_cancel, &L2BuildExecutor::new(pool))`auf dem`ComputePool`-Hintergrundpool (`l2_threads = 1`in`Micro`,` cores.clamp(1, 2)`in`Edge`/`Regulated`,` (cores / 2).clamp(1, 4)`in`Standard`;` l2_permits = 1`)` [D]`:

  

```rust
// crates/contextra-engine/src/compute_pool.rs — BuildExecutor-Adapter für ParlayANN auf L2

use contextra_vector::{BuildExecutor, BuildTask};

impl ComputePool {
    /// Anzahl konfigurierter Worker-Threads im isolierten L2-Hintergrundpool.
    #[inline]
    pub fn background_threads(&self) -> usize {
        self.background.current_num_threads()
    }

    /// Führt `f` innerhalb des isolierten L2-Hintergrundpools aus (nie auf L1-Such-Workern).
    pub fn background_install<R: Send>(&self, f: impl FnOnce() -> R + Send) -> R {
        self.background.install(f)
    }
}

/// Führt ParlayANN-`BuildTask`s deterministisch auf dem L2-Pool von [`ComputePool`] aus.
/// Erzeugt 0 zusätzliche OS-Threads und nutzt niemals `tokio::spawn_blocking` (`B-718`, `B-50b`).
pub struct L2BuildExecutor<'a> {
    pool: &'a ComputePool,
}

impl<'a> L2BuildExecutor<'a> {
    #[inline]
    pub const fn new(pool: &'a ComputePool) -> Self {
        Self { pool }
    }
}

impl BuildExecutor for L2BuildExecutor<'_> {
    fn threads(&self) -> usize {
        self.pool.background_threads()
    }

    fn run_all(&self, tasks: Vec<BuildTask<'_>>) {
        if tasks.is_empty() {
            return;
        }
        if self.pool.background_threads() <= 1 || tasks.len() == 1 {
            for task in tasks {
                task();
            }
            return;
        }
        self.pool.background_install(|| {
            use rayon::prelude::*;
            tasks.into_par_iter().for_each(|task| task());
        });
    }
}
```

### 3.4 Pre-Scope-Retrieval (`INV-SEARCH-3`, `B-709`) und Crossover-Regel

Vor Ausführung irgendeines Vektor- oder Textsignals berechnet `QueryScope::build` genau einmalig auf dem konsistenten Snapshot die zulässige Slot-Bitmap `[V][D]:

  

$$\text{allowed} = \bigl(\text{VisTable}(\text{eff\_seq}) \setminus \text{ErasureGate} \setminus \text{Superseded}(\text{eff\_seq})\bigr) \cap \text{AclFilter}(\text{Principal}) \setminus \text{Taint} \cap \text{MetadataIndex}(\Phi) \cap \text{RelationScope}$$

Im bestehenden Sequenzmodell deckt `VisTable::visible_bitmap(eff_seq, max_slot)` bereits alle bis `eff_seq` zurückgezogenen bzw. durch neuere Versionen ersetzten (`Superseded` / `Retire`) Slots ab `[V][cite: 14]. Verbindliche Ergänzungen in` crates/contextra-engine/src/search/scope.rs`und`crates/contextra-vector/src/index.rs [D]`:

  

1. **`eff_seq`****-Klammerung (****`INV-VIEW-2`****):** `let eff_seq = CommitSeq::min(pin.commit_seq(), applier.applied_seq());` sichert, dass alle Mutationen bis `eff_seq` in `VisTable`, `MetadataIndex`, `RelationIndex` und `KvRead` deckungsgleich vorliegen.
    
2. **`RelationScope`****-Schnitt (****`B-709`****):** Trägt `SearchQuery` `relation_scope: Some(RelationScopeFilter { entity, time_scope })`, sammelt `apply_rules` über `state.relations.touching(&entity, &allowed, &time_scope)` (mit kooperativer Budget-Prüfung alle `DEADLINE_CHECK_STRIDE = 64` Einträge) die zulässigen Relations-Slots und ersetzt `allowed` durch diesen Schnitt **vor** dem Start von Vektor- und Textsignal.
    
3. **Exakte Crossover-Regel in** **`View::search_into`****:**
    
    - **Profil** **`Micro`****:** `flat_threshold = 50_000` (bis 50.000 Vektoren ausschließlich `exact_sq8_bitmap_scan`, `0` HNSW-Segmente) `[V][D].
        
    - **Profile** **`Edge`****,** **`Standard`****,** **`Regulated`****:** Gilt `searchable.len() <= EXACT_SQ8_SCAN_THRESHOLD` (`5_000`) **oder** `self.segments.is_empty()` **oder** `self.len() < HNSW_MIN_VECTORS` (`5_000`), führt `View::search_into` direkt `exact_sq8_bitmap_scan` aus (100 % Recall, keine Graph-Fragmentierung). Gilt `searchable.len() > 5_000`, traversiert `View::search_into` jedes `ImmutableHnswSegment` über `search_acorn_into` (ACORN-1, 2-Hop-Cap `2·m = 32`, `ef = req.ef.unwrap_or(self.ef_cert_or_floor()).max(req.k * 2)`) plus exaktem SQ8-Scan des ungedeckten Tails `[self.covered, next_slot)`. Unterschreitet ein Segment ohne Fristabbruch `min(k, |searchable ∩ seg_range|)`, greift der deterministische Fallback auf `exact_sq8_bitmap_scan` (`acorn_fallbacks += 1`) `[V][D].
        
    - Top-`k`-Kürzung geschieht ausschließlich **nach** `fuse_weighted` (`candidate_k = k.saturating_mul(4).max(50)`) `[V].
        

---

## 4. Paket C: Ersetzbarer IndexCache Kind 4, Z-9-Sicherheitsmodell, F-01-Fix, ViewSlotCell und Anytime-SearchBudget

### 4.0 Umgesetzter Stand (`DR2-09` ohne Store und Engine, `B-43e`; geht §4.1 und dem Code-Block darin vor)

#### Zwei Schichten

| Schicht | Ort | Stand |
|---|---|---|
| Datei `idx-*.cseg`: Name, `store_id`, `segment_id`, Mandant, Blöcke, AEAD, atomarer Tausch | Umsetzung von `IndexCache` im Store | **Offen**, §4.1 bleibt dafür die Vorlage |
| Nutzlast (`payload` von `IndexCache::store`/`load`) | `contextra-ports::index_cache_format`, `contextra-vector`, `contextra-text` | Umgesetzt, ohne Aufrufer |

Gründe für die Abweichung von §4.1:

1. Der vorhandene Port ist `load(name, fingerprint)` / `store(name, meta, payload)`. `store_id`, `segment_id`, `tenant_id_hash`, `col_id`, `gen_id` und `epoch_kek_id` kennt nur die Umsetzung. Ein Kopftyp mit diesen Feldern in `ports` hätte keinen Nutzer.
2. Ein Codec muss Beschädigung und veralteten Stand selbst erkennen, unabhängig davon, welche Umsetzung (Datei, Attrappe) hinter dem Port steht.
3. Der Datenstand wird exakt verglichen, nicht `<=`. Ein Delta-Nachspielen ist möglich (Aufrufer übergibt den Stand aus `meta`), aber seine Entscheidung.
4. `MandatorySync` (Kind 1 bis 3) liegt in der Engine und hat noch keinen Codec. Die Werte 1 bis 3 sind dafür reserviert.

#### Nutzlastkopf (`96 B`, Little Endian)

| Offset | Länge | Feld | Wert |
|---|---|---|---|
| `0` | `8` | Magic | `CTXICPL1` |
| `8` | `4` | Version | `1` |
| `12` | `2` | Kind | `4` Text, `5` Vektor |
| `14` | `2` | reserviert | `0` |
| `16` | `8` | `covered_seq` | `IndexCacheMeta::covered_seq` |
| `24` | `32` | Fingerabdruck | `IndexCacheMeta::fingerprint` |
| `56` | `8` | Rumpflänge | muss dem Rest entsprechen |
| `64` | `32` | Prüfsumme | `BLAKE3(Kopf[0..64] ‖ Rumpf)` |

Obergrenze `MAX_INDEX_CACHE_BYTES = 256 MiB`. Die Prüfsumme erkennt Beschädigung, keine Manipulation.

#### Rumpf Text (Kind 4)

`analyzer_fingerprint` (16 B), Dokumentlängen (`u32` Anzahl, je `u32` Slot, `u32` Länge), Termzahl `u32`, je Term: `u32` Länge, UTF-8, Postings (`u32` Anzahl, je `u32` Slot, `u32` tf). Slots und Terme strikt aufsteigend bzw. eindeutig (`SegmentPostings::from_decoded`).

#### Rumpf Vektor (Kind 5, nur SQ8-only)

`covered` `u32`; `tail_len`, `retired_in_graph`, `graph_len` je `u64`; `ef`-Zertifikat (`u8` vorhanden, `u64` ef, `u32` Ziel-Recall als Bits, `u64` Stichproben, `u64` Seed, `u8` erreicht); Lücken und zurückgezogene Slots (`u32` Anzahl, aufsteigende `u32`); `u8` Flat vorhanden, dann `u32` Länge und `CTXF`-Block (Dimension, Metrik, je Slot SQ8-Parameter und Code); Segmentzahl `u32` (`<= 16`), je `u32` Länge und `CTXG`-Block (Graph ohne Vektoren). Keine `f32`-Vektoren, keine Dokumentschlüssel; `store_raw = true` wird abgelehnt.

#### Verdrahtung in der Engine (`B-43e`, offen)

1. **Voraussetzung:** Der Vektorteil verlangt `VectorConfig::store_raw = false` (`apply/views.rs`, `VectorState::with_thresholds`; `B-350`/`DR2-07`). Der Textteil ist sofort nutzbar.
2. **Kennung:** `IndexCacheMeta.covered_seq` ist die angewendete Sequenz, deren Stand kodiert wird (Kodieren unter derselben Sperre, die den Stand festhält). `fingerprint` ist `BLAKE3` über Store-Kennung, Mandant, Collection, Generation, Embedding-Modell und Dimension. `name` ist je Collection und Art eindeutig.
3. **Schreiben:** Vektor `VectorWriter::to_cache(&meta)`. Text `TextView::freeze(|_| true)` (verschmilzt Segment und Tail) und `encode_text_cache(&meta, analyzer_fingerprint(&cfg), &postings, &doc_lengths)`. Danach `IndexCache::store(name, meta, &bytes)`.
4. **Laden:** `IndexCache::load(name, &fingerprint)`, dann mit dem **erwarteten** Stand des Stores (nicht ungeprüft dem aus `load`): `VectorWriter::from_cache(config, dimension, &meta, &bytes)` bzw. `decode_text_cache(&meta, analyzer_fingerprint(&cfg), &bytes)`. Das Textsegment kommt in `TextView::segments` mit leerem Tail und `slots` aus `freeze(|_| true).1`.
5. **Kein Treffer:** `CacheMiss` protokollieren und wie heute aus dem Store aufbauen; nie das Öffnen abbrechen.
6. **Löschen:** Bei `erase`/`Purged` `IndexCache::invalidate(name)` für beide Arten, bevor Erfolg gemeldet wird. Die Terme stehen im Klartext, SQ8-Codes (auch zurückgezogener Slots) sind abgeleitete personenbezogene Daten. Verschlüsselung at rest ist Pflicht der Umsetzung im Store.

### 4.1 Exaktes On-Disk-Binärformat `idx-{id:016x}.cseg` (`Kind 4`)

Abgeleitete Indizes werden als vollständig **ersetzbare** Cache-Dateien `idx-{id:016x}.cseg` über den synchronen `IndexCache`-Port persistiert (`D-184`, `D-209`, `D-211`) `[V][cite: 2, 3]. Die Dateinamenstrennung (`idx-_`gegenüber autoritativen`_.sst`/WAL-Dateien) erlaubt beim Verzeichnis-Listing eine sofortige Unterscheidung von Datenwahrheit und ableitbarem Cache, ohne eine einzige Cache-Datei im kritischen Store-Startpfad öffnen zu müssen` [V].

  

#### Byte-für-Byte-Header-Layout (`4.096 B`, Little Endian, 4-KiB-ausgerichtet)

|**Offset**|**Länge (B)**|**Feldname**|**Typ**|**Verbindlicher Wert / Semantik**|
|---|---|---|---|---|
|`0..8`|`8`|`magic`|`[u8; 8]`|`b"CTXIC004"` (bei Abweichung fail-soft `Ok(None)`) `[V]|
|`8..12`|`4`|`format_version`|`u32`|`4` (LE) `[V]|
|`12..14`|`2`|`index_kind`|`u16`|`1 = Visibility`, `2 = Metadata`, `3 = Relation`, `4 = Text`, `5 = Vector` (`0` oder `> 5` → `Ok(None)`) `[V]|
|`14..16`|`2`|`flags`|`u16`|Bit `0` (`0x0001`): `FLAG_ENCRYPTED`; Bit `1` (`0x0002`): `FLAG_MANDATORY_SYNC`; Bit `2` (`0x0004`): `FLAG_MULTI_COLLECTION_CACHE`; Bits `3..15` zwingend `0` `[V][D]|
|`16..32`|`16`|`store_id`|`[u8; 16]`|Store-UUID (weist Fremddateien fail-soft ab) `[V]|
|`32..40`|`8`|`segment_id`|`u64`|Streng monoton steigende Cache-Segment-ID (LE, Teil von Nonce & AAD) `[V]|
|`40..56`|`16`|`tenant_id_hash`|`[u8; 16]`|`BLAKE3("CTXIC004-TENANT" \| store_id \| tenant_u64_le)[0..16]` (`0` PII) `[V][D]|
|`56..60`|`4`|`col_id`|`u32`|`CatalogColId` (`0` bei `FLAG_MULTI_COLLECTION_CACHE`) `[V][D]|
|`60..68`|`8`|`gen_id`|`u64`|`GenerationId` (LE) `[V]|
|`68..76`|`8`|`covered_seq`|`u64`|Höchste abgedeckte `CommitSeq` `[V]|
|`76..84`|`8`|`analyzer_fingerprint`|`u64`|Analyzer-Hash (`index_kind = 4`), Modell-Hash-Präfix (`index_kind = 5`), sonst `0` `[V][D]|
|`84..116`|`32`|`schema_fingerprint`|`[u8; 32]`|32-B-BLAKE3-Konfigurations-/Format-Fingerprint (`IndexCacheMeta::fingerprint`) `[V]|
|`116..124`|`8`|`epoch_kek_id`|`u64`|Schlüssel-Epoche des Store-DEK (`0` falls unverschlüsselt) `[V]|
|`124..128`|`4`|`payload_blocks`|`u32`|Anzahl der 4-KiB-Payload-Blöcke ab Offset `4.096` (`Dateigröße == 4096 * (1 + payload_blocks)`) `[V][D]|
|`128..132`|`4`|`dir_entries`|`u32`|Einträge im Multi-Collection-Verzeichnis (sonst `0`) `[V]|
|`132..136`|`4`|`reserved_align`|`u32`|Zwingend `0` `[V]|
|`136..144`|`8`|`payload_bytes`|`u64`|Exakte Nutzlänge der serialisierten Index-Bytes über alle Blöcke hinweg `[V]|
|`144..4064`|`3.920`|`reserved`|`[u8; 3920]`|Zwingend alle Bytes `0x00` `[V]|
|`4064..4096`|`32`|`header_blake3`|`[u8; 32]`|`BLAKE3(header[0..4064])` (bei Abweichung sofort `Ok(None)`) `[V]|

#### Exaktes 4-KiB-Payload-Block-Layout und atomarer Swap (`IO_ALIGN = 4_096`)

Ab Offset `4.096` folgen `payload_blocks` Blöcke zu je exakt `4.096 B` (`O_DIRECT`-kompatibel) `[V][D]:

  

- **Unverschlüsselt (****`flags & FLAG_ENCRYPTED == 0`****):** Bytes `0..4088` Nutzdaten (Rest im letzten Block mit `0x00` aufgefüllt); Bytes `4088..4096` tragen einen 8-Byte-`XXH3-64`-Trailer über `block[0..4088] |
    

| block_idx.to_le_bytes()`mit Seed`u64::from_le_bytes(store_id[0..8])`. Nutzlastkapazität: **`4.088 B/Block`**` [V][D].

  

- **Verschlüsselt (****`flags & FLAG_ENCRYPTED != 0`****):** Verschlüsselt per **AES-256-GCM-SIV** (`KeyManager::encrypt_with_nonce_and_aad` `[V][cite: 4]) unter dem vom Store-DEK abgeleiteten Subkey` Domain::IndexCache`. Die 28-Byte-AAD lautet` store_id (16 B) |
    

| segment_id.to_le_bytes() (8 B) |

| block_idx.to_le_bytes() (4 B)`; die deterministische 12-Byte-Nonce lautet` BLAKE3("CTXIC004-NONCE" |

| store_id |

| segment_id.to_le_bytes() |

| block_idx.to_le_bytes())[0..12]`(streng eindeutig dank monotonem`segment_id`, zusätzlich Nonce-Misuse-resistent durch GCM-SIV). Bytes` 0..4080`enthalten den Ciphertext, Bytes`4080..4096 `das 16-Byte-Authentifizierungs-Tag. Nutzlastkapazität: **`4.080 B/Block`**` [V][D].

  

- **Atomarer Swap und Fail-Soft-Verwerfung:** Jeder Schreibvorgang läuft streng über `idx-{segment_id:016x}.tmp` → `pwrite` (4-KiB-Blöcke) → `fdatasync(tmp_fd)` → `rename(tmp, idx-{segment_id:016x}.cseg)` → `sync_dir(cache_dir)` → `contextra_sys::fadvise_dontneed(&file, 0, file_len)` (auf Linux stets ausgeführt) `[V][D][cite: 2]. Beim Laden prüft der Leser Dateilänge,` header_blake3`, Header-Felder (`magic`,` format_version`,` index_kind`,` flags`,` store_id`,` schema_fingerprint`, Null-Padding) und jeden einzelnen Block-Trailer bzw. jedes AEAD-Tag; jeder Fehler liefert **fail-soft` Ok(None)`** ohne Open-Abbruch` [V][D].
    

```rust
// crates/contextra-ports/src/index_cache_format.rs — Zero-Indexing, Zero-`.ok()` Kind-4-Codec

pub const INDEX_CACHE_MAGIC: [u8; 8] = *b"CTXIC004";
pub const INDEX_CACHE_VERSION: u32 = 4;
pub const INDEX_CACHE_HEADER_BYTES: usize = 4_096;
pub const INDEX_CACHE_BLOCK_BYTES: usize = 4_096;
pub const INDEX_CACHE_PLAIN_USABLE: usize = 4_088;
pub const INDEX_CACHE_PLAIN_USABLE_U64: u64 = 4_088;
pub const INDEX_CACHE_ENC_USABLE: usize = 4_080;
pub const INDEX_CACHE_ENC_USABLE_U64: u64 = 4_080;

pub const FLAG_ENCRYPTED: u16 = 0x0001;
pub const FLAG_MANDATORY_SYNC: u16 = 0x0002;
pub const FLAG_MULTI_COLLECTION_CACHE: u16 = 0x0004;
pub const KNOWN_FLAGS_MASK: u16 =
    FLAG_ENCRYPTED | FLAG_MANDATORY_SYNC | FLAG_MULTI_COLLECTION_CACHE;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum IndexKind {
    Visibility = 1,
    Metadata = 2,
    Relation = 3,
    Text = 4,
    Vector = 5,
}

impl IndexKind {
    #[inline]
    pub const fn is_mandatory_sync(self) -> bool {
        matches!(self, Self::Visibility | Self::Metadata | Self::Relation)
    }

    #[inline]
    pub const fn try_from_u16(raw: u16) -> Option<Self> {
        match raw {
            1 => Some(Self::Visibility),
            2 => Some(Self::Metadata),
            3 => Some(Self::Relation),
            4 => Some(Self::Text),
            5 => Some(Self::Vector),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IndexCacheHeader {
    pub index_kind: IndexKind,
    pub flags: u16,
    pub store_id: [u8; 16],
    pub segment_id: u64,
    pub tenant_id_hash: [u8; 16],
    pub col_id: u32,
    pub gen_id: u64,
    pub covered_seq: u64,
    pub analyzer_fingerprint: u64,
    pub schema_fingerprint: [u8; 32],
    pub epoch_kek_id: u64,
    pub payload_blocks: u32,
    pub dir_entries: u32,
    pub payload_bytes: u64,
}

/// Erzeugt die 28-Byte-AAD für AES-256-GCM-SIV je 4-KiB-Payload-Block (indexing-frei).
#[inline]
pub fn block_aead_aad(store_id: [u8; 16], segment_id: u64, block_idx: u32) -> [u8; 28] {
    let mut aad = [0u8; 28];
    if let Some(s) = aad.get_mut(0..16) {
        s.copy_from_slice(&store_id);
    }
    if let Some(s) = aad.get_mut(16..24) {
        s.copy_from_slice(&segment_id.to_le_bytes());
    }
    if let Some(s) = aad.get_mut(24..28) {
        s.copy_from_slice(&block_idx.to_le_bytes());
    }
    aad
}

/// Leitet die deterministische 12-Byte-Nonce je `(store_id, segment_id, block_idx)` ab.
#[inline]
pub fn block_aead_nonce(store_id: [u8; 16], segment_id: u64, block_idx: u32) -> [u8; 12] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"CTXIC004-NONCE");
    hasher.update(&store_id);
    hasher.update(&segment_id.to_le_bytes());
    hasher.update(&block_idx.to_le_bytes());
    let digest = hasher.finalize();
    digest
        .as_bytes()
        .first_chunk::<12>()
        .copied()
        .unwrap_or([0u8; 12])
}

impl IndexCacheHeader {
    /// Kodiert den 4.096-Byte-Header inklusive `BLAKE3`-Prüfsumme an Offset `4064..4096`.
    pub fn encode(&self) -> [u8; INDEX_CACHE_HEADER_BYTES] {
        let mut buf = [0u8; INDEX_CACHE_HEADER_BYTES];
        let copy = |dst: &mut [u8], off: usize, src: &[u8]| {
            if let Some(target) = dst.get_mut(off..off.saturating_add(src.len())) {
                target.copy_from_slice(src);
            }
        };
        copy(&mut buf, 0, &INDEX_CACHE_MAGIC);
        copy(&mut buf, 8, &INDEX_CACHE_VERSION.to_le_bytes());
        copy(&mut buf, 12, &(self.index_kind as u16).to_le_bytes());
        copy(&mut buf, 14, &self.flags.to_le_bytes());
        copy(&mut buf, 16, &self.store_id);
        copy(&mut buf, 32, &self.segment_id.to_le_bytes());
        copy(&mut buf, 40, &self.tenant_id_hash);
        copy(&mut buf, 56, &self.col_id.to_le_bytes());
        copy(&mut buf, 60, &self.gen_id.to_le_bytes());
        copy(&mut buf, 68, &self.covered_seq.to_le_bytes());
        copy(&mut buf, 76, &self.analyzer_fingerprint.to_le_bytes());
        copy(&mut buf, 84, &self.schema_fingerprint);
        copy(&mut buf, 116, &self.epoch_kek_id.to_le_bytes());
        copy(&mut buf, 124, &self.payload_blocks.to_le_bytes());
        copy(&mut buf, 128, &self.dir_entries.to_le_bytes());
        copy(&mut buf, 136, &self.payload_bytes.to_le_bytes());
        let hash = blake3::hash(buf.get(..4_064).unwrap_or(&[]));
        copy(&mut buf, 4_064, hash.as_bytes());
        buf
    }

    /// Fail-Soft-Dekodierung ohne `.ok()` und ohne Indexing: `None` bei jedem Integritätsfehler.
    pub fn decode_fail_soft(raw: &[u8]) -> Option<Self> {
        if raw.len() != INDEX_CACHE_HEADER_BYTES {
            return None;
        }
        let body = raw.get(..4_064)?;
        let stored_hash = raw.get(4_064..4_096)?;
        if blake3::hash(body).as_bytes().as_slice() != stored_hash {
            return None;
        }
        if raw.get(0..8)? != INDEX_CACHE_MAGIC.as_slice() {
            return None;
        }
        let rd_u16 = |o: usize| -> Option<u16> {
            let chunk = raw.get(o..o.saturating_add(2))?.first_chunk::<2>()?;
            Some(u16::from_le_bytes(*chunk))
        };
        let rd_u32 = |o: usize| -> Option<u32> {
            let chunk = raw.get(o..o.saturating_add(4))?.first_chunk::<4>()?;
            Some(u32::from_le_bytes(*chunk))
        };
        let rd_u64 = |o: usize| -> Option<u64> {
            let chunk = raw.get(o..o.saturating_add(8))?.first_chunk::<8>()?;
            Some(u64::from_le_bytes(*chunk))
        };
        if rd_u32(8)? != INDEX_CACHE_VERSION {
            return None;
        }
        let index_kind = IndexKind::try_from_u16(rd_u16(12)?)?;
        let flags = rd_u16(14)?;
        if (flags & !KNOWN_FLAGS_MASK) != 0 {
            return None;
        }
        // Z-9-Konsistenz: MandatorySync-Flag muss exakt zu `index_kind` 1..=3 passen.
        if index_kind.is_mandatory_sync() != ((flags & FLAG_MANDATORY_SYNC) != 0) {
            return None;
        }
        if rd_u32(132)? != 0 {
            return None;
        }
        if !raw.get(144..4_064)?.iter().all(|&b| b == 0) {
            return None;
        }
        let store_id = *raw.get(16..32)?.first_chunk::<16>()?;
        let tenant_id_hash = *raw.get(40..56)?.first_chunk::<16>()?;
        let schema_fingerprint = *raw.get(84..116)?.first_chunk::<32>()?;
        let payload_blocks = rd_u32(124)?;
        let payload_bytes = rd_u64(136)?;
        let usable = if (flags & FLAG_ENCRYPTED) != 0 {
            INDEX_CACHE_ENC_USABLE_U64
        } else {
            INDEX_CACHE_PLAIN_USABLE_U64
        };
        let max_bytes = u64::from(payload_blocks).checked_mul(usable)?;
        if payload_bytes > max_bytes {
            return None;
        }
        Some(Self {
            index_kind,
            flags,
            store_id,
            segment_id: rd_u64(32)?,
            tenant_id_hash,
            col_id: rd_u32(56)?,
            gen_id: rd_u64(60)?,
            covered_seq: rd_u64(68)?,
            analyzer_fingerprint: rd_u64(76)?,
            schema_fingerprint,
            epoch_kek_id: rd_u64(116)?,
            payload_blocks,
            dir_entries: rd_u32(128)?,
            payload_bytes,
        })
    }
}
```

### 4.2 `Z-9`-Sichtklassentrennung, `F-01`-Fix und Kaltstart `<= 50 ms`

Um den Clean-Open-Wert von `301,2 ms` (10k-Baseline mit Doppelscan `[V][cite: 1, 3]) auf das verbindliche Ziel **`<= 50 ms`** (`Edge`/`Standard`: Speicherkern` <= 15 ms`+ IndexCache`<= 35 ms`;` Micro <= 300 ms`) bei 100k Dokumenten zu senken, durchläuft` Engine::open`vier strikt geordnete Phasen`[D]`:

  

1. **Store-Öffnung & begrenztes WAL-Replay (****`<= 15 ms`****):** Der Store öffnet `MANIFEST` v3, prüft `storage.derived_rebuild_needed()`, wendet WAL-Frames bis `INSTANT_REPLAY_FRAME_LIMIT = 2_000` über paralleles `apply_batches_replay` (`REPLAY_BATCH_FRAMES = 256`) an und liefert `store_applied_seq` `[V].
    
2. **`MandatorySync`****-Fast-Path (****`index_kind ∈ {1, 2, 3}`****:** **`VisTable`****,** **`MetadataIndex`****,** **`RelationIndex`** **inkl. Manifests/ACL/Taint):** Gilt `!storage.derived_rebuild_needed()`, lädt `Engine::open` alle drei `MandatorySync`-Caches je Collection über `IndexCache::load` mit geprüftem `schema_fingerprint`. Bei vollständigem Cache-Hit mit `min_covered_seq <= store_applied_seq` werden die Bitmaps und Tabellen flach deserialisiert, eventuelle Delta-Commits in `(min_covered_seq, store_applied_seq]` nachgespielt und `view.set_security_index_ready(true)` gesetzt — **0 Vollscans von** **`SSTable V5`**.
    
3. **`F-01`****-Fallback (Fail-Closed bei Cache-Miss oder** **`derived_rebuild_needed() == true`****):** Fehlt auch nur einer der drei `MandatorySync`-Caches oder meldet der Store `derived_rebuild_needed() == true`, bleibt `security_index_ready == false`. `Engine::open` führt **synchron vor dem ersten Suchtreffer** genau **einen** `BorrowingScan` über Präfixe `0x02`–`0x06` (`collection_prefix`) aus, rekonstruiert `VisTable`, `MetadataIndex`, `RelationIndex`, `manifests`, `acl_by_label` und `tainted` vollständig und schaltet erst danach `view.set_security_index_ready(true)` frei. Solange `is_security_index_ready() == false` gilt, beantwortet jede Suchanfrage die Anfrage **fail-closed** mit `SearchResponse { seq: eff_seq, hits: Vec::new(), degraded: true, degraded_signals: BTreeSet::from([DegradedSignal::SecurityIndexRebuilding]), deadline_hit: false, underfilled: true }` — niemals mit vorläufigen oder ungefilterten Treffern `[V][D].
    
4. **`RankingAsync`****-Pfad (****`index_kind ∈ {4, 5}`****:** **`Text`****,** **`Vector`****):** Bei Cache-Hit und passendem `analyzer_fingerprint` / Modell-Fingerprint werden `SegmentPostings` und `EncodedView` (`CTXV`: SQ8-`FlatIndex` + vektorfreie `CTXG`-Topologien) flach geladen. Bei Cache-Miss oder Fingerprint-Abweichung blockiert `Engine::open` nicht, sondern startet genau einen Hintergrund-Rebuild auf `ComputePool` L2 (`try_spawn_background`) und markiert `ranking_catching_up = true`, sodass Suchen sofort ACL-/VisTable-/Taint-konform bedient werden und `DegradedSignal::IndexCatchingUp` setzen `[V][D].
    

#### Korrektheitsnachweis der `eff_seq`-Klammerung (`INV-VIEW-2`)

In `Single-Truth-8R` veröffentlicht `ctx-commit` neue Commits atomar im Store (`snapshot.seq() = S_store`), während `EngineApplier` die abgeleiteten RAM-Sichten sequenziell bis `S_engine = engine_applied_seq.load(Ordering::Acquire)` nachzieht (`Release`-Store erst nach vollständigem Abschluss von `apply_batch`) `[V][D][cite: 2]. Würde eine Suche direkt mit` S_store > S_engine`lesen, sähe der Store bereits neue oder geänderte`ChunkRecord`s aus` (S_engine, S_store]`, während` VisTable`oder`acl_by_label`den zugehörigen Stand noch nicht reflektieren. Durch die Klammerung`eff_seq = min(snapshot.seq(), engine_applied_seq.load(Ordering::Acquire)) `gilt per *happens-before*-Beziehung (`Release -> Acquire`): Für jede Sequenz` s <= eff_seq `sind sowohl der Store-Snapshot (`KvRead`) als auch sämtliche` MandatorySync`-Sichten vollständig und konsistent angewendet. Physische und logische Löschsperren (`ReadGate`/`ErasureGate`) wirken zusätzlich unabhängig von` eff_seq `live je Zugriff (`INV-DELETE-2`)` [V].

  

### 4.3 `ViewSlotCell<V>` und `cascade_plan`-Härtung

> **Entscheidung 2026-12-22 (geht dem Rest von §4.3 vor): kein `arc-swap`.** `D-33`/`D-134` und `tests/arch/tests/graph_entfernung.rs` (`G3`) verbieten die Abhängigkeit, und unter Loom liefe ein anderer Code als im Produkt. `ViewSlotCell` behält `RwLock<ViewSlot<V>>`; der Lesepfad hält die Sperre nur für Vergleich und `Arc`-Klon. Eine Messung, die diese Sperre als Engpass zeigt, liegt nicht vor.
>
> Aus dem Entwurf unten gelten weiter: `Overloaded` statt stiller Verdrängung gepinnter Generationen, Freigabe geräumter Generationen erst nach dem Lösen der Sperre, kein `u64::MAX`-Sentinel. Ablehnen darf nur eine Prüfung **vor** dem dauerhaften Commit; danach muss die Veröffentlichung gelingen. Der Quelltext mit `ArcSwap` ist nicht zu übernehmen.

Die derzeitige Implementierung in `crates/contextra-engine/src/apply/view_slot.rs` akquiriert auf jedem Lese-Fastpath `parking_lot::RwLock::read()` und entfernt bei `retained.len() >= 8` still die älteste Generation (`guard.retained.remove(0)`), selbst wenn darauf noch aktive Reader-Pins liegen `[V][cite: 14]. Beides wird durch **`arc-swap = "1.7"`** (MSRV Edition 2018, MIT/Apache-2.0` [Q]) behoben `[D]`:

  

- **0 Locks im Lese-Fastpath:** `current: ArcSwap<PinnedGen<V>>` bedient alle Leser mit `seq >= current.cutover_seq` wait-free ohne Lock.
    
- **Kein** **`u64::MAX`****-Sentinel (****`D-94`****) und kein Drop unter Lock:** Die obere Gültigkeitsgrenze `superseded_at: CommitSeq` wird erst beim Einreihen in `retained: Mutex<VecDeque<RetainedGen<V>>>` fest im Wrapper `RetainedGen<V>` abgelegt. Alle aus `retained` geräumten Generationen werden in einem lokalen `Vec<RetainedGen<V>>` gesammelt und erst **nach** `drop(retained)` freigegeben, damit keine `Zeroize`/Speicherfreigabe den Mutex verlängert.
    
- **Verbindliche Sättigungs- und Retry-Semantik:** Bei `try_publish_cutover` räumt der Schreiber zunächst alle älteren Einträge mit `active_pins == 0` ab; sind danach noch alle `MAX_PINNED_GENERATIONS = 8` Vorgänger aktiv gepinnt, bricht `try_publish_cutover` mit **`Err(ContextraError::Overloaded { retry_after_ms: 10 })`** ab (kein stiller Verlust gepinnter Generationen). In `acquire_consistent_snapshot_with` führt das Erreichen von `MAX_CUTOVER_RETRIES = 64` fehlgeschlagenen Auflösungen weiterhin zu **`Err(ContextraError::Conflict(...))`** (`INV-CUTOVER-1`) `[D]`.
    
- **Loom-Pfad:** Unter `#[cfg(contextra_engine_loom)]` bleibt die `loom::sync::RwLock`-Sicherung aktiv, sodass `loom_cutover_snapshot.rs` alle Interleavings vollständig prüft `[V][D].
    

```rust
// crates/contextra-engine/src/apply/view_slot.rs — Lock-freies `ArcSwap`-ViewSlotCell (`F-11`, `B-718`)

use std::collections::VecDeque;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[cfg(not(contextra_engine_loom))]
use arc_swap::ArcSwap;
use contextra_types::{CommitSeq, ContextraError, Result};
#[cfg(not(contextra_engine_loom))]
use parking_lot::Mutex;

pub const MAX_PINNED_GENERATIONS: usize = 8;
pub const MAX_CUTOVER_RETRIES: usize = 64;

pub trait CutoverView {
    fn cutover_seq(&self) -> CommitSeq;
}

pub trait SnapshotPin {
    fn commit_seq(&self) -> CommitSeq;
}

/// Eine aktive Sicht-Generation mit atomarem Pin-Zähler (0 Sentinels, `D-94`).
pub struct PinnedGen<V: CutoverView> {
    pub view: Arc<V>,
    pub cutover_seq: CommitSeq,
    active_pins: AtomicUsize,
}

impl<V: CutoverView> PinnedGen<V> {
    fn new(view: Arc<V>) -> Self {
        let cutover_seq = view.cutover_seq();
        Self {
            view,
            cutover_seq,
            active_pins: AtomicUsize::new(0),
        }
    }

    #[inline]
    fn pins(&self) -> usize {
        self.active_pins.load(Ordering::Acquire)
    }
}

/// Abgelöste Generation in `retained` mit unveränderlichem Gültigkeitsintervall `[cutover_seq, superseded_at)`.
struct RetainedGen<V: CutoverView> {
    gen: Arc<PinnedGen<V>>,
    superseded_at: CommitSeq,
}

/// Drop-Guard für einen Pin auf einer abgelösten Generation.
pub struct PrevPinGuard<V: CutoverView> {
    gen: Arc<PinnedGen<V>>,
    slot: Arc<ViewSlotCell<V>>,
}

impl<V: CutoverView> Drop for PrevPinGuard<V> {
    fn drop(&mut self) {
        if self.gen.active_pins.fetch_sub(1, Ordering::AcqRel) == 1 {
            self.slot.gc_retained_if_unpinned(&self.gen);
        }
    }
}

pub struct ConsistentSnapshot<P, V: CutoverView> {
    pub pin: P,
    pub view: Arc<V>,
    pub(crate) _prev_guard: Option<PrevPinGuard<V>>,
}

/// Lock-freie Multi-Generationen-Sichtzelle (`0` Locks im Fastpath, `MAX_PINNED_GENERATIONS = 8`).
pub struct ViewSlotCell<V: CutoverView> {
    #[cfg(not(contextra_engine_loom))]
    current: ArcSwap<PinnedGen<V>>,
    #[cfg(not(contextra_engine_loom))]
    retained: Mutex<VecDeque<RetainedGen<V>>>,
}

#[cfg(not(contextra_engine_loom))]
impl<V: CutoverView> ViewSlotCell<V> {
    pub fn new(initial: Arc<V>) -> Self {
        Self {
            current: ArcSwap::from_pointee(PinnedGen::new(initial)),
            retained: Mutex::new(VecDeque::with_capacity(MAX_PINNED_GENERATIONS)),
        }
    }

    /// Wait-freies Laden der aktuellen Sicht (`0` Locks).
    #[inline]
    pub fn current(&self) -> Arc<V> {
        Arc::clone(&self.current.load().view)
    }

    /// Veröffentlicht einen Cutover. Lehnt mit `Overloaded` ab, wenn alle
    /// `MAX_PINNED_GENERATIONS` (8) Vorgänger-Generationen aktiv gepinnt sind.
    pub fn try_publish_cutover(&self, new: Arc<V>) -> Result<()> {
        let mut evicted: Vec<RetainedGen<V>> = Vec::new();
        {
            let mut retained = self.retained.lock();
            let mut idx = 0usize;
            while idx < retained.len() {
                let removable = retained.get(idx).is_some_and(|r| r.gen.pins() == 0);
                if removable {
                    if let Some(old_entry) = retained.remove(idx) {
                        evicted.push(old_entry);
                    }
                } else {
                    idx = idx.saturating_add(1);
                }
            }
            if retained.len() >= MAX_PINNED_GENERATIONS {
                drop(retained);
                drop(evicted);
                return Err(ContextraError::Overloaded { retry_after_ms: 10 });
            }
            let next_cutover = new.cutover_seq();
            let next_gen = Arc::new(PinnedGen::new(new));
            let old = self.current.swap(next_gen);
            retained.push_back(RetainedGen {
                gen: old,
                superseded_at: next_cutover,
            });
        }
        // Destruktoren (`CollectionView`/`Zeroize`) laufen vollständig außerhalb des Mutex.
        drop(evicted);
        Ok(())
    }

    /// Lock-freier Fastpath bei `seq >= current.cutover_seq`; nur bei laufendem Cutover
    /// kurzer `Mutex`-Zugriff auf `retained`.
    pub fn try_acquire<P: SnapshotPin>(
        slot: &Arc<Self>,
        pin: P,
    ) -> std::result::Result<ConsistentSnapshot<P, V>, P> {
        let seq = pin.commit_seq();
        let cur = slot.current.load();
        if seq >= cur.cutover_seq {
            return Ok(ConsistentSnapshot {
                pin,
                view: Arc::clone(&cur.view),
                _prev_guard: None,
            });
        }
        let retained = slot.retained.lock();
        let found = retained
            .iter()
            .rev()
            .find(|r| seq >= r.gen.cutover_seq && seq < r.superseded_at)
            .map(|r| Arc::clone(&r.gen));
        let Some(gen_arc) = found else {
            return Err(pin);
        };
        gen_arc.active_pins.fetch_add(1, Ordering::AcqRel);
        drop(retained);
        Ok(ConsistentSnapshot {
            pin,
            view: Arc::clone(&gen_arc.view),
            _prev_guard: Some(PrevPinGuard {
                gen: gen_arc,
                slot: Arc::clone(slot),
            }),
        })
    }

    fn gc_retained_if_unpinned(&self, finished: &Arc<PinnedGen<V>>) {
        let mut evicted: Vec<RetainedGen<V>> = Vec::new();
        {
            let mut retained = self.retained.lock();
            let newest_ptr = retained.back().map(|r| Arc::as_ptr(&r.gen));
            let mut idx = 0usize;
            while idx < retained.len() {
                let should_evict = retained.get(idx).is_some_and(|r| {
                    Arc::ptr_eq(&r.gen, finished)
                        && newest_ptr != Some(Arc::as_ptr(&r.gen))
                        && r.gen.pins() == 0
                });
                if should_evict {
                    if let Some(entry) = retained.remove(idx) {
                        evicted.push(entry);
                    }
                } else {
                    idx = idx.saturating_add(1);
                }
            }
        }
        drop(evicted);
    }
}
```

In `crates/contextra-engine/src/collection/relations.rs:124-160` nutzt `cascade_plan` am HEAD bereits `self.acquire_consistent_snapshot()` `[V][cite: 14]; es wird verbindlich um die` eff_seq`-Klammerung (`CommitSeq::min(snapshot.pin.commit_seq(), self.applier.applied_seq())`) sowie in` find_paths`um`should_stop: &dyn Fn() -> bool`im Takt`DEADLINE_CHECK_STRIDE = 64`erweitert`[D]`.

  

### 4.4 Anytime-`SearchBudget`, `SearchLimiter` (L1/L2) und neue `-F`-Clippy-Gates (`B-45e`–`g`, `B-950`)

#### `SearchBudget` und `DegradedSignal` (`crates/contextra-types/src/budget.rs`)

`DegradedSignal` wird um die Varianten `SecurityIndexRebuilding`, `IndexCatchingUp` und `Graph` erweitert und als `#[non_exhaustive]` markiert `[D][cite: 3, 4].` SearchBudget`ergänzt die Methoden`signal_expired(&self, now_ns: u64) -> bool `(`now_ns >= self.signal_deadline_ns |

  

| self.cancel.load(Ordering::Relaxed)`),` remaining_ns(&self, now_ns: u64) -> u64`und`cancel(&self) `(`self.cancel.store(true, Ordering::Release)`), wobei` signal_deadline_ns`exakt`80 % `des Gesamtbudgets (`start_ns.saturating_add(total_ns / 5 * 4)`) zuweist und die letzten` 20 %`für Fusion und Hydration reserviert`[V][D]. Die Zeitquelle ist zwingend `BootClock::now()` (`CLOCK_BOOTTIME` mit `Clock::monotonic_nanos()`-Fallback, nie `Instant::now()`) `[V].

  

#### Durchgängige Verdrahtung von Admission, Signalen, Hydration und MCP

In `CollectionHandle::search_within` (`B-45e`) und `Contextra::search_within` / `recall_within` (`B-45f`) greift das Budget an vier aufeinanderfolgenden Schranken `[D]`:

  

1. **Admission (****`SearchLimiter`** **auf** **`ComputePool`****):** L1-Permits (`Micro = 1`, `Edge/Regulated <= 2`, `Standard = cores`) sind strikt von L2-Permits getrennt `[V][cite: 14]. Das Warten auf ein` OwnedSemaphorePermit`läuft in`tokio::select!`gegen`deadline_timer.sleep_until_mono_ns(budget.deadline_ns)`; läuft die Frist dort ab, kehrt der Aufruf sofort mit` hits = []`,` seq = CommitSeq(0)`,` deadline_hit = true`und`DegradedSignal::AdmissionQueue`zurück. Ein erworbenes Permit wird in den`ComputePool`-Closure verschoben und erst nach dessen tatsächlichem Ende freigegeben — auch wenn die äußere Schranke (`deadline + 2 ms`) den Aufrufer bereits freigegeben und` budget.cancel()`gesetzt hat`[V][D].
    
2. **Vorphase (****`QueryScope`****):** Prüft `budget.is_expired(now_ns)` vor dem Pin, je Filter-AST-Knoten und alle `64` Einträge im `RelationScope`. Bei Ablauf werden `hits = []`, `deadline_hit = true` und `DegradedSignal::Scope` geliefert — niemals eine Suche mit halb gebautem Filter `[D].
    
3. **Signalsuche (bis** **`signal_deadline_ns = 80 %`****,** **`DEADLINE_CHECK_STRIDE = 64`****):** `let signal_stop = |
    

| budget.signal_expired(clock.monotonic_nanos());`wird an`SearchRequest::with_should_stop(&signal_stop)`(Vektor:`FlatIndex`,` HnswIndex::search_acorn_into`,` VectorViewSnapshot::search`),` run_text_signal_stoppable(..., &signal_stop)`(Text:`search_stoppable`,` block_max_wand_search_bytes`) sowie` relations::find_paths`übergeben`[V][D]. Ein vorzeitiger Abbruch setzt `DegradedSignal::Vector` bzw. `DegradedSignal::Text`.

4. **Hydration (letzte** **`20 %`** **bis** **`deadline_ns`****) und MCP (****`B-45g`****):** Zwischen jedem Chunk-Read in `hydrate_once` bricht `budget.is_expired(now_ns)` sauber ab, lässt noch nicht geladene Treffer weg (`DegradedSignal::Hydration`, `underfilled = true`) und kürzt **niemals** ACL- oder `ErasureGate`-Prüfungen `[D][cite: 3]. In` contextra-mcp `(`src/server_tools.rs`,` src/tools_recall.rs`) reichen` contextra_search`und`contextra_recall Duration::from_millis(self.sandbox.policy().max_execution_ms)`(Default`5_000 ms [V]) direkt an `search_within` / `recall_within` durch und geben `deadline_hit`, `underfilled` und `degraded_signals` im JSON-Tool-Result aus `[D].

  

#### Durchsetzung der neuen `-F`-Clippy-Gates (`B-950`)

Das verbindliche Workspace-Zero-Panic- und Concurrency-Gate in CI und `tools/cc/gate.sh` lautet `[V][D]:` cargo clippy --workspace --lib --bins --locked -- -F clippy::unwrap_used -F clippy::expect_used -F clippy::panic -F clippy::indexing_slicing -F clippy::todo -F clippy::unimplemented -F clippy::unreachable -F clippy::await_holding_lock -F clippy::await_holding_refcell_ref -F clippy::string_slice`. Am HEAD` 557a91ed5`meldet`contextra-engine`bereits`0`Verstöße und`contextra-text/src/tokenizer.rs`wurde auf`.get(...)`umgestellt`[V][cite: 1, 23]. Vor Aktivierung des `-F`-Flags werden sämtliche übrigen Crates (`contextra-ingest`, `contextra-mcp`, `contextra-infer-http`, `contextra-cli`, `contextra`) vollständig von `&s[a..b]` auf `s.get(a..b)` mit expliziter Fehlerbehandlung und von Lock-Guards über `.await` bereinigt (abgesichert durch `await-holding-invalid-types` für alle `parking_lot`-Guards in Root-`clippy.toml`) `[V][D].

  

---

## 5. Paket D: SIMD-Vervollständigung, ARM64-NEON-Parität und Cross-ISA-Bit-Identität

### 5.1 Verifizierte Rust-`1.89.0`-ISA- und Intrinsics-Matrix (ohne Nightly)

Jede CPU-Instruktion in `contextra-simd` ist gegen die Stabilisierungsmatrix von **Rust** **`1.89.0`** **stabil** verifiziert `[Q]:

  

|**Architektur / Feature**|**Verifizierte stabile Intrinsics in Rust `1.89.0`**|**Kritische Einschränkung in Rust `1.89.0`**|
|---|---|---|
|**x86_64** **`avx512f`** (stabil seit Rust `1.89.0`) `[Q][cite: 37, 39] \|` _mm512_loadu_ps`,` _mm512_loadu_si512`,` _mm512_setzero_ps`,` _mm512_setzero_si512`,` _mm512_setzero_pd`,` _mm512_cvtepu8_epi32`,` _mm512_cvtepi32_ps`,` _mm512_cvtps_pd`,` _mm512_extractf64x4_pd`,` _mm512_extracti64x4_epi64`,` _mm512_castps512_ps256`,` _mm512_mul_ps`,` _mm512_add_ps`,` _mm512_sub_ps`,` _mm512_mul_pd`,` _mm512_add_pd`,` _mm512_storeu_pd`,` _mm512_and_si512`,` _mm512_cmpeq_epi32_mask [Q]|**`_mm512_extractf32x8_ps`** **benötigt** **`avx512dq`****!** `[Q][cite: 41] Stattdessen ausschließlich` _mm512_extractf64x4_pd`+ Casts nutzen (reines`avx512f`)` [V]. `avx512fp16` bleibt in `1.89.0` instabil `[Q].||
|**x86_64** **`avx512bw`** (stabil seit `1.89.0`)|`_mm512_cvtepu8_epi16`, `_mm512_cvtepi8_epi16`, `_mm512_madd_epi16`, `_mm512_set1_epi8`, `_mm512_unpacklo_epi8`, `_mm512_unpackhi_epi8` `[V][cite: 5] \| Sättigungsfreies` u8 × i8 -> i32`und`u8 × u8 -> u32`über 32 Elemente/Iteration (Paarsummen in`[-65.280, +130.050] << i32::MAX`)` [D]`.||
|**x86_64** **`avx512vnni`** (stabil seit `1.89.0`)|`_mm512_dpbusd_epi32` (`vpdpbusd`, Wrapping-`i32`-Addition ohne Sättigung) `[Q][cite: 40] \| Erstes Argument` u8`, zweites` i8`. Für` u8 × u8`: exakter MSB-Flip` b ^ 0x80`+`+ 128 * sum(a) `(`wrapping_shl(7)`), bit-exakt bis` dim = 65.535`(max.`|dot_biased|
|**x86_64** **`avx2`** **+** **`fma`** (stabil)|`_mm256_loadu_ps`, `_mm256_madd_epi16`, `_mm256_cvtepu8_epi16`, `_mm256_cvtepu8_epi32`, `_mm256_cvtps_pd`, `_mm256_mul_pd`, `_mm256_add_pd` `[V][cite: 5] \| Auf FMA-freien` f64`-Kernels strikt` _mm256_mul_pd`+`_mm256_add_pd`statt`_mm256_fmadd_pd [D]`.||
|**AArch64** **`neon`** (ARMv8.0-Baseline, Cortex-A53 `R0`)|`vld1q_u8`, `vld1q_f32`, `vld1_u8`, `vld1_s8`, `vmovl_u8`, `vmovl_s8`, `vmull_u8`, `vmull_s16`, `vpadalq_u16`, `vaddvq_u32`, `vaddvq_s32`, `vaddvq_f64`, `vcvt_f64_f32`, `vcvt_high_f64_f32`, `vmulq_f64`, `vaddq_f64`, `vmulq_f32`, `vaddq_f32`, `vsubq_f32` `[V][cite: 5] \| Strikte **FMA-Freiheit** (kein` vfmaq_f32`/`vfmaq_f64`) in allen SQ8-skalierten und kanonischen Distanzpfaden` [V].||
|**AArch64** **`dotprod`** (Cortex-A55/A76/Orin `R2`)|**`core::arch::asm!("udot {acc:v}.4s, {a:v}.16b, {b:v}.16b", ...)`** (stabil seit Rust `1.59.0`) `[V][Q][cite: 5, 44] \| **`core::arch::aarch64::vdotq_u32`wurde erst in Rust`1.98.0`stabilisiert**`[Q]! Auf Rust `1.89.0` ist `vdotq_u32` nicht verfügbar; der bestehende Wrapper `udot_u32` (`kernels/neon.rs:187`) bleibt verbindlich `[D]`.||

### 5.2 Vollständige Implementierung der 5 fehlenden AVX-512-Dispatch-Pfade (`0` Scalar-Fallbacks)

Am HEAD `557a91ed5` fehlen in `crates/contextra-simd/src/kernels/avx512.rs` eigene 512-Bit-Kernels für `batch_dot_u8_u8_x4`, `batch_dot_u8_i8_x4` (AVX-512BW ohne VNNI), `euclidean_sq_f32_u8`, `cosine_parts_f32_u8_scaled` und `cosine_parts_u8_u8_scaled` `[V][cite: 5]. Die folgende Zero-Indexing-Implementierung beseitigt alle Fallbacks vollständig` [D]`:

  

```rust
// crates/contextra-simd/src/kernels/avx512.rs — 5 fehlende AVX-512-Kernels (0 Indexing, Rust 1.89)

/// Hilfsfunktion für die exakte VNNI-Bias-Rückrechnung (erbt `avx512f`, kein Closure-Boundary).
///
/// # Safety
/// Aufrufer garantiert `avx512f`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f")]
#[inline]
// SAFETY: Vorbedingung (`avx512f`) im aufrufenden Kernel geprüft.
unsafe fn recover_vnni_u32(dot_r: __m512i, sum_r: __m512i) -> u32 {
    // SAFETY: `avx512f` ist per Attribut aktiv; beide Register sind gültig.
    let (db, sa) = unsafe {
        (
            u32::from_ne_bytes(hsum512_epi32_avx512(dot_r).to_ne_bytes()),
            u32::from_ne_bytes(hsum512_epi32_avx512(sum_r).to_ne_bytes()),
        )
    };
    db.wrapping_add(sa.wrapping_shl(7))
}

/// Exaktes 4-Vektor-Batch-Skalarprodukt `u8 × i8 -> i32` mit AVX-512BW (Fallback ohne VNNI).
/// Paarsumme liegt in `[-65.280, +64.770]`, daher null `i16`-Sättigung und bitgleich zu Scalar.
///
/// # Safety
/// Aufrufer garantiert `avx512f` und `avx512bw`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f", enable = "avx512bw")]
// SAFETY: Vorbedingungen (`avx512f`, `avx512bw`) im Dispatch per Laufzeit-Check geprüft.
pub(crate) unsafe fn batch_dot_u8_i8_x4_avx512bw(
    query_i8: &[i8],
    vecs_u8: [&[u8]; 4],
    out_i32: &mut [i32; 4],
) {
    let [v0_s, v1_s, v2_s, v3_s] = vecs_u8;
    let len = query_i8
        .len()
        .min(v0_s.len())
        .min(v1_s.len())
        .min(v2_s.len())
        .min(v3_s.len());
    let mut i = 0usize;
    // SAFETY: `avx512f` ist aktiv; reine Register-Nullung.
    let (mut acc0, mut acc1, mut acc2, mut acc3) = unsafe {
        (
            _mm512_setzero_si512(),
            _mm512_setzero_si512(),
            _mm512_setzero_si512(),
            _mm512_setzero_si512(),
        )
    };
    while i + 32 <= len {
        // SAFETY: `i + 32 <= len` garantiert 32 lesbare Bytes in allen fünf Slices; unaligned Load zulässig.
        unsafe {
            let q16 = _mm512_cvtepi8_epi16(_mm256_loadu_si256(
                query_i8.as_ptr().add(i) as *const __m256i
            ));
            let v0 = _mm512_cvtepu8_epi16(_mm256_loadu_si256(v0_s.as_ptr().add(i) as *const __m256i));
            let v1 = _mm512_cvtepu8_epi16(_mm256_loadu_si256(v1_s.as_ptr().add(i) as *const __m256i));
            let v2 = _mm512_cvtepu8_epi16(_mm256_loadu_si256(v2_s.as_ptr().add(i) as *const __m256i));
            let v3 = _mm512_cvtepu8_epi16(_mm256_loadu_si256(v3_s.as_ptr().add(i) as *const __m256i));
            acc0 = _mm512_add_epi32(acc0, _mm512_madd_epi16(v0, q16));
            acc1 = _mm512_add_epi32(acc1, _mm512_madd_epi16(v1, q16));
            acc2 = _mm512_add_epi32(acc2, _mm512_madd_epi16(v2, q16));
            acc3 = _mm512_add_epi32(acc3, _mm512_madd_epi16(v3, q16));
        }
        i += 32;
    }
    // SAFETY: `avx512f` ist aktiv; alle Akkumulatoren sind gültige Register.
    let (mut s0, mut s1, mut s2, mut s3) = unsafe {
        (
            hsum512_epi32_avx512(acc0),
            hsum512_epi32_avx512(acc1),
            hsum512_epi32_avx512(acc2),
            hsum512_epi32_avx512(acc3),
        )
    };
    while i < len {
        // SAFETY: `i < len` garantiert gültige Indizes in allen fünf Slices.
        unsafe {
            let q = i32::from(*query_i8.get_unchecked(i));
            s0 = s0.wrapping_add(i32::from(*v0_s.get_unchecked(i)) * q);
            s1 = s1.wrapping_add(i32::from(*v1_s.get_unchecked(i)) * q);
            s2 = s2.wrapping_add(i32::from(*v2_s.get_unchecked(i)) * q);
            s3 = s3.wrapping_add(i32::from(*v3_s.get_unchecked(i)) * q);
        }
        i += 1;
    }
    *out_i32 = [s0, s1, s2, s3];
}

/// Exaktes 4-Vektor-Batch-Skalarprodukt `u8 × u8 -> u32` mit AVX-512-VNNI (`vpdpbusd` + Bias-Korrektur).
///
/// # Safety
/// Aufrufer garantiert `avx512f`, `avx512bw` und `avx512vnni`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f", enable = "avx512bw", enable = "avx512vnni")]
// SAFETY: Vorbedingungen (`avx512f`, `avx512bw`, `avx512vnni`) im Dispatch geprüft.
pub(crate) unsafe fn batch_dot_u8_u8_x4_avx512vnni(
    query_u8: &[u8],
    vecs_u8: [&[u8]; 4],
    out_u32: &mut [u32; 4],
) {
    let [v0_s, v1_s, v2_s, v3_s] = vecs_u8;
    let len = query_u8
        .len()
        .min(v0_s.len())
        .min(v1_s.len())
        .min(v2_s.len())
        .min(v3_s.len());
    let mut i = 0usize;
    // SAFETY: `avx512f` + `avx512bw` aktiv; reine Registerkonstanten.
    let (sign_flip, ones) = unsafe { (_mm512_set1_epi8(i8::MIN), _mm512_set1_epi8(1)) };
    // SAFETY: `avx512f` aktiv; reine Register-Nullung.
    let (mut d0, mut d1, mut d2, mut d3) = unsafe {
        (
            _mm512_setzero_si512(),
            _mm512_setzero_si512(),
            _mm512_setzero_si512(),
            _mm512_setzero_si512(),
        )
    };
    // SAFETY: `avx512f` aktiv; reine Register-Nullung.
    let (mut sv0, mut sv1, mut sv2, mut sv3) = unsafe {
        (
            _mm512_setzero_si512(),
            _mm512_setzero_si512(),
            _mm512_setzero_si512(),
            _mm512_setzero_si512(),
        )
    };
    while i + 64 <= len {
        // SAFETY: `i + 64 <= len` garantiert 64 lesbare Bytes in allen fünf Slices.
        unsafe {
            let q_raw = _mm512_loadu_si512(query_u8.as_ptr().add(i) as *const __m512i);
            let q_signed = _mm512_xor_si512(q_raw, sign_flip);
            let v0 = _mm512_loadu_si512(v0_s.as_ptr().add(i) as *const __m512i);
            let v1 = _mm512_loadu_si512(v1_s.as_ptr().add(i) as *const __m512i);
            let v2 = _mm512_loadu_si512(v2_s.as_ptr().add(i) as *const __m512i);
            let v3 = _mm512_loadu_si512(v3_s.as_ptr().add(i) as *const __m512i);
            d0 = _mm512_dpbusd_epi32(d0, v0, q_signed);
            d1 = _mm512_dpbusd_epi32(d1, v1, q_signed);
            d2 = _mm512_dpbusd_epi32(d2, v2, q_signed);
            d3 = _mm512_dpbusd_epi32(d3, v3, q_signed);
            sv0 = _mm512_dpbusd_epi32(sv0, v0, ones);
            sv1 = _mm512_dpbusd_epi32(sv1, v1, ones);
            sv2 = _mm512_dpbusd_epi32(sv2, v2, ones);
            sv3 = _mm512_dpbusd_epi32(sv3, v3, ones);
        }
        i += 64;
    }
    // SAFETY: `avx512f` ist aktiv; alle Register sind gültige `__m512i`.
    let (mut s0, mut s1, mut s2, mut s3) = unsafe {
        (
            recover_vnni_u32(d0, sv0),
            recover_vnni_u32(d1, sv1),
            recover_vnni_u32(d2, sv2),
            recover_vnni_u32(d3, sv3),
        )
    };
    while i < len {
        // SAFETY: `i < len` garantiert gültige Indizes in allen fünf Slices.
        unsafe {
            let q = u32::from(*query_u8.get_unchecked(i));
            s0 = s0.wrapping_add(u32::from(*v0_s.get_unchecked(i)) * q);
            s1 = s1.wrapping_add(u32::from(*v1_s.get_unchecked(i)) * q);
            s2 = s2.wrapping_add(u32::from(*v2_s.get_unchecked(i)) * q);
            s3 = s3.wrapping_add(u32::from(*v3_s.get_unchecked(i)) * q);
        }
        i += 1;
    }
    *out_u32 = [s0, s1, s2, s3];
}

/// Exaktes 4-Vektor-Batch-Skalarprodukt `u8 × u8 -> u32` mit AVX-512BW (ohne VNNI).
///
/// # Safety
/// Aufrufer garantiert `avx512f` und `avx512bw`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f", enable = "avx512bw")]
// SAFETY: Vorbedingungen (`avx512f`, `avx512bw`) im Dispatch geprüft.
pub(crate) unsafe fn batch_dot_u8_u8_x4_avx512bw(
    query_u8: &[u8],
    vecs_u8: [&[u8]; 4],
    out_u32: &mut [u32; 4],
) {
    let [v0_s, v1_s, v2_s, v3_s] = vecs_u8;
    let len = query_u8
        .len()
        .min(v0_s.len())
        .min(v1_s.len())
        .min(v2_s.len())
        .min(v3_s.len());
    let mut i = 0usize;
    // SAFETY: `avx512f` aktiv; reine Register-Nullung.
    let (mut acc0, mut acc1, mut acc2, mut acc3) = unsafe {
        (
            _mm512_setzero_si512(),
            _mm512_setzero_si512(),
            _mm512_setzero_si512(),
            _mm512_setzero_si512(),
        )
    };
    while i + 32 <= len {
        // SAFETY: `i + 32 <= len` garantiert 32 lesbare Bytes in allen fünf Slices.
        unsafe {
            let q16 = _mm512_cvtepu8_epi16(_mm256_loadu_si256(
                query_u8.as_ptr().add(i) as *const __m256i
            ));
            let v0 = _mm512_cvtepu8_epi16(_mm256_loadu_si256(v0_s.as_ptr().add(i) as *const __m256i));
            let v1 = _mm512_cvtepu8_epi16(_mm256_loadu_si256(v1_s.as_ptr().add(i) as *const __m256i));
            let v2 = _mm512_cvtepu8_epi16(_mm256_loadu_si256(v2_s.as_ptr().add(i) as *const __m256i));
            let v3 = _mm512_cvtepu8_epi16(_mm256_loadu_si256(v3_s.as_ptr().add(i) as *const __m256i));
            acc0 = _mm512_add_epi32(acc0, _mm512_madd_epi16(v0, q16));
            acc1 = _mm512_add_epi32(acc1, _mm512_madd_epi16(v1, q16));
            acc2 = _mm512_add_epi32(acc2, _mm512_madd_epi16(v2, q16));
            acc3 = _mm512_add_epi32(acc3, _mm512_madd_epi16(v3, q16));
        }
        i += 32;
    }
    // SAFETY: `avx512f` aktiv; alle Akkumulatoren sind gültige Register.
    let (mut s0, mut s1, mut s2, mut s3) = unsafe {
        (
            u32::from_ne_bytes(hsum512_epi32_avx512(acc0).to_ne_bytes()),
            u32::from_ne_bytes(hsum512_epi32_avx512(acc1).to_ne_bytes()),
            u32::from_ne_bytes(hsum512_epi32_avx512(acc2).to_ne_bytes()),
            u32::from_ne_bytes(hsum512_epi32_avx512(acc3).to_ne_bytes()),
        )
    };
    while i < len {
        // SAFETY: `i < len` garantiert gültige Indizes in allen fünf Slices.
        unsafe {
            let q = u32::from(*query_u8.get_unchecked(i));
            s0 = s0.wrapping_add(u32::from(*v0_s.get_unchecked(i)) * q);
            s1 = s1.wrapping_add(u32::from(*v1_s.get_unchecked(i)) * q);
            s2 = s2.wrapping_add(u32::from(*v2_s.get_unchecked(i)) * q);
            s3 = s3.wrapping_add(u32::from(*v3_s.get_unchecked(i)) * q);
        }
        i += 1;
    }
    *out_u32 = [s0, s1, s2, s3];
}

/// FMA-freie quadrierte euklidische Distanz `f32` vs. SQ8-dequantisierte `u8` (reines AVX-512F).
///
/// # Safety
/// Aufrufer garantiert `avx512f`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f")]
// SAFETY: Vorbedingung (`avx512f`) im Dispatch geprüft.
pub(crate) unsafe fn euclidean_distance_sq_f32_u8_avx512(
    a: &[f32],
    b: &[u8],
    alphas: &[f32],
    mins: &[f32],
) -> f32 {
    let len = a.len().min(b.len()).min(alphas.len()).min(mins.len());
    let mut i = 0usize;
    // SAFETY: `avx512f` aktiv; reine Register-Nullung.
    let mut sum_v = unsafe { _mm512_setzero_ps() };
    while i + 16 <= len {
        // SAFETY: `i + 16 <= len` garantiert 16 lesbare Elemente in allen vier Slices.
        unsafe {
            let va = _mm512_loadu_ps(a.as_ptr().add(i));
            let vb_u8 = _mm_loadu_si128(b.as_ptr().add(i) as *const __m128i);
            let vb = _mm512_cvtepi32_ps(_mm512_cvtepu8_epi32(vb_u8));
            let valpha = _mm512_loadu_ps(alphas.as_ptr().add(i));
            let vmin = _mm512_loadu_ps(mins.as_ptr().add(i));
            let vy = _mm512_add_ps(_mm512_mul_ps(vb, valpha), vmin);
            let diff = _mm512_sub_ps(va, vy);
            sum_v = _mm512_add_ps(sum_v, _mm512_mul_ps(diff, diff));
        }
        i += 16;
    }
    // SAFETY: `avx512f` aktiv; `hsum512_ps_avx` nutzt ausschließlich `avx512f`.
    let mut sum = unsafe { hsum512_ps_avx(sum_v) };
    while i < len {
        // SAFETY: `i < len` garantiert gültige Indizes in allen vier Slices.
        unsafe {
            let y = f32::from(*b.get_unchecked(i)) * *alphas.get_unchecked(i)
                + *mins.get_unchecked(i);
            let d = *a.get_unchecked(i) - y;
            sum += d * d;
        }
        i += 1;
    }
    sum
}

/// Fester binärer Endbaum über 8 `f64`-Lanes eines `__m512d` (`avx512f`, FMA- und Indexing-frei).
///
/// # Safety
/// Aufrufer garantiert `avx512f`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f")]
#[inline]
// SAFETY: Vorbedingung (`avx512f`) im Aufrufer geprüft.
unsafe fn hsum512_pd_tree(v: __m512d) -> f64 {
    let mut arr = [0.0f64; 8];
    // SAFETY: `arr` bietet exakt 8 `f64` (64 B); `_mm512_storeu_pd` erlaubt unaligned Store.
    unsafe { _mm512_storeu_pd(arr.as_mut_ptr(), v) };
    let [a0, a1, a2, a3, a4, a5, a6, a7] = arr;
    ((a0 + a1) + (a2 + a3)) + ((a4 + a5) + (a6 + a7))
}

/// FMA-freie `f64`-Kosinus-Komponenten `f32` vs. skalierte `u8`-Codes (AVX-512F + AVX2).
///
/// # Safety
/// Aufrufer garantiert `avx512f` und `avx2`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f", enable = "avx2")]
// SAFETY: Vorbedingungen (`avx512f`, `avx2`) im Dispatch geprüft.
pub(crate) unsafe fn cosine_parts_f32_u8_scaled_avx512(
    query: &[f32],
    code: &[u8],
    inv_scales: &[f32],
    mins: &[f32],
) -> CosineSimilarityPartsF32U8 {
    let len = query
        .len()
        .min(code.len())
        .min(inv_scales.len())
        .min(mins.len());
    let mut i = 0usize;
    // SAFETY: `avx512f` aktiv; reine Register-Nullung.
    let (mut dot_v, mut na_v, mut nb_v) = unsafe {
        (
            _mm512_setzero_pd(),
            _mm512_setzero_pd(),
            _mm512_setzero_pd(),
        )
    };
    while i + 8 <= len {
        // SAFETY: `i + 8 <= len` garantiert 8 lesbare Elemente in allen vier Slices.
        unsafe {
            let vq_f32 = _mm256_loadu_ps(query.as_ptr().add(i));
            let vc_u8 = _mm_loadl_epi64(code.as_ptr().add(i) as *const __m128i);
            let vc_f32 = _mm256_cvtepi32_ps(_mm256_cvtepu8_epi32(vc_u8));
            let vis = _mm256_loadu_ps(inv_scales.as_ptr().add(i));
            let vmin = _mm256_loadu_ps(mins.as_ptr().add(i));
            let vd_f32 = _mm256_add_ps(_mm256_mul_ps(vc_f32, vis), vmin);
            let vq = _mm512_cvtps_pd(vq_f32);
            let vd = _mm512_cvtps_pd(vd_f32);
            dot_v = _mm512_add_pd(dot_v, _mm512_mul_pd(vq, vd));
            na_v = _mm512_add_pd(na_v, _mm512_mul_pd(vq, vq));
            nb_v = _mm512_add_pd(nb_v, _mm512_mul_pd(vd, vd));
        }
        i += 8;
    }
    // SAFETY: `avx512f` aktiv; alle Register gültig.
    let (mut dot, mut na, mut nb) = unsafe {
        (
            hsum512_pd_tree(dot_v),
            hsum512_pd_tree(na_v),
            hsum512_pd_tree(nb_v),
        )
    };
    while i < len {
        // SAFETY: `i < len` garantiert gültige Indizes in allen vier Slices.
        unsafe {
            let q = f64::from(*query.get_unchecked(i));
            let d = f64::from(
                f32::from(*code.get_unchecked(i)) * *inv_scales.get_unchecked(i)
                    + *mins.get_unchecked(i),
            );
            dot += q * d;
            na += q * q;
            nb += d * d;
        }
        i += 1;
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "D-93/simd-api: Rückgabetyp ist f32 nach FMA-freier f64-Akkumulation"
    )]
    CosineSimilarityPartsF32U8 {
        dot: dot as f32,
        norm_a_sq: na as f32,
        norm_b_sq: nb as f32,
    }
}

/// FMA-freie `f64`-Kosinus-Komponenten zwischen zwei skalierten `u8`-Codes (AVX-512F + AVX2).
///
/// # Safety
/// Aufrufer garantiert `avx512f` und `avx2`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f", enable = "avx2")]
// SAFETY: Vorbedingungen (`avx512f`, `avx2`) im Dispatch geprüft.
pub(crate) unsafe fn cosine_parts_u8_u8_scaled_avx512(
    a: &[u8],
    b: &[u8],
    inv_scales: &[f32],
    mins: &[f32],
) -> CosineSimilarityPartsF32U8 {
    let len = a.len().min(b.len()).min(inv_scales.len()).min(mins.len());
    let mut i = 0usize;
    // SAFETY: `avx512f` aktiv; reine Register-Nullung.
    let (mut dot_v, mut na_v, mut nb_v) = unsafe {
        (
            _mm512_setzero_pd(),
            _mm512_setzero_pd(),
            _mm512_setzero_pd(),
        )
    };
    while i + 8 <= len {
        // SAFETY: `i + 8 <= len` garantiert 8 lesbare Elemente in allen vier Slices.
        unsafe {
            let va_u8 = _mm_loadl_epi64(a.as_ptr().add(i) as *const __m128i);
            let vb_u8 = _mm_loadl_epi64(b.as_ptr().add(i) as *const __m128i);
            let va_f32 = _mm256_cvtepi32_ps(_mm256_cvtepu8_epi32(va_u8));
            let vb_f32 = _mm256_cvtepi32_ps(_mm256_cvtepu8_epi32(vb_u8));
            let vis = _mm256_loadu_ps(inv_scales.as_ptr().add(i));
            let vmin = _mm256_loadu_ps(mins.as_ptr().add(i));
            let v1 = _mm512_cvtps_pd(_mm256_add_ps(_mm256_mul_ps(va_f32, vis), vmin));
            let v2 = _mm512_cvtps_pd(_mm256_add_ps(_mm256_mul_ps(vb_f32, vis), vmin));
            dot_v = _mm512_add_pd(dot_v, _mm512_mul_pd(v1, v2));
            na_v = _mm512_add_pd(na_v, _mm512_mul_pd(v1, v1));
            nb_v = _mm512_add_pd(nb_v, _mm512_mul_pd(v2, v2));
        }
        i += 8;
    }
    // SAFETY: `avx512f` aktiv; alle Register gültig.
    let (mut dot, mut na, mut nb) = unsafe {
        (
            hsum512_pd_tree(dot_v),
            hsum512_pd_tree(na_v),
            hsum512_pd_tree(nb_v),
        )
    };
    while i < len {
        // SAFETY: `i < len` garantiert gültige Indizes in allen vier Slices.
        unsafe {
            let s = *inv_scales.get_unchecked(i);
            let m = *mins.get_unchecked(i);
            let x = f64::from(f32::from(*a.get_unchecked(i)) * s + m);
            let y = f64::from(f32::from(*b.get_unchecked(i)) * s + m);
            dot += x * y;
            na += x * x;
            nb += y * y;
        }
        i += 1;
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "D-93/simd-api: Rückgabetyp ist f32 nach FMA-freier f64-Akkumulation"
    )]
    CosineSimilarityPartsF32U8 {
        dot: dot as f32,
        norm_a_sq: na as f32,
        norm_b_sq: nb as f32,
    }
}
```

In `KernelTable::avx512_table` (`dispatch.rs:185-218`) werden nun verdrahtet: `euclidean_sq_f32_u8 = avx512::euclidean_distance_sq_f32_u8_avx512` unter `avx512f`; `cosine_parts_f32_u8_scaled` und `cosine_parts_u8_u8_scaled` auf ihre AVX-512-Kernels unter `avx512f && avx2`; unter `bw && vnni` `batch_dot_u8_u8_x4 = avx512::batch_dot_u8_u8_x4_avx512vnni` und `batch_dot_u8_i8_x4 = avx512::batch_dot_u8_i8_x4_avx512vnni`; unter `bw && !vnni` `batch_dot_u8_u8_x4 = avx512::batch_dot_u8_u8_x4_avx512bw` und `batch_dot_u8_i8_x4 = avx512::batch_dot_u8_i8_x4_avx512bw` `[D]`. Damit bleiben bei AVX-512BW **0 Scalar-Fallbacks** übrig.

  

### 5.3 Optimierte FMA-freie ARM64-NEON-Kernels (`dotprod` und Cortex-A53)

Am HEAD `557a91ed5` sind `cosine_parts_{f32,u8}_u8_scaled_neon` bereits FMA-frei in `f64` umgesetzt `[V][cite: 5], während` batch_dot_u8_u8_x4_neon*`noch viermal seriell`dot_product_u8_neon*`aufruft (ohne Register-Amortisation von`query_u8`) und` euclidean_distance_sq_f32_u8_neon`noch`vfmaq_f32`einsetzt`[V]. Beide werden durch die folgenden Zero-Indexing-Kernels ersetzt `[D]`:

  

```rust
// crates/contextra-simd/src/kernels/neon.rs — 4-fach fusionierte NEON-Batch-Kernels + FMA-freies Euklid

/// Fusioniertes 4-Vektor-Batch-Skalarprodukt `u8 × u8 -> u32` mit ARM64 `dotprod` (`R2` Jetson Orin NX).
/// Lädt `query_u8` einmal pro 16 Bytes und amortisiert über 4 parallele `udot`-Akkumulatoren.
///
/// # Safety
/// Aufrufer garantiert `neon` und `dotprod`.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon,dotprod")]
// SAFETY: Vorbedingungen (`neon`, `dotprod`) im Dispatch geprüft.
pub(crate) unsafe fn batch_dot_u8_u8_x4_neon_dotprod(
    query_u8: &[u8],
    vecs_u8: [&[u8]; 4],
    out_u32: &mut [u32; 4],
) {
    let [v0_s, v1_s, v2_s, v3_s] = vecs_u8;
    let len = query_u8
        .len()
        .min(v0_s.len())
        .min(v1_s.len())
        .min(v2_s.len())
        .min(v3_s.len());
    let mut i = 0usize;
    // SAFETY: `neon` aktiv; reine Register-Nullung.
    let (mut acc0, mut acc1, mut acc2, mut acc3) = unsafe {
        (
            vdupq_n_u32(0),
            vdupq_n_u32(0),
            vdupq_n_u32(0),
            vdupq_n_u32(0),
        )
    };
    while i + 16 <= len {
        // SAFETY: `i + 16 <= len` garantiert 16 lesbare Bytes in allen fünf Slices; `dotprod` aktiv.
        unsafe {
            let vq = vld1q_u8(query_u8.as_ptr().add(i));
            acc0 = udot_u32(acc0, vld1q_u8(v0_s.as_ptr().add(i)), vq);
            acc1 = udot_u32(acc1, vld1q_u8(v1_s.as_ptr().add(i)), vq);
            acc2 = udot_u32(acc2, vld1q_u8(v2_s.as_ptr().add(i)), vq);
            acc3 = udot_u32(acc3, vld1q_u8(v3_s.as_ptr().add(i)), vq);
        }
        i += 16;
    }
    // SAFETY: `neon` aktiv; alle Akkumulatoren sind gültige Register.
    let (mut s0, mut s1, mut s2, mut s3) = unsafe {
        (
            vaddvq_u32(acc0),
            vaddvq_u32(acc1),
            vaddvq_u32(acc2),
            vaddvq_u32(acc3),
        )
    };
    while i < len {
        // SAFETY: `i < len` garantiert gültige Indizes in allen fünf Slices.
        unsafe {
            let q = u32::from(*query_u8.get_unchecked(i));
            s0 = s0.wrapping_add(u32::from(*v0_s.get_unchecked(i)) * q);
            s1 = s1.wrapping_add(u32::from(*v1_s.get_unchecked(i)) * q);
            s2 = s2.wrapping_add(u32::from(*v2_s.get_unchecked(i)) * q);
            s3 = s3.wrapping_add(u32::from(*v3_s.get_unchecked(i)) * q);
        }
        i += 1;
    }
    *out_u32 = [s0, s1, s2, s3];
}

/// Fusioniertes 4-Vektor-Batch-Skalarprodukt `u8 × u8 -> u32` für ARMv8.0-Baseline (`R0` Cortex-A53).
/// Nutzt `vmull_u8` + `vpadalq_u16` (100 % bit-exakt, kein `dotprod` nötig).
///
/// # Safety
/// Aufrufer garantiert `neon`.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
// SAFETY: Vorbedingung (`neon`) im Dispatch geprüft.
pub(crate) unsafe fn batch_dot_u8_u8_x4_neon(
    query_u8: &[u8],
    vecs_u8: [&[u8]; 4],
    out_u32: &mut [u32; 4],
) {
    let [v0_s, v1_s, v2_s, v3_s] = vecs_u8;
    let len = query_u8
        .len()
        .min(v0_s.len())
        .min(v1_s.len())
        .min(v2_s.len())
        .min(v3_s.len());
    let mut i = 0usize;
    // SAFETY: `neon` aktiv; reine Register-Nullung.
    let (mut acc0, mut acc1, mut acc2, mut acc3) = unsafe {
        (
            vdupq_n_u32(0),
            vdupq_n_u32(0),
            vdupq_n_u32(0),
            vdupq_n_u32(0),
        )
    };
    while i + 16 <= len {
        // SAFETY: `i + 16 <= len` garantiert 16 lesbare Bytes in allen fünf Slices.
        unsafe {
            let vq = vld1q_u8(query_u8.as_ptr().add(i));
            let ql = vget_low_u8(vq);
            let qh = vget_high_u8(vq);

            let v0 = vld1q_u8(v0_s.as_ptr().add(i));
            acc0 = vpadalq_u16(acc0, vmull_u8(vget_low_u8(v0), ql));
            acc0 = vpadalq_u16(acc0, vmull_u8(vget_high_u8(v0), qh));

            let v1 = vld1q_u8(v1_s.as_ptr().add(i));
            acc1 = vpadalq_u16(acc1, vmull_u8(vget_low_u8(v1), ql));
            acc1 = vpadalq_u16(acc1, vmull_u8(vget_high_u8(v1), qh));

            let v2 = vld1q_u8(v2_s.as_ptr().add(i));
            acc2 = vpadalq_u16(acc2, vmull_u8(vget_low_u8(v2), ql));
            acc2 = vpadalq_u16(acc2, vmull_u8(vget_high_u8(v2), qh));

            let v3 = vld1q_u8(v3_s.as_ptr().add(i));
            acc3 = vpadalq_u16(acc3, vmull_u8(vget_low_u8(v3), ql));
            acc3 = vpadalq_u16(acc3, vmull_u8(vget_high_u8(v3), qh));
        }
        i += 16;
    }
    // SAFETY: `neon` aktiv; alle Akkumulatoren sind gültige Register.
    let (mut s0, mut s1, mut s2, mut s3) = unsafe {
        (
            vaddvq_u32(acc0),
            vaddvq_u32(acc1),
            vaddvq_u32(acc2),
            vaddvq_u32(acc3),
        )
    };
    while i < len {
        // SAFETY: `i < len` garantiert gültige Indizes in allen fünf Slices.
        unsafe {
            let q = u32::from(*query_u8.get_unchecked(i));
            s0 = s0.wrapping_add(u32::from(*v0_s.get_unchecked(i)) * q);
            s1 = s1.wrapping_add(u32::from(*v1_s.get_unchecked(i)) * q);
            s2 = s2.wrapping_add(u32::from(*v2_s.get_unchecked(i)) * q);
            s3 = s3.wrapping_add(u32::from(*v3_s.get_unchecked(i)) * q);
        }
        i += 1;
    }
    *out_u32 = [s0, s1, s2, s3];
}

/// FMA-freie quadrierte euklidische Distanz `f32` vs. SQ8-dequantisierte `u8` (NEON, kein `vfmaq_f32`).
///
/// # Safety
/// Aufrufer garantiert `neon`.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
// SAFETY: Vorbedingung (`neon`) im Dispatch geprüft.
pub(crate) unsafe fn euclidean_distance_sq_f32_u8_neon(
    a: &[f32],
    b: &[u8],
    alphas: &[f32],
    mins: &[f32],
) -> f32 {
    let len = a.len().min(b.len()).min(alphas.len()).min(mins.len());
    let mut i = 0usize;
    // SAFETY: `neon` aktiv; reine Register-Nullung.
    let mut sum_v = unsafe { vdupq_n_f32(0.0) };
    while i + 4 <= len {
        // SAFETY: `i + 4 <= len` garantiert 4 lesbare Elemente in allen vier Slices.
        unsafe {
            let va = vld1q_f32(a.as_ptr().add(i));
            let vy = dequant4(b, alphas, mins, i);
            let d = vsubq_f32(va, vy);
            sum_v = vaddq_f32(sum_v, vmulq_f32(d, d));
        }
        i += 4;
    }
    // SAFETY: `neon` aktiv; `sum_v` gültig.
    let mut sum = unsafe { vaddvq_f32(sum_v) };
    while i < len {
        // SAFETY: `i < len` garantiert gültige Indizes in allen vier Slices.
        unsafe {
            let y = f32::from(*b.get_unchecked(i)) * *alphas.get_unchecked(i)
                + *mins.get_unchecked(i);
            let d = *a.get_unchecked(i) - y;
            sum += d * d;
        }
        i += 1;
    }
    sum
}
```

Gemäß `SPEC §2.1` Produktversprechen 4 und `B-58` (`[V][cite: 1, 3, 5]) gilt die exakte Cross-ISA-Bit-Identität (identischer SHA-256-Digest über Top-`k`-Rankings) verbindlich für den zweistufigen produktiven Suchpfad: den **ganzzahligen SQ8-Bulk-Scan** (`u8 × u8 -> u32`und`u8 × i8 -> i32`, mathematisch exakt assoziativ auf jeder ISA) kombiniert mit dem **kanonischen FMA-freien` f64`-Rescoring** (`canonical_distance_f64`mit 8 interleavten Akkumulatoren und festem binärem Endbaum) sowie Tie-Break`(distance.total_cmp, slot)`. Die schnellen` f32`-Kernels (`cosine_distance`,` euclidean_distance`,` dot_product_distance`) sind kein Bestandteil der Bitgleichheitszusage` [V].

  

### 5.4 `ValidatedVec<'a>`, `// SAFETY:`-Vollständigkeit und `EXP-4`-Testmatrix

In `crates/contextra-simd/src/validate.rs` wird `validate_and_norm_sq_avx512` (16 `f32`/Iteration über `_mm512_cmpeq_epi32_mask(_mm512_and_si512(_mm512_castps_si512(vx), exp_mask), exp_mask) != 0` und `_mm512_add_ps(sum_v, _mm512_mul_ps(vx, vx))`) unter `#[cfg(all(target_arch = "x86_64", feature = "simd-avx512"))]` vor dem AVX2-Zweig eingehängt `[D]`. In `crates/contextra-vector/src/flat.rs:259` wird `Query::prepare(&mut self, valid: ValidatedVec<'_>)` direkt mit dem bereits in einem Speicherdurchlauf geprüften `valid.norm_sq` gespeist, sodass die redundante skalare Norm-Schleife `query.iter().map(|x| x * x).sum()` entfällt `[V][D].

  

Alle 17 im Audit gemeldeten fehlenden `// SAFETY:`-Kommentare auf Funktionszeigertypen in `crates/contextra-simd/src/dispatch.rs:99-132` (14 Typ- und Feldzeilen) und `dispatch.rs:1517-1519` (3 Test-Parameter) erhalten unmittelbar in der Vorzeile eine explizite `// SAFETY:`-Begründung, sodass `python3 tools/ctx.py unsafe` und `tests/arch/tests/safety_kommentare.rs` `0` Befunde ausweisen `[V][D].

  

Der neue Cross-ISA-Verifikationstest `crates/contextra-vector/tests/exp4_cross_isa_sha256.rs` bildet die verbindliche `EXP-4`-Matrix ab `[D]`:

  

- **Korpus und Metriken:** `2.000` deterministische 384d-Vektoren (Seed `0xE404_2026`), `50` Abfragen über `Cosine`, `Euclidean` und `DotProduct`, SQ8-Flat + segmentiertes HNSW (`tier = 512`) + `StoreRescoreReader` (`canonical_distance_f64`).
    
- **Ausführung & Pass-Kriterium:** Läuft auf `x86_64` über `Scalar`, `Avx2` und `Avx512` sowie cross-kompiliert auf `aarch64-unknown-linux-gnu` unter `qemu-aarch64 -cpu max` (`R2`/`dotprod`) und `qemu-aarch64 -cpu cortex-a53` (`R0`/ARMv8.0-Baseline). Der `SHA-256`-Digest über `(query_idx, rank, slot.0, distance_f64.to_bits())` muss über alle fünf Backends bit-identisch mit dem eingecheckten Golden-Hash übereinstimmen (`Scalar == Avx2 == Avx512 == NeonDotprod == NeonCortexA53`).
    

---

## 6. Paket E: Edge-Security, Ingest-Hardening, Betriebs-APIs, Architektur-Gates und Dual-Licensing

### 6.1 Edge-Security (`B-650`, `INV-EGRESS-1`) in `contextra-infer-http`

#### Vergleichende Recherche: SSRF- und DNS-Rebinding-Abwehr in `reqwest 0.12`

Aktuelle Rust-SSRF-Advisories und Transport-Bibliotheken (`GHSA-q537-8fr5-cw35`, `CVE-2026-27127`, `reqwest-ssrf-guard`, `acdp-safe-http`, `ressrf`) identifizieren vier reale Umgehungen von URL-String-Filtern `[Q]:

  

1. **DNS-Rebinding (TOCTOU):** Ein separater Vorab-`lookup_host` gefolgt von einem normalen `reqwest`-Request löst den Hostnamen zweimal auf; bei `TTL = 0` passiert der erste Lookup (`127.0.0.1`) und der zweite verbindet nach extern `[Q].
    
2. **IPv4-mapped IPv6 und Unspecified (****`0.0.0.0`** **/** **`::`****):** Adressen wie `::ffff:169.254.169.254` oder `0.0.0.0` umgehen asymmetrische IPv4/IPv6-Prüfungen `[Q][cite: 47]; Rusts stabiles` IpAddr::to_canonical()`(seit Rust`1.75.0 [Q]) normalisiert IPv4-mapped IPv6 verlustfrei auf `IpAddr::V4`.
    
3. **Proxy-Env-Leak:** Ohne `.no_proxy()` leitet `reqwest` Anfragen über `HTTP_PROXY`/`HTTPS_PROXY`/`ALL_PROXY` weiter, wodurch der Proxy DNS auflöst und den lokalen `dns_resolver` vollständig umgeht `[Q].
    
4. **IP-Literal-Bypass:** Für direkte IP-Literale (`http://169.254.169.254/`) ruft `reqwest` keinen `dns_resolver` auf, sodass zusätzlich eine URL-Vorprüfung zwingend erforderlich bleibt `[Q].
    

#### Verbindliche Umsetzung (`EndpointPolicy::local_only()` & `PolicyDnsResolver`)

Am HEAD `557a91ed5` ist `EndpointPolicy` in `crates/contextra-infer-http/src/client/policy.rs` als `pub struct EndpointPolicy { pub allow_remote: bool, pub allowed_remote_hosts: Vec<String>, pub allowed_unix_sockets: Vec<PathBuf> }` definiert `[V][cite: 7]. Um abwärtskompatibel (`D-194`) zu bleiben und` EndpointPolicy::LocalOnly`unmissverständlich abzubilden, wird`pub enum EndpointMode { #[default] LocalOnly, Allowlist }`eingeführt,`EndpointPolicy::local_only()`bereitgestellt und`check_endpoint`für`unix://`-Pfade zusätzlich gegen` ..`-Pfadtraversal gehärtet` [D]`. Am Transport-Layer erzwingt` build_hardened_client`zwingend`.no_proxy()`,` .redirect(reqwest::redirect::Policy::none())`, Timeouts (`connect = 5 s`,` request = 30 s`,` max_retries = 3`) und den Single-Resolution-`PolicyDnsResolver`mit`reject_if_any_forbidden`-Semantik` [Q][D]:

  

```rust
// crates/contextra-infer-http/src/client/dns_guard.rs — Verbindliche `INV-EGRESS-1`-Durchsetzung (`B-650`)

use std::io;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use reqwest::dns::{Addrs, Name, Resolve, Resolving};

/// Strikte Loopback-Prüfung gegen IPv4-mapped IPv6 (`::ffff:...`) und Unspecified (`0.0.0.0`, `::`).
/// Nutzt `IpAddr::to_canonical()` (stabil seit Rust 1.75.0).
#[inline]
pub fn is_strict_loopback(ip: IpAddr) -> bool {
    let canonical = ip.to_canonical();
    if canonical.is_unspecified() {
        return false;
    }
    canonical.is_loopback()
}

/// Betriebsmodus des Transport-Layer-DNS-Resolvers (`B-650`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum EndpointMode {
    /// Robotik-/Offline-/Edge-Standard (`INV-EGRESS-1`): ausschließlich Loopback (`127.0.0.0/8`, `::1`).
    #[default]
    LocalOnly,
    /// Freigegebener Remote-Modus (nur mit nicht-Noop `EgressAuditSink` und Allowlist).
    Allowlist,
}

/// Transport-Layer-Resolver für `reqwest::ClientBuilder::dns_resolver`.
/// Eliminiert DNS-Rebinding (TOCTOU): exakt die geprüften `SocketAddr` werden an `connect()` übergeben.
#[derive(Debug)]
pub struct PolicyDnsResolver {
    mode: EndpointMode,
}

impl PolicyDnsResolver {
    pub const fn new(mode: EndpointMode) -> Self {
        Self { mode }
    }

    /// Validiert alle aufgelösten Adressen mit `reject_if_any_forbidden`-Semantik (fail-closed).
    pub fn validate_addrs(
        mode: EndpointMode,
        host: &str,
        addrs: Vec<SocketAddr>,
    ) -> Result<Vec<SocketAddr>, io::Error> {
        if addrs.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("INV-EGRESS-1: DNS lieferte keine Adresse für '{host}' (fail-closed)"),
            ));
        }
        if mode == EndpointMode::LocalOnly {
            for addr in &addrs {
                if !is_strict_loopback(addr.ip()) {
                    return Err(io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        format!(
                            "INV-EGRESS-1: Host '{host}' löst auf Nicht-Loopback-Adresse {} auf",
                            addr.ip()
                        ),
                    ));
                }
            }
        }
        Ok(addrs)
    }
}

impl Resolve for PolicyDnsResolver {
    fn resolve(&self, name: Name) -> Resolving {
        let mode = self.mode;
        let host = name.as_str().to_string();
        Box::pin(async move {
            let resolved: Vec<SocketAddr> = tokio::net::lookup_host((host.as_str(), 0))
                .await
                .map_err(|e| {
                    Box::new(io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        format!("INV-EGRESS-1: DNS-Auflösung fehlgeschlagen für '{host}': {e}"),
                    )) as Box<dyn std::error::Error + Send + Sync>
                })?
                .collect();
            let validated = Self::validate_addrs(mode, &host, resolved)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
            let iter: Addrs = Box::new(validated.into_iter());
            Ok(iter)
        })
    }
}

/// Baut den gehärteten `reqwest::Client` (0 Redirects, kein Proxy-Env-Leak, Transport-DNS-Guard).
pub fn build_hardened_client(
    config: &crate::client::config::OllamaConfig,
) -> std::result::Result<reqwest::Client, reqwest::Error> {
    let mode = if config.policy.allow_remote {
        EndpointMode::Allowlist
    } else {
        EndpointMode::LocalOnly
    };
    reqwest::Client::builder()
        .timeout(config.request_timeout)
        .connect_timeout(config.connect_timeout)
        .read_timeout(config.read_timeout)
        .redirect(reqwest::redirect::Policy::none())
        .no_proxy()
        .dns_resolver(Arc::new(PolicyDnsResolver::new(mode)))
        .pool_max_idle_per_host(8)
        .build()
}
```

### 6.2 Ingest-Hardening (`B-600`, `B-601`, `B-602`) in `contextra-ingest`

#### `B-600`: PDF-Decompression-Bomb-Schutz auf `lopdf 0.48`

Der Codebefund aus `B-600` bestätigt sich am HEAD `557a91ed5`: `crates/contextra-ingest/src/formats/pdf/mod.rs` ruft unbegrenztes `lopdf::Document::load_mem(input)` (entpackt `ObjStm`/`XRef`-Streams ohne Größenlimit) sowie `doc.extract_text(&[page_num])` (entpackt `FlateDecode`-Seiten- und Font-Streams **vor** `ctx.budget.charge_text`) auf `[V][cite: 7]. Da Root-`Cargo.toml`bereits`lopdf = { version = "0.48", default-features = false }`pinnt`[V] und `lopdf 0.48` seit v0.45+ native Decompression-Bomb-Schranken besitzt `[Q][cite: 8, 9, 50, 51], entfällt ein schwergewichtiger Subprozess-Fork zugunsten strikter In-Process-Budgetierung` [D]`:

  

1. **Lade-Kappe:** Ersetzen von `lopdf::Document::load_mem(input)` durch `lopdf::Document::load_from_with_options(std::io::Cursor::new(input), lopdf::LoadOptions::with_max_decompressed_size(max_stream_bytes))` mit `max_stream_bytes = ctx.limits.max_decompressed_bytes.min(16 * 1024 * 1024)` (`4 MiB` im Profil `Micro`, `16 MiB` in `Edge`/`Standard`/`Regulated`) `[Q][D].
    
2. **Objektanzahl-Kappe (****`max_pdf_objects = 250_000`** **in** **`IngestLimits`****):** Direkt nach dem Laden prüft `PdfExtractor` `doc.objects.len() <= ctx.limits.max_pdf_objects` und weist Objekt-Fluten fail-closed mit `IngestError::LimitExceeded` ab `[D]`.
    
3. **Seiten-Extraktion gegen Restbudget:** `ResourceBudget` erhält `pub fn remaining_decompressed(&self) -> u64`. Pro Seite ruft `PdfExtractor` `doc.extract_text_with_limit(&[page_num], rem)` auf `[Q][cite: 9], bildet` lopdf::DecompressError::MemoryLimitExceeded`auf`IngestError::LimitExceeded { kind: LimitKind::DecompressedBytes, .. }`ab und belastet`ctx.budget.charge_decompressed(...)`unmittelbar mit den extrahierten Bytes`[D]`.
    

#### `B-601` (`ingest-office`-Feature) und `B-602` (`ChunkLimits::for_profile`)

In `crates/contextra-ingest/Cargo.toml` bleibt `default = ["fmt-text"]` minimal (Text/Markdown/Beobachtungen, `0` Office-/PDF-Abhängigkeiten für Robotik-/Minimal-Builds), ergänzt um das Bündel-Feature `ingest-office = ["fmt-docx", "fmt-pdf", "fmt-email"]` (`zip`, `quick-xml`, `lopdf`, `mail-parser`) `[V][D][cite: 1, 7].` crates/contextra/Cargo.toml`reicht das Feature`ingest-office`weiter (in`contextra-cli`standardmäßig aktiv, in`contextra`mit`--no-default-features`inaktiv)`[D]`.

  

`ChunkLimits::for_profile(profile: DeploymentProfile)` (`src/limits.rs` & `src/chunking/config.rs`) erzwingt am Eingang `MAX_INGEST_DOC_BYTES = 10 * 1024 * 1024` (`10 MiB`, fail-closed `InvalidInput`) und deckelt jeden erzeugten Chunk hart auf `max_chunk_bytes = MAX_RECORD_BYTES - 4_096` (4 KiB Metadaten-/Framing-Reserve): `Micro = 256 KiB` (`max_decompressed_bytes = 16 MiB`), `Edge = 1 MiB` (`max_decompressed_bytes = 64 MiB`), `Standard`/`Regulated = 4 MiB` (`max_decompressed_bytes = 128 MiB`) `[V][D][cite: 1, 4]. Übergroße Textblöcke werden an gültigen UTF-8-Zeichengrenzen verlustfrei geteilt, sodass ein 9-MiB-Dokument im Profil` Micro`ausnahmslos WAL-konforme Chunks`<= 256 KiB`produziert`[D]`.

  

### 6.3 Betriebs-APIs: `quiesce`, `reembed` (`B-26`), `contextra doctor` (`B-203`/`B-852`) und `B-101`

#### `Contextra::quiesce(timeout: Duration)` (`B-750`) und `LifecycleState`

`Contextra` führt `lifecycle: Arc<AtomicU8>` mit den drei monotonen Zuständen `Running (0) -> Draining (1) -> Closed (2)` (`D-199`) `[V][cite: 3].` Contextra::quiesce(&self, timeout: Duration) -> Result<QuiesceReport, ContextraError>`liefert in`Closed`sofort`Err(ContextraError::Closed)`, belässt` Running`und`Draining`unverändert (im Gegensatz zu`prepare_shutdown`bleibt die Schreibannahme offen) und pollt über`Clock::monotonic_nanos()`im 5-ms-Raster bis zum Erreichen von vier Ruhebedingungen oder Ablauf von`timeout`: (1)` text_rebuilds_pending == 0`, (2)` vector_builds_pending == 0`(inkl. Anstoß fälliger`maybe_spawn_hnsw_build`auf`ComputePool`L2), (3)`applier_lag_frames == 0 `(`engine_applied_seq >= storage.last_committed_seq()`), (4)` store_flush_active == false && store_compaction_active == false [V][D]. Läuft `timeout` ab, liefert `quiesce` ehrlich `Ok(report)` mit `deadline_hit = true` und den realen Restzählern `[V][D].

  

#### Atomarer Modellwechsel `reembed` (`B-26`)

Um Embedding-Modelle ohne Datenverlust und ohne halb umgebundene Collections zu wechseln, nutzt `CollectionHandle` die bestehende Mehr-Generationen-Architektur in vier strengen Phasen `[V][D]:

  

1. **Schatten-Generation anlegen:** `begin_reembed(new_dim, new_fingerprint)` prüft Exklusivität (kein paralleles `reembed`/`compact`) und legt eine schattierte `CollectionView` der Generation `next_gen = old_gen + 1` an (`reembed_target = Some(Arc<CollectionView>)`).
    
2. **Idempotente Batch-Migration:** Lebende Dokumente aus `old_gen` werden in Batches (`MAX_BATCH_DOCS = 64`) mit dem neuen `EmbeddingProvider` eingebettet und unter `ExpectedVersion::Exactly(doc.version)` in `next_gen` committet. Parallele Updates auf `old_gen` lösen über `ExpectedVersion::Exactly` einen deterministischen Einzel-Retry für das geänderte Dokument aus.
    
3. **Dual-Reader-Suche mit isolierter Rang-Fusion:** Während `reembed_target.is_some()` fragt die Suche sowohl `old_gen` (eingeschränkt auf noch nicht migrierte `doc_key`s) als auch `next_gen` ab. Da Kosinus-Distanzen verschiedener Embedding-Modelle nicht metrisch vergleichbar sind, erfolgt die Zusammenführung beider Generationen **ausschließlich über rangbasiertes** **`WeightedRrf`** **(****`RRF_K = 60.0`****) je Generation** mit strikter `doc_key`-Deduplizierung (genau ein Treffer je Dokument, `0` Duplikate) `[D]`.
    
4. **Atomarer Cutover:** Sobald alle lebenden Dokumente in `next_gen` vorliegen, schreibt genau ein atomarer Commit (`CommitRequest::ReembedCutover { tenant, col, new_gen, new_dim, new_fingerprint, rewritten_manifests, expected_mutation }`) die neue Bindung und publiziert `next_gen` über `ViewSlotCell::try_publish_cutover`. Ein Absturz vor Phase 4 belässt `old_gen` zu 100 % konsistent und unverändert `[D]`.
    

#### Linux-Hardware-Diagnose `contextra doctor` (`B-203`/`B-852`), `B-851` und `B-101`

`contextra-sys/src/doctor_linux.rs` exportiert `pub fn diagnose_storage_env(data_dir: &Path) -> Result<StorageEnvReport, io::Error>`, das `Contextra::doctor` in `DoctorReport` aufnimmt `[V][D]:

  

1. **`/proc/mounts`** **&** **`statfs`****:** Longest-Prefix-Match für `data_dir`, Klassifikation der `FsClass` (`Ext4`/`Xfs` zulässig; `Btrfs`/`Zfs`/`Tmpfs`/`OverlayFs`/`VirtioFs` → Befund) sowie `ext4`-Mount-Optionen (`data=ordered` + `barrier=1` erwartet; `data=journal` oder `nobarrier`/`barrier=0` → fail-closed Warnung/Befund) `[V][D].
    
2. **Eltern-Blockgerät &** **`RLIMIT_MEMLOCK`****:** Auflösen von `stat(data_dir).st_dev` → `/sys/dev/block/<maj>:<min>` → Eltern-Blockgerät `/sys/block/<dev>/queue/{fua,write_cache,logical_block_size}` `[Q][cite: 52]; Auslesen von` getrlimit(RLIMIT_MEMLOCK)`gegen`MAX_LOCKED_VAULT_BYTES (512 KiB) [V].
    
3. **`KernelCapabilities`** **&** **`fsync`****-Latenzprobe:** Ausgabe der erkannten Kernel-Fähigkeiten (`O_DIRECT`, `STATX_DIOALIGN`, `RWF_DONTCACHE`, `fallocate`) plus 4-KiB-Tempdatei-`fdatasync`-Probe (Warnung bei `< 20 µs` als Indiz für flüchtigen Cache) sowie Store-/WAL-Integrität `[V].
    
4. **Verbindliche CLI-Semantik (****`B-851`****) und** **`B-101`****:** `contextra delete` setzt ab 1.0 ausschließlich `soft = true` (logisches Retire), während `contextra erase <quelle> --stage purged` physisch löscht `[V][cite: 1]. Die Exit-Codes in` crates/contextra-cli/src/error.rs`bilden 1:1 auf`0`Erfolg,`2`Input,`3`NotFound/Config,`4`Conflict/I/O,`5`Overloaded/Corrupt,`6`Degraded/Capacity,`7`Verify-Erased-Fund/Integrity/WAL-Befund,`8`Ungültiger Beleg,`9`Deadline und`10 `PolicyViolation (`LegalHold`/`Regulated`) ab` [V]. Für `B-101` in `contextra-types` existiert `ContextraError::UnsupportedFilesystem { class: FsClass }` bereits am HEAD `[V][cite: 4]; verbindlich ergänzt werden` ContextraError::Panic(Box) `(`16 B`Payload →`size_of::() == 24 B <= 24 B`bleibt erfüllt) sowie`ObserveRejectReason::P0Overflow [V][D].
    

### 6.4 Architektur- und Hygiene-Gates (`B-952`, `B-44e`, `0` Test-`unsafe`, SBOM und Dual-Licensing)

#### `syn`-AST-API-Gate (`B-952`) und Rückstufung interner `pub fn` in `contextra-vector`

Das naive String-Match-Gate in `crates/contextra-vector/tests/registration_gate.rs:76-133` zählt auch private Module und steht ohne Spielraum am Limit `[V][cite: 1]. Es wird auf Stable` 1.89.0 `durch einen rekursiven **`syn 2.0`**-AST-Walker (MSRV` 1.68 <= 1.89.0`, MIT/Apache-2.0` [Q]) in `tests/arch/src/public_api_ast.rs` ersetzt, der ab `src/lib.rs` ausschließlich öffentlich erreichbare Module (`pub mod`) **sowie** explizite `pub use`-Reexporte aus privaten Modulen verfolgt und `#[cfg(test)]`, `#[doc(hidden)]` und optionale Feature-Module (`rabitq`, `adaptive-ef`) ausschließt `[D]`:

  

```rust
// tests/arch/src/public_api_ast.rs — `syn`-2.0-AST-Gate inkl. `pub use`-Reexport-Verfolgung (`B-952`)

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use syn::{Attribute, ImplItem, Item, UseTree, Visibility};

fn is_excluded_by_attr(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        if attr.path().is_ident("doc") {
            let mut hidden = false;
            let _ = attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("hidden") {
                    hidden = true;
                }
                Ok(())
            });
            return hidden;
        }
        if attr.path().is_ident("cfg") {
            let mut excluded = false;
            let _ = attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("test") {
                    excluded = true;
                }
                if meta.path.is_ident("feature") {
                    excluded = true;
                }
                Ok(())
            });
            return excluded;
        }
        false
    })
}

fn is_public(vis: &Visibility) -> bool {
    matches!(vis, Visibility::Public(_))
}

fn resolve_module_file(parent_dir: &Path, mod_name: &str) -> Option<PathBuf> {
    let direct = parent_dir.join(format!("{mod_name}.rs"));
    if direct.is_file() {
        return Some(direct);
    }
    let nested = parent_dir.join(mod_name).join("mod.rs");
    if nested.is_file() {
        return Some(nested);
    }
    None
}

fn collect_reexported_roots(tree: &UseTree, prefix: &mut Vec<String>, out: &mut BTreeSet<(String, Option<String>)>) {
    match tree {
        UseTree::Path(p) => {
            prefix.push(p.ident.to_string());
            collect_reexported_roots(&p.tree, prefix, out);
            let _ = prefix.pop();
        }
        UseTree::Group(g) => {
            for sub in &g.items {
                collect_reexported_roots(sub, prefix, out);
            }
        }
        UseTree::Name(n) => {
            if let Some(first) = prefix.first() {
                let target_mod = if first == "crate" || first == "self" {
                    prefix.get(1).cloned()
                } else {
                    Some(first.clone())
                };
                if let Some(m) = target_mod {
                    out.insert((m, Some(n.ident.to_string())));
                }
            }
        }
        UseTree::Rename(r) => {
            if let Some(first) = prefix.first() {
                let target_mod = if first == "crate" || first == "self" {
                    prefix.get(1).cloned()
                } else {
                    Some(first.clone())
                };
                if let Some(m) = target_mod {
                    out.insert((m, Some(r.ident.to_string())));
                }
            }
        }
        UseTree::Glob(_) => {
            if let Some(first) = prefix.first() {
                let target_mod = if first == "crate" || first == "self" {
                    prefix.get(1).cloned()
                } else {
                    Some(first.clone())
                };
                if let Some(m) = target_mod {
                    out.insert((m, None));
                }
            }
        }
    }
}

/// Zählt alle öffentlich erreichbaren `pub fn` (inkl. `pub use`-Reexporte aus privaten Modulen).
pub fn count_reachable_pub_fns(crate_src_dir: &Path) -> Result<Vec<String>, String> {
    let mut found = BTreeSet::new();
    let mut visited = BTreeSet::new();
    let lib_rs = crate_src_dir.join("lib.rs");
    walk_file(&lib_rs, crate_src_dir, "crate", None, &mut visited, &mut found)?;
    Ok(found.into_iter().collect())
}

fn walk_file(
    file_path: &Path,
    mod_dir: &Path,
    mod_prefix: &str,
    symbol_filter: Option<&BTreeSet<String>>,
    visited: &mut BTreeSet<(PathBuf, bool)>,
    found: &mut BTreeSet<String>,
) -> Result<(), String> {
    let key = (file_path.to_path_buf(), symbol_filter.is_none());
    if !visited.insert(key) {
        return Ok(());
    }
    let src = fs::read_to_string(file_path)
        .map_err(|e| format!("Lesefehler {}: {e}", file_path.display()))?;
    let ast = syn::parse_file(&src)
        .map_err(|e| format!("AST-Parsefehler {}: {e}", file_path.display()))?;
    walk_items(&ast.items, mod_dir, mod_prefix, symbol_filter, visited, found)
}

fn walk_items(
    items: &[Item],
    mod_dir: &Path,
    mod_prefix: &str,
    symbol_filter: Option<&BTreeSet<String>>,
    visited: &mut BTreeSet<(PathBuf, bool)>,
    found: &mut BTreeSet<String>,
) -> Result<(), String> {
    let mut reexports: BTreeSet<(String, Option<String>)> = BTreeSet::new();
    for item in items {
        if let Item::Use(u) = item {
            if is_public(&u.vis) && !is_excluded_by_attr(&u.attrs) {
                let mut p = Vec::new();
                collect_reexported_roots(&u.tree, &mut p, &mut reexports);
            }
        }
    }
    for item in items {
        match item {
            Item::Fn(f) if is_public(&f.vis) && !is_excluded_by_attr(&f.attrs) => {
                let name = f.sig.ident.to_string();
                if symbol_filter.is_none_or(|flt| flt.contains(&name)) {
                    found.insert(format!("{mod_prefix}::{name}"));
                }
            }
            Item::Impl(imp) if imp.trait_.is_none() && !is_excluded_by_attr(&imp.attrs) => {
                let ty_name = quote_self_ident(&imp.self_ty);
                if symbol_filter.is_none_or(|flt| ty_name.as_ref().is_some_and(|t| flt.contains(t)))
                {
                    for sub in &imp.items {
                        if let ImplItem::Fn(m) = sub {
                            if is_public(&m.vis) && !is_excluded_by_attr(&m.attrs) {
                                let prefix_ty = ty_name.as_deref().unwrap_or("<impl>");
                                found.insert(format!("{mod_prefix}::{prefix_ty}::{}", m.sig.ident));
                            }
                        }
                    }
                }
            }
            Item::Mod(m) if !is_excluded_by_attr(&m.attrs) => {
                let name = m.ident.to_string();
                let is_pub_mod = is_public(&m.vis);
                let mut exported_syms: BTreeSet<String> = BTreeSet::new();
                let mut glob_reexport = false;
                for (rmod, rsym) in &reexports {
                    if rmod == &name {
                        match rsym {
                            Some(s) => {
                                exported_syms.insert(s.clone());
                            }
                            None => glob_reexport = true,
                        }
                    }
                }
                if !is_pub_mod && !glob_reexport && exported_syms.is_empty() {
                    continue;
                }
                let child_filter = if is_pub_mod || glob_reexport {
                    None
                } else {
                    Some(&exported_syms)
                };
                let next_prefix = format!("{mod_prefix}::{name}");
                if let Some((_, inline_items)) = &m.content {
                    walk_items(inline_items, mod_dir, &next_prefix, child_filter, visited, found)?;
                } else if let Some(child_path) = resolve_module_file(mod_dir, &name) {
                    let child_dir = if child_path.ends_with("mod.rs") {
                        child_path.parent().unwrap_or(mod_dir)
                    } else {
                        mod_dir
                    };
                    walk_file(&child_path, child_dir, &next_prefix, child_filter, visited, found)?;
                }
            }
            _ => {}
        }
    }
    Ok(())
}

fn quote_self_ident(ty: &syn::Type) -> Option<String> {
    if let syn::Type::Path(tp) = ty {
        tp.path.segments.last().map(|s| s.ident.to_string())
    } else {
        None
    }
}
```

In der Nightly-CI läuft zusätzlich die semantische Gegenprobe per `cargo +nightly public-api -p contextra -p contextra-vector -p contextra-text -p contextra-types --simplified` und `cargo semver-checks check-release` gegen den letzten Release-Tag (Rustdoc-JSON bleibt auf Rust `1.89.0` Nightly-gebunden `[Q]).

  

Für `contextra-vector` (am HEAD `119` nicht-optionale + `6` `rabitq` = `125` `pub fn`, nachdem `layer_rng` bereits auf `pub(crate)` reduziert wurde `[V][cite: 1]) werden die 14 spezifizierten internen` pub fn `zurückgestuft (`acorn/naive_reference.rs`3 hinter`#[cfg(any(test, feature = "test-utils"))]`bzw.`pub(crate)`,` hnsw/sq8_bias.rs`2`pub(crate)`,` persistence/header.rs`4 +`persistence/node.rs`2 — die mit`B-356`vollständig entfallen —,`distance.rs`3`cosine_distance`/`dot_product_distance`/`euclidean_distance`→`pub(crate)`), wodurch` contextra-vector`auf`<= 105`(und nach`B-356`auf`<= 96 << 120`) sinkt` [V][D].

  

#### `0` Test-`unsafe`, `clippy.toml` Random-Seed-Verbot (`B-44e`) und CycloneDX-1.6-SBOM

Von den ursprünglich 16 Test-`unsafe` sind 11 in `crates/contextra-vector/tests/{flat_alloc,hnsw_alloc}.rs` am HEAD bereits auf `CountingAlloc` umgestellt `[V][cite: 1, 13]. Die verbleibenden 5 Stellen in` crates/contextra-text/tests/alloc_profiler.rs:47-68`werden identisch auf`contextra_sys::counting_alloc::CountingAllocstd::alloc::System`(via`contextra-sys`in`[dev-dependencies]`von`contextra-text`) umgestellt, und` tests/arch/src/lib.rs::check_unsafe `wird auf **`src/`+`tests/`+`benches/`** ausgeweitet` [V][D].

  

Root-`clippy.toml` ergänzt vier verbindliche `[[disallowed-methods]]`-Regeln (`B-44e` `[V][cite: 1, 2]):` ahash::RandomState::new`,` ahash::AHashMap::new`,` ahash::AHashSet::new`und`std::collections::hash_map::RandomState::new`.

  

Für EU-CRA-Konformität (`R-7`) erzeugt die Release- und CI-Pipeline mit `cargo-cyclonedx >= 0.5.7` (`--spec-version 1.6` nativ unterstützt `[Q][cite: 57, 58]) die SBOMs` cargo cyclonedx --spec-version 1.6 --format json --all --target x86_64-unknown-linux-gnu`sowie`--target aarch64-unknown-linux-gnu`und prüft sie per JSON-Schema-Validator`[Q][D]. `deny.toml` (`[V][cite: 2]) beschränkt alle Fremd-Crates auf permissive Lizenzen (MIT, Apache-2.0, BSD, ISC, Unicode-3.0, Zlib, CC0) und reserviert` AGPL-3.0-only OR LicenseRef-Contextra-Commercial `exklusiv für die eigenen Contextra-Crates (`D-195`).

  

---

## 7. Paket F: Benchmark-Harness, Messhygiene, EXP-1 bis EXP-6 und 1.1-Anker

### 7.1 Block-Layer-WA-Harness und Messhygiene (`block_io.rs`, `B-1071`, `B-1072`, `B-1060`–`1064`, `B-1105`)

Die Inspektion von `benchmarks/contextra-bench/src/write_counters.rs` (`[V][cite: 13]) zeigte drei Lücken: (1)` /sys/dev/block/:/stat `liest auf Partitionen nicht das **Eltern-Blockgerät** (`/sys/block//stat`), (2)` Command::new("sync").arg("-f")`erzeugt Subprozess-Overhead statt des direkten`syncfs`-Syscalls, und (3)` /proc/vmstat `(`pswpin + pswpout == 0`) sowie Thermiksensoren (`/sys/class/thermal/thermal_zone*/temp`, Pause` >= 85 °C`,` INVALID >= 88 °C`) werden im Rust-Harness nicht erfasst` [V][Q].

  

Das neue Modul `benchmarks/contextra-bench/src/block_io.rs` implementiert diese Messhygiene vollständig **ohne** **`.ok()`** (`D-93`-konform `[V][cite: 1]) und bindet sich in` r1-measure`und`scale-100k`ein`[D]`:

  

```rust
// benchmarks/contextra-bench/src/block_io.rs — Block-Layer-WA & Messhygiene (`B-1060`, `B-1071`, 0 `.ok()`)

use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

/// Vollständiger Block-I/O- und Hygiene-Snapshot (`B-1060`, `B-1071`).
#[derive(Debug, Clone, PartialEq)]
pub struct BlockIoSnapshot {
    pub parent_device: String,
    pub device_write_bytes: u64,
    pub cgroup_write_bytes: Option<u64>,
    pub proc_write_bytes: u64,
    pub swap_in_pages: u64,
    pub swap_out_pages: u64,
    pub max_temp_celsius: Option<f64>,
}

/// Ausgewertete Block-Schreibverstärkung mit maschinellem Hygiene-Verdikt.
#[derive(Debug, Clone, PartialEq)]
pub struct BlockWaReport {
    pub parent_device: String,
    pub logical_payload_bytes: u64,
    pub device_delta_bytes: u64,
    pub cgroup_delta_bytes: Option<u64>,
    pub proc_delta_bytes: u64,
    pub wa_device: f64,
    pub wa_cgroup: Option<f64>,
    pub wa_proc: f64,
    pub swap_delta_pages: u64,
    pub peak_temp_celsius: Option<f64>,
    pub thermal_pause_recommended: bool,
    pub valid: bool,
    pub invalid_reason: Option<String>,
}

/// Löst `/sys/dev/block/<maj>:<min>` über `canonicalize` auf das Eltern-Blockgerät `/sys/block/<dev>/stat` auf.
pub fn resolve_parent_block_device(dir: &Path) -> Result<(String, PathBuf), String> {
    let meta = fs::metadata(dir).map_err(|e| format!("metadata '{}': {e}", dir.display()))?;
    let dev = meta.dev();
    let major = ((dev >> 8) & 0xfff) | ((dev >> 32) & !0xfff);
    let minor = (dev & 0xff) | ((dev >> 12) & !0xff);
    let link = PathBuf::from(format!("/sys/dev/block/{major}:{minor}"));
    let real = fs::canonicalize(&link)
        .map_err(|e| format!("canonicalize '{}': {e} (tmpfs/virtuelles FS?)", link.display()))?;
    let parent_sys = if real.join("partition").exists() {
        real.parent()
            .map(Path::to_path_buf)
            .ok_or_else(|| format!("Kein Eltern-Blockgerät für '{}'", real.display()))?
    } else {
        real
    };
    let dev_name = parent_sys
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("Ungültiger Gerätename in '{}'", parent_sys.display()))?
        .to_string();
    let stat_path = PathBuf::from("/sys/block").join(&dev_name).join("stat");
    if !stat_path.is_file() {
        return Err(format!("'{}' existiert nicht", stat_path.display()));
    }
    Ok((dev_name, stat_path))
}

/// Parst Feld 7 (0-basiert Index 6: `sectors written`, 512 B/Sektor) aus `/sys/block/<dev>/stat`.
pub fn parse_block_stat_write_bytes(stat: &str) -> Result<u64, String> {
    let sectors = stat
        .split_whitespace()
        .nth(6)
        .ok_or_else(|| "Block-stat hat weniger als 7 Felder".to_string())?
        .parse::<u64>()
        .map_err(|e| format!("Block-stat Feld 7 parse: {e}"))?;
    Ok(sectors.saturating_mul(512))
}

/// Liest `(pswpin, pswpout)` strikt aus `/proc/vmstat` (Parse-Fehler werden als `Err` gemeldet).
pub fn read_vmstat_swap_pages() -> Result<(u64, u64), String> {
    let raw = fs::read_to_string("/proc/vmstat").map_err(|e| format!("/proc/vmstat: {e}"))?;
    let mut pswpin = None;
    let mut pswpout = None;
    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("pswpin ") {
            let val = rest
                .trim()
                .parse::<u64>()
                .map_err(|e| format!("/proc/vmstat pswpin parse: {e}"))?;
            pswpin = Some(val);
        } else if let Some(rest) = line.strip_prefix("pswpout ") {
            let val = rest
                .trim()
                .parse::<u64>()
                .map_err(|e| format!("/proc/vmstat pswpout parse: {e}"))?;
            pswpout = Some(val);
        }
    }
    match (pswpin, pswpout) {
        (Some(i), Some(o)) => Ok((i, o)),
        _ => Err("/proc/vmstat enthält kein pswpin/pswpout".to_string()),
    }
}

/// Liest die maximale Temperatur (°C) aller lesbaren `/sys/class/thermal/thermal_zone*/temp`.
pub fn read_max_thermal_celsius() -> Option<f64> {
    let entries = match fs::read_dir("/sys/class/thermal") {
        Ok(e) => e,
        Err(_) => return None,
    };
    let mut max_mc: Option<i64> = None;
    for entry in entries.flatten() {
        if !entry.file_name().to_string_lossy().starts_with("thermal_zone") {
            continue;
        }
        if let Ok(raw) = fs::read_to_string(entry.path().join("temp")) {
            if let Ok(mc) = raw.trim().parse::<i64>() {
                if (0..150_000).contains(&mc) {
                    max_mc = Some(max_mc.map_or(mc, |prev| prev.max(mc)));
                }
            }
        }
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "D-93/metrics: Temperatur in Milligrad Celsius < 150.000 passt exakt in f64"
    )]
    max_mc.map(|mc| mc as f64 / 1000.0)
}

fn read_cgroup_wbytes() -> Option<u64> {
    let cg = match fs::read_to_string("/proc/self/cgroup") {
        Ok(s) => s,
        Err(_) => return None,
    };
    let rel = cg.lines().find_map(|l| l.strip_prefix("0::"))?;
    let path = Path::new("/sys/fs/cgroup")
        .join(rel.trim_start_matches('/'))
        .join("io.stat");
    let raw = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(_) => return None,
    };
    let mut total = 0u64;
    let mut any = false;
    for field in raw.split_whitespace() {
        if let Some(val) = field.strip_prefix("wbytes=") {
            if let Ok(n) = val.parse::<u64>() {
                total = total.saturating_add(n);
                any = true;
            }
        }
    }
    any.then_some(total)
}

impl BlockIoSnapshot {
    /// Synchronisiert das Ziel-Dateisystem via `syncfs` und erfasst alle Zähler.
    pub fn capture(dir: &Path) -> Result<Self, String> {
        contextra_sys::durable::syncfs_dir(dir)
            .map_err(|e| format!("syncfs('{}'): {e}", dir.display()))?;
        let (parent_device, stat_path) = resolve_parent_block_device(dir)?;
        let stat_raw = fs::read_to_string(&stat_path)
            .map_err(|e| format!("{}: {e}", stat_path.display()))?;
        let device_write_bytes = parse_block_stat_write_bytes(&stat_raw)?;
        let proc_write_bytes = crate::r1::proc_io_stats()?.write_bytes;
        let cgroup_write_bytes = read_cgroup_wbytes();
        let (swap_in_pages, swap_out_pages) = read_vmstat_swap_pages()?;
        let max_temp_celsius = read_max_thermal_celsius();
        Ok(Self {
            parent_device,
            device_write_bytes,
            cgroup_write_bytes,
            proc_write_bytes,
            swap_in_pages,
            swap_out_pages,
            max_temp_celsius,
        })
    }

    /// Berechnet WA + Hygiene-Verdikt (`swap == 0`, Pause `>= 85 °C`, `INVALID >= 88 °C`).
    #[expect(
        clippy::cast_precision_loss,
        reason = "D-93/metrics: Byte-Zähler im Benchmark < 2^52"
    )]
    pub fn report_since(&self, before: &Self, logical_payload_bytes: u64) -> BlockWaReport {
        let device_delta_bytes = self
            .device_write_bytes
            .saturating_sub(before.device_write_bytes);
        let proc_delta_bytes = self.proc_write_bytes.saturating_sub(before.proc_write_bytes);
        let cgroup_delta_bytes = self
            .cgroup_write_bytes
            .zip(before.cgroup_write_bytes)
            .map(|(after, b)| after.saturating_sub(b));
        let swap_delta_pages = self
            .swap_in_pages
            .saturating_sub(before.swap_in_pages)
            .saturating_add(self.swap_out_pages.saturating_sub(before.swap_out_pages));
        let peak_temp_celsius = match (before.max_temp_celsius, self.max_temp_celsius) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (a, b) => a.or(b),
        };
        let ratio = |bytes: u64| {
            if logical_payload_bytes == 0 {
                0.0
            } else {
                bytes as f64 / logical_payload_bytes as f64
            }
        };
        let thermal_pause_recommended = peak_temp_celsius.is_some_and(|t| t >= 85.0);
        let mut invalid_reason = None;
        if swap_delta_pages > 0 {
            invalid_reason = Some(format!(
                "INVALID: Swap-I/O waehrend Messung ({swap_delta_pages} Seiten)"
            ));
        } else if let Some(temp) = peak_temp_celsius {
            if temp >= 88.0 {
                invalid_reason = Some(format!(
                    "INVALID: Thermik-Grenze verletzt ({temp:.1} C >= 88 C)"
                ));
            }
        }
        BlockWaReport {
            parent_device: self.parent_device.clone(),
            logical_payload_bytes,
            device_delta_bytes,
            cgroup_delta_bytes,
            proc_delta_bytes,
            wa_device: ratio(device_delta_bytes),
            wa_cgroup: cgroup_delta_bytes.map(ratio),
            wa_proc: ratio(proc_delta_bytes),
            swap_delta_pages,
            peak_temp_celsius,
            thermal_pause_recommended,
            valid: invalid_reason.is_none(),
            invalid_reason,
        }
    }
}
```

#### `storebench`-Härtung (`B-1105`) und Apache Otava Change-Point-Integration (`B-1071`)

Jeder Worker-Subprozess in `tools/storebench` (`worker-rss`, `worker-coldstart`, `worker-search`) wird über `systemd-run --user --scope -p MemorySwapMax=0 --collect` gestartet und vor Kaltstarts über `drop_page_cache_dir` (`POSIX_FADV_DONTNEED`) geleert, sodass `cgroup_memory_current_bytes()` den gesamten Speicher inklusive SQLite-Page-Cache erfasst `[V][D][cite: 1, 13]. In` tools/storebench/Cargo.toml`wird das optionale Benchmark-Feature`sqlite-vec `(`sqlite-vec = "=0.1.9"`,` zerocopy = "0.7"`) ergänzt, das in` SqliteBackend::open`einmalig via`std::sync::Once`und`sqlite3_auto_extension`eine`vec0`-Tabelle (`distance_metric=cosine`) registriert — streng isoliert im Tooling, niemals im Produkt` [Q][D]. In `tools/bench/bench_micro.py` wird `repeat = 5` als feste Untergrenze über alle Profile verankert (`n = 10` für Vergleichsläufe) `[V][D].

  

Zur statistischen Regressionsdetektion exportiert die Nightly-Pipeline valide Läufe (`valid == true`, `swap == 0`, `temp < 85 °C`) an **Apache Otava** (`otava analyze --config otava.yaml`, E-Divisive-Means-Algorithmus mit `window_len = 60`, `max_pvalue = 0.001`, `min_magnitude = 0.05`) `[Q][D][cite: 65, 66, 67]. Ein signifikanter Change-Point (`> +5 %` Latenz, RSS oder Block-WA) lässt den Nightly-Job fehlschlagen.

  

### 7.2 Verbindliche Experiment-Protokolle und Auswertekriterien (`EXP-1` bis `EXP-6`)

|**Exp.**|**Ziel & Workload**|**Verbindliche Durchführung & Hygiene**|**Go/No-Go-Auswertekriterium**|
|---|---|---|---|
|**`EXP-1`** (`B-1060`)|**Phase-3-VoI-Gate:** Block-WA Format 8 vs. **SST-only (****`--features exp1-sst-only-probe`****)** vs. `redb`|`100k × 2,74 KiB` & `100k × 200 B`, `grp ∈ {1, 16}`, NVMe (`R1`) + eMMC (`R0`), `n = 5`, `MemorySwapMax=0`, `block_io.rs` + SMART/EXT_CSD. `exp1-sst-only-probe` per `tests/arch` im Release-Build verboten `[V][cite: 1, 2]. \| **`WA_device < 6,0×`** bei` grp = 1`→ **Go für`Single-Truth-8R `(`WS-4`)**;` >= 6,0×`&`AB-6 `PASS → **`Blob-V6`**;` >= 6,0×`&`AB-6 `FAIL → **`O2 Format 9S`**` [V].||
|**`EXP-2`** (`B-1060`)|WAL-Write-Pfad: `4-KiB-Prezero` vs. `fallocate(0)` vs. `O_DIRECT \| pwritev2(RWF_DSYNC)`|`100k` Commits, `grp = 1` & `16` mit `AdaptiveBatchPolicy`, stationärer Store (nach `B-548`-Fix in `lsm_concurrency_bench.rs`), `n = 5`, `CoLatencyHistogram` `[V][cite: 1, 13]. \| Einzel-Commit` <= 1,2× `Roh-`fdatasync `(`<= 2,65 ms`auf R1); falls Nullung`> 40 %`WA beiträgt &`fallocate <= 1,5×`langsamer →`Micro`/`Edge`nutzen`fallocate(0) [V].||
|**`EXP-3`** (`B-1064`)|**6-Modi Cold/Warm-I/O-Matrix:** (1) `O_DIRECT` QD1, (2) `O_DIRECT` QD4, (3) `Buffered`, (4) `Buffered + fadvise_dontneed`, (5) `preadv2/pwritev2(RWF_DONTCACHE)` (Linux `>= 6.14`), (6) `S3-FIFO` vs. `SIEVE` vs. `CLOCK`|Punktlesen, `30`-Record-Rescore (`StoreRescoreReader`), Seq-Scan nach `drop_page_cache_dir`, `/proc/meminfo Cached` & `cgroup memory.stat file`, `n = 10` `[V][Q][cite: 1, 3, 68, 69]. \| Kippbedingung` M5`: Nur wenn` O_DIRECT`Kalt-p99 auf NVMe **und** eMMC`> 1,3×`langsamer als`Buffered + fadvise/RWF_DONTCACHE`→ formatneutraler Wechsel auf`BufferedNoCache [V].||
|**`EXP-4`** (`B-250`, `B-58`)|Cross-ISA SIMD-Parität & Roofline|`exp4_cross_isa_sha256` auf `x86_64` (`Scalar`, `AVX2`, `AVX-512`) und `aarch64` (`qemu-aarch64 -cpu max` & `-cpu cortex-a53`, danach R2 Jetson Orin NX) `[V][D][cite: 1, 3]. \| **Exakt bit-identischer SHA-256-Digest** über alle 5 ISA-Pfade;` 0`Scalar-Fallbacks auf AVX-512 & NEON; Durchsatz (GB/s) per`perf stat [V][D].||
|**`EXP-5`** _(DR-1)_|Crash-Diskriminator (`e2e_3_kill_during_bulk_ingest` 5/5 + `before_commit` Exit 3)|Synchronisiert mit DR-1 (`B-55`/`B-528`), hier als E2E-Abnahme gegen Release-CLI verankert `[V][cite: 3]. \|` 5/5`grün,`0`verlorene ACKs,`0`halbe Collections`[V].||
|**`EXP-6`** (`B-1069`)|**Reale Retrieval-Qualität & Rescore (****`3k`** **vs.** **`5k`****):** GermanQuAD (2.044 Queries), MIRACL-de, GerDaLIR, BEIR + geclusterte 384d-Daten + 200 Abstention-Queries|Ausschließlich MIT-/Apache-2.0-Modelle (`multilingual-e5-small` / `nomic-embed-text-v2` R0; `Qwen3-Embedding-0.6B` / `BGE-M3` R1/R2; **0 CC-BY-NC-Modelle**), Paired-Bootstrap `10.000` Resamples + Benjamini-Hochberg `[V][cite: 1, 3]. \| Release 1.0: Recall@10` >= 0,95`(real) /`>= 0,98`(geclustert), Rescore-Verlust`<= 0,01 `(`3k`Standard;`5k`nur falls`3k > 0,01`verliert). Release 1.1 Gate B-6:`ΔnDCG@10 >= +0,03`,` ECE <= 0,05`,` AUROC >= 0,80 [V][D].||

### 7.3 Minimal-additive 1.1-Anker in Release 1.0 (`WS-8`, 0 Breaking Changes) und `rtrb`-Sicherheitsgate

Am HEAD `557a91ed5` sind `FusionMode::{WeightedRrf, ConvexCombination}`, `CommitLane::{P0, P1, P2, P3}`, `FfiStatusCode` (`#[repr(i32)]`) und `BootClock::boot_uuid() -> Option<[u8; 16]>` bereits in `contextra-types/src/contracts.rs` und `contextra-ports/src/clock.rs` angelegt `[V][cite: 4]. In` WS-8 `werden diese Anker minimal-additiv vervollständigt (`size_of::() <= 24`bleibt per`const assert!`erzwungen`[V]):

  

- `SearchQuery` erhält `pub fusion_mode: FusionMode` (Default `WeightedRrf`); bei `FusionMode::ConvexCombination` liefert `CollectionHandle::search` in Release 1.0 fail-closed `Err(ContextraError::capability_unsupported("fusion_mode::convex_combination", "available in Contextra 1.1"))` `[V][D].
    
- `RetrievalConfidenceFeatures` wird in `contextra-types/src/contracts.rs` definiert und als `pub confidence_features: Option<RetrievalConfidenceFeatures>` in `SearchResponse` geführt `[V][D].
    
- `RESERVED_METADATA_PREFIX = "_ctx."` wird in `contextra-engine/src/commit/prepare.rs` gegen jeden Benutzereintrag bei `upsert`, `ingest` und `mcp` fail-closed mit `ContextraError::InvalidInput` erzwungen (einzige Ausnahme ist der validierte Relations-Kanal `_ctx.relations`) `[V][D].
    
- `ObserveRejectReason::P0Overflow` (als `#[non_exhaustive]` Enum in `contracts.rs`) und `ContextraError::Panic(Box<str>)` schließen `B-101` ab `[V][D].
    

#### Verifikation von `rtrb` (`RUSTSEC-2026-0274`) und Compile-Time-Sicherheitsgates

Die Prüfung der RustSec-Datenbank zu **`RUSTSEC-2026-0274`** (gemeldet 2026-08-04, veröffentlicht 2026-09-01) bestätigt: In `rtrb < 0.3.5` droppen `ReadChunk::commit` und `ReadChunk::commit_all` die konsumierten Elemente, **bevor** der Consumer-`head`-Zeiger vorgerückt wird; panickt ein `Drop`, erzeugt das nachfolgende Aufräumen ein **Double-Free (CWE-415) / Use-After-Free (CWE-416)** in sicherem Rust `[Q][cite: 10]. Der Fehler ist in **`rtrb 0.3.5`** (2026-08-18) und **`0.3.6`** (2026-10-25) sowie` 0.4.0`/`0.4.1`behoben; RustSec empfiehlt explizit die`0.3.x`-Linie (`>= 0.3.5`), da` 0.4.0`das Verhalten von`is_abandoned()`ändert`[Q]. Die MSRV von `rtrb` ist **Rust** **`1.38`** (`<= 1.89.0`) `[Q].

  

Daraus folgt das verbindliche dreifache Sicherheitsgate `[D]`:

  

1. **Dependency-Pin &** **`deny.toml`****-Bann:** `rtrb = ">=0.3.6, <0.4.0"` bei Nutzung in 1.1; bereits ab Release 1.0 trägt `deny.toml` unter `[bans] deny` den Eintrag `{ crate = "rtrb@<0.3.5", reason = "RUSTSEC-2026-0274 double-free/UAF in ReadChunk::commit" }` bei leerem `[advisories] ignore = []` `[V][D].
    
2. **Compile-Time-****`!needs_drop`****-Gate auf** **`P0QueueItem`****:** Selbst gegen künftige Panic-Safety-Fehler in Ringbuffern wird `P0QueueItem` als `Copy`-POD ohne jegliche `Drop`-Semantik erzwungen `[D].
    
3. **FFI-****`panic = "abort"`****-****`compile_error!`****-Gate:** Root-`Cargo.toml` verankert `[profile.release-ffi]` (`inherits = "release"`, `lto = "fat"`, `panic = "unwind"`), und das FFI-Gate schließt versehentliche `panic = "abort"`-Builds zur Compile-Zeit aus `[V][D].
    

```rust
// crates/contextra-types/src/contracts.rs — Minimal-additive 1.1-Anker & rtrb/FFI-Gates (`WS-8`, `B-101`)

/// Vornormalisierte Rohsignal-Features für Kalibrierung & Abstention in 1.1 (`D-202`, `B-715`).
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct RetrievalConfidenceFeatures {
    pub dense_top1_cos: Option<f32>,
    pub dense_margin_1_2: Option<f32>,
    pub bm25_top1_norm: Option<f32>,
    pub signal_agreement: f32,
}

/// Ablehnungsgründe der wait-freien Beobachtungsspur (`B-101`, `D-187`, `D-204`).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ObserveRejectReason {
    /// Reserve für distinkte P0-Ereignisse erschöpft (`INV-ROB-2`/`INV-ROB-9`).
    P0Overflow,
    /// Kapazität der gewählten Prioritätsspur erschöpft.
    QueueFull { lane: CommitLane },
    /// Nutzlast überschreitet Profilgrenze.
    PayloadTooLarge { bytes: usize, limit: usize },
    /// Ungültige Eingabe.
    InvalidInput(Box<str>),
    /// Store degradiert oder vergiftet.
    StoreUnavailable,
    /// Instanz fährt herunter oder ist geschlossen.
    ShuttingDown,
    /// Beobachtungspfad ist im aktuellen Profil deaktiviert.
    Disabled,
}

/// Reservierter Metadaten-Namensraum für System- und Physical-AI-Felder (`D-188`, `WS-8`).
pub const RESERVED_METADATA_PREFIX: &str = "_ctx.";

/// Prüft, ob ein Metadaten-Schlüssel im reservierten `_ctx.`-Namensraum liegt.
#[inline]
pub fn is_reserved_metadata_key(key: &str) -> bool {
    key.starts_with(RESERVED_METADATA_PREFIX)
}

/// Festgroßes, allokations- und `Drop`-freies Element der P0-SPSC-Beobachtungsspur (`B-46`, `WS-8`).
/// Garantiert zur Compile-Zeit 0 Destruktor-Panics (`RUSTSEC-2026-0274` Defense-in-Depth).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct P0QueueItem {
    pub tenant_id: u64,
    pub col_id: u32,
    pub event_code: u32,
    pub source_hash: [u8; 16],
    pub mono_ns: u64,
    pub repeat_count: u32,
    pub payload_len: u16,
    pub flags: u16,
    pub inline_payload: [u8; 256],
}

// Verbindliches Compile-Time-Sicherheitsgate gegen RUSTSEC-2026-0274 (Rust 1.89 inline const):
const _: () = {
    assert!(!core::mem::needs_drop::<P0QueueItem>());
    assert!(core::mem::size_of::<P0QueueItem>() <= 320);
};

// Verbindliches FFI-Gate für `crates/contextra-ffi/src/lib.rs` (verankert in `D-204`, `WS-8`):
// #[cfg(panic = "abort")]
// compile_error!(
//     "contextra-ffi requires panic = \"unwind\" (use --profile release or release-ffi); \
//      catch_unwind cannot protect extern \"C\" boundaries under panic = \"abort\"."
// );
```

---

## 8. Paket G: Topologischer Commit-by-Commit-Ausführungsplan für Claude Opus 5.6 High

Die folgenden **20 atomaren Commits (****`DR2-01`** **bis** **`DR2-20`****)** sind streng topologisch sortiert. Nach jedem Commit übersetzt `main` fehlerfrei und erfüllt das vollständige Basis-Gate über `tools/cc/iso.sh` (`STD_GATE` = `tools/cc/iso.sh cargo fmt --check && tools/cc/iso.sh cargo clippy -p <crates> --all-targets --locked -- -D warnings && tools/cc/iso.sh cargo clippy -p <crates> --lib --bins --locked -- -F clippy::unwrap_used -F clippy::expect_used -F clippy::panic -F clippy::indexing_slicing -F clippy::todo -F clippy::unimplemented -F clippy::unreachable -F clippy::await_holding_lock -F clippy::await_holding_refcell_ref -F clippy::string_slice && tools/cc/iso.sh cargo test -p <crates> -p contextra-arch-tests --locked && tools/cc/iso.sh cargo deny check`) `[D]`.

  

Abhängigkeiten zur parallelen DR-1-Plattformschicht sind exakt über drei Meilensteine gekoppelt:

  

- **`DR1-M1`** (`B-545`, `B-203`): `ChunkRecord` trägt `vector: Option<Vec<f32>>`; `contextra-sys` exportiert `syncfs_dir` und `diagnose_storage_env`.
    
- **`DR1-M2`** (`B-152`, `B-536`): Store implementiert `KvRead` (mit `get_many_sorted` auf `get_blocks_sync_with_qd(4)`), `IndexCache` (`Kind 4`) und `CommitSink`.
    
- **`DR1-M3`** (`B-537`, `B-153`): `Single-Truth-8R` entfernt `CSG2`/`ACT7`/`StorageEngine` im Store (`0 tokio` Ring 0/1).
    

|**Commit**|**Workstream**|**Abhängig von**|**Betroffene Crates / Dateien**|**`D-194` Schritt**|**LoC-Delta**|**Spezifischer Prüfzusatz zu `STD_GATE` & Pflicht-Rot-Probe (`R-12`)**|
|---|---|---|---|---|---|---|
|**`DR2-01`**|`WS-0` (`C0.1`/`C0.2`)|—|`docs/WORKSPACE_MAP.md`, `crates/contextra-ports/tests/vfs_io_hinweise.rs`, `crates/contextra-vector/src/{flat.rs,hnsw/acorn_filtered.rs}`|Fix|`+20 / -35`|`STD_GATE` (`contextra-ports`, `contextra-vector`) + `python3 tools/ctx.py checks` · **Rot-Probe:** `#[allow(dead_code)]` in `contextra-vector/src/flat.rs` einfügen → `vec_wp01_kein_allow_im_produktionscode` rot.|
|**`DR2-02`**|`WS-0` (`C0.4`/`C0.6`)|`DR1-M1` (`syncfs_dir`)|`benchmarks/contextra-bench/src/{block_io.rs,bin/r1_measure.rs,bin/scale_100k.rs}`, `tools/bench/bench_micro.py` (`repeat=5`)|`[Add]`|`+340 / -45`|`STD_GATE` (`contextra-bench`) · **Rot-Probe:** `swap_delta_pages = 1` und `temp = 89.0` im Unit-Test → `report.valid == false` (`INVALID`).|
|**`DR2-03`**|`WS-2` (`C2.1`)|—|`crates/contextra-simd/src/{kernels/avx512.rs,dispatch.rs}` (5 native AVX-512-Kernels + `avx512_table`)|`[Add]`|`+400 / -25`|`STD_GATE` (`contextra-simd` mit `--all-features`) · **Rot-Probe:** 1 Slot in `avx512_table` auf `scalar::*` setzen → `no_scalar_fallback_in_simd_tables` rot.|
|**`DR2-04`**|`WS-2` (`C2.2`/`C2.3`)|`DR2-03`|`crates/contextra-simd/src/{kernels/neon.rs,validate.rs,dispatch.rs}` (4-way fused NEON `batch_dot_u8_u8_x4*`, FMA-frei `euc_f32_u8`, `validate_avx512`, 17 `// SAFETY:`), `crates/contextra-vector/tests/exp4_cross_isa_sha256.rs`|`[Switch]`|`+320 / -90`|`STD_GATE` (`contextra-simd`, `contextra-vector`) + `python3 tools/ctx.py unsafe` + QEMU `aarch64` (`-cpu max` & `-cpu cortex-a53`) · **Rot-Probe:** `vfmaq_f64` statt `vmulq_f64+vaddq_f64` oder 1 fehlendes `// SAFETY:` → `EXP-4` SHA-256 bzw. `safety_kommentare` rot.|
|**`DR2-05`**|`WS-1` (`C1.1a` `B-360`)|`DR2-04`|`crates/contextra-vector/src/{flat.rs,distance.rs,index.rs}` (`FlatIndex::new_sq8_only` `pub`, `RescoreReader::read_vectors_batch`, `SearchRequest::{rescore,rescore_factor}`, `ValidatedVec` in `Query::prepare`)|`[Add]`|`+210 / -60`|`STD_GATE` (`contextra-vector`) · **Rot-Probe:** Mock-`RescoreReader` mit invertierter Distanz muss Ranking nach `canonical_distance_f64` drehen; Auslassen von `read_vectors_batch` lässt Test scheitern.|
|**`DR2-06`**|`WS-1` (`C1.1b` `B-350`)|`DR2-05`|`crates/contextra-vector/src/{hnsw/types.rs,hnsw/batch.rs,hnsw/core_insert.rs,hnsw/core_rebuild.rs,hnsw/core_search.rs,hnsw/acorn_filtered.rs,segmented_hnsw.rs,index.rs}` (vektorfreier `HnswNode`, Shared-`Arc<FlatIndex>`, `store_raw`/`raw` entfernt)|`[Remove]`|`+290 / -410`|`STD_GATE` (`contextra-vector`) + `flat_alloc`/`hnsw_alloc` · **Rot-Probe:** `size_of::<HnswNode>() > 16` bricht `const assert!`; `CountingAlloc`-Test @10k×384d prüft `< 6,5 MiB` (reißt bei `f32`-Duplikat > `15 MiB`).|
|**`DR2-07`**|`WS-1` (`C1.1c` `B-717`)|`DR2-06`, `DR1-M1` (`B-545`)|`crates/contextra-engine/src/search/{rescore.rs,signals.rs}`, `crates/contextra-engine/src/apply/{views.rs,mod.rs}` (`StoreRescoreReader` auf `0x05`/QD4, `rekey_view` auf `remapped`)|`[Switch]`|`+320 / -85`|`STD_GATE` (`contextra-engine`) · **Rot-Probe:** Abgeschnittener `ChunkRecord` im Batch-Read meldet fail-closed `Err(VectorError::Index)`; `rekey_view`-Test ohne `raw()` behält 100 % der SQ8-Vektoren.|
|**`DR2-08`**|`WS-1` (`C1.2`/`C1.3` `B-718`, `B-709`, `B-50b`)|`DR2-07`|`crates/contextra-engine/src/{compute_pool.rs,apply/views.rs,collection/mod.rs,engine.rs,search/scope.rs,search/signals.rs}` (`L2BuildExecutor`, `0 spawn_blocking`, Pre-Scope `RelationScope` + `<= 5_000` Crossover + `eff_seq` Clamp)|`[Switch]`|`+290 / -120`|`STD_GATE` (`contextra-engine`) · **Rot-Probe:** 1-%-Selektivitäts-Differenztest gegen Brute-Force + `rg tokio::task::spawn_blocking crates/contextra-engine/src` muss exakt `0` Treffer ergeben.|
|**`DR2-09`**|`WS-1` (`C1.4`/`C1.5` `B-43e`)|`DR2-08`, `DR1-M2` (`IndexCache`)|`crates/contextra-ports/src/index_cache_format.rs`, `crates/contextra-vector/src/cache_codec.rs`, `crates/contextra-text/src/cache_codec.rs`, `crates/contextra-engine/src/engine.rs` (`IndexCache` Kind 4 + `Z-9` Open/Recovery + `F-01`)|`[Add]`|`+560 / -70`|`STD_GATE` (`contextra-ports`, `contextra-vector`, `contextra-text`, `contextra-engine`) · **Rot-Probe (****`Z-9`****):** Fehlender `MandatorySync`-Cache bei laufender Suche liefert `hits == []` + `SecurityIndexRebuilding`; 1-Bit-Flip im Header liefert `Ok(None)` + Rebuild.|
|**`DR2-10`**|`WS-1` (`C1.6a` `F-11`)|`DR2-08`|`crates/contextra-engine/src/apply/view_slot.rs` (ohne `arc-swap`, Entscheidung in §4.3), `crates/contextra-engine/src/collection/relations.rs`|`[Switch]`|`+240 / -140`|`STD_GATE` (`contextra-engine`) + `RUSTFLAGS="--cfg contextra_engine_loom" tools/cc/iso.sh cargo test -p contextra-engine --test loom_cutover_snapshot --locked` · **Rot-Probe:** 8 aktiv gepinnte Generationen + 9. Cutover → `Err(ContextraError::Overloaded { .. })`.|
|**`DR2-11`**|`WS-1` (`C1.6b` `B-45e`–`g`, `B-950`)|`DR2-10`|`crates/contextra-types/src/budget.rs`, `crates/contextra-engine/src/{collection/mod.rs,search/hydrate.rs,relations/path.rs}`, `crates/contextra/src/lib.rs`, `crates/contextra-mcp/src/{server_tools.rs,tools_recall.rs}`, `tools/cc/gate.sh`|`[Add]`|`+360 / -65`|`STD_GATE` (`--workspace`) · **Rot-Probe:** Absichtliches `.await` unter `parking_lot::MutexGuard` und `&s[0..1]` → `-F`-Clippy bricht ab; `ManualClock`-Ablauf in Scope/Signal/Hydration meldet das zugehörige `DegradedSignal`.|
|**`DR2-12`**|`WS-5` (`C5.4a` `B-356`)|`DR2-09`, `DR1-M2`|`crates/contextra-vector/{Cargo.toml,src/lib.rs,src/error.rs,src/persistence/* (entfernt),src/hnsw/*}`, `capabilities.toml`|`[Remove]`|`+40 / -1.650`|`STD_GATE` (`contextra-vector`) · **Rot-Probe:** Wiedereinfügen von `contextra-sys` in `crates/contextra-vector/Cargo.toml` → `capabilities_kanten_gelten` rot.|
|**`DR2-13`**|`WS-5` (`C5.4b` `B-405`, `B-713`)|`DR2-09`, `DR1-M3`|`crates/contextra-text/{Cargo.toml,src/lib.rs,src/inverted/*,src/erasure.rs,src/stream.rs,src/wand.rs}`, `crates/contextra-engine/src/**`, `deny.toml` (`TRANSITION E29` raus)|`[Remove]`|`+310 / -2.850`|`STD_GATE` (`contextra-text`, `contextra-engine`) · **Rot-Probe:** Einfügen von `async fn probe()` in `crates/contextra-text/src/tail.rs` → `text_kein_async_im_kern` rot.|
|**`DR2-14`**|`WS-7` (`C7.1` `B-952`)|`DR2-12`|`tests/arch/{Cargo.toml,src/public_api_ast.rs,tests/public_api_gate.rs}`, `crates/contextra-vector/src/{acorn/naive_reference.rs,hnsw/sq8_bias.rs,distance.rs}`|`[Switch]`|`+270 / -110`|`STD_GATE` (`contextra-vector`, `contextra-arch-tests`) · **Rot-Probe:** Zusätzliches `pub fn` in `pub mod` (oder per `pub use` aus privatem Modul) über Budget reißt `syn`-AST-Gate; nicht re-exportiertes `pub fn` in privatem Modul bleibt ignoriert.|
|**`DR2-15`**|`WS-7` (`C7.2` `B-44e`, 0 Test-`unsafe`)|`DR2-13`|`crates/contextra-text/{Cargo.toml,tests/alloc_profiler.rs}`, `tests/arch/src/lib.rs` (`check_unsafe` inkl. `tests/`), `clippy.toml`|`[Remove]`|`+85 / -75`|`STD_GATE` (`contextra-text`, `contextra-arch-tests`) + `python3 tools/ctx.py unsafe` · **Rot-Probe:** `unsafe {}` in `crates/contextra-text/tests/` → `unsafe_nur_in_inseln` rot; `ahash::AHashMap::new()` → Clippy rot.|
|**`DR2-16`**|`WS-7` (`C7.3a` `B-650`)|—|`crates/contextra-infer-http/src/client/{dns_guard.rs,core.rs,policy.rs}`, `crates/contextra-infer-http/tests/egress_policy.rs`|`[Add]`|`+260 / -35`|`STD_GATE` (`contextra-infer-http`) · **Rot-Probe:** `http://[::ffff:169.254.169.254]:80`, `http://0.0.0.0:11434`, `302`-Redirect auf externe IP, `HTTP_PROXY`-Env und gemischte DNS-Antwort `[127.0.0.1, 8.8.8.8]` → alle `Err(EgressViolation)`.|
|**`DR2-17`**|`WS-7` (`C7.3b` `B-600`–`602`)|—|`crates/contextra-ingest/{Cargo.toml,src/formats/pdf/mod.rs,src/extractor.rs,src/limits.rs,src/chunking/config.rs}`, `crates/contextra/Cargo.toml`|`[Add]`|`+210 / -40`|`STD_GATE` (`contextra-ingest`) + `tools/cc/iso.sh cargo check -p contextra-ingest --no-default-features --locked` + `ISO_MEM=1G tools/cc/iso.sh cargo test -p contextra-ingest --all-features --locked` · **Rot-Probe:** FlateDecode-PDF-Bombe (`> 200 MiB` entpackt) bricht mit `LimitKind::DecompressedBytes` ab; 9-MiB-Doc in `Micro` liefert nur Chunks `<= 256 KiB`.|
|**`DR2-18`**|`WS-7` (`C7.4` `B-750`, `B-26`, `B-851`, `B-852`, `B-50a`)|`DR2-11`, `DR1-M1` (`B-203`)|`crates/contextra/src/{lib.rs,builder.rs}`, `crates/contextra-engine/src/{engine.rs,collection/mod.rs}`, `crates/contextra-cli/src/{commands.rs,error.rs}`, `tests/e2e/tests/e2e.rs`|`[Add]`|`+580 / -95`|`STD_GATE` (`contextra`, `contextra-cli`) + `tools/cc/iso.sh cargo build --release --locked -p contextra-cli` + `tools/cc/iso.sh cargo test -p contextra-e2e --features acceptance --locked` · **Rot-Probe:** Suche während `reembed` liefert genau 1 Treffer je Dokument; `contextra delete` lässt physische Daten unberührt (`Retired`); `Regulated` auf `tmpfs` lehnt fail-closed ab.|
|**`DR2-19`**|`WS-7` (`C7.5`) + `WS-0` (`B-1105`)|`DR2-18`|`tools/storebench/{Cargo.toml,src/backend/sqlite_backend.rs,src/measure.rs}`, `.github/workflows/{ci.yml,nightly-bench.yml}`|`[Add]`|`+240 / -30`|`STD_GATE` (`storebench`) + `cargo cyclonedx --spec-version 1.6 --format json --all` · **Rot-Probe:** `+15 %`-Stufensprung in Otava-Zeitreihen-Fixture → Exit `!= 0`.|
|**`DR2-20`**|`WS-8` (`C8.1`/`C8.2`, `B-101`)|`DR2-19`|`crates/contextra-types/src/{contracts.rs,error.rs}`, `crates/contextra-engine/src/{commit/prepare.rs,collection/mod.rs}`, `Cargo.toml` (`[profile.release-ffi]`), `deny.toml` (`rtrb < 0.3.5` Bann), `tests/arch/tests/ws8_anchors.rs`|`[Add]`|`+200 / -10`|`STD_GATE` (`--workspace`) + `python3 tools/ctx.py checks` · **Rot-Probe:** `upsert` mit `_ctx.foo` → `Err(InvalidInput)`; `FusionMode::ConvexCombination` in 1.0 → `Err(CapabilityUnsupported)`; `P0QueueItem` mit `String`-Feld → `const assert!(!needs_drop)` Compile-Fehler.|

---

## 9. Traceability-, Verifikationsmatrix und Anti-Pattern-Wächter für die Umsetzung

### 9.1 End-to-End-Traceability-Matrix (Backlogs und Befunde zu Commits und Release-1.0-Gates)

|**Backlog / Befund**|**Workstream**|**Verbindlicher Zielwert / Nachweis**|**Umgesetzt in Commit(s)**|**Release-Gate**|
|---|---|---|---|---|
|`F-15`, `B-1071`, `B-1072`, `B-1060`–`1064`, `B-1105`|`WS-0`|`0` Swap-Seiten, `< 85 °C` (`INVALID >= 88 °C`), `repeat = 5` / `n = 10`, `/sys/block/<parent>/stat` Feld 7 `* 512 B`, `cgroup memory.current`, Otava Change-Point, `EXP-1`–`EXP-6`|`DR2-01`, `DR2-02`, `DR2-19`|Gate A-4 / A-5|
|`F-07`, `B-350`, `B-360`, `B-717`|`WS-1`|`0` `raw: Vec<f32>`, `0` `HnswNode.vector`, Vektor-RAM `55,81 MiB <= 60 MiB`, Edge-Ziel `199,56 MiB <= 220 MiB` (`M4` zu messen), `StoreRescoreReader` QD4 auf `0x05`, `ΔRecall <= 0,01`|`DR2-05`, `DR2-06`, `DR2-07`|Gate A-5|
|`F-08`, `B-359`, `B-718`, `B-709`, `B-50b`|`WS-1`|`MAX_HNSW_SEGMENTS = 4`, `PARLAY_BATCH_SIZE = 512`, `0 tokio::spawn_blocking`, Settle @30k `<= 10 s` (Ziel `<= 4 s`), Pre-Scope `<= 5.000` SQ8-Scan + ACORN-1, Recall@10 `>= 0,95` / `0,98`|`DR2-06`, `DR2-08`|Gate A-5 / A-6|
|`F-01`, `F-05`, `B-43e`, `B-716`|`WS-1`|`idx-{id:016x}.cseg` Kind 4 (4-KiB-Header + AES-256-GCM-SIV / XXH3-64), `Z-9` (`MandatorySync` fail-closed vs. `RankingAsync` L2), Clean Open kalt `<= 50 ms` (`Edge`/`Std`) / `<= 300 ms` (`Micro`), `eff_seq` Clamp|`DR2-09`|Gate A-5|
|`F-11`, `B-45e`–`g`, `B-712`, `B-950`|`WS-1`|`ViewSlotCell` auf `RwLock` (§4.3) (`MAX_PINNED_GENERATIONS = 8`, `Overloaded`, `0 u64::MAX`-Sentinel), `SearchBudget` (`80 %`, Stride `64`, `CLOCK_BOOTTIME`), L1/L2-Permits, MCP `max_execution_ms`, `-F` Clippy (`await_holding_lock`, `string_slice`)|`DR2-10`, `DR2-11`|Gate A-2 / A-6 / B-1|
|`F-09`, `B-250`, `B-252`, `B-58`|`WS-2`|`0` Scalar-Fallbacks AVX-512/NEON, 4-way fused NEON `udot` (`asm!`, Rust `1.89.0` stabil) + Cortex-A53, FMA-frei `f64`, `ValidatedVec` Single-Pass, 17 `// SAFETY:`, `EXP-4` SHA-256 bit-identisch|`DR2-03`, `DR2-04`, `DR2-05`|Gate A-5|
|`B-356`, `B-405`, `B-713`, `B-951`|`WS-5`|`contextra-vector`: `0 contextra-sys`/`MmapIndex`/`unsafe`; `contextra-text`: `0 futures`/`async fn`/`tokio`; `contextra-engine` auf Sync-Ports; `TRANSITION E29` gestrichen|`DR2-12`, `DR2-13`|Gate A-2 / A-4|
|`F-14`, `B-952`, `B-44e`, `B-650`, `B-600`–`602`, `B-750`, `B-26`, `B-851`, `B-852`, `B-50a`, `B-101`|`WS-7`|`syn`-AST-Gate inkl. `pub use` + Nightly `cargo-public-api`/`semver-checks`, `vector pub fn <= 112` (`<= 96` nach `B-356`), `0` Test-`unsafe`, `clippy.toml` Seed-Verbot, `PolicyDnsResolver` + `.no_proxy()`, `lopdf 0.48` Bomb-Limit, `ingest-office`, `quiesce`, `reembed`, `doctor` HW-Check, CDX 1.6|`DR2-14`–`DR2-19`|Gate A-2 / A-7 / A-8|
|`F-10`, `F-12`, `WS-8` (`rtrb`, `B-46`–`48`, `B-151`, `B-715`)|`WS-8`|`FusionMode`, `RetrievalConfidenceFeatures`, `_ctx.`-Reservierung, `CommitLane`, `boot_uuid`, `FfiStatusCode`, `ObserveRejectReason::P0Overflow`, `ContextraError::Panic`, `P0QueueItem` `!needs_drop`-Gate, `rtrb < 0.3.5` Bann (`RUSTSEC-2026-0274`), `[profile.release-ffi]`|`DR2-20`|Gate A / 1.1-Anker|

### 9.2 Implementierungs-Checkliste und Anti-Pattern-Wächter für Claude Opus 5.6 High

Folgende zehn unverhandelbare Wächterregeln sind vor jedem Commit (`DR2-01` bis `DR2-20`) zu prüfen `[V][D]`:

1. **Niemals** **`vdotq_u32`** **auf Rust** **`1.89.0`** **verwenden:** `core::arch::aarch64::vdotq_u32` wurde erst in Rust `1.98.0` stabilisiert `[Q][cite: 6]. Auf ARM64` dotprod`bleibt der stabile Inline-Assembler-Wrapper`udot_u32 `(`kernels/neon.rs:187`) verbindlich` [V].
    
2. **Niemals** **`_mm512_extractf32x8_ps`** **unter reinem** **`avx512f`** **verwenden:** Dieses Intrinsic erfordert `avx512dq` `[Q][cite: 41]. 512→256-Reduktionen nutzen stets` _mm512_extractf64x4_pd`(reines`avx512f`)` [V], und AVX-512-Hilfsfunktionen tragen `#[target_feature]` statt nicht-annotierter Closures.
    
3. **Niemals Vektordaten in** **`HnswNode`** **belassen oder** **`FlatIndex::store_raw`** **reaktivieren:** Jede `Vec<f32>`- oder doppelte `Vec<u8>`-Kopie in `HnswNode` sprengt sofort das `60 MiB`-Vektor-Gate und das `220 MiB`-Edge-Limit `[D]`.
    
4. **Niemals** **`tokio::task::spawn_blocking`** **oder direktes** **`rayon::join`** **außerhalb von** **`compute_pool.rs`** **aufrufen:** Suche (`L1`), HNSW-Bau (`L2` über `L2BuildExecutor`), Text-Rebuild (`L2`) und Argon2id (`L2`) laufen ausschließlich über `ComputePool` mit bis zum Funktionsende gehaltenem `OwnedSemaphorePermit` `[V][D].
    
5. **Niemals** **`IndexCache`****-Prüfsummenfehler als Hard-Error propagieren oder** **`MandatorySync`****-Miss ohne Fail-Closed öffnen:** Defekte/veraltete `idx-*.cseg`-Dateien liefern fail-soft `Ok(None)`; fehlende `MandatorySync`-Schichten (`VisTable`, `MetadataIndex`, `RelationIndex`) blockieren Suchtreffer fail-closed (`hits = []` + `SecurityIndexRebuilding`) bis zum Abschluss des synchronen `BorrowingScan` `[V][D].
    
6. **Niemals** **`reqwest`** **ohne** **`.no_proxy()`****,** **`.redirect(Policy::none())`** **und** **`PolicyDnsResolver`** **bauen:** Reine String-Checks oder doppelte DNS-Lookups lassen DNS-Rebinding und Proxy-Env-Leaks zu (`INV-EGRESS-1`) `[Q][D].
    
7. **Niemals** **`lopdf::Document::load_mem`** **oder** **`doc.extract_text`** **ohne Decompression-Limit aufrufen:** Zwingend `load_from_with_options` + `LoadOptions::with_max_decompressed_size` + `extract_text_with_limit` verwenden `[Q][D].
    
8. **Niemals Panicking-Indexing (****`arr[i]`****,** **`&s[a..b]`****),** **`.unwrap()`****,** **`.expect()`****,** **`.ok()`** **(****`D-93`****) oder** **`#[allow(...)]`** **in Produktionscode von** **`contextra-vector`** **einführen:** Alle Array-/Slice-Zugriffe laufen über Destrukturierung, `.get(...)`, `first_chunk::<N>()` oder Iteratoren; jeder Cargo-Lauf erfolgt über `tools/cc/iso.sh` mit `--locked` `[V].
    
9. **Niemals** **`rtrb < 0.3.5`** **zulassen oder** **`P0QueueItem`** **mit** **`Drop`****-Feldern anreichern:** `RUSTSEC-2026-0274` wird doppelt über `deny.toml`-Bann (`rtrb@<0.3.5`, Zielpin `>=0.3.6, <0.4.0`) und `const { assert!(!core::mem::needs_drop::<P0QueueItem>()); }` ausgeschlossen `[Q][D].
    
10. **Niemals Benchmark-Baselines aus einem Lauf mit** **`swap > 0`****,** **`temp >= 88 °C`****,** **`tmpfs`** **oder** **`repeat < 5`** **übernehmen:** Nur `valid == true`-Messungen aus `systemd-run --user --scope -p MemorySwapMax=0` über `block_io.rs` bilden belastbare Evidenz (`B-1071`, `B-1072`) `[V][D].