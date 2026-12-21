# D-209 — Lesepfad-Verträge, Sichtvollständigkeit und Prüfsummen-Entlastung (`Single-Truth-8R` & Fallback `Format 9S`)

**Status:** Angenommen 2026-12-18, Geltungsbereich aktualisiert 2026-12-21 (`D-211`) · **Code-Basis:** `HEAD 40ada825f` · **Präzisiert:** `D-207` §3.6.2 und §3.6.4 (geändert); `D-207` §3.2 und §3.7.2 (wiederhergestellt, nicht geändert); `D-208` (§2.1) · **SPEC:** §4 (`R-5`, `R-8`), §5.7, §5.9, §9.2 · **Gilt für:** **`Single-Truth-8R`** (`D-211`, Verträge `INV-VIEW-2`, `INV-DELETE-2`, nicht-blockierender `CommitSink`, `ProfileId`, `GROUP_WINDOW_US_MAX = 250`, `RELOCATE_DEAD_RATIO_BPS = 5_000`) sowie den bedingten Fallback **Format 9S** (inkl. Prüfsummen-Entlastung §4)

## Kontext

Die Prüfung des Entwurfs [`docs/Contextra-Store_Format_9S.md`](../Contextra-Store_Format_9S.md) gegen den Quelltext am `HEAD 40ada825f` hat die Ist-Befunde des Entwurfs weit überwiegend bestätigt (27 `StorageEngine`-Methoden, 95 Dateien / 45.939 Zeilen, `tenant_codec.rs` 880 Z., `txn/` 3.422 Z., `erasure/` 6.708 Z., 12 direkte Prod-Deps, `open_direct_readonly` in `contextra-sys/src/direct_io.rs:160` ohne jeden Prod-Aufrufer). Sie hat zugleich vier Lücken im **Vertrag** aufgedeckt, die vor Welle 1 zu schließen sind, weil sie die zentrale Leistungszusage des Entwurfs tragen.

1. **Der Lesepfad war unspezifiziert** (Rückfall hinter `D-207 §3.7.2` Z. 694, das die Zeigertabelle bereits in der Sicht führte)**.** `StoreView` trug nur `visible_seq` und `generations`, während §6.7 die *happens-before*-Beziehung ausdrücklich auf die Zeigertabelle stützte. Ein Typ `PointerTable` kam im gesamten Signatur-Listing nicht vor; für das mit 1.350 LoC größte Hot-Path-Modul `index.rs` fehlte ein Abschnitt. Damit war die Kernfrage offen, ob eine Publikation `O(n)` (Voll-Clone je Commit) oder `O(log n)` kostet — und ob Leser tatsächlich lock-frei sind.
2. **Zwei widersprüchliche Commit-Verträge** (Rückfall hinter `D-207 §3.2` Z. 387, das `CommitSink` bereits ticket-basiert definierte)**.** `Store::commit` war nicht-blockierend, `CommitSink::commit_opaque` blockierend bis Dauerhaftigkeit — bei identischer Maschine. Ring-3-Indizes (`contextra-text`, `-vector`) hätten auf dem `ComputePool` auf `fdatasync` gewartet.
3. **Ein Krypto-Widerspruch im Löschlauf.** §6.10 Schritt 3 verlangte, unbetroffene Chiffrate „schlüssellos" umzulagern und dabei `M_rec` am Zielort zu aktualisieren — `M_rec` ist aber mit dem Store-DEK geschlüsselt.
4. **Der Ein-Schreiber-Thread war die unbemerkte Durchsatzdecke.** `X` (XXH3-64) und `K` (BLAKE3-128) liefen beide über sämtliche Nutzbytes auf `ctx-commit`, weil beide Seeds den endgültigen Offset banden.

## Festlegung

### 1. `INV-VIEW-2` — Sichtvollständigkeit und Sichtkosten

Jede Information, die `Snapshot::get`, `Snapshot::cursor` oder `Snapshot::log_scan` braucht, liegt vollständig im publizierten `Arc<StoreView>`. `StoreView` trägt daher `pointer_table`, `key_runs` und `segments`. Die Zeigertabelle ist **strukturteilend** (kopierpfad-B-Baum, `PT_FANOUT = 32`, `PointerEntry` 48 B): Eine Publikation kostet `O(k · log32 n)` kopierte Knoten, nie `O(n)`. Beides zusammen ist die Bedingung dafür, dass der lock-freie Lesepfad nicht mit linearer Commit-Latenz erkauft wird.

Einzige Ausnahme ist das Löschgate: Es wird **je Zugriff live** über `StoreInner::read_gate` geprüft (eine `Relaxed`-Atomic-Last im Schnellpfad, Port `ReadGate` liegt bereits in `contextra-ports/src/gate.rs:66`), damit `erase` auch für bereits laufende Snapshots sofort wirkt (`INV-DELETE-2`). Ein in die unveränderliche Sicht eingefrorenes Gate würde bis zu `SNAPSHOT_LEASE_SECS = 30` gelöschte Daten weiter ausliefern. `StoreView::gate_epoch` ist ausschließlich Cache-Hinweis.

Gates (Welle 1): `pt_commit_is_logarithmic`, `pt_reader_sees_no_torn_view` (Loom, 1 Schreiber + 2 Leser), `pt_resident_bytes_matches_ledger`.

### 2. Einheitlicher Commit-Vertrag (stellt `D-207 §3.2` wieder her)

Pflichtmethode ist `CommitSink::submit_opaque(&self, lane, ops) -> Result<Box<dyn CommitHandle>>` und damit **nicht-blockierend**, semantisch identisch zu `Store::commit`. `CommitHandle` ist die Ring-0-Projektion von `CommitTicket` (`wait`, `wait_timeout`, `poll_seq`). `commit_opaque_blocking` bleibt als Standard-Implementierung erhalten, ist aber auf Verwaltungs- und CLI-Pfade beschränkt; ein `tests/arch`-Gate verbietet Aufrufe aus Ring 3 (`INV-ASYNC-1`).

### 3. Löschlauf: „ohne Subjekt-DEK", nicht „schlüssellos"

Die FADE-Umlagerung entschlüsselt nie und braucht keinen Subjekt-Schlüssel, benötigt aber den **Store-DEK**, weil `M_rec` die Zieladresse bindet. Daraus folgt eine Reihenfolge-Pflicht: Umlagerung läuft vor einer Store-DEK-Rotation oder nach erneutem Entsperren; ohne verfügbaren Store-DEK bricht der Lauf fail-closed mit `InvalidKey` ab und setzt beim nächsten Öffnen idempotent fort.

### 4. Prüfsummen-Entlastung des Commit-Threads

- **`X`-Seed adressunabhängig** (`store_id` statt `‖ off`): Der Aufrufer-Thread berechnet `X` beim Kodieren vorab, die FADE-Umlagerung überträgt `X` unverändert. Abweichung von `D-207 §3.6.4`.
- **`K` über `frame[0..64] ‖ X_1 ‖ … ‖ X_r`** statt über `frame[0..64+n]`: Aufwand je Frame sinkt von `O(n)` auf `O(64 + 8·r)`. Abweichung von `D-207 §3.6.2`.

Zusammen rechnet `ctx-commit` damit **keinen Durchlauf mehr über die Nutzbytes**. Der Schutz gegen Fehladressierung innerhalb eines Segments bleibt über `K` (bindet `off`) und `M_rec`; den Rumpfschutz leisten bei `cipher_id = 1` das AEAD-Tag samt `CMT-4`, bei `cipher_id = 0` wie bisher allein `X` als Korruptionsschutz (unverschlüsselte Stores haben definitionsgemäß keinen Manipulationsschutz im Datenpfad; Fremddateien fängt der Segmentkopf-Hash `H` über `store_id`).

Beide Änderungen sind **nicht** formatadditiv: Sie ändern die Prüfsummen-Herleitung bei identischem Feld-Layout. `D-207 §3.6.2`/`§3.6.4` sind vor Welle 0 nachzuziehen, damit Golden-Fixtures nicht gegen die alte Herleitung erzeugt werden; der Negativ-Fixture-Satz erhält je einen Fall „alter Seed" und „alte Kette" mit erwartetem `ChecksumMismatch`.

### 5. `profile_id` nie über `as u32`

`store.sb` Offset 12 wird ausschließlich über `ProfileId` (`From<DeploymentProfile>` / `TryFrom<u32>`) geschrieben und gelesen. Grund: `DeploymentProfile` hat heute die Reihenfolge `Standard, Edge, Regulated` mit `Standard` als `#[default]` (`contextra-types/src/profile.rs:5-13`); das Einfügen von `Micro` verschiebt jede implizite Diskriminante. Golden-Test `sb_profile_id_roundtrip`.

### 6. Messvorbedingungen vor Welle 1

`B-548` (`wal_bench`-Defekt), `EXP-2` und `EXP-3` müssen vorliegen. Solange `B-548` offen ist, ist die Lücke „7,34 ms `wal_bench` vs. 2,34 ms `engine_end_to_end`" (`P03`) kein belegter Tokio-Hop, sondern ein offener Messwiderspruch; der Latenzgewinn des dedizierten `ctx-commit`-Threads bleibt bis dahin unquantifiziert. Verfehlt `EXP-2` das Ziel auch mit dem Format-9S-Schreibpfad, liefert `P03` kein Neubau-Argument.

### 7. Anker-Regel

Zeilenangaben in Entscheidungen, Entwürfen und Backlog gelten als „Stand des genannten Commits". Verbindlich ist das benannte Symbol, nicht die Zahl. Die Anker des Entwurfs wurden auf `40ada825f` nachgezogen; dabei erwies sich eine Zuordnung als falsch (der Verlust des Fehlerkontexts über `ErasureError::Io(e.to_string())` liegt in `erasure/pending.rs:57-169`, nicht in `purge_lsm.rs`).

### 8. Aufgelöste Widersprüche im Gesamtkontext

Die Durchsicht aller normativen Dateien hat vier Widersprüche gefunden, die hier abschließend entschieden sind. Sie galten quer über SPEC, `D-207` und den Entwurf und hätten folgende Agenten in entgegengesetzte Richtungen geschickt.

| Thema | Vorher | Entscheidung | Grund |
| --- | --- | --- | --- |
| **Group-Commit-Fenster** | `GROUP_WINDOW_MS = 500` (`SPEC` §10) vs. `GROUP_WINDOW_US_MAX = 250` (Entwurf) — Faktor 2000 | **250 µs**, Einheit Mikrosekunden; Solo-Schreiber `0 µs`, Sammeln erst ab `≥ 2` Schreibern | 500 ms ist mit dem Latenzziel „Einzel-Commit `≤ 1,2×` Roh-`fdatasync`" (gemessen 2,21 ms) unvereinbar; das Fenster wäre das 200-fache des Syncs |
| **Umlagerungsschwelle** | `RELOCATE_DEAD_RATIO: f64 = 0.5` (`SPEC` §10) vs. `RELOCATE_DEAD_RATIO_BPS: u16 = 5_000` (Entwurf) | **Ganzzahlige Basispunkte** (`5_000` = 50,00 %) | Die Schwelle ist Entscheidungslogik; `f64` dort verletzt die Zusage bitgleicher Ergebnisse (`D-185`, `R-8`) |
| **Dateinamen der Segmente** | `log-<id>.cseg` + `idx-<id>.cseg` (`D-207` §3.6, `SPEC` §5.3) vs. einheitliches `seg-<id>.cseg` (Entwurf) | **Zwei Präfixe wie in `D-207`**; der Entwurf ist angeglichen | Nur getrennte Präfixe trennen beim Öffnen Wahrheit von ableitbarem Cache über ein Verzeichnis-Listing, **ohne jede Datei zu öffnen** — Voraussetzung für Clean-Open `≤ 15 ms`. Die Vereinheitlichung im Entwurf war unbegründet. `kind` im Kopf bleibt die verbindliche Prüfung (fail-closed bei Widerspruch) |
| **Umlagerung und `X`** | `SPEC` §5.6: „Kopf am Zielort mit neuem `X` und `M_rec` gesichert" | **`X` bleibt unverändert**, nur `M_rec` wird neu gerechnet | Folgt zwingend aus dem adressunabhängigen Seed (Abschnitt 4); andernfalls wäre die Entlastung wirkungslos |

Die kanonische Fassung aller vier Verträge steht in `SPEC` §5.9 und ist die Stelle, auf die Backlogs verweisen.

## Abnahme

- `cargo test -p contextra-store --locked` grün mit den drei `pt_*`-Gates und `sb_profile_id_roundtrip` (sobald Welle 1 läuft).
- `tests/arch` lehnt `commit_opaque_blocking` aus Ring 3 ab (`R-12`: Gate einmal absichtlich rot).
- `CountingAlloc`: 0 Allocs im Punktlesepfad bei Cache-Treffer, ≤ 6 Allocs je Commit (`EXP-2`).
- `D-207 §3.6.2`/`§3.6.4` tragen die beiden Abweichungen aus Abschnitt 4 (Widerspruchsprotokoll Nr. 6 und 7 des Entwurfs), bevor Golden-Fixtures erzeugt werden.

## Offen / ungeprüft

`PT_FANOUT = 32`, `PointerEntry = 48 B` und die Flush-Schwellen `ProfileLimits::pointer_table_bytes` sind gerechnet (~56 B je Schlüssel netto, ≈ 7,3 MiB bei 100k, ≈ 73 MiB bei 1 Mio. inkl. ~30 % Knoten-Overhead), nicht gemessen — `M3` entscheidet sie und zugleich, ob `KeyRunSet::lookup` ohne Bloom-Filter die bis zu 10 Blöcke Sondierungskosten trägt (`D-207` E5). Ebenso ungemessen ist die Wirkung der Prüfsummen-Entlastung; `EXP-2` führt den Prüfsummen-Anteil an der Commit-Latenz als eigene Messgröße.
