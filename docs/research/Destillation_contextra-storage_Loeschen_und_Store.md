# Destillation: Relevante Ideen zum Löschen und Store aus `docs/contextra-storage/`

> **Status:** Informativ (Rang 7, Referenzmaterial). **Nicht normativ.** Verbindlich sind [`docs/SPEC.md`](../SPEC.md) (v10.2), [`docs/SPEC-IMPL-8R.md`](../SPEC-IMPL-8R.md), [`docs/SPEC-IMPL-DR1.md`](../SPEC-IMPL-DR1.md) und [`docs/SPEC-IMPL-DR2.md`](../SPEC-IMPL-DR2.md).
>
> **Quelle (nach Destillation entfernt):** fünf Dokumente aus dem früheren Ordner `docs/contextra-storage/` (Stand Nov 2026):
> - `SPEC(20).md` (`contextra-storage` R9.1)
> - `SPEC-ECOSYSTEM-R10.md`
> - `SPEC-OEKOSYSTEM-R11.md`
> - `contextra-store-storage-migration.md`
> - `ACTA-SPEC-FINAL.md` (Acta v2.0)

---

## 1. Abgleich mit `SPEC-IMPL-DR1.md` und `SPEC-IMPL-DR2.md`

### Bereits in `DR1` / `DR2` geplant
- `keys/subjects.kdb` (2 × 65.536 B Ping-Pong, 3-Phasen-Epochen-Rotation, `Hold-DEK` für `LegalHold`, Alt-Slot-Zeroing erst nach verifiziertem aktivem Slot).
- `DeletionProofV4` (270 B kanonisches TLV, `ed25519-dalek = "=3.0.0"`, `verify_strict`, `GUARANTEE_HW_ROOT_BACKED`, `ErasureException` u. a. mit `LegalHold` und `NotMeasured`).
- `EraseStage` (`Retired → Gated → Restricted / CryptoErased → Purging / ErasePending → Purged`).
- `FADE`-SST-Compaction (`subject_bloom`), zweistufiges `verify-erased` und `scrub.rs` (`INV-SCRUB-1`).
- `fsyncgate` + `reload_cold()` + WAL-Tail-Rewrite nach `fsync`-Fehler vor dem ersten neuen Commit.
- Ehrliche Löschgrenze in `DR1 §1.3`: `CRYPTO_ERASED` ohne `HW_ROOT_BACKED` darf auf SSD/CoW/Journal keine physische Vernichtung behaupten.

### **Nicht** in `DR1` / `DR2` geplant (0 Treffer im Suchabgleich)
Folgende Bausteine aus `docs/contextra-storage/` sind in `DR1`/`DR2` **nicht** enthalten und stellen den eigentlichen Mehrwert dieser Destillation dar:
- `KeyAssurance` & `KeysInBackups` (Statuscaps `WeakKeyAssurance`, `BoundedBackupKeys{until}`)
- `MeasureKind` (`Complete`, `Sample{n,N}`, `Declared`, `NotMeasured`, `NotImplemented`)
- `HostProbe` (Swap, Core-Dumps, `RLIMIT_MEMLOCK`, FS-Typ, `device_ids`)
- `EraseIntent` auf `Poisoned`-Handle über getrenntes Ledger (`ErasePending`, Neustart-Roll-forward)
- `tomb_epoch` / `BackupBeyondHorizon` (epochengebundene HMAC-Tomb-IDs + Backup-Horizont)
- `LedgerSameDevice` (Prüfung, dass Ledger nicht auf demselben Gerät wie die Daten liegt)
- `Derived<T>` mit nicht-leerer `Lineage` (Typzwang in Ring 3/4)
- `ClockUncertain` (Fail-Closed-Sperre für Fristen/Holds bei unplausiblem Uhrsprung)
- `FourEyes`-Freigabe für `Restriction::Lift` / `LegalHold`
- `ShadowSafe` / `BlockPruner` (Erweiterungsvertrag für Block-Skipping)

---

## 2. Destillierte Ideen zum **Löschen & Compliance**

### 2.1 Schlüssel-Zusicherung und Statuscaps (`R9.1 §9.4`, `E-77`)
- `KeyProviderInfo { destroy: DestroyMode, keys_in_backups: KeysInBackups, assurance: KeyAssurance }`:
  - `DestroyMode`: `Immediate | Scheduled { max_delay }` (`Disabled` ≠ `Absent`; erst `Absent` schließt Crypto-Erase ab).
  - `KeysInBackups`: `No | Bounded { until } | Yes` (`Yes` blockiert `Cryptographic`; `Bounded` begrenzt Status auf `CompleteWithResidual` bis `until`).
  - `KeyAssurance`: `Hardware | Kms | FilePassphrase` (`FilePassphrase` erlaubt kein `Complete`, nur `CompleteWithResidual{WeakKeyAssurance}`; in Produktion Warnung/Ablehnung ohne explizites Ack).
- **Vier getrennte Schlüsselzustände (`E-56`):** `KeyUnavailable` (retry), `KeyDisabled` (KMS-Karenz → `Blocked`), `KeyLost` (ohne Löschnachweis → Alarm/Quarantäne, nie als gelöscht werten), `KeyDestroyed/Absent` (einziger gültiger Nachweis).

### 2.2 Löschauftrag auf vergiftetem Handle (`R9.1 §9.5.2`, `E-75`)
- Wenn der Daten-/WAL-Handle `Poisoned` ist, muss die Löschpflicht dennoch aufnehmbar bleiben:
  1. Kanonisches `EraseIntent { origin: Poisoned, … }` ins **getrennte** Ledger schreiben (eigener Handle, eigene Failure Domain).
  2. Im RAM sofort `pending_erase` setzen → alle Reads liefern `ErasePending` (nie Daten, nie „leer“).
  3. **Kein** `KeyDestroy` oder Purge auf dem vergifteten Handle vor einem durablen Gate (`INV-ERA-3`).
  4. Beim Neustart erst `Indeterminate`-Changes auflösen, dann offene `EraseIntent`s vor Nutzerzugriff idempotent in Gates überführen.
  5. Wenn auch das Ledger defekt ist: ehrlich `Err(Poisoned { intent: NotRecorded })`.

### 2.3 Messarten & Positivkontrolle (`R9.1 §13.2.1`, `E-80`; `Acta §8.5`)
- Jede Prüfung im Löschbeleg trägt eine explizite `MeasureKind`:
  - `Complete` (Vollprüfung), `Sample { n, N }`, `Declared` (vom Betreiber erklärt, nicht prüfbar), `NotMeasured`, `NotImplemented`.
- **Regel (`INV-VER-1`):** Kein `Complete`-Beleg, wenn eine Pflichtmessung nicht `Complete` ist.
- **Canary-Positivkontrolle (`Acta §8.5`):** Synthetischen Canary-Datensatz durch dieselben Pfade (Ingest, Index, Cache, Vault) jagen; trifft die Löschprüfung den Canary nicht, ist der Lauf `Invalid` (nicht „0 Treffer = sauber“). Für den Vault: vor Schlüsselvernichtung einen Test-Umschlag unter dem echten Zielschlüssel anlegen; nach Vernichtung muss `open` mit `Erased`/`DecryptionFailed` scheitern.

### 2.4 Backup-Horizont & `tomb_epoch` (`R9.1 §9.7, §10.4`, `K-31`, `E-74`, `E-81`)
- **Problem:** Dauerhaft auflösbare HMAC-`tomb_id`s im Löschledger bleiben linkbare Pseudonyme; vorzeitiges Verwerfen erlaubt die Wiederbelebung gelöschter Daten aus alten Backups.
- **Lösung:** `tomb_id = HMAC(tomb_key(tomb_epoch), domain || instance_id || id)` — `tomb_key` liegt im Provider, nie in `KEYS` oder Backups. Nach Ablauf des `backup_horizon` (bei verifizierter Uhr) darf eine geschlossene Epoche retired werden: `restore_floor` anheben → `retire_tomb_epoch` (`Absent`) → Restore lehnt Backups mit `mark.erase_epoch < restore_floor` hart mit `BackupBeyondHorizon` ab. Die HMAC-Kettenprüfung des Ledgers bleibt davon unabhängig.
- **Failure-Domain-Trennung (`K-22`, `E-81`):** `ledger_dir` auf demselben Gerät wie `data_dir` in Produktion mit `LedgerSameDevice` beanstanden (außer explizit bestätigt → Restrisiko im Beleg).

### 2.5 Restexposition & `HostProbe` (`R9.1 §3.2, §9.9`, `E-78`)
- Optionaler Diagnose-Adapter `HostProbe -> HostReport { swap, core_dumps, memlock_limit, fs_kind, device_ids }`; nie Korrektheitsquelle. Unbekannte Werte erscheinen im Beleg ehrlich als `Declared`.
- Feste Restexpositions-Klassen: Prozessspeicher/Swap/Core-Dumps, FS-Journal/CoW/FTL, KMS-Karenz, Schlüssel-Backups (`KeysInBackups`), `FilePassphrase`-Zusicherung, Metadaten-Linkbarkeit, Rollback-Fenster, Ledger auf gleichem Gerät, unregistrierte obere Caches/Logs.

### 2.6 Mehrbetroffene Dokumente & Aufbewahrung (`Acta §8.4, §8.9`, `R9.1 §9.6`)
- **Drei saubere Modi bei Mehrbetroffenen:** `DeleteAll` (Standard, wenn kein Konflikt), `RedactSplit` (geschwärzte neue Version ohne `s`, alte durchläuft Löschung), `RestrictShared` (neue Version unter verbleibenden Schlüsseln, `Restricted`, Ableitungen entfernt). Kein automatisches `DeleteAll` bei Review-Fristablauf.
- **`Restriction` / `LegalHold`:** Sperrvermerk mit Pflichtgrund und `LiftPolicy` (`OwnerOrAdmin` oder `FourEyes`). Ablauf eines Vermerks löst **nie** automatisch eine Löschung aus.
- **`Derived<T>` mit nicht-leerer `Lineage` (`Acta §5.2`):** Typzwang in Ring 3/4, damit keine abgeleitete Index-/Cache-Struktur ohne Herkunftsbezug konstruiert werden kann.
- **Nachlauf (Art. 19 DSGVO, `Acta §8.6`):** `Outbox` mit `DisclosureLog` für Empfänger-Benachrichtigungen (`Delivered | Impossible | Expired`), erst danach `ScopeKey` vernichten; separates inhaltsfreies Kopienregister.
- **Zeitfehler (`R9.1 AN-09, E-64`):** UTC-Rücksprung klemmen; Sprung `> max_clock_skew` friert Frist-/Hold-Übergänge fail-closed ein (`ClockUncertain`).

---

## 3. Destillierte Ideen zum **Store & Betrieb**

1. **Positionsunabhängiges Siegel / AAD (`R9.1 §5.2`, `E-58`):** AEAD-AAD bindet nur `(instance_id, space_id, cluster_id, key_epoch, record_uid)` — **nie** Dateiname, `file_id` oder Offset. Dadurch können unbetroffene Ciphertexte bei Purge/Umlagerung ohne Entschlüsselung roh kopiert werden. (In `8R`/`9S` analog über `store_id`-only-`X` und `key_box` umgesetzt.)
2. **Drei-Stufen-Purge-Zustandsautomat (`R9.1 §9.5.1`, `E-67`):** `files_remove` verschiebt die Datei im selben atomaren Edit in einen persistenten Graveyard; `unlink` + `sync_dir` laufen erst nach Reader-Drain; erst `unlink_ack` räumt den Graveyard aus. Recovery setzt idempotent fort, auch wenn der Crash zwischen `unlink` und `unlink_ack` lag.
3. **Geschützte Purge-Scratch-Reserve (`R9.1 §6.6`, `E-63`):** Physischer Rewrite reserviert `>= 2 × max_file_bytes` außerhalb normaler Schreib-Admission, sodass Purge auch bei `ENOSPC` läuft. Auf CoW-/Quota-FS ohne echte Vorallokationsgarantie wird diese Zusage fail-closed nicht behauptet.
4. **Read-only `RestoreQuarantine` (`R9.1 §10.3`, `Acta §8.8`):** Beim Restore bleiben alle Nutzer-Reads gesperrt, bis Ledger-Kette, Ankerstand und externes Fencing geprüft sind und alle Lösch-Intents scope-genau replayt wurden. Ein fehlender Schlüssel/Anker darf **nie** als „gelöscht“ ausgelegt werden.
5. **Amortisierte Löschung / Huckepack-Purge (`R9.1 §9.5`, `K-36`):** Normale Compaction lässt bereits gelöschte Einträge ohne Zusatz-I/O weg; erzwungener Purge bündelt je Datei (≥ N gelöschte oder Frist zu 70 % verbraucht, max. 1 Rewrite je Fenster). `Sealed`-Purge darf niedriger priorisiert laufen als `Plain`-Purge.
6. **Extension-Vertrag `BlockPruner` (`R9.1 §12.2`, `K-29`, `E-79`):** Zeit-/Aggregat-Pruning in Blöcken gehört nicht in das Kernformat, sondern in einen Erweiterungsvertrag, der nur bei ausdrücklich deklarierter Schattenfreiheit (`ShadowSafe`) greifen darf (verhindert stille MVCC-Verdeckungsfehler).
7. **Schnittstellen-Befunde aus `contextra-store-storage-migration.md`:**
   - Ein früherer Neubau-Pfad scheiterte an fehlender Lese-/Schreib-API (`G-01`), SSI-Ersatz (`G-02`), WASM-`MergeOperator` (`G-03`) und unbegrenzten Checkpoint-Pins vs. 10-min-View-Lease (`G-04`).
   - `rollback_to_tx` / `DurabilityMode::WalNoHmac` sind semantisch problematische Altlasten (in `8R` bewusst bereinigt).
   - Handkodierte Plattenformate ohne `serde`/`bincode` (`Acta §5.1`) und lückenlose Golden-/Fuzz-Tests für jeden Decoder.

---

## 4. Bewusst **nicht** übernommen (Widerspruch zu `SPEC.md` / `8R`)

- **Clusterlokale Branches / „Git für RAG“ im KV-Kern** (`R9.1 §8`, `Acta §6`): zu komplex für `8R`-Budget (`<= 30k Prod-LoC`).
- **XChaCha20-Poly1305 statt AES-256-GCM-SIV & BLAKE3-Verbot im Store** (`R9.1`, `R11`): bricht bestehenden `contextra-crypto`-Stack ohne Sicherheitsgewinn.
- **Multi-Tenant in einer Instanz + Cohort-KEK** (`R9.1 §9.4`): widerspricht `SPEC §4.2` (1 Mandant = 1 `data_dir`).
- **Neuer Speicherkern `contextra-storage` als Ersatz für `contextra-store`**: durch `D-211` (`O7 — Single-Truth-8R`) abgelöst.
- **Crate-Konsolidierung `17 → 7` (`R11`)**: überholt durch `capabilities.toml` und den aktuellen Workspace.
