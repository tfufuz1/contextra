# D-223 — Ergebnis von `EXP-1`: Single-Truth-8R wird gebaut, Schreibverstärkung sinkt vor der Abnahme

**Status:** Angenommen 2026-12-23 · **Ergänzt:** `D-207` §1.5, `D-211` · **Grundlage:** `B-1060`, Rohdaten in `evidence/2026-12-23-exp1-schreibverstaerkung/`

## Messung

Entwicklungsrechner, NVMe, ext4, ohne andere Agenten, `block-io --nur-geraet` (Gerätezähler `/sys/block/*/stat`, fremde Schreiblast nicht abgezogen, also Obergrenze). Last: Dokumente zu 2.806 B über die Engine.

| Fall | Dokumente | Commit je 1 Dokument | Commit je 16 Dokumente |
| --- | --- | --- | --- |
| Format 8 heute | 10.000 | 6,7 / 6,8 / 6,9 | 5,2 / 4,9 / 4,9 |
| ohne `CSG2` | 10.000 | 5,4 / 5,5 / 5,5 | 3,8 / 4,1 / 3,7 |
| ohne `CSG2` | 100.000 | **8,3 / 8,3 / 8,4** | **3,6 / 3,6 / 3,6** |

Formal gültig sind nur die drei Läufe mit 100.000 Dokumenten in Gruppen zu 16. Alle anderen verletzen die Regel „0 Swap-Seiten“ (19 bis 2.389 Seiten, ausschließlich zram, die Swapdatei blieb leer), einige auch die Grenze für fremde Schreiblast. Fremde Last kann den Wert nur erhöhen, um höchstens rund 0,2. Der Fehlschlag bei Einzel-Commits ist damit belastbar.

## Entscheidung

1. **Single-Truth-8R wird gebaut** (`DR1-12` bis `DR1-18`). `D-207` §1.5 führt auch bei verfehltem `AB-5` nicht am Umbau vorbei: `Blob-V6` setzt auf ihm auf, Format 9S verlangt zusätzlich ein verfehltes `AB-6` oder zwei strukturelle Defekte.
2. **Die Schwelle `< 6,0×` bei `grp = 1` bleibt.** Sie gilt am fertigen Prüfling (`AB-5`).
3. **Vor der Abnahme sinkt die Schreibverstärkung mit einfachen Mitteln** (`B-584`): zuerst Anteile je Dateiart zählen, dann die Vorabnullung des WAL (rechnerisch Faktor 2 auf den Log-Anteil, `D-207`: `z = 2`) und die Verdichtungsstrategie angehen.
4. **`Blob-V6` bleibt gesperrt**, bis die Abnahme mit diesen Maßnahmen weiter `≥ 6,0×` misst.

## Nachtrag 2026-12-23: Maßnahmen aus `B-584`

Gleiche Last, 100.000 Dokumente, Rohdaten im selben Verzeichnis (`*-nach-b584-*`, `commit-latenz.txt`, `wiederanlauf.txt`, `fsync-probe.txt`).

| Fall | gezählt vorher | gezählt nachher | Gerät vorher | Gerät nachher (drei Läufe) |
| --- | --- | --- | --- | --- |
| Commit je 1 Dokument | 6,53 | 4,91 | 8,3 / 8,3 / 8,4 | 6,03 / 6,03 / 5,99 |
| Commit je 16 Dokumente | 3,47 | 4,27 | 3,6 | 5,17 / 5,13 / 5,15 |

1. **Verdichtung** fasst nur benachbarte, ähnlich große Tabellen zusammen (Stufenbreite 6, höchstens 16 Tabellen). Die Speicherschätzung folgt dem blockweisen Merge; vorher endete jeder Merge über rund 116 MiB mit `MemoryBudgetExceeded`.
2. **WAL-Ausrichtung:** Im Modus `Synced` beginnt jeder Schreibvorgang auf einer neuen 4-KiB-Seite (`INV-LOG-1`), Nutzdaten 2,55 → 1,45. Commit-Latenz (Store, 20.000 Einzel-Commits, drei Läufe): p50 2,32–2,37 → 2,28–2,29 ms, p99 7,0–12,4 → 6,5–6,7 ms. **Ältere Binärstände lehnen solche Segmente als `WalCorruption` ab; das ist vor 1.0 hingenommen.** Neue Binärstände lesen alte Segmente.
3. **Checkpoint nach Bytes statt Frames** (`Micro 8`, `Edge 16`, `Standard` 32 MiB): Die Grenze von 4.000 Frames löste bei Einzel-Commits 26 Flushes aus, bei Gruppen zu 16 nur 5. Jetzt sind es in beiden Fällen 10. Preis bei Gruppen: mehr Flushes und eine Verdichtung, deshalb 3,47 → 4,27.
4. **Wiederanlauf** nach Abbruch (Engine, je drei Läufe): 2.000 Dokumente 0,31–0,38 s, 4.000 0,65–0,68 s, 8.000 1,2–1,35 s, 16.000 2,3–2,8 s. `Standard` steigt damit von rund 0,65 s auf rund 1,2 s im schlechtesten Fall bei Einzel-Commits. `A-5` (`≤ 500 ms` bei 10.000) war vorher nicht erfüllt und ist es weiter nicht.
5. **Vorabnullung** bleibt bei 1 MiB. Wiederverwendung scheidet aus (Klartext-Frames binden weder Segment noch Offset, gelöschte Bytes überlebten); kleinere Schritte brächten bei 10 statt 26 Segmentwechseln höchstens rund 0,1.

**Ergebnis:** `AB-5` (`< 6,0×`) ist bei Einzel-Commits mit 6,03 im Median **verfehlt**. Alle drei Läufe sind zudem ungültig (2 bis 280 Swap-Seiten, keine fremde Schreiblast). Die Schwelle bleibt. **Entschieden:** `Standard` bleibt bei 32 MiB; 64 MiB verlängerten den Wiederanlauf auf rund 2,5 s, und `A-5` ist schon jetzt verfehlt.

**Abstand Gerät zu Zählung:** Ein `fdatasync` in eine vorab genullte Datei kostet am Gerät nur die geschriebene Seite (4.102 Byte ausgerichtet, 7.199 angehängt, `fsync-probe.txt`); ein ext4-Journalschreiben je Commit gibt es also nicht. Die verbleibende Differenz von rund 1,1 (je 1) und 0,9 (je 16) ist **ungeklärt**.

## Grenzen

Nicht gemessen: eMMC (`R0`), `redb` im selben Aufbau, Verschlüsselung, SMART-Zähler, cgroup-`io.stat` (braucht Root).
