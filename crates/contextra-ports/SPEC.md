# SPEC.md — `contextra-ports` (interne Architektur & Entscheidungen)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.2, HEAD `7e17f1b58`).
> Externe Grenze: `API.md` · Arbeitspakete: `PLAN.md` · Live-Status: `STATUS.md` · Regeln: `AGENTS.md`.

## 1. Architekturentscheidungen (`DEC-xx`)
- **DEC-01 Rückbau `LicenseGate` & `FeatureRing` (`D-31`, `R0.2`).** *Problem:* `ports/src/license.rs` (`FeatureRing::Sovereign`, `AuthorizedRing`, `LicenseGate`) und Lizenz-Checks in `plugin.rs` verursachen den Live-Bug, dass `PerformanceProfile::Compliance` ohne Aktivierung fehlschlägt (`docs/SPEC.md` §3.2 Nr. 5). → *Entscheidung:* `license.rs` und Lizenz-Checks in `plugin.rs` sowie `policy::LicenseGate` entfernen; `VectorDeleteMode` bleibt in `vector_index.rs` (kein Verlust).
- **DEC-02 Zero-Copy-`StorageEngine` (`S-05`, `R2.2`).** *Problem:* `StorageEngine::scan`, `scan_bounded`, `scan_prefix`, `scan_prefix_bounded`, `scan_prefix_at` und `scan_prefix_tracked` geben `Vec<(Vec<u8>, Vec<u8>)>` zurück und erzwingen 1.000 Heap-Kopien je 500er-Scan (`range_scan` 3,15× `redb`). → *Entscheidung:* Umstellung auf `Vec<(Bytes, Bytes)>` (koordiniert mit `contextra-store` `WP-R2`, `contextra-engine`, `contextra-testkit`).
- **DEC-03 `Vfs` & `DirSyncUnavailable` (`R-4`, `R1.1`).** *Entscheidung:* `Vfs::sync_dir` darf auf Plattformen ohne Verzeichnis-Sync (Windows Tier 2) kein stilles `Ok(())` liefern, sondern propagiert typisiertes `DurabilityError::DirSyncUnavailable` (bzw. entsprechende `ContextraError`-Variante).
- **DEC-04 Entschlackung der Erasure-/Scanner-Ports (`D-34` Rev. 6, `R0.3a`).** *Entscheidung:* `ErasureKernel`, `ErasureLayer`, `ReadGate` und `LayerScanner` (auf `ResolvedScope`) bleiben für den schlanken Löschkern erhalten. Entfernt werden `src/ledger.rs` (`LedgerSink`, `LedgerAnchor`) sowie die veralteten `Purger`/`ScanTarget`-Altpfade (`D-19`).
- **DEC-05 Deterministische Ports (`R-3`).** `Clock`, `Rng` und `IdGen` sind die einzigen zulässigen Quellen für Zeit, Zufall und IDs in Ring 0–3.

## 2. Modul- & Abhängigkeitsgraph
- **Schichten:** `lib.rs` (Re-Exports + `BoxFuture`/`BoxStream`) → `env`/`clock`/`rng`/`id_gen`/`metrics`, `fs`/`vfs`, `storage`, `index` (`vector_index`, `text_index`, `graph`, `graph_index`), `inference` (`embedding`, `reranker`, `query_rewriter`), `checkpoint`, `lifecycle`, `observability`, `conformance`.
- **Verbotene Abhängigkeiten:** Keine Abhängigkeit auf `tokio`, `contextra-sys`, `contextra-store` oder höhere Ringe; `#![forbid(unsafe_code)]`.

## 3. Concurrency- & Trait-Vertrag
- Alle Port-Traits sind `Send + Sync + 'static` und `dyn`-kompatibel (`BoxFuture`/`BoxStream`).
- Default-Methoden (`get_tracked`, `scan_prefix_tracked`) müssen klar dokumentieren, dass sie untracked sind, und dürfen in SSI-Implementierungen (`LsmStorage`) nicht stumm übersprungen werden (`S-05`).
