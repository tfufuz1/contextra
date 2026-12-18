# D-197 — Löschen: nebenläufig sicher und vollständig ohne Vollscan

**Status:** Angenommen, 2026-12-15, umgesetzt (`2685016d9`, `6d0283b73`); revidiert 2026-12-17 (`D-207`) und 2026-12-18 (`D-208`, `514c8a1c8`, `3c768ac10`, `1bc76992e`) · **SPEC:** §9.2

## Kontext
Drei inzwischen behobene Befunde am Löschweg der Engine (`crates/contextra-engine/src/collection/purge.rs`), mit Wegwerf-Tests belegt (**Verifiziert**, 2026-12-15):

1. **Datenverlust.** Zwischen dem Ausblenden (`commit_erase_retire`) und der Schreibsperre des Löschkerns (`publish_gate`) kann ein `upsert` dasselbe Dokument neu anlegen. Der Löschlauf entfernt danach den Manifestschlüssel und damit auch das **neue, bestätigte** Manifest. Das Dokument ist weg. Jeder weitere `upsert` scheitert mit `Conflict`, auch nach einem Neustart, denn der Katalog hält die Quelle für aktiv. Das gelang über `upsert` und `erase_with_marks` im ersten Versuch. `purge_retired_with_marks` hat dieselbe Lücke (**Statisch geprüft**).
2. **Vollscan.** Jedes `erase` lädt alle Datensätze der Collection samt Text in den Speicher.
3. **Falle beim Beheben von Nr. 2.** `LsmStorage::source_record` kennt nur die Slots der **aktuellen** Generation: Beim ersten Manifest einer neuen Generation leert `CatalogState` die Slotliste. Eine Verdichtung lässt die Datensätze der alten Generation aber auf der Platte. Im Test nannte der Katalog einen Slot, drei Datensätze lagen vor. Wer nur `source_record` nutzt, meldet `Purged` und lässt Text zurück.

## Optionen
- **A: Katalog merkt sich Slots aller Generationen.** Verworfen: Formatbruch im Aktor-Snapshot, der Katalog wächst mit jeder Verdichtung.
- **B: Verdichtung entfernt die alte Generation sofort.** Verworfen: macht jede Verdichtung zum vollen Löschlauf.
- **C: Aktuelle Slots gezielt lesen, alte Generationen seitenweise durchsuchen.** Gewählt. Alte Generationen ändern sich nicht mehr, ein seitenweiser Scan ist dort ohne gemeinsamen Lesestand richtig.

Gegen Nr. 1: Eine Prüfung „Manifest noch weg?“ direkt vor dem Löschlauf genügt nicht, dahinter bleibt ein Fenster. Gewählt ist eine Sperre je Dokument.

## Entscheidung
1. **Schreibsperre je Dokument:** `upsert` und `insert` halten sie geteilt, jeder physische Löschlauf exklusiv, vom Lesen des Manifests bis nach `mark_source_purged`. Schreiber untereinander behindern sich nicht.
2. `delete` und das Löschen einzelner Slots brauchen die Sperre nicht: Sie legen kein Manifest an und sind durch die Versionsprüfung geschützt.
3. **Alle Fassungen finden:** Slots aus `source_record` in **deren** Generation, dazu ein seitenweiser Scan aller älteren Generationen. Der Scan nimmt eine **Menge** von Dokumenten, damit ein Auftrag über viele Dokumente (`D-188` Nr. 10) die alten Generationen nur einmal liest.
4. Im Speicher bleiben nur Schlüssel und Inhaltsmarken (höchstens 64 Byte je Datensatz), nie Texte über eine Seite hinaus.
5. `mark_source_purged` läuft nur unter der Sperre und erst, nachdem der Löschlauf `Purged` gemeldet hat. Zuvor sind alle Slots aus `source_record` in den Auftrag aufgenommen, sonst vergisst der Katalog Reste.

6. **Format-8-Härtung (`D-208`, umgesetzt):** `erase_replacement_name` begrenzt Dateinamen gegen `ENAMETOOLONG` (`1bc76992e`), `ErasureError::Io` trägt PII-freies `ErasureIoStage` + `errno` (`514c8a1c8`), `erase_segments_cost`/`erase_segments_inner` sind unter `flush_mutex` (`flush_mutex < erasure_kernel < manifest_mutex`) gegen `segment_merge` synchronisiert, `LeaseCheck::PendingBackupLease` liefert strukturiert `ErasureError::Busy` (`3c768ac10`).
7. **Neuer Kern (`D-207`, Soll):** `5 DOC_STRIPES` wird im neuen Kern **ausschließlich für Schritte 1–2 (`Gated`-Setzung)** gehalten und **vor** Schritt 4 (Segment-Umlagerung / Purge) wieder freigegeben (`D-207 §3.7.5`). Nr. 3 vereinfacht sich: Der Schlüsselindex führt jede noch vorhandene Fassung eines Dokuments, ein Scan alter Generationen entfällt. `Subject-DEK`-Widerruf + fristgebundene FADE-Umlagerung + **zwei** Checkpoints vor `unlink` und `Purged` (`D-207`, `D-208`).

## Konsequenzen
- Ein `upsert` wartet, solange dasselbe Dokument gelöscht wird. Durch die Aufteilung in Streifen trifft das selten auch ein anderes.
- Nach einer Verdichtung kostet `erase` weiter Zeit im Umfang der alten Generation, aber keinen Speicher. `purge_retired` räumt sie weg.
- Der Löschlauf des Stores und der Plattenscan der Fassade (`verify_erased`) lesen weiterhin den ganzen Bestand. Das ist der Löschnachweis und bleibt. Zugesagt wird **begrenzter Speicher**, nicht konstante Laufzeit.
- Vor 1.0 gibt es keine Reparatur für Stores, die der erste Befund schon getroffen hat.

## Abnahme
Die Testliste steht im Backlog der Engine. Pflicht: Nebenläufiges `upsert` und `erase` verliert in 100 Runden keinen bestätigten Stand, und `erase` nach einer Verdichtung hinterlässt keinen Text.
