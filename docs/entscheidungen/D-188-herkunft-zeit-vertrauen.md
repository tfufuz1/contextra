# D-188 — Herkunft, Roboterzeit und Vertrauen ohne neuen Formatbruch

**Status:** Angenommen, Umsetzung `B-47` · **SPEC:** §8.4

## Kontext
Wahrnehmungen brauchen Quelle, Zeit und Vertrauensstufe. Im Code fehlt das. `ProvenanceRecord` in `crates/contextra-types/src/provenance.rs` beschreibt etwas anderes, nämlich welche Suchsignale zu einem Treffer führten. Der vorhandene Typ `MemoryType` wird wiederverwendet. `DecayFunction` erscheint nicht an `Observation`, solange nichts verfällt. `ChunkRecord` trägt aber typisierte, sortierte Metadaten (`BTreeMap<String, MetadataScalar>`), und `FilterExpr` filtert darauf **vor** dem Score (**Statisch geprüft**).

Der Metadatenindex hält je Feld **eine Bitmap pro Wert**. Nanosekunden-Zeitstempel erzeugten dort einen Eintrag je Chunk. Zahlvergleiche laufen über `f64` und verlieren oberhalb von 2^53 Genauigkeit. Ein grober Filter je Stunde hilft nicht: Bei „die letzten 30 Sekunden“ verdrängen andere Treffer die passenden, bevor genau gefiltert wird, und ohne Weltzeit findet er nichts.

`erase` liest für **jedes** Dokument alle Datensätze der Collection samt Text (`document_records` → `stored_records` in `crates/contextra-engine/src/collection/purge.rs`) und startet je Dokument einen eigenen Löschlauf (**Statisch geprüft**). Eine Quelle mit N Dokumenten kostete N-mal den ganzen Bestand.

## Optionen
- **A: Neue Felder in `ChunkRecord`.** Verworfen: zweiter Formatbruch.
- **B: Freie Metadaten je Anwendung.** Verworfen: nicht erzwingbar, fälschbar.
- **C: Typen in Rust, gespeichert unter reserviertem Metadaten-Präfix.** Gewählt, `STORE_FORMAT` bleibt 8.

## Entscheidung
1. Typen `Observation` und `Origin` in `contextra-types`. `Origin` (Art, Kennung, Zeit, Vertrauen) ist Pflichtfeld des Konstruktors, es gibt kein `Default`. Der Name `Provenance` bleibt der Erklärung von Suchsignalen vorbehalten.
2. Präfix `_ctx.` ist reserviert. Generische Schreibwege (`upsert`, MCP, Ingest) lehnen es mit `InvalidInput` ab. Nur der Beobachtungspfad setzt es.

| Feld | Typ | Im Index |
| --- | --- | --- |
| `_ctx.source_kind`, `_ctx.trust`, `_ctx.memory_type`, `_ctx.place`, `_ctx.mission`, `_ctx.pinned` | Text bzw. Bool | ja |
| `_ctx.source_id` | Text, ≤ 128 Byte | ja |
| `_ctx.clock_id` | Text, 32 Hex-Zeichen | ja |
| `_ctx.clock_kind` | `boot` oder `process` | ja |
| `_ctx.mono_ns`, `_ctx.wall_ms`, `_ctx.confidence` | Zahl | **nein**, Zeiten im Zeitindex (Nr. 3) |

3. **Zeitindex im RAM:** je `clock_id` eine nach `mono_ns` sortierte Liste `(mono_ns, Slot)`, dazu eine nach `wall_ms`. Aufbau beim Öffnen aus den Datensätzen, höchstens 32 Byte je Beobachtung. Das Zeitfenster ist ein eigener Suchparameter, kein `FilterExpr`, und filtert auf Ganzzahlen **vor** Score und Top-k. Relative Fenster nutzen immer die monotone Uhr. Beobachtungen ohne Weltzeit fehlen in Weltzeit-Fenstern, ihre Anzahl steht in der Antwort.
4. Reihenfolge innerhalb einer `clock_id`: `mono_ns`. Sonst: `CommitSeq`. Die Wanduhr ordnet nie.
5. **Uhr:** `Clock::monotonic_nanos` zählt ab Prozessstart und liefe nach einem Prozessneustart rückwärts. Ein neuer Port liefert deshalb Kennung und Zeit gemeinsam, unter Linux Kernel-Boot-Kennung und `CLOCK_BOOTTIME` (zählt auch im Standby), `clock_kind = boot`. Der Systemaufruf liegt in `contextra-sys` und erfindet keine Werte. Gibt es die Uhr nicht (Windows, macOS), nimmt die Engine eine zufällige Kennung je Prozessstart mit `Clock::monotonic_nanos` und kennzeichnet das mit `clock_kind = process`.
6. Fehlt die Weltzeit, bleibt sie leer. Eine spätere Zeitkorrektur je `clock_id` wird als eigener Datensatz geführt, alte Datensätze werden nicht umgeschrieben.
7. `trust ∈ {Perceived, HumanProvided, Verified, System}`. Keine API stuft automatisch hoch. Eine Bestätigung ist ein neuer Datensatz mit Verweis auf die bestätigte Beobachtung und der Identität des Bestätigenden.
8. Treffer ohne `_ctx.`-Felder liefern `origin = None`, nie eine erfundene Vertrauensstufe. Alle Treffer bleiben nicht vertrauenswürdige Daten (`D-177`).
9. **Vielfalt der Werte:** Der Metadatenindex wächst mit der Zahl verschiedener Werte. `place` und `mission` sind Bezeichner, keine Koordinaten oder Zeitstempel. Ab 10.000 verschiedenen Werten je Feld (Startwert) folgen Warnung und Metrik. Abgelehnt wird nicht, sonst gingen Beobachtungen verloren.
10. **Löschen nach Quelle ist ein Auftrag:** Warteschlange leeren, Slots der Quelle an einem `CommitSeq` bestimmen, gemeinsam ausblenden, dann **ein** Löschlauf über alle Schlüssel. Sehr große Mengen laufen in begrenzten Stapeln. Die Antwort nennt `erased_through: CommitSeq`. Später eingetroffene Beobachtungen derselben Quelle sind neue Daten. Wer sie verhindern will, stoppt zuerst die Quelle.

## Konsequenzen
- Vertrauen ist eine Angabe des einbettenden Prozesses. Contextra prüft nicht, ob ein Sensor lügt.
- Bestehende Vor-1.0-Stores mit eigenen `_ctx.`-Feldern werden nicht unterstützt.

## Abnahme
Compile-Fail-Test für `Observation` ohne Herkunft. Uhrsprung um ±10 Jahre ändert keine Reihenfolge. 100.000 Beobachtungen: Metadatenindex wächst nicht mit der Zahl der Zeitstempel, Zeitindex höchstens 32 Byte je Eintrag. 10.000 Beobachtungen in einer Stunde, Fenster 30 s: jeder passende Treffer wird gefunden, auch ohne Weltzeit. Löschen einer Quelle mit 1.000 Dokumenten liest den Bestand höchstens einmal, auch bei parallelem Schreiben ist alles bis `erased_through` entfernt.
