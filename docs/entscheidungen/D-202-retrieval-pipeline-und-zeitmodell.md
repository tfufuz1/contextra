# D-202 — Retrieval-Pipeline (Pre-Scope, SQ8-Crossover, Rohfeature-Kalibrierung), Zeitmodell und Vertikale Relations-Schicht

**Status:** Angenommen, 2026-12-16, revidiert 2026-12-17 (`D-207`) · **Ergänzt:** `D-184`, `D-186`, `D-188`, `D-200` · **SPEC:** §4, §6, §7

## Kontext
Das Audit von v9.0 zeigte vier funktionale Konstruktionsfehler in der Retrieval- und Zeitschicht:
1. Nachgelagerte Filterung nach Top-`k`-Kürzung verletzt `INV-SEARCH-3` und lässt selektive Anfragen verhungern.
2. ACORN verwechselte den Build-Time-Parameter `γ` mit einem Query-Time-Parameter und vernachlässigte die Überlegenheit eines exakten SQ8-SIMD-Scans bei hoher Selektivität.
3. Kalibrierung/Abstention auf RRF-Rangscores scheitert bei Out-of-Distribution-Anfragen (OOD), weil RRF Rohscore-Magnituden verwirft.
4. `boot_id` allein liefert keine chronologische Ordnung über Neustarts, `CLOCK_MONOTONIC` pausiert im Suspend, `StepFloor` prüfte `elapsed` statt `access_count`, und Text-Segmente benötigten einen persistierten `analyzer_fingerprint`.

Zudem existiert im laufenden Arbeitsbaum bereits ein leichtgewichtiger `_ctx.relations`-Pfad in `contextra-engine` (chunk-gebundene Entitäten, Hyperkanten, bitemporales `TimeScope`, `derived_from`-Kaskade, PathRAG), während `contextra-graph` (10.545 LOC, CSR + Forward-Push-PPR + `GraphErasure`) im Workspace ruht.

## Entscheidung
1. **Pre-Scope vor Signalausführung (`INV-SEARCH-3`):**
   - Auf dem gepinnten `CommitSeq` (`INV-SEARCH-1`) wird einmalig die gültige Slot-Bitmap berechnet und direkt in BM25-WAND und Vektorsuche injiziert:
     `allowed = VisTable(seq) \ ErasureGate \ Superseded ∩ MetadataIndex(Φ) ∩ ValidityWindow ∩ MemoryType ∩ TrustMin ∩ Scope`
   - Kürzung auf `k` erfolgt erst *nach* Fusion und optionalem Rerank.
2. **Kostenbasierter SQ8-Crossover & ACORN-1 / ACORN-γ:**
   - Für `|allowed| ≤ EXACT_SQ8_SCAN_THRESHOLD` (`5.000` Slots [P]) führt die Engine einen **exakten SQ8-SIMD-Scan** über `allowed` mit `f32`-Nachbewertung der Top-`3·k` aus dem Log-Record aus (kein Verlust durch Graph-Fragmentierung). Derselbe Lesevorgang liefert den Anzeigetext. In L1 auf eMMC entfällt die Nachbewertung [P].
   - Oberhalb der Schwelle nutzt `Edge` **ACORN-1** (Standard-HNSW `m = 16`, 2-Hop-Expansion zur Suchzeit, 0 RAM-Aufschlag); `Standard`/`Regulated` können **ACORN-γ** mit festem Build-Time-`γ = 2, M_β = 32` aktivieren. `gamma` entfällt als Query-Parameter aus `ScopeConstraint`.
3. **Rohfeature-Kalibrierung & entkoppeltes ACI:**
   - Kalibrierung (Platt / PAVA / Split-Conformal) und Abstention (`τ_abstain = 0,35` [P]) operieren zwingend auf vornormalisierten **Rohsignal-Features** (`top1_cosine_sim`, `top1_bm25_len_norm`, `margin_top1_top2`, `multi_signal_overlap`, optional `rerank_logit`) — niemals auf RRF-Rangscores.
   - Release 1.0/1.1 nutzt statische Split-Conformal-/Platt-Kalibrierung; Online-ACI folgt erst in Release 1.2 ausschließlich auf ausgereiften Feedback-Kohorten mit festem Maximalverzug.
4. **Monotones Zeitmodell & korrigiertes `StepFloor`:**
   - Der Superblock hält `(boot_epoch: u64, last_kernel_boot_uuid: [u8; 16])` und erhöht `boot_epoch` bei jeder neuen Kernel-UUID.
   - Beobachtungen speichern `{boot_epoch, boottime_ns, wall_ns: Option<i64>}` auf Basis von `CLOCK_BOOTTIME` (läuft über Suspend/Standby weiter); auch `T_habit = 60 s` nutzt `boottime_ns`.
   - `StepFloor` koppelt den 0,5-Boden zwingend an `access_count >= 50`: `max(0.5, 0.5^(elapsed / h_proc))` bei `access_count >= 50`, sonst `0.5^(elapsed / h_proc)`.
5. **Kaltstart-Integrität:**
   - Jede Index-Datei trägt im Kopf ihre `covered_seq` und einen 128-Bit-`analyzer_fingerprint` (BLAKE3 über Sprache, Normalisierung, Lexikon-Version; bei Vektoren über Modell und Distanz). Bei Abweichung wird die Schicht neu gebaut, der Store öffnet trotzdem.
   - `MetadataIndex` und `VisTable` werden ebenfalls als Index-Cache gespeichert, um $O(N)$-Kaltstartscans zu eliminieren.
6. **Vertikale Verschmelzung von Relationen und Wissensgraph (Release 1.1):**
   - **Ebene 1 (Engine-nativ, `_ctx.relations`):** Chunk-gebundene Relationen, Hyperkanten (≤ 64 Teilnehmer), bitemporales `TimeScope`, `derived_from`-Kaskade und lokales PathRAG laufen direkt über `ChunkRecord.metadata` + `EngineApplier` (`RelationIndex` mit `RoaringBitmap`), automatisch crash-atomar und löschkonsistent.
   - **Ebene 2 (Scale-up CSR, Feature `graph`, `contextra-graph`):** Bei großen Graphen beschleunigt `CsrGraph` (nach Umstellung auf `DetMap`) gewichtetes Forward-Push-PPR (`r(u) / max(out_weight_sum(u), ε_w) > ε` inkl. Dangling-Node-Behandlung), Leiden-Communities, Konnektivität und Kantenverstärkung. Entitäten führen zwingend eine Provenienz-Referenzmenge (`provenance_docs: BTreeSet<DocId>`), damit Einzellöschungen weder fremde Kanten abreißen noch Personenreste zurücklassen (`INV-GRAPH-LOCAL-1`, `INV-GRAPH-DEL-1`).

## Abnahme
Differenztest Pre-Scope vs. erschöpfende Suche bei 1 % Selektivität (0 Verhungern, 100 % Recall im SQ8-Crossover); OOD-Abstention-Gate (`ECE ≤ 0,05`, `AUROC ≥ 0,80`, Falschablehnung ≤ 5 %); Zeitordnungs-Test über Suspend & Reboot; `StepFloor`-Property-Test; `RelationIndex`- und `GraphErasure`-Conformance (`c1`–`c7`).
