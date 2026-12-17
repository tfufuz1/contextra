# PURIFY-REPORT (statische Heuristik, Schritt 2 von EPAG)

Reiner Textscan der Quarantäne-Dateien (ohne Tests/Benches). **Kein Compiler-Lauf, kein Clippy.** Treffer sind Arbeitsumfang für „Purify“, keine Fehlerdiagnose.

## Summen je Gruppe

| Gruppe | Titel | Prod-.rs | Zeilen | unwrap/expect | panic!/todo!/unreachable! | HashMap/HashSet (D-185) | Wanduhr (SystemTime/Instant::now) | tokio in Ring 0 | StorageEngine (Alt-API) | unsafe | serde_json::Value | bio-Alt-Namen |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 01-hyperedges | Hyperkanten / n-äre Relationen | 2 | 1806 | 0 | 0 | 30 | 0 | 0 | 6 | 0 | 0 | 0 |
| 02-deletion-proof | Ed25519 DeletionProof v3/v4, TLV-Kanon, Revocation-Log | 31 | 9195 | 62 | 1 | 23 | 2 | 0 | 0 | 1 | 0 | 0 |
| 03-wal-hmac | WAL-HMAC-Kette & Vollständigkeitsprüfung | 8 | 4280 | 111 | 8 | 4 | 0 | 6 | 0 | 3 | 0 | 0 |
| 04-crypto-shred-mlock | Scope-DEK CryptoShred (SSTable v5) & mlock-Vault | 14 | 7754 | 8 | 8 | 3 | 0 | 27 | 0 | 5 | 5 | 1 |
| 05-maintenance-decay | Maintenance, Decay & Konsolidierungs-Schleife | 9 | 4558 | 51 | 1 | 31 | 6 | 57 | 27 | 0 | 12 | 31 |
| 06-edge-reinforcement | Kantenverstärkung & Widerspruchsregister | 3 | 591 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 126 |
| 07-adapt-pid-bandit | PID, LinUCB, FC-TS, IPS Off-Policy, Replay | 19 | 8533 | 46 | 11 | 7 | 10 | 0 | 0 | 0 | 0 | 3 |
| 08-scratchpad | ClmScratchpad, StateGraph, session_dag | 3 | 2012 | 39 | 0 | 12 | 0 | 6 | 3 | 0 | 0 | 0 |
| 09-katc-rank-cognition | Kalibrierung/DiBuD/Transitivity (Archiv) | 59 | 16883 | 104 | 4 | 96 | 0 | 114 | 72 | 4 | 22 | 12 |
| 10-katc-graph-vector | Perkolation/DiskANN/RaBitQ (Archiv) | 27 | 12838 | 281 | 4 | 28 | 0 | 153 | 0 | 0 | 0 | 0 |

## Port-Kandidaten vs. Clean-Room (Entscheidungsregel des Dokuments)

Heuristik: Datei **< 500 Zeilen**, kein `StorageEngine`, kein `tokio` → *Port-Kandidat*; sonst → *Clean-Room prüfen*. Ob eigene Property-/Referenztests existieren, ist je Modul manuell zu prüfen.

| Gruppe | Datei | Zeilen | Einstufung | Auffälligkeiten |
|---|---|---|---|---|
| 01-hyperedges | `graph_write.rs` (`ba8a1832b`) | 992 | Clean-Room prüfen | HashMap/HashSet (D-185):8, StorageEngine (Alt-API):6 |
| 01-hyperedges | `inner.rs` (`ba8a1832b`) | 814 | Clean-Room prüfen | HashMap/HashSet (D-185):22 |
| 02-deletion-proof | `anti_tamper.rs` (`ea157f1cb`) | 136 | Port-Kandidat | unsafe:1 |
| 02-deletion-proof | `audit_chain.rs` (`ea157f1cb`) | 436 | Port-Kandidat | – |
| 02-deletion-proof | `canonical.rs` (`ea157f1cb`) | 202 | Port-Kandidat | – |
| 02-deletion-proof | `deletion_proof.rs` (`ea157f1cb`) | 69 | Port-Kandidat | – |
| 02-deletion-proof | `audit_export.rs` (`ea157f1cb`) | 29 | Port-Kandidat | – |
| 02-deletion-proof | `builder.rs` (`ea157f1cb`) | 267 | Port-Kandidat | unwrap/expect:3 |
| 02-deletion-proof | `canon.rs` (`ea157f1cb`) | 229 | Port-Kandidat | unwrap/expect:4 |
| 02-deletion-proof | `claim_text.rs` (`ea157f1cb`) | 224 | Port-Kandidat | – |
| 02-deletion-proof | `evidence.rs` (`ea157f1cb`) | 558 | Clean-Room prüfen | – |
| 02-deletion-proof | `exclusions.rs` (`ea157f1cb`) | 84 | Port-Kandidat | – |
| 02-deletion-proof | `issuer.rs` (`ea157f1cb`) | 430 | Port-Kandidat | HashMap/HashSet (D-185):4, Wanduhr (SystemTime/Instant::now):1 |
| 02-deletion-proof | `keys.rs` (`ea157f1cb`) | 307 | Port-Kandidat | HashMap/HashSet (D-185):2 |
| 02-deletion-proof | `layer_ids.rs` (`ea157f1cb`) | 68 | Port-Kandidat | unwrap/expect:2 |
| 02-deletion-proof | `layer_proof.rs` (`ea157f1cb`) | 178 | Port-Kandidat | – |
| 02-deletion-proof | `policy.rs` (`ea157f1cb`) | 500 | Clean-Room prüfen | unwrap/expect:6, HashMap/HashSet (D-185):7 |
| 02-deletion-proof | `probe.rs` (`ea157f1cb`) | 50 | Port-Kandidat | – |
| 02-deletion-proof | `proof.rs` (`ea157f1cb`) | 123 | Port-Kandidat | – |
| 02-deletion-proof | `proof_store.rs` (`ea157f1cb`) | 428 | Port-Kandidat | unwrap/expect:9, HashMap/HashSet (D-185):1 |
| 02-deletion-proof | `proof_v2.rs` (`ea157f1cb`) | 165 | Port-Kandidat | – |
| 02-deletion-proof | `proof_v3.rs` (`ea157f1cb`) | 263 | Port-Kandidat | unwrap/expect:3, panic!/todo!/unreachable!:1 |
| 02-deletion-proof | `proof_v4.rs` (`ea157f1cb`) | 557 | Clean-Room prüfen | unwrap/expect:4 |
| 02-deletion-proof | `signer.rs` (`ea157f1cb`) | 521 | Clean-Room prüfen | HashMap/HashSet (D-185):3 |
| 02-deletion-proof | `timestamp_anchor.rs` (`ea157f1cb`) | 485 | Port-Kandidat | Wanduhr (SystemTime/Instant::now):1 |
| 02-deletion-proof | `transparency_log.rs` (`ea157f1cb`) | 389 | Port-Kandidat | – |
| 02-deletion-proof | `types.rs` (`ea157f1cb`) | 178 | Port-Kandidat | – |
| 02-deletion-proof | `unverified.rs` (`ea157f1cb`) | 110 | Port-Kandidat | – |
| 02-deletion-proof | `verify.rs` (`ea157f1cb`) | 292 | Port-Kandidat | – |
| 02-deletion-proof | `wal_receipt.rs` (`ea157f1cb`) | 39 | Port-Kandidat | – |
| 02-deletion-proof | `wiring.rs` (`ea157f1cb`) | 208 | Port-Kandidat | unwrap/expect:3 |
| 02-deletion-proof | `deletion_proof_typestate.rs` (`ea157f1cb`) | 559 | Clean-Room prüfen | unwrap/expect:27 |
| 02-deletion-proof | `revocation_log.rs` (`ea157f1cb`) | 1111 | Clean-Room prüfen | unwrap/expect:1, HashMap/HashSet (D-185):6 |
| 03-wal-hmac | `aead.rs` (`b44620591`) | 269 | Port-Kandidat | panic!/todo!/unreachable!:3 |
| 03-wal-hmac | `chain.rs` (`b44620591`) | 43 | Port-Kandidat | panic!/todo!/unreachable!:2 |
| 03-wal-hmac | `header.rs` (`b44620591`) | 287 | Port-Kandidat | – |
| 03-wal-hmac | `crypto.rs` (`be04a41a5`) | 1161 | Clean-Room prüfen | unwrap/expect:76, HashMap/HashSet (D-185):4, tokio in Ring 0:2, unsafe:3 |
| 03-wal-hmac | `wal_crypto.rs` (`be04a41a5`) | 1050 | Clean-Room prüfen | unwrap/expect:35, panic!/todo!/unreachable!:3, tokio in Ring 0:4 |
| 03-wal-hmac | `encode.rs` (`be04a41a5`) | 544 | Clean-Room prüfen | – |
| 03-wal-hmac | `replay.rs` (`be04a41a5`) | 837 | Clean-Room prüfen | – |
| 03-wal-hmac | `kdf.rs` (`e86159566`) | 89 | Port-Kandidat | – |
| 04-crypto-shred-mlock | `mlock.rs` (`4e4d6e915`) | 215 | Port-Kandidat | unsafe:5 |
| 04-crypto-shred-mlock | `vault.rs` (`4e4d6e915`) | 233 | Port-Kandidat | bio-Alt-Namen:1 |
| 04-crypto-shred-mlock | `engine.rs` (`5eb77c97d`) | 1120 | Clean-Room prüfen | tokio in Ring 0:20 |
| 04-crypto-shred-mlock | `openable.rs` (`5eb77c97d`) | 90 | Port-Kandidat | – |
| 04-crypto-shred-mlock | `builder.rs` (`5eb77c97d`) | 641 | Clean-Room prüfen | unwrap/expect:2, tokio in Ring 0:2 |
| 04-crypto-shred-mlock | `reader.rs` (`5eb77c97d`) | 1155 | Clean-Room prüfen | unwrap/expect:1, tokio in Ring 0:5 |
| 04-crypto-shred-mlock | `reader_ext.rs` (`5eb77c97d`) | 339 | Port-Kandidat | – |
| 04-crypto-shred-mlock | `witness_inventory.rs` (`5eb77c97d`) | 126 | Port-Kandidat | HashMap/HashSet (D-185):3 |
| 04-crypto-shred-mlock | `witness_reader.rs` (`5eb77c97d`) | 767 | Clean-Room prüfen | unwrap/expect:1 |
| 04-crypto-shred-mlock | `witness_scan.rs` (`5eb77c97d`) | 245 | Port-Kandidat | – |
| 04-crypto-shred-mlock | `witness_types.rs` (`5eb77c97d`) | 196 | Port-Kandidat | – |
| 04-crypto-shred-mlock | `replay.rs` (`5eb77c97d`) | 849 | Clean-Room prüfen | – |
| 04-crypto-shred-mlock | `error.rs` (`5eb77c97d`) | 1181 | Clean-Room prüfen | unwrap/expect:1, panic!/todo!/unreachable!:8, serde_json::Value:2 |
| 04-crypto-shred-mlock | `error_dto.rs` (`5eb77c97d`) | 597 | Clean-Room prüfen | unwrap/expect:3, serde_json::Value:3 |
| 05-maintenance-decay | `maintenance.rs` (`6d35858ff`) | 743 | Clean-Room prüfen | HashMap/HashSet (D-185):7, Wanduhr (SystemTime/Instant::now):2, StorageEngine (Alt-API):3, serde_json::Value:2, bio-Alt-Namen:1 |
| 05-maintenance-decay | `consolidation_executor.rs` (`6d35858ff`) | 196 | Clean-Room prüfen | HashMap/HashSet (D-185):7, StorageEngine (Alt-API):3, bio-Alt-Namen:1 |
| 05-maintenance-decay | `decay_controller.rs` (`6d35858ff`) | 204 | Port-Kandidat | – |
| 05-maintenance-decay | `maintenance_config.rs` (`6d35858ff`) | 84 | Port-Kandidat | bio-Alt-Namen:9 |
| 05-maintenance-decay | `maintenance_scheduler.rs` (`6d35858ff`) | 438 | Clean-Room prüfen | unwrap/expect:7, Wanduhr (SystemTime/Instant::now):2, tokio in Ring 0:10, StorageEngine (Alt-API):5, serde_json::Value:2, bio-Alt-Namen:13 |
| 05-maintenance-decay | `memory_consolidation.rs` (`6d35858ff`) | 873 | Clean-Room prüfen | unwrap/expect:4, panic!/todo!/unreachable!:1, HashMap/HashSet (D-185):12, tokio in Ring 0:4 |
| 05-maintenance-decay | `reaper.rs` (`6d35858ff`) | 632 | Clean-Room prüfen | unwrap/expect:31, Wanduhr (SystemTime/Instant::now):1, tokio in Ring 0:29, StorageEngine (Alt-API):4, bio-Alt-Namen:6 |
| 05-maintenance-decay | `maintenance_scheduler.rs` (`ce6505785`) | 561 | Clean-Room prüfen | unwrap/expect:9, tokio in Ring 0:11, StorageEngine (Alt-API):10, serde_json::Value:3 |
| 05-maintenance-decay | `maintenance.rs` (`fed037d62`) | 827 | Clean-Room prüfen | HashMap/HashSet (D-185):5, Wanduhr (SystemTime/Instant::now):1, tokio in Ring 0:3, StorageEngine (Alt-API):2, serde_json::Value:5, bio-Alt-Namen:1 |
| 06-edge-reinforcement | `synaptic.rs` (`278ca40ca`) | 140 | Port-Kandidat | bio-Alt-Namen:57 |
| 06-edge-reinforcement | `synaptic.rs` (`7bc666616`) | 129 | Port-Kandidat | bio-Alt-Namen:57 |
| 06-edge-reinforcement | `immune.rs` (`a8f95726a`) | 322 | Port-Kandidat | HashMap/HashSet (D-185):3, bio-Alt-Namen:12 |
| 07-adapt-pid-bandit | `arm_registry.rs` (`1652ee33e`) | 152 | Port-Kandidat | unwrap/expect:1, panic!/todo!/unreachable!:1 |
| 07-adapt-pid-bandit | `dispatch_core.rs` (`1652ee33e`) | 639 | Clean-Room prüfen | HashMap/HashSet (D-185):1, Wanduhr (SystemTime/Instant::now):2 |
| 07-adapt-pid-bandit | `replay.rs` (`6ad439d27`) | 733 | Clean-Room prüfen | – |
| 07-adapt-pid-bandit | `bandit.rs` (`a6021318e`) | 1460 | Clean-Room prüfen | unwrap/expect:16, panic!/todo!/unreachable!:2, Wanduhr (SystemTime/Instant::now):1 |
| 07-adapt-pid-bandit | `dispatch_core.rs` (`a6021318e`) | 553 | Clean-Room prüfen | HashMap/HashSet (D-185):1, Wanduhr (SystemTime/Instant::now):2 |
| 07-adapt-pid-bandit | `outcomes.rs` (`a6021318e`) | 207 | Port-Kandidat | HashMap/HashSet (D-185):1, Wanduhr (SystemTime/Instant::now):1 |
| 07-adapt-pid-bandit | `bandit.rs` (`ba8a1832b`) | 1179 | Clean-Room prüfen | unwrap/expect:15, panic!/todo!/unreachable!:4, Wanduhr (SystemTime/Instant::now):1 |
| 07-adapt-pid-bandit | `decay_controller.rs` (`ba8a1832b`) | 209 | Port-Kandidat | – |
| 07-adapt-pid-bandit | `drift.rs` (`ba8a1832b`) | 314 | Port-Kandidat | – |
| 07-adapt-pid-bandit | `flow_thompson.rs` (`ba8a1832b`) | 882 | Clean-Room prüfen | unwrap/expect:1, HashMap/HashSet (D-185):4 |
| 07-adapt-pid-bandit | `homeostat.rs` (`ba8a1832b`) | 208 | Port-Kandidat | Wanduhr (SystemTime/Instant::now):1 |
| 07-adapt-pid-bandit | `lib.rs` (`ba8a1832b`) | 35 | Port-Kandidat | bio-Alt-Namen:2 |
| 07-adapt-pid-bandit | `lyapunov.rs` (`ba8a1832b`) | 557 | Clean-Room prüfen | unwrap/expect:3, panic!/todo!/unreachable!:4 |
| 07-adapt-pid-bandit | `off_policy.rs` (`ba8a1832b`) | 3 | Port-Kandidat | – |
| 07-adapt-pid-bandit | `offpolicy.rs` (`ba8a1832b`) | 302 | Port-Kandidat | – |
| 07-adapt-pid-bandit | `pid.rs` (`ba8a1832b`) | 459 | Port-Kandidat | unwrap/expect:3, Wanduhr (SystemTime/Instant::now):1, bio-Alt-Namen:1 |
| 07-adapt-pid-bandit | `pid_latency_controller.rs` (`ba8a1832b`) | 285 | Port-Kandidat | Wanduhr (SystemTime/Instant::now):1 |
| 07-adapt-pid-bandit | `rie_greedy.rs` (`ba8a1832b`) | 239 | Port-Kandidat | – |
| 07-adapt-pid-bandit | `shadow_mode.rs` (`ba8a1832b`) | 117 | Port-Kandidat | unwrap/expect:7 |
| 08-scratchpad | `graph.rs` (`33c14ae49`) | 317 | Port-Kandidat | HashMap/HashSet (D-185):2 |
| 08-scratchpad | `clm_scratchpad.rs` (`4efb4ced3`) | 716 | Clean-Room prüfen | – |
| 08-scratchpad | `session_dag.rs` (`ba8a1832b`) | 979 | Clean-Room prüfen | unwrap/expect:39, HashMap/HashSet (D-185):10, tokio in Ring 0:6, StorageEngine (Alt-API):3 |
| 09-katc-rank-cognition | `isotonic.rs` (`5b382206c`) | 411 | Port-Kandidat | – |
| 09-katc-rank-cognition | `mod.rs` (`5b382206c`) | 65 | Port-Kandidat | – |
| 09-katc-rank-cognition | `error.rs` (`5b382206c`) | 34 | Port-Kandidat | – |
| 09-katc-rank-cognition | `mod.rs` (`5b382206c`) | 33 | Port-Kandidat | – |
| 09-katc-rank-cognition | `normalized.rs` (`5b382206c`) | 204 | Port-Kandidat | – |
| 09-katc-rank-cognition | `provenance.rs` (`5b382206c`) | 420 | Port-Kandidat | – |
| 09-katc-rank-cognition | `resonance.rs` (`5b382206c`) | 90 | Port-Kandidat | – |
| 09-katc-rank-cognition | `rrf.rs` (`5b382206c`) | 945 | Clean-Room prüfen | serde_json::Value:4 |
| 09-katc-rank-cognition | `signal.rs` (`5b382206c`) | 195 | Port-Kandidat | serde_json::Value:1, bio-Alt-Namen:2 |
| 09-katc-rank-cognition | `topk.rs` (`5b382206c`) | 99 | Port-Kandidat | – |
| 09-katc-rank-cognition | `types.rs` (`5b382206c`) | 540 | Clean-Room prüfen | serde_json::Value:1 |
| 09-katc-rank-cognition | `lib.rs` (`5b382206c`) | 37 | Port-Kandidat | – |
| 09-katc-rank-cognition | `aggregation_phase.rs` (`6c791ba51`) | 690 | Clean-Room prüfen | HashMap/HashSet (D-185):19 |
| 09-katc-rank-cognition | `consolidation_executor.rs` (`6c791ba51`) | 1149 | Clean-Room prüfen | unwrap/expect:19, HashMap/HashSet (D-185):7, tokio in Ring 0:30, StorageEngine (Alt-API):11, bio-Alt-Namen:1 |
| 09-katc-rank-cognition | `consolidation_locks.rs` (`6c791ba51`) | 104 | Clean-Room prüfen | tokio in Ring 0:1, StorageEngine (Alt-API):3 |
| 09-katc-rank-cognition | `context.rs` (`6c791ba51`) | 566 | Clean-Room prüfen | unwrap/expect:8 |
| 09-katc-rank-cognition | `cleanup.rs` (`6c791ba51`) | 39 | Clean-Room prüfen | StorageEngine (Alt-API):2 |
| 09-katc-rank-cognition | `compactor.rs` (`6c791ba51`) | 304 | Clean-Room prüfen | tokio in Ring 0:1, StorageEngine (Alt-API):3, serde_json::Value:3 |
| 09-katc-rank-cognition | `mod.rs` (`6c791ba51`) | 26 | Port-Kandidat | – |
| 09-katc-rank-cognition | `session.rs` (`6c791ba51`) | 305 | Clean-Room prüfen | StorageEngine (Alt-API):3, serde_json::Value:2 |
| 09-katc-rank-cognition | `tests.rs` (`6c791ba51`) | 595 | Clean-Room prüfen | unwrap/expect:11, panic!/todo!/unreachable!:1, tokio in Ring 0:6, StorageEngine (Alt-API):2 |
| 09-katc-rank-cognition | `types.rs` (`6c791ba51`) | 41 | Port-Kandidat | – |
| 09-katc-rank-cognition | `graph_sink.rs` (`6c791ba51`) | 90 | Port-Kandidat | – |
| 09-katc-rank-cognition | `leanrag_input.rs` (`6c791ba51`) | 112 | Clean-Room prüfen | HashMap/HashSet (D-185):6, StorageEngine (Alt-API):2, unsafe:1 |
| 09-katc-rank-cognition | `lib.rs` (`6c791ba51`) | 55 | Port-Kandidat | unsafe:1, bio-Alt-Namen:1 |
| 09-katc-rank-cognition | `maintenance_config.rs` (`6c791ba51`) | 92 | Port-Kandidat | bio-Alt-Namen:3 |
| 09-katc-rank-cognition | `maintenance_scheduler.rs` (`6c791ba51`) | 561 | Clean-Room prüfen | unwrap/expect:9, tokio in Ring 0:11, StorageEngine (Alt-API):10, serde_json::Value:3 |
| 09-katc-rank-cognition | `memory_consolidation.rs` (`6c791ba51`) | 1124 | Clean-Room prüfen | unwrap/expect:5, panic!/todo!/unreachable!:1, HashMap/HashSet (D-185):13, tokio in Ring 0:5 |
| 09-katc-rank-cognition | `semantic_aggregation_facade.rs` (`6c791ba51`) | 108 | Clean-Room prüfen | StorageEngine (Alt-API):2 |
| 09-katc-rank-cognition | `synthesis_phase.rs` (`6c791ba51`) | 206 | Clean-Room prüfen | tokio in Ring 0:4 |
| 09-katc-rank-cognition | `transitivity_veto.rs` (`6c791ba51`) | 139 | Port-Kandidat | HashMap/HashSet (D-185):3 |
| 09-katc-rank-cognition | `aggregation_phase.rs` (`ba8a1832b`) | 690 | Clean-Room prüfen | HashMap/HashSet (D-185):19 |
| 09-katc-rank-cognition | `consolidation_executor.rs` (`ba8a1832b`) | 1097 | Clean-Room prüfen | unwrap/expect:19, HashMap/HashSet (D-185):7, tokio in Ring 0:28, StorageEngine (Alt-API):10, bio-Alt-Namen:1 |
| 09-katc-rank-cognition | `consolidation_locks.rs` (`ba8a1832b`) | 104 | Clean-Room prüfen | tokio in Ring 0:1, StorageEngine (Alt-API):3 |
| 09-katc-rank-cognition | `context.rs` (`ba8a1832b`) | 553 | Clean-Room prüfen | unwrap/expect:8 |
| 09-katc-rank-cognition | `cleanup.rs` (`ba8a1832b`) | 39 | Clean-Room prüfen | StorageEngine (Alt-API):2 |
| 09-katc-rank-cognition | `compactor.rs` (`ba8a1832b`) | 304 | Clean-Room prüfen | tokio in Ring 0:1, StorageEngine (Alt-API):3, serde_json::Value:3 |
| 09-katc-rank-cognition | `mod.rs` (`ba8a1832b`) | 26 | Port-Kandidat | – |
| 09-katc-rank-cognition | `session.rs` (`ba8a1832b`) | 305 | Clean-Room prüfen | StorageEngine (Alt-API):3, serde_json::Value:2 |
| 09-katc-rank-cognition | `tests.rs` (`ba8a1832b`) | 595 | Clean-Room prüfen | unwrap/expect:11, panic!/todo!/unreachable!:1, tokio in Ring 0:6, StorageEngine (Alt-API):2 |
| 09-katc-rank-cognition | `types.rs` (`ba8a1832b`) | 41 | Port-Kandidat | – |
| 09-katc-rank-cognition | `graph_sink.rs` (`ba8a1832b`) | 90 | Port-Kandidat | – |
| 09-katc-rank-cognition | `leanrag_input.rs` (`ba8a1832b`) | 112 | Clean-Room prüfen | HashMap/HashSet (D-185):6, StorageEngine (Alt-API):2, unsafe:1 |
| 09-katc-rank-cognition | `lib.rs` (`ba8a1832b`) | 55 | Port-Kandidat | unsafe:1, bio-Alt-Namen:1 |
| 09-katc-rank-cognition | `maintenance_config.rs` (`ba8a1832b`) | 92 | Port-Kandidat | bio-Alt-Namen:3 |
| 09-katc-rank-cognition | `maintenance_scheduler.rs` (`ba8a1832b`) | 525 | Clean-Room prüfen | unwrap/expect:9, tokio in Ring 0:11, StorageEngine (Alt-API):7, serde_json::Value:3 |
| 09-katc-rank-cognition | `memory_consolidation.rs` (`ba8a1832b`) | 1124 | Clean-Room prüfen | unwrap/expect:5, panic!/todo!/unreachable!:1, HashMap/HashSet (D-185):13, tokio in Ring 0:5 |
| 09-katc-rank-cognition | `semantic_aggregation_facade.rs` (`ba8a1832b`) | 108 | Clean-Room prüfen | StorageEngine (Alt-API):2 |
| 09-katc-rank-cognition | `synthesis_phase.rs` (`ba8a1832b`) | 206 | Clean-Room prüfen | tokio in Ring 0:4 |
| 09-katc-rank-cognition | `transitivity_veto.rs` (`ba8a1832b`) | 139 | Port-Kandidat | HashMap/HashSet (D-185):3 |
| 09-katc-rank-cognition | `conformal.rs` (`ba8a1832b`) | 217 | Port-Kandidat | – |
| 09-katc-rank-cognition | `isotonic.rs` (`ba8a1832b`) | 315 | Port-Kandidat | – |
| 09-katc-rank-cognition | `mod.rs` (`ba8a1832b`) | 9 | Port-Kandidat | – |
| 09-katc-rank-cognition | `platt.rs` (`ba8a1832b`) | 151 | Port-Kandidat | – |
| 09-katc-rank-cognition | `driver.rs` (`ba8a1832b`) | 62 | Port-Kandidat | – |
| 09-katc-rank-cognition | `mod.rs` (`ba8a1832b`) | 9 | Port-Kandidat | – |
| 09-katc-rank-cognition | `state.rs` (`ba8a1832b`) | 296 | Port-Kandidat | – |
| 09-katc-rank-cognition | `types.rs` (`ba8a1832b`) | 118 | Port-Kandidat | – |
| 09-katc-rank-cognition | `drift.rs` (`ba8a1832b`) | 122 | Port-Kandidat | – |
| 10-katc-graph-vector | `percolation.rs` (`0c0cbcece`) | 314 | Clean-Room prüfen | unwrap/expect:9, tokio in Ring 0:3 |
| 10-katc-graph-vector | `build.rs` (`b792f7f32`) | 864 | Clean-Room prüfen | tokio in Ring 0:1 |
| 10-katc-graph-vector | `config.rs` (`b792f7f32`) | 79 | Port-Kandidat | – |
| 10-katc-graph-vector | `filtered.rs` (`b792f7f32`) | 76 | Port-Kandidat | – |
| 10-katc-graph-vector | `format.rs` (`b792f7f32`) | 213 | Port-Kandidat | – |
| 10-katc-graph-vector | `integrity.rs` (`b792f7f32`) | 44 | Port-Kandidat | – |
| 10-katc-graph-vector | `mod.rs` (`b792f7f32`) | 23 | Port-Kandidat | – |
| 10-katc-graph-vector | `persistence.rs` (`b792f7f32`) | 704 | Clean-Room prüfen | tokio in Ring 0:1 |
| 10-katc-graph-vector | `predicate_augmented.rs` (`b792f7f32`) | 279 | Clean-Room prüfen | tokio in Ring 0:2 |
| 10-katc-graph-vector | `search.rs` (`b792f7f32`) | 408 | Port-Kandidat | – |
| 10-katc-graph-vector | `tests.rs` (`b792f7f32`) | 1124 | Clean-Room prüfen | unwrap/expect:79, tokio in Ring 0:47 |
| 10-katc-graph-vector | `types.rs` (`b792f7f32`) | 257 | Port-Kandidat | unwrap/expect:12, panic!/todo!/unreachable!:2 |
| 10-katc-graph-vector | `vector_index_impl.rs` (`b792f7f32`) | 199 | Port-Kandidat | – |
| 10-katc-graph-vector | `quantize_rabitq.rs` (`b792f7f32`) | 525 | Clean-Room prüfen | unwrap/expect:4 |
| 10-katc-graph-vector | `percolation.rs` (`ba8a1832b`) | 312 | Clean-Room prüfen | unwrap/expect:9, HashMap/HashSet (D-185):11, tokio in Ring 0:3 |
| 10-katc-graph-vector | `build.rs` (`ba8a1832b`) | 795 | Clean-Room prüfen | HashMap/HashSet (D-185):2, tokio in Ring 0:1 |
| 10-katc-graph-vector | `config.rs` (`ba8a1832b`) | 78 | Port-Kandidat | – |
| 10-katc-graph-vector | `filtered.rs` (`ba8a1832b`) | 73 | Port-Kandidat | – |
| 10-katc-graph-vector | `format.rs` (`ba8a1832b`) | 194 | Port-Kandidat | – |
| 10-katc-graph-vector | `mod.rs` (`ba8a1832b`) | 22 | Port-Kandidat | – |
| 10-katc-graph-vector | `persistence.rs` (`ba8a1832b`) | 689 | Clean-Room prüfen | tokio in Ring 0:1 |
| 10-katc-graph-vector | `predicate_augmented.rs` (`ba8a1832b`) | 273 | Clean-Room prüfen | HashMap/HashSet (D-185):4, tokio in Ring 0:2 |
| 10-katc-graph-vector | `search.rs` (`ba8a1832b`) | 397 | Port-Kandidat | HashMap/HashSet (D-185):4 |
| 10-katc-graph-vector | `tests.rs` (`ba8a1832b`) | 1086 | Clean-Room prüfen | unwrap/expect:79, HashMap/HashSet (D-185):2, tokio in Ring 0:46 |
| 10-katc-graph-vector | `types.rs` (`ba8a1832b`) | 280 | Port-Kandidat | unwrap/expect:10, panic!/todo!/unreachable!:2 |
| 10-katc-graph-vector | `vector_index_impl.rs` (`ba8a1832b`) | 191 | Port-Kandidat | – |
| 10-katc-graph-vector | `diskann.rs` (`ccfc27669`) | 3339 | Clean-Room prüfen | unwrap/expect:79, HashMap/HashSet (D-185):5, tokio in Ring 0:46 |
