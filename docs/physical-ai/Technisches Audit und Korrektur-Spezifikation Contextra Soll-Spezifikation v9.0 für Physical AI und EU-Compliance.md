# Technisches Audit und Korrektur-Spezifikation: Contextra Soll-Spezifikation v9.0 für Physical AI und EU-Compliance

Die Soll-Spezifikation **Contextra v9.0** (Stand 16.12.2026) entwirft ein tragfähiges Grundkonzept für ein autarkes Robotik-Langzeitgedächtnis — namentlich die strikte Entkopplung von Echtzeit-Regelkreisen (`INV-ROB-1`), den Verzicht auf `mmap` als Standard-Lesepfad, die evidenzbasierte Freigabeleiter (`G0–G5`) und den konsequenten Offline-Betrieb ohne Cloud-Egress. **Im vorliegenden Stand ist die Spezifikation jedoch nicht abnahmefähig.** Eine systematische Prüfung aus Perspektive der Rust-Systemprogrammierung, Durability, Concurrency, RAG-Speicherkerne, Regelungstechnik und EU-Regulatorik (bewusst unter vollständiger Ausblendung jedes aktuellen Implementierungsstands) identifiziert **7 kritische Architektur- und Mathematik-Blocker (P0)** sowie schwerwiegende Systems-, Krypto-, Schnittstellen- und Konsistenzmängel — darunter **9 Referenz- und Definitionslücken**, **4 Invarianten-Defekte** und **10 Release-/Phasen-Konflikte**.

  

Die schwerwiegendsten Defekte liegen in widersprüchlichen harten Budgets, fehlerhaften Algorithmen und unterschätzten Linux- sowie Compliance-Anforderungen. Im Edge-Profil summieren sich die in v9.0 festgeschriebenen Teilkappen zusammen mit konservativen Index- und Cache-Schätzungen auf **1.027 MiB** und sprengen das harte 512-MiB-Budget um mehr als das Doppelte — allein die expliziten Festlegungen für MemTable-Peak, `TxBuffer` und Compaction liegen bei `640 MiB`. Die `ENOSPC`-Löschreserve (`16 MiB` in Edge) ist mathematisch zu klein, um bei 100 % vollem Flash auch nur eine einzige maximale SSTable- oder `CSG2`-Datei atomar umzuschreiben. Der spezifizierte PID-Latenzregler kehrt durch den Faktor `(50 − 200)` das Vorzeichen um, erzeugt bei Lastspitzen **positives Feedback** und treibt die Latenz in die Sättigung. Der Lyapunov-Driftwächter kollabiert als Teleskopsumme bei konstantem Stufendrift auf exakt `0`. Die Abstention-Kalibrierung auf RRF-Rangscores scheitert strukturell am eigenen AUROC-Gate, weil RRF Rohscore-Magnituden verwirft. Auf Compliance-Ebene verhindert ein segmentspezifischer `CryptoShred`-Schlüssel die gezielte Einzelsubjekt-Löschung nach Art. 17 DSGVO, während das Zusammenspiel aus **EU-Maschinenverordnung (ab 20.01.2027)**, **EU AI Act (Art. 12/19/26)**, **Cyber Resilience Act (seit 11.09.2026 / voll ab 11.12.2027)** und **DIN EN ISO/IEC 27555:2025-09** konzeptionell noch nicht aufgelöst ist.

  

Wo im Folgenden Leistungs- oder Latenzwerte für noch nicht gebaute Komponenten genannt werden, handelt es sich ausdrücklich um analytische Modellrechnungen bzw. Literaturwerte, nicht um Messwerte auf Zielhardware — eine echte Hardware-Validierung auf den neu definierten Referenzgeräten R0–R2 bleibt zwingendes Freigabe-Gate. Alle Befunde werden unmittelbar in implementierungsreife Korrekturen für eine widerspruchsfreie **Soll-Spezifikation v9.1** übersetzt.

  

|**Priorität**|**Bereich**|**Kernbefund in Soll-Spezifikation v9.0**|**Verbindliche Korrektur für v9.1**|
|---|---|---|---|
|**P0-1**|Speicherbudget & Concurrency (Kap. 2.5, 5.4, 5.6, 6.1)|Explizite Kappen (`640 MiB`) plus Index-/Cache-Schätzungen erreichen `1.027 MiB` im `512 MiB`-Edge-Profil; Compaction-Peak (`256 MiB [F]`) überschreitet das gesamte `Micro`-Profil (`128 MiB`).|Interaktives `SSI`/`TxBuffer` streichen (`submit_commit` + Dokument-OCC + MVCC); profilskalierte Streaming-Compaction; SQ8-in-RAM + `pread`/`O_DIRECT`-`f32`-Rescoring (`400 MiB` Edge / `112 MiB` Micro).|
|**P0-2**|Durability & `ENOSPC` (Kap. 2.5, 3.1 R-10, 5.2, 13.1)|`RESERVE` (`4 / 16 / 64 MiB`) reicht nicht zum Copy-on-Write-Umschreiben einer `8 / 64 / 256 MiB`-Datei; CoW-FS (`btrfs`/`ZFS`) hebeln Unlink-Freigabe aus.|Harte Kopplung `MAX_FILE_BYTES ≤ 0,33 · erase_reserve_bytes` (`4 / 16 / 64 MiB` Dateien vs. `16 / 64 / 192 MiB` Reserve); Fail-Closed-Ablehnung von CoW-FS.|
|**P0-3**|Adaptive Regelung (Kap. 9.2, 9.8)|PID-Formel multipliziert mit `(50 − 200) = −150` (positives Feedback) und integriert doppelt; Lyapunov-KL kollabiert als Teleskopsumme und liefert `0` bei Stufendrift sowie `NaN` bei `d = 0`.|Diskreter Velocity-PI-Regler (einfacher Integrator, vorzeichenkorrekt); Ersatz von Lyapunov-KL durch JSD-CUSUM + Catoni-CUSUM mit gestufter Eskalation.|
|**P0-4**|RAG-Pipeline & Abstention (Kap. 6.1.4, 6.5, 6.6)|Post-Truncation-Filterung in Schritt 8 lässt Treffer verhungern und verletzt `INV-SEARCH-3`; RRF-Kalibrierung scheitert an OOD-Abstention; ACORN verwechselt Build-Time-`γ` mit Query-Time.|`RoaringBitmap`-Pre-Scope vor Signalausführung; exakter SQ8-Bitmap-Scan bei Selektivität `≤ 5 %` (Modell: `~0,44 ms`, `100 %` Recall); Kalibrierung auf Rohsignal-Features (nicht RRF).|
|**P0-5**|Compliance, Krypto & Löschen (Kap. 0.5, 8.3, 10.6–10.8)|Segment-DEK widerspricht Einzelsubjekt-`CryptoShred`; `verify-erased` per Hash-Scan versagt bei Verschlüsselung & Embeddings; fehlende Garantiegrenzen in Kap. 10.6; Normenkonflikt Art. 17 DSGVO vs. AI Act/MaschinenVO.|Subject-DEK + Widerrufsliste (NIST SP 800-88 Rev. 2); zweistufiges entschlüsseltes + Rohbyte-`verify-erased`; explizite Garantiegrenzen; `RetentionClass` + `LegalHold` + PII-freies Audit-Log.|
|**P0-6**|Concurrency, Rust-FFI & Echtzeitgrenze (Kap. 3.1, 3.2, 12.2)|`INV-ROB-2` (begrenzt, blockierungsfrei) + `INV-ROB-9` (P0 nie verwerfen) verletzen das Schubfachprinzip; R-1 vergisst `await_holding_lock`; R-9 (`overflow-checks`) kann `extern "C"` unter Rust ≥ 1.81 zum Prozess-Abort treiben.|Deterministisches P0-Coalescing + `CTX_ERR_P0_OVERFLOW`; `catch_unwind` + `struct_size` + `ctx_str`-Slices in C-ABI; normative Tokio-/ComputePool-/Ringpuffer-Topologie.|
|**P0-7**|Linux-I/O, UMA & `fsyncgate` (Kap. 5.2–5.3, 5.7, 13.2)|Gepuffertes `pread` doppelt Daten im Linux Page Cache (GPU-OOM-Gefahr auf Jetson UMA / cgroup v2); `recover_from_poison` ignoriert `errseq_t`-Datenverlust; Notabschaltung committet vor Reflexionsstopp.|`O_DIRECT` (4 KiB aligned) + S3-FIFO als einziger Block-Cache (kein nicht-scan-resistentes SIEVE); `POSIX_FADV_DONTNEED` nach `fsync`; Cold-Reload bei Poison; Notabschaltung stoppt Reflexion zuerst.|
|**P1 / P2**|Zeitmodell, Graph, ROS 2, Krypto-Hygiene & Spec-Hygiene|`boot_id` ohne Gesamtordnung & fehlendes `CLOCK_BOOTTIME`; `StepFloor`-Bug; TPM2-OTA-Lockout; Export-Widerspruch; ROS-2-Services statt Actions; Miri-Syscall-Lücke; 9 Referenz-/Definitionslücken & 10 Phasen-Konflikte.|Persistiertes `(boot_epoch, boottime_ns)`; `access_count`-basiertes `StepFloor`; `systemd-pcrlock` + HPKE (RFC 9180); ROS-2-Actions für `erase`/`export`; bereinigter Phasenplan & R0–R2-Definitionen.|

---

## 1. Systemarchitektur, Concurrency-Modell und RAM-Budget

Eine robuste Physical-AI-Speicherengine muss ihre Speicher-, Thread- und Synchronisationsgrenzen auch unter maximaler gleichzeitiger Last einhalten können. Auf eingebetteten Robotik-Plattformen — insbesondere auf der im Feld weit verbreiteten **NVIDIA-Jetson-ARM64-Unified-Memory-Architektur (UMA)**, bei der Visual SLAM, TensorRT-Perzeption und lokale Sprachmodelle denselben physischen DRAM teilen — führt jede nicht budgetierte Speicherspitze zu unkontrollierten Kernel-Freezes oder OOM-Kills. Die korrigierte Zielarchitektur **v9.1** löst die strukturellen Engpässe von v9.0 auf, indem sie Ein- und Ausgabepfade, Executor-Pools, Speicherbudgets und Compliance-Zonen hart voneinander entkoppelt.

  

### 1.1 Das 1.027-MiB-Paradoxon im Speicherbudget (Blocker P0-1)

Kapitel 2.5 und Abnahmekriterium A-7 von v9.0 definieren `max_ram_mb` als hartes Budget (`128 MiB` in Micro, `512 MiB` in Edge bei 100.000 Chunks × 384 Dimensionen) und garantieren in Kapitel 13.4, dass eine Überschreitung Eviction statt Out-of-Memory auslöst. Gleichzeitig fixieren die Kapitel 5.4, 5.6 und 6.1 komponentenbezogene Obergrenzen mit Verbindlichkeit `[F]` (Festlegung), deren Summe das Profilbudget rechnerisch massiv überschreitet.

  

Die analytische Zerlegung zeigt vier kumulative Konstruktionsfehler im v9.0-Speichermodell. Erstens legt Kapitel 5.4 `max_memory_bytes = 128 MiB [F]` und `max_peak_memory_bytes = 256 MiB [F]` profilunabhängig fest. Im Profil **Micro (****`128 MiB`****)** übersteigt allein dieser Compaction-Peak den gesamten Prozess-RAM um Faktor 2. Im Profil **Edge (****`512 MiB`****)** belegen die expliziten Spezifikationskappen `TxBuffer::max_total_staged_bytes = 256 MiB` (Kap. 5.6) und `max_peak_memory_bytes = 256 MiB` (Kap. 5.4) zusammen bereits 100 % des Gesamtbudgets — noch bevor der doppelte MemTable-Peak beim Flush (aktive + eingefrorene Immutable-MemTable = `128 MiB`) oder auch nur ein einziger Index allokiert wurde. Zweitens unterschätzt die Speicherformel in Kapitel 6.1.2 (`≈ 165 MiB` bei 100.000 × 384) die ACORN-Kantenexpansion (`m · γ`) sowie Knoten-Metadaten: Bei `m = 16` und `γ = 2` beanspruchen `f32`-Rohvektoren (`146,5 MiB`) plus ACORN-Links (`26,7 MiB`) `173,2 MiB`; bei multimodalen Robotik-Embeddings mit 768 (`319,7 MiB`) oder 1.536 Dimensionen (`612,6 MiB`) wird ein RAM-residenter `f32`-Index im Edge-Profil unmöglich. Rechnet man zu den `640 MiB` expliziter Spezifikationskappen und `173 MiB` HNSW+ACORN noch konservative Schätzungen für das SSI-Commit-Key-Tracking (`~61 MiB` bei 1 Mio. Keys × 64 B), BM25-Postings (`~60 MiB`), Block-Cache (`~48 MiB`) und Metadaten/Runtime (`~45 MiB`) hinzu, entsteht ein Worst-Case-Bedarf von **1.027 MiB**. Drittens fehlt in v9.0 ein globaler `MemoryGovernor`, der die Teilbudgets unter einem harten RSS-Deckel koordiniert.

  

Die verbindliche Korrektur für **v9.1** ruht auf drei Maßnahmen:

  

1. **SQ8-in-RAM + Disk-****`f32`****-Rescoring als Edge-/Micro-Standard:** Im RAM verbleiben für die Vektorsuche ausschließlich `SQ8`-Codes plus 16 B Quantisierungsparameter (`38,1 MiB` bei 100.000 × 384) sowie die Graph-Adjazenzlisten (`26,7 MiB` bei `γ = 2`, zusammen `64,8 MiB` innerhalb einer 72-MiB-Vektor-Kappe). Vollpräzisions-`f32`-Vektoren liegen blockaligned in `CSG2`-Segmenten auf Flash und werden nur für die Top-`3·k` Kandidaten per Block-Cache nachgeladen und exakt nachbewertet. Das senkt den Vektor-RAM bei 384d um **62,6 %** und hält selbst 1.536d-Embeddings (`174,7 MiB`) unter dem 512-MiB-Limit.
    
2. **Profilskalierte Streaming-Compaction:** Compaction arbeitet streng k-way-streaming-basiert mit profilgebundenen Peak-Budgets (`16 MiB` in Micro, `48 MiB` in Edge, `256 MiB` in Base/Regulated) statt kompletter Datei-Materialisierung.
    
3. **MemTable-Budgets inklusive Immutable-Peak & globaler** **`MemoryGovernor`****:** Das MemTable-Budget begrenzt fortan die _Summe_ aus aktiver und flushender MemTable (`4 + 4 = 8 MiB` Micro, `32 + 32 = 64 MiB` Edge, `128 + 128 = 256 MiB` Base/Regulated). Ein zentraler `MemoryGovernor` erzwingt bei > 80 % Auslastung Cache-Verkleinerung und Reflexionspause, sodass das Edge-Profil bei `400 MiB` geplanter Gesamtsumme eine Sicherheitsmarge von `112 MiB` behält.
    

### 1.2 Bereinigung des Dual-Write-Pfads: Streichung von interaktivem `SSI` und `TxBuffer`

Zwischen Kapitel 5.1 und Kapitel 5.6 existiert ein fundamentaler Architekturwiderspruch. Kapitel 5.1 legt fest, dass der gesamte Schreibweg ausschließlich über atomare Ein-Frame-Batches in `LsmStorage::submit_commit` läuft. Kapitel 5.6 spezifiziert hingegen eine interaktive Mehrbenutzer-Transaktionsmaschine mit `TxBuffer` (64 Shards, `256 MiB` Staged Bytes, `30 s` Timeout, `max_read_set_keys = 100.000`) und **Serializable Snapshot Isolation (SSI)** mit bis zu 1.000.000 getrackten Commit-Schlüsseln zur Write-Skew-Erkennung.

  

Keine einzige Robotik- oder MCP-Schnittstelle in Kapitel 12 bietet jedoch interaktive `BEGIN / READ / WRITE / COMMIT`-Transaktionen über mehrere Client-Roundtrips an. Gleichzeitig verschlingt diese SSI-Infrastruktur bis zu `317 MiB` RAM-Kappe im Edge-Profil, verkompliziert die Sperrlogik und riskiert beim 80-%-Kapazitäts-Coarsening (Kap. 5.6) unnötige falsch-positive Commit-Abbrüche auf dem kritischen Beobachtungspfad. Für **v9.1** werden `TxBuffer`, interaktive `ReadSet`-Validierung und Write-Skew-SSI daher ersatzlos gestrichen. Das einzige Transaktionsmodell besteht aus atomaren Single-Batch-Commits über `submit_commit` (ein `CommitRequest` = ein atomarer `MFW5`-WAL-Frame mit monotoner `CommitSeq`, `INV-COMMIT-1`), kombiniert mit expliziter **Dokument-OCC** (`ExpectedVersion::{Any, Absent, Exactly(u64)}`) für `upsert`/`delete` sowie **Konsolidierungs-OCC (****`base_seq`****)** in der Reflexionsebene. Leser erhalten lock-freie **Snapshot Isolation (MVCC)** über `SnapshotGuard` auf einem gepinnten `CommitSeq`. Das halbiert die Concurrency-Komplexität des Speicherkerns und macht alle Synchronisationspfade mit `loom` erschöpfend prüfbar.

  

### 1.3 Thread-, Executor-Topologie und Auflösung der `INV-ROB-2`/`INV-ROB-9`-Kollision (Blocker P0-6)

Die v9.0-Spezifikation lässt die Laufzeit-Topologie zwischen asynchronem Rust-Kern, synchroner C-ABI (`contextra-ffi`) und CPU-intensiver Suche unspezifiziert und formuliert dabei zwei sich logisch ausschließende Invarianten. `INV-ROB-2` verlangt eine begrenzte Warteschlange und strikte Blockierungsfreiheit für die Steuerebene, während `INV-ROB-9` (und Kap. 4.6) garantiert, dass Priorität P0 niemals verworfen wird. Nach dem **Schubfachprinzip** ist die gleichzeitige Erfüllung von festem Speicherlimit, Blockierungsfreiheit und Null-P0-Verlust unmöglich, sobald eine fehlerhafte Sicherheits- oder Sensorschleife P0-Ereignisse schneller erzeugt als der Flash-Speicher per `fsync` abarbeiten kann — auf SSDs ohne Power-Loss-Protection liegt ein einzelner `fsync` typischerweise bei 1–4 ms (`~250–1.000 fsync/s` theoretisch; reale ext4-Messungen liegen oft bei `~200 fsync/s`).

  

Die Korrektur für **v9.1** löst diese Kollision deterministisch auf: Die reservierte P0-Hälfte der Warteschlange erhält eine **Koaleszierungsstufe** je `(source_id, event_code)`, sodass identische P0-Störungsfluten nur `repeat_count` und `last_seen_ns` fortschreiben. Läuft die P0-Hälfte dennoch durch _distinkte_ P0-Ereignisse voll, blockiert `ctx_observe` niemals (`INV-ROB-2` genießt absoluten Vorrang), sondern gibt sofort `CTX_ERR_P0_OVERFLOW` zurück, inkrementiert `p0_dropped_total` und feuert einen lock-freien Diagnose-Alarm an die Steuerebene.

  

Da `tokio::time::timeout` synchrone CPU-Schleifen (HNSW/ACORN, BM25-WAND, PPR, Rerank) erst am nächsten `.await` unterbrechen kann und direkte `rayon::par_iter()`-Aufrufe auf Tokio-Workern zu Executor-Starvation und Tail-Latenzspitzen führen, schreibt **v9.1** eine verbindliche **Viersäulen-Thread-Topologie** fest:

  

1. **Steuerebenen-Ingest (****`ctx_observe`****):** Reine lock-freie MPSC-Ringpuffer-Einreihung ohne Tokio-Betretung und ohne Mutex (Ziel `< 100 µs`).
    
2. **Dedizierte interne Tokio-I/O-Runtime** (gekapselt im opaken `ctx_store`-Handle; `1 / 2 / 4` Worker in Micro / Edge / Base) ausschließlich für WAL-Writer-Actor, Flush, Compaction und lokale HTTP-Embedder.
    
3. **Getrennter** **`ComputePool`** (dedizierter Thread-Pool mit getrennten Semaphoren `L1_PERMITS` vs. `L2_PERMITS`), angebunden ausschließlich über `tokio::sync::oneshot` — kein Tokio-Worker führt jemals CPU-Suche aus, und kein Compute-Thread ruft `block_on` auf.
    
4. **Kooperatives** **`DeadlineGuard`****-Token:** Jede CPU-Suchschleife prüft im Stride von 64 Knoten/Blöcken gegen `CLOCK_BOOTTIME` und liefert bei Ablauf das Anytime-Teilergebnis mit `deadline_hit = true`.
    

### 1.4 Härtung von R-1, R-5, R-9 und der Rust-FFI-Grenze

Die Engineering-Regeln in Kapitel 3.1 weisen drei subtile Rust-Fallstricke auf. Erstens verbietet R-1 zwar `.await` unter synchronem Lock, vergisst im normativen `cargo clippy`-Befehl jedoch die zugehörigen Lints `-F clippy::await_holding_lock`, `-F clippy::await_holding_refcell_ref` und `-F clippy::string_slice`. Noch kritischer ist das Zusammenspiel mit R-9 (`overflow-checks = true` in Release und Bench): Jede ungeprüfte Ganzzahl-Operation wird dadurch im Release-Binary zu einem potenziellen Laufzeit-Panic, der am R-1-Gate unbemerkt vorbeikommt. In **v9.1** wird R-1 um die drei fehlenden Clippy-Lints sowie (für Parser, Codecs, Kryptografie und Budget-Accounting) um strikte `checked_*`/`saturating_*`-Arithmetik (abgesichert per `clippy::arithmetic_side_effects` auf diesen Modulen) ergänzt.

  

Zweitens abortiert Rust seit Version 1.81 bei jedem nicht abgefangenen Panic an einer `extern "C"`-Grenze deterministisch den gesamten Prozess (`SIGABRT`). Sich für `contextra-ffi` allein auf panikfreien eigenen Code zu verlassen, genügt angesichts transitiver Abhängigkeiten und R-9 nicht. `contextra-ffi` muss daher mit `panic = "unwind"` kompiliert werden, und jede `extern "C"`-Funktion muss eine dünne Hülle mit `std::panic::catch_unwind` bilden, die den Handle im Fehlerfall als `Poisoned` markiert und einen eigenständigen Statuscode `CTX_ERR_PANIC` (getrennt von `CTX_ERR_INTERNAL`) zurückliefert.

  

Drittens ist die Lock-Hierarchie in R-5 (Ränge `100` bis `970`) unvollständig: Wichtige Soll-Komponenten wie `CommitApplier`, `VisTable`, Vektor-/Textindex, Lösch-Warteschlange (`PendingDelete`) und Schlüssel-Widerrufsliste fehlen in der Rangtabelle. In **v9.1** muss jede Synchronisationssperre im Workspace über ein zentrales `enum LockRank` typisiert sein; unregistrierte `Mutex`/`RwLock`-Instanzen im Produktionscode werden per Architektur-Gate verboten, und blockierendes Datei-I/O unter einem Sperr-Guard ist ausschließlich für die serielle Publikationsphase unter `FLUSH_MUTEX` zulässig.

  

---

## 2. Persistenz, Durability, Linux-I/O und Flash-/ENOSPC-Garantien

Auf mobilen Robotern mit eMMC- oder Consumer-NVMe-Speicher ohne USV sind Stromausfälle, stille I/O-Fehler und vollgeschriebene Datenpartitionen reale Feldausfälle. In den Kapiteln 2.5, 3.1 (R-4/R-10), 5 und 13 enthält v9.0 an diesen Schnittstellen gravierende rechnerische und betriebssystemspezifische Lücken.

  

### 2.1 Das ENOSPC-Reserve-Defizit und die `MAX_FILE_BYTES`-Kopplung (Blocker P0-2)

Regel R-10 verspricht, dass bei `ENOSPC` während des WAL-Anhangs die vorab allokierte Datei `RESERVE` (`erase_reserve_bytes`) freigegeben wird, der Store in `ReadOnlyDegraded` wechselt und DSGVO-Löschungen (`erase` bis `Purged`) vollständig funktionsfähig bleiben. Diese Garantie scheitert in v9.0 jedoch an der elementaren Copy-on-Write-Arithmetik von `INV-RECOVER-2`: Unveränderliche Dateien (SSTables und `CSG2`-Segmente) dürfen beim Entfernen eines einzelnen Dokuments niemals in-place überschrieben, sondern müssen erst atomar neu geschrieben (`write_atomic` → `fsync` → `rename` → `sync_dir` → Manifest) werden, bevor die alte Datei gelöscht wird. Der temporäre Platzbedarf einer einzelnen Dateiumschreibung beträgt folglich mindestens die Größe der größten Datei plus WAL-Schnitt/Header, Manifest-Rollover, Erasure-Journal und rund 15 % Dateisystem-Metadaten-Overhead (`ext4`).

  

Verschärft wird das Problem durch das Verhalten von **Copy-on-Write-Dateisystemen (****`btrfs`****,** **`ZFS`****)**: Bei erschöpftem Metadaten-Chunk benötigt selbst ein `unlink()` zusätzlichen Metadatenplatz für neue B-Tree-Knoten und kann mit `ENOSPC` fehlschlagen; existieren Snapshots, gibt das Löschen einer Datei zudem überhaupt keinen physischen Speicher frei.

  

In **v9.1** schließt die neue Invariante **`INV-ENOSPC-1`** beide Lücken verbindlich: Auch während der Tiered Compaction (`size_ratio = 4,0`) wird jede Ausgabedatei (SSTable V5 oder `CSG2`-Segment) per Range-Partitioning hart bei `MAX_FILE_BYTES` gesplittet (`4 / 16 / 64 MiB` für Micro / Edge / Base). Für den minimalen Rewrite-Bedarf $B_{\min} = \lceil 1{,}15 \cdot (\text{MAX\_FILE\_BYTES} + \text{WAL\_SEGMENT\_BYTES} + 4\text{ MiB}) \rceil$ (`12 / 33 / 115 MiB`) muss zwingend $\text{erase\_reserve\_bytes} \ge \lceil 1{,}33 \cdot B_{\min} \rceil$ gelten (`16 / 64 / 192 MiB`), wobei `RESERVE` physisch über `fallocate(0)` (Fallback Zero-Fill + `fsync`) allokiert wird. Zudem prüft `contextra-sys` beim `open()` die Dateisystemklasse per `statfs` und lehnt `btrfs`, `ZFS`, `FAT/exFAT`, `NFS/SMB` und `FUSE` im Robotik- und `Regulated`-Profil fail-closed mit `UnsupportedFilesystem` ab; zugelassen sind ausschließlich `ext4` (`data=ordered`, `barrier=1`) und `XFS`.

  

### 2.2 Linux `fsyncgate` (`errseq_t`), `recover_from_poison` und Notabschaltung (Blocker P0-7)

Regel R-4 trifft eine sehr richtige Grundentscheidung: Nach einem `fsync`-Fehler wird der Handle `Poisoned` und ein zweiter `fsync`-Versuch ist verboten. Ursache ist das als **fsyncgate** bekannte Verhalten des Linux-Kernels bei gepuffertem I/O: Scheitert ein Writeback, markiert der Kernel die betroffenen Dirty-Pages als **clean** und verwirft sie, während `errseq_t` (ab Linux 4.13) den Fehler pro offenem Dateideskriptor genau einmal meldet; ein erneuter `fsync()`-Aufruf liefert trügerisch `0`, obwohl die Daten unwiederbringlich verloren sind.

  

Zwei Stellen in v9.0 untergraben diesen Schutz jedoch direkt. Zum einen erlaubt Kapitel 5.3 ein `recover_from_poison` im laufenden Betrieb, ohne einen vollständigen Zustands-Reset vorzuschreiben. Da der Kernel bei `EIO` nicht-persistierte Seiten als clean verworfen haben kann, riskiert jeder In-Process-Weiterbetrieb auf der laufenden MemTable eine stille Divergenz zwischen RAM und Medium („Schrödinger's Data“). In **v9.1** muss `recover_from_poison` daher zwingend alle offenen File-Handles schließen, den gesamten In-Memory-Zustand verwerfen, den Page Cache best-effort per `POSIX_FADV_DONTNEED` verdrängen und eine vollständige Cold-Start-Recovery aus WAL und Manifest durchlaufen.

  

Zum anderen schreibt Kapitel 13.2 bei einem Spannungsabfall-Signal (`ctx_prepare_shutdown`) eine fehlerhafte Reihenfolge vor: Erst laufende Gruppe committen, dann Reflexion stoppen, dann `fsync`. In einem realen Supercap- oder Akku-Notabschaltungsfenster (typisch einige hundert Millisekunden bis wenige Sekunden) verstopft eine noch laufende Compaction oder Konsolidierung die NVMe-/eMMC-Warteschlange (**Storage Queue Bufferbloat**) und blockiert den `ext4`-`jbd2`-Journal-Commit genau dann, wenn der finale WAL-`fsync` durchkommen muss. Die korrigierte Sequenz lautet zwingend:

  

1. Reflexion und Compaction sofort über `CancellationToken` abbrechen und keine neuen Hintergrund-I/Os mehr einreichen.
    
2. Annahme neuer Beobachtungen schließen (nur laufende P0-Gruppe zu Ende führen).
    
3. Aktive WAL-Gruppe schreiben und per `fdatasync` sichern (jedes `fsync`-Versagen explizit melden).
    
4. Optionalen Clean-Close-Marker schreiben und `DirLock` freigeben.
    

### 2.3 WAL `MFW5`: Pre-Zero, Segment-Recycling und Hardware-Cache-Realität

Kapitel 5.2 spezifiziert für `MFW5` eine Vorabfüllung mit `1 MiB` Nullen sowie `fdatasync` im vorgefüllten Bereich und `fsync` nur bei Wachstum. Diese Wahl ist gegenüber bloßem `fallocate(0)` technisch überlegen: `fallocate(0)` legt auf `ext4` ungeschriebene Extents (`EXT_UNWRITTEN`) an, deren Umwandlung beim ersten Schreiben Metadaten-Journal-Commits (samt 32-KiB-Split-Heuristik) auslöst und `fdatasync` ausbremst, während vorab genullte und einmalig per `fsync` gesicherte Extents metadatensparendes `fdatasync` mit 2–3× höherem Durchsatz ermöglichen.

  

Für ein langlebiges Flash-System fehlen in Kapitel 5.2 jedoch vier verbindliche Festlegungen. Erstens verdoppelt das ständige Neu-Nullen neuer WAL-Dateien das physische Flash-Schreibvolumen; **v9.1** führt daher (analog zu PostgreSQL) einen **Pool recycelter WAL-Segmente** ein, wobei jeder Frame-Header die streng monotone `wal_segment_epoch: u64` in die Prüfsumme einbezieht, damit Restbytes älterer Zyklen beim Recovery eindeutig als `CleanEof` erkannt werden. Zweitens muss jede Neuanlage eines WAL-Segments vor Bestätigung des ersten Commits die volle Barriere `create → pre-zero → fsync(new_wal) → sync_dir(data_dir)` abschließen. Drittens sollte Regel R-8 vor dem Einfrieren von `STORE_FORMAT = 8` von `CRC-32 (IEEE)` auf hardwarebeschleunigtes **CRC-32C (Castagnoli)** (`x86_64` SSE4.2 und `aarch64` ARMv8-A CRC) umgestellt und jeder Frame > 4 KiB mit einer End-Prüfsumme gegen nicht-sequenzielle Block-Torn-Writes abgesichert werden. Viertens bietet selbst korrektes `fsync` auf Medien ohne Power-Loss-Protection (PLP) oder bei `barrier=0` keinen Schutz, falls der Laufwerks-Controller `FLUSH`-Befehle ignoriert. `contextra doctor` prüft daher zwingend `/proc/mounts` (`barrier=1`, `data=ordered`), `/sys/block/<dev>/queue/fua`, den NVMe-Volatile-Write-Cache (`VWC`) sowie eine reale `fsync`-Latenzprobe (eine Synchronisationszeit unter `20 µs` gegenüber typischen 1–4 ms auf realem Flash warnt vor `tmpfs` oder unwirksamem Cache-Flush).

  

### 2.4 `pread` auf NVIDIA Jetson UMA & cgroup v2: Doppelpufferung und S3-FIFO statt SIEVE (Blocker P0-7)

Kapitel 5.7 lehnt `mmap` als Standard zu Recht ab (`SIGBUS` bei I/O-Fehlern oder `ENOSPC`, fehlende RSS-Kontrolle) und wählt `pread` mit einem Block-Cache aus S3-FIFO oder alternativ SIEVE. Dabei bleibt ein kritischer Linux-Mechanismus unberücksichtigt: Auch reguläres gepuffertes `pread()` lädt jeden gelesenen Block zunächst in den **Linux Page Cache**. In **cgroup v2** wird der Page Cache dem `memory.current`-Limit des Containers voll zugerechnet, und auf **NVIDIA Jetson (UMA)** verdrängt er unmittelbar physischen GPU-Speicher von CUDA/TensorRT, was System-Freezes provozieren kann. Durch paralleles Caching im Kernel Page Cache und im User-Space-Block-Cache entsteht **Doppelpufferung**, die das harte `max_ram_mb`-Versprechen unterläuft.

  

Ungeeignet ist zudem die optionale Alternative **SIEVE** (NSDI 2024) für einen Storage-Block-Cache. Die SIEVE-Autoren selbst weisen darauf hin, dass SIEVE in Block-Cache-Workloads **nicht scan-resistent** ist, weil sequenzielle Scans heiße Blöcke verdrängen. **S3-FIFO** (SOSP 2023) hingegen filtert One-Hit-Wonders und Scan-Bursts über eine kleine Eingangs-FIFO-Queue (~10 % Kapazität) zuverlässig ab und erzielt in den Autoren-Benchmarks bis zu 6× höheren Durchsatz als optimiertes LRU bei 16 Threads.

  

In **v9.1** werden SSTables und `CSG2`-Segmente für Block-Cache-Zugriffe auf `ext4`/`XFS` daher standardmäßig mit **`O_DIRECT`** (4-KiB-aligned Blöcke und Puffer) geöffnet; nur bei fehlender `O_DIRECT`-Unterstützung erfolgt ein explizit gemeldeter Fallback auf `pread` mit `POSIX_FADV_RANDOM`. Nach jedem `fsync`/`fdatasync` einer neuen SSTable/CSG2 (Flush/Compaction) sowie nach sequenziellen `verify-erased`-Scans gibt Contextra saubere, seitenaligned Bereiche per `posix_fadvise(..., POSIX_FADV_DONTNEED)` sofort aus dem Page Cache frei. **S3-FIFO** wird als einziger Block-Cache festgelegt; die SIEVE-Option entfällt.

  

### 2.5 Flash-Verschleiß (TBW) und Streichung des WASM-Merge-Operators

Die pauschale Alarmgrenze `WA ≥ 8 [P]` in Kapitel 5.8 schützt kleine eMMC-Module nicht vor vorzeitigem Verschleiß. Eine überschlägige Modellrechnung verdeutlicht die Größenordnung: Bei `10 Beobachtungen/s × 2 KiB` und 50 % Habituationsreduktion fallen `0,82 GiB/Tag` logisches Schreibvolumen an; bei `WA = 8` entstehen **`6,59 GiB/Tag`** **physisch (****`2,35 TiB/Jahr`****)**, bei `20 Beobachtungen/s × 4 KiB` bereits **`26,37 GiB/Tag`** **(****`9,40 TiB/Jahr`****)**. Da 32-GB-eMMC-Module je nach NAND-Güte typischerweise nur in der Größenordnung von ~10–50 TBW nutzbare Ausdauer erreichen, führt **v9.1** neben gestaffelten WA-Grenzen (`WA ≤ 4` Micro/eMMC, `WA ≤ 6` Edge/NVMe, `WA ≤ 8` Base) ein explizites **`max_physical_bytes_per_day`**-Budget als Homöostat-Größe ein.

  

Darüber hinaus wird der **optionale WASM-Merge-Operator** aus Kapitel 5.4 (Fuel-Budget 10.000.000) ersatzlos gestrichen. Er widerspricht der eigenen Crate-Landkarte in Kapitel 2.2 (die keine `contextra-sandbox` enthält), würde eine komplexe WASM-Runtime in Ring 1 ziehen, die CRA-Angriffsfläche vergrößern und das RAM-Budget gefährden. Fest kompilierte, reine Rust-Merge-Operatoren (`Sum`, `Max`, `LastWriteWins`, `RepeatCounter`) decken alle Robotik-Anforderungen sicher ab.

  

---

## 3. RAG-Speicherkern, Hybrid-Retrieval, Kalibrierung und Zeitmodell

Abfragen im Robotikbetrieb sind fast immer stark kontextualisiert (Ort, Mission, Zeitraum, Vertrauensstufe, nicht-ersetzte Fakten), und falsche Antworten wiegen schwerer als ein ehrliches `abstain = true`. Genau an den drei Schnittstellen **gefiltertes Retrieval**, **Abstention-Kalibrierung** und **offline-fähige Zeitordnung** enthält v9.0 strukturelle Mängel.

  

### 3.1 Pipeline-Reihenfolge-Fehler (Kap. 6.6) und ACORN-Designfehler (Kap. 6.1.4) (Blocker P0-4)

Der normative Ablauf der Hybridsuche in Kapitel 6.6 verletzt die eigene Invariante `INV-SEARCH-3` und provoziert bei selektiven Filtern Treffer-Verhungern. Schritt 7 fusioniert die Signale und **kürzt auf** **`k`** **Treffer**; erst in **Schritt 8** werden bitemporale Gültigkeit, `memory_type`, `include_superseded = false`, `trust_min`, `Scope` und sogar `Mandant (INV-TENANT-2)` gefiltert. Sind 9 der Top-10-Kandidaten bereits durch neuere Beobachtungen ersetzt (`superseded`), gibt die Suche nur noch einen statt zehn Treffern zurück, obwohl gültige Einträge im Store existieren — und Mandantentrennung darf architektonisch niemals erst nach der Fusion greifen.

  

Hinzu kommt eine konzeptionelle Verwechslung in Kapitel 6.1.4 (**ACORN**): Die Spezifikation baut den Graphen mit `m · γ` Nachbarn (`γ ≈ 1 / Selektivität`) und übergibt `gamma` gleichzeitig zur Abfragezeit in `ScopeConstraint{allowed_doc_ids, gamma}`. Im zugrunde liegenden Verfahren von Patel et al. (SIGMOD 2024) sind `γ` und der Kompressionsparameter `M_β` jedoch **feste Build-Time-Parameter** (`ACORN-γ` mit prädikatagnostischem 2-Hop-Pruning; `ACORN-1` setzt `γ = 1` und expandiert zur Suchzeit 2 Hops ohne Index-Vergrößerung, bei 9–53× geringerer Bauzeit und höchstens 5× geringerem QPS). Ein Graph kann seinen Kantengrad `m · γ` nicht pro Query ändern. Zudem verliert auch ACORN bei sehr niedriger Selektivität nachweislich die Small-World-Konnektivität — genau dort, wo ein **exakter SQ8-SIMD-Scan** auf der vorgefilterten `RoaringBitmap` bei 100.000 Vektoren im Sub-Millisekundenbereich liegt und 100 % exakten Recall liefert.

  

### 3.2 Strukturelles Scheitern der RRF-Kalibrierung für Abstention (Blocker P0-4)

Kapitel 6.4 bis 6.6 kombinieren Vektor- und Textsignale per **Weighted RRF** und speisen den Fusions-Score in die Kalibrierung und Abstention-Entscheidung (`τ_abstain = 0,35`; Gate: `ECE ≤ 0,05`, `AUROC ≥ 0,80`). Reciprocal Rank Fusion verwirft jedoch prinzipbedingt sämtliche Rohscore-Magnituden und betrachtet ausschließlich Rangpositionen. Selbst bei einer völlig irrelevanten Out-of-Distribution-Anfrage (OOD), zu der im Gedächtnis kein Wissen existiert, belegt stets irgendein Dokument Rang 1 im Vektor- und Textkanal — dessen RRF-Score ist kaum von einem echten Volltreffer unterscheidbar.

  

In einer synthetischen Modellsimulation über 500 beantwortbare vs. 500 OOD-Anfragen verdeutlicht sich dieser Mechanismus klar: Da selbst OOD-Anfragen einen Rang-1-Kandidaten besitzen, schrumpft der RRF-Wertebereich nahezu zusammen (`AUROC = 0,714`, unter dem 0,80-Gate), während vornormalisierte Rohsignal-Features sauber trennen. Ein zweiter Fehler in Kapitel 6.5 betrifft **Adaptive Conformal Inference (ACI)** nach Gibbs & Candès (2021/2024): Die Online-Anpassung $\alpha_{t+1} = \alpha_t + \gamma(\alpha - \text{err}_t)$ setzt ein **unmittelbares Ground-Truth-Fehlersignal** $\text{err}_t = \mathbb{1}[Y_t \notin \hat{C}_t]$ voraus. Im Robotikbetrieb fehlen diese Labels jedoch meist oder treffen verzögert ein; unbeobachtete Ergebnisse still als `0` zu werten bricht den Konformal-Abdeckungsbeweis vollständig.

  

Für **v9.1** gelten daher drei verbindliche Korrekturen in Kapitel 6:

  

1. **Pre-Scope vor Signalausführung:** Auf dem gepinnten `CommitSeq` wird vorab einmalig die gültige Slot-Menge berechnet und direkt in BM25-WAND und die Vektorsuche injiziert: $$\text{allowed} = \text{VisTable}(\text{seq}) \setminus \text{ErasureGate} \setminus \text{Superseded} \cap \text{MetadataIndex}(\Phi) \cap \text{ValidityWindow} \cap \text{MemoryType} \cap \text{TrustMin} \cap \text{Scope}$$ Die Kürzung auf `k` erfolgt erst _nach_ Fusion und optionalem Rerank.
    
2. **Kostenbasierter SQ8-Crossover statt blindem ACORN:** Bis `|allowed| ≤ EXACT_SQ8_SCAN_THRESHOLD` (`5.000` Slots [P]; Modellrechnung `~0,44 ms` bei 10 GB/s SIMD-Bandbreite) führt die Engine einen **exakten SQ8-Scan** über `allowed` aus und bewertet die Top-`3·k` exakt gegen `f32` von Flash nach (`100 %` Recall, null Graph-Fragmentierung). Oberhalb der Schwelle nutzt das Edge-Profil **ACORN-1** (standardmäßiger HNSW mit `m = 16`, 2-Hop-Expansion zur Suchzeit ohne RAM-Aufschlag), während Base/Regulated optional **ACORN-γ** mit festem Build-Time-`γ = 2` und `M_β = 32` aktivieren. Der Query-Parameter `gamma` entfällt aus `ScopeConstraint`.
    
3. **Rohfeature-Kalibrierung & entkoppeltes ACI:** Die Kalibrierungs- und Abstention-Stufe operiert auf einem Feature-Vektor aus vornormalisierten Rohsignalen (`top1_cosine_sim`, `top1_bm25_len_norm`, `margin_top1_top2`, `multi_signal_overlap`, optional `rerank_logit`) — niemals auf RRF-Rangscores. Release 1.0 nutzt **statische Split-Conformal-/Platt-Kalibrierung** am Referenzkorpus; **Online-ACI** wandert nach Release 1.2 und aktualisiert $\alpha_t$ ausschließlich auf ausgereiften Feedback-Kohorten unter festem Maximalverzug.
    

### 3.3 Zeitmodell (`CLOCK_BOOTTIME`), `StepFloor`-Bug, Analyzer-Fingerabdruck und Wissensgraph

Vier weitere Detaildefekte in den Kapiteln 4, 6.2 und 7 gefährden Determinismus und Langzeitkonsistenz. Erstens berücksichtigt das Zeitmodell `{boot_id: u64, mono_ns: u64}` (Kap. 4.2/4.4) auf eingebetteter Hardware — etwa NVIDIA Jetson Orin/Thor, deren interne `RTC1` standardmäßig ohne Stützbatterie läuft — zwei Linux-Eigenheiten nicht: `CLOCK_MONOTONIC` pausiert im **Suspend/Standby** (Akku-Sparmodus an der Ladestation), sodass ausschließlich **`CLOCK_BOOTTIME`** über Suspend-Phasen hinweg monoton weiterzählt; und eine zufällige Kernel-Boot-UUID (`/proc/sys/kernel/random/boot_id`, 128 Bit) liefert keine chronologische Ordnung über Neustarts hinweg. In **v9.1** persistiert das Manifest daher `(boot_epoch: u64, last_kernel_boot_uuid: [u8; 16])`, inkrementiert `boot_epoch` bei jeder neuen Kernel-UUID monoton und speichert `{boot_epoch, boottime_ns, wall_ns: Option<i64>}` — inklusive Auswertung von `T_habit = 60 s` auf `boottime_ns`.

  

Zweitens widerspricht die `StepFloor`-Formel in Kapitel 4.3 (`(elapsed < floor) ? 1,0 : 0,5`) direkt Kapitel 8.6 (_„Bewährte Abläufe (≥ 50 Nutzungen) verlieren nie mehr als die Hälfte ihres Gewichts“_): Sie prüft das Commit-Alter `elapsed` statt `access_count`, wodurch selbst ungenutzte, fehlerhafte Skills niemals unter `0,5` zerfallen. Die korrigierte Formel koppelt den 0,5-Boden eindeutig an `access_count ≥ 50`:

$$\text{factor}_{\text{proc}}(\text{elapsed}, \text{access\_count}) = \begin{cases} \max\!\left(0{,}5,\; 0{,}5^{\text{elapsed}/h_{\text{proc}}}\right) & \text{falls } \text{access\_count} \ge 50 \\ 0{,}5^{\text{elapsed}/h_{\text{proc}}} & \text{sonst} \end{cases}$$

  

Drittens schreibt Kapitel 6.2.1 vor, den Textindex beim Öffnen aus gespeicherten Postings wiederherzustellen, definiert aber keinen **Analyzer-Fingerabdruck**: Nach einem Update der deutschen Komposita-Regeln oder Domänenwörterbücher würden veraltete Postings still falsche Treffer liefern. In **v9.1** persistiert jedes Text-`CSG2`-Segment einen 128-Bit-`analyzer_fingerprint` (BLAKE3 über Sprache, Normalisierung und Lexikon-Version); nur bei Übereinstimmung greift Fast-Restore, bei Abweichung erzwingt der Store einen Rebuild. Ebenso werden `MetadataIndex` und `VisTable` als abgeleitete `CSG2`-Artefakte mitpersistiert, um $O(N)$-Kaltstartscans zu vermeiden.

  

Viertens weisen Kapitel 7.1 und 7.5 zwei Mängel im Wissensgraphen (ab Release 1.1) auf: Eine `Entity` trägt nur eine einzelne `source_doc_id`, obwohl Entitäten typischerweise aus vielen Dokumenten gespeist werden — das Löschen des ersten Dokuments reißt sonst Kanten ab oder das Löschen späterer Dokumente lässt personenbezogene Entitäten zurück. In **v9.1** führen Entitäten eine Provenienz-Referenzmenge (`provenance_docs`), sodass eine Entität erst nach Wegfall ihrer letzten Referenz oder durch gezieltes `erase_subject` entfernt wird. Zudem korrigiert **v9.1** im gewichteten Forward-Push-PPR (Kap. 7.5) die Abbruchbedingung von ungewichteter Grad-Division (`r(u) / deg(u) > ε`) auf gewichtete Ausgangssumme (`r(u) / max(out_weight_sum(u), ε_w) > ε`) samt expliziter Dangling-Node-Behandlung.

  

---

## 4. Adaptive Regelung, Online-Learning und Drift-Erkennung

Kapitel 9 (Adaptive Steuerung) ist der mathematisch fehleranfälligste Teil von v9.0. Zwar schirmt die Spezifikation diese Funktionen sinnvoll über Schattenbetrieb (`INV-ROB-8`) und Freigabegates (`G3/G4`) ab — und räumt in Kapitel 9.11 offen ein, dass für adaptive Bandits und PID-Regler im Gedächtnisbetrieb noch keine belastbare empirische Evidenz vorliegt. Die normativen Formeln in Kapitel 9.2, 9.5 und 9.8 scheitern jedoch bereits in der elementaren mathematischen Analyse.

  

### 4.1 Vorzeichenfehler und Doppel-Integrator im PID-Latenzregler (Blocker P0-3)

Kapitel 9.2 spezifiziert wörtlich:

$$e = \frac{r - y}{r}, \qquad I \leftarrow \text{clamp}(I + e \cdot \Delta t,\, -10,\, +10), \qquad u = k_p e + k_i I + k_d D$$

$$\text{pool} \leftarrow \text{clamp}\big(\text{pool} + \text{round}(u \cdot (50 - 200)),\, 50,\, 200\big)$$

  

Diese Vorschrift kombiniert **zwei regelungstechnische Fehler**. Erstens kehrt der Faktor `(50 − 200) = −150` die Wirkrichtung um (**positives Feedback**): Übersteigt die gemessene p95-Latenz den Sollwert von 100 ms (z. B. 180 ms), wird $e = -0{,}8 < 0$ und $u < 0$; die Multiplikation mit `−150` ergibt ein positives Inkrement, sodass der Regler den Kandidatenpool auf `200` aufreißt und die Latenzüberschreitung aktiv verschlimmert. Zweitens entsteht selbst nach isolierter Vorzeichenkorrektur (`+150`) ein **Doppel-Integrator**: `pool += round(u * 150)` integriert eine Stellgröße kumulativ auf, die bereits den Integralterm $k_i I$ enthält. Im diskreten $z$-Bereich erzeugt der Doppelpol bei $z = 1$ eine Phasenverschiebung gegen −180° und führt bei Lastsprüngen im inneren Regelbereich zu Unterschwingen und Richtungsumkehr, verstärkt durch Derivative-Kick des $D$-Anteils auf verrauschten 20-Anfragen-Quantilen.

  

In **v9.1** ersetzt ein **diskreter Geschwindigkeits-PI-Regler (Velocity-Form)** ohne Differential-Anteil die defekte Gleichung in Kapitel 9.2:

$$\Delta u_t = k_p (e_t - e_{t-1}) + k_i \cdot e_t \cdot \Delta t, \qquad \text{pool}_t = \text{clamp}\!\left(\text{pool}_{t-1} + \text{round}\big(\Delta u_t \cdot (\text{pool}_{\max} - \text{pool}_{\min})\big),\, \text{pool}_{\min},\, \text{pool}_{\max}\right)$$

Als Startkorridor gelten `k_p = 0,25–0,40`, `k_i = 0,30–0,35 [P]` (in der obigen Sprungantwort `k_p = 0,40, k_i = 0,35`) mit einem Totband `|e_t| < 0,03` gegen Flattern. Diese Form besitzt exakt einen Integrator im Stellglied-Akkumulator `pool`, schaltet stoßfrei (bumpless) ein und verhindert Integrator-Windup durch das Klemmen von `pool_t` strukturell.

  

### 4.2 Zusammenbruch des Lyapunov-Driftwächters (Blocker P0-3)

Kapitel 9.8 definiert den Lyapunov-Wächter über $d_t = \text{KL}(P_{\text{basis}} \parallel P_t)$ und $\lambda_L = \frac{1}{n-1}\sum_{t=1}^{n-1} \ln(d_{t+1}/d_t)$. Algebraisch kollabiert diese Summe jedoch zur reinen **Teleskopsumme** $\frac{1}{n-1}\ln(d_n / d_1)$ und ignoriert sämtliche Zwischenfenster. Springt die Score-Verteilung abrupt auf eine hohe, konstante Divergenz (`d_t = 5,0` über alle Fenster), liefert die Formel $\ln(5/5) = 0{,}0$ — **kein Alarm trotz massivem Drift**. Bei exakter Übereinstimmung (`d_t = 0`) folgt `0 / 0 → NaN`, bei harmlosem Rauschen (`1e-5 → 2e-5`) ergibt sich $\lambda_L = +0{,}173 > 0$ (Fehlalarm), und bei leeren Histogramm-Bins divergiert die asymmetrische KL-Divergenz gegen unendlich. Zudem maskiert die UND-Verknüpfung im Ensemble (Kap. 9.8) bei fehlendem oder verzögertem Belohnungssignal den Ausfall des Verteilungs-Wächters.

  

In **v9.1** ersetzt die symmetrische, durch `ln 2` beschränkte **Jensen-Shannon-Divergenz** $J_t = \text{JSD}(P_{\text{basis}} \parallel P_t)$ (mit Laplace-Glättung `1e-6` je Quantil-Bin) die Pseudo-Lyapunov-Formel und wird über einen einseitigen **CUSUM-Test** überwacht:

$$G_t = \max\big(0,\; G_{t-1} + (J_t - J_{\text{ref}} - \delta_J)\big) > h_J$$

Der ausreißerresistente **Catoni-CUSUM-Wächter** für Belohnung und Latenz bleibt erhalten, die Alarmierung erfolgt jedoch gestuft statt per starrer UND-Sperre: Ein einzelner Wächter löst `DriftStatus::Warning` (Schatten-Rekalibrierung) aus; Übereinstimmung beider Wächter oder ein kritischer JSD-Ausschlag (`G_t > 2 · h_J`) triggert `DriftStatus::DriftDetected` mit automatischem Rückfall auf feste Standardparameter (`Cascade`).

  

### 4.3 Numerische Stabilität und Alterung in LinUCB (Kap. 9.5)

Kapitel 9.5 pflegt die inverse Designmatrix $A_a^{-1}$ über Sherman-Morrison-Rank-1-Updates. In der numerischen Analyse (vgl. `arXiv:2510.01696`) ist bekannt, dass rekursive Sherman-Morrison-Updates unter schlechter Konditionierung oder einfacher Präzision an Genauigkeit verlieren und Symmetrie sowie positive Definitheit einbüßen können. Für den monatelangen Robotikbetrieb noch gravierender ist das ungedämpfte Wachstum $A_a \leftarrow A_a + x x^\top$, durch das der Explorationsbonus $\alpha\sqrt{x^\top A_a^{-1} x}$ gegen Null kollabiert und der Bandit auf historischen Präferenzen einfriert. Da die Kontextdimension in v9.0 auf `d ≤ 16` begrenzt ist, benötigt eine direkte **Cholesky-Faktorisierung** von $A_a$ in `f64` nur rund `1.365` FLOPs (`< 1 µs` auf ARM64) und garantiert über den Ridge-Term $\lambda I$ strikte positive Definitheit ohne explizite Matrixinversion. In **v9.1** werden daher alle Features vorab auf `[−1, 1]` normiert, Sherman-Morrison durch direkte Cholesky-Lösung ersetzt und **Discounted LinUCB** ($A_a \leftarrow \gamma_b A_a + (1 - \gamma_b)\lambda I + x x^\top$ mit `γ_b ∈ [0,995; 0,9995]`) eingeführt, damit das Routing über Monate hinweg anpassungsfähig bleibt.

  

---

## 5. EU-Compliance, Kryptografie und verifizierbare Löschung

Für Physical-AI-Systeme in Europa entsteht zwischen 2026 und 2028 eine dichte regulatorische Konvergenz: Die **DSGVO** (Art. 5, 9, 17, 25, 32), die ab **20. Januar 2027** ohne Übergangsfrist geltende **EU-Maschinenverordnung (EU) 2023/1230** (Anhang III §§ 1.1.9 und 1.2.1), der **Cyber Resilience Act (EU) 2024/2847** (24h-Meldepflicht seit **11. September 2026**, volle Konformitäts- und SBOM-Pflicht ab **11. Dezember 2027**), der **EU AI Act (EU) 2024/1689** (mit durch den Digital Omnibus VO (EU) 2026/1744 verschobenen Hochrisiko-Fristen: Anhang III ab **2. Dezember 2027**, Anhang I eingebettet ab **2. August 2028**) sowie der im September 2025 erschienene Löschstandard **DIN EN ISO/IEC 27555:2025-09** (Nachfolger der zurückgezogenen DIN 66398). Kapitel 10 und 11 von v9.0 weisen gegenüber diesem Rechtsrahmen fünf gravierende Lücken auf.

  

### 5.1 Korrektur von `CryptoShred`, `verify-erased` und fehlenden Garantiegrenzen (Blocker P0-5)

Kapitel 10.8 legt für `CryptoShred` einen eigenen Schlüssel je **Segment** fest (_„Löschen = Vernichtung des Segmentschlüssels und Entfernen der Datei“_). Da ein LSM-Segment im Normalbetrieb Datensätze zahlreicher verschiedener Personen enthält, lässt sich bei einem Betroffenenantrag nach Art. 17 DSGVO (`erase_subject("user:anna")`) kein Segmentschlüssel vernichten, ohne die Daten aller anderen Personen mit zu zerstören. `CryptoShred` nach v9.0 versagt damit genau im wichtigsten Pflege-, Klinik- und Service-Szenario. In **v9.1** wird daher eine dreistufige Schlüsselhierarchie `KEK (Argon2id / TPM2) → Store-DEK → Subject-DEK` (verwaltet in einer persistenten, über die Widerrufsliste aus Kap. 10.3 abgesicherten `SubjectKeyRegistry`) verbindlich. Personenbezogene Payloads (Text, Metadaten, Rohvektoren) werden mit dem `Subject-DEK` verschlüsselt; `erase_subject` widerruft und vernichtet diesen Schlüssel zuerst — womit Kopien in SSTables, WAL, Backups, Dateisystem-Journals und SSD-/eMMC-Wear-Leveling-Blöcken gemäß **NIST SP 800-88 Rev. 2** (September 2025, _Purge via Cryptographic Erase_) sofort unlesbar werden. Anschließend entfernt der physische Rewrite zugehörige Keys, SQ8-Codes, HNSW-Knoten und BM25-Postings aus den aktiven Dateien, um auch _Vec2Text_-Embedding-Inversionsangriffe (EDPB Opinion 28/2024) auszuschließen.

  

Ebenso defekt ist die Definition von `verify-erased` in Kapitel 10.6 als _„Byteweiser Scan des_ _`data_dir`_ _nach dem Inhalts-Hash“_: Bei aktivierter Verschlüsselung (`AES-256-GCM-SIV`) liefert ein Rohbyte-Scan stets 0 Treffer — selbst wenn das Dokument ungelöscht in einer verschlüsselten SSTable liegt — und das Fehlen eines Hashs beweist nicht die Entfernung von BM25-Termen oder Vektoren. In **v9.1** arbeitet `verify-erased` zweistufig: Zuerst führt es eine **strukturelle entschlüsselte Verifikation** über alle aktiven Layer (`WAL`, `MemTable`, `SSTables`, `CSG2`-Segmente, `HNSW`, `Graph`, `Manifest`, `SubjectKeyRegistry` mit bestätigtem Widerruf) samt integriertem Positiv-Kontroll-Selbsttest gegen defekte Scanner durch; flankierend scannt ein Rohbyte-/Canary-Pass die aktiven Dateien in `data_dir` auf Klartext-Lecks.

  

Zudem verweist Kapitel 0.5 Regel 3 für den Geltungsumfang der Löschgarantie auf Kapitel 10.6, das jedoch keinerlei Negativ-Abgrenzung enthält. Kapitel 10.6 von **v9.1** kodifiziert diese Systemgrenze explizit: Die Byte-Verifikation deckt ausschließlich aktive Dateien in `data_dir` ab — **nicht** Dateisystem-Journals (`ext4 jbd2`), Copy-on-Write-Snapshots, SSD-/eMMC-FTL-Wear-Leveling-Reserveblöcke, unverschlüsselten OS-Swap, Kernel-Core-Dumps oder externe Backups. Genau diese nicht im Userspace adressierbaren Kopien werden erst durch das `Subject-DEK`-`CryptoShred` gemäß NIST SP 800-88 Rev. 2 und DIN EN ISO/IEC 27555:2025-09 risikoadäquat abgesichert.

  

### 5.2 Abgeleitete Zusammenfassungen unter DSGVO Art. 17 (EDPB Opinion 28/2024)

Kapitel 8.3 formuliert für die Konsolidierung lediglich, eine Zusammenfassung werde nach Löschung einer Quelle „neu bewertet“. Unter **Art. 17 DSGVO** und der **EDPB Opinion 28/2024** (Dezember 2024) gilt jedoch, dass aus personenbezogenen Daten abgeleitete Repräsentationen — sowohl Cluster-Zentroid-Embeddings als auch generierte Zusammenfassungen — nicht pauschal als anonym gelten, solange Extraktion oder Rückschluss nicht nachweislich ausgeschlossen sind. In **v9.1** speichert jede Zusammenfassung die vollständige Menge ihrer Quell-IDs (`derived_from: BTreeSet<DocId>`). Bei jedem `erase` greift eine harte **Ableitungs-Kaskade**: Betroffene Zusammenfassungen werden in Phase 2 (`Gated`) sofort gesperrt und vor Ausstellung des `DeletionProof` entweder physisch gelöscht (bei Stufe-2-Textsynthese oder leerer Restmenge) oder deterministisch ausschließlich aus den verbleibenden Quellen neu berechnet (bei Stufe-1-Zentroiden).

  

### 5.3 Auflösung des Konflikts: EU-Maschinenverordnung, EU AI Act & CRA vs. DSGVO Art. 17

Die v9.0-Spezifikation behandelt Aufbewahrung ausschließlich über eine commit-basierte TTL (`expires_at_seq`, Kap. 4.2) und nennt in Kapitel 10.7 pauschal 30 Tage. Eine Commit-Sequenz kann jedoch keine kalendarische Rechtsfrist abbilden, da die Commit-Rate zwischen Leerlauf und Einsatz um Größenordnungen schwankt. Noch schwerer wiegt der ungelöste Normenkonflikt: Die **EU-Maschinenverordnung (EU) 2023/1230** fordert ab 20.01.2027 5 Jahre Rückverfolgbarkeit für Sicherheits-Software-Eingriffe und 1 Jahr Aufbewahrung sicherheitsrelevanter Entscheidungsdaten; der **EU AI Act** verlangt für Hochrisiko-Systeme mindestens **6 Monate** automatische Protokollierung (Art. 12, 19, 26 Abs. 6); gleichzeitig gebietet die **DSGVO** Speicherbegrenzung (Art. 5 Abs. 1 lit. e) und Löschung (Art. 17), soweit keine gesetzliche Aufbewahrungspflicht nach **Art. 17 Abs. 3 lit. b DSGVO** greift, die dann eine Sperrung/Verarbeitungseinschränkung nach **DIN EN ISO/IEC 27555:2025-09** verlangt.

  

**v9.1** löst diesen Zielkonflikt durch drei verbindliche Architekturbausteine:

  

1. **Trennung von Kognitions-Decay und kalendarischer** **`RetentionClass`****:** Kognitives Vergessen (Kap. 4.3/8.2) bleibt sequenzbasiert (`CommitSeq`). Rechtliche Fristen gemäß DIN EN ISO/IEC 27555:2025-09 nutzen kalendarische Zeiträume (über `wall_ns`, im dauerhaften Offline-Fall konservativ über akkumulierte `CLOCK_BOOTTIME`-Betriebsdauer) in drei Klassen: `StandardPii(ttl_days = 30)`, `StatutoryLog(min_retention_days)` (`180 / 365 / 1.825` Tage) und `LegalHold(reason_id)`.
    
2. **PII-freies Compliance-Audit-Log &** **`EraseStage::Restricted`****:** Das manipulationssichere Audit- und Entscheidungs-Log (für EU AI Act Art. 12 und MaschinenVO 1.1.9/1.2.1) darf niemals personenbezogene Klartextdaten enthalten, sondern ausschließlich opake Ereignis-IDs, Software-/Modell-Fingerabdrücke, Policy-Entscheidungen, Konfidenzwerte und gesalzene Hash-Commitments. So lässt sich ein Betroffenen-Datensatz nach DSGVO Art. 17 vollständig löschen, ohne die 6-monatige oder 5-jährige Integrität der Auditkette zu brechen. Für Inhalte unter gesetzlicher Aufbewahrungspflicht (Art. 17 Abs. 3 lit. b) wird `EraseStage::Restricted` eingeführt, der reguläre Abfragen sperrt und im `DeletionProof` als formale `ErasureException::LegalHold` protokolliert wird.
    
3. **Verbindliches CRA-Gate (R-7 & Kap. 14.7):** Automatische Erzeugung maschinenlesbarer **CycloneDX-1.6-SBOMs** (`cargo cyclonedx`) je Release-Artefakt, `cargo audit` + `cargo deny check` mit 0 Advisories als Blocker-Gate sowie dokumentierte 24h-ENISA-Triage-Bereitschaft.
    

### 5.4 Kryptografie-Härtung: Argon2id, AEAD-Limits, TPM2-OTA, Export-HPKE und WAL-Chaining

Fünf kryptografische Spezifikationslücken in den Kapiteln 10 und 11.3 werden für **v9.1** verbindlich geschlossen:

  

1. **Argon2id-Parameter (Kap. 10.1):** Festlegung nach **RFC 9106** und **OWASP** (16-Byte-CSPRNG-Salt, 32-Byte-KEK): Profil `Micro` nutzt `m = 19 MiB (19.456 KiB), t = 3, p = 1` (OWASP-konform ohne OOM bei 128 MiB); `Edge / Base / Regulated` nutzen `m = 64 MiB (65.536 KiB), t = 3, p = 4` (RFC-9106-Profil für speicherbegrenzte Umgebungen).
    
2. **AES-256-GCM-SIV AAD-Bindung und Schlüssellimits (Kap. 5.2, 10.1):** Gemäß **RFC 8452** (Abschnitt 9) werden 96-Bit-Nonces aus einem CSPRNG erzeugt; eine konservative Key-Rotation greift spätestens bei 2³⁰ Nachrichten oder 2³⁶ Blöcken (1 TiB) je Unterschlüssel — weit innerhalb der Grenzen aus RFC 8452 und `draft-irtf-cfrg-aead-limits`. Zwingend vorgeschrieben wird die **AAD-Bindung** `AAD = domain_tag ‖ store_id ‖ format_ver ‖ blob_class ‖ file_id ‖ offset_or_seq` gegen Block-Swapping, Rollback und Cross-File-Replay.
    
3. **TPM2-OTA-Lockout-Schutz und Hardware-Signatur (Kap. 10.1, 10.3):** Naives Sealing gegen statische TPM2-PCRs sperrt den Roboter nach jedem Kernel- oder Firmware-OTA aus seinem Gedächtnis aus. `KeySource::Tpm2` muss daher **TPM2 Signed PCR Policies (****`systemd-creds --tpm2-public-key`** **/** **`systemd-pcrlock`****)** sowie zwingend einen unabhängigen **Offline-Recovery-Key-Slot** in `keys.hdr` unterstützen. Im Profil `Regulated` muss zudem der private Ed25519-Signaturschlüssel für Auditkette und `DeletionProof` hardwaregebunden sein (TPM2 / Secure Element), damit lokale Root-Rechte keine rückwirkende Neusignierung der Auditkette erlauben.
    
4. **Auflösung des Export-/Import-Widerspruchs (Kap. 11.3):** Kapitel 11.3 widerspricht sich selbst (_„Ein Export enthält keine Schlüssel. Ein Export ist ohne Schlüssel nicht lesbar.“_) ohne Verschlüsselungsverfahren. **v9.1** spezifiziert **Envelope Encryption nach RFC 9180 HPKE** (`DHKEM(X25519, HKDF-SHA256)`, `HKDF-SHA256`, `AES-256-GCM`; optional Argon2id-Passphrase-Wrapping für Offline-Backups): Ein frischer zufälliger `Export-CEK` verschlüsselt die Export-Chunks und wird an den öffentlichen Empfänger-Schlüssel versiegelt; das Manifest wird vom Quellroboter per Ed25519 signiert. Der interne Store-DEK verlässt den Roboter nie.
    
5. **Vereinheitlichtes WAL-****`prev_tag`****-Chaining (Kap. 5.2, 10.1):** Kapitel 5.2 zeigt kein HMAC-Feld im `MFW5`-Frame, während Kapitel 2.5/10.1/16 eine `WAL-HMAC-Kette` in `Regulated` fordern. Statt einer redundanten zweiten MAC-Schicht bindet **v9.1** im verschlüsselten Betrieb den 16-Byte-AEAD-Tag des Vorgänger-Frames direkt als AAD-Präfix in den nächsten WAL-Frame (`prev_tag`-Chaining) und verankert die Ketten-Spitze atomar im Manifest (`WalCheckpoint`).
    

---

## 6. Robotik-Integration, Verifikations-Gates und Spezifikations-Hygiene

Selbst ein fehlerfreier Speicherkern scheitert in der Produktintegration, wenn C-ABI-Signaturen gegen eigene Regeln verstoßen, ROS-2-Executor-Threads blockieren oder Abnahmekriterien technisch widersprüchlich sind.

  

### 6.1 Korrektur der C-ABI (Kap. 12.2) und der ROS-2-Brücke (Kap. 12.3)

In Kapitel 12.2 widersprechen die C-Signaturen vier eigenen Anforderungen: `ctx_erase_subject` übernimmt `const char* source_id` ohne Längenangabe entgegen der expliziten UTF-8-Slice-Regel; allen Eingabe-Structs (`ctx_config`, `ctx_observation`, `ctx_query`) fehlt ein `uint32_t struct_size`-Feld zur binärkompatiblen Erweiterbarkeit; `ctx_observe` trägt einen `deadline_ms`-Parameter, obwohl es gemäß `INV-ROB-2` niemals blockieren darf; `ctx_relate` erscheint bereits in der 1.0-ABI, obwohl der Graph erst ab Release 1.1 existiert; und `ctx_emergency_wipe` (gefordert im Bedrohungsmodell Kap. 10.9) fehlt vollständig. Zudem sollte `contextra_abi_version()` die Semver-Codierung `(major << 22) | (minor << 12) | patch` explizit definieren.

  

```c
/* Korrigierte Kern-C-ABI (contextra-ffi v1.0, cbindgen-generiert) */
typedef struct { const uint8_t* ptr; size_t len; } ctx_str;

typedef enum {
    CTX_OK = 0, CTX_DEGRADED = 1, CTX_DEADLINE = 2, CTX_REJECTED = 3,
    CTX_ERR_INPUT = 10, CTX_ERR_CONFIG = 11, CTX_ERR_IO = 12,
    CTX_ERR_CORRUPT = 13, CTX_ERR_CAPACITY = 14, CTX_ERR_P0_OVERFLOW = 15,
    CTX_ERR_POLICY = 16, CTX_ERR_POISONED = 17, CTX_ERR_PANIC = 18,
    CTX_ERR_INTERNAL = 19
} ctx_status;

uint32_t   contextra_abi_version(void);
ctx_status ctx_open(const ctx_config* cfg, ctx_store** out);            /* cfg->struct_size Pflicht */
ctx_status ctx_observe(ctx_store* s, const ctx_observation* obs);       /* lock-frei, nie blockierend */
ctx_status ctx_recall(ctx_store* s, const ctx_query* q, uint32_t deadline_ms, ctx_result** out);
ctx_status ctx_erase_subject(ctx_store* s, ctx_str source_id, uint32_t deadline_ms, ctx_erase_report* rep);
ctx_status ctx_emergency_wipe(ctx_store* s);                            /* sofortige KEK/DEK-Vernichtung */
ctx_status ctx_prepare_shutdown(ctx_store* s, uint32_t deadline_ms);
ctx_status ctx_close(ctx_store* s);
void       ctx_result_free(ctx_result* res);
```

In Kapitel 12.3 sind `/contextra/erase_subject` und `/contextra/export` als **ROS-2-Services** modelliert. Da physisches Löschen und verschlüsselter Export Sekunden bis Minuten beanspruchen können, blockieren synchrone Services ROS-2-Executor-Threads und bieten weder Fortschritts-Feedback noch Abbruchsemantik. In **v9.1** werden `/contextra/erase_subject` und `/contextra/export` zwingend als **ROS-2-Actions (****`rclcpp_action`****)** mit Progress-Feedback und Cancel-Token spezifiziert; nur kurzlebige, deadline-gebundene Abfragen (`/contextra/recall`, `/contextra/search`) bleiben Services. Der `contextra_node` verwendet einen `MultiThreadedExecutor` mit getrennten `CallbackGroups` (`Reentrant` für L1/L2-Abfragen, `MutuallyExclusive` für Lifecycle-Übergänge) und unterstützt `rmw_zenoh_cpp` (ROS 2 Jazzy/Kilted) — wobei die Integrationsdoku den standardmäßigen 48-MiB-Zenoh-SHM-Puffer je Prozess (relevant für `/dev/shm` und cgroup-v2-Budgets auf Jetson) explizit in die Systemplanung einbezieht.

  

### 6.2 Realistische Verifikations-Gates: Miri-Grenzen und A-11-Entkopplung (Kap. 14)

Kapitel 14.2 und 14.4 verlangen pauschal **Miri** als Pflicht-Gate auf beiden Unsafe-Inseln. Miri prüft zwar speicherbezogenes Undefined Behavior (Stacked/Tree Borrows, Data Races) und emuliert zunehmend AVX-512-Intrinsics, kann jedoch Linux-spezifische OS-Syscalls wie `flock`, `mlock`, `fdatasync`, `posix_fadvise` und `statfs` in `contextra-sys` sowie Teile nativer SIMD-/FFI-Pfade nicht vollständig ausführen. **v9.1** schärft das Gate praxistauglich: Miri (Stacked + Tree Borrows) ist Pflicht für sämtliche Pointer-, Buffer-, Codec-, FFI-Marshaling- und Miri-fähigen SIMD-Tests; für OS-Syscall-Wrapper (`contextra-sys`), `contextra-ffi` und native AVX2-/AVX-512-/NEON-Kernels treten **ASan + UBSan + TSan + strace-****`fsync`****-Nachweis + reale** **`x86_64`****-/ARM64-Differenztests** als verpflichtende komplementäre Gates hinzu.

  

Zudem besteht zwischen Abnahmekriterium **A-11** (Kap. 14.7: 30-Tage-Replay eines realen Pilotlogs vor Release 1.0) und Entscheidung **E-1** (Kap. 17: Festlegung von Pilotpartner und Referenzkorpus erst bis Tag 90) ein Henne-Ei-Konflikt. **v9.1** trennt sauber in **A-11a (Release-1.0-GA-Gate):** 30-Tage-Soak-Replay gegen standardisierte öffentliche Robotik-Logs (z. B. ROS-2-MCAP-Datensätze mit Fehler- und Lastinjektion) und **A-11b (Feldvalidierung G4):** 30-Tage-Replay realer Pilotpartner-Logs vor Freigabe adaptiver/kognitiver Features auf Default (`G5`).

  

### 6.3 Bereinigung der internen Spezifikations-Widersprüche (Querverweise, Invarianten, Phasenplan)

Eine vollständige Querverweis-, Invarianten- und Phasenprüfung von v9.0 ergibt **9 Referenz- und Definitionslücken** (1 fehlende Garantiegrenze in 10.6 unter P0-5, 1 fehlende Hardware-Definition R1/R2, 7 falsche Kapitelverweise), **4 Invarianten-Defekte** (1 Konflikt `INV-ROB-2`/`INV-ROB-9` unter P0-6 sowie 3 Registermängel) und **10 Release-/Phasen-Konflikte** (inkl. WASM in Kap. 2.5 und `ctx_relate` in Kap. 6.1):

  

|**Kategorie**|**Fundstelle in v9.0**|**Konkreter Konflikt / Defekt**|**Korrektur für v9.1**|
|---|---|---|---|
|**Fehlende Hardware-Definition (1)**|Kap. 14.7 (A-6), Kap. 17 (E-1)|Nennt „Referenzgerät R2 (Edge)“, definiert aber weder **R1** noch **R2** im gesamten Dokument.|Neues Kap. 14.0: **R0 (Micro):** Cortex-A53/A55, 1 GB RAM, 32 GB eMMC `ext4`; **R1 (x86_64 IPC):** 4–8 Kerne, ≥ 16 GB RAM, NVMe `ext4`; **R2 (Edge ARM64):** NVIDIA Jetson Orin NX 16 GB, NVMe `ext4`, JetPack 6/7.|
|**Defekte Querverweise (7)**|Kap. 1.2 (P-4, P-6), 1.5, 4.5, 5.2, 5.9, 7.8|P-4 → 6.1.5 statt `6.1.4`; P-6 → 8.4 statt `8.5 / 7.11 / 9.8`; 1.5 → 12.5 statt `11.4`; 4.5 & 5.9 → 12.6 statt `11.3`; 5.2 → 6.10 statt `6.9`; 7.8 zitiert undefiniertes `P-24`.|Alle 7 Referenzen korrigieren; `P-24` durch `INV-GRAPH-LOCAL-1` ersetzen (zusammen mit Kap. 0.5/10.6 und R2 alle 9 Lücken geschlossen).|
|**Fehlende / doppelte Invarianten (3)**|Kap. 3.2 vs. 5.4, 6.1.2, 7.8, 8.7|`INV-COMPACT-1` (Kap. 5.4) und `INV-CLM-1` (Kap. 8.7) fehlen im Register 3.2; `INV-DELETE-2` ist doppelt belegt (HNSW vs. Graph).|`INV-COMPACT-1`, `INV-CLM-1`, `INV-ENOSPC-1` in 3.2 aufnehmen; `INV-DELETE-2` aufspalten in `INV-VEC-DEL-1` und `INV-GRAPH-DEL-1`.|
|**Release-Konflikt** **`contextra-adapt`**|Kap. 2.2, 9, 15, 16 vs. Kap. 18|Kap. 2.2/9/15/16 ordnen Adaptivität **1.1** zu; Kap. 18 legt Phase P6 in **1.2**.|Einheitlich **Release 1.2 (Phase P6)** für die gesamte adaptive Schicht (`contextra-adapt`).|
|**Phasen-Inversion P4 vs. P5**|Kap. 18 (P4 vs. P5)|P4 (Reflexion) enthält _Konnektivität & Edge-Reinforcement_, obwohl der Graph (CSR) erst in P5 entsteht.|_Konnektivität & Edge-Reinforcement_ nach **Phase P5** verschieben.|
|**Auditkette-Konflikt**|Kap. 16 vs. Kap. 18|Kap. 16 fordert Auditkette in **1.0 (Regulated ●)**; Kap. 18 plant Auditkette erst in **P4 (1.1)**.|PII-freie Auditkette + WAL-`prev_tag`-Chaining verbindlich in **Phase P2 (Release 1.0)** ziehen.|
|**Verwaiste 1.1-Features & GASP**|Kap. 6, 8, 11, 15, 16 vs. Kap. 18|Reranker, DiBuD, Adaptives `ef`, Scratchpad, Missionsschleife/DLQ fehlen in P4/P5; GASP (1.1) hat erst in 1.2 (Stufe 2) einen Aufrufer.|Reranker, DiBuD, Adaptives `ef`, Scratchpad und Missionsschleife/DLQ in **P4/P5** einplanen; GASP gemeinsam mit Stufe-2-Synthese nach **1.2 (P7)** schieben.|
|**MCP-, Python- & E-3-Hygiene**|Kap. 2.2, 12.1, 12.4, 16, 17|`contextra_forget` vs. `contextra_erase` doppelt; `contextra-py` fehlt in 12.1 & 16; E-3 (KV-Cache-Port) vor 1.1 fällig obwohl KV-Cache erst 1.2 ist.|`contextra_forget` streichen (ein eindeutiges `contextra_erase` mit `scope`); `contextra-py` in 12.1 & 16 ergänzen; E-3 auf „vor 1.2“ terminieren.|

---

## 7. Konsolidierte Patch-Tabellen für Soll-Spezifikation v9.1

Die folgenden drei Tabellen ersetzen die betroffenen Abschnitte der Kapitel 2.5, 18 und Anhang A von v9.0 und stellen mathematische, architektonische und regulatorische Widerspruchsfreiheit her.

  

### 7.1 Korrigierte Deployment-Profile (ersetzt Kap. 2.5)

Jedes Profil erfüllt streng `Σ Teilbudgets ≤ 0,88 · max_ram_mb` (mindestens 12,5 % Reserve) sowie `erase_reserve_bytes ≥ ceil(1,33 · B_min)` mit `B_min = ceil(1,15 · (MAX_FILE_BYTES + WAL_SEGMENT_BYTES + 4 MiB))`.

  

|**Eigenschaft**|**Micro**|**Edge (Standard)**|**Base**|**Regulated**|
|---|---|---|---|---|
|**Referenzhardware**|R0 (Cortex-A, 1 GB RAM, eMMC)|R2 (Jetson Orin NX 16 GB, NVMe)|R1 (x86_64 IPC, ≥ 16 GB, NVMe)|R1/R2 (Pflege, Klinik, öffentl. Raum)|
|**Hartes RAM-Budget (****`max_ram_mb`****)**|`128 MiB` (`112 MiB` Summe, `16 MiB` Reserve)|`512 MiB` (`400 MiB` Summe, `112 MiB` Reserve)|`4.096 MiB` (`2.304 MiB` Summe)|`4.096 MiB` (`2.304 MiB` Summe)|
|**MemTable (Active + Imm gesamt)**|`4 + 4 = 8 MiB`|`32 + 32 = 64 MiB`|`128 + 128 = 256 MiB`|`128 + 128 = 256 MiB`|
|**Compaction-Streaming-Peak**|`16 MiB`|`48 MiB`|`256 MiB`|`256 MiB`|
|**S3-FIFO Block-Cache (****`O_DIRECT`****)**|`16 MiB` (`2` Shards)|`64 MiB` (`8` Shards)|`512 MiB` (`32` Shards)|`512 MiB` (`32` Shards)|
|**Vektor-RAM-Kappe (100k × 384d)**|Flat SQ8 (`≤ 28 MiB`)|SQ8-in-RAM + ACORN-1 + Disk-`f32`-Rescore (`64,8 MiB`, Kappe `≤ 72 MiB`)|SQ8/f32 + ACORN-γ (`γ = 2, M_β = 32`, `≤ 512 MiB`)|wie Base|
|**Max. Dateigröße (****`MAX_FILE_BYTES`****)**|`4 MiB`|`16 MiB`|`64 MiB`|`64 MiB`|
|**WAL-Segmentgröße (recycelt)**|`2 MiB`|`8 MiB`|`32 MiB`|`32 MiB`|
|**`erase_reserve_bytes`** **(Pflicht)**|`≥ 16 MiB` (`B_min ≈ 12 MiB`)|`≥ 64 MiB` (`B_min ≈ 33 MiB`)|`≥ 192 MiB` (`B_min ≈ 115 MiB`)|`≥ 192 MiB` (`B_min ≈ 115 MiB`)|
|**Durability & WAL-Kette**|`Synced` (`CRC-32C`)|`Synced` (`CRC-32C` + opt. AEAD)|`Synced` (`CRC-32C` + AEAD)|`Synced` + `AEAD` + **`prev_tag`****-Chaining (Pflicht)**|
|**Verschlüsselung & Argon2id**|Optional (`m = 19 MiB, t = 3, p = 1`)|Empfohlen (`m = 64 MiB, t = 3, p = 4` / TPM2)|Standard (`m = 64 MiB, t = 3, p = 4` / TPM2)|**Pflicht** (TPM2 Signed PCR + Recovery-Slot)|
|**Löschmodus & Nachweis**|Physischer Rewrite (`Purged`)|Physischer Rewrite + opt. Subject-DEK|**Subject-DEK** **`CryptoShred`** + Rewrite|**Subject-DEK** **`CryptoShred`** + Ed25519-Proof v3 + PII-freies Audit-Log|
|**WA-Alarm / Flash-Schutz**|`WA > 4` + Tages-TBW-Cap|`WA > 6` + Tages-TBW-Cap|`WA > 8`|`WA > 8`|

### 7.2 Konfliktfreier Phasen- und Release-Plan (ersetzt Kap. 18)

|**Release**|**Phase**|**Bereinigter Umfang (ohne Abhängigkeits- oder Versionskonflikte)**|**Ausstiegskriterium**|
|---|---|---|---|
|**1.0**|**P1 Kern**|Store (`MFW5` mit `CRC-32C` + Segment-Recycling + `prev_tag`-AEAD, `CSG2` mit `analyzer_fingerprint`, `Manifest` Format 8, `Tombstone`-Manifest), `O_DIRECT` + S3-FIFO, gekoppelte `RESERVE`/`MAX_FILE_BYTES`, CoW-FS-Rejection, Cold-Poison-Recovery, `submit_commit` + Dokument-OCC + MVCC, `(boot_epoch, CLOCK_BOOTTIME)`, BM25-WAND, Flat-SQ8, Beobachtungsschema & P0-Coalescing, korrigierter `StepFloor`-Decay, gehärtete C-ABI (`catch_unwind`, `struct_size`, `ctx_str`), CycloneDX-SBOM|A-1, A-2, A-7, A-9, A-11a (30-Tage-Stress-Replay), CRA-SBOM grün|
|**1.0**|**P2 Retrieval & Compliance**|`RoaringBitmap`-Pre-Scope, exakter SQ8-Crossover (`≤ 5 %`) + ACORN-1, RRF, Rohfeature-Kalibrierung & statische Split-Conformal-Abstention, Packer (`BLAKE3`-Marker), **Subject-DEK** **`CryptoShred`** + TPM2 Signed PCR Policy, zweistufiges `verify-erased` + Ed25519-Proof v3, **PII-freies Audit-Log +** **`RetentionClass`** **/** **`LegalHold`**, RFC-9180-HPKE-Export/Import|A-3, A-4, A-5, A-6 erfüllt; `Regulated`-Audit komplett|
|**1.0**|**P3 Robotik-Integration**|ROS-2-Brücke (eigenes Repo, Actions für `erase`/`export`, `MultiThreadedExecutor` + `CallbackGroups`, `rmw_zenoh`), MCP-Server (ohne `contextra_forget`-Doppelung), korrigierte Notabschaltung (Reflexion-Stopp zuerst), `doctor` inkl. `barrier`/`fua`/`fsync`-Latenzprobe|A-8, A-10, A-12 erfüllt|
|**1.1**|**P4 Kognition & Checkpoints**|Konsolidierung Stufe 1 (inkl. strikter Art.-17-Ableitungskaskade), adaptiver Zerfall, Checkpoints mit Tombstone-Löschsperre, Missionsschleife/DLQ, Scratchpad (`INV-CLM-1`), Reranker (Anytime), DiBuD, Adaptives `ef`|Rekonstruktionsfehler `≤ 3 %`, A-11b (reales Pilot-Replay, G4)|
|**1.1**|**P5 Weltmodell (Graph)**|`contextra-graph` (CSR + Provenienz-Refcounts auf Entitäten, Hyperkanten), regelbasierter Extraktor (aus in `Regulated`), gewichtetes Forward-Push-PPR, PathRAG, Leiden, Löschkaskade (`INV-GRAPH-LOCAL-1`), Konnektivität & Edge-Reinforcement|Graph-, PathRAG- und Löschkaskaden-Gates bestanden|
|**1.2**|**P6 Adaptivität**|`contextra-adapt` (korrigierter Velocity-PI, Homöostat inkl. TBW-Cap, JSD-CUSUM + Catoni-CUSUM, Cholesky-Discounted-LinUCB, FC-TS, Online-ACI mit Delay-Kohorten, IPS, Replicator), zwingend zuerst im Schattenmodus|Alle Kap.-15-Gates + `≥ 14` Tage Feldvalidierung (G4)|
|**1.2**|**P7 Erweiterungen**|DiskANN, RaBitQ, KV-Cache/KIVI (mit neuem Port E-3), Konsolidierung Stufe 2 + GASP-Grounding, Query-Umformulierer, `contextra-py`|Je eigenes G3-/G4-Gate|

### 7.3 Neue und korrigierte Kernkonstanten (Ergänzung zu Anhang A in `contextra-types`)

|**Name**|**Typ**|**Wert (v9.1)**|**Status**|**Begründung**|
|---|---|---|---|---|
|`MAX_FILE_BYTES_MICRO / EDGE / BASE`|`u64`|`4 / 16 / 64 MiB`|`[F]`|Verhindert übergroße SSTables/CSG2 für garantierte `ENOSPC`-Umschreibbarkeit (`INV-ENOSPC-1`).|
|`ERASE_RESERVE_MIN_MICRO / EDGE / BASE`|`u64`|`16 / 64 / 192 MiB`|`[F]`|Ersetzt das unterdimensionierte `ERASE_RESERVE_MIN_EDGE = 16 MiB`.|
|`EXACT_SQ8_SCAN_THRESHOLD`|`usize`|`5.000`|`[P]`|Kostenbasierter Crossover: exakter SQ8-Bitmap-Scan (Modell `~0,44 ms`, `100 %` Recall) statt Graph-Traversierung.|
|`AEAD_MAX_MESSAGES_PER_SUBKEY`|`u64`|`1 << 30` (2³⁰)|`[F]`|Konservative Key-Rotation-Schwelle für AES-256-GCM-SIV gemäß RFC 8452 / CFRG AEAD Limits.|
|`ARGON2_MEM_KIB_MICRO / EDGE`|`u32`|`19.456 / 65.536`|`[F]`|Verbindliche Speicherhärte nach OWASP / RFC 9106 ohne Micro-OOM.|
|`DEADLINE_CHECK_STRIDE`|`usize`|`64`|`[P]`|Kooperative Abbruchprüfung in allen CPU-Suchschleifen zur Durchsetzung von L1/L2-Deadlines.|
|`P0_QUEUE_RATIO`|`f64`|`0.5`|`[F]`|Reservierte Warteschlangenhälfte für P0 mit deterministischem Coalescing und `CTX_ERR_P0_OVERFLOW` bei Sättigung.|

Mit diesen Korrekturen wird Contextra v9.0 von einem an kritischen Stellen widersprüchlichen Entwurf zu einer **mathematisch geschlossenen, Linux- und Flash-realistischen sowie auditfähigen Zielspezifikation (v9.1)** gehärtet, die den kombinierten Anforderungen autonomer Physical-AI-Systeme und der europäischen Compliance-Landschaft 2026–2028 standhält.