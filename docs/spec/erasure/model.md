---
title: "Löschkette: Modell und Treiber"
kind: spec
status: normativ
source: MSA v2.0 §5.1, §5.6, §5.7
---

### 5.1 Modell in Kürze

- **Stufen.** G0 Retire (`delete` = Tombstone) · G1 Gate (Lesesperre, RAM) · G2 Schlüsselvernichtung (Stufe 2, opt-in, Entwurf) · G3 physisches Entfernen. `purged = true` erst bei G3 mit erfüllten Pflicht-Layern.
- **Zustandsautomat.** `Requested → Planned → Gating → Gated → [KeysDestroying] → Purging → Verifying → Sealed → Completed`; Seitenzustände `Failed{layer,attempt}`, `Quarantined{layer}`. Ab `Gated` kein Rücksprung. `Quarantined` verlässt nur `resume` (NCH-08), nie automatisch.
- **Scope.** `EraseTarget::{Document, Collection, Tenant}` (Subject nur *Regulated*, DEC-027). `KeyScope` = Regeln `(Prefix|Exact, In|Out)`, längste Regel gewinnt, `Exact` vor `Prefix`; `Collection("default")` wird abgelehnt (FND-ERA-05); Mandantenpräfix immer mit `:`; leerer Scope ⇒ `InvalidTarget` (FND-ERA-56).
- **Gate (fail-closed).** Lesen gesperrter Schlüssel = „nicht vorhanden“; Schreiben ⇒ `Erased`. Compaction: `Restricted` behält, `Erased` darf verwerfen. Nicht ladbarer Zustand wirkt wie `Restricted` (I-7). Gate endet nach Witness 0 (I-9); der Erasure-Floor (NCH-05) bleibt.
- **Schichtreihenfolge im Treiber.** RAM-Caches (`ErasureObserver`) → Text → Graph → Vektor → Store (`purge_store`) → Checkpoints → Verifikation. `expected_layers` = genau die registrierten Layer.
- **Profile.** `ErasureProfile` hat zwei Varianten (DEC-016, DEC-016): *Regulated* (Pflicht-Layer, externe Wurzel, externes Ledger, `StaticKeyMaterialSource` verboten, Windows verweigert) und *Standard* (Löschung läuft; fehlende Layer werden als `exceptions += FeatureDisabled{layer}` ausgewiesen, Garantie bleibt `gated`). Ein Profil *Embedded* existiert nicht. `PerformanceProfile::Compliance` ist eine **andere Achse** und ändert die Löschsemantik nie (DEC-001).
- **Invarianten** (Texte nur in `13` §11, Quelle fehlt im Repo, [CHANGELOG.md](../../CHANGELOG.md)): I-1 Reihenfolge · I-2 Write-Ahead · I-3 Kein Wiederaufleben · I-4 Idempotenz · I-5 Epoche monoton · I-6 Witness-Ehrlichkeit · I-7 Fail-closed · I-8 Scope-Treue · I-9 Gate-Lebensdauer · I-10 Lock-Ordnung · I-11 Pins blockieren G1 nie · I-12 Kein Klartext. Jede hat mindestens einen Test, der bei Verletzung rot wird.

### 5.2 Entscheidungen DEC-023–G

Die Entscheidungen A–G sind als DEC-023 … DEC-029 im Register geführt ([decisions/](../../decisions/README.md)). Dieser Abschnitt ist nicht mehr eigenständig normativ.

### 5.6 Treiberablauf und Startreihenfolge (normativ)

```text
drive_job(job):
 1 Requested|Planned|Gating → publish_gate → mask_layers (Fehler ⇒ unmasked, Retry) → Gated
 2 Quarantined              → return Quarantined         (nur der Kernel-Zustand zählt)
 3 Gated|KeysDestroying|Failed|Purging:
      kernel.begin_purge(id)                               (NCH-04)
      EIN Tick: nächster fälliger Layer (Text → Graph → Vektor), sonst Store, sonst Checkpoint
      record_layer / StoreProgress                         → return Progress
 4 alle erledigt → Verifying: Zeugen sammeln
      Rest > 0 → fail(layer, Retryable)  (Kernel verwirft Layer-Cursor)
      sonst    → seal
 5 Sealed → complete → Observer(Completed)
Jeder Fehler: fail(...) auswerten (Quarantined | Failed | Err), nie verwerfen.
```

**Fehler- und Quarantäneregeln.** Eine Schwelle (`StoreErasureConfig.quarantine_after_attempts`, Default 10, neues Feld); `fail` erreicht sie ⇒ `Quarantined{layer}` (bei `layer=None`: `"job"`). `Ok(Quarantined)` ⇒ `DriveOutcome::Quarantined`; `Ok(Failed)` ⇒ `Retry(backoff)`; `Err(JournalPoisoned)` und jeder andere `Err` ⇒ `Poisoned` + `error!`, Gate bleibt. `Failed→Failed` bleibt verboten (Treiber ruft vorher `begin_purge`).

**Layer-Pflichten.** Jede `ErasureLayer::purge` ist idempotent (Neustart ab Cursor `None`, `CONF-LAYER-IDEM-1`); jede Trefferliste wird vor Rückgabe über `ReadGate` gefiltert, unabhängig von `on_gate` (C8, `CONF-LAYER-READ-1`); `on_gate` ist Beschleunigung, nicht Sicherheitsgrenze. Lesepfade liefern `NotReady`, bis Kernel offen, alle Layer registriert und `mask_layers` für alle offenen Jobs erfolgreich war.

**Zeugen.** `LayerScanner::scan`: nicht lesbare Einheit ⇒ `Err(ScanFailed)` ⇒ `Retryable` am Layer, nie `remaining = 0`. WAL: aktives WAL, `pending_sealed_wals`, jedes `wal-*.log`; verschlüsselt ⇒ Technik `Structural`. `NotMeasured` senkt die Garantie (I-6), blockiert `Sealed` nicht, wenn `required_layers` erfüllt sind.

**Observer.** Idempotent, auf `TaskTracker`, `stop()` wartet bis `shutdown_grace`; beim Start erhält jeder offene Job ab `Gated` erneut `ObservedPhase::Gated`. Zustellfehler zählen (`observer_failures`), blockieren nur *Regulated* mit `required_observers`.

**Planung.** Ein Tick je Job und Pass, `cfg.max_jobs_per_pass`, SLA-gefährdete Jobs (≥ 80 %) zuerst, dann ältestes `first_seen`; Leerlauf-CPU 0. SLA-Überschreitung ⇒ `error!` und Laufzeitfeld `sla_breached_at` (kein Journal-Formatwechsel).

**Startreihenfolge (ersetzt `00` §5, Satz 1).**

```text
1 ErasureRootProvider.root()        fehlt Wurzel bei vorhandenem Journal/Ledger ⇒ Start verweigert
2 StoreErasureKernel::open_early    Journal, Ledger, Pending-Delete, Gate fail-closed
3 LsmStorage-Konstruktor            Replay-Filter und Gate VOR WAL-Replay (FND-ERA-13)
4 Layer registrieren                Text → Graph → Vektor → Checkpoint
5 mask_layers + Observer-Replay     alle offenen Jobs
6 Lesepfade frei                    NotReady endet
7 Worker starten
```

### 5.7 Datenort-Matrix (Prüfmaßstab für „lückenlos“)

Eine Zeile ist erst **geschlossen**, wenn G1, G3, Zeuge und Crash-Test vorhanden sind. `purged = true` setzt Zeilen 1–16 geschlossen voraus; 17–20 sind „verhindert“ oder in `ErasureStatus.exceptions` ausgewiesen.

| # | Ort | Lücke am HEAD |
| --- | --- | --- |
| 1 | Commit-Pfad (Group-Commit in flight) | Gate in `prepare_commit_ops` **und** vor `wal.append_batch` (FND-ERA-01); Test `TST-STORE-ROT-1` Pflicht |
| 2 | WAL aktiv | Zeuge defekt (FND-ERA-51) |
| 3 | WAL versiegelt / `pending_sealed_wals` | Zeuge sieht es nicht (FND-ERA-51) |
| 10 | Ledger | FND-ERA-33 |
| 11 | Text-Index (`i:`, `plb:`, `resident_index`, `meta:stats`) | nicht verdrahtet (FND-ERA-48) |
| 13 | Graph (`__graph:entity/edge/community`, tenantweit FND-ERA-38) | **Layer fehlt (S1)**, Bereinigung über Provenienz |
| 14 | Checkpoints, Hardlink-Klone, Orphans | **Layer fehlt (S1)**, FND-ERA-54 |
| 15 | ~~KV-Cache / Salt-Tresor~~ | **entfällt als Datenort** (KV-Cache-Subsystem entfernt, DEC-039); Stufe 2 bleibt Entwurf |
| 17 | Logs, Traces, Metriken | nicht entfernbar ⇒ **verhindern** (G-3, FND-ERA-59) |
| 19 | Prozessspeicher (Heap, Swap, Core-Dumps) | dauerhafte Garantiegrenze, in Doku und Ledger-Scope-Text |
| 20 | FS-Snapshots, Backups, SSD-Wear-Leveling | `exceptions += OutOfScopeExternalCopies`; nur Stufe 2 wirkt |
