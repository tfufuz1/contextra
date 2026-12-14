<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-checkpoint`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-checkpoint` (`crates/contextra-checkpoint`) |
| Ring/Klasse | 1 / B |
| Disposition | umbauen (`D-137`) |
| Stand | 11.12.2026, nach Schritt 3 |
| Messbasis | `cargo test -p contextra-checkpoint --locked`: 24 bestanden (vor Schritt 3: 131, davon 107 für den gelöschten Rückroll-Pfad) |
| Entscheidungen | D-109, D-137, D-92, D-93 |
| Befunde | CK-1…CK-7; `W-73`, `W-90`; Wurzel `RF-5`, `RP-1`, `RP-2`, `RP-8`, P7.5 |
| SPEC | §6.7, §9.4, §4 R-3, R-4 |

## 2. Zweck und Abgrenzung

**Soll:** Sicherung und Wiederherstellung eines Stores: Kopie der unveränderlichen Dateien plus WAL-Präfix bis zu einer `CommitSeq`; die Wiederherstellung öffnet wie ein Start.

**Nicht Aufgabe:** Hardlink-Klone, eigene `fsync`-Aufrufe, Kopie der Quarantäne, logisches Zurückrollen einzelner Transaktionen.

## 3. Ist-Stand

1115 Zeilen in `src/`, 5 `pub fn` (vor Schritt 3: 5 435 Zeilen, 101 `pub fn`).

**Das Crate ist noch keine Sicherung.** Seit Schritt 3 (RF-5: behalten, umbauen) ist das logische Zurückrollen gelöscht; übrig sind `CheckpointManifest`/`CheckpointMeta` und der Hardlink-Klon (CK-4) bis Schritt 5. Außerhalb des Crates gibt es keinen Aufrufer; die Kante der Engine ist ungenutzt.

| ID | Sev | Befund | Beleg |
| --- | --- | --- | --- |
| CK-1 | ~~P0~~ erledigt (Schritt 3) | **Zurückrollen funktioniert auf dem echten Store nicht.** `LsmStorage::rollback_to_tx` liefert für jedes Ziel unter der aktuellen `CommitSeq` einen Fehler (append-only `MFW5`). Der Pfad in `store.rs:806` und die Waisen-Wiederherstellung (`:918`) können nur gegen Attrappen gelingen. | `store/src/lsm/ops/maintenance.rs:15–23` |
| CK-2 | ~~P1~~ erledigt (Schritt 3) | Produktionscode legt `{namespace}_orphaned_checkpoints.json` **relativ zum Arbeitsverzeichnis** an; der Namespace geht ungeprüft in den Pfad. Der Testlauf hinterlässt 13 solche Dateien im Crate-Ordner (nur durch `.gitignore` unsichtbar). | `store.rs:288, 312, 350`; `guard.rs:178, 305` |
| CK-3 | ~~P1~~ erledigt (Schritt 3) | Statusdateien werden mit `std::fs::write` geschrieben (nicht atomar, nicht dauerhaft, R-4); die globale Variante liegt unter `temp_dir()`. | `orphan.rs:89, 251, 425` |
| CK-4 | P1 | `hardlink_cloner.rs` (688 Zeilen) klont nur SSTs per Hardlink mit eigenem `sync_all`: kein Manifest, kein WAL, keine Segmente, kein `keys.hdr`. Das Ergebnis ist kein öffnbarer Store (aus dem Funktionsumfang abgeleitet, nicht ausgeführt). | `hardlink_cloner.rs`, `store.rs:947` |
| CK-5 | ~~P2~~ entfallen (Schritt 3) | Metadaten werden über `put`/`commit` des Altpfads geschrieben; blockiert `RP-9`. | `store.rs:228` |
| CK-6 | ~~P2~~ erledigt (Schritt 3) | Veraltete globale Orphan-API wird weiter exportiert; `clear_orphaned_checkpoint` ist ein leerer Stub. | `lib.rs`, `orphan.rs:631` |
| CK-7 | ~~P3~~ erledigt | Verwaiste Testdateien gelöscht (Duplikate der eingebetteten Tests), `bytes` nur noch dev. | Schritt 1 |

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel |
| --- | --- | --- |
| intern | `types`, `ports` | `types`, `ports`, `sys` |
| extern | `tokio`, `tracing`, `serde`, `serde_json`, `blake3` (`bytes`, `parking_lot` entfernt) | ohne `bytes`, ohne `parking_lot`, falls nach dem Rückbau ungenutzt |
| Nutzer | `engine` (nur Manifest) | Fassade/CLI für `backup` und `restore` |

`checkpoint` ist Ring 1 und darf `store` nicht kennen. Die Dateiliste und die Lease kommen deshalb über einen Port.

## 5. Zielarchitektur

```rust
// in contextra-ports
pub trait BackupSource: Send + Sync {
    /// Friert eine konsistente Dateimenge ein; solange die Lease lebt, löscht der Store keine davon.
    fn begin_backup(&self) -> Result<BackupSet>; // synchron (Port-Regel 1, D-72)
}
pub struct BackupSet { pub seq: CommitSeq, pub store_format: u32,
                       pub files: Vec<BackupFile>, pub lease: BackupLease }

// in contextra-checkpoint
pub async fn backup(src: &dyn BackupSource, target: &Path) -> Result<BackupReport>;
pub async fn restore(source: &Path, data_dir: &Path) -> Result<()>;
```

Ablauf `backup`: Lease nehmen, in `target.tmp` kopieren (`sys`), je Datei BLAKE3, Manifest zuletzt, `sync_dir`, umbenennen. `restore`: in ein Nachbarverzeichnis kopieren und prüfen, dann atomar tauschen. Ein WAL-Segment wird bis zur Bytegrenze von `seq` kopiert.

**Produktentscheidung vorab (RF-5):** behalten und so bauen, oder entfernen. Empfehlung der Wurzel: behalten. Ergänzung aus CK-1: In beiden Fällen entfällt das logische Zurückrollen sofort; es kann nie funktionieren.

## 6. Datenformate und Persistenz

`BackupManifest` (JSON mit Versionsfeld, `store_format`, `commit_seq`, Dateiliste mit Länge und BLAKE3). Fremdes `store_format` ⇒ `UnsupportedStoreVersion`. Die heutigen KV-Schlüssel `{ns}:checkpoint:*` und die JSON-Statusdateien entfallen ohne Migration (`D-92`).

## 7. Fehlerverhalten

| Fall | Soll | Test |
| --- | --- | --- |
| EIO/ENOSPC beim Kopieren | Abbruch, Temp entfernt, Quelle unberührt | `backup_enospc_leaves_no_target` |
| Absturz während `restore` | altes oder neues Verzeichnis, nie Mischung | `restore_crash_never_mixes` |
| Prüfsumme falsch | `Err`, Ziel unberührt | `restore_rejects_flipped_byte` |
| Ziel nicht leer | `Err(InvalidInput)` ohne `--force` der Aufrufschicht | `restore_refuses_nonempty` |
| Abbruch der Future | Lease fällt, Temp bleibt und wird beim nächsten Lauf entfernt | `cancelled_backup_releases_lease` |

## 8. Invarianten und Garantiegrenzen

1. **I-CKP-1** Jede Datei stimmt mit dem Manifest überein.
2. **I-CKP-2** `restore` ändert das Ziel atomar.
3. **I-CKP-3** Keine Quarantäne-Datei in der Sicherung.
4. **I-CKP-4** Während einer Sicherung meldet `erase` `Pending { blocker: Lease }`, nie `Sealed`.
5. **I-CKP-5** Kein Pfad wird aus Eingaben relativ zum Arbeitsverzeichnis gebildet.

Garantiegrenze: Kopien außerhalb des Datenverzeichnisses erfasst `erase` nicht.

## 9. Öffentliche API

`backup`, `restore`, `BackupReport`, `BackupManifest`. Ziel ≤ 20 `pub fn`.

## 10. Umsetzungsschritte

### Vorrang: Rev. 14 (Produktspezifikation, 13.12.2026)

Diese Schritte gehen den übrigen Schritten in §10 vor (`D-168`, SPEC §11). Test zuerst. Offen ist, was nicht als erledigt markiert ist.

- **Phase 0.** `D-165`: weder bauen noch vermarkten, Reifegrad alpha. Schritte 4–6 ruhen. **Erledigt 13.12.2026.**
- **Phase 4.** Vor G-DEL prüfen und per Test belegen, dass keine Checkpoint-Kopien gelöschter Inhalte entstehen.

| Nr. | Wurzel | Schritt | Test zuerst | Fertig, wenn | Größe |
| --- | --- | --- | --- | --- | --- |
| 1 | RP-2, RP-1 | ✅ erledigt 11.12.2026 | – | – | S |
| 2 | P7.5 | ✅ entfallen, Schritt 3 folgte direkt (Testlauf hinterlässt keine Datei mehr) | – | – | S |
| 3 | P7.5 | ✅ erledigt 11.12.2026 (RF-5 im Fehlerinventar; Beleg `store` `test_rollback_to_tx_rejects_past_commit_seq_on_append_only_mfw5`) | – | – | L |
| 4 | `D-137` | ◐ Port `BackupSource` in `ports` fertig (Konformanztest `testkit/tests/backup_source_contract.rs` grün); offen: Implementierung im Store mit `file_leases()` | Konformanztest mit Attrappe | Port abgenommen | M |
| 5 | RP-8 (8.6) | `backup`/`restore` über `sys`, `hardlink_cloner.rs` löschen | Tests aus §7 | `SYNC_AUSNAHMEN` ohne diesen Eintrag | L |
| 6 | P1/E2E | CLI-Befehle `backup`/`restore` mit Gegenstück `contextra-cli` | `backup_restore_same_search_results` | E2E grün | M |

RF-5 ist entschieden: behalten und umbauen (11.12.2026).

## 11. Teststrategie

Crash-Tests mit `testkit::CrashVfs`, Roundtrip gegen den **echten** `LsmStorage` (nicht gegen Attrappen: genau das hat CK-1 verdeckt), verschlüsselter Store, laufende Schreiblast während der Sicherung.

## 12. Gates und Messungen

| Gate | Schwelle | Status |
| --- | --- | --- |
| Tests | grün | 24/24 |
| Sicherung/Wiederherstellung gegen echten Store | grün | existiert nicht |
| Eigener `sync_all` | 0 | `hardlink_cloner.rs` |
| `pub fn` | ≤ 20 | 5 |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| Löschen entfernt eine erwartete Funktion | Produktlücke | sie funktioniert heute nicht (CK-1); Entscheidung dokumentieren |
| Lange Sicherung hält `erase` offen | `Pending` | Abbruch möglich, `doctor` zeigt die Lease |
| WAL-Präfix falsch geschnitten | Sicherung nicht öffnbar | `restore` öffnet zur Prüfung in Temp, bevor getauscht wird |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-store` | `BackupSource`, Leases, Rückbau Schreib-API | `crates/contextra-store/PLAN.md` §14 |
| `contextra-ports` | neuer Port (Schritt 4) | `crates/contextra-ports/PLAN.md` §14 |
| `contextra-sys` | Durable-Kopie (Schritt 5) | `crates/contextra-sys/PLAN.md` §14 |
| `contextra-engine` | ungenutzte Kante entfernen | `crates/contextra-engine/PLAN.md` §14 |
| `contextra-cli` | Befehle (Schritt 6) | `crates/contextra-cli/PLAN.md` §14 |
| `contextra-testkit` | `CrashVfs`; eigene Attrappen entfallen (`RP-6a`) | `crates/contextra-testkit/PLAN.md` §14 |

## 15. Änderungsprotokoll

- 2026-12-11: Neufassung nach Wurzel-PLAN Rev. 2. Befunde CK-1…CK-7; Zielbild auf echte Sicherung über einen Port umgestellt, logisches Zurückrollen entfällt.

- 2026-12-11: Schritt 1 (CK-7): `src/{guard,meta,orphan}/tests.rs` gelöscht (Testnamen deckungsgleich mit den eingebetteten Modulen), `bytes` nach `dev-dependencies`. 131/131 grün.

- 2026-12-11: Schritte 2+3 (CK-1, CK-2, CK-3, CK-5, CK-6): RF-5 „behalten, umbauen“ entschieden. `store.rs`, `guard.rs`, `orphan.rs`, `StateCheckpoint`, 12 Testdateien, Bench und Beispiel gelöscht; `parking_lot`, `criterion` entfernt. README/API.md neu. 24/24 grün, keine Datei im Arbeitsverzeichnis.

### Frühere Einträge (unverändert übernommen)

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-137 |
| 09.12.2026 | `plan/store-s9` | Gegenstück `store` Schritt 9 (`F4.2`, `W-90`): `FileLeaseRegistry`/`FileLeaseGuard` in `contextra-store::file_lease` bereit (`lease_blocks_erase_as_pending` grün) | W-90, D-137 |
| 11.12.2026 | `HEAD` | Gegenstück ports: `BackupSource` synchron in `contextra-ports::backup`, `BackupLease` statt `Box<dyn Send>`; §5 angepasst | D-137, D-72 |
| 2026-12-13 | c66c4cdf1 | Abschnitt „Vorrang: Rev. 14“ in §10 ergänzt (`docs/PRODUKTSPEZIFIKATION.md`); nur Planänderung, kein Code. | `D-168` |
| 14.12.2026 | `61fef6414` | Partnerstand `sys` für Schritt 5: `AtomicFileWriter::commit` verweigert nach Schreibfehlern; `sync_and_publish` braucht Schreibrecht auf die Temp-Datei; `write_atomic` mit bloßem Dateinamen funktioniert; `sweep` verschont laufende Prozesse. Entfallene Exporte (`fsmeta`, `map`, `reopen_and_dup2`) waren hier nicht eingeplant. | `sys` ES-8, ES-9 |
