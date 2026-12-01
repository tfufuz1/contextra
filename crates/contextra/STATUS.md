# STATUS.md — `contextra` (Live-Board)

> Stand: 2026-12-01 · Basis-HEAD: `7c4f50b80` · Normbasis: `docs/SPEC.md` (MSA v3.2 – Final, inkl. Erratum `E-34`), `docs/ENTSCHEIDUNGEN.md` (Rev. 6).
> Pflege: 1:1 synchron mit `PLAN.md` (`WP-01`…`WP-05`); Regeln in `AGENTS.md`.

## 1. Gesamtstand

| Feld | Wert |
|---|---|
| **Phase** | Planung auf MSA v3.2 (inkl. `E-34`) & `HEAD 7c4f50b80` konsolidiert; Umsetzung **0/5 WPs** abgeschlossen |
| **Basis-HEAD** | `7c4f50b80` |
| **Letzter verifizierter Build/Test** | `docs/SPEC.md` §0 am Basis-Stand (`cargo test -p contextra --test deletion_e2e`: 2/3, reproduzierter 60s-Timeout `K-51` in `test_tdel_1_canary_bytes_erased_after_erase_purged`; `test_tdel_3` `BLOCKED`-Scheintest) + statische Code-Prüfung am `HEAD 7c4f50b80`; kein neuer `./scripts/verify.sh`-Lauf nach Doku-Sync |
| **Aktive Blocker** | `B-01`: `WP-02` wartet auf `R0.2` in `contextra-types`/`ports`/`engine` (`LicenseGate`/Profile) · `B-02`: `WP-03` wartet auf `R0.3a` in `contextra-store` (`K-51` `KernelStoreScanner`, `Journal::open`) & `contextra-engine` (`LayerRegistry`, `test_tenant_drop_collection_invalidates_cache_and_clears_data`) · `B-03`: `WP-05` wartet auf `R2.4` (`contextra-engine`-Direktanbindung & `TenantId::DEFAULT = TenantId(1)`) |
| **Offene Cross-Crate-Hinweise** | `contextra-mcp/src/tools_crud.rs:35` importiert `contextra::collection_profile::DeploymentTier` (muss in `R0.2` gemeinsam mit `WP-02` abgebaut werden) · `contextra-mcp/src/server_tools.rs:238` nutzt `contextra::chunker::MarkdownChunker` (`WP-04` wahrt Kompatibilität) · `crates/contextra-db/tests/` (44 Dateien) muss bei `WP-05` sauber zwischen `contextra` (Fassade) und `contextra-engine` (Interna) aufgeteilt werden |

## 2. Work-Package-Board

| WP-ID | Globale Phase | Titel | Status | Owner/Lock | Berührte Dateien (Kurz) | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|---|
| `WP-01` | `R0.1` (`R-9`) | Test-Binary-Konsolidierung (`autotests = false`, ≤ 6 Binaries) | **TODO** | – | `Cargo.toml`, `tests/*` | – | 13 Integrations-Testdateien auf ≤ 6 Test-Binaries bündeln |
| `WP-02` | `R0.2` (`D-31`, `P-08`) | Rückbau `PerformanceProfile`, `CollectionProfile`, `DeploymentTier`, `LicenseGate` & `uuid` | **TODO** | – | `Cargo.toml`, `src/{lib,builder,boot}.rs`, `src/{collection,performance}_profile.rs` (del), `tests/{wiring_matrix,common/mod,*_profile*,deployment_tier*}.rs` | `WP-01`, `types`/`ports`/`engine` `R0.2` | Profile/Lizenz-Reste, `open_compliance_profile_*` (`P-08`) & `uuid` entfernen; `DurabilityMode` aus `contextra_types` |
| `WP-03` | `R0.3a` (`E-34`) | Erasure-Entschlackung (`ErasureProfile`/`CheckpointTaintPolicy`/`test_tdel_3` raus) & `test_tdel_1` grün | **TODO** | – | `src/{lib,builder}.rs`, `tests/deletion_e2e.rs` | `WP-02`, `store`/`engine`/`types` `R0.3a` | `ErasureProfile`, `CheckpointTaintPolicy` & `test_tdel_3` entfernen; `test_tdel_1` (+ Zweitdoc im selben Tenant) grün verifizieren |
| `WP-04` | `R0.3b` / `R2.4` (`D-32`) | Interner UTF-8/Markdown/Code-Chunker (`src/chunker.rs` ≤ 300 LOC) | **TODO** | – | `src/chunker.rs` (neu), `src/lib.rs` | `WP-03`, `R0.3b` (`ingest` del) | Schlanken Chunker ≤ 300 LOC (0 Panics) implementieren & testen |
| `WP-05` | `R2.4` (`D-28`, `R-3`) | Direktanbindung `contextra-engine`, `BTreeSet`-Fix & `contextra-db`-Test-Migration | **TODO** | – | `Cargo.toml`, `src/{lib,builder,agent_memory,query_rewriter}.rs`, `tests/*`, `ext:capabilities.toml` | `WP-04`, `R2.1`–`R2.4` | `contextra-db` → `contextra-engine`, `HashSet` → `BTreeSet`, erhaltenswerte Tests migrieren |

## 3. Offene Übergaben / Handoff-Notizen

- `[2026-12-01] [Implementer] [HEAD 7c4f50b80 / MSA v3.2 + E-34]:` `PLAN.md` und `STATUS.md` vollständig auf `HEAD 7c4f50b80` und `docs/SPEC.md` (MSA v3.2, inkl. `E-34`) aktualisiert. Alle verifizierten Ist-Befunde eingearbeitet: `src/lib.rs` hält 3 `pub fn` (`<= 20`-Invariante eingehalten), `13` Test-Binaries warten auf `autotests = false` (`WP-01`), `OpenFastGate`/Profile/`open_compliance_profile_succeeds_without_license` (`P-08`) entfallen in `WP-02`, `Erase*`-Kern-APIs bleiben während `ErasureProfile`/`CheckpointTaintPolicy`/`test_tdel_3` in `WP-03` entfallen, `src/chunker.rs` (≤ 300 LOC) folgt in `WP-04`, und `contextra-db`-Auflösung + `HashSet`→`BTreeSet` (`query_rewriter.rs:31`) + Test-Migration (`44` Dateien in `crates/contextra-db/tests/`) erfolgen in `WP-05`. Startpunkt ist `WP-01` in `R0.1`.
