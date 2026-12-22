# Destillation: Store, Löschen, Benchmarks & Retrieval aus `docs/wissen/`, `docs/archive/` und `docs/research/`

> **Status:** Informativ (Rang 7, Referenzmaterial). **Nicht normativ.** Verbindlich sind [`docs/SPEC.md`](../SPEC.md) (v10.2), [`docs/SPEC-IMPL-8R.md`](../SPEC-IMPL-8R.md), [`docs/SPEC-IMPL-DR1.md`](../SPEC-IMPL-DR1.md) und [`docs/SPEC-IMPL-DR2.md`](../SPEC-IMPL-DR2.md).
>
> **Ausgewertete und anschließend entfernte Quellen:**
> - **`docs/wissen/`:** `loeschen-und-nachweis.md` (Stand 2026-12-22, `1f4b97f63`)
> - **`docs/archive/`:** `BENCHMARK_SPEZIFIKATION_2026-12-17.md`, `PROBLEM_DOSSIER.md`, `Contextra_Speicherkern___Tiefenanalyse_..._korrigiert.md`, `Contextra_Wurzelkorrektur_von_20_Schwachstellen_..._korrigiert.md`
> - **`docs/research/`:** Speicherkern-Audits (`Tiefenanalyse`, `Wurzelkorrektur`, `Tiefenaudit`, `Blinde Flecken`, `Einheitliche Spezifikation v11.0`, bereits in `D-207`/`D-208`/`D-210` überführt) sowie Retrieval-Recherchen (`Forschungsbericht_Contextra.md`, `Evidenzbericht Retrieval-Engine (arXiv).md`, `arXiv-Evidenz_ Hybrid-Retrieval und Agentengedächtnis.md`, `Graphfreie Alternativen zu GraphRAG.md`).

---

## 1. Konkrete offene Lösch-Befunde im Format-8-Code (`loeschen-und-nachweis.md`, Stand 2026-12-22)

Statisch am Code (`1f4b97f63`) belegte Lücken — relevant, bis `Single-Truth-8R` bzw. die zugehörigen Fixes in `DR1` abgeschlossen sind:

| Priorität | Lücke & Ursache im Bestandscode | Lösung (ohne Formatbruch) |
|---|---|---|
| **Hoch** | **Größenrotierte WAL-Segmente überleben `Purged`:** `drop(ctx.prepare_segment_rotation().await)` (`lsm/actor.rs:2043`) verwirft rotierte Pfade; `sealed_wal_paths` ist nach Neustart leer (`lsm/recovery.rs:1157`), und der WAL-Scanner überspringt alles vor dem Anker (`erasure/purge_lsm.rs:946`). | **Verzeichnisdifferenz + Voll-Scanner:** Alle WAL-Dateien `< min_replay_seg_id` per `pending-delete.list` → `unlink` → `sync_dir` entfernen; Scanner prüft **alle** WAL-Dateien nach Namensschema (Segment vor Anker = Restbefund). |
| **Hoch** | **Reste gescheiterter Flushs/Merges:** `write_fused_artifacts` (`lsm/ops/compaction.rs:225`) schreibt vor dem Manifest; `staging/` und `*.tmp` werden nur best-effort bzw. beim Öffnen geräumt. | Derselbe Verzeichnisabgleich für unreferenzierte abgeleitete Dateien, `staging/`, `*.tmp` und unreferenzierte `*.sst` (laufende Compaction-Ausgaben in RAM-Menge schützen). |
| **Hoch** | **Offene Löschaufträge werden nie wieder aufgenommen:** `open_jobs()` nur im Statusbericht (`engine/engine.rs:695`), `fail()` ohne Prod-Aufrufer. Folgen: (1) Stau ab 64 offenen Aufträgen (`Busy`), (2) Segment-Merge dauerhaft pausiert, (3) `erasure_id` aus aktueller `CommitSeq` → Retry liefert `InvalidTransition`, (4) Sperre trifft neues Dokument gleichen Namens. | Wiederaufnahme beim Öffnen + Hintergrundarbeiter (Backoff `100 ms..30 s`, nach 10 Fehlern `Quarantined` + Alarm); `erasure_id` an **Retire-Sequenz** binden; Upsert bei offenem Auftrag blockieren oder versionsgenau prüfen. |
| **Hoch** | **`erasure/journal.log` behält Dokumentschlüssel im Klartext** (auch im verschlüsselten Store): `encode_resolved_scope` (`erasure/journal.rs:298`) verdichtet erst ab 1 MiB / > 64 Abschlüssen; HMAC-Schlüssel ist prozesslokal (`OsKeyMaterialSource`). | Auftragsplan in eigene Datei `erasure/plan-<id>.bin` (im Journal nur ID + BLAKE3-Digest), Plan nach Abschlusssatz löschen + `sync_dir`; im verschlüsselten Store zusätzlich versiegeln. |
| **Hoch** | **`RESERVE` wird im Löschlauf selbst nicht freigegeben:** `erase_compact_tick` (`erasure/purge_lsm.rs:243`) und `erase_segments_inner` (`erasure/purge_segments.rs:290`) brechen mit `InsufficientSpace` ab, ohne `RESERVE` (`20/72/264 MiB`) zu entsperren. Zudem prüft SSTable-Check die Summe aller Dateien statt je Datei. | Bei `InsufficientSpace`: `ReadOnlyDegraded` + `RESERVE` freigeben + 1 Retry; Vorabprüfung je Datei (größte Einzeldatei + Journalreserve); vollständig tote Dateien zuerst nur per `unlink` entfernen; SSTables ab 64 MiB splitten. |
| **Mittel** | **`actor_state-*.bin` (Katalog) behält `DocKey` dauerhaft** (`mark_purged`, `lsm/catalog_state.rs:271`) für ABA-Schutz. | Version global über `CommitSeq` (`KeyVersion`, `DR1` `catalog_kv`) — dann darf der Eintrag komplett entfallen; Katalog als Pflichtschicht im Scanner. |
| **Mittel** | **Defekter Datensatz blockiert fremde Löschungen:** `scan_generation` (`engine/collection/purge.rs:640`) bricht beim ersten Dekodierfehler ab. | Slots/Generation aus Schlüssel lesen; defekte fremde Sätze überspringen, zählen und im Bericht ausweisen. Defekter SSTable-Block bleibt fail-closed (nie „sauber“ melden). |
| **Mittel** | **Unverschlüsselter HNSW-Snapshot (latent):** `write_fused_artifacts` (`lsm/ops/compaction.rs:~303`) würde `hnsw_bytes` unverschlüsselt schreiben (derzeit immer `None`). | Vor Einführung persistenter Graphen zwingend versiegeln und als Löschschicht testen (`Ghost Vectors`: 78–93 % Rekonstruktion aus SQ8/PQ). |
| **Mittel** | **Klartext im RAM / Swap / Core-Dumps:** `unlink` + `fadvise(DONTNEED)` nullen Seiten nicht. | `PR_SET_DUMPABLE=0` im Binary, Cache-Blöcke bei Lösch-Verdrängung nullen, Betreiberhinweis für verschlüsselten Swap. |
| **Mittel** | **Unvollständiges `verify-erased` / fehlende Fristlöschung für `delete`:** Fassade prüft nur letzte 64 B Text; `delete` hat noch keinen automatischen Frist-Trigger (`24 h` / `7 d`). | Zwei-Stufen-`verify-erased` (strukturell entschlüsselt + Leckwächter roh, Positivkontrolle Pflicht, Marken für Anfang/Mitte/Ende/`DocKey`/Vektor); stündlicher Hintergrundarbeiter für `purge_retired` (70 % gedrosselt, 100 % ungedrosselt + Alarm). |
| **Leistung** | **Kosten vieler Löschungen:** 100 Einzellöschungen ≈ 2 GB Segment-Rewrite (~19,4 MB je Erase); `DEFAULT_ERASE_REWRITE_WINDOW_SECS = 5` ungenutzt; `*.erase.tmp` (`erasure/purge_lsm.rs:298`) erzeugt unnötigen `fsync`. | Sammelwarteschlange (5 s / 1024 Docs / 70 % Frist / `flush`), Compaction-Huckepack, 1 Scannerlauf je Bündel, gedrosseltes `IoBudget` für Fristlöschungen; ggf. kleinere Segmente (4–8 MiB) nach Messung. |

**Bereits widerlegt / erledigt (nicht erneut verfolgen):**
- `ENAMETOOLONG` nach 13 Löschungen → behoben (`1bc76992e`).
- `erase_segments_cost` ohne `flush_mutex` → behoben (`3c768ac10`).
- Ältere Generationen werden nicht mitgelöscht → umgesetzt (`older_generations`).
- `scanner/purge.rs` (R10 P0-1..P0-4) → veralteter, nicht mehr existierender Code.

---

## 2. Destillierte Store- & Mess-Baselines (`docs/archive/` & Speicherkern-Audits)

Die fünf Speicherkern-Audits (Dez 2026) sind bereits normativ in `D-207`, `D-208`, `D-210`, `D-211` und `SPEC-IMPL-8R/DR1/DR2` eingeflossen. Bleibende Kernaussagen und Mess-Wahrheiten (Messlauf `f9e595156`, 2026-12-17/18):

- **WA-Artefakt entlarvt (`P01`):** `38,78×` (`r1-measure`) und `116,5×` (`scale-100k`) waren Large-Folio-Effekte auf Linux ≥ 6.16 (behoben durch `WAL_ZERO_BUF_BYTES = 4 KiB`). Reale Format-8-Geräte-WA bei `grp = 1` ≈ `6,0–6,1×`. Messung künftig **nur** über `/sys/block/*/stat`, cgroup v2 `io.stat` und SMART/EXT_CSD.
- **Commit-Latenz (`P03`):** `wal_bench` `7,34 ms` vs. `engine_end_to_end` `2,34 ms` war primär ein `sync_all`-/`reserve.rs`-Defekt (`B-548`). Ziel Einzel-Commit ≤ `1,2×` Roh-`fdatasync`.
- **Kaltstart (`P04`):** Clean Open `301–491 ms`, Crash-Open `2.758 ms` (10.002 Frames) wegen fehlendem `IndexCache` (`Kind 4`, `Z-9`). Ziel: Clean Open ≤ `50 ms`, Crash-Open ≤ `500 ms`.
- **RAM (`P07`):** ASan-RSS-Spike war ein ASan-Quarantäne-Artefakt; realer Vektor-RAM bei 100k × 384d (SQ8 + HNSW, Zero-Duplication) ≈ `55,8–56,5 MiB` (passt in `Edge`-Kappe `72 MiB`).
- **I/O & `mmap` (`P13`):** `mmap` verboten (`SIGBUS` bei `ENOSPC`, Page-Cache-Verdrängung auf Jetson UMA). `O_DIRECT` + 128-B-`CachePadded` S3-FIFO (mit `BufferedNoCache`-Fallback nach `EXP-3`).
- **Verifikation (`P18`, `P19`):** Messhygiene zwingend `MemorySwapMax=0`, `no_turbo=1`, `< 85 °C`, `n ≥ 5`, `POSIX_FADV_DONTNEED`, HdrHistogram; keine `tmpfs`-`fsync`-Messungen. Loom/Shuttle direkt auf echten Kernstrukturen (`RankedMutex`/`SuperVersionCell`), Miri (`< 180 s`), LazyFS, `dm-log-writes`, `dm-flakey`.
- **Eskalationspfad (`D-211`):** `O7 — Single-Truth-8R` (In-place-Reduktion auf `MFW5` + `SSTable V5` + `MANIFEST` v3 + `0 tokio`), bei reinem `AB-5`-Verstoß `Blob-V6`, erst bei harten Umkehrbedingungen `Format 9S` (`O2`).

---

## 3. Destillierte Kernbefunde aus den Retrieval- & GraphRAG-Recherchen

Aus `Forschungsbericht_Contextra.md`, `Evidenzbericht Retrieval-Engine (arXiv).md`, `arXiv-Evidenz_ Hybrid-Retrieval und Agentengedächtnis.md` und `Graphfreie Alternativen zu GraphRAG.md`:

- **Hybride Suche schlägt Einzelsignale:** Kombination aus BM25/FTS + quantisiertem Dense-Retrieval (SQ8) + leichtem Reranking (`Top-3k`/`5k` `f32`-Rescore) ist auf 4C/8GB-CPU-Hardware das beste Kosten-/Qualitätsverhältnis.
- **Kein schweres GraphRAG im Basispfad:** Auf ressourcenbeschränkter Büro-/Edge-Hardware erreichen strukturierte Chunk-Hierarchien, hybrides Retrieval, Metadaten-/Relationsfilter und iterative Host-Suche (2–3 Hops) vergleichbare oder bessere Trefferquoten als klassische LLM-gebaute Wissensgraphen — ohne deren enorme Ingest-/Speicher- und Löschkosten.
- **Deterministische Pre-Scopes vor ANN:** Mandanten-, ACL-, Zeit- und Löschfilter werden **vor** bzw. während der Suche (Pre-Scope / ACORN-1) angewendet, nicht als unsicheres Post-Filtering.
- **Qualität muss real gemessen werden:** Synthetische Zufallsvektoren verschleiern Recall-Klippen; echte Embeddings (`384d`/`768d`/`1536d`) und deutsche/englische Goldsets sind Pflicht (`EXP-6`).
- **Speicher vs. Rechenzeit:** 4-Bit/8-Bit-Quantisierung mit Disk-Rescoring ist das tragende Muster für `10⁵–10⁶` Chunks unter `220 MiB` (`Edge`).
