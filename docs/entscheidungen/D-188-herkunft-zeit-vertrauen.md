# D-188 — Herkunft, Roboterzeit und Vertrauen ohne neuen Formatbruch

**Status:** Angenommen, Umsetzung `B-47` · **SPEC:** §8.4

## Kontext
Wahrnehmungen brauchen Quelle, Zeit und Vertrauensstufe. Im Code fehlt das. `ProvenanceRecord` in `crates/contextra-types/src/provenance.rs` beschreibt etwas anderes, nämlich welche Suchsignale zu einem Treffer führten. `MemoryType` und `DecayFunction` sind als Typen vorhanden und werden wiederverwendet. `ChunkRecord` trägt aber typisierte, sortierte Metadaten (`BTreeMap<String, MetadataScalar>`), und `FilterExpr` filtert darauf **vor** dem Score (**Statisch geprüft**).

Der Metadatenindex hält je Feld **eine Bitmap pro Wert**. Nanosekunden-Zeitstempel erzeugten dort einen Eintrag je Chunk. Zahlvergleiche laufen über `f64` und verlieren oberhalb von 2^53 Genauigkeit.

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
| `_ctx.boot_id` | Text, 32 Hex-Zeichen | ja |
| `_ctx.mono_ns`, `_ctx.wall_ms`, `_ctx.confidence` | Zahl | **nein** |
| `_ctx.hour` | ganze Stunde der Weltzeit, falls bekannt | ja |

3. Zeitbereiche filtern grob über `_ctx.hour`, danach exakt auf Ganzzahlen am geladenen Datensatz. Die Kandidatenzahl wird dafür erhöht, ein Unterschreiten von `k` wird gemeldet.
4. Reihenfolge innerhalb eines Starts: `mono_ns`. Zwischen Starts: `CommitSeq`. Die Wanduhr ordnet nie.
5. `boot_id` kommt über einen Port, unter Linux aus der Kernel-Boot-Kennung. `Clock::monotonic_nanos` zählt heute ab Prozessstart, nicht ab Boot. Nach einem Prozessneustart ohne Reboot liefe `mono_ns` damit rückwärts. Deshalb liefert der neue Port `boot_id` und `mono_ns` gemeinsam aus einer Uhr ab Boot (`CLOCK_BOOTTIME`, zählt auch im Standby). Der Systemaufruf liegt in `contextra-sys`.
6. Fehlt die Weltzeit, bleibt sie leer. Eine spätere Zeitkorrektur je `boot_id` wird als eigener Datensatz geführt, alte Datensätze werden nicht umgeschrieben.
7. `trust ∈ {Perceived, HumanProvided, Verified, System}`. Keine API stuft automatisch hoch. Eine Bestätigung ist ein neuer Datensatz mit Verweis auf die bestätigte Beobachtung und der Identität des Bestätigenden.
8. Treffer ohne `_ctx.`-Felder liefern `origin = None`, nie eine erfundene Vertrauensstufe. Alle Treffer bleiben nicht vertrauenswürdige Daten (`D-177`).

## Konsequenzen
- Vertrauen ist eine Angabe des einbettenden Prozesses. Contextra prüft nicht, ob ein Sensor lügt.
- „Lösche alles von Quelle X“ wird über den Filter auf Dokumente aufgelöst und je Dokument bis `Purged` geführt. Teilerfolg wird je Dokument gemeldet.
- Bestehende Vor-1.0-Stores mit eigenen `_ctx.`-Feldern werden nicht unterstützt.

## Abnahme
Compile-Fail-Test für `Observation` ohne Herkunft. Uhrsprung um ±10 Jahre ändert keine Reihenfolge. 100.000 Beobachtungen: Indexspeicher wächst nicht mit der Zahl der Zeitstempel.
