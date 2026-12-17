# restore/ — EPAG-Wiederherstellung historischer Contextra-Algorithmen

Basis: `main` @ `6e6cd1f76` (Dokument nennt `a0a5e3b4a`: ja, Vorfahr von HEAD).
Umsetzung des Dokuments „Architekturlösung zur sauberen Wiederherstellung…“, Schritt **Extract** (+ statische Purify-Inventur).

## Was hier ist — und was nicht

**Ist:** alle Anker-Commits des Dokuments sind im Klon vorhanden (21/21 verifiziert). Die Dateien liegen **unverändert** und **nur in Quarantäne** (`quarantine/<Gruppe>/<Commit>/<Originalpfad>`), mit Manifest, Hashes, pfadbegrenzten Patches und Purify-Inventur. `crates/`, `Cargo.toml`, `capabilities.toml` und `STORE_FORMAT = 8` sind **unverändert**.

**Ist nicht:** Es wurde nichts in `crates/` verdrahtet, nichts kompiliert, kein Test und kein Gate (`clippy -F`, `tests/arch`, `c1`–`c7`) ausgeführt. Die Umgebung hatte keine Rust-Toolchain (`rust-toolchain.toml` pinnt 1.89.0). Purify/Adapt/Gate stehen noch aus.

## Warum kein echtes `git cherry-pick`

Trockenlauf `git cherry-pick -x --no-commit` auf 6e6cd1f76, jeweils danach zurückgesetzt: **alle 20 getesteten Anker konfligieren** (Anzahl Konfliktdateien in Klammern).
`a11f9e579` (3), `5b213a3b8` (11), `ea157f1cb` (47), `b44620591` (3), `be04a41a5` (5), `e86159566` (33), `5eb77c97d` (9), `4e4d6e915` (3), `278ca40ca` (5), `a8f95726a` (5), `1652ee33e` (2), `a6021318e` (4), `6ad439d27` (2), `4efb4ced3` (1), `ce6505785` (157), `fed037d62` (35), `33c14ae49` (41), `6d35858ff` (14), `30eec4fb5` (22), `7bc666616` (27).
Ursache: Die Diffs zielen auf Pfade/Crates, die es am HEAD nicht mehr gibt (`memfuse-*`, `contextra-router`, `contextra-adapt`, `contextra-agent`, `contextra-cognition`, `contextra-lab`). `ba8a1832b` ist ein Archiv-Commit (Verschiebung nach `archiv/v0`) und daher als Quelle, nicht als Cherry-Pick-Kandidat zu behandeln. Deshalb: Extraktion der Dateizustände (`git show <commit>:<pfad>`) statt Patch-Anwendung — genau wie das EPAG-Protokoll es vorsieht. Die pfadbegrenzten Diffs liegen in `patches/` als Referenz für manuelle 3-Wege-Merges (v. a. Gruppe 03/04, wo HEAD-Dateien existieren).

## Inhalt

| Gruppe | Inhalt | Ziel (laut Dokument) |
|---|---|---|
| 01 | Hyperkanten (`graph_write.rs`, `inner.rs`) | contextra-graph / `graph-hyperedges` |
| 02 | DeletionProof v3/v4, TLV-Kanon, Revocation-Log, Audit-Chain, Tests | contextra-crypto / `deletion-proof` |
| 03 | WAL-HMAC (`chain.rs`, `wal_crypto.rs`, `wp32_spec_tests.rs`, `kdf.rs`) | contextra-crypto + store / `wal-hmac` |
| 04 | SSTable-v5-Scope-DEK, `mlock`/`vault.rs` | contextra-store / `crypto-shred`, contextra-sys |
| 05 | Maintenance-Scheduler, Decay/Konsolidierung | contextra-engine / `decay`, `consolidation` |
| 06 | `synaptic.rs`, `immune.rs` | contextra-graph / `edge-reinforcement` |
| 07 | PID, LinUCB, FC-TS, Lyapunov, Homöostat, Replay-Harness | neues contextra-adapt (Ring 3) |
| 08 | `ClmScratchpad`, `graph.rs`, `session_dag.rs` | contextra-engine / `scratchpad` |
| 09 | Kategorie C: Platt, Conformal, DiBuD, `isotonic`, Transitivity Veto, Cognition | contextra-rank / engine |
| 10 | Kategorie C: Perkolation, DiskANN, RaBitQ | contextra-graph / contextra-vector (1.2) |

Kategorie-C-Befund (Archäologie, Schritte 1–3 des Dokuments): Platt, Conformal und DiBuD liegen unter `archiv/v0/rank_archived/`; Transitivity Veto, PID, Lyapunov, RIE-Greedy, Homöostat unter `archiv/v0/crates/`; Perkolation, DiskANN, RaBitQ in zuvor gelöschten `contextra-graph`/`contextra-vector`-Ständen. **Nicht gefunden** (kein Dateiname in der gesamten Historie): PathRAG, Leiden, OpenIE/APPRH, Catoni/CUSUM, Replicator-Gewichte, Abstention, GMM-Typ-Denoising → Clean-Room-Neuschrieb. Das ist ein Dateinamen-Treffer, keine Inhaltssuche; Code mit anderem Dateinamen kann übersehen sein.

## Weiterarbeit (Reihenfolge laut Dokument)

1. **Gate A zuerst** (`B-706`, `B-501`, `B-704`, `B-44`, `B-42`, `B-43`) — hier nicht geprüft.
2. Je Gruppe ein Commit: Purify (siehe `PURIFY_REPORT.md`) → Adapt an die vier Nähte → `capabilities.toml` + `RING_TABLE` im selben Commit → `generate_workspace_map.py` → Feature-Flag (Default aus). Beginn bei 02 (Krypto, Ring 0, eigenständig) und 06/01 (Graph).
3. Kein Modul verlässt die Quarantäne ohne `ErasureLayer`/`LayerScanner` und `c1`–`c7`.

## Hinweise

- `PURIFY_REPORT.md`: Textscan. `unwrap/expect` zählt auch `#[cfg(test)]`-Module innerhalb von Produktionsdateien mit.
- Neues Verzeichnis `restore/` liegt außerhalb der Cargo-Mitglieder; ob `docs_consistency.py`, Git-Hygiene-Gate oder `cargo deny` daran Anstoß nehmen, ist ungeprüft.
- Reproduzierbar: `python3 restore/tools/epag_extract.py && python3 restore/tools/epag_report.py` (benötigt den vollen Klon inkl. aller Remote-Branches).
