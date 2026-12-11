<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-checkpoint`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-checkpoint` (`crates/contextra-checkpoint`) |
| Ring/Klasse | 1 / B |
| Disposition | umbauen (`D-137`) |
| Stand | 11.12.2026, `HEAD fefea00` |
| Messbasis | `cargo test -p contextra-checkpoint --locked`: 131 bestanden (Rust **1.97.0**; 1.89.0 nicht ladbar) |
| Entscheidungen | D-109, D-137, D-92, D-93 |
| Befunde | CK-1…CK-7; `W-73`, `W-90`; Wurzel `RF-5`, `RP-1`, `RP-2`, `RP-8`, P7.5 |
| SPEC | §6.7, §9.4, §4 R-3, R-4 |

## 2. Zweck und Abgrenzung

**Soll:** Sicherung und Wiederherstellung eines Stores: Kopie der unveränderlichen Dateien plus WAL-Präfix bis zu einer `CommitSeq`; die Wiederherstellung öffnet wie ein Start.

**Nicht Aufgabe:** Hardlink-Klone, eigene `fsync`-Aufrufe, Kopie der Quarantäne, logisches Zurückrollen einzelner Transaktionen.

## 3. Ist-Stand

5 435 Zeilen in `src/` (davon `store/tests.rs` 937 eingebunden; die nicht eingebundenen Duplikate sind seit Schritt 1 gelöscht), 101 `pub fn`.

**Das Crate ist heute keine Sicherung.** Es verwaltet logische Checkpoints (Pin einer Sequenz plus Metadaten im KV) und will zu ihnen zurückrollen. Außerhalb des Crates gibt es keinen Aufrufer; die Kante der Engine ist ungenutzt.

| ID | Sev | Befund | Beleg |
| --- | --- | --- | --- |
| CK-1 | P0 | **Zurückrollen funktioniert auf dem echten Store nicht.** `LsmStorage::rollback_to_tx` liefert für jedes Ziel unter der aktuellen `CommitSeq` einen Fehler (append-only `MFW5`). Der Pfad in `store.rs:806` und die Waisen-Wiederherstellung (`:918`) können nur gegen Attrappen gelingen. | `store/src/lsm/ops/maintenance.rs:15–23` |
| CK-2 | P1 | Produktionscode legt `{namespace}_orphaned_checkpoints.json` **relativ zum Arbeitsverzeichnis** an; der Namespace geht ungeprüft in den Pfad. Der Testlauf hinterlässt 13 solche Dateien im Crate-Ordner (nur durch `.gitignore` unsichtbar). | `store.rs:288, 312, 350`; `guard.rs:178, 305` |
| CK-3 | P1 | Statusdateien werden mit `std::fs::write` geschrieben (nicht atomar, nicht dauerhaft, R-4); die globale Variante liegt unter `temp_dir()`. | `orphan.rs:89, 251, 425` |
| CK-4 | P1 | `hardlink_cloner.rs` (688 Zeilen) klont nur SSTs per Hardlink mit eigenem `sync_all`: kein Manifest, kein WAL, keine Segmente, kein `keys.hdr`. Das Ergebnis ist kein öffnbarer Store (aus dem Funktionsumfang abgeleitet, nicht ausgeführt). | `hardlink_cloner.rs`, `store.rs:947` |
| CK-5 | P2 | Metadaten werden über `put`/`commit` des Altpfads geschrieben; blockiert `RP-9`. | `store.rs:228` |
| CK-6 | P2 | Veraltete globale Orphan-API wird weiter exportiert; `clear_orphaned_checkpoint` ist ein leerer Stub. | `lib.rs`, `orphan.rs:631` |
| CK-7 | ~~P3~~ erledigt | Verwaiste Testdateien gelöscht (Duplikate der eingebetteten Tests), `bytes` nur noch dev. | Schritt 1 |

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel |
| --- | --- | --- |
| intern | `types`, `ports` | `types`, `ports`, `sys` |
| extern | `bytes`, `tokio`, `tracing`, `serde`, `serde_json`, `parking_lot`, `blake3` | ohne `bytes`, ohne `parking_lot`, falls nach dem Rückbau ungenutzt |
| Nutzer | `engine` (nur Manifest) | Fassade/CLI für `backup` und `restore` |

`checkpoint` ist Ring 1 und darf `store` nicht kennen. Die Dateiliste und die Lease kommen deshalb über einen Port.

## 5. Zielarchitektur

```rust
// in contextra-ports
pub trait BackupSource: Send + Sync {
    /// Friert eine konsistente Dateimenge ein; solange die Lease lebt, löscht der Store keine davon.
    fn begin_backup(&self) -> BoxFuture<'_, Result<BackupSet>>;
}
pub struct BackupSet { pub seq: CommitSeq, pub store_format: u32,
                       pub files: Vec<BackupFile>, pub lease: Box<dyn Send> }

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

| Nr. | Wurzel | Schritt | Test zuerst | Fertig, wenn | Größe |
| --- | --- | --- | --- | --- | --- |
| 1 | RP-2, RP-1 | ✅ erledigt 11.12.2026 | – | – | S |
| 2 | P7.5 | CK-2, CK-3: sofort keine CWD-Pfade mehr (Pfad wird Pflichtargument); entfällt ganz, wenn Schritt 3 direkt folgt | `no_file_in_cwd` | Testlauf hinterlässt nichts | S |
| 3 | P7.5 | CK-1, CK-6: logisches Zurückrollen, `CheckpointGuard`, Orphan-Registry löschen (Entscheidungs-ID im Fehlerinventar nennen) | `rollback_to_tx_is_unsupported` als Beleg im Store | `src` ohne `rollback_to_tx` | L (nur Löschen) |
| 4 | `D-137` | `BackupSource` in `ports`, Implementierung im Store mit `file_leases()` | Konformanztest mit Attrappe | Port abgenommen | M |
| 5 | RP-8 (8.6) | `backup`/`restore` über `sys`, `hardlink_cloner.rs` löschen | Tests aus §7 | `SYNC_AUSNAHMEN` ohne diesen Eintrag | L |
| 6 | P1/E2E | CLI-Befehle `backup`/`restore` mit Gegenstück `contextra-cli` | `backup_restore_same_search_results` | E2E grün | M |

Voraussetzung: RF-5 vor Schritt 3. Wird „entfernen“ entschieden, bleiben nur Austragen aus `members`, `capabilities.toml` (Rückfrage) und Engine-Manifest.

## 11. Teststrategie

Crash-Tests mit `testkit::CrashVfs`, Roundtrip gegen den **echten** `LsmStorage` (nicht gegen Attrappen: genau das hat CK-1 verdeckt), verschlüsselter Store, laufende Schreiblast während der Sicherung.

## 12. Gates und Messungen

| Gate | Schwelle | Status |
| --- | --- | --- |
| Tests | grün | 131/131 gegen Attrappen |
| Sicherung/Wiederherstellung gegen echten Store | grün | existiert nicht |
| Eigener `sync_all` | 0 | `hardlink_cloner.rs` |
| `pub fn` | ≤ 20 | 101 |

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

### Frühere Einträge (unverändert übernommen)

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-137 |
| 09.12.2026 | `plan/store-s9` | Gegenstück `store` Schritt 9 (`F4.2`, `W-90`): `FileLeaseRegistry`/`FileLeaseGuard` in `contextra-store::file_lease` bereit (`lease_blocks_erase_as_pending` grün) | W-90, D-137 |
