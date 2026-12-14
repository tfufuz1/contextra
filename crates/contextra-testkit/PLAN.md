<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-testkit`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-testkit` (`crates/contextra-testkit`) |
| Ring/Klasse | T (Werkzeug) |
| Disposition | behalten (`D-145`) |
| Stand | 11.12.2026, `HEAD f8b5c2f` (Revision 2, ersetzt die Fassung vom 08.12.2026) |
| Messbasis | `cargo test -p contextra-testkit --locked`: 113 bestanden, 1 ignoriert, 0 rot. Zero-Panic-Clippy auf lib: grün. Rust **1.97.0** (1.89.0 nicht ladbar). Loom nicht ausgeführt |
| Reifegrad | `CrashVfs` tragfähig; Speicher-Attrappe **semantisch falsch**; Konformanzsuiten ohne Abnehmer |
| Entscheidungen | D-145, D-127, D-102, D-89, D-90 |
| Befunde | `BX-09`, `TK-1`…`TK-7`; Wurzel `RP-6`, `RP-8` |
| SPEC | §10.3 |

## 2. Zweck und Abgrenzung

Eine Stelle für Testwerkzeuge aller Crates: absturzfähiges Dateisystem, Fehlerinjektion, steuerbare Uhr, Referenzimplementierungen der Ports, Konformanzsuiten, Crash-Matrix, Kanarien für Löschnachweise.

Leitsatz: **Eine Attrappe darf nie mehr erlauben als die echte Implementierung.** Eine zu nachsichtige Attrappe macht Fehler unsichtbar (Beispiel: `checkpoint` CK-1, Zurückrollen gelingt nur gegen Attrappen).

**Nicht Aufgabe:** Produktionscode, Benchmarks (nur die Mediumsprüfung `bench_support`).

## 3. Ist-Stand

`src/` rund 8 700 Zeilen. Nutzer als dev-dependency: `checkpoint`, `crypto`, `engine`, `store`, `sys`.

Status (`D-107`): `CrashVfs` E C T · `FaultVfs` E C T · Konformanzsuiten E C ◐ (nur Selbsttests) · Crash-Matrix-Tabelle E ✗ · Scanner-Positivkontrolle ◐ (`canary`) · Referenzmodell E C ◐.

Beleg: **[P]** Probe ausgeführt · **[C]** am Code gelesen.

| ID | Sev | Befund | Beleg |
| --- | --- | --- | --- |
| `TK-1` | P1 | `InMemoryStorageEngine` hält je Schlüssel nur die letzte Version. `get_at_seq(k, 1)` nach Überschreiben liefert `None` statt `v1`; ein gelöschter Schlüssel verschwindet für alle Snapshots. Die Moduldoku behauptet MVCC (Mehrversionen-Lesen). `scan_prefix_at` ist genauso betroffen. | [P] |
| `TK-2` | P1 | `rollback_to_tx` leert nur das Staging und meldet `Ok`. Der echte Store lehnt ein Zurückrollen unter die aktuelle `CommitSeq` ab. | [P], `in_memory_store.rs` |
| `TK-3` | P2 | `commit` vergibt die Sequenz **vor** dem Daten-Lock. Zwei parallele Commits können in falscher Reihenfolge anwenden; `last_seq_no` läuft den Daten voraus. | [C] |
| `TK-4` | P1 | Keine `run_*_suite` hat einen Aufrufer außerhalb des Crates; `run_storage_engine_suite` prüft weder `get_at_seq` noch `multi_get_at`, `scan_prefix_at` oder `rollback_to_tx`. Damit blieben `TK-1` und `TK-2` unentdeckt. | [C] |
| `TK-5` | P2 | Zwei Dateisystem-Doubles: `FaultVfs` kennt keinen Unterschied zwischen flüchtig und dauerhaft; ein „systematischer Crash-Test“ damit (`store/tests/core/wal_systematic_crash.rs`) kann verlorene ungesyncte Daten nicht zeigen. Daneben definieren Store-Tests über zehn eigene `Vfs`-Typen. | [C] |
| `TK-6` | P2 | Crash-Matrix nach SPEC §10.3 existiert nicht; Vollständigkeit ist nicht prüfbar. | [C] |
| `TK-7` | P3 | Dev-Kanten auf `testkit` stehen als befristete Ausnahmen in `tests/arch` (`ALLOWLIST`, Ablauf 30.04.2027). | [C] |

`TK-1`…`TK-7` sind neu (`TK-6` bisher nur als Tabellenzeile) und gehören ins `docs/fehlerinventar.md`.

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel |
| --- | --- | --- |
| intern | `ports`, `types` | unverändert; **nie** `store` als normale Abhängigkeit |
| extern | `bytes`, `parking_lot`, `tracing` | unverändert |
| Nutzer (dev) | `checkpoint`, `crypto`, `engine`, `store`, `sys` | zusätzlich `graph`, `text`, `vector` (Rückfrage RF-7 der Wurzel) |
| Features | `default = ["testkit", "erasure-conformance"]`; `testkit` ist leer | leeres Feature entfernen |

## 5. Zielarchitektur

### 5.1 Speicher-Attrappe mit echter Versionssicht

```rust
type Versions = BTreeMap<Vec<u8>, Vec<(u64 /*seq*/, Option<Bytes> /*None = Tombstone*/)>>;
struct Inner { data: Versions, staged: BTreeMap<TxId, Staged>, seq: u64, last_tx: TxId }
// EIN Lock um Inner: Sequenzvergabe und Anwendung sind ein Schritt (TK-3).
```

- `get_at_seq(k, s)`: letzte Version mit `seq ≤ s`; Tombstone ⇒ `None`.
- `rollback_to_tx`: gleiches Verhalten wie der echte Store (Fehler unterhalb der aktuellen Sequenz). Tests, die das alte Verhalten brauchen, prüfen eine Fiktion und werden mit dem `checkpoint`-Rückbau gelöscht.
- Keine Versionsbereinigung: Testdaten sind klein.

### 5.2 Wrapper statt eigener Attrappen

```rust
pub struct FaultStorage<S>    { /* Fehler beim n-ten Aufruf je Methode */ }
pub struct CountingStorage<S> { /* Aufrufzähler, z. B. „genau ein multi_get_at“ */ }
```

Beide delegieren an ein beliebiges `S: StorageEngine`, auch an den echten Store. Erst gebaut, wenn der erste migrierende Test sie braucht.

### 5.3 Ein Dateisystem-Double

`CrashVfs` wird das einzige. Es bekommt zusätzlich `fail_read(prefix, after, errno)` und Zähler je `OpKind`. Danach werden die vier externen `FaultVfs`-Nutzer umgestellt und `FaultVfs` gelöscht. Die spezialisierten `Vfs`-Typen in Store-Tests (Pausieren an Punkten) bleiben, solange sie Reihenfolgen steuern, die `CrashVfs` nicht ausdrückt.

### 5.4 Konformanz als Pflicht

Jede Implementierung eines Ports ruft die passende Suite aus **ihrem eigenen** Testordner (dev-Kante zeigt von der Implementierung auf `testkit`, nie umgekehrt):

| Suite | Pflichtaufrufer |
| --- | --- |
| `storage` | `store` (`LsmStorage`), `testkit` selbst |
| `vfs` | `store` (`RealFs`), `CrashVfs` |
| `graph` | `graph` (`CsrGraph`) |
| `vector`, `text` | nach dem Neuschnitt der synchronen Ports (`ports` Schritt 6) |
| `erasure_layer` | jede Löschschicht |

Die Storage-Suite bekommt Fälle für Snapshot-Lesen nach Überschreiben und Löschen, `multi_get_at` (Reihenfolge der Eingabe), `scan_prefix_at` und Rollback-Verweigerung. Jeder Fall hat eine Mutante (absichtlich falsche Attrappe), die ihn rot macht (R-12).

### 5.5 Crash-Matrix

```rust
pub struct CrashCase { pub id: &'static str, pub spec: &'static str, pub krate: &'static str, pub test: &'static str }
pub const MATRIX: &[CrashCase] = &[ /* eine Zeile je Punkt aus SPEC §10.3 */ ];
```

Meta-Test in `tests/arch`: Jede Zeile nennt eine existierende Testfunktion; Lücken stehen explizit mit `test = ""` in einer Liste, die nur sinken darf.

## 6. Datenformate und Persistenz

Keine eigenen Plattenformate. Golden-Fixtures liegen beim Crate, dessen Format sie prüfen (heute `store`), nicht hier.

## 7. Fehlerverhalten

| Fall | Verhalten |
| --- | --- |
| EIO/ENOSPC/EROFS | deterministisch je Pfadpräfix und Zähler |
| Absturz | alle weiteren Operationen `Interrupted`; Neustart nach `CrashPolicy` |
| nicht modellierte Fähigkeit | `CapabilityUnsupported`, nie stilles `Ok` |
| Suite schlägt fehl | typisiertes `ConformanceFailure`, Panik nur im Makro des Testläufers |

## 8. Invarianten und Garantiegrenzen

1. **I-TK-1** `testkit` und seine Features sind nicht im Release-Baum.
2. **I-TK-2** Jede Zeile der Crash-Matrix hat genau einen Test.
3. **I-TK-3** (neu) Attrappe und echter Store bestehen dieselbe Suite.
4. **I-TK-4** (neu) Gleicher Seed ⇒ gleiches Ergebnis; keine Wanduhr in Doubles (`bench_support` ist die begründete Ausnahme).

Garantiegrenze: `CrashVfs` belegt die Reihenfolge Schreiben → Sync → Wirkung nach POSIX-Modell, nicht das Verhalten von Controllern, CoW-Dateisystemen oder Windows.

## 9. Öffentliche API

Keine Stabilitätszusage. Wurzel-Reexporte für `InMemory*`, `ManualClock`, `CrashVfs`, `ReferenceModel`. Die Alias-Module `doubles`, `fault`, `model` entfallen (zweiter Pfad zu denselben Typen).

## 10. Umsetzungsschritte

### Vorrang: Rev. 14 (Produktspezifikation, 13.12.2026)

Diese Schritte gehen den übrigen Schritten in §10 vor (`D-168`, SPEC §11). Test zuerst. Status: alle offen.

- **Phase 4.** Canary- und Plattenscan-Helfer für G-DEL (WAL, Segmente, Quarantäne, Journal).
- **Phase 5.** Hilfen für `kill -9`-Tests (G-DUR).

| Nr. | Wurzel | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe |
| --- | --- | --- | --- | --- | --- |
| 1 | `RP-6` (1) | Storage-Suite um Snapshot-, `multi_get_at`- und Rollback-Fälle erweitern | Lauf gegen die heutige Attrappe ist rot (`TK-1`, `TK-2`) | Fälle + Mutanten | S |
| 2 | `RP-6` | `TK-1`…`TK-3`: Versionskette, ein Lock, ehrliches Rollback | Suite aus Schritt 1; paralleler Commit-Test (50 Läufe) | grün; betroffene Tests in `checkpoint` gelistet und mit Befund CK-1 begründet entfernt | M |
| 3 | `F1.3` | Suite `storage` und `vfs` gegen `LsmStorage` und `RealFs` aus `store/tests` | neuer Testaufruf | grün; Abweichungen sind Befunde, nicht Anpassungen der Suite | S |
| 4 | `V0` | `crash_matrix.rs` aus SPEC §10.3 + Meta-Test | Meta-Test rot ohne Tabelle | Matrix vollständig, Lückenliste sichtbar | M |
| 5 | `RP-6a` | Attrappen in `checkpoint`, `engine`, `graph` auf Attrappe + Wrapper umstellen (je Crate zwei Commits: beide Attrappen grün, dann alte löschen) | Gleichwertigkeitslauf | `MOCK_STORAGE_AUSNAHMEN` sinkt | M je Crate |
| 6 | – | `TK-5`: `fail_read` und Zähler in `CrashVfs`, `FaultVfs` löschen | die vier Nutzer gegen `CrashVfs` | `FaultVfs` weg, netto negativ | M |
| 7 | `RP-8` 8.7 | `bench_support` über `sys`; leeres Feature `testkit` und Alias-Module entfernen | `SYNC_AUSNAHMEN`-Rot-Probe | Eintrag weg | S |
| 8 | `RP-6b`, `RP-9` | `text`-Attrappen und Port-Neuschnitt nachziehen | Suiten der neuen Ports | grün | M |

Schritte 1–3 sind unabhängig vom übrigen Programm und sollten **vor** `P1` laufen: Jede Portierung der Engine-Tests auf eine falsche Attrappe wäre verlorene Arbeit.

## 11. Teststrategie

Selbsttests je Double, Mutanten je Suite, Loom (`loom_erasure`, CI), Differenztest Attrappe gegen echten Store mit zufälligen Operationsfolgen (Proptest) in `store/tests`.

## 12. Gates und Messungen

| Gate | Schwelle | Status |
| --- | --- | --- |
| Tests | grün | 113 + 1 ignoriert |
| Test-Features nicht im Release | 0 | CI |
| Attrappe besteht Storage-Suite inkl. Snapshot-Fälle | grün | Fälle fehlen |
| Echter Store besteht Storage-Suite | grün | läuft nicht |
| Crash-Matrix vollständig | 0 Lücken | existiert nicht |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| Ehrliche Attrappe macht bisher grüne Tests rot | sichtbare Mehrarbeit | gewollt; jeder rote Test wird als Befund bewertet, nie die Attrappe aufgeweicht |
| Echter Store verfehlt die Suite | Produktfehler gefunden | Befund im Fehlerinventar, Fix im Store |
| `FaultVfs`-Entfernung verliert eine Injektionsart | schwächere Tests | erst Gleichwertigkeit zeigen, dann löschen |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-store` | Crash-Matrix, Kanarien, Suiten `storage`/`vfs` gegen echte Implementierung (Schritt 3, 4) | `crates/contextra-store/PLAN.md` §14 |
| `contextra-ports` | Neuschnitt der Index-Traits und `StorageEngine` (Schritt 8) | `crates/contextra-ports/PLAN.md` §14 |
| `contextra-graph` | `CsrGraph` gegen `run_graph_index_suite`; `in_memory_graph` ohne Tx-Staging | `crates/contextra-graph/PLAN.md` §14 |
| `contextra-checkpoint` | eigene Attrappen entfallen; Tests auf ehrliches Rollback (Schritt 2, 5) | `crates/contextra-checkpoint/PLAN.md` §14 |
| `contextra-crypto` | `CrashVfs` für `keys.hdr` statt eigener `MemVfs` (Schritt 6) | `crates/contextra-crypto/PLAN.md` §14 |
| `contextra-sys` | `bench_support` auf `sys` (Schritt 7) | `crates/contextra-sys/PLAN.md` §14 |
| `contextra-text` | Attrappen erst nach Index-Umbau (Schritt 8) | `crates/contextra-text/PLAN.md` §14 |

`contextra-vector` nutzt `crash_vfs`, `ManualClock` und `reference_model` (Gegenstück in dessen PLAN; keine Änderung nötig).

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 11.12.2026 | `f8b5c2f` | Revision 2: Baseline gebaut; Befunde `TK-1`…`TK-7` (`TK-1`, `TK-2` per Probe); Reihenfolge auf „erst ehrliche Attrappe, dann Konformanz gegen Store“ umgestellt | D-145, D-127 |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-145 |
| 09.12.2026 | `plan/store-s1` | Gegenstück `store` Schritt 1 (`V0`): `T-13`/`T-SCAN-1` Rot-Tests und `MFW5`-Golden-Fixtures in `contextra-store` verankert | D-145, D-102 |
| 09.12.2026 | `plan/crypto-s6` | `CrashVfs`/`FaultVfs`: `write_atomic_private` leitet auf `write_atomic` (Rechte nicht simuliert) | D-123 |
| 10.12.2026 | `HEAD` | Gegenstück graph `G5`: Konformanzfall `source_scope` (Rot-Probe durch Mutante), `in_memory_graph` liest über `SourceScope` | D-150 |
| 10.12.2026 | `HEAD` | Gegenstück ports Schritt 2: `contract::{conformance, seal}` übernommen; `mint_witness_for_tests` prägt über `LayerScanner::scan` statt Port-Feature `testkit` und liefert `Result` | D-127 |
| 11.12.2026 | `19d03dde0` | Schritt 3 zur Hälfte: Module liegen in `contract/`; offen ist nur der Lauf von `conformance::run_*_suite` gegen die Store-Implementierung (braucht dev-Kante zu `contextra-store`, Lockfile beachten) | D-127 |
| 2026-12-13 | c66c4cdf1 | Abschnitt „Vorrang: Rev. 14“ in §10 ergänzt (`docs/PRODUKTSPEZIFIKATION.md`); nur Planänderung, kein Code. | `D-168` |
| 14.12.2026 | `61fef6414` | Partnerstand `sys` für Schritt 7: `write_all_durable`, `durable_flush_file` und `DurableFile` bleiben; `DurableFile` sperrt sich auch nach Schreibfehlern. Die Fehlerinjektion in `sys` ist `cfg(test)` und je Thread, also für `testkit` nicht nutzbar (dafür `FsOps`). | `sys` ES-10 |
