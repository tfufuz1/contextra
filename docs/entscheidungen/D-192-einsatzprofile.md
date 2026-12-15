# D-192 — Einsatzprofile, Platzreserve und Threads

**Status:** Angenommen, Umsetzung `B-50` · **Ergänzt:** `D-176` · **SPEC:** §8.7

## Kontext
Ohne Reserve führt ein voller Datenträger beim WAL-Anhang zu `Poisoned`, mit Reserve zu `ReadOnlyDegraded`. CLI und MCP schalten sie ein, die Bibliothek nicht (**Statisch geprüft**). Ein Integrator erfährt das erst im Feld. Die Profilnamen der v8 (`WalNoHmac`, `Full`) gibt es im Code nicht.

## Entscheidung
1. `DeploymentProfile` (`Standard`, `Edge`, `Regulated`) in `contextra-types`. `ContextraBuilder::profile(DeploymentProfile)` setzt geprüfte Vorgaben; der Builder führt Einzelwerte intern als `Option<T>`, damit explizite Überschreibungen nach `.profile(...)` in `build()` gegen die Profil-Invarianten geprüft werden können (nie stilles Überschreiben).

| | `Standard` (Vorgabe) | `Edge` | `Regulated` |
| --- | --- | --- | --- |
| Durability | `Synced` | `Synced` | `Synced`, nicht lockerbar |
| Platzreserve 128 MiB | aus | **an** | **an**, nicht abschaltbar |
| Verschlüsselung | wählbar | wählbar, Warnung ohne | Pflicht |
| `SameDevicePolicy` (`D-191`) | `Allow` | `Warn` | `Reject` |
| `use_mmap` (`D-196`) | aus (schaltbar) | aus (schaltbar) | aus, **nicht aktivierbar** |
| Suchthreads | automatisch (`None`) | höchstens 2 | höchstens 2 |
| Compaction-I/O-Limit | `None` | `32 MiB/s` (Startwert) | `32 MiB/s` (Startwert) |
| Beobachtungspfad | aus (einschaltbar) | an | an |

2. `Standard` ändert kein bestehendes Verhalten (ohne eingeschalteten Beobachtungspfad läuft kein Leerungs-Task, `try_observe` liefert `Rejected(Disabled)`).
3. **Harte Prüfmatrix in `build()` für `Regulated` (scheitern immer mit Fehler, nie still):**
   - `durability != Synced` → `DurabilityConfig`
   - `erase_reserve == false` → `DurabilityConfig`
   - fehlender `KeyProvider` → `InvalidInput`
   - `use_mmap == true` → `InvalidInput` (`D-196`)
   - Schlüsseldatei auf demselben Gerät wie `data_dir` → `PolicyViolation` (`D-191`)
4. `Edge` nutzt einen eigenen, begrenzten Suchpool statt des globalen Rayon-Pools. Ob `rayon::join` auf vier Kernen überhaupt hilft, entscheidet eine Messung. Ist der Nutzen kleiner als 10 % bei p95, läuft `Edge` sequenziell.
5. `CompactionConfig::max_io_bytes_per_second` ist `None` in `Standard` und `Some(32 * 1024 * 1024)` (32 MiB/s Startwert) in `Edge` und `Regulated`; Feinjustierung erfolgt auf Zielhardware.
6. `Micro` (unter 1 GiB RAM) kommt nach 1.0: Die Reserve von 128 MiB folgt aus der festen Umschreibgrenze von 64 MiB, die dafür erst einstellbar werden muss.

## Abnahme
Voller Datenträger im Profil `Edge`: Lesen und Löschen funktionieren, danach nimmt der Store wieder Schreibvorgänge an. Getestet auf einem echten kleinen Dateisystem, nicht nur mit `CrashVfs`.
