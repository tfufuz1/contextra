<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-ports`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-ports` (`crates/contextra-ports`) |
| Ring/Klasse | 0 / B (Fundament mit Trait-Vertrag) |
| Disposition | umbauen (`D-127`) |
| Stand | 11.12.2026, `HEAD dd639cc` (Revision 2, ersetzt die Fassung vom 08.12.2026) |
| Reifegrad | breit; `CommitApplier` fertig, **Index-Traits noch im alten async/`TxId`-Modell**, `StorageEngine` trägt noch die komplette Schreib-API |
| Entscheidungen | D-127, D-72, D-79, D-90, D-118, D-125, D-151 (offen, RF-1) |
| Befunde | `W-48`, `W-131`, Wurzel `G-2`, `RP-1`, `RP-6`, `RP-9`, `P8.1` |
| SPEC | §3.1, §6.5, §6.9 |

## 2. Zweck und Abgrenzung

Schnittstellen (Traits) zwischen Ringen: Zeit (`Clock`), Zufall (`Rng`), Dateisystem (`Vfs`, `VfsFile`), Speicher (`StorageEngine`), Commit-Anwendung (`CommitApplier`), Indexe (`VectorIndex`, `TextIndex`, `GraphIndex`, `SourceScope`), Embedding (`EmbeddingProvider`), Rerank (`Reranker`), Löschkette (`erasure.rs`, `scanner/`, `observer`, `gate`). Ein Trait ist hier, wenn mindestens zwei Crates ihn brauchen oder er einen Ring entkoppelt (Port-Regel 3).

**Nicht Aufgabe dieses Crates:**

- Vertragstests und Mocks (liegen in `contextra-testkit`)
- LLM-Ports `QueryRewriter`, `ReportSigner` (entfernt, Schritt 3)
- Laufzeit-Typen von `tokio`
- Implementierungen außer `NoopCommitApplier` und der Blanket-Impls für `Arc<T>`

## 3. Ist-Stand

Zählung am HEAD `dd639cc`: **30** Dateien unter `src/`, **5 360** Zeilen `src`, **649** Zeilen `tests/` (1 Testdatei `erasure_ports.rs`), **37** `pub fn` (Zielwert der Fassung vom 08.12. „≤ 50“ ist erreicht), kein Bench, kein Fuzz. 80 Treffer für `BoxFuture`/`async_trait`/`async fn`.

**Größte Module:** `erasure.rs` (778), `vfs.rs` (470), `commit_applier.rs` (423), `vector_index.rs` (387), `metrics.rs` (335), `storage.rs` (301), `text_index.rs` (267), `embedding.rs` (255), `scanner/mod.rs` (246).

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| `CommitApplier` (`apply_batch`, `freeze_at`, `freeze_delta`, `restore`), `DurableBatch`, `CommitOutcome` | ✔ | ✔ | ✔ | – | `commit_applier.rs`; Doc-Test; `NoopCommitApplier` ohne Wirkung; `restore` ohne Default (E-5) |
| Vertragstests in `testkit` | ✔ | ✔ | ✔ | – | Features entfernt; Arch-Test `ports_ohne_testfeatures_und_vertragsmodule` |
| `GraphIndex` synchron, nur lesend, `SourceScope` | ✔ | ✔ | ✔ | – | `graph_index.rs` (173); graph `G4`/`G5` |
| `VectorIndex`/`TextIndex` synchron (`D-72`) | ✔ | ✗ | – | – | **beide `async fn` (AFIT)** mit `TxId`, `commit`, `rollback`, `rollback_to_tx`, `last_tx_id`, `search_at`; widerspricht `D-72`, `D-68` (I-7: kein eigenes Versionsprotokoll) |
| `StorageEngine` nur lesend | ✔ | ✗ | – | – | 27 Methoden, darunter `put`, `put_batch`, `delete_*`, `commit`, `rollback`, `rollback_to_tx`, `last_tx_id`, `pin_checkpoint`, `supports_ssi_tracking`, `get_tracked` (SSI entfiel mit `D-83`) |
| `BackupSource` (`begin_backup` → `BackupSet` mit `BackupLease`), synchron | ✔ | ✔ | ✔ | – | `backup.rs`; Konformanz `testkit/tests/backup_source_contract.rs` mit Attrappe; Store-Implementierung offen (checkpoint Schritt 4) |
| `Reranker` | ✔ | ✔ | ◐ | – | `reranker.rs` (32), `BoxFuture`-Signatur (dyn-kompatibel) |
| ohne LLM-Ports | ✔ | ✔ | ✔ | – | Schritt 3: Dateien entfernt; `tests/arch` `wp1_abgeschlossene_entfernungen_bleiben_absent` |
| `Vfs::write_atomic[_private]`, `sync_dir` | ✔ | ✔ | ◐ | – | `vfs.rs:243/255/378`; Durable-Semantik liegt in `store`/`sys` (Wurzel `RP-8`) |
| Abhängigkeiten ohne Ballast | ✔ | ✔ | ✔ | – | Schritt 4: `ahash` entfernt; `cargo rustc -p contextra-ports --lib -- -D unused_crate_dependencies` grün |

**Bekannte Defekte und Abweichungen:**

- **`VectorIndex`/`TextIndex` sind das alte Transaktionsmodell.** `InvertedIndex` (`text`) und `HnswIndex`-Adapter, drei Testkit-Attrappen und ein Engine-Testmock implementieren sie. Die Engine nutzt sie **nicht** mehr (Signale laufen über `EngineApplier`, Wurzel §3.2). Ein neuer Trait-Entwurf ohne `TxId` ist Voraussetzung für den Anschluss in Wurzel `P8.4`.
- `StorageEngine` mischt Lese- und Schreib-API. Solange `text`, `graph`, `checkpoint` und `tenant_codec` schreiben, bleibt sie; Aufteilung ist Wurzel `RP-9`.
- Doku-Typo der Fassung 08.12.: `Reranker` ist **nicht** `async fn`, sondern `BoxFuture`. Das ist Absicht (dyn-Kompatibilität), Schritt 4 entfällt in der alten Form.

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | `contextra-types` | `contextra-types` | – |
| extern | `blake3`, `futures-util`, `bytes`, `serde`, `serde_json`, `thiserror` | unverändert | Wurzel `RP-1` (Lint `unused_crate_dependencies`) |
| dev | `proptest`, `tokio` (`rt`, `macros`) | wie heute | `tokio` nur als dev-Abhängigkeit, I-PORT-1 |
| Nutzer | fast alle Crates | unverändert | – |

`capabilities.toml`: `may_depend_on = ['contextra-types']` (Rückfrage nötig, falls sich das ändert; CLAUDE.md).

## 5. Zielarchitektur

Port-Regeln: (1) Speicher- und Index-Ports synchron (`D-72`), Aufruf aus `rayon` oder eigenem Thread; (2) Netz-Ports (`EmbeddingProvider`, `Reranker`) asynchron, dyn-kompatibel über `BoxFuture`, laufzeitneutral; (3) kein Port ohne zwei Nutzer oder Ringgrenze; (4) kein Port trägt ein eigenes Versions- oder Tombstone-Protokoll (I-7).

```rust
pub trait CommitApplier: Send + Sync {
    /// Total auf validierten Frames (D-90); Fehler nur bei Invariantenbruch.
    fn apply_batch(&self, batch: &DurableBatch) -> Result<(), ApplyInvariantViolation>;
    fn freeze_at(&self, seq: CommitSeq) -> Result<FrozenViews>;
    fn freeze_delta(&self, since: CommitSeq, seq: CommitSeq) -> Result<FrozenViews>;
    fn restore(&self, views: &FrozenViews) -> Result<()>;
}

/// Ziel (P8.1, D-72): synchron, ohne TxId; Sichtbarkeit kommt aus dem QueryScope.
pub trait VectorIndex: Send + Sync + 'static {
    fn search(&self, query: &[f32], k: usize, allowed: &SlotBitmapView<'_>) -> Result<Vec<ScoredSlot>>;
    fn stats(&self) -> VectorIndexStats;
    // Schreiben nur über CommitApplier (apply_batch); kein insert/commit/rollback im Trait.
}
pub trait TextIndex: Send + Sync + 'static {
    fn search(&self, query: &TextQuery, allowed: &SlotBitmapView<'_>) -> Result<Vec<ScoredSlot>>; // Statistik über `allowed` (D-100)
    fn stats(&self) -> TextIndexStats;
}
```

`SlotBitmapView`, `ScoredSlot`, `TextQuery` sind **Arbeitstitel** der Wurzel-Phase `P8.1`; die endgültigen Namen legt die Engine-PLAN-Revision zusammen mit `vector`/`text` fest. Ein Typ wandert nur nach `ports`, wenn mindestens zwei Crates ihn brauchen.

`StorageEngine` Ziel: `get`, `get_at_seq`, `multi_get_at`, `scan*`, `flush`, `stats`, `last_seq_no`. Die Schreibmethoden entfallen mit Wurzel `RP-9`.

## 6. Datenformate und Persistenz

Keine Plattenformate. `DurableBatch` ist die In-Memory-Sicht eines `MFW5`-Frames; das Byteformat gehört `store` (`D-111`). `FrozenViews` ist In-Memory; die Byte-Darstellung (`CSG2`) gehört `store`.

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| EIO/ENOSPC | nicht im Port; Implementierer melden `ContextraError` | – |
| `apply_batch` scheitert | `ApplyInvariantViolation` ⇒ Store vergiftet (`WalApplyFailed`, `D-90`) | `T-APPLY-1` (`store`) |
| `apply_batch` mit `seq ≤ applied_seq` | No-op, `Ok` (I-3 der Wurzel) | `replay_is_idempotent` (`engine`) |
| Lücke in der Sequenz | `ApplyInvariantViolation` | `apply_gap_is_invariant_violation` (`engine`) |
| Abbruch eines `async`-Ports | darf keinen halben Zustand hinterlassen; Provider sind zustandslos | `E2E-2` |
| `Vfs::write_atomic_private` ohne Override | `Io(Unsupported)`, fail-closed | `vfs`-Test |

## 8. Invarianten und Garantiegrenzen

1. **I-PORT-1** Kein Port hängt von `tokio` ab (`tests/arch` Ring-0-Regel).
2. **I-PORT-2** `apply_batch` ist für denselben Frame idempotent beim Replay.
3. **I-PORT-3** Kein Feature dieses Crates erscheint im Release-Baum von `contextra` (heute: keine Features).
4. **I-PORT-4** Index-Ports führen keine eigenen Tombstones, Versionsprotokolle oder `TxId` (I-7).
5. **I-PORT-5** `StorageEngine` bietet nach `RP-9` keine Schreibmethode.
6. **I-PORT-6** `EmbeddingProvider` und `Reranker` sind dyn-kompatibel.

## 9. Öffentliche API

Ziel: Traits und ihre Datentypen; ≤ 50 `pub fn` (HEAD 37, erreicht, Zähltest sichert das). Entfallen (offen): `TxId`-Methoden der Index-Traits, Schreibmethoden von `StorageEngine`, `supports_ssi_tracking`, `*_tracked`. `API.md` ist generiert (Rang 6).

## 10. Umsetzungsschritte

### Vorrang: Rev. 14 (Produktspezifikation, 13.12.2026)

Diese Schritte gehen den übrigen Schritten in §10 vor (`D-168`, SPEC §11). Test zuerst. Status: alle offen.

- **Phase 0.** Schritte 6–8 (Index-Traits, `StorageEngine`-Teilung, Reranker) ruhen, soweit Phase 2 keine Trait-Änderung für den Textpfad erzwingt (`D-156`).

Ein Schritt = ein PR, direkt auf `main`. Test zuerst, rot aus dem genannten Grund. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `V3E` | ✔ Doku-Vertrag `CommitApplier` | Doc-Test `commit_applier::CommitApplier` | erledigt | S | 0 % |
| 2 | `F1.3` | ✔ Vertragstests und Features nach `testkit` | `ports_ohne_testfeatures_und_vertragsmodule` | erledigt (`19d03dde0`) | M | 100 % |
| 3 | `F1.8` | ✔ `query_rewriter.rs`, `report_signer.rs` und ihre Re-Exporte (`lib.rs`, `inference.rs`, `prelude`) entfernen | `tests/arch` `wp1_abgeschlossene_entfernungen_bleiben_absent` um beide Dateien erweitern (rot: Dateien vorhanden) | erledigt | S | 100 % (176 Zeilen) |
| 4 | `RP-1` | ✔ `ahash` aus `[dependencies]` entfernen | `RUSTFLAGS="-D unused_crate_dependencies" cargo check -p contextra-ports --lib` (rot: `ahash`) | erledigt; Prüfung per `cargo rustc … -- -D unused_crate_dependencies`, da `RUSTFLAGS` auch Abhängigkeiten trifft | S | 0 % |
| 5 | `F1.5` | ✔ `ConfigFingerprint` aus `LlmTextGeneratorStreaming::generate_stream` gelöst (Rev. 2 nannte irrtümlich `EmbeddingProvider`); Re-Export entfernt | `tests/arch` `f15_ports_ohne_config_fingerprint` | erledigt; `ports`, `testkit`, `infer-http` bauen ohne den Typ | S | – |
| 6 | `P8.1` | `VectorIndex` und `TextIndex` synchron und ohne `TxId`/`commit`/`rollback`/`last_tx_id` neu schneiden; `GraphIndex` bleibt. **Vorbedingung:** Engine-PLAN legt Typen fest; Rückfrage RF-10 beantwortet | Arch-Test: kein `async fn`, kein `TxId` in `vector_index.rs`/`text_index.rs`, kein `block_on` (rot: vorhanden) | `testkit`, `vector`, `text` angepasst; alte Methoden gelöscht | L | ~40 % von 654 Zeilen |
| 7 | `RP-9` | `StorageEngine` aufteilen: Lese-API bleibt, Schreib-API und `*_tracked`/`supports_ssi_tracking` entfallen. **Vorbedingungen:** `text` schreibt über den Applier (`F2.4`), `graph` hinter Feature, `checkpoint` liest nur, Attrappen zusammengeführt (`RP-6`) | Arch-Zähler „Aufrufer von `put`/`commit` außerhalb `store`/`testkit` = 0“ (rot: Aufrufer in `text`, `checkpoint`, `graph`) | `StorageEngine` ohne Schreibmethoden | L | ≥ 120 Zeilen |
| 8 | `F3.3` | `Reranker` bleibt `BoxFuture`; Mock-Compile-Test in `testkit` | Compile-Test (rot: Mock fehlt) | `infer-http` implementiert ihn (Partner-Plan) | S | 0 % |

**Reihenfolge:** 3, 4, 5 erledigt; 6 in Wurzel-Phase `P8.1` (nach `V1`, `F2.4`, `F3.4`); 7 nach `P8.4` (Wurzel §8.1); 8 mit `infer-http`.

## 11. Teststrategie

- Vertragstests je Port in `contextra-testkit`, ausgeführt gegen jede Implementierung (`conformance`).
- Doc-Test für `CommitApplier`.
- Arch-Tests: keine `tokio`-Kante, keine Features, keine Schreibmethoden in `StorageEngine` (nach Schritt 7), kein `async fn` in Index-Traits (nach Schritt 6).
- `erasure_ports.rs` (649 Zeilen) bleibt.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| Ring-0 ohne `tokio` | `tests/arch` `ring_regeln_gelten` | 0 Verstöße | ✔ |
| Test-Features nicht im Release-Baum | CI-Prüfung `cargo tree` | 0 | ✔ |
| Ungenutzte Abhängigkeiten | `cargo rustc -p contextra-ports --lib -- -D unused_crate_dependencies` | Liste leer | ✔ |
| LLM-Ports entfernt | `tests/arch` | Dateien absent | ✔ |
| Index-Traits synchron | `tests/arch` | kein `async`, kein `TxId` | rot bis Schritt 6 |
| `pub fn` | Zähltest | ≤ 50 | ✔ (37) |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| Neuschnitt der Index-Traits ohne feste Engine-Typen | zweiter Umbau | Schritt 6 erst nach Engine-PLAN `P8.4`-Teilplan |
| Vertragstests in `testkit` erzeugen Zyklus | Build rot | `testkit` hängt nur an `ports`/`types`, nicht umgekehrt |
| Schreib-API zu früh entfernt | `text`/`checkpoint` brechen | Schritt 7 nur nach Aufrufer-Zähler 0 |
| `BoxFuture` ist ein Allokationsaufwand je Aufruf | Latenz im Hot Path | `StorageEngine`-Lese-API nur außerhalb des Abfrage-Hot-Paths (Applier und QueryScope arbeiten im Speicher); messen vor Änderung (`D-117`) |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-types` | ✔ `ports` nutzt `ConfigFingerprint` nicht mehr (Schritt 5); Löschen des Typs bleibt `types` Schritt 6 | `crates/contextra-types/PLAN.md` §14 |
| `contextra-engine` | Index-Trait-Typen (Schritt 6), `CommitApplier` | `crates/contextra-engine/PLAN.md` §14 |
| `contextra-store` | ruft `CommitApplier`; verliert Schreib-API des Ports (Schritt 7) | `crates/contextra-store/PLAN.md` §14 |
| `contextra-testkit` | Attrappen und Konformanz folgen dem Neuschnitt (Schritt 6, 7) | `crates/contextra-testkit/PLAN.md` §14 |
| `contextra-vector` | implementiert den neuen `VectorIndex` (Schritt 6) | `crates/contextra-vector/PLAN.md` §14 |
| `contextra-text` | implementiert den neuen synchronen `TextIndex` (Schritt 6) | `crates/contextra-text/PLAN.md` §14 |
| `contextra-infer-http` | `EmbeddingProvider`, `Reranker` | `crates/contextra-infer-http/PLAN.md` §14 |
| `contextra-graph` | ✔ `SourceScope`, `GraphIndex` synchron | `crates/contextra-graph/PLAN.md` §14 |
| `contextra-checkpoint` | schreibt seit checkpoint-Schritt 3 (11.12.2026) nicht mehr über `StorageEngine` (Aufrufer von `put`/`commit`, `rollback_to_tx`, `CheckpointCoordinator` dort 0); ✔ `BackupSource` im Port, synchron (Port-Regel 1) statt `BoxFuture` wie im checkpoint-Entwurf; Store-Implementierung über `file_leases()` offen | `crates/contextra-checkpoint/PLAN.md` §14 |
| `contextra-crypto` | nutzt `Vfs::write_atomic_private` (fail-closed ohne Override, `D-123`) | `crates/contextra-crypto/PLAN.md` §14 |
| `contextra-arch-tests` | Arch-Gates aus Schritt 3 und 5 (✔), 6, 7 | `tests/arch/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-127 |
| 09.12.2026 | `3a055b970` | Schritt 1 (`V3E`): Vertrag von `CommitApplier` im Trait-Doc mit Doc-Test | D-127, D-90, D-72 |
| 09.12.2026 | `plan/crypto-s6` | `Vfs::write_atomic_private` neu (fail-closed); `Arc<T>` leitet weiter | D-123 |
| 09.12.2026 | `plan/store-s2` | `apply_batch`/`freeze_at` im Store-Pfad belegt | D-127, ST-02, ST-13 |
| 10.12.2026 | `store WPS-03` | `CommitApplier::restore(&FrozenViews)` ohne Default; `NoopCommitApplier` ohne Wirkung | E-5, SB-01 |
| 10.12.2026 | `HEAD` | Gegenstück graph `G5`: `GraphIndex` über `&dyn SourceScope` | D-150 |
| 10.12.2026 | `HEAD` | Schritt 2 (`F1.3`): Vertragsmodule und Features nach `testkit`; `mint_witness_for_testkit` entfernt | D-127, R-12 |
| 11.12.2026 | `dd639cc` | **Revision 2:** Ist-Stand neu gezählt (37 `pub fn`, Zielwert erreicht); `VectorIndex`/`TextIndex` als noch asynchron mit `TxId` erkannt (neuer Schritt 6); `StorageEngine`-Schreib-API und SSI-Reste als Rückbau (Schritt 7, `RP-9`); `ahash` unbenutzt (Schritt 4); `ConfigFingerprint` in `EmbeddingProvider` (Schritt 5); alter Schritt 4 (`Reranker` als `async fn`) korrigiert: `BoxFuture` bleibt | D-127, Wurzel-PLAN Rev. 2 |
| 11.12.2026 | `HEAD` | Schritt 3 (`F1.8`): `QueryRewriter`/`ReportSigner` entfernt, Arch-Gate erweitert; Schritt 4 (`RP-1`): `ahash` entfernt | D-61, W-131, RP-1 |
| 11.12.2026 | `HEAD` | Schritt 5 (`F1.5`): `generate_stream(prompt)` ohne `ConfigFingerprint`, Re-Export entfernt; Gegenstücke `infer-http`, `testkit`; Arch-Gate `f15_ports_ohne_config_fingerprint` | RP-4 |
| 11.12.2026 | `HEAD` | Port `BackupSource` mit `BackupSet`, `BackupFile`, `BackupLease` (Drop gibt frei); synchron nach Port-Regel 1 (`D-72`), da Store-Seite `pin_current`/`file_leases().acquire` synchron sind; Konformanztest mit Attrappe in `testkit` | D-137, W-90, D-72 |
| 2026-12-13 | c66c4cdf1 | Abschnitt „Vorrang: Rev. 14“ in §10 ergänzt (`docs/PRODUKTSPEZIFIKATION.md`); nur Planänderung, kein Code. | `D-168` |
