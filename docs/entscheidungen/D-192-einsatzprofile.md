# D-192 — Einsatzprofile, Platzreserve und Threads

**Status:** Angenommen, Umsetzung `B-50` · **Ergänzt:** `D-176` · **SPEC:** §8.7

## Kontext
Ohne Reserve führt ein voller Datenträger beim WAL-Anhang zu `Poisoned`, mit Reserve zu `ReadOnlyDegraded`. CLI und MCP schalten sie ein, die Bibliothek nicht (**Statisch geprüft**). Ein Integrator erfährt das erst im Feld. Die Profilnamen der v8 (`WalNoHmac`, `Full`) gibt es im Code nicht.

## Entscheidung
1. `ContextraBuilder::profile(DeploymentProfile)` setzt geprüfte Vorgaben. Einzelwerte danach haben Vorrang.

| | `Standard` (Vorgabe) | `Edge` | `Regulated` |
| --- | --- | --- | --- |
| Durability | `Synced` | `Synced` | `Synced`, nicht lockerbar |
| Platzreserve 128 MiB | aus | **an** | **an**, nicht abschaltbar |
| Verschlüsselung | wählbar | wählbar, Warnung ohne | Pflicht |
| Suchthreads | automatisch | höchstens 2 | höchstens 2 |
| Beobachtungspfad | wählbar | an | an |

2. `Standard` ändert kein bestehendes Verhalten.
3. Ungültige Kombinationen scheitern in `build()`, nie still.
4. `Edge` nutzt einen eigenen, begrenzten Suchpool statt des globalen Rayon-Pools. Ob `rayon::join` auf vier Kernen überhaupt hilft, entscheidet eine Messung. Ist der Nutzen kleiner als 10 % bei p95, läuft `Edge` sequenziell.
5. Die Compaction hat ein I/O-Limit. Startwert für `Edge` wird auf Zielhardware bestimmt.
6. `Micro` (unter 1 GiB RAM) kommt nach 1.0: Die Reserve von 128 MiB folgt aus der festen Umschreibgrenze von 64 MiB, die dafür erst einstellbar werden muss.

## Abnahme
Voller Datenträger im Profil `Edge`: Lesen und Löschen funktionieren, danach nimmt der Store wieder Schreibvorgänge an. Getestet auf einem echten kleinen Dateisystem, nicht nur mit `CrashVfs`.
