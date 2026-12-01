# Contextra: Konsolidierte Stabilisierungs- und Implementierungsspezifikation (v4)

| Feld | Inhalt |
| --- | --- |
| **Stand** | 2026-12-01 |
| **Normbasis** | `docs/SPEC.md` MSA v3.1 (Basis `a4dfa1e79`), `docs/ENTSCHEIDUNGEN.md` Rev. 5 (`D-01`…`D-37`) |
| **Befundbasis** | `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md` (HEAD `5bc0253b6`), `docs/contextra-stabilisierung-implementierungsspezifikation.md` v3 (HEAD `be046583d`) |
| **Ersetzt** | Stabilisierungsspezifikation v3 und den Maßnahmenteil (§3) des Audit-Plans vom 01.12.2026. Beide werden als *archiviert* markiert. |
| **Rang** | 5 (informativ) nach SPEC §2. Bei Widerspruch gilt `docs/SPEC.md`. Abweichungen sind nur über die Errata in §9 zulässig. |
| **Rolle** | Principal Rust Engineer |

> **Verifikationsgrenze.** Dieses Dokument wurde aus den vier Eingangsdokumenten abgeleitet. Es wurde **nichts gebaut, getestet oder gemessen**. Jede Zeilen-, Zahlen- und Statusangabe stammt aus diesen Dokumenten. Jedes Paket beginnt deshalb mit einem **Re-Verifikationsschritt** am aktuellen `main`-HEAD (Regel „Rot vor Grün“). Statusangaben „erledigt“ gelten bis dahin als *behauptet*, nicht als *bestätigt*.

---

## 1. Zweck und Leitidee

Die beiden Alt-Dokumente wurden **vor** der Strategieentscheidung von MSA v3.1 geschrieben. Das ist der Rückbau des Erasure-Apparats, der Krypto- und Lizenzmodule, von `durable-fs`, `db`, `ingest` sowie von `diskann`, `graph`, `rank`. Danach ist ein großer Teil ihrer Maßnahmen:

- **obsolet**: Der Befund verschwindet mit dem Code, z. B. `B-01` DiskANN-Buildbruch, `G-02` Clippy in `contextra-crypto`, `RUSTSEC-2026-0620`.
- **widersprüchlich** zur Norm: z. B. `drop_collection_with_erasure`, `DeletionProof`-Test, `Sovereign`-Lizenzgate, Upgrade auf `ed25519-dalek 3`, `CommitOrderGate`.
- **in der Reihenfolge falsch**: z. B. Lint-Fixes vor der Löschung des Codes.

**Leitidee:** *Erst löschen, dann reparieren, dann messen.* Jeder verbleibende Fehler wird genau einem Paket `R0.1`…`R4.1` aus SPEC §9 zugeordnet (1 WP = 1 PR). Fehler an Code, der in `R0.2`/`R0.3` entfällt, werden **nicht** repariert.

### 1.1 Leitprinzipien (übernommen und mit SPEC abgeglichen)

1. **Rot vor grün.** Der rote Test steht im PR. Tests werden nie abgeschwächt (AGENTS Regel 9). Eine Umbenennung oder Umkehrung ist nur mit Begründung zulässig (Beispiel in §5, R1.2).
2. **Fail-closed.** Fehler führen zu typisierten Fehlern, nie zu stillem Teilerfolg (R-1, R-6).
3. **Kein Formatbruch** ohne Migration und Fixture (AGENTS Regel 3). Zulässige Ausnahmen laut SPEC: `MFW4` (additiv, `MFW2`/`MFW3` bleiben lesbar) und der 0.1.0-Cut der Sekundärindizes (`CTM2`/`CTF2`/`CGE3`/`CGP3`/`CGH3`, Rebuild aus dem LSM).
4. **Messung nur auf validiertem Medium** (D-03): ext4/xfs, Swap = 0, `fsync`-Median ≥ 20 µs, CV < 15 %. Zahlen von `tmpfs` oder Swap-Hosts sind ungültig. Die 20–30×-Lücke gegen `redb` hat sich als `tmpfs`-Artefakt erwiesen.
5. **Garantiegrenze** (AGENTS Regel 8): Anwendungs- und Dateisystemebene. Keine Aussagen über SSD-Wear-Leveling, Swap, Core-Dumps oder Backups.
6. **Garantiesprache nach D-34:** `delete` = atomarer Tombstone plus RAM-Zeroize. `compact()` = physischer GC der Contextra-Dateien. Die Begriffe `purged`, `Sealed`, `Completed` und `erase` entfallen aus Code, Tests und Doku.

---

## 2. Konsolidierungsmatrix: Disposition aller Alt-Befunde und Alt-Pakete

Legende: **E** erledigt (laut Quelle, Re-Verifikation nötig) · **O** obsolet durch Rückbau · **→R** in Paket übernommen · **K** Normkonflikt, aufgelöst in §3 · **H** Hardware-Lauf nötig.

### 2.1 Alt-Pakete (v3)

| Alt-WP | Disposition | Neue Heimat / Begründung |
| --- | --- | --- |
| WP-0, 1A, 1, S6a | **E** | Keine Aktion. Nur Regressionsnachweis im Nextest-Lauf (R1.2). |
| WP-S1 (VNNI) | **E / H** | Hardware-Lauf auf AVX-512-VNNI-CPU in R4.1. **Namenskollision:** Das alte „WP-S1 AppendFile/`tokio::fs`“ aus `ENTSCHEIDUNGEN` PA-09 ist ein anderes Paket (→ R1.2). |
| WP-2B Stufe 1 | **E** | `Wal::next_wal_seq` (Lösung (b)). Dazu Dichte-Prüfung auch für `MFW4`, siehe K-9 und R1.2. |
| **WP-2B Stufe 2** (`CommitOrderGate`, `forget_range`, Loom) | **O / K** | D-26 ist „ABGESCHLOSSEN“ (Option B dauerhaft). Wiedereintritt nur bei nachgewiesenem Multi-Writer-Engpass (Trigger in §6.3). |
| WP-3B | **E** (Teile) | Der verbleibende Teil sind typisierte Fehler (R1.1), die Poison-Zentralisierung in `contextra-sys` (R1.1) und die Rotfälle (R1.2). Die Quelle `contextra-durable-fs/health.rs` entfällt (D-27). |
| WP-6B | **→R** | Runner-Härtung R0.1/R1.2, Benches R2.x, Harness R3.1. Siehe §5. |
| WP-7B | **E** | Der Hygiene-Check `tools/check_git_hygiene.sh` hängt am zu löschenden `erasure-gates.yml` und wird **vor** dessen Löschung nach `ci.yml` umgezogen (R0.1). |
| WP-13 (Graph) | **→R2.3a** | Schwellen laut SPEC (K-4). |
| WP-14 (SIMD) | **E / →R2.3b** | Fusionierte `all_finite` (≤ 1,2×) und `KernelTable` auf `pub(crate)`. |
| WP-14B (RCU) | **→R2.3b** | Stop-Point mit festem Trigger. Das `[O]` ist entschieden (§5, R2.3b). |
| WP-16 (Flusher D-04) | **E / →R1.2** | Rest: `guards_len == 0`-Zweig, Drain-Dedup, Hardware-Messung. |
| WP-12 (Engine/Facade) | **O / →R0.3a, R2.4** | Siehe §2.3. |
| WP-15 (Text DE) | **E / →R2.2** | Golden-Tests, `min_component_len`, `text_bench`. |
| WP-5 (WAL-Key) | **→R1.2** | Neu gefasst: Der Key betrifft nur noch den verschlüsselten `MFW3`-Pfad (K-8). |
| WP-8 (Panic) | **→R1.2 / R4.1** | Die Zahl 2 533 ist unzuverlässig (K-10). Erst Scanner-Fix, dann Baseline. |
| WP-9 (Gates) | **→R0.1, R1.2** | Reihenfolge: Löschen vor Linten (K-1). |
| WP-10 (Supply Chain) | **O / →R0.2, R1.3** | Kein Upgrade von `ed25519-dalek`/`lru`. Löschung und Codecs (K-2). |
| WP-11 (Doku) | **→R0.1, R4.1** | Dead-Refs laut SPEC §0 gestrichen. Die Datei `docs/erasure/13-contextra-testkit.md` wird **nicht** angelegt (K-11). |

### 2.2 Alt-Befunde (Audit-Plan)

| Befund | Disposition |
| --- | --- |
| **B-01** DiskANN `E0308` | **O**: `diskann/` wird in R0.3b gelöscht. Kein Fix. |
| **B-02** `stress__store` 3 600-s-Timeout | **→R0.1/R1.2**: Test-Binaries 141 → ≤ 8 (R-9), Runner trennt Build und Lauf, `nextest`. |
| **B-03** 3 Graph-Release-Tests | **→R2.3a** (Fixes laut SPEC §7.5 R-03c). |
| **B-04** Swap / MEMLOCK / Platz | **→R4.1** (Host). Preflight-Härtung in R0.1. `MEMLOCK` entfällt als Anforderung, siehe K-5. |
| **B-05** 48 Deep-Checks abgebrochen | **→R4.1** (Nightly-Workflow). |
| **D-01** 17+1 Store-Tests | **→R1.2**, Triage in §7. |
| **D-02** WP-2B Stufe 2 / `commit_tests.rs:391` | Rename plus Assertion nur in R1.2. Der `CommitOrderGate` entfällt. |
| **D-03** Flusher `guards_len == 0`, Drain-Dedup | **→R1.2** (SPEC §6.3). |
| **D-04** Poison typisiert | **→R1.1** (`Poisoned`, `DurabilityOutcomeUnknown` in `ContextraError`, R-6). |
| **D-05** Range-Scan 3,15× | **→R2.1** (Ziel ≤ 1,5×, K-3). |
| **D-06** WAL-Key | **→R1.2**. |
| **G-01** `fmt` | **→R0.1**. |
| **G-02** Clippy (crypto 34 / testkit 5) | **O (großteils)**: crypto wird auf ~800 LOC gelöscht (R0.2). Rest-Lints erst danach, in R0.2/R1.2. |
| **G-03** Supply Chain | **→R0.2 + R1.3**, Ziel `advisories.ignore = []` nach R1.3. |
| **G-04** Panic 2 533 | **K-10** (Scanner zählt Testcode). Reale Zahl laut SPEC: 3 `.expect()`. |
| **G-05** `unsafe store=1` | **K-10** (Scanner-Artefakt). `#![forbid(unsafe_code)]` bleibt Norm. |
| **P-01** Graph Deep-Clone | **→R2.3a**. |
| **P-02** 2 Mmap-Tests | **→R2.3b**. |
| **P-03** Distanz-Restlücken | **→R2.3b**. |
| **P-04** RCU | **→R2.3b** (Trigger). |
| **P-05** Text | **→R2.2**. |
| **P-06** Facade/Engine/Checkpoint (7 Punkte) | Siehe §2.3. |
| **P-07** Verwaiste Crates / Scenario B | **→R0.3b** (`ingest` löschen), **R3.1** (Adapter, Scenario B). |
| **P-08** Doku-Drift | **→R0.1, R4.1**. |
| `ENTSCHEIDUNGEN` PA-01…PA-22 | Offene Reste in §2.4. |

### 2.3 P-06 und WP-12 im Detail

| Alt-Punkt | Disposition |
| --- | --- |
| `test_tdel_1_…erase_purged` | **O/ersetzt** (R0.3a) durch `test_tdel_1_canary_bytes_absent_after_delete_and_compact` plus `test_delete_hides_key_immediately`. |
| `test_tdel_3_proof_verification_…` (`BLOCKED`-Scheintest) | **O**: `DeletionProof` entfällt (D-29/D-34). Test samt `BLOCKED`-Marker löschen. Kein `contextra-crypto`-Dev-Dep. |
| `open_compliance_profile_succeeds_without_license` | **O**: `PerformanceProfile`/`LicenseGate` entfallen (D-31). Test löschen. Ersatz: `open_default_needs_no_license`. |
| `test_tenant_drop_collection_…` | **→R0.3a**: auf synchrones `drop_collection` umstellen (D-34, präzisiert D-06). Zweiter Test: parallele Zugriffe während des Drops liefern `NotFound`. |
| `AUTO_EXTRACTION_REGISTRY` | **→R2.4** (`AutoExtractionState` auf `Collection`, SPEC §7.2 R-01e). |
| `relate_with_provenance` ohne Rollback | **→R2.4** (Drop-Rollback-Guard, `dummy_doc_id` entfernen). |
| `NoopLlmGenerator` `Ok("[]")` | **→R2.4**: fail-closed `CapabilityUnsupported` oder `#[cfg(test)]`-Stub. |
| `HardlinkCloneResult::wal_tail_offset` immer `None` | **→R1.3**: verdrahten oder Feld entfernen. Der Restore-Vertrag macht ihn ggf. überflüssig. |

### 2.4 Offene Reste aus `ENTSCHEIDUNGEN` PA

| PA | Maßnahme | Paket |
| --- | --- | --- |
| PA-01 (Seal-Test unter Root) | Test: bei `geteuid()==0` ehrlich überspringen oder Caps droppen | R1.2 |
| PA-06 (Manifest 1–4 Byte) | Test ergänzen | R1.2 |
| PA-09 (`tokio::fs` produktiv) | Auf `Vfs` migrieren: `wal/mod.rs:66`, `lsm/engine.rs`, `scanner/*` | R1.2 |
| PA-14/D-20 | Test „Intent nach Rollback gelöscht“ | R1.2 |
| PA-15 (`TenantScopedStorage`) | Mit D-37 (ein Keyspace) erledigt. Test je Pfad | R2.4 |
| PA-22 (`TST-STORE-SST-3` u. a.) | Beim ersten Lauf in R1.2/R2.x rot ⇒ eigenes WP-Ticket | R1.2 |
| PA-21 (`erasure_gates.py`) | **O**: Skript, Baseline und Workflow werden gelöscht | R0.3a |

---

## 3. Normkonflikte und ihre Auflösung

Gewinner ist immer SPEC/ENTSCHEIDUNGEN. Wo eine Alt-Anforderung sinnvoll bleibt, wird sie als Zusatzgate geführt. Wo eine Lücke in der SPEC liegt, steht sie als Erratum in §9.

| # | Konflikt | Auflösung |
| --- | --- | --- |
| **K-1** | Audit/v3 reparieren Lints und Tests in `crypto`, `testkit`, `vector/diskann`, die SPEC §3.2 löscht. | Löschen zuerst (R0.2/R0.3b). Lints erst danach. |
| **K-2** | v3 WP-10: Upgrade `ed25519-dalek 3`, `lru`-Patch. SPEC R-7/D-29/D-33: Entfernen. | Entfernen. `deny.toml` behält bis R1.3 nur `RUSTSEC-2025-0141`, danach `ignore = []`. Tote Einträge (`paste`, `rustls`) sofort löschen. |
| **K-3** | `range_scan` ≤ 3× (v3/Audit) vs ≤ 1,5× (SPEC §8.3). | **SPEC gilt: ≤ 1,5×.** Gemessen 3,15×, Ursache sind `to_vec()` und die Trait-Signatur (R2.1). |
| **K-4** | Graph-Compaction `max(1 024, base/16)` (v3) vs `max(4 096, base/8)` (SPEC). Delta mit `AHashMap` vs R-3. | **SPEC:** `max(4 096, base_edges/8)`. Persistente Strukturen und iterationsreihenfolge-relevante Maps nutzen `BTreeMap`. `ahash` nur für rein flüchtige Lookups ohne beobachtbare Reihenfolge. Das ist R-3-konform, siehe Erratum E-6. |
| **K-5** | `mlock(FailClosed)`/`MEMLOCK`-Gate vs D-30 (`mlock.rs` gelöscht). | Das Gate `RLIMIT_MEMLOCK` entfällt aus Runner und DoD. `sys_bench` prüft nur noch vorhandene Primitiven. |
| **K-6** | Build-Jobs `floor(MemAvailable/3.5)` (v3) vs `min(nproc, ram_gib//2)` (SPEC §8.2). | **SPEC gilt.** Beobachtung: `competitive_kv` braucht ca. 3 GiB je Job. → Erratum E-3 (Zusatz-Deckel für diesen Bench). |
| **K-7** | `compute_distance` (untrusted) ≤ 1,5× (Audit) vs ≤ 1,2× (SPEC). | **SPEC: ≤ 1,2×.** Gemessen 1,44–1,59×. Lösung ist die in die Distanzschleife fusionierte NaN/Inf-Prüfung. |
| **K-8** | `test_no_encryption_or_legacy_features` verbietet Verschlüsselung. SPEC §6.2/D-31 behält `MFW3` (AES-GCM-SIV + HMAC). | Der Test prüft eine veraltete Norm. **Umschreiben** (AGENTS Regel 9, im PR begründen): Verboten bleiben `legacy-erasure`, `legacy-wal-key`-Default und Erasure-Features. `encryption-at-rest` bleibt erlaubt, aber **opt-in**. Erratum E-1. |
| **K-9** | `MFW4` hat weder HMAC noch `IntegrityVerifier`. Die Dichte-Prüfung der Seq (`test_sequence_number_gap_rejected`, D-26-Stufe-1) hing am Krypto-Verifier. | Die Dichte-/Monotonie-Prüfung wird in `Wal::replay` für **alle** Formate (`MFW2/3/4`) erzwungen. Der Test in `contextra-crypto` bleibt für `MFW3` unverändert. Zusatztest für `MFW4`. Erratum E-2. |
| **K-10** | 2 533 Panic-Stellen und `unsafe store=1` zählen Testcode, Kommentare und Strings mit. SPEC nennt real 3 `.expect()`. | Scanner-Fix (SPEC §8.2) **vor** jeder Baseline. Die Baseline `.panic-baseline.json` startet bei dem Wert nach dem Fix (Ziel 0). |
| **K-11** | `invariant_coverage` verlangt `docs/erasure/13-contextra-testkit.md`. SPEC streicht `docs/erasure/*`. | Der Test wird auf die in SPEC/`docs/` existierenden Invarianten umgestellt. Erasure-`T-DEL-*`-IDs werden entfernt. Keine Datei wird angelegt. |
| **K-12** | `INV-VEC-ZEROIZE-1` (Code) vs RCU-Wunsch (D-15). SPEC kennt die Invariante nicht, verlangt aber Zeroize bei `delete` (§5.1). | Entschieden, siehe R2.3b. Erratum E-5 (Invariante in SPEC aufnehmen). |
| **K-13** | Harness `total_queries ≥ 100` (v3) vs ≥ 60 (SPEC §8.3). | Mindestens 60 laut SPEC, Ziel 100. Wilson-95-%-Intervall wird mit ausgewiesen. Kein echter Widerspruch. |
| **K-14** | `DurabilityOutcomeUnknown` „Ring-0 separat“ (v3 WP-3B) vs R-6. | Gelöst in R1.1: Die Varianten `Poisoned`, `DurabilityOutcomeUnknown`, `DirSyncUnavailable` stehen in `ContextraError` (≤ 24 B). |

---

## 4. Abhängigkeitsgraph

```text
R0.1 (Workspace, CI, Profile, Hygiene-Check-Umzug)
  └─> R0.2 (Rückbau 1: crypto, durable-fs, sys-vault, license, deny)
        └─> R0.3a (Rückbau 2a: Erasure + §5-Lebenszyklus)
              └─> R0.3b (Rückbau 2b: diskann, graph, rank, ingest)
                    ├─> R1.1 (types ≤24 B, sys: DirLock/write_atomic/sync_dir)
                    │     └─> R1.2 (store: MemTable, MFW4, Locks, Flusher, 17+1 Tests, Scanner)
                    │           ├─> R2.1 (ports/store: Zero-Copy-Scans)
                    │           └─> R1.3 (text/graph-Codecs, bincode raus, checkpoint)
                    │                 ├─> R2.2 (text)
                    │                 └─> R2.3a (graph)      R2.3b (vector/simd, nach R1.1)
                    └──────────────────> R2.4 (engine/rank/contextra, nach R2.1–R2.3)
                                              └─> R3.1 (Adapter, mcp, dogfooding, Harness)
                                                    └─> R4.1 (Gesamtnachweis, Nightly Deep, Hardware)
```

Parallel möglich: R2.2, R2.3a und R2.3b sind untereinander unabhängig. R2.3b braucht nur R1.1 (`sys`).

---

## 5. Arbeitspakete

Jedes Paket enthält diese Schritte: **S0** Re-Verifikation am HEAD, **Rot** (Reproducer zuerst), **Maßnahmen**, **Abnahme**. Jedes PR nennt den Doku-HEAD. Die DoD je PR folgt SPEC §10 Nr. 4.

### R0.1 Workspace, CI, Profile, Hygiene

**Maßnahmen**
1. **Hygiene-Check umziehen (Vorbedingung für R0.3a):** `tools/check_git_hygiene.sh` (`--self-test` plus Repo-Prüfung) in das neue `.github/workflows/ci.yml` verdrahten. Danach verliert das Löschen von `erasure-gates.yml` keine Schutzwirkung. Rot-Test: Ein gestagter `.wal_integrity_key` lässt das Gate fehlschlagen.
2. `.github/workflows/ci.yml` gemäß SPEC §8.1 (fmt, clippy `-D warnings`, `test --workspace --locked`, deny/audit, `check_release_without_fault_code.sh`).
3. `[profile.release]` mit `lto="thin"`, `[profile.bench]` mit `overflow-checks=false`, `[profile.release-dist]` (R-9). Aufräumen von `Cargo.toml` (`contextra-index`, `flatbuffers`), `.cargo/config.toml` (`xtask`), `clippy.toml` (`governance/`). `tokio` mit `default-features=false`.
4. **Workspace-Muster für Test-Binaries:** `autotests=false` plus Zielregel ≤ 8 je Crate. Die Umsetzung erfolgt in dem Paket, das die Crate fachlich ändert (Store in R1.2, `graph` R2.3a usw.). Das spart Konfliktflächen, siehe Erratum E-4.
5. **Runner-Basis** in `tools/contextra_bench_all.py`, siehe Block „Messkette“ unten.
6. `tests/arch` (Layering und Unsafe-Insel gegen `capabilities.toml`) aktivieren, Root-`tests/layering.rs` und `unsafe_islands.rs` löschen.
7. **Doku:** `docs/contextra-stabilisierung-implementierungsspezifikation.md` und der Audit-Plan erhalten den Kopf „archiviert, ersetzt durch v4“. `CLAUDE.md` §3 (Toolchain) und §5 (hartcodierter HEAD) bereinigen.
8. Als **letzter Schritt** ein reiner `cargo fmt --all`-Commit, dessen Hash in `.git-blame-ignore-revs` steht (kleinster Diff, weil `fmt` sonst Code formatiert, der in R0.2/R0.3 verschwindet. SPEC ordnet R0.1 vor R0.2, innerhalb des PR ist die Reihenfolge frei).

**Block „Messkette“ (Runner; Erratum E-3 für die Paketzuordnung)**
- D-01 entfernen: `CONTEXTRA_BENCH_ALLOW_FAST_FS=1` wird nie automatisch gesetzt. Bei unwirksamem `fsync`-Probe gilt `SKIPPED (fsync_ineffective)`.
- Swap-Preflight **vor** dem Build (Exit ≠ 0). `--allow-dirty-env` stempelt den Lauf `UNGUELTIG`. Swap wird nach dem Build erneut geprüft.
- Build: ein Aufruf `cargo build --workspace --benches --tests --locked`, `CARGO_BUILD_JOBS = min(nproc, ram_gib//2)` (SPEC) plus Zusatzdeckel 1 Job für `competitive_kv`.
- `SIGTERM`/`SIGHUP`-Handler: offene `PENDING` werden `ABGEBROCHEN`, `abbruchgrund` wird gesetzt, `summary.md` zeigt ein `UNVOLLSTAENDIG`-Banner. Nie ein „final“-Stempel bei offenen Schritten.
- Pfad-Sanitizing `<REPO>`/`<HOME>`, `findmnt -T` für `BENCH_DATA_DIR` und `target/`, `dirty.patch`, Median-der-Mediane plus CV, `nicht_belastbar` bei CV > 30 %.
- Selbsttests `tools/tests/test_bench_runner.py` (`rc=101`, deutsches `strace`-Komma, Swap-Fake, Signal, Sanitizing).
- Nicht-Criterion-Targets (`acorn_vs_post_filter`, `overfetch_selectivity`) mit `harness=false` im Runner führen.

**Abnahme:** Die CI-Gates aus SPEC §8.1 laufen. Gates, die auf noch zu löschendem Code beruhen, sind bis R0.3b ausdrücklich `continue-on-error: false` mit dokumentierter Ausnahmeliste (kein stilles Rotlassen). `pytest tools/tests` ist grün.

---

### R0.2 Rückbau Welle 1: `crypto`, `durable-fs`, `sys`, Lizenz, Supply Chain

**S0:** `rg`-Nachweis, dass jede zu löschende Einheit 0 Produktionsaufrufer hat (SPEC nennt 0 Abhängige für `durable-fs`).

**Maßnahmen**
1. `git rm -r crates/contextra-durable-fs` (D-27). Die Primitiven werden in R1.1 neu gebaut. Bis dahin nutzt der Store den vorhandenen Pfad.
2. `contextra-crypto` auf `KeyManager` (AES-256-GCM-SIV) und `WalHmac` reduzieren (D-29). **Nicht löschen:** `IntegrityVerifier::verify_and_update_v2/v3` und `tests/wal_integrity_audit.rs::test_sequence_number_gap_rejected`. Sie tragen `MFW3` und die D-26-Norm (K-9). Danach `default = []`, Deps `ed25519-dalek`, `curve25519-dalek`, `lru`, `argon2`, `regex`, `bincode`, `serde_json`, `blake3`, `parking_lot`, `ahash` entfernen, soweit ungenutzt.
3. `contextra-sys/src/{vault,mlock}.rs` löschen (D-30).
4. `ports/license.rs`, `ports/plugin.rs`, `PerformanceProfile`, `CollectionProfile`/`DeploymentTier`, `AuthorizedRing`, `OpenFastGate` löschen (D-31). `McpServer.plugin_registry` entfernen.
5. Supply Chain: `sled` aus `contextra-bench`, `scc` aus `mcp` (Ersatz in `graph/hyperedge.rs` durch `BTreeMap`), `LruCacheBackend`/`block-cache-v2` aus dem Store, `flatbuffers`. `tokio`, `rustix`, `cpufeatures` per `cargo update`. `cargo tree -d` prüft das `cpufeatures`-Duplikat.
6. `deny.toml`: tote Ausnahmen (`paste`, `rustls`) löschen. Falschen `instant`-Kommentar entfällt mit `sled`. Jede verbleibende Ausnahme erhält Begründung und Ablaufdatum. **Genau eine** bleibt: `RUSTSEC-2025-0141` (`bincode`) bis R1.3.
7. `capabilities.toml` synchron zu SPEC §3.1 ziehen (`tests/arch` erzwingt das).

**Abnahme:** `cargo deny check` und `cargo audit` sind grün, mit höchstens der einen Ausnahme. `RUSTSEC-2026-0620/-0253/-0205/-2025-0057/-2024-0384` sind verschwunden. `cargo clippy --workspace --all-targets --keep-going -D warnings` ist für alle verbleibenden Ring-0-Crates grün oder auf eine dokumentierte Rest-Liste mit Paketzuordnung reduziert.

---

### R0.3a Rückbau Welle 2a: Erasure-Apparat und Lebenszyklus (§5)

**Rot zuerst (alle vor der Löschung, gegen das neue Verhalten):**
- `test_delete_hides_key_immediately`: nach `delete` und Commit ist der Key in Get, Scan, Vector, BM25 und Graph unsichtbar (`seq > commit_seq`).
- `test_delete_crash_reconciles_hnsw`: Crash zwischen LSM-Commit und HNSW-Update. Nach `open` werden die Deletes seit `hnsw.last_tx_id()` angewendet (`deleted_nodes` plus Zeroize). Hydration überspringt Phantom-Treffer, kein `OrphanedVectorReference`.
- `test_drop_collection_batches_under_limit`: > 12 000 Dokumente, jeder Batch ≤ 5 000 Keys.
- `test_drop_collection_crash_resumes`: Kill nach Marker `__dropping:{col}`. `Contextra::open` beendet den Drop deterministisch.
- `test_drop_collection_concurrent_access_not_found` und `test_drop_name_reusable_after_completion`.
- `test_tdel_1_canary_bytes_absent_after_delete_and_compact`: nach `delete` plus `compact()` liefert der Scanner (`testkit/canary`) keinen Treffer in Contextra-Dateien. Bei Treffer nennt er Datei und Offset. Dazu `test_delete_is_retire_until_compact`: Vor `compact()` dürfen Canary-Bytes physisch noch existieren (dokumentiert als Norm).
- `test_legacy_erasure_dir_removed_on_compact`.

**Maßnahmen**
1. Erasure-Löschliste aus SPEC §3.2 Nr. 2 vollständig: `store/src/erasure/`, `FlushPurgeFence`, `engine/src/erasure/`, `erasure_worker.rs`, `ports/{erasure,gate}.rs`, `types/src/erasure.rs`, `text/src/{erasure.rs, inverted/{purge,scanner}.rs}`, `vector/src/compat/erasure.rs`, `mcp/src/tools_erase.rs`, `tools/erasure_gates*`, `.github/workflows/erasure-gates.yml`, Erasure-Mocks im `testkit`.
2. Entfernen: `ErasureProfile`, `Guarantee`, `ErasureState`, `AwaitLevel`, `Contextra::erase`, `drop_collection_with_erasure`, `ContextraError::Erased`. `ContextraError` wird in R1.1 auf ≤ 24 B gebracht.
3. §5.1–5.4 implementieren. `dropping_collections: Mutex<BTreeSet<(TenantId, String)>>` mit Guard im `Drop`. Index-Dateien per `Vfs::remove_file` plus `sync_dir`. Auf Windows wird `DirSyncUnavailable` toleriert, wenn die Datei entfernt wurde.
4. Tests aus §2.3 löschen oder ersetzen (`tdel_3`, Compliance, `tenant_drop`). Dabei benennt der PR jede gelöschte Invariante, damit Regel 9 gewahrt bleibt (Löschung wegen Entfall der Funktion, kein Abschwächen).
5. Doku: Garantiegrenze (AGENTS Regel 8) in README/API-Docs von `delete`, `drop_collection`, `compact`.

**Abnahme:** `cargo test -p contextra-engine -p contextra --locked` ist grün. `rg -i 'erasure|AwaitLevel|Purged|Sealed'` liefert nur Treffer in Migrations-/Legacy-Hinweisen und Historie.

---

### R0.3b Rückbau Welle 2b: tote RAG-Module und `ingest`

**S0 (Pflicht):** Vor der Löschung per `rg` prüfen, ob `engine` Symbole aus `graph/{entity_extraction,provider,provenance}`, `rank/{explain,metrics}` oder `vector/quantize_rabitq` nutzt. `ProvenanceRecord` und die Normalisierung bleiben in `contextra-rank`. `contextra_explain` braucht sie in R3.1. Genutzte Teile wandern in die SPEC-Crate, bevor gelöscht wird.

**Maßnahmen:** Löschen laut SPEC §3.2 Nr. 4 und `contextra-ingest` (D-32). `contextra-db` folgt in R2.4. Der interne Chunker (≤ 300 LOC) entsteht erst in R3.1.

**Abnahme:** Der Workspace baut mit allen Features. `stress__vector` und `stress__graph` kompilieren (B-01 ist damit gegenstandslos).

---

### R1.1 `types`, `sys`: Fehlertyp und OS-Primitiven

**Rot zuerst**
- Compile-Time-Assert `size_of::<ContextraError>() <= 24`.
- `sys`: `DirLock` zweiter Opener liefert Fehler. Nach `Drop` bleibt `.dirlock` bestehen, kein Unlink-on-Drop. `write_atomic` crasht bei `CrashVfs` nie halb. Windows: `sync_dir` liefert `DirSyncUnavailable`.
- `INV-FSYNC-1`: Nach einem fehlgeschlagenen `sync_*` ist der Handle vergiftet und ein zweiter `fsync` auf ihm unmöglich.

**Maßnahmen**
1. `ContextraError` laut R-6 (`Box<str>`, geboxte Detail-Structs). Entfernte Varianten laut R-6. Neu am Ende: `Poisoned`, `DurabilityOutcomeUnknown`, `DirSyncUnavailable`. Damit sind Alt-H-1/DEC-12 und `Storage(String)`-Stringly-Typing erledigt.
2. `contextra-sys`: `DirLock` (`File::try_lock`, **Toolchain 1.89 vorausgesetzt, S0 prüfen**), `write_atomic` (`.{ziel}.{pid}.{counter}.tmp`, `create_new`), `sync_dir`, `PlatformCaps`. Der Dir-Sync-Fehler wird nie verschluckt (Alt-Befund `let _ = dir.sync_all()` in `vector/persistence/atomic.rs:40`).
3. `sync_or_poison(site)`: zentral, CAS „erste Ursache gewinnt“, kein Retry.
4. `bincode` aus `types`, `vector`, `engine` entfernen, soweit nicht an Persistenz gebunden. Text und Graph folgen in R1.3.

**Abnahme:** `cargo test -p contextra-types -p contextra-sys`. Miri-Lauf für `contextra-sys` ohne `mmap` (D-05). Der Vector adoptiert die Primitiven in R2.3b.

---

### R1.2 `store`, `mvcc`, `ports`: Korrektheit, WAL v4, Locks, Rotfälle

**S0:** `cargo nextest run -p contextra-store --locked --features fault-injection,inspect,test-hooks` als Nicht-Root. Die Ausgangsliste wird in §7 abgeglichen. Test-Binaries werden von 141 auf ≤ 8 konsolidiert (`autotests=false`). Das ist die strukturelle Antwort auf `B-02`.

**Maßnahmen (je eigener Commit mit rotem Test)**
1. **MemTable (S-01):** Hash-Sharding über den gesamten Key (16 Shards), 16-Wege-`BinaryHeap`-Merge, `MEMTABLE_SCAN_BATCH = 256`, nie ein Guard über `.await`. `HASH_BAND_*` entfällt. Der Alt-Test `test_memtable_shard_for_monotonicity_and_prefix_distribution` prüft die entfernte Banding-Logik. Er wird durch Tests der neuen Invarianten ersetzt (gleichmäßige Verteilung der `t:`-Keys, sortierte Scan-Ausgabe über alle Shards, Property-Test gegen `BTreeMap`). Die Begründung steht im PR.
2. **WAL v4 und `DurabilityMode` (S-04, D-31):** `MFW4` mit CRC-32 IEEE. Replay liest `MFW2/3/4` (goldene Fixtures für alle drei). `Buffered`: kein `fsync` pro Commit, `flush()`/`close()` erzwingen `fsync`. `MemoryOnly`: kein WAL-Handle.
3. **Seq-Dichte für alle Formate** (K-9, Erratum E-2): `replay` lehnt Lücken und Duplikate in `MFW2/3/4` ab. Test: `failed_commit_seq_gap_restart` (4/4, ohne `#[ignore]`) auch für `MFW4`.
4. **Group-Commit (D-26 abgeschlossen):** `commit_tests.rs:391` heißt künftig `test_group_commit_leader_holds_commit_mutex_across_append`, Assertion `try_lock().is_err()` plus „Leader läuft noch“. Der Kommentar „MUST succeed“ wird korrigiert. Kein `CommitOrderGate`, kein `forget_range`.
5. **Lock-Ordnung (R-5):** `lsm/lock_order.rs` mit Rängen 100…950 und `debug_assertions`-Checker. `pending_commit_queue` wird `parking_lot::Mutex` (Rang 250), `LeaderCancelGuard::drop` darf nie still scheitern (Test mit Cancel in jeder Phase).
6. **Flusher (S-03, D-04):** `guards_len == 0` nicht pauschal `true`, Drain-Schleifen deduplizieren, beim Poison nur `Append` quittieren, `pending_cmd` erhalten, `flusher_last_hmac` entfällt. Der Mutationstest `commit_flusher_window_single_writer` bleibt aktiv.
7. **Write-Pfad Zero-Copy:** `Bytes` durchgängig (`TxBuffer` → `StagedCommitOp` → `WalOp` → MemTable). `all_wal_entries` nur bei `has_observers()` klonen.
8. **Poison/Cancel (Alt-WP-3B-Rest):** Ein `Ok(())` erst nach `fsync` **und** Apply. Ein Timeout während `fsync` liefert `DurabilityOutcomeUnknown` plus Poison, nie „sauberes Rollback“.
9. **Sichtbarkeit (D-07):** Kriterium ist `last_applied_seq`. Property-Test Put/Commit/Purge-Interleaving wird zu Put/Commit/`compact()`-Interleaving (Snapshot-Mengen sind für denselben Zeitpunkt gleich).
10. **I/O-Seam (PA-09, INV-IO1):** produktive `tokio::fs`-Stellen auf `Vfs` migrieren, bis der Guard `io_seam.rs` ≤ 20 zeigt (Ist 24). `test_no_test_hooks_in_release_api`: Hooks hinter `#[cfg]`. `test_no_encryption_or_legacy_features` laut K-8 umschreiben.
11. **WAL-Key (Alt-WP-5, neu gefasst):** `MFW4` braucht keinen Key. Nur der verschlüsselte `MFW3`-Pfad nutzt `KeyManager`, im RAM `Zeroizing<[u8;32]>`. Der Datei-Fallback `.wal_integrity_key` existiert nur bei explizitem `allow_legacy_integrity_key_fallback=true`. Neu angelegt wird er mit `0600`. Beim Öffnen führen weitergehende Bits zu `Err` (fail-closed). Das Feature `legacy-wal-key` ist nicht Teil von `default`. **[H]** Das Fixture `test_wal_recovery_linear_throughput_no_runtime_stall` (Null-Key) wird vermutlich von selbst gegenstandslos. S0 bestätigt das.
12. **Scanner (SPEC §8.2):** `panic_surface()`/`unsafe_count()` ignorieren Tests, `cfg(test)`, `cfg(loom)`, Kommentare und Strings. `summary.md` meldet Miri/ASan/TSan/Loom nur bei `PASS`. **Danach** Baseline `.panic-baseline.json` pro Crate (Ratchet, nur Senkung). Ziel Produktion: 0.
13. **Optionale Härtung (P2, D-21/D-10):** `RESERVE`-Datei und `read-only/Degraded` bei `ENOSPC`. Windows-Regel: Tier 2, `DirSyncUnavailable` wird typisiert gemeldet. Nur nach grünem Kern.

**Abnahme:** Nextest über alle Store-Binaries: 0 Fehler in 3 Wiederholungen, als Nicht-Root. `test_crash_kill_durability` 50/50. `fault_injection`: `fail_fsync_once` vergiftet den Handle, `recover_from_poison` liefert `Err`, Reopen liest das verifizierte Präfix. Die Lock-Ordnung wird zur Laufzeit geprüft. **Hardware:** `lsm_commit_probe` (1 Writer) ohne Idle-Timer-Overhead, `fsync`-Zähler = 1 je Commit, 25–26 Commits/`fsync` bei 32 Writern (Referenz `evidence/2026-12-01-store-commit-durchsatz/`).

---

### R1.3 `text`, `graph`, `checkpoint`: Codecs, `bincode` raus

**Rot zuerst:** goldene Roundtrip- und Korruptions-Fixtures je Codec (Magic, Länge, Truncation, falsche Version). Alt-`bincode`-Daten ohne Magic liefern `FormatIncompatible` und lösen einen deterministischen Rebuild aus dem LSM aus (Test: Datei kopieren, öffnen, Treffer identisch).

**Maßnahmen**
1. `text`: `CTM2` (28 B Metadaten) und `CTF2` (Forward-Index). `graph`: `CGE3`, `CGP3`, `CGH3` (little-endian, versioniert).
2. `bincode` aus dem gesamten Workspace entfernen. **`deny.toml`: `advisories.ignore = []`.**
3. `checkpoint`: `hardlink_cloner.rs` klont nur `.sst` und `MANIFEST` (nie `.tmp`), `sync_all` auf Kopien, `sync_dir` auf dem Ziel. Toten `cfg(feature="mvcc")`-Block entfernen. **Restore-Vertrag:** `restore_checkpoint(id)` setzt den LSM auf `meta.tx_id` zurück und baut HNSW, Text und Graph deterministisch neu, bevor Lesepfade freigegeben werden. `wal_tail_offset` wird verdrahtet oder entfernt.
4. `CheckpointMeta.metadata` bleibt (D-18, Teil des persistierten Manifests).

**Abnahme:** `cargo deny check` ist ohne Ausnahme grün. Der Restore-Test ist grün: Backup, Mutation, Restore ergibt identische Suchergebnisse.

---

### R2.1 `ports`, `store`: Zero-Copy-Scans

**Rot zuerst:** DHAT-Test: ≤ 1,2 Allokationen je Eintrag bei einem 500er-Scan (Ist ≈ 2,2, davon 1 000 Blöcke aus doppeltem `to_vec()`). Test `scan_prefix_tracked` ruft `ReadSet::record_prefix` auf. Test: ungeboundete Scans brechen bei `MAX_SCAN_MERGE_ACCUMULATOR = 100_000` mit Fehler ab.

**Maßnahmen:** `pub type KvPair = (Bytes, Bytes)`, Signaturen laut SPEC §6.4. Lazy k-Way-Merge (MemTable, Immutables, überlappende SSTables) mit Seek, `limit`-Pushdown und `check_accumulator=true`. `put_batch(&[KvPair])`. Der `BoxFuture`-Overhead bei `put`/`commit` (2 232 B) wird nur angegangen, wenn das Profil ihn nach den anderen Schritten noch als Haupttreiber zeigt.

**Abnahme (Hardware, validiertes Medium):** `range_scan` ≤ **1,5×** `redb` (Ist 3,15×). `sequential_write` ≤ 1,5× (Ist 1,26×), `mixed_workload` ≤ 2,0× (Ist 1,68×), `random_read` ≤ 1,0× (Ist 0,81×). Beide Engines laufen im selben `BENCH_DATA_DIR`, und die `fsync`-Anzahl je Commit ist dokumentiert. Der Vergleich ist ausgewiesen „unverschlüsselt (`MFW4`)“.

---

### R2.2 `text`: Skalierung und Korrektheit

**Rot zuerst:** `wand.rs`-Test zählt LSM-Scans (Soll 0). Test für den Tombstone-Präfix-Bug (`take_while(|&b| b != b'0')`). Golden-/Differential-Test ≥ 500 deutsche Komposita (Umlaute, `ß`, Fugenelemente, Fachvokabular) mit identischer Zerlegung vor und nach dem Umbau. 0-Allokations-Test (`dhat`) für ASCII-Tokens. Test: `min_component_len` gilt je Teilkomponente (`compound_splitter.rs:234`). `docid-128`-Roundtrip ohne `as u64`-Truncation.

**Maßnahmen:** In-RAM-Tombstone-Set (`RwLock<BTreeSet<DocId>>`, explizites Präfix `__txt:{col}:tbs:`). `DeltaPostingBuffer` (Flush ab 4 096 Postings oder `flush()`/`compact()`). SIEVE-Posting-Cache (Default 64 MiB, `max_bytes` exakt gezählt), Staging-Buffer (`rollback` in O(1)). Flat-Trie und 0-Alloc-DP im Compound-Splitter (v3-Design bleibt gültig, Golden-Tests sind zwingend). `text_bench` nutzt DE-Text für die DE-Pipeline und EN-Text für die EN-Pipeline.

**Abnahme (Hardware):** Insert-Skalierung 10k/1k ≤ 12×. RAM ≤ `max_bytes`. Zusatzgate aus v3: `analyzer_pipeline_short_de` ≤ 5× EN.

---

### R2.3a `graph`: Base + Delta, Zero-Copy-PPR, Zero-Panic

**Rot zuerst:** `binary_edge_regression` mit 20k/60k und 100k/300k. `proptest` gegen `BTreeMap`-Referenz (`add_entity`, `add_edge`, `add_hyperedge`, `delete_edge`, `compact`, `rollback`). Die zwei `debug_assert`-Tests erhalten `#[cfg(debug_assertions)]`. Die harte `>= 50x`-Wanduhr-Assertion (`ppr/tests/context_tests.rs:780`) und `csr_benchmark.rs:179` (`5,1 ms > 1 ms`) wandern nach Criterion. Im Unit-Test bleibt nur numerische Äquivalenz.

**Maßnahmen:** `CsrBase` (hinter `Arc`), `GraphDelta` (`BTreeMap`, K-4), `GraphWriterState` (`Mutex`, **außerhalb** des Snapshots, nie geklont). `InnerWriteGuard::drop` klont nur das Delta. Compaction bei `delta_edges >= max(4_096, base_edges/8)` oder `compact()`. Batch-API publiziert genau einmal. `SnapshotGraphView` für PPR ohne Klon und ohne `compact()` im Query-Pfad. Die 3 `.expect()` in `cow.rs:176,183,283` werden zu `.get()`. `hyperedge.rs` nutzt `BTreeMap` (der `scc`-Ersatz stammt aus R0.2).

**Abnahme:** Zeitverhältnis 5k/15k zu 1k/3k ≤ 6×. `scale_100k` ≤ 4 GiB RSS ohne SIGKILL. 0 Graph-Kopien im PPR-Pfad (Allokationstest).

---

### R2.3b `vector`, `simd`

**Rot zuerst:** die zwei Mmap-Tests (`mmap_malformed_data_test::test_mmap_connection_len_overflow_returns_err` mit `Format(DocIdWidth)`, `mmap_neighbor_validation::corrupt_neighbor_id_is_skipped` mit `Corrupt{Trailer,Checksum}`). **S0:** Triage gegen Header v4/Trailer-Prüfung. Entweder ist die Fixture veraltet oder der Reader falsch. Der Fix darf keine Assertion abschwächen.

**Maßnahmen**
1. **Fusioniertes `all_finite`** in die Distanz-Kernels (Scalar, AVX2, AVX-512, NEON) mit exaktem Fallback bei Overflow. Ziel ist `compute_distance` ≤ 1,2× `simd_auto` (K-7).
2. `KernelTable` wird `pub(crate)`. Die unfehlbaren Legacy-`u8`-Wrapper (stilles `zip`-Abschneiden) werden **entfernt** (SPEC §7.3), nur `try_*_u8` bleiben. `map_simd_err` erhält typisierte Fehler.
3. `all_finite_neon` baut im CI-Target `aarch64`. SPEC §7.3 verlangt `unsafe` nur in `simd`/`sys`, deshalb `#![allow(clippy::missing_safety_doc, unused_unsafe)]` entfernen (R-2).
4. HNSW-Suchpfad rein lesend, Scratch-Buffer, Reparatur nur bei Rebuild/`compact()`.
5. Der Vector nutzt `sys::{write_atomic, sync_dir}` statt der eigenen Duplikate (D-12/D-27).
6. **WP-14B, entschieden:** Das aktuelle Lock-Modell bleibt (D-35). **Trigger:** `contention_bench` auf ≥ 8 dedizierten Kernen zeigt Reader-p99 > 1,5× Einzel-Writer. Dann wird die Topologie hinter `RwLock<Arc<HnswTopology>>` (RCU) gelegt und die Vektor-Payloads in eine `VectorArena` mit Slot-Generation ausgelagert. `delete` zeroisiert den Slot **sofort** in der Live-Arena (SPEC §5.1). Es gibt **kein** Epoch-Drain und kein Warten. Ein Reader mit alter Topologie sieht beim Generationsvergleich das Löschflag und überspringt den Treffer. Das ersetzt die frühere Option (a) „Drain vor `Sealed`“, weil `Sealed` entfallen ist. `INV-VEC-ZEROIZE-1` wird in SPEC aufgenommen (E-5).

**Abnahme (Hardware):** `proptest` über Dimensionen 1..=4097 (inkl. unaligned): relative Abweichung zu `ScalarKernel` ≤ 1e-5, 0 Panics. Miri (skalare Pfade), ASan (`simd`). `rg unsafe crates/contextra-vector/src` = 0. `euclidean_f32` und `euclidean_f32_bytes` auf ±15 % gleichauf. VNNI-Lauf auf VNNI-CPU (R4.1).

---

### R2.4 `engine`, `rank`, `contextra`: Hot-Path und Konsolidierung

**Rot zuerst**
- `contextra-db` auflösen (D-28). Erhaltenswerte Integrationstests wandern nach `crates/contextra/tests/`. Check: ≤ 20 `pub fn` auf der Wurzelfläche (D-17, per `syn`/`rg` in `tools/`).
- D-37: `db.collection(n)` ≡ `collection_for_tenant(n, TenantId::DEFAULT)` mit `DEFAULT = TenantId(1)`. Legacy-Migration nach `t:1:` crash-sicher (Kill-Test in der Migration). Je Engine-Pfad ein Mandanten-Test (PA-15).
- Hybrid-Pipeline laut SPEC §7.2: `PinGuard` vor Signalstart (Test: kein TOCTOU), `FilterIndex` (`RoaringBitmap`), `tokio::join!(vector, text)`, **alle** Graph-Anchors, gewichtetes RRF (`k=60`, `w_vec=1,0`, `w_text=0,65`, `w_graph=0,35`), exakt **1×** Hydration, `supersedes` unter demselben `seq` (nie `u64::MAX`).
- `AutoExtractionState` auf `Collection` (Test: kein prozessweites Wachstum, keine Adresswiederverwendung). `relate_*`: eine Transaktion, Drop-Rollback-Guard, `predicate` persistiert, kein `as u32`-Truncation. `NoopLlmGenerator` fail-closed.

**Abnahme:** `stress__contextra` und `stress__engine` in allen vier Modi (`par`, `t1`, `t2n`, `--ignored`) mit 0 Rotfällen. Hybrid-p50 < 10 ms (Hardware, ohne Embedding-Inferenz).

---

### R3.1 Adapter, MCP, Dogfooding, Harness

**Maßnahmen**
1. `contextra-infer-ollama` (`futures-util`-Fix in `[workspace.dependencies]`) und `contextra-infer-onnx` (`default = []`, `ort` mit `load-dynamic`, kein Download in der Standard-CI) in `members` und `capabilities.toml`. Anbindung an `contextra-mcp` per Feature `ollama`/`onnx`.
2. MCP: `contextra_upsert` ruft `col.upsert()`. `contextra_explain` liefert den echten `ProvenanceRecord`. Entfernt sind `contextra_erase*` und `contextra_forget`. Ein einheitlicher `tenant_id` gilt für alle Tools.
3. Chunker ≤ 300 LOC in `contextra` (UTF-8/Markdown/Code, deterministisch, Golden-Tests inkl. Mehrbyte-Grenzen).
4. `contextra-dev`: nur die öffentliche Fassade. Pro Datei **eine** Transaktion (Delete alter Chunks, Insert neuer, BLAKE3-Hash-Update). HNSW wird beim Start von Disk geladen.
5. **Harness (`harness/synthetic`):** statisches Fixture ersetzen. Laufzeit-Zeitstempel, ≥ 60 Queries (Ziel 100) über 100 % Korpus mit Wilson-95-%-Intervall. Scenario B (Reranking über `infer-ollama`-Cross-Encoder) wird real ausgeführt, nicht mehr `CapabilityUnsupported`.

**Abnahme:** Hybrid-MRR und R@5 ≥ bester Einzel-Retriever. `run_scenario_b` liefert Daten.

---

### R4.1 Validierter Gesamtnachweis

**Host:** Swap = 0, ext4/xfs-Blockgerät, `findmnt -T` protokolliert, Median-`fsync` ≥ 20 µs, > 30 GiB frei, ≥ 8 dedizierte Kerne, ≥ 16 GiB RAM, Last < 1.

**Nachweis:** Ein vollständiger Lauf von `contextra_bench_all.py` mit 0 FAIL, 0 PENDING, 0 ABGEBROCHEN und ohne `/home/`-Pfade in den Reports. Alle Schwellen aus SPEC §8.3 mit Median-CV < 15 %. Nightly-Workflow für Loom (`mvcc`, `store`), Miri (`sys`, `simd`-Fallback, WAL/Manifest/Vector-Parser), ASan, TSan und Fuzz-Smoke (WAL, Manifest, HNSW-v3) läuft mindestens einmal vollständig. Dazu die offenen Hardware-Läufe: VNNI-CPU, `contention_bench` auf ≥ 8 Kernen. `CLAUDE.md` und `docs/` erhalten den finalen Stand.

---

## 6. Querschnitts-Entscheidungen

### 6.1 Reihenfolge-Regel „Löschen vor Reparieren“
Vor jedem Fix prüft S0 per `rg`, ob der Code in R0.2/R0.3 entfällt. Falls ja, wird nichts repariert, sondern das Ticket geschlossen.

### 6.2 Garantiesprache
Es werden keine Aussagen über „unwiederherstellbar“ oder „purged“ gemacht. `delete` = unsichtbar plus RAM-Zeroize, `compact()` = Contextra-Dateien bereinigt (AGENTS Regel 8).

### 6.3 Trigger für Wiedereintritt in Verworfenes

| Verworfen | Wiedereintritt nur wenn |
| --- | --- |
| `CommitOrderGate` (Option A) | Auf validiertem Medium zeigt ein Multi-Writer-Lauf < 20 Commits/`fsync` oder p99 durch `commit_mutex`-Wartezeit dominiert. Dann: Loom-Modell, Feature-Flag, eigener Erratum-Eintrag. |
| HNSW-RCU | `contention_bench` ≥ 8 Kerne, Reader-p99 > 1,5× (R2.3b). |
| Reserve-Datei/Degraded (D-21) | Nach grünem R1.2. Optional (P2). |

---

## 7. Triage der 17+1 roten Store-Tests

| Klasse | Test(s) | Aktion | Paket |
| --- | --- | --- | --- |
| Echter Bug (veraltetes Design) | `…shard_for_monotonicity…` | Durch Hash-Sharding gegenstandslos, Test ersetzt (siehe R1.2-1) | R1.2 |
| Guards | `production_code_does_not_grow_direct_fs_usage` (24 > 20) | `tokio::fs` auf `Vfs` | R1.2 |
|  | `test_no_test_hooks_in_release_api` | Hooks hinter `#[cfg]` | R1.2 |
|  | `test_no_encryption_or_legacy_features` | Umschreiben (K-8, E-1) | R1.2 |
| Kaputte Fixtures | `…recovery_fd_exhaustion_regression` (Seq 1 doppelt) | Monotone Seq, Replay-Verhalten bleibt unverändert streng | R1.2 |
|  | `…wal_recovery_linear_throughput…` (Null-Key) | Mit `MFW4`/Key-Neufassung re-evaluieren (R1.2-11) | R1.2 |
| Timing-Flakes (4 + 1) | `…backpressure_transition`, `follower_timeout_chain`, `observer_fail_open_timeout`, `wal_append_blocks_until_flusher_frees_capacity`, `wal_try_append_backpressure_when_queue_full` | Latches/Barrieren statt `sleep`. Keine Lockerung der Zeitgrenzen | R1.2 |
| Dir-Lock-Kollision | `differential_lsm_vs_redb`, `differential_redb_under_memory_pressure_large_values`, `prop_model_based_lsm_simulation` | Eindeutiges `TempDir` je Proptest-Case (der `DirLock` bleibt streng) | R1.2 |
| Ungeklärt | `test_file_descriptor_leak_on_repeated_open_close` (23→11) | Prozessisolierte FD-Zählung oder `--test-threads=1`, S0 klärt die Richtung | R1.2 |
| Root-Effekt | `…rotate_and_seal_readonly_guarantee`, `…dropped_write_error_propagation…`, `…flush_durability_on_failure` | `geteuid()==0` ⇒ sichtbares Überspringen mit Hinweis | R1.2 |

---

## 8. Gesamt-DoD

Der Abschluss ist erreicht, wenn **alle** Punkte gleichzeitig gelten:

1. **Struktur:** 21 Workspace-Crates laut SPEC §3.1. `capabilities.toml` und `tests/arch` sind grün. Alle in SPEC §3.2 genannten Einheiten sind gelöscht. `unsafe` nur in `sys` und `simd`.
2. **CI:** `fmt`, `clippy -D warnings`, `test --workspace --locked`, `deny`, `audit` sind grün. `advisories.ignore = []`.
3. **Durability:** Nextest Store 0 Fehler in 3 Wiederholungen (Nicht-Root). `failed_commit_seq_gap_restart` ist ohne `#[ignore]` grün. `test_crash_kill_durability` ist 50/50 grün. Typisierte `Poisoned`/`DurabilityOutcomeUnknown`.
4. **Lebenszyklus:** Alle Tests aus R0.3a grün. Keine Erasure-Reste außer Legacy-Hinweisen.
5. **Qualität/Panic:** Produktionscode 0 `unwrap`/`expect`/`panic!` (nach Scanner-Fix), Ratchet aktiv.
6. **Messvalidität:** Vollständiger Lauf laut R4.1.
7. **Performance (SPEC §8.3):** Store vs `redb` 1,5×/2,0×/1,0×/1,5×. SIMD trusted und untrusted ≤ 1,2×. Text-Skalierung ≤ 12×. Graph ≤ 6× und ≤ 4 GiB. RAG-Qualität laut R3.1.
8. **Doku:** Alt-Spezifikationen archiviert, keine toten Verweise, Garantiegrenze dokumentiert.

---

## 9. Errata-Vorschläge zu `docs/SPEC.md` (SPEC §10 Nr. 3: Datei:Zeile-Beleg im PR)

| # | Erratum | Begründung |
| --- | --- | --- |
| **E-1** | §6.2/§8.1: Der Guard-Test für „kein Encryption-Feature“ wird auf „kein `legacy-*`-Default, `encryption-at-rest` opt-in“ präzisiert. | K-8: `MFW3` bleibt (D-31). Der Alt-Test widerspricht der Norm. |
| **E-2** | §6.2: „`Wal::replay` erzwingt dichte, streng monotone Seq für `MFW2/3/4`.“ | K-9: Ohne HMAC-Verifier entfällt sonst die Lücken-Erkennung (D-26-Stufe-1). |
| **E-3** | §9/§8.2: Paketzuordnung der Messkette (Runner-Härtung in R0.1) und `competitive_kv` als Zusatzdeckel zur Build-Job-Formel. | Die Runner-Punkte (D-01, Swap-Preflight, Signale) stehen in keinem WP der SPEC. |
| **E-4** | §9/R0.1 und R-9: Die Test-Binary-Konsolidierung erfolgt je Crate im jeweiligen Fach-WP. | Vermeidet einen Mega-PR, `store` zuerst wegen B-02. |
| **E-5** | §5.1/§7.3: `INV-VEC-ZEROIZE-1` aufnehmen („`delete` zeroisiert den Live-Slot sofort; RCU-Topologie hält keine Payload“). | K-12: Die Invariante existiert nur im Code. |
| **E-6** | R-3: `ahash` nur für flüchtige Lookups ohne beobachtbare Reihenfolge, sonst `BTreeMap`. | K-4: Das v3-Delta verwendete `AHashMap`. |
| **E-7** | §8.2: `INV-FSYNC-1`/`E-FSYNC-1` im Anhang A explizit als Alt-ID führen. | Tote Verweise `SPEC §18.4/§12.1` im Code werden bereinigt. |

---

## 10. Risiken und offene Prüfpunkte (alle mit festgelegter Folge)

| Risiko | Folge |
| --- | --- |
| Statusangaben „erledigt“ sind nicht am HEAD gebaut | Jedes Paket beginnt mit S0. Ein roter Befund erzeugt ein Ticket innerhalb des Pakets. |
| `File::try_lock` setzt Rust ≥ 1.89 voraus | S0 in R1.1. Bei fehlender Verfügbarkeit ist die Toolchain-Pin die Ursache, kein Fallback auf Unlink-on-Drop. |
| Löschung in R0.3b kappt `engine`-Abhängigkeiten (`entity_extraction`, `provider`, `explain`) | S0-Grep, Umzug der genutzten Teile vor der Löschung. |
| Wegfall der `crypto`-Module berührt `test_sequence_number_gap_rejected` | R0.2 lässt `IntegrityVerifier` und den Audit-Test unangetastet (K-9). |
| 0.1.0-Format-Cut verwirft Alt-Sekundärindizes | Rebuild-Test ist Abnahme in R1.3. Primärdaten (LSM) bleiben unverändert. |
| Mmap-Rotfälle (R2.3b) sind Fixture- oder Reader-Fehler | S0-Triage. Eine Abschwächung ist verboten. |
| Hardware-Zahlen nur auf 2-vCPU-Hosts vorhanden | Gate-Zahlen gelten erst in R4.1 auf dem Zielhost. |
