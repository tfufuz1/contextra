---
title: "Arbeitsplan (abhängigkeitsgeordnet)"
kind: plan
status: normativ-Plan
source: MSA v2.0 §9
---

# Arbeitsplan

Jedes Paket ist unter [plan/wp/](wp/) als eigene Datei geführt und trägt `status` und `verified_at` (Richtlinie [DEC-043](../decisions/DEC-043.md)).

## 9. Arbeitsplan (global, abhängigkeitsgeordnet)

**Regel.** Je Zeile ein Branch. „Nach“ nennt harte Vorgänger. Pakete ohne gegenseitige Abhängigkeit laufen parallel. Jedes Paket erfüllt §10.2.

| WP | Inhalt | Crates | Nach | Blockiert |
| --- | --- | --- | --- | --- |
| **WP-ARC-01** | Baseline: `cargo build/test/clippy --workspace --all-targets --locked`, `cargo deny check`; CI-Job dafür anlegen (fehlt); CHK-02, CHK-01 | alle | – | alles |
| **WP-ARC-02** | Gate-Verdrahtung (DEC-037): Layering-/Unsafe-Prüfung als Test in einem Workspace-Mitglied; `tools/gate_l1_layering.py` anlegen, Exit-Code ≠ 0 bei Überschreitung von §3.1, Dev-Kanten ausgenommen; CI-Job | root, tools | WP-ARC-01 | WP-ARC-03 |
| **WP-ARC-03** | `capabilities.toml` auf §3.1 (DEC-035, WP-ARC-03) | root | WP-ARC-02 | – |
| **WP-ARC-04** | Doku-Wahrheit: `engine/src/lib.rs` Ring 3 (DEC-030), Generator-Docstring `tools/` (spec/architecture/crates.md), Store-README CRC (DEC-009), `contextra-index`-Alias und -Kommentare (§3.2.4), `governance/`-Verweise in `clippy.toml` (DEC-038) | engine, store, tools, root | – | – |
| **WP-ARC-05** | Temp-Namen vereinheitlichen (DEC-034) in `store/io_seam`, `durable-fs`, später `vector` (WP-VEC-02); Test `tmp_file_naming_determinism.rs` anpassen | store, durable-fs | WP-ARC-01 | WP-STO-02 |
| **WP-ARC-06** | Ausführung der Entscheidungen aus Entscheidungsregister §4: Baseline `dek.rs` streichen (DEC-036), Crate `contextra-sync` (DEC-002), `deletion_e2e` ersetzen (DEC-001), Facade-Gate (DEC-017, DEC-017) | tools, root, contextra, engine | WP-ARC-02 | – |
| **WP-ERA-00** | FND-ERA-45/46/47 + NCH-04: `begin_purge`, eine Quarantäneschwelle, Cursor-Reset | ports, store, engine | WP-ARC-01 | alle E |
| **WP-ERA-01** | NCH-01, NCH-02 (FND-ERA-33, **Auslieferungsstopp**), `TST-STORE-ROOT-1…5` | ports, store, crypto | WP-ARC-01 | WP-ERA-03 |
| **WP-ERA-02** | Observer-Replay, `TaskTracker`, `NotReady`, `on_gate`-Fehlerpfad (FND-ERA-49, FND-ERA-53, FND-ERA-58) | engine, types | WP-ERA-00 | WP-ERA-03 |
| **WP-ERA-03** | Pflicht-Layer + Builder-Verdrahtung (FND-ERA-48, NCH-06), `TST-ENG-WIRE-1` | engine, contextra, types | WP-ERA-00, WP-ERA-01, WP-ERA-02 | WP-ERA-05 |
| **WP-ERA-04** | Zeugen (FND-ERA-51), Manifest-Zeuge (Matrix Zeile 7), `TST-STORE-WIT-1/2` | store | WP-ERA-00, WP-STO-01 | – |
| **WP-ERA-05** | `GraphErasure` (`08`) · `CheckpointErasure` + Floor (`09`, FND-ERA-54, NCH-05); Layer-Konformanz C1–C8 für alle vier Layer | graph, checkpoint, engine | WP-ERA-03 | – |
| **WP-ERA-06** | Scheduler (FND-ERA-57), `ErasureId`-Quelle (FND-ERA-52, NCH-07), Encoder fallibel (FND-ERA-50), NCH-08 `resume` | engine, store, ports | WP-ERA-00 | – |
| **WP-ERA-07** | Baseline-Abbau (FND-ERA-55, FND-ERA-56, FND-ERA-59), Gates G-7…G-9 | tools, engine | WP-ERA-00, WP-ERA-06 | – |
| **WP-ERA-08** | Testkit: `MockLayer`-Fehlerinjektion, C8/IDEM, CP-19…30, Differential-Test; begleitet jedes E-Paket | testkit | – | – |
| **WP-ERA-09** | Krypto-Rückbau neu zuschneiden (DEC-039), `kv-shredding`-Entscheidung, danach Stufe 2 (opt-in, zuletzt) | crypto | WP-ERA-01 | – |
| **WP-STO-01** | Einheitlicher I/O-Port (§6.4) | store, ports | WP-ARC-01 | WP-STO-02, WP-ERA-04 |
| **WP-STO-02 → WP-STO-03 → WP-STO-04** | Manifest, Orphan, Katalog (§6.4) | store | WP-STO-01, WP-ARC-05 | WP-STO-05 |
| **WP-STO-05, WP-STO-06, WP-STO-07** | WAL-Fehlerpfade, Typisierung, Wartbarkeit | store | WP-STO-04 | – |
| **WP-STO-08** | Crash-Matrix, Modell, Fuzz; begleitet WP-STO-01–WP-STO-07 | store, testkit | – | – |
| **WP-STO-09 … WP-STO-16** | Messung, Commit-Pfad, Scanner, Loom-auf-Produktionscode, Öffnen/Backpressure, Codereview (Store Teil 2 §4–§5; WP-STO-11 Blockade aufgehoben, DEC-007) | store, testkit | WP-STO-01, WP-ARC-01 | – |
| **WP-VEC-01 → WP-VEC-02 → WP-VEC-06 → WP-VEC-03 → WP-VEC-04 → WP-VEC-05 → WP-VEC-07 → WP-VEC-08** | Vector (§7.5) | vector | WP-ARC-01 | WP-VEC-07 liefert Matrix Zeile 12 (G3 Datei) |

**Kritischer Pfad der Löschkette:** WP-ERA-00 → WP-ERA-01 → WP-ERA-02 → WP-ERA-03 → WP-ERA-05. Ein praktischer Lauf der Kette ist erst nach WP-ERA-00 möglich; eine Auslieferung erst nach WP-ERA-01.

---
