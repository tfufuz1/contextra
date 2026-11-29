# Contextra – Implementierungsspezifikation vollständige Löschung (Erasure)

Stand: 29.11.2026 · Grundlage: `tfufuz1/contextra`, HEAD `b6c2716` (nach Pull; `store`/`engine`-Erasure-Code gegenüber `684a411` unverändert, Befunde erneut bestätigt) · Autor: Principal-Review (Rust, Durability, Concurrency)

**Verifikationsgrenze.** Der Klon wurde statisch gelesen (`grep`, `sed`) und `python3 tools/erasure_gates.py` lief. Es wurde **nichts mit `cargo` gebaut oder getestet**. Jede Aussage trägt deshalb eine Herkunft: **\[V\]** = am Code verifiziert (Datei:Zeile), **\[S\]** = nur aus `docs/SPEC.md` übernommen, **\[N\]** = neuer Befund dieser Prüfung.

---

## 1. Urteil

**Das Konzept ist architektonisch tragfähig, aber weder stabil noch vollständig durchgeplant.**

Tragfähig sind: das Stufenmodell G0–G3, das Write-Ahead-Journal, das fail-closed Gate, die Zeugen (`LayerScanner`) je Layer, die Rangordnung der Locks, die Crash-Matrix über `CrashVfs` und die Gates G-1…G-9 in CI. Die Konservativität von `KeyScope::could_overlap_range` habe ich nachgerechnet \[V\] (`ports/src/erasure.rs`): keine falschen Negative; das Ignorieren von `Out`-Regeln ist sicher.

Nicht tragfähig ist der Ist-Zustand in vier Punkten:

| # | Befund | Herkunft | Wirkung |
| --- | --- | --- | --- |
| 1 | **Unlink ≠ Löschung.** G3 entfernt Dateien nur per `remove_file` (`store/src/erasure/pending.rs:216`); `store` hat keine Abhängigkeit auf `durable-fs` (ADR B). `purged = true` sagt nur, dass die Bytes aus dem Namensraum verschwunden sind. In freien Blöcken bleiben sie lesbar. Das Canary `T-DEL-1` durchsucht nur Dateien, nicht das Medium. | \[V\]+\[N\] | Die Zusage „vollständig gelöscht“ ist ohne Stufe 2 für Klartext-Daten **nicht haltbar** |
| 2 | **Treiber verletzt den Kernel-Vertrag.** `run_layer` ruft `record_layer` (`engine/…/driver.rs:175`), das `Purging` verlangt; `begin_purge` wird vom Treiber nie gerufen, nur intern von `purge_store` (`store/…/mod.rs:1201`). | \[V\] (K-45) | Sobald ein Layer registriert wird: `InvalidTransition`, Job hängt. Heute **latent**, weil keine Layer verdrahtet sind. Verdrahtung vor Reparatur schaltet den Fehler scharf |
| 3 | **Fehler werden verworfen.** `let _ = …fail(…)` bei `driver.rs:127, 335, 339`; `on_gate`-Fehler nur `warn!` (`driver.rs:106–113`). | \[V\] (K-46, K-49) | Zustandsautomat und Realität laufen auseinander; ein nicht maskierter Layer führt trotzdem zu `Verifying` |
| 4 | **Schlüssel nicht persistent.** `open_early` zieht den PRK bei jedem Start neu aus dem OS-CSPRNG (`store/…/mod.rs:394`, Aufruf `lsm/recovery.rs:288` mit `OsKeyMaterialSource`); Ledger-MAC- und Log-Schlüssel hängen daran. | \[V\] (K-33) | Mit gesetztem `ledger_path` nach jedem Neustart `LedgerCorrupt`; `erasure_id_hmac` nach Restart nicht mehr korrelierbar. Standard-Profil (`ledger_path: None`) verdeckt das |

Weitere Lücken, die das Konzept nicht benennt oder falsch einordnet:

- **\[N\] Dokumentationsdrift.** SPEC §5.5 führt A-4 als „✖“, im Code existiert `begin_purge` (`ports/src/erasure.rs:765`, `store/…/mod.rs:1187`, `testkit/src/erasure_mocks.rs:452`). SPEC §8.2 nennt 9 Baseline-Einträge und 1 Verstoß, der Lauf ergibt **0 Verstöße, 28 Altlasten**. Die Statustabellen sind nicht verlässlich.
- **\[N\] Quelllage.** `docs/erasure/00–14` und `KONZEPT-LOESCHKETTE-FUNDAMENT.md` fehlen im Repo \[V\]. Die Texte der Invarianten I-1…I-12 sind damit nirgends normativ verfügbar. Dieses Dokument formuliert sie in §3 neu.
- **\[N\] Stufe 2 ist falsch priorisiert.** E9 stellt Krypto-Löschung „zuletzt“ und „opt-in“. Ohne sie gibt es für Klartext-Medien keine Aussage über Bytes jenseits des Dateisystems (Befund 1).
- **\[S, nicht geprüft\]** K-1 (Gate vor `wal.append_batch`), K-51 (WAL-Zeuge), K-54 (Checkpoint-Wiederherstellung), K-58 (Startfenster), `register_erasure_layer` ohne Produktivaufrufer. Ich übernehme sie als offen.

---

## 2. Zielgarantie (Begriffe, verbindlich)

Der Begriff `purged` wird präzisiert, damit er nie mehr verspricht, als geprüft ist.

| Stufe | Bedeutung | Nachweis | Aussage nach außen |
| --- | --- | --- | --- |
| G1 `gated` | Lesen = „nicht vorhanden“, Schreiben ⇒ `Erased` | Gate-Snapshot, Journal `GateIntent` | sofort, sub-millisekündlich |
| G3 `purged` | Kein Layer, keine Datei, kein WAL-Segment im Namensraum des Prozesses enthält Scope-Bytes; Zeugen aller **Pflicht-Layer** melden 0 | Zeugen, Ledger-Eintrag `Sealed` | „aus allen Contextra-Dateien entfernt“ |
| `media` (neu) | Zustand der Medienebene: `Unlinked` · `Overwritten` (Best-Effort, Scrub vor Unlink) · `CryptoErased` (Stufe 2) | Scrub-Zeuge bzw. Schlüsselvernichtung | nur `CryptoErased` darf als „unwiederherstellbar“ gelten |

**Regel M-1.** `ErasureStatus` und Ledger tragen `media` immer mit aus. Ein Client-Text „vollständig gelöscht“ ist nur bei `media == CryptoErased` zulässig, sonst „aus der Datenbank entfernt; Medienreste möglich“ (`exceptions += MediaResidue`).

**Regel M-2.** Der Default bleibt `Unlinked` (ADR B). *Regulated* ohne Verschlüsselung fordert mindestens `Overwritten`, mit Verschlüsselung `CryptoErased`. Overwrite auf SSD, CoW-Dateisystemen und Journaling-Dateisystemen ist **nicht garantiert**; deshalb ist `Overwritten` nie gleichwertig mit `CryptoErased` und wird so ausgewiesen.

---

## 3. Invarianten (Neufassung, jede braucht einen rot werdenden Test)

- **I-1 Reihenfolge.** Gate vor Purge vor Seal vor Complete; kein Rücksprung ab `Gated`.
- **I-2 Write-Ahead.** Jede Zustandsänderung ist im Journal `fsync`-durabel, bevor sie sichtbar wird oder Seiteneffekte auslöst.
- **I-3 Kein Wiederaufleben.** Gelöschte Schlüssel erscheinen nie wieder: nicht durch Compaction, Recovery, Checkpoint-Restore oder Layer-Rebuild. Der Erasure-Floor (A-5) bleibt nach `Completed` bestehen.
- **I-4 Idempotenz.** Jeder Schritt darf beliebig oft, auch nach Crash, wiederholt werden.
- **I-5 Epoche monoton.** Gate-Epoche wächst, Lese-Snapshots sehen nie eine ältere Epoche als zuvor.
- **I-6 Witness-Ehrlichkeit.** `Sealed` nur, wenn alle `required_layers` einen Zeugen mit `remaining == 0` liefern; `NotMeasured` senkt die Garantie, täuscht sie nie vor.
- **I-7 Fail-closed.** Unlesbarer oder unzulässiger Zustand wirkt wie `Restricted`; fehlende Wurzel bei vorhandenem Journal/Ledger verweigert den Start.
- **I-8 Scope-Treue.** Kein Layer verändert Daten außerhalb des aufgelösten Scopes.
- **I-9 Gate-Lebensdauer.** Gate endet erst nach `Completed` und Witness 0; der Floor bleibt.
- **I-10 Lock-Ordnung.** Strikt aufsteigende Ränge (`ERASURE_KERNEL` 150 < `COMMIT_MUTEX` 200 < … ); kein `.await` unter Sync-Lock.
- **I-11 Pins blockieren G1 nie.** Snapshots verzögern höchstens G3, mit `OverlappingSnapshotPinned`.
- **I-12 Kein Klartext.** Journal, Ledger, Logs, Metriken und Pending-Delete enthalten nie Scope-Schlüssel, Dokumentinhalt oder Roh-IDs, nur HMACs; Plan-Blobs werden nach `Completed` entfernt.
- **I-13 Wahrheit der Aussage (neu).** `media` und `exceptions` im Status entsprechen exakt dem, was geprüft wurde.

---

## 4. Normativer Ablauf

### 4.1 Zustandsautomat

```text
Requested → Planned → Gating → Gated → [KeysDestroying] → Purging → Verifying → Sealed → Completed
                                   ↘ Failed{layer,attempt} ↔ Purging      ↘ Quarantined{layer}
Quarantined → Purging  nur über resume(id)   (nie automatisch)
Failed → Failed         verboten; Treiber ruft vorher begin_purge
```

### 4.2 Treiber (ersetzt `drive_job` und `purge_phase`)

Ein Aufruf bearbeitet **genau einen Tick** je Job (K-57). Jeder Fehler läuft durch `settle`, nie durch `let _ =`.

```rust
async fn drive_job(&self, job: &JobView) -> DriveOutcome {
    let id = job.id;
    let scope = self.scope_of(job)?;

    match job.state {
        ErasureState::Quarantined { .. } => return DriveOutcome::Quarantined,
        ErasureState::Requested | ErasureState::Planned | ErasureState::Gating => {
            if let Err(e) = self.kernel.publish_gate(id).await {
                return self.settle(id, None, e).await;
            }
            // K-49: Maskierung ist Pflicht, kein Best-Effort.
            if let Err((layer, e)) = self.mask_layers_strict(&scope).await {
                self.mark_unmasked(id, &layer);          // Lesepfade bleiben NotReady
                return self.settle(id, Some(layer), e).await; // Retry, nie Verifying
            }
        }
        _ => {}
    }

    // A-4: vor JEDEM Tick, idempotent.
    if let Err(e) = self.kernel.begin_purge(id).await {
        return self.settle(id, None, e).await;
    }

    match self.next_due_step(job) {              // Text → Graph → Vektor → Store → Checkpoint
        Step::Layer(l)   => self.tick_layer(id, &l, &scope).await,   // purge → record_layer
        Step::Store      => self.tick_store(id, &scope).await,       // purge_store (Cursor)
        Step::Verify     => self.verify_and_seal(id, &scope).await,
        Step::Complete   => self.complete(id).await,
    }
}

async fn settle(&self, id: ErasureId, layer: Option<WitnessLayer>, err: ErasureError) -> DriveOutcome {
    let kind = classify(&err);                                    // Retryable | Permanent
    match self.kernel.fail(id, layer.as_ref(), kind).await {
        Ok(ErasureState::Quarantined { .. }) => DriveOutcome::Quarantined,
        Ok(ErasureState::Failed { .. })      => DriveOutcome::Retry(self.backoff(attempt_of(id))),
        Err(ErasureError::JournalPoisoned) | Err(_) => {
            tracing::error!(erasure = %hex_hmac(id), "erasure kernel poisoned; gate stays");
            DriveOutcome::Poisoned                                // Gate bleibt aktiv
        }
        Ok(_) => DriveOutcome::Poisoned,                          // unerwarteter Zustand: fail-closed
    }
}
```

**Kernel-Änderungen (E0).**

1. `fail(id, Some(layer), …)` löscht `layer_cursor[layer]` **live und im Replay** (`apply_record_to_jobs`), sonst startet die Nacharbeit nach `Verifying` nie neu (K-47).
2. Eine Quarantäneschwelle: `StoreErasureConfig.quarantine_after_attempts` (Default 10). `engine::ErasureConfig.quarantine_after_attempts` entfällt (E-34).
3. `ErasureKernel::resume(id)` und `Contextra::erase_resume(id)` (A-8): einziger Weg aus `Quarantined`, schreibt `Resume`-Record, setzt Versuchszähler zurück, **kein** MCP-Werkzeug.
4. `accept` prüft `required_layers ⊆ registriert` (A-6); *Regulated* ⇒ `{Text, Vector, Graph, Checkpoints}`, sonst `LayerMissing`.

### 4.3 Verifikation und Siegel

`collect_witnesses` sammelt je Pflicht-Layer plus Store-Scanner (`Memtable`, `SST`, `WAL aktiv`, `WAL versiegelt`, `Manifest`). Jeder nicht lesbare Teil ist `Err(ScanFailed)` ⇒ `fail(layer, Retryable)`, **nie** `remaining = 0` (K-51). Verschlüsselte WAL-Segmente: Technik `Structural`. `Manifest` wird neuer `WitnessLayer` (Zeile 7 der Datenort-Matrix).

### 4.4 Startreihenfolge (normativ)

```text
1 ErasureRootProvider.root()        fehlt Wurzel bei vorhandenem Journal/Ledger ⇒ Start verweigert
2 StoreErasureKernel::open_early    Journal, Ledger, Pending-Delete, Gate fail-closed
3 LsmStorage-Konstruktor            Replay-Filter und Gate VOR WAL-Replay (K-13)
4 Layer registrieren                Text → Graph → Vektor → Checkpoint
5 mask_layers + Observer-Replay     alle offenen Jobs; Fehler ⇒ Layer bleibt unmasked
6 Lesepfade frei                    NotReady endet erst, wenn 1–5 erfolgreich
7 Worker starten
```

---

## 5. Arbeitspakete (Reihenfolge ist Abhängigkeit)

**Harte Reihenfolge.** E0 **vor** E3: Layer-Verdrahtung ohne Treiberreparatur schaltet K-45 scharf. E1 **vor** jedem Profil mit Ledger.

### E0 – Kernel-Vertrag und Treiber (K-45, K-46, K-47, A-4 im Treiber, A-8, E-34)

- Dateien: `engine/src/erasure/driver.rs`, `store/src/erasure/mod.rs`, `store/src/erasure/journal.rs`.
- Umsetzung gemäß §4.2. `let _ =` an den drei Stellen entfernen, Baseline-Einträge streichen (nur Schrumpfen).
- Tests (vor der Korrektur rot): `TST-DRV-ORDER-1` (begin\_purge vor erstem `record_layer`), `-FAIL-1` (`Failed→Failed` nie), `-FAIL-2` (Ergebnis von `fail` wird ausgewertet), `-RESET-1` (Cursor-Reset live **und** nach Replay), `-GATEERR-1`.
- Akzeptanz: gleiche Treibertests gegen `MockErasureKernel` **und** `StoreErasureKernel` (`TST-MODEL-DIFF-1`).

### E1 – Wurzel und Schlüssel (K-33, A-1, A-2)

```rust
pub trait ErasureRootProvider: Send + Sync + 'static {
    fn root(&self) -> Result<ErasureRoot, ErasureError>;   // fail-closed
    fn is_external(&self) -> bool;
}
```

- `FileErasureRoot`: `<erasure_dir>/root.key`, Modus 0600, Erstanlage nach R-8 (`create_new` Temp, `write_all`, `sync_all`, `rename`, `sync_dir`). Erzeugt **nur**, wenn weder Journal noch Ledger existieren. Sonst `RootMissing` ⇒ Start verweigert, **nie** Neuerzeugung (I-7).
- `DerivedErasureRoot` (aus `KeyManager`), `StaticErasureRoot` (nur Tests, in *Regulated* verboten).
- Ableitung ausschließlich über `ErasureRoot::derive(ErasureLabel)`; `fill_key_bytes` und `hkdf_expand` verschwinden aus `open_early`. `lsm/recovery.rs:288` übergibt den Provider.
- *Regulated* + `!is_external()` ⇒ Start verweigert; Windows verweigert.
- A-1: `ProgressSink::register_collapse(&self, keys: &[(Vec<u8>, Seq)])`, `ErasureKernel::register_collapse(id, keys)`.
- Tests: `TST-STORE-ROOT-1…5` (Neustart behält Ledger lesbar; fehlende Wurzel ⇒ Start verweigert; Crash zwischen Wurzel- und Journal-Erstanlage; Rechte 0600; Regulated lehnt Static ab).

### E2 – Startfenster und Observer (K-49, K-53, K-58)

- `NotReady` am Ende von `ContextraError` (R-6); Lesepfade geben es, bis Schritt 6 aus §4.4 erreicht ist.
- `mask_layers_strict` liefert `Result<(), (WitnessLayer, ErasureError)>`; C8-Ergebnisfilter in jedem Layer (`CONF-LAYER-READ-1`).
- Observer auf `TaskTracker`, `stop()` wartet bis `shutdown_grace`; beim Start erhält jeder offene Job erneut `ObservedPhase::Gated`.
- Tests: `TST-ENG-NOTREADY-1`, `TST-OBS-REPLAY-1`.

### E3 – Layer-Verdrahtung und Pflichtschichten (K-48, A-6)

- `register_erasure_layer` im Builder: Text → Graph → Vektor → Checkpoint (Produktivaufrufer fehlt laut \[S\]).
- `ErasureConfig.required_layers: BTreeSet<WitnessLayer>`; *Standard*: fehlende Layer als `exceptions += FeatureDisabled{layer}`, Garantie bleibt `gated`.
- Tests: `TST-ENG-WIRE-1`, Konformanz C1–C8 und `CONF-LAYER-IDEM-1` für `TextErasure` und `HnswErasure`.

### E4 – Zeugen (K-51, Manifest)

- WAL-Zeuge liest aktives WAL, `pending_sealed_wals` und jedes `wal-*.log`; Lesefehler ⇒ `ScanFailed`.
- `Manifest`-Zeuge: Min/Max-Schlüssel und Generationen; `sstable_overlaps_filter` darf nicht allein auf Min/Max beruhen (`TST-STORE-SST-3`).
- Tests: `TST-STORE-WIT-1/-2`, `TST-STORE-MAN-2`, `TST-GATES-ENC-1`.

### E5 – Graph, Checkpoints, Erasure-Floor (K-54, A-5)

- `GraphErasure` mit `LAYER_GRAPH`, Bereinigung über `EdgeProvenance`; Altbestand ohne Herkunft ⇒ `Unprovenanced`.
- `CheckpointErasure`: Hardlink-Klone und Orphans erfassen; Checkpoints mit Legal-Hold ⇒ `LegalHold`.
- **Floor:** persistent aus `completed_summaries` `(erasure_id_hmac, plan_hash, gated_seq, scope_digest)`. `restore_checkpoint` ⇒ `Erased`, wenn `gated_seq > meta.seq_no` und der Checkpoint nicht `Rewritten` ist.
- Tests: `TST-CKPT-RESTORE-3`, Loom: `purge` ∥ `restore_checkpoint`.

### E6 – Scheduler und Identität (K-50, K-52, K-57, A-7)

- Ein Tick je Job und Pass, `max_jobs_per_pass`, SLA-gefährdete Jobs (≥ 80 % von 24 h) zuerst, dann ältestes `first_seen`; Leerlauf-CPU 0.
- `ErasureId` aus `KeyMaterialSource` (OS-CSPRNG); `SeededRng` nur Tests.
- Journal-Encoder fallibel, keine `_ =>`-Fallbacks (G-9).
- Tests: `TST-DRV-SCHED-1`, `TST-ENG-ID-1`, `TST-JRN-ENC-1`.

### E10 – Medienebene (neu, löst Befund 1)

- Neuer Port in `ports`: `trait MediaScrub { async fn scrub_and_unlink(&self, path: &Path) -> Result<ScrubReport, IoFault>; }`.
- Adapter in `engine`/`contextra` (nicht in `store`), der `durable-fs::scrub` nutzt. Damit entfällt die Kante `store → durable-fs`; sie bräuchte sonst Eintrag nach §3.2 Regel 3 und Anhang A.
- `PendingDelete` ruft den Port; Reihenfolge je Datei: Eintrag persistieren, `scrub`, `fsync`, `remove_file`, `sync_dir`. Scrub-Fehler ⇒ Eintrag bleibt, Retry, Metrik; nach `pending_retry_limit` ⇒ `exceptions += MediaResidue`.
- `media` im Status und Ledger (M-1). Ohne Port: `Unlinked`.
- Tests: `TST-MEDIA-1` (Datei nach Löschung enthält Canary-Bytes nicht mehr, auf Loop-Device/tmpfs), `TST-MEDIA-2` (Crash zwischen Scrub und Unlink, CP-Erweiterung).

### E9 – Stufe 2 (Krypto-Löschung)

- **Vorgezogen für *Regulated*.** Pro-Dokument-DEK (`PerDocument`, Default), `PerSubject` nur *Regulated* (ADR G). Schlüsselvernichtung = `KeyDestroy`-Record im Journal vor `Purging`, Zustand `KeysDestroying`.
- Schlüsselablage selbst muss löschbar sein: KEK extern, DEK-Tresor mit Scrub (E10) und Journal-Marker.
- Vorbedingung: E-32 (Nummerierung entspricht `SPEC.md` §9: Medienebene = E10, Stufe 2 = E9) (Rückbau `KeyRegistry`, `RevocationLog`, `kv_shredding.rs` neu zuschneiden).
- Erst dann darf `media = CryptoErased` gesetzt werden.

---

## 6. Crash- und Nebenläufigkeitstests (Ergänzung)

Bestehend: CP-1…CP-18 (`03` §9, Quelle fehlt \[V\]) und CP-19…CP-30 (`14` §5). Zusätzlich, jeweils über `CrashVfs` mit Injektion nach **jedem** `fsync`/`rename`:

| ID | Crash-Punkt | Erwartung |
| --- | --- | --- |
| CP-31 | zwischen `begin_purge` und erstem `record_layer` | Replay ⇒ `Purging`, Layer-Cursor `None`, kein `InvalidTransition` |
| CP-32 | zwischen `fail(layer)` und Cursor-Reset | nach Replay Cursor `None` (K-47) |
| CP-33 | Wurzel-Erstanlage vor Journal-Erstanlage | Start mit vorhandener Wurzel, kein Verlust |
| CP-34 | Journal vorhanden, Wurzel fehlt | Start verweigert, Gate fail-closed |
| CP-35 | zwischen Scrub und `remove_file` | Retry, Datei enthält keine Canary-Bytes |
| CP-36 | nach `Sealed`, vor Floor-Schreiben | Replay baut Floor aus `completed_summaries` |
| CP-37 | in `erase_wal_cut` zwischen Manifest-`Add` und WAL-Unlink | Recovery: SST gültig, altes WAL über Pending-Delete entfernt |

**Loom (`loom_erasure`).** Schreiber ∥ Gate-Veröffentlichung · `complete` ∥ Lese-Epoche · Layer-`purge` ∥ `restore_checkpoint` · `erase_wal_cut` ∥ Group-Commit (K-1).

**Canary `T-DEL-1`** erweitern: (a) Klartext- **und** verschlüsselter WAL-Modus, (b) nach `Completed` zusätzlich Restart und erneute Suche, (c) bei `media != Unlinked` Suche über das Loop-Device-Image, (d) Erwartung bei `Unlinked` ausdrücklich: Treffer im Image sind erlaubt, Status trägt `MediaResidue`.

---

## 7. Abnahme (Definition of Done)

1. Jede Invariante I-1…I-13 hat einen Test, der bei absichtlicher Verletzung rot wird; Mutationstests über `mutants-guarantees.toml` decken I-1, I-3, I-6 und I-13.
2. CP-1…CP-37 grün; Loom-Fälle grün.
3. Datenort-Matrix Zeilen 1–16 **geschlossen** (G1, G3, Zeuge, Crash-Test je Zeile). Zeilen 17–20 verhindert oder als Ausnahme ausgewiesen.
4. Gates G-1…G-9 grün, Baseline ohne Eintrag für `engine/src/erasure/`.
5. Differential-Test Mock vs. echter Kernel grün.
6. Ohne Pflicht-Layer nie `purged = true`; ohne E9 nie `media = CryptoErased`.
7. **Doku-Gate (neu):** CI-Job vergleicht die Status-Tabellen in `docs/SPEC.md` §5.3/§5.5 mit dem Code (Existenz der genannten Symbole) und die Baseline-Zahl mit dem Gate-Lauf. Abweichung ⇒ rot. Fehlende Quelldokumente (`docs/erasure/…`) werden entweder eingecheckt oder aus den Verweisen entfernt.
8. Leerlauf-CPU des Workers 0; Lesepfad ohne aktive Gates = ein Acquire-Load.

---

## 8. Offene Punkte, die ich nicht klären konnte

- Ob `erase_wal_cut` gegen den normalen Flush-Pfad vollständig serialisiert ist, habe ich nur über `flush_mutex` und `catalog_mutex` im Code gelesen, nicht per Loom geprüft.
- K-1 (laufender Group-Commit nach Gate) und K-58 (Startfenster) sind aus SPEC übernommen, am Code nicht nachvollzogen.
- Wie viel von den 28 Baseline-Altlasten in Löschpfaden liegt, ist ungeprüft.
- Ob Overwrite auf dem Ziel-Dateisystem wirkt, ist deployment-abhängig und nicht aus dem Repo ableitbar.
- Entscheidung für den Produkt-Owner: Soll *Regulated* ohne verschlüsselte Medien überhaupt startbar sein? Meine Empfehlung: nein.
