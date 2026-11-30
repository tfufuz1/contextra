# contextra-mvcc: Implementierungsspezifikation (SSI-Register, Pruning, Snapshot-Lebenszyklus)

**Rolle:** Principal Rust Engineer (Systemprogrammierung, Durability, Concurrency, RAG-Speicherkerne)
**Code-Stand:** `120e873be`, Toolchain `1.89.0`
**Scope:** `crates/contextra-mvcc` (Ring 0, synchron, kein Tokio): `ssi.rs` (Validator, Commit-Register, Coarsening), `snapshot.rs` (Registry, Pins), `seq_log.rs`, `tx_buffer.rs`. Dazu die Aufrufstellen im Store (`lsm/ops/write.rs`, `lsm/ops/compaction.rs`, `lsm/recovery.rs`), soweit sie das Verhalten des Crates bestimmen.
**Bezug:** Die Store-Spezifikation (WP-S2b, WP-S4) verlangt `forget_range`. Dieses Dokument legt dessen Semantik und die Datenstruktur dahinter fest.

**Legende:** **[V-Q]** am Quelltext gelesen, nicht ausgeführt · **[V-L]** an Logs verifiziert · **[H]** Hypothese.

**Verifikationsgrenze.** In der Sandbox ist kein `cargo` verfügbar. Nichts wurde kompiliert oder ausgeführt. Gelesen wurden `ssi.rs` fast vollständig, `snapshot.rs` und `tx_buffer.rs` nur in Teilen (API, `unpin`, `min_*`), `seq_log.rs` nur `changes_since`, `benches/mvcc_bench.rs`. **Nicht gelesen:** der Rest von `tx_buffer.rs` (Byte-Budget, Reaping), `reap_expired`/`revoke_covering` in `snapshot.rs`, alle Tests im Detail. Code-Skizzen sind Entwurf.

**Messlage [V-L].** Im Lauf `bench-20261129T200542Z-bca05eadf` ist `stress__mvcc` grün (129 Tests, 0 rot). `bench__mvcc__mvcc_bench`, `loom__mvcc` und `san__tsan__mvcc` stehen auf `PENDING` (Messumgebungs-Gate wegen Swap). Es gibt also **keine** Messung und **keinen** Loom-/TSAN-Lauf für dieses Crate. Grüne Tests belegen hier nicht die Abwesenheit der unten genannten Fehler, weil keiner der Tests sie auslöst.

---

## 1. Kurzfassung

1. **Soundness-Verletzung möglich:** Nach `merge_adjacent_buckets` kann `forget_from` die Konfliktinformation eines **älteren** Commits verwerfen. Das widerspricht der dokumentierten Invariante „0 % False Negatives“ (INV-MVCC-SSI-1) und würde Write-Skew durchlassen.
2. **Das Register wird im Betrieb nie bereinigt, solange kein Leser aktiv ist.** Der Store übergibt `u64::MAX` als Prune-Grenze, `prune_through` ignoriert diesen Sentinel. Eine reine Schreiblast (Bulk-Ingestion) füllt das Register bis zur Kapazitätsgrenze, danach scheitern alle SSI-Transaktionen mit `Conflict`.
3. **Validierung läuft unter `commit_mutex` mit Kosten O(Reads × Buckets)** bzw. O(alle Schlüssel) je Bereichs-Read. Das ist der heiße, global serialisierte Pfad des Stores.
4. **`forget_from` ist unbegrenzt** (alles ab `first_seq`) und intern quadratisch. Es wird an sieben Stellen im Store aufgerufen, auch dort, wo später vergebene Seqs anderer Commits existieren können.
5. **Der vorhandene Benchmark misst das Falsche** (leeres ReadSet, ein Schlüssel, unbegrenztes Wachstum, Pfad ungleich dem Store-Pfad).
6. **Lösung:** `CommittedWrites` bekommt eine indizierte Struktur mit inkrementellen Zählern, präziser Coarsening-Strategie und Seq-Bereichen je vergröbertem Eintrag. `forget_range` und ein RAII-`Registration`-Guard machen Rollback begrenzt und abbruchsicher. Der Prune-Aufruf im Store wird korrigiert.

---

## 2. Verifizierte Befunde [V-Q]

| ID | Schwere | Befund | Beleg |
| --- | --- | --- | --- |
| M-1 | **Hoch** | `min_active_seqno()` liefert `u64::MAX`, wenn kein Snapshot aktiv ist. Der Store berechnet `prune_bound = tx_buffer.min_read_snapshot().unwrap_or(u64::MAX).min(snapshot_registry.min_active_seqno())` und ruft `prune_through(prune_bound)`. `prune_through` weist `u64::MAX` ab und liefert 0. Ohne aktiven Leser wird nie bereinigt. Der Helfer `min_for_compaction(current_seq)` (liefert `current_seq` statt Sentinel) existiert, wird an dieser Stelle nicht genutzt | `lsm/ops/compaction.rs:~278-285`, `snapshot.rs:~404-422`, `ssi.rs:~671-680` |
| M-2 | **Hoch** | `merge_adjacent_buckets` fasst die Buckets `s1 < s2` zu **einem** `Coarsened`-Bucket unter dem Schlüssel `s2` zusammen. `remove_from_seq(first_seq)` entfernt alle Buckets mit Schlüssel `>= first_seq`. Gilt `s1 < first_seq <= s2`, verschwinden die Präfixe von `s1`, obwohl `s1` nicht zurückgenommen wird. Danach fehlt die Konfliktinformation für `s1` (False Negative). Das Zusammenführen betrifft alle Paare, auch die jüngsten | `ssi.rs:~330-380` (merge), `~382-420` (`remove_from_seq`) |
| M-3 | Mittel | `CommittedWrites::insert` in einen bereits vergröberten Bucket erhöht nur `original_key_count`, der Schlüssel liegt aber in `keys`. `prune_through` und `remove_from_seq` entfernen bei `Coarsened`-Buckets nichts aus `keys`. Folge: verwaiste Einträge, Kapazität wird dauerhaft belegt. Voraussetzung: dieselbe Seq wird nach dem Vergröbern erneut beschrieben. Ob der Store das im Normalbetrieb tut, wurde nicht geprüft (jeder Eintrag trägt eine `seq_no`, ob sie je Schlüssel verschieden ist, ist offen) | `ssi.rs:~308-330` |
| M-4 | Mittel | `remove_from_seq` stellt für jeden Schlüssel den Vorgängerwert durch Rückwärts-Scan über `seq_index.range(..first_seq)` mit `Vec::contains` je Bucket wieder her: O(K × B × Bucketgröße). Vergröberte Vorgänger werden dabei übersprungen, der Vorwert fehlt dann in `keys` (konservativ korrekt, aber ungenau) | `ssi.rs:~395-410` |
| M-5 | **Hoch** | `validate_point_reads` iteriert für **jeden** gelesenen Schlüssel über **alle** Buckets in `seq_index` (Prüfung auf vergröberte Präfixe). `validate_range_reads` iteriert für jeden Präfix über **alle** Schlüssel in `keys`. Der Store ruft `validate` unter `commit_mutex` (`write.rs:~350`) auf. Die Validierungsdauer ist damit Teil der globalen Commit-Serialisierung | `ssi.rs:~935-1030`, `lsm/ops/write.rs:~350` |
| M-6 | Mittel | `tracked_count()` = `keys.len() + coarsened_prefix_count()`; Letzteres iteriert über alle Buckets. `len()` wird in `validate_internal` (jeder Aufruf) und in jeder Runde der Coarsening-Schleife aufgerufen: O(B) je Validierung und je Commit | `ssi.rs:~294-305`, `~1040`, `~740-750` |
| M-7 | **Hoch** | Fail-closed ohne Ausweg: `validate_internal` liefert `Conflict`, sobald `len() >= max_tracked_keys`, für **jede** Transaktion mit nicht leerem ReadSet. Das Coarsening läuft nur in `record_commit_key*`, nicht in `validate_and_record`. Zusammen mit M-1 führt eine Schreiblast von rund einer Million Schlüsseln zu dauerhaftem `Conflict` für alle SSI-Transaktionen. Das ist genau der „Totalausfall“, den B-16 verhindern sollte | `ssi.rs:~1040`, `~845-885`, `~1074-1090` |
| M-8 | Mittel | Coarsening vergröbert **alle** `Exact`-Buckets in einem Durchgang, auch die jüngsten (Doku: „ältere Buckets“). Mit `max_prefixes = 2` und einem LCP-Verfahren entsteht bei heterogenen Schlüsseln ein **leeres Präfix** (passt auf jeden Schlüssel). Jede Transaktion mit Snapshot älter als dieser Bucket und beliebigem Point-Read erhält dann `Conflict`. Sound, aber der Konfliktsturm trifft genau die Last, die das Coarsening retten soll | `ssi.rs:~249-290`, `~315-345` |
| M-9 | Mittel | `validate_and_record` (atomar unter einem Write-Lock) wird vom Store **nicht** genutzt. Er ruft `validate` (Read-Lock) und später `record_commit_keys_with_seq` getrennt auf und verlässt sich auf `commit_mutex` für die Atomarität. Das ist solange korrekt, wie jeder Pfad `commit_mutex` hält. Die Store-Spezifikation (WP-S4) verkleinert genau diese Sperre | `write.rs:~350`, `~465`; `ssi.rs:~1074` |
| M-10 | Mittel | `validate_sequence_log_for_key` ruft `SequenceLog::changes_since` je gelesenem Schlüssel auf. Das iteriert **alle** Einträge, allokiert einen `Vec` und sortiert: O(Reads × Einträge). Im Produktionspfad ist es tot, weil der Store den Validator mit `new_with_bounds` ohne `SequenceLog` baut (`lsm/recovery.rs:~685`). Wer die Log-Anbindung aktiviert, bekommt den Kostenfehler | `ssi.rs:~955`, `seq_log.rs:~463` |
| M-11 | Mittel | `derive_doc_id_for_key` nutzt für Nicht-UTF-8-Schlüssel `ahash::AHasher::default()`. Nach ahash-Dokumentation sind die Schlüssel bei aktivem `std`-Feature zur Laufzeit erzeugt, also je Prozess verschieden. Das widerspricht der Crate-Regel „keine Abhängigkeit von Hash-Reihenfolge“ (`AGENTS.md`) und kann zu Doc-Ids führen, die nicht zu denen im Log passen. Vor Umsetzung gegen die ahash-Version im `Cargo.lock` prüfen | `ssi.rs:~1100` |
| M-12 | Niedrig | Das Tombstone-Bit wird an mehr als zehn Stellen einzeln maskiert (`& !TOMBSTONE_BIT`). Jede vergessene Stelle ist ein stiller Fehler | `ssi.rs`, `seq_log.rs` |
| M-13 | Niedrig | `AGENTS.md` des Crates nennt „Keine am HEAD offen“ und verweist auf `docs/contextra-mvcc — Ist-Analyse und Soll-Spezifikation.md`. Diese Datei liegt nicht in `docs/`. Die Aussage „keine Befunde“ ist durch M-1 bis M-8 widerlegt | `crates/contextra-mvcc/AGENTS.md`, `docs/` |

### Benchmark-Schwächen (`benches/mvcc_bench.rs`) [V-Q]

| ID | Befund | Wirkung |
| --- | --- | --- |
| B-1 | `ssi_commit_throughput` nutzt ein **leeres** `ReadSet`, einen einzigen Schlüssel und `validate_and_record`. Die Validierung kehrt sofort zurück (`read_set.is_empty()`) | Misst nur `HashMap::insert` und `BTreeMap::insert`, nicht SSI |
| B-2 | Dieselbe Funktion registriert pro Iteration eine neue Seq und bereinigt nie. `seq_index` wächst über Millionen Iterationen unbegrenzt, `keys` bleibt bei 1 Eintrag | Speicherwachstum, Durchsatz fällt mit der Laufzeit. Kein stationärer Zustand |
| B-3 | `validate_disjoint` legt alle Schlüssel in **einem** Bucket (Seq 50) ab und prüft mit Snapshot 100. Die O(Reads × Buckets)-Schleife (M-5) hat hier genau einen Bucket | Verdeckt M-5 vollständig |
| B-4 | Kein Bench für Bereichs-Reads (O(K)), `forget_from`, Coarsening unter Druck, Pruning und Mehrthread-Konkurrenz | Alle kritischen Pfade ungemessen |
| B-5 | Pfad weicht vom Store ab (`validate_and_record` statt `validate` plus `record_commit_keys_with_seq`) | Ergebnisse nicht übertragbar |

---

## 3. Invarianten (Abnahmegrundlage)

- **INV-M1 (Soundness):** Für jede Transaktion `T` mit Lese-Snapshot `s` gilt: Existiert ein registrierter, nicht zurückgenommener Commit `C` mit `seq(C) > s`, der einen von `T` gelesenen Schlüssel (oder einen Schlüssel unter einem gelesenen Präfix) schreibt, **muss** `validate` `Conflict` liefern. Das gilt unabhängig von Coarsening, Merge, Prune und Forget. False Positives sind erlaubt, False Negatives nie.
- **INV-M2 (Präzision unter Kapazität):** Solange kein Coarsening aktiv war, liefert `validate` genau dann `Conflict`, wenn INV-M1 es verlangt (keine False Positives).
- **INV-M3 (Begrenztheit):** `tracked_count() <= max_tracked_keys` gilt nach jedem `record*`. Das Überschreiten führt zu weiterem Coarsening bis zu einem globalen Eintrag, nie zu einer Ablehnung aller Transaktionen.
- **INV-M4 (Prune-Sicherheit):** `pruned_through` steigt nur auf Werte `<=` dem kleinsten Snapshot aller aktiven Leser und Schreiber. Ohne aktive Leser auf die aktuelle Sichtbarkeitsmarke. Ein Snapshot `< pruned_through` scheitert fail-closed.
- **INV-M5 (Begrenzter Rollback):** `forget_range(first, last)` entfernt nur Registrierungen mit Seq in `[first, last]` und beeinträchtigt keine anderen (auch nicht über Merge oder Coarsening).
- **INV-M6 (Determinismus):** Ergebnis und Fehlertext hängen nur von Eingaben und Registerzustand ab, nicht von Hash-Reihenfolge, Prozess-Seeds oder Zeit.
- **INV-M7 (Laufzeitgrenzen):** Eine Point-Validierung kostet O(Reads × (log K + Schlüssellänge)), eine Bereichsvalidierung O(log K + Treffer neuerer Commits), `forget_range` O(Betroffene × log K). Kein Pfad ist O(K) oder O(B) je Aufruf.

---

## 4. Soll-Design

### 4.1 Datenstruktur `CommittedWrites` v2

```rust
struct CommittedWrites {
    // letzte und frühere Seqs je exaktem Schlüssel, geordnet für Präfix-Bereiche
    exact: BTreeMap<Box<[u8]>, KeyHistory>,
    // nur Commits, deren Schlüssel noch exakt geführt werden (für Prune/Forget/Bereichsprüfung)
    by_seq: BTreeMap<CommitSeq, Vec<Box<[u8]>>>,
    // vergröberte Regionen: Präfix -> Seq-Bereich
    coarse: BTreeMap<Box<[u8]>, CoarseEntry>,
    // inkrementell gepflegt, nie neu berechnet
    exact_count: usize,
    coarse_count: usize,
}

struct KeyHistory { latest: CommitSeq, older: SmallVec<[CommitSeq; 2]> } // älter = nur im In-flight-Fenster
struct CoarseEntry { seq_lo: CommitSeq, seq_hi: CommitSeq, original_keys: usize }

#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq)]
struct CommitSeq(u64); // Konstruktor maskiert TOMBSTONE_BIT, lehnt Werte >= i64::MAX ab
```

**Validierung**

- *Point-Read `(key, snapshot)`*: `exact.get(key)`: Konflikt, wenn `latest > snapshot`. Danach alle Präfixe von `key` in `coarse` nachschlagen (`coarse.get(&key[..i])` für `i` von 0 bis `len`): Konflikt, wenn `seq_hi > snapshot`. Kosten O(len × log C). Der Scan über alle Buckets entfällt (löst M-5).
- *Range-Read `(prefix, snapshot)`*: iteriere `by_seq.range(snapshot+1..)`, also nur Commits, die neuer sind als der Snapshot. Konflikt, wenn ein Schlüssel `starts_with(prefix)` passt. Für `coarse`: Konflikt, wenn `seq_hi > snapshot` und (`cp.starts_with(prefix)` oder `prefix.starts_with(cp)`). Kosten O(neuere Commits + C), unabhängig von K (löst M-5).
- Der Check `snapshot < pruned_through` bleibt als erste Prüfung.

**Zähler:** `tracked_count() = exact_count + coarse_count`, bei jedem Insert, Prune, Forget und Coarsen inkrementell angepasst (löst M-6). Kein `len()` iteriert mehr.

### 4.2 Coarsening-Strategie (löst M-7, M-8)

- **Wasserstände:** Start bei 80 % der Kapazität, Ziel 60 %. Es wird nie unter das Ziel hinaus vergröbert.
- **Reihenfolge:** Älteste Seqs zuerst. Ein Hot-Fenster der jüngsten Commits (z. B. 5 % der Kapazität) bleibt exakt.
- **Schlüssel→Region:** Pluggable `CoarsenPolicy::region(&[u8]) -> &[u8]`. Standard: Präfix bis einschließlich des Strukturtrenners (Namespace und Tag). Der Store liefert eine Policy für sein Schlüsselschema (`__col:<name>:<tag>`). Das ersetzt das LCP-Verfahren, das bei heterogenen Schlüsseln leere Präfixe erzeugt.
- **Zusammenführen** zweier Regionen: Vereinigung der Seq-Bereiche (`seq_lo = min`, `seq_hi = max`), Zähler addieren. Das ist monoton und konservativ.
- **Letzter Ausweg:** Übersteigt `coarse_count` ein eigenes Limit (z. B. 4 096), werden alle Regionen zu einem globalen Eintrag (leeres Präfix) mit `seq_hi = max` verschmolzen. Das lehnt nur Transaktionen mit Snapshot `< seq_hi` ab, nicht alle. Metrik `mvcc_ssi_global_coarse_total`.
- **Keine Ablehnung aller Transaktionen** wegen Kapazität (`validate_internal` entfernt die Prüfung `len() >= max`), stattdessen gilt INV-M3.

### 4.3 `forget_range` und `Registration`

```rust
impl SequenceLogSsiValidator {
    /// Entfernt nur Registrierungen mit Seq in [first, last]. INV-M5.
    pub fn forget_range(&self, first: u64, last: u64) -> usize;
}

/// RAII-Beleg für eine noch nicht bestätigte Registrierung.
pub struct Registration { v: Arc<SequenceLogSsiValidator>, first: CommitSeq, last: CommitSeq, armed: bool }
impl Registration { pub fn confirm(mut self) { self.armed = false; } }
impl Drop for Registration { fn drop(&mut self) { if self.armed { self.v.forget_range(self.first.0, self.last.0); } } }

impl SequenceLogSsiValidator {
    /// Validieren und Registrieren unter EINEM Write-Lock; liefert den Beleg.
    pub fn validate_and_register(&self, tx: TxId, rs: &ReadSet,
        writes: impl IntoIterator<Item = (&[u8], u64)>) -> Result<Registration>;
}
```

- **Semantik bei Vergröberung (löst M-2):** Eine `CoarseEntry` mit `seq_lo..=seq_hi`, die den Bereich `[first, last]` nur **teilweise** überdeckt, bleibt vollständig erhalten (konservativ, False Positives). Sie wird nur entfernt, wenn `seq_lo >= first` und `seq_hi <= last`.
- **Wiederherstellung des Vorgängers (löst M-4):** `KeyHistory.older` hält die früheren Seqs im In-flight-Fenster. `forget_range` entfernt die zurückgenommene Seq aus `latest` oder `older` in O(1) und stellt den Vorgänger her. `older` wird beim Prune gekürzt und ist durch die Zahl offener Tickets (Store: 64) begrenzt.
- **Abbruchsicherheit:** Der Store hält die `Registration` über den gesamten Commit. Ein `Drop` ohne `confirm()` (Fehler, Abbruch des Futures, Panic) räumt genau den eigenen Bereich auf. Das ersetzt die sieben `forget_from`-Aufrufe in `write.rs`.
- `forget_from` bleibt für Recovery („alles ab hier“) und wird im Commit-Pfad entfernt.

### 4.4 Pruning (löst M-1)

- Aufruf im Store: `prune_bound = min(tx_buffer.min_read_snapshot().unwrap_or(visible_seq), snapshot_registry.min_for_compaction(visible_seq))`, wobei `visible_seq = last_committed_tx`. Der Sentinel `u64::MAX` verlässt die Berechnung nie.
- **Race:** Ein Leser, der sich nach der Berechnung der Grenze registriert, kann einen Snapshot unter `pruned_through` bekommen. Das ist durch den fail-closed-Check abgedeckt (er erhält `Conflict`, keinen falschen Erfolg). Der Registry-Registrierungspfad liest die Sichtbarkeitsmarke und registriert unter demselben Lock, damit das Fenster minimal ist. **Loom-Test** dafür (Abschnitt 6).
- **Zusätzlich:** Auto-Prune unter Druck. Überschreitet `tracked_count` 50 % der Kapazität, ruft der Validator die ihm zugewiesene `SnapshotRegistry` (`with_snapshot_registry`) ab und bereinigt selbst, statt auf den nächsten Memtable-Flush zu warten. Ob `tx_buffer`-Read-Sets ebenfalls in der Registry stehen, wurde nicht geprüft (offener Punkt 2).

### 4.5 Determinismus (löst M-10, M-11)

- `derive_doc_id_for_key`: stabiler Hash mit festem Schlüssel (z. B. `blake3`-Kürzung oder ein fester `FxHasher`-Seed) statt `AHasher::default()`. Alternativ den Pfad entfernen, solange der Store die `SequenceLog`-Anbindung nicht nutzt.
- `SequenceLog::changes_since` bekommt einen Index (`BTreeMap<seq, indices>`) oder `partition_point` auf einem nach `insert_seq` sortierten Vektor. Die Validierung fragt je Aufruf **einmal** `changes_since(min_snapshot)` ab und prüft alle Schlüssel dagegen (HashSet von Doc-Ids), nicht je Schlüssel.

---

## 5. Pakete

| Phase | Paket | Inhalt | Risiko | Abhängigkeit |
| --- | --- | --- | --- | --- |
| 0 | WP-M0 | Charakterisierungstests (rot) für M-1, M-2, M-4, M-5, M-7 | gering | – |
| 1 | WP-M1 | Soundness-Fix: Coarsen-Bucket mit Seq-Bereich, `forget` konservativ (M-2, M-3) | mittel | M0 |
| 1 | WP-M4 | Prune-Aufruf im Store korrigieren (M-1) | gering | M0 |
| 2 | WP-M2 | `forget_range`, `Registration`, `validate_and_register` | mittel | M1; liefert Store WP-S2b |
| 3 | WP-M3 | `CommittedWrites` v2, Zähler, Coarsening-Strategie | **hoch** | M1, M2 |
| 3 | WP-M5 | Determinismus und `SequenceLog`-Index (M-10, M-11) | gering | – |
| 3 | WP-M6 | Benchmarks neu | gering | Runner-Gate |
| 4 | WP-M7 | Loom, TSAN, Doku, `AGENTS.md` korrigieren, `CommitSeq` | gering | M3 |

Jeder PR enthält einen Test, der ohne den Fix rot ist (roter Commit zuerst). Das Verhalten der Public-API ändert sich nur durch Ergänzungen (`forget_range`, `validate_and_register`, `Registration`). `forget_from`, `validate_and_record` bleiben, `validate_and_record` wird als `#[deprecated]` auf `validate_and_register` verwiesen.

### WP-M0 Charakterisierungstests

Wo möglich **Operationszähler** statt Zeitmessung (`#[cfg(test)]`-Zähler für gescannte Einträge), damit die Tests deterministisch sind.

1. **M-2:** Commits `s1=10`, `s2=11`, beide exakt registriert. Coarsening/Merge erzwingen (kleine Kapazität). `forget_from(11)`. Ein ReadSet mit Snapshot 5, das den Schlüssel von `s1` liest, muss `Conflict` liefern. Heute: kein Konflikt.
2. **M-1 (Store-Ebene):** Nur Schreiblast, kein aktiver Leser, Flush ausführen. `prune_through` muss die Sichtbarkeitsmarke erreichen. Heute: `pruned_through` bleibt 0.
3. **M-7:** Kapazität 100. 200 Commits mit je einem eigenen Schlüssel, keine Leser, nur `record_commit_keys_with_seq`. Danach darf eine Transaktion mit frischem Snapshot (≥ letzter Commit) und nicht leerem ReadSet **nicht** mit `Conflict` scheitern. Heute: kann scheitern, wenn `len() >= max`.
4. **M-5:** 1 000 exakte Buckets, 1 Coarsened-Bucket, 100 Point-Reads. Zähler der gescannten Buckets ist heute 100 × 1 001, Ziel O(100 × Schlüssellänge).
5. **M-4:** 500 Schlüssel in einem Bucket, `forget_from` des jüngsten. Zähler der Vorgänger-Scans ≤ O(Betroffene).

### WP-M1 Soundness-Fix (vor allem anderen)

Kleiner, separat mergebarer Fix, bevor die Datenstruktur umgebaut wird:

- `SeqBucket::Coarsened` bekommt `seq_lo` und `seq_hi`. `merge_adjacent_buckets` setzt `seq_lo = s1`, `seq_hi = s2`. `remove_from_seq(first)` entfernt einen `Coarsened`-Bucket nur bei `seq_lo >= first`. Ist `seq_lo < first <= seq_hi`, bleibt er bestehen (konservativ).
- `insert` in einen `Coarsened`-Bucket fügt den Schlüssel zusätzlich zu den Präfixen hinzu (oder erzwingt erneutes Vergröbern des Buckets), und `prune_through`/`remove_from_seq` entfernen die zugehörigen `keys`-Einträge (M-3).
- **Abnahme:** WP-M0 Test 1 grün. Property-Test (Abschnitt 6) mit Merge und Forget.

### WP-M4 Prune-Aufruf im Store

- `lsm/ops/compaction.rs`: `prune_bound` mit `min_for_compaction(visible_seq)` bilden, Sentinel nie übergeben.
- Zusätzlich ein Trigger außerhalb des Memtable-Flushs (siehe 4.4), weil eine reine Schreiblast sonst zwischen Flushes unbegrenzt wächst.
- **Abnahme:** WP-M0 Test 2 grün. Store-Test: 2 Mio Einzel-Commits ohne Leser, `tracked_commit_keys()` bleibt unter einer festen Grenze.

### WP-M2 `forget_range` und `Registration`

Details in 4.3. Der Store (WP-S2b und WP-S4) übernimmt die Aufrufstellen. Reihenfolge: zuerst die API in `contextra-mvcc`, dann der Store-PR.

- **Abnahme:** Test aus Store-Spezifikation: A (Seq 5–7), B (Seq 8–9); `forget_range(5, 7)` lässt B unverändert. Test: `forget_range` mit teilweise überdecktem `Coarsened`-Eintrag behält ihn. Test: `Registration` ohne `confirm()` räumt beim Drop genau den eigenen Bereich auf, auch bei `panic!` im Halter (`catch_unwind`).

### WP-M3 Datenstruktur v2

- Umsetzung von 4.1 und 4.2. Der Umbau passiert hinter denselben öffentlichen Methoden. Altes und neues Register laufen im Test parallel (Differenztest, Abschnitt 6).
- **Abnahme:** INV-M1 bis INV-M3 und INV-M7 über Property-Tests und Operationszähler. `tracked_count()` ist O(1).

### WP-M5 Determinismus und `SequenceLog`

- 4.5. **Abnahme:** `ssi_determinism_proptest` erweitert um Nicht-UTF-8-Schlüssel und zwei Prozess-Läufe mit identischem Ergebnis (Subprozess-Test). `changes_since` mit Index: Operationszähler O(log N + Treffer).

### WP-M6 Benchmarks

Kriterium: stationärer Zustand, Setup außerhalb der Messschleife, Streuung ausweisen.

| Bench | Parameter | Primärmetrik |
| --- | --- | --- |
| `ssi_validate_point` | K ∈ {1e3, 1e5, 1e6} committete Schlüssel mit eigener Seq, R ∈ {10, 100, 1 000} Reads, Anteil neuerer Commits ∈ {0 %, 1 %} | µs je Validierung, p50/p99 |
| `ssi_validate_range` | gleiche K, Präfixbreite ∈ {schmal, breit} | µs, Treffer |
| `ssi_commit_cycle` | `validate` + `record_commit_keys_with_seq` + `prune_through(visible - W)` mit Fenster W | Commits/s, **`tracked_count` bleibt beschränkt** (Assert im Bench) |
| `ssi_record_under_pressure` | Betrieb bei 79 % → 81 % → 100 % der Kapazität | **p99 und Maximum** der Latenz (Coarsening-Stall), nicht Mittelwert |
| `ssi_forget_range` | K, Bereichslänge | µs |
| `ssi_contention` | 1 Schreiber (record) + N Validierer (1/4/16 Threads) | Durchsatz, p99 |

- Der alte `ssi_commit_throughput` und `validate_disjoint` werden ersetzt (B-1 bis B-5).
- Messvalidität: Lauf nur gültig bei Swap = 0 und Last < Kerne/2; Zielwerte erst nach sauberer Basismessung. Als Hypothese: 1 000 Point-Reads bei K = 1e6 ≤ 100 µs [H].

### WP-M7 Loom, TSAN, Doku

- **Loom** (`tests/loom_snapshot_registry.rs` als Muster, läuft laut Bericht nie): (a) Prune gegen Registrierung eines neuen Snapshots, (b) `Registration`-Drop gegen `validate` eines zweiten Threads, (c) `validate_and_register` gegen `prune_through`. Nächtlicher Job mit `RUSTFLAGS="--cfg loom"`.
- **TSAN** nächtlich (`san__tsan__mvcc`).
- `CommitSeq`-Newtype ersetzt alle einzelnen `& !TOMBSTONE_BIT` (M-12).
- `AGENTS.md`: „Bekannte Befunde“ mit M-1 bis M-8 und Verweis auf diese Spezifikation; die fehlende Detailspezifikation entweder anlegen oder den Verweis entfernen (M-13).

---

## 6. Teststrategie

- **Referenzmodell (Oracle):** `Vec<(key, seq, forgotten)>` mit linearer Suche. Alle Operationen (`record`, `record_batch`, `forget_range`, `prune_through`, `validate`) laufen gegen Modell und Implementierung.
  - **Soundness-Property (immer):** Sagt das Modell `Conflict`, sagt die Implementierung `Conflict`.
  - **Präzisions-Property (nur ohne Coarsening):** Beide sind gleich.
- **Kapazitätsdruck:** Property-Test mit kleiner Kapazität (8 bis 64) und zufälligen Folgen aus Record, Forget, Prune, Merge-Auslöser. Das ist der Test, der M-2 gefunden hätte.
- **Differenztest** alt gegen neu (WP-M3): gleiche Eingaben, die Soundness gilt für beide, Neu darf nicht mehr Konflikte erzeugen als Alt bei gleicher Kapazität.
- **Anomalie-Referenz:** `tests/history_anomaly_checker.rs` bleibt das Gate für alle neuen Pfade (laut `AGENTS.md`).
- **Operationszähler** statt Wanduhr für Komplexitätsaussagen (INV-M7).
- **Store-Integration:** Crash- und Fehlerpfad-Tests des Stores (Store-Spezifikation WP-S2b/S4) prüfen, dass nach `Registration`-Drop keine fremden Registrierungen fehlen.

---

## 7. Definition of Done (mvcc)

1. `cargo test -p contextra-mvcc --locked` grün, alle WP-M0-Tests grün (waren rot).
2. Loom-Tests (Registry, Prune, Registration) und TSAN laufen und sind grün.
3. Soundness-Property mit Kapazitätsdruck: 100 000 Fälle ohne False Negative.
4. Keine Funktion mit O(K) oder O(B) im Validierungs- oder Record-Pfad (Operationszähler-Tests).
5. `rg 'forget_from' crates/contextra-store/src/lsm` liefert keine Treffer im Commit-Pfad (nur Recovery).
6. `ssi_commit_cycle` zeigt beschränktes `tracked_count`; kein Bench mit unbegrenztem Wachstum.
7. `AGENTS.md` und Spezifikationsverweis korrigiert.

---

## 8. Risiken und offene Punkte

| Risiko | Wirkung | Gegenmaßnahme |
| --- | --- | --- |
| Datenstruktur-Umbau (M3) verändert Konfliktentscheidungen | andere Abbrüche unter Last | Differenztest alt/neu, Soundness-Property, Feature-Flag `ssi_register_v2`, Default aus bis Property-Tests grün |
| Neue Coarsening-Policy passt nicht zum Schlüsselschema | zu grobe Regionen, mehr False Positives | Policy im Store definieren, Metrik für Anteil `Conflict` durch Coarsening |
| Auto-Prune in `ssi.rs` erhöht die Kopplung an die Registry | Lock-Reihenfolge | Lock-Rang dokumentieren (Validator-Write-Lock vor Registry-Mutex, nie umgekehrt), Loom-Test |
| Prune-Race (Leser registriert nach Grenzberechnung) | unnötige `Conflict`-Abbrüche | fail-closed bleibt, Registrierung unter einem Lock, Metrik |
| `Registration` im async-Kontext des Stores | Halten über `await`, Drop in falschem Task | Owned (`Arc`) statt Referenz, `Send + Sync`, Test mit `abort()` |

**Offene Punkte (nicht geprüft)**

1. `tx_buffer.rs`: Byte-Budget, Reaping und die Lock-Reihenfolge zwischen Shards und Registry wurden nicht gelesen.
2. Stehen die Snapshots der `tx_buffer`-Read-Sets zusätzlich in der `SnapshotRegistry`? Davon hängt ab, ob `min_for_compaction` allein genügt oder beide Quellen kombiniert werden müssen (aktuell kombiniert der Store beide).
3. Vergibt der Store je Schlüssel eine eigene `seq_no` oder je Commit eine? (beeinflusst M-3 und die Bucket-Zahl)
4. Schreib-Schreib-Konflikte (First-Committer-Wins) werden nicht in diesem Crate erkannt. Der Store nutzt dafür offenbar Intent-Locks (`cleanup_intent_locks_for_tx`). Ob das alle Pfade abdeckt, wurde nicht geprüft.
5. `ahash`-Verhalten von `AHasher::default()` gegen die Version im `Cargo.lock` verifizieren (M-11).
6. Interaktion mit dem Store-Gate aus Store WP-S4: Die Validierung bleibt in der Eintrittsphase unter `commit_mutex`. Wird sie später daraus gelöst, ist `validate_and_register` (atomar) die Voraussetzung.
