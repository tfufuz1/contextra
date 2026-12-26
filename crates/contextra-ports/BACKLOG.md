# Backlog: `contextra-ports`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-ports --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-ports`).
- **Änderungen wirken auf:** `store`, `engine`, `vector`, `text`, `crypto`, `infer-http`, `mcp`, Fassade.
- **Neue Kennungen:** `B-150` bis `B-199`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-151` | P3 | `BootClock` hat noch keine Linux-Umsetzung über `contextra_sys::boot_id`/`boot_sample`. Sie gehört nach `contextra-store` (Ring 1, darf von `ports` und `sys` abhängen; `sys` hat `may_depend_on = []`, `ports` bleibt I/O-frei). Roter Test: unter Linux liefert `boot_uuid()` der Umsetzung `Some`. | — | `D-202` | Statisch geprüft |
| `B-152` | P1 | Synchrone Ports für `Single-Truth-8R`: Teil A und B (`CommitSink`, `CommitHandle`, `KvCursor::advance_stoppable`, `PhysicalEraseOutcome`) angelegt. Offen: Umsetzung im Store (`DR1-16`, `KvCursor` für `BorrowingScan`), Gate gegen `commit_opaque_blocking` in Ring 3 (`DR1-20`), Konformanztest mit verzögertem VFS in `contextra-testkit`. `Vfs9` entfällt (`D-217`). | — | `D-207`, `D-209`, `D-211` | Statisch geprüft |
| `B-153` | P2 | `StorageEngine` (27 `BoxFuture`-Methoden), `KvPair`, `MAX_SCAN_MERGE_ACCUMULATOR`, `FrozenViews` und `FrozenCollectionView` entfernen, sobald kein Aufrufer mehr existiert (`Single-Truth-8R` Phase 3 `C5.4`). | `B-537` | `D-194`, `D-207`, `D-211` | Soll |
| `B-154` | P3 | `SyncTextIndex` hat seit `B-405` keine Umsetzung mehr (`TextTail` implementiert ihn nicht, die Engine nutzt `search_stoppable` direkt); nur `contextra-testkit` (`assert_text_index_contract`) und der `Arc`-Blanket hängen daran. Zusammen mit beiden entfernen. | — | `D-179` | Statisch geprüft |

## Spezifikationen

### `B-152`: Synchrone Ports des Zielkerns (`SPEC` §5.9 ist verbindlich)

- **Übergabe (`DR1-04`).** `src/commit_sink.rs`: `CommitHandle: Future<Output = CommitOutcome> + Send + Unpin`, `poll_seq -> CommitStatus` (offen, bestätigt, abgelehnt, unbekannt), Fristablauf = `DurabilityOutcomeUnknown`; `CommitSink` mit Weiterleitungen für `Arc`/`Box`. `advance_stoppable` hat bewusst keine Standardumsetzung (abweichend von `SPEC-IMPL-DR1.md §4.5`): Ohne Sicht auf übersprungene Einträge wäre der Abbruchvertrag nicht einhaltbar. Tests in `tests/port_vertraege.rs`.

- **Kanonische Verträge.** `SPEC` §5.9 und `D-207` Abschnitte 3.2/3.3. Die frühere Fassung dieses Eintrags nannte nur `D-207` und blieb damit hinter dem Commit-Vertrag zurück; maßgeblich ist jetzt:
  - `KvRead` (synchron: `seq`, `get`, `get_many_sorted` mit **Aufrufer-Puffer**, `cursor`), `KvCursor` (`advance`, `seek`).
  - `CommitSink::submit_opaque(lane, ops) -> Result<Box<dyn CommitHandle>>` — **nicht-blockierend**. `CommitHandle` trägt `wait`, `wait_timeout` und `poll_seq`. Eine blockierende Bequemlichkeitsform (`commit_opaque_blocking`) ist als Default-Methode zulässig, aber auf Verwaltungs- und CLI-Pfade beschränkt.
  - `IndexCache` (Persistenz ableitbarer Schichten mit `covered_seq` + `fingerprint`), `BackupSource`. Dateizugriff bleibt bei `Vfs` (`D-217`).
- **Befund zum Ist-Stand (statisch geprüft).**
  - `CommitApplier::apply_batch(&DurableBatch)` existiert bereits (`src/commit_applier.rs:375-379`); `DurableBatch` (Z. 237-243) führt `ops: Vec<WalOp>` — also **besitzende** Werte. Die verlangte Form mit geliehenen Werten ist daher keine Ergänzung an derselben Methode, sondern eine **zweite** Methode `apply_view(&DurableView<'_>)`. Der Eintrag forderte „nur ergänzen, nichts entfernen" und zugleich eine geänderte Signatur — das war in sich widersprüchlich und ist hiermit aufgelöst: `apply_batch` bleibt, bis `B-153` den alten Kern entfernt.
  - `VfsFile::preallocate(offset, len)` existiert bereits als Default-Methode (`src/vfs.rs:174`). Offen ist nur `fs_class` — im Crate nicht vorhanden.
- **Umsetzung.** Die neuen Traits in eigenen Modulen anlegen, nichts an bestehenden Traits ändern. `Vfs` erhält `fs_class(&self, path: &Path) -> Result<FsClass>`; `FsClass` existiert bereits in `contextra-types` (`src/error.rs` ab Z. 246) und wird **nicht** zweitdefiniert (`R-14`).
- **Roter Test zuerst.** Ein Konformanztest in `contextra-testkit`, der gegen jeden `CommitSink` prüft: `submit_opaque` kehrt zurück, **bevor** die Dauerhaftigkeit feststeht (messbar über ein verzögertes Test-VFS), und `poll_seq` liefert vorher `CommitStatus::Pending`. Vor der Umsetzung rot.
- **Abnahme.** `contextra-ports` bleibt frei von `tokio` (`INV-LAYER-2`, Gate in `tests/arch`); kein `async fn` und kein `BoxFuture` in den neuen Traits; `cargo test -p contextra-ports --locked` grün.
- **Fallstricke.** `Box<dyn CommitHandle>` statt eines zugeordneten Typs ist Absicht: `CommitSink` muss objektsicher bleiben, weil Ring 3 ihn als `Arc<dyn CommitSink>` hält. `wait(self: Box<Self>)` verbraucht das Handle, damit ein Ticket nicht zweimal abgewartet wird.

### `B-151`: Linux-Umsetzung von `BootClock`

- **Stand.** Port samt `boot_uuid` (Default `None`) und `Arc<T>`-Weiterleitung ist geprüft. `contextra-sys/src/boot.rs` liest Boot-Kennung und `CLOCK_BOOTTIME`.
- **Offen.** `impl BootClock` in `contextra-store`, für den `boot_epoch` im Superblock (`SPEC` §5.3).
- **Fallstrick.** `/proc` ist in Containern nicht zwingend vorhanden; ein fehlender Pfad liefert `None` und führt **nicht** zum Abbruch des Öffnens.

### `B-153`: Alte Ports entfernen (wartet auf `B-537`, `B-452`)

- Betrifft `StorageEngine` (**27** Methoden, alle mit `BoxFuture`, `src/storage.rs`), `KvPair`, `MAX_SCAN_MERGE_ACCUMULATOR`, `FrozenViews`, `FrozenCollectionView`.
- **Reihenfolge.** Erst entfernen, wenn `rg 'StorageEngine' crates/ --glob '*.rs'` außerhalb dieses Crates 0 Treffer liefert. Vorher ist das Entfernen ein Bruch, kein Aufräumen.

## Wissen für Änderungen

- **Collection-Drop-Port (`AP6`):** `CommitRequest::DropCollection { tenant, name, intent_key, intent_value }` und `WalOp::DropCollection { tenant, col }` (WAL-Tag `0x08`, sicheres `Debug`) in `src/commit_applier.rs` ergänzt.
- **Crypto-Shred-Port (`AP5`, `B-573`, `L-7`):** `KeyRevocationTarget` (0 Klartext; `kind` ∈ `{2=Subject, 3=Document, 4=Hold}`, `id_hash: [u8; 16]`) sowie Default-Methoden `ErasureKernel::accept_with_keys` und `ErasureKernel::destroy_keys` in `src/erasure.rs` ergänzt (abwärtskompatibel nach `D-194`).
- **Versiegelte Vektoren/Chunks (`D-229` Teilschritt 5, `B-734`):** `WalOp::PutSealedVector` (WAL-Tag `0x07`) und `StagedOp::PutSealedChunk` in `src/commit_applier.rs` ergänzt (mit sicherem `Debug` ohne Nutzlast-Klartext; 1:1-Slotzählung mit `StagedOp::PutChunk`).
- **Index-Cache-Nutzlast (`B-43e`, `DR2-09`):** `src/index_cache_format.rs`, öffentlich `seal_index_cache`, `open_index_cache`, `CacheMiss`, `CacheReader`, `IndexCacheKind`, `INDEX_CACHE_HEADER_LEN`, `MAX_INDEX_CACHE_BYTES`. Layout: `docs/SPEC-IMPL-DR2.md` §4.0. Jeder Zähler aus den Daten geht durch `CacheReader::count`.
- Geprüft: `cargo test -p contextra-ports --locked --lib index_cache_format` (Bitfehler, Kürzungen, Größenbomben, Zufallsbytes, je Prüfung eine Rot-Probe).
- **Offen (`B-152`, Store):** Umsetzung von `IndexCache` mit dem Dateilayout aus §4.1 (Verschlüsselung, atomarer Tausch). Ohne sie wird keine Nutzlast gespeichert.

- Das Crate bleibt frei von `tokio` (`INV-LAYER-2`). Die Tokio-Umsetzung eines Ports gehört in `contextra-engine` oder `contextra`.
- `LayerWitness` wird ausschließlich über `ScanSession::finish` erzeugt (`INV-WITNESS-MINT-1`); niemals `Default`, `Deserialize` oder öffentlichen Konstruktor hinzufügen.

## Abgebrochene Prüfwelle 2026-12-26

Arbeit auf Wunsch des Besitzers abgebrochen. Zweig `wt/prod-ports` (`5d9539dc1`, Worktree `../contextra-wt/prod-ports`), **nicht in `main`**. Code für B-155 bis B-160 geschrieben (nur rustfmt).

Nächster Schritt: Zweig auf `main` rebasen, Tests, beide Clippy-Läufe, Zero-Panic-Lauf und Rot-Proben ausführen, erst dann integrieren.

Befunde aus dieser Welle, für `main` offen:

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-155` | P1 | `CommitRequest` hat abgeleitetes `Debug` (`src/commit_applier.rs`): `CompactCutover` gibt Manifest-Bytes, `DropCollection` (`AP6`) Absichtsschlüssel, Absichtswert und Collection-Namen im Klartext in Protokolle. Lösung: eigenes `Debug` mit Längen. | Prüflauf | `SPEC §9.2.1` | Statisch geprüft |
| `B-156` | P2 | `ContextSegment` (Chunk-Text), `EgressDecision::Redact` (Nutzlast) und `GroundingAssessment::reason` erscheinen im `Debug` im Klartext (`src/embedding.rs`, `src/policy.rs`, `src/lifecycle.rs`). | Prüflauf | `SPEC §9.2.1` | Statisch geprüft |
| `B-157` | P2 | `VfsFile::read_verified`, Standardfassung (`src/vfs.rs`): ein einziger `read_at`, ein Teil-Read liefert still einen gekürzten Puffer; `vec![0; len]` belegt jede Länge vorab (Abbruch bei beschädigtem Längenfeld). | Prüflauf | — | Statisch geprüft |
| `B-158` | P3 | `StorageEngine::scan_prefix_bounded`, Standardfassung: `limit == 0` liefert alle Treffer statt keinem (`LsmStorage` liefert leer). | Prüflauf | — | Statisch geprüft |
| `B-159` | P3 | `HistogramState::observe` (`src/metrics.rs`): ein `NaN` oder `inf` verdirbt `sum` dauerhaft. | Prüflauf | — | Statisch geprüft |
| `B-160` | P3 | `ManualTimer` (`src/clock.rs`): vergiftete Sperre wird verschluckt, die Future hängt dann; jeder erneute `poll` hängt denselben Waker noch einmal an. | Prüflauf | — | Statisch geprüft |
| `B-161` | P3 | `InMemoryMetricsSink`: Zahl der Label-Kombinationen unbegrenzt, `MetricKey::new` belegt je Aufruf neu (auch auf dem Lesepfad der Zähler). Erst messen (`B-162`), dann entscheiden. | `B-162` | — | Statisch geprüft |
| `B-163` | P3 | `LayerWitness::new` (`src/scanner/witness.rs`) meldet für `ScanTechnique::NeedleScan` `MeasureKind::Sample { n, total: n }`: Eine Stichprobe behauptet damit, alle Einheiten gesehen zu haben. Außerhalb liest derzeit niemand `measure_kind()`; die Gesamtzahl müsste die `ScanSession` erfassen (ergänzende Methode). | — | — | Ungeprüft |
| `B-162` | P3 | Kein Bench-Ziel für `KeyScope::contains` (linear über bis zu 4096 Regeln), `compute_plan_hash`, `seal_index_cache`/`open_index_cache` und `MetricsSink::record_*`. Braucht `criterion` als Dev-Abhängigkeit (ändert `Cargo.lock`). | Freigabe für `Cargo.lock` | — | Statisch geprüft |
