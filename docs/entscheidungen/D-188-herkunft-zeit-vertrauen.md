# D-188 — Herkunft, Roboterzeit und Vertrauen ohne neuen Formatbruch

**Status:** Angenommen, revidiert 2026-12-17 (`D-207`), Umsetzung `B-47` · **SPEC:** §8.2, §10.2 (Gate B-4)

## Kontext
Wahrnehmungen brauchen Quelle, Zeit und Vertrauensstufe. Im Code fehlt das. `ProvenanceRecord` in `crates/contextra-types/src/provenance.rs` beschreibt etwas anderes, nämlich welche Suchsignale zu einem Treffer führten. Der vorhandene Typ `MemoryType` wird wiederverwendet. `DecayFunction` erscheint nicht an `Observation`, solange nichts verfällt. `ChunkRecord` trägt aber typisierte, sortierte Metadaten (`BTreeMap<String, MetadataScalar>`), und `FilterExpr` filtert darauf **vor** dem Score (**Statisch geprüft**).

Der Metadatenindex hält je Feld **eine Bitmap pro Wert**. Nanosekunden-Zeitstempel erzeugten dort einen Eintrag je Chunk. Zahlvergleiche laufen über `f64` und verlieren oberhalb von 2^53 Genauigkeit. Ein grober Filter je Stunde hilft nicht: Bei „die letzten 30 Sekunden“ verdrängen andere Treffer die passenden, bevor genau gefiltert wird, und ohne Weltzeit findet er nichts.

Ein Löschauftrag je Dokument wäre für eine ganze Quelle zu teuer, der Löschweg selbst ist in `D-197` geregelt.

## Optionen
- **A: Neue Felder in `ChunkRecord`.** Verworfen: zweiter Formatbruch.
- **B: Freie Metadaten je Anwendung.** Verworfen: nicht erzwingbar, fälschbar.
- **C: Typen in Rust, gespeichert unter reserviertem Metadaten-Präfix.** Gewählt. Fachfelder brauchen damit nie einen eigenen Formatbruch, auch nicht in Format 9.

## Entscheidung
1. **Typen in `contextra-types` (ohne `Default`):**
   - `#[non_exhaustive] pub enum SourceKind { Sensor, Perception, User, Operator, Planner, System }`
   - `#[non_exhaustive] pub enum Trust { Perceived, HumanProvided, Verified, System }`
   - `pub enum ClockKind { Boot, Process }`
   - `Origin`: `source_kind: SourceKind`, `source_id: String` (nicht leer, ≤ 128 B, keine Steuerzeichen), `clock_id: [u8; 16]`, `clock_kind: ClockKind`, `boot_epoch: u64`, `mono_ns: u64` (beide geprüft `<= i64::MAX as u64`), `wall_ns: Option<i64>`, `trust: Trust`, `confidence: Option<f32>` (endlich, `0.0..=1.0`). Der Name `Provenance` bleibt der Erklärung von Suchsignalen vorbehalten.
   - `Observation`: `origin: Origin`, `priority: ObservePriority`, `memory_type: MemoryType`, `text: String`, `vector: Option<Vec<f32>>`, `place: Option<String>`, `mission: Option<String>`, `pinned: bool`, `observation_id: Option<String>`, `extra_metadata: BTreeMap<String, serde_json::Value>` (nur Skalare mit Ganzzahlen im `i64`-Bereich, lehnt Präfix `_ctx.` ab; `MetadataScalar` liegt in `contextra-store` und damit außerhalb von Ring 0, die Engine wandelt um). `Origin` und `Observation` entstehen nur geprüft über `try_from` aus `OriginParts` bzw. `ObservationParts`; `ObservationParts::new` verlangt die Herkunft. `pinned` gilt nur mit `Trust::HumanProvided` oder `Trust::System`.
2. **Doppelte Ablage mit klarer Rolle (`D-207`):** Die `_ctx.`-Felder sind die Wahrheit für Suche und Anzeige. Zusätzlich trägt der Record-Kopf des neuen Kerns eine interne Quellnummer, `boot_epoch` und `boottime_ns`, damit der Store `erase_source` und Fristen ohne Engine ausführen kann. Der Beobachtungspfad setzt beides aus derselben Quelle; ein Test prüft die Gleichheit.
   Präfix `_ctx.` ist reserviert. Generische Schreibwege (`upsert`, `insert`, MCP, Ingest) lehnen es mit `InvalidInput` ab. Nur der Beobachtungspfad setzt es. Die Konstanten liegen ausschließlich in `contextra-types`.

| Feld | `MetadataScalar`-Typ | Im Metadatenindex |
| --- | --- | --- |
| `_ctx.record_kind` | `Str` (`"observation"`, `"clock_offset"`, `"attestation"`) | ja |
| `_ctx.source_kind`, `_ctx.trust`, `_ctx.memory_type`, `_ctx.place`, `_ctx.mission` | `Str` | ja |
| `_ctx.pinned` | `Bool` | ja |
| `_ctx.source_id` | `Str` (≤ 128 Byte) | ja |
| `_ctx.clock_id` | `Str` (32 Hex-Zeichen) | ja |
| `_ctx.clock_kind` | `Str` (`"boot"` oder `"process"`) | ja |
| `_ctx.boot_epoch` | `Int(i64)` (monotoner Epochenzähler über Reboots, `D-202`) | **nein**, im `TimeIndex` (Nr. 3) |
| `_ctx.mono_ns` | `Int(i64)` (geprüft `>= 0`) | **nein**, im `TimeIndex` (Nr. 3) |
| `_ctx.wall_ns` | `Int(i64)` (nur wenn `Some`) | **nein**, im `TimeIndex` (Nr. 3) |
| `_ctx.confidence` | `FloatBits(f64::from(c).to_bits())` (nur wenn `Some`) | **nein** |

3. **Zeitindex im RAM (`TimeIndex`):**
   - Je `clock_id` parallele Arrays `TimeSeries { ts: Vec<i64>, slots: Vec<u32> }` (**12 Byte/Eintrag**, ohne Struct-Padding → `mono_ns` + `wall_ns` = **24 Byte/Beobachtung** ≤ 32 Byte) plus ein kleiner `BTreeSet<(i64, u32)>`-Tail (Merge ab 1.024 Einträgen) für $O(\log N)$ Einfügen bei überholendem P0 (`D-187` Nr. 9) ohne $O(N)$-Verschiebung unter `CollectionView::state.write()`.
   - **Pflicht-Hook bei Cutover (`rekey_view` in `crates/contextra-engine/src/apply/mod.rs`):** `TimeIndex::remap(&moved)` läuft neben `MetadataIndex::remap` und `TextView::remap` und verwirft zurückgezogene Slots.
   - Treffer aus `TimeIndex` werden immer mit `vis.visible_bitmap(seq)`, ACL, Taint und `ErasureGate` in `QueryScope` geschnitten.
   - **Suchparameter `TimeWindow`:** `MonoRange { clock_id, from_ns, to_ns }`, `RecentMono { duration_ns }`, `WallRange { from_ns, to_ns }`. Filtert auf Ganzzahlen **vor** Score und Top-k. Relative Fenster nutzen immer die monotone Uhr. Beobachtungen ohne Weltzeit fehlen in `WallRange`, ihre Anzahl steht als `omitted_without_wall_clock: u64` in der Antwort. Normale Beobachtungssuchen filtern standardmäßig auf `_ctx.record_kind = "observation"`.
4. Reihenfolge innerhalb einer `clock_id`: `mono_ns`. Sonst: `CommitSeq`. Die Wanduhr ordnet nie.
5. **Uhr:** `Clock::monotonic_nanos` zählt ab Prozessstart und liefe nach einem Prozessneustart rückwärts. Der Port `BootClock` liefert deshalb `boot_id` (`[u8; 16]`) und `mono_ns` gemeinsam, unter Linux aus Kernel-Boot-Kennung und `CLOCK_BOOTTIME` (zählt auch im Standby, `clock_kind = Boot`). Der Systemaufruf liegt in `contextra-sys` und erfindet keine Werte. Gibt es die Uhr nicht (Windows, macOS), nimmt die Engine eine zufällige Kennung je Prozessstart mit `Clock::monotonic_nanos` (`clock_kind = Process`).
6. Fehlt die Weltzeit, bleibt sie leer und wird nie geklemmt. Ihr Vertrauensgrad steht als `WallTrust` (`Untrusted`, `Rtc`, `Synced`) je `boot_epoch` im Checkpoint. Eine spätere Zeitkorrektur je `clock_id` wird als eigener Datensatz (`_ctx.record_kind = "clock_offset"`, `_ctx.clock_id`, `_ctx.wall_offset_ns: Int(i64)`) geführt; alte Datensätze werden nicht umgeschrieben.
7. Keine API stuft `Trust` automatisch hoch. Eine Bestätigung ist ein neuer Datensatz (`_ctx.record_kind = "attestation"`, `_ctx.target_doc_key`, `_ctx.attested_by`, `_ctx.trust = "verified"`).
8. Treffer ohne `_ctx.`-Felder liefern `origin = None`, nie eine erfundene Vertrauensstufe. Alle Treffer bleiben nicht vertrauenswürdige Daten (`D-177`).
9. **Vielfalt der Werte:** Der Metadatenindex wächst mit der Zahl verschiedener Werte. `place` und `mission` sind Bezeichner, keine Koordinaten oder Zeitstempel. Ab 10.000 verschiedenen Werten je Feld (Startwert) folgen Warnung und Metrik. Abgelehnt wird nicht, sonst gingen Beobachtungen verloren.
10. **Deadlock-freies Löschen nach Quelle (`erase_source` im Einklang mit `D-197`):**
    1. Beobachtungs-Warteschlange leeren (`flush`).
    2. Aktuellen `CommitSeq` lesen und alle `DocKey`s der Quelle in der Collection einsammeln.
    3. In begrenzten Stapeln (Startwert 64 Dokumente) die deduplizierten `DocLocks`-Streifen des Stapels in **streng aufsteigender Reihenfolge `0..256`** exklusiv sperren, gemeinsam ausblenden, alle Generationen nach `D-197` einsammeln (ältere Generationen einmal je Stapel seitenweise lesen), einen gemeinsamen Löschlauf ausführen, `mark_source_purged` je Dokument rufen, Guards freigeben. Im neuen Kern liefert der Schlüsselindex alle Fassungen direkt, und ein Löschabschluss gilt für den ganzen Stapel.
    4. Rückgabe: `EraseSourceReport { erased_through: CommitSeq, documents_erased: usize, affected_slots: usize, stage: EraseStage }`. Später eingetroffene Beobachtungen derselben Quelle sind neue Daten; wer sie verhindern will, stoppt zuerst die Quelle.

## Konsequenzen
- Vertrauen ist eine Angabe des einbettenden Prozesses. Contextra prüft nicht, ob ein Sensor lügt.
- Bestehende Vor-1.0-Stores mit eigenen `_ctx.`-Feldern werden nicht unterstützt.

## Abnahme
Compile-Fail-Test für `Observation` ohne Herkunft. Uhrsprung um ±10 Jahre ändert keine Reihenfolge. 100.000 Beobachtungen: Metadatenindex wächst nicht mit der Zahl der Zeitstempel, Zeitindex höchstens 32 Byte je Eintrag. 10.000 Beobachtungen in einer Stunde, Fenster 30 s: jeder passende Treffer wird gefunden, auch ohne Weltzeit. Löschen einer Quelle mit 1.000 Dokumenten liest den Bestand höchstens einmal, auch bei parallelem Schreiben ist alles bis `erased_through` entfernt.
