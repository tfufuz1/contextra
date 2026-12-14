<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-ports`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-ports` (`crates/contextra-ports`) |
| Ring/Klasse | 0 / B (Fundament mit Trait-Vertrag) |
| Disposition | umbauen (`D-127`) |
| Stand | 13.12.2026, `HEAD 84b1f1294` (Revision 3, ersetzt Revision 2 vom 11.12.2026) |
| Toolchain der Messungen | Rust 1.89.0 (conda-forge), `llvm-cov` 20.1 |
| Reifegrad | `CommitApplier`, `Vfs`, Löschkette stabil; **kein Vertragstest für `CommitApplier`**, Zeilen-Coverage 63,1 %; Index-Traits ohne produktiven Aufrufer; `StorageEngine` noch asynchron und mit Schreib-API |
| Entscheidungen | `D-127`, `D-72`, `D-79`, `D-90`, `D-118`, `D-125`, `D-156`, `D-168`, `D-169` |
| Lokale Entscheidungen | `PE-1` bis `PE-9` (§5.3); Registereintrag nur für `PE-1` nötig (Rückfrage `RF-P1`, §13) |
| Befunde | `W-48`, `W-131`, Wurzel `G-2`, `RP-1`, `RP-6`, `RP-9`, `P8.1`; neu `PP-1` bis `PP-7` (§3) |
| SPEC | §3.1, §6.5, §6.9 |

## 2. Zweck und Abgrenzung

Schnittstellen (Traits) zwischen Ringen: Zeit (`Clock`), Zufall (`Rng`), Dateisystem (`Vfs`, `VfsFile`), Speicher (`StorageEngine`), Commit-Anwendung (`CommitApplier`), Sicherung (`BackupSource`), Embedding (`EmbeddingProvider`), Rerank (`Reranker`), Graph (`GraphIndex`, `SourceScope`), Löschkette (`erasure`, `scanner`, `gate`) und Metriken (`MetricsSink`). Ein Trait gehört hierher, wenn mindestens zwei Crates ihn brauchen **oder** er eine Ringgrenze entkoppelt (Port-Regel 3). „Brauchen“ heißt: ein Aufrufer oder Implementierer in Produktionscode. Ein Mock in `testkit` allein zählt nicht.

**Nicht Aufgabe dieses Crates:**

- Vertragstests und Mocks (liegen in `contextra-testkit`; nur kleine Default-Methoden-Tests bleiben hier)
- LLM-Ports (`QueryRewriter`, `ReportSigner` sind entfernt; die übrigen LLM-Traits entfallen in Schritt 13)
- Laufzeit-Typen von `tokio`
- Implementierungen außer `NoopCommitApplier`, `SystemClock`, `SeededRng`, `SequentialIdGen`, `InMemoryMetricsSink`, `NoopMetricsSink` und den Blanket-Impls für `Arc<T>`
- Plattenformate (siehe §6)

## 3. Ist-Stand

Gemessen am `HEAD 84b1f1294` mit Rust 1.89.0: **29** Dateien unter `src/`, **5 245** Zeilen `src`, **649** Zeilen `tests/` (eine Datei), **38** `pub fn`, 39 Unit-, 7 Integrations- und 5 Doc-Tests (alle grün). `fmt`, `clippy --all-targets -D warnings`, das Zero-Panic-Gate und `-D unused_crate_dependencies` sind grün.

**Coverage-Baseline** (Befehl in §12; Zeilen, inklusive der Inline-Testmodule, ohne Doc-Tests):

| Datei | Zeilen | Datei | Zeilen |
| --- | --- | --- | --- |
| `vfs.rs` | 0 % | `commit_applier.rs` | 0 % |
| `backup.rs` | 0 % | `reranker.rs` | 0 % |
| `storage.rs` | 6,8 % | `gate.rs` | 25,0 % |
| `text_index.rs` | 42,0 % | `vector_index.rs` | 55,9 % |
| `embedding.rs` | 67,2 % | `scanner/witness.rs` | 66,7 % |
| `graph_index.rs` | 77,1 % | `erasure.rs` | 83,8 % |
| `metrics.rs` | 82,4 % | `rng.rs`, `clock.rs`, `id_gen.rs`, `scanner/mod.rs`, `scanner/session.rs`, `lib.rs` | 93,5 % bis 98,6 % |
| **Summe** | **63,1 %** (1 868 Zeilen, 690 nicht abgedeckt); Funktionen 50,8 %, Regions 68,1 % | | |

Die Doc-Tests (`CommitApplier`, `ReadGate`, `LayerScanner` ×3) zählen hier nicht mit. `commit_applier.rs` ist durch sie nur für den Vertragsbeispiel-Pfad belegt.

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Anmerkung |
| --- | --- | --- | --- | --- | --- |
| `CommitApplier` (`apply_batch`, `freeze_at`, `freeze_delta`, `restore`), `DurableBatch`, `CommitOutcome` | ✔ | ✔ | ◐ | ✔ | Doc-Test vorhanden; **kein Vertragstest** im Testkit (`PP-3`); `restore` ohne Default (E-5) |
| `GraphIndex` synchron, nur lesend, `SourceScope` | ✔ | ✔ | ✔ | ✔ | 77,1 % |
| `BackupSource` synchron | ✔ | ✔ | ✔ | ✔ | Test liegt in `testkit`; in `ports` 0 % |
| Löschkette (`erasure`, `scanner`, `gate`) | ✔ | ✔ | ✔ | ✔ | `erasure_ports.rs`; `gate.rs` nur 25 % |
| `Vfs`, `VfsFile` | ✔ | ◐ | ✗ | ✔ | 0 % Coverage; `Arc`-Impl unvollständig (`PP-1`) |
| `Clock`, `Rng`, `IdGen`, `MetricsSink` | ✔ | ✔ | ✔ | ✔ | 82 % bis 95 % |
| `EmbeddingProvider` dyn-kompatibel | ✔ | ✔ | ◐ | ✔ | Fehlerklasse geht in der Brücke verloren (`PP-4`) |
| `StorageEngine` nur lesend und synchron | ✔ | ✗ | – | ✔ | 27 Methoden, alle `BoxFuture`, Schreib-API und SSI-Reste vorhanden (`PP-5`) |
| `VectorIndex`/`TextIndex` | ✔ | ✗ | – | ✔ | async mit `TxId`; **kein produktiver Aufrufer** (`PP-6`) |
| Kein Port ohne zwei Produktionsnutzer | ✔ | ✗ | ✗ | ✔ | 13 Items ohne Nutzer (`PP-7`) |
| Kommentar-Hygiene | ✔ | ✗ | ✗ | ✔ | siehe Befund `PP-2` |

**Befunde.** Jeder Befund ist am Code nachgeprüft; `PP-1` ist zusätzlich durch einen Rot-Test belegt.

- **`PP-1` (P2, Defekt).** `impl<T: Vfs + ?Sized> Vfs for Arc<T>` leitet `set_readonly` nicht weiter. Der Default ist `Ok(())`, ein `Arc<dyn Vfs>` meldet Erfolg, ohne zu versiegeln. Rot-Test: Spy-`Vfs` hinter `Arc<dyn Vfs>`, erwartet 1 Aufruf, gemessen 0. Produktiv ist es latent, weil `store` (`io_seam.rs`, `set_readonly`) beim echten Dateisystem selbst über `real_fs::set_readonly_verified` versiegelt. Wirksam ist der Fehler bei `CrashVfs` und `FaultVfs`: Die Versiegelung rotierter WAL-Segmente wird in der Crash-Matrix nie simuliert. Alle anderen `Arc`-Impls (`Clock`, `Rng`, `IdGen`, `MetricsSink`, `BackupSource`) sind vollständig.
- **`PP-2` (P3, Hygiene).** Von 1 605 Kommentarzeilen sind rund 51 % englisch (Projektsprache ist Deutsch, `CLAUDE.md`). Dazu: 9 `FILE-CONTEXT`-Blöcke, 2 `AI-TAG`, 7 `ADR-0…`-Verweise, 1 `VETO-F02`, ein toter Pfad `contextra-index/src/hnsw.rs`, `#![allow(deprecated)]` in `lib.rs` (verdeckt `TextGenerator` und `tests/erasure_ports.rs` trägt es ebenfalls), doppelte Doc-Zeilen vor `pub mod graph_index` und eine falsche Moduldoku für `lifecycle` („Grounding validator“). Mehrere Doc-Kommentare nennen „AFIT“, obwohl die Methoden bereits `BoxFuture` sind (`storage.rs`).
- **`PP-3` (P2, Vertrag).** `NoopCommitApplier::freeze_at` liefert für jede Sequenz `Ok`, der Trait-Vertrag verlangt `Err`, solange `seq` nicht angewendet ist. Im Testkit gibt es keinen `CommitApplier`-Vertragstest; Idempotenz und Lücken-Verhalten sind nur durch Engine-spezifische Tests (`replay_is_idempotent`, `apply_gap_is_invariant_violation`) belegt. Die Revision 2 nannte außerdem für `Vfs::write_atomic_private` einen „`vfs`-Test“, den es in `ports` nicht gibt (`vfs.rs` enthält 0 Tests).
- **`PP-4` (P2, Fehlerklasse).** Die Blanket-Impl `TextEmbeddingEngine for T: EmbeddingProvider` bildet jeden `EmbeddingError` (`Unavailable`, `ComputationFailed`, `InputTooLong`) auf `ContextraError::Internal` ab. Die Engine kann „Anbieter nicht erreichbar“ (Rev. 14: BM25 weiterlaufen lassen, `degraded = true`) nicht von einem Programmfehler unterscheiden. `TextEmbeddingEngine` wird produktiv nur in `infer-http` implementiert, sonst nur in Engine-Tests. Es gibt zwei Traits für dieselbe Aufgabe.
- **`PP-5` (P2, Abweichung von SPEC §3.1/`D-127`).** `StorageEngine` ist durchgehend `BoxFuture`, SPEC und `D-127` nennen den Speicher-Port synchron. Revision 2 hat das übersehen. Zusätzlich trägt der Trait `put*`, `delete*`, `commit`, `rollback*`, `last_tx_id`, `pin_checkpoint`, `supports_ssi_tracking` und `*_tracked` (SSI entfiel mit `D-83`).
- **`PP-6` (P2, Spekulative Abstraktion).** `VectorIndex` und `TextIndex` haben keinen produktiven Aufrufer. Die Engine ruft `contextra_vector` (`SearchRequest`, `reader().search`) und `contextra_text` (`search`, `PostingSource`) über konkrete Typen auf (`engine/src/search/signals.rs`). `contextra-vector` implementiert den Port nicht (die Treffer waren Namensgleichheit). `contextra-text` implementiert ihn nur im Altpfad (`InvertedIndex<S: StorageEngine>`, `Bm25Scorer<S>`), der außerhalb von `text` keinen Aufrufer hat. Weitere Implementierer: `testkit` (zwei Attrappen plus Selbsttest) und ein Engine-Testmock. `D-156` legt „genau einen Text-Index“ fest, eine austauschbare Abstraktion widerspricht dem.
- **`PP-7` (P3, Port-Regel 3).** Ohne externen Produktionsnutzer (Zählung über alle Crates, `tests/`, `benchmarks/`): `EgressPolicy`, `EgressDecision`, `GroundingAssessment`, `GroundingValidator`, `ResponseGroundingValidator`, `ContextPreparer`, `DriftStatusProvider`, `HybridSearchProvider`, `ErasureObserver`, `ErasureEvent`, `ObservedPhase`, `ObserverError`, `VectorDeleteMode`. Nur `testkit`: `CheckpointCoordinator`. Nur `infer-http` und `testkit`: `SegmentSynthesizer`, `LlmTextGeneratorStreaming`, `TextGenerator`. Die Löschkette nutzt den Beobachter nicht; `D-82` hat `WalObserver` entfernt.

**Ausgeschlossen durch Rev. 14.** Die Produktspezifikation (Rang 0) zählt „Reranker, eigene Modellinferenz, LLM im Produkt“ zu den nicht enthaltenen Fähigkeiten. `Reranker` bleibt als Trait, weil `D-127` und `D-138` ihn führen und er kein Risiko trägt; er bekommt keinen Arbeitsschritt. Alle LLM-Erzeugungs-Traits sind dagegen ohne Produktbezug (Schritt 13).

### SPEC-HO (Einarbeitung 14.12.2026)

Original: `docs/research/spec-haertung-optimierung.md` (informativ, Rang 7).

| Paket | E | C | T | M |
| --- | --- | --- | --- | --- |
| A2 KeyScope (16) | ✔ | ✗ | ✗ | – |
| A4 (17) | ✔ | ✗ | ✗ | – |
| B5 Scan (18) | – (ruht) | ✗ | ✗ | – |

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | `contextra-types` | `contextra-types` | einzige erlaubte Kante (`capabilities.toml`: `may_depend_on = ['contextra-types']`; Änderung braucht Rückfrage) |
| extern | `blake3`, `bytes`, `futures-util`, `serde`, `serde_json`, `thiserror` | `futures-util` entfällt nach Schritt 13 | `futures-util` liefert nur `BoxStream` (LLM-Streaming) |
| dev | `proptest`, `tokio` (`rt`, `macros`) | unverändert | `tokio` nur als dev-Abhängigkeit, `I-PORT-1` |
| Nutzer | `crypto`, `vector`, `text`, `graph`, `store`, `checkpoint`, `infer-http`, `engine`, `contextra`, `mcp`, `cli`, `testkit`, `bench` | `mcp` und `cli` verlieren die Kante (Fassade) | SPEC §3.1 Zielkanten |

## 5. Zielarchitektur

### 5.1 Port-Regeln

1. Speicher-, Index- und Kernel-Ports sind synchron (`D-72`, `D-127`); Aufruf aus `rayon` oder eigenem Thread.
2. Nur Netz-Ports (`EmbeddingProvider`, `Reranker`) sind asynchron, dyn-kompatibel über `BoxFuture`, laufzeitneutral.
3. Ein Port braucht zwei Produktionsnutzer oder eine Ringgrenze. Ein Mock zählt nicht.
4. Kein Port trägt ein eigenes Versions-, Tombstone- oder `TxId`-Protokoll (`I-7`).
5. Eine Blanket-Impl für `Arc<T>` leitet **jede** Methode weiter, auch solche mit Default. Ein Test erzwingt das (Schritt 7).
6. Ein Default einer schützenden oder dauerhaften Operation schlägt fehl (`Unsupported`), statt Erfolg zu melden. Ausnahmen sind schriftlich begründet (`Vfs::set_readonly`: reine In-Memory-Adapter haben keine Rechte-Bits).

### 5.2 Zielform der Kern-Ports

```rust
pub trait CommitApplier: Send + Sync {
    fn apply_batch(&self, batch: &DurableBatch) -> Result<(), ApplyInvariantViolation>;
    fn freeze_at(&self, seq: CommitSeq) -> Result<FrozenViews>;       // Err, solange seq nicht angewendet
    fn freeze_delta(&self, since: CommitSeq, seq: CommitSeq) -> Result<FrozenViews>;
    fn restore(&self, views: &FrozenViews) -> Result<()>;             // bewusst ohne Default (E-5)
}

pub trait EmbeddingProvider: Send + Sync + 'static {                  // einzige Embedding-Schnittstelle
    fn provider_name(&self) -> &str;
    fn embedding_dim(&self) -> usize;
    fn embed<'a>(&'a self, text: &'a str) -> BoxFuture<'a, Result<Vec<f32>, EmbeddingError>>;
    fn embed_batch<'a>(&'a self, texts: &'a [&'a str]) -> BoxFuture<'a, Result<Vec<Vec<f32>>, EmbeddingError>>;
}
// Typisierte Abbildung statt Blanket-Brücke; Unavailable behält seine Klasse (ErrorClass::Degraded).
impl From<EmbeddingError> for ContextraError { /* siehe PE-5 */ }

pub trait StorageEngine: Send + Sync + 'static {                      // Ziel nach Schritt 14
    fn get(&self, key: &[u8]) -> Result<Option<Bytes>>;
    fn get_at_seq(&self, key: &[u8], seq: CommitSeq) -> Result<Option<Bytes>>;
    fn multi_get_at(&self, keys: &[&[u8]], seq: CommitSeq) -> Result<Vec<Option<Bytes>>>;
    fn scan_prefix(&self, prefix: &[u8], opts: ScanOpts) -> Result<Vec<KvPair>>;
    fn flush(&self) -> Result<()>;
    fn stats(&self) -> Result<StorageStats>;
    fn last_seq_no(&self) -> Result<CommitSeq>;
}
```

`ScanOpts` bündelt `limit`, `seq` und `end_exclusive` und ersetzt die fünf `scan*`-Varianten; die endgültige Form folgt aus dem Aufrufer-Zähler in Schritt 14. `get_at_seq` nimmt `CommitSeq` statt `u64` (SPEC §6.9: „Lese-APIs ohne Sequenz gibt es nicht“).

### 5.3 Lokale Entscheidungen

| Nr. | Entscheidung | Begründung (Befund) | Rückfall |
| --- | --- | --- | --- |
| `PE-1` | `VectorIndex`, `TextIndex`, `VectorIndexStats`, `TextIndexStats` entfallen; die Engine ruft `vector` und `text` konkret auf. | Kein Produktionsaufrufer, kein Ringgrund (Engine Ring 3 darf Ring 0 direkt nutzen), `D-156` „genau ein Text-Index“, Anti-Pattern „Funktion ohne Aufrufer“ (`PP-6`). Registereintrag nötig, weil `D-72` die Traits namentlich nennt. | Rückfrage `RF-P1` abgelehnt: synchroner Minimal-Trait nach §5.4 |
| `PE-2` | `NoopCommitApplier` führt `applied_seq` (`AtomicU64`). `freeze_at(seq)` liefert `Err`, solange `seq > applied_seq`. | Vertrag Nr. 2 und `PP-3`. Ein Stub darf keinen Erfolg vortäuschen. | Dokumentierte Ausnahme im Trait-Doc |
| `PE-3` | Der Vertrag von `CommitApplier` wird als Testfunktion im Testkit ausgeführt (`contract::commit_applier`) und läuft gegen `NoopCommitApplier` und den Engine-Applier. | `D-127` verlegt Vertragstests ins Testkit. | – |
| `PE-4` | `Arc<T>`-Impls leiten alle Methoden weiter; ein Test pro Trait ruft jede Methode über `Arc<dyn …>` und zählt Aufrufe am Spy. | `PP-1`, Port-Regel 5. | – |
| `PE-5` | `TextEmbeddingEngine` und die Blanket-Brücke entfallen. `From<EmbeddingError> for ContextraError`: `Unavailable` → neue `ContextraError`-Variante `EmbeddingUnavailable` (Klasse `Degraded`, am Ende angehängt, `R-6`); `ComputationFailed` → `Internal`; `InputTooLong` → `InvalidInput`. | `PP-4`. Variante liegt in `types` (Gegenstück in deren PLAN). | Bis die Variante existiert: `Unavailable` → `ReadOnlyDegraded` ist falsch; stattdessen Schritt 11 wartet auf `types` |
| `PE-6` | `StorageEngine` wird synchron und nur lesend (Schritt 14). Der Schritt ruht in Phase 0 bis 2 (`D-156`, `D-168`), solange `text`/`graph` den Trait nicht über den neuen Weg ablösen. | `PP-5`. Blast Radius: `store` (impl), `text`, `graph`, `testkit`, `engine`, `bench`. | Weiterhin `BoxFuture`, nur Schreib-API entfernen |
| `PE-7` | Alle Items aus `PP-7` ohne externen Produktionsnutzer entfallen in einem Schritt, `CheckpointCoordinator` nach Zähler-Prüfung. | Port-Regel 3. | Einzelne Items per Revert wiederholen |
| `PE-8` | `lib.rs` verliert `#![allow(deprecated)]`; veraltete Items werden gelöscht statt unterdrückt. | `PP-2`; `-F`-Gate verbietet ohnehin `#[allow]` für Panics. | – |
| `PE-9` | Coverage-Gate für `ports`: Zeilen ≥ 90 %, Funktionen ≥ 90 %, jede Datei ≥ 80 %. Messung nach Schritt 12, dann Schwelle auf den gemessenen Stand festschreiben (nur steigend). | Baseline 63,1 % / 50,8 %. | – |

### 5.4 Rückfall für `PE-1` (nur falls `RF-P1` abgelehnt wird)

```rust
pub trait VectorIndex: Send + Sync + 'static {
    fn search(&self, query: &[f32], k: usize, allowed: &roaring::RoaringBitmap) -> Result<Vec<(ChunkSlot, f32)>>;
    fn stats(&self) -> VectorIndexStats;
}
pub trait TextIndex: Send + Sync + 'static {
    fn search(&self, query: &str, k: usize, allowed: &roaring::RoaringBitmap) -> Result<Vec<(ChunkSlot, f64)>>;
    fn stats(&self) -> TextIndexStats;
}
```

Kein `TxId`, kein `commit`, kein `async`; Schreiben nur über `CommitApplier`. Das bräuchte die Kante `roaring` in `ports` (Ring-0-Abhängigkeit, Rückfrage wegen `deny.toml`). Das ist der Grund, warum Entfall die bessere Wahl ist.

## 6. Datenformate und Persistenz

Keine Plattenformate. `DurableBatch` ist die In-Memory-Sicht eines `MFW5`-Frames, das Byteformat gehört `store` (`D-111`). `FrozenViews` ist In-Memory, die Byte-Darstellung (`CSG2`) gehört `store`. Wichtig für Phase 2: `FrozenCollectionView::text_postings` trägt `String`-Terme, `D-156` nennt numerische Term-IDs. Eine Änderung dieses Feldes ist eine Schnittstellenänderung zu `store` (`csg2.rs`, `compaction.rs`) und `engine` (`apply/views.rs`) und braucht den Partner-Schritt in beiden PLANs. Sie ist nur dann Teil dieses Crates, wenn Phase 2 sie erzwingt (Schritt 15).

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| EIO/ENOSPC | nicht im Port; Implementierer melden `ContextraError` | – |
| `apply_batch` scheitert | `ApplyInvariantViolation` ⇒ Store vergiftet (`WalApplyFailed`, `D-90`) | `T-APPLY-1` (`store`) |
| `apply_batch` mit `seq ≤ applied_seq` | No-op, `Ok` (`I-PORT-2`) | `contract::commit_applier::replay_is_idempotent` (Schritt 9) |
| Lücke in der Sequenz | `ApplyInvariantViolation` (Engine-Applier) | `apply_gap_is_invariant_violation` (`engine`) |
| `freeze_at(seq)` mit `seq > applied_seq` | `Err` | `contract::commit_applier::freeze_unapplied_is_err` (Schritt 9) |
| `freeze_at` danach `apply_batch` | gelieferte Sicht bleibt unverändert (Kopie) | `contract::commit_applier::freeze_is_a_copy` (Schritt 9) |
| `restore` nach `apply_batch` | Vertragsbruch des Aufrufers, Implementierung darf `Err` liefern | Doc-Vertrag |
| `Vfs::write_atomic_private` ohne Override | `Io(Unsupported)`, fail-closed | `vfs::tests::private_write_default_is_unsupported` (Schritt 8) |
| `Vfs::rename` ohne Override | `Io(Unsupported)` | `vfs::tests::rename_default_is_unsupported` (Schritt 8) |
| `Vfs::set_readonly` über `Arc<dyn Vfs>` | erreicht den Adapter | `tests/arc_forwarding.rs` (Schritt 7) |
| `EmbeddingError::Unavailable` | Klasse `Degraded`, Engine fällt auf BM25 zurück | `embedding::tests::unavailable_keeps_degraded_class` (Schritt 11) |
| Abbruch eines `async`-Ports | darf keinen halben Zustand hinterlassen; Provider sind zustandslos | `E2E-2` |
| `SystemClock` vor 1970 | `now_unix_nanos` liefert 0, nie Panik | `clock::tests` |

## 8. Invarianten und Garantiegrenzen

1. **I-PORT-1** Kein Port hängt von `tokio` ab (`tests/arch` Ring-0-Regel).
2. **I-PORT-2** `apply_batch` ist für denselben Frame idempotent beim Replay.
3. **I-PORT-3** Kein Feature dieses Crates erscheint im Release-Baum von `contextra` (heute: keine Features).
4. **I-PORT-4** Kein Port führt eigene Tombstones, Versionsprotokolle oder `TxId` (`I-7`).
5. **I-PORT-5** `StorageEngine` bietet nach Schritt 14 keine Schreibmethode und kein `async`.
6. **I-PORT-6** `EmbeddingProvider` und `Reranker` sind dyn-kompatibel.
7. **I-PORT-7** Jede `Arc<T>`-Blanket-Impl leitet alle Trait-Methoden weiter.
8. **I-PORT-8** Kein Default einer dauerhaften oder schützenden Operation meldet Erfolg, ohne sie auszuführen (Ausnahme `set_readonly`, begründet im Doc).
9. **I-PORT-9** Jeder öffentliche Typ hat mindestens einen Produktionsnutzer außerhalb von `ports` und `testkit`.
10. **I-PORT-10** Doc-Kommentare sind deutsch, ohne `FILE-CONTEXT`, `AI-TAG`, `ADR-`, `VETO-` und tote Pfade.

SPEC-HO: Schritt 16 berührt die Löschschlüssel-Zuordnung (`KeyScope`, `D-101`), Wächter Golden-Roundtrip und Widerspruchstest; Schritt 17 die Generationstreue des Retire, Wächter `engine` 29.

## 9. Öffentliche API

Ziel: Traits und ihre Datentypen; ≤ 50 `pub fn` (HEAD 38, Zähltest sichert das). Entfallen: `TxId`-Methoden und Schreibmethoden von `StorageEngine`, `supports_ssi_tracking`, `*_tracked`, `VectorIndex`, `TextIndex` samt Statistiktypen, `TextEmbeddingEngine`, `ContextSegment`, die Items aus `PP-7`, nach Schritt 13 die LLM-Traits und `BoxStream`. Die Prelude-Module `env`, `fs`, `index`, `inference`, `policy`, `observability` schrumpfen entsprechend; `index` behält `GraphIndex`, `policy` und `observability` entfallen mit ihren letzten Items. `API.md` ist generiert (Rang 6) und wird nach jedem Schritt neu erzeugt.

## 10. Umsetzungsschritte

Ein Schritt = ein PR, direkt auf `main`. Test zuerst, rot aus dem genannten Grund. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. Reihenfolge nach `D-168`: Schritte 6 bis 9 und 16 gehören zu Phase 0 (Hygiene), 10 und 11 zu Phase 1, 12 und 13 folgen den Partner-Schritten, 14 und 15 ruhen bis Phase 2 beendet ist.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `V3E` | ✔ Doku-Vertrag `CommitApplier` | Doc-Test `CommitApplier` | erledigt | S | 0 % |
| 2 | `F1.3` | ✔ Vertragstests und Features nach `testkit` | `ports_ohne_testfeatures_und_vertragsmodule` | erledigt | M | 100 % |
| 3 | `F1.8` | ✔ `query_rewriter.rs`, `report_signer.rs` entfernt | `wp1_abgeschlossene_entfernungen_bleiben_absent` | erledigt | S | 100 % |
| 4 | `RP-1` | ✔ `ahash` entfernt | `cargo rustc … -D unused_crate_dependencies` | erledigt | S | 0 % |
| 5 | `F1.5` | ✔ `ConfigFingerprint` aus `generate_stream` gelöst | `f15_ports_ohne_config_fingerprint` | erledigt | S | – |
| 6 | Phase 0 | **Kommentar- und `lib.rs`-Hygiene** (`PE-8`, `PP-2`): `#![allow(deprecated)]` entfernen, doppelte und falsche Moduldocs korrigieren, `FILE-CONTEXT`/`AI-TAG`/`ADR-`/`VETO-`/tote Pfade löschen, englische Doc-Kommentare ins Deutsche, „AFIT“-Hinweise streichen | Arch-Test `ports_kommentarhygiene` (liest `src/**/*.rs`; rot: 9 + 2 + 7 + 1 Marker, `allow(deprecated)`) | Test grün, `cargo doc -p contextra-ports --no-deps` ohne Warnung, keine Verhaltensänderung | M | 0 % |
| 7 | Phase 0 | **`Arc`-Weiterleitung** (`PE-4`, `PP-1`): `set_readonly` in `impl Vfs for Arc<T>` ergänzen; Test je Trait über `Arc<dyn …>` mit Spy | `tests/arc_forwarding.rs` (rot: `set_readonly` zählt 0 statt 1, bereits reproduziert) | `Vfs`, `Clock`, `Rng`, `IdGen`, `MetricsSink`, `BackupSource` grün; `store`-Tests mit `CrashVfs` grün | S | 0 % |
| 8 | Phase 0 | **`Vfs`-Default-Tests** (`PP-3`): `write_atomic_private`/`rename` → `Unsupported`, `unlink` ruft `remove_file`, `read_dir`/`list` aus `list_dir`, `VfsFile::append`, `is_empty`, `read_verified`, `VfsOpenOptions`-Builder | neue Tests in `vfs.rs` (rot: Coverage `vfs.rs` 0 %) | `vfs.rs` ≥ 80 % Zeilen | S | 0 % |
| 9 | Phase 0 | **`CommitApplier`-Vertrag** (`PE-2`, `PE-3`, `PP-3`): `NoopCommitApplier` mit `applied_seq`; `contract::commit_applier` im Testkit (Idempotenz, `freeze_at` unangewendet → `Err`, Kopie-Eigenschaft, `restore`-Fortsetzung, `freeze_delta` ⊇ Delta); Unit-Tests für `CommitOutcome::into_result` und `DurableBatch`-Gleichheit in `ports` | Vertragstest gegen den heutigen `Noop` (rot: `freeze_at(7)` liefert `Ok`) | Test läuft gegen `Noop` und `EngineApplier` grün; `cargo test -p contextra-store --locked` vor und nach der Änderung gleich (Baseline notieren) | M | 0 % |
| 10 | Phase 1 | **Items ohne Nutzer entfernen** (`PE-7`, `PP-7`): `EgressPolicy`/`EgressDecision`, Grounding-Traits, `ContextPreparer`, `DriftStatusProvider`, `HybridSearchProvider`, `ErasureObserver`-Familie, `VectorDeleteMode`; `CheckpointCoordinator` und `Checkpoint` erst nach Zähler | Arch-Zähler „Symbol außerhalb `ports`/`testkit` = 0“ je Item (rot: Items vorhanden), Testkit-Attrappen mitlöschen | `dyn_safety` und Prelude angepasst; Zeilen sinken um ≥ 400 | M | ≥ 450 Zeilen |
| 11 | Phase 1 | **Embedding vereinheitlichen** (`PE-5`, `PP-4`): `TextEmbeddingEngine` und Blanket-Brücke löschen; `From<EmbeddingError> for ContextraError`; Engine-Tests und `infer-http` auf `EmbeddingProvider`. **Vorbedingung:** `types` hängt die Variante `EmbeddingUnavailable` an | `unavailable_keeps_degraded_class` (rot: Klasse ist `Internal`) | `engine`, `infer-http`, `testkit` bauen; keine Nutzung von `TextEmbeddingEngine` | M | ≈ 80 Zeilen |
| 12 | Phase 2 | **Coverage-Gate** (`PE-9`): Messbefehl aus §12 als Werkzeug im Repository, CI-Job blockierend, Schwelle auf gemessenen Stand | Rot-Probe (`R-12`): absichtlich nicht abgedeckte Funktion lässt das Gate scheitern | Zeilen ≥ 90 %, Funktionen ≥ 90 % | S | 0 % |
| 13 | `F1.8` | **LLM-Traits entfernen**: `LlmTextGenerator`, `LlmTextGeneratorStreaming`, `TextGenerator`, `SegmentSynthesizer`, `BoxStream`, Abhängigkeit `futures-util`. **Vorbedingungen:** Engine-Auto-Extraktions-Tests entfernt, `mcp/config.rs` ohne Generator, `infer-http` ohne `OllamaClient`-Impls | Arch-Test: kein Treffer der Namen in `crates/` außerhalb Archiv (rot: Treffer in `engine`, `mcp`, `infer-http`, `testkit`) | `cargo tree -p contextra-ports` ohne `futures-util` | M | ≈ 150 Zeilen |
| 14 | `RP-9` | **`StorageEngine` synchron und nur lesend** (`PE-6`, `PP-5`), Formen nach §5.2. **Vorbedingungen:** `text` liest nicht mehr über den Trait (Phase 2), `graph` ohne `StorageEngine` (`G7`), `testkit`-Attrappen zusammengeführt (`RP-6`) | Arch-Zähler „Aufrufer von `put`/`commit` außerhalb `store`/`testkit` = 0“ und „kein `BoxFuture` in `storage.rs`“ (rot) | `StorageEngine` ohne Schreibmethoden und ohne `async`; `store`-Tests grün | L | ≥ 150 Zeilen |
| 15 | Phase 2 | **`PE-1` ausführen** (nach `RF-P1`): `vector_index.rs`, `text_index.rs` löschen; `testkit`-Attrappen, Engine-Testmock und `text`-Altimpls (`InvertedIndex`, `Bm25Scorer` als Port-Implementierer) entfernen. Falls Phase 2 `FrozenCollectionView::text_postings` ändert: Feld hier und in `store`/`engine` im selben PR | Arch-Test: kein `VectorIndex`/`TextIndex`/`TxId` in `ports` (rot: vorhanden) | Alle Partner bauen; `ports` ≈ −650 Zeilen | L | ≈ 654 Zeilen |
| 16 | SPEC-HO A2 | `KeyScope` über `#[serde(try_from = "KeyScopeWire")]`; vorher prüfen, dass `KeyScope::new` keinen persistierten Scope und kein Journal-Replay ablehnt (Sortieren, Entdoppeln) | `key_scope_rejects_contradicting_rules_on_deserialize` (rot), Golden-Roundtrip bestehender Scopes | `cargo test -p contextra-ports -p contextra-store --locked` | S | 0 % |
| 17 | SPEC-HO A4 | `StagedOp::Retire` trägt `GenerationId` (**erledigt 14.12.2026**); Gegenstück `store` 16 erledigt, `engine` 29 (Aufrufer angepasst; `SlotRef`-Fassade offen) | `staged_retire_carries_generation` (grün) | `cargo test -p contextra-ports --locked` | M | 100 % |
| 18 | SPEC-HO B5 | **Ruht**: Zero-Copy-Range-Scan statt `scan_prefix -> Vec<KvPair>` (Port-Bruch). Bedingung: Messung zeigt den Scan als Engpass | Baseline messen, Ergebnis in `evidence/` | Messwert dokumentiert, sonst kein Umbau | S | – |

**Reihenfolge:** 6, 7, 8, 9 (Phase 0, jeweils unabhängig); 10, 11 (Phase 1); 12 nach 9 und 10 (sonst misst es veralteten Stand); 13 nach den Partner-Schritten in `engine`, `mcp`, `infer-http`; 14 nach Phase 2; 15 nach `RF-P1` und `text`-Schritt „Altimpl entfernen“. `Reranker` hat keinen Schritt (§3).

## 11. Teststrategie

- **Unit-Tests in `ports`** für alles ohne zweite Implementierung: Default-Methoden von `Vfs`/`VfsFile`, `Noop`-Implementierungen, `SeededRng`, `SequentialIdGen`, `InMemoryMetricsSink`, `MetricKey`, `CommitOutcome::into_result`, `KeyScope`/`DocScope`, `compute_plan_hash`, Fehler-Abbildungen.
- **Eigenschaftstests (`proptest`, bereits dev-Abhängigkeit):** `SeededRng` ist bei gleichem Seed bitgleich und `next_unit_f64 ∈ [0,1)`; `fill_bytes` füllt jede Länge; `KeyScope::could_overlap_range` hat keine Falsch-Negative (vorhanden, `tst_ports_04`); `compute_plan_hash` ist reihenfolgeunabhängig (vorhanden, `tst_ports_06`); `MetricKey::new` ist reihenfolgeunabhängig bei Labels; `InMemoryMetricsSink`-Zähler sind additiv.
- **Vertragstests im Testkit** (`D-127`), ausgeführt gegen jede Implementierung: `contract::commit_applier` (Schritt 9), bestehende `conformance` für Löschkette und `BackupSource`.
- **Doc-Tests:** `CommitApplier` (vorhanden), plus je ein lauffähiges Beispiel für `Vfs` (Fake) und `EmbeddingProvider`; die `compile_fail`-Tests für `ReadGate` und `LayerScanner` bleiben.
- **Dyn-Kompatibilität:** `dyn_safety` in `lib.rs` bleibt; jeder neue Trait bekommt eine Zeile.
- **`Arc`-Weiterleitung:** ein Test pro Trait (Schritt 7).
- **Arch-Tests** (`tests/arch`): kein `tokio`, keine Features, Kommentarhygiene (Schritt 6), Zähler je entferntem Symbol (Schritte 10, 13, 14, 15), `pub fn` ≤ 50.
- **`erasure_ports.rs`** (649 Zeilen) bleibt; `#![allow(deprecated)]` dort entfällt mit Schritt 6.
- **Aussagen nur mit Test (`D-169`):** Jede Zeile in §7 nennt einen Test, der ohne `#[ignore]` läuft. Fehlt er, steht die Zeile erst nach dem Schritt in der Tabelle.
- **Nebenläufigkeit:** `ports` hat keinen eigenen Lock-Code; `SeededRng` und `SequentialIdGen` nutzen Atomics. Ein Mehrfachlauf-Test (8 Threads, 10 000 Aufrufe, Werte eindeutig) deckt `SequentialIdGen` ab; Loom ist nicht nötig.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| Format | `cargo fmt -p contextra-ports -- --check` | 0 Abweichungen | ✔ |
| Clippy | `cargo clippy -p contextra-ports --all-targets --locked -- -D warnings` | 0 Warnungen | ✔ |
| Zero-Panic | `cargo clippy -p contextra-ports --lib --locked -- -F clippy::unwrap_used -F clippy::expect_used -F clippy::panic -F clippy::indexing_slicing -F clippy::todo -F clippy::unimplemented -F clippy::unreachable` | 0 | ✔ |
| Ungenutzte Abhängigkeiten | `cargo rustc -p contextra-ports --lib --locked -- -D unused_crate_dependencies` | Liste leer | ✔ |
| Ring-0 ohne `tokio` | `tests/arch` `ring_regeln_gelten` | 0 Verstöße | ✔ |
| Test-Features nicht im Release-Baum | CI-Prüfung `cargo tree` | 0 | ✔ |
| LLM-Ports entfernt (Rewriter, Signer) | `tests/arch` | Dateien absent | ✔ |
| `Arc`-Weiterleitung | `tests/arc_forwarding.rs` | alle Methoden | rot bis Schritt 7 |
| Kommentarhygiene | `tests/arch` `ports_kommentarhygiene` | 0 Marker | rot bis Schritt 6 |
| `CommitApplier`-Vertrag | `contract::commit_applier` | grün gegen `Noop` und `EngineApplier` | rot bis Schritt 9 |
| Coverage Zeilen | siehe unten | ≥ 90 % (Baseline 63,1 %) | rot bis Schritt 12 |
| Coverage Funktionen | siehe unten | ≥ 90 % (Baseline 50,8 %) | rot bis Schritt 12 |
| Index-Traits entfallen | `tests/arch` | kein `VectorIndex`/`TextIndex`/`TxId` | rot bis Schritt 15 |
| `StorageEngine` lesend und synchron | `tests/arch` | keine Schreibmethode, kein `BoxFuture` | rot bis Schritt 14 |
| `pub fn` | Zähltest | ≤ 50 | ✔ (38) |
| Doku-Konsistenz | `python3 tools/docs_consistency.py` | keine neuen Befunde für `contextra-ports` | ✔ (Baseline: ein K6-Befund zu `contextra-vector`, nicht von `ports` verursacht) |

**Coverage-Messung (reproduzierbar, Toolchain 1.89.0, `llvm-tools` 20):**

```sh
export CARGO_TARGET_DIR=/tmp/cov/target RUSTFLAGS="-C instrument-coverage" \
       LLVM_PROFILE_FILE="/tmp/cov/prof/ports-%p-%m.profraw"
cargo test -p contextra-ports --locked --lib --tests
llvm-profdata merge -sparse /tmp/cov/prof/*.profraw -o /tmp/cov/ports.profdata
llvm-cov report $(find /tmp/cov/target/debug/deps -maxdepth 1 -type f -executable \
    \( -name 'contextra_ports-*' -o -name 'erasure_ports-*' \) ! -name '*.d' | sed 's/^/-object /') \
    -instr-profile=/tmp/cov/ports.profdata \
    --ignore-filename-regex='/\.cargo/|/rustc/|/tests/|/examples/'
```

Hinweis: Inline-Testmodule zählen als abgedeckter Code und heben die Summe leicht an; für das Gate wird `#[cfg(test)]`-Code über `--ignore-filename-regex` nicht herausgerechnet, die Schwelle gilt für dieselbe Messart wie die Baseline. Toolchain ohne `rustup`: conda-forge (`rust=1.89.0`, `llvm-tools=20`), da `static.rust-lang.org` in der Sandbox nicht erreichbar ist.

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| `RF-P1` (Entfall der Index-Traits, Registereintrag zu `D-72`) wird abgelehnt | Schritt 15 entfällt, Traits bleiben | synchroner Minimal-Trait nach §5.4 plus Rückfrage wegen `roaring` in Ring 0 |
| `NoopCommitApplier` mit `applied_seq` bricht `store`-Tests, die `freeze_at` ohne vorheriges `apply_batch` nutzen | Rotes `store`-Gate | Baseline vor Schritt 9 notieren; betroffene Tests setzen `applied_seq` über `apply_batch`; sonst Ausnahme im Trait-Doc (Rückfall `PE-2`) |
| Schritt 10 löscht ein Item, das `tools/local-llm` oder ein Archiv-Crate nutzt | Build dieses Werkzeugs bricht | Werkzeug liegt nicht im Workspace; Zähler zählt `tools/` mit, Befund geht ins Fehlerinventar |
| Neue Variante `EmbeddingUnavailable` verzögert sich in `types` | Schritt 11 wartet | Schritt 11 bleibt zurückgestellt, Schritte 6 bis 10 sind unabhängig |
| Schritt 14 zu früh | `text`, `graph`, `checkpoint`, `store` brechen | nur nach Aufrufer-Zähler 0; `store` ist in Rev. 14 eingefroren (nur Fehlerbehebung), der Schritt braucht deshalb eine Ausnahme für `store` |
| `StorageEngine` synchron blockiert den Tokio-Executor, wenn ein async Aufrufer ihn direkt nutzt | Latenz | Aufruf nur aus `spawn_blocking` oder Rechen-Pool (`D-72`); `store` bietet die async Hülle selbst |
| `BoxFuture` ist Allokation je Aufruf (nur noch `EmbeddingProvider`, `Reranker`) | Latenz im Hot Path | Embedding ist Netz-I/O, nicht Hot Path; messen vor Änderung (`D-117`) |
| Englische Kommentare werden maschinell übersetzt und verlieren Genauigkeit | falsche Verträge | Übersetzung nur zusammen mit Review; Verträge (`# Crash`, `# Fehler`) unverändert in der Bedeutung |
| Coverage-Gate wird mit Zeilenzahl-Tricks erfüllt (Anti-Pattern) | falsche Sicherheit | Schwelle nur steigend; Review prüft, dass Tests Verhalten belegen |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-types` | Variante `EmbeddingUnavailable` (Schritt 11); ✔ `ConfigFingerprint` nicht mehr genutzt | `crates/contextra-types/PLAN.md` §14 |
| `contextra-engine` | `CommitApplier`; Embedding-Umstellung (Schritt 11); Entfall der Index-Traits (Schritt 15); LLM-Tests (Schritt 13) | `crates/contextra-engine/PLAN.md` §14 |
| `contextra-store` | ruft `CommitApplier` (`Noop` mit `applied_seq`, Schritt 9); verliert Schreib-API des Ports (Schritt 14) | `crates/contextra-store/PLAN.md` §14 |
| `contextra-testkit` | `contract::commit_applier` (Schritt 9), Attrappen entfallen (Schritte 10, 15), Mocks folgen `StorageEngine` (Schritt 14) | `crates/contextra-testkit/PLAN.md` §14 |
| `contextra-vector` | kein Port mehr (Schritt 15); behält `Clock`, `Rng`, `MetricsSink` | `crates/contextra-vector/PLAN.md` §14 |
| `contextra-text` | synchroner `SyncTextIndex` bereitgestellt (S6); Altimpls von `TextIndex` entfallen mit S7 (Schritt 15) | `crates/contextra-text/PLAN.md` §14 |
| `contextra-infer-http` | `EmbeddingProvider`, `From<EmbeddingError>` (Schritt 11); LLM-Impls entfallen (Schritt 13) | `crates/contextra-infer-http/PLAN.md` §14 |
| `contextra-graph` | ✔ `SourceScope`, `GraphIndex` synchron; `StorageEngine` entfällt (`G7`, Schritt 14) | `crates/contextra-graph/PLAN.md` §14 |
| `contextra-checkpoint` | ✔ `BackupSource` im Port; `Checkpoint`-Trait nach Zähler (Schritt 10) | `crates/contextra-checkpoint/PLAN.md` §14 |
| `contextra-crypto` | nutzt `Vfs::write_atomic_private` (fail-closed, `D-123`); Test in Schritt 8 | `crates/contextra-crypto/PLAN.md` §14 |
| `contextra-arch-tests` | Gates aus den Schritten 6, 10, 13, 14, 15 (ältere ✔) | `tests/arch/PLAN.md` §14 |
| `contextra-engine` | SPEC-HO A4: Schritt 17 vor `engine` 29 | `crates/contextra-engine/PLAN.md` §14 |
| `contextra-store` | SPEC-HO A2/A4: `store` 16 und Journal-Replay zu den Schritten 16, 17 | `crates/contextra-store/PLAN.md` §14 |
| `contextra-types` | SPEC-HO: `ports` 16 (`KeyScope`) unabhängig von `types` 6 | `crates/contextra-types/PLAN.md` §14 |

Außerhalb der Tabelle: `contextra` und `contextra-mcp` nutzen `EmbeddingProvider`; `mcp/src/config.rs` verliert den Generator in Schritt 13. Beide Pläne führen `ports` nicht als Partnerzeile, die Änderungen sind dort Teil von `F1.8`.

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | `D-127` |
| 09.12.2026 | `3a055b970` | Schritt 1 (`V3E`): Vertrag von `CommitApplier` im Trait-Doc mit Doc-Test | `D-127`, `D-90`, `D-72` |
| 09.12.2026 | `plan/crypto-s6` | `Vfs::write_atomic_private` neu (fail-closed); `Arc<T>` leitet weiter | `D-123` |
| 09.12.2026 | `plan/store-s2` | `apply_batch`/`freeze_at` im Store-Pfad belegt | `D-127`, `ST-02`, `ST-13` |
| 10.12.2026 | `store WPS-03` | `CommitApplier::restore(&FrozenViews)` ohne Default; `NoopCommitApplier` ohne Wirkung | E-5, `SB-01` |
| 10.12.2026 | `HEAD` | Gegenstück graph `G5`: `GraphIndex` über `&dyn SourceScope` | `D-150` |
| 10.12.2026 | `HEAD` | Schritt 2 (`F1.3`): Vertragsmodule und Features nach `testkit` | `D-127`, `R-12` |
| 11.12.2026 | `dd639cc` | Revision 2: Ist-Stand neu gezählt; Index-Traits als asynchron erkannt; `StorageEngine`-Rückbau; `ahash`; `ConfigFingerprint` | `D-127` |
| 11.12.2026 | `HEAD` | Schritte 3, 4, 5 erledigt; `BackupSource` synchron | `D-61`, `W-131`, `D-137`, `D-72` |
| 2026-12-13 | `c66c4cdf1` | Abschnitt „Vorrang: Rev. 14“ ergänzt; nur Planänderung | `D-168` |
| 2026-12-13 | `84b1f1294` | **Revision 3:** Coverage-Baseline gemessen (63,1 % Zeilen); Befunde `PP-1` bis `PP-7` (`Arc`-Lücke `set_readonly` mit Rot-Test, `Noop`-Vertragsbruch, Fehlerklasse im Embedding, `StorageEngine` asynchron, Index-Traits ohne Aufrufer, 13 Items ohne Nutzer, Kommentarhygiene); Entscheidungen `PE-1` bis `PE-9`; Schritte 6 bis 15 neu geschnitten (alte Schritte 6 bis 8 aufgegangen in 15, 14 und „Reranker ohne Schritt“); Rev.-14-Phasenzuordnung. Nur Planänderung, kein Code | `D-127`, `D-156`, `D-168`, `D-169` |
| 14.12.2026 | `707c2a3ab` | Einarbeitung SPEC-HO (nur Plan, kein Code): neue Schritte 16–18, §3, §8, §14. | – |
| 14.12.2026 | `HEAD` | Schritt 17 (`SPEC-HO A4`) umgesetzt: `StagedOp::Retire` trägt `gen: GenerationId`, Vertragstest `staged_retire_carries_generation` ergänzt und grün (`store` 16 und `engine`-Aufrufer im selben Zug nachgezogen). | `SPEC-HO A4` |
