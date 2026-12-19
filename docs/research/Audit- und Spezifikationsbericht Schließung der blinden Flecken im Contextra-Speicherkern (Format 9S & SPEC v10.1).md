# Audit- und Spezifikationsbericht: Schließung der blinden Flecken im Contextra-Speicherkern (Format 9S & SPEC v10.1)

Die kritische Nachprüfung des Zielentwurfs `docs/Contextra-Store_Format_9S.md` (Stand 2026-12-18, Anker-Revision `40ada825f`), der Master-Spezifikation `docs/SPEC.md` (v10.1), des Entscheidungsregisters (`D-180`–`D-209`) sowie des Format-8-Quelltextes am `HEAD 6cfc1d4376f38f93abbb425d30fc238f79b7bcc1` liefert ein klares, aber differenziertes Bild: **Sieben der zehn als „0 Treffer“ eingestuften Themen (B-1, B-2, B-3, B-5, B-6, B-7, B-10) kommen im Zielentwurf punktuell bereits vor** — zum Teil unter englischen oder abweichenden Bezeichnern (`sync_dir`, `unlink`, `TornMultiSector`/`AWUPF`, `BackupSource`, „Wanduhr springt“, `.dirlock`, `IdempotencyExpired`), sodass die reine Such-Prämisse für diese Punkte entkräftet bzw. einzuschränken ist [Verifiziert]. **In der Sache bleiben jedoch alle zehn Punkte real unvollständig oder fehlerhaft spezifiziert** — drei vollständig bestätigt (B-4, B-8, B-9) und sieben teilweise bestätigt (B-1, B-2, B-3, B-5, B-6, B-7, B-10), ergänzt um **zehn über das Pflichtprogramm hinausgehende Befunde (****`Z-1`** **bis** **`Z-10`****)** [Verifiziert].

  

Besonders schwer wiegen vier bislang unbemerkte Konstruktionsfehler im Zielentwurf, die vor Welle 1 geschlossen werden müssen, weil sie sonst zu Datenverlust, DSGVO-Verstößen oder Implementierungsabbrüchen führen: Erstens indizieren `PointerTable` und `KeyRun` Dokumentschlüssel ausschließlich als pseudo-zufälligen `BLAKE3-128`-Hash (`index_key_hash`), fordern aber gleichzeitig lexikografische `ScanCursor`-Bereichsabfragen und Präfixkompression — eine logisch unvereinbare Spezifikation (`Z-10`) [Verifiziert]. Zweitens übersieht die `INV-ENOSPC-1`-Reserveformel das zweite `MAX_FILE_BYTES`-Segment für den `KeyRun` beim Löschen, wodurch `Standard` und `Regulated` bei `192 MiB` Reserve eine rechnerische Unterdeckung von `-1,2 MiB` schon im Ein-Segment-Löschschritt erleiden (`B-8`) [Verifiziert]. Drittens verletzen das undifferenzierte asynchrone Nachladen aller fünf `IndexKind`-Caches und der vom `visible_seq` entkoppelte `CommitApplier` die Sicherheitszusage `INV-CACHE-2`, solange `VisTable`, Taint und ACL nicht synchron vor dem ersten Treffer bereitstehen (`Z-9`) [Statisch geprüft]. Viertens versagt die `E-9`-Restore-Sperre (`ckpt_seq < erased_through`) bei Totalverlust des `data_dir`, weil kein unabhängiges `ErasureLedger` definiert ist (`B-5`) [Verifiziert].

  

Alle einfügefertigen Spezifikationstexte in Abschnitt 5 (`Contextra-Store_Format_9S.md`) und Abschnitt 6 (`SPEC.md`) schließen sämtliche Befunde ohne neue externe Abhängigkeiten, innerhalb des `128-MiB`-`Micro`-RAM-Budgets (`97,19 MiB ≤ 112 MiB` Zielgrenze [Verifiziert]), strikt innerhalb der Geräte-Garantiegrenze (`SPEC` §9.2) und unter voller Wahrung des Format-8-Abnahmevorrangs (`B-539`) [Soll].

  

---

## 1. Kurzfassung

Die identifizierten Befunde sind nach Schweregrad geordnet und jeweils als **Datenverlustrisiko (DV)**, **DSGVO-/EU-Compliance-Risiko (CO)** oder **Betriebs-/Leistungsrisiko (BL)** klassifiziert.

  

### Kritisch (Datenverlust- oder Compliance-Risiko)

- **`B-2`** **[CO, Teilweise]:** Ohne verbindliche `unlink` → `sync_dir`-Fehlerbehandlung, `st_nlink == 1`-Prüfung und ein ausdrückliches Signierverbot für `DeletionProofV4` vor Verzeichnis-`fsync` in `SPEC.md` §9.2 können bereits als gelöscht bestätigte Dateien nach einem Stromausfall wiederauftauchen [Verifiziert].
    
- **`B-5`** **[CO/DV, Teilweise]:** `BackupSource` und `E-9` definieren weder ein konsistentes Sicherungs- und Wiederherstellungsverfahren noch eine bei Totalverlust des `data_dir` verfügbare Quelle für `erased_through`, und schließen `Kind 4`-Caches sowie `keys/subjects.kdb` nicht normativ aus Daten-Backups aus [Verifiziert].
    
- **`B-1`** **[DV, Teilweise]:** `DurableFileWitness` deckt Checkpoints ab, lässt jedoch die vollständige Dateierzeugungs-, Aktivierungs- und `sync_dir`-Sequenz für vorab angelegte `log-`/`idx-`-Segmente, `sync_dir` nach `ckpt`-Erzeugung sowie die `fsyncgate`-Reaktion bei `sync_dir`-Fehlern unspezifiziert [Verifiziert].
    
- **`B-4`** **[DV/CO, Bestätigt]:** `PointerFlags::TOMBSTONE` besitzt keine spezifizierte Überdeckungs-, Bereichsscan-, Elisions- oder `KeyVersion`-OCC-Semantik, sodass gelöschte Schlüssel bei fehlerhafter Elision auferstehen oder Scans unbegrenzt degenerieren können [Verifiziert].
    
- **`B-8`** **[CO/BL, Bestätigt]:** Die bisherige `B_min`-Formel ignoriert den `KeyRun`-Platzbedarf beim Löschen (`-1,2 MiB` Defizit in `Standard`/`Regulated` schon im Ein-Segment-Schritt), und ohne schrittweises Löschen mit vorgelagertem `IndexCache`-Abwurf läuft `INV-ENOSPC-1` in eine `ENOSPC`-Sackgasse [Verifiziert].
    
- **`Z-10`** **[DV/BL, Verifiziert]:** `PointerTable` und `KeyRun` speichern Schlüssel als `BLAKE3-128`-Hash (`index_key_hash`), was lexikografische `ScanCursor`-Bereichsabfragen und Präfixkompression mathematisch ausschließt, solange geordnete System-/Slot-Schlüssel nicht von gehashten `doc_key`s getrennt werden [Verifiziert].
    
- **`Z-9`** **[CO/DV, Statisch geprüft]:** Das asynchrone Nachbauen aller `IndexKind`-Dateien in §6.11 und der vom `visible_seq` entkoppelte `CommitApplier` riskieren Suchtreffer ohne vollständiges `VisTable`/Taint/ACL (`INV-CACHE-2`) sowie unbereinigte `Store-DEK`-Reste in `Kind 4`-Dateien nach `CryptoErased` [Statisch geprüft].
    

### Hoch (Integritäts-, Betriebs- und Normenrisiken)

- **`B-3`** **[DV, Teilweise]:** Es fehlt ein dateiartspezifisches Torn-Write-Fehlermodell (NVMe `AWUPF`/`NAWUPF`/`NABO`, eMMC `Reliable Write`, PSOW, `fallocate`-Unwritten-Extents) sowie die Pflicht zur Record-`X`-Prüfung vor der `D-209`-Frame-Kette `K` beim Log-Replay [Verifiziert].
    
- **`B-6`** **[CO/DV, Teilweise]:** Die Verknüpfung von `boot_epoch`, `CLOCK_BOOTTIME` und `WallTrust` mit Sprungerkennung, `BootClockMap`-Layout und Dual-Fristen ohne RTC fehlt, sodass RTC-lose Edge-Geräte Löschfristen aussetzen oder verfrüht auslösen könnten [Verifiziert].
    
- **`B-7`** **[DV, Teilweise]:** `SPEC.md` und `D-207` nennen `LOCK`, während `Format_9S.md` und `contextra-sys` `.dirlock` verwenden; zudem fehlen verbindliche Regeln für `O_CLOEXEC`, Doppel-Open im selben Prozess, `dir_lock_wait` und die Ablehnung von `overlayfs` und `virtiofs` in Containern [Verifiziert].
    
- **`B-9`** **[BL, Bestätigt]:** Ohne 10-Bit-Blocked-Bloom-Filter verursacht 4-KiB-`O_DIRECT` bei kalten Punktlesen bis zu `225,3×` Leseverstärkung (`44 KiB` für 200 B) und bei Negativ-Lookups `20–40 KiB` (1,25–2,50 ms auf eMMC), obwohl sich ein Blocked-Bloom-Filter mit `61–122 KiB` RAM ohne Zusatz-Hashing aus `IndexKey` ableiten lässt [Verifiziert].
    
- **`B-10`** **[DV, Teilweise]:** `IdempotencyExpired` ist als Fehlertyp deklariert, doch fehlen die Beschränkung des Ringpuffers auf `Some(IdempotencyKey)` gegen Robotik-Burst-Verdrängung (16,4 s bei 1.000 Commits/s in `Micro`) sowie das Zustandsabgleich-Protokoll nach `DurabilityOutcomeUnknown` [Verifiziert].
    
- **`Z-1`** **[DV/CO, Verifiziert]:** Die heutige Format-8-Testsuite injiziert weder `FsyncEioCleanCache`, `TornMultiSector`, `ENOSPC`-Loopback-`erase`, `UnlinkRollbackOnCrash` noch Backup-Restore-Vetos oder RTC-lose Zeitsprünge unter Löschfristen [Verifiziert].
    
- **`Z-3`** **bis** **`Z-7`** **[Norm/Governance, Verifiziert]:** Am HEAD steht das `D-109`-Gate auf `lsm/reserve.rs:82` rot (`B-548` doppelt belegt), `INV-DELETE-2` fehlt im Register `SPEC.md` §4.2, und es bestehen sieben weitere unaufgelöste Normenwidersprüche über `D-209` §8 hinaus [Verifiziert].
    

### Mittel (Architektur- und Nachweislücken)

- **`Z-2`** **&** **`Z-8`** **[BL/Governance, Verifiziert/Statisch geprüft]:** Die `D-207`-Zusage „Records ≤ 4 KiB kreuzen keine 4-KiB-Grenze“ wird durch die 8-B-Gruppenpackung in `Format_9S.md` §6.5 gebrochen (`Z-2`), und zentrale Regeln (`R-1` `await_holding_lock`/`string_slice`, `R-3`, `R-5`, `R-7`, `R-14`, `INV-EGRESS-1`, echte Loom-Tests) besitzen heute noch kein durchsetzendes CI-Gate (`Z-8`) [Verifiziert].
    

---

## 2. Befundtabelle

|**Kennung**|**Thema**|**Beleg (Dateizeile / Dokumentstelle)**|**Schweregrad**|**Betroffene Zusage**|**Empfohlene Behebung (1 Satz)**|**Urteil & Evidenz**|
|---|---|---|---|---|---|---|
|`B-1`|Verzeichnis-`fsync` bei Dateierzeugung/-aktivierung|`Format_9S.md` §5.4, §6.6 `RT-09`, §6.8; `io_seam/real_fs.rs:68–105`; `manifest/core.rs:354–356`|Kritisch (DV)|`INV-PUB-1`, `INV-RECOVER-1`|Vollständige Erzeugungs-, Pre-Warming-, Aktivierungs-, `ckpt`-`sync_dir`- und `fsyncgate`-Fehlersequenz für alle vier Segmentarten festschreiben.|Teilweise [Verifiziert]|
|`B-2`|Dauerhaftigkeit von `unlink` vor `DeletionProofV4`|`SPEC.md` §9.2 Nr. 3/5; `Format_9S.md` §6.10, §6.12; `erasure/pending.rs:291–312`; `erasure/kernel.rs:1379–1386`|Kritisch (CO)|`INV-DELETE-1/3/4`, `SPEC §9.2`|`unlink` → `sync_dir` → `st_nlink == 1` → `verify-erased` → `EraseComplete` → `DeletionProofV4` als harte Sperrkette (`INV-DELETE-6`) normieren.|Teilweise [Verifiziert]|
|`B-3`|Torn-Write-Fehlermodell & Medien-Mindestzusage|`Format_9S.md` §2.4(b), §6.5, §6.6 `RT-02`; `SPEC.md` §5.2–§5.9 (0 Treffer)|Hoch (DV)|`INV-LOG-1/2`, `INV-RECOVER-1`|Dateiartspezifisches Torn-Write-Modell, `X`-vor-`K`-Replay-Pflicht (`D-209`) und Medien-Mindestvertrag (`FLUSH`/`FUA` + 4-KiB-PSOW) ergänzen.|Teilweise [Verifiziert]|
|`B-4`|Grabstein-Semantik (`TOMBSTONE`) & Scan-Kosten|`Format_9S.md` §6.5, §6.10, §6.12 (`PointerFlags::TOMBSTONE`, `KeyRunSet`)|Kritisch (DV/CO)|`INV-COMPACT-1`, `INV-SEARCH-1`, `≤ 80 µs` Scan|Überdeckungs-, Bereichsscan-, Elisions- und `CommitSeq`-`KeyVersion`-OCC-Regeln sowie 20-%-Tombstone-Dichte-Compaction und Skip-Limit spezifizieren.|Bestätigt [Verifiziert]|
|`B-5`|Backup-/Restore-Verfahren & `E-9`-Totalverlust|`Format_9S.md` §6.1, §6.6 `RT-14`, §6.12; `SPEC.md` §2.3, §9.2; `D-193`|Kritisch (CO/DV)|`E-9`, `D-193`, `SPEC §9.2`, Art. 17 DSGVO|Konsistentes Checkpoint-Backup ohne `Kind 4`/`keys/`, befristete `BackupLease`, externes signiertes `ErasureLedger` und Pre-Open-Löschreplay spezifizieren.|Teilweise [Verifiziert]|
|`B-6`|Uhrensprünge & RTC-lose Fristenlogik|`Format_9S.md` §6.5, §6.6 `RT-07`, §6.12; `SPEC.md` §8.2, §9.2; `D-188`, `D-203`|Hoch (CO/DV)|`INV-ROB-5`, `INV-DELETE-5`, `D-203`|Eindeutige Uhr-Zuordnungstabelle, Drift-Erkennung (`Δwall` vs. `Δboot`), `BootClockMap`-Layout und fail-closed Dual-Fristen ohne RTC festlegen.|Teilweise [Verifiziert]|
|`B-7`|Mehrprozesszugriff, `.dirlock` vs. `LOCK`, `overlayfs`|`SPEC.md` §5.3 (`LOCK`); `Format_9S.md` §5.4 (`.dirlock`); `lsm/lifetime.rs:47–60`; `contextra-sys` `DIR_LOCK_FILE`|Hoch (DV)|`INV-RECOVER-1`, `INV-ENOSPC-1`|Auf `.dirlock` vereinheitlichen, `flock`+`O_CLOEXEC`+`(st_dev, st_ino)`-Register, `dir_lock_wait` und `OverlayFs`/`VirtioFs`-Ablehnung festschreiben.|Teilweise [Verifiziert]|
|`B-8`|Platzverstärkung, `RESERVE`-Lücke & 4-GiB-Grenze|`Format_9S.md` §6.9 (0 Treffer SA); `SPEC.md` §2.5, §5.6, Anhang A|Kritisch (CO/BL)|`INV-ENOSPC-1`, `Micro`/`Edge`-Budget|`B_min` um zweiten `MAX_FILE_BYTES`-Term (`KeyRun`) korrigieren, schrittweises `erase` mit `Kind 4`-Abwurf und 25-%-Drucktrigger festlegen.|Bestätigt [Verifiziert]|
|`B-9`|Leseverstärkung unter 4-KiB-`O_DIRECT` & Bloom|`Format_9S.md` §2.4(k), §6.8, §6.12 `KeyRunSet` (0 Treffer RA); `D-207` §3.7.1|Hoch (BL)|`≤ 0,8–3 µs` Read, `L1 ≤ 20 ms`, eMMC-Budget|10-Bit-Blocked-Bloom ohne Zusatz-Hashing aus `IndexKey` ab Welle 1 verbindlich aktivieren und O_DIRECT-Leseverstärkung je Zugriffstyp festlegen.|Bestätigt [Verifiziert]|
|`B-10`|Überlauf des Idempotenzfensters & Abgleich|`Format_9S.md` §6.6 `RT-05`, §6.12 `IdempotencyExpired`; `SPEC.md` §5.4|Hoch (DV)|`INV-IDEM-1`, `DurabilityOutcomeUnknown`|Ringpuffer nur für `Some(IdempotencyKey)` zählen, exaktes `window_floor` definieren und OCC-basiertes Zustandsabgleich-Protokoll festschreiben.|Teilweise [Verifiziert]|
|`Z-1`|Testsuite als Negativbeleg (nicht injizierte Fehler)|`crates/contextra-store/tests/{fault,core,stress,differential}/`, `loom_*.rs`, `src/lib.rs:39–103`|Hoch (DV/CO)|`R-11`, `D-183`, `P18`|`CrashVfsFormat9Ext` (`FsyncEioCleanCache`, `TornMultiSector`, `SyncDirFail`, `UnlinkRollbackOnCrash`, `EnospcQuota`) + echte Loom-Tests vor Welle 1/2 binden.|Bestätigt [Verifiziert]|
|`Z-2`|Record-4-KiB-Grenze in Gruppenframes gebrochen|`D-207` §3.7.1 vs. `Format_9S.md` §6.5 (`CFR9` 8-B-Packung)|Mittel (BL)|`O_DIRECT`-RA, `L1 ≤ 20 ms`|Explizites `RecordKind::Pad` bis 4-KiB-Grenze bei `pad ≤ 512 B` einführen und sonst Mehrseiten-`pread` über `Lsn` normieren.|Bestätigt [Verifiziert]|
|`Z-3`|`B-548` Doppelbelegung & rotes `D-109`-Gate am HEAD|`crates/contextra-store/BACKLOG.md` (`B-548`: `lsm/reserve.rs:82` vs. `wal_bench`); `Format_9S.md` §7|Hoch (Governance)|`R-4`, `D-109`, `P03`|`lsm/reserve.rs:82` sofort über `AppendFile::sync_all` reparieren und `wal_bench`-Defekt unter eigener Kennung (`B-550`) entflechten.|Bestätigt [Verifiziert]|
|`Z-4`|`SPEC.md` interne Widersprüche (`R-8`, §5.3, §9.1, §1)|`SPEC.md` Kopf, §1, §4.1 `R-8`, §5.3, §9.1 vs. §5.9 (`D-209`)|Hoch (Norm)|`R-8`, `R-13`, `D-209`|`SPEC.md` §1, `R-8`, §5.3 und §9.1 exakt an `D-209` (offset-unabhängiges `X`, `K` über `X_1 … X_r`, `D-180`–`D-209`) angleichen.|Bestätigt [Verifiziert]|
|`Z-5`|`INV-DELETE-2` fehlt im Invariantenregister `SPEC` §4.2|`SPEC.md` §4.2 (Sprung `INV-DELETE-1` → `INV-DELETE-3`), zitiert in `INV-VIEW-2` & §5.9|Hoch (Norm/CO)|`INV-DELETE-2`, `INV-VIEW-2`|`INV-DELETE-2` verbindlich in `SPEC.md` §4.2 zwischen `INV-DELETE-1` und `INV-DELETE-3` nachtragen.|Bestätigt [Verifiziert]|
|`Z-6`|Normenwidersprüche `D-207`, `SPEC`, `CLAUDE.md`, `deny.toml`|`D-207` §3.7.1 (`500 ms`), §3.6.4 (`X` neu); `SPEC` §2.5 (`128 MiB` Edge) vs. Anhang A; `CLAUDE.md` (13 vs. 16 Methoden); `W-01` vs. `SPEC` §3.1|Hoch (Norm)|Rangfolge `SPEC §1`, `I-FAS-2`, `INV-LAYER-2`|Alle Prosa- und Zahlenreste bereinigen und die `contextra-checkpoint`-Verschmelzung normativ in `SPEC.md` §2.3/§3.1 verankern.|Bestätigt [Verifiziert]|
|`Z-7`|`KeyRun`-Formatdelta in `D-207` §3.6 nicht nachgezogen|`Format_9S.md` §6.5 & `W-04` (`key_version`, `RecordKind 7..9`, `TLV 10`) vs. `D-207` §3.6.4–3.6.6|Mittel (Norm)|`D-181`, Golden-Fixture-Bindung|`D-207` §3.6 und `SPEC` §5.3 vor Welle 0 auf das kanonische Format-9S-Layout anheben.|Bestätigt [Verifiziert]|
|`Z-8`|Zusagen ohne maschinelles CI-Gate|`tests/arch/BACKLOG.md` (`B-950`, `B-952`, `B-44e`, `B-951`); `SPEC.md` §4.1/§4.2|Mittel (Governance)|`R-1`, `R-3`, `R-5`, `R-7`, `R-14`, `INV-EGRESS-1`|Fehlende Gates (`await_holding_lock`, `string_slice`, `RankedMutex`, Konstanten-Abgleich, Loom-Typcheck, `INV-EGRESS-1`) in `tests/arch` scharf schalten.|Bestätigt [Verifiziert]|
|`Z-9`|Nahtstelle Kern–Indizes: `INV-CACHE-1/2` vs. Taint/Erase/Apply|`Format_9S.md` §6.11; `SPEC.md` §5.2, §6.1, §9.1; `contextra-engine/BACKLOG.md` (`D-184`)|Kritisch (CO/DV)|`INV-CACHE-1/2`, `INV-SEARCH-3`, `INV-DELETE-3`|Synchrones Laden von `VisTable`/Taint/ACL vor erstem Treffer, `engine_applied_seq`-Klammerung und `Kind 4`-Unlink im Löschlauf erzwingen.|Bestätigt [Statisch geprüft]|
|`Z-10`|Widerspruch `index_key_hash` (`BLAKE3-128`) vs. `ScanCursor`|`Format_9S.md` §6.5 (`B-500`), §6.12 (`PointerTable::inserted([u8; 16])` vs. `range(KeyRange)`)|Kritisch (DV/BL)|`ScanCursor`, `B-500`, `INV-INLINE-1`|25-Byte-Komposit-Indexschlüssel `(col_id_be, ns, body)` einführen und Hash-Punktzugriff sauber von geordneten Bereichsscans trennen.|Bestätigt [Verifiziert]|

---

## 3. Nachprüfung B-1 bis B-10

Jeder der zehn Ausgangsbefunde wurde sowohl wörtlich gegen `docs/Contextra-Store_Format_9S.md`, `docs/SPEC.md` und `D-207`–`D-209` als auch sachlich gegen den Format-8-Code und Primärquellen der Storage-Literatur geprüft. Wo eine Prämisse des Auftrags nicht zutrifft, wird ihr ausdrücklich widersprochen.

  

### B-1 — Dauerhaftigkeit des Verzeichniseintrags

**Urteil: Teilweise** [Verifiziert].

  

**Widerspruch zur Prämisse:** Die Aussage „Suche nach ‚Verzeichnis-fsync‘, ‚sync_dir‘ im Zielentwurf: 0 Treffer“ ist **entkräftet** [Verifiziert]. In `docs/Contextra-Store_Format_9S.md` erscheinen `sync_dir` bzw. `DurableFileWitness` an über zehn Stellen (§2.1 `S-06`, §2.3, §2.4(b), §3.1, §3.2, §5.2, §5.4 für `store.sb`, `ckpt-{id}.cckp` und `RESERVE`, §6.1 `Vfs9::sync_dir`, §6.6 `ReadOnlyDegraded` & `RT-09`, §6.10 Schritt 4 sowie §6.12 `StagedFile::finish()`) [Verifiziert]. Ebenso nennt `D-207` §3.7.3 ausdrücklich `fsync je Datei → sync_dir → ckpt → store.sb` [Verifiziert].

  

**Bestätigte sachliche Lücken:** Trotz dieser Nennungen bleibt das Protokoll an vier absturzkritischen Punkten unterdefiniert, sodass eine Umsetzung genau die Fehlerklassen aus ALICE (Pillai et al., OSDI '14: 7 von 11 getesteten Anwendungen verletzten Dauerhaftigkeitserwartungen primär wegen fehlendem Verzeichnis-`fsync` [Verifiziert]) und CrashMonkey (Mohan et al., OSDI '18 [Verifiziert]) riskiert. Erstens fehlt `sync_dir` in `Format_9S.md` §5.4 für `log-/idx-{id:016x}.cseg` sowie in §6.8 beim asynchronen Pre-Warming des nächsten aktiven Log-Segments: Ohne verbindliches `open(O_CREAT|O_EXCL|O_CLOEXEC)` → Vorabnullung → `fsync(file)` → `sync_dir(data_dir)` **vor** dem Schreiben von Seite 0 (`SegmentHeader` mit `prev_seg_chain`) kann auf `ext4 data=ordered` oder `XFS` ein bestätigter Commit im neuen Segment vollständig auf Platte liegen, während sein Verzeichniseintrag nach Stromausfall fehlt und der neue Log-Zweig verloren geht (Linux `fsync(2)` [Verifiziert]; LevelDB Issue `#193` [Verifiziert]). Zweitens fehlt in `Format_9S.md` §6.6 `RT-09` (`seg → fsync → sync_dir → ckpt → store.sb → unlink`) das zwingende zweite `fsync(ckpt) → sync_dir(data_dir)` **nach** dem Schreiben von `ckpt-{id}.cckp` und **vor** dem Beschreiben des inaktiven `store.sb`-Slots [Verifiziert].

  

Drittens fehlt der Fehler- und `close()`-Vertrag bei fehlgeschlagenem `sync_dir`: Der heutige Format-8-Code behandelt `sync_dir` in `crates/contextra-store/src/io_seam/real_fs.rs:68–105,235–243`, `manifest/core.rs:354–356`, `manifest/rollover.rs:154–156` und `sstable/builder.rs` (`finish()`) zwar fail-closed [Verifiziert] (die genaue Zeilennummer `663` in `sstable/builder.rs` war im Kontextauszug nicht direkt ablesbar und bleibt daher `[Statisch geprüft]`). Im Format 9S muss jedoch ausdrücklich gelten: `EIO` bei `fsync`, `sync_dir` oder `close` führt strikt nach `fsyncgate` (Rebello et al., USENIX ATC '20 / ACM TOS '21 [Verifiziert]) sofort zu `Health::Poisoned` ohne Retry; `ENOSPC` schaltet auf `ReadOnlyDegraded`; jeder Rückgabewert von `close(2)` wird explizit geprüft (Pebble Issue `#6203` zeigt, dass verworfenes `Close()` verzögerte Metadatenfehler verdeckt [Verifiziert]); und `DirSyncStatus::UnsupportedOnPlatform` ist auf Linux (Tier 1) ein harter Fehler [Soll]. Viertens gilt dieselbe `fsync(file) → sync_dir(parent)`-Barriere für alle Dateien der Erstinitialisierung (`store.sb`, `.dirlock`, `RESERVE`, `keys/keys.hdr`, `keys/subjects.kdb`) [Soll].

  

**Stützung der Empfehlung:** Primärquellen (`fsync(2)`, Pillai et al. OSDI '14, Rebello et al. ATC '20, Pebble `#6203`, LevelDB `#193`) sowie Contextra-Code (`io_seam/real_fs.rs:68–105,235–243`, `manifest/core.rs:354–356`, `manifest/rollover.rs:154–156`).

  

---

### B-2 — Dauerhaftigkeit der Dateilöschung (DSGVO-kritisch)

**Urteil: Teilweise** [Verifiziert].

  

**Widerspruch zur Prämisse:** Die Aussage „Suche nach ‚unlink‘ im Zielentwurf: 0 Treffer“ ist **entkräftet** [Verifiziert]. `Contextra-Store_Format_9S.md` nennt `unlink` mehrfach (§3.1, §6.1, §6.6, §6.10, §6.12), darunter in §6.10 Schritt 4 („Altdateien `unlink` + `sync_dir`“) **vor** Schritt 5 (`verify_erased`, `RecordKind::EraseComplete`, `DeletionProofV4`), übereinstimmend mit `D-207` §3.7.5 Schritt 6 vor Schritt 7–9 [Verifiziert].

  

**Bestätigte sachliche Lücken:** Dennoch klaffen vier compliance-kritische Lücken. Erstens fehlt `sync_dir` nach dem Entfernen alter Dateien wörtlich im ranghöchsten Dokument `SPEC.md` §9.2 Punkt 3 („alte Dateien entfernen → prüfen → Abschluss schreiben → `Purged` melden“) [Verifiziert]; ohne anschließendes Verzeichnis-`fsync` ist ein `unlink(2)` auf `ext4`/`XFS` nicht stromausfallsicher und die Datei kann nach Journal-Recovery wieder im `data_dir` erscheinen (`fsync(2)`, `mount(8)` [Verifiziert]). Zweitens ist die Leitfrage eindeutig mit **Nein** zu beantworten: Ein `DeletionProofV4` darf **niemals** signiert werden, bevor beide Checkpoints `N` und `N+1` über `store.sb` umgeschaltet sind (`INV-DELETE-4`), sämtliche Altdateien per `unlink` entfernt wurden **und** `sync_dir(data_dir)` fehlerfrei zurückgekehrt ist, `st_nlink == 1` auf den verbleibenden Dateien bestätigt ist (`D-193` Nr. 6 [Verifiziert]), `verify_erased` Stufe 1 + 2 null Treffer meldet und `RecordKind::EraseComplete` dauerhaft im Log liegt (`INV-DELETE-6`) [Soll]. Der Format-8-Code erzwingt diesen Kern bereits in `crates/contextra-store/src/erasure/pending.rs:291–312` (`remove_file` → `sync_dir`) und `erasure/kernel.rs:1379–1386` (kein `Sealed` bei offenen Löschungen) [Verifiziert].

  

Drittens ist die Fehler- und `FileLease`-Semantik in `Format_9S.md` §6.12 unvollständig: Während ein abgelaufener `Snapshot` (`now > deadline_mono_ns`) nach `SNAPSHOT_LEASE_SECS` das `unlink` nicht mehr blockieren darf (da er ohnehin `SnapshotExpired` liefert und `INV-DELETE-2` schon ab `Gated` ausblendet), muss eine noch aktive `BackupLease` den Übergang nach `Purged` fail-closed blockieren (`EraseStage::Purging`, kein `DeletionProofV4`), bis sie beendet oder nach `BACKUP_LEASE_MAX_SECS` zwangswiderrufen ist [Soll]. Scheitert `unlink` (außer idempotentem `ENOENT`) oder `sync_dir` mit `EIO`, wechselt der Store in `Poisoned`, der offene Löschauftrag verbleibt in TLV 5 des Checkpoints, und es entsteht kein Nachweis [Soll]. Viertens wahrt diese Kette strikt die Garantiegrenze aus `SPEC` §9.2: `unlink + sync_dir` garantiert ausschließlich die Entfernung aus dem aktiven Namensraum in `data_dir`, nicht die Beseitigung von Flash-FTL-Reserveblöcken (6–25 % Over-Provisioning; Wei et al., FAST '11, wiesen selbst nach 100-fachem Überschreiben 79–87 % Datenreste nach [Verifiziert]) oder `jbd2`-Journals; diese Ebenen deckt erst das getrennte Subject-DEK-`CryptoShred` gemäß NIST SP 800-88 Rev. 2 §3.2 [Verifiziert] und DIN EN ISO/IEC 27555:2025-09 [Verifiziert] risikoadäquat ab [Soll].

  

**Stützung der Empfehlung:** Primärquellen (`fsync(2)`, Pillai et al. OSDI '14, Wei et al. FAST '11, NIST SP 800-88 Rev. 2, DIN EN ISO/IEC 27555:2025-09) sowie Contextra-Code (`erasure/pending.rs:291–312`, `erasure/kernel.rs:1379–1386`, `erasure/purge_segments.rs:249,291,307`).

  

---

### B-3 — Atomarität der Schreibeinheit (Torn-Write-Fehlermodell)

**Urteil: Teilweise** [Verifiziert].

  

**Widerspruch zur Prämisse:** Die Suchbegriffe `Torn`, `TornMultiSector`, `Shorn-Write`, `AWUPF` (Jeon et al., FAST '25) und `RWF_ATOMIC` erscheinen im Zielentwurf `Format_9S.md` durchaus (§2.3, §2.4(b), §3.2, §5.4, §6.6 `RT-02`, §6.12 `AtomicWriteCaps`) [Verifiziert]. Bestätigt ist hingegen, dass `AWUN` und `NABO` nirgends behandelt sind und in `SPEC.md` §5.2–§5.9 auch `Torn` und `AWUPF` tatsächlich **0 Treffer** liefern [Verifiziert].

  

**Bestätigte sachliche Lücken und Medien-Semantik:** Es fehlt ein ausdrückliches, dateiartspezifisches Torn-Write-Fehlermodell. Nach der NVM Express Command Set Specification Rev. 1.3 §2.1.4 (zitiert in; Linux `drivers/nvme/host/core.c` [Verifiziert]; vgl. technische Zusammenfassung) sichert **`AWUN`****/****`NAWUN`** Atomarität nur im Normalbetrieb gegenüber parallelen Befehlen zu — **nicht bei Stromausfall**. Maßgeblich bei Stromverlust sind ausschließlich **`AWUPF`****/****`NAWUPF`** (0-basiert in logischen Blöcken: `(awupf + 1) · lba_size`) unter Einhaltung der Grenzen **`NABSPF`** und **`NABO`** [Verifiziert]. Empirisch zeigten Jeon et al. (FAST '25), dass die meisten Enterprise-SSDs 4 KiB `AWUPF` bieten, einige Modelle aber nur **512 B** **`AWUPF`** gewährleisten [Verifiziert]; Consumer-M.2-Datenblätter melden häufig `AWUPF = 0` auf 512e (= 512 B) [Verifiziert]. Linux `ext4` `RWF_ATOMIC` (ab Kernel 6.13) bietet **keinen** Software- oder CoW-Fallback, verlangt `O_DIRECT` sowie `iovcnt == 1` und ist ohne Hardware-`AWUPF` nicht verfügbar [Verifiziert]. Auf **eMMC 5.1** (JEDEC JESD84-B51, Zielplattform `R0`) garantiert der Standard Stromausfall-Atomarität pro **512-Byte-Sektor** nur im Modus **Reliable Write** (`EXT_CSD[222] REL_WR_SEC_C`, typischerweise 1 Sektor, oder RPMB) [Verifiziert]; reguläre 4-KiB-Schreibvorgänge können an 512-B-Grenzen reißen und im flüchtigen Controller-Cache (z. B. 512 KiB laut SanDisk-Datenblatt [Verifiziert]) verloren gehen.

  

Auch bei **`fallocate`** besteht eine wichtige Absturzfeinheit: `fallocate(mode=0)` und `FALLOC_FL_ZERO_RANGE` legen auf `ext4`/`XFS` ungeschriebene Extents (`EXT_UNWRITTEN`) an, die ohne physisches Nullen beim Lesen Nullen liefern, beim ersten Beschreiben aber Journal-Extent-Konversionen auslösen [Verifiziert]. Das Valkey-`#5984`-Postmortem zeigt auf `ext4` (`dioread_nolock`), dass ohne vorheriges `fsync` ein Journal-Commit nach `rename` eine Datei voller Nullbytes hinterlassen kann [Verifiziert]. Erst Linux-6.17-`FALLOC_FL_WRITE_ZEROES` (prüfbar über `STATX_ATTR_WRITE_ZEROES_UNMAP`) allokiert _geschriebene_ Extents per NVMe `WRITE_ZEROES`/`DEAC` [Verifiziert]; in beiden Modi ersetzt `fallocate` niemals `fsync`/`fdatasync`.

  

Im **Engine-Vergleich** verlässt sich keine der drei Referenz-Engines auf atomare 4-KiB-Seitenschreibvorgänge: **SQLite** setzt seit v3.7.10 per Default **Powersafe Overwrite (PSOW)** voraus (ein abgebrochener Schreibvorgang verursacht keine Kollateralschäden außerhalb des adressierten Bereichs), geht aber niemals von atomaren Datenbankseiten aus und erkennt zerrissene WAL-Frames über eine kumulative Fibonacci-Prüfsumme samt `Salt-1`/`Salt-2` (`psow.html`, `fileformat.html` [Verifiziert]). **RocksDB** schützt 32-KiB-WAL-Fragmente mit `CRC32C`, schneidet zerrissene Tails im Default `kPointInTimeRecovery` ab und deaktiviert Log-Recycling (`recycle_log_file_num`) unter strengen Modi (`db_impl_open.cc` [Verifiziert]). **Pebble** kombiniert denselben prüfsummengesicherten WAL-Ansatz mit explizitem Verzeichnis-`Sync()` ohne Hardware-Atomaritätsannahme [Verifiziert].

  

**Kritischer Fund durch** **`D-209`****:** Da die Frame-Kette `K` in Format 9S seit `D-209` nur noch `frame[0..64] ‖ X_1 … X_r` bindet und **nicht** mehr die Record-Rumpfbytes [Verifiziert], fängt `K` einen 512-B-Sektorriss mitten im Record-Rumpf eines Frames > 4 KiB allein nicht ab! Beim Log-Replay muss deshalb zwingend für jeden Record `i = 1..r` zuerst **`XXH3-64`** **(****`X_i`****)** (plus AEAD-Tag/`CMT-4` bei `cipher_id = 1`) über den Rumpf geprüft werden, bevor `K` validiert wird [Statisch geprüft]. Zusammen mit den drei Persistenzbarrieren aus B-1 und B-2 (Dateianlage `fsync + sync_dir`, Superblock-Switch ohne `rename` auf disjunkten 4-KiB-Slots, Löschung `unlink + sync_dir` vor `DeletionProofV4`) lautet die **einzige Mindestzusage des Mediums**: ehrliches `FLUSH`/`FUA` plus Powersafe Overwrite auf disjunkten 4-KiB-Dateisystemblöcken (`ext4 data=ordered, barrier=1` oder `XFS`) — `RWF_ATOMIC` bleibt rein optionale Härtung [Soll].

  

**Stützung der Empfehlung:** Primärquellen (Jeon et al. FAST '25, `ext4/atomic_writes.html`, `fallocate(2)`, LWN `FALLOC_FL_WRITE_ZEROES`, JESD84-B51/OP-TEE, SQLite `psow.html` & `fileformat.html`, RocksDB `db_impl_open.cc`, Valkey `#5984`) sowie Contextra-Entwurf (`Format_9S.md` §6.5, `D-209` §4).

  

---

### B-4 — Grabstein-Semantik im Wert-Log

**Urteil: Bestätigt** [Verifiziert].

  

**Prüfung:** `Tombstone` kommt in `Format_9S.md` zwar mehrfach vor (als Bit `PointerFlags::TOMBSTONE`, `RecordKind::Tombstone` und als Stichwort „Tombstone-Clamping (`Badger #2286`)“ in `RT-13` und §6.10), doch fehlen sämtliche semantischen Regeln für Überdeckung, Bereichsabfragen, Elision, `KeyVersion`-OCC und Scan-Kostenobergrenzen [Verifiziert].

  

Über die bis zu sechs Ebenen (`PointerTable` im RAM → Delta 4 bis Delta 1 absteigend nach `covered_seq` → Basis) gilt für jeden `Snapshot` bei `snap_seq` die strikte Überdeckungsregel: Nur Einträge mit `commit_seq <= snap_seq` sind sichtbar; je Schlüssel gewinnt die höchste `commit_seq`, bei identischer `(key, commit_seq)` (FADE-Umlagerung desselben Records) gewinnt der jüngere Lauf (`D-207` §3.6.5 [Verifiziert]). Trägt der Gewinner `PointerFlags::TOMBSTONE`, bricht `Snapshot::get` sofort mit `Ok(None)` ab; im k-Wege-Merge von `ScanCursor` (`k ≤ 6`) werden der Grabstein sowie alle tieferen Versionen desselben Schlüssels übersprungen [Soll].

  

Ein Grabstein darf **ausschließlich** beim vollständigen Merge in die **Basis** elidiert werden, und nur wenn vier Bedingungen gemeinsam erfüllt sind: (1) keine tiefere Ebene existiert, (2) `commit_seq < min_active_snapshot_seq` (`INV-COMPACT-1`), (3) keine aktive FADE-Umlagerung überlappt (BadgerDB-`#2286`-Clamping in `levels.go`: `ctx-maint` klemmt den GC-Horizont während aktiver Umlagerung gegen laufende Tombstones, sodass kein zurückgeschriebener Alt-Wert aufersteht [Verifiziert]) und (4) kein offener `EraseRequest` im Checkpoint den Schlüssel referenziert [Soll]. Eine subtile **OCC-Falle** entsteht bei `ExpectedVersion::Exactly(KeyVersion)`: Wäre `KeyVersion` ein per-Key-Zähler `1, 2, …`, würde eine Neuanlage nach Tombstone-Elision wieder bei `1` starten und ABA-Konflikte erzeugen. Die saubere Lösung definiert **`KeyVersion(NonZeroU64)`** **direkt als die** **`CommitSeq`** der schreibenden Mutation (`Put`/`Delete`), sodass sie auch nach vollständiger Grabstein-Elision streng monoton bleibt [Soll].

  

Der **Vergleich mit RocksDB und Pebble** zeigt zwei klassische Fallstricke: Akkumulierende Punkt-Tombstones erzeugen bei Scans O(N)-Skip-Kosten, die durch lange Snapshots nicht über Compaction abbaubar sind — RocksDB 11.3.0 (Juni 2026) begegnet dem erst durch dynamische _Range Tombstone Conversion_ auf dem Lesepfad (`min_tombstones_for_range_conversion` [Verifiziert]). Native **Range-Tombstones (****`DeleteRange`****)** sind jedoch für Format 9S ungeeignet, weil schon 1 % Range-Deletes laut GLORAN (2025) die Punktlese-Latenz um 30 % erhöhen [Verifiziert] und überlappende Bereiche komplexe Fragmentierungs-Heaps erfordern [Verifiziert]. Da Contextra Collections über `GenerationId` in O(1) ablöst, braucht Format 9S kein `DeleteRange`, sondern übernimmt Pebbles **Tombstone-Density-Compaction** (`TOMBSTONE_COMPACT_DENSITY_BPS = 2_000` [P] = 20 % Tombstones in einem Delta lösen vorzeitigen Basis-Merge aus [Verifiziert]) kombiniert mit einer kooperativen Scan-Schranke: `ScanCursor` prüft alle `DEADLINE_CHECK_STRIDE = 64` Skips `stop()` und setzt ab `MAX_TOMBSTONE_SKIPS_BEFORE_HINT = 1_024` [P] ein asynchrones Merge-Hint-Flag für `ctx-maint` [Soll].

  

**Stützung der Empfehlung:** Primärquellen (RocksDB 11.3.0, RocksDB `DeleteRange`, GLORAN, Pebble `compaction.go`, BadgerDB `levels.go` `#2286`) sowie Contextra-Entwurf (`Format_9S.md` §6.5, §6.12).

  

---

### B-5 — Backup und Wiederherstellung

**Urteil: Teilweise** [Verifiziert].

  

**Widerspruch zur Prämisse:** Die Angabe „0 Treffer“ im Zielentwurf ist **entkräftet** [Verifiziert]. `Format_9S.md` definiert `BackupSource`, `BackupLease`, `BackupManifest`, `BackupFileRef`, `StoreError::RestoreBlockedByErasure` und `RT-14` (`rt14_backup_restore_tombstone_veto`) [Verifiziert].

  

**Bestätigte sachliche Lücken:** Ein vollständiges Verfahren fehlt jedoch, und die `E-9`-Prüfung greift im Katastrophenfall ins Leere. Ein **konsistenter Sicherungspunkt** in Format 9S ist ein dauerhafter Checkpoint `ckpt-{id}.cckp` (optional frisch erzwungen analog RocksDB `flush_before_backup = true` [Verifiziert]) zusammen mit einem bereinigten 8.192-B-`store.sb` (`clean_state = 1`) und ausschließlich den Wahrheitsdateien aus TLV 1: alle referenzierten `log-*.cseg` (Art 1 & 2) und `idx-*.cseg` der Art 3 (`KeyRun`). **Zwingend ausgeschlossen** sind erstens alle `idx-*.cseg` der **Art 4 (****`IndexCache`****)** — sie sind nach `INV-CACHE-1` neu aufbaubar, enthalten aber `Store-DEK`-verschlüsselte Indizes, die Subject-DEK-`CryptoShred` überleben würden —, zweitens `RESERVE`, `.dirlock` und unversiegelte Log-Segmente hinter `ckpt_seq`, und drittens das gesamte Verzeichnis **`keys/`** (`keys.hdr`, `keys/subjects.kdb`) [Soll].

  

Die zentrale **Konstruktionslücke bei** **`E-9`** besteht darin, dass `verify_restore_eligible(&self, manifest, current_erased_through)` in `Format_9S.md` §6.1 einen noch existierenden Store voraussetzt [Verifiziert]. Bei einem totalen Hardware-Ausfall ist `data_dir` samt `store.sb` verloren — ein altes Backup könnte dann bereits bestätigte DSGVO-Löschungen still wiederherstellen. Die Lösung führt ein getrennt vom `data_dir` (neben `keys/subjects.kdb` oder im KMS/TPM-NV) gepflegtes, hash-verkettetes und Ed25519-signiertes **`ErasureLedger`** ein [Soll]: Liegt `manifest.ckpt_seq < effective_erased_through` (`max` aus Ziel-Store, `ErasureLedger` und TPM-NV), lehnt reguläres `open()`/`restore()` fail-closed mit `RestoreBlockedByErasure` ab (`RT-14`) [Verifiziert]. Eine Katastrophen-Wiederherstellung läuft ausschließlich über `Store::restore_with_erasure_replay(...)` im isolierten Zustand `Health::RestoreSanitizing` (**0 Lesezugriffe**): Zuerst werden alle Backup-Digests (`BLAKE3-256`) geprüft, dann alle `ErasureLedger`-Aufträge mit `purged_seq > manifest.ckpt_seq` vollständig bis `Purged` (inkl. Doppel-Checkpoint, `unlink + sync_dir`, `verify_erased`) angewendet; erst danach öffnet der Store im Modus `Running` (in `Regulated` ohne `ErasureLedger` stets fail-closed) [Soll]. Zudem verhindert eine harte `BACKUP_LEASE_MAX_SECS`-Kappe (`1.800 s` / `Micro` `600 s`), dass hängende Sicherungen wie bei unbegrenzten Locks (`DisableFileDeletions` in RocksDB oder Reader-Dauerlocks in SQLite WAL) eine DSGVO-Löschfrist blockieren [Soll].

  

**Explizit nicht geltende Zusagen bei Sicherungen:** Nach **NIST SP 800-88 Rev. 2 §3.2.2** darf Cryptographic Erase **nicht** vertraut werden, wenn Schlüssel in Backups oder Key-Escrow ohne eigenes Löschkonzept überleben [Verifiziert]. Die **EDPB Guidelines 02/2025** (v2.0, Juli 2026; auf Blockchain-Technologien bezogen, aber mit allgemeinen Art.-17-/Art.-25-DSGVO-Grundsätzen) stellen klar, dass verschlüsselte personenbezogene Daten rechtlich personenbezogene Daten bleiben, Löschpflichten sich auf Kopien erstrecken und technische Unmöglichkeit keine Rechtfertigung bildet [Verifiziert]; **DIN EN ISO/IEC 27555:2025-09** fordert geregelte Backup-Löschklassen und Rotationsfristen [Verifiziert]. Deshalb gelten bei vorhandenen Sicherungen ausdrücklich zwei **Nicht-Zusagen**: (1) `erase --stage purged` verändert bereits exportierte Offline-Daten-Backups nicht rückwirkend (dort verbleibende Chiffrate und `KeyRun`-Hashes müssen organisatorisch über Backup-Rotation abgebaut werden); (2) wird eine historische Kopie von `keys/subjects.kdb` (vor dem Epochen-Widerruf) aufbewahrt und mit einem alten Daten-Backup kombiniert, ist die Schutzwirkung von `CryptoShred` aufgehoben [Soll].

  

**Stützung der Empfehlung:** Primärquellen (NIST SP 800-88 Rev. 2 §3.2.2, EDPB Guidelines 02/2025, DIN EN ISO/IEC 27555:2025-09, RocksDB BackupEngine, SQLite Online Backup API) sowie Contextra-Normen (`D-193`, `D-203`, `SPEC §9.2`).

  

---

### B-6 — Verhalten bei Uhrensprüngen

**Urteil: Teilweise** [Verifiziert].

  

**Widerspruch zur Prämisse:** Zwei Punkte des Auftrags sind zu korrigieren. Erstens greift die Suche „0 Treffer“ nur für die exakten Wörter „Zeitsprung“ / „Uhr … rück“; inhaltlich führt `Format_9S.md` bereits `RT-07` („Wanduhr springt ±5 Jahre; `boot_id` wechselt nach Reboot“), `WallTrust`, `boot_epoch`, `boottime_ns`, `update_wall_trust` und `enforce_purge_deadlines` [Verifiziert]. Zweitens stützt Format 9S die **Idempotenz nicht auf Zeitangaben**, sondern rein auf die monotone `CommitSeq` (`IdempotencyKey { id, issued_at: CommitSeq }`, `window_floor: CommitSeq`), sodass Idempotenz gegen jeden Uhrensprung immun ist [Verifiziert].

  

**Bestätigte sachliche Lücken:** Es fehlt jedoch die konkrete Verknüpfung von `boot_epoch`, `CLOCK_BOOTTIME` und `WallTrust` mit Sprungerkennung, `BootClockMap`-Layout (Checkpoint TLV 7) und dem Verhalten auf **RTC-losen Edge-Geräten** (z. B. `R0` Cortex-A ohne Stützbatterie, die nach Stromausfall auf `1970-01-01` starten) [Verifiziert]. Die vollständige Lösung trennt strikt vier Uhr-Klassen: (1) `CommitSeq` für Ordnung, MVCC, Idempotenz und kognitiven Decay; (2) **`CLOCK_BOOTTIME`** (via `BootClock`, zählt auch im Suspend weiter — im Gegensatz zu `CLOCK_MONOTONIC` — und verhindert abgelaufene 30-s-Snapshots nach Suspend [Ungeprüft / Erfahrungswert]) für `Snapshot`-Lease, `BackupLease`, `DeadlineGuard`, `dir_lock_wait` und Group-Commit; (3) eine **Dual-Frist** für physische Rückzugs-Löschfristen (`PURGE_DEADLINE_HOURS = 24 h` `Regulated` / `168 h` sonst, `INV-DELETE-5`), die sowohl gegen Wanduhr (bei `WallTrust >= Rtc`) als auch gegen akkumulierte `CLOCK_BOOTTIME` über Reboots hinweg zählt, damit fehlende RTC keinen Compliance-Stillstand erzeugt; und (4) **asymmetrischen Offline-Konservatismus** für kalendarische `RetentionClass`-Regeln (`SPEC §9.2`, `D-203` [Verifiziert]): `StatutoryLog`-Mindestfristen zählen offline nur akkumulierte `CLOCK_BOOTTIME` (löschen nie zu früh), während `StandardPii`-Höchstfristen bei `WallTrust == Untrusted` in `Regulated` sofort (`0 Tage` Grace) und sonst nach `7 Tagen` Boot-Zeit per `ReadGate` für Lesezugriffe **gesperrt** (aber nicht vor verifizierter Uhr gelöscht) werden [Soll].

  

Ein Sprung wird bei `open()`, `update_wall_trust()` und periodisch in `ctx-maint` gegen den jüngsten Anker `(epoch_0, b_0, w_0, trust_0)` in TLV 7 erkannt: Liegt `w_now < MIN_PLAUSIBLE_UNIX_MS` (`2025-01-01T00:00:00Z`), gilt `w_now < w_0` (Rückwärtssprung) oder weicht innerhalb derselben `boot_epoch` die Wanduhr-Differenz um mehr als `WALL_DRIFT_MAX_MS = 3_600_000` ms (1 h [P], `SPEC §9.2`, `D-203` [Verifiziert]) von der `CLOCK_BOOTTIME`-Differenz ab, stuft der Store sofort fail-closed auf `WallTrust::Untrusted` herab, schreibt `RecordKind::TimeAnchor` und stoppt kalendarisches Löschen bis zu einem verifizierten `update_wall_trust(WallTrust::Synced, wall_ms)` [Soll].

  

**Stützung der Empfehlung:** Contextra-Normen (`SPEC §8.2, §9.2`, `D-188`, `D-203`, `D-207 RT-07`) sowie Linux-Systempraxis zu `CLOCK_BOOTTIME` [Ungeprüft / Erfahrungswert].

  

---

### B-7 — Mehrprozesszugriff und verwaiste Verzeichnissperre

**Urteil: Teilweise** [Verifiziert].

  

**Widerspruch zur Prämisse & Normenwiderspruch:** `LOCK` lieferte im Zielentwurf 0 Treffer, weil `Format_9S.md` (§5.4, §6.6) und `contextra-sys` (`DIR_LOCK_FILE` [Verifiziert]) die Sperrdatei **`.dirlock`** nennen, während `SPEC.md` §5.3 und `D-207` §3.6/§3.7.4/§4.3 noch **`LOCK`** schreiben [Verifiziert]. Dieser Namenswiderspruch zwischen Rang 1 und Code muss auf `.dirlock` bereinigt werden.

  

**Bestätigte sachliche Lücken:** Die knappe Notiz in `Format_9S.md` §5.4 („`File::try_lock()` (`flock(2)` in Rust 1.89), bleibt beim `Drop` bestehen“) lässt vier kritische Fälle offen. Erstens löst `flock(2)` nach einem **`SIGKILL`** die Sperre ohne PID-Datei-Heuristik sofort und atomar, weil Linux `flock`-Locks an die _Open File Description_ bindet und beim Prozessende alle FDs schließt [Verifiziert]; entscheidend ist lediglich das **Unlink-Verbot beim** **`Drop`**, da ein `unlink` der Lockdatei sonst eine Inode-Race öffnet, in der zwei Prozesse gleichzeitig exklusive Locks auf zwei verschiedene Inodes desselben Pfads halten [Verifiziert]. Zweitens muss `contextra-sys` bei jedem `rustix`-`open` zwingend **`O_CLOEXEC`** setzen, damit `fork()`/`execve()` die Sperre nicht an Kindprozesse vererbt [Verifiziert]; zusätzlich schützt ein prozesslokales `Mutex<BTreeSet<(u64, u64)>>`-Register über `(st_dev, st_ino)` (analog RocksDB `PosixFileSystem::locked_files` in `env/fs_posix.cc`, ohne `HashSet` [Verifiziert]) vor Doppel-Open im selben Prozess auch auf Tier-2-Plattformen, und das in Format 8 bestehende `dir_lock_wait`-Backoff (`crates/contextra-store/src/lsm/lifetime.rs:47–60`, `lsm/recovery.rs:317–321` [Verifiziert]) ist zu übernehmen [Soll].

  

Drittens reicht die Ablehnung von `NFS`, `SMB` und `FUSE` allein in **Container-Umgebungen** nicht aus: Zwar dokumentiert `flock(2)`, dass NFS `flock` teils nur lokal (`local_lock`) oder über `fcntl` emuliert und SMB seit Linux 5.5 sogar _mandatory locking_ mit `EACCES` erzwingt [Verifiziert], doch fehlen in `contextra-sys` (`FsClass` [Statisch geprüft]) ausdrückliche Sperren für **`overlayfs`** (`OVERLAYFS_SUPER_MAGIC = 0x794c7630`, wo Copy-Up von `lowerdir` nach `upperdir` die Inode wechselt und zwei parallele `flock`-Halter zulässt [Verifiziert]) und **`virtiofs`** (Docker Desktop Issue `#765`: `open(O_CREAT)` heftet `flock` an eine abweichende Inode [Verifiziert]). Beide sind fail-closed über `FsClass` abzuweisen; Container müssen ein lokales `ext4`-/`XFS`-Bind-Mount nutzen [Soll]. Viertens muss `inspect_store_readonly` per nicht-blockierendem `flock(LOCK_SH|LOCK_NB)` (sofort wieder freigegeben) einen aktiven Schreiber erkennen und im Bericht ausweisen, ohne selbst zu mutieren [Soll].

  

**Stützung der Empfehlung:** Primärquellen (`flock(2)`, `open(2)`, LMDB 1.0 Docs, RocksDB `fs_posix.cc`, Docker `#765`, Inode-Analyse) sowie Contextra-Code (`lsm/lifetime.rs:47–60`, `lsm/recovery.rs:317–321`, `contextra-sys` `DIR_LOCK_FILE`).

  

---

### B-8 — Platzverstärkung (Space Amplification), `RESERVE` und 4-GiB-Partition

**Urteil: Bestätigt — inklusive nachgewiesener Unterdeckung der bisherigen** **`RESERVE`****-Formel** [Verifiziert].

  

**Prüfung:** Weder `Format_9S.md` noch `SPEC.md` oder `D-207` quantifizieren die Platzverstärkung [Verifiziert]. Für eine typische Retrieval-Nutzlast aus Text-Chunk (`1.871 B`) und 384d-`f32`-Vektor (`1.536 B`) = **`3.407 B`** ergibt sich verschlüsselt (`104 B` Record-Kopf + `48 B` Krypto-Kopf + `16 B` Tag = `3.575 B`, 8-B-aufgerundet `3.576 B`; 16-Record-Gruppe `57.296 B`, 4-KiB-gepaddet `57.344 B` = `3.584 B/Record`) ein Framing-Faktor von **`1,052×`** [Verifiziert]. Bei Umlagerungsschwelle $d = \text{RELOCATE\_DEAD\_RATIO\_BPS} / 10{.}000 = 0{,}50$ setzt sich die stationäre Worst-Case-Platzverstärkung zusammen aus Wert-Log, `KeyRun`, `IndexCache` und Fix-Overhead [Verifiziert]:

  

$$\text{SA}_{\text{steady}} = \frac{F_{\text{frame}}}{1 - d} + \frac{B_{\text{KeyRun}} + B_{\text{IndexCache}}}{L} + \frac{2 \cdot \text{LOG\_SEG} + 2 \cdot C_{\max} + \text{RESERVE}}{L}$$

|**Profil (Zielbestand)**|**Logische Nutzlast L**|**Wert-Log Worst Case (d = 50 %)**|**`KeyRun` (Basis + ≤ 4 Deltas)**|**`IndexCache` (`Kind 4`)**|**Fix-Overhead (`2×Log + 2×Ckpt + RESERVE`)**|**Gesamt-Belegung**|**Stationäre Worst-Case-SA**|
|---|---|---|---|---|---|---|---|
|**`Micro`** (50k × 3.407 B)|162,5 MiB|341,8 MiB|2,6 MiB|53,1 MiB (Flat SQ8)|24,0 MiB (4 + 4 + 16)|421,5 MiB|**2,59×**|
|**`Edge`** (100k × 3.407 B)|324,9 MiB|683,6 MiB|5,1 MiB|123,8 MiB (SQ8 + HNSW)|88,0 MiB (16 + 8 + 64)|900,6 MiB|**2,77×**|
|**`Standard`** **/** **`Regulated`** (500k × 3.407 B)|1.624,6 MiB|3.418,1 MiB|25,7 MiB|618,9 MiB (SQ8 + HNSW)|264,0 MiB (64 + 8 + 192)|4.326,8 MiB|**2,66×**|
|**Grenzfall Telemetrie** (200 B PII, `grp = 16`)|L|5,12 × L (F = 2,56×)|~0,36 × L|~3,59 × L|profilabhängig|~9,07 × L + Fix|**≥ 9,07×** (`grp = 1`: **> 40×**)|

_(Rechenbasis:_ _`KeyRun`_ _36 B präfixkomprimiert × 1,5 Multi-Run-Faktor = 54 B/Key;_ _`IndexCache`_ _SQ8 400 B + HNSW 184 B [0 in_ _`Micro`__] + Text ~650 B + Vis/Meta 64 B [Verifiziert].)_

  

**Nachweis der** **`RESERVE`****-Unterdeckung:** Die bisherige Formel in `SPEC.md` §2.5 und `Format_9S.md` §6.9 lautet $B_{\min} = \lceil 1{,}15 \cdot (\text{MAX\_FILE\_BYTES} + \text{LOG\_SEGMENT\_BYTES} + 4\text{ MiB}) \rceil$ [Verifiziert]. Sie berücksichtigt nur **ein** `MAX_FILE_BYTES`-Segment und vergisst den gleichzeitig neu zu schreibenden `Kind 3`-`KeyRun` ($\le \text{MAX\_FILE\_BYTES}$)! Selbst bei minimalem schrittweisem Löschen — nach sofortigem Abwurf aller betroffenen `Kind 4`-Caches — müssen vor dem ersten `unlink` parallel auf die Platte passen: 1 umgelagertes `Kind 2`-Segment, 1 neuer `KeyRun`, 1 neues Log-Segment und **zwei** Checkpoints ($C_{\max} = 1 / 3 / 4$ MiB; allein TLV 6 `IdempotencyTable` belegt bei 65.536 Einträgen 1,5 MiB [Verifiziert]):

  

$$B_{\min,\text{neu}} = \left\lceil 1{,}15 \cdot \left(2 \cdot \text{MAX\_FILE\_BYTES} + \text{LOG\_SEGMENT\_BYTES} + 2 \cdot C_{\max}\right) \right\rceil, \quad \text{RESERVE}_{\min} = \left\lceil 1{,}33 \cdot B_{\min,\text{neu}} \right\rceil$$

|**Profil**|**`MAX_FILE` / `LOG_SEG` / `C_max`**|**Rohbedarf 1 Schritt**|**B_min_neu (+15 % FS-Meta)**|**Bisherige `RESERVE`**|**Differenz zu B_min_neu**|**Korrigierte `RESERVE` (1,33 × B_min_neu)**|
|---|---|---|---|---|---|---|
|**`Micro`**|4 / 2 / 1 MiB|12 MiB|14 MiB (13,8)|16 MiB|+2,2 MiB (unter 1,33×)|**20 MiB** (ceil = 19)|
|**`Edge`**|16 / 8 / 3 MiB|46 MiB|53 MiB (52,9)|64 MiB|+11,1 MiB (unter 1,33×)|**72 MiB** (ceil = 71; Empfehlung 80 MiB)|
|**`Standard`** **/** **`Regulated`**|64 / 32 / 4 MiB|168 MiB|**194 MiB (193,2)**|**192 MiB**|**−1,2 MiB (UNTERDECKT)**|**264 MiB** (ceil = 259)|

Auf einer **4-GiB-****`ext4`****-Partition** (`4.096 MiB`) verbleiben nach Abzug von `jbd2`-Journal (~~128 MiB),~~ ~~`ext4`~~~~-Metadaten (~~80 MiB) und 5 % Root-Reserve (`-m 5` = 205 MiB) etwa **`3.683 MiB`** nutzbar (`3.888 MiB` bei `-m 0`) [Verifiziert]. Bei reiner Daten-SA von `2,52×` (`1,07/(1 - d) + 0,38`, transient `2,90×` inkl. gleichzeitigem `IndexCache`-Rewrite vor Abwurf) passen bei `d = 50 %` maximal **`1.260 MiB`** (`Micro`, 30,8 %), **`1.240 MiB`** (`Edge`, 30,3 %) bzw. **`1.179 MiB`** (`Standard`, 28,8 %) reine Live-Nutzlast sicher auf die Partition [Verifiziert]. Eine pauschale Absenkung auf `d = 25 %` steigert die 4-GiB-Kapazität zwar auf `1.671 MiB` (40,8 %), treibt aber die stationäre Wert-Log-Schreibverstärkung bei 100 % Overwrite gemäß $\text{WA}_{\text{VLog}} = 1/d$ von **`2,00×`** **auf** **`4,00×`** und sprengt damit das 3,5×-WA-Ziel (vgl. Scavenger+, 2025, und WiscKey/Titan zum SA/WA-Tradeoff [Verifiziert]).

  

**Folgerung und Sackgassen-Bedingungen:** `RELOCATE_DEAD_RATIO_BPS = 5_000` bleibt im Normalbetrieb tragfähig, wird aber um einen **adaptiven Platzdruck-Trigger** (`RELOCATE_PRESSURE_DEAD_RATIO_BPS = 2_500` bei `< 15 %` Freiplatz oder `< 4 × RESERVE`) ergänzt [Soll]. Trotz korrigierter `RESERVE` läuft ein Nutzer in fünf Fällen in eine Sackgasse: (1) nicht-schrittweises Löschen über `M ≥ 2` Segmente vor dem ersten Doppel-Checkpoint (Lösung: strikt 1 Segment/Zyklus nach sofortigem `Kind 4`-Abwurf); (2) Fremdprozesse auf derselben Partition konsumieren die freigegebene `RESERVE` (`TOCTOU`, erfordert eigene Partition/Quota); (3) eine offene `BackupLease` blockiert das `unlink` (Lösung: Zwangsabbruch der `BackupLease` bei `ReadOnlyDegraded`); (4) eine `KeyRun`-Basis > `MAX_FILE_BYTES` wird monolithisch statt stückweise ersetzt; und (5) Inode-Erschöpfung (`statvfs.f_favail == 0`) blockiert `open(O_CREAT)` trotz freier Blöcke (Lösung: `free_inodes`-Prüfung in `open()`/`doctor`) [Soll].

  

**Stützung der Empfehlung:** Analytische Nachrechnung auf Contextra-Profilkonstanten (`SPEC §2.5`, `Format_9S §6.9`) sowie Primärquellen (WiscKey FAST '16, Scavenger+ 2025, TiKV Titan).

  

---

### B-9 — Leseverstärkung unter `O_DIRECT` und Bloom-Dimensionierung

**Urteil: Bestätigt** [Verifiziert].

  

**Prüfung:** Der Zielentwurf nennt zwar die maximale Sondierungszahl (`≤ 10` Blöcke ohne Bloom in §6.12 `KeyRunSet`), streicht aber Bloom-Filter bis `M3` (§2.4(k), §4.3) und rechnet **keine** Byte-Leseverstärkung unter 4-KiB-`O_DIRECT` vor [Verifiziert]. Die Nachrechnung widerlegt den Verzicht auf Bloom-Filter eindeutig: Unter `O_DIRECT` liest jeder Cache-Fehlschlag mindestens eine physische 4-KiB-Seite (`IO_ALIGN = 4_096`), was bei vier Delta-Läufen plus Basis ohne Bloom-Filter bis zu `44 KiB` (11 IOs) pro Punktlesen und `20–40 KiB` (5–10 IOs) pro Negativ-Lookup erzwingt [Verifiziert]:

  

|**Nutzlasttyp**|**Cache-Treffer (S3-FIFO / RAM)**|**Warm-Fence ohne Bloom (5 Data + 1 Val = 24 KiB)**|**Voll-Kalt ohne Bloom (10 Index + 1 Val = 44 KiB)**|**Warm-Fence mit 10-Bit-Bloom (FPR 0,82 %: 8,1 KiB)**|**eMMC-Latenz Warm-Fence (0,25 ms/IO): ohne vs. mit Bloom**|
|---|---|---|---|---|---|
|128 B Inline (`subject = 0`)|0 B (0×)|20 KiB (**160,0×**)|40 KiB (**320,0×**)|4,1 KiB (**33,1×**)|1,25 ms vs. **0,26 ms**|
|200 B Telemetrie (PII)|0 B (0×)|24 KiB (**122,9×**)|44 KiB (**225,3×**)|8,1 KiB (**41,6×**)|1,50 ms vs. **0,51 ms**|
|512 B Kurz-Chunk|0 B (0×)|24 KiB (**48,0×**)|44 KiB (**88,0×**)|8,1 KiB (**16,3×**)|1,50 ms vs. **0,51 ms**|
|1.871 B Text-Chunk|0 B (0×)|24 KiB (**13,1×**)|44 KiB (**24,1×**)|8,1 KiB (**4,5×**)|1,50 ms vs. **0,51 ms**|
|3.407 B Chunk + 384d `f32`|0 B (0×)|24 KiB (**7,2×**)|44 KiB (**13,2×**)|8,1 KiB (**2,4×**)|1,50 ms vs. **0,51 ms**|
|**Negativ-Lookup (nicht vorhanden)**|0 B|**20 KiB (5 IOs)**|**40 KiB (10 IOs)**|**0,2 KiB (0,04 IOs)**|**1,25 ms vs. 0,01 ms (> 100×)**|

Bei **Bereichsabfragen** (`ScanCursor`) über `R = 100` bzw. `R = 1.000` Schlüssel (~~110 Einträge je 4-KiB-~~~~`KeyRun`~~~~-Datenblock) bleibt der reine Schlüsselscan mit~~ ~~`20 KiB`~~ ~~(~~~~`RA = 6,4×`~~~~) bzw.~~ ~~`56 KiB`~~ ~~(~~~~`RA = 1,8×`~~~~) kompakt [Verifiziert]. Werden Werte mitgelesen, schlägt die bekannte WiscKey-Zufallsstreuung im Wert-Log durch (~~~~`420 KiB`~~ ~~bzw.~~ ~~`4.056 KiB`~~ ~~Disk-I/O): Bei~~ ~~`3,4-KiB`~~~~-Chunks ist~~ ~~`RA = 1,22–1,26×`~~ ~~sehr gut, bei~~ ~~`200-B`~~~~-PII-Sätzen explodiert sie auf~~ ~~`20,8–21,5×`~~ ~~(~~250 ms auf eMMC für `R = 1.000` [Verifiziert]), weshalb Vollscans zwingend `log_scan` in Plattenreihenfolge nutzen müssen [Soll]. Beim **Top-****`3·k`****-****`f32`****-Rerank** (`get_many_sorted`) liefert ein gemeinsamer 4-KiB-Abruf pro Kandidat sowohl den `f32`-Vektor als auch den Anzeigetext (`RA = 1,20×` gemeinsam, `2,67×` nur `f32`): Auf NVMe (QD4) liegen `k = 10..100` bei `0,30–3,00 ms`, auf eMMC 5.1 (QD1, 3.000–5.000 IOPS) aber bereits bei **`6,0–9,9 ms`** (`k = 10`), **`12,0–19,8 ms`** (`k = 20`, unter Schreiblast 10–25 ms [Verifiziert]) und **`30,0–49,5 ms`** (`k = 50`) — was die Deaktivierung des `f32`-Disk-Reranks im `Micro`/L1-Pfad zwingend bestätigt [Verifiziert].

  

**Bewertung der Dimensionierung:** `KEYRUN_MAX_DELTAS = 4` ist genau dann richtig dimensioniert, wenn jeder `KeyRun` ab Welle 1 einen **10-Bit-Cache-Line-Blocked-Bloom-Filter** trägt (`~1,25 B/Key`: nur `61 KiB` bei 50k Keys in `Micro`, `122 KiB` bei 100k in `Edge`, `1,19 MiB` bei 1 Mio. Keys [Verifiziert]). Bei Cache-Line-geblockten 512-Bit-Blöcken steigt die effektive FPR durch Blockvarianz minimal von `0,82 %` (klassisch) auf ca. `1,1–1,2 %` (`~8,2 KiB` statt `8,13 KiB` Erwartungswert), spart aber durch exakt einen L1-Cache-Line-Zugriff CPU-Zyklen und nutzt für Dokumentschlüssel die bereits vorhandenen `BLAKE3-128`-Bits ohne jegliches Zusatz-Hashing (~150 LoC, 0 neue Crates) [Statisch geprüft].

  

**Stützung der Empfehlung:** Analytische Nachrechnung (`O_DIRECT` 4 KiB), Contextra-Messdaten (`eMMC` 10–25 ms / NVMe) und Primärquelle WiscKey (FAST '16).

  

---

### B-10 — Überlauf des Idempotenzfensters

**Urteil: Teilweise** [Verifiziert].

  

**Widerspruch zur Prämisse:** `Format_9S.md` benennt den Überlauffehler bereits konkret in §6.6 (`RT-05`) und §6.12 als `RejectReason::IdempotencyExpired { issued_at: CommitSeq, window_floor: CommitSeq }` [Verifiziert].

  

**Bestätigte sachliche Lücken:** Es fehlen jedoch die Ring-Zählregel bei gemischten Commits sowie das Zustandsabgleich-Verfahren. Würde `window_floor` pauschal über `latest_seq - IDEMPOTENCY_WINDOW` berechnet, würden unkeyed Robotik-Beobachtungen (`idempotency: None`) bei 1.000 Commits/s ein `16.384`-Fenster (`Micro`) schon nach `16,4 s` (bei 200 Commits/s nach `81,9 s`) überlaufen lassen [Verifiziert]. Deshalb darf der Ringpuffer **ausschließlich Commits mit** **`idempotency: Some(key)`** zählen (`Micro` 16.384 Einträge = `384 KiB` TLV 6 / `0,88 MiB` RAM im 2-MiB-Pool; `Edge+` 65.536 Einträge = `1,50 MiB` TLV 6 / `3,50 MiB` RAM im 8-MiB-Pool [Verifiziert]). Bei Verdrängung des ältesten Eintrags `(old_id, old_seq)` rückt `window_floor = max(window_floor, old_seq + 1)` vor und wird im Checkpoint TLV 6 persistiert. Damit deckt das Fenster bei typischer B2B-RAG-Last (`10` keyed Commits/s) **`27,3 min`** **(****`Micro`****)** bzw. **`109,2 min`** **(****`Edge+`****)** ab, und selbst bei `200` keyed Commits/s verbleiben `81,9 s` bzw. `5,5 min` — mehr als das 150-Fache eines `reload_cold()` (`< 500 ms`) [Verifiziert].

  

Nach `DurabilityOutcomeUnknown` prüft der Aufrufer zunächst `health()`, führt bei `Poisoned` zwingend `reload_cold()` aus und wiederholt mit **identischem** `IdempotencyKey`. Erhält er `IdempotencyExpired`, ist eine ungeprüfte Wiederholung mit neuem Schlüssel verboten; stattdessen liest er den Ist-Zustand über einen frischen `Snapshot`: Bei OCC-Schreibvorgängen (`ExpectedVersion::Exactly(v)` oder `Absent`) beweist `actual_version == expected`, dass der alte Commit nicht stattfand (sicherer Neuversuch mit frischem `IdempotencyKey` und derselben `ExpectedVersion`), während ein passender Inhalts-Digest bei `actual_version > expected` die Ausführung bestätigt. Zustandsidempotente Operationen (`Delete`, `SetRetentionPin`, `SetRegister`, `plan_erase`) werden direkt gegen den `Snapshot`-Ist-Zustand abgeglichen; nicht-OCC-Schreibvorgänge ohne deterministischen Schlüssel bleiben nach `IdempotencyExpired` unauflösbar und sind daher in kritischen Aufrufer-Pfaden zu verbieten [Soll].

  

**Stützung der Empfehlung:** Analytische Nachrechnung, Contextra-Signaturen (`Format_9S.md` §6.12) und allgemeine Transaktionspraxis [Ungeprüft / Erfahrungswert].

  

---

## 4. Weitere Befunde (Z-1 bis Z-10)

### Z-1 — Testsuite als Negativbeleg: Ungetestete Fehlerklassen am HEAD

**Urteil: Bestätigt** [Verifiziert].

  

Die Inventarisierung aller fünf Store-Testgruppen (`tests/fault/` 12 Dateien, `tests/core/` 112 Dateien, `tests/stress/` 9 Dateien, `tests/loom_*.rs` 3 Dateien, `tests/differential/` 4 Dateien) sowie `crates/contextra-store/src/lib.rs:39–103` [Verifiziert] zeigt, dass Format 8 zwar einfaches WAL-`EIO`, einfaches `fsync`-`EIO` (`tests/fault/durability_outcome_typed.rs:21`), `PartialWrite` (`tests/fault/group_commit_actor.rs:157–158`), VFS-`ENOSPC` (`tests/core/wal_reserve.rs:43–49`), vereinzeltes `sync_dir`-Fehlschlagen (`tests/core/wps_erase_segments.rs:460–471`), Bitflips und `SIGKILL` (`tests/stress/chaos_power_cut.rs:148`) injiziert [Verifiziert]. **Systematisch NICHT injiziert** werden jedoch sechs für Format 9S zentrale Fehlerklassen: (1) Linux-`errseq_t`-`fsyncgate` mit als „clean“ markiertem Page-Cache und fälschlichem `Ok`-Retry (`FsyncEioCleanCache`, Rebello et al. / Redis `#16564`); (2) Multi-Sektor-Reordering über 8-Sektor-Frames (`crash_prefix_enumeration.rs:509–513` prüft nur `Truncate`/`ZeroTail`/`Flip` [Verifiziert]); (3) Verzeichnis-Rollback nach `unlink` ohne `sync_dir` relativ zum `DeletionProof`; (4) echtes 100-%-volles `ext4`-Loopback mit `erase` bis `Purged` (`B-50c` offen [Verifiziert]); (5) Wanduhr-Sprünge unter laufender Löschfrist und Backup-Restore-Vetos (`RT-07`/`RT-14`); sowie (6) produktive Loom-Läufe auf `lsm`/`manifest`/`erasure`, da `crates/contextra-store/src/lib.rs:62–103` nahezu den gesamten Store unter `cfg(contextra_loom)` ausblendet [Verifiziert].

  

### Z-2 — Record-4-KiB-Grenze in Gruppenframes (`D-207` vs. `Format_9S`)

**Urteil: Bestätigt** [Verifiziert].

  

`D-207` §3.7.1 sichert ausdrücklich zu: „Records ≤ 4 KiB kreuzen keine 4-KiB-Grenze“ [Verifiziert]. `Format_9S.md` §6.5 packt hingegen alle Records einer Gruppe 8-B-ausgerichtet unmittelbar hintereinander und nullt erst das Gruppenende auf 4 KiB [Verifiziert]. Bei 16 Records à `3.576 B` überqueren 15 von 16 Records eine 4-KiB-Seitengrenze und verdoppeln damit beim `O_DIRECT`-Punktlesen die Disk-Last von 4 KiB auf 8 KiB. Lösung: Ein expliziter `RecordKind::Pad = 0`-Füllrecord vermeidet 4-KiB-Grenzschnitte für Records `≤ 3.840 B`, sobald der verbleibende Seitenrest `≤ 512 B` (≤ 12,5 % Raumaufschlag) beträgt; ansonsten liest `Lsn` sauber `ceil(((off % 4096) + len) / 4096)` Seiten [Soll; Erfahrungswert].

  

### Z-3 — `B-548` Doppelbelegung und rotes `D-109`-Gate am HEAD (`lsm/reserve.rs:82`)

**Urteil: Bestätigt** [Verifiziert].

  

`crates/contextra-store/BACKLOG.md` belegt die Kennung `B-548` doppelt: einmal für das aktuell **rote Architektur-Gate** `d109_kein_sync_all_ausserhalb_sys` (`tests/arch/tests/arch.rs:250`, verursacht durch den direkten `file.sync_all()`-Aufruf in `crates/contextra-store/src/lsm/reserve.rs:82`) und einmal im `P03`-Abschnitt für den `wal_bench`-Defekt (`benches/wal_bench.rs` / `memtable_bench.rs:122`) [Verifiziert]. `Format_9S.md` §7 Punkt 2(a) vermengt beide (`der wal_bench-Defekt (reserve.rs sync_all)`), und `SPEC.md` §5.1 meldet `EraseReserve::fill()` (`427667c71`) als umgesetzt ohne Hinweis auf das rote Gate [Verifiziert]. Zudem fehlt in `crates/contextra-store/src/wal/mfw5.rs` die in `SPEC.md` §5.1 genannte Konstante `WAL_ZERO_BUF_BYTES` (dort steht nur `STREAM_READ_CHUNK_BYTES = 1 MiB` in Zeile 37; ob sie in `wal/mod.rs` liegt, blieb mangels vollständigem Dateiabdruck `[Ungeprüft]`) [Statisch geprüft].

  

### Z-4 — Interne Widersprüche in `SPEC.md` über `D-209` §8 hinaus

**Urteil: Bestätigt** [Verifiziert].

  

Vier Stellen in `docs/SPEC.md` widersprechen `SPEC.md` §5.9 (`D-209`) unmittelbar: Erstens fordert §4.1 `R-8` noch „Jede Prüfsumme eines Datensatzes bezieht `store_id`, `segment_id` **und Offset** ein“, obwohl `XXH3-64` (`X`) nach §5.3/§5.6/§5.9 adressunabhängig ohne Offset gerechnet wird [Verifiziert]. Zweitens beschreiben §5.3 (Tabelle `log-<id>.cseg`) und §9.1 (`Log-Kette`) die `BLAKE3-128`-Kette weiterhin „über … **Inhalt**“, während §5.3 („Frame“) und §5.9 Nr. 4 sie nur über Frame-Kopf plus `X_1 … X_r` bilden [Verifiziert]. Drittens nennen Kopfzeile und §1 als aktive Entscheidungen noch „`D-180` bis `D-208`“ (Rev. 22), obwohl `ENTSCHEIDUNGEN.md` bereits Rev. 23 mit `D-209` führt [Verifiziert]. Viertens nennt §2.5 für `Edge` „`≥ 64 MiB` (Vorgabe `128 MiB`)“, während Anhang A, `D-207` §3.7.3 und `Format_9S.md` §5.4/§6.9 ausschließlich `64 MiB` angeben [Verifiziert].

  

### Z-5 — Fehlende Invariante `INV-DELETE-2` im Register `SPEC.md` §4.2

**Urteil: Bestätigt** [Verifiziert].

  

`SPEC.md` §4.2 (`INV-VIEW-2`), §5.7 Punkt 3, §5.9 Nr. 2, `D-209` §1 und `Format_9S.md` §6.3/§6.7 berufen sich normativ auf `INV-DELETE-2` (sofortige Löschwirkung über Live-`ReadGate`-Prüfung auch für laufende Snapshots), doch in der Registertabelle `SPEC.md` §4.2 springt die Nummerierung direkt von `INV-DELETE-1` auf `INV-DELETE-3` — `INV-DELETE-2` fehlt vollständig [Verifiziert].

  

### Z-6 — Weitere Normenwidersprüche zwischen `SPEC.md`, `D-207`, `CLAUDE.md`, `capabilities.toml` und `deny.toml`

**Urteil: Bestätigt** [Verifiziert].

  

Erstens trägt `D-207` §3.7.1 Schritt 3 noch das veraltete Group-Commit-Fenster „**500 ms**“ statt `250 µs` (`D-209` §8), und der Prosa-Absatz unter der Tabelle in `D-207` §3.6.4 behauptet noch „`X` und `M_rec` werden am Zielort neu berechnet“, im Widerspruch zur eigenen Tabellenzeile darüber [Verifiziert]. Zweitens widerspricht die Streichung von `contextra-checkpoint` (`Format_9S` `W-01`) der Rang-1-Festlegung in `SPEC.md` §2.3/§3.1/§7.2 und `capabilities.toml`, solange `SPEC.md` nicht nachgezogen wird [Verifiziert]. Drittens meldet `CLAUDE.md` „aktuell 13“ Fassadenmethoden auf `Contextra`, `SPEC.md` §9.3 und `D-199` hingegen „aktuell 16 Methoden + 2 freie Funktionen“ [Verifiziert]. Viertens erlaubt `deny.toml` (`TRANSITION E29` bis `2027-04-30`) `tokio` in Ring-0-Crates (`contextra-ports`, `contextra-text`, `contextra-vector`), die `capabilities.toml` ausschließt (nur `tests/arch/src/lib.rs:106–129` trägt befristete Dev-Ausnahmen) [Verifiziert]. Fünftens bestehen bekannte Übergangsabweichungen bei `KdfParams::DEFAULT` (`p = 1` statt `p = 4`, `B-302`) und `Cargo.toml`-Lizenz (`MIT OR Apache-2.0` vs. Dual-Licensing `B-30`) [Statisch geprüft].

  

### Z-7 — Nicht nachgezogenes Format-9S-Delta in `D-207` §3.6 (`W-04`)

**Urteil: Bestätigt** [Verifiziert].

  

`Format_9S.md` §6.5 & §11.1 (`W-04`) erweitert das binäre Plattenformat gegenüber `D-207` §3.6.4–3.6.6 um `key_version: u64` im `KeyRunEntry`, `RecordKind` `7..=9`, `RecordFlags` Bit 1 (`RETENTION_PINNED`), `SegmentHeader` Flag Bit 2 (`MULTI_COLLECTION_CACHE`) und Checkpoint TLV Typ 10 (`RetentionPins`) [Verifiziert]. Da `SPEC.md` §5 `D-207` §3.6 als maßgebliche Formatquelle benennt, ist dieser Stand vor Welle 0 zwingend in `D-207` §3.6 zu überführen [Soll].

  

### Z-8 — Zusagen ohne maschinelles Gate

**Urteil: Bestätigt** [Verifiziert].

  

Während `tests/arch` heute bereits Layering (`lib.rs:303–326`), `D-93` (`lib.rs:861`), `D-109`-Sync-Ausnahmen (`lib.rs:939–980`), `R-2`-Schlüsseltypen (`arch.rs:288`) und `tools/checks/docs_consistency.py` (`K1`–`K10`, Sprachgate `WORDING` ab Zeile 71 mit u. a. „spurlos“, „unwiderruflich gelöscht“, „rechtssicher gelöscht“ — weitere Zeilen im Auszug abgeschnitten `[Ungeprüft]`) prüft [Verifiziert], besitzen sieben normative Kernzusagen laut `tests/arch/BACKLOG.md` noch **kein durchsetzendes CI-Gate**: (1) `await_holding_lock`, `await_holding_refcell_ref` und `string_slice` im `-F`-Clippy-Gate (`B-950` offen; ohne `string_slice` drohen UTF-8-Panics auf Umlauten); (2) Zufalls-Hash-Konstruktoren in `clippy.toml` (`B-44e`) und `f64`-Ausschluss in Store-Entscheidungslogik (`R-3`); (3) statisches `RankedMutex`/`LockScope`-Gate (`B-950`, `R-5`); (4) automatisierte CycloneDX-1.6-SBOM-Prüfung (`B-950`, `R-7`); (5) maschineller Konstantenabgleich von `SPEC` Anhang A gegen `contextra-types` (`R-14`, `docs_consistency.py` prüft nur `STORE_FORMAT`); (6) `INV-EGRESS-1`-Gate gegen `std::net`/HTTP-Crates im Kern-/Robotik-Graphen; sowie (7) AST-basiertes API-Surface-Gate (`B-952`), Ent-Ignorieren von `D-94` Teil 2 (`B-951`) und ein Gate gegen reine Loom-Attrappen (`P18`) [Verifiziert].

  

### Z-9 — Nahtstellen Kern–Indizes: Grenzen von „Indizes sind ersetzbarer Cache“ (`INV-CACHE-1/2`)

**Urteil: Bestätigt (vier Nahtstellen-Risse)** [Statisch geprüft]. _(Hinweis: Direkte Codezeilen aus_ _`contextra-engine/src/apply/vis_table.rs`_ _und_ _`search/scope.rs`_ _waren im Auszug nicht vollständig enthalten und bleiben_ _`[Ungeprüft]`__; die Befunde stützen sich unmittelbar auf_ _`Format_9S.md`_ _§6.11,_ _`SPEC.md`_ _§5.2/§6.1/§9.1 und_ _`contextra-engine/BACKLOG.md`__.)_

  

Erstens behandelt `Format_9S.md` §6.11 alle fünf `IndexKind`-Dateien beim Kaltstart identisch als asynchron neu aufbaubar [Verifiziert], während `contextra-engine/BACKLOG.md` (`D-184`) ausdrücklich fordert, keinen Hintergrund-Rebuild mit vorläufigen Treffern zuzulassen, solange Taint fehlt [Verifiziert]. **Trennung in zwei Sichtklassen:** `IndexKind::Visibility` (`VisTable`) und `IndexKind::Metadata` (ACL & Taint) bilden die Klasse **`MandatorySync`** und müssen bei fehlender Cache-Datei **synchron vor dem ersten Treffer** rekonstruiert werden (währenddessen 0 Treffer + `DegradedSignal::SecurityIndexRebuilding`); nur `Text`, `Vector` und `Graph` (`RankingAsync`) dürfen asynchron nachbauen [Soll]. Zweitens entsteht durch das von `visible_seq` entkoppelte `CommitApplier::apply` auf dem `ComputePool` ein **Stale-Read-Fenster**, in dem `Snapshot::seq() = S` gepinnt wird, während `VisTable`/Taint noch bei `applied_seq = S - 1` stehen; Such-Snapshots müssen deshalb auf `min(snapshot.seq(), engine_applied_seq)` klemmen (mit `DegradedSignal::IndexCatchingUp`) [Soll]. Drittens liegen `Kind 4`-Dateien unter dem `Store-DEK`, und _Ghost Vectors_ (`arXiv:2606.18497`) belegt, dass selbst aus Embeddings ohne Finetuning 25,5 % Personennamen und 46,4 % Ortsangaben rekonstruierbar sind [Verifiziert] — `execute_erase(..., Purged)` muss betroffene `Kind 4`-Dateien deshalb zwingend bereinigen oder vor dem Doppel-Checkpoint per `unlink + sync_dir` entfernen [Soll]. Viertens muss ein `Kind 4`-Rebuild im `128-MiB`-`Micro`-Profil (`Text im RAM = 0 MiB`, `Umlagern/Indexbau = 8 MiB`) strikt blockweise über `log_scan` gegen `BudgetLedger` streamen, und die persistente Graph-Löschqueue (`INV-DELETE-1`) gehört in Wert-Log-Records statt in ableitbare `Kind 4`-Caches [Soll].

  

### Z-10 — Kritischer Konstruktionswiderspruch: `index_key_hash` (`BLAKE3-128`) vs. `ScanCursor`

**Urteil: Bestätigt** [Verifiziert].

  

`Format_9S.md` §6.5 legt fest, dass im `KeyRun` ausschließlich `index_key_hash = BLAKE3-128(index_key, key)` steht (`B-500`), fordert aber unmittelbar darunter sortierte 4-KiB-Datenblöcke mit Präfixkompression (`shared: u16`, `unshared: u16`, `key_suffix`) sowie in §6.12 `PointerTable::range(KeyRange)` und `Snapshot::cursor(KeyRange)` [Verifiziert]. Da `BLAKE3-128` jede lexikografische Ordnung und gemeinsame Präfixe vollständig zerstört, komprimiert `shared` im Mittel 0 Bytes und jeder Bereichs- oder Präfixscan über Collections/Generationen liefert falsche Ergebnisse.

  

**Lösung unter vollem Erhalt von** **`B-500`** **(kein PII-Klartext im Index) und ohne** **`Micro`****-Budgetbruch:** `PointerTable` (weiterhin hart auf `ProfileLimits::pointer_table_bytes = 2 MiB` in `Micro` gekappt) und `KeyRun` nutzen einen einheitlichen **25-Byte-Kompositschlüssel** **`IndexKey([u8; 25])`**: `col_id_be(4) ‖ ns(1) ‖ body(20)` mit `ns = 1` für geordnete Chunk-Slots (`gen_id_be ‖ slot_id_be ‖ 0[12]`, volle Präfixkompression `shared ≈ 9–11 B` und `ScanCursor`-Ordnung), `ns = 2` für PII-freie `DocManifest`-Hashes (`0[4] ‖ BLAKE3-128(index_key, doc_key)`, O(1)-Punktlesen + Collection-weiter Manifest-Scan) und `ns = 3` für interne geordnete Systemschlüssel (nur `subject_id == 0`, `INV-INLINE-1`) [Soll].

  

---

## 5. Einfügefertige Textbausteine für `docs/Contextra-Store_Format_9S.md`

Alle folgenden Abschnitte entsprechen Gliederung, Ton, `INV-`-Schema und Rust-1.89-Signaturregeln (`; // Rumpf entfällt`, Zero-Panic, kein `#[allow]`, kein `tokio`, kein `f64` in Entscheidungslogik) von `docs/Contextra-Store_Format_9S.md` [Soll].

  

### Baustein 5.1 — Dateierzeugungs-, Aktivierungs-, Publikations- und Löschprotokoll (`B-1`, `B-2`)

**Einfügeanker:** Als neuer Abschnitt **§6.5a** unmittelbar **hinter** Abschnitt **§6.5 („Byte-Formate (Format 9S) und Delta zu** **`D-207 §3.6`****“)** einfügen; in Tabelle §5.4 Zeile `log-/idx-{id:016x}.cseg` ergänzen: `Pre-Warming/Aktivierung/Sync-Regel siehe §6.5a`.

  

### 6.5a Dateierzeugungs-, Aktivierungs-, Publikations- und Löschprotokoll (`INV-PUB-1..3`, `INV-DELETE-6`)

Da Format 9S ohne `MANIFEST` und ohne `rename` publiziert, hängt die Crash-Konsistenz jeder neuen und jeder entfernten Datei vollständig von expliziten `fsync`/`fdatasync`- und `sync_dir`-Barrieren ab (`fsync(2)`, Pillai et al. OSDI '14). Alle Syscalls laufen ausschließlich über `contextra-sys` (`Vfs9`, `R-4`).

  

#### 1. Vollständige Dateierzeugungs- und Publikationsfolge je Dateiart

|**Dateiart**|**Schrittfolge (strikt sequenziell, jede Barriere fail-closed)**|**Absturzzustand vor Barriere**|**Absturzzustand nach Barriere**|
|---|---|---|---|
|**Erstinitialisierung** (`store.sb`, `.dirlock`, `RESERVE`, `keys/*`)|`open(O_CREAT\|O_EXCL\|O_CLOEXEC)` → Inhalt / `fallocate(0)` → `fsync(file)` → `close_checked` (außer `.dirlock`) → `sync_dir(parent)` für `data_dir` und `keys/`|Unvollständiger Store; erneutes `open()` bricht mit `CorruptSuperblock` ab oder legt sauber neu an|Vollständiger leerer Store mit gültigem Slot 0|
|**Aktives Log-Segment** (`log-{id:016x}.cseg`, Art 1 — Pre-Warming & Aktivierung)|**Phase A (Pre-Warming in** **`ctx-maint`** **ab 50 %):** `open(O_CREAT\|O_EXCL\|O_CLOEXEC)` → `write_zeroes_hw` (Linux ≥ 6.17) bzw. 4-KiB-Software-Prezero über `LOG_SEGMENT_BYTES` (inkl. Seite 0–1 `0x00`) → `fsync(file)` → `sync_dir(data_dir)` → Übergabe als `PrewarmedSegment`. **Phase B (Aktivierung in** **`ctx-commit`****):** Erst nach `fdatasync` der letzten Gruppe des Vorgängersegments: Seite 0 (`SegmentHeader` mit `prev_seg_chain`) schreiben → `fdatasync(file)` → ab hier Gruppen-`pwrite` + `fdatasync`.|Absturz in Phase A oder vor `fdatasync(Seite 0)`: Datei fehlt oder `0..8192 == 0x00` ohne Folgesegment → gilt als unaktiviert und wird beim `open()` als Waise entfernt|Verzeichniseintrag und aktivierter Segmentkopf dauerhaft; Kette nahtlos ab `prev_seg_chain` nachspielbar|
|**Versiegelte Segmente** (`log-` Art 2, `idx-` Art 3/4)|`StagedFile::create` (`open(O_CREAT\|O_EXCL\|O_CLOEXEC)`) → Blöcke + Header/Footer schreiben → `fsync(file)` → `close_checked` → `sync_dir(data_dir)` → erzeugt `DurableFileWitness` (`INV-PUB-1`)|Unreferenzierte Datei im Verzeichnis; beim `open()` nach Log-Replay als Waise entfernt|Datei samt Verzeichniseintrag dauerhaft; erst durch folgenden Checkpoint sichtbar|
|**Checkpoint & Superblock-Publikation** (`ckpt-{id:016x}.cckp`, `store.sb`)|Alle neuen Segmente als `Vec<DurableFileWitness>` sammeln → `ckpt-{id:016x}.cckp` schreiben → `fsync(ckpt)` → `close_checked` → `sync_dir(data_dir)` → inaktiven Slot `(gen + 1) & 1` in `store.sb` (4.096 B, Offset 0 oder 4.096) schreiben → `fdatasync(store.sb)` (optional `RWF_ATOMIC`) → `ViewCell::store`|Absturz vor `fdatasync(store.sb)`: alter Superblock-Slot bleibt vollständig gültig; neuer `ckpt` und neue Segmente werden beim `open()` entfernt|Neuer Superblock-Slot gewinnt durch höhere `generation`; alle referenzierten Dateien sind garantiert im Verzeichnis und vollständig auf Disk|
|**Altdatei-Entfernung** (regulär & `erase --stage purged`)|Erst nach `fdatasync(store.sb)` (bei `erase`: nach zwei Checkpoints `N` und `N+1`, `INV-DELETE-4`) und Freigabe aller `FileLease`s / `BackupLease`s: `hardlink_count == 1` prüfen (`D-193` Nr. 6) → `unlink(path)` je Altdatei (`ENOENT` = idempotent `Ok`) → `sync_dir(data_dir)` → erst danach `verify_erased` → `RecordKind::EraseComplete` + `fdatasync` → `DeletionProofV4` signieren (`INV-DELETE-6`)|Absturz vor `sync_dir`: Altdatei kann nach Stromausfall wieder erscheinen; der offene Löschauftrag im Checkpoint (TLV 5) wiederholt `unlink + sync_dir` beim nächsten `open()` idempotent|Entfernen ist im Verzeichnis dauerhaft; kein Stromausfall lässt Altdateien im aktiven `data_dir` wiederauftauchen|

#### 2. Verbindliche Fehlersemantik bei `fsync`, `sync_dir`, `close` und `unlink`

1. **`EIO`** **bei** **`fsync`****,** **`fdatasync`****,** **`sync_dir`** **oder** **`close_checked`****:** Sofortiger Übergang in `Health::Poisoned` (`fsyncgate`, Rebello et al. USENIX ATC '20) — niemals ein zweiter Sync-Versuch auf demselben FD, da Linux betroffene Page-Cache-Seiten als clean markiert und ein Retry fälschlich `Ok` liefert. Im Löschlauf entsteht weder `EraseComplete` noch `DeletionProofV4` (`Err(StoreError::ErasureIo { stage: ErasureIoStage::DirSync, os_errno })`).
    
2. **`ENOSPC`** **bei Dateianlage,** **`fallocate`****,** **`fsync`** **oder** **`sync_dir`****:** Sofortiger Übergang in `Health::ReadOnlyDegraded`, Freigabe von `RESERVE` (`unlink` + `sync_dir`), Fortsetzung ausschließlich von Lese- und Löschoperationen (`INV-ENOSPC-1`).
    
3. **`DirSyncStatus::UnsupportedOnPlatform`****:** Auf Linux (Tier 1) unzulässig → `open()` bzw. Publikation scheitert fail-closed mit `StoreError::UnsupportedFilesystem`. Ausschließlich auf Tier-2-Plattformen (Windows) zulässig und im `OpenReport` vermerkt.
    
4. **Geprüftes** **`close()`****:** `VfsFile9::close_checked(self: Box<Self>) -> io::Result<()>` prüft explizit den Rückgabewert von `close(2)` nach `fsync` (verhindert stille Fehlerverluste analog Pebble `#6203`).
    

#### 3. Neue Invarianten (`INV-PUB-3`, `INV-DELETE-6`)

- **`INV-PUB-3`** **(Verzeichnis-Barriere vor Aktivierung und Referenzierung):** Weder ein `SegmentHeader` eines neuen Log-Segments (Seite 0) noch ein `store.sb`-Slot darf geschrieben werden, bevor `fsync(file)` und `sync_dir(data_dir)` der Ziel- bzw. Checkpoint-Datei fehlerfrei zurückgekehrt sind.
    
- **`INV-DELETE-6`** **(Signierverbot vor Verzeichnis-Dauerhaftigkeit):** `RecordKind::EraseComplete` und `DeletionProofV4` dürfen erst entstehen, nachdem alle obsoleten Segmente (inklusive betroffener `Kind 4`-Caches) per `unlink` entfernt, `sync_dir(data_dir)` fehlerfrei abgeschlossen, `st_nlink == 1` auf verbleibenden Dateien bestätigt und `verify_erased` (Stufe 1 + 2) mit 0 Treffern bestanden wurden.
    

### Baustein 5.2 — Ausdrückliches Medien- und Torn-Write-Fehlermodell (`B-3`, `Z-2`)

**Einfügeanker:** Als neuer Abschnitt **§6.5b** unmittelbar **hinter** §6.5a einfügen.

  

### 6.5b Medien-Fehlermodell, Schreibeinheiten und Torn-Write-Abwehr (`B-3`, `Z-2`)

Format 9S verlässt sich für Datenintegrität nicht auf atomare 4-KiB-Schreibvorgänge des Datenträgers (`AWUPF ≥ 4 KiB` / `RWF_ATOMIC` ist rein optionale Härtung ab Linux 6.13 bei nachgewiesenem Hardware-`AWUPF`, Jeon et al. FAST '25).

  

#### 1. Verbindliche Mindestzusage des Datenträgers und Dateisystems

1. **Ehrliches** **`FLUSH`****/****`FUA`****:** Nach erfolgreichem `fsync`/`fdatasync` überleben alle geschriebenen Blöcke einen sofortigen Stromausfall (geprüft durch `contextra doctor` über `/proc/mounts` `barrier=1,data=ordered`, `/sys/block/<dev>/queue/fua` und `fsync`-Latenzprobe `< 20 µs` = Warnung).
    
2. **Powersafe Overwrite (PSOW) auf 4-KiB-Dateisystemblöcken:** Ein bei Stromausfall abgebrochener Schreibvorgang auf 4-KiB-Seite `p` verändert niemals Bytes auf einer bereits per `fdatasync` bestätigten, disjunkten 4-KiB-Seite `q != p` (SQLite PSOW-Definition, `ext4 data=ordered` / `XFS`). Innerhalb der gerade beschriebenen Seite `p` darf jeder 512-B-Sektor alte Bytes, neue Bytes, Nullen oder Müll enthalten.
    
3. **Keine Hardware-Multi-Sektor-Atomarität erforderlich:** Weder NVMe `AWUN` (gilt ohnehin nur im Normalbetrieb, nicht bei Stromausfall) noch NVMe `AWUPF`/`NAWUPF`/`NABSPF`/`NABO` > 512 B noch eMMC-5.1-`Reliable Write` (`EXT_CSD[222] REL_WR_SEC_C`, 512 B) sind für Korrektheit vorausgesetzt.
    
4. **`fallocate`****-Semantik:** `fallocate(0)` und `FALLOC_FL_ZERO_RANGE` erzeugen `EXT_UNWRITTEN`-Extents (keine physischen Nullen auf dem Medium; nach Journal-Verlust liest ein nicht konvertiertes Extent als `0x00`). `FALLOC_FL_WRITE_ZEROES` (Linux ≥ 6.17, prüfbar über `STATX_ATTR_WRITE_ZEROES_UNMAP`) allokiert geschriebene Extents und spart die Extent-Konversion beim `fdatasync`. Kein `fallocate`-Modus ersetzt `fsync`/`fdatasync`.
    

#### 2. Dateiartspezifisches Torn-Write-Fehlermodell und Prüfsummen-Fangnetz

|**Dateiart**|**Mögliche Teilschreibvorgänge bei Stromausfall**|**Fangende Prüfsumme / Schutzmechanismus**|**Deterministische Recovery-Folge**|
|---|---|---|---|
|**`store.sb`** (Slot 0: `0..4096`, Slot 1: `4096..8192`)|512-B-Sektorriss innerhalb des inaktiven 4-KiB-Slots (`(gen + 1) & 1`), Umordnung der 8 Sektoren des Slots|`BLAKE3-256` `H` (`4064..4096`) über `0..4064`, plus `mac_m` `M` bei Verschlüsselung; der aktive Slot liegt in einer disjunkten 4-KiB-Seite (PSOW)|Beschädigter neuer Slot wird verworfen; `open()` lädt den unveränderten aktiven Nachbar-Slot|
|**`log-*.cseg`** **Seite 0** (`SegmentHeader`, 4.096 B)|Teilweise geschriebener Header während Segmentaktivierung (Mischung aus non-zero- und `0x00`-Sektoren)|`BLAKE3-256` `H` (`4064..4096`); Unaktiviert-Regel verlangt exakt `0..8192 == 0x00` ohne Folgesegment|Non-zero Header mit defektem `H` → harter Abbruch `LogCorruption` (`INV-LOG-2`); reines `0x00`-Paar ohne Nachfolger → unaktiviert, als Waise entfernt|
|**`log-*.cseg`** **Frames** (`CFR9`, ≥ 4 KiB gepaddete Gruppen)|512-B-Shorn-Write im Header, mitten im Record-Rumpf (> 4 KiB) oder Multi-Sektor-Reordering innerhalb der letzten unbestätigten Gruppe|**Zweistufige Pflichtprüfung beim Replay (****`D-209`****):** (1) Header-`CRC-32` `C`; (2) für jeden Record `i = 1..r` zwingend `XXH3-64` `X_i` über die Rumpfbytes (und bei `cipher_id = 1` AEAD-Tag + `CMT-4`), weil `K` nur `frame[0..64] ‖ X_1 … X_r` bindet; (3) Kette `K` über Kopf + `X_1 … X_r` + `store_id ‖ seg_id ‖ off`|Bestätigte frühere Seiten sind unantastbar (`INV-LOG-1`). Versagt `C`, `X_i` oder `K` am unbestätigten Schwanz ohne späteres `durable_seq >= s` und ohne aktiviertes Folgesegment → sauberer Abriss bei Offset `o`, neues Segment, Zähler im `OpenReport`. Bei `durable_seq >= s` dahinter → `LogCorruption` (`INV-LOG-2`)|
|**`log-*.cseg`** **Art 2** (FADE-umgelagert) & **`idx-*.cseg`** **Art 3/4**|Abbruch mitten im Schreiben vor `DurableFileWitness` / `store.sb`-Umschaltung|Datei ist unsichtbar bis zum Superblock-Switch; danach zusätzlich `BLAKE3-256` Dateidigest im Checkpoint (TLV 1) + Block-`XXH3-64`/AEAD + `M_rec` (Art 2)|Vor Switch: beim `open()` als Waise entfernt. Nach Switch: Fehler in Art 2 → `LogCorruption`; in Art 3 (`KeyRun`) → Neuaufbau aus Log; in Art 4 (`IndexCache`) → `load() == Ok(None)`, Neuaufbau (`INV-CACHE-1`)|
|**`ckpt-{id:016x}.cckp`**|Abbruch vor `fsync + sync_dir` oder Teilübertragung|`BLAKE3-256` `D` am Dateiende, gespiegelt in `store.sb` Offset `64..96`|Ungültiger neuer Checkpoint → Rückfall auf den anderen `store.sb`-Slot (falls dessen Dateien vollständig sind, Meldung im `OpenReport`); sonst fail-closed|
|**`keys/subjects.kdb`** (2 Slots)|Sektorriss im neuen Epochen-Slot vor TPM-/KMS-Switch|AEAD-Tag + Slot-Digest; alter Epochen-Slot bleibt bis nach atomarem `EpochKeyAnchor`-Switch unverändert|Absturz vor Switch → alter Slot gültig; Absturz nach Switch → neuer Slot bereits per `fsync` dauerhaft|

**Record-4-KiB-Ausrichtungsregel in Gruppenframes (****`Z-2`****):** Kreuzt ein Record mit `total_len <= 3_840 B` in einem `CFR9`-Gruppenframe eine 4-KiB-Grenze und beträgt der verbleibende Rest der aktuellen 4-KiB-Seite `<= 512 B`, fügt `ctx-commit` einen `RecordKind::Pad = 0`-Füllrecord bis zur 4-KiB-Grenze ein (spart beim `O_DIRECT`-Punktlesen eine zweite 4-KiB-Seite bei ≤ 12,5 % Padding-Aufschlag). Andernfalls überquert der Record die Grenze, und `Snapshot::get` liest stets `ceil(((off % 4096) + len) / 4096)` ausgerichtete Seiten.

  

### Baustein 5.3 — Komposit-Indexschlüssel (`Z-10`), Grabstein-Semantik (`B-4`) und Blocked-Bloom (`B-9`)

**Einfügeanker:** Als neuer Abschnitt **§6.5c** unmittelbar **hinter** §6.5b einfügen; in §4.3 („Build-vs-Buy-Matrix“) den Satz „Bloom streichen“ durch „10-Bit-Blocked-Bloom ab Welle 1 aus `IndexKey` ohne Zusatz-Hashing (§6.5c)“ ersetzen und in §6.12 Abschnitt 7 `KeyRunSet::lookup`-Kommentar an `~2,05` Blöcke mit Blocked-Bloom anpassen.

  

### 6.5c Schlüsselschema, Grabstein-Semantik (`TOMBSTONE`) und Blocked-Bloom (`B-4`, `B-9`, `Z-10`)

#### 1. Strukturierter 25-Byte-Indexschlüssel (`IndexKey`, löst `Z-10` unter vollem Erhalt von `B-500`)

Da ein reiner `BLAKE3-128`-Hash jede lexikografische Sortierung und Präfixkompression zerstört, verwenden `PointerTable` (weiterhin hart auf `ProfileLimits::pointer_table_bytes` begrenzt) und `KeyRun` (`Kind 3`) einen einheitlichen, lexikografisch sortierbaren 25-Byte-Schlüssel (`IndexKey([u8; 25])`, Big-Endian für geordnete Ganzzahlen):

  

|**Offset**|**Länge**|**Feld**|**Bedeutung je Namespace**|
|---|---|---|---|
|0|4|`col_id_be`|`CatalogColId` Big-Endian (trennt Collections im geordneten Scan)|
|4|1|`ns`|`1 = ChunkSlot` (geordnet), `2 = DocManifestHash` (PII-frei gehasht), `3 = SystemKey` (geordnet ASCII, nur `subject_id == 0`)|
|5|20|`body`|**`ns = 1`****:** `gen_id_be(4) ‖ slot_id_be(4) ‖ 0x00[12]` (volle Bereichsscan- & Präfixkompressionsfähigkeit, `shared ≈ 9–11 B`). **`ns = 2`****:** `0x00[4] ‖ BLAKE3-128(index_key, doc_key)(16)` (0 Klartext-PII im Index, `B-500`, Punktzugriff + Collection-weiter Manifest-Scan). **`ns = 3`****:** `len(1) ‖ ascii_bytes(<= 19)` (nur interne System-/Katalogschlüssel, `INV-INLINE-1`).|

#### 2. Grabstein-Sichtbarkeit, Überdeckung und Elision (`INV-COMPACT-1`, `INV-TOMB-1`)

1. **Schreiben eines Grabsteins:** `BatchOp::Delete` schreibt `RecordKind::Tombstone` ins Wert-Log und fügt einen `PointerEntry` mit `PointerFlags::TOMBSTONE`, `commit_seq = s` und `key_version = KeyVersion::from_seq(s)` ein. Da `KeyVersion` direkt der streng monotonen `CommitSeq` der mutierenden Operation entspricht, bleibt OCC (`ExpectedVersion::Exactly`) auch nach späterer Grabstein-Elision vollständig ABA-frei.
    
2. **Überdeckungsregel (Punktlesen & k-Wege-Merge):** Über die geordnete Hierarchie `PointerTable` → Delta `d` (absteigend nach `covered_seq`) → … → Delta `1` → Basis sind für einen `Snapshot` bei `snap_seq` nur Einträge mit `entry.commit_seq <= snap_seq` kandidatenfähig. Unter allen Kandidaten desselben `IndexKey` gewinnt die höchste `commit_seq`; bei identischer `(index_key, commit_seq)` (FADE-Umlagerung desselben Records) gewinnt der jüngere Lauf (aktualisierte `Lsn`). Hat der Gewinner `PointerFlags::TOMBSTONE`, liefert `Snapshot::get` sofort `Ok(None)`, und `ScanCursor` überspringt den Schlüssel samt allen tieferen Versionen.
    
3. **Elisionsbedingung (****`INV-TOMB-1`****):** Ein Grabstein darf ausschließlich beim vollständigen Basis-Merge in `ctx-maint` entfernt werden, und nur wenn vier Bedingungen gemeinsam gelten: (1) keine tiefere Ebene existiert; (2) `entry.commit_seq < pin_registry.min_active_snapshot_seq()`; (3) keine aktive FADE-Umlagerung überlappt (BadgerDB `#2286`-Schutz über `relocation_tombstone_clamp_seq`); und (4) kein offener `EraseRequest` im Checkpoint (TLV 5) den Schlüssel referenziert.
    
4. **Kostenobergrenze für Bereichsabfragen:** Format 9S verzichtet bewusst auf Range-Tombstones (`DeleteRange` entfällt, da Collections über `GenerationId` in O(1) gewechselt werden). Gegen Punkt-Tombstone-Stürme greifen zwei Schutzmechanismen: Übersteigt der Grabstein-Anteil eines Delta-Laufs `TOMBSTONE_COMPACT_DENSITY_BPS = 2_000` (20 % [P]), löst `ctx-maint` analog Pebble einen vorzeitigen Basis-Merge aus, auch bei `delta_count < KEYRUN_MAX_DELTAS`. Zusätzlich zählt `ScanCursor` konsekutive Grabstein-Skips, prüft alle `DEADLINE_CHECK_STRIDE = 64` Skips `stop()` (`Err(DeadlineExceeded)`) und setzt ab `MAX_TOMBSTONE_SKIPS_BEFORE_HINT = 1_024` [P] ein atomares Hint-Flag (`tombstone_merge_hint`) für `ctx-maint`.
    

#### 3. Cache-Line-Blocked-Bloom-Filter in `Kind 3` (`KeyRun`) ohne Zusatz-Hashing (`B-9`)

Jeder versiegelte `KeyRun` (`Kind 3`, Deltas und Basis) enthält vor dem Fence-Block eine 4-KiB-ausgerichtete Blocked-Bloom-Sektion (`KEYRUN_BLOOM_BITS_PER_KEY = 10` [P], 512-Bit-/64-B-Cache-Line-Blöcke, `k = 7` Bits je Schlüssel, effektive FPR ~1,1–1,2 %).

  

- **Zero-Cost-Hash-Herleitung:** Für `ns = 2` (`DocManifestHash`) liefert `IndexKey::hash_halves()` die beiden 64-Bit-Hälften (`h1`, `h2`) direkt aus den 16 `BLAKE3-128`-Bytes ohne zusätzliches Hashing; für `ns = 1/3` liefert ein einziger `XXH3-64`-Aufruf (über `contextra-types`, 0 neue Crates) `h1` und `h2 = h1.rotate_left(31).wrapping_mul(0x9E37_79B9_7F4A_7C15)`.
    
- **RAM- und Disk-Kosten:** `1,25 B/Key` → `61 KiB` (50k Keys, `Micro`), `122 KiB` (100k Keys, `Edge`), `610 KiB` (500k Keys, `Standard`), `1,19 MiB` (1M Keys).
    
- **Wirkung unter 4-KiB-****`O_DIRECT`****:** Senkt kalte Punktlese-IOs bei Warm-Fence von `24 KiB` (6 IOs) auf `~8,1–8,2 KiB` (~~2,05 IOs, ~3× weniger RA) und kalte Negativ-Lookups (~~~~`ExpectedVersion::Absent`~~~~) von~~ ~~`20–40 KiB`~~ ~~(1,25–2,50 ms eMMC) auf `~~0,2 KiB` (~0,01 ms eMMC, > 100× schneller).
    
- **Erweiterter** **`KeyRun`****-Footer (96 B):** Offset `0..8`: `b"KRN9END\0"`, `8..16`: `bloom_off: u64` (`0` = aus), `16..24`: `bloom_len: u64`, `24..32`: `fence_off: u64`, `32..34`: `tombstone_ratio_bps: u16`, `34..64`: `reserved: [u8; 30]` (`0x00`), `64..96`: `BLAKE3-256`.
    

### Baustein 5.4 — Zeitmodell, Uhrensprünge und RTC-lose Fristenlogik (`B-6`)

**Einfügeanker:** Als neuer Abschnitt **§6.5d** unmittelbar **hinter** §6.5c einfügen.

  

### 6.5d Zeitmodell, Sprungerkennung und Fail-Closed-Fristen ohne RTC (`INV-CLOCK-1`, `B-6`)

#### 1. Verbindliche Uhr-Zuordnungstabelle

|**Entscheidung / Mechanismus**|**Maßgebliche Uhr / Quelle**|**Verhalten bei Wanduhr-Sprung (±10 a)**|**Verhalten auf Gerät ohne RTC (Boot `1970-01-01`)**|
|---|---|---|---|
|Commit-Ordnung, MVCC, Idempotenz (`window_floor`), kognitiver Decay|**`CommitSeq`** (rein logisch)|0 Auswirkung|0 Auswirkung|
|`Snapshot`-Lease (30 s), `BackupLease`-Frist, `DeadlineGuard`, `dir_lock_wait`, Group-Commit (250 µs)|**`CLOCK_BOOTTIME`** (via `BootClock`, überlebt Suspend; Tier-2-Fallback `Clock::monotonic_nanos`)|0 Auswirkung|0 Auswirkung (zählt ab Boot streng monoton)|
|Zeitfenster-Suche `MonoRange` / `RecentMono`|`(boot_epoch, boottime_ns)`|0 Auswirkung|Stabil innerhalb jeder `boot_epoch`, monoton über Reboots|
|**Physische Löschfrist nach Rückzug** (`INV-DELETE-5`: 24 h `Regulated` / 168 h sonst)|**Dual-Uhr:** Minimum aus Wanduhr-Frist (bei `WallTrust >= Rtc`) und akkumulierter `CLOCK_BOOTTIME`|Rückwärtssprung verzögert nie über 24 h / 168 h Betriebszeit; Vorwärtssprung ohne `WallTrust >= Rtc` löst keinen Fehl-Trigger aus|Läuft deterministisch weiter über akkumulierte Boot-Zeit über Reboots hinweg (kein Compliance-Stillstand)|
|**Mindestaufbewahrung** (`StatutoryLog`: 180 / 365 / 1.825 Tage)|Konservativ: `WallTrust >= Rtc` und `boot_acc >= min_days` bei Zweifel|Löscht nie zu früh (`WallTrust == Untrusted` zählt nur `CLOCK_BOOTTIME`)|Löscht nie zu früh (pausiert automatischen Ablauf ohne verifizierte Wanduhr)|
|**Höchstaufbewahrung** (`StandardPii`: z. B. 30 Tage)|`WallTrust >= Rtc` + `OFFLINE_PII_GRACE_DAYS`|Bei Drift/Rückwärtssprung → `WallTrust::Untrusted` → in `Regulated` sofort `ReadGate`-Sperre (0 Tage Grace), sonst nach 7 Tagen Boot-Zeit Sperre + Alarm; kein automatisches Löschen vor erneutem `Synced`-Anker|Ohne RTC startet `open()` mit `WallTrust::Untrusted`: `Regulated` sperrt `StandardPii`-Lesezugriffe sofort fail-closed; nach `update_wall_trust(Synced, wall_ms)` folgt sofortiger rückwirkender Abbau|

#### 2. Checkpoint TLV Typ 7 (`BootClockMap`) und Sprungerkennung

Jeder Eintrag in TLV Typ 7 (`BootClockMap`, 32 B je Epoche, max. `1.024` Epochen im Ring, älteste aggregiert in `cumulative_boot_ns_before: u64`):

  

|**Offset**|**Länge**|**Feld**|**Typ**|**Semantik**|
|---|---|---|---|---|
|0|8|`boot_epoch`|`u64`|Monotone Epochennummer (`store.sb` Offset 104)|
|8|8|`anchor_boottime_ns`|`u64`|`CLOCK_BOOTTIME` beim Setzen des Ankers|
|16|8|`anchor_wall_ms`|`i64`|Wanduhr in Unix-ms beim Anker (`i64::MIN` = unbekannt)|
|24|4|`max_observed_boot_s`|`u32`|Höchste beobachtete `CLOCK_BOOTTIME` in dieser Epoche (für akkumulierte Betriebszeit)|
|28|1|`wall_trust`|`u8`|`0 = Untrusted`, `1 = Rtc`, `2 = Synced`|
|29|3|`reserved`|`[u8; 3]`|Zwingend `0x00`|

**Sprungerkennung (****`ClockDriftGuard`****):** Bei `open()`, `update_wall_trust()` und periodisch in `ctx-maint` wird `(w_now, b_now)` gegen den jüngsten Anker `(epoch_0, b_0, w_0, trust_0)` geprüft:

  

1. Liegt `w_now < MIN_PLAUSIBLE_UNIX_MS` (`1_735_689_600_000` = `2025-01-01T00:00:00Z` [F]) oder `w_now < w_0` (Rückwärtssprung), schaltet der Store sofort auf `WallTrust::Untrusted`, schreibt `RecordKind::TimeAnchor` und zählt `clock_jump_backward_total += 1`.
    
2. Gilt innerhalb derselben `boot_epoch` die Abweichung $|(w_{\text{now}} - w_0) - ((b_{\text{now}} - b_0) / 10^6)| > \text{WALL\_DRIFT\_MAX\_MS}$ (`3_600_000` ms = 1 h [P]), schaltet der Store sofort auf `WallTrust::Untrusted`, zählt `clock_drift_exceeded_total += 1` und pausiert kalendarisches Löschen fail-closed.
    
3. Das Vertrauen wird ausschließlich über explizites `Store::update_wall_trust(WallTrust::Synced, verified_wall_ms)` (NTS/Chrony-verifiziert; in `Regulated` Pflicht nach `contextra doctor`) wiederhergestellt; erst dieser Aufruf hebt die `StandardPii`-Sperre auf und stößt rückwirkenden Abbau überfälliger Segmente an (`INV-CLOCK-1`).
    

- **`INV-CLOCK-1`** **(Fail-Closed-Zeitmodell):** Keine Ordnungs-, MVCC-, Idempotenz- oder Lease-Entscheidung hängt von der Wanduhr ab; bei erkanntem Wanduhr-Sprung (`< w_0` oder Drift `> WALL_DRIFT_MAX_MS`) schaltet der Store fail-closed auf `WallTrust::Untrusted`, löscht niemals verfrüht und sperrt in `Regulated` betroffene `StandardPii`-Zugriffe sofort.
    

### Baustein 5.5 — Mehrprozesszugriff, Verzeichnissperre `.dirlock` & Container-FS (`B-7`)

**Einfügeanker:** Als neuer Abschnitt **§6.5e** unmittelbar **hinter** §6.5d einfügen.

  

### 6.5e Mehrprozesszugriff, Verzeichnissperre (`.dirlock`) und Container-Dateisysteme (`INV-LOCK-2`, `B-7`)

Contextra erzwingt streng den Ein-Prozess-Ein-Schreiber-Vertrag (`INV-LOCK-2`) über die 0-Byte-Sperrdatei `.dirlock` (`DIR_LOCK_FILE = ".dirlock"`, vereinheitlicht über `SPEC`, `contextra-sys` und `contextra-store`).

  

#### 1. Sperrverfahren, `SIGKILL`-Semantik und Container-Ablehnung

1. **Reihenfolge in** **`Store::open()`****:** Zuerst prüft `Vfs9::fs_class(dir)` (`statfs`) die Dateisystemklasse und lehnt `Network`, `Fuse`, `OverlayFs`, `VirtioFs`, `CowWithHint` (außer `Standard` + `allow_cow_fs`) und `Fat` ab — Dateisysteme mit gebrochener `flock(2)`-Semantik werden damit bereits vor dem Lock-Erwerb abgewiesen. Danach wird `.dirlock` mit `O_RDWR | O_CREAT | O_CLOEXEC` (Rechte `0600`) geöffnet, das Paar `(st_dev, st_ino)` gegen ein prozesslokales `Mutex<BTreeSet<(u64, u64)>>`-Register geprüft (sofort `StoreError::AlreadyLocked` bei Doppel-Open im selben Prozess, analog RocksDB `fs_posix.cc`, ohne `HashSet`) und anschließend `flock(fd, LOCK_EX | LOCK_NB)` (`File::try_lock()`) erworben. Bei Belegung greift optionales exponentielles Backoff (`1 ms → 50 ms`, gemessen über `BootClock`) bis `dir_lock_wait` (Default `0 ms`, max. `5_000 ms`), danach `StoreError::AlreadyLocked`.
    
2. **Verwaiste Sperren nach** **`SIGKILL`****:** Da `flock(2)` im Linux-Kernel an die Open File Description gebunden ist, löst `SIGKILL` beim Prozessende die Sperre atomar und ohne PID-Datei-Heuristik. `O_CLOEXEC` verhindert jede Vererbung der Sperre an Kindprozesse bei `fork()`/`execve()`.
    
3. **Unlink-Verbot (****`INV-LOCK-2`****):** `.dirlock` wird beim `close(self)` bzw. `Drop` niemals per `unlink` entfernt; entsperrt wird ausschließlich durch Schließen des Datei-Handles nach `join()` beider Store-Threads (`ctx-commit`, `ctx-maint`) und Austragen aus dem `(st_dev, st_ino)`-Register.
    
4. **Container- und Netzwerk-Dateisysteme:** `NFS` (teils nur lokale Emulation), `SMB/CIFS` (erzwingt `EACCES`-Mandatory-Locks seit Linux 5.5), `FUSE`, `OverlayFs` (`OVERLAYFS_SUPER_MAGIC = 0x794c7630`: Copy-Up von `lowerdir` nach `upperdir` wechselt `st_ino` und bricht `flock`) sowie `VirtioFs` (`O_CREAT`-Inode-Drift, Docker `#765`) werden fail-closed über `FsClass` abgewiesen. Container-Deployments müssen `data_dir` auf ein lokales `ext4`-/`XFS`-Bind-Mount legen.
    
5. **Rein lesender Diagnosezugriff (****`inspect_store_readonly`****):** Erwirbt kein exklusives Lock und mutiert nichts, prüft aber einmalig nicht-blockierend `flock(LOCK_SH | LOCK_NB)` (sofort wieder gelöst), um `concurrent_writer_detected: bool` im `InspectReport` auszuweisen.
    

- **`INV-LOCK-2`** **(Exklusive Verzeichnissperre):** Höchstens ein geöffneter `Store` darf ein `data_dir` gleichzeitig halten (prozessübergreifend über `flock(2)` + `O_CLOEXEC` auf `.dirlock`, prozessintern über `(st_dev, st_ino)`-Register); `.dirlock` wird nie unlinked, und unsichere Dateisysteme (`Network`, `Fuse`, `OverlayFs`, `VirtioFs`) werden fail-closed abgelehnt.
    

### Baustein 5.6 — Platzverstärkung, korrigierte `RESERVE`-Kopplung & Sackgassen-Abwehr (`B-8`)

**Einfügeanker:** Ersetzt den zweiten Absatz von Abschnitt **§6.9 („Budget, Backpressure,** **`CountingAlloc`** **und Flash-Schutz“)** (Beginn: „Die `ENOSPC`-Reserve folgt der vertraglichen Kopplung…“) vollständig.

  

#### Platzverstärkung (Space Amplification), korrigierte `RESERVE`-Kopplung und `INV-ENOSPC-1` (`B-8`)

Bei einer Umlagerungsschwelle von `RELOCATE_DEAD_RATIO_BPS = 5_000` (d = 50 %) beträgt der stationäre Worst Case des Wert-Logs `F_frame / (1 - d) ≈ 2,10×` für typische Retrieval-Records (`3.407 B` Text + 384d `f32`, verschlüsselt, `grp = 16`, `F_frame = 1,052×`). Zuzüglich `KeyRun` (`~0,02×`), `Kind 4`-`IndexCache` (`~0,33–0,38×`) und Fix-Overhead (`2 × LOG_SEGMENT_BYTES + 2 × C_max + RESERVE`) ergeben sich je Profil folgende Kapazitätsgrenzen:

  

|**Profil (Zielbestand)**|**Stationäre Worst-Case-SA (3.407 B)**|**Ein-Schritt-Erase-Bedarf B_min_neu (+15 %)**|**Korrigierte `RESERVE` (≥ ceil(1,33 · B_min_neu))**|**Max. Live-Nutzlast auf 4-GiB-`ext4` (`-m 5`, 3.683 MiB frei)**|
|---|---|---|---|---|
|**`Micro`** (50k)|2,59× (421,5 MiB für 162,5 MiB)|14 MiB (13,8)|**20 MiB** (16 MiB nur ohne 33-%-Puffer)|~1.260 MiB (30,8 %; mit Drucktrigger ~1.671 MiB)|
|**`Edge`** (100k)|2,77× (900,6 MiB für 324,9 MiB)|53 MiB (52,9)|**72 MiB** (Empfehlung 80 MiB)|~1.240 MiB (30,3 %)|
|**`Standard`** **/** **`Regulated`** (500k)|2,66× (4.326,8 MiB für 1.624,6 MiB)|**194 MiB (193,2)**|**264 MiB** (256 MiB nur bei `C_max <= 3 MiB`)|~1.179 MiB (28,8 %)|

**Korrigierte** **`INV-ENOSPC-1`****-Formel:** Ein minimaler, schrittweiser Löschzyklus bei 100 % voller Partition benötigt gleichzeitig 1 umgelagertes `Kind 2`-Segment (`<= MAX_FILE_BYTES`), 1 neuen `Kind 3`-`KeyRun` (`<= MAX_FILE_BYTES`), 1 neues aktives Log-Segment (`<= LOG_SEGMENT_BYTES`) und zwei Checkpoints (`2 · C_max` mit `C_max = 1 / 3 / 4 MiB`):

$$B_{\min,\text{neu}} = \left\lceil 1{,}15 \cdot \left(2 \cdot \text{MAX\_FILE\_BYTES} + \text{LOG\_SEGMENT\_BYTES} + 2 \cdot C_{\max}\right) \right\rceil, \quad \text{erase\_reserve\_bytes} \ge \left\lceil 1{,}33 \cdot B_{\min,\text{neu}} \right\rceil$$

  

**Verbindliche Regeln gegen** **`ENOSPC`****-Sackgassen:**

  

1. **Schrittweises Löschen in** **`ReadOnlyDegraded`****:** Vor dem ersten Umlagern verwirft `execute_erase` sofort alle `Kind 4`-`IndexCache`-Dateien per `invalidate + unlink + sync_dir` (gibt bis zu 35 % Nutzlast-Platz ohne neuen Speicherbedarf frei) und lagert betroffene Segmente strikt einzeln (1 Segment → Doppel-Checkpoint `N`/`N+1` → `unlink + sync_dir`) um.
    
2. **Adaptiver Platzdruck-Trigger (wahrt** **`WA <= 3,5×`** **im Normalbetrieb):** Im Normalbetrieb gilt `RELOCATE_DEAD_RATIO_BPS = 5_000` (50 % → `VLog_WA = 2,00×` bei 100 % Overwrite). Fällt `Vfs9::free_bytes` unter `SPACE_PRESSURE_FREE_PCT = 15 %` oder `< 4 × RESERVE`, senkt `ctx-maint` die Schwelle temporär auf `RELOCATE_PRESSURE_DEAD_RATIO_BPS = 2_500` (25 %), bis wieder `>= 20 %` frei sind.
    
3. **Explizite Sackgassen-Grenzen (Nicht-Garantien):** `INV-ENOSPC-1` greift nicht, wenn (a) Fremdprozesse auf derselben Partition den durch `RESERVE`-Freigabe gewonnenen Platz sofort verbrauchen (Betriebsvoraussetzung: eigene Partition oder Quota), (b) das Dateisystem keine freien Inodes besitzt (`free_inodes < 64`, geprüft in `open()`/`doctor`), oder (c) `KeyRun`-Basen > `MAX_FILE_BYTES` monolithisch statt stückweise ersetzt würden (`BackupLease` wird bei `ReadOnlyDegraded` zwangsbeendet).
    

Zum Flash-Schutz zählt `TbwTracker` alle physisch geschriebenen Bytes (`pwrite`, Prezero, `KeyRun`, `IndexCache`, `ckpt`, `store.sb`), löst WA-Alarme aus (`Micro > 4×`, `Edge > 6×`, `Standard/Regulated > 8×`), drosselt `ctx-maint` über `IoRateLimit` (`8 / 32 MiB/s`) und drosselt unter `PressureState::Elevated`/`Critical` (100 / 500 wartende Commits).

  

### Baustein 5.7 — Backup- und Wiederherstellungsverfahren (`B-5`)

**Einfügeanker:** Als neuer Abschnitt **§6.10a** unmittelbar **hinter** Abschnitt **§6.10 („Physisches Löschen und Garantiegrenze“)** einfügen.

  

### 6.10a Sicherung (Backup), Wiederherstellung (Restore) und `E-9`-Sperre (`INV-BACKUP-1`, `B-5`)

#### 1. Konsistenter Sicherungspunkt (`BackupSource::begin_backup`)

1. `begin_backup(&self)` triggert optional einen frischen Checkpoint (oder nutzt den aktiven `store.sb`-Slot), registriert eine zeitbegrenzte `BackupLease` (`BACKUP_LEASE_MAX_SECS = 1_800` [P], `Micro`: `600` s) im `PinRegistry` (verhindert `unlink` der referenzierten Dateien) und liefert `(BackupManifest, Box<dyn BackupLease>)`.
    
2. **Eingeschlossene Dateien:** `ckpt-{ckpt_id:016x}.cckp`, alle im Checkpoint TLV 1 gelisteten `log-*.cseg` (Art 1 & 2) und `idx-*.cseg` der Art 3 (`KeyRun`) samt `BLAKE3-256`-Digests sowie ein synthetisches `store.sb` (8.192 B, `clean_state = 1`, beide Slots auf `ckpt_id`).
    
3. **Zwingend ausgeschlossene Dateien:** Alle `idx-*.cseg` der Art 4 (`IndexCache`: rekonstruierbar nach `INV-CACHE-1`, aber `Store-DEK`-verschlüsselt), `RESERVE`, `.dirlock`, aktive unversiegelte Log-Segmente hinter `ckpt_seq` sowie das gesamte Verzeichnis `keys/` (`keys.hdr`, `keys/subjects.kdb`).
    
4. **Verbot gemeinsamer Schlüsselarchivierung (****`INV-BACKUP-1`****, NIST SP 800-88 Rev. 2 §3.2.2):** `BackupManifest` referenziert niemals Schlüsseldateien; Zielpfade im `keys/`-Verzeichnis werden fail-closed abgelehnt. In `Regulated` sind Hardlink-Klone verboten (`D-193` Nr. 3); Dateien werden ausschließlich physisch auf das externe Zielmedium kopiert und dort per `BLAKE3-256` + `fsync` + `sync_dir` verifiziert.
    
5. **Kollision mit** **`erase --stage purged`****:** Trifft während einer offenen `BackupLease` ein `erase(..., Purged)` ein, wird die Lease nach Ablauf von `BACKUP_LEASE_MAX_SECS` (bei `ReadOnlyDegraded` sofort) entzogen (`StoreError::BackupAbortedByErasure`); `execute_erase` bleibt bis zur Lease-Freigabe im Zustand `EraseStage::Purging` (kein `DeletionProofV4` vor abgeschlossenem `unlink + sync_dir`).
    

#### 2. Externes signiertes `ErasureLedger` und Wiederherstellung (`E-9`)

Da bei einem vollständigen Geräte- oder Datenträgerverlust das lokale `store.sb` (`erased_through`) nicht mehr existiert, pflegt das Schlüssel-/Compliance-Subsystem (getrennt vom `data_dir` neben `keys/subjects.kdb` oder im KMS/TPM-NV) ein hash-verkettetes, Ed25519-signiertes `ErasureLedger` (48 B je Eintrag; max. `128 KiB` RAM-Cache in `Micro`).

  

1. **Pflichtprüfung (****`verify_restore_eligible`****):** Vor jeder Wiederherstellung wird `manifest.ckpt_seq` gegen `effective_erased_through = max(target_store_erased_through, ledger.max_purged_seq(), tpm_nv_erased_seq)` geprüft. Gilt `manifest.ckpt_seq < effective_erased_through`, bricht reguläres `open()`/`restore()` fail-closed mit `StoreError::RestoreBlockedByErasure` ab (`RT-14`, `E-9`).
    
2. **Bereinigte Katastrophen-Wiederherstellung (****`restore_with_erasure_replay`****):** Der Store öffnet im gesperrten Modus `Health::RestoreSanitizing` (0 Lesezugriffe erlaubt; `ReadGate` sperrt alle `ledger`-Einträge mit `purged_seq > manifest.ckpt_seq` sofort), prüft alle Backup-Dateien gegen `BackupManifest`-`BLAKE3-256`, bindet das aktuelle `keys/subjects.kdb` an, arbeitet sämtliche späteren `ErasureLedger`-Einträge über `execute_erase(..., Purged)` (inkl. Doppel-Checkpoint, `unlink + sync_dir`, `verify_erased`) ab und schaltet erst nach 0 Treffern in `Running` um.
    
3. **Fehlendes** **`ErasureLedger`** **in** **`Regulated`****:** Wiederherstellung ohne verifizierbares `ErasureLedger` wird in `Regulated` fail-closed mit `StoreError::ErasureInvalid("missing erasure ledger")` abgelehnt.
    

#### 3. Explizite Nicht-Garantien bei vorhandenen Sicherungen (`SPEC §9.2`, `D-193`)

- Eine bestätigte Löschung (`Purged` / `DeletionProofV4`) verändert bereits erstellte, offline gespeicherte Sicherungen nicht rückwirkend; dort verbleibende Chiffrate und `KeyRun`-Hashes gelten nach EDPB Guidelines 02/2025 weiterhin als personenbezogene Daten und sind über Backup-Rotationsfristen (DIN EN ISO/IEC 27555:2025-09) abzubauen.
    
- Bewahrt ein Betreiber historische Kopien von `keys/subjects.kdb` (vor dem Widerruf) auf und kombiniert sie mit einem alten Daten-Backup, ist die Schutzwirkung von `CryptoShred` aufgehoben (NIST SP 800-88 Rev. 2 §3.2.2). `keys/subjects.kdb` darf daher nur im aktuellen Epochen-Stand gesichert werden.
    
- **`INV-BACKUP-1`** **(Kein Daten-Auferstehen aus Sicherungen):** Daten-Backups enthalten niemals `keys/` und niemals `Kind 4`-Index-Caches; eine Wiederherstellung unterhalb von `effective_erased_through` gibt niemals Daten frei, bevor alle späteren Löschaufträge aus dem `ErasureLedger` physisch bis `Purged` nachvollzogen sind.
    

### Baustein 5.8 — Überlauf des Idempotenzfensters & Erweiterung der Red-Team-Matrix (`B-10`, `Z-1`)

**Einfügeanker:** Als neuer Abschnitt **§6.6a** unmittelbar **hinter** Abschnitt **§6.6 („Zustandsautomaten und Red-Team-Absturzmatrix“)** einfügen; die Tabelle `RT-15`..`RT-21` direkt an die Red-Team-Tabelle in §6.6 anhängen.

  

#### Erweiterung der Red-Team-Absturz- und Fehler-Enumeration (`RT-15`..`RT-21`)

|**Ereignis / Absturzgrenze**|**Disk-/Prozesszustand**|**Erwarteter Zustand nach Neustart / Reaktion**|**Invariante**|**Zieltest**|
|---|---|---|---|---|
|Absturz nach Pre-Warming vor `sync_dir` oder zwischen `ckpt`-`fsync` und `ckpt`-`sync_dir`|Datei fehlt nach Crash im Verzeichnis|Vor Aktivierung/Switch: alter Stand 100 % gültig, kein Datenverlust; nach `sync_dir`-`EIO`: `Poisoned`|`INV-PUB-1/3`|`rt15_prewarm_and_ckpt_sync_dir_crash`|
|Doppel-Open im selben Prozess, `SIGKILL` eines Halters, Öffnen auf `OverlayFs`/`VirtioFs`|`.dirlock` vorhanden oder `statfs`-Klasse unsicher|Zweiter Prozess/Handle: `AlreadyLocked`; nach `SIGKILL`: sofort wieder öffenbar; `OverlayFs`/`VirtioFs`: `UnsupportedFilesystem`|`INV-LOCK-2`|`rt16_dirlock_sigkill_and_overlayfs`|
|10.000 konsekutive Punkt-Tombstones + laufender 30-s-Snapshot + FADE-Umlagerung|Delta-Lauf > 20 % Tombstones|Keine Auferstehung (`KeyVersion` = `CommitSeq`), `ScanCursor` hält Deadline ein und triggert Basis-Merge|`INV-TOMB-1`, `INV-COMPACT-1`|`rt17_tombstone_elision_and_skip_bound`|
|Totalverlust `data_dir`, Katastrophen-Restore eines Backups mit `ckpt_seq < ledger.max_purged_seq`|Externes signiertes `ErasureLedger` vorhanden|Reguläres `open()` abgelehnt; `restore_with_erasure_replay` bereinigt alle späteren Löschungen in `RestoreSanitizing` vor erstem Read|`INV-BACKUP-1`, `E-9`|`rt18_disaster_restore_erasure_replay`|
|Absturz nach `unlink` vor `sync_dir` im Löschlauf (`UnlinkRollbackOnCrash`) oder `st_nlink > 1`|Altdatei taucht wieder auf bzw. Hardlink existiert|Kein `DeletionProofV4` vor `sync_dir`; Auftrag läuft bei Reopen weiter; `HardlinkDetected` blockiert `Purged`|`INV-DELETE-6`, `D-193`|`rt19_unlink_rollback_and_hardlink_veto`|
|Fehlende `Kind 4`-`Visibility`/`Metadata`-Datei bei Kaltstart|Sicherheits-Caches fehlen|`MandatorySync`-Schichten bauen synchron vor erstem Treffer auf; währenddessen 0 Treffer + `SecurityIndexRebuilding`|`INV-CACHE-2`|`rt20_missing_vis_taint_cache_blocks_hits`|
|Entkoppeltes `CommitApplier::apply` hinkt hinter `visible_seq` nach `Retire`/Taint-Commit|`engine_applied_seq < visible_seq`|Suche klemmt auf `min(visible_seq, engine_applied_seq)` + `IndexCatchingUp`; kein Stale-Taint-Leak|`INV-CACHE-2`, `INV-SEARCH-3`|`rt21_async_apply_lag_no_stale_retire`|

### 6.6a Idempotenzfenster-Semantik, Überlauf und Aufrufer-Abgleich (`INV-IDEM-1/2`, `B-10`)

#### 1. Ringpuffer-Semantik und `window_floor`

Der Idempotenz-Ringpuffer in `ctx-commit` (persistiert im Checkpoint TLV Typ 6: `8 B window_floor` + `N × 24 B (id: [u8; 16], seq: u64)`) speichert ausschließlich Commits mit `batch.idempotency == Some(key)` (`16.384` Einträge in `Micro` = `384 KiB` Disk / `0,88 MiB` RAM im 2-MiB-Pool; `65.536` in `Edge`/`Standard`/`Regulated` = `1,50 MiB` Disk / `3,50 MiB` RAM im 8-MiB-Pool). Unkeyed Commits (z. B. hochfrequente Robotik-Beobachtungen) belegen keinen Slot und verdrängen keine Idempotenzschlüssel.

  

1. Bei Verdrängung des ältesten Eintrags `(old_id, old_seq)` aus einem vollen Ring rückt `window_floor = max(window_floor, old_seq.saturating_add(1))` vor.
    
2. `key.issued_at > current_seq.saturating_add(1)` → sofort `CommitRefused::InvalidBatch("idempotency issued_at in future")`.
    
3. `key.id` im Ring gefunden → `CommitOutcome::Committed { seq: stored_seq, deduplicated: true }` (0 Disk-I/O).
    
4. `key.id` nicht im Ring und `key.issued_at < window_floor` → `CommitOutcome::Rejected(RejectReason::IdempotencyExpired { issued_at: key.issued_at, window_floor })`.
    
5. `key.id` nicht im Ring und `key.issued_at >= window_floor` → beweisbar noch nie bestätigt → regulärer Commit + Eintrag `(key.id, new_seq)`.
    

Bei 10 keyed Commits/s deckt das Fenster `27,3 min` (`Micro`) bzw. `109,2 min` (`Edge+`) ab; selbst bei 200 keyed Commits/s verbleiben `81,9 s` (`Micro`) bzw. `5,5 min` (`Edge+`) — weit oberhalb eines `reload_cold()`-Zyklus (`< 500 ms`).

  

#### 2. Verbindliches Abgleichverfahren nach `DurabilityOutcomeUnknown` und `IdempotencyExpired`

1. Nach `DurabilityOutcomeUnknown` prüft der Aufrufer `Store::health()`, führt bei `Health::Poisoned` zwingend `reload_cold()` aus und wiederholt den Aufruf mit identischem `IdempotencyKey`.
    
2. Meldet die Wiederholung `Rejected(RejectReason::IdempotencyExpired { issued_at, window_floor })`, ist eine ungeprüfte Wiederholung mit neuem Schlüssel unzulässig. Der Aufrufer öffnet einen frischen `Snapshot` und liest die Zielschlüssel über `Snapshot::get`.
    
3. Bei OCC-Schreibvorgängen (`ExpectedVersion::Exactly(v)` / `Absent`) bestätigt ein passender Inhalts-Digest bei `actual_version > expected` die Ausführung; gilt `actual_version == expected`, erfolgte der Commit beweisbar nicht und darf mit frischem `IdempotencyKey { id: rng, issued_at: snap.seq() }` und derselben `ExpectedVersion` wiederholt werden; weicht der Inhalt bei `actual_version > expected` ab, greift reguläre OCC-Konfliktbehandlung.
    
4. Zustandsidempotente Operationen (`Delete`, `SetRetentionPin`, `SetRegister`, `plan_erase`) werden direkt gegen den `Snapshot`-Zustand abgeglichen; ungeprüfte Append-Writes ohne deterministischen Schlüssel und ohne OCC sind für kritische Aufrufer unzulässig.
    

- **`INV-IDEM-2`** **(Kein stilles Überschreiben nach Fensterüberlauf):** Ein verdrängter `IdempotencyKey` (`issued_at < window_floor`) führt niemals still zu einem zweiten Commit, sondern stets deterministisch zu `RejectReason::IdempotencyExpired`; unkeyed Commits verdrängen keine keyed Einträge.
    

### Baustein 5.9 — Index-Cache-Sichtklassen, `engine_applied_seq` & `Kind 4`-Löschung (`Z-9`)

**Einfügeanker:** Ersetzt Abschnitt **§6.11 („Index-Cache- und Apply-Schnittstelle (****`engine`****,** **`vector`****,** **`text`****)“)** vollständig.

  

### 6.11 Index-Cache- und Apply-Schnittstelle (`engine`, `vector`, `text`, `INV-CACHE-1/2`, `Z-9`)

Wahrheit sind ausschließlich Log-Segmente (`Kind 1/2`), Checkpoints (`ckpt-*.cckp`) und `keys/`; alle Such- und Sichtbarkeitsindizes sind über `CommitApplier` und `IndexCache` angebundene, verlustfrei aus dem Wert-Log rekonstruierbare Caches (`INV-CACHE-1`). Zur strikten Wahrung von `INV-CACHE-2` und `D-184` trennt Format 9S zwei verbindliche Cache-Sichtklassen:

  

1. **Sicherheits-Sichtklasse** **`MandatorySync`** **(****`IndexKind::Visibility`****,** **`IndexKind::Metadata`** **inkl. ACL & Taint):** Fehlt beim Kaltstart ihre `Kind 4`-Datei oder schlägt Digest-/Fingerprint-Prüfung fehl (`load() == Ok(None)`), rekonstruiert `Engine::open()` beide Schichten synchron vor dem ersten Treffer aus `log_scan` (blockweise gegen `Pool::MaintScratch`, `8 / 32 / 128 MiB`, `Micro`-kompatibel). Solange `MandatorySync` nicht bis mindestens `search_seq` vollständig ist, liefert jede Suche 0 Treffer (`hits = []`) plus `DegradedSignal::SecurityIndexRebuilding` (fail-closed).
    
2. **Ranking-Sichtklasse** **`RankingAsync`** **(****`IndexKind::Text`****,** **`IndexKind::Vector`****,** **`IndexKind::Graph`****):** Fehlt oder bricht eine dieser Dateien, öffnet der Store sofort, meldet `rebuilt_caches` im `OpenReport` sowie `DegradedSignal` in Suchantworten und baut die Schicht asynchron im `ComputePool` aus `log_scan` nach (`INV-CACHE-1/2`).
    

**Entkoppeltes** **`CommitApplier`****-Apply ohne Stale-Read-Race:** `ctx-commit` übergibt bestätigte Batches über eine begrenzte Queue an den `ComputePool`, der `CommitApplier::apply(&DurableView<'_>)` strikt in `CommitSeq`-Folge aufruft und anschließend `engine_applied_seq` (`AtomicU64`, `Release`) anhebt. Suchanfragen pinnen `eff_seq = min(snapshot.seq(), engine_applied_seq.load(Acquire))` (mit `DegradedSignal::IndexCatchingUp`, falls `eff_seq < snapshot.seq()`), sodass kein gerade zurückgezogener oder getainteter Eintrag wegen Apply-Verzögerung ausgeliefert wird; für Read-Your-Own-Writes wartet ein optionales `wait_applied(target_seq, deadline)` kooperativ auf `engine_applied_seq >= target_seq`.

  

**`Kind 4`****-Bereinigung im DSGVO-Löschlauf:** Da `Kind 4`-Dateien mit dem `Store-DEK` verschlüsselt sind, genügt `Subject-DEK`-Widerruf nicht. `execute_erase(..., Purged)` bereinigt betroffene `Kind 4`-Dateien entweder durch Neuschreiben ohne das gelöschte Subjekt oder durch sofortiges `IndexCache::invalidate(kind)` + Doppel-Checkpoint + `unlink + sync_dir` vor `verify_erased` (verpflichtend in `ReadOnlyDegraded`). Mehrere Collections bündeln ihre Caches über `MULTI_COLLECTION_CACHE` (Block 1 enthält `(col_id, gen_id, start_block, block_count)`).

  

### Baustein 5.10 — Ergänzende Rust-1.89-Signaturen für Abschnitt §6.12 (`B-1` bis `B-10`, `Z-9`, `Z-10`)

**Einfügeanker:** Additiv in **§6.12** unter **Crate 1 (****`contextra-types`****)**, **Crate 4 (****`contextra-ports`****)**, **Crate 5 (****`contextra-store`****)** und **Crate 6 (****`contextra-testkit`****)** einfügen.

  

```rust
// ── Ergänzung Crate 1: `crates/contextra-types` ──────────────────────────────
/// Kanonischer Name der Verzeichnissperrdatei (`INV-LOCK-2`, vereinheitlicht).
pub const DIR_LOCK_FILE: &str = ".dirlock";
/// Adaptiver Platzdruck-Trigger in Basispunkten (25,00 %) bei < 15 % Freiplatz (`[P]`).
pub const RELOCATE_PRESSURE_DEAD_RATIO_BPS: u16 = 2_500;
/// Freiplatz-Schwelle in Prozent für adaptiven Platzdruck (`[P]`).
pub const SPACE_PRESSURE_FREE_PCT: u8 = 15;
/// Tombstone-Dichte-Trigger je Delta-Lauf in Basispunkten (20,00 %) (`[P]`).
pub const TOMBSTONE_COMPACT_DENSITY_BPS: u16 = 2_000;
/// Konsekutive Grabstein-Skips vor asynchronem Merge-Hinweis (`[P]`).
pub const MAX_TOMBSTONE_SKIPS_BEFORE_HINT: u32 = 1_024;
/// Blocked-Bloom-Größe in Bits pro Schlüssel im Key-Run (`[P]`).
pub const KEYRUN_BLOOM_BITS_PER_KEY: u8 = 10;
/// Zulässige Drift zwischen Wanduhr und Boot-Zeit in ms (1 Stunde, `[P]`).
pub const WALL_DRIFT_MAX_MS: u64 = 3_600_000;
/// Untere Plausibilitätsgrenze für Unix-Zeitstempel (2025-01-01T00:00:00Z, `[F]`).
pub const MIN_PLAUSIBLE_UNIX_MS: i64 = 1_735_689_600_000;
/// Höchstlaufzeit einer BackupLease in Sekunden (`Standard/Edge` / `Micro`, `[P]`).
pub const BACKUP_LEASE_MAX_SECS: u64 = 1_800;
pub const BACKUP_LEASE_MAX_SECS_MICRO: u64 = 600;
/// Korrigierte Mindestreserve nach B_min_neu (`[F]`, `B-8`).
pub const ERASE_RESERVE_MIN_MICRO: u64 = 20 * 1024 * 1024;
pub const ERASE_RESERVE_MIN_EDGE: u64 = 72 * 1024 * 1024;
pub const ERASE_RESERVE_MIN_BASE: u64 = 264 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FsClass {
    LocalJournaled, // ext4 (data=ordered, barrier=1), XFS
    CowWithHint,    // btrfs, ZFS, APFS, ReFS
    OverlayFs,      // Linux overlayfs (Copy-Up bricht flock-Inode)
    VirtioFs,       // Host-Guest Passthrough (O_CREAT-Inode-Drift)
    Network,        // NFS, SMB/CIFS
    Fuse,           // generisches FUSE
    Fat,            // FAT32, exFAT
    Tmpfs,          // Arbeitsspeicher-FS (nur Tests, nie Produktion)
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirSyncStatus { Synced, UnsupportedOnPlatform }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CacheVisibilityClass { MandatorySync, RankingAsync }

// ── Ergänzung Crate 4: `crates/contextra-ports` ──────────────────────────────
// In `VfsFile9` ergänzen:
//   fn close_checked(self: Box<Self>) -> io::Result<()>;
// In `Vfs9` präzisieren / ergänzen:
//   fn sync_dir(&self, dir: &Path) -> Result<DirSyncStatus>;
//   fn hardlink_count(&self, path: &Path) -> Result<u64>;
//   fn free_inodes(&self, dir: &Path) -> Result<u64>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErasureLedgerEntry {
    pub erasure_id: ErasureId,
    pub purged_seq: CommitSeq,
    pub scope_tag: u8,
    pub target_digest: [u8; 32],
    pub prev_entry_hash: [u8; 32],
}

pub trait ErasureLedger: Send + Sync {
    fn max_purged_seq(&self) -> Result<CommitSeq>;
    fn entries_after(&self, after_seq: CommitSeq) -> Result<Vec<ErasureLedgerEntry>>;
    fn append_verified(&self, entry: &ErasureLedgerEntry) -> Result<()>;
}

// ── Ergänzung Crate 5: `crates/contextra-store` ──────────────────────────────
/// Strukturierter 25-B-Indexschlüssel (`Z-10`: geordnete Slots + gehashte doc_keys).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct IndexKey([u8; 25]);

impl IndexKey {
    #[must_use]
    pub const fn for_chunk_slot(col: CatalogColId, gen: GenerationId, slot: u32) -> Self; // Rumpf entfällt
    #[must_use]
    pub const fn for_doc_manifest_hash(col: CatalogColId, key_hash: [u8; 16]) -> Self; // Rumpf entfällt
    pub fn for_system_key(col: CatalogColId, ascii_key: &[u8]) -> StoreResult<Self>; // Rumpf entfällt
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 25] { &self.0 }
    #[must_use]
    pub fn hash_halves(&self) -> (u64, u64); // Rumpf entfällt (direkt für Blocked-Bloom)
}

// Additiv am Ende von `RecordKind`:
//   Pad = 0, // 4-KiB-Grenzschnitt-Füllrecord in CFR9-Gruppenframes (`Z-2`)
// Additiv am Ende von `Health`:
//   RestoreSanitizing = 5, // Pre-Open-Löschreplay ohne Lesezugriff (`B-5`)
// Additiv am Ende von `StoreError`:
//   BackupAbortedByErasure,
//   HardlinkDetected { nlink: u64 },
//   InodeExhausted { free_inodes: u64 },
//   RestoreSanitizationRequired { backup_seq: CommitSeq, effective_erased_through: CommitSeq },
// Neue Methode auf `Store<P>`:
//   pub fn restore_with_erasure_replay(
//       backup_dir: &Path,
//       target_dir: &Path,
//       cfg: StoreConfig<P>,
//       env: StoreEnv,
//       keys: KeySource,
//       ledger: &dyn ErasureLedger,
//       applier: Option<StdArc<dyn CommitApplier>>,
//   ) -> StoreResult<(Self, OpenReport)>; // Rumpf entfällt

// ── Ergänzung Crate 6: `crates/contextra-testkit` ────────────────────────────
// Additiv am Ende von `ExtendedFaultMode`:
//   SyncDirFail { stage: &'static str, errno: i32 },
//   UnlinkRollbackOnCrash,
//   CloseReturnEio,
//   InodeExhaustion { max_inodes: u64 },
```

---

## 6. Einfügefertige Änderungen für `docs/SPEC.md`

Die folgenden zehn präzisen Eingriffe synchronisieren `docs/SPEC.md` (Rang 1) mit `D-209` und allen geschlossenen Lücken aus B-1 bis B-10 sowie Z-2 bis Z-10 [Soll]. Die Konstantentabelle befindet sich in `SPEC.md` v10.1 in **Anhang A** unmittelbar hinter §10 [Verifiziert].

  

### Änderung S-1 — Kopfzeile und §1 (`D-209`-Abgleich, `Z-4`)

**Fundstelle:** `docs/SPEC.md`, Zeile 3 (`*Stand: 2026-12-18 …*`) und §1 Punkt 2 (`docs/ENTSCHEIDUNGEN.md`).

  

**Ersatztext Zeile 3:**

_Stand: 2026-12-19 · Code-Basis:_ _`HEAD 6cfc1d437`_ _· Entscheidungsregister:_ _`docs/ENTSCHEIDUNGEN.md`_ _(Rev. 23, aktiv_ _`D-180`_ _bis_ _`D-209`__)_

  

**Ersatztext §1 Punkt 2:**

2. **`docs/ENTSCHEIDUNGEN.md`** — Index der Einzelentscheidungen unter `docs/entscheidungen/` (`D-180` bis `D-209`). Ältere Kennungen sind vergeben, ihr Herleitungstext ist entfernt; Nachweis in `docs/entscheidungen/00-historische-kennungen.md`.

  

### Änderung S-2 — §2.3 & §3.1 (`contextra-checkpoint`-Verschmelzung im Zielformat 9S, `Z-6`)

**Fundstelle:** `docs/SPEC.md`, §2.3 Tabelle Zeile 1 (`1. Checkpoints vs. Art. 17 DSGVO`) und §3.1 Tabelle Zeile `contextra-checkpoint`.

  

**Ersatztext §2.3 Zeile 1:**

  

| **1. Checkpoints vs. Art. 17 DSGVO** | In Format 8 bleibt `contextra-checkpoint` hinter Feature `checkpoint` (Default aus) bis zur Tombstone-Restore-Sperre (`E-9`). Im Zielformat 9S geht die Sicherungsfunktion vollständig in `contextra-store::backup` (`BackupSource` + externes `ErasureLedger`, `INV-BACKUP-1`) auf und `contextra-checkpoint` entfällt. In `Regulated` sind Hardlinks im `data_dir` verboten. |

  

**Ersatztext §3.1 Zeile** **`contextra-checkpoint`****:**

  

| **Ring 1** | `contextra-checkpoint` | **Format 8:** ruhend hinter Feature `checkpoint` (Fan-in = 0). **Soll Zielformat 9S (****`W-01`****):** gestrichen; ersetzt durch `contextra-store::backup` (`impl BackupSource` mit `E-9`-Sperre und `ErasureLedger`). | 1.1 (entfällt bei Format 9S) |

  

### Änderung S-3 — §2.5 (Korrigierte `RESERVE`-Kopplungsformel & Profilwerte, `B-8`, `Z-4`)

**Fundstelle:** `docs/SPEC.md`, §2.5 Einleitungssatz (`sowie INV-ENOSPC-1: ...`) und Tabellenzeile `erase_reserve_bytes [F]`.

  

**Ersatztext Einleitungssatz §2.5:**

Jedes Profil erfüllt streng $\sum \text{Teilbudgets} \le 0{,}88 \cdot \text{max\_ram\_mb}$ (≥ 12 % Sicherheitsmarge) sowie `INV-ENOSPC-1`: $\text{erase\_reserve\_bytes} \ge \lceil 1{,}33 \cdot B_{\min} \rceil$ mit $B_{\min} = \lceil 1{,}15 \cdot (2 \cdot \text{MAX\_FILE\_BYTES} + \text{LOG\_SEGMENT\_BYTES} + 2 \cdot C_{\max}) \rceil$ (`C_max = 1 / 3 / 4 MiB`, deckt schrittweises Umlagern eines Segments plus eines `KeyRun` plus Log-Segment plus Doppel-Checkpoint nach Abwurf der `Kind 4`-Caches ab).

  

**Ersatztext Tabellenzeile** **`erase_reserve_bytes [F]`****:**

  

| `erase_reserve_bytes` `[F]` | `≥ 20 MiB` (`16 MiB` ohne 33-%-Puffer) | `≥ 72 MiB` (Empfehlung `80 MiB`) | optional (`≥ 264 MiB` wenn an) | **`≥ 264 MiB`** **(Pflicht)** |

  

### Änderung S-4 — §4.1 `R-4` und `R-8` (`sync_dir`-Barrieren & `D-209`-Angleiche, `B-1`, `B-2`, `Z-4`)

**Fundstelle:** `docs/SPEC.md`, §4.1 Aufzählungspunkte `R-4` und `R-8`.

  

**Ersatztext** **`R-4`****:**

  

- **R-4 Durable Write (****`D-84`****,** **`D-109`****,** **`D-207`****):** Einziger Durable-Write-Pfad ist `contextra-sys` (`fsync`, `fdatasync`, `sync_dir` → `DirSyncStatus`, `close_checked`, `write_atomic`, `DirLock`). Nach echtem `sync_*`- oder `close_checked`-Fehler ist der Handle `Poisoned` — kein zweiter `fsync`-Versuch (`fsyncgate`, `D-201`). **Ist:** Segmentdateien entstehen in `staging/` und werden unter `FLUSH_MUTEX` veröffentlicht. **Soll:** Jede neue Datei (inklusive vorab angelegter Log-Segmente und Checkpoints) passiert `fsync` + `sync_dir(data_dir)` vor Aktivierung bzw. Referenzierung im Superblock (`DurableFileWitness`, `INV-PUB-1`, `INV-PUB-3`); entfernte Altdateien passieren `unlink` + `sync_dir(data_dir)` vor `verify-erased` und `DeletionProof` (`INV-PUB-2`, `INV-DELETE-6`).
    

**Ersatztext** **`R-8`****:**

  

- **R-8 Prüfsummen (****`D-207`****,** **`D-209`****):** BLAKE3 für Dateidigests, Superblock, Segmentköpfe und Frame-Kette `K` (bindet Frame-Kopf + `X_1 … X_r` + `store_id ‖ segment_id ‖ Offset`), XXH3-64 (`X`) je Record mit adressunabhängigem Seed (`store_id ‖ segment_id`, ohne Offset — vom Aufrufer vorberechenbar und bei Umlagerung unverändert) sowie je Index-Block, `M_rec` (`BLAKE3-128` mit Store-DEK) adressgebunden in Art-2-Segmenten, CRC-32 IEEE nur für kurze Köpfe und den alten Kern. CRC-32C wird nicht eingeführt.
    

### Änderung S-5 — §4.2 Vollständiges Invariantenregister (`INV-DELETE-2` + neue Invarianten `B-1` bis `B-10`, `Z-5`)

**Fundstelle:** `docs/SPEC.md`, §4.2 Tabelle — einfügen nach `INV-COMPACT-1`, `INV-PUB-2`, `INV-IDEM-1`, `INV-LOCK-1`, zwischen `INV-DELETE-1` und `INV-DELETE-3` sowie nach `INV-DELETE-5`.

  

| `INV-TOMB-1` | Ein Grabstein (`TOMBSTONE`) wird ausschließlich beim vollständigen Basis-Merge entfernt, wenn kein aktiver Snapshot, kein laufender FADE-Umlagerungsauftrag und kein offener Löschauftrag ihn benötigt; `KeyVersion` bleibt durch Ableitung aus `CommitSeq` stets streng monoton. |

| `INV-PUB-3` | Weder ein Log-Segmentkopf noch ein Superblock-Slot wird geschrieben, bevor `fsync(file)` und `sync_dir(data_dir)` der Ziel- bzw. Checkpoint-Datei fehlerfrei abgeschlossen sind. |

| `INV-IDEM-2` | Der Idempotenz-Ringpuffer zählt nur Commits mit gesetztem `IdempotencyKey`; verdrängte Schlüssel (`issued_at < window_floor`) liefern stets `IdempotencyExpired` statt stiller Doppelausführung. |

| `INV-LOCK-2` | Höchstens eine Instanz öffnet ein `data_dir` exklusiv über `.dirlock` (`flock(2)` + `O_CLOEXEC` + prozessinternes `(st_dev, st_ino)`-Register); `.dirlock` wird nie unlinked, und unsichere Dateisysteme (`Network`, `Fuse`, `OverlayFs`, `VirtioFs`) werden fail-closed abgelehnt. |

| `INV-DELETE-2` | Das Löschgate wirkt ab Stufe `Gated` sofort für alle Lesezugriffe einschließlich bereits laufender Snapshots über eine Live-Prüfung (`ReadGate`), nie verzögert über eine eingefrorene Sicht. |

| `INV-DELETE-6` | `EraseComplete` und `DeletionProofV4` entstehen erst nach Doppel-Checkpoint, vollständigem `unlink` aller Altdateien (inkl. betroffener `Kind 4`-Caches), fehlerfreiem `sync_dir(data_dir)`, `st_nlink == 1`-Prüfung und `verify-erased` mit 0 Treffern. |

| `INV-BACKUP-1` | Daten-Backups enthalten niemals `keys/` und niemals `Kind 4`-Index-Caches; eine Wiederherstellung unterhalb von `effective_erased_through` gibt niemals Daten frei, bevor alle späteren Löschungen aus dem signierten `ErasureLedger` bis `Purged` nachvollzogen sind. |

| `INV-CLOCK-1` | Ordnung, MVCC, Idempotenz und Leases hängen nie von der Wanduhr ab; bei erkanntem Wanduhr-Sprung (`< w_0` oder Drift `> WALL_DRIFT_MAX_MS`) wechselt der Store fail-closed auf `WallTrust::Untrusted` und löscht niemals verfrüht. |

  

### Änderung S-6 — §5.3 Dateien und Formate (`.dirlock`, Kette-Text, Kompositschlüssel, `B-7`, `Z-4`, `Z-10`)

**Fundstelle:** `docs/SPEC.md`, §5.3 Tabelle Zeilen `log-<id>.cseg` und `RESERVE, LOCK` sowie Punkt `Schlüssel im Index`.

  

| `log-<id>.cseg` | Segmentkopf und Frames; Art „Log“ oder „umgelagert“ | BLAKE3-128-Kette `K` über Vorgänger, `store_id`, `segment_id`, Offset, Frame-Kopf und `X_1 … X_r`; Rumpfschutz durch `X` (`XXH3-64`) plus AEAD-Tag/`CMT-4`/`M_rec` |

| `RESERVE`, `.dirlock` | Platzreserve (`INV-ENOSPC-1`), exklusive Verzeichnissperre (`INV-LOCK-2`, nie unlinked) | – |

  

**Ersatztext Punkt „Schlüssel im Index“:**

  

- **Schlüssel im Index:** 25-Byte-Kompositschlüssel (`col_id_be ‖ ns ‖ body`): geordnete Chunk-Slots (`ns = 1`) und interne Systemschlüssel (`ns = 3`, nur `subject_id == 0`) bleiben für `ScanCursor` und Präfixkompression sortiert; Dokumentschlüssel (`ns = 2`) stehen ausschließlich als keyed `BLAKE3-128(index_key, doc_key)` im Index (`B-500`), der Klartext liegt nur im Record. Jeder `KeyRun` trägt einen 10-Bit-Blocked-Bloom-Filter ohne Zusatz-Hashing.
    

### Änderung S-7 — §5.4 Schreiben, Gruppen und Idempotenz (`B-10`)

**Fundstelle:** `docs/SPEC.md`, §5.4 Punkt „Ergebnis“.

  

- **Ergebnis:** `Committed`, `Rejected` (sicher nicht geschrieben) oder `DurabilityOutcomeUnknown`. Im dritten Fall folgt nach ggf. `reload_cold()` eine Wiederholung mit demselben `IdempotencyKey`. Der Ringpuffer speichert ausschließlich Commits mit gesetztem `IdempotencyKey` (`65.536`, `Micro` `16.384`); verdrängte Schlüssel (`issued_at < window_floor`) melden deterministisch `IdempotencyExpired` (`INV-IDEM-1`, `INV-IDEM-2`). Nach `IdempotencyExpired` prüft der Aufrufer den Ist-Zustand über `Snapshot::get` + `KeyVersion`-OCC, bevor ein neuer Schlüssel vergeben wird.
    

### Änderung S-8 — §5.5 & §5.6 (Torn-Write-Mindestzusage, `OverlayFs`, Platzverstärkung & schrittweises `erase`, `B-3`, `B-7`, `B-8`)

**Fundstelle:** `docs/SPEC.md`, §5.5 (am Ende anfügen) und §5.6 Punkte „Umlagern statt Verdichten“ und „`INV-ENOSPC-1`“.

  

**Ergänzung am Ende von §5.5:**

  

- **Medien-Mindestzusage (****`B-3`****):** Korrektheit verlangt keine 4-KiB-Hardware-Atomarität (`AWUPF`/`RWF_ATOMIC` ist optional), sondern ausschließlich ehrliches `FLUSH`/`FUA` und Powersafe Overwrite auf disjunkten 4-KiB-Seiten (`ext4 data=ordered, barrier=1` oder `XFS`). Beim Log-Replay wird je Record zwingend `X` (`XXH3-64`) vor der Frame-Kette `K` geprüft, um Mehrsektor-Risse im Record-Rumpf sicher zu fangen.
    

**Ersatztext §5.6 Punkte „Umlagern statt Verdichten“ und „****`INV-ENOSPC-1`****“:**

  

- **Umlagern statt Verdichten:** Ein Segment wird umgeschrieben, wenn mindestens die Hälfte seiner Bytes tot ist (`RELOCATE_DEAD_RATIO_BPS = 5_000` [P], stationäre Gesamt-SA ≈ 2,6–2,8× bei 3,4-KiB-Chunks), sein Löschtermin erreicht ist oder bei Platzdruck (< 15 % frei) die Druckschwelle (`RELOCATE_PRESSURE_DEAD_RATIO_BPS = 2_500` [P]) greift. Das Wert-Chiffrat wird unverändert (ohne `Subject-DEK`) kopiert; `X` bleibt unverändert, nur `M_rec` wird mit dem **Store-DEK** am Zielort neu gerechnet.
    
- **`INV-ENOSPC-1`****:** Keine Datei wird größer als `MAX_FILE_BYTES`. Die beim Öffnen angelegte `RESERVE` (`20 / 72 / 264 MiB`) deckt das schrittweise Umlagern eines Segments plus `KeyRun` plus Log-Segment plus Doppel-Checkpoint nach sofortigem Abwurf der `Kind 4`-Caches ab, sodass `erase` bei 100 % Füllstand gelingt (Voraussetzung: keine konkurrierenden Fremdprozesse auf derselben Partition, freie Inodes vorhanden). Btrfs, ZFS, OverlayFS, VirtioFS, FAT, Netzwerk- und FUSE-Dateisysteme werden in allen Profilen abgelehnt; nur `Standard` kennt die ausdrückliche Ausnahme `allow_cow_fs` ohne `INV-ENOSPC-1` und ohne `INV-LOCK-2`-Container-Garantie.
    

### Änderung S-9 — §5.7, §9.1 und §9.2 (`MandatorySync`, Log-Kette, `unlink + sync_dir`, Backup-Nicht-Garantien, `B-2`, `B-5`, `B-6`, `Z-4`, `Z-9`)

**Fundstelle 1:** `docs/SPEC.md`, §5.7 (neuen Punkt 7 am Ende anfügen).

7. **Sichtklassen & Leseverstärkung (****`INV-CACHE-1/2`****,** **`B-9`****):** Sicherheitsrelevante `Kind 4`-Caches (`Visibility`, `Metadata` inkl. ACL/Taint) werden bei Fehlen synchron vor dem ersten Treffer aus dem Log aufgebaut; Such-Snapshots klemmen auf `min(visible_seq, engine_applied_seq)`. Ranking-Caches (`Text`, `Vector`, `Graph`) bauen asynchron nach (`degraded_signals`). Ein 10-Bit-Blocked-Bloom-Filter je `KeyRun` (61 KiB `Micro` / 122 KiB `Edge`, abgeleitet ohne Zusatz-Hashing aus `IndexKey`) begrenzt die `O_DIRECT`-Kaltleseverstärkung auf ~~2,05 IOs (~~8,1–8,2 KiB) und Negativ-Lookups auf ~0,2 KiB.

  

**Fundstelle 2:** `docs/SPEC.md`, §9.1 Punkt „Log-Kette“.

  

- **Log-Kette:** Jeder Frame trägt einen BLAKE3-128-Wert `K` über den Vorgänger, `store_id`, `segment_id`, Offset, Frame-Kopf und die `XXH3-64`-Record-Prüfsummen `X_1 … X_r` (`D-209`), bei Verschlüsselung mit Store-DEK als keyed BLAKE3. Sie gilt in allen Profilen und ersetzt das früher geplante `prev_tag`-Chaining.
    

**Fundstelle 3:** `docs/SPEC.md`, §9.2 Punkte 3, 6 und 7.

3. **Löschlauf (Soll,** **`D-207`** **Abschnitt 3.7.5,** **`INV-DELETE-6`****):** Löschsatz und Sperre (`Gated`) → Subject-DEK verwerfen (`CryptoErased`) → betroffene Segmente schrittweise umlagern und betroffene `Kind 4`-Caches bereinigen oder abwerfen → zwei Checkpoints (`N`, `N+1`) über `store.sb` veröffentlichen (`INV-DELETE-4`) → `st_nlink == 1` prüfen, Altdateien per `unlink` entfernen und `sync_dir(data_dir)` fehlerfrei abschließen → zweistufiges `verify-erased` → `EraseComplete` committen → erst danach `DeletionProofV4` signieren und `Purged` melden. Bei `unlink`- oder `sync_dir`-Fehlschlag entsteht kein Nachweis; ein Absturz setzt den Auftrag beim nächsten `open()` idempotent fort.

  

_(Ergänzung in §9.2 Punkt 6 am Ende:)_

  

- **Physische Löschfrist nach Rückzug (****`INV-DELETE-5`****) auf RTC-losen Geräten:** Bereits zurückgezogene (`Retired`) Daten nutzen eine Dual-Frist aus Wanduhr (sobald `WallTrust >= Rtc` und Drift `≤ 1 h`) und akkumulierter `CLOCK_BOOTTIME` über Reboots (`BootClockMap`), sodass fehlende RTC den physischen Abbau niemals unbegrenzt blockiert (`INV-CLOCK-1`).
    

_(Ergänzung in §9.2 Punkt 7 am Ende:)_

Bei vorhandenen externen Sicherungen gilt ausdrücklich: Ein `erase --stage purged` verändert bereits exportierte Offline-Backups nicht rückwirkend; zudem verliert `CryptoShred` seine Schutzwirkung, wenn historische Kopien von `keys/subjects.kdb` aufbewahrt und mit alten Daten-Backups kombiniert werden (NIST SP 800-88 Rev. 2 §3.2.2). Daten-Backups schließen `keys/` und `Kind 4`-Caches zwingend aus; Wiederherstellungen unterhalb von `effective_erased_through` sind ohne vollständiges Pre-Open-Löschreplay gegen das signierte `ErasureLedger` fail-closed gesperrt (`INV-BACKUP-1`).

  

### Änderung S-10 — Anhang A (direkt nach §10): Korrektur & Ergänzung der Kernkonstanten (`contextra-types`)

**Fundstelle:** `docs/SPEC.md`, Anhang A („Verbindliche Kernkonstanten“): Zeile `ERASE_RESERVE_MIN_MICRO / EDGE / BASE` ersetzen und die folgenden neuen Zeilen am Tabellenende anfügen.

  

| `ERASE_RESERVE_MIN_MICRO / EDGE / BASE` | `u64` | `20 / 72 / 264 MiB` | `[F]` | Korrigiert (`B-8`): `>= ceil(1,33 · ceil(1,15 · (2·MAX_FILE_BYTES + LOG_SEGMENT_BYTES + 2·C_max)))` für schrittweises `erase` inkl. `KeyRun` bei vollem Datenträger (`INV-ENOSPC-1`). |

| `DIR_LOCK_FILE` | `&str` | `".dirlock"` | `[F]` | Einheitlicher Name der exklusiven Verzeichnissperre (`INV-LOCK-2`, beseitigt `LOCK`-vs.-`.dirlock`-Drift). |

| `RELOCATE_PRESSURE_DEAD_RATIO_BPS` | `u16` | `2_500` | `[P]` | Temporäre Umlagerungsschwelle (25,00 %) bei `< SPACE_PRESSURE_FREE_PCT` Freiplatz (`B-8`). |

| `SPACE_PRESSURE_FREE_PCT` | `u8` | `15` | `[P]` | Freiplatz-Schwelle zur Aktivierung des Platzdruck-Umlagerns (`B-8`). |

| `TOMBSTONE_COMPACT_DENSITY_BPS` | `u16` | `2_000` | `[P]` | Grabstein-Dichte je Delta-Lauf (20,00 %), ab der `ctx-maint` vorzeitig in die Basis zusammenführt (`B-4`). |

| `MAX_TOMBSTONE_SKIPS_BEFORE_HINT` | `u32` | `1_024` | `[P]` | Konsekutive Grabstein-Skips in `ScanCursor`, ab denen ein Merge-Hinweis ausgelöst wird (`B-4`). |

| `KEYRUN_BLOOM_BITS_PER_KEY` | `u8` | `10` | `[P]` | Cache-Line-Blocked-Bloom je `KeyRun` (~1,25 B/Key, abgeleitet ohne Zusatz-Hash aus `IndexKey`, `B-9`). |

| `WALL_DRIFT_MAX_MS` | `u64` | `3_600_000` | `[P]` | Maximale Abweichung zwischen Wanduhr und `CLOCK_BOOTTIME` (1 h), bevor `WallTrust::Untrusted` greift (`B-6`). |

| `MIN_PLAUSIBLE_UNIX_MS` | `i64` | `1_735_689_600_000` | `[F]` | Untere Plausibilitätsgrenze (`2025-01-01T00:00:00Z`) zur Erkennung RTC-loser Neustarts (`B-6`). |

| `BACKUP_LEASE_MAX_SECS` / `_MICRO` | `u64` | `1_800` / `600` | `[P]` | Harte Höchstlaufzeit einer `BackupLease` gegen dauerhafte Löschblockade (`B-5`). |

  

---

## 7. Umsetzungsplan (nach Format-8-Abnahme)

Gemäß `SPEC.md` §5.8 und `D-207` §1.5 entsteht **kein Format-9-Produktionscode vor Abschluss der Format-8-Abnahme** **`B-539`** **(****`AB-1`****…****`AB-6`****)** [Soll]. Alle Sofortmaßnahmen in Phase 0a/0b sind formatunabhängig bzw. betreffen Dokumentation, Lockfile-Hygiene, Gates und das Messfundament; Wellen 0 bis 4 starten erst nach einer Neubau-Entscheidung aus `B-539` [Soll].

  

|**Phase / Welle**|**Reihenfolge & Abhängigkeiten**|**Geschlossene Lücken**|**Verifikations- und Messbeleg (Gate)**|
|---|---|---|---|
|**Phase 0a — Sofort-Hygiene & Normen** _(vor_ _`B-539`__, 0 Format-9-Code)_|1. Änderungen aus Abschnitt 5 & 6 in `SPEC.md`, `D-207` §3.6/§3.7, `Format_9S.md` und `CLAUDE.md` einpflegen. 2. `cargo update -p serde -p pin-project-lite` (Yank-Fix). 3. `B-548` beheben (`lsm/reserve.rs:82` über `AppendFile::sync_all`) und `wal_bench` als `B-550` trennen.|`Z-2`–`Z-7`, Lockfile-Blocker|`cargo deny check` grün; `cargo test -p contextra-arch-tests --test arch d109` grün (ohne neue `SYNC_AUSNAHMEN`); `docs_consistency.py` grün (`R-13`).|
|**Phase 0b — Mess-, Gate- & Crash-Fundament** _(vor_ _`B-539`__, beide Wege)_|4. `B-1071` Messhygiene (`HdrHistogram` CO + `fadvise`). 5. Fehlende Architektur-Gates (`B-950`, `B-44e`, `P18` Loom-Typcheck, Konstanten-Abgleich, `INV-EGRESS-1`) in `tests/arch` umsetzen. 6. `B-528` `CrashVfs` erweitern (`FsyncEioCleanCache`, `SyncDirFail`, `UnlinkRollbackOnCrash`, `TornMultiSector`, `EnospcQuota`) + LazyFS-Läufer. 7. Messungen `M1`/`EXP-1`, `EXP-2`, `EXP-3`/`M5`, `M3`, `B-50c` (Loopback-`ext4`) und Abnahme `B-539`.|`Z-1`, `Z-8`|Alle neuen Gates einmal absichtlich rot geprüft (`R-12`); `B-539` (`AB-1`…`AB-6`) auf festem Commit entschieden. **Harter Entscheidungsstopp:** Besteht Format 8 → Spur `S2a` (Härten: `B-2`/`B-7`/`B-8`/`Z-9` auf Format 8 anwenden); scheitert Format 8 → Freigabe Wellen 0–4 (`kern9`).|
|**Welle 0 — Fundament, VFS & Codecs** _(nach Go aus_ _`B-539`__)_|Hängt ab von: Phase 0a/0b. Neue Konstanten/Newtypes in `contextra-types` (`IndexKey`, `FsClass::OverlayFs/VirtioFs`, `DirSyncStatus`, `ERASE_RESERVE_MIN_*`); `Vfs9` (`close_checked`, `hardlink_count`, `free_inodes`, `ErasureLedger`); `codec.rs` (inkl. `KeyRun` 10-Bit-Blocked-Bloom, `BootClockMap` TLV 7, `IdempotencyTable` TLV 6 mit `window_floor`, `RecordKind::Pad`); Golden-Fixtures, 6 Fuzzer, Kani, `trybuild`.|`B-3` (Codecs), `B-6` (TLV 7), `B-7` (`FsClass`), `B-9` (Bloom-Codec), `Z-10` (`IndexKey`)|`golden_v9` `CHECKSUMS.blake3` + Negativ-Fixtures (`alter Seed`, `alte Kette`, `NonZeroReserved`, `Format 8`); 6 Cargo-Fuzzer ≥ 1 h; Kani `0.68.0` auf 6 Zielen; `sb_profile_id_roundtrip`.|
|**Welle 1 — Vertikaler Kern-Durchstich** _(Stop-Loss 9.000 neue LoC)_|Hängt ab von: Welle 0 + `EXP-2`. `log.rs` (Pre-Warming + `sync_dir` vor Seite 0), `commit.rs` (Idempotenz nur für `Some(key)`, `window_floor`), `index.rs` (`PointerTable` + `KeyRunSet` auf `IndexKey` + Blocked-Bloom + Tombstone-Überdeckung/-Elision + Skip-Limit), `publish.rs` (`DurableFileWitness` + `ckpt`-`sync_dir`), `recovery.rs` (`.dirlock` + `O_CLOEXEC` + `(st_dev, st_ino)`-Register + `X`-vor-`K`-Replay + `ClockDriftGuard`).|`B-1`, `B-3`, `B-4`, `B-6`, `B-7`, `B-9`, `B-10`, `Z-2`, `Z-10`|Rote Tests zuerst: `rt01`, `rt02`, `rt05`, `rt07`, `rt09`, `rt15`, `rt16`, `rt17`; `pt_commit_is_logarithmic`, `pt_reader_sees_no_torn_view` (Loom + 2.000 Shuttle-PCT), `pt_resident_bytes_matches_ledger`; Differenztest `10^6` Ops gegen `redb 5.0.1`; `M3` (Bloom-Verifikation); LazyFS ≥ 3.500 ACKs; `dm-log-writes`.|
|**Welle 2 — Budget,** **`RESERVE`****, FADE-Löschen & Backup**|Hängt ab von: Welle 1 + `EXP-3`. `budget.rs` (korrigierte `RESERVE` `20/72/264 MiB`, adaptiver 25-%-Drucktrigger, `free_inodes`), `cache.rs` (`O_DIRECT` oder `BufferedNoCache` nach `EXP-3`), `erase.rs` (schrittweises 1-Segment-`erase`, `Kind 4`-Abwurf, `unlink + sync_dir` vor `verify_erased` + `st_nlink == 1` + `DeletionProofV4`, Dual-Uhr-`enforce_purge_deadlines`), `backup.rs` (`BackupSource` ohne `Kind 4`/`keys/`, `BACKUP_LEASE_MAX_SECS`, `ErasureLedger`, `restore_with_erasure_replay`).|`B-2`, `B-5`, `B-8`|`rt03` (echtes 100 % volles Loopback-`ext4` + `OverlayFs`/`btrfs`-Ablehnung), `rt10`, `rt13`, `rt14`, `rt18`, `rt19`; Löschmatrix `c1`–`c7`; `EXP-1` (`WA ≤ 3,5×`); `cargo-mutants` 100 % auf `erase.rs`.|
|**Welle 3 & 4 — Engine-Naht, Konsumenten & Cutover**|Hängt ab von: Welle 2. `contextra-engine` stellt auf `MandatorySync` (`VisTable`/Taint/ACL) vs. `RankingAsync` (`Text`/`Vector`/`Graph`), `engine_applied_seq`-Klammerung und `IndexCache` um; `contextra-store` verliert `tokio`/`ahash`/`rand`/`parking_lot`/`serde`; `contextra-checkpoint` und Format 8 werden atomar entfernt; `capabilities.toml`, `deny.toml` (`TRANSITION E29` raus) und `docs_consistency.py` nachziehen.|`Z-9`, `Z-6` (`W-01`)|`rt12`, `rt20`, `rt21`; `M4`/`M6`/`M7` (`Micro ≤ 112 MiB`, `Edge ≤ 220 MiB` Ziel / `≤ 250 MiB` Gate); 1.000 physische Stromtrennungen auf R0 und R2 vor Feldfreigabe.|

---

## 8. Offene Fragen (Hardware-Experimente)

Die folgenden sieben Fragen sind statisch nicht entscheidbar und verlangen Messungen auf realer Zielhardware (**R0**: Cortex-A53/A55, 1 GB RAM, 32 GB eMMC 5.1 `ext4`; **R1**: x86_64 NVMe `ext4`; **R2**: Jetson Orin NX NVMe `ext4`) [Ungeprüft]:

1. **`EXP-H1`** **— Reales** **`AWUPF`****/****`NAWUPF`****- und PSOW-Verhalten unter physischer Stromtrennung (R0 & R2):** Abfrage von `nvme id-ctrl`/`id-ns`, `statx(STATX_WRITE_ATOMIC)` und `mmc extcsd read` sowie 1.000 harte Relay-Stromtrennungen mit `AckLog`. _Kippregel:_ Verletzt ein eMMC-Typ Powersafe Overwrite über 4-KiB-Seiten (z. B. 16-KiB-NAND-Erase-Pages), greift ein Hardware-Whitelist-Gate oder eine 16-KiB-Gruppenausrichtung für R0.
    
2. **`EXP-H2`** **—** **`FALLOC_FL_WRITE_ZEROES`** **vs. 4-KiB-Prezero vs.** **`fallocate(0)`** **(R0 & R2, koppelt an** **`EXP-1`****/****`M1`****):** Vergleich von realem Kernel (L4T 6.8 vs. Linux ≥ 6.17) auf 100k × 3 KiB und 100k × 200 B (20 % Overwrite) über `/sys/block/*/stat` (`sectors_written`) und `mmc extcsd` (`DEVICE_LIFE_TIME_EST_TYP_A/B`). _Kippregel:_ Kostet 4-KiB-Prezero > 40 % der Gesamt-Bytes und ist `fallocate(0)` ≤ 1,5× langsamer, wird Prezero auf R0/R2 deaktiviert (`M1`).
    
3. **`EXP-H3`** **—** **`O_DIRECT`** **+ 10-Bit-Blocked-Bloom vs.** **`pread + RWF_DONTCACHE`** **auf R0 eMMC & R2 Jetson UMA (****`EXP-3`****/****`M5`** **+** **`M3`****):** 5.000 Kalt-Punktlese- und Top-30-Batches nach `POSIX_FADV_DONTNEED` unter 10-MB/s-Schreiblast und CUDA-Last (`n = 10`, `MemorySwapMax=0`, `HdrHistogram` CO). _Kippregel:_ Liegt `O_DIRECT` im p99 > 1,3× über `pread + RWF_DONTCACHE` auf NVMe und eMMC, schaltet der Lesepfad formatneutral auf `BufferedNoCache` um.
    
4. **`EXP-H4`** **— 4-KiB-Record-Padding (****`RecordKind::Pad`****,** **`pad ≤ 512 B`****) vs. 2-Seiten-****`pread`** **(R0 & R1):** Gepaarte Messung auf `GermanQuAD`/`MIRACL-de` (`100k × 384d`) zu realer WA (`/sys/block/*/stat`), SA und Top-30-p99-Latenz, um den Netto-Gewinn der Grenzschnitt-Vermeidung zu quantifizieren.
    
5. **`EXP-H5`** **— Adaptiver Platzdruck-Trigger (****`50 %`** **→** **`25 %`****) auf echter 4-GiB-****`ext4`****-Partition (R0):** 24-h-Dauerlast (30 % Updates) bis 90 % Füllstand auf realer 4-GiB-Partition mit anschließendem `erase --stage purged` unter `ReadOnlyDegraded` (`RT-03`) zur Prüfung auf `ENOSPC`-Oszillation und TBW-Budgeteinhaltung.
    
6. **`EXP-H6`** **—** **`sync_dir`****-Latenz bei schrittweisem 1-Segment-Löschen auf eMMC (R0):** Messung von 100 Erases auf `scale_100k` gegen das 5-s-Gate (`M6`), im Vergleich 1 Segment/Zyklus (Pflicht in `ReadOnlyDegraded`) vs. gebündelte `K` Segmente im Normalbetrieb (bei Freiplatz `≥ 2 × M × MAX_FILE`).
    
7. **`EXP-H7`** **— Synchroner** **`MandatorySync`****-Rebuild (****`VisTable`** **+ ACL/Taint) im** **`128-MiB`****-****`Micro`****-Profil (R0):** Kaltstart nach Entfernen aller `Kind 4`-Dateien eines `50k × 384d`-Bestands (`POSIX_FADV_DONTNEED`), Messung von Dauer bis `MandatorySync`-Bereitschaft und Peak-RAM (`CountingAlloc` + `cgroup memory.peak` strikt `≤ 112 MiB`).
    

---

## 9. Quellen

1. **Linux man-pages —** **`fsync(2)`** **/** **`fdatasync(2)`** (Verzeichnis-`fsync`, `EIO`-Reporting ab Linux 4.13): [https://man7.org/linux/man-pages/man2/fsync.2.html](https://man7.org/linux/man-pages/man2/fsync.2.html)
    
2. **Linux man-pages —** **`fallocate(2)`** (`mode = 0`, `FALLOC_FL_ZERO_RANGE`, `FALLOC_FL_WRITE_ZEROES` ab Linux 6.17): [https://man7.org/linux/man-pages/man2/fallocate.2.html](https://man7.org/linux/man-pages/man2/fallocate.2.html)
    
3. **Linux man-pages —** **`flock(2)`** (Open File Description, `dup`/`fork`, NFS, CIFS/SMB Mandatory Locking): [https://man7.org/linux/man-pages/man2/flock.2.html](https://man7.org/linux/man-pages/man2/flock.2.html)
    
4. **Linux man-pages —** **`fcntl(2)`** (`F_SETLK` vs. `F_OFD_SETLK`): [https://man7.org/linux/man-pages/man2/fcntl.2.html](https://man7.org/linux/man-pages/man2/fcntl.2.html)
    
5. **Linux man-pages —** **`open(2)`** (`O_DIRECT`, `O_DSYNC`, `O_CLOEXEC`): [https://man7.org/linux/man-pages/man2/open.2.html](https://man7.org/linux/man-pages/man2/open.2.html)
    
6. **Linux Kernel Documentation — ext4 Atomic Block Writes (****`RWF_ATOMIC`****,** **`statx`****, kein Software-Fallback):** [https://docs.kernel.org/filesystems/ext4/atomic_writes.html](https://docs.kernel.org/filesystems/ext4/atomic_writes.html)
    
7. **Corbet, J. (2018) —** **_PostgreSQL's fsync() surprise_** **(****`fsyncgate`****, LWN.net):** [https://lwn.net/Articles/752063/](https://lwn.net/Articles/752063/)
    
8. **PostgreSQL Wiki —** **_Fsync Errors_** **(****`PANIC on fsync() failure`****,** **`errseq_t`****):** [https://wiki.postgresql.org/wiki/Fsync_Errors](https://wiki.postgresql.org/wiki/Fsync_Errors)
    
9. **Rebello, A., Patel, Y., Alagappan, R., Arpaci-Dusseau, A. C., & Arpaci-Dusseau, R. H. (2020/2021) —** **_Can Applications Recover from fsync Failures?_** **(USENIX ATC '20 / ACM TOS):** [https://www.usenix.org/conference/atc20/presentation/rebello](https://www.usenix.org/conference/atc20/presentation/rebello) · PDF: [https://par.nsf.gov/servlets/purl/10299723](https://par.nsf.gov/servlets/purl/10299723)
    
10. **Pillai, T. S., Chidambaram, V., Alagappan, R., Al-Kiswany, S., Arpaci-Dusseau, A. C., & Arpaci-Dusseau, R. H. (2014) —** **_All File Systems Are Not Created Equal_** **(ALICE, USENIX OSDI '14):** [https://www.usenix.org/conference/osdi14/technical-sessions/presentation/pillai](https://www.usenix.org/conference/osdi14/technical-sessions/presentation/pillai) · PDF: [https://files.usenix.org/s3fs-public/cdn/osdi14-paper-pillai.pdf](https://files.usenix.org/s3fs-public/cdn/osdi14-paper-pillai.pdf)
    
11. **Mohan, J., Martinez, A., Ponnapalli, S., Raju, P., & Chidambaram, V. (2018) —** **_Finding Crash-Consistency Bugs with Bounded Black-Box Crash Testing_** **(CrashMonkey & ACE, USENIX OSDI '18):** [https://www.usenix.org/conference/osdi18/presentation/mohan](https://www.usenix.org/conference/osdi18/presentation/mohan) · PDF: [https://www.usenix.org/system/files/osdi18-mohan.pdf](https://www.usenix.org/system/files/osdi18-mohan.pdf)
    
12. **Jeon, J., Kim, J., Noh, S. H., & Seo, E. (2025) —** **_AWUPF Rediscovered: Atomic Writes to Unleash Pivotal Fault-Tolerance in SSDs_** **(USENIX FAST '25):** [https://www.usenix.org/conference/fast25/presentation/jeon](https://www.usenix.org/conference/fast25/presentation/jeon) · PDF: [https://www.usenix.org/system/files/fast25-jeon.pdf](https://www.usenix.org/system/files/fast25-jeon.pdf)
    
13. **Zhang, Y. / LWN.net (2025) —** **_fallocate: introduce_** **_`FALLOC_FL_WRITE_ZEROES`_** **_flag_** **(****`STATX_ATTR_WRITE_ZEROES_UNMAP`****, NVMe** **`DEAC`****):** [https://lwn.net/Articles/1018299/](https://lwn.net/Articles/1018299/) · [https://lwn.net/Articles/1031713/](https://lwn.net/Articles/1031713/)
    
14. **Lu, L., Pillai, T. S., Arpaci-Dusseau, A. C., & Arpaci-Dusseau, R. H. (2016/2017) —** **_WiscKey: Separating Keys from Values in SSD-Conscious Storage_** **(USENIX FAST '16 / ACM TOS):** [https://files.usenix.org/s3fs-public/cdn/fast16-papers-lu.pdf](https://files.usenix.org/s3fs-public/cdn/fast16-papers-lu.pdf) · [https://research.cs.wisc.edu/wind/Publications/joint/tos17-lu.pdf](https://research.cs.wisc.edu/wind/Publications/joint/tos17-lu.pdf)
    
15. **RocksDB Engineering Blog (Juni 2026) —** **_Range Tombstone Conversion: Faster Scans Over Long Runs of Deletes_** **(RocksDB 11.3.0):** [https://rocksdb.org/blog/2026/06/22/range-tombstone-conversion.html](https://rocksdb.org/blog/2026/06/22/range-tombstone-conversion.html)
    
16. **RocksDB —** **_DeleteRange_** **Blog,** **`db_impl_open.cc`** **(****`WALRecoveryMode`****,** **`SyncManifest`****) &** **`fs_posix.cc`** **(****`LockFile`****,** **`locked_files`****):** [https://rocksdb.org/blog/2018/11/21/delete-range.html](https://rocksdb.org/blog/2018/11/21/delete-range.html) · [https://github.com/facebook/rocksdb/blob/main/db/db_impl/db_impl_open.cc](https://github.com/facebook/rocksdb/blob/main/db/db_impl/db_impl_open.cc) · [https://github.com/facebook/rocksdb/blob/main/env/fs_posix.cc](https://github.com/facebook/rocksdb/blob/main/env/fs_posix.cc)
    
17. **RocksDB Wiki —** **_How to backup RocksDB_** **(****`BackupEngine`****,** **`DisableFileDeletions`****):** [https://github.com/facebook/rocksdb/wiki/How-to-backup-RocksDB/75cec9f123b3c4bf63a65dd76aa0556ae65cd71f](https://github.com/facebook/rocksdb/wiki/How-to-backup-RocksDB/75cec9f123b3c4bf63a65dd76aa0556ae65cd71f)
    
18. **CockroachDB Pebble —** **`vfs/vfs.go`****,** **`compaction.go`****, Issue** **`#6203`** **(****`Close()`****-Fehler) & Value Separation Blog:** [https://github.com/cockroachdb/pebble/blob/master/vfs/vfs.go](https://github.com/cockroachdb/pebble/blob/master/vfs/vfs.go) · [https://github.com/cockroachdb/pebble/blob/master/compaction.go](https://github.com/cockroachdb/pebble/blob/master/compaction.go) · [https://github.com/cockroachdb/pebble/issues/6203](https://github.com/cockroachdb/pebble/issues/6203) · [https://www.cockroachlabs.com/blog/value-separation-pebble-optimization/](https://www.cockroachlabs.com/blog/value-separation-pebble-optimization/)
    
19. **BadgerDB (****`dgraph-io/badger`****) —** **`levels.go`** **(Tombstone-Clamping** **`#2286`** **& Elision):** [https://github.com/dgraph-io/badger/blob/main/levels.go](https://github.com/dgraph-io/badger/blob/main/levels.go)
    
20. **PingCAP TiKV Titan Overview & Scavenger+ (2025,** **`arXiv:2508.13935`****, Space Amplification in BlobDB/Titan/TerarkDB):** [https://docs.pingcap.com/tidb/stable/titan-overview/](https://docs.pingcap.com/tidb/stable/titan-overview/) · [https://arxiv.org/pdf/2508.13935](https://arxiv.org/pdf/2508.13935)
    
21. **GLORAN (2025,** **`arXiv:2511.06061`****) — Range-Delete-Overhead in LSM-Trees:** [https://arxiv.org/pdf/2511.06061](https://arxiv.org/pdf/2511.06061)
    
22. **SQLite Official Documentation —** **_Atomic Commit_****,** **_Powersafe Overwrite_****,** **_WAL_****,** **_File Format_** **&** **_Online Backup API_****:** [https://www.sqlite.org/atomiccommit.html](https://www.sqlite.org/atomiccommit.html) · [https://sqlite.org/psow.html](https://sqlite.org/psow.html) · [https://www.sqlite.org/wal.html](https://www.sqlite.org/wal.html) · [https://www.sqlite.org/fileformat.html](https://www.sqlite.org/fileformat.html) · [https://www.sqlite.org/backup.html](https://www.sqlite.org/backup.html)
    
23. **LMDB 1.0 Official Documentation (Lockfile-Semantik, Same-Process Double-Open, Remote FS):** [http://www.lmdb.tech/doc/](http://www.lmdb.tech/doc/)
    
24. **LevelDB — Issue** **`#193`** **(****`SyncDirIfManifest`** **nach Stromausfall):** [https://github.com/google/leveldb/issues/193](https://github.com/google/leveldb/issues/193)
    
25. **Wei, M., Grupp, L., Spada, F. E., & Swanson, S. (2011) —** **_Reliably Erasing Data From Flash-Based Solid State Drives_** **(USENIX FAST '11):** [https://www.usenix.org/event/fast11/tech/full_papers/Wei.pdf](https://www.usenix.org/event/fast11/tech/full_papers/Wei.pdf)
    
26. **NIST SP 800-88 Rev. 2 (September 2025) —** **_Guidelines for Media Sanitization_** **(§3.2 Cryptographic Erase):** [https://csrc.nist.gov/pubs/sp/800/88/r2/final](https://csrc.nist.gov/pubs/sp/800/88/r2/final) · PDF: [https://nvlpubs.nist.gov/nistpubs/SpecialPublications/NIST.SP.800-88r2.pdf](https://nvlpubs.nist.gov/nistpubs/SpecialPublications/NIST.SP.800-88r2.pdf)
    
27. **EDPB Guidelines 02/2025 (v2.0, Juli 2026) — Art. 17 DSGVO, Cryptographic Erase, Residual Ciphertext & Backups:** [https://www.edpb.europa.eu/system/files/2026-07/edpb_guidelines_202502_blockchain_v2_en.pdf](https://www.edpb.europa.eu/system/files/2026-07/edpb_guidelines_202502_blockchain_v2_en.pdf)
    
28. **DIN EN ISO/IEC 27555:2025-09 — Leitlinien zur Löschung personenbezogener Daten (inkl. Backups):** [https://www.dinmedia.de/de/norm/din-en-iso-iec-27555/390032326](https://www.dinmedia.de/de/norm/din-en-iso-iec-27555/390032326)
    
29. **NVMe Atomarität (****`AWUN`****/****`AWUPF`****/****`NAWUPF`****/****`NABO`****/****`NABSPF`****) — Linux** **`drivers/nvme/host/core.c`** **& Fachanalysen:** [https://github.com/torvalds/linux/blob/master/drivers/nvme/host/core.c](https://github.com/torvalds/linux/blob/master/drivers/nvme/host/core.c) · [https://www.leviathansystems.co/articles/nvme-atomic-write-versus-persistence-and-transactions](https://www.leviathansystems.co/articles/nvme-atomic-write-versus-persistence-and-transactions) · [https://www.thomas-krenn.com/de/wiki/NVMe_physical_block_size](https://www.thomas-krenn.com/de/wiki/NVMe_physical_block_size)
    
30. **OP-TEE Secure Storage Docs (JEDEC JESD84-B51 eMMC 5.1 Reliable Write):** [https://optee.readthedocs.io/en/latest/architecture/secure_storage.html](https://optee.readthedocs.io/en/latest/architecture/secure_storage.html)
    
31. **Produktions-Postmortems zu** **`flock`****,** **`fsyncgate`** **&** **`ext4`****-Unwritten-Extents (Docker** **`#765`****, Redis** **`#16564`****, Valkey** **`#5984`****):** [https://github.com/docker/desktop-feedback/issues/765](https://github.com/docker/desktop-feedback/issues/765) · [https://github.com/redis/redis/issues/16564](https://github.com/redis/redis/issues/16564) · [https://github.com/valkey-io/valkey/issues/5984](https://github.com/valkey-io/valkey/issues/5984)