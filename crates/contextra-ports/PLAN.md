<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-ports`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-ports` (`crates/contextra-ports`) |
| Ring/Klasse | 0 / B (Fundament mit Trait-Vertrag) |
| Disposition | umbauen (`D-127`) |
| Stand | 08.12.2026, `HEAD ec076072c` |
| Reifegrad | breit, viele ungenutzte Ports |
| Entscheidungen | D-127, D-72, D-79, D-125 |
| Befunde | `W-48` |
| SPEC | §3.1, §6.5 |

## 2. Zweck und Abgrenzung

Schnittstellen (Traits) zwischen Ringen: Zeit (`Clock`), Zufall (`Rng`), Dateisystem (`Vfs`), Speicher (`StorageEngine`), Commit-Anwendung (`CommitApplier`), Embedding (`EmbeddingProvider`), Rerank (`Reranker`), Löschbeobachter (`observer::ErasureObserver`). Ein Trait ist hier, wenn mindestens zwei Crates ihn brauchen oder er einen Ring entkoppelt.

**Nicht Aufgabe dieses Crates:**

- Vertragstests und Mocks (gehören nach `contextra-testkit`)
- LLM-Ports (`query_rewriter.rs`, `report_signer.rs`): entfallen
- Laufzeit-Typen von `tokio`

## 3. Ist-Stand

Zählung am HEAD (`rg --files -t rust`, `wc -l`, `rg -c 'pub fn'`): **36** Rust-Dateien, **7657** Zeilen gesamt, davon **6801** unter `src/`, **71** `pub fn`. 1 Testdatei, kein Bench, kein Fuzz.

**Module:** `checkpoint.rs`, `clock.rs`, `commit_applier.rs`, `embedding.rs`, `env.rs`, `erasure.rs`, `fs.rs`, `gate.rs`, `graph.rs`, `graph_index.rs`, `id_gen.rs`, `index.rs`, `inference.rs`, `lifecycle.rs`, `metrics.rs`, `observability.rs`, `observer.rs`, `policy.rs`, `query_rewriter.rs`, `report_signer.rs`, `reranker.rs`, `rng.rs`, `scanner/`, `storage.rs`, `text_index.rs`, `vector_index.rs`, `vfs.rs`

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| `CommitApplier`, `DurableBatch`, `CommitOutcome` | ✔ | ✔ | ✔ | – | `commit_applier.rs` (Vertrag im Trait-Doc, Doc-Test `commit_applier::CommitApplier`, Schritt 1); einzige Impl außerhalb `store`: `NoopCommitApplier` |
| Synchrone Index-Traits | ✔ | ◐ | ◐ | – | `vector_index.rs`, `text_index.rs`, `graph_index.rs` (`D-72`) |
| `EmbeddingProvider` async ohne `tokio` | ✔ | ◐ | ◐ | – | `embedding.rs` |
| Vertragstests in `testkit` | ✔ | ✔ | ✔ | – | Schritt 2: `testkit::contract::{conformance, seal}`; kein `[features]` mehr (`tests/arch` `ports_ohne_testfeatures_und_vertragsmodule`) |
| ohne LLM-Ports | ✔ | ✗ | – | – | `query_rewriter.rs`, `report_signer.rs` vorhanden |

**Bekannte Defekte und Abweichungen:**

- `report_signer.rs` beschreibt signierte Berichte („D-130, F.10“ aus fremdem Namensraum); signierte Löschbeweise sind Nicht-Ziel (`D-61`) (`W-131`).
- Features `conformance`, `contract-tests`, `stage2`, `testkit` machen Testcode im Ring-0-Crate schaltbar.

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | `types` | `types` | – |
| Nutzer | fast alle Crates | unverändert | – |

**Externe Abhängigkeiten:** nur `async-trait`-frei (native `async fn` in Traits, Rust 1.75+), keine Laufzeit.

## 5. Zielarchitektur

Port-Regeln: (1) Speicher- und Index-Ports synchron (`D-72`), Aufruf aus `rayon` oder eigenem Thread; (2) Netz-Ports `async fn`, laufzeitneutral; (3) kein Port ohne zwei Nutzer oder Ringgrenze.

```rust
pub trait CommitApplier: Send + Sync {
    /// Total auf validierten Frames (D-90); Fehler nur bei Invariantenbruch.
    fn apply_batch(&self, batch: &DurableBatch) -> Result<(), ApplyInvariantViolation>;
    /// Eingefrorene Sichten für den Flush (D-80).
    fn freeze_at(&self, seq: CommitSeq) -> Result<FrozenViews, ContextraError>;
}
pub trait Reranker: Send + Sync {
    async fn rerank(&self, query: &str, docs: &[&str]) -> Result<Vec<f32>, ContextraError>;
}
```

## 6. Datenformate und Persistenz

Keine Plattenformate. `DurableBatch` ist die In-Memory-Sicht eines `MFW5`-Frames; das Byteformat gehört `store` (`D-111`).

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| EIO/ENOSPC | nicht im Port; Implementierer melden `ContextraError` | – |
| `apply_batch` scheitert | `ApplyInvariantViolation` ⇒ Store vergiftet (`WalApplyFailed`, `D-90`) | `T-APPLY-1` (`store`) |
| Abbruch eines `async`-Ports | darf keinen halben Zustand hinterlassen; Provider sind zustandslos | `E2E-2` |

## 8. Invarianten und Garantiegrenzen

1. **I-PORT-1** Kein Port hängt von `tokio` ab (`tests/arch` Ring-0-Regel).
2. **I-PORT-2** `apply_batch` ist für denselben Frame idempotent beim Replay.
3. **I-PORT-3** Kein Feature dieses Crates erscheint im Release-Baum von `contextra`.

## 9. Öffentliche API

Ziel: Traits und ihre Datentypen; ≤ 50 `pub fn` (HEAD 71). Entfallen: `QueryRewriter`, `ReportSigner`, Vertrags-Module.

## 10. Umsetzungsschritte

Ein Schritt = ein PR. Der Test des Schritts wird zuerst geschrieben und ist rot aus dem genannten Grund; danach die einfachste korrekte Umsetzung. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. „Rückbau“ = Anteil gelöschter Zeilen.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `V3E` | Doku-Vertrag von `CommitApplier` präzisieren (Reihenfolge, Idempotenz beim Replay) | Doc-Test `commit_applier_contract` (rot: fehlt) | Doc-Test grün | S | 0 % |
| 2 | `F1.3` | `conformance.rs`, `contract_tests.rs`, `seal.rs` nach `contextra-testkit::contract`; Features entfernen | `cargo tree -p contextra -e features | rg contextra-ports/` leer (rot) | Features weg, Tests laufen über `testkit` | M | 100 % (`19d03dde0`) |
| 3 | `F1.8` | `query_rewriter.rs`, `report_signer.rs` entfernen | `tests/arch` `wp1_abgeschlossene_entfernungen_bleiben_absent` um beide Dateien erweitern (rot) | Dateien weg, Workspace baut | S | 100 % |
| 4 | `F3.3` | `Reranker` als `async fn`-Trait | Compile-Test mit Mock in `testkit` (rot: Signatur alt) | `infer-http` implementiert ihn | S | 0 % |

## 11. Teststrategie

- Vertragstests je Port in `contextra-testkit`, ausgeführt gegen jede Implementierung.
- Doc-Tests für `CommitApplier`.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| Ring-0 ohne `tokio` | `tests/arch` `ring_regeln_gelten` | 0 Verstöße | ✔ |
| Test-Features nicht im Release-Baum | CI-Prüfung `cargo tree` | 0 | ✔ (Schritt 2) |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| Vertragstests in `testkit` erzeugen Zyklus | Build rot | `testkit` hängt nur an `ports`, nicht umgekehrt (dev-dependency) |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-engine` | Vertrag `CommitApplier` präzisiert (ports Schritt 1) | `crates/contextra-engine/PLAN.md` §14 |
| `contextra-store` | `CommitApplier` wird vom Applier-Task gerufen | `crates/contextra-store/PLAN.md` §14 |
| `contextra-testkit` | gibt sie ab (ports Schritt 2) | `crates/contextra-testkit/PLAN.md` §14 |
| `contextra-infer-http` | `Reranker`-Trait (ports Schritt 4) | `crates/contextra-infer-http/PLAN.md` §14 |
| `contextra-graph` | ✔ `GraphCollectionMutation`, `CommunityResolver`, `path_rag_at` entfernt (graph `G2`); ✔ `GraphIndex` synchron und nur lesend (graph `G4`); ✔ `SourceScope` (`AllSources`, `AllowedSources`) statt `seq_no` (graph `G5`) | `crates/contextra-graph/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-127 |
| 09.12.2026 | `3a055b970` | Schritt 1 (`V3E`): Vertrag von `CommitApplier` im Trait-Doc (Reihenfolge, Totalität, Idempotenz, Zweck `freeze_at`) mit ausführbarem Doc-Test. Rot vorher: 0 Doc-Tests (`--doc commit_applier`). Der Doc-Test heißt laut rustdoc `commit_applier::CommitApplier`, nicht `commit_applier_contract`. Partner-Gegenstück: `engine` Schritt 2 (offen) | D-127, D-90, D-72 |
| 09.12.2026 | `plan/crypto-s6` | `Vfs::write_atomic_private` neu (Standard: `Io(Unsupported)`, fail-closed); `Arc<T>` leitet weiter | D-123 |
| 09.12.2026 | `plan/store-s2` | Gegenstück `store` Schritt 2 (`V3E`): `CommitApplier::apply_batch`/`freeze_at` im Store-Pfad über `vectors_survive_close_reopen` und `two_collections_keep_both_hnsw` belegt | D-127, ST-02, ST-13 |
| 10.12.2026 | `store WPS-03` | `CommitApplier::restore(&FrozenViews)` ohne Default (E-5); `NoopCommitApplier` ausdrücklich ohne Wirkung; Doku-Beispiel ergänzt | E-5, SB-01 |
| 10.12.2026 | `HEAD` | Gegenstück graph `G5`: `GraphIndex` liest über `&dyn SourceScope` statt `seq_no`; `AllowedSources` lässt Kanten ohne Herkunft nicht zu | D-150 |
| 10.12.2026 | `HEAD` | Schritt 2 (`F1.3`): `conformance.rs`, `seal.rs` nach `contextra-testkit::contract`; Features `conformance`, `contract-tests`, `testkit`, `stage2` entfernt; `mint_witness_for_testkit` entfernt (Testkit prägt über `LayerScanner::scan`, INV-WITNESS-MINT-1 ohne Ausnahme). `contract_tests.rs` nicht übernommen: kein Aufrufer, hinter dem Feature nicht kompilierbar, doppelt zu `testkit::conformance::run_*_suite`. `conformance::assert_visitor_methods` entfällt (prüfte serde, keinen Port). Rot vorher: `ports_ohne_testfeatures_und_vertragsmodule` und `d109_kein_sync_all_ausserhalb_sys` (B-9). | D-127, R-12 |
