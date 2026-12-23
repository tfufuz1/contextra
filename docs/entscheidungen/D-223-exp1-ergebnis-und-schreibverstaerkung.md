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

## Grenzen

Nicht gemessen: eMMC (`R0`), `redb` im selben Aufbau, Verschlüsselung, SMART-Zähler, cgroup-`io.stat` (braucht Root).
