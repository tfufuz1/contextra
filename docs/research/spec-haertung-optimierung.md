<!-- Informativ (Rang 7), keine normative Quelle. Wortgetreu abgelegt am 14.12.2026 als Vorlage der als "SPEC-HO" bezeichneten
Schritte in den PLAN.md. Bei Widerspruch gelten PRODUKTSPEZIFIKATION, SPEC, Register und Code. Abweichungen vom Code: siehe PLAN.md. -->

# Contextra: Spezifikation für Härtung und Optimierung

Basis: Repository `github.com/tfufuz1/contextra`, HEAD `e4daac9` (14.12.2026), Rust 1.89.0 (gepinnt). Dieses Dokument ist eigenständig und ersetzt frühere Review-, Analyse- und Leitfaden-Texte; alle relevanten Informationen stehen hier.

Kennzeichnung der Belege:

- **\[M\]** von mir am HEAD getestet oder gemessen.
- **\[C\]** im Code gelesen, nicht ausgeführt.
- **\[P\]** vom Projektteam gemessen, von mir nicht reproduziert. Diese Werte sind Ausgangshypothesen, keine Abnahmewerte.

## 1. Ziel und Ergebnis

Contextra ist eine lokale Wissensschicht für LLMs (Rust-Bibliothek, CLI, Stdio-MCP-Server). Ziel dieser Spezifikation: Lücken an den API-Rändern schließen und den Suchpfad beschleunigen, ohne die Alleinstellungsmerkmale zu schwächen.

**Alleinstellungsmerkmale, die jede Änderung erhalten muss:**

| Merkmal | Beleg |
| --- | --- |
| Löschung mit Plattennachweis (`Purged`, byteweises `verify-erased`, `OutcomeUnknown` statt stillem Erfolg) | \[C\] Erasure-Gates |
| BM25-Statistik (`N`, `avgdl`, `df`) nur über `scope.allowed`, kein Informationsleck (`I-ENG-8`, `D-100`) | \[C\] `search/signals.rs` |
| Pre-Filter-Traversierung ACORN-1 (2-Hop) statt Post-Filter | \[C\] `hnsw/acorn_filtered.rs` |
| Ein `QueryScope` mit fixiertem `CommitSeq` für alle Signale und die Hydration | \[C\] `search/scope.rs` |
| Zero-Panic-Gate für Produktionscode (`unwrap`, `expect`, `panic`, Indexierung verboten) | \[C\] Clippy-Gate |
| Verkettete AEAD-Frames im WAL, Torn-Tail-Quarantäne, `unsafe` nur in `sys` und `simd` | \[C\] `wal/mfw5.rs` |

**Kernergebnis der Prüfung:**

1. Die Grundlagen sind gut: `CommitSeq` ohne `From<u64>`, dreiwertiges `CommitOutcome`, `close(self)`, Mandantenprüfung in `build_scope`, Prüfung von Dimension und NaN.
2. Die Lücken liegen beim Löschnachweis, bei serde und bei Feldern, die die API annimmt und nicht prüft. Sie kommen vor jeder Performance-Arbeit, weil der Löschnachweis das Hauptversprechen ist.
3. Zwei naheliegende Lösungen sind falsch und werden unten korrigiert: `try_from` auf `TenantId` (bricht SYSTEM-Daten) und die WAL-Vorabfüllung nach bisheriger Messung (anderer Code-Pfad).
4. Die Performance-Hebel sind plausibel, aber **keine** der Zahlen ist von mir reproduziert. Jedes Paket beginnt mit einem Messgate im Repository.

## 2. Arbeitsregeln

**Rangfolge bei Konflikten:** 1. Soundness (kein Undefined Behavior), 2. Datenintegrität und Sicherheit, 3. Korrektheit gegenüber der Spezifikation, 4. Wartbarkeit, 5. Performance, nur mit Messung.

**Regeln für jeden Schritt:**

- Vor Code: Ziel, Nicht-Ziele, Invarianten, betroffene Dateien und Abnahmekommandos stehen fest. Mehrdeutigkeit bei Daten, API oder Sicherheit wird erfragt.
- Test zuerst, rot sehen, dann Code. Ein Schritt = ein Zweck = ein Diff unter etwa 400 Zeilen.
- Tests werden nie gelöscht, abgeschwächt oder mit `#[ignore]` versehen. Lint-Konfiguration, `deny.toml`, CI, `rust-toolchain.toml`, Snapshots, öffentliche API und Abhängigkeiten ändert nur ein Mensch oder mit dessen Freigabe.
- Nach drei erfolglosen Versuchen am selben Fehler: stoppen und Ursache, Versuche und Optionen berichten. Widersprechen sich Spezifikation und Test, wird der Konflikt gemeldet.
- Review durch eine zweite Person oder einen zweiten Agenten mit frischem Kontext, der nur Spezifikation und Diff sieht. Das Projekt committet laut `CLAUDE.md` direkt auf `main`; das Review vor dem Push bleibt trotzdem Pflicht.
- Zusätzliche Regel (Red Flag): `derive(Deserialize)` auf einem Typ mit validierendem Konstruktor (`try_new`) ist verboten; Lösung `#[serde(try_from = …)]`, außer der Wert ist legitim persistiert (siehe `TenantId`).
- Projektregel: Arbeit beginnt mit dem nächsten offenen Schritt in §10 der `PLAN.md` des Crates; danach §3 und §15 aktualisieren.

**Definition of Done (im Bericht belegt):** ausgeführte Kommandos mit Exit-Code; neue oder geänderte Invarianten mit dem Test, der jede absichert; jede neue Abhängigkeit, jedes `#[expect]`, jedes `unsafe`, jeder geänderte Vertrag; was nicht geprüft wurde und warum.

**Abnahmekommandos (`--locked` immer):**

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy --workspace --lib --bins --locked -- -F clippy::unwrap_used -F clippy::expect_used -F clippy::panic -F clippy::indexing_slicing -F clippy::todo -F clippy::unimplemented -F clippy::unreachable
cargo test --workspace --locked
cargo test -p contextra-arch-tests --locked
python3 tools/erasure_gates.py && python3 tools/docs_consistency.py
```

## 3. Befunde an den API-Rändern

| Nr. | Befund | Schwere | Status am HEAD |
| --- | --- | --- | --- |
| 1 | Plattenprüfung nach dem Löschen findet nichts und meldet trotzdem 0 Treffer | hoch | bestätigt \[M\] (kurzer Text), Verschlüsselung \[C\] |
| 2 | `erasable_texts` gibt Klartext ohne `Principal` zurück | hoch | bestätigt \[M\] |
| 3 | `Deserialize` umgeht `try_new` | hoch | `CollectionName` bestätigt \[M\]; `TenantId` anders (3.3) |
| 4 | `DocumentWrite.collection` wird ignoriert | mittel | bestätigt \[M\] |
| 5 | Doppelter `chunk_index` wird angenommen | mittel | bestätigt \[M\] |
| 6 | `ChunkSlot` ohne Generation in der Lösch-API | mittel, latent | bestätigt \[C\] |
| 7 | `BulkOutcome` macht aus Fehlern Strings | mittel | bestätigt \[C\] |
| 8 | `Engine` reicht Interna heraus | mittel | bestätigt \[C\] |
| 9 | Primitive, `bool`, Sentinels | niedrig | \[C\], Liste in 3.9 |

### 3.1 Plattenprüfung ist in zwei Fällen blind

Fundstelle `crates/contextra/src/erase.rs` (`verify`, `marks`, `EraseReport`).

- Mit Verschlüsselung sucht `scan` Klartext in Chiffrat. In einem früheren Test lag der Text schon vor dem Löschen mit 0 Klartext-Treffern auf der Platte (unverschlüsselt: 1). Von mir nicht erneut getestet \[C\].
- Texte unter 8 Byte (`MARK_MIN`) erzeugen keine Marke. \[M\] `PIN 931` ergab `stage: Purged, files_scanned: 11, occurrences: 0`, ohne dass nach etwas gesucht wurde.

Daten bleiben dadurch nicht zwingend liegen: `Purged` stützt sich auf die Scanner des Löschkerns. Aber die Zusatzprüfung sieht für den Aufrufer bestanden aus, obwohl sie nicht stattfand. In `erase.rs` gibt es bereits `scan_needles` (beliebige Länge); `verify` nutzt es nicht.

**Zeitfenster (nur gelesen):** `delete_source` liest die Texte vor `erase`. Ein `upsert` dazwischen erzeugt eine Fassung ohne Marke.

### 3.2 Klartext ohne Berechtigungsprüfung

`CollectionHandle::erasable_texts(&self, doc_key: Option<&DocKey>) -> Result<Vec<String>>` (`contextra-engine/src/collection/purge.rs:31`) ist öffentlich. `get`, `explain` und `sources` verlangen einen `Principal` und prüfen ACL-Labels, diese Methode nicht. \[M\] Sie lieferte beide Chunk-Texte eines Dokuments ohne jede Prüfung.

### 3.3 serde umgeht die Validierung

- &#91;M\] `CollectionName::try_new("../x y:\0")` wird abgelehnt, `serde_json::from_str` nimmt denselben Wert an.
- &#91;C\] `KeyScope` (`contextra-ports/src/erasure.rs`) hat dasselbe Muster: abgeleitetes `Deserialize` neben `new`; Sortierung, Grenzen und Widerspruchsprüfung entfallen.
- &#91;C\] `CommitSeq`: Der Doc-Kommentar sagt, deserialisiert werde nur über `from_wire`; das abgeleitete `Deserialize` widerspricht dem.
- **`TenantId`:** \[M\] serde liefert `TenantId(0)`. Das ist `TenantId::SYSTEM`, ein gültiger, persistierter Wert (`store/erasure/journal.rs`, Golden-Tests). Ein `try_from`, das 0 ablehnt, würde Journal und Replay brechen. Das echte Problem: `impl Default for TenantId` liefert `SYSTEM`, damit ist auch `Principal::default()` ein System-Principal und die Fassade kann Nutzerdaten standardmäßig unter `SYSTEM` ablegen. Das widerspricht `INV-TENANT-1`.

### 3.4 bis 3.8 Weitere Befunde

- **4:** \[M\] `a.upsert(write)` mit `write.collection = "ganz_andere"` ergab `Committed`; geschrieben wurde in `a`. `SearchQuery::new(tenant, k)` wiederholt ebenso den Mandanten des Handles; dort fängt `build_scope` Abweichungen ab.
- **5:** \[M\] Zwei Chunks mit Index 0 im selben Dokument ergaben `Committed`. `validate_write` (`commit/prepare.rs:15`) prüft das nicht.
- **6:** `EraseTarget::Slots { slots: Vec<ChunkSlot> }`, `ExplainResponse.visible_slots` und `StagedOp::Retire` tragen keine `GenerationId`, `WalOp::Retire` schon. Compaction nummeriert Slots neu, eine vorher gelesene Nummer kann danach ein anderes Dokument treffen. `compact_collection` hat im Produktionscode keinen Aufrufer, nur Tests.
- **7:** `BulkOutcome.failed: Vec<(DocKey, String)>` (`collection/mod.rs:102`): `Conflict` und `DurabilityOutcomeUnknown` sind nicht unterscheidbar, verlangen aber verschiedenes Handeln.
- **8:** `Engine::storage()`, `applier()`, `erasure_gate()` und `ErasureGate::unblock_slots` sind `pub`. Wer eine `Engine` hat, kann die Lese-Sperre einer laufenden Löschung aufheben oder am Commit-Pfad vorbei schreiben. `collection_by_id` baut ein Handle aus beliebigem Mandanten, ID und Name ohne Katalogprüfung.

### 3.9 Backlog (niedrig)

- `delete_source(…, soft: bool)` als `enum DeleteMode { Retire, Purge }`.
- `seq: u64` in `get_at_seq`, `multi_get_at`, `pin_checkpoint`, obwohl `CommitSeq` existiert.
- Lesezugriffe der Engine übergeben `TxId::new(0)`; laut Doku ist der Sentinel `TxId::INVALID`. Eine eigene Methode ohne Transaktion wäre ehrlicher.
- `StorageEngine::get_tracked` liest in der Default-Implementierung still ohne Tracking; ein neuer Implementierer verliert die SSI-Prüfung ohne Compilerfehler. Besser ohne Default.
- `EraseTarget` und `DocId` existieren mehrfach in mehreren Crates; die Port-Variante nutzt `String` für Collection und Schlüssel.

## 4. Phase A: Korrektheit und Sicherheit (zuerst)

### A1. Löschnachweis in die Engine, ehrlich im Ergebnis

**Ziel:** Kein Klartext verlässt die Engine; die Plattenprüfung meldet, ob sie stattfand. Behebt 3.1 und 3.2.

```rust
// contextra-engine, collection/purge.rs (Vorschlag, nicht kompiliert)
#[must_use]
pub struct ErasureMarks { /* private Felder, kein lesbarer Inhalt */ }

pub enum DiskCheck {
    NotPossible(NotCheckable),             // Encrypted | TextTooShort
    Clean { files: usize, marks: NonZeroUsize },
    Residue { occurrences: NonZeroUsize },
}

impl CollectionHandle {
    pub(crate) async fn erasure_marks(&self, doc: Option<&DocKey>) -> Result<ErasureMarks>;
    pub fn scan_disk(&self, data_dir: &Path, marks: &ErasureMarks) -> Result<DiskCheck>;
}
```

- `erasable_texts` wird `pub(crate)` oder entfällt; die Fassade erhält nur `ErasureMarks`. Alternativ zieht die Engine Löschen und Prüfen ganz an sich.
- Marken entstehen **nach** dem Sperren der Slots, im selben Abschnitt wie `erase` (schließt das Zeitfenster aus 3.1). Die Stelle in `engine/erasure/` vor Umsetzung lesen.
- Texte unter 8 Byte: Marke aus dem ganzen Text, geprüft mit `scan_needles`; sonst `NotPossible(TextTooShort)`. Nie `occurrences: 0` ohne Suche.
- Verschlüsselter Store: `NotPossible(Encrypted)`, solange der Scan Klartext in Chiffrat sucht. Die Engine kennt den Verschlüsselungszustand, die Fassade nicht.
- **Kompatibilität:** `EraseReport` und `VerifyReport` werden von `contextra-cli` (`output.rs`, `commands.rs`, Test `verify_erased.rs`), `tools/storebench` und `contextra/tests/ps_loeschen.rs` gelesen. Additiv ändern: `occurrences` und `files_scanned` bleiben, neu kommt `disk_check`. `Purged` mit `NotPossible` darf nicht als bestanden dargestellt werden.

**Tests zuerst:** (1) `PIN 931` löschen → `NotPossible(TextTooShort)`. (2) Verschlüsselter Store → `NotPossible(Encrypted)`. (3) `upsert` zwischen Marken-Lesen und `erase` (Fault-Hook) → neue Fassung wird erfasst. (4) `compile_fail`: `ErasureMarks` gibt keinen Text her.

**Umfang:** zwei Schritte (A1a Typen und Fassade, A1b Marken im Sperrabschnitt). Risiko mittel.

### A2. serde: Konstruktoren nicht umgehen

| Typ | Änderung | Hinweis |
| --- | --- | --- |
| `CollectionName` | `#[serde(try_from = "String", into = "String")]` | Wire-Format bleibt (JSON und bincode 1.3 tragen den Newtype als `String`). Golden-Tests unverändert grün. |
| `KeyScope` | `#[serde(try_from = "KeyScopeWire")]` mit Hilfsstruct `{ rules }`, das `new` aufruft | Serialize bleibt abgeleitet. Prüfen, dass `new` bereits persistierte Scopes nie ablehnt (Journal-Replay). |
| `CommitSeq` | Derive entfernen, manuell über `from_wire` deserialisieren, oder Doc korrigieren | Entscheidung nötig; `from_wire` prüft nichts. |
| `TenantId` | **kein** `try_from`; `Default` entfernen | Compiler zeigt alle Stellen, die still `SYSTEM` setzen (u. a. `Principal`). Vorher klären, ob persistierte Daten ein `Default` brauchen; sonst `INV-TENANT-1` anpassen. |

**Tests zuerst:** `serde_json::from_str::<CollectionName>("\"../x y:\\u0000\"")` muss `Err` liefern (heute `Ok`); Round-Trip-Golden für alle vier Typen; `KeyScope` mit Widerspruchspaar wird beim Deserialisieren abgelehnt.

### A3. Schreib-API: Ziel und Chunk-Indizes prüfen

Expand/Contract, damit nicht fünf Crates auf einmal brechen:

1. **Prüfen statt streichen:** `validate_write` verlangt `write.collection == handle.name` und eindeutige `chunk_index` (sonst `InvalidInput`). Etwa 30 Zeilen, kein API-Bruch.
2. **Später streichen:** Feld `collection` aus `DocumentWrite`; das Handle bestimmt das Ziel. Betroffen: `contextra-mcp/store_access.rs`, `contextra/src/lib.rs`, `ingest.rs`, `examples/embedded_facade.rs`, mehrere Tests.
3. **`chunk_index` aus der Position ableiten** (oder bei gewollten Lücken ein Typ `Chunks` mit `try_new`: nicht leer, Indizes eindeutig). Der Index wird in `packer`, `store/record.rs`, `ingest/chunking`, `hydrate.rs` und CLI-Ausgabe benutzt; erst nach Klärung, ob Lücken gewollt sind.

**Tests zuerst:** andere Collection und doppelter Index 0 erwarten `InvalidInput`.

### A4. `SlotRef` mit Generation (vor dem ersten Produktions-Aufrufer von `compact_collection`)

```rust
pub struct SlotRef { generation: GenerationId, slot: ChunkSlot } // nur die Engine erzeugt ihn
```

`EraseTarget::Slots`, `ExplainResponse.visible_slots` und `StagedOp::Retire` tragen `SlotRef`; die Engine lehnt eine veraltete Generation mit eigenem Fehler ab. Ein neuer `ContextraError`-Fall berührt `error_class_suite` und die Wire-Verträge. Bis dahin: ein Test, der fehlschlägt, sobald `compact_collection` außerhalb von Tests aufgerufen wird.

### A5. `BulkOutcome`; A6. Sichtbarkeit der Interna

- A5: `failed: Vec<(DocKey, ContextraError)>` und `#[must_use]`.
- A6: `Engine::storage`, `applier`, `erasure_gate`, `ErasureGate::unblock_slots` auf `pub(crate)`. Integrationstests in `contextra-engine/tests/` sehen das nicht (Aufrufer: `erase_residue.rs` 9, `erase.rs` 2, `v3e_red.rs` 2, `tenant_wrapper_coverage.rs` 1). Daher Feature `test-utils` mit `required-features` an diesen Test-Targets. `collection_by_id` bekommt dasselbe oder prüft den Katalog.

## 5. Phase B: Performance

**Voraussetzung für alle Pakete:** Ein Benchmark im Repository (`benchmarks/contextra-bench`) misst die Ausgangswerte auf derselben Maschine neu und legt sie in `evidence/` ab. Alle Zahlen unten sind **\[P\]**: synthetische Zipf- bzw. Manifold-Daten, 1 vCPU, 3 GB RAM, ext4 auf virtio, orientierend.

### B1. BM25 auf dem `ChunkSlot`-Pfad (PLAN.md S4a–S4d)

**Ausgangslage \[P\]** (100k Chunks, 3 Terme, k=50):

| Variante | Latenz | Exakt? |
| --- | --- | --- |
| Ist: `CorpusStats::over` (456 µs) plus `search()` (4.053 µs) | ≈ 4,5 ms | – |
| Prototyp: Term-at-a-time, dichter Akkumulator, Bitset als `allowed`, vorberechnete Norm | 507 µs | 50/50 identisch |
| Prototyp plus MaxScore-Pruning | 135 µs | 50/50 identisch |

Ursachen im Code \[C\]: `run_text_signal` hält `state.read()` über die ganze Suche. `CorpusStats::over` iteriert pro Anfrage über alle `allowed`-Slots mit `dyn`-Aufruf von `doc_len`. `search()` durchläuft die Postings zweimal (df-Zählung, dann Scoring). Es gibt kein Pruning; Block-Max-WAND (`wand.rs`) hängt nur am Altpfad, den PLAN.md S7 löscht. Der Tail ist `BTreeMap<Term, Vec<(u32, u32)>>`, also mindestens 8 B je Posting.

`D-100` schreibt den Schnellpfad schon vor: Applier-Zähler, wenn `allowed` alle sichtbaren Slots enthält, sonst Cache. Das ist Umsetzung, kein neues Konzept.

**Schritte:**

1. **Referenz einfrieren:** aktuelles `search()` bleibt als `search_reference` unter `#[cfg(test)]`.
2. **Statistik:** `stats = totals − Σ len(excluded)`, wenn `|excluded| < |allowed|`, sonst `over`. Voraussetzung (vorher lesen und testen): Der Tail führt ein Bitmap seiner Text-Slots, `totals()` bleibt unter `remove()` konsistent. Ganzzahlen, daher exakt.
3. **Ein Durchlauf:** je Term einmal die erlaubten `(slot, tf)` einsammeln, `df = len`, dann bewerten. Transienter Speicher Σdf × 8 B je Anfrage, begrenzen.
4. **Dichter Akkumulator:** `f64`-Array der Größe `max(allowed) + 1`, je Thread wiederverwendet (der Tail erlaubt bis `1 << 22` Slots, 32 MiB je Anfrage ohne Begrenzung). Norm je Slot mit demselben Ausdruck wie bisher: `1.0 - b + b * len / avgdl`.
5. **MaxScore, nur nach Messung (PLAN.md S9):** Schwellen mit `<` statt `<=` (bei Gleichstand gewinnt der kleinere Slot); Obergrenzen mit Rundungsreserve.

**Invarianten:** `I-ENG-8` bleibt (Korpora, die sich nur in nicht erlaubten Dokumenten unterscheiden, liefern bitgleiche Scores). `I-ENG-5` und `I-TXT-6` verlangen deterministische Ordnung in `f64` und Summanden in Byte-Reihenfolge der Terme; der Prototyp rechnet in `f32` und ist **nicht zulässig**.

**Gate:** Property-Test über zufällige Korpora, Queries und `allowed`-Mengen: Treffer, Reihenfolge und `score.to_bits()` identisch zu `search_reference`, kein Epsilon. Performance: gemessener Faktor gegen die Baseline; Zielwerte nach der Messung festlegen. Nach Abnahme die Zeile „nicht gemessen“ für 100k Chunks in der Produktspezifikation durch den Messwert ersetzen.

**Folgeschritt (S4a):** Der Tail belegt \[P\] 55,6 MiB für 4,82 Mio. Postings (**12,1 B je Posting**; delta-codierte Blöcke kämen auf etwa 2 B, rund 9 MiB). `SegmentPostings::from_decoded` dekodiert Segmente vollständig in RAM. Blockweises, träges Dekodieren mit Block-Max-Daten erst nach B1, mit eigener Messung.

### B2. Selbstkalibrierendes `ef`

**Ist \[C\]:** `RECALL_EF_FLOOR = 800` (`contextra-vector/src/index.rs:201`); `recommended_ef(k) = max(4·k, 800)`, genutzt nur in `signals.rs:88`. Der Wert ist an gleichverteilten Zufallsvektoren kalibriert (Worst Case).

**Ausgangslage \[P\]** (20k Vektoren, d=128, Kosinus, k=10):

| Daten | ef=64 | ef=200 | ef=800 |
| --- | --- | --- | --- |
| Manifold (intrinsisch 16-dim, embeddingnah) | Recall 1,000 / 101 µs | 1,000 / 249 µs | 1,000 / 758 µs |
| Uniformer Zufall | 0,534 / 153 µs | 0,852 / 435 µs | 0,992 / 1.398 µs |

Auf realistischen Daten kostet der Floor also etwa das 7,5-Fache an Latenz ohne Recall-Gewinn.

**Konzept:** Nach `publish_build` 200 Stichproben gegen den exakten Flat-Scan prüfen, das kleinste `ef` mit Recall ≥ Ziel als Zertifikat ablegen; die vorhandene `AdaptiveEfStateMachine` (`hnsw/adaptive_ef.rs`) dafür nutzen.

**Einschränkungen:**

- **Format:** Der `VSEG`-Header hat 56 Byte mit 3 reservierten Bytes. Ein Zertifikat braucht `SEGMENT_VERSION` 2 oder eine Sidecar-Datei. Entscheidung vor Beginn.
- **Filter:** Die Suche läuft immer mit `searchable = allowed ∩ has_vector`. Ein ungefiltert ermitteltes Zertifikat gilt nicht für selektive Filter. Regel: Zertifiziertes `ef` nur ohne wirksamen Filter, sonst `min(800, ef_cert × c(Selektivität))`, `c` aus Messung bei 10 %, 50 %, 100 %.
- **Löschnachweis:** Stichproben-Vektoren dürfen nicht auf die Platte. Gespeichert werden nur `(ef, Ziel-Recall, Stichprobenzahl, Seed)`. `erase_segment_layers` schreibt Vektor-Segmente neu; danach ist das Zertifikat ungültig und fällt auf 800 zurück.
- **Kosten:** 200 exakte Scans bei 100k × 128 d sind rund 2,6 GFLOP; nur im Hintergrund, nie im Commit-Pfad.
- **Fallback:** Ohne gültiges Zertifikat gilt 800. Erster Schritt: `recommended_ef(k, Option<EfCertificate>)`.

**Gate:** Recall@10 ≥ Ziel (Vorschlag 0,98, konfigurierbar) auf Manifold- und Zufallsdaten, ungefiltert und gefiltert (10 %, 50 %). Auf Zufallsdaten muss die Kalibrierung selbst auf etwa 800 kommen; das belegt, dass sie ehrlich ist.

### B3. ACORN mit SQ8

&#91;C\] `search_acorn` übergibt `sq8: None` (`hnsw/acorn_filtered.rs:96`), die gefilterte Suche rechnet immer in f32. Änderung: quantisierte Traversierung plus exaktes Rerank wie im ungefilterten Pfad, nur wenn SQ8 für den Index aktiv ist. Sortierung `(distance, slot)` bleibt. Gate: gefilterter Recall nicht schlechter als der f32-Pfad minus 0,005, Latenz gemessen. Risiko gering, Gewinn unbelegt.

### B4. WAL-Vorabfüllung: Entscheidung ausstehend

**Messung \[P\]** (512-B-Frames, ein Sync je Commit, auf einem **anderen** Code-Pfad):

| Variante | p50 | Commits/s |
| --- | --- | --- |
| Append auf wachsende Datei, `fdatasync` | 37,0 µs | 26.000 |
| Vorab mit Nullen gefüllt, dann Overwrite | 22,2 µs | 44.800 |
| `fallocate` oder sparse `set_len` | ≈ 19 µs | 45.000 |

Beim Append muss der Sync zusätzlich die Größenänderung im Dateisystem-Journal committen; das Verhältnis ist strukturell, die Absolutwerte sind auf virtueller Platte nicht übertragbar. Laut Projektdaten entfallen 71 % der Commit-Zeit auf fsync \[P\].

**Korrektur:** Gemessen wurde `io_seam/append_file.rs`, das Manifest und Journale bedient. Der echte Commit-Pfad ist `write_wal_batch` in `lsm/actor.rs:1118`: `write_at` auf ein wachsendes Segment, dann **`sync_all`**, beim ersten Header zusätzlich `sync_dir`. Die Werte sind darauf nicht übertragbar.

**Schritt 0 (Pflicht):** Messung im echten Pfad über `StoreIo` und `VfsFile`: wachsend plus `sync_all` gegen vorgefüllt plus `sync_data`. Weiter nur bei Faktor ≥ 1,3 auf ext4 und ohne Verschlechterung unter macOS (`F_FULLFSYNC`) und Windows.

**Falls weiter \[C\]:**

- `inspect_frame_slice` (`wal/mfw5.rs`, um Zeile 543) liefert `Torn` bei jedem Sync-Wort ≠ `0xC7F5A5C7`, also auch bei Nullen. Der Wiederanlauf würde bei jedem Start `set_len`, `sync_all` und `wal_torn_tail_total += 1` ausführen, im Modus `Buffered` zusätzlich `recovered_with_loss = true`. Nötig: neue Klasse „Null-Auffüllung bis Dateiende“ → `CleanEof` ohne Zähler. Ein vorab gefüllter Nullbereich muss als sauberes Ende gelesen werden, nicht als `Ambiguous` (`D-81`, `D-91`, `D-96`).
- Alle Leser der Dateilänge (Reader, `scan_segment_readonly`, `erase_wal_cut`, Rotation, `wal inspect`) müssen die logische Länge statt der Dateigröße nehmen; vorher per `grep` vollständig auflisten.
- Nullen statt `fallocate`, damit die Haltbarkeit nicht von der Behandlung nicht beschriebener Extents im Dateisystem abhängt.
- Pflicht: Fuzz-Ziel für `inspect_frame_slice`; Crash-Matrix (Absturz nach Füllen, Header, Frame, Sync); danach `verify-erased`. Der Speicherbedarf je Segment ist Konfiguration und gehört in die Platten-Zielwerte.

### B5. Zurückgestellt (nur Entwurf)

- **Lock-Konvoi:** \[C\] `run_text_signal` hält `state.read()` über die gesamte BM25-Suche, `run_vector_signal` nutzt `upgradable_read` mit Publish. `parking_lot` bevorzugt Schreiber: Ein wartender Writer blockiert neue Leser. Ob das real auftritt, ist nicht gemessen. Erst Mess-Gate (p99 eines Writers unter gemischter Last), dann Architekturentscheidung zu unveränderlichen, versionierten Tail-Segmenten per Arc-Swap (der `CommitSeq`-Reader-Mechanismus existiert, SPEC §6.9). Aufwand hoch.
- **Zero-Copy-Range-Scan:** `scan_prefix` liefert `BoxFuture<Vec<KvPair>>` (`ports/storage.rs:203`). Ein `Bytes`-Iterator würde die Lücke von 3,15× zu redb schließen \[P\], ist aber ein Port-Bruch (`capabilities.toml`, `API.md`, Arch-Test).

## 6. Phase C: Evidenzlücken

Die Abdeckungsmatrix des Projekts zeigt \[P\] für alle Crates `-` bei stress, loom, miri, asan, tsan und fuzz, also genau bei Durability- und Concurrency-Versprechen. `CLAUDE.md` nennt aber vorhandene Loom-Tests (`loom_erasure`, `loom_gate`, `loom_txn`).

- **C0:** Diese Tests mit den in `CLAUDE.md` genannten Kommandos laufen lassen; Matrix korrigieren oder Lücke belegen.
- Danach Miri für `contextra-sys` und `contextra-simd` (einzige `unsafe`-Inseln) und Fuzzing von `inspect_frame_slice` und `SegmentPostings::from_decoded` (PLAN.md S5 sieht Letzteres vor).
- Bekannt, ungeklärt: Ein früherer Lauf (01.12.) hatte 17 rote Tests, darunter einen echten Befund (`shard_for` nicht monoton). Ob das noch gilt, ist offen; die Testsuite muss einmal vollständig laufen, bevor Phase B abgenommen wird.

## 7. Reihenfolge

1. A3 Schritt 1 (kleinster Diff, schließt stille Fehlleitung), A1a, A1b, A2.
2. A5, A6, dann C0 und vollständiger Testlauf.
3. B1; parallel B2 Schritt „Fallback-Signatur“.
4. B2 Kalibrierung, B3.
5. B4 nur nach Schritt 0, Fuzz-Ziel und Crash-Matrix.
6. A4 spätestens vor dem ersten Produktions-Aufrufer von `compact_collection`.
7. Zielwert-Konsistenz: Die Produktspezifikation setzt p50 ≤ 10 ms und p95 ≤ 30 ms bei 100k Chunks bewusst über dem ursprünglichen Ziel von 2 ms. Die README nennt kein 2-ms-Ziel; nach B1 wird der Messwert dort eingetragen, damit Zielwert und Messung nicht auseinanderlaufen.

Begründung: Der Löschnachweis ist das Alleinstellungsmerkmal. Eine Prüfung, die bei kurzen Texten oder Verschlüsselung „bestanden“ aussieht, ohne zu suchen, schadet mehr als jede Latenz.

## 8. Offene Entscheidungen für Menschen

1. `TenantId::Default` entfernen oder `INV-TENANT-1` anpassen (A2).
2. `CommitSeq`: Derive entfernen oder Doc korrigieren (A2).
3. `collection` aus `DocumentWrite` streichen oder nur prüfen; `chunk_index` ableiten oder Lücken erlauben (A3).
4. Ziel-Recall und Selektivitätsfaktor für B2; Zertifikatsformat (`VSEG` v2 oder Sidecar).
5. Go oder No-Go für B4 nach Schritt 0.
6. Backlog 3.9 einplanen oder verwerfen.

## 9. Grenzen dieser Prüfung

- **Getestet \[M\]:** Befunde 1 (kurzer Text), 2, 4, 5 und das serde-Verhalten von `CollectionName` und `TenantId`, über Probe-Tests am HEAD mit Rust 1.89.0.
- **Nur gelesen \[C\]:** Befunde 6, 7, 8, `KeyScope`, `CommitSeq`, alle Code-Stellen in Phase B, WAL-Wiederanlauf. Gelesen wurden Kerntypen, Ports für Storage, Löschen und Commit, Engine-API, Fassade und die genannten Dateien; kein Vollaudit. Nicht geprüft: WAL-Details, Transaktionen und SSTables im Store, `graph`, `mcp`, `sys`, `simd`.
- **Nicht geprüft:** Verschlüsselungsfall von Befund 1, vollständige Testsuite, Clippy, `docs_consistency.py` und übrige CI-Gates, Crash-Verhalten, Hybrid-Retrieval-Qualität (laut Produktspezifikation selbst nicht gemessen), echte NVMe-Latenzen, macOS und Windows.
- Alle Performance-Zahlen sind \[P\]. Die Signaturen sind nicht kompiliert. Am Repository wurde nichts geändert.
