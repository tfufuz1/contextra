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

**Module:** `checkpoint.rs`, `clock.rs`, `commit_applier.rs`, `conformance.rs`, `contract_tests.rs`, `embedding.rs`, `env.rs`, `erasure.rs`, `fs.rs`, `gate.rs`, `graph.rs`, `graph_index.rs`, `id_gen.rs`, `index.rs`, `inference.rs`, `lifecycle.rs`, `metrics.rs`, `observability.rs`, `observer.rs`, `policy.rs`, `query_rewriter.rs`, `report_signer.rs`, `reranker.rs`, `rng.rs`, `scanner/`, `seal.rs`, `storage.rs`, `text_index.rs`, `vector_index.rs`, `vfs.rs`

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| `CommitApplier`, `DurableBatch`, `CommitOutcome` | ✔ | ✔ | ✔ | – | `commit_applier.rs` (Vertrag im Trait-Doc, Doc-Test `commit_applier::CommitApplier`, Schritt 1); einzige Impl außerhalb `store`: `NoopCommitApplier` |
| Synchrone Index-Traits | ✔ | ◐ | ◐ | – | `vector_index.rs`, `text_index.rs`, `graph_index.rs` (`D-72`) |
| `EmbeddingProvider` async ohne `tokio` | ✔ | ◐ | ◐ | – | `embedding.rs` |
| Vertragstests in `testkit` | ✔ | ✔ | ✔ | – | `contextra-testkit::contract` (Schritt 2); Suite `tests/support/contract_tests.rs`, Lauf `tests/contract_suite.rs` |
| `Reranker` als `async fn`-Trait (Send, ohne `tokio`) | ✔ | ✔ | ✔ | – | `reranker.rs`; Mock-Test `testkit/tests/reranker_port.rs` (rot vorher: `E0053`) |
| ohne LLM-Ports | ✔ | ✔ | ✔ | – | `query_rewriter.rs`, `report_signer.rs` entfernt (Schritt 3); Arch-Test `wp1_abgeschlossene_entfernungen_bleiben_absent` |

**Bekannte Defekte und Abweichungen:**

- `report_signer.rs` beschreibt signierte Berichte („D-130, F.10“ aus fremdem Namensraum); signierte Löschbeweise sind Nicht-Ziel (`D-61`) (`W-131`).
- Behoben in Schritt 2: Features `conformance`, `contract-tests`, `stage2`, `testkit` entfernt; Vertragsmodule nach `testkit`. `mint_witness_for_testkit` bleibt öffentlich ohne Gate (Konstruktor `LayerWitness::new` ist `pub(crate)`); Abbau offen.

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
| 2 | `F1.3` | `conformance.rs`, `contract_tests.rs`, `seal.rs` nach `contextra-testkit::contract`; Features entfernen | `cargo tree -p contextra -e features | rg contextra-ports/` leer (rot) | Features weg, Tests laufen über `testkit` | M | 60 % |
| 3 | `F1.8` | `query_rewriter.rs`, `report_signer.rs` entfernen | `tests/arch` `wp1_abgeschlossene_entfernungen_bleiben_absent` um beide Dateien erweitern (rot) | Dateien weg, Workspace baut | S | 100 % |
| 4 | `F3.3` | `Reranker` als `async fn`-Trait | Compile-Test mit Mock in `testkit` (rot: Signatur alt) | `infer-http` implementiert ihn | S | 0 % |

## 11. Teststrategie

- Vertragstests je Port in `contextra-testkit`, ausgeführt gegen jede Implementierung.
- Doc-Tests für `CommitApplier`.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| Ring-0 ohne `tokio` | `tests/arch` `ring_regeln_gelten` | 0 Verstöße | ✔ |
| Test-Features nicht im Release-Baum | `cargo tree -p contextra -e features`, Features `testkit`/`stage2`/`contract-tests`/`conformance` | 0 | ✔ (Schritt 2) |
| Keine Test-Features, Vertragsmodule in `testkit` | `tests/arch` `ports_ohne_testfeatures_und_vertragsmodule` | 0 Verstöße | ✔ (rot vorher: Feature-Abschnitt vorhanden) |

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
| `contextra-engine` | `Reranker` nicht mehr dyn-kompatibel: `hybrid_search_reranked` nimmt `Option<&dyn Reranker>` und bricht ab Schritt 4. Umstellung auf generisches `R: Reranker` offen | `crates/contextra-engine/PLAN.md` (kein Schritt dafür vorhanden, offen) |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-127 |
| 09.12.2026 | `3a055b970` | Schritt 1 (`V3E`): Vertrag von `CommitApplier` im Trait-Doc (Reihenfolge, Totalität, Idempotenz, Zweck `freeze_at`) mit ausführbarem Doc-Test. Rot vorher: 0 Doc-Tests (`--doc commit_applier`). Der Doc-Test heißt laut rustdoc `commit_applier::CommitApplier`, nicht `commit_applier_contract`. Partner-Gegenstück: `engine` Schritt 2 (offen) | D-127, D-90, D-72 |
| 09.12.2026 | `8ae72cdfd` | Schritt 2 (`F1.3`): `conformance.rs`, `contract_tests.rs`, `seal.rs` nach `contextra-testkit::contract`; Features entfernt; `[features]` leer. `contract_tests.rs` als Testcode nach `testkit/tests/support/` (Lib-Gate `-F` hätte 40 Testassertions gezählt). Rot vorher: Arch-Test `ports_ohne_testfeatures_und_vertragsmodule` (Feature-Abschnitt vorhanden). Abweichung: Plan-Gate `rg 'contextra-ports/'` war wirkungslos (Pfad ohne Schrägstrich). Partner: `testkit` Schritt 3 teilweise (Module übernommen, Lauf gegen Testkit-Doppel grün; Lauf gegen Store offen) | D-127, I-PORT-3 |
| 09.12.2026 | `16149e7b2` | Schritt 3 (`F1.8`): `query_rewriter.rs` und `report_signer.rs` aus `ports` entfernt. Gegenstücke in Nutzern entfernt: `contextra-infer-http` (`query_rewriter.rs`, Test), `contextra` (`query_rewriter.rs`, Test, Re-Export `LlmQueryRewriter`). Rot vorher: Arch-Test mit beiden Pfaden auf der Entfernungsliste (`query_rewriter.rs darf nicht existieren`). `API.md` (generiert) noch mit altem Eintrag, Regeneration offen | D-127, D-141 |
| 09.12.2026 | `ports-s4` | Schritt 4 (`F3.3`): `Reranker` als `async fn`-Trait (`rerank(&self, query, docs: &[&str]) -> Result<Vec<f32>, ContextraError>`, Future `Send`). `record_implicit_feedback` und `rerank_deadline_ms` entfernt (keine Nutzer außer Konformanz-Prüfung; Zeitlimit SPEC §11 beim Aufrufer). Dyn-Assertion entfernt. Rot vorher: `E0053` im Mock-Test `testkit/tests/reranker_port.rs`. Bruch in `contextra-engine` (8 Fehler) bewusst offen, siehe §14 und `docs/fehlerinventar.md` `PT-01`. `infer-http` implementiert den Port noch nicht (eigener Schritt 4) | D-127, SPEC §11 |
