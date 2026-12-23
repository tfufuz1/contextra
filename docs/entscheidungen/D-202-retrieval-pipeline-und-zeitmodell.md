# D-202 — Retrieval-Pipeline (Pre-Scope, SQ8-Crossover, Rohfeature-Kalibrierung), Zeitmodell und Vertikale Relations-Schicht

**Status:** Angenommen, 2026-12-16, revidiert 2026-12-17 (`D-207`) und 2026-12-18 (`D-208`) · **Ergänzt:** `D-184`, `D-186`, `D-188`, `D-200` · **SPEC:** §4, §6, §7, §10.2 (Gate B-6)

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
     `allowed = VisTable(seq) \ ErasureGate \ Superseded ∩ MetadataIndex(Φ) ∩ TimeWindow ∩ ValidityWindow ∩ MemoryType ∩ TrustMin ∩ Scope`
   - Kürzung auf `k` erfolgt erst *nach* Fusion und optionalem Rerank.
2. **Kostenbasierter SQ8-Crossover, segmentiertes ParlayANN-HNSW & Cross-ISA-Determinismus (`D-208`):**
   - Für `|allowed| ≤ EXACT_SQ8_SCAN_THRESHOLD` (`5.000` Slots [P]) führt die Engine einen **exakten SQ8-SIMD-Scan** (bit-exakte `i32`-Akkumulation) über `allowed` mit FMA-freier `f64`-Top-`3·k`-Nachbewertung aus dem Log-Record aus (`x86_64 == aarch64` SHA-256 bitgleich, `B-58`). Derselbe Lesevorgang liefert den Anzeigetext. In L1 auf eMMC entfällt die Nachbewertung [P].
   - Oberhalb `HNSW_MIN_VECTORS = 5_000` nutzt `Edge`/`Standard` **segmentiertes HNSW** (max. 4 unveränderliche Segmente bis `MAX_HNSW_SEGMENT_VECTORS = 32_768` + `Sq8FlatTail ≤ 4_096`, Lock-freier ParlayANN-Batch-Build `B = 512`, `calibrate_ef()`, `RECALL_EF_FLOOR = 128`, `Patience = 12`, Software-Prefetch, `B-359`) mit **ACORN-1** in allen Profilen mit HNSW. Build-Time-ACORN-γ entfällt (`B-364`): es war nie gebaut (nur ungenutzte Konstanten) und kostet laut `docs/SPEC-IMPL-DR2.md` §3.1 ein Vielfaches an Bauzeit und RAM. `gamma` entfällt als Query-Parameter aus `ScopeConstraint`.
3. **Fusion, Rohfeature-Kalibrierung, Lizenz-Policy & entkoppeltes ACI (`D-208`):**
   - Neben `WeightedRrf` wird **`FusionMode::ConvexCombination { alpha, bm25_scale }`** verdrahtet (`B-715`). Kalibrierung (Platt `< 500` Labels / PAVA `≥ 1_000` Labels / Split-Conformal) und Abstention (`τ_abstain = 0,35` [P]) operieren zwingend auf vornormalisierten **Rohsignal-Features** (`dense_top1_cos`, `dense_margin_1_2`, `bm25_top1_norm`, `signal_agreement`, optional `rerank_logit`) — niemals auf RRF-Rangscores.
   - **Freigabestufe:** Statische Split-Conformal-/Platt-/PAVA-Kalibrierung und `FusionMode::Convex` gehören zu **Release 1.1 (Gate B-6)**; Online-ACI folgt in Release 1.2 ausschließlich auf ausgereiften Feedback-Kohorten mit festem Maximalverzug.
   - **Kommerzielle Embedding-Lizenz-Policy (`D-208` §5.1):** Keine CC-BY-NC-Modelle (insbesondere `jina-embeddings-v3`/`v5`) in Defaults/Presets; Referenzmatrix ausschließlich MIT/Apache-2.0 (`multilingual-e5-small`/`nomic-embed-text-v2` auf R0, `Qwen3-Embedding-0.6B`/`BGE-M3` auf R2/R1); Voll-PLAID im Edge-RAM verworfen. Offline-Evaluation (`EXP-6`, `B-1069`): GermanQuAD (2.044 Queries), MIRACL-de, GerDaLIR, BEIR + 200 Abstention-Queries (`ΔnDCG@10 ≥ +0,03`, `ECE ≤ 0,05`, `AUROC ≥ 0,80`).
4. **Monotones Zeitmodell & korrigiertes `StepFloor`:**
   - Der Superblock hält `(boot_epoch: u64, last_kernel_boot_uuid: [u8; 16])` und erhöht `boot_epoch` bei jeder neuen Kernel-UUID.
   - Beobachtungen speichern `{boot_epoch, mono_ns, wall_ns: Option<i64>}` auf Basis von `CLOCK_BOOTTIME` (läuft über Suspend/Standby weiter); auch `T_habit = 60 s` nutzt `boottime_ns`.
   - `StepFloor` koppelt den 0,5-Boden zwingend an `access_count >= 50`: `max(0.5, 0.5^(elapsed / h_proc))` bei `access_count >= 50`, sonst `0.5^(elapsed / h_proc)`.
5. **Kaltstart-Integrität:**
   - Jede Index-Datei trägt im Kopf ihre `covered_seq` und einen 128-Bit-`analyzer_fingerprint` (BLAKE3 über Sprache, Normalisierung, Lexikon-Version; bei Vektoren über Modell und Distanz). Bei Abweichung wird die Schicht neu gebaut, der Store öffnet trotzdem.
   - `MetadataIndex` und `VisTable` werden ebenfalls als Index-Cache gespeichert, um $O(N)$-Kaltstartscans zu eliminieren.
6. **Vertikale Verschmelzung von Relationen und Wissensgraph (Release 1.1):**
   - **Ebene 1 (Engine-nativ, `_ctx.relations`):** Chunk-gebundene Relationen, Hyperkanten (≤ 64 Teilnehmer), bitemporales `TimeScope`, `derived_from`-Kaskade und lokales PathRAG laufen direkt über `ChunkRecord.metadata` + `EngineApplier` (`RelationIndex` mit `RoaringBitmap`, implementiert zwingend `ErasureLayer` + `LayerScanner` + `LayerWitness` und besteht `c1`–`c7`), automatisch crash-atomar und löschkonsistent.
   - **Ebene 2 (Scale-up CSR, Feature `graph`, `contextra-graph`):** Bei großen Graphen beschleunigt `CsrGraph` (nach Umstellung auf `DetMap`) gewichtetes Forward-Push-PPR (`r(u) / max(out_weight_sum(u), ε_w) > ε` inkl. Dangling-Node-Behandlung), Leiden-Communities, Konnektivität und Kantenverstärkung. Entitäten führen zwingend eine Provenienz-Referenzmenge (`provenance_docs: BTreeSet<DocId>`), damit Einzellöschungen weder fremde Kanten abreißen noch Personenreste zurücklassen (`INV-GRAPH-LOCAL-1`, `INV-GRAPH-DEL-1`).

## Abnahme
Differenztest Pre-Scope vs. erschöpfende Suche bei 1 % Selektivität (0 Verhungern, 100 % Recall im SQ8-Crossover); OOD-Abstention-Gate (`ECE ≤ 0,05`, `AUROC ≥ 0,80`, Falschablehnung ≤ 5 %); Zeitordnungs-Test über Suspend & Reboot; `StepFloor`-Property-Test; `RelationIndex`- und `GraphErasure`-Conformance (`c1`–`c7`).
