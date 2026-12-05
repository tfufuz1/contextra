# Architektur-Neuentscheidung: Vertikale Verschmelzung (Rev. 9, 2026-12-05)

> **Rolle:** Herleitung und Belege zu `D-66`…`D-76` (`docs/ENTSCHEIDUNGEN.md` §1f) und Erratum `E-50` (`docs/SPEC.md` Anhang A).
> **Auftrag:** Neuentscheidung durch den Nutzer, **ohne Bindung** an frühere Festlegungen in SPEC, Register, `capabilities.toml` und `AGENTS.md`. Frühere Entscheidungen gelten nur, soweit sie hier bestätigt werden.
> **Geprüfter HEAD:** `ad9f3cd99`. **Prüfart:** statisch. Nichts wurde kompiliert, getestet oder gemessen. Jede Code-Aussage ist an der genannten Zeile gelesen. „Hypothese“ bedeutet: Die Struktur ist belegt, die Wirkung nicht. „≈“ kennzeichnet eine Schätzung.
> **Quellen:** eigene Code-Lektüre sowie eine unabhängige Zweitanalyse („Architekturbericht zur vertikalen Integration v2“, gleicher HEAD). Deren Befunde wurden nur übernommen, wenn sie hier erneut an der Zeile bestätigt wurden (Spalte „Quelle“: **E** = eigene Lektüre, **Z** = Zweitanalyse, an der Zeile nachgeprüft).

## 0. Kernaussage

Die Eigenbauten teilen sich einen Prozess, aber nicht dieselbe Wahrheit:

1. **Zwei Uhren.** Der LSM zählt Sequenzen je Operation, die Engine TxIds je Transaktion. Der HNSW vergleicht beide miteinander.
2. **Saga statt Commit.** Ein Insert besteht aus vier durablen Commits. Die Kompensation **löscht**, statt den Vorzustand wiederherzustellen.
3. **Der HNSW lebt nur im RAM.** Er wird bei jedem Öffnen aus JSON neu gebaut. Die Persistenzschicht (2 399 Zeilen) hat keinen Produktionsaufrufer.
4. **Hash-IDs statt dichter Nummern.** Bitmaps für Rechte, Löschung und Filter sind deshalb nicht effizient möglich.

Ein Eigenbau gewinnt gegen „Postgres + pgvector + Tantivy“ nur dort, wo er diese Grenzen auflöst: Ein Commit trägt Dokument und alle Index-Deltas, eine Sequenz gilt für alle Signale, ein Slot-Raum dient Vektor, Text, Filter, Rechten und Löschmaske, und ein Flush persistiert alle Spalten in einem Manifest-Eintrag. Daraus entsteht, was ein Verbund nicht bieten kann: atomare Hybrid-Sichtbarkeit zu genau einem `CommitSeq`, eine Löschmaske für alle Signale, Hydration ohne Serialisierungsgrenze und ein `fsync` je Bündel.

Ein Wechsel auf `redb` (bisher `D-60`) löst keinen dieser Befunde. Sie liegen in `engine` und `vector`, nicht im KV-Speicher.

---

## 1. Befunde (verifiziert; nicht bereits im Backlog)

### 1.1 Sequenz und Sichtbarkeit

| ID | Beleg | Q | Befund | Wirkung |
|---|---|---|---|---|
| **A-01** | `crates/contextra-vector/src/hnsw/vector_index_impl.rs:289-307`; `crates/contextra-store/src/lsm/ops/write.rs:597-598` (`assign_commit_sequences`); `crates/contextra-engine/src/collection/tx.rs:18`; `crates/contextra-engine/src/collection/crud/read.rs:30-31` | E, Z | HNSW stempelt `insert_seq = tx.inner()` (Engine-TxId). Abfragen pinnen `storage.last_seq_no()` (LSM-Sequenz je Operation). `is_visible` vergleicht beide Einheiten. | `search_at` ist semantisch falsch. Der Hybridpfad umgeht es: Er ruft `search_filtered` **ohne** Sequenz auf (`crates/contextra-engine/src/collection/search/filtered.rs:219`) und verwirft Unsichtbares erst bei der Hydration. Jeder verworfene Kandidat kostet einen Store-Lesezugriff, einen JSON-Parse und einen Top-k-Platz bis zum Nachladen (Hypothese). |
| **A-02** | `crates/contextra-engine/src/collection/mod.rs:585-609` (`let tx = self.allocate_tx()?` einmal für alle) | Z | Nach jedem Neustart tragen **alle** Vektoren dieselbe `insert_seq`. | Snapshot-Isolation im Vektorindex gilt nur zwischen zwei Neustarts. |
| **A-03** | `crates/contextra-vector/src/hnsw/vector_index_impl.rs:346-351` (`guard.clone()`); `crates/contextra-vector/src/hnsw/seq_log.rs:194-211` (`is_visible`, Vollscan über `entries`) | E, Z | Jede Snapshot-Suche kopiert das gesamte Versionsprotokoll und prüft **jeden Kandidaten mit einem Durchlauf über alle Einträge**. | `O(Kandidaten × Protokolllänge)` je Suche, Kopie in Höhe der Protokollgröße. |
| **A-04** | `crates/contextra-vector/src/hnsw/types.rs:663` (`compact_seq_log`); Aufrufer nur in Tests | Z | Das Versionsprotokoll wird nie verdichtet. | Unbegrenztes Wachstum (P2); A-03 wird mit der Lebensdauer schlechter. |

### 1.2 Commit, Atomarität, Kompensation

| ID | Beleg | Q | Befund | Wirkung |
|---|---|---|---|---|
| **A-05** | `crates/contextra-engine/src/transaction/db_transaction_commit.rs:224-260` (Intent), `:262` (Daten), `:278-296` (Stage 1), `:357-385` (Committed, bis 3 Versuche mit `sleep`) | E, Z | **Vier durable Store-Commits je Transaktion.** | `Synced` ⇒ 4 `fsync`. Mit `journal_append/append_always_sync` = 5,77 ms (R1) ≈ 23 ms je Dokument ⇒ **≈ 40 Dokumente/s**. Gate „Ingest ≥ 2000 Chunks/s“ ist strukturell unerreichbar. |
| **A-06** | `db_transaction_commit.rs:262` und danach `:299` (`commit_text_staged`), `:325`; `crates/contextra-text/src/inverted/index_struct.rs:768-771` | E, Z | Text-Postings werden **nach** dem durablen Daten-Commit unter derselben TxId geschrieben und mit einem **fünften** `storage.commit(tx)` festgeschrieben. Der Kommentar „atomically across all 4 indices“ (`:130`) ist falsch. | Dokument und Postings liegen in verschiedenen WAL-Batches; Leser sehen das Dokument vor dem Textindex. |
| **A-07** | `crates/contextra-engine/src/transaction/compensating_actions.rs:255-285` (HNSW `index.delete`), `:300-330` (Text `delete_document`) | Z | **Die Kompensation löscht, statt wiederherzustellen.** | Ein gescheitertes Update eines bestehenden Dokuments stellt den alten KV-Wert wieder her, während Vektor und Postings fehlen: Das Dokument ist nicht mehr auffindbar (Hypothese zur Erreichbarkeit). |
| **A-08** | `db_transaction_commit.rs:336-348` | E, Z | `CompensateGraphAction` wird nach dem letzten fehlbaren Schritt eingereiht und ist **unerreichbar**. Hyperkanten werden von keiner Aktion zurückgerollt. | Toter Code mit falschem Sicherheitsversprechen. |
| **A-09** | `db_transaction_commit.rs:285-296,357-391` (`if let Ok`, `let _ =`, `b"{}"`-Ersatzmarker) | Z | Fehler der Stage- und Committed-Marker werden verschluckt; `commit` meldet trotzdem `Ok(())`. | Zustand „commit-uncertain“ ohne Signal an den Aufrufer. |
| **A-10** | `db_transaction_commit.rs:318-323` (`TenantId::try_new(1)`) | E, Z | Die HNSW-Kompensation läuft immer mit Mandant 1. | Rollback im falschen Mandanten. |
| **A-11** | `db_transaction_commit.rs:357-374`; `crates/contextra-engine/src/contextra_impl/lifecycle.rs:413-436`; `delete` nur in `crates/contextra-engine/src/collection/maintenance.rs:239,368` | E | Committete Intents werden nie gelöscht; der Start scannt sie alle. | Ein Key je Transaktion für immer; die Startzeit wächst linear mit der Historie. |
| **A-12** | `crates/contextra-engine/src/collection/crud/insert.rs:323,344-351,359-362` | E, Z | Drei Lesezugriffe vor jedem Insert (Kollisionsprüfung und zwei Altwerte für die Kompensation), die Altwerte mit `u64::MAX` statt mit dem Snapshot der Transaktion. | Unnötige Latenz; die Kompensation kann einen nie gesehenen Zustand „wiederherstellen“. |

### 1.3 Speicher, Start, Datenmodell

| ID | Beleg | Q | Befund | Wirkung |
|---|---|---|---|---|
| **A-13** | `crates/contextra-engine/src/collection/mod.rs:579-609`; Aufrufer `crates/contextra-engine/src/contextra_impl/collections.rs:158,273` | E, Z | `load_index` lädt die **gesamte** Collection per `scan_prefix` als `Vec`, parst jedes Dokument aus JSON und baut den HNSW neu (`ef_construction = 200`). Nicht parsbare Dokumente werden still übersprungen (`Err(_) => continue`). | Gate „Kaltstart ≤ 1 s bei 100k Chunks“ strukturell verfehlt; RAM-Spitze in Höhe der Collection; stiller Datenverlust im Index. |
| **A-14** | `crates/contextra-vector/src/hnsw/types.rs:600-604,795-801,1190-1212`; kein Aufrufer in `engine`, `contextra`, `mcp`, `checkpoint` | E, Z | `save`/`save_sync`/`load_mmap` sind im Produkt unverdrahtet; `crates/contextra-vector/src/persistence/` (≈ 2 400 Zeilen) ist toter Produktcode. | P2 („mmap, begrenztes RAM“) ist im Produktpfad nicht erfüllt. |
| **A-15** | `crates/contextra-engine/src/collection/mod.rs:81-101`; `insert.rs:337-364` | E, Z | Das Embedding wird als JSON-Zahlenarray im `user_key` gespeichert und ist die **einzige** dauerhafte Quelle der Vektoren. `metadata` inklusive `"text"` steht zusätzlich in `StoredDocumentMeta` unter `doc_key`. | 384 d: ≈ 4 KB JSON statt 1 536 B; der Text liegt doppelt in WAL, MemTable, SST und jeder Compaction. |
| **A-16** | `crates/contextra-vector/src` (kein `flat`-Pfad), `D-53` | Z | Der beschlossene Flat-Scan existiert nicht (nur die Testreferenz `acorn/naive_reference.rs`). | Gates aus `D-53` sind weder erfüllt noch messbar. |
| **A-17** | `insert.rs:375-378`; `collections.rs:130-133`; `crates/contextra-engine/Cargo.toml:26,42-49` | E | Jeder Insert staged einen Graph-Knoten; jede Collection lädt `CsrGraph`; `contextra-graph` ist Pflichtabhängigkeit. | Arbeit und RAM für ein Signal, das standardmäßig aus ist (`D-58`). |
| **A-18** | `crates/contextra-text/src/inverted/scanner.rs:78-83,135,204` | E | `futures::executor::block_on` auf Store-Futures. | Blockierter Tokio-Worker, Deadlock-Gefahr; Symptom asynchroner Traits für reine RAM-Indizes. |
| **A-19** | `crates/contextra-mcp/src/server_tools.rs:306` | E | Der MCP-Ingest schreibt jeden Chunk als eigene Transaktion, obwohl `insert_many` existiert. | Mit A-05: 4–5 `fsync` **je Chunk**. |
| **A-20** | `insert.rs:19-99` | E, Z | `insert_text_only` und `upsert_text_only` sind bis auf einen Aufruf identisch. | Wartbarkeit; entfällt mit `D-67`. |

**Bereits dokumentiert, nur als Bezug:** `O(df)`-Rewrite und Cross-Tx-Leak der `plb:`-Postings (`crates/contextra-text/PLAN.md` N-02, N-03, N-07), Hydration vor der Fusion (`K-004`), sequentielle Signale und fehlender `FilterIndex` (`P-17`), Writer im Suchpfad (`K-013`), BLAKE3-Vollhash beim mmap-Open (`V-14`).

**Nicht aufgenommen (Zweitanalyse, hier nicht nachgeprüft):** N-01b (Zeitstempel als TxId in `temporal_filter.rs:207`), N-18 (Rückgabe von `execute_rollback`), N-24 (Relink im Suchpfad). Sie sind als Tests T-15, T-7b und T-17 in `TASKS.md` `V0` aufgenommen, die sie bestätigen oder widerlegen.

---

## 2. Entscheidungen

Wortlaut in `docs/ENTSCHEIDUNGEN.md` §1f; hier die Begründung, warum jede Entscheidung an der Wurzel ansetzt.

### D-66 Eine Sequenzdomäne: `CommitSeq`
**Wurzel:** A-01, A-02. Zwei Zähler gibt es, weil jede Schicht ihre eigene Zeit führt. Ein Typ, den der Compiler prüft, schließt die Verwechslung aus, statt sie zu testen.
**Lösung:** `CommitSeq(u64)` in `contextra-types`, vergeben vom Store **einmal je Commit-Batch**; alle Einträge eines Batches tragen dieselbe Sequenz. `TxId` bleibt reine Identität eines offenen Puffers und lässt sich nicht in `CommitSeq` umwandeln. Alle Sichtbarkeitsprüfungen nehmen `CommitSeq`. `u64::MAX` im Query-Pfad wird per `clippy::disallowed_methods` bzw. eine API ohne „latest“-Abkürzung unmöglich. Zeitbezüge (`as_of`, TTL) werden einmal über einen Zeit→Sequenz-Index des Stores übersetzt.

### D-67 Ein Commit, ein WAL-Batch, ein `fsync`; Indizes sind abgeleitete Sichten
**Wurzel:** A-05 bis A-12. Die Saga existiert nur, weil die Indizes als fremde Systeme mit eigenem Commit behandelt werden. Im selben Prozess braucht es keine Kompensation, sondern Determinismus.
**Lösung:**
1. Validierung (Dimension, NaN/Inf, Textgröße, Fingerprint, Slot-Vergabe) **vor** dem Append. Danach kann nichts mehr fachlich scheitern.
2. Der Store schreibt einen typisierten Batch-Frame mit **einem** `fsync` (Group-Commit bleibt). Er enthält logische Operationen: `PutRecord{slot, record}`, `PutVector{slot, f32[]}`, `Retire{slot}`, `PutManifest{doc_key, …}`, `KvPut/KvDelete`.
3. Nach dem durablen Append wendet der Commit-Pfad die Operationen unter der Batch-`CommitSeq` auf MemTable und RAM-Sichten an und publiziert erst danach `visible_seq`. Tokenisierung und SQ8-Kodierung liegen vor dem Append. Die Anwendung ist rein, schnell und begrenzt; der teure HNSW-Einbau ist entkoppelt (`D-70`).
4. Recovery = Replay ab dem kleinsten `applied_seq` der persistierten Sichten (`D-69`). Scheitert eine Sicht beim Öffnen, wird **diese** Sicht aus den Segmenten bzw. dem WAL neu aufgebaut. Daten werden dabei nie gelöscht.
**Rückbau:** `crates/contextra-engine/src/transaction/{intent,compensating_actions,cleanup,db_transaction_commit,db_transaction_rollback}.rs`, die Intent-Recovery in `lifecycle.rs`/`maintenance.rs` und die Altwert-Lesezugriffe; `DbTransaction` wird ein reiner Batch-Builder. Vorhandene `__tx_intent:`/`\x03`-Keys werden bei der Migration gelöscht.

### D-68 Dichte Slots, append-only, eine Sichtbarkeitstabelle
**Wurzel:** A-01 bis A-04, Hash-IDs ohne Dichte. Sichtbarkeit wird heute in jedem Index separat geführt (HNSW-`seq_log`, Text-Tombstone-Keys je Term, Graph-Tombstones). Das ist dreimal dieselbe Wahrheit, dreimal anders falsch.
**Lösung:** Jeder Chunk erhält bei seinem Schreiben einen dichten `ChunkSlot(u32)` je Collection. Slots sind **append-only**: Ein Update vergibt einen neuen Slot und setzt den alten auf `Retire`. Kein Index ändert je einen bestehenden Eintrag inhaltlich. Die Collection führt **eine** Sichtbarkeitstabelle `ins_seq[slot]`, `ret_seq[slot]` (16 B je Slot, RAM, mit dem Flush persistiert): `visible(slot, s) = ins_seq ≤ s < ret_seq`. Alle Signale prüfen in `O(1)` gegen sie. `seq_log.rs`, die Text-Tombstone-Keys `tbs:` und `deleted_nodes` entfallen. Eine Renummerierung erfolgt nur in `compact()` als neue Generation mit atomarem Manifest-Tausch. Externe Identität bleibt `(doc_key, chunk_index)`. Die `xxh3`-Chunk-ID mit Kollisionsprüfung aus `D-49` entfällt.

### D-69 Spaltenlayout und verschmolzener Flush
**Wurzel:** A-13, A-14, A-15. Persistenz ist heute je Index Privatsache (oder fehlt), deshalb muss beim Start alles neu abgeleitet werden.
**Lösung:**
- **Datensatz** `r:{slot}` im LSM: binärer Header (Version, `doc_key`, `chunk_index`, `section_id`, Flags) plus Metadaten in kompakter Kodierung plus Chunk-Text **einmal**. `doc_key → [slots]` im Dokument-Manifest (`D-49`). Kein JSON und kein Vektor im Datensatz.
- **Vektorspalte:** append-only Segmentdateien `vec-{gen}-{n}.seg`, slot-geordnet: f32-Zeilen (Rescoring) und SQ8-Zeilen (Scan/Traversierung), per `mmap` gelesen, außerhalb der LSM-Compaction (keine Schreibverstärkung für den größten Payload).
- **Textspalte:** unveränderliche Posting-Segmente (Term-Lexikon + slot-delta-kodierte Postings + Längen), ein RAM-Segment für den Tail; Segment-Merge im Hintergrund. `plb:`/`pl:`/`dl:`/`fw:`/`tbs:`-Keys entfallen (löst N-02, N-03, N-07 aus `crates/contextra-text/PLAN.md` an der Wurzel).
- **Verschmolzener Flush:** Flusht die MemTable bis `S`, schreibt derselbe Vorgang SST, Vektor-Tail-Segment, Text-RAM-Segment und Sichtbarkeitstabelle und referenziert alles in **einem** Manifest-Eintrag (`applied_seq = S`; Temp → `sync_all` → `rename` → `sync_dir`).
- **Start:** Manifest lesen, Segmente `mmap`en (Prüfsumme je Block lazy), WAL-Tail `> S` replayen. Kein `scan_prefix` über die Collection.

### D-70 Vektorpfad: Flat als Grundpfad, HNSW als Beschleuniger-Cache
**Wurzel:** A-13, A-16, `D-53` unumgesetzt. Weil der HNSW die einzige Suchstruktur ist, muss er vor der ersten Antwort fertig sein und bei jedem Commit synchron mitwachsen.
**Lösung:** Der exakte SIMD-Scan über SQ8 mit f32-Rescoring der Top `max(2k, 64)` ist der **Grundpfad**. Er gilt (a) für Collections unter `flat_threshold = 20 000` und (b) für den **Tail**, also Slots, die der HNSW noch nicht abdeckt. Der HNSW deckt einen Slot-Präfix `[0, covered)` ab und wird im Hintergrund parallel aus den Vektorsegmenten nachgeführt. Suche = `HNSW(covered) ∪ Flat(tail)`, beide gegen `QueryScope` geprüft. Ein Commit wartet nie auf den HNSW-Einbau. Der Tail ist begrenzt (Default 8 192 Slots, sonst Backpressure über `D-55`). Graph-Snapshot: beim Flush optional mit `covered` und Header; fehlt er oder ist er ungültig, startet die Suche sofort flach, und der Graph entsteht im Hintergrund. `crates/contextra-vector/src/persistence/` wird **genau** für diesen Snapshot verdrahtet; ungenutzte Teile werden gelöscht. SQ8 ist Default (`HnswConfig::quantize = true`).

### D-71 `QueryScope` als einziger Lese-Eingang
**Wurzel:** `search` ohne Sequenz, `search_at` als Trait-Default mit `CapabilityUnsupported`, Filter als `Fn(DocId)`-Closure, `ScopeConstraint` als `BTreeSet<DocId>`.
**Lösung:** `QueryScope { seq: CommitSeq, tenant: TenantId, allowed: RoaringBitmap /* ChunkSlot */, exclude_tainted: bool }` entsteht einmal je Anfrage aus Pin, Mandant, `FilterIndex`, ACL-Bitmaps (`D-54`) und Taint-Bitmap. Jeder Suchpfad (Flat, HNSW, Text, Graph, Hydration) nimmt **nur** `&QueryScope`. Varianten ohne Scope existieren nicht. Taint: Eine Prompt-Injection-Markierung beim Ingest setzt ein Bit in der Taint-Bitmap; markierte Chunks belegen so keinen Top-k-Platz (heute wirkt der Wächter erst nach der Suche, `crates/contextra-mcp/src/server_tools.rs:91,388`).

### D-72 Synchrone Index-Traits
**Wurzel:** A-18; `async fn` auf reinen RAM-Strukturen erzwingt Futures, `block_on` und Tokio-Abhängigkeiten in Ring 0.
**Lösung:** `VectorIndex`, `TextIndex` und `GraphIndex` sind synchron und berechnen nur. Die Engine verteilt CPU-Arbeit auf einen festen Rechen-Pool (`crates/contextra-vector/src/compute_pool.rs`). `async` bleibt an I/O-Rändern (Stdio, HTTP-Embedder, Store-Commit). Parallele Signale laufen über `rayon::join`.

### D-73 Graph als echte Option
**Wurzel:** A-17. **Lösung:** `contextra-graph` ist `optional = true` hinter Feature `graph` in `engine`, `contextra` und `cli`. Ohne Feature gibt es keinen Typ, kein Staging, kein Laden.

### D-74 Ingest in Bündeln
**Wurzel:** A-19 + A-05. **Lösung:** Ein Dokument mit allen Chunks ist eine Transaktion (`D-49`). Ingest (CLI und MCP) bündelt bis 64 Dokumente oder 4 MiB zu **einem** Commit (`D-51`).

### D-75 Kontext-Quittung ohne Fälschungsversprechen
**Wurzel:** Das Strategiepapier verspricht eine „fälschungssichere“ Quittung, R-7 schließt aber `ed25519-dalek` aus, und `crates/contextra-ports/src/report_signer.rs` ist nur ein Trait. **Lösung:** Die Quittung enthält `CommitSeq`, Modell-Fingerprint, BLAKE3 des `QueryScope` und BLAKE3 je gelieferten Chunk, optional mit HMAC über den Installationsschlüssel. Zugesichert wird **Reproduzierbarkeit und Konsistenz gegenüber Schlüsselinhabern**, nicht Fälschungssicherheit gegenüber Dritten. Das Wort „fälschungssicher“ wird in Doku und Marketing nicht verwendet.

### D-76 Reihenfolge: Pilotpfad
Neu gefasst nach der Prüfung des Strategiepapiers (§4): `V0` → `V1` → `V2` → `V3` → Ingest/Packer/ACL+Taint → Pilot; `V4`, `V5` und `F3.x` danach. Details und Gates in `TASKS.md` „Phase V“.

**Bestätigt:** eigener LSM, eigener Text-, Vektor- und Graph-Kern; Stdio-only MCP; Zero-Panic-Lints; `Clock`/`Rng`/`Vfs`-Nähte; Crash-Tests für jeden Durability-Pfad.
**Offen als Prüfauftrag (`PA-24`):** Braucht die Engine nach `D-67`/`D-68` (append-only Slots, Sperre je `doc_key`, ein Batch je Dokument) noch SSI aus `contextra-mvcc`, oder genügt Snapshot-Isolation mit First-Committer-Wins auf dem Dokument-Manifest? Kriterium: ein Test, der ohne SSI einen Anomaliefall auf Dokumentebene zeigt.

---

## 3. Erwartete Wirkung (Schätzung, vor Umsetzung zu messen)

| Größe | Heute | Nach Phase V |
|---|---|---|
| `fsync` je Dokument (`Synced`) | 4–5, im MCP-Ingest je Chunk | 1 je Bündel (≤ 64 Dokumente) |
| Bytes je Chunk (384 d) im LSM | ≈ 4 KB Vektor-JSON + 2× Text + Metadaten | Text 1× + Metadaten; Vektor 1 536 B + 384 B im Segment, nicht kompaktiert |
| Kaltstart 100k Chunks | vollständiger HNSW-Aufbau + JSON-Parse aller Dokumente | Manifest + `mmap` + WAL-Tail; Flat-Suche sofort |
| Sichtbarkeitsprüfung je Kandidat | `O(Protokolllänge)` + Kopie je Suche | `O(1)`, ohne Lock und Kopie |
| Löschung eines Chunks | Store-Tombstone + `T` Text-Tombstone-Keys + HNSW-Markierung | ein `Retire` (Bit + `ret_seq`) |
| Engine-Transaktionscode | `transaction/` 1 461 Zeilen + Recovery | Batch-Builder (Schätzung < 300 Zeilen) |

---

## 4. Prüfung des Strategiepapiers („vertikale Verschmelzung“, 2026-12-05)

Status: **bestätigt** (an der Zeile oder im Beleg gelesen), **teilweise**, **widerlegt**, **nicht belegt** (kein Beleg im Repo gefunden), **übernommen** (früher belegt, nicht erneut geprüft). Die Punkte, die die Zweitanalyse schon geprüft hat, stehen dort und werden hier nur bei abweichender Bewertung wiederholt.

| # | Aussage des Papiers | Status | Beleg / Anmerkung |
|---|---|---|---|
| P-1 | Workspace kompiliert, Clippy ohne Warnung | **nicht geprüft, Doku widersprüchlich** | `TASKS.md` §0 führt Clippy in 8 Crates als rot (Stand Rev. 7); `PROGRESS.log:31,46` meldet den Nullstand nur für `graph` und `engine`. Kein Workspace-Lauf in dieser Sitzung. |
| P-2 | 0 Panics im Store, Lesesperre ≈ 1 ns | übernommen | `K-001`, `K-011` |
| P-3 | Gruppen-Commit bündelt über 25 Transaktionen; 14 Mio. Fuzz-Läufe ohne Absturz | **nicht belegt** | Weder in `docs/` noch in `evidence/*/summary.md` gefunden. Bis zu einem Beleg nicht als Verkaufsargument verwenden. |
| P-4 | Hybrid gewichtet stumpf zu gleichen Dritteln | **bestätigt** — und ein **Beschluss ≠ Code** | `crates/contextra-engine/src/fusion.rs:21`, `crates/contextra-rank/src/fusion/types.rs:258-260`, `crates/contextra-rank/src/fusion/normalized.rs:191,202` (vier Stellen `1/3`). `K-005` und `docs/SPEC.md` §8.2 führen `1.0 / 0.65 / 0.35` als entschieden. → **A-21** |
| P-5 | Löschreparatur im HNSW verschlechtert den Recall | **teilweise** | `P-02` (0,436 nach 50 % Löschung) ist nur auf Zufallsdaten gemessen (`K-012`). Unter `flat_threshold` ist die Frage mit `D-70` gegenstandslos. |
| P-6 | Vektorsuche zieht je Anfrage eine Schreibsperre für Statistik | **teilweise** | `crates/contextra-vector/src/hnsw/core_search.rs:157-162` nur unter Feature `partial-index-rebuild` (nicht Default, `crates/contextra-vector/Cargo.toml:48`). Im Default-Build serialisieren `seq_log.write()` bei Pin/Unpin jede Snapshot-Suche (`crates/contextra-vector/src/hnsw/types.rs:80,87`). Beides entfällt mit `D-68`. |
| P-7 | Messläufe bei > 100 °C und Swap wurden als bestanden gestempelt | **teilweise** | `evidence/scale-20261204-6dce125f4/summary.md:12`: Status `PASS`, Qualität `INVALID`, 100,5 °C, 1 188 Swap-I/O. Die Spalte „Status“ ignoriert die Qualität. Die genannten „130 000 Seiten“ fand ich in den geprüften Läufen nicht. → `F0.5` (Runner fail-closed) bleibt Pflicht. |
| P-8 | Graph „weise abgeschaltet“ | **teilweise** | Beschluss `D-58`, aber Pflichtabhängigkeit und Arbeit je Insert (`A-17`) |
| P-9 | Prompt-Injection wird beim Einlesen markiert | **widerlegt** | Der Wächter wirkt nur auf Suchergebnisse (`crates/contextra-mcp/src/server_tools.rs:91,388`); keine Markierung beim Ingest. |
| P-10 | Flat-Scan „aktivieren“ | **widerlegt** | Existiert nicht (`A-16`); muss gebaut werden. |
| P-11 | „Fälschungssichere“ Kontext-Quittung | **widerlegt** | `D-75` |
| P-12 | Forensische Zeitreise: Checkpoint beweist Monate später byte-genau, was ein Agent sah, **und** dass ein gelöschter Datensatz entfernt war | **widerlegt (Widerspruch)** | Checkpoints sind eine Schicht der Löschkette und werden bei `erase` mitgelöscht (`crates/contextra-engine/src/erasure/registry.rs:12-19`); nur `ErasureException::LegalHold` (`crates/contextra-store/src/erasure/journal.rs:198`) hält sie zurück und **blockiert** damit die Löschung. Ein Checkpoint kann nicht gleichzeitig den Inhalt bewahren und dessen Löschung beweisen. → **A-22** |
| P-13 | Nachweis gegenüber Prüfern unter dem EU AI Act | **nicht zusagbar** | Rechtliche Compliance ist keine technische Eigenschaft der Engine; zugesagt werden nur Anwendungs- und Dateisystem-Garantien. |
| P-14 | „Fundament stark genug, Speicher einfrieren“ | **teilweise** | Für LSM-Interna (Range-Scan, Cache, Open/Close) richtig. **Falsch** für den Commit-Pfad: Ein Dokument-Manifest auf der heutigen Saga erbt vier `fsync`, die löschende Kompensation und die zwei Uhren (`A-05`, `A-07`, `A-01`). Der Fehler liegt in `engine`/`vector`, nicht im LSM. |
| P-15 | Gemeinsame Bitmaske aus Rechten **und** laufender Löschung | **übernommen als Verbesserung** | Heute prüft das G1-ReadGate je Schlüssel; als Bitmap in `QueryScope` wird es ein `AND` vor dem Ranking. → `D-71` präzisiert |
| P-16 | Stabile Kennungen unveränderter Chunks beim Re-Ingest für Prefix-Cache-Treffer | **übernommen als Verbesserung** | Mit `D-68` hätte jedes Ersetzen neue Slots vergeben. → `D-68` präzisiert: Chunks mit gleichem Inhalt und gleichem Fingerprint behalten ihren Slot. |
| P-17 | Leistungszahlen (redb ±, RRF 11 ms, Filter 809 µs, Hyperkante 515 µs, SST 9,4 µs, Open 50 ms) | übernommen | stimmen mit `docs/SPEC.md` §10.2 überein |
| P-18 | Vier-Wochen-Plan | **Schätzung, nicht prüfbar** | Reihenfolge übernommen, soweit sie nicht auf P-14 beruht; siehe `D-76` (Pilotpfad). |

**Neue Befunde aus der Prüfung:**

| ID | Beleg | Befund |
|---|---|---|
| **A-21** | `crates/contextra-engine/src/fusion.rs:21`, `crates/contextra-rank/src/fusion/types.rs:258-260`, `crates/contextra-rank/src/fusion/normalized.rs:191,202` | Die beschlossenen RRF-Gewichte (`K-005`, §8.2) stehen nicht im Code; der Default ist an vier Stellen gleichgewichtet. |
| **A-22** | `crates/contextra-engine/src/erasure/registry.rs:12-19`, `crates/contextra-store/src/erasure/journal.rs:198` | Checkpoint-Aufbewahrung und Löschgarantie schließen sich aus. Ein Produktversprechen, das beides zusagt, ist falsch. |

### Folgen für die Entscheidungen

- **`D-68` präzisiert:** Beim Ersetzen eines Dokuments behalten Chunks mit gleichem `blake3(Text ‖ heading_path)` und gleichem Fingerprint ihren Slot; nur geänderte Chunks bekommen neue Slots, entfallene werden `Retire`. Das spart Schreibvolumen und HNSW-Arbeit und hält Kontext-Pakete über Re-Ingests hinweg byte-gleich.
- **`D-71` präzisiert:** `QueryScope.allowed` enthält zusätzlich die Slots offener Löschjobs (G1 als Bitmap statt Prüfung je Schlüssel). `exclude_tainted` setzt der Aufrufer je Anfrage (MCP: Modus `privileged`); im Modus `research` bleiben markierte Chunks sichtbar, aber gekennzeichnet.
- **`D-75` präzisiert:** Die Quittung belegt Inhalte nur über Hashes. Checkpoints unterliegen `erase`; `LegalHold` ist eine ausdrückliche, in der Quittung und im Löschstatus sichtbare Ausnahme. Keine Aussage zu Rechtskonformität.
- **`D-76` neu gefasst (Pilotpfad):** Das Papier hat recht, dass das Produkt vor der Optimierung kommt, und unrecht, dass der Commit-Pfad dafür fertig ist. Reihenfolge bis zum Piloten: `V0` → `V1` (inklusive Gewichte als eine Konstante und HNSW als Hintergrund-Beschleuniger über einem Flat-Tail, damit der Start ohne Warten auf den Graphen antwortet) → `V2` → `V3` (Manifest + ein Commit) → `F0.4` Text-/Markdown-Ingest + minimaler PDF/DOCX-Worker → `F2.3` Packer → `F2.4` ACL + Taint-Bitmap → **Pilot**. Erst danach: `V4` (Segmente, Start ohne JSON-Parse), `V5`, `F3.x`. Der LSM bleibt bis zum Piloten eingefroren, **außer** Batch-Frame und `CommitSeq` je Batch (`V1`/`V3`).

## 5. Nachtrag: Crate-Zuschnitt (`D-77`) und kompakte Pläne

**Anlass.** Die `PLAN.md` je Crate sollten an Rev. 9 angepasst und für LLM-Kontext verdichtet werden. Dabei stellte sich die Frage, welche Crate-Grenzen nach der Verschmelzung noch tragen.

**Befund (am Code, statisch).**
- `contextra-mvcc` (5 582 Zeilen) hat nur `store` und `engine` als Nutzer.
- `contextra-sync` (103 Zeilen) dient `store` und `mvcc`, im Store nur `erasure/gate.rs`.
- `contextra-rank` (3 055 Zeilen) dient `engine`, `db`, `bench` und `mcp`; `mcp` nutzt davon nur `ProvenanceRecord`.
- `contextra-checkpoint` (5 014 Zeilen) dient `engine` und `db`.
- `vector` hängt laut Cargo nicht von `mvcc` ab.

**Entscheidung.** `D-77`:
- `mvcc`, `sync` und `checkpoint` gehen nach `store`.
- `rank` geht nach `engine`.
- `db` geht nach `contextra`/`engine`.

Damit hat jede Wahrheit genau einen Eigentümer: Zeit und Dauerhaftigkeit liegen im Store, Sichtbarkeit und Fusion in der Engine. `crypto`, `sys`, `simd`, `vector`, `text` und `graph` bleiben eigene Crates, weil ihre Grenze echte Kapselung trägt: eine Schlüsselgrenze, Unsafe-Inseln und I/O-freie RAM-Sichten.

**Pläne.** Die 24 `PLAN.md` wurden von ≈ 6 000 auf ≈ 800 Zeilen verdichtet. Gestrichen wurden Messhistorie, Baselines, Traceability-Tabellen und Arbeitspakete, die Rev. 9 gegenstandslos macht. Erhalten blieben Auftrag, Soll-Struktur, Invarianten, offene Arbeit mit Gate sowie die Liste dessen, was entfällt. Die Details der alten Fassung bleiben über `git show ad9f3cd99:<pfad>/PLAN.md` erreichbar.
