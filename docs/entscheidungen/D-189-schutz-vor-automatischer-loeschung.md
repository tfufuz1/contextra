# D-189 — `RetentionPin` und eindeutige Pin-Begriffe

**Status:** Angenommen, Umsetzung `B-47` · **SPEC:** §4.2 (`INV-ROB-7`), §7.2

## Kontext
„Pin“ meint im Code das Halten eines Segments im RAM (`crates/contextra-types/src/error.rs`) und das Halten eines Lesestands (`SnapshotGuard`). Robotik braucht eine dritte Bedeutung: Eine Hausregel darf nicht automatisch vergessen werden. Eine Verwechslung bliebe unbemerkt.

## Entscheidung
1. Drei Begriffe, nie das bloße Wort „Pin“ in neuen APIs: `RamPin`, `SnapshotPin`, `RetentionPin`. Bestehende öffentliche Namen bleiben bis zur nächsten inkompatiblen Version.
2. `RetentionPin` (`_ctx.pinned = true`) schützt vor jeder **automatischen** Entfernung. Das gilt für Ablauf, Decay und Verdichtung, sobald es sie gibt. `DecayFunction` ist am HEAD nur ein Typ, eine automatische Löschung gibt es nicht.
3. Eine **ausdrückliche** Löschung wirkt immer, auch auf geschützte Einträge. Sie wird im Bericht ausgewiesen. Ein Löschauftrag darf nicht an einem Pin scheitern.
4. Schutz setzen und aufheben ist ein eigener Commit. Contextra setzt ihn nie selbst.
5. Geschützte Einträge zählen gegen eine Obergrenze je Collection (Startwert 10.000). Darüber wird abgelehnt, sonst füllt ein Fehler den Datenträger.

## Abnahme
Jede neue automatische Entfernung bringt einen Test mit, der einen geschützten Eintrag überlebt sieht und ohne Prüfung rot ist.
