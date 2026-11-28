---
title: "Risiko-Register (Benchmark-Analyse)"
kind: status
status: informativ
source: BENCHMARK_EVIDENCE_ANALYSE_2026-11-28 §7
---

# Risiko-Register

Quelle: [Benchmark-Analyse](../analysis/benchmark-evidence-2026-11-28.md). Alt-IDs `R1…R13` sind in [MIGRATION](../MIGRATION.md) geführt.

## 7. Risiko-Register

| ID | Alt | Risiko | Schwere | Evidenz | Wahrscheinlichkeit | Priorität |
|---|---|---|---|---|---|
| FND-ENG-03 | R1 Gelöschte Daten bleiben physisch erhalten (Canary-Test rot) | Compliance, Datenschutz | [B] Test, deterministisch | hoch | **P0** |
| FND-BEN-01 | R2 Sync-Messungen auf Medium ohne wirksames `fsync`; Durability-Kosten unbekannt (Defekt nur falls `strace` den Syscall vermisst) | falsche Durability-Aussagen | [B] Widerspruch, [H] Medium | hoch | **P1** |
| FND-GRA-01 | R3 Graph-Schreibpfad O(N+E) je Mutation | Skalierung, Speicher | [B] Messung + Quelltext | sicher | **P0** |
| FND-ENG-01 | R4 Mandanten-Drop lässt Daten oder Handle zurück | Mandantentrennung | [B] Test | hoch | **P1** |
| FND-STO-22 | R5 Store-Schreibpfad 20–30× langsamer als Referenz | Durchsatz | [B] Messung | sicher | **P1** |
| FND-VER-01 | R6 Keine loom/miri/fuzz/Stress-Evidenz für store, mvcc, vector, simd, sys, graph | Nebenläufigkeits- und UB-Fehler unentdeckt | [B] PENDING | – | **P1** |
| FND-ENG-02 | R7 Compliance-Profil lässt sich nicht öffnen | Funktionsausfall | [B] Test | hoch | **P1** |
| FND-BEN-02 | R8 LSM-Concurrency-Bench misst Setup, Baselines unverbunden | falsche Entscheidungen | [B] Daten + Quelltext | sicher | **P1** |
| FND-VEC-11 | R9 Öffentlicher Distanzpfad langsamer als Skalar | Suchlatenz | [B] Messung, [H] Ursache | mittel | **P2** |
| FND-BEN-03 | R10 Messrauschen (Swap 12 GiB, CV > 30 % bei 45 %) | Fehlentscheidungen | [B] | sicher | **P2** |
| FND-BEN-04 | R11 Harness-Defekte (Flags, Features, Zeitbudget, Logs, Lock-Hash, dirty) | Evidenzverlust | [B] | sicher | **P2** |
| FND-BEN-05 | R12 Retrieval-Qualität nicht belegt (n = 5, Reranking ungemessen, statisches Fixture) | Produktaussagen | [B] | sicher | **P2** |
| FND-TXT-01 | R13 Deutscher Analyzer 6–48× langsamer als englischer | Ingestion | [B], Eingabegleichheit offen | mittel | **P3** |

---
