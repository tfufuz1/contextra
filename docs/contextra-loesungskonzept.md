# Contextra – Lösungskonzept zu Schwachstellen- und Fehlerinventar

**Rolle:** Principal Rust Engineer (Durability, Concurrency, RAG-Speicherkern)
**Basis:** Klon `c1bde28` („Shell-Commit“), Toolchain 1.89.0, Rangfolge nach `docs/SPEC.md` §2 (SPEC > ENTSCHEIDUNGEN > `capabilities.toml` > Code > Crate-Doku > README).
**Methode:** Statische Lektüre von SPEC §6.9, D-56, D-66…D-78, TASKS Phase V und der betroffenen Quelldateien. **Es wurde nichts kompiliert und kein Test ausgeführt.** Alle Codeskizzen sind Entwürfe, keine geprüften Patches. Quellenangaben `Datei:Zeile` stammen aus meiner Lektüre. Angaben „laut Inventar“ habe ich nicht neu gelesen.

---

## 1. Kernaussage

Die 60+ Befunde der beiden Inventare haben **vier Wurzelursachen**. Wer die Wurzeln sauber löst, erledigt den Großteil der Einzelbefunde mit.

| Wurzel | Kern | Befunde (Auswahl) | Lösung |
| --- | --- | --- | --- |
| **W1** Zwei Uhren, Saga statt Commit | Engine-`TxId` und Store-Sequenz sind verschiedene Zeitbasen. Ein Insert besteht aus 4–5 durablen Commits mit löschender Kompensation | SV-01…03, D1–D4, E1–E5 | Phase V (`V1`–`V3`), bereits in D-66…D-68 entschieden |
| **W2** WAL-Recovery ohne Klassifikation | „Torn Tail“ und „Bitrot im quittierten letzten Frame“ sind nicht unterscheidbar, Replay lädt die ganze Datei, Zustand liegt verstreut außerhalb des Flushers | A1–A6, A9, A10, BX-03, C2 | Neues Batch-Frame-Format mit Recovery-Klassifikation und Einzelschreiber-Aktor (Abschnitt 4.2) |
| **W3** Fremdcode im Commit-Pfad, nicht abbruchsicher | Observer laufen synchron im Commit, Caller-Abbruch nach dem fsync kann Anwendung und Publikation verlieren | B1–B5, A9 | Pipeline mit Applier-Task, Observer entfällt zugunsten eines Commit-Feeds (4.1, 4.4) |
| **W4** Verifikation trägt nicht | E2E strukturell rot, Panic-Scanner mit Blindfleck, Loom/Miri/Fuzz seit 02.12. nie gelaufen, Harness stirbt still | F1–F10, BX-01, 02, 09, 14, 15, 19, 21 | Compilergenaue Lint-Gates, gestufte Deep-Gates, Harness-Härtung (4.6) |

**Zentrale Empfehlung:** Keine Flickpatches an Saga, `seq_log`, `load_index`, Intent-Recovery oder Observer. Diese Module sind in SPEC §6.9 („Rückbau am HEAD“) zum Löschen vorgesehen. Patches wären Wegwerfarbeit und können neue Zwischenzustände erzeugen. Dazu kommt ein Argument zur Dringlichkeit: Laut `TASKS.md` §0 ist das Produkt am Stand `b739c6ab0` **nicht benutzbar** (MCP-Server beendet sich mit Exit 1). Es gibt also keine Produktivdaten, die ein Zwischenfix schützen müsste. Eine Ausnahme sind die **Rot-Tests in `V0`**, die jede Hypothese vorab beweisen oder widerlegen.

---

## 2. Prüfbasis und Abweichungen

### 2.1 Am HEAD `c1bde28` selbst gelesen und bestätigt

| Inventar-ID | Befund am Code |
| --- | --- |
| A1 | `wal/v4.rs`, Funktion `scan`: Ungültiger Frame ohne gültigen Nachfolger → `tracing::warn!("WAL torn tail")` und `Ok(())`. Keine Unterscheidung zwischen Teilschreibung und Bitrot |
| A2/A3 | `has_later_frame` prüft „gültiger Frame mit Sequenz > `last_seq`“, nicht „lückenlos anschließend“ (D-56). Byte-Scan ab jedem Offset |
| A4 | `wal/io.rs:67–80`: V4 liest die gesamte Datei in einen `Vec` |
| A9 | `wal/flusher.rs`: 10× `let _ = ack.send(..)` (Zeilen 410, 421, 584, 614, 632, 646, 728, 801, 940, 963) |
| B1 | `Cargo.toml:155–173`: `release` mit `panic = "unwind"`, `release-dist` und `release-abort` mit `panic = "abort"`. `observer.rs:146` nutzt `catch_unwind` |
| B2 | `observer.rs:17` (1 ms), `:400` (`entries.to_vec()` je Observer), `:426` (`recv_timeout` im Commit-Pfad) |
| B3 | `observer.rs:227–236`: `AsyncObserverAdapter` ignoriert `try_send`-Fehler und sendet **leere** Batches |
| B4 | `observer.rs:160`: `.ok()` auf Thread-Spawn, `_thread_handle` wird nie gejoint |
| E1/E5 | `db_transaction_commit.rs`: `if let Ok(..)` und `let _ =` beim Stage-1-Marker, Ersatzmarker `b"{}"`, bei fehlendem Committed-Marker nur `tracing::error!` und danach `Ok(())` |
| E6 | `CommitIntent::Pending` trägt `doc_ids`, `has_text`, `has_graph`, `stages_completed`, **kein Collection-Feld**. `lifecycle.rs` ordnet `__tx_intent:` pauschal „default“ zu |
| E7 | `lifecycle.rs:217–229`: hartes 30-s-Timeout |
| D2/D4 | `u64::MAX` als Lesesequenz in `crud/{insert,update,delete,links}.rs`, `relate.rs:38`; `TxId::new(u64::MAX)` in `builder_exec.rs:177`, `export.rs:151` |
| D5 | `seq_log.rs`: `rfind` je Insert, linearer `is_visible`; `vector_index_impl.rs:~346`: Log-Klon je Suche; `compact_seq_log` hat nur Test-Aufrufer |
| D6/SV-04 | `collection/mod.rs:579–609`: `Err(_) => continue` bei JSON-Fehler, `DocId::from_key(..)?` bricht dagegen den Open ab, Index-Insert-Fehler nur `warn` |
| C1 (teilweise) | `memtable.rs:218`: `next_batch` ist durch `batch_size` begrenzt. **Offen bleibt `collect_sorted` (`:516`)**: unbegrenzt unter allen 16 Shard-Guards |

### 2.2 Abweichungen zu den Inventaren

1. **U-02 (SSI-Register) sieht behoben aus.** In `mvcc/src/ssi.rs` gibt es keinen `#[ignore]` mehr, `coarsen_to_before` ist verdrahtet (`ssi.rs:523`, `committed.rs:247`), D-78 beschreibt genau das. Ob der Test grün läuft, habe ich nicht geprüft. Das Fehlerinventar v2 stuft U-02 noch als P0 ein. Hier ist ein Lauf von `m7_full_register_does_not_reject_disjoint_transactions` nötig, bevor der Befund geschlossen wird.
2. **Die Typen `CommitSeq`, `QueryScope`, `ChunkSlot` existieren nicht.** `rg` findet keine Definition. Alle `V*`-Pakete sind offen.
3. **Die Commit-Hashes beider Inventare (`2ac8f50`, `c385a95`) stimmen nicht mit `c1bde28` überein.** Alle sind Squash-Commits. Befunde mit Zeilenbezug sind deshalb nur durch Neulesen belastbar.
4. **Normkonflikt MFW4:** SPEC §6.3 sagt „`MFW4` ist am HEAD nicht implementiert“. `wal/encode.rs:78` definiert `WAL_V4_HEADER = b"MFW4"`, `wal/v4.rs` implementiert die CRC-Frames pro Operation, D-31 führt das als ✔ Code. Gleichzeitig soll `MFW4` laut SPEC §6.3 und D-67 der **Batch-Frame** werden. Derselbe Name würde zwei inkompatible Formate bezeichnen (Entscheidungsbedarf E-2).
5. **`TASKS.md` §0 nennt HEAD `b739c6ab0`**, der Klon steht auf `c1bde28`. Der Ist-Stand-Block ist veraltet.
6. **Observer: kein Produktionsnutzer.** `register_observer` wird außerhalb des Store-Crates nirgends aufgerufen, nur in Tests. B1–B4 sind latente API-Vertragsfehler, keine aktiven Produktionsfehler. Das erlaubt die radikale Lösung in 4.4.

---

## 3. Leitprinzipien der Lösungen

1. **Ein Commit ist atomar, weil er ein Frame ist.** Atomarität entsteht nicht durch Kompensation, sondern durch einen einzigen, durablen, prüfsummengesicherten Frame (D-67).
2. **Durable heißt sichtbar nach Replay.** Nach dem fsync ist alles Weitere deterministisch aus dem Frame wiederholbar. Ein fachlicher Fehlerpfad nach dem Append existiert nicht.
3. **Wer die Datei besitzt, besitzt den Zustand.** Sequenz, Kette und Truncate-Zustand leben im WAL-Aktor, nicht in Mutexen und Atomics außerhalb.
4. **Typen statt Disziplin.** `CommitSeq` hat keine Umwandlung aus `TxId` oder `u64`. Eine Lese-API ohne `Snapshot` ist nicht schreibbar. Damit wird „kein `u64::MAX` im Query-Pfad“ vom Arch-Gate zum Compilerfehler.
5. **Nie still.** Jeder Verlust-, Quarantäne- oder Überspringfall erzeugt einen typisierten Fehler oder einen Report mit Zähler (SPEC §6.9 „Start“, T-14).
6. **Abbruchsicherheit.** Kein Zustandsübergang hängt davon ab, dass eine Aufrufer-Future bis zum Ende gepollt wird.

---

## 4. Lösungen je Bereich

### 4.1 Commit-Pipeline: `CommitSeq`, Batch-Frame, Applier (W1, W3)

**Löst:** SV-01, SV-02, SV-03, D1–D4, E1–E5, A9, A10, Teile von B2, BX-03.
**Norm:** SPEC §6.9, D-66, D-67, D-68. **Pakete:** `V1`, `V2`, `V3`.

#### Typen (Paket V1)

```rust
// contextra-types — Entwurf
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct CommitSeq(u64);

impl CommitSeq {
    pub const ZERO: Self = Self(0);
    pub const fn get(self) -> u64 { self.0 }
    pub fn checked_next(self) -> Option<Self> { self.0.checked_add(1).map(Self) }
    /// Nur WAL-Decoder und Manifest-Leser. Kein `From<u64>`, kein `From<TxId>`.
    pub const fn from_wire(v: u64) -> Self { Self(v) }
}

/// Einziger Eingang für Lesezugriffe. Hält den Pin bis zum Drop.
pub struct Snapshot { seq: CommitSeq, _pin: PinGuard }
impl Snapshot { pub fn seq(&self) -> CommitSeq { self.seq } }
```

Alle `get_at_*`, `scan_*`, `search_*` nehmen `&Snapshot` bzw. `&QueryScope` (D-71). Damit verschwinden D2, D3 und D4 **per Konstruktion**: `get_at_seq_tracked(tx, key, u64::MAX)` lässt sich nicht mehr schreiben. Ein fehlender Kontext (D4, Export und Query-Builder) ist ein Typfehler statt „latest“.

**Pin ohne Race (D2: Laden von `current_seq` und Registrierung sind nicht atomar):** Register-then-validate.

```rust
pub fn pin(&self) -> Snapshot {
    loop {
        let s = self.visible.load(Ordering::Acquire);
        let guard = self.pins.register(s);                 // SeqCst
        if self.gc_horizon.load(Ordering::SeqCst) <= s {   // Horizont überholt s nicht
            return Snapshot { seq: CommitSeq::from_wire(s), _pin: guard };
        }
        drop(guard);                                       // Horizont war schon weiter: neu laden
    }
}
```

GC berechnet den Horizont als `min(visible, min(pins))` und speichert ihn **vor** dem Löschen. Dieses Protokoll braucht ein **Loom-Modell** (siehe 4.6, Modell L1). Ohne Modell ist die Korrektheit nur behauptet.

Ein Snapshot je Transaktion löst D3: Alle Scans einer Tx nutzen denselben `Snapshot`.

#### Batch-Frame (Paket V3, Format siehe 4.2)

Ein Commit = ein Frame = ein fsync. Ops: `PutRecord`, `PutVector`, `Retire`, `PutManifest`, `KvPut`, `KvDelete` (SPEC §6.3). **Die `CommitSeq` wird im WAL-Aktor vergeben**, gapless, im Moment der Aufnahme in den Batch. Nicht mehr „je Operation“ im Aufrufer (`write.rs` `single_commit_path` nutzt heute `storage.next_seq_no` als Cursor und `assign_commit_sequences`).

#### Pipeline mit Applier (löst A9 und die Abbruchsicherheit)

Das Problem: Der Aufrufer schickt `Append`, der Flusher quittiert nach dem fsync über `oneshot`. Ist die Aufrufer-Future in der Zwischenzeit abgebrochen, schlägt `ack.send` fehl. Der Commit ist **durabel, aber nie angewendet und publiziert**. Der Aufrufer erfährt nichts, und es gibt keinen Zähler.

**Lösung:** Die Übergabe „durabel → Applier“ geschieht **im Leader**, nicht im Aufrufer.

```rust
// Leader, nach erfolgreichem fsync, in Sequenzreihenfolge — Entwurf
for d in durable_batches {                       // Arc<DurableBatch { seq, ops }>
    applier_tx.send(d).await.map_err(|_| poison(Cause::ApplierGone))?;  // beschränkter Kanal = Backpressure (D-55)
}

// Applier: genau ein Task, rein synchron anwenden
while let Some(d) = rx.recv().await {
    if let Err(e) = views.apply(&d) { poison(Cause::ApplyFailed(e)); break; }  // darf nicht passieren (SPEC: ohne fachlichen Fehlerpfad)
    visible.store(d.seq.get(), Ordering::Release);
    published.send_replace(d.seq);               // tokio::sync::watch
}

// Aufrufer: abbruchsicher, weil nur gewartet wird
let seq = wal.append(frame).await?;              // Ack nach fsync
let mut rx = published.subscribe();
rx.wait_for(|v| *v >= seq).await.map_err(|_| Error::Closed)?;
Ok(seq)
```

Folgen:
- Wird die Aufrufer-Future abgebrochen, laufen Anwendung und Publikation trotzdem. `ack.send`-Fehler sind harmlos und werden gezählt (`wal_ack_receiver_dropped_total`).
- Publikation geschieht strikt in `CommitSeq`-Reihenfolge, `visible_seq` hat nie Lücken. Das ist die Voraussetzung für T-1 (Snapshot-Treue).
- Scheitert `apply` (z. B. Speicher), wird der Store **vergiftet** (kein Weiterpublizieren, typisierter Fehler an alle Wartenden). Beim nächsten Start repariert das Replay. Nie „kompensieren durch Löschen“.

**Verworfene Alternativen**

| Alternative | Warum verworfen |
| --- | --- |
| Saga reparieren (Marker-Fehler an Aufrufer, Kompensation auf Vorzustand, Tenant aus Kontext) | Der Aufrufer erhielte `Err` für einen durablen Commit, ein Retry erzeugt Duplikate. Mehr fsyncs bleiben. Widerspricht D-67 |
| Zwei-Phasen-Commit zwischen LSM und Indizes | Zusätzliche fsyncs, Recovery-Zustände multiplizieren sich. Indizes sind abgeleitete Sichten und brauchen kein eigenes Commit |
| Globaler `RwLock` für Snapshot-Disziplin | Leser blockieren Schreiber. Das Pin-Register ist lock-frei auf dem Lesepfad |

#### Folgen für die Einzelbefunde

| ID | Wie es verschwindet |
| --- | --- |
| E1, E2 | Es gibt keine Stage-Commits und keine Kompensation. Update-Fehler vor dem Append lässt den alten Zustand in **allen** Signalen (T-7a) |
| E3 | Der Mandant steckt typisiert im Schlüssel der Op, keine Konstante `1` |
| E4 | `CompensateGraphAction` entfällt mit allen `Compensate*Action` |
| E5 | Intent-Marker entfallen. `b"{}"` existiert nicht mehr |
| D1 | Eine Uhr. Der Vektor-Index stempelt `ins_seq` aus der Sichtbarkeitstabelle (4.3) |
| A10 | Siehe 4.2: gapless-Invariante entscheidet das Testorakel |

#### Migration (Regel 3) — ein Punkt, den die Norm offen lässt

SPEC §6.9 sagt: „Intent-Keys werden gelöscht“. **Pending-Intents sind aber halbfertige Commits.** Blindes Löschen hinterlässt Waisen (Daten ohne Index, Index ohne Daten). Und die Recovery kann Intents nicht der richtigen Collection zuordnen (E6: kein Collection-Feld). Vorschlag:

1. Altbestand wird **nicht automatisch beim Open** migriert. `open` liefert den typisierten Fehler `NeedsMigration { from }`. Das umgeht auch das 30-s-Timeout (E7).
2. `contextra migrate` legt zuerst einen Checkpoint an (Rückweg), streamt `__tx_intent:*` (nie als `Vec`), löst `Pending`-Intents einmalig mit der **alten** Logik auf (Roll-forward, wenn `stages_completed ≥ 1`, sonst Rollback), löscht danach Intent-Keys in Batches von ≤ 4 096 und überführt Dokumente in Slots und `r:{slot}`.
3. Fixture alt→neu und Crash-Test zwischen jedem Schritt (Regel 3, 4).

---

### 4.2 WAL und Recovery (W2)

**Löst:** A1–A6, A9, A10, BX-03, C2 (Konsistenzanteil), SV-07.
**Norm:** SPEC §6.3, D-56, D-09, Regel 3 und 4. **Paket:** `V3` (Format) bzw. `F1.4`.

Weil `V3` ohnehin ein **neues** Frame-Format baut, gehören die Recovery-Eigenschaften **jetzt** ins Format. Zwei Formatwechsel hintereinander (erst CRC-Variante, dann Batch-Frame) wären zwei Migrationen nach Regel 3.

#### Frame-Layout (Entwurf, Name siehe E-2)

```
Datei:  "MFW5" | ver:u8 | flags:u8 | rsv:u16 | first_seq:u64le | hdr_crc:u32le
Frame:  sync:u32le  = 0xC7F5_A5C7        // Resync-Marke
        len:u32le                        // Bytes von commit_seq bis Ende ops
        crc:u32le                        // CRC-32 IEEE (D-09) über commit_seq..ops
        commit_seq:u64le
        op_count:u32le
        ops[..]
        end:u32le   = !len               // Trailer
```

- **`sync`:** Der Byte-Scan nach dem ersten Fehler (A3) wird zum `memchr` über 4 feste Bytes. CRC läuft nur an Treffern. Die Worst-Case-Kosten bei präparierten Dateien sinken deutlich.
- **`end` / `first_seq`:** Ein Frame, der über EOF hinausreicht oder dessen Rest aus Nullen besteht, ist **sicher eine Teilschreibung**. Ein unquittierter Commit darf entfallen.
- **CRC-32 bleibt** (D-09). Ein stärkerer Schutz bräuchte ein Erratum. Gegen absichtliche Manipulation schützt es ohnehin nicht (bekannte, in `v4.rs` dokumentierte Grenze).

#### Klassifikation statt „torn tail“ (löst A1, A2, A3)

```rust
pub enum Tail {
    Clean,
    /// Frame reicht über EOF oder Rest ist Null. Nie quittierbar → still kürzen, Zähler.
    Torn      { at: u64 },
    /// Frame vollständig lang, aber CRC/Struktur falsch, nichts Gültiges dahinter.
    /// Ein quittierter Commit ist NICHT ausschließbar.
    Ambiguous { at: u64, len: u64, expect: CommitSeq },
    /// Gültiger, lückenlos anschließender Folgeframe: Korruption (D-56), fail-stop.
    Corrupt   { at: u64, next_valid: CommitSeq },
}

pub enum AmbiguousTail { Quarantine /* Default Embedded */, FailStop /* strict */ }
```

Warum diese Teilung: Eine Teilschreibung kann nur einen Frame treffen, dessen fsync noch nicht zurückkam. Er wurde also nie quittiert. Bitrot kann dagegen einen quittierten Frame treffen. Ob ein vollständig langer, CRC-defekter Schlussframe quittiert war, lässt sich aus der Datei **allein nicht entscheiden**. Das ist eine echte Grenze, kein Implementierungsmangel. Daher:

- `Torn` → still kürzen, `wal_torn_tail_total += 1` (Info).
- `Ambiguous` → **nie still**. Der abgeschnittene Bereich wird in `wal.quarantine/<segment>-<offset>.bin` gesichert, `OpenReport.tail_loss = Some { seq_hint, bytes }` wird gesetzt, Zähler und Event erscheinen. Im Modus `strict_tail` bricht der Open mit `WalTailAmbiguous` ab, Reparatur nur explizit (`contextra wal repair --accept-tail-loss`).
- `Corrupt` → fail-stop `WalCorruption { segment, offset }` (D-56). Es wird **nie über eine Lücke hinweg gesalvaged** (siehe unten).

**Warum `Quarantine` als Default (Vorschlag, Entscheidungsbedarf E-1):** Contextra ist eine eingebettete Anwendung mit GUI. Ein fail-stop beim Start für eine Nicht-Experten-Person ist teuer, und der Verlust ist mit Report und gesichertem Rohbereich **sichtbar und wiederherstellbar**. Der Verlust ist nicht mehr still, was der eigentliche Kern von A1 ist. `strict_tail` bleibt für Betrieb mit Verfügbarkeitsredundanz.

**Optional (nicht empfohlen als Default):** Eine Datei `wal.tip` mit der zuletzt quittierten Sequenz, im Intervall und beim Close geschrieben, **ohne** zusätzlichen fsync im Hot Path. Endet das Replay unter `tip.seq`, ist ein Verlust quittierter Daten *bewiesen* und der Open bricht hart ab. Das verkleinert das Mehrdeutigkeitsfenster auf das Intervall, beseitigt es aber nicht. Der Preis ist ein zweiter Dateizustand.

#### Gapless-Invariante (löst A2 und A10)

**Invariante I-WAL-1:** Die `commit_seq` aufeinanderfolgender Frames sind strikt `+1`. Der WAL-Aktor vergibt die Sequenz erst bei Aufnahme in den Batch. Scheitert ein Append:
- fsync- oder Schreibfehler → Handle vergiftet (so bereits implementiert, `flusher.rs:41–82` laut Inventar). Eine Sequenz wird nie wiederverwendet, der Store braucht Neustart und Replay.
- Rollback per Truncate → der Zähler wird **im selben Aktor-Befehl** zurückgesetzt.

Damit ist „lückenlos anschließend“ aus D-56 eindeutig prüfbar: Folgt nach einem defekten Frame ein gültiger mit `commit_seq == erwartet + 1`, ist es Korruption.

**A10:** `test_flusher_rollback_after_partial_append_failure` erwartet die Sequenzen 1 und 3. Unter I-WAL-1 ist das falsch. Das Replay hat recht („Sequence gap detected“), das Testorakel wird auf 1, 2 korrigiert. Das ist eine Normentscheidung, E-3.

#### Einzelschreiber-Aktor (löst BX-03, A9, C2-Konsistenz)

Heute liegt Zustand **außerhalb** des Flusher-Aktors: `last_hmac` (Mutex), `next_wal_seq` (Atomic), `truncate_epoch`, `truncate_lock` (`hmac.rs:146`, `io.rs:639,717`). Die Folge ist die Epochen-Prüfung in `enqueue_append_batch_inner`: Ein `prepare_batch` vor einem Truncate und ein `append_batch` danach scheitern mit „WAL was truncated after prepare_batch“. Das ist eine Race-Klasse, die man mit Epochen nur verwaltet, nicht beseitigt. Zusätzlich speichert `append_batch` `next_wal_seq` per `store` nach dem Ack, und bei nebenläufigen Batches kann ein später eintreffendes Ack mit kleinerem Wert überschreiben (nicht monoton, **Hypothese, ungeprüft**).

**Lösung:** `Append`, `Truncate`, `Rotate` und `Seal` sind Befehle **desselben** Aktors, der Sequenz, Offset und Ketten- bzw. Frame-Zustand allein besitzt. `truncate_lock`, `truncate_epoch`, `TruncateGuard` und `prepare_batch` als eigener Schritt entfallen. Es gibt keine Reihenfolge mehr, die ein Aufrufer verletzen kann.

> **BX-03 ist eine Hypothese.** Ich habe die Ursache des Timeouts in `proof_concurrent_flush_and_truncate_no_panic` nicht reproduziert. Die oben beschriebene Race-Klasse ist ein plausibler Kandidat, kein Beweis. Vor der Umstellung muss ein deterministischer Reproduktionstest (Modell des Aktors mit Loom oder als Zustandsautomat mit Proptest über `FaultVfs`) zeigen, *welcher* Wartepfad hängt. Das Ergebnis gehört in `KNOWLEDGE.md`.

#### Streaming-Replay (löst A4, A3)

```rust
// Speicher O(MAX_WAL_ENTRY_SIZE + Puffer), unabhängig von der Segmentgröße
pub async fn replay<R: AsyncRead + AsyncSeek + Unpin>(
    r: R, from: SegmentOffset, sink: &mut impl FnMut(Frame) -> ControlFlow<()>,
) -> Result<Tail>
```

- Frame für Frame lesen, mit 1-MiB-Puffer.
- Erst nach dem ersten ungültigen Frame wird der Rest in überlappenden Fenstern (Überlappung `MAX_WAL_ENTRY_SIZE`) nach dem `sync`-Marker durchsucht.
- Segmentgröße hart begrenzen (`max_segment_bytes`, Default z. B. 64 MiB, per Rotation). Replay beginnt am Segment und Offset aus dem Manifest (`applied_seq`, `wal_tail_offset`), nicht am Dateianfang.

#### Salvage (A5) — bewusst *nicht* „Lücken überspringen“

Frames hinter einer Lücke setzen den Zustand der fehlenden Commits voraus. Sie anzuwenden würde Atomarität und Snapshot-Treue verletzen. Der einzige korrekte Reparaturpfad ist das **Präfix**:

1. `contextra wal inspect` meldet Segment, Offset, Klassifikation, letzte gültige `commit_seq`.
2. `contextra wal repair --to-last-valid` sichert die Rohbytes ab der Lücke nach `wal.quarantine/`, kürzt auf das gültige Präfix und schreibt einen Report mit der Zahl verlorener Frames.
3. Wiederherstellung aus Checkpoint (SPEC §6.7) bleibt der Weg zu mehr Daten.

#### Buffered-Modus (A6)

Im `Buffered`-Modus gibt es kein Durability-Versprechen. Ein fehlender ungesyncter Rest ist **kein Korruptionsfall**. Replay meldet `RecoveredWithLoss { frames_estimate }` statt `WalCorruption`. `Torn` und `Ambiguous` werden dort gleich behandelt (kürzen, melden). `Corrupt` bleibt fail-stop. Die Doku in `lsm/config.rs:47–54` wird entsprechend korrigiert.

#### Tests (Regel 4: deterministisch mit `CrashVfs`/`FaultVfs`, `contextra-testkit/src/crash_vfs.rs:611`)

| Test | Erwartung |
| --- | --- |
| Crash an **jedem** Absturzpunkt (vor Write, nach Write, vor fsync, nach fsync, vor Publikation) | Dokument in allen Signalen oder in keinem (T-6) |
| Abgeschnittener letzter Frame (EOF mitten im Frame, Rest Null) | `Torn`, kein Report-Verlust, kein bestätigter Commit fehlt |
| Bitflip im letzten, vollständig langen Frame | `Ambiguous`, Rohbytes in Quarantäne, `OpenReport.tail_loss`, Zähler |
| Bitflip mitten im Segment | `Corrupt`, fail-stop, `WalCorruption { segment, offset }` |
| Property: beliebige Byte-Mutation → nie Panic, nie stilles Anwenden eines Frames mit falscher CRC | — |
| Replay einer 1-GiB-Fixture | RSS-Spitze < 64 MiB (P2) |
| Alte Fixtures `MFW2/3/4` | Replay weiterhin möglich (Regel 3) |

**Subprozess-Tests (K-020, A7):** Das Kind schreibt N Keys und meldet jede Quittung über eine Pipe. Der Elternprozess **assertiert vor dem Kill, dass ≥ 1 Quittung ankam**. Nach dem Neustart gilt: jeder quittierte Key ist da. Ein Test, der nichts geschrieben hat, wird damit rot statt grün (K-020: Exit 0 ohne Schreibvorgang).

---

### 4.3 Sichtbarkeit, Slots, Start (W1)

**Löst:** SV-04, SV-05, SV-06, D5, D6, E6, E7, E8. **Norm:** D-68, D-69, SPEC §6.9. **Pakete:** `V2` (Tabelle), `V4` (Segmente, Start).

#### Sichtbarkeitstabelle ersetzt `seq_log`

`visible(slot, s) ⇔ ins_seq[slot] ≤ s < ret_seq[slot]`, `O(1)` statt `O(n)`.

```rust
const PAGE: usize = 4096;
struct VisPage { ins: [AtomicU64; PAGE], ret: [AtomicU64; PAGE] }  // nie reallokiert
struct VisTable { pages: arc_swap::ArcSwap<Vec<Arc<VisPage>>> }     // nur anhängen
```

- **Nur der Applier schreibt.** `ins_seq` wird gesetzt, *bevor* `visible_seq` publiziert wird (Release). Ein Leser mit `Snapshot.seq ≤ visible_seq` liest die Werte konsistent (Acquire).
- Kein Klon des Logs je Suche (D5), kein `rfind` je Insert, kein Neuaufbau beim Start.
- `ret_seq` ist intern ein Sentinel „nie“ (nicht `u64::MAX`, sondern eine private Konstante `NEVER` im Tabellenmodul), damit das Arch-Gate „kein `u64::MAX` im Query-Pfad“ nicht auf interne Repräsentation anschlägt.
- Churn: Retire-Slots bleiben bis `compact()` (neue Generation, atomarer Manifest-Tausch). Gate T-4: Suche bei 10⁶ Retires ≤ 1,2× frisch.

`seq_log.rs`, `deleted_nodes`, `tbs:`-Keys und `compact_seq_log` werden gelöscht. Dass `compact_seq_log` keinen Produktionsaufrufer hat (SV-06), erledigt sich damit.

#### Start ohne `load_index` (V4)

Manifest lesen → Segmente `mmap`en → WAL-Frames `> applied_seq` anwenden → Lesefreigabe. Kein `scan_prefix` über Inhalte, kein JSON-Parse. Defekter Datensatz oder Segment → typisierter Fehler oder Quarantäne **mit Zähler** (T-14). Das löst SV-04 und die Inkonsistenz in D6 (`?` bricht ab, JSON-Fehler werden übersprungen) auf einen Schlag.

**E8/SV-05 (Committed-Marker wachsen unbegrenzt):** Entfällt mit den Intent-Keys. Bis dahin ist **kein Eingriff nötig**. Der Befund ist ein Wachstumsproblem eines Modells, das gelöscht wird.

**Warum kein Brückenpatch für `load_index`?** `V4` liegt nach dem Piloten (D-76), `load_index` ist also noch lange Teil des Pfads. Ein Mini-Patch wäre aber nur sinnvoll, wenn es Nutzdaten gäbe, die geschützt werden müssten. Laut TASKS §0 gibt es sie nicht. Falls sich das ändert: zählender `LoadReport { loaded, pending, corrupt }` und Fehler bei `corrupt > 0` wäre ein kleiner, risikoarmer Patch (eine Funktion).

#### Segmente und Flush (V4)

Ein Flush bis `S` schreibt SST, Vektorsegment, Text-Segment, Sichtbarkeitstabelle und optional den HNSW-Snapshot und referenziert sie in **einem** Manifest-Eintrag (`Temp → sync_all → rename → sync_dir`). Crash-Test je Flush-Schritt, Golden-Fixtures je Format. Das ist unverändert SPEC §6.9. Zusätzlich:

- HNSW-Persistenz (`save`/`load_mmap`) hat laut D6 und K-036 keinen Produktionsaufrufer. `V4` verdrahtet sie oder löscht sie (D-70: „Ungenutztes wird gelöscht“).
- Windows: `sync_parent` liefert unter `cfg(windows)` immer `Err` (`durable.rs:168–177`, Audit F-02 laut Inventar v2). Ein HNSW-Save würde dort den `DurabilityState` vergiften. Das ist vor `V4` zu klären (D-57, Tier-1-Plattformen).

---

### 4.4 Observer und Panic-Isolation (W3)

**Löst:** B1, B2, B3, B4, Teile von BX-04…08 (`campaign_observer_*`, `observer_shutdown`, `wal_observer`). **Pakete:** innerhalb `V3`, eigener Löschschritt.

**Befund:** Die Observer-Maschinerie hat keinen Produktionsnutzer (2.2, Punkt 6) und widerspricht dem Zielmodell: Indizes werden vom Applier rein angewendet (D-67), nicht von synchronen Beobachtern im Commit-Pfad.

| Option | Bewertung |
| --- | --- |
| **A. Löschen, ersetzen durch `CommitFeed`** | **Empfohlen.** Kein Fremdcode im Commit-Pfad, keine Panic-Isolation nötig, weniger Code und Tests |
| B. Beibehalten, `catch_unwind` je Profil dokumentieren | Löst B1 nicht: unter `panic = "abort"` ist `catch_unwind` wirkungslos. Die Fail-open-Zusage bliebe profilabhängig |
| C. Beobachter in eigenen Prozess oder Thread mit Abort-Grenze | Unverhältnismäßig für einen eingebetteten Kern |

**B1 ist grundsätzlich:** Panic-Isolation per `catch_unwind` ist ein Feature von `panic = "unwind"` und nicht herstellbar, wenn `release-dist` und `release-abort` abbrechen. Die ehrliche Lösung ist, **keine** Isolationszusage zu geben und Fremdcode aus dem kritischen Pfad zu entfernen.

#### `CommitFeed` (Entwurf)

```rust
pub struct CommitFeed { tx: tokio::sync::broadcast::Sender<Arc<DurableBatch>> }

impl CommitFeed {
    /// Wird vom Applier nach dem Publizieren aufgerufen. Blockiert nie, klont nie Einträge.
    pub(crate) fn emit(&self, d: &Arc<DurableBatch>) { let _ = self.tx.send(Arc::clone(d)); }
    pub fn subscribe(&self) -> broadcast::Receiver<Arc<DurableBatch>> { self.tx.subscribe() }
}
// Abonnent: Err(RecvError::Lagged(n)) ist ein TYPISIERTES Signal (n verpasste Batches),
// gefolgt von `store.read_committed_since(seq)` für den Nachholbedarf.
```

| Befund | Wie gelöst |
| --- | --- |
| B1 | Keine Isolationszusage mehr. Abonnenten laufen in eigenen Tasks, Regel P5 (0 Panics) gilt auch für sie. Test nur dort, wo es etwas bedeutet |
| B2 | Kein `recv_timeout`, kein 1-ms-Limit, kein Klon je Beobachter und Commit (`Arc`) |
| B3 | Verlust ist **explizit**: `Lagged(n)` mit Zahl statt stillem `try_send`-Fehler und leerem Batch |
| B4 | Kein Thread-Spawn, kein `.ok()` |
| B5 | `catch_unwind` im Compute-Pool (`vector/compute_pool.rs:77`): Panic-Jobs werden als **Fehler an den Aufrufer** zurückgegeben, nicht nur geloggt. `// SAFETY:`-Marker ohne `unsafe` entfernen (Regel 5) |

Löschen: `AsyncObserverAdapter`, `BoundedObserverWorker`, `ObserverRegistry`, Tests, die nur diese Maschinerie prüfen (`wal_observer_*`, `observer_blocking_failopen`, `campaign_observer_*`). Falls Tests Verhalten prüfen, das das Feed-Modell weiterhin braucht (Lag-Semantik), werden sie auf den Feed umgeschrieben.

---

### 4.5 Nebenläufigkeit und Latenz

| ID | Bewertung am HEAD | Lösung |
| --- | --- | --- |
| **C1** | Teilweise entschärft: `next_batch` ist durch `batch_size` begrenzt (`memtable.rs:218`). **`collect_sorted` (`:516`) hält alle 16 Shard-Guards über die gesamte Collection** | `collect_sorted` auf `next_batch`-Schleife umstellen oder dokumentiert nur für Flush verwenden (Flush hält den frozen MemTable-Teil, der nicht mehr beschrieben wird). Prüfen, wer `collect_sorted` aufruft |
| **C2** | Echte Konsistenzursache laut PROGRESS.log. Wanduhr-Asserts in Tests sind ein **eigener** Mangel | Konsistenzanteil: 4.2 (Aktor). Testanteil: 4.6 |
| **C3** | `AHashMap` im SSI-Zustand (laut Inventar, nicht neu gelesen). Keine belegte Folge | Nur ändern, falls SSI nach `PA-24` bleibt. Sonst entfällt der Code (D-77) |
| **C4** | Durch D-78 (Coarsening) adressiert, kein Nachweis gemessen | Lauf von `tests/ssi_coarsening_proptest.rs` und `loom_snapshot_registry.rs` als Gate |
| **U-02** | Sieht behoben aus (2.2, Punkt 1) | Lauf, dann schließen |

---

### 4.6 Verifikation und Prozess (W4)

**Löst:** F1–F10, BX-01, 02, 03 (Diagnose), 04–08, 09, 10–12, 14, 15, 19, 21, 22.

#### F1/BX-01: E2E ruft nicht existierende CLI-Kommandos auf

`crates/contextra-cli` kennt nur `gui` und `mcp`. Das E2E-Gate ist **ehrlich rot**. Verbergen (Test deaktivieren) wäre ein Verstoß gegen Regel 9. Lösung: Paket `F0.4` umsetzen (`ingest`, `search`, `delete`). Bis dahin trägt der Test den Status „blockiert durch `F0.4`“ in `TASKS.md`, und das Release-Gate (BX-02) bleibt konsequent rot. Das ist das größte Einzelpaket, aber kein Entwurfsproblem.

#### F2/SV-08: Panic-Scanner

Zwei Python-Scanner mit unterschiedlichen Testcode-Heuristiken sind nicht zu reparieren, sie sind **unnötig**. Der Compiler und Clippy kennen `#[cfg(test)]` exakt.

**Vorschlag (Gate „Lint-Integrität“):**
1. `cargo clippy --workspace --lib --bins --locked -- -D warnings` mit den bereits vorhandenen Lints (`unwrap_used`, `expect_used`, `panic`, `indexing_slicing`, `todo`, `unimplemented`, `unreachable`). Das schloss laut Inventar mit 0 Warnungen.
2. Ein kleiner `syn`-basierter Check (`cargo xtask lint-integrity`), der verbietet: `#[allow(clippy::unwrap_used | expect_used | panic | indexing_slicing)]` und `#![allow(..)]` auf Crate-Ebene **außerhalb** von `#[cfg(test)]`-Items. Parser statt Zeilenheuristik, ein Algorithmus.
3. Ziel **0** mit Allow-Liste (`Datei:Zeile`, Grund, Ablaufdatum) statt „darf nur sinken“.

So ist der Blindfleck von ~5 900 Zeilen weg (F2), weil keine Heuristik mehr schneidet. `overflow-checks` im Release-Profil bleibt an (Audit F-22: Bench-Profil weicht ab, `Cargo.toml:177`).

#### F3/BX-09: Loom, Miri, Fuzz seit 02.12. nicht gelaufen

Das Ziel sind **wenige, gezielte** Modelle statt eines Teppichs:

| Modell | Prüft | Gehört zu |
| --- | --- | --- |
| **L1** Pin-Register / GC-Horizont | Register-then-validate (4.1) | `V1` |
| **L2** WAL-Aktor-Mailbox | `Append`/`Truncate`/`Rotate` serialisiert, keine Sequenzlücke | `V3` |
| **L3** Applier und `visible_seq` | Publikation lückenlos geordnet, Leser sieht nie ungepublizierte Slots | `V3` |

- Loom-Cfg `contextra_loom` (E-44). `loom__testkit` ist laut Inventar eine **Attrappe**: ersetzen oder löschen, nicht grün stehen lassen.
- Miri: `sys` und `simd` in CI, nightly-Toolchain **auf ein Datum gepinnt** (heute ungepinnt, `ci.yml:104–108` laut Inventar v2).
- Fuzz: Manifest-Parse laut v2 gelöst (7/7 parsen), aber **nie gelaufen**. Vorrang: JSON-RPC-Parser und Prompt-Injection-Guard (untrusted Stdio). Kurzer Smoke-Lauf (60 s) je PR, langer Lauf nachts mit Corpus-Cache.

#### BX-04…08, BX-20: Wanduhr-Tests

Das Muster ist stabil (`t1` grün, `par`/`t2n` rot) und folgt aus Wanduhr-Schwellen bei fsync-Median 4,6–5,3 ms und p99 bis 59 ms. In `wal_truncate_ordering.rs` sind die Schwellen schon aus einer Probe abgeleitet (`probe.median`), das ist der richtige Ansatz. Verallgemeinern:
- Zeitbasis über die `Clock`-Abstraktion (P28), virtuelle Zeit statt `sleep`.
- Zählende statt zeitbasierte Assertions („Observer X wurde nie ausgeführt“ statt „< 500 ms“). Durch 4.4 entfallen die Observer-Tests ohnehin.
- Exklusive nextest-Gruppe für Last-empfindliche Tests (`threads-required = "num-cpus"` existiert).

#### Harness (BX-12, 14, 15, 19, 21, 22; Evidenzläufe A und B)

- **Speicher-Scope:** Lauf in `systemd-run --user --scope -p MemoryMax=… -p MemorySwapMax=0`, sodass der OOM-Killer den Lauf und nicht den Desktop trifft. **Vorher** `journalctl -k -b -1 | grep -iE 'out of memory|oom-kill'` (Hypothese „OOM“ ist laut v2 plausibel, aber unbewiesen).
- **Heartbeat und `final`-Marker** je Schritt: Ein hart beendeter Lauf darf nicht wie „aktiv“ aussehen.
- **`INVALID ⇒ FAIL`** (`TASKS.md:111`, BX-21) und Start-Abbruch bei dirty Arbeitsbaum (BX-22).
- **Timeout-Zähler** aus `flake_report` ableiten statt hart „0 Hang“ (BX-14).

#### Übrige Hygiene

| ID | Lösung |
| --- | --- |
| F5 | Leeres Feature `encryption-at-rest` und den `check-cfg`-Eintrag entfernen. Guard `test_no_encryption_or_legacy_features` wird grün |
| F6 | `contextra_loom`-Pfad in `wal/mod.rs:136–200`: sechsfach verschachtelte `unwrap_or_else` durch ein typisiertes Fehlerergebnis ersetzen. Gleichzeitig Mock-`remove_file` ehrlich machen (liefert heute still `Ok`) |
| F7 | Kommentare „REVIEW-PASS“, „zero unsafe verified“, „RESOLVED“ löschen. Ein Nachweis gehört in `PROGRESS.log` oder in einen Test, nicht in den Code |
| F8 | Pfad `/home/freddy/…` (`tools/local-llm/contextra-dev/src/main.rs:29,33,85`, systemd-Unit, Doku) durch `CARGO_MANIFEST_DIR`/Argument ersetzen. Gilt auch für BX-18 (Evidenz-Pfad, vor Veröffentlichung bereinigen) |
| F9 | `KNOWLEDGE.md` (K-002, K-003, K-038, K-013) aktualisieren. Anti-Bloat ≤ 200 Zeilen, aktuell 50 Zeilen laut `wc`: das Limit ist eingehalten, der Befund F9 trifft nur noch den Inhalt |
| F10 | `io_seam`-Guard: Zählweise (24 vs. 20 direkte fs-Aufrufe) klären. Entweder Limit begründet anheben oder die Aufrufe hinter den Port ziehen. Nicht ohne eigene Messung entscheiden |
| BX-16 | `RLIMIT_MEMLOCK` 8 MiB: Test `mlock(FailClosed)` in `sys_bench` mit Voraussetzungsprüfung (`getrlimit`) und `SKIPPED` mit Grund statt stillem INFO |
| Audit F-17 | 16 `#[ignore]` ohne Gate: jeder `ignore` braucht `#[ignore = "<Paket-ID>"]` und einen Gate-Zähler (Ziel 0 zum Release) |
| Audit F-18/F-28 | `bincode 1.3.3` und Fristen in `deny.toml` ohne Durchsetzung: Fristen als Datum im `deny.toml`-Kommentar **plus** CI-Check, der nach Ablauf fehlschlägt |

---

### 4.7 Performance-Schulden (Abschnitt G, BX-13, BX-17)

Alle bereits Paketen zugeordnet. Keine eigene Lösung nötig, nur die Reihenfolge:

| Schuld | Paket |
| --- | --- |
| `StorageEngine::scan` liefert `Vec<(Vec<u8>, Vec<u8>)>` statt `KvPair = (Bytes, Bytes)` mit lazy Merge | `F3.2` (`S-05`) |
| `BoxFuture` je `put`/`commit` | `V5` (synchrone Index-Traits) |
| Hydration vor der Fusion an drei Stellen (`query.rs:367, 396, 502`), `multi_get_at` ungenutzt (Audit F-07) | `F3.3` und `V1` (Fusion-Umzug) |
| `compute_distance` 1,44–1,59× statt ≤ 1,5× | `F3.4`. **Messung erst auf validiertem Medium** (D-38), die Spec-Zahlen „19,6×/29,7×“ waren tmpfs-Artefakte |
| `competitive_kv` (vier Läufe nie fertig; ≈ 50 000 synchrone Einzel-Commits je Iteration) | Mixed-Workload verkleinern oder in Batches. Vergleichbare Transaktionsgranularität für redb (BX-13) |
| `rebuild_region` senkt Recall (P-02, P0 laut v2) | `F3.4`, nach `V1`. Test `test_partial_rebuild_node_degree_no_isolation` ist rot und bleibt sichtbar, bis die Ursache behoben ist (Regel 9) |

---

## 5. Zuordnung aller Befunde

Legende: **V** = Löst sich durch Phase V, **S** = eigenes Store-/WAL-Arbeitspaket, **L** = Löschen, **T** = Test/Gate, **H** = Hygiene, **P** = Prüfen vor Entscheidung.

### Schwachstellen-Inventar

| ID | Art | Lösung | Abschnitt |
| --- | --- | --- | --- |
| SV-01 / D1 | V | `CommitSeq`, `Snapshot`, Sichtbarkeitstabelle | 4.1, 4.3 |
| SV-02 / E1 | V | Ein Frame, Applier | 4.1 |
| SV-03 / E2–E4 | V, L | Kompensation entfällt | 4.1 |
| SV-04 / D6 | V | Start aus Manifest und Segmenten | 4.3 |
| SV-05 / E7, E8 | V, L | Keine Intents mehr, Migration explizit | 4.1, 4.3 |
| SV-06 / D5 | V, L | Sichtbarkeitstabelle, `seq_log` löschen | 4.3 |
| SV-07 / A1, A2, A3 | S | Klassifikation, Gapless-Invariante, Resync-Marke | 4.2 |
| SV-08 / F2 | T | Lint-Integrität statt Scanner | 4.6 |
| A4 | S | Streaming-Replay | 4.2 |
| A5 | S | Präfix-Salvage, nie über Lücken | 4.2 |
| A6 | S | `RecoveredWithLoss` im Buffered-Modus | 4.2 |
| A7, A8 | T | Subprozess-Zeugenprotokoll, `CrashVfs` | 4.2 |
| A9 | S | Übergabe im Leader, Zähler | 4.1 |
| A10 | S, P | Gapless entscheidet das Orakel (E-3) | 4.2 |
| B1–B4 | L | Observer löschen, `CommitFeed` | 4.4 |
| B5 | H | Fehler zurückgeben, falschen `// SAFETY:` entfernen | 4.4 |
| C1 | H | `collect_sorted` begrenzen | 4.5 |
| C2 | S, T | Aktor plus Test-Härtung | 4.2, 4.6 |
| C3 | P | Nur falls SSI bleibt | 4.5 |
| C4 | T | Lauf von D-78-Gates | 4.5 |
| D2, D3, D4 | V | Typen erzwingen Snapshot | 4.1 |
| D7 | P | `contextra-db` entfernt; Fortbestehen in der Engine durch `V0`-Tests prüfen (T-7a, T-8) | 4.1 |
| E5 | V | Marker entfallen | 4.1 |
| E6 | P, V | Collection-Zuordnung nur für Migration nötig | 4.1 |
| F1 | T | `F0.4` umsetzen | 4.6 |
| F3 | T | Modelle L1–L3, Miri, Fuzz | 4.6 |
| F4 | T | Harness-Härtung | 4.6 |
| F5–F10 | H | siehe 4.6 | 4.6 |
| G | S | siehe 4.7 | 4.7 |

### Fehlerinventar v2

| ID | Art | Lösung |
| --- | --- | --- |
| U-02 | P | Lauf, dann schließen (2.2) |
| BX-03 | S, P | Hypothese; Reproduktion, danach Aktor (4.2) |
| BX-09 | T | 4.6 |
| BX-01 | T | `F0.4` |
| BX-02 | T | Release-Gate bleibt rot bis alles grün; `INVALID ⇒ FAIL` |
| BX-04…08, BX-20 | T | Zählende Asserts, virtuelle Zeit, exklusive Gruppe |
| BX-10/11/13 | S | `competitive_kv` verkleinern |
| BX-12, 14, 15, 19, 21, 22 | T | Harness |
| BX-16, 18 | H | siehe 4.6 |
| Audit F-12 | P | Prüfen: `get_at_seq` filtert mit `last_committed_tx`, getrackte Variante klemmt auf `last_applied_seq`. Entfällt mit `Snapshot` und Applier (publizierte Sequenzen sind die einzige Quelle) |
| Audit F-15 | S | Streaming-Replay |
| Audit F-07 | S | `multi_get_at`, Hydration 1× nach RRF (`F3.3`) |
| Audit F-08 (Rest) | V | Typen |
| Audit F-30 (Rest) | H | `io_seam.rs:122–125`: `n > data.len()` als Fehler behandeln, nicht per `unwrap_or_default` weitermachen |
| Audit F-02 | P, S | Windows `sync_parent` (4.3) |
| Spez. D-06, D-08 | S | `Zeroizing` im Store, `HardlinkCloner` mit `wal_tail_offset` und `sync_dir`-Nachweis |
| Spez. P-02 | S | `F3.4` |
| Spez. P-03 | S | `F3.7` (Graph hinter Feature) |
| Audit F-01 | T | CI-Matrix drei OS (`F0.5`) |
| Audit F-03 (Rest) | T | `verify.sh` darf ohne `--fault`/`--miri`/`--deny` nicht `COMPLETE` ausgeben |

---

## 6. Reihenfolge

Die Reihenfolge folgt D-76 (Pilotpfad) und ergänzt sie um die Store-spezifischen Punkte.

| Schritt | Paket | Inhalt | Gate |
| --- | --- | --- | --- |
| 0 | **Diagnose** | U-02-Test laufen lassen. BX-03 reproduzieren. Journal prüfen (OOM). Ergebnis in `KNOWLEDGE.md` | Befund bestätigt oder widerlegt |
| 1 | `V0` erweitert | Rot-Tests wie in TASKS (T-1, T-3, T-6, T-7a/b, T-8, T-13, T-14, T-15, T-17) **plus** Subprozess-Zeugenprotokoll (A7), Recovery-Klassifikationstests (4.2), `PA-24` | Jeder Test rot aus benanntem Grund oder begründet widerlegt |
| 2 | `V1` | `CommitSeq`, `Snapshot`, `QueryScope`, Pin-Protokoll, Loom L1, Flat-Scan | T-1, T-18, B-8, Arch-Gate |
| 3 | `V2` | Sichtbarkeitstabelle, Slots, `seq_log` löschen | T-1, T-4, T-11 |
| 4 | `V3` | Batch-Frame mit Klassifikation, WAL-Aktor, Applier, `CommitFeed`, Observer löschen, Rückbau Saga, Migration, Loom L2/L3 | B-1 (≤ 1 fsync), T-6, T-7a, Migrationsfixture, Crash je Absturzpunkt |
| 5 | `F0.4` | CLI `ingest`/`search`/`delete` | `E2E-1` |
| 6 | Verifikation | Lint-Integrität, Miri gepinnt, Fuzz-Smoke, Harness-Härtung | BX-02 erreichbar |
| 7 | `V4`, `V5` nach dem Piloten | Segmente, Start ohne Neuaufbau, synchrone Traits | B-7, T-13, T-14 |

**Warum Recovery und Format in `V3` und nicht davor:** D-76 friert den LSM bis zum Piloten ein, **außer Batch-Frame und `CommitSeq`**. Die Recovery-Klassifikation ist Teil des Batch-Frames, passt also in die Ausnahme. Ein getrennter Zwischenschritt würde eine zweite Formatmigration erzwingen.

---

## 7. Entscheidungsbedarf (vor Code)

| # | Frage | Empfehlung |
| --- | --- | --- |
| **E-1** | Default bei `Ambiguous`-Tail: `Quarantine` (Report, kein fail-stop) oder `FailStop`? | `Quarantine` als Default für den eingebetteten Fall, `strict_tail` für Betrieb mit Redundanz. Verlust nie still |
| **E-2** | Neues Format als **`MFW5`** oder `MFW4` umdeuten? SPEC §6.3 und `wal/v4.rs` widersprechen sich | `MFW5`. Dateien mit `MFW4` existieren (D-31 ✔ Code), Replay liest sie weiter. Erratum in SPEC Anhang A (Regel 1) |
| **E-3** | Gapless-Invariante I-WAL-1 festschreiben? Testorakel A10 (Sequenzen 1 und 3) ändert sich | Ja. Erratum und Testkorrektur |
| **E-4** | Observer löschen (Option A) oder hinter Feature behalten? | Löschen. Kein Produktionsnutzer, kein Eintrag in SPEC |
| **E-5** | Migration: explizit (`contextra migrate`) oder automatisch beim Open? | Explizit, mit Checkpoint davor und typisiertem `NeedsMigration` |
| **E-6** | SSI behalten oder löschen (`PA-24`, D-77)? | Offen, hängt am Ergebnis von `PA-24`. Bis dahin keine SSI-Arbeit außer Gate-Lauf |
| **E-7** | Python-Panic-Scanner durch Clippy plus `syn`-Check ersetzen? | Ja. Normativ ist Zero-Panic (P5), nicht der Scanner |

---

## 8. Nicht geprüft und Restrisiken

- **Nichts kompiliert, nichts ausgeführt.** `cargo clippy`, `cargo test`, `verify.sh` und alle Gates sind nicht gelaufen (Regel 9). Jede Aussage der Form „am HEAD behoben/offen“ bedeutet „im Code gelesen“.
- **Nicht neu gelesen:** Flusher-Poison-Pfad (`flusher.rs:41–82`), `compute_pool.rs:77`, `mvcc/ssi.rs` (C3), `durable.rs` (Windows), `hydrate.rs`, `read.rs` (D2/D3 im Detail), `lsm/recovery.rs`, `io_seam.rs`, Harness-Python.
- **Hypothesen, die ein Test erst bestätigen muss:** BX-03-Ursache, Nicht-Monotonie von `next_wal_seq`, die Race-Freiheit des Pin-Protokolls (nur durch Loom L1 beweisbar), die Wirkung von `A-01`, `A-02`, `A-07` (laut E-50 selbst „Herleitungen“, die `V0` bestätigen soll).
- **Dateisystem-Verhalten bei Teilschreibung** (Größe erweitert, Daten fehlen, Sektorreihenfolge) ist dateisystemabhängig. Die Klassifikation `Torn`/`Ambiguous` ist bewusst konservativ. Sie muss in den Fault-Tests mit `CrashVfs` für die Tier-1-Dateisystemklassen (D-57) belegt werden, nicht angenommen.
- **Die Codeskizzen** (Typen, Pipeline, Frame-Layout, Feed) sind Entwürfe. Namen, Kanalgrößen und Modulgrenzen legt die jeweilige `PLAN.md` fest.
- **Regel 10** (ein Paket je PR, `HEAD` nennen) gilt für die Umsetzung. Dieses Dokument ändert das Repository nicht.
