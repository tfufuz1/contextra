# D-195 — Gestufte Freigabe: 1.0 Kern & Compliance, 1.1 Physical AI & Kognition, 1.2 Adaptivität

**Status:** Angenommen, revidiert 2026-12-17 (`D-207`) und 2026-12-18 (`D-208`) · **Ergänzt:** `D-180`, `D-200` · **SPEC:** §2, §10

## Kontext
Ein einheitliches Dual-Purpose-System für DSGVO-RAG und Physical AI darf nicht vor der realen Vermessung und Härtung des Speicherkerns mit adaptiver Komplexität überladen werden. Gleichzeitig müssen die strukturellen Nähte für Physical AI, EU-Compliance (DSGVO, EU AI Act, EU-Maschinenverordnung 2023/1230, CRA 2024/2847) und verifizierte historische Algorithmen widerspruchsfrei aufeinander aufbauen.

## Entscheidung
1. **Release 1.0 — Verified Core, Edge-Ready Storage & Compliance Bridge (Gate A, `D-208` Phase 1 + 2):**
   - **Speicherkern:** Abnahme nach `D-207` Abschnitt 1.5 abgeschlossen (`B-539`); danach heutiger Kern gehärtet (`S2a`) oder neuer Kern mit Zielformat 9 (`S2b`, `D-207`-Wellen 0 bis 3) und alter Kern entfernt, reale `r1-measure`-Baseline (`B-43`). Am `HEAD 6a0c70380` bereits erledigt: `B-706`, `B-704`, `B-703`, `B-44a` sowie `B-201`, `B-205`, `B-251`, `B-358`, `B-540`, `B-541`, `B-544`, `B-545`, `B-56a/b`, `B-902`, `B-1067` (`D-208` §1.4).
   - **Durability, Concurrency & Flash:** `INV-ENOSPC-1` (`MAX_FILE_BYTES` ↔ `erase_reserve_bytes`), CoW-FS-Ablehnung, `O_DIRECT` + 128-B-`CachePadded` S3-FIFO + `RWF_DONTCACHE`, atomare `CreateCollection`+`BindFingerprint` (`B-55`), `ViewSlot`-Cutover-Isolation (`B-714`), `ComputePool` (`B-50b`), kaltes Neuladen nach Sync-Fehlern, Idempotenzschlüssel, korrigierte Notabschaltung (`prepare_shutdown`: Hintergrundstopp zuerst), Löschfrist, Streichung von `TxBuffer`/SSI und WASM-Merge (`D-201`, `D-207`, `D-208`).
   - **Edge-Effizienz:** SQ8-in-RAM + `f32`-Nachbewertung aus dem Log-Record in `FlatIndex`/`HNSW` (`56,5 MiB` real @ 100k×384d), segmentiertes ParlayANN-HNSW (`B-359`), ARM64-NEON-`u8`-Kerne (`B-250`), Cross-ISA-Determinismus (`B-58`), Clean-Open-Index-Cache (`B-43e`), optionale Features `ingest-office` und `domain-vocabs`, gesperrtes `_ctx.`-Präfix, `#[non_exhaustive]` an öffentlichen Antworttypen.
   - **Compliance-Fundament (`D-203`):** `KeyProvider` (inkl. TPM2 Signed PCR Policy + Offline-Recovery), getrenntes Schlüsselmedium `keys/subjects.kdb` (`CryptoShred`) + `Hold-DEK`, zweistufiges `verify-erased`, 32-B-Key-Commitment (CMT-4), Ed25519 `DeletionProof` v4 + `verify-proof`, Log-Kette, PII-freies Audit-Log, `RetentionClass`/`LegalHold`/`EraseStage::Restricted`, selektives `mlock` (`≤ 512 KiB`, `B-202`), Argon2id `p = 4` (`Edge+`, `B-302`), RFC-9180-HPKE-Export/Import, CycloneDX-1.6-SBOM (CRA-Gate), kommerzielle MIT-/Apache-2.0-Embedding-Lizenz-Policy (`D-208` §5.1).
   - **Retrieval-Härtung (`D-202`):** `RoaringBitmap`-Pre-Scope vor Signalausführung, exakter SQ8-Scan-Crossover (`≤ 5.000` Slots) + ACORN-1 + RRF.
2. **Release 1.1 — Physical-AI-Profil, C-ABI, Weltmodell, Kalibrierung & deterministische Kognition (Gate B, `D-208` Phase 3):**
   - **Kalibrierung, Fusion & DE-Eval (`D-202`, `D-208`):** `FusionMode::ConvexCombination`, Rohfeature-Kalibrierung (Platt/PAVA) & statische Split-Conformal-Abstention (`ECE ≤ 0,05`, `AUROC ≥ 0,80`, Falschablehnung ≤ 5 %), DE-Hybrid-Gate (`ΔnDCG@10 ≥ +0,03` auf GermanQuAD/MIRACL-de/GerDaLIR, `EXP-6`).
   - **Physical-AI-Verträge:** `search_within`/`recall_within` (L1 ≤ 20 ms / L2 ≤ 500 ms, `SearchLimiter` mit L1-/L2-Permits, `DeadlineGuard` Stride 64), `try_observe` via `rtrb` (`p99,9 ≤ 50 µs` R1/R2 bzw. `≤ 100 µs` R0, 0 Allocs, P0-Coalescing + `CTX_ERR_P0_OVERFLOW`, 8 MiB `BudgetLedger`), `PREEMPT_RT` `cyclictest` Max `≤ 150 µs` (R2) / `≤ 250 µs` (R0) (`EXP-7`), `(boot_epoch, CLOCK_BOOTTIME)` + `TimeIndex` (`remap` bei Cutover), `erase_source`, `RetentionPin`, Profil `Micro`, gehärtete C-ABI `contextra-ffi` (`D-190`, `D-204`).
   - **Weltmodell & Relationen:** Vertikale Verschmelzung von `_ctx.relations` (Entitäten, Hyperkanten, bitemporale Gültigkeit, `derived_from`-Kaskade, PathRAG) mit optionalem CSR-/Forward-Push-PPR-/Leiden-Backend (`contextra-graph`, Feature `graph`), regelbasierter Extraktor (aus in `Regulated`), `CONTRADICTS`-Register, Edge-Reinforcement.
   - **Deterministische Kognition & Checkpoints:** Clean-Room-Habituation, korrigierter `StepFloor` (`access_count >= 50`) & adaptiver Decay, Konsolidierung Stufe 1 + Transitivity Veto + Grounding-Prüfung (mit Art.-17-Ableitungskaskade), flüchtiges `ClmScratchpad` (`INV-CLM-1`) + Missionsschleife/DLQ, optionaler Reranker, `DiBuD`, `AdaptiveEf`, Sicherungen erst nach Löschlisten-Sperre bei Wiederherstellung (`E-9`).
3. **Release 1.2 — Schatten-Adaptivität & Großskalierung (Gate C):**
   - **`contextra-adapt` (Ring 3, Schattenmodus Pflicht `INV-ROB-8`):** Korrigierter Velocity-PI-Regler, Homöostat inkl. TBW-Cap, JSD-CUSUM + Catoni-CUSUM, Cholesky-Discounted-LinUCB, FC-TS, Online-ACI (Delay-Kohorten), IPS Off-Policy, Replicator-Gewichte (`D-204`).
   - **Großskalierung:** DiskANN (Vamana), RaBitQ, Konsolidierung Stufe 2 + GASP-Grounding (nur `Standard`/`Regulated`), KV-Cache/KIVI (neuer Port in `contextra-ports`), `contextra-py`, optionales externes Ring-4-Egress-Gateway (`contextra-egress-guard`, nie im Robotik-Dependency-Graphen).
4. **Referenzgeräte (verbindlich für Mess-Gates):**
   - **R0 (Micro):** Cortex-A53/A55, 1 GB RAM, 32 GB eMMC `ext4`.
   - **R1 (x86_64 IPC / B2B):** 4–8 Kerne, ≥ 16 GB RAM, NVMe `ext4`.
   - **R2 (Edge ARM64):** NVIDIA Jetson Orin NX 16 GB, NVMe `ext4`, JetPack 6/7.
   - **Feldfreigabe:** Vor dem ersten Einsatz außerhalb des Labors kommen 1.000 harte Stromtrennungen auf R0 und R2 hinzu (`D-207`).
5. **Plattform-Tiers:** Tier 1 (Pflicht-Gate 1.0/1.1) sind Linux `x86_64` und Linux `aarch64`. Tier 2 (Best-Effort bis Windows-Pilot / 1.2) sind Windows `x86_64` und macOS `aarch64`.
6. **Lizenz-Ergänzung (`D-172`):** Dual-Lizenz (AGPLv3 + kommerzielle OEM-Lizenz) + Startup-/Pilot-Evaluierungslizenz (Umsetzung weiter nur auf Anweisung des Besitzers, `B-30`).

## Abnahme
1.0: SPEC §10 Gate A, kein Backlog-Eintrag mit P0–P2. 1.1: SPEC §10 Gate B, kein Eintrag mit P3. 1.2: SPEC §10 Gate C sowie bestandene G3-/G4-Gates je adaptiver Funktion.
