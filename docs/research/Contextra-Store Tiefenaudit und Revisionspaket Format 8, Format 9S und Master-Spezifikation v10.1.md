# Contextra-Store Tiefenaudit und Revisionspaket: Format 8, Format 9S und Master-Spezifikation v10.1

## L1 — Management-Zusammenfassung

Dieses Revisionspaket schließt die blinden Flecken des Speicherkerns `contextra-store` für beide Architekturlinien — den produktiven Bestandspfad (**Format 8**, `STORE_FORMAT = 8`) und den Zielentwurf (**Format 9S**, Option R2) — und liefert unmittelbar einsetzbare, widerspruchsfreie Patch-Blöcke für `docs/Contextra-Store_Format_9S.md` (9S) und `docs/SPEC.md` (SPEC v10.1). Die unabhängige Prüfung am Commit `6cfc1d4376f38f93abbb425d30fc238f79b7bcc1` verifiziert sämtliche 9S- und SPEC-Befunde des Vorab-Audits (Anlage A), präzisiert drei Befunde (`F-03`, `F-04`, `F-12`) und deckt **13 neue Befunde (****`N-01`** **bis** **`N-13`****)** auf — darunter **sechs neue S1-Befunde (****`N-02`** **bis** **`N-06`****,** **`N-09`****)**, angeführt von drei internen Architekturbrüchen innerhalb des Format-9S-Entwurfs selbst: (1) Der nach `D-209`/`W-06` als „adressunabhängig“ geführte `XXH3-64`-Seed `store_id ‖ segment_id` samt Einbeziehung von `commit_seq` macht die Vorberechnung im Aufrufer-Thread unmöglich und zerstört 100 % der Records nach einer FADE-Umlagerung in ein neues Segment (`N-03`), (2) die Speicherung von `BLAKE3-128`-Hashes im Schlüsselindex bricht lexikografische Range-Scans (`Snapshot::cursor`, `seek`) und Präfix-Kompression mathematisch (`N-02`), und (3) der in 9S §6.6 vorgesehene stille Superblock-Fallback auf den älteren Slot bei gültigem neuerem Slot und defektem Checkpoint kann bestätigte Commits sowie DSGVO-Löschnachweise (`erased_through`) unbemerkt zurückrollen (`N-04`). Hinzu kommt, dass ein einzelner Basis-`KeyRun` unter `INV-ENOSPC-1` (`MAX_FILE_BYTES`) bereits bei 77.596 (`Micro`) bzw. 311.068 Schlüsseln (`Edge`) überläuft (`N-01`).

  

Für alle **28 S1- und S2-Befunde** liegen vollständig durchgeplante Lösungen (`D-NEU-1` bis `D-NEU-12`), Byte-Layout-Korrekturen ohne Vergrößerung von Superblock (4.096 B) oder Frame-Header (64 B), **11 neue Invarianten** unter vollem Erhalt aller bestehenden Zusagen, **10 neue Red-Team-Absturzfälle (****`RT-15`** **bis** **`RT-24`****)** sowie vollständige Patches für 9S (L4) und SPEC (L5) vor. **Evidenz-Vorbehalt:** Beide Zieldokumente (`9S` und `SPEC`) wurden vollständig am Volltext statisch geprüft. Dagegen lagen die vollständigen Rust-Funktionskörper einzelner Format-8-Dateien (`erasure/mod.rs`, `io_seam/real_fs.rs`, `io_seam/append_file.rs`, `lsm/recovery.rs`, `wal/mfw5.rs`, `lsm/pins.rs`, `txn/pins.rs`) sowie die Einzeltexte von `D-207 §1.5/§3.6/§5.2`, `D-209`, `BACKLOG.md`, `capabilities.toml` und `deny.toml` im Kontextauszug nicht zeilengetreu vor. Die entsprechenden Format-8-Codebefunde aus Anlage A.1 werden daher sauber als _mechanistisch belegt, lokale Zeilenprüfung offen_ in L2 und L8 geführt und nicht als eigenständig zeilenverifiziert ausgegeben.

  

|**Rang**|**Befunde**|**Risiko-Kurzbeschreibung**|**Format**|**Schweregrad**|**Lösung (`D-NEU-n`)**|**Restrisiko nach Lösung**|
|---|---|---|---|---|---|---|
|**1**|`F-10`|`W-07` (`K` ohne Rumpfbytes) akzeptiert bei Multi-Sektor-Reordering 4 von 162 Zuständen fälschlich als intakten Frame (halber Commit oder stiller Bitrot).|9S|**S1**|`D-NEU-1`: Recovery berechnet `X` je Record zwingend neu; `K` bindet `(rec_seq_i ‖ X_i)`; lückenlose Log-Ende-Regel.|Gering: 64-Bit-`XXH3`-Kollisionsrisiko (`2^-64`) nur bei unverschlüsselten Stores; bei Verschlüsselung durch AEAD + `CMT-4` eliminiert.|
|**2**|`N-03`|`X`-Seed `store_id ‖ segment_id` + `commit_seq` unter `X` bricht Aufrufer-Vorberechnung und macht 100 % der FADE-umgelagerten Records unlesbar.|9S|**S1**|`D-NEU-3`: `X`-Seed ausschließlich aus `store_id`, `commit_seq = 0` im `X`-Input; Adressbindung über `K` (Art 1) und `M_rec` (Art 2, auch plain).|Minimal: vollständig in Welle 0 durch Golden-Fixtures und FADE-Roundtrip-Tests verifizierbar.|
|**3**|`N-04`, `H-04`, `N-05`|Stiller Superblock-Fallback bei validem Slot + fehlendem Checkpoint rollt `erased_through` zurück; fehlende Eltern-`sync_dir`-Kette bei Erstanlage und `subjects.kdb`-Altslot-Crash-Fenster.|beide|**S1**|`D-NEU-6`: Fallback streng nur bei korruptem Slot (`H`/`M` ungültig); lückenlose `sync_dir`-Kette inkl. Elternverzeichnis; `subjects.kdb`-Crash-Fortsetzung bei `open()`.|Mittel (Hardware): hängt an ehrlicher Platten-Flush-Semantik (`FUA`/PLP), nur durch 1.000 Stromtrennungen auf R0/R2 prüfbar.|
|**4**|`H-02`, `N-09`, `H-01`|Gepufferter `O_DIRECT`-Fallback unterläuft `reload_cold()` nach `fsync`-`EIO` (clean-markierte Page-Cache-Seiten); Format-8-`rollback_error` setzt auf demselben FD fort.|beide|**S1**|`D-NEU-5`: `reload_cold()` fail-closed ohne verifiziertes `O_DIRECT`; Verbot von `O_DIRECT\|O_CREAT`; Format 8 vergiftet FD sofort bei `EIO`.|Gering auf `ext4 (data=ordered)`/`XFS`; auf virtualisierten Block-Backends ohne echtes `O_DIRECT`-Passthrough bleibt Neustart/Reboot nötig.|
|**5**|`N-02`|`BLAKE3-128`-gehashte Schlüssel im `KeyRun`/`PointerTable` brechen geordnete Range-Scans (`cursor`, `seek`) und Präfix-Kompression.|9S|**S1**|`D-NEU-8`: PII-freie kanonische Struktur-Schlüssel (`≤ 128 B`), `KeyRun`-Blöcke unter `Store-DEK`-AEAD, getrennte `key_box` im Record (`+28–32 B`) für schlüssellose FADE-Umlagerung.|Gering: erfordert konsequente Durchsetzung von `INV-KEY-1` (keine Klartext-PII in Schlüsseln) in Ring 3.|
|**6**|`F-01`, `F-02`, `H-03`, `N-06`|Unbereinigte PII-Reste in Format-8-Quarantäne (fehlendes `sync_dir`, flüchtige Wanduhr-Frist) und hinter abgeschnittenem 9S-Log-Ende brechen `INV-DELETE-3/5`.|beide|**S1**|`D-NEU-4`: `ftruncate(o) + fsync` + `earliest_purge_deadline` für 9S-Abrisse; persistente BootClock-Fristen und fail-closed `sync_dir` in Format 8.|Restrisiko FTL/Journal (`ext4 jbd2`), wie in SPEC §9.2 ehrlich über Subject-DEK-`CryptoShred` abgegrenzt.|
|**7**|`N-01`, `F-12`, `H-06`, `N-07`|Einzel-Basis-`KeyRun` sprengt `MAX_FILE_BYTES` bei 77,6k/311,1k Keys (`INV-ENOSPC-1`-Bruch); fehlende RAM-/Schlüsselraum-Admission-Control; ungedeckelte Basis-Merge-WA.|9S|**S2**|`D-NEU-9`: Bereichs-partitionierte Basis-Shards (`≤ MAX_FILE_BYTES`), Überlappungs-Merge, harte Profil-Kappen (`MAX_LIVE_KEYS`, `POINTER_TABLE_HARD_CAP`) und `CommitRefused::KeyspaceFull`.|Gering: reale B-Baum- und Shard-Merge-WA unter Zipf-Last auf Zielhardware noch durch `EXP-9` zu kalibrieren.|
|**8**|`F-11`|512e-Torn-Write des Segmentkopfs bei Aktivierung löst fälschlich fatales `LogCorruption` aus (Verfügbarkeitsverlust nach harmlosem Stromausfall).|9S|**S2**|`D-NEU-2`: Zweistufige Aktivierung (`Header + fdatasync` vor erster Gruppe) + 4-Bedingungen-Beweis für unbestätigten Torn Header → `unlink` + `sync_dir` + neue `seg_id`.|Minimal: 16-Zustands-Enumeration zeigt 0 falsche Akzeptanzen und 0 falsch-fatale Starts.|
|**9**|`F-13`|Zählbasiertes Idempotenzfenster (`65.536`) läuft bei hoher Rate nach ~6,5 s ab und bricht das sichere Retry-Versprechen nach `DurabilityOutcomeUnknown`.|9S|**S2**|`D-NEU-7`: Raten-/zeitunabhängiger Writer-Wasserstand `(writer_id, writer_epoch, writer_seq)` + `last_batch_hash` in 0 Zusatzbytes im `CFR9`-Header (`16/64/256 KiB` im Checkpoint).|Gering: setzt eindeutige, über Neustarts stabile `WriterId`-Vergabe (bzw. Epochen-Bump) im Aufrufer voraus.|
|**10**|`F-17`, `F-14`, `F-15`, `H-05`, `F-16`|Unabgebildete Syscall-Fehler (`EROFS`/`EDQUOT`/`EMFILE`), fehlendes Hintergrund-Scrubbing, keine Side-by-Side-Migration/Downgrade-Sperre, VM-Klon-`boot_id`-Kollision.|beide|**S2/S3**|`D-NEU-10/11/12`: Vollständige Errno-Matrix, 0-Wear-Scrubbing, Side-by-Side-Migration + `min_reader_format`, `last_host_fingerprint` (VMGenID) + optionaler HW-Rollback-Anker.|Mittel: Einzelkopie-Store kann Bitrot nur erkennen/isolieren, nicht selbst heilen; TPM2/RPMB-Anker hardwareabhängig.|

---

## L2 — Befundkatalog, Vorab-Audit-Verifikation und Pflicht-Prüfraster

### 2.1 Bewertung bereits bekannter Befunde (Abschnitt 4)

Die bereits in 9S §2.1–§2.4 und im Store-Backlog dokumentierten Befunde werden nicht erneut als Funde gezählt, sondern auf Tragfähigkeit der vorgesehenen Lösung für **beide** Pfade (Format-8-Härtung nach `AB-1..6` vs. Format-9S-Neubau) bewertet.

  

|**Bekannter Befund**|**Quelle**|**Bewertung Format 9S**|**Bewertung Format-8-Härtungspfad**|**Handlungsbedarf**|
|---|---|---|---|---|
|`Cargo.lock` mit _yanked_ Paketen (`serde 1.0.229`, `pin-project-lite 0.2.17`)|9S §1, §2.3, §11.3 Nr. 10|**Ausreichend** (Sofort-Vorschritt `cargo update` + `cargo deny check`).|**Ausreichend**, aber lokal gegen HEAD `6cfc1d437` erneut auszuführen (laut 9S §11.3 Nr. 10 ungeprüft seit Anker-Revision).|Sofort-Vorschritt vor S1/Welle 0.|
|Endlosschleife bei Namenskollision in `erase_compact_tick` (`purge_lsm.rs`)|9S §2.4 Nr. 4|**Vollständig gelöst** (monotone `SegmentId(NonZeroU64)`, kein `% 1_000_000`).|**Unzureichend** — kein eigener Härtungs-Backlog-Eintrag für Format 8 vorhanden.|`NEU-S-14`: Harter Iterations-Cap + monotone ID in Format 8.|
|Orphan-SSTable bei Recovery-Spill (`lsm/recovery.rs`)|9S §2.4 Nr. 7|**Vollständig gelöst** (`StagedFile` + Waisenbereinigung nach Log-Replay).|**Unzureichend** — `OutputGuard` fehlt beim Recovery-Spill.|`NEU-S-15`: `OutputGuard` im Recovery-Spill in Format 8.|
|`close()`-Zustand nach Future-Drop (`lsm/engine.rs`)|9S §2.4 Nr. 6|**Vollständig gelöst** (synchrones, besitznehmendes `close(self)`).|**Unzureichend** — `self.closed = true` klemmt nach abgebrochenem Future.|`NEU-S-16`: Cancel-sicheres `close()` in Format 8.|
|`ViewSlot`-`previous`-Rest & 64-Retry-`Conflict` (`engine/apply/view_slot.rs`)|9S §2.1 S-07, §2.4 Nr. 1|**Vollständig gelöst** (`ViewCell<StoreView>`, 0 Locks, 0 Retries).|**Ausreichend** mit `MAX_CUTOVER_RETRIES`-Alarm für 1.0-Härtung.|Keine Zusatzänderung für 9S.|
|Sync/Async-Bruch in `contextra-text`|9S §2.4 Nr. 10|**Vollständig gelöst** (Welle 3: `InvertedIndex<R: KvRead>` synchron).|Besteht unter Format 8 fort, beeinflusst Store-Durability nicht.|Welle 3 bei Neubau.|
|`B-542` (Miri), `B-545` (`ErasureIoStage`), `B-546` (`O_DIRECT`), `B-547` (Crash-Open ≤ 500 ms), `B-549` (leihender Scan)|SPEC §5.8, 9S §2.1/§2.2|**Teilweise unzureichend:** `B-546` ignoriert `reload_cold()`-Fallback-Risiko (`H-02`/`N-09`); `B-549` kollidiert mit gehashten Keys (`N-02`).|**Teilweise unzureichend:** `B-545` deckt `F-01` (`sync_dir`-Fehler Quarantäne) und `F-03` (`write_atomic`-Mehrdeutigkeit) nicht ab.|Integriert in `D-NEU-4`, `D-NEU-5`, `D-NEU-8`, `D-NEU-10`.|
|Offene Messungen `EXP-1`/`EXP-2`, `M1`–`M7`, 1.000 Stromtrennungen (`r1_confirmed = false`)|SPEC §5.8, 9S §10, §11.3|**Lückenhaft** bez. Value-Range-Scans, Zipf-Churn, 4-KiB-Klippe und Scrub-Kosten.|**Lückenhaft** bez. Format-8-WA-Härtung.|Erweitert in L6 (`EXP-1`, `EXP-3`, `M3`, `EXP-8`, `EXP-9`).|

### 2.2 Vollständiger Befundkatalog (Anlage A und neue Befunde N-01 bis N-13)

Schweregrad-Skala: **S1** = Verlust/Fehlbestätigung bestätigter Daten oder gebrochene Löschzusage; **S2** = falsch-fatale Verfügbarkeit, unbegrenztes Wachstum, mehrdeutiger Ausgang; **S3** = Härtung/Betrieb; **S4** = Dokumentqualität. Wo Format-8-Codekörper im Kontextauszug nicht zeilengetreu einsehbar waren, ist dies im Urteil ausdrücklich als _lokale Zeilenprüfung offen (L8)_ vermerkt, um keine ungeprüften Zeilenanker als eigenständig verifiziert auszugeben.

  

|**ID**|**Titel**|**Urteil**|**Format**|**Sev.**|**Beleg (Code / Dokumentabschnitt + Primärquelle)**|**Lösung (→ Patch-ID / D-NEU)**|
|---|---|---|---|---|---|---|
|`F-01`|Quarantäne-Verwerfung ohne belastbaren `sync_dir`|**teilweise bestätigt / lokale Zeilenprüfung offen (L8)**|8|**S1**|Symbole `discard_quarantine`, `scan_and_prune_quarantine`, `wal.quarantine` in `erasure/mod.rs` (Z. 1866–1883) belegt; Vollkörper nicht wörtlich im Auszug; Quelle: `fsync(2)`, ALICE.|`D-NEU-4` → `PATCH SPEC-04`, `NEU-S-01`|
|`F-02`|Quarantäne-Aufbewahrungsfrist nur im RAM und auf Wanduhr|**teilweise bestätigt / lokale Zeilenprüfung offen (L8)**|8|**S1**|Symbol `quarantine_first_seen` in `erasure/mod.rs` (Z. 1458, 1871, 1880) belegt; Vollkörper nicht wörtlich im Auszug; SPEC §4.2 `INV-DELETE-5`, `INV-ROB-5`.|`D-NEU-4` → `PATCH SPEC-04`, `NEU-S-01`|
|`F-03`|`write_atomic` meldet `Err` nach bereits wirksamem `rename`|**präzisiert / lokale Zeilenprüfung offen (L8)** _(in 9S präventiv auf_ _`StagedFile`__/__`unlink`_ _übertragen)_|beide|**S2**|`RealFs`/`StoreIo` und Temp-Schema im Test `io_seam_temp_names.rs` belegt; Vollkörper `io_seam/real_fs.rs` & vollständige Aufruferliste lokal zu prüfen (L8); Quelle: `fsync(2)`, ALICE.|`D-NEU-10` → `PATCH SPEC-04`, `PATCH 9S-05`, `NEU-S-02`|
|`F-04`|`PendingDelete`: Dauerfehler-Retry und fehlender Backoff|**präzisiert / Konsument lokal zu prüfen (L8)**|8|**S3**|`erasure/pending.rs`: `sync_dir`-Warn Z. 308–310 (`had_error = true`), `retries` Z. 327–330; `notify_one()` Z. 324–326 steht im `!had_error && had_lease_pending`-Zweig; Verhalten nach `retry_limit` und Konsumenten-Drosselung lokal prüfen (L8).|`PATCH SPEC-04`, `NEU-S-02`|
|`F-05`|Open-Inventur: fehlgeschlagenes `sync_dir` nach `remove_stale_wal_segments` nicht im `OpenReport`|**lokale Zeilenprüfung offen (L8) / in 9S präventiv gelöst**|beide|**S3**|Format-8-Körper von `remove_stale_wal_segments` nicht wörtlich im Auszug (L8); in 9S §6.12 `OpenReport` fehlte ein Zähler für `sync_dir`-Warnungen.|`D-NEU-11` → `PATCH 9S-10`, `PATCH SPEC-04`, `NEU-S-13`|
|`F-10`|`RT-02`-Annahme bricht seit `W-07` für Rumpfseiten ohne Record-Kopf|**bestätigt**|9S|**S1**|9S §6.5 (`CFR9` Zeile `K`, `W-07`), §6.6 („Eindeutige Log-Ende-Regel“, `RT-02`); SPEC §5.3, §5.5, §5.9 Nr. 4; Herleitung: 162-Zustands-Enumeration = 4 S1-False-Accepts; Quelle: RocksDB/Pebble `#453`, SQLite WAL.|`D-NEU-1` → `PATCH 9S-03/04/05/10`, `PATCH SPEC-03/05/07/09`, `NEU-S-04`|
|`F-11`|Torn Write des Segmentkopfs bei Aktivierung wird falsch-fatal als `LogCorruption` behandelt|**bestätigt**|9S|**S2**|9S §6.5 (`SegmentHeader`), §6.6 Regeln (2),(3); SPEC §5.5; Herleitung: 16-Zustands-Enumeration; Quelle: ALICE, Jeon et al. FAST '25, `ext4/atomic_writes.html`.|`D-NEU-2` → `PATCH 9S-03/05/10`, `PATCH SPEC-03/07`, `NEU-S-05`|
|`F-12`|Keine harte Obergrenze und Admission-Control für `PointerTable` und Gesamtschlüsselraum|**präzisiert** _(RAM-__`PointerTable`_ _hat Flush-Schwelle, aber keinen Hard-Cap bei Backpressure/Pinning und falsche 56-B-Rechnung; Gesamtschlüsselraum unbegrenzt)_|9S|**S2**|9S §5.2, §6.12 (`PointerTable::needs_flush`, `PointerEntry` 48 B), §11.3 Nr. 8; SPEC §2.5, §5.2 Nr. 2; Herleitung: real 64 B netto / 98–122 B/Key; Quelle: Bitcask, LMDB `MDB_MAP_FULL`.|`D-NEU-9` → `PATCH 9S-01/03/08/10/13`, `PATCH SPEC-02/03/06/12`, `NEU-S-07`|
|`F-13`|Idempotenzfenster zählt Einträge statt Zeit/Sequenz (läuft bei hoher Rate in Sekunden ab)|**bestätigt**|9S|**S2**|SPEC §5.4 („Ergebnis“), Anhang A; 9S §6.5 (`CFR9`, Checkpoint TLV 6), §6.6 (`RT-05`); Quelle: Kafka KIP-98, Stripe Idempotency.|`D-NEU-7` → `PATCH 9S-03/04/05/10`, `PATCH SPEC-02/03/06/12`, `NEU-S-08`|
|`F-14`|Kein Scrub-/Silent-Corruption-Konzept und keine Einzelkopie-Reaktion|**bestätigt**|beide|**S2**|9S §6.9/§6.10, SPEC §5.6/§5.7 (0 Treffer für „Scrub“); Quelle: Bairavasundaram FAST '08, OpenZFS `zpool-scrub(8)`, Btrfs Scrub.|`D-NEU-11` → `PATCH 9S-01/03/04/08/09/10/12`, `PATCH SPEC-02/03/08/11/12`, `NEU-S-10`|
|`F-15`|Keine crash-sichere Migrations-, Rückfall- und Downgrade-Spezifikation|**bestätigt**|beide|**S2**|SPEC §5.3 („Versionierung“), §5.8; 9S §7 (0 Treffer für „Downgrade“/„Rollback“); Quelle: PostgreSQL `pg_upgrade`, SQLite `user_version`, RocksDB.|`D-NEU-12` → `PATCH 9S-03/04/10/11`, `PATCH SPEC-03/05/11`, `NEU-S-11`|
|`F-16`|Kein externer Rollback-/Replay-Schutz gegen zurückgespielte Datenträgerstände|**bestätigt**|9S|**S3**|9S §6.6 (`RT-14`), §6.10; SPEC §9.2 (0 Treffer für RPMB/TPM-Counter); Quelle: TPM 2.0 NV Counter, AVB 2.0 / eMMC RPMB, Jetson fTPM.|`D-NEU-12` → `PATCH 9S-03/04/05/10`, `PATCH SPEC-03/10`, `NEU-S-12`|
|`F-17`|Fehlerklassen-Abbildung unvollständig (`EROFS`, `EDQUOT`, `EMFILE`/`ENFILE`, `EINTR`, `ENOMEM`, `ESTALE`, `EBUSY`)|**bestätigt**|beide|**S2**|9S §6.6, SPEC §5.6 (0 Treffer für diese Errnos); Test `proc_fd_exhaustion.rs` im Manifest belegt; Quelle: `fsync(2)`, `open(2)`, `ext4.html` (`errors=remount-ro`).|`D-NEU-10` → `PATCH 9S-05/10`, `PATCH SPEC-04/08`, `NEU-S-09`|
|`H-01`|`AppendFile::rollback_error` setzt nach Schreibfehler auf demselben FD fort (`fsyncgate`)|**mechanistisch bestätigt / Code-Prüfung offen (L8)**|8|**S1**|`append_file.rs` nicht wörtlich im Auszug (L8); Quelle: Rebello et al. ATC '20, `errseq_t`, `fsync(2)`. Bei `EIO` oder Berührung einer Seite `< committed_len` unterläuft Fortsetzung auf demselben FD `fsyncgate`.|`D-NEU-5` → `PATCH SPEC-04`, `NEU-S-03`|
|`H-02`|`O_DIRECT`-Rückfall unterläuft `reload_cold()` nach `fsync`-`EIO`|**bestätigt** _(hochgestuft auf S1)_|9S|**S1**|Widerspruch SPEC §5.7 Nr. 1 vs. 9S §6.6 (`reload_cold`); Quelle: Rebello ATC '20, Redis `#16564`, Btrfs 6.15, ZFS, ext4 `data=journal`, Linux Bug `#218049`.|`D-NEU-5` → `PATCH 9S-03/05/07/10`, `PATCH SPEC-03/07/08`, `NEU-S-06`|
|`H-03`|Datenreste hinter abgeschnittenem Log-Ende brechen `verify-erased` und `INV-DELETE-5`|**bestätigt**|9S|**S1**|9S §6.6 Regel (4), §6.10; SPEC §5.5, §9.2; Quelle: NIST SP 800-88 Rev. 2, EDPB CEF 2025.|`D-NEU-4` → `PATCH 9S-03/05/09/10`, `PATCH SPEC-03/07/10`, `NEU-S-05`|
|`H-04`|Fehlende Eltern- und Zwischenverzeichnis-`fsync`-Kette bei Erstanlage (`data_dir`, `keys/`)|**bestätigt**|beide|**S1**|9S §5.4, §6.6 (`Store::open`), §6.10; SPEC §5.5; Quelle: `fsync(2)`, ALICE, Ferrite.|`D-NEU-6` → `PATCH 9S-02/03/05`, `PATCH SPEC-03/04/07`, `NEU-S-06`|
|`H-05`|`store_id`-Duplizierung durch VM-Snapshot-Restore / Verzeichnis-Klon (`boot_id` unverändert)|**bestätigt**|9S|**S2**|9S §6.5 (`boot_epoch`, `last_boot_id`, `store_id`); Quelle: Firecracker `random-for-clones.md`, QEMU VMGenID, `random(4)`, `time_namespaces(7)`.|`D-NEU-12` → `PATCH 9S-03/04/05/10`, `PATCH SPEC-03/07`, `NEU-S-12`|
|`H-06`|Basis-/Delta-Lauf-Merge mit unbegrenzter WA und `MAX_FILE_BYTES`-Konflikt|**bestätigt** _(verschärft durch_ _`N-01`__)_|9S|**S2**|9S §5.2, §6.12 (`KeyRunSet`); SPEC §5.2 Nr. 2; Herleitung: bei 500k Keys Basis = 25,7 MiB > 16 MiB (`Edge`), +0,93× WA bei 200-B-Records.|`D-NEU-9` → `PATCH 9S-01/08/10`, `PATCH SPEC-05`, `NEU-S-07`|
|`H-07`|WiscKey-Fallstricke: Value-Range-Scan-Zufallslesen, Hot/Cold-GC-Churn, 4-KiB-Wertklippe|**bestätigt**|9S|**S2**|9S §6.8, §6.10, §10 (`M3`/`M5`/`EXP-3`); Quelle: WiscKey FAST '16, Pebble Value Separation.|`D-NEU-11` → `PATCH 9S-07/09/10/12`, `PATCH SPEC-08/11`, `NEU-S-13`|
|`H-08`|Punkt-in-Zeit-Konsistenz von `Snapshot`/`FileLease` nach 30-s-Ablauf während `cursor`/`Purged`|**bestätigt für 9S / Format 8 lokal prüfen (L8)**|beide|**S2**|9S §6.7, §6.10 Schritt 4, §6.12 (`FileLease`, `Snapshot`), `RT-13`; Quelle: Badger `#2286`, `unlink(2)`. Format-8-Dateien `lsm/pins.rs`, `txn/pins.rs` lokal prüfen (L8).|`D-NEU-10` → `PATCH 9S-03/05/06/09/10`, `PATCH SPEC-08/10`, `NEU-S-09`|
|**`N-01`**|**Einzel-Basis-****`KeyRun`** **sprengt** **`MAX_FILE_BYTES`** **(****`INV-ENOSPC-1`****-Bruch ab 77,6k/311,1k Keys)**|**neu**|9S|**S2**|9S §6.12 `KeyRunSet { base: Option<KeyRunHandle> }` vs. `INV-ENOSPC-1` (`MAX_FILE_BYTES = 4/16/64 MiB`); Herleitung: max. 77.596 / 311.068 / 1.244.956 Einträge.|`D-NEU-9` → `PATCH 9S-01/03/04/08/10`, `PATCH SPEC-02/05/12`, `NEU-S-07`|
|**`N-02`**|**Widerspruch** **`BLAKE3-128`****-Key-Hash vs. geordneter** **`ScanCursor`****,** **`seek`** **& Präfix-Kompression**|**neu**|9S|**S1**|SPEC §5.3 („Schlüssel im Index“) vs. 9S §6.1 (`KvCursor::advance`/`seek`), §6.5 (`KeyRun` Präfix-Kompression), §6.12 (`PointerTable` über `index_key_hash`).|`D-NEU-8` → `PATCH 9S-03/04/09/10`, `PATCH SPEC-03/05/12`, `NEU-S-04`|
|**`N-03`**|**`X`****-Seed** **`store_id ‖ segment_id`** **+** **`commit_seq`** **unter** **`X`** **bricht Vorberechnung und 100 % der FADE-Records**|**neu**|9S|**S1**|9S §6.5 (Record-Tabelle Offsets 8 & 80), §6.10 Schritt 3; SPEC §5.3, §5.6, §5.9 Nr. 4. Neue `segment_id` bei FADE invalidiert `X`.|`D-NEU-3` → `PATCH 9S-03/04/09`, `PATCH SPEC-05/08/09`, `NEU-S-04`|
|**`N-04`**|**Stiller Superblock-Fallback auf älteren Slot bei validem neuerem Slot + defektem Checkpoint rollt** **`erased_through`****/Commits zurück**|**neu**|9S|**S1**|9S §6.6 Lebenszyklustabelle (`Store::open`: „`ckpt` (Fallback anderer Slot)“); verletzt `INV-PUB-1`, `INV-DELETE-4`, `INV-RECOVER-1`; Quelle: TigerBeetle `superblock.zig`.|`D-NEU-6` → `PATCH 9S-03/05`, `PATCH SPEC-03/07`, `NEU-S-06`|
|**`N-05`**|**Fehlende** **`i_size`****/Metadaten-Barriere bei** **`O_DIRECT`****-Dateiverlängerung +** **`subjects.kdb`****-Altslot-Crash-Lücke**|**neu**|9S|**S1**|9S §6.8, §6.10 Schritt 2; SPEC §9.1; Quelle: `open(2)`, CrashMonkey ext4 direct-write `i_size=0`, MySQL 8.0.14.|`D-NEU-6` → `PATCH 9S-02/07/09`, `PATCH SPEC-07/10`, `NEU-S-06`|
|**`N-06`**|**Abgeschnittene Log-Enden (****`H-03`****) fehlen in** **`verify-erased`****, Toter-Byte-Buchführung und** **`INV-DELETE-5`**|**neu**|9S|**S1**|9S §6.6 Regel (4), §6.10; dokumentiert die Auswirkung unbereinigter Abriss-Reste auf Stufe-2-Canary-Scans.|`D-NEU-4` → `PATCH 9S-03/05/09`, `PATCH SPEC-07/10`, `NEU-S-05`|
|**`N-07`**|**Unbegrenztes Wachstum von 7 RAM-/Checkpoint-Strukturen (****`PinRegistry`****,** **`RetentionPins`****,** **`Registers`****,** **`BootClockMap`****,** **`ErasureGates`****,** **`ApplyQueue`****, gepinnte** **`PtNode`****s)**|**neu**|9S|**S2**|9S §6.5 (Checkpoint TLV 1..10), §6.12 (`StoreView`, `PointerTable::bytes_resident`); `ckpt` muss `≤ MAX_FILE_BYTES` bleiben (`INV-ENOSPC-1`).|`D-NEU-9` → `PATCH 9S-03/04/06/08/10`, `PATCH SPEC-02/03/12`, `NEU-S-07`|
|**`N-08`**|**Loom-/Shuttle-Modellgrenzen (kein Load-Buffering,** **`SeqCst == AcqRel`****,** **`loom#422`****, kein Syscall/Weak-Memory in Shuttle) unspezifiziert**|**neu**|beide|**S3**|9S §6.7, §9 Nr. 4; Quelle: `tokio-rs/loom` README & `#422`, `shuttle-schedulers`.|`D-NEU-10` → `PATCH 9S-06/12`, `PATCH SPEC-11`, `NEU-S-09`|
|**`N-09`**|**Linux Bug** **`#218049`** **(****`O_DIRECT\|O_CREAT`** **erzeugt Orphan-Datei trotz** **`EINVAL`****) & stilles Buffered-Fallback auf Btrfs/ZFS/****`data=journal`**|**neu**|9S|**S1**|9S §6.8, §6.12 (`open_direct_readwrite(..., create)`); Quelle: Kernel Bug `#218049`, Btrfs 6.15, ZFS, ext4 `data=journal`.|`D-NEU-5` → `PATCH 9S-07/10`, `PATCH SPEC-08`, `NEU-S-06`|
|**`N-10`**|**Fehlende Hot/Cold-Segmenttrennung, Value-Range-Scan-Prefetch und 4-KiB-Wertklippen-Messung (WiscKey)**|**neu**|9S|**S2**|9S §6.8, §6.10, §10 (`M3`, `EXP-1`, `EXP-3`); Quelle: WiscKey FAST '16, Pebble Value Separation.|`D-NEU-11` → `PATCH 9S-07/09/10/12`, `PATCH SPEC-08/11`, `NEU-S-13`|
|**`N-11`**|**Fehlende VMGenID-/Host-Fingerprint-Prüfung und** **`CLOCK_BOOTTIME`****-Rücksprung-Erkennung bei VM-Klonen/Containern**|**neu**|9S|**S2**|9S §6.5 (`boot_epoch`, `last_boot_id`); Quelle: Firecracker `random-for-clones.md`, QEMU VMGenID.|`D-NEU-12` → `PATCH 9S-03/04/05/10`, `PATCH SPEC-07`, `NEU-S-12`|
|**`N-12`**|**11 interne Dokument-/Signatur-/Konstanten-Widersprüche in 9S und SPEC** _(vollständige Liste in §2.2.1)_|**neu**|9S|**S4**|Belegt im Volltext von 9S und SPEC.|`PATCH 9S-02/03/04/10/13`, `PATCH SPEC-01/05/12`|
|**`N-13`**|**Unvollständige Postmortem-Observability & Plattencache-/Sektor-/Mount-Prüfung in** **`doctor`** **und** **`OpenReport`****/****`StoreStats`**|**neu**|beide|**S3**|SPEC §5.7 Nr. 6; 9S §6.12 (`OpenReport`, `StoreStats`); Quelle: `queue-sysfs.html` (`write_cache`, `hw_sector_size`, `logical_block_size`, `fua`), `ext4.html` (`errors=continue`, `data=journal`), `open(2)` (`STATX_DIOALIGN`).|`D-NEU-11` → `PATCH 9S-10`, `PATCH SPEC-08`, `NEU-S-13`|

#### 2.2.1 Aufschlüsselung der 11 internen Dokument- und Signaturwidersprüche (`N-12`)

1. SPEC Kopfzeile nennt „aktiv `D-180` bis `D-208`“, während SPEC §5.3/§5.4/§5.6/§5.9 bereits `D-209` normativ zitieren (`PATCH SPEC-01`).
    
2. Dateiname `LOCK` in SPEC §5.3 widerspricht `.dirlock` in 9S §5.4/§6.6 (`PATCH SPEC-05`, `PATCH 9S-02`).
    
3. `MAX_LOCKED_VAULT_BYTES` ist in SPEC Anhang A und 9S §6.12 in `contextra-sys` statt kanonisch in `contextra-types` (`R-14`) verortet (`PATCH 9S-03/10`, `PATCH SPEC-12`).
    
4. 9S §11.3 Nr. 8 beziffert `PointerEntry` (48 B) + Schlüssel auf „`~56 B` netto“ statt `64 B` (16-B-Hash) bzw. `80 B` (32-B-`SmallKey`), real `~98–122 B` im B-Baum (`PATCH 9S-13`).
    
5. `DynSnapshot::get_many_sorted` liefert in 9S §6.12 `StoreResult<Vec<Option<RecordRef>>>` statt der 0-Alloc-Signatur `&mut [Option<RecordRef>]` von `Snapshot::get_many_sorted` (`PATCH 9S-10`).
    
6. `AlignedBuffer` wird in 9S §6.12 sowohl aus `contextra_sys::direct_io` importiert als auch im Abschnitt `index.rs` als `pub struct AlignedBuffer` neu definiert — Namenskollision (`PATCH 9S-10`).
    
7. Im Signatur-Listing 9S §6.12 fehlen die Imports `core::time::Duration` (`contextra-ports`), `CommitHandle`, `VecDeque` und `DetMap` (`contextra-store`) (`PATCH 9S-10`).
    
8. In `CodecError` (9S §6.12) fehlen die im selben Listing verwendeten Varianten `UnsupportedProfile` (`ProfileId::try_from`) und `UnknownFlagBit` (`PointerFlags::from_bits_checked`) (`PATCH 9S-10`).
    
9. `PT_FANOUT` und `PT_ENTRY_BYTES` stehen in SPEC Anhang A und 9S §6.3, fehlen jedoch im `contextra-types`-Listing in 9S §6.12 (`PATCH 9S-10`).
    
10. 9S §1 nennt in der Kennzahlentabelle noch `483 pub fn`, obwohl §1 Fließtext und §2.3 bereits `494 pub fn` korrigiert haben (`L7`-Nachzug).
    
11. SPEC §5.7 Nr. 1 erlaubt bei fehlendem `O_DIRECT` einen gemeldeten Rückfall auf `pread`, während 9S §6.6 für `reload_cold()` striktes `O_DIRECT` vorschreibt (`H-02`, aufgelöst in `PATCH 9S-07` & `PATCH SPEC-08`).
    

### 2.3 Pflicht-Prüfraster (Abschnitt 6 — alle 12 Zeilen für Format 8 und Format 9S)

|**#**|**Prüffeld**|**Format 8 (Ist)**|**Format 9S (Soll)**|
|---|---|---|---|
|**1**|**Durability-Kette je Datei/Operation**|**Befunde** **`F-01`****,** **`F-03`****,** **`F-05`****,** **`H-04`****:** Quarantäne-Löschung ignoriert bzw. überspringt `sync_dir`; `write_atomic` gibt nach `rename` bei `sync_dir`-Fehler undifferenziertes `Err` zurück; Elternverzeichnis-`fsync` bei Erstanlage nicht normativ festgeschrieben. Siehe Tabelle 2.3.1.|**Befunde** **`H-04`****,** **`N-04`****,** **`N-05`****:** Eltern-/Zwischenverzeichnis-`fsync` bei Erstanlage, `O_DIRECT`-Metadaten-Barriere vor Verlängerung und `subjects.kdb`-Altslot-Crash-Fortsetzung fehlten. Vollständige Kette in Tabelle 2.3.1 festgelegt.|
|**2**|**Fehlersemantik (****`EIO`****,** **`ENOSPC`****,** **`EDQUOT`****,** **`EROFS`****,** **`EINTR`****,** **`EMFILE`****/****`ENFILE`****,** **`ENOMEM`****,** **`ESTALE`****,** **`EBUSY`****)**|**Befunde** **`F-17`****,** **`H-01`****,** **`F-03`****,** **`F-04`****:** Keine `EROFS`/`EDQUOT`-Behandlung; `AppendFile::rollback_error` setzt auf demselben FD fort (`fsyncgate`-Risiko bei `EIO`); `proc_fd_exhaustion.rs` existiert ohne Spec-Deckung.|**Befund** **`F-17`****:** Zustandsautomat kannte nur `ENOSPC` und `EIO`/Short-Write; 7 weitere Errno-Klassen fehlten vollständig → geschlossen durch Syscall × Errno-Matrix in `PATCH 9S-05`.|
|**3**|**Torn-/Misdirected-/Lost-Writes & Prüfsummenbindung**|**Geprüft — Teilbefund** **`H-01`****:** `MFW5`-WAL hat Byte-Offset-Vollmatrix-Tests (`P6`), aber `AppendFile` teilt 4-KiB-Seiten ohne 4-KiB-Gruppen-Padding (Folge-Append schreibt in bereits bestätigte Teilseite).|**Befunde** **`F-10`****,** **`F-11`****,** **`N-03`****,** **`N-04`****:** `W-07` ließ Rumpfseiten bei Recovery ungeprüft; `W-06` (`store_id ‖ segment_id`) brach FADE und Vorberechnung; `SegmentHeader` 512e-Torn-Write falsch-fatal; Art 2 ohne Verschlüsselung fehlte Adressbindung in `M_rec`. Geschlossen durch `D-NEU-1/2/3`.|
|**4**|**Log-Ende-Entscheidung**|**Befunde** **`F-01`****,** **`F-02`****:** `WalTailPolicy::Quarantine` verschiebt Abrisse in Quarantäne mit mangelhaftem `sync_dir` und flüchtiger Wanduhr-Frist.|**Befunde** **`F-10`****,** **`F-11`****,** **`H-03`****,** **`N-06`****:** Vollständige 162-Zustands-Frame-Enumeration und 16-Zustands-Segmentkopf-Enumeration zeigen 0 False-Accepts und 0 False-Fatals nach `D-NEU-1/2/4`.|
|**5**|**Publikationsprotokolle (jeder Syscall-Grenzpunkt)**|**Befunde** **`F-03`****,** **`B-511`****,** **`Orphan-SSTable`****:** `MANIFEST` + `write_atomic` kann bei `sync_dir`-Fehler mehrdeutig enden und auf fehlende SSTables zeigen.|**Befunde** **`N-04`****,** **`N-05`****:** Superblock-Fallback bei validem Slot + defektem Checkpoint war Datenverlust-/Resurrection-Lücke; `subjects.kdb`-Altslot-Crash-Fenster nach `EpochKeyAnchor`-Switch war ungesichert. Geschlossen in `D-NEU-6`.|
|**6**|**Löschen, Datenreste & Zeitquellen**|**Befunde** **`F-01`****,** **`F-02`****,** **`B-545`****:** Quarantäne-Reste überleben Stromausfall und verletzen `INV-DELETE-5` durch nicht-persistierte Wanduhr-Frist.|**Befunde** **`H-03`****,** **`N-06`****,** **`H-08`****:** Abgeschnittene unbestätigte Log-Enden hinter Offset `o` blieben aktiv liegen; offene Alt-FDs durch überzogene Snapshots verzögerten physische Freigabe; Zeitquelle `(boot_epoch, CLOCK_BOOTTIME)` war bei VM-Klonen (`H-05`) verwundbar. Geschlossen in `D-NEU-4/10/12`.|
|**7**|**Ressourcenbegrenzung & Admission-Control**|**Geprüft — bestehender Befund** **`B-752`****/****`B-350`****:** `FlatIndex`-Dual-RAM und fehlende Dateigrößen-Kappe bereits in SPEC §5.1 dokumentiert; `F-04` (`PendingDelete`-Retry-Backoff) ergänzt.|**Befunde** **`F-12`****,** **`N-01`****,** **`H-06`****,** **`N-07`****:** Einzel-Basis-`KeyRun` sprengte `MAX_FILE_BYTES`; `PointerTable` (inkl. gepinnter Pfadkopien) und 6 weitere RAM-/Checkpoint-Strukturen ohne harte Obergrenze/Admission. Geschlossen in `D-NEU-9`.|
|**8**|**Nebenläufigkeit, Lock-Ränge,** **`Drop`****, Loom/Shuttle**|**Befunde** **`H-08`****,** **`N-08`****, plus §4 (****`close()`** **nach Drop,** **`ViewSlot`****,** **`lock_order.rs`** **nur Debug):** `lock_order.rs` ist kein Compile-Time-Gate; Format-8-`lsm/pins.rs`/`txn/pins.rs` lokal auf Lease-Revocation gegenzuprüfen (L8).|**Befunde** **`H-08`****,** **`N-08`****:** `RankedMutex` und `ViewCell` sind stark; es fehlten `Snapshot`-Revocation-Prüfpunkte während `cursor`, `Purged`-Haltepflicht gegen Alt-FDs und explizite Loom-/Shuttle-Grenzdokumentation (`loom#422`, kein Load-Buffering). Geschlossen in `D-NEU-10`.|
|**9**|**Formatevolution, Migration, Downgrade, Fuzz**|**Befund** **`F-15`****:** Format 8 hat Golden-Fixtures (`golden/*`) und 12 Fuzz-Targets, aber kein crash-sicheres Export-/Migrationsprotokoll zu Format 9S.|**Befunde** **`F-15`****,** **`N-12`****:** Keine Side-by-Side-Migration, kein `min_reader_format`-Downgrade-Schutz; `incompat_flags` in `store.sb` erweitert um `WRITER_IDEM`, `ORDERED_KEYRUN`, `HW_ROLLBACK_ANCHOR`; 3 neue Fuzzer ergänzt (L6).|
|**10**|**Betrieb, FS-Klassen, Container/VM, Observability**|**Befunde** **`F-05`****,** **`F-17`****,** **`N-13`****:** `reject_cow_fs = false` als Default im Code; fehlende `doctor`-Prüfungen für `data=journal`, `errors=continue`, Sektorgröße und `write_cache`.|**Befunde** **`H-02`****,** **`N-09`****,** **`H-05`****,** **`N-11`****,** **`F-16`****,** **`N-13`****:** `O_DIRECT`-Fallback auf CoW/tmpfs/ZFS/`data=journal` eingegrenzt; VM-Klon-Erkennung über `last_host_fingerprint`; optionaler TPM2/RPMB-Rollback-Anker; vollständige Postmortem-Felder in `OpenReport`/`StoreStats`.|
|**11**|**LSM-/Log-Grundsätze (Tombstone, MVCC, WiscKey)**|**Geprüft — kein neuer Befund:** Format 8 ist klassischer LSM + `CSG2`, kein WiscKey; bestehende Schwächen (Doppelpersistenz, ~6,0× WA) sind in SPEC §5.1/P01–P02 dokumentiert.|**Befunde** **`N-01`****,** **`N-02`****,** **`H-06`****,** **`H-07`****,** **`N-10`****:** Gehashte Keys brachen Range-Scans; Einzel-Basis sprengte `MAX_FILE_BYTES`; fehlende Hot/Cold-Trennung und Value-Range-Scan-Prefetch; `Badger #2286`-Tombstone-Clamping bleibt Pflicht und wird auf `KeyRunShard`-Merge erweitert.|
|**12**|**Dokumentqualität & Nachrechnung aller Zahlen**|**Geprüft — Konsistenzbefund** **`N-12`****:** Format-8-Soll vs. Ist in SPEC §5.1 sauber getrennt; Härtungs-Backlog aus `F-01..F-05`/`H-01`/`F-17` in `PATCH SPEC-04` nachgezogen.|**Befund** **`N-12`****:** 11 interne Widersprüche gefunden und beseitigt (§2.2.1). Alle Budgets und Formeln rechnerisch bestätigt (`INV-ENOSPC-1`, `0,88 · max_ram_mb`, LoC-Summen).|

#### Tabelle 2.3.1 — Verbindliche Durability-Kette je Datei und Operation (Prüfraster Zeile 1)

|**Operation / Datei**|**Format 8 (Ist — mit Defekten)**|**Format 9S (Soll — revidiert durch `D-NEU-2/4/5/6/12`)**|
|---|---|---|
|**Erstanlage** **`data_dir`** **&** **`keys/`**|`create_dir_all` → `DirLock` → Dateien; Elternverzeichnis-`fsync` nicht durchgehend normiert (`H-04`).|Für jedes neu erzeugte Zwischenverzeichnis von oben nach unten `create_dir` → `sync_dir(parent)` → `create_dir(data_dir)` → `sync_dir(parent(data_dir))` → `create_dir(keys/)` → `sync_dir(data_dir)` → `.dirlock` (`flock`) + `sync_dir(data_dir)` → `keys.hdr`/`subjects.kdb` (`fsync` + `sync_dir(keys/)`) → initiales `ckpt` (`fsync` + `sync_dir`) → `store.sb` (8 KiB, Gen 0+1, `fsync` + `sync_dir`) → `RESERVE` (`fallocate(0)` + `fsync` + `sync_dir`) → erst dann `Ok(Store)`.|
|**Log-Segment anlegen & aktivieren**|Pre-Warming `WAL_ZERO_BUF_BYTES = 4 KiB` + `fsync` + `sync_dir`; Aktivierung zusammen mit erstem Frame.|**Prewarm (****`ctx-maint`****):** `open(create_new)` (ohne `O_DIRECT`) → `fallocate(WRITE_ZEROES)` oder 4-KiB-Prezero (`0..LOG_SEGMENT_BYTES`) → `fsync(file)` → `sync_dir(data_dir)`. **Aktivierung (****`ctx-commit`****):** `pwrite(SegmentHeader, 0..4096)` → **`fdatasync(file)`** → erst danach erste Commit-Gruppe ab Offset 4.096 (`D-NEU-2`).|
|**Log-Segment versiegeln**|Rotation bei Größenlimit; `fdatasync` der letzten Gruppe.|Letzte Commit-Gruppe `pwrite` + `fdatasync` → `SegmentHeader` Flag `SEALED` wird **nicht** in-place auf Art 1 überschrieben (wahrt `INV-LOG-1`), sondern über `prev_seg_chain` im Folge-Segment bzw. Checkpoint versiegelt → `fadvise(DONTNEED)` → Writer-FD schließen → erst danach `open_direct` im Lesepfad (`open(2)` kein Mischen).|
|**KeyRun / Reloc / IndexCache (****`StagedFile`****)**|SSTable / `CSG2` in `staging/` → `fsync` → `rename` → `sync_dir` → `MANIFEST` (`B-511`-Drift möglich).|Einmaliger Dateiname (`log-/idx-{seg_id:016x}.cseg`) → `pwrite` (4-KiB-Blöcke) → `fsync(file)` → `sync_dir(data_dir)` → erzeugt typgesichertes `DurableFileWitness` (`INV-PUB-1`). Ohne `rename`.|
|**Checkpoint (****`ckpt-{id}.cckp`****)**|Kein eigener Checkpoint-Container; `MANIFEST` (`CMAN`) mit `write_atomic` (`F-03`).|Einmaliger Name `ckpt-{id:016x}.cckp` → `pwrite` + BLAKE3-256 `D` → `fsync(file)` → `sync_dir(data_dir)` → `DurableFileWitness` → erst danach Superblock-Update.|
|**Superblock (****`store.sb`****)**|Entfällt (`MANIFEST` via `write_atomic`).|Nur inaktiven Slot (`(gen+1) & 1`) an Offset `0` oder `4096` per 4-KiB-`pwrite` (+ `RWF_ATOMIC` nur optional bei HW-AWUPF) → `fdatasync(store.sb)` → (bei HW-Rollback-Anker: `increment_counter` nach `erased_through`-Steigerung) → `ViewCell::store` → erst danach `PublishedCheckpoint::remove_obsolete()`.|
|**Schlüsseldatei (****`keys/subjects.kdb`****)**|`keys.hdr` via `write_atomic`; Subject-DEK-Widerruf in Format 8 noch Soll.|3-Phasen-Rotation (`D-NEU-6`): (1) inaktiven Slot unter `KEK_{e+1}` schreiben + `fsync(subjects.kdb)` (+ `sync_dir(keys/)` bei Erstanlage) → (2) `EpochKeyAnchor::commit_epoch(e+1)` → (3) alten Slot nullen/überschreiben + `fsync(subjects.kdb)` + RAM-Cache zeroizen. Bei Absturz zwischen (2) und (3) holt `open()` Schritt (3) zwingend nach.|
|**`RESERVE`** **anlegen / freigeben**|`fallocate(0)` + `fsync` (neu seit `427667c71`).|**Anlage:** `open(create)` → `fallocate(0, 0, reserve_bytes)` → `fsync(file)` → `sync_dir(data_dir)`. **Freigabe (****`ENOSPC`****/****`EDQUOT`****):** `unlink(RESERVE)` → `sync_dir(data_dir)` → `ReadOnlyDegraded`.|
|**Löschliste (****`pending_delete`****) / Obsolete Dateien**|`write_atomic` (`F-03`); `remove_file` + `sync_dir` (`F-04`).|Keine separate Löschliste nötig (Superblock-A/B + `Checkpoint` sind Wahrheit). `remove_obsolete()`: warten bis alle `FileLease`/`BackupLease` frei → `unlink(file)` → `sync_dir(data_dir)` (Fehler typisiert im `RemovalReport` & `OpenReport`).|
|**Quarantäne / Abgeschnittener Log-Tail**|`write_atomic` in `wal.quarantine/` (`F-03`); `discard_quarantine` warnt nur bei `sync_dir`-Fehler (`F-01`); `scan_and_prune` ohne `sync_dir` (`F-01`).|Keine Quarantäne-Dateien. Unbestätigter Log-Tail ab 4-KiB-Offset `o`: `ftruncate(o)` → `fsync(seg)` + Eintrag `earliest_purge_deadline` in `SegmentTable` (`D-NEU-4`).|
|**Temp-Dateien / Migration**|`.{ziel}.{pid}.{counter}.tmp` (`io_seam_temp_names.rs`), Waisen beim Open gelöscht.|Keine Temp-Dateien im regulären Betrieb (`INV-PUB-1`); bei Migration Side-by-Side-Zielverzeichnis mit finalem `MIGRATION_COMPLETE`-Marker (`fsync` + `sync_dir`) (`D-NEU-12`).|

---

## L3 — Lösungsdossiers für alle S1- und S2-Befunde

### Übersicht der neuen Architekturentscheidungen (`D-NEU-1` bis `D-NEU-12`)

|**ID**|**Entscheidung (Ein-Absatz-Begründung)**|
|---|---|
|**`D-NEU-1`**|**Recovery-****`X`****-Neuberechnung &** **`K`****-Bindung (****`F-10`****):** Die Log-Ende-Regel von Format 9S berechnet beim Öffnen für jeden Record die `XXH3-64`-Prüfsumme `X` über alle Rumpfbytes neu und bindet in `K` neben `X_i` auch `rec_commit_seq_i`, sodass umgeordnete oder abgeschnittene mittlere Rumpfseiten bei Multi-Sektor-Frames niemals unentdeckt bleiben und niemals falsch-fatal behandelt werden.|
|**`D-NEU-2`**|**Zweistufige Segmentaktivierung & Torn-Header-Beweis (****`F-11`****):** Ein neues Log-Segment wird vor der ersten Commit-Gruppe durch einen eigenen `fdatasync` seines 4-KiB-`SegmentHeader` aktiviert; ein non-zero-Kopf mit ungültigem `H` gilt genau dann als beweisbar unbestätigter Abriss (statt fatales `LogCorruption`), wenn es das höchste Segment ist, nicht im Checkpoint steht, `clean_state == 0` (oder `log_end_seg < seg_id`) gilt und ab Offset 4.096 kein gültiger Frame liegt.|
|**`D-NEU-3`**|**`store_id`****-only** **`X`****-Seed & adressgebundener** **`M_rec`** **in Art 2 (****`N-03`****):** Der `XXH3-64`-Seed von `X` hängt ausschließlich von `store_id` ab und nullt `commit_seq`, `X` und `M_rec` im Prüfsummen-Input (analog zur AEAD-AAD); dadurch gelingen Vorberechnung im Aufrufer-Thread und bitgleiche Übernahme bei FADE-Umlagerungen, während `K` (Art 1) und ein auch unverschlüsselt berechneter `M_rec` (Art 2) die Adressbindung sichern.|
|**`D-NEU-4`**|**Sofortige Tail-Kürzung in 9S & Quarantäne-Härtung in Format 8 (****`F-01`****,** **`F-02`****,** **`H-03`****,** **`N-06`****):** Beim Öffnen eines 9S-Stores werden unbestätigte Bytes hinter Offset `o` sofort via `ftruncate(o) + fsync` entfernt und das Segment unter `INV-DELETE-5` zur fristgerechten Umlagerung vorgemerkt; im Format-8-Härtungspfad werden `sync_dir`-Fehler beim Quarantäne-Abbau fail-closed propagiert und Aufbewahrungsfristen persistent auf Basis von BootClock statt flüchtiger Wanduhr geführt.|
|**`D-NEU-5`**|**Striktes** **`O_DIRECT`** **für** **`reload_cold()`** **&** **`fsyncgate`****-Härtung (****`H-01`****,** **`H-02`****,** **`N-09`****):** `reload_cold()` verweigert jeden gepufferten `pread`-Rückfall fail-closed (`ColdReloadRequiresDirectIo`), da Linux nach `fsync`-`EIO` betroffene Page-Cache-Seiten als clean markiert; `open_direct` wird nie mit `O_CREAT` kombiniert (vermeidet Linux Bug `#218049`), und Format 8 vergiftet `AppendFile` nach `EIO` sofort statt Rollback-Retry auf demselben FD.|
|**`D-NEU-6`**|**Superblock-Fallback-Verbot, Eltern-****`sync_dir`****-Kette &** **`subjects.kdb`****-Crash-Abschluss (****`H-04`****,** **`N-04`****,** **`N-05`****):** Bei gültigem neuerem Superblock-Slot (`H` und `M` intakt) und fehlendem/korruptem Checkpoint ist der stille Fallback auf den älteren Slot verboten (`MissingCheckpoint`/`CorruptSuperblock`); bei Erstanlage werden alle neuen Verzeichnisse inkl. Elternverzeichnis per `sync_dir` gesichert, und `open()` vollendet abgebrochene `subjects.kdb`-Altslot-Überschreibungen deterministisch.|
|**`D-NEU-7`**|**Writer-Wasserstand-Idempotenz nach KIP-98 + Stripe (****`F-13`****):** Die eintragzahl-basierte 65.536-Schlüssel-Tabelle wird durch einen raten- und zeitunabhängigen Wasserstand je registriertem Writer `(writer_id, writer_epoch, writer_seq)` plus `last_batch_hash` (16 B) ersetzt, der ohne Zusatzbytes im 64-B-`CFR9`-Header Platz findet und im Checkpoint nur 16–256 KiB benötigt.|
|**`D-NEU-8`**|**Kanonische PII-freie Struktur-Schlüssel unter** **`Store-DEK`****-AEAD (****`N-02`****):** `PointerTable` und `KeyRun` speichern PII-freie kanonische Struktur-Schlüssel (`≤ 128 B`) in echter lexikografischer Ordnung statt `BLAKE3-128`-Hashes; `KeyRun`-4-KiB-Blöcke sind unter `Store-DEK`-AEAD verschlüsselt, und verschlüsselte Records trennen `key_box` (`Store-DEK`) vom Wert-Chiffrat (`Subject-DEK`), sodass Range-Scans, Präfix-Kompression und schlüssellose FADE-Umlagerung zugleich funktionieren.|
|**`D-NEU-9`**|**Bereichs-partitionierte Basis-****`KeyRun`****-Shards & Admission-Control (****`F-12`****,** **`H-06`****,** **`N-01`****,** **`N-07`****):** Die Basis-Ebene der Schlüsselläufe wird in disjunkte, nach Schlüsselbereichen partitionierte Shards (`≤ MAX_FILE_BYTES`) zerlegt (`KEYRUN_MAX_BASE_SHARDS = 6/10/16`), die nur bei Überlappung gemergt werden; gleichzeitig erzwingen harte Profil-Kappen (`MAX_LIVE_KEYS`, `POINTER_TABLE_HARD_CAP` inkl. gepinnter Pfadkopien, TLV-Kappen) typisierte Ablehnung vor Disk-I/O.|
|**`D-NEU-10`**|**Vollständige Syscall × Errno-Matrix,** **`AtomicWriteOutcome`** **&** **`Snapshot`****-Revocation (****`F-03`****,** **`F-17`****,** **`H-08`****,** **`N-08`****):** Alle POSIX-Fehlerklassen (`EROFS`, `EDQUOT`, `EMFILE`/`ENFILE`, `EINTR`, `ENOMEM`, `ESTALE`, `EBUSY`) werden deterministisch auf Zustandsübergänge und `DegradedCause` abgebildet; abgelaufene Snapshots werden im `cursor` widerrufen (`SnapshotExpired`), während DSGVO-`Purged` auf vollständige FD-Freigabe wartet; Loom-/Shuttle-Modellgrenzen werden offengelegt.|
|**`D-NEU-11`**|**Hintergrund-Scrubbing, WiscKey-Optimierung & Postmortem-Observability (****`F-14`****,** **`H-07`****,** **`N-10`****,** **`N-13`****):** Ein gedrosselter 0-Write-Wear-Scrubber (`O_DIRECT` + `RWF_DONTCACHE`) prüft alle versiegelten Segmente zyklisch und meldet Einzelkopie-Bitrot fail-closed; Art-2-Relocation trennt kalte von heißen Daten, `ScanCursor` erhält sortiertes Batch-Prefetch, und `doctor`/`OpenReport` erfassen Block-Layer-, Mount- und Fehlertelemetrie vollständig.|
|**`D-NEU-12`**|**Side-by-Side-Migration, Downgrade-Sperre, Klon-Schutz & HW-Rollback-Anker (****`F-15`****,** **`F-16`****,** **`H-05`****,** **`N-11`****):** Format-8→9S-Migration erfolgt ausschließlich nicht-destruktiv in ein neues Zielverzeichnis mit `min_reader_format`-Downgrade-Schutz; `last_host_fingerprint` (inkl. VMGenID/FS-UUID) erzwingt `boot_epoch`-Erhöhung bei VM-Klonen; ein optionaler `MonotonicRollbackAnchor` (TPM2-NV / eMMC-RPMB) schützt `Regulated`-Stores vor Datenträger-Zurückspielen.|

---

### Dossier 1 — Log-Ende-Integrität bei `W-06`/`W-07`: Recovery-`X`-Pflicht und segmentunabhängiger `X`-Seed (`F-10`, `N-03`)

**Problem & Ursache (Beweis).** Seit `D-209`/`W-07` bindet die Frame-Kette `K` in 9S §6.5 nur `frame[0..64] ‖ X₁…Xᵣ`, ausdrücklich nicht die Rumpfbytes. Persistiert bei einem Mehr-Seiten-Frame (> 4 KiB) unter Block-Layer-Reordering die erste Seite (mit `C` und `X₁`) sowie die letzte Seite (mit `K`), während eine mittlere Rumpfseite auf `0x00` bleibt, bestehen `C` und `K` die Prüfung, weil `X₁` unverifiziert aus dem Kopf übernommen wird. Die erschöpfende Byte-Zustands-Enumeration über alle `3⁴ × 2 = 162` Kombinationen von `(H_fr, R_hdr, R_body, K_tr, confirmed)` weist exakt **4 S1-False-Accept-Zustände** nach. Zugleich widerspricht 9S §6.5 (Record-Tabelle Offsets 8 & 80) seinem eigenen Ziel (`N-03`): Der Seed von `X` nutzt `store_id ‖ segment_id` und schützt `commit_seq`. Da der Aufrufer-Thread beim Kodieren weder `commit_seq` noch `segment_id` kennt und eine FADE-Umlagerung jedes Record in ein neues Art-2-Segment mit neuer `segment_id` verschiebt, bricht `X` sowohl die Aufrufer-Vorberechnung als auch 100 % aller umgelagerten Records.

  

**Alternativen & Kosten.** Alternative A (Rückkehr zu `D-207`: BLAKE3-Vollscan in `K` auf `ctx-commit` + `X` mit `seg_id ‖ off`) löst `F-10` (−40 LoC, 0 WA, 0 RAM), bremst aber den Ein-Schreiber-Commit-Thread (+40–120 µs bei großen Frames durch ~1 GB/s Single-Core-BLAKE3) und erzwingt eine vollständige `X`-Neuberechnung bei jeder FADE-Umlagerung (+15–25 % Wartungs-CPU). **Alternative B (Gewählt —** **`D-NEU-1`** **+** **`D-NEU-3`****)** berechnet `X` mit rein `store_id`-abhängigem Seed `u64::from_le_bytes(BLAKE3("CTX-X-SEED-V9" ‖ store_id)[0..8])` über den Record mit genulltem `commit_seq = 0`, `X = 0`, `M_rec = 0`, bindet in `K` neben `frame[0..64]` die Paare `(rec_seq_i ‖ X_i)`, sichert Art-2-Segmente immer durch ein adressgebundenes `M_rec` (keyed bei Verschlüsselung, unkeyed `CTX-MREC-PLAIN-V9` ohne Verschlüsselung) und verpflichtet Recovery beim Öffnen zur **Neuberechnung von** **`X`** **über alle Rumpfbytes jedes Records** (parallelisierbar im `ComputePool`), wobei ein `X`-Fehler in der Log-Ende-Regel identisch zu `C`/`K` klassifiziert wird (+90 LoC, 0 WA, 0 RAM, **0 µs Commit-Aufschlag**, +2–3 ms bei 10k-Frames-Recovery durch 8–15 GB/s `XXH3-64`). Alternative C (BLAKE3-64 im Aufrufer) verletzt die Festlegung aus Abschnitt 3 (`XXH3-64`) bei ~4,5× höheren CPU-Kosten ohne Sicherheitsgewinn in verschlüsselten Stores.

  

**Entscheidung, Regel & Kippbedingung.** Alternative B wahrt den durchsatzstarken Commit-Thread, garantiert 0 False-Accepts und 0 False-Fatals über alle 162 Frame-Zustände und macht `X` erstmals echt vorberechenbar und FADE-invariant. **Kippbedingung:** Zeigt `EXP-2`, dass ein BLAKE3-Vollscan in `K` < 2 % der Commit-Latenz kostet **und** fordern unverschlüsselte Einsätze kryptografische Rumpf-Integrität gegen gezielte Manipulation, kippt `K` zurück auf Alternative A.

  

**Neue Invariante (****`INV-LOG-4`****).** `XXH3-64` (`X`) nutzt den rein `store_id`-abhängigen Seed mit `commit_seq = 0`; `K` bindet `(rec_seq_i ‖ X_i)`; Recovery berechnet `X` über alle Rumpfbytes jedes Records neu, bevor ein Frame als gültig akzeptiert wird.

  

**Adversarielle Gegenprüfung.**

  

1. _Multi-Sektor-Reordering am Log-Ende (Seite 0 mit_ _`C`__+__`X`_ _und Endseite mit_ _`K`_ _persistiert, mittlere Rumpfseite_ _`0x00`__, kein späterer bestätigter Frame):_ Recovery berechnet `X` neu → `X_calc != X_stored` → kein späterer Frame mit `durable_seq >= s` → sauber als unbestätigter Abriss klassifiziert (kein S1-Accept, kein S2-Fatal). Bestanden.
    
2. _Stiller Bitrot in einer mittleren Rumpfseite eines bestätigten 16-KiB-Records (__`s <= durable_seq`_ _eines Folgeframes):_ Recovery berechnet `X` neu → `X_calc != X_stored` → späterer Frame trägt `durable_seq >= s` → fail-closed `Err(LogCorruption)`. Bestanden.
    
3. _FADE-Umlagerung eines verschlüsselten Records von_ _`log-0001.cseg`_ _nach_ _`log-0009.cseg`_ _ohne_ _`Subject-DEK`__:_ `X` bleibt bitgleich gültig (Seed nur `store_id`), `M_rec` wird mit `Store-DEK` auf `(seg_id=9, new_off)` neu gerechnet; Lesen und Scrub verifizieren `X` und `M_rec`. Bestanden.
    
4. _Manipulierter_ _`commit_seq`__-Wert im Record-Header eines Art-1-Frames:_ `K` bindet `rec_seq_i` direkt (und in Art 2 bindet `M_rec` `rec[0..88]` inkl. `commit_seq`) → Manipulation sofort erkannt. Bestanden.
    

**Verifikation & Gate.** Tests `rt02_torn_multi_sector_enumeration` (alle Sektor-Teilmengen aus `{H_fr, R_hdr, R_body_mid, K_tr}`) und `rt15_fade_reloc_x_seed_invariance`; Orakel: `AckLog::check_recovered` (0 halbe Commits, 0 verlorene ACKs, 100 % Lesbarkeit nach FADE). Experimente `EXP-2` und `M2` (`dm-log-writes` + `CrashVfs::TornMultiSector`), Welle-0-Golden-Fixtures; **Gate A-1 / A-4 / G2**.

  

---

### Dossier 2 — Segmentkopf-Aktivierung und beweisbar unbestätigte Torn-Activation-Header (`F-11`)

**Problem & Ursache (Beweis).** 9S §6.6 Regel (2) behandelt jedes Segment mit non-zero-Kopf und ungültigem `H` fatal als `LogCorruption`. Auf 512e-Medien ohne garantierte 4-KiB-Schreibatomarität (`AWUPF` variiert stark je Gerät, `ext4` unterstützt `RWF_ATOMIC` nur bei entsprechender Hardware) hinterlässt ein Stromausfall mitten im erstmaligen Schreiben von Seite 0 (`SegmentHeader`) genau diesen Zustand, obwohl noch kein einziger Commit in dieses Segment geschrieben oder bestätigt wurde — falsch-fatale Nichtverfügbarkeit (S2).

  

**Alternativen & Kosten.** **Alternative A (Gewählt —** **`D-NEU-2`****)** trennt Aktivierung und ersten Commit hart: `ctx-commit` schreibt zuerst `SegmentHeader` (4 KiB, Seite 0) und sichert ihn per **`fdatasync`**, bevor die erste Commit-Gruppe ab Offset 4.096 geschrieben wird. Beim Öffnen gilt ein Segment `seg_id` mit non-zero `0..4096` und ungültigem `H` genau dann als beweisbar unbestätigter Torn-Activation-Header, wenn **alle vier Bedingungen** gelten: (a) `seg_id` ist die höchste existierende `log-*.cseg`-Datei im Verzeichnis, (b) `seg_id` steht nicht in `ckpt.segment_table`, (c) `superblock.clean_state == 0` oder `superblock.log_end_seg < seg_id`, und (d) ab Offset `4096..len` existiert kein einziger gültiger `CFR9`-Frame (`magic == b"CFR9"` && gültiges `C` && `durable_seq >= expected_first_seq`). Aktion: `unlink(log-{seg_id}.cseg)` + `sync_dir(data_dir)` (0 Nutzbytes vorhanden), `OpenReport.torn_activation_headers_discarded += 1`, neues Segment erhält **`seg_id + 1`** (`INV-LOG-1`). Fehlt auch nur eine Bedingung, bricht `open()` fail-closed mit `Err(LogCorruption)` ab. Kosten: +75 LoC, WA `+4 KiB / 8 MiB = +0,05 %`, Latenz +1 `fdatasync` alle ~4.000 Commits (`< 0,03 %` amortisiert). Alternative B (2 × 4-KiB-Ping-Pong-Segmentkopf je Datei) verdoppelt den Datei-Header auf 8 KiB (+180 LoC) und löst ohne separate Barriere nicht das Reordering zwischen Kopf und erster Gruppe.

  

**Entscheidung, Regel & Kippbedingung.** Alternative A erzwingt bei vernachlässigbarem Aufwand den scharfen Nachweis, dass vor abgeschlossener Kopf-Persistenz niemals Nutzbytes ab Offset 4.096 geschrieben wurden. **Kippbedingung:** Auch auf Hardware mit `RWF_ATOMIC`-4-KiB-Unterstützung bleibt der 4-Bedingungen-Code als Software-Fallback für Consumer-eMMC/NVMe unverzichtbar.

  

**Neue Invariante (****`INV-LOG-5`****).** Kein Commit-Frame wird in ein Log-Segment geschrieben, bevor dessen 4-KiB-`SegmentHeader` per `fdatasync` persistiert ist; ein beweisbar unbestätigter Torn-Activation-Header wird ohne Wiederverwendung seiner `SegmentId` bereinigt, jede andere Kopfbeschädigung scheitert fail-closed.

  

**Adversarielle Gegenprüfung.**

  

1. _Stromausfall nach 2 von 8 512-B-Sektoren des neuen_ _`SegmentHeader`_ _auf 512e-Platte:_ Höchstes Segment, nicht im Checkpoint, Bytes `4096..end == 0x00` → alle 4 Bedingungen wahr → `unlink` + `sync_dir` + neue `seg_id + 1`. Bestanden.
    
2. _Bitrot im_ _`SegmentHeader`_ _des zweitletzten (bestätigten) Segments:_ Bedingung (a) verletzt → sofort `Err(LogCorruption)`. Bestanden.
    
3. _Bitrot im_ _`SegmentHeader`_ _des höchsten Segments mit bereits bestätigten Commits:_ Bedingung (d) verletzt (gültiger Frame mit `C` ab Offset 4.096 vorhanden) → sofort `Err(LogCorruption)`. Bestanden.
    

**Verifikation & Gate.** Test `rt16_torn_segment_header_activation` über alle 16 Kombinationen von `{highest, in_ckpt, frame>=4k} × {ALL_ZERO, TORN_NONZERO}`; Orakel: 1 Fall (`ALL_ZERO` + höchste unreferenzierte Datei ohne Frames) ist reguläres Prewarm-Segment, genau 1 Fall (`TORN_NONZERO` unter allen 4 Bedingungen) heilt sauber (`torn_activation_headers_discarded == 1`), und alle übrigen 14 Defektfälle (7× `ALL_ZERO` + 7× `TORN_NONZERO`) liefern zwingend `Err(LogCorruption)`. Messung `M2` (`CrashVfs::TornHeaderPage`, `dm-log-writes`); **Gate A-1 / A-4 / G2**.

  

---

### Dossier 3 — Superblock-Fallback-Verbot, vollständige Erstanlage-`sync_dir`-Kette und `subjects.kdb`-Crash-Abschluss (`N-04`, `H-04`, `N-05`)

**Problem & Ursache (Beweis).** Drei stille S1-Durability-Lücken bedrohen Publikation und Initialisierung: Erstens erlaubt 9S §6.6 (`Store::open`: _„__`ckpt`_ _(Fallback anderer Slot)“_) einen stillen Rückfall auf den älteren Superblock-Slot, selbst wenn der neuere Slot kryptografisch valide (`H` und `M` intakt) ist und nur dessen Checkpoint fehlt oder beschädigt wurde (`N-04`). Da `INV-PUB-1` (`DurableFileWitness`) garantiert, dass `ckpt-{id}` samt `sync_dir` vor dem Schreiben von `store.sb` dauerhaft war, beweist ein gültiger neuerer Slot, dass dieser Stand bereits wirksam war; ein Fallback rollt bestätigte Commits und DSGVO-`erased_through`-Wasserstände zurück. Zweitens sichert weder 9S noch SPEC bei Erstanlage das Elternverzeichnis von `data_dir` und alle neu erzeugten Zwischenverzeichnisse per `sync_dir` (`H-04`), obwohl `fsync(2)`, ALICE und Ferrite zeigen, dass ohne `sync_dir(parent)` neu angelegte Verzeichnisse nach Stromausfall verschwinden können. Drittens garantiert `O_DIRECT` allein keinen Metadaten-Flush bei Dateiverlängerung (CrashMonkey Bug `#5` auf `ext4`: `i_size = 0` nach Direct-Write-Crash), und 9S §6.10 Schritt 2 spezifiziert keinen Open-Nachlauf, falls ein Absturz in `keys/subjects.kdb` zwischen Epochen-Switch und Altslot-Überschreiben auftritt (`N-05`).

  

**Alternativen & Kosten.** **Alternative A (Gewählt —** **`D-NEU-6`****)** schließt alle drei Lücken innerhalb des 2×4-KiB-Superblocks: (1) Ein Rückfall auf den älteren Superblock-Slot ist **ausschließlich** zulässig, wenn der neuere Slot selbst ungültiges `H` oder `M` trägt (Torn Write während `store.sb`-Switch); bei validem neuerem Slot und fehlendem/defektem Checkpoint bricht `open()` zwingend fail-closed mit `Err(MissingCheckpoint / CorruptSuperblock)` ab. (2) `create_dir_durable` legt jedes fehlende Verzeichnis von oben nach unten an und ruft nach jedem `mkdir` zwingend `sync_dir(parent)` auf (inkl. Elternverzeichnis von `data_dir`, mit explizit im `OpenReport.parent_dir_synced = false` dokumentierter Ausnahme nur bei `EACCES`/`EROFS` auf schreibgeschütztem Root-Mount). (3) Jede neue Datei entsteht gepuffert mit Vorab-Allokation + `fsync(file)` + `sync_dir(dir)` vor jeder `O_DIRECT`-Nutzung, und `Store::open()` prüft beide Slots von `keys/subjects.kdb` und überschreibt einen inaktiven Slot mit `epoch < current_epoch` samt `fsync`, bevor das Handle freigegeben wird. Kosten: +110 LoC, 0 WA im Laufbetrieb, < 1 ms Open-Aufwand nur bei Crash/Erstanlage. Alternative B (3- oder 4-Slot-Superblock nach TigerBeetle) schützt zusätzlich gegen simultanen Verlust beider Slots, verdoppelt aber `store.sb` auf 16 KiB und ersetzt das Fallback-Verbot bei defektem `ckpt` nicht.

  

**Entscheidung, Regel & Kippbedingung.** Alternative A behebt alle drei S1-Defekte ohne Format-Aufblähung. **Kippbedingung:** Weist `M2` (`dm-log-writes`) oder der 1.000-Stromtrennungs-Test auf R0/R2 einen gleichzeitigen Verlust beider Superblock-Slots durch Firmware-Reordering nach, greift `D-207` E4 (Erweiterung auf 3 Slots = 12 KiB).

  

**Neue Invariante (****`INV-PUB-3`****).** Jedes neu angelegte Verzeichnis bis einschließlich des Elternverzeichnisses von `data_dir` wird vor erster Bestätigung per `sync_dir` gesichert; ein kryptografisch valider neuerer Superblock-Slot fällt bei defektem oder fehlendem Checkpoint niemals auf den älteren Slot zurück.

  

**Adversarielle Gegenprüfung.**

  

1. _Crash mitten im Schreiben von_ _`store.sb`_ _Slot 1 (__`gen=11`_ _torn,_ _`H`_ _ungültig):_ Slot 0 (`gen=10`, `H`+`M` gültig) wird sauber gewählt; alle unveröffentlichten Dateien von `gen=11` werden als Waisen gelöscht. Bestanden.
    
2. _`store.sb`_ _Slot 1 (__`gen=11`__, nach_ _`erase`__) ist gültig,_ _`ckpt-11`_ _wurde durch Bitrot beschädigt:_ `open()` lehnt fail-closed mit `Err(MissingCheckpoint / CorruptSuperblock)` ab statt auf `gen=10` (pre-erase) zurückzufallen. Bestanden.
    
3. _Stromausfall 1 ms nach Erstanlage von_ _`data_dir/keys/`_ _und erster Commit-Bestätigung:_ `parent(data_dir)` und `data_dir` wurden vor dem ersten Commit gesynct → Verzeichnisbaum überlebt. Bestanden.
    
4. _Stromausfall nach_ _`EpochKeyAnchor::commit_epoch(e+1)`_ _und vor Überschreiben des alten_ _`subjects.kdb`__-Slots:_ Beim nächsten `open()` erkennt `SubjectKeyStore` `inactive_slot.epoch < e+1`, überschreibt ihn + `fsync` vor der ersten Antwort. Bestanden.
    

**Verifikation & Gate.** Erweitertes `rt09_publish_every_syscall_crash` (inkl. `UnlinkedParentDir` und valid-SB + corrupt-ckpt) sowie `rt17_subjects_kdb_crash_old_slot_wipe`; Orakel: Valid-SB + corrupt-ckpt muss zwingend `Err` liefern; nach Crash in `subjects.kdb` Schritt 2b enthält der inaktive Slot nach Reopen 0 Bytes der alten Epoche. `M2` (LazyFS + `dm-log-writes`), 1.000 Stromtrennungen auf R0/R2; **Gate A-1 / A-7 / G2**.

  

---

### Dossier 4 — `fsyncgate`-Sicherheit: Striktes `O_DIRECT` für `reload_cold()` und Format-8-`AppendFile`-Härtung (`H-02`, `N-09`, `H-01`)

**Problem & Ursache (Beweis).** Nach einem Linux-Writeback-/Sync-Fehler (`EIO`) markiert der Kernel betroffene Page-Cache-Seiten als **clean**, liefert den Fehler über `errseq_t` je FD nur einmal aus und lässt die nie auf Platte geschriebenen Bytes im Page Cache stehen. Wie Rebello et al. (USENIX ATC '20) und Redis `#16564` belegen, liest selbst ein neu geöffneter Prozess über gepuffertes `pread` diese clean-markierten Seiten als scheinbar dauerhaft, hängt neue Commits dahinter und verliert sie irreparabel beim nächsten Reboot. Genau dieser Defekt entsteht durch drei Lücken: (1) SPEC §5.7 Nr. 1 erlaubt bei fehlendem `O_DIRECT` einen Rückfall auf `pread`, während 9S §6.6 für `reload_cold()` striktes `O_DIRECT` fordert (`H-02`); (2) mehrere Linux-Dateisysteme fallen still auf Buffered I/O zurück (Btrfs ab Linux 6.15 bei Checksums, OpenZFS bei `direct=disabled`, `ext4 data=journal`, `tmpfs`), und `open(O_DIRECT | O_CREAT)` legt auf `tmpfs` trotz `EINVAL` eine Waisendatei an (Linux Bug `#218049`, `N-09`); (3) Format-8-`AppendFile::rollback_error` (`H-01`) versucht nach `write_at`-Fehler ein `set_len + sync_data` auf demselben FD — bei `EIO` oder Berührung einer Seite `< committed_len` verletzt dies `fsyncgate`.

  

**Alternativen & Kosten.** **Alternative A (Gewählt —** **`D-NEU-5`****)** verankert vier Regeln: (1) `reload_cold(&mut self)` erfordert zwingend `direct_io_verified == true` (geprüft über `fs_class`, `/proc/mounts` und `statx(STATX_DIOALIGN)` samt realem 4-KiB-Probe-Read; ausgeschlossen sind `Tmpfs`, `Overlayfs`, `Fuse`, `Nfs`, `Zfs`, `Btrfs` und `ext4 data=journal`). Ohne verifiziertes `O_DIRECT` scheitert `reload_cold()` fail-closed mit `StoreError::ColdReloadRequiresDirectIo`, und der Store bleibt `Poisoned`. (2) Der gemeldete `pread`-Rückfall aus SPEC §5.7 Nr. 1 gilt ausschließlich für den regulären Leseweg in Testumgebungen bei explizitem Opt-in `allow_buffered_fallback_for_tests`, ist in `Regulated` verboten und setzt `OpenReport.cold_reload_supported = false`. (3) `open_direct` darf niemals `O_CREAT` setzen (`open_direct_readwrite_existing`), sodass Bug `#218049` ausgeschlossen ist. (4) In Format 8 vergiftet `AppendFile` das Handle bei jedem `EIO` (aus `write_at`, `set_len` oder `sync_data`) sofort ohne Weiterbetrieb auf demselben FD. Kosten: +85 LoC, 0 WA, 0 RAM, 0 Latenz. Alternative B (sofortiges `PANIC` / Prozess-Abbruch wie PostgreSQL Commit `9ccdd7f6`) verletzt `R-1` (Zero-Panic) und die Einbettungsanforderung für Robotik-/B2B-Host-Prozesse.

  

**Entscheidung, Regel & Kippbedingung.** Alternative A sichert die Einbettungsfähigkeit (Weiterlesen bis `confirmed_seq`, geordneter Shutdown) bei voller `fsyncgate`-Korrektheit auf `ext4 (data=ordered)`/`XFS` und sperrt auf allen ungeeigneten Dateisystemen fail-closed. **Kippbedingung:** Zeigt `rt01` unter echtem `dm-flakey` (`error_writes`) auf einem Zielkernel (R0/R2), dass `O_DIRECT`-`pread` nach `fdatasync`-`EIO` dennoch clean-markierte Page-Cache-Daten statt Plattenblöcke liefert, wird `reload_cold()` für diesen Kernel deaktiviert und Prozess-Neustart + `drop_caches`/Reboot verpflichtend.

  

**Neue Invariante (****`INV-RECOVER-3`****).** `reload_cold()` nach einem Sync-Fehler liest das Log-Ende ausschließlich über verifiziertes, dateisystemseitig nicht auf gepuffertes I/O zurückfallendes `O_DIRECT`; fehlt diese Garantie, bleibt der Store fail-closed im Zustand `Poisoned`.

  

**Adversarielle Gegenprüfung.**

  

1. _`dm-flakey`_ _injiziert_ _`EIO`_ _bei_ _`fdatasync`_ _auf_ _`ext4 (data=ordered)`__, danach_ _`reload_cold()`_ _+ neue Commits + Cache-Drop/Remount:_ `O_DIRECT` umgeht die clean-markierte Page-Cache-Seite, liest den Plattenstand, schließt bei `o` und startet `seg_id + 1`; nach Remount 0 verlorene Post-Reload-Commits. Bestanden.
    
2. _`fdatasync`__-__`EIO`_ _auf_ _`tmpfs`__,_ _`btrfs`_ _(__`allow_cow_fs`__) oder_ _`ext4 (data=journal)`__, danach_ _`reload_cold()`__:_ `direct_io_verified == false` → sofort `Err(ColdReloadRequiresDirectIo)`. Bestanden.
    
3. _Öffnen auf_ _`tmpfs`_ _ohne_ _`O_DIRECT`__-Unterstützung:_ Trennung von Anlage und `open_direct_readwrite_existing` verhindert Orphan-Dateien durch Linux Bug `#218049`. Bestanden.
    

**Verifikation & Gate.** `rt01_fsync_eio_poison_reload` (auf `CrashVfs::FsyncEioCleanCache` und Linux `dm-flakey` `error_writes`) sowie `rt18_cold_reload_rejects_buffered_fallback`; Orakel: Redis-`#16564`-Orakel (0 Löcher und 0 verlorene Post-Reload-Commits nach echtem Remount). `M2` (`dm-flakey` auf R1/R2); **Gate A-1 / A-4 / G2**.

  

---

### Dossier 5 — Datenreste in Quarantäne (Format 8) und abgeschnittenem Log-Ende (Format 9S) (`F-01`, `F-02`, `H-03`, `N-06`)

**Problem & Ursache (Beweis).** Abgeschnittene, nie bestätigte Log-Frames können personenbezogene Nutzdaten im Roh- oder Chiffratformat enthalten. In Format 8 landen sie in `quarantine/` und `wal.quarantine/`; laut Vorab-Audit protokolliert `discard_quarantine` einen `sync_dir`-Fehler nur als Warnung, `scan_and_prune_quarantine` ruft gar kein `sync_dir` auf (`F-01`, sodass gelöschte Quarantäne-Dateien nach Stromausfall wieder auftauchen können), und `quarantine_first_seen` liegt nur flüchtig im RAM gegen die Wanduhr (`F-02`, sodass Neustarts die Frist unbegrenzt zurücksetzen). In Format 9S schließt 9S §6.6 Regel (4) ein abgerissenes Segment an Offset `o` und öffnet ein neues, lässt aber die unbestätigten Bytes **hinter** **`o`** physisch in der Datei stehen (`H-03`, `N-06`) — damit schlägt `verify-erased` Stufe 2 fehl und `INV-DELETE-5` (24 h / 7 d) wird unterlaufen.

  

**Alternativen & Kosten.** **Alternative A (Gewählt —** **`D-NEU-4`****)** beseitigt beide Reste-Pfade an der Wurzel: In **Format 9S** führt `Store::open()` bei einem unbestätigten Abriss an der 4-KiB-Grenze `o` noch vor Freigabe des Handles sofort `ftruncate(o)` + `fsync(seg)` aus (sicher, da `o % 4096 == 0` und alle bestätigten Seiten `< o` unverändert bleiben, wahrt `INV-LOG-1`) und trägt das Segment mit `truncated_tail_bytes > 0` und `earliest_purge_deadline = now_boottime + purge_deadline` in `SegmentTable` ein, sodass FADE den Segment-Rest spätestens zur Profilfrist (`INV-DELETE-5`) umschreibt und `unlink + sync_dir` ausführt. In **Format 8** propagieren `discard_quarantine` und `scan_and_prune_quarantine` jeden `sync_dir`-Fehler fail-closed als `ErasureError::Io { stage: ErasureIoStage::QuarantineSyncDir, .. }` und persistieren den Entdeckungszeitpunkt über `(boot_epoch, boottime_ns)` (z. B. im Quarantäne-Dateinamen oder atomarer Metadatendatei). Kosten: +65 LoC (9S) / +95 LoC (Format 8), 0 WA im Normalbetrieb, +1–3 ms Crash-Open-Latenz. Alternative B (sofortige FADE-Umlagerung des gesamten 32-MiB-Segments noch in `open()`) würde Gate A-5 (`Crash-Open ≤ 500 ms` auf eMMC) brechen.

  

**Entscheidung, Regel & Kippbedingung.** Alternative A stellt unmittelbar nach dem Öffnen 0 sichtbare Restbytes in aktiven Dateien her (`verify-erased` Stufe 2 = 0 Treffer), wahrt die Crash-Open-Zeit und unterstellt abgerissene Segmente konsequent `INV-DELETE-5`. **Kippbedingung:** Erzeugt `ftruncate` auf einem Ziel-FS unter `O_DIRECT`-Recovery unerwartet `EINVAL`/Metadatenfehler, greift als deterministischer Fallback `fallocate(FALLOC_FL_PUNCH_HOLE | FALLOC_FL_KEEP_SIZE)` + `fsync` + sofortige FADE-Priorisierung.

  

**Neue Invariante (****`INV-DELETE-6`****).** Nie bestätigte Bytes hinter einem erkannten Log-Abriss werden beim Öffnen noch vor der ersten Lese-/Schreibfreigabe aus der aktiven Datei entfernt (`ftruncate(o) + fsync`) und das Segment der profilgebundenen Löschfrist (`INV-DELETE-5`) unterstellt; `Purged` wird erst nach Freigabe aller offenen FDs/`FileLease`s und verifiziertem `sync_dir` gemeldet.

  

**Adversarielle Gegenprüfung.**

  

1. _Stromausfall nach Schreiben eines unbestätigten 12-KiB-Records mit PII-Canary (ohne_ _`fdatasync`__), Reopen, sofortiges_ _`verify-erased`__:_ `open()` kürzt per `ftruncate(o) + fsync` → Stufe-2-Canary-Scan über `data_dir` findet 0 Treffer. Bestanden.
    
2. _Zweiter Stromausfall exakt zwischen_ _`ftruncate(o)`_ _und_ _`fsync(seg)`__:_ Beim nächsten `open()` ist der Abriss erneut ab `o` sichtbar, `ftruncate(o) + fsync` läuft idempotent erneut. Bestanden.
    
3. _Format 8:_ _`sync_dir`_ _scheitert mit_ _`EIO`_ _bei_ _`discard_quarantine`__:_ Rückgabe `Err(ErasureIo)` statt `Ok(removed)` → kein `DeletionProof` (`INV-DELETE-1/3`). Bestanden.
    

**Verifikation & Gate.** `rt19_truncated_tail_zero_pii_residue` (9S) und `quarantine_sync_dir_fail_closed_and_reboot_deadline` (Format 8); Orakel: `verify_erased` Stufe 1 + 2 = 0 Treffer nach simuliertem Absturz mit injiziertem unbestätigtem Canary; 10 Neustarts verlängern Format-8-Quarantänefrist nicht. **Gate A-3 / A-7 / G2**.

  

---

### Dossier 6 — Auflösung des Konflikts `BLAKE3-128`-Key-Hash vs. geordnete Range-Scans und FADE (`N-02`)

**Problem & Ursache (Beweis).** SPEC §5.3 und 9S §6.12 verlangen einerseits, dass Schlüssel im Index ausschließlich als `keyed BLAKE3-128` (`index_key_hash`) vorliegen, und andererseits, dass `PointerTable` und `KeyRun` geordnete Bereichs-Scans (`Snapshot::cursor`, `KvCursor::advance` in streng aufsteigender Schlüsselordnung, `seek(target)` per Fence-Binärsuche) sowie Präfix-Kompression (`shared: u16`) liefern. Da `BLAKE3-128` pseudozufällig streut, sind Schlüssel mit gemeinsamem Präfix (wie `r:<col>:<gen>:<slot>`) nach dem Hashen unkorreliert; weder Range-Scans noch Präfix-Kompression können funktionieren (S1-Funktionsbruch für `engine`, `text` und `graph`).

  

**Alternativen & Kosten.** **Alternative A (Gewählt —** **`D-NEU-8`****)** löst alle drei Anforderungen gleichzeitig: (1) `PointerTable` (RAM) und `KeyRun` (Disk) speichern kanonische, PII-freie Struktur-Schlüssel `SmallKey` (`len ≤ MAX_KEY_BYTES = 128 B [F]`, 24 B inline + Heap-Spill nur > 24 B) in echter lexikografischer Byte-Ordnung (`INV-KEY-1`, entsprechend der Praxis in `contextra-engine` nach `B-500`). (2) Im Ruhezustand sind alle 4-KiB-Daten- und Fence-Blöcke der `KeyRun`-Dateien (`Kind 3`) bei `ENCRYPTED = 1` unter dem `Store-DEK` AEAD-verschlüsselt. (3) Im verschlüsselten Record (`ENCRYPTED = 1`, `KEY_SEPARATE_AEAD = 1`) wird der Schlüssel in einer eigenen `key_box` (`12 B key_nonce + key_ct + 16 B key_tag`, verschlüsselt unter `Store-DEK`) vom Wert-Chiffrat (verschlüsselt unter `Subject-DEK` / `Hold-DEK` / `Store-DEK`) getrennt. Da FADE laut 9S §6.10 Schritt 3 für `M_rec` ohnehin den `Store-DEK` benötigt, entschlüsselt FADE nur `key_box` zum Aktualisieren der `KeyRun`-Zeiger und kopiert das Wert-Chiffrat weiterhin 100 % blind ohne `Subject-DEK`. Kosten: +110 LoC; Overhead je 1-Record-Frame `276–283 B` (typisch **280 B** bei 8-B-ausgerichtetem Schlüssel, `+32 B` = `+1,7 %` bei 1.871 B Nutzlast; bei `dek_id == 0` mit `KEY_SEPARATE_AEAD = 0` weiterhin 248 B); RAM: `48 B PointerEntry + 32 B SmallKey = 80 B` netto (~122,4 B bei 70 % B-Baum-Füllgrad); Key-only-Scan 0 Wert-Log-I/O, echte Präfix-Kompression spart ~40–60 % auf `KeyRun`-Diskgröße. Alternative B (Verzicht auf Range-Scans im Store) bricht `KvRead::cursor`, `contextra-text`, `contextra-graph` und `M3` vollständig. Alternative C (Order-Preserving Encryption) ist kryptografisch schwach und zerstört Präfix-Kompression.

  

**Entscheidung, Regel & Kippbedingung.** Alternative A ist die kleinste Lösung, die geordnete `O(log N)`-Präfix-Scans, Präfix-Kompression, At-Rest-Verschlüsselung aller Schlüssel (`B-500`) und schlüssellose FADE-Umlagerung vereint. **Kippbedingung:** Überschreitet der `key_box`-AEAD-Overhead bei 200-B-Records > 5 % der Commit-CPU in `EXP-2`, schaltet der Store für `dek_id == 0` (ohne eigenen Subject-DEK) auf `KEY_SEPARATE_AEAD = 0` (gemeinsamer `Store-DEK`-AEAD-Block, 248 B Overhead).

  

**Neue Invariante (****`INV-KEY-1`****).** Schlüssel im Index sind kanonische, PII-freie Struktur-Schlüssel (`≤ MAX_KEY_BYTES = 128 B`) in lexikografischer Byte-Ordnung; at-rest sind alle `KeyRun`-Blöcke und Record-`key_box`-Bereiche bei Verschlüsselung unter dem `Store-DEK` AEAD-geschützt, sodass `cursor`/`seek` und FADE-Umlagerung ohne `Subject-DEK` arbeiten.

  

**Adversarielle Gegenprüfung.**

  

1. _FADE-Umlagerung eines Segments mit 50 % widerrufenen und 50 % lebenden fremden Subject-DEKs:_ FADE entschlüsselt nur `key_box` mit `Store-DEK`, prüft Lebendigkeit im `KeyRun`, verwirft widerrufene Records und kopiert lebende Wert-Chiffrate ohne einen einzigen `Subject-DEK`-Zugriff. Bestanden.
    
2. _`Snapshot::cursor(prefix..prefix_end)`_ _über 10.000 Schlüssel verteilt auf_ _`PointerTable`__, 4 Deltas und 7 Basis-Shards:_ Echter K-Way-Merge in streng aufsteigender Byte-Ordnung, 0 Wert-Log-I/O bei `cursor_keys_only()`. Bestanden.
    
3. _Angreifer kopiert verschlüsseltes_ _`idx-*.cseg`_ _(__`KeyRun`__) von der Platte:_ Alle 4-KiB-Blöcke (inkl. Fence-Block) sind `Store-DEK`-AEAD-verschlüsselt; kein Schlüssel-Klartext lesbar. Bestanden.
    

**Verifikation & Gate.** `rt20_ordered_cursor_and_keyless_fade_with_key_box` + Differenztest gegen `BTreeMap`/`redb 5.0.1` (`10⁶` Ops); Orakel: 100 % bitidentische Schlüssel-/Wert-Sequenzen zu `BTreeMap` und 0 `Subject-DEK`-Zugriffe während FADE. Messungen `M3` (Range-Scan ≤ 80 µs Key-only) und `EXP-2`; **Gate A-4 / A-7 / G2**.

  

---

### Dossier 7 — Bereichs-partitionierte Basis-`KeyRun`-Shards, Obergrenzen und Admission-Control (`F-12`, `H-06`, `N-01`, `N-07`)

**Problem & Ursache (Beweis).** Die Nachrechnung der 9S-Indexstrukturen legt vier Kapazitäts- und WA-Lücken frei: Erstens sprengt ein einzelner Basis-`KeyRun` (`base: Option<KeyRunHandle>`) die Dateigrößen-Kappe `MAX_FILE_BYTES` (`4 / 16 / 64 MiB`, `INV-ENOSPC-1`) bereits ab **77.596 (****`Micro`****) / 311.068 (****`Edge`****) / 1.244.956 Schlüsseln (****`Standard`****)** (`N-01`). Zweitens rechnet 9S §11.3 Nr. 8 fälschlich mit „`~56 B` je Schlüssel netto“, obwohl bereits `48 B PointerEntry + 16 B Hash = 64 B` netto (~~98,5 B bei 70 % Füllgrad) und mit~~ ~~`32 B SmallKey`~~ ~~sogar~~ ~~`80 B`~~ ~~netto (~~122,4 B bei 70 % Füllgrad) anfallen — und es fehlt sowohl ein harter Admission-Cap bei schneller Schreiblast oder durch 30-s-Snapshots gepinnten `PtNode`-Pfadkopien als auch eine Gesamtschlüsselgrenze (`F-12`). Drittens lässt ein Voll-Neuschrieb der gesamten Basis alle 4 Delta-Flushes die `KeyRun`-WA linear mit der Gesamt-Schlüsselzahl `N` steigen (bis `+0,93×` bei 200-B-Records, `H-06`). Viertens sind sechs weitere RAM-/Checkpoint-Strukturen (`PinRegistry`, `RetentionPins`, `Registers`, `BootClockMap`, `ErasureGates`, `ApplyQueue`) unbegrenzt (`N-07`).

  

**Alternativen & Kosten.** **Alternative A (Gewählt —** **`D-NEU-9`****)** zerlegt die Basis-Ebene in bis zu `KEYRUN_MAX_BASE_SHARDS` (`6 / 10 / 16`) bereichs-partitionierte, disjunkte Shards `KeyRunShard { handle, min_key, max_key }` (je Datei `≤ MAX_FILE_BYTES`, Ziel-Füllung 85 %; Punktlesen wählt per `O(log S)`-Binärsuche genau 1 Basis-Shard → Lese-Obergrenze bleibt exakt **≤ 10 Blöcke**). Beim 4-Delta-Merge schreibt `ctx-maint` ausschließlich die mit den 4 Deltas überlappenden Basis-Shards neu und splittet Ausgaben bei `0,85 · MAX_FILE_BYTES` (reduziert `KeyRun`-WA bei geclusterten Schlüsseln auf `+0,08× bis +0,10×` bei 1.871 B Nutzlast; selbst bei 100 % gleichförmigen Random-Updates max. `+0,19× bis +0,25×`). Gleichzeitig greifen harte Profil-Obergrenzen mit typisierter Ablehnung vor Disk-I/O: `MAX_LIVE_KEYS = 250.000 / 1.500.000 / 10.000.000 [P]` (`CommitRefused::KeyspaceFull`, `Delete`/`erase` bleiben erlaubt), `POINTER_TABLE_HARD_CAP = 4 / 16 / 128 MiB` inkl. aller durch Snapshots gepinnten `PtNode`-Pfadkopien (`CommitRefused::PointerTableFull`), sowie feste Kappen für `PinRegistry` (`16/64/256`), `Registers` (`64/256/1.024`), `RetentionPins` (`1.024/8.192/65.536`), `BootClockMap` (`256/1.024/4.096`), `PendingErasures` (`16/64/256`) und `ApplyQueue` (`1/4/16 MiB`). Kosten: +240 LoC, +2 KiB RAM für Shard-Metadaten, −50 % bis −75 % Basis-Merge-WA bei geclusterten Keys. Alternative B (vollständiger L0–L6-LSM für den Key-Index) sprengt den Minimalismus von Format 9S (+1.500 LoC).

  

**Entscheidung, Regel & Kippbedingung.** Alternative A erhält die flache 2-Ebenen-Struktur und das 10-Block-Leselimit, schließt aber den `MAX_FILE_BYTES`-Bruch und alle OOM-Pfade. **Kippbedingung:** Überschreitet der `KeyRun`-Merge-WA-Beitrag unter realer 80/20-Zipf-200-B-Last in `EXP-9` `+0,50×` trotz bereichs-partitionierter Shards, wird ein L1-Zwischen-Level oder Rückfall F2 (`redb`) evaluiert.

  

**Neue Invariante (****`INV-CAP-1`****).** Jede im RAM oder Checkpoint wachsende Struktur (`MAX_LIVE_KEYS`, `KEYRUN_MAX_BASE_SHARDS`, `POINTER_TABLE_HARD_CAP` inkl. gepinnter Pfadkopien, Snapshots, Writer, Register, Retention-Pins, Boot-Epochen, Löschjobs, ApplyQueue) besitzt eine harte Profil-Obergrenze und lehnt Überschreitungen vor Disk-I/O typisiert ab.

  

**Adversarielle Gegenprüfung.**

  

1. _Schlüsselflut (300.000 eindeutige Schlüssel im_ _`Micro`__-Profil, Limit 250.000):_ Ab Schlüssel 250.001 sofort `Err(CommitRefused::KeyspaceFull)` (0 Disk-I/O); RSS bleibt ≤ 112 MiB; `Delete` + `execute_erase` geben Kapazität wieder frei. Bestanden.
    
2. _Langer 30-s-Snapshot während 50.000 Writes/s auf_ _`Edge`__:_ Gepinnte `PtNode`-Pfadkopien belasten `BudgetLedger`; bei `POINTER_TABLE_HARD_CAP` greift `CommitRefused::PointerTableFull` statt OOM-Kill. Bestanden.
    
3. _Basis-Shard erreicht_ _`0,85 · MAX_FILE_BYTES`_ _bei 100 % vollem_ _`ext4`__:_ Split erzeugt zwei Shards `≤ MAX_FILE_BYTES`, vollständig gedeckt durch `RESERVE` (`INV-ENOSPC-1`). Bestanden.
    

**Verifikation & Gate.** `rt21_keyspace_admission_and_sharded_basis_split`; Orakel: `CountingAlloc` peak ≤ Profilbudget, kein Basis-Shard `> MAX_FILE_BYTES`, `KeyspaceFull` genau ab `MAX_LIVE_KEYS + 1`, Lookup-Blockzahl ≤ 10. Messungen `EXP-9` und `M4`; **Gate A-4 / A-5 / G2**.

  

---

### Dossier 8 — Raten- und zeitunabhängige Idempotenz nach Kafka KIP-98 + Stripe (`F-13`)

**Problem & Ursache (Beweis).** Das zählbasierte Idempotenzfenster (`IDEMPOTENCY_WINDOW = 65.536`, `Micro = 16.384`) deckt bei 10.000 Commits/s lediglich 6,5 s (bzw. 1,6 s auf `Micro`) ab. Kehrt ein Client nach `DurabilityOutcomeUnknown` oder Neustart nach 10 s zurück, ist sein `IdempotencyKey` bereits verdrängt (`IdempotencyExpired`), sodass weder sicheres Wiederholen noch Verwerfen möglich ist. Reife Systeme (Apache Kafka KIP-98, Stripe Idempotent Requests) entkoppeln Idempotenz daher von der globalen Schreibrate über Schreiber-Wasserstände samt Parameter-Hash-Prüfung.

  

**Alternativen & Kosten.** **Alternative A (Gewählt —** **`D-NEU-7`****)** ersetzt das globale Eintragsfenster durch eine `WriterIdempotencyTable` je registriertem Writer `(writer_id: WriterId, writer_epoch: u16, writer_seq: u64)`. Im **64-B-****`FrameHeader`** **`CFR9`** belegen `writer_id` (Offset 24..32), `writer_seq` (Offset 32..40) und `writer_epoch` (bisheriges `res_0` Offset 46..48) **exakt 0 Zusatzbytes**. In RAM und Checkpoint TLV 6 benötigt jeder Writer genau **64 B** (`writer_id`, `writer_epoch`, `pad`, `last_writer_seq`, `last_commit_seq`, `last_batch_hash: [u8; 16]`, `last_seen_boot_epoch`, `last_seen_boottime_ns`) — bei `MAX_WRITERS = 256 / 1.024 / 4.096` sind das nur **16 / 64 / 256 KiB** statt bisher 512 / 2.048 KiB (**8× bis 32× kleiner**). Entscheidungsregel in `ctx-commit`: `writer_epoch < stored.epoch` → `Rejected(StaleWriterEpoch)`; gleiche Epoche + `writer_seq == last_writer_seq` + gleicher `batch_hash` → `Committed { seq: last_commit_seq, deduplicated: true }`; abweichender `batch_hash` → `Rejected(IdempotencyPayloadMismatch)`; `writer_seq < last_writer_seq` → `Rejected(IdempotencySequenceSuperseded)`; `writer_seq > last_writer_seq + 1` → `Rejected(IdempotencySequenceGap)`. Ephemere Clients (CLI/MCP) registrieren eine kurzlebige `WriterId`, deren inaktive Einträge erst nach ≥ 24 h Boot-Zeit per LRU verdrängt werden, wenn `len == MAX_WRITERS`. Kosten: +130 LoC, **−1,8 MiB je Checkpoint**, O(1) Lookup (~20 ns). Alternative B (Vergrößerung der alten Tabelle auf 1.000.000 Einträge + 24-h-TTL) bräuchte ~32 MiB RAM und sprengt `Micro`-RAM sowie `MAX_FILE_BYTES`.

  

**Entscheidung, Regel & Kippbedingung.** Alternative A ist gleichzeitig massiv kleiner, schneller, raten- und zeitunabhängig sowie geschützt gegen Parameter-Verwechslung und Zombie-Writer. **Kippbedingung:** Benötigen externe Clients > 4.096 parallele Schreiber mit mehreren gleichzeitigen In-Flight-Batches je Writer, wird je Writer ein 5-Einträge-Ringpuffer (320 B/Writer) ergänzt.

  

**Neue Invariante (****`INV-IDEM-2`****, Zusage-Erweiterung zu** **`INV-IDEM-1`****).** Jeder registrierte Writer `(writer_id, writer_epoch)` besitzt einen persistenten, raten- und zeitunabhängigen Sequenz-Wasserstand samt `last_batch_hash`; Wiederholungen der letzten Sequenz mit gleichem Inhalt werden unabhängig von Zwischenlast oder Neustart dedupliziert, abweichende Inhalte oder veraltete Epochen fail-closed abgelehnt.

  

**Adversarielle Gegenprüfung.**

  

1. _Writer A sendet_ _`seq=42`__, erhält_ _`DurabilityOutcomeUnknown`__; 500.000 Fremd-Commits + 3 Checkpoints + Neustart; Writer A wiederholt_ _`seq=42`_ _nach 6 h:_ Wasserstand steht persistent im Checkpoint → `Committed { seq, deduplicated: true }`. Bestanden.
    
2. _Alter Zombie-Writer A (__`epoch=1`__) erwacht nach Netzpause, nachdem neuer Writer A (__`epoch=2, seq=1`__) übernommen hat:_ `epoch=1 < 2` → sofort `Rejected(StaleWriterEpoch)`. Bestanden.
    
3. _Client wiederholt versehentlich_ _`seq=42`_ _mit verändertem Payload:_ `batch_hash != last_batch_hash` → sofort `Rejected(IdempotencyPayloadMismatch)`. Bestanden.
    

**Verifikation & Gate.** Erweitertes `rt05_idempotency_after_crash` (100.000 Fremd-Commits + Checkpoint + Reboot + Payload-Mismatch + Stale-Epoch); Orakel: exakt 1 sichtbarer Commit je `(writer_id, epoch, seq)` nach beliebiger Zwischenlast. Checkpoint-Größenprüfung in `M4`; **Gate A-1 / A-4 / G2**.

  

---

### Dossier 9 — Vollständige Syscall-Fehlerklassen-Matrix, `AtomicWriteOutcome` und `Snapshot`-Lease-Revocation (`F-17`, `F-03`, `H-08`, `N-08`)

**Problem & Ursache (Beweis).** Drei operationale Lücken betreffen Fehler- und Lebenszyklusgrenzen: Erstens bilden 9S §6.6 und SPEC §5.6 ausschließlich `ENOSPC` und `EIO`/Short-Write ab, während `EROFS` (etwa durch `ext4 errors=remount-ro` nach Journalfehler), `EDQUOT`, `EMFILE`/`ENFILE` (trotz bestehendem Test `proc_fd_exhaustion.rs`), `EINTR`, `ENOMEM`, `ESTALE` und `EBUSY` fehlen (`F-17`). Zweitens liefert Format 8 `write_atomic` nach bereits wirksamem `rename` bei scheiterndem `sync_dir` ein undifferenziertes `Err` (`F-03`). Drittens bleibt in Format 9S ungeklärt, wie sich ein laufender `cursor` nach Überschreiten von `SNAPSHOT_LEASE_SECS` (30 s) verhält und ob DSGVO-`Purged` Altdateien melden darf, während ein hängender `Snapshot` deren FD noch offen hält (`unlink(2)` gibt Inodes erst nach letztem `close` frei, `H-08`), und die Modellgrenzen von Loom/Shuttle sind unbenannt (`N-08`).

  

**Alternativen & Kosten.** **Alternative A (Gewählt —** **`D-NEU-10`****)** definiert eine vollständige Syscall × Errno-Matrix (`PATCH 9S-05`) bei unverändertem lock-freiem `AtomicU8`-`Health` ergänzt um ein separates atomares `DegradedCause::{NoSpace, QuotaExceeded, ReadOnlyFilesystem}`: `ENOSPC`/`EDQUOT` lösen `RESERVE`-Freigabe aus (Lesen + `erase` bleiben offen); `EROFS` sperrt sowohl Writes als auch `erase` typisiert (`StoreError::ReadOnlyFilesystem`); `EINTR` wird bis `MAX_EINTR_RETRIES = 16` mit Offset-Fortschritt wiederholt; `EMFILE`/`ENFILE`/`ENOMEM` vergiften den Store nicht (`reserved_emergency_fd` sichert `prepare_shutdown`); `ESTALE` vergiftet sofort; `EBUSY` bei `unlink` nutzt exponentiellen Backoff (`100 ms..30 s`, behebt zugleich `F-04`). In Format 8 typisiert `AtomicWriteOutcome::{Durable, CommittedDirSyncFailed}` den `write_atomic`-Ausgang (`F-03`). Für `Snapshot`-Leases prüfen `get`, `get_many_sorted`, `cursor.advance()` (alle 64 Schritte und vor jedem Block-I/O) sowie `log_scan.next_record()` das atomare `pin_revoked` und die Deadline → deterministisches `SnapshotExpired`. Bei regulärer Umlagerung widerruft `ctx-maint` abgelaufene Pins nach 30 s + 100 ms Grace-Tick; bei DSGVO-`Purged` (`INV-DELETE-6`) wartet `execute_erase` zwingend auf `FileLease::is_released() == true` (0 offene Alt-FDs) und meldet sonst fail-closed `EraseBlockedByLeakedSnapshot` statt falschem `DeletionProof`. Die Modellgrenzen von Loom 0.7.3 (`SeqCst == AcqRel`, kein Load-Buffering, `loom#422`) und Shuttle 0.9.10 (probabilistisch, kein Weak-Memory/Syscalls) werden verbindlich offengelegt. Kosten: +140 LoC, 0 WA, +1 FD (`reserved_emergency_fd`), < 1 ns amortisierte Prüfung. Alternative B (harte FD-Schließung per `dup2(/dev/null)`) erzeugt gefährliche `unsafe`-FD-Reuse-Races und wird strikt verworfen.

  

**Entscheidung, Regel & Kippbedingung.** Alternative A ist 100 % `#![forbid(unsafe_code)]`, beseitigt alle mehrdeutigen Syscall-Fehler und sichert `INV-DELETE-1/4/6` gegen hängende Reader. **Kippbedingung:** Benötigen B2B-Exporte Snapshots > 30 s, nutzen sie `BackupSource::begin_backup` (`BackupLease`) statt regulärer Such-Snapshots.

  

**Geänderte/bestätigte Invarianten.** Schärft `INV-ENOSPC-1`, `INV-DELETE-4`, `INV-DELETE-6` und `R-10`.

  

**Adversarielle Gegenprüfung.**

  

1. _`ext4`_ _remountet wegen Journalfehler read-only (__`EROFS`__):_ Store wechselt auf `ReadOnlyDegraded` mit `DegradedCause::ReadOnlyFilesystem`; `erase` liefert `Err(ReadOnlyFilesystem)`; Lesen bis `confirmed_seq` gelingt weiter. Bestanden.
    
2. _Prozess erschöpft_ _`RLIMIT_NOFILE`_ _(__`EMFILE`__):_ Neue `open_direct`-Calls liefern `StoreError::FdExhausted` (`Retryable`), Store bleibt `Running`; `prepare_shutdown` gibt `reserved_emergency_fd` frei und schreibt `store.sb(clean=1)`. Bestanden.
    
3. _Hängender Such-Thread hält_ _`Snapshot`_ _45 s lang während_ _`execute_erase(Purged)`__:_ `ReadGate` blendet sofort aus; nach 30 s `pin_revoked = true`; ohne `Drop` liefert `execute_erase` `EraseBlockedByLeakedSnapshot` (kein falscher `DeletionProof`); beim Aufwachen bricht `cursor.advance()` sofort mit `SnapshotExpired` ab. Bestanden.
    

**Verifikation & Gate.** `rt22_errno_matrix_erofs_edquot_emfile_eintr` und erweitertes `rt13_concurrent_erase_snapshot_reloc` (35-s-Snapshot via `SimBootClock`), plus Erweiterung von `proc_fd_exhaustion.rs`; Orakel: exakte Zielzustände der Errno-Matrix, kein `DeletionProof` bei aktivem `FileLease`, sofortiges `SnapshotExpired` nach Revocation. **Gate A-4 / A-7 / G2**.

  

---

### Dossier 10 — Hintergrund-Scrubbing, Einzelkopie-Korruptionsstrategie und WiscKey-Härtung (`F-14`, `H-07`, `N-10`, `N-13`)

**Problem & Ursache (Beweis).** Versiegelte, monatelang nicht gelesene Segmente unterliegen stillem Bitrot — eine Großstudie über 1,53 Mio. magnetische Festplatten über 41 Monate (Bairavasundaram et al., FAST '08) dokumentierte über 400.000 Checksum-Mismatches auf 0,86 % der Nearline- und 0,065 % der Enterprise-Laufwerke mit starker räumlicher und zeitlicher Lokalität (vergleichbare Langzeit-Felddaten für Embedded-eMMC/NVMe sind im Repository ungeprüft und werden erst durch Feldtelemetrie erhoben). In 9S und SPEC existiert bisher kein Hintergrund-Scrubbing (`F-14`), sodass Bitrot erst bei Nutzung oder Löschung auffällt. Zudem adressiert 9S die typischen WiscKey-Fallstricke (Zufallslesen bei Value-Range-Scans, Hot/Cold-Mischung bei 50-%-GC-Schwelle, 4-KiB-Wertklippe) nicht (`H-07`, `N-10`), und `contextra doctor`/`OpenReport` lassen zentrale Block-Layer- und Mount-Indikatoren (`data=journal`, `errors=continue`, `write_cache`, Sektorgrößen, `STATX_DIOALIGN`) aus (`N-13`).

  

**Alternativen & Kosten.** **Alternative A (Gewählt —** **`D-NEU-11`****)** ergänzt drei Bausteine: (1) Ein 0-Write-Wear-Hintergrund-Scrubber in `ctx-maint` liest alle versiegelten `log-*`/`idx-*`-Segmente zyklisch (`30 / 14 / 14 / 7 d`, gedrosselt auf `2 / 8 / 32 / 16 MiB/s`, also ~17 min für 2 GiB auf `Micro` bzw. ~34 min für 16 GiB auf `Edge`, Pause bei Vordergrundlast oder `battery < 15 %`) über `O_DIRECT` + `RWF_DONTCACHE`. Normal-Scrub prüft ohne `Subject-DEK` alle Header, `C`/`K`, `X`, `M_rec`, `KeyRun`-Blöcke und `ckpt`-Digests; on-demand `ScrubMode::Thorough` (`doctor --scrub-thorough`, analog OpenZFS `zpool scrub -t`) prüft zusätzlich `CMT-4` und Entschlüsselung. Ableitbare Dateien (`Kind 3/4`) heilen bei Fehler automatisch durch Rebuild aus dem Log (`INV-CACHE-1`); korrupte Wahrheitssegmente (`Kind 1/2`) werden persistent als `corrupt = true` markiert (`store.sb.scrub_corrupt_count += 1`), alarmiert und brechen FADE sowie `verify-erased` fail-closed mit `LogCorruption` ab (ehrlich wie OpenZFS ohne Redundanz: keine stille Selbstheilung auf Einzelkopie; Lösung über Backup-Restore oder explizit protokolliertes `erase --allow-corrupt-source`). (2) WiscKey-Härtung: strikte Hot/Cold-Trennung (Neu-Writes in `Kind 1`, FADE-Überlebende in `Kind 2`), `cursor_keys_only()` (0 Wert-Log-I/O) sowie sortiertes QD4-/16-LSN-Block-Prefetch für wertlesende `ScanCursor`-Läufe und 4-KiB-Klippen-Messung. (3) `doctor` prüft zusätzlich `data=journal`, `errors=continue`, `logical_block_size`, `hw_sector_size`, `write_cache`, `atomic_write_unit_min/max` und `STATX_DIOALIGN`, während `OpenReport`/`StoreStats` vollständige Postmortem-Felder tragen. Kosten: +290 LoC, **0 B Flash-Write-Wear**, +256 KiB aus `Pool::Maintenance`. Alternative B (interne Reed-Solomon-Parität/Spiegelung) verdoppelt die Flash-WA (+100 %) und sprengt das Flash-Budget auf R0/R2.

  

**Entscheidung, Regel & Kippbedingung.** Alternative A maximiert Früherkennung bei 0 B Schreibverschleiß und macht die Einzelkopie-Grenze transparent. **Kippbedingung:** Zeigt `EXP-8` auf R0 (eMMC), dass Scrubbing mit `2 MiB/s` die L1-Such-p99 um > 10 % verschlechtert, sinkt die `Micro`-Scrub-Rate auf `512 KiB/s` und wird strikt auf Ladefenster (`battery >= 50 %`) begrenzt.

  

**Neue Invariante (****`INV-SCRUB-1`****).** Jedes versiegelte Segment wird innerhalb des profilgebundenen Scrub-Intervalls ohne Flash-Schreibverschleiß kryptografisch geprüft; beschädigte ableitbare Dateien (`Kind 3/4`) werden aus dem Log neu gebaut, beschädigte Wahrheitssegmente (`Kind 1/2`) werden persistent markiert und niemals still übersprungen oder als sauber bereinigt zertifiziert.

  

**Adversarielle Gegenprüfung.**

  

1. _1-Bit-Flip in einem seit 6 Monaten unberührten versiegelten_ _`Kind 2`__-Segment:_ Hintergrund-Scrub erkennt `X`/`M_rec`-Fehler vor Nutzung, markiert Segment als `corrupt`, erhöht `scrub_corrupt_count` und alarmiert via `MetricsSink`. Bestanden.
    
2. _FADE oder_ _`verify-erased`_ _trifft auf ein bitrot-beschädigtes Quellsegment:_ Bricht fail-closed mit `Err(LogCorruption)` ab statt den unlesbaren Record still zu überspringen und einen falschen `DeletionProof` auszustellen. Bestanden.
    
3. _1-Bit-Flip in einem versiegelten_ _`Kind 3`__-__`KeyRun`_ _oder_ _`Kind 4`__-Index-Cache:_ Scrub erkennt Block-Checksum-Fehler, invalidiert die Datei und baut sie aus den intakten `Kind 1/2`-Segmenten neu auf (0 Datenverlust). Bestanden.
    

**Verifikation & Gate.** `rt23_scrub_detects_silent_bitrot_and_heals_derived`; Orakel: Bitflip in `Kind 3/4` → 0 Datenverlust nach Auto-Rebuild; Bitflip in `Kind 1/2` → `scrub_corrupt_count == 1`, `verify_erased` liefert `Err(LogCorruption)` statt Exit 0. Experimente `EXP-8` (Scrub-Interferenz), erweitertes `M3` (Value-Range-Scan) und erweitertes `EXP-1` (Zipf-Churn + 4-KiB-Klippe); **Gate A-4 / A-8 / G2**.

  

---

### Dossier 11 — Crash-sichere Formatmigration (8 → 9S), Rückfall und Downgrade-Schutz (`F-15`)

**Problem & Ursache (Beweis).** SPEC §5.3 und 9S §7 fordern ab Release 1.0 Migrationspflicht, spezifizieren aber weder ein crash-sicheres Migrationsprotokoll noch das Verhalten bei Abbruch, die Rückkehr zu Format 8 oder den Schutz vor versehentlichem Öffnen eines Format-9S-Stores mit älteren Binärdateien (S2). Eine naive In-Place-Konvertierung würde bei Stromausfall nach 50 % einen irreparablen Mischzustand hinterlassen.

  

**Alternativen & Kosten.** **Alternative A (Gewählt —** **`D-NEU-12`** **Teil 1)** übernimmt das bewährte Side-by-Side-Prinzip von PostgreSQL `pg_upgrade` kombiniert mit `min_reader_format` (analog SQLite `user_version` / RocksDB `format_version`): `contextra migrate --from <src_v8> --to <dst_v9> --profile <P>` öffnet `<src_v8>` unter exklusivem `.dirlock` **strikt lesend** (0 Mutationen an der Quelle, Vorab-Prüfung `free_bytes >= 1,25 · size(src_v8) + RESERVE` und keine offenen Löschaufträge/Quarantäne-Reste), streamt alle lebenden Einträge, Collections, Generationen und `erased_through`-Wasserstände in `<dst_v9>`, führt einen vollständigen Verifikationspass (Schlüsselzahl, sortierter BLAKE3-Gesamtdigest, `erased_through_v9 >= erased_through_v8`) aus, schließt `<dst_v9>` sauber (`clean_state = 1`) und schreibt abschließend `MIGRATION_COMPLETE` + `fsync` + `sync_dir`. Bei Abbruch vor `MIGRATION_COMPLETE` bleibt `<src_v8>` 100 % unverändert und sofort rückfallfähig; `<dst_v9>` wird verworfen. Für Downgrade-Schutz lehnt jede Format-8-Binärdatei Verzeichnisse ohne `MANIFEST` (mit `store.sb`) fail-closed ab (`CG-08`, 0 Dateien angelegt), und innerhalb von Format 9+ verweigern `store.sb.min_reader_format > supported` sowie unbekannte `incompat_flags` den Start deterministisch (`UnsupportedStoreVersion`). Kosten: +280 LoC in `contextra-cli` (Ring 4, 0 LoC im heißen Store-Kern), temporär `2,25×` Plattenplatz während Offline-Migration. Alternative B (In-Place-Konvertierung mit Hardlinks im selben Verzeichnis) bricht „Ein Release enthält nie beide Kerne“ (SPEC §5.8) und das Hardlink-Verbot in `Regulated`.

  

**Entscheidung, Regel & Kippbedingung.** Alternative A garantiert vollständige Absturz- und Rückfallsicherheit ohne Dual-Core-Komplexität. **Kippbedingung:** Reicht auf einem `Micro`-Gerät (32 GB eMMC) der lokale Freiplatz nicht für `1,25×` Side-by-Side, erfolgt die Migration über das verschlüsselte HPKE-Export-/Import-Streaming (`SPEC §9.1`) über externes Medium.

  

**Neue Invariante (****`INV-MIG-1`****).** Formatmigrationen erfolgen niemals in-place; die Quelle bleibt bis zum verifizierten Abschluss unverändert rückfallfähig, und `min_reader_format` plus `incompat_flags` verhindern das Öffnen eines neueren Stores durch ältere Binärversionen fail-closed.

  

**Adversarielle Gegenprüfung.**

  

1. _`SIGKILL`_ _bei 60 % der Migration 8 → 9S:_ `<dst_v9>` fehlt `MIGRATION_COMPLETE` → verworfen; `<src_v8>` öffnet mit 100 % unveränderten Daten und identischem Verzeichnis-Digest. Bestanden.
    
2. _Format-8-Binary öffnet ein Format-9S-Verzeichnis:_ Fehlendes `MANIFEST` / vorhandenes `store.sb` → sofort `Err(UnsupportedStoreVersion)`, 0 Mutationen im Verzeichnis. Bestanden.
    
3. _Format-9S-Binary (v1.0) öffnet ein künftiges Format-9S-Verzeichnis mit_ _`min_reader_format = 10`_ _oder unbekanntem_ _`incompat_flags`__-Bit:_ Sofort `Err(UnsupportedStoreVersion)`. Bestanden.
    

**Verifikation & Gate.** `rt24_migration_crash_rollback_and_downgrade_guard`; Orakel: Quell-BLAKE3-Verzeichnisbaum vor == nach abgebrochener Migration; sortiertes KV-Orakel vor == nach vollständiger Migration; Downgrade-Open liefert `UnsupportedStoreVersion` bei 0 FS-Mutationen. **Gate A-4 / G2** (Pilot-Export vor Welle 3, Migrationspflicht ab 1.0).

  

---

### Dossier 12 — VM-Snapshot-/Klon-Erkennung (`H-05`, `N-11`) und Hardware-Rollback-Schutz (`F-16`)

**Problem & Ursache (Beweis).** Die Firecracker-Dokumentation belegt, dass alle aus demselben VM-Snapshot wiederhergestellten Klone exakt **dieselbe** **`/proc/sys/kernel/random/boot_id`** lesen, und Container teilen die Host-`boot_id`. Weil `boot_epoch` in 9S §6.5 allein an `boot_id` hängt, bleiben VM-Klone und Verzeichnis-Kopien unsichtbar, die monotone Zeitordnung bricht und AES-GCM-SIV-Subkeys `(store_id, dek_id, boot_epoch)` werden wiederverwendet (`H-05`, `N-11`). Darüber hinaus schützt das interne Backup-Veto `E-9` nicht gegen das vollständige Zurückspielen eines älteren Block-Device-Images, weil dabei auch `store.sb` und `erased_through` zurückfallen (`F-16`).

  

**Alternativen & Kosten.** **Alternative A (Gewählt —** **`D-NEU-12`** **Teil 2)** kombiniert zwei Mechanismen: Erstens speichert `store.sb` (Offset 192..208, unter `H` und `M`) `last_host_fingerprint = BLAKE3-128("CTX-HOST-FP-V9" ‖ boot_id ‖ machine_id_or_zero ‖ vmgenid_or_zero ‖ statfs_fsid)`. Beim `open()` wird `boot_epoch` **immer** erhöht, wenn sich `boot_id` oder `last_host_fingerprint` (erfasst VMGenID seit Linux 5.18 ACPI / 6.10 DeviceTree, Klon auf neues FS/Host) geändert hat, wenn `clean_state == 0` gilt oder wenn `current_boottime_ns <= last_ckpt_boottime_ns` ist; bei geändertem Host-Fingerprint wird `OpenReport.clone_or_move_detected = true` gesetzt (in `Regulated` optional fail-closed über `ClonePolicy::Reject`). Zweitens ergänzt `contextra-crypto` (Ring 0, 0 neue Mandatory-Deps in Ring 1) den optionalen Trait `MonotonicRollbackAnchor` (`Tpm2NvCounter` mit `TPM_NT=1` via `/dev/tpmrm0` bzw. Jetson Orin OP-TEE `tpm_ftpm_tee`, `EmmcRpmbAnchor` über OP-TEE oder `ExternalAnchor`), gespiegelt in `store.sb.hw_rollback_counter` (Offset 184..192). Zum Schutz vor NV-Flash-Verschleiß wird der Hardware-Zähler **nie je Commit** inkrementiert, sondern nur bei `execute_erase`, KEK-Epochen-Rotation und Checkpoint-Abschluss. Bei `open()` gilt mit `HW_ROLLBACK_ANCHOR`: `sb.hw_rollback_counter >= anchor.read_counter() - 1` (Toleranz von genau 1 ausschließlich für den Absturz zwischen `increment_counter()` und `fdatasync(store.sb)`, beim `open()` sofort nachgezogen); jeder ältere Stand scheitert fail-closed mit `StoreError::RollbackDetected`. Kosten: +180 LoC, 0 WA, 0 ms im Commit-Pfad, +5–25 ms nur bei `erase`/Anchor-Checkpoint. Alternative B (TPM/RPMB-Inkrement je Commit) verschleißt den TPM-NV-Speicher binnen Stunden und zerstört den Durchsatz.

  

**Entscheidung, Regel & Kippbedingung.** Alternative A schließt sowohl die VM-Klon-Zeit-/Subkey-Lücke als auch Block-Image-Rollbacks auf `Regulated`-Hardware ohne NV-Wear-Out. **Kippbedingung:** Fehlt auf einem Zielgerät ein Hardware-Zähler, dokumentieren `DeletionProofV4.hardware_root_backed = false` und `OpenReport.rollback_anchor_active = false` dies ehrlich, und `Regulated` verlangt explizites `allow_software_only_rollback_guard`.

  

**Neue Invariante (****`INV-ROLLBACK-1`****).** `boot_epoch` steigt bei jedem `boot_id`-, `last_host_fingerprint`- (VMGenID/FS-UUID), Crash- oder `CLOCK_BOOTTIME`-Rücksprung streng monoton; bei aktivem `HW_ROLLBACK_ANCHOR` wird jeder Datenträgerstand hinter dem Hardware-Zähler fail-closed mit `RollbackDetected` abgelehnt.

  

**Adversarielle Gegenprüfung.**

  

1. _Firecracker-VM-Snapshot wird in zwei Klone wiederhergestellt (__`boot_id`_ _identisch,_ _`VMGenID`_ _neu):_ `last_host_fingerprint` weicht ab → `boot_epoch += 1` (neue AEAD-Subkeys), `clone_or_move_detected = true`. Bestanden.
    
2. _3 Tage altes Block-Image nach DSGVO-Löschung zurückgespielt (__`sb.hw_rollback_counter = 10`__, TPM2-NV-Counter =_ _`13`__):_ `10 < 13 - 1` → sofort `Err(StoreError::RollbackDetected)`. Bestanden.
    
3. _Stromausfall exakt zwischen_ _`anchor.increment()`_ _(__`12 → 13`__) und_ _`fdatasync(store.sb)`_ _(Platte hat_ _`12`__):_ Toleranz `-1` greift genau einmal; `open()` zieht `sb.hw_rollback_counter` per `fdatasync(store.sb)` auf `13` nach, bevor Writes angenommen werden. Bestanden.
    

**Verifikation & Gate.** Erweitertes `rt07_wall_clock_jumps_and_vm_clone` und `rt14_backup_and_hw_rollback_veto` (mit `SimRollbackAnchor` + `VmSnapshotClone`); Orakel: Disk-Image-Rollback liefert `RollbackDetected`; Crash zwischen `increment` und `fdatasync(store.sb)` heilt ohne Verlust. Hardware-Probe auf R0/R2 (L8); **Gate A-7 / G2**.

  

---

## L4 — Einsatzbereite Patches für `docs/Contextra-Store_Format_9S.md`

Alle Patches sind streng nach Abschnittsnummer sortiert, enthalten vollständige Tabellen und Byte-Layouts ohne Platzhalter und verwenden die exakte Terminologie von 9S. Rust-Signaturen in `PATCH 9S-10` sind ausdrücklich als **nicht kompiliert** markiert.

  

---

### PATCH 9S-01 — §5.2 — REPLACE

Befunde: `N-01`, `N-02`, `F-12`, `F-14`, `F-15` · Entscheidung: neu: `D-NEU-8`, `D-NEU-9`, `D-NEU-11`, `D-NEU-12` · Evidenzklasse: Soll

Begründung: Aktualisiert den Modulbaum auf die geordnete `PointerTable` (`SmallKey`), bereichs-partitionierte Basis-`KeyRunShard`s, den 0-Write-Wear-Scrubber und die vollständige Errno-/Recovery-Logik (+1.330 Prod-LoC, gesamt 14.780 im Korridor 13.400–16.200; Welle 1 allein 7.650 ≤ 9.000 Stop-Loss).

  

### 5.2 Modulbaum und Zeilenbudget (`crates/contextra-store/src/`)

|****Datei (intern** **`mod`****, flache Re-Exports in** **`lib.rs`****)****|****Welle****|****Ziel-LoC** **`[H]`****|****Verantwortung****|
|---|---|---|---|
|`lib.rs`|W1|180|`#![forbid(unsafe_code)]`, Zero-Panic-Lints, kanonische `pub use`-Oberfläche|
|`error.rs`|W0|410|`StoreError`, `CommitRefused`, `RejectReason`, `CodecError`, `DegradedCause`, `ErrorSeverity`, `From<StoreError>`|
|`profile.rs`|W0|430|Versiegelter `Profile`-Trait (`Micro`/`Edge`/`Standard`/`Regulated`), `ProfileLimits` (inkl. `MAX_LIVE_KEYS`, Shard-/TLV-Kappen, Scrub-Intervall), `StoreConfig<P>`|
|`sync.rs`|W0|310|3-Backend-Fassade (`std`/`loom`/`shuttle` + `compile_error!`), `ViewCell<T>`, `RankedMutex`, `LockScope`|
|`vfs.rs`|W0|640|`StoreEnv`, `RealFs9` (`O_DIRECT` + `STATX_DIOALIGN`, nie `O_DIRECT\|O_CREAT`, `RWF_DSYNC`, `RWF_DONTCACHE`, `RWF_ATOMIC`, `FALLOC_FL_WRITE_ZEROES`, `create_dir_durable`), `FileLease`, `reserved_emergency_fd`|
|`codec.rs`|W0|1.480|Panik-/allokationsfreie LE-Codecs: `store.sb` (inkl. `min_reader_format`, `hw_rollback_counter`, `last_host_fingerprint`, Scrub-Zähler), `CTXSG009`, `CFR9` (mit `writer_id`/`writer_epoch`/`writer_seq`), 104-B-Record (`key_box` + CMT-4 + `store_id`-only `X`), `KeyRunShard`, `CTXCK009`|
|`log.rs`|W1|1.020|Aktiver Log-Segment-Schreiber, zweistufige Header-Aktivierung (`Header + fdatasync` vor erster Gruppe), 4-KiB-Gruppen-Padding, Pre-Warming, `BLAKE3-128`-Kette `K` über `(rec_seq_i ‖ X_i)`, Rotation|
|`commit.rs`|W1|1.410|`ctx-commit`-Thread, 4 `Lane`s (`P0..P3`), adaptives Group-Commit, Writer-Wasserstand-Idempotenz (`WriterIdempotencyTable` + `batch_hash`), `KeyVersion`-OCC, Admission-Control (`KeyspaceFull`/`PointerTableFull`), `CommitTicket`, `SeqWaiter`, `LatestValue`|
|`index.rs`|W1|1.560|Strukturteilende `PointerTable` (kopierpfad-B-Baum, Fanout 32, kanonische PII-freie Struktur-Schlüssel `SmallKey ≤ 128 B`), `PointerEntry` (48 B), `KeyRunSet` (bereichs-partitionierte Basis-Shards `base_shards: Vec<KeyRunShard>` `≤ MAX_FILE_BYTES` + ≤ 4 Deltas, Store-DEK-AEAD, Präfix + Fence), `SegmentMap`, leihender `ScanCursor<'s>` (Key-Only & QD4-Prefetch), `LogScan<'s>`|
|`view.rs`|W1|740|`StoreView`, `Snapshot<'s, P>` (30-s-Lease + deterministische Revocation), `PinRegistry` (gedeckelt), `RetentionPin`-Index, `RecordRef`|
|`publish.rs`|W1|920|`StagedFile`, `DurableFileWitness` (`INV-PUB-1`), Checkpoint-Builder/Reader (mit TLV-Kappen), Ping-Pong-`store.sb` (ohne stillen Fallback bei validem Slot), `PublishedCheckpoint`, `MonotonicRollbackAnchor`-Anbindung|
|`recovery.rs`|W1|1.120|`open()`, lückenlose Log-Ende-Regel (inkl. Recovery-`X`-Neuberechnung, 4-Bedingungen-Torn-Header-Beweis, sofortiges `ftruncate(o) + fsync`), paralleles `ComputePool`-Replay, striktes `O_DIRECT`-`reload_cold()`, `last_host_fingerprint`-Prüfung, `prepare_shutdown()`, `inspect_store_readonly()`|
|`budget.rs`|W2|820|`BudgetLedger` + `Reservation<'_>` (inkl. gepinnter `PtNode`-Abrechnung), `AlignedPool`, `IoRateLimit`, `PressureState`, `EraseReserve` (`INV-ENOSPC-1`), `TbwTracker`|
|`cache.rs`|W2|640|Übernommenes `S3FifoCacheBackend` (128-B-`CachePadded`, `DetMap`/`XXH3-64`), `O_DIRECT`, QD4-Prefetch, > 64-KiB-Bypass|
|`erase.rs`|W2|1.480|Übernommenes `StoreGate`/`EraseFilter` + FADE-Umlagerung (Hot/Cold Art 1→2, `key_box`-Schlüsselupdate ohne `Subject-DEK`, fail-closed bei korrupter Quelle), 2 Checkpoints, `FileLease`-Haltepflicht vor `Purged`, 2-Stufen-`verify-erased`, `subjects.kdb`-Altslot-Recovery, 0-Wear-Hintergrund-Scrubber (`INV-SCRUB-1`)|
|`backup.rs`|W2|440|`BackupSource`-Implementierung (Checkpoint-Pin, Dateiliste + Digests, `erased_through` + `E-9`-Restore-Sperre)|
|`index_cache.rs`|W3|480|`IndexCache`-Port (`Kind 4`, Multi-Collection-Bündelung, `covered_seq`, `fingerprint`, Degrade + Rebuild)|
|`store.rs`|W1/3|700|`Store<P>`, `StoreInner`, `DynStore`, `DynSnapshot`, `Health`, `OpenReport`, `ShutdownReport`, `StoreStats`, `TypedStore`|
|**Gesamt**|—|**14.780**|**Zielkorridor 13.400–16.200 Prod-LoC** (W0: 3.270, W1 inkl. `store.rs`: 7.650 [≤ 9.000 Stop-Loss], W2: 3.380 [~1.400 übernommen], W3: 480; Migrations-CLI liegt außerhalb des Kerns in `contextra-cli` / Ring 4)|

---

### PATCH 9S-02 — §5.4 — REPLACE

Befunde: `H-04`, `N-05`, `N-12` · Entscheidung: neu: `D-NEU-6` · Evidenzklasse: Soll

Begründung: Vereinheitlicht den Dateinamen `.dirlock` (beseitigt Widerspruch zu `LOCK` in SPEC §5.3) und legt die verbindliche Erstanlage- und Verzeichnis-`fsync`-Kette inkl. Elternverzeichnis von `data_dir` und `keys/` fest.

  

### 5.4 Dateiliste im `data_dir` (5 Dateiarten statt 11 in Format 8) und Erstanlage-Kette

|****Datei / Verzeichnis****|****Größe / Namensschema****|****Eigentümer****|****Integrität & Sync-Regel****|
|---|---|---|---|
|`.dirlock`|0 B|`open()` / `close(self)`|Exklusives `File::try_lock()` (`flock(2)` in Rust 1.89), unmittelbar nach Verzeichnisanlage in `open()`, bleibt beim `Drop` bestehen (verhindert Inode-Race). Einheitlicher Dateiname in 9S und SPEC (kein `LOCK`).|
|`store.sb`|Exakt **8.192 B** (2 × 4.096 B)|`ctx-maint` (`RANK_PUBLISH`) / `open()`|Gepuffert vorab angelegt + `fsync` + `sync_dir`; schreibt nur inaktiven Slot (`gen & 1`), `fdatasync` (+ optional `RWF_ATOMIC` ab Linux 6.13 mit HW-AWUPF); `BLAKE3-256` `H` + keyed `M`.|
|`ckpt-{id:016x}.cckp`|Variabel (`≤ MAX_FILE_BYTES`)|`ctx-maint`|Einmalige 64-Bit-Hex-ID, `fsync` + `sync_dir` → `DurableFileWitness` vor Superblock-Switch; `BLAKE3-256` `D` im Superblock gespiegelt.|
|`log-{id:016x}.cseg` (Art 1/2)<br><br>`idx-{id:016x}.cseg` (Art 3/4)|`Kind 1/2/3/4` (`≤ MAX_FILE_BYTES`)|`ctx-commit` (`Kind 1`) / `ctx-maint` (`Kind 2..4`)|Feste 25-Zeichen-Dateinamen (nie `ENAMETOOLONG`). Zwei Präfixe trennen Wahrheit (`log-`) von ableitbaren Strukturen (`idx-`) ohne Öffnen jeder Datei (Clean-Open `≤ 15 ms`). `kind` im Kopf bleibt die verbindliche Prüfung (fail-closed bei Präfix-/`kind`-Widerspruch). Neue Dateien entstehen stets gepuffert (`fsync` + `sync_dir`) vor jeder `O_DIRECT`-Nutzung (`INV-LOG-1`, `INV-LOG-5`).|
|`RESERVE`|`16 / 64 / 192 MiB` (`INV-ENOSPC-1`)|`budget.rs`|Beim Öffnen per `fallocate(0)` (< 5 ms) + `fsync` + `sync_dir`; nur bei `ENOSPC`/`EDQUOT` (`ReadOnlyDegraded`) für Löschung freigegeben.|
|`keys/keys.hdr`, `keys/subjects.kdb`|`0600`, idealerweise externes Volume / TPM2-NV / KMS|`contextra-crypto` (`RANK_KEYS`)|`keys.hdr` (Argon2id + Store-DEK + Offline-Recovery), `subjects.kdb` (2-Slot-Ping-Pong unter Epochen-KEK, 3-Phasen-Rotation mit `open()`-Nachlauf für Altslot-Löschung); niemals im Daten-Log oder Checkpoint.|

**Verbindliche Erstanlage-Kette (****`INV-PUB-3`****):** Vor der ersten Commit-Bestätigung eines neu angelegten Stores gilt strikt: (1) jedes neu angelegte Zwischenverzeichnis von oben nach unten `create_dir` → `sync_dir(parent)`; (2) `create_dir(data_dir)` → `sync_dir(parent(data_dir))` (scheitert `sync_dir(parent)` nur mit `EACCES`/`EROFS` auf einem schreibgeschützten Root-Mount, wird `OpenReport.parent_dir_synced = false` gemeldet; jeder andere Fehler bricht fail-closed ab); (3) `.dirlock` anlegen + `flock` + `sync_dir(data_dir)`; (4) bei Verschlüsselung `create_dir(keys/)` → `sync_dir(data_dir)` → `keys.hdr` + `subjects.kdb` schreiben + `fsync` + `sync_dir(keys/)`; (5) initialen `ckpt-0000000000000000.cckp` schreiben + `fsync` + `sync_dir(data_dir)`; (6) `store.sb` (8.192 B, Slot 0 Gen 0 und Slot 1 Gen 1) schreiben + `fsync` + `sync_dir(data_dir)`; (7) `RESERVE` per `fallocate(0)` + `fsync` + `sync_dir(data_dir)`. Erst danach gibt `Store::open()` ein Handle zurück.

  

---

### PATCH 9S-03 — §6.3 — REPLACE

Befunde: `F-10`, `F-11`, `F-12`, `F-13`, `F-14`, `F-15`, `F-16`, `H-02`, `H-03`, `H-04`, `H-05`, `N-01`–`N-07`, `N-12` · Entscheidung: neu: `D-NEU-1`–`D-NEU-12` · Evidenzklasse: Soll

Begründung: Ergänzt die neuen Typen (`WriterId`, `DegradedCause`, `RollbackAnchorKind`), die 11 neuen Invarianten und alle kanonischen Konstanten (inkl. `MAX_LOCKED_VAULT_BYTES` in `-types` nach `R-14`).

  

### 6.3 Typregister, Invarianten, Konstanten und Fehler-Hierarchie

Alle reservierten Null-IDs werden durch `NonZeroU64`/`NonZeroU32`-Newtypes zur Compile-Zeit ausgeschlossen (`D-94`, kein `u64::MAX`-Sentinel).

  

|****Typ (****`contextra-types`****, Ring 0)****|****Repräsentation & Größe****|****Erzwungene Invariante & Einheit****|
|---|---|---|
|`EntityId`|`struct EntityId(NonZeroU64)` — 8 B (`Option` = 8 B)|`get() >= 1`; `try_new(0) -> Err(InvalidInput)` (`B-57`, P20).|
|`SubjectId`|`struct SubjectId(NonZeroU64)` — 8 B (`Option` = 8 B)|Streng monotone Betroffenen-ID (`>= 1`, nie wiederverwendet `INV-ID-1`); `None` = kein Personenbezug.|
|`SegmentId`|`struct SegmentId(NonZeroU64)` — 8 B|Einmalige Segment-ID (`>= 1`, `log-{id:016x}.cseg` bzw. `idx-{id:016x}.cseg`, `INV-ID-1`).|
|`WriterId`|`struct WriterId(NonZeroU64)` — 8 B (`Option` = 8 B)|Eindeutige Schreiber-ID für raten- und zeitunabhängige Idempotenz (`INV-IDEM-2`, `D-NEU-7`).|
|`KeyVersion`|`struct KeyVersion(NonZeroU64)` — 8 B|Monotone Version je Schlüssel (`>= 1`, +1 je Put/Delete) für Dokument-OCC.|
|`RegisterId`|`struct RegisterId(NonZeroU64)` — 8 B|Kennung eines Latest-Value-Registers (`>= 1`).|
|`SourceId`|`struct SourceId(NonZeroU32)` — 4 B|Quellen-ID (`>= 1`) für `erase_source` (`D-188`).|
|`DekId`|`struct DekId(NonZeroU32)` — 4 B (`Option` = 4 B)|Schlüssel-ID in `keys/subjects.kdb` (`None` = Store-DEK, `Some` = Subject-/Doc-/Hold-DEK, `INV-ID-1`).|
|`ByteLen`|`struct ByteLen(u32)` — 4 B|Geprüfte Record-Länge in Bytes (`<= MAX_RECORD_BYTES` des Profils).|
|`Lsn`|`struct Lsn { segment_id: SegmentId, offset_div8: u32, len: ByteLen }` — 16 B|8-B-ausgerichteter physischer Record-Zeiger (adressiert bis 32 GiB je Segment).|
|`DeploymentProfile`|`enum { Micro = 1, Edge = 2, Standard = 3, Regulated = 4 }` — 1 B|Persistierung stets über explizites `ProfileId`, nie `as u32` (`SPEC §5.9`).|
|`WallTrust`|`enum { Untrusted = 0, Rtc = 1, Synced = 2 }` — 1 B|Wanduhr-Vertrauensgrad (`D-203`, `D-207`).|
|`RetentionClass`|`enum { StandardPii = 0, StatutoryLog = 1, LegalHold = 2, Ephemeral = 3 }` — 1 B|EU-Aufbewahrungsklasse im 104-B-Record-Kopf (`SPEC §9.2`).|
|`EraseStage`|`enum { Retired = 0, Gated = 1, CryptoErased = 2, Purged = 3, Restricted = 4 }` — 1 B|Vollständige 5-stufige Löschsemantik (`SPEC §9.2`).|
|`DegradedCause`|`enum { NoSpace = 1, QuotaExceeded = 2, ReadOnlyFilesystem = 3 }` — 1 B|Unterscheidet `ENOSPC`/`EDQUOT` (Löschen weiter möglich) von `EROFS` (auch Löschen gesperrt, `D-NEU-10`).|
|`RollbackAnchorKind`|`enum { None = 0, Tpm2NvCounter = 1, EmmcRpmb = 2, ExternalAnchor = 3 }` — 1 B|Kennzeichnet den optionalen externen Hardware-Rollback-Anker (`D-NEU-12`).|

**Zusätzliche normative Invarianten (Format 9S, neben unveränderten** **`INV-LOG-1..3`****,** **`INV-PUB-1/2`****,** **`INV-RECOVER-1/2`****,** **`INV-DELETE-1..5`****,** **`INV-ENOSPC-1`****,** **`INV-IDEM-1`****,** **`INV-VIEW-2`****):**

  

- **`INV-LOG-4`** **(****`D-NEU-1`****,** **`D-NEU-3`****):** `XXH3-64` (`X`) nutzt den rein `store_id`-abhängigen Seed und nullt `commit_seq`/`X`/`M_rec` im Prüfsummen-Input; `K` bindet `(rec_seq_i ‖ X_i)` je Record; Recovery berechnet `X` über alle Rumpfbytes jedes Records neu, bevor ein Frame akzeptiert wird.
    
- **`INV-LOG-5`** **(****`D-NEU-2`****):** Kein Commit-Frame wird in ein Log-Segment geschrieben, bevor dessen 4-KiB-`SegmentHeader` per `fdatasync` gesichert ist; ein beweisbar unbestätigter Torn-Activation-Header wird entfernt, seine `SegmentId` niemals wiederverwendet.
    
- **`INV-PUB-3`** **(****`D-NEU-6`****):** Jedes neu angelegte Verzeichnis bis einschließlich des Elternverzeichnisses von `data_dir` wird vor erster Bestätigung per `sync_dir` gesichert; ein kryptografisch valider neuerer Superblock-Slot fällt bei defektem oder fehlendem Checkpoint niemals still auf den älteren Slot zurück.
    
- **`INV-RECOVER-3`** **(****`D-NEU-5`****):** `reload_cold()` nach einem Sync-Fehler liest das Log-Ende strikt über verifiziertes, nicht auf gepuffertes I/O zurückfallendes `O_DIRECT`; fehlt diese Garantie, bleibt der Store fail-closed im Zustand `Poisoned`.
    
- **`INV-DELETE-6`** **(****`D-NEU-4`****,** **`D-NEU-10`****):** Nie bestätigte Bytes hinter einem erkannten Log-Abriss werden beim Öffnen per `ftruncate(o) + fsync` aus der aktiven Datei entfernt und das Segment unter `INV-DELETE-5` fristgebunden umgelagert; `Purged` wird erst nach vollständiger Freigabe aller offenen Alt-FDs (`FileLease`) und abgeschlossenem `subjects.kdb`-Altslot-Überschreiben gemeldet.
    
- **`INV-IDEM-2`** **(****`D-NEU-7`****, Zusage-Erweiterung zu** **`INV-IDEM-1`****):** Jeder registrierte Writer `(writer_id, writer_epoch)` besitzt einen persistenten, raten- und zeitunabhängigen Sequenz-Wasserstand samt `last_batch_hash`; Wiederholungen der letzten Sequenz mit gleichem Inhalt werden unabhängig von Zwischenlast oder Neustart dedupliziert, abweichende Inhalte oder veraltete Epochen fail-closed abgelehnt.
    
- **`INV-KEY-1`** **(****`D-NEU-8`****):** Schlüssel im Index sind kanonische, PII-freie Struktur-Schlüssel (`≤ MAX_KEY_BYTES = 128 B`) in lexikografischer Byte-Ordnung; at-rest sind alle `KeyRun`-Blöcke und Record-`key_box`-Bereiche bei Verschlüsselung unter dem `Store-DEK` AEAD-geschützt.
    
- **`INV-CAP-1`** **(****`D-NEU-9`****):** Jede im RAM oder Checkpoint wachsende Struktur (`MAX_LIVE_KEYS`, `KEYRUN_MAX_BASE_SHARDS`, `POINTER_TABLE_HARD_CAP` inkl. gepinnter Pfadkopien, Snapshots, Writer, Register, Retention-Pins, Boot-Epochen, Löschjobs, ApplyQueue) hat eine harte Profil-Obergrenze und lehnt Überschreitungen vor Disk-I/O typisiert ab.
    
- **`INV-SCRUB-1`** **(****`D-NEU-11`****):** Versiegelte Segmente werden zyklisch ohne Flash-Schreibverschleiß per `O_DIRECT` + `RWF_DONTCACHE` geprüft; defekte ableitbare Schichten (`Kind 3/4`) heilen selbst aus dem Log, defekte Wahrheitssegmente (`Kind 1/2`) werden persistent markiert und in FADE/`verify-erased` fail-closed behandelt.
    
- **`INV-MIG-1`** **(****`D-NEU-12`****):** Formatmigrationen erfolgen ausschließlich Side-by-Side ohne Veränderung der Quelle; `min_reader_format` und `incompat_flags` verhindern Downgrades fail-closed.
    
- **`INV-ROLLBACK-1`** **(****`D-NEU-12`****):** `boot_epoch` steigt bei jedem `boot_id`-, `last_host_fingerprint`- (VMGenID/FS-UUID), Crash- oder `CLOCK_BOOTTIME`-Rücksprung streng monoton; bei aktivem `HW_ROLLBACK_ANCHOR` scheitern zurückgespielte Datenträgerstände fail-closed mit `RollbackDetected`.
    

**Kanonische Konstanten (****`contextra-types`****,** **`R-14`** **— einzige Definition):** `STORE_FORMAT_V9: u32 = 9 [F]`, `IO_ALIGN: usize = 4_096 [F]`, `MAX_KEY_BYTES: usize = 128 [F]`, `INLINE_VALUE_MAX: usize = 128 [P]` (Kalibrierziel: 200-B-WA auf R0/R2), `SNAPSHOT_LEASE_SECS: u64 = 30 [P]` (Kalibrierziel: L2-Deliberation auf R1/R2), `GROUP_WINDOW_US_MAX: u64 = 250 [P]` (Kalibrierziel: `EXP-2` auf R0/R1/R2), `GROUP_MAX_ITEMS: usize = 16 [P]` (`EXP-2`), `RELOCATE_DEAD_RATIO_BPS: u16 = 5_000 [P]` (Kalibrierziel: Space-Amp `≤ 2,0×` in `EXP-1` auf R0/R2), `KEYRUN_MAX_DELTAS: usize = 4 [F]`, `KEYRUN_MAX_BASE_SHARDS_MICRO / EDGE / BASE: usize = 6 / 10 / 16 [F]`, `MAX_LIVE_KEYS_MICRO / EDGE / BASE: u64 = 250_000 / 1_500_000 / 10_000_000 [P]` (Kalibrierziel: `M4`/`EXP-9` auf R0/R2/R1), `MAX_WRITERS_MICRO / EDGE / BASE: usize = 256 / 1_024 / 4_096 [P]` (`M4`), `MAX_ACTIVE_SNAPSHOTS_MICRO / EDGE / BASE: u32 = 16 / 64 / 256 [P]` (`M4`), `PT_FANOUT: usize = 32 [P]` (`M3`), `PT_ENTRY_BYTES: usize = 48 [F]`, `KEYRUN_RESTART_INTERVAL: usize = 16 [P]` (`M3`), `SCRUB_INTERVAL_DAYS_MICRO / EDGE / BASE / REGULATED: u32 = 30 / 14 / 14 / 7 [P]` (`EXP-8` auf R0/R2), `SCRUB_RATE_MIB_S_MICRO / EDGE / BASE / REGULATED: u32 = 2 / 8 / 32 / 16 [P]` (`EXP-8` auf R0/R2), `PURGE_DEADLINE_HOURS_REGULATED / BASE: u32 = 24 / 168 [P]` (`AB-6`), `OFFLINE_PII_GRACE_DAYS_REGULATED / BASE: u8 = 0 / 7 [F]`, `MAX_LOCKED_VAULT_BYTES: usize = 524_288 [F]` _(kanonisch in_ _`contextra-types`__, von_ _`contextra-sys`_ _re-exportiert)_, `MAX_EINTR_RETRIES: u32 = 16 [F]`.

  

**Fehler-Hierarchie &** **`size_of <= 24`** **(****`R-6`****):** Bestehende `ContextraError`-Varianten bleiben unverändert; am Ende wird `ErasureIo { stage: ErasureIoStage, os_errno: Option<i32> }` angehängt (`size_of <= 24` bleibt gewahrt). `StoreError` ergänzt `ReadOnlyFilesystem`, `FdExhausted`, `SnapshotLimitReached { max: u32 }`, `ColdReloadRequiresDirectIo { fs_class: FsClass }`, `MissingCheckpoint { ckpt_id: u64 }`, `RollbackDetected { on_disk: u64, anchor: u64 }`, `EraseBlockedByLeakedSnapshot { active_leases: u32 }` sowie in `CommitRefused`: `KeyspaceFull`, `PointerTableFull`, `WriterTableFull`, `CheckpointBudgetExceeded`, `KeyTooLarge`, `ReadOnlyDegraded { cause: DegradedCause }`.

  

---

### PATCH 9S-04 — §6.5 — REPLACE

Befunde: `F-10`, `F-13`, `F-14`, `F-15`, `F-16`, `H-05`, `N-01`, `N-02`, `N-03`, `N-07`, `N-11`, `N-12` · Entscheidung: neu: `D-NEU-1`, `D-NEU-3`, `D-NEU-7`, `D-NEU-8`, `D-NEU-9`, `D-NEU-11`, `D-NEU-12` · Evidenzklasse: Soll

Begründung: Revidiert alle Byte-Layouts vor Welle 0 ohne Vergrößerung von Superblock (4.096 B), SegmentHeader (4.096 B), FrameHeader (64 B) oder RecordHeader (104 B), schließt `N-02`/`N-03`/`F-10`/`F-13`/`F-14`/`F-15`/`F-16`/`H-05` und definiert alle Auswirkungen auf Golden-Fixtures.

  

### 6.5 Byte-Formate (Format 9S — revidiert) und Delta zu `D-207 §3.6`

Alle Ganzzahlen sind **Little Endian**; alle reservierten Bytes sind zwingend `0x00` (`CodecError::NonZeroReserved`). Kein Dekoder alloziert Puffer aufgrund ungeprüfter Längenfelder vor Grenzen- und Prüfsummenvalidierung (`R-1`). Alle Feld-Offsets sind lückenlos und natürlich auf 2-B-, 4-B-, 8-B- bzw. 4-KiB-Grenzen ausgerichtet.

  

#### Superblock `store.sb` (8.192 B = 2 × 4.096 B, Slot = `generation & 1`)

|****Offset****|****Länge****|****Feld****|****Typ****|****Schutz****|****Semantik & Parser-Regel****|
|---|---|---|---|---|---|
|0|8|`magic`|`[u8; 8]`|H, M|`b"CTXSB009"`|
|8|4|`format_version`|`u32`|H, M|`9` (sonst `UnsupportedStoreVersion`)|
|12|4|`profile_id`|`u32`|H, M|`1=Micro, 2=Edge, 3=Standard, 4=Regulated` über explizites `ProfileId` (nie `as u32`). `0` oder `>= 5` → `CodecError::UnsupportedProfile`.|
|16|8|`generation`|`u64`|H, M|Strikt monoton; `(generation & 1) == slot_idx`|
|24|16|`store_id`|`[u8; 16]`|H, M|Einmalige Zufalls-ID beim Anlegen (`RT-04`)|
|40|4|`incompat_flags`|`u32`|H, M|Bit 0 `ENCRYPTED`, Bit 1 `SUBJECT_DEK`, Bit 2 `INLINE_VALUES`, Bit 3 `WRITER_IDEM`, Bit 4 `ORDERED_KEYRUN`, Bit 5 `HW_ROLLBACK_ANCHOR`; unbekanntes Bit → `UnsupportedStoreVersion`|
|44|4|`compat_flags`|`u32`|H, M|Bit 0 `SCRUB_ENABLED`, Bit 1 `CLONE_GUARD_VMGENID`; unbekannte Bits ignoriert|
|48|8|`ckpt_id`|`u64`|H, M|Aktive Datei `ckpt-{ckpt_id:016x}.cckp`|
|56|8|`ckpt_seq`|`u64`|H, M|`CommitSeq` des Checkpoints|
|64|32|`ckpt_blake3`|`[u8; 32]`|H, M|`BLAKE3-256` über `ckpt` (`0..ckpt_len - 32`)|
|96|8|`ckpt_len`|`u64`|H, M|Exakte Byte-Länge des Checkpoints (`<= MAX_FILE_BYTES`)|
|104|8|`boot_epoch`|`u64`|H, M|Monotoner Zähler über `boot_id`-/Host-Fingerprint-/Crash-/Uhr-Rücksprünge (`INV-ROLLBACK-1`)|
|112|16|`last_boot_id`|`[u8; 16]`|H, M|`/proc/sys/kernel/random/boot_id`|
|128|8|`epoch_kek_id`|`u64`|H, M|Aktive KEK-Epoche (`keys/subjects.kdb`)|
|136|8|`erased_through`|`u64`|H, M|Höchste vollständig physisch bereinigte `CommitSeq`|
|144|1|`clean_state`|`u8`|H, M|`0 = Running`, `1 = CleanClosed`|
|145|1|`min_reader_format`|`u8`|H, M|`9`; lehnt ältere Binaries fail-closed ab (`INV-MIG-1`, `F-15`)|
|146|1|`rollback_anchor_kind`|`u8`|H, M|`0=None, 1=Tpm2NvCounter, 2=EmmcRpmb, 3=ExternalAnchor` (`F-16`)|
|147|5|`reserved_0`|`[u8; 5]`|H, M|Zwingend `0x00`|
|152|8|`log_end_seg`|`u64`|H, M|Letztes Log-Segment bei `clean_state == 1`|
|160|8|`log_end_off`|`u64`|H, M|4-KiB-ausgerichtetes Log-Ende bei `clean_state == 1`|
|168|16|`log_end_chain`|`[u8; 16]`|H, M|Kettenwert `K` am sauberen Ende|
|184|8|`hw_rollback_counter`|`u64`|H, M|Gespiegelter Hardware-Zählerstand (`0` bei `rollback_anchor_kind == 0`, `F-16`)|
|192|16|`last_host_fingerprint`|`[u8; 16]`|H, M|`BLAKE3-128("CTX-HOST-FP-V9" ‖ boot_id ‖ machine_id ‖ vmgenid ‖ statfs_fsid)` (`H-05`, `N-11`)|
|208|8|`last_scrub_epoch_s`|`u64`|H, M|Akkumulierte Boot-Sekunden des letzten vollständigen Scrubs (`F-14`)|
|216|8|`scrub_corrupt_count`|`u64`|H, M|Persistente Anzahl unreparierter korrupter Wahrheitssegmente (`F-14`)|
|224|32|`mac_m`|`[u8; 32]`|H|**M:** `BLAKE3-keyed("CTX-SB-MAC-V9", Store-DEK)` über `0..224` (unverschlüsselt `0x00`); `H` gültig + `M` falsch → `InvalidKey`|
|256|3.808|`reserved_1`|`[u8; 3808]`|H|Zwingend `0x00`|
|4.064|32|`hash_h`|`[u8; 32]`|–|**H:** `BLAKE3-256` über `0..4064`|

#### Segmentkopf `log-/idx-{id:016x}.cseg` (4.096 B, Seite 0) & Frame `CFR9` (`64 + n + 16` B)

|****Datei / Struktur****|****Offset****|****Länge****|****Feld****|****Schutz****|****Semantik****|
|---|---|---|---|---|---|
|**SegmentHeader** (`4.096 B`)|0 / 8 / 12 / 14|8 / 4 / 2 / 2|`magic` / `format` / `kind` / `flags`|H|`b"CTXSG009"`, `9`, `kind` (`1=Log`, `2=Reloc`, `3=KeyRun`, `4=IndexCache`), `flags` (Bit 0 `SEALED` [nur für Art 2/3/4, nie In-Place-Overwrite auf Art 1], Bit 1 `SUBJECT_CLUSTERED`, Bit 2 `MULTI_COLLECTION_CACHE`, Bit 3 `KEYRUN_BASE_SHARD`)|
|SegmentHeader|16 / 32 / 40 / 48|16 / 8 / 8 / 8|`store_id` / `segment_id` / `first_seq` / `boot_epoch`|H|Fremddatei- & Namensbindung (`RT-04`)|
|SegmentHeader|56 / 72 / 76 / 80 / 96|16 / 4 / 4 / 16 / 8|`prev_seg_chain` / `cipher_id` / `index_kind` / `fingerprint` / `covered_seq`|H|`cipher_id`: `0=Plain`, `1=AES-256-GCM-SIV+CMT4`, `2=reserviert XChaCha20`; `index_kind` (`1..=5`), `fingerprint` & `covered_seq` nur Art 4|
|SegmentHeader|104 / 4.064|3.960 / 32|`reserved` / `hash_h`|H / –|`0x00` bzw. `BLAKE3-256` über `0..4064`; unaktivierte Log-Segmente starten mit `0x00` auf `0..8192`; Aktivierung erfolgt stets mit eigenem `fdatasync` vor dem ersten Frame (`INV-LOG-5`).|
|**Frame** **`CFR9`** (`64+n+16 B`)|0 / 4 / 8 / 16|4 / 4 / 8 / 8|`magic` / `payload_len` / `commit_seq` / `durable_seq`|C, K|`b"CFR9"` (`0x00000000` = unbeschriebenes Ende); `durable_seq` sichert `INV-LOG-2`|
|Frame `CFR9`|24 / 32 / 40 / 44 / 46 / 48 / 56|8 / 8 / 4 / 2 / 2 / 8 / 4|`writer_id` / `writer_seq` / `record_count` / `flags` / `writer_epoch` / `wall_ms` / `res_1`|C, K|`writer_id == 0` = ohne Idempotenz (`writer_seq == 0`, `writer_epoch == 0`); sonst ratenunabhängige Writer-Wasserstand-Idempotenz (`INV-IDEM-2`, `D-NEU-7`). `flags` (Bit 0 `GROUP_START`, Bit 1 `GROUP_END`, Bit 2 `SYSTEM`); `wall_ms: i64` (`i64::MIN` = unbekannt); `res_1 = 0x00`.|
|Frame `CFR9`|60 / 64 / 64+n|4 / `n` / 16|`header_crc32` (**C**) / `records` / `chain_k` (**K**)|K / X+K / –|**C:** `CRC-32 IEEE(frame[0..60] ‖ store_id ‖ seg_id ‖ off)`. **K:** `BLAKE3-128` (keyed mit `Store-DEK` bei `cipher_id != 0`) über `prev_chain ‖ store_id ‖ seg_id ‖ off ‖ frame[0..64] ‖ (rec_seq_1 ‖ X_1) ‖ … ‖ (rec_seq_r ‖ X_r)` — bindet Frame-Kopf, jede `rec_commit_seq_i`, die vorberechneten `X_i` und die physische Adresse `(seg_id, off)` in `O(64 + 16·r)` auf `ctx-commit`. **Verbindliche Recovery-Pflicht (****`INV-LOG-4`****,** **`D-NEU-1`****):** Beim Öffnen **muss** Recovery für jedes Record `i` die Prüfsumme `X_i` über alle Rumpfbytes neu berechnen und gegen das im Header gespeicherte `X_i` (und damit gegen `K`) verifizieren; eine unvollständige Rumpfseite wird damit deterministisch erkannt. Gruppe auf 4 KiB genullt.|

#### Record (104-B-Kopf + getrennte `key_box` + `crypto_hdr` + `body`), `KeyRunShard` (`Kind 3`) & Checkpoint (`CTXCK009`)

|****Offset****|****Länge****|****Feld (Record)****|****Schutz****|****Semantik & Verschlüsselung (****`key_box`** **+** **`CMT-4`****)****|
|---|---|---|---|---|
|0 / 4 / 5 / 6|4 / 1 / 1 / 2|`total_len` / `kind` / `flags` / `key_len`|A, X|`total_len % 8 == 0`; `kind` `1..=9`; `flags` Bit 0 `ENCRYPTED`, Bit 1 `RETENTION_PINNED`, Bit 2 `KEY_SEPARATE_AEAD` (`1` bei `ENCRYPTED=1 && dek_id != 0`, optional `0` bei `dek_id == 0`); `key_len <= MAX_KEY_BYTES (128)` (`INV-KEY-1`)|
|8 / 16 / 20 / 24|8 / 4 / 4 / 8|`commit_seq` / `col_id` / `gen_id` / `subject_id`|K/M_rec (`commit_seq`); A, X (Rest)|**`commit_seq`** **wird sowohl bei** **`AAD`** **als auch bei der Berechnung von** **`X`** **auf** **`0`** **genullt** (`D-NEU-3`) → echte Vorberechnung im Aufrufer-Thread und schlüssellose FADE-Umlagerung; Schutz von `commit_seq` durch `K` (Art 1) und `M_rec` (Art 2). `subject_id == 0` = kein Personenbezug.|
|32 / 36 / 40 / 48|4 / 4 / 8 / 8|`source_id` / `dek_id` / `boot_epoch` / `boottime_ns`|A, X|`dek_id == 0` = Store-DEK; `boot_epoch` einheitlich `u64`|
|56 / 57 / 58 / 64|1 / 1 / 6 / 16|`lane` / `retention_class` / `reserved` / `index_key_hash`|A, X (+ M_rec)|`reserved = 0x00`; `index_key_hash = BLAKE3-128(index_key_mac_key, key)` (schneller Dedup-/Filter-Hash)|
|80 / 88|8 / 16|`checksum_x` (**X**) / `record_mac` (**`M_rec`**)|K / –|**X (****`D-NEU-3`****):** `XXH3-64` mit **segment- und offset-unabhängigem Seed** `u64::from_le_bytes(BLAKE3("CTX-X-SEED-V9" ‖ store_id)[0..8])` über `rec[0..8] ‖ 0u64 (seq=0) ‖ rec[16..80] ‖ 0u64 (X=0) ‖ 0u128 (M_rec=0) ‖ rec[104..total_len]`. Damit 100 % vom Aufrufer-Thread vorberechenbar und über jede FADE-Umlagerung hinweg bitgleich gültig. **`M_rec`****:** `0x00` in Art 1; in Art 2 **immer** adressgebunden — bei `cipher_id != 0` `BLAKE3-128(Store-DEK, store_id ‖ seg_id ‖ off ‖ rec[0..88])`, bei `cipher_id == 0` unkeyed `BLAKE3-128("CTX-MREC-PLAIN-V9" ‖ store_id ‖ seg_id ‖ off ‖ rec[0..88])` (schützt auch unverschlüsselte Art-2-Segmente gegen Fehladressierung).|
|104 / …|variabel|`key_box` (opt.) + `crypto_hdr` (opt.) + `body`|A, X|**Unverschlüsselt (****`ENCRYPTED=0`****):** `key[key_len] ‖ value[val_len] ‖ 8-B-Pad`. **Verschlüsselt (****`ENCRYPTED=1`****,** **`KEY_SEPARATE_AEAD=1`****):** (1) `key_box`: `key_nonce[12] ‖ AES-256-GCM-SIV(Store-DEK, key) ‖ key_tag[16] ‖ 8-B-Pad` (`AAD_key = rec[0..8] ‖ 0u64 ‖ rec[16..80] ‖ store_id ‖ b"KEY"`) — erlaubt FADE das Schlüssel-Update allein mit `Store-DEK`; (2) `crypto_hdr` (48 B: `val_nonce[12] ‖ cmt4[32] ‖ res[4]`) + `AES-256-GCM-SIV(val_record_key, value) ‖ val_tag[16] ‖ 8-B-Pad` (`AAD_val = rec[0..8] ‖ 0u64 ‖ rec[16..80] ‖ store_id ‖ b"VAL"`). Overhead je 1-Record-Frame: `276–283 B` (typisch **280 B** bei 8-B-ausgerichtetem Schlüssel, `+32 B` = `+1,7 %` bei 1.871 B Nutzlast; bei `dek_id == 0` mit `KEY_SEPARATE_AEAD=0` weiterhin 248 B).|

- **`KeyRun`** **/** **`KeyRunShard`** **(****`Kind 3`****,** **`D-NEU-8`****,** **`D-NEU-9`****):** 4-KiB-Header `CTXSG009` → sortierte 4-KiB-Datenblöcke mit echter Präfix-Kompression über **kanonische PII-freie Struktur-Schlüssel** (`shared: u16`, `unshared: u16`, `key_suffix`, `commit_seq: u64` absteigend, `key_version: u64`, `flags: u8` [Bit 0 `TOMBSTONE`, Bit 1 `INLINE` nur bei `subject_id == 0 && len <= 128`, Bit 2 `RETENTION_PINNED`], 16-B-`Lsn` oder Inline-Wert; Restart-Punkt alle 16 Einträge; 32-B-Block-Trailer `XXH3-64` bzw. bei `ENCRYPTED=1` zwingend `Store-DEK`-AEAD inkl. Fence-Block) → 4-KiB-Fence-Block (`min_key`, `max_key` + Block-Separatoren) → 64-B-Footer (`b"KRN9END\0"` + `BLAKE3-256`). Basis-Ebene besteht aus `≤ KEYRUN_MAX_BASE_SHARDS` disjunkten Shards (`<= MAX_FILE_BYTES`), Delta-Ebene aus `≤ 4` Deltas.
    
- **Checkpoint (****`ckpt-{id:016x}.cckp`****,** **`<= MAX_FILE_BYTES`****):** 64-B-Kopf (`b"CTXCK009"`, `format=9`, `flags`, `store_id`, `ckpt_id`, `ckpt_seq`, `body_len`, `prev_ckpt_id`) + TLV-Rumpf (`type: u16`, `flags: u16`, `len: u32`, `data`; Pflichttypen `1=SegmentTable` [inkl. `min_key`/`max_key` für Basis-Shards, `earliest_purge_deadline`, `truncated_tail_bytes`, `corrupt_flag`, `last_scrub_epoch_s`], `2=ReplayAnchor`, `3=Counters` [inkl. `live_keys`], `4=Collections`, `5=ErasureGates`, `6=WriterIdempotencyTable` [64 B/Writer, max. `16/64/256 KiB`], `7=BootClockMap`; optionale Typen `8=IndexCaches`, `9=LatestValueRegisters`, `10=RetentionPins`, `11=ScrubState`) + 32 B `BLAKE3-256` `D`.
    
- **Auswirkung auf Golden-Fixtures (****`tests/fixtures/golden_v9/`****):** Da Format 9S vor Welle 0 noch keine eingecheckten Fixtures hat, entstehen alle v9-Golden-Fixtures direkt gegen dieses revidierte Layout. Der Negativ-Fixture-Satz umfasst verpflichtend: `neg_format8_rejected`, `neg_min_reader_format_too_high`, `neg_unknown_incompat_bit`, `neg_old_x_seed_with_seg_id`, `neg_torn_mid_payload_valid_c_k`, `neg_valid_sb_corrupt_ckpt`, `neg_plain_art2_bad_mrec`.
    

---

### PATCH 9S-05 — §6.6 — REPLACE

Befunde: `F-03`, `F-10`, `F-11`, `F-17`, `H-02`, `H-03`, `N-04`, `N-06`, `N-09`, `N-11`, `F-16` · Entscheidung: neu: `D-NEU-1`, `D-NEU-2`, `D-NEU-4`, `D-NEU-5`, `D-NEU-6`, `D-NEU-10`, `D-NEU-12` · Evidenzklasse: Soll

Begründung: Vervollständigt Zustandsautomat, Syscall × Errno-Matrix, Superblock-Auswahl (`N-04`), Log-Ende-Regel (`F-10`/`F-11`/`H-03`) und die vollständige 24-Zeilen-Red-Team-Tabelle `RT-01`..`RT-24` ohne Rückverweise.

  

### 6.6 Zustandsautomaten, Fehlerklassen-Matrix und Red-Team-Absturzmatrix

#### Lebenszyklus-Übergangstabelle (Store)

_(Hinweis:_ _`StoreInner::health`_ _bleibt ein lock-freies_ _`AtomicU8`_ _[__`Running=0, ReadOnlyDegraded=1, Poisoned=2, Draining=3, Closed=4`__]; die Ursache einer Degradation steht atomar in_ _`StoreInner::degraded_cause: AtomicU8`_ _[__`DegradedCause`__].)_

  

|****Von****|****Ereignis / Übergang****|****Nach****|****Atomare Aktion & Invariante****|
|---|---|---|---|
|_(Start)_|`Store::open()`|`Running`|Verzeichnisanlage + `sync_dir` inkl. Elternverzeichnis (`INV-PUB-3`) → `.dirlock` → `statfs`-CoW-Check + `STATX_DIOALIGN`-Probe → `store.sb` A/B (`H`, `M`, max `gen`; **kein** Fallback bei validem neuerem Slot + defektem `ckpt`) → `HW_ROLLBACK_ANCHOR`-Prüfung (`INV-ROLLBACK-1`) → `subjects.kdb`-Altslot-Nachlauf → `ckpt` → Log-Kette ab `replay_anchor` (mit `X`-Neuberechnung, 4-Bedingungen-Torn-Header-Prüfung, `ftruncate(o) + fsync` bei Abriss) → Waisen entfernen (`unlink` + `sync_dir`) → `last_host_fingerprint`/`boot_epoch`-Update → `ReadGate` + Zähler laden → `fdatasync` letztes Log → `store.sb(clean=0)` → Threads starten.|
|`Running`|`commit(lane, batch)` gültig|`Running`|`ctx-commit`: Admission (`INV-CAP-1`) & Writer-Idempotenz (`INV-IDEM-2`) & `KeyVersion`-OCC → `CommitSeq` → (bei neuem Segment: `SegmentHeader` + `fdatasync`, `INV-LOG-5`) → 4-KiB-`pwrite` → **1×** **`fdatasync`** → `confirmed_seq` → `PointerTable` → `ViewCell::store` (`Release`) → `CommitTicket` + `SeqWaiter` → `ApplyQueue`.|
|`Running`|Spur/Budget/Keyspace/PointerTable voll, OCC-/Idempotenz-Konflikt, Größe > Limit|`Running`|Sofort `Err(CommitRefused)` bzw. `CommitOutcome::Rejected(...)`; **0 Disk-I/O**, kein Zustandswechsel.|
|`Running`|`ENOSPC` / `EDQUOT` bei `pwrite`/`fdatasync`/`fallocate`/Wartung|`ReadOnlyDegraded` (`NoSpace \| QuotaExceeded`)|`RESERVE` freigeben (`unlink` + `sync_dir`); reguläre Writes → `Rejected(NoSpace)` / `CommitRefused::ReadOnlyDegraded`; Lesen & `erase` bleiben aktiv (`INV-ENOSPC-1`).|
|`Running` / `ReadOnlyDegraded`|`EROFS` bei beliebigem mutierendem Syscall|`ReadOnlyDegraded` (`ReadOnlyFilesystem`)|**Kein** `RESERVE`-Unlink; reguläre Writes **und** `erase` lehnen mit `StoreError::ReadOnlyFilesystem` ab; Lesen bis `confirmed_seq` bleibt gültig. Verlassen nur über `close()` + Remount.|
|`ReadOnlyDegraded` (`NoSpace \| QuotaExceeded`)|Freier Platz ≥ `RESERVE` + Marge nach `erase`|`Running`|Neue `RESERVE` via `fallocate(0)` + `fsync` + `sync_dir`; `degraded_cause = None`; reguläre Writes wieder offen.|
|`Running` / `ReadOnlyDegraded`|`EIO` / Short-Write (nach `EINTR`-Loop) bei `pwrite`/`fdatasync`/`fsync`, oder `ESTALE`|`Poisoned`|**Kein zweiter** **`fdatasync`** **(****`fsyncgate`****).** Schreib-FDs schließen; offene Tickets → `DurabilityOutcomeUnknown`; `last_poison_errno`/`last_poison_op` festhalten; Lesen bis `confirmed_seq` bleibt gültig.|
|`Poisoned`|`reload_cold(&mut self)`|`Running` (o. `Poisoned`)|Prüft `direct_io_verified == true` (sonst sofort `Err(ColdReloadRequiresDirectIo)` und bleibt `Poisoned`, `INV-RECOVER-3`). Alle FDs schließen, RAM & Cache verwerfen, `fadvise(DONTNEED)`, `store.sb` + `ckpt` + Log-Ende **strikt via** **`O_DIRECT`** lesen, Abriss kürzen (`ftruncate(o) + fsync`), neues Segment `seg_id + 1` aktivieren (`INV-LOG-5`).|
|`Running` / `ReadOnlyDegraded` / `Poisoned`|`prepare_shutdown(budget)`|`Draining`|Idempotent: `ctx-maint` abbrechen → Annahme schließen → bei `EMFILE` `reserved_emergency_fd` freigeben → `P0..P3` nach Priorität leeren (nicht bei `Poisoned`/`EROFS`) → letzte Gruppe `fdatasync` → optional Checkpoint → `store.sb(clean=1)`.|
|`Draining`|`close(self)`|`Closed`|Offene Tickets → `Rejected(Closed)`, beide Threads joinen, Schlüssel zeroizen, `.dirlock` lösen. Keine Rückkehr aus `Closed`.|

#### Vollständige Syscall × Errno-Fehlerklassen-Tabelle (`F-17`, `D-NEU-10`)

|****Fehlerklasse (****`errno`****)****|****Schreib-/Sync-Pfad (****`pwrite`****,** **`fdatasync`****,** **`fsync`****,** **`fallocate`****,** **`ftruncate`****)****|****Namespace-Pfad (****`open`****,** **`unlink`****,** **`sync_dir`****,** **`mkdir`****)****|****Lesepfad (****`pread`****)****|****Zustand & Wiederholbarkeit****|
|---|---|---|---|---|
|`EIO` / Short-Write|Sofort `Poisoned` (kein Retry, `fsyncgate`); offene Tickets `DurabilityOutcomeUnknown`.|Bei `sync_dir` vor Publikation: Publikation abbrechen (Datei bleibt Waise, kein SB-Switch) → `Retryable`; nach `store.sb`: `Poisoned`.|`StoreError::Io` (auf `store.sb`/`ckpt` bei `open`: fatal; auf versiegeltem Datenblock: `CorruptSegment`-Verdacht, kein Write-Poison).|Schreib-/SB-Sync: `Poisoned` (nur `reload_cold`).|
|`ENOSPC` / `EDQUOT`|`RESERVE` freigeben → `ReadOnlyDegraded` (`NoSpace \| QuotaExceeded`); ungesyncte Gruppe vor `pwrite` → `Rejected(NoSpace)`, bei `fdatasync` → `Poisoned`.|Bei `create`/`fallocate`: `ReadOnlyDegraded`; bei `unlink`: Retry.|Nicht zutreffend.|`ReadOnlyDegraded` (rückkehrbar nach `erase`).|
|`EROFS`|Sofort `ReadOnlyDegraded` (`ReadOnlyFilesystem`) (bei `fdatasync`: `Poisoned` für unbestätigte Gruppe + `ReadOnlyFilesystem`).|Sofort `ReadOnlyDegraded` (`ReadOnlyFilesystem`); `erase` lehnt mit `ReadOnlyFilesystem` ab.|Nicht zutreffend.|Nicht im Prozess heilbar (`close()` + Remount).|
|`EINTR`|Deterministischer Retry-Loop bis `MAX_EINTR_RETRIES = 16` (bei `pwrite` mit Offset-Fortschritt um geschriebene Bytes); bei Überschreitung → `Poisoned`.|Retry-Loop bis `16`, danach `StoreError::Io` (`Retryable`).|Retry-Loop bis `16`, danach `StoreError::Io`.|Kein Zustandswechsel innerhalb Retry-Budget.|
|`EMFILE` / `ENFILE`|Nicht zutreffend (FDs offen); bei Segmentrotation: `Retryable`, kein `Poisoned`.|`StoreError::FdExhausted` (`Retryable`), **kein** **`Poisoned`**; `reserved_emergency_fd` sichert `prepare_shutdown`.|`StoreError::FdExhausted` (`Retryable`).|`Running` bleibt erhalten; Alarm-Metrik.|
|`ENOMEM`|`BudgetExhausted` / `CommitRefused::BudgetExhausted` vor Write; nach Write → `Poisoned`.|`StoreError::BudgetExhausted` (`Retryable`), S3-FIFO-Cache schrumpfen.|`StoreError::BudgetExhausted` (`Retryable`).|`Running` bleibt erhalten.|
|`ESTALE`|Sofort `Poisoned` (FS-Inode ungültig).|Sofort `Poisoned`.|`StoreError::Io` + `Poisoned` (Mount gebrochen).|Nur `close()` + Remount.|
|`EBUSY`|`Poisoned` falls auf aktivem Log.|Bei `flock`: `AlreadyLocked`; bei `unlink`: `Retryable` in `ctx-maint` mit exponentiellem Backoff (`100 ms..30 s`).|`Retryable`.|Kein Busy-Spin (`F-04`-Schutz).|
|`EINVAL`|Bei `O_DIRECT` (Alignment/FS): prüfe `STATX_DIOALIGN`; in `reload_cold()` → `ColdReloadRequiresDirectIo`.|Bei `open_direct`: nie `O_DIRECT\|O_CREAT`; in `Regulated` fatal `UnsupportedFilesystem`.|`StoreError::Io` / `ColdReloadRequiresDirectIo`.|Fail-closed auf ungeeignetem FS.|

**Eindeutige Log-Ende-Regel (****`open()`** **an 4-KiB-Offset** **`o`****, erwartete** **`CommitSeq = s`****,** **`D-NEU-1`****,** **`D-NEU-2`****,** **`D-NEU-4`****):**

  

1. **Segmentkopf-Prüfung (Offset** **`0..4096`****):** (1a) `0..8192 == 0x00` ohne höher nummeriertes `log-*`-Segment und nicht in `ckpt.segment_table` → unaktiviertes Prewarm-Segment → belassen oder `unlink + sync_dir`. (1b) `0..4096 != 0x00` mit ungültigem `H`: Sind **alle vier** Bedingungen von `INV-LOG-5` erfüllt (höchste existierende `log-*.cseg`-Datei, nicht in `ckpt.segment_table`, `sb.clean_state == 0` oder `sb.log_end_seg < seg_id`, kein gültiger `CFR9`-Frame ab Offset `4096..len`) → **beweisbar unbestätigter Torn-Activation-Header** → `unlink` + `sync_dir`, `OpenReport.torn_activation_headers_discarded += 1`, neues Segment `seg_id + 1`; fehlt eine Bedingung → **`Err(LogCorruption)`**. (1c) Gültiges `H`: prüfe `store_id`, `segment_id`, `kind == Log` und `prev_seg_chain == K_ende(Vorgänger)` (sonst `Err(LogCorruption)`).
    
2. **Frame-Prüfung an Offset** **`o`** **(****`INV-LOG-4`****):** Ein Frame ist genau dann **vollständig gültig**, wenn (i) `magic == b"CFR9"`, `payload_len` im Segment liegt, (ii) `C` gültig ist, (iii) `commit_seq == s`, (iv) für **jedes** der `record_count` Records die über alle Rumpfbytes neu berechnete Prüfsumme `X_calc == X_stored` (mit `commit_seq = 0`, `X = 0`, `M_rec = 0`, Seed nur aus `store_id`) gilt und (v) `K` über `prev_chain ‖ store_id ‖ seg_id ‖ off ‖ frame[0..64] ‖ (rec_seq_1 ‖ X_1) … (rec_seq_r ‖ X_r)` gültig ist.
    
3. **Verzweigung bei nicht vollständig gültigem Frame an Offset** **`o`****:** (3a) Existiert ein aktiviertes Folgesegment mit `prev_seg_chain == K_vor(o)` → sauber an `o` geschlossen → weiter im Folgesegment. (3b) Ist `s <= sb.ckpt_seq`, **oder** existiert ein aktiviertes Folgesegment mit abweichendem `prev_seg_chain`, **oder** trägt irgendeine spätere 4-KiB-Seite ab `o + 4096` (im selben oder einem späteren Segment) einen Frame mit gültigem `C` und `durable_seq >= s` → bestätigte Daten beschädigt → **`Err(LogCorruption)`** (`INV-LOG-2`). (3c) Sonst → **beweisbar nie bestätigter Abriss** bei `o`: führe sofort `ftruncate(o)` + `fsync(seg)` aus (`INV-DELETE-6`), merke Segment in `SegmentTable` mit `truncated_tail_bytes` und `earliest_purge_deadline` vor (`INV-DELETE-5`), beginne neues Segment `seg_id + 1` (`INV-LOG-5`) und zähle den Vorgang in `OpenReport.torn_tail_bytes_discarded`.
    

#### Red-Team-Absturz- und Fehler-Enumeration (`RT-01`..`RT-24`)

|****ID****|****Ereignis / Absturzgrenze****|****Disk-/Prozesszustand****|****Erwarteter Zustand nach Neustart / Reaktion****|****Invariante****|****Zieltest****|
|---|---|---|---|---|---|
|`RT-01`|`EIO` bei `fdatasync` (`errseq_t` markiert Page Cache clean), gefolgt von `reload_cold()` + Cache-Drop|Seiten im Page Cache clean, Platte ohne Seite|Sofort `Poisoned`, kein Retry; `reload_cold()` liest strikt `O_DIRECT`, rekonstruiert exakt bestätigte Commits, Folgeschreibvorgänge überleben Cache-Drop/Remount|`R-4`, `R-10`, `INV-RECOVER-3`|`rt01_fsync_eio_poison_reload`|
|`RT-02`|512-B-Torn-Write oder Multi-Sektor-Reordering in Frame > 4 KiB (inkl. Seite 0 mit `C`+`X` und Endseite mit `K` intakt, mittlere Rumpfseite `0x00`)|Halber Frame am Ende trotz gültigem `C` und `K`|Recovery berechnet `X` über alle Rumpfbytes neu → erkennt Fehler; bei `durable_seq < s` sauber per `ftruncate(o) + fsync` gekürzt, bei `durable_seq >= s` `LogCorruption`|`INV-LOG-1/2/4`, `INV-RECOVER-1`|`rt02_torn_multi_sector_enumeration`|
|`RT-03`|`ENOSPC` bei 100 % vollem `ext4` während Write & anschließendem `erase`|`RESERVE` aktiv|`ReadOnlyDegraded` (`NoSpace`), `RESERVE` freigegeben, `erase` erreicht `Purged`, danach `RESERVE` neu angelegt|`INV-ENOSPC-1`|`rt03_full_ext4_erase_recovery`|
|`RT-04`|Fremde `.cseg` aus anderem unverschlüsseltem Store untergeschoben|`store_id` abweichend|`C`, `K`, `X`, `M_rec` und Segment-Header lehnen Datei fail-closed ab (`LogCorruption`)|`INV-TENANT-2`|`rt04_foreign_segment_swap`|
|`RT-05`|Absturz nach `fdatasync`, vor `CommitTicket`-Antwort; 100.000 Fremd-Commits + 3 Checkpoints + Reboot; Client wiederholt `WriterToken`|Frame dauerhaft, Wasserstand im Checkpoint TLV 6|Wiederholung mit gleichem `batch_hash` → `deduplicated = true`; geänderter Payload → `IdempotencyPayloadMismatch`; ältere Epoche → `StaleWriterEpoch`|`INV-IDEM-1/2`|`rt05_idempotency_after_crash`|
|`RT-06`|Gelöschtes Subjekt neu angelegt; Versuch alte Rohdaten zu entschlüsseln|Altes Rohabbild|`SubjectId`/`DekId` streng monoton → neuer Schlüssel ≠ alter DEK, `CMT-4` + Tag scheitern|`INV-ID-1`, `D-203`|`rt06_subject_recreate_no_decrypt`|
|`RT-07`|Wanduhr springt ±5 Jahre; VM-Snapshot-Klon mit identischer `boot_id` aber neuem `VMGenID` / `fsid` oder `CLOCK_BOOTTIME`-Rücksprung|`boot_id` unverändert, `last_host_fingerprint` neu|`boot_epoch += 1`, `OpenReport.clone_or_move_detected = true`, Reihenfolge über `CommitSeq` stabil, neue AEAD-Subkeys; in `Regulated` Sperrung von `StandardPii` bei `Untrusted`|`INV-ROB-5`, `INV-ROLLBACK-1`, `D-203`|`rt07_wall_clock_jumps_and_vm_clone`|
|`RT-08`|Jetson UMA: 30 min Mischlast (Page-Cache-Kontrolle)|`O_DIRECT` + `fadvise`|cgroup `memory.stat file <= 2 * LOG_SEGMENT_BYTES + 16 MiB`|`D-196`|`rt08_page_cache_bounded`|
|`RT-09`|Absturz an jedem Syscall von Erstanlage (`mkdir`..`sync_dir(parent)`) & Publikation (`seg`..`store.sb`..`unlink`) + Test „valider neuerer SB-Slot + defektes `ckpt`“|Vor/nach SB-Switch; oder valider Slot + korruptes `ckpt`|Vor `store.sb`: alter Stand 100 %; nach `store.sb`: neuer Stand 100 %; valider neuerer Slot + defektes `ckpt` → **zwingend** **`Err(MissingCheckpoint / CorruptSuperblock)`** **(kein Fallback)**|`INV-PUB-1/2/3`, `INV-RECOVER-2`|`rt09_publish_every_syscall_crash`|
|`RT-10`|Stromausfall nach jedem Schritt 1–5 des Löschlaufs (inkl. 1 ms nach `Purged`)|Offener Löschauftrag / 2 Checkpoints|Vor `Purged`: `ReadGate` ab Öffnen aktiv, Lauf setzt idempotent fort; nach `Purged`: 0 Treffer in `data_dir`, 0 offene Alt-FDs, kein SB-Slot kennt Altdatei|`INV-DELETE-1..6`|`rt10_erase_crash_every_step`|
|`RT-11`|`fdatasync` hängt 500 ms unter paralleler Suche & `try_observe`|Commit-Thread blockiert auf Disk|Leser 0 Locks (`ViewCell`), Such-p99 ≤ +15 %, `try_observe` p99,9 ≤ 50 µs (`R1`/`R2`) / ≤ 100 µs (`R0`)|`INV-ROB-2`, `D-198`|`rt11_slow_fsync_no_reader_stall`|
|`RT-12`|250k Keys + 10 × 1-MiB-Values + absichtlich korrumpierter `Kind 4`-Textindex|Defekte Cache-Datei|Cursor ohne Limit (0 Allocs), RSS-Spitze ≤ +16 MiB, Store öffnet mit `rebuilt_caches = [Text]` + `degraded_signals`|`INV-CACHE-1/2`, `INV-MEM-1`|`rt12_large_scan_and_corrupt_cache`|
|`RT-13`|Parallele Löschung + hängender 35-s-`Snapshot` (`> SNAPSHOT_LEASE_SECS`) + Umlagerung|Reader hält altes `Arc<StoreView>` über Frist|`ReadGate` blendet sofort aus; nach 30 s `pin_revoked = true`; `cursor.advance()` → `SnapshotExpired`; `execute_erase(Purged)` meldet `EraseBlockedByLeakedSnapshot` bis `FileLease` frei (`0` Alt-FDs); Tombstone-Clamping (`Badger #2286`) aktiv|`INV-COMPACT-1`, `INV-DELETE-4/6`|`rt13_concurrent_erase_snapshot_reloc`|
|`RT-14`|Backup-Restore unter `erased_through` (`E-9`) **oder** Block-Image-Zurückspielen hinter `MonotonicRollbackAnchor`|`ckpt_seq < erased_through` bzw. `sb.hw_counter < anchor - 1`|Fail-closed `RestoreBlockedByErasure` bzw. `RollbackDetected`; Crash genau zwischen `anchor.increment` und `fdatasync(store.sb)` (Differenz 1) heilt deterministisch|`E-9`, `INV-ROLLBACK-1`|`rt14_backup_and_hw_rollback_veto`|
|`RT-15`|FADE-Umlagerung verschlüsselter + unverschlüsselter Records aus `log-0001` nach `log-0009` (`Kind 2`) ohne `Subject-DEK`|Neue `segment_id`, neuer `off`|`X` bleibt bitgleich gültig (Seed nur `store_id`), `M_rec` wird adressgebunden neu berechnet (auch plain `CTX-MREC-PLAIN-V9`), 0 `Subject-DEK`-Zugriffe, 100 % Lesbarkeit|`INV-LOG-4`, `INV-KEY-1`|`rt15_fade_reloc_x_seed_invariance`|
|`RT-16`|512e-Torn-Write in `SegmentHeader` (Seite 0) während Aktivierung — erschöpfende 16-Zustands-Matrix|Non-zero `0..4096` mit ungültigem `H`|1 Fall (`ALL_ZERO` Prewarm) ok; genau 1 Fall (`highest && !in_ckpt && !frame>=4k && TORN_NONZERO`) heilt via `unlink + sync_dir` + neue `seg_id + 1`; alle 14 anderen Defektfälle → `Err(LogCorruption)`|`INV-LOG-5`, `INV-LOG-2`|`rt16_torn_segment_header_activation`|
|`RT-17`|Stromausfall in `keys/subjects.kdb` exakt nach `EpochKeyAnchor::commit_epoch(e+1)` und vor Altslot-Überschreiben|Inaktiver Slot trägt noch `epoch = e` + widerrufenen DEK|Beim nächsten `open()` wird der inaktive Slot vor Rückgabe des Handles vollständig überschrieben + `fsync`; 0 Bytes alter DEKs in `subjects.kdb`|`INV-DELETE-6`, `D-NEU-6`|`rt17_subjects_kdb_crash_old_slot_wipe`|
|`RT-18`|`fdatasync`-`EIO` auf FS ohne verifiziertes `O_DIRECT` (`tmpfs`, `btrfs`, `ext4 data=journal`), danach `reload_cold()`|`direct_io_verified == false`|`reload_cold()` scheitert fail-closed mit `ColdReloadRequiresDirectIo`, Store bleibt `Poisoned`; kein `O_DIRECT\|O_CREAT`-Orphan auf `tmpfs`|`INV-RECOVER-3`|`rt18_cold_reload_rejects_buffered_fallback`|
|`RT-19`|Stromausfall nach unbestätigtem 12-KiB-Write mit PII-Canary (ohne `fdatasync`), Reopen + `verify-erased` Stufe 2|Unbestätigte Bytes hinter Offset `o`|`open()` führt `ftruncate(o) + fsync` aus und setzt `earliest_purge_deadline`; `verify_erased` Stufe 2 findet **0 Canary-Treffer** im gesamten `data_dir`|`INV-DELETE-5/6`|`rt19_truncated_tail_zero_pii_residue`|
|`RT-20`|Geordneter `Snapshot::cursor` + `seek` über 50k Schlüssel (`PointerTable` + 4 Deltas + 5 Basis-Shards) parallel zu `key_box`-FADE|Verschlüsselte `KeyRun`-Blöcke (`Store-DEK`), widerrufene `Subject-DEK`s|Streng aufsteigende Schlüsselordnung bitgleich zu `BTreeMap`-Orakel, `cursor_keys_only()` = 0 Wert-Log-Reads, 0 `Subject-DEK`-Zugriffe in FADE|`INV-KEY-1`, `INV-VIEW-2`|`rt20_ordered_cursor_and_keyless_fade_with_key_box`|
|`RT-21`|Schlüsselflut über `MAX_LIVE_KEYS` (`Micro`: 250k + 1) + Dauer-Writes unter 30-s-Snapshot-Pin|`PointerTable` + Basis-Shards am Limit|Kein Basis-Shard `> MAX_FILE_BYTES`; `KeyspaceFull` exakt bei `MAX_LIVE_KEYS + 1` (0 Disk-I/O); `PointerTableFull` schützt gegen OOM (`CountingAlloc` ≤ Profilbudget)|`INV-CAP-1`, `INV-ENOSPC-1`|`rt21_keyspace_admission_and_sharded_basis_split`|
|`RT-22`|Gezielte Fehlerinjektion von `EROFS`, `EDQUOT`, `EMFILE`, `EINTR`, `ENOMEM`, `ESTALE`, `EBUSY` je Syscall-Klasse|Alle 7 Errnos injiziert|Exakte Übereinstimmung mit Syscall × Errno-Matrix; `EROFS` sperrt auch `erase`; `EMFILE` vergiftet nicht und `prepare_shutdown` gelingt über `reserved_emergency_fd`|`R-10`, `INV-ENOSPC-1`|`rt22_errno_matrix_erofs_edquot_emfile_eintr`|
|`RT-23`|1-Bit-Flip in versiegeltem `Kind 3/4` vs. versiegeltem `Kind 1/2`, danach Hintergrund-Scrub + `verify-erased`/FADE|Stiller Bitrot auf Disk|`Kind 3/4`: automatischer Rebuild aus Log (0 Datenverlust); `Kind 1/2`: `scrub_corrupt_count == 1`, FADE und `verify_erased` brechen fail-closed mit `LogCorruption` ab|`INV-SCRUB-1`, `INV-CACHE-1`|`rt23_scrub_detects_silent_bitrot_and_heals_derived`|
|`RT-24`|Crash (`SIGKILL` / `CrashVfs`) bei 10 %, 50 %, 99 % von `contextra migrate` (8 → 9S) + Öffnen von 9S mit Format-8-Binary + `min_reader_format = 10`|Halbe Ziel-Migration / älteres Binary|Abbruch lässt Quelle 100 % bitidentisch; fertige Migration = 100 % KV-Orakel-Parität; Downgrade liefert `UnsupportedStoreVersion` bei 0 FS-Mutationen|`INV-MIG-1`|`rt24_migration_crash_rollback_and_downgrade_guard`|

---

### PATCH 9S-06 — §6.7 — INSERT-AFTER `…einen expliziten, deadlock-freien Polling-Pfad.`

Befunde: `H-08`, `N-07`, `N-08` · Entscheidung: neu: `D-NEU-9`, `D-NEU-10` · Evidenzklasse: Soll

Begründung: Schließt die `Snapshot`-Lease-Revocation-Lücke bei laufendem `cursor` und DSGVO-`Purged`, kappt `PinRegistry` und dokumentiert verbindlich die Modellgrenzen von Loom 0.7.3 und Shuttle 0.9.10.

  

**`Snapshot`****-Lease-Revocation und** **`Purged`****-Haltepflicht (****`H-08`****,** **`INV-DELETE-6`****):** `PinRegistry` begrenzt aktive Snapshots hart je Profil (`MAX_ACTIVE_SNAPSHOTS = 16 / 64 / 256`; Überschreitung → `StoreError::SnapshotLimitReached`). Jeder `Snapshot` hält einen atomaren `pin_revoked: AtomicBool`-Zeiger und `deadline_mono_ns = now + SNAPSHOT_LEASE_SECS`. `Snapshot::get`, `get_many_sorted`, `cursor.advance()` (alle 64 Schritte und vor jedem Block-I/O) sowie `log_scan.next_record()` prüfen `pin_revoked.load(Acquire) |

  

| boot_clock.now() > deadline_mono_ns`und brechen sofort mit`Err(StoreError::SnapshotExpired { seq })`ab. Bei regulärer Umlagerung/KeyRun-Merge darf`ctx-maint`abgelaufene Pins nach`SNAPSHOT_LEASE_SECS`auf`pin_revoked = true`setzen und Altdateien nach 100 ms Grace-Tick per`unlink + sync_dir `entfernen. Bei einem DSGVO-Löschlauf (`execute_erase(..., EraseStage::Purged)`) darf` Purged`(und damit`DeletionProofV4`) **erst gemeldet werden, wenn` FileLease::is_released() == true`** (0 offene Alt-FDs); klemmt ein hängender Snapshot über` SNAPSHOT_LEASE_SECS`, endet der Aufruf fail-closed mit` Err(StoreError::EraseBlockedByLeakedSnapshot { active_leases })`, während` ReadGate`und`CryptoErased` bereits voll greifen.

  

**Verbindliche Modellgrenzen von Loom und Shuttle (****`N-08`****):** `loom 0.7.3` (DPOR, 2–3 Threads) behandelt `SeqCst`-Zugriffe wie `AcqRel` (mögliche Fehlalarme, nicht vollständig), exploriert kein C11-Load-Buffering (nicht vollständig sound), stubbt `Condvar::wait_timeout` und besitzt das bekannte `Condvar`/`thread::unpark`-Token-Verhalten (`loom#422`) — gemischtes `thread::unpark` + `Condvar` auf demselben Thread ist im Store verboten. `shuttle 0.9.10` (2.000 PCT-Läufe, 4–8 Threads) arbeitet probabilistisch unter Sequential Consistency (kein Weak-Memory-Model). Beide Werkzeuge modellieren weder Kernel-Syscalls noch `O_DIRECT`-DMA, `EINTR`-Signale oder Cross-Process-`flock`; diese Ebenen werden verpflichtend durch TSan, `CrashVfsFormat9Ext`, LazyFS und `dm-log-writes`/`dm-flakey` abgedeckt (§9).

  

---

### PATCH 9S-07 — §6.8 — REPLACE

Befunde: `H-02`, `H-07`, `N-05`, `N-09`, `N-10` · Entscheidung: neu: `D-NEU-5`, `D-NEU-6`, `D-NEU-11` · Evidenzklasse: Soll

Begründung: Schließt den `O_DIRECT`-Fallback-Widerspruch zu `reload_cold()`, verbietet `O_DIRECT|O_CREAT` (Linux Bug `#218049`), sichert Dateiverlängerungen durch Vorab-`fsync`+`sync_dir` und ergänzt Hot/Cold-Trennung sowie `ScanCursor`-Batch-Prefetch.

  

### 6.8 I/O-Strategie, `O_DIRECT`-Vertrag und Entscheidungsregeln (`EXP-1` / `M5`)

Im Schreibpfad endet jede Commit-Gruppe auf einer 4-KiB-Grenze (`IO_ALIGN = 4_096`, `INV-LOG-1`), sodass bestätigte Seiten niemals überschrieben werden. Neue Dateien (`log-*`, `idx-*`, `ckpt-*`, `store.sb`, `RESERVE`) werden **niemals** mit `O_DIRECT | O_CREAT` angelegt (vermeidet Orphan-Dateien bei `EINVAL`, Linux Kernel Bug `#218049`), sondern stets gepuffert erstellt, vorab allokiert (`fallocate(FALLOC_FL_WRITE_ZEROES)` ab Linux 6.17 bzw. 4-KiB-Software-Prezero auf älteren Kernels) und mit **`fsync(file)`** **+** **`sync_dir(data_dir)`** gesichert, bevor `O_DIRECT` oder `pwritev2(RWF_DSYNC)` sie beschreibt (schließt Metadaten-/`i_size`-Verlust bei Dateiverlängerung aus). Die Aktivierung jedes Log-Segments erfolgt zweistufig (`SegmentHeader` + `fdatasync` vor erster Commit-Gruppe, `INV-LOG-5`). Standard-Sync für aktive Log-Gruppen ist gepuffertes `pwrite` + 1× `fdatasync` (+ `POSIX_FADV_DONTNEED` beim Versiegeln), umschaltbar ohne Formatbruch auf `O_DIRECT | pwritev2(RWF_DSYNC)` nach `EXP-2`. Gepuffertes und direktes I/O werden niemals gleichzeitig auf derselben Datei gemischt (`open(2)`): Aktive Log-Segmente wechseln erst nach letztem `fdatasync` + `fadvise(DONTNEED)` + Schließen des Writer-FDs in den `O_DIRECT`-Lesepfad.

  

**Strikter** **`O_DIRECT`****- und** **`reload_cold()`****-Vertrag (****`INV-RECOVER-3`****,** **`D-NEU-5`****):** Beim Öffnen prüft `RealFs9` sowohl `fs_class` als auch `statx(STATX_DIOALIGN)` und `/proc/mounts`. Ein Dateisystem gilt nur dann als `direct_io_verified = true`, wenn `fs_class` lokal und nicht-CoW ist (`Ext4` mit `data=ordered`, `Xfs`, `F2fs`) **und** ein echter 4-KiB-`open_direct`-Probe-Read fehlerfrei gelingt (ausgeschlossen: `Tmpfs`, `Overlayfs`, `Fuse`, `Nfs`, `Zfs`, `Btrfs` [stilles Buffered-Fallback seit Linux 6.15 bei Checksums], `Ext4` mit `data=journal`). Ein Rückfall auf gepuffertes `pread` ist ausschließlich im regulären Leseweg nicht-regulierter Profile bei explizitem Opt-in `allow_buffered_fallback_for_tests` zulässig und setzt `OpenReport.direct_io_active = false`, `OpenReport.cold_reload_supported = false`. In `reload_cold(&mut self)` ist **jeder gepufferte Rückfall strikt verboten** (`StoreError::ColdReloadRequiresDirectIo`), da nach einem `fsync`-`EIO` clean-markierte Page-Cache-Seiten sonst nie persistierte Daten vortäuschen (`fsyncgate`).

  

Im Lesepfad greifen alle versiegelten `.cseg`-Dateien 4-KiB-aligned über `O_DIRECT` + 128-B-`CachePadded` S3-FIFO (`2 / 8 / 32` Shards) zu. Records > 64 KiB, `log_scan`, FADE-Umlagerung und Hintergrund-Scrubbing umgehen den Cache und nutzen `RWF_DONTCACHE` (Linux ≥ 6.14, bei `EOPNOTSUPP` Fallback auf `POSIX_FADV_NOREUSE`/`DONTNEED`). Top-`3·k`-Rerank (`get_many_sorted`) und wertlesende `ScanCursor`-Läufe (sofern Werte benötigt werden; `cursor_keys_only()` liest 0 Wertblöcke) bündeln LSNs nach `(segment_id, offset)` sortiert per QD4-Batch-Prefetch (`BlockCache::blocks_batched`; im `Micro`/L1-Pfad auf eMMC deaktiviert). Die Trennung von heißen Neu-Writes (`Kind 1`) und kalten FADE-umgelagerten Records (`Kind 2`) begrenzt WiscKey-GC-Churn bei hoher Überschreibrate. Analytischer Record-Overhead verschlüsselt: **276–283 B** (typisch **280 B** bei 8-B-ausgerichtetem Schlüssel und `KEY_SEPARATE_AEAD=1`; bei `dek_id == 0` mit `KEY_SEPARATE_AEAD=0` weiterhin 248 B).

  

**Entscheidungsregeln (****`EXP-1`****,** **`EXP-2`****,** **`M5`****/****`EXP-3`****):** Kostet 4-KiB-Prezero > 40 % der Gesamt-Bytes und ist `fallocate` ≤ 1,5× langsamer, wird Software-Prezero auf `Micro`/`Edge` deaktiviert (`M1`). Ist `O_DIRECT | RWF_DSYNC` gleich schnell oder schneller als gepuffertes `pwrite + fdatasync`, übernimmt es den aktiven Log-Pfad (`EXP-2`). Liegt `O_DIRECT` im Kalt-p99 > 1,3× über `pread + RWF_DONTCACHE` auf NVMe **und** eMMC, schaltet der reguläre Lesepfad formatneutral auf `BufferedNoCache` um (`M5`/`EXP-3`), **ohne** die `O_DIRECT`-Pflicht für `reload_cold()` anzutasten (`INV-RECOVER-3`).

  

---

### PATCH 9S-08 — §6.9 — REPLACE

Befunde: `F-12`, `F-14`, `H-06`, `N-01`, `N-07` · Entscheidung: neu: `D-NEU-9`, `D-NEU-11` · Evidenzklasse: Soll

Begründung: Verankert die vollständige Profil-Kappentabelle (`INV-CAP-1`), die bereichs-partitionierte Basis-Merge-Regel (`N-01`/`H-06`) und das 0-Write-Wear-Hintergrund-Scrubbing (`INV-SCRUB-1`).

  

### 6.9 Budget, Admission-Control, Basis-Shard-Merge und Hintergrund-Scrubbing

Sämtliche Speicher- und I/O-Kontingente werden in `budget.rs` vereinheitlicht. Große Puffer (`AlignedBuffer`) gibt `AlignedPool::take` ausschließlich gegen ein `#[must_use]`-`Reservation<'l>`-Token aus dem 128-B-gepaddeten `BudgetLedger` aus (`INV-MEM-1`), und strukturteilende `PtNode`-Pfadkopien (inklusive durch aktive `Snapshot`s gepinnter Vorgänger-Knoten) werden explizit im Pool `Pool::PointerTable` abgerechnet.

  

#### Verbindliche Kapazitäts- und Scrub-Kappen je Profil (`INV-CAP-1`, `INV-SCRUB-1`)

|****Parameter****|****Klasse****|****`Micro`****|****`Edge`****|****`Standard`****|****`Regulated`****|****Verhalten am Limit****|
|---|---|---|---|---|---|---|
|`MAX_LIVE_KEYS`|`[P]`|`250.000`|`1.500.000`|`10.000.000`|`10.000.000`|`CommitRefused::KeyspaceFull` (0 Disk-I/O; `Delete`/`erase` bleiben offen)|
|`KEYRUN_MAX_BASE_SHARDS` (je `≤ MAX_FILE_BYTES`)|`[F]`|`6` (`≤ 24 MiB`)|`10` (`≤ 160 MiB`)|`16` (`≤ 1 GiB`)|`16` (`≤ 1 GiB`)|Split bei `0,85 · MAX_FILE_BYTES`; `KeyspaceFull` verhindert Überschreitung|
|`POINTER_TABLE_HARD_CAP` (inkl. gepinnter `PtNode`s)|`[F]`|`4 MiB`|`16 MiB`|`128 MiB`|`128 MiB`|`CommitRefused::PointerTableFull { retry_after_ms }` (Backpressure auf Flush)|
|`MAX_WRITERS` (`WriterIdempotencyTable`, 64 B/Writer)|`[P]`|`256` (`16 KiB`)|`1.024` (`64 KiB`)|`4.096` (`256 KiB`)|`4.096` (`256 KiB`)|LRU-Eviction inaktiver Writer ≥ 24 h Boot-Zeit; sonst `CommitRefused::WriterTableFull`|
|`MAX_ACTIVE_SNAPSHOTS` (`PinRegistry`)|`[P]`|`16`|`64`|`256`|`256`|`StoreError::SnapshotLimitReached`|
|`MAX_REGISTERS` / `MAX_RETENTION_PINS`|`[P]`|`64` / `1.024`|`256` / `8.192`|`1.024` / `65.536`|`1.024` / `65.536`|`CommitRefused::CheckpointBudgetExceeded`|
|`MAX_BOOT_EPOCHS_IN_CKPT` / `MAX_PENDING_ERASURES`|`[P]`|`256` / `16`|`1.024` / `64`|`4.096` / `256`|`4.096` / `256`|Älteste Epochen konsolidieren / `StoreError::Overloaded`|
|`SCRUB_INTERVAL_DAYS` / `SCRUB_RATE_MIB_S`|`[P]`|`30 d` / `2 MiB/s`|`14 d` / `8 MiB/s`|`14 d` / `32 MiB/s`|`7 d` / `16 MiB/s`|0 B Flash-Write-Wear; Pause bei Vordergrundlast oder `battery < 15 %`|

**Basis-Shard-Merge (****`D-NEU-9`****):** Erreicht `KeyRunSet` vier Delta-Läufe (`KEYRUN_MAX_DELTAS = 4`), verschmilzt `ctx-maint` die 4 Deltas **ausschließlich** mit denjenigen Basis-Shards, deren Schlüsselintervall `[min_key, max_key]` überlappt, splittet Ausgaben bei `0,85 · MAX_FILE_BYTES` und publiziert das neue `KeyRunSet` atomar über den nächsten Checkpoint (garantiert `INV-ENOSPC-1` und begrenzt die `KeyRun`-WA bei geclusterten Engine-Schlüsseln auf `+0,08× bis +0,10×` bei 1.871-B-Nutzlast).

  

**Hintergrund-Scrubbing und Einzelkopie-Reaktion (****`INV-SCRUB-1`****,** **`D-NEU-11`****):** `ctx-maint` liest alle versiegelten `log-*`- und `idx-*`-Segmente einmal pro `SCRUB_INTERVAL_DAYS` sequenziell über `O_DIRECT` + `RWF_DONTCACHE` (0 Flash-Schreibverschleiß). Normal-Scrub prüft `SegmentHeader H`, Frame-`C`/`K`, Record-`X`, Art-2-`M_rec`, `KeyRun`-Block-Prüfsummen/AEAD-Tags und `ckpt`-`D` ohne `Subject-DEK`; on-demand `ScrubMode::Thorough` (via `contextra doctor --scrub-thorough`) prüft zusätzlich `CMT-4`/AEAD-Entschlüsselung. Trifft Scrub auf einen Fehler in einer ableitbaren Datei (`Kind 3/4`), wird sie sofort invalidiert und aus dem Wert-Log neu gebaut. Trifft Scrub auf einen Fehler in einem Wahrheitssegment (`Kind 1/2`), wird das Segment persistent in `SegmentTable` als `corrupt = true` markiert, `store.sb.scrub_corrupt_count` inkrementiert und ein Alarm ausgelöst; da ein Einzelkopie-Store verlorene Bytes nicht heilen kann, bricht jede FADE-Umlagerung und `verify-erased` auf diesem Segment fail-closed ab (`StoreError::LogCorruption`), bis ein Backup-Restore oder ein explizit protokolliertes `erase --allow-corrupt-source` erfolgt.

  

Die `ENOSPC`-Reserve-Kopplung $B_{\min} = \lceil 1{,}15 \cdot (\text{MAX\_FILE\_BYTES} + \text{LOG\_SEGMENT\_BYTES} + 4\text{ MiB}) \rceil$ mit $\text{erase\_reserve\_bytes} \ge \lceil 1{,}33 \cdot B_{\min} \rceil$ (`INV-ENOSPC-1`: `16 / 64 / 192 MiB`) und `TbwTracker` (`Micro > 4×`, `Edge > 6×`, `Standard/Regulated > 8×`) bleiben unverändert verbindlich.

  

---

### PATCH 9S-09 — §6.10 — REPLACE

Befunde: `F-14`, `H-03`, `H-07`, `H-08`, `N-02`, `N-03`, `N-05`, `N-06`, `N-10` · Entscheidung: neu: `D-NEU-3`, `D-NEU-4`, `D-NEU-6`, `D-NEU-8`, `D-NEU-10`, `D-NEU-11` · Evidenzklasse: Soll

Begründung: Schließt das `subjects.kdb`-Altslot-Crash-Fenster, integriert `key_box` und segmentunabhängiges `X` in Schritt 3, ergänzt die `FileLease`-Haltepflicht vor `Purged`, bindet abgeschnittene Log-Enden an `INV-DELETE-5` und regelt Bitrot im Quellsegment fail-closed.

  

### 6.10 Physisches Löschen und Garantiegrenze

Logisches Ausblenden (`BatchOp::Delete` → `EraseStage::Retired`) schreibt einen `RecordKind::Tombstone`, der die `KeyVersion` erhöht und Daten für spätere Snapshots ausblendet; erst `plan_erase` → `execute_erase(plan, Irreversible)` bereinigt physisch in einem einzigen, absturz-fortsetzbaren Lauf:

  

1. **Umfang & Gate (****`Gated`****):** Alle betroffenen Schlüssel-Fassungen über Schlüsselindex und `derived_from`-Kaskade auflösen; `RecordKind::EraseRequest` committen; `StoreGate` blendet betroffene Daten sofort für alle Leser (inkl. laufender Snapshots, `INV-DELETE-2`) aus. Greift ein `LegalHold`, erfolgt eine atomare Umschlüsselung auf einen separaten `Hold-DEK(hold_id)` und der Status geht in **`EraseStage::Restricted`** über.
    
2. **Schlüsselwiderruf (****`CryptoErased`****) mit Crash-Abschluss (****`D-NEU-6`****):** Bei `EraseScope::Subject(id)` schreibt `SubjectKeyStore::revoke_dek` (a) den neuen Slot in `keys/subjects.kdb` unter `KEK_{e+1}` + `fsync(subjects.kdb)`, (b) schaltet `EpochKeyAnchor` (TPM2-NV/KMS) atomar auf Epoche `e + 1` um, und (c) überschreibt erst danach den alten Slot vollständig + `fsync(subjects.kdb)` und zeroized den RAM-Key-Cache sofort. Stürzt der Prozess zwischen (b) und (c) ab, erkennt `Store::open()` den inaktiven Slot mit `epoch < e + 1` und vollendet (c) zwingend vor Rückgabe des Handles.
    
3. **FADE-Umlagerung (****`D-NEU-3`****,** **`D-NEU-8`****,** **`D-NEU-11`****):** Aktives Log schließen; nur betroffene (oder durch `INV-DELETE-5` / `truncated_tail_bytes` fällige) Segmente werden in neue `Kind 2`-Segmente umgelagert (natürliche Hot/Cold-Trennung gegen Art-1-Writes). Lebende Wert-Chiffrate unbetroffener Subjekte werden **ohne deren** **`Subject-DEK`** byteweise unverändert kopiert; `X` bleibt dank des rein `store_id`-abhängigen Seeds bitgleich gültig. Zum Aktualisieren der geordneten `KeyRunShard`s entschlüsselt FADE ausschließlich die kleine `key_box` mit dem **`Store-DEK`** und berechnet das adressgebundene `M_rec` am Zielort neu (im unverschlüsselten Modus als `CTX-MREC-PLAIN-V9`). Fehlt der `Store-DEK`, bricht FADE fail-closed mit `StoreError::InvalidKey` ab; trifft FADE auf ein korruptes Quellsegment (`X`- oder `M_rec`-Fehler), bricht es fail-closed mit `StoreError::LogCorruption` ab (kein stilles Überspringen). Während aktiver Umlagerung klemmt `ctx-maint` den GC-Horizont gegen laufende Tombstones (`Badger #2286`-Schutz).
    
4. **Doppel-Checkpoint, Hardware-Anchor & FD-Haltepflicht (****`INV-DELETE-4/6`****,** **`D-NEU-10/12`****):** Checkpoint **`N`** und direkt danach **`N + 1`** über `store.sb` publizieren (kein Superblock-Slot kennt mehr Altdateien); bei aktivem `HW_ROLLBACK_ANCHOR` den Hardware-Zähler nach `erased_through`-Anstieg fortschreiben; abgelaufene Snapshots nach höchstens `SNAPSHOT_LEASE_SECS` widerrufen (`pin_revoked = true`); **erst wenn** **`FileLease::is_released() == true`** **(0 offene Alt-FDs)**, Altdateien per `unlink` + `sync_dir` entfernen (bleibt ein Lease über die Frist blockiert, liefert `execute_erase` fail-closed `Err(EraseBlockedByLeakedSnapshot)` statt falschem `Purged`).
    
5. **Verifikation & Nachweis (****`Purged`****):** Zweistufiges `verify_erased` (Stufe 1 strukturell entschlüsselt über alle Schichten + Positivkontrolle; Stufe 2 Rohbyte-Canary auf allen aktiven Dateien in `data_dir` — bricht bei Bitrot in aktivem Segment fail-closed ab), `RecordKind::EraseComplete` committen und `DeletionProofV4` (Ed25519 via `ed25519-dalek 3.0.0`, Feld `hardware_root_backed`) ausstellen (`INV-DELETE-1/3`). Zusätzlich räumt `enforce_purge_deadlines()` zurückgezogene und abgerissene Segmente (`truncated_tail_bytes > 0`, `INV-DELETE-6`) spätestens nach 24 h (`Regulated`) bzw. 7 Tagen (`INV-DELETE-5`) über `(boot_epoch, CLOCK_BOOTTIME)` physisch ab.
    

**Ehrliche Garantiegrenze (****`SPEC §9.2`****,** **`D-101`****, NIST SP 800-88 Rev. 2):** Unverändert — `verify_erased` deckt alle aktiven Dateien in `data_dir` ab; Dateisystem-Journals (`ext4 jbd2`), FTL-Overprovisioning, OS-Swap, Core-Dumps und externe Backups werden ausschließlich über Subject-DEK-`CryptoShred` bei getrennt geführtem Schlüsselmedium adressiert.

  

---

### PATCH 9S-10 — §6.12 — REPLACE

Befunde: `F-05`, `F-10`–`F-17`, `H-02`, `H-05`, `H-08`, `N-01`–`N-13` · Entscheidung: neu: `D-NEU-1`–`D-NEU-12` · Evidenzklasse: Soll (**nicht kompiliert**)

Begründung: Schließt alle Signatur- und Importfehler aus `N-12` (`Duration`, `CommitHandle`, `VecDeque`, `DetMap`, `AlignedBuffer`-Kollision, `DynSnapshot::get_many_sorted`, fehlende `CodecError`-Varianten, `MAX_LOCKED_VAULT_BYTES` in `-types`) und ergänzt alle neuen Typen, Felder und Traits aus `D-NEU-1`..`D-NEU-12`. **Hinweis: Signaturen sind statisch gegen Rust 1.89.0 (Edition 2021) geprüft, jedoch nicht kompiliert.**

  

```rust
//! Revidiertes Delta-Signatur-Skelett (Rust 1.89.0, Edition 2021 — NICHT KOMPILIERT).
//! Behebt alle Signatur-/Import-Mängel aus N-12 und ergänzt D-NEU-1..D-NEU-12.

// ── 1. Delta `crates/contextra-types` (einzige Konstantenquelle R-14) ─────────
pub const MAX_KEY_BYTES: usize = 128;                // [F] PII-freie Struktur-Schlüssel (INV-KEY-1)
pub const PT_FANOUT: usize = 32;                     // [P] Strukturteilender B-Baum-Fanout
pub const PT_ENTRY_BYTES: usize = 48;                // [F] Größe PointerEntry
pub const KEYRUN_MAX_BASE_SHARDS_MICRO: usize = 6;   // [F]
pub const KEYRUN_MAX_BASE_SHARDS_EDGE: usize = 10;   // [F]
pub const KEYRUN_MAX_BASE_SHARDS_BASE: usize = 16;   // [F]
pub const MAX_LIVE_KEYS_MICRO: u64 = 250_000;        // [P]
pub const MAX_LIVE_KEYS_EDGE: u64 = 1_500_000;       // [P]
pub const MAX_LIVE_KEYS_BASE: u64 = 10_000_000;      // [P]
pub const MAX_WRITERS_MICRO: usize = 256;            // [P]
pub const MAX_WRITERS_EDGE: usize = 1_024;           // [P]
pub const MAX_WRITERS_BASE: usize = 4_096;           // [P]
pub const MAX_ACTIVE_SNAPSHOTS_MICRO: u32 = 16;      // [P]
pub const MAX_ACTIVE_SNAPSHOTS_EDGE: u32 = 64;       // [P]
pub const MAX_ACTIVE_SNAPSHOTS_BASE: u32 = 256;      // [P]
pub const SCRUB_INTERVAL_DAYS_MICRO: u32 = 30;       // [P]
pub const SCRUB_INTERVAL_DAYS_EDGE: u32 = 14;        // [P]
pub const SCRUB_INTERVAL_DAYS_BASE: u32 = 14;        // [P]
pub const SCRUB_INTERVAL_DAYS_REGULATED: u32 = 7;    // [P]
pub const SCRUB_RATE_MIB_S_MICRO: u32 = 2;           // [P]
pub const SCRUB_RATE_MIB_S_EDGE: u32 = 8;            // [P]
pub const SCRUB_RATE_MIB_S_BASE: u32 = 32;           // [P]
pub const SCRUB_RATE_MIB_S_REGULATED: u32 = 16;      // [P]
pub const MAX_LOCKED_VAULT_BYTES: usize = 524_288;   // [F] kanonisch in -types (R-14)
pub const MAX_EINTR_RETRIES: u32 = 16;               // [F]

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct WriterId(core::num::NonZeroU64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[repr(u8)]
pub enum DegradedCause { NoSpace = 1, QuotaExceeded = 2, ReadOnlyFilesystem = 3 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[repr(u8)]
pub enum RollbackAnchorKind { None = 0, Tpm2NvCounter = 1, EmmcRpmb = 2, ExternalAnchor = 3 }

// ── 2. Delta `crates/contextra-crypto` (Hardware-Rollback-Anker F-16) ─────────
pub trait MonotonicRollbackAnchor: Send + Sync {
    #[must_use]
    fn kind(&self) -> RollbackAnchorKind;
    fn read_counter(&self) -> contextra_types::Result<u64>;
    /// Inkrementiert den Hardware-Zähler atomar um +1 und liefert den neuen Stand.
    fn increment_counter(&self) -> contextra_types::Result<u64>;
}

// ── 3. Delta `crates/contextra-sys` (kein O_DIRECT|O_CREAT, STATX_DIOALIGN) ───
// `MAX_LOCKED_VAULT_BYTES` wird aus `contextra_types` re-exportiert (kein Duplikat).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostFingerprintInputs {
    pub boot_id: [u8; 16],
    pub machine_id: [u8; 16],
    pub vmgen_id: [u8; 16],
    pub statfs_fsid: [u64; 2],
}

/// Öffnet ausschließlich bestehende Datei mit `O_DIRECT` (nie `O_DIRECT|O_CREAT`, Bug #218049).
pub fn open_direct_readwrite_existing(path: &std::path::Path) -> std::io::Result<std::fs::File>; // Rumpf entfällt
pub fn probe_dio_alignment(file: &std::fs::File) -> std::io::Result<Option<u32>>; // Rumpf entfällt (STATX_DIOALIGN)
pub fn read_host_fingerprint_inputs(data_dir: &std::path::Path) -> std::io::Result<HostFingerprintInputs>; // Rumpf entfällt

// ── 4. Korrekturen `crates/contextra-ports` (N-12: fehlender Duration-Import) ─
// Ergänze am Dateikopf von `contextra-ports`: `use core::time::Duration;`
// Ersetze in `Vfs9`: `open_direct` ohne `create`-Flag durch `open_direct_existing(&self, path: &Path, write: bool) -> Result<Box<dyn VfsFile9>>;`
// Ergänze in `Vfs9`: `fn create_dir_durable(&self, dir: &Path) -> Result<bool>;` (true = Elternverzeichnis gesynct)
// Ergänze in `Vfs9`: `fn host_fingerprint(&self, dir: &Path) -> Result<[u8; 16]>;`

// ── 5. Korrekturen & Ergänzungen `crates/contextra-store` (Format 9S) ─────────
// Import-Fix (N-12):
//   use std::collections::VecDeque;
//   use contextra_ports::CommitHandle;
//   use contextra_types::DetMap;
//   (Entfernt die doppelte `pub struct AlignedBuffer`-Definition in `index.rs`; nutzt ausschließlich
//    `contextra_sys::direct_io::AlignedBuffer`!)

/// Kompakter kanonischer Struktur-Schlüssel (`<= MAX_KEY_BYTES`, 24 B inline, Spill > 24 B).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SmallKey {
    inline: [u8; 24],
    heap: Option<Box<[u8]>>,
    len: u8,
}

impl SmallKey {
    pub fn try_from_slice(bytes: &[u8]) -> Result<Self, CommitRefused>; // Rumpf entfällt
    #[must_use]
    pub fn as_slice(&self) -> &[u8]; // Rumpf entfällt
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum CommitRefused {
    #[error("commit lane {lane} is full (retry after {retry_after_ms} ms)")]
    LaneFull { lane: u8, retry_after_ms: u32 },
    #[error("keyspace limit reached ({live_keys}/{max_keys} keys)")]
    KeyspaceFull { live_keys: u64, max_keys: u64 },
    #[error("pointer table hard cap reached (retry after {retry_after_ms} ms)")]
    PointerTableFull { retry_after_ms: u32 },
    #[error("writer idempotency table full ({max_writers} writers)")]
    WriterTableFull { max_writers: usize },
    #[error("checkpoint metadata budget exceeded")]
    CheckpointBudgetExceeded,
    #[error("memory budget exhausted in pool {pool}")]
    BudgetExhausted { pool: &'static str },
    #[error("record size {bytes} exceeds profile limit {limit}")]
    RecordTooLarge { bytes: usize, limit: u32 },
    #[error("key length {bytes} exceeds MAX_KEY_BYTES ({limit})")]
    KeyTooLarge { bytes: usize, limit: usize },
    #[error("store is in read-only degraded mode ({cause:?})")]
    ReadOnlyDegraded { cause: DegradedCause },
    #[error("store is poisoned after sync failure; cold reload required")]
    Poisoned,
    #[error("store is draining or closed")]
    ShuttingDown,
    #[error("invalid batch: {0}")]
    InvalidBatch(&'static str),
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum RejectReason {
    #[error("optimistic concurrency conflict: expected {expected:?}, actual {actual:?}")]
    VersionConflict { expected: Option<KeyVersion>, actual: Option<KeyVersion> },
    #[error("stale writer epoch {got} < active {active}")]
    StaleWriterEpoch { got: u16, active: u16 },
    #[error("idempotency sequence {seq} already superseded by watermark {watermark}")]
    IdempotencySequenceSuperseded { seq: u64, watermark: u64 },
    #[error("idempotency sequence gap: expected {expected}, got {got}")]
    IdempotencySequenceGap { expected: u64, got: u64 },
    #[error("idempotency retry payload hash mismatch for seq {seq}")]
    IdempotencyPayloadMismatch { seq: u64 },
    #[error("target key or subject is under an active erasure gate")]
    Erased,
    #[error("storage space or quota exhausted; switched to ReadOnlyDegraded")]
    NoSpace,
    #[error("filesystem mounted read-only (EROFS)")]
    ReadOnlyFilesystem,
    #[error("store is shutting down")]
    Closed,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum CodecError {
    #[error("truncated buffer: needed {needed} bytes, got {actual}")]
    Truncated { needed: usize, actual: usize },
    #[error("invalid magic bytes")]
    BadMagic,
    #[error("unsupported format version {found}")]
    UnsupportedVersion { found: u32 },
    #[error("unsupported profile id {raw}")]
    UnsupportedProfile { raw: u32 },
    #[error("unknown incompatible feature flags: 0x{bits:08x}")]
    UnknownIncompatFlags { bits: u32 },
    #[error("unknown flag bit 0x{raw:02x}")]
    UnknownFlagBit { raw: u8 },
    #[error("non-zero reserved bytes at offset {offset}")]
    NonZeroReserved { offset: usize },
    #[error("checksum or chain mismatch at offset {offset}")]
    ChecksumMismatch { offset: u64 },
    #[error("invalid enum discriminant {value} for {field}")]
    InvalidDiscriminant { field: &'static str, value: u64 },
}

// Ergänzte Varianten in `StoreError`:
//   ReadOnlyFilesystem,
//   FdExhausted,
//   SnapshotLimitReached { max: u32 },
//   ColdReloadRequiresDirectIo { fs_class: FsClass },
//   MissingCheckpoint { ckpt_id: u64 },
//   RollbackDetected { on_disk: u64, anchor: u64 },
//   EraseBlockedByLeakedSnapshot { active_leases: u32 },

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WriterToken {
    pub writer_id: WriterId,
    pub writer_epoch: u16,
    pub writer_seq: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrubMode { Normal, Thorough }

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ScrubReport {
    pub segments_checked: u64,
    pub bytes_checked: u64,
    pub derived_rebuilt: u64,
    pub corrupt_truth_segments: Vec<SegmentId>,
    pub completed_epoch_s: u64,
}

/// Geordneter Basis-Shard (`<= MAX_FILE_BYTES`, disjunktes Intervall `[min_key, max_key]`).
#[derive(Debug, Clone)]
pub struct KeyRunShard {
    pub handle: KeyRunHandle,
    pub min_key: SmallKey,
    pub max_key: SmallKey,
}

/// Revidiertes `KeyRunSet` (`D-NEU-9`): disjunkte Basis-Shards + <= 4 Deltas.
pub struct KeyRunSet {
    base_shards: Vec<KeyRunShard>, // len <= KEYRUN_MAX_BASE_SHARDS, sortiert & disjunkt
    deltas: Vec<KeyRunHandle>,     // len <= KEYRUN_MAX_DELTAS
}

/// Leihender Key-Only-Cursor (0 Wert-Log-I/O, 0 Heap-Allocs).
pub struct KeyOnlyCursor<'s> { _life: core::marker::PhantomData<&'s ()> }

impl KeyOnlyCursor<'_> {
    pub fn advance(&mut self) -> StoreResult<Option<(&[u8], CommitSeq, KeyVersion)>>; // Rumpf entfällt
    pub fn seek(&mut self, target: &[u8]) -> StoreResult<()>; // Rumpf entfällt
}

// Signatur-Angleichung `DynSnapshot::get_many_sorted` (N-12: 0 Allocs wie `Snapshot`):
//   pub fn get_many_sorted(&self, keys: &[&[u8]], out: &mut [Option<RecordRef>]) -> StoreResult<()>;
// Ergänzte Methoden auf `Store<P>` und `DynStore`:
//   pub fn register_writer(&self, writer_id: WriterId, epoch: u16) -> StoreResult<()>;
//   pub fn degraded_cause(&self) -> Option<DegradedCause>;
//   pub fn scrub_now(&self, mode: ScrubMode) -> StoreResult<ScrubReport>;
// Ergänzte Methode auf `Snapshot<'s, P>` / `DynSnapshot<'s>`:
//   pub fn cursor_keys_only<'a>(&'a self, range: KeyRange<'a>, stop: &'a (dyn Fn() -> bool + Send + Sync)) -> StoreResult<KeyOnlyCursor<'a>>;
// Ergänzte Postmortem-Felder in `OpenReport`:
//   pub parent_dir_synced: bool,
//   pub cold_reload_supported: bool,
//   pub clone_or_move_detected: bool,
//   pub rollback_anchor_active: bool,
//   pub torn_activation_headers_discarded: u64,
//   pub x_recompute_tail_truncations: u64,
//   pub sync_dir_warnings: u64,
//   pub corrupt_truth_segments: u64,
// Ergänzte Postmortem-Felder in `StoreStats`:
//   pub live_keys: u64,
//   pub keyspace_utilization_bps: u16,
//   pub base_shard_count: u8,
//   pub degraded_cause: Option<DegradedCause>,
//   pub last_poison_errno: Option<i32>,
//   pub last_poison_op: Option<&'static str>,
//   pub scrub_corrupt_segments: u64,
//   pub last_scrub_epoch_s: u64,
```

---

### PATCH 9S-11 — §7 — INSERT-AFTER `…und tests/arch/tests/arch.rs.`

Befunde: `F-15` · Entscheidung: neu: `D-NEU-12` · Evidenzklasse: Soll

Begründung: Schließt die fehlende crash-sichere Migrations-, Abbruch- und Downgrade-Spezifikation für den Übergang von Format 8 zu Format 9S sowie für künftige Formatwechsel ab Release 1.0.

  

#### Crash-sichere Side-by-Side-Migration (Format 8 → Format 9S) und Downgrade-Schutz (`INV-MIG-1`)

1. **Verbot von In-Place-Migration:** Das Werkzeug `contextra migrate --from <v8_dir> --to <v9_dir> --profile <P>` öffnet `<v8_dir>` unter exklusivem `.dirlock` ausschließlich lesend und legt `<v9_dir>` als neues Zielverzeichnis an (Vorab-Platzprüfung `free_bytes >= 1,25 · size(v8_dir) + RESERVE`, sonst Abbruch ohne Mutation). Offene Löschaufträge oder Quarantäne-Reste in `<v8_dir>` erzwingen Abbruch (`PendingErasuresMustFinishFirst`).
    
2. **Verifikationspass vor Cutover:** Nach dem Streamen aller lebenden Einträge, Collections, Generationen und `erased_through`-Wasserstände führt `migrate` einen vollständigen Lesepass über `<v9_dir>` durch (Schlüsselzahl, sortierter BLAKE3-Gesamtdigest, `erased_through_v9 >= erased_through_v8`), schließt `<v9_dir>` sauber (`clean_state = 1`) und schreibt anschließend `MIGRATION_COMPLETE` + `fsync` + `sync_dir(<v9_dir>)`.
    
3. **Abbruch & Rückfall:** Fehlt `MIGRATION_COMPLETE` nach einem Stromausfall oder Fehler, bleibt `<v8_dir>` 100 % unverändert und sofort wieder mit Format 8 nutzbar; `<v9_dir>` wird verworfen. Bei Platzmangel auf `Micro` (32 GB eMMC) erfolgt der Umstieg über verschlüsselten HPKE-Export/-Import (`SPEC §9.1`).
    
4. **Downgrade-Schutz:** Format-8-Binärdateien lehnen Format-9S-Verzeichnisse (ohne `MANIFEST`, mit `store.sb`) fail-closed ab, ohne Dateien anzulegen. Innerhalb von Format 9+ verhindern `store.sb.min_reader_format` und unbekannte `incompat_flags`-Bits das Öffnen mit älteren Binaries deterministisch (`UnsupportedStoreVersion`).
    

---

### PATCH 9S-12 — §9 & §10 — INSERT-AFTER `…in contextra-simd/-engine.)_`

Befunde: `F-10`–`F-17`, `H-02`, `H-03`, `H-05`, `H-06`, `H-07`, `H-08`, `N-01`–`N-13` · Entscheidung: neu: `D-NEU-1`–`D-NEU-12` · Evidenzklasse: Soll

Begründung: Ergänzt Test- und Messplan von 9S um `RT-15..RT-24`, alle neuen `CrashVfsFormat9Ext`-Fehlermodi, 3 zusätzliche Fuzzer sowie `EXP-8`, `EXP-9` und erweiterte WiscKey-Lastfälle in `M3`/`EXP-1`.

  

#### Ergänzung zu §9 (Fehlerinjektion, Red-Team `RT-15..RT-24` & Fuzzing)

- **Red-Team-Erweiterung:** Neben `RT-01`..`RT-14` sind `RT-15` bis `RT-24` (§6.6) als rote Tests vor der Implementierung anzulegen und vor Abschluss von Welle 2 grün nachzuweisen.
    
- **`ExtendedFaultMode`****-Erweiterung in** **`CrashVfsFormat9Ext`****:** `TornHeaderPage { sector_mask }`, `ReorderedPayloadSectors { page_mask }`, `LostWrite`, `MisdirectedRead`, `RemountReadOnlyErofs`, `QuotaExceededEdquot`, `FdExhaustionEmfile`, `DirectIoUnsupportedEinval`, `VmSnapshotClone`, `HardwareRollbackMismatch`, `UnlinkedParentDir`.
    
- **Zusätzliche Cargo-Fuzz-Targets (gesamt 9):** `fuzz_writer_idempotency_replay`, `fuzz_keyrun_shard_merge`, `fuzz_torn_tail_recovery` (je ≥ 1 h in CI-Nightly).
    

#### Ergänzung zu §10 (Erweiterte WiscKey-, Scrubbing- und Basis-Shard-Experimente)

|****ID****|****Hardware****|****Aufbau & Last****|****Numerisches Abnahmekriterium & Kippbedingung****|
|---|---|---|---|
|**`EXP-1`** **(erweitert)**|R0, R1, R2|Zusätzlich 80/20-Zipf-Hot/Cold-Overwrite-Last (50 % Updates) und 3.800–4.200-B-Wertklippen-Sweep|Geräte-WA `≤ 3,5×` (`Edge`/`Standard`), `≤ 4,0×` (`Micro`), Space-Amp `≤ 2,0×`. Kipp: Space-Amp > 2,2× → `RELOCATE_DEAD_RATIO_BPS` von `5_000` auf `3_500` kalibrieren.|
|**`M3`** **(erweitert)**|R0, R1, R2|Zusätzlich **Value-Range-Scan** (500 & 10.000 Keys **inkl. Werte** nach Random-Overwrite) mit `ScanCursor` QD4-Prefetch|Key-only-Scan `≤ 80 µs`; Value-Range-Scan (500) `≤ 2,5× redb` auf NVMe. Kipp: > 3,0× → `prefetch_depth` von 16 auf 32 anheben.|
|**`EXP-8`** **(neu)**|R0 (eMMC), R2 (Orin)|Hintergrund-Scrub (`2 / 8 MiB/s`, `O_DIRECT` + `RWF_DONTCACHE`) parallel zu 50 QPS L1-Suche|L1-p99-Anstieg `≤ +10 %`, 0 B Flash-Write-Delta in `/sys/block/*/stat`. Kipp: L1-p99 > +10 % auf R0 → Rate auf `512 KiB/s` und strikt auf Ladefenster `battery >= 50 %`.|
|**`EXP-9`** **(neu)**|R0, R1, R2|Basis-Shard-Merge (`KEYRUN_MAX_BASE_SHARDS`) unter monotonen vs. gleichförmigen 200-B-Updates bei 80 % `MAX_LIVE_KEYS`|`KeyRun`-Merge-WA-Beitrag `≤ +0,30×` (Dokumentlast) / `≤ +0,50×` (200-B-Last), kein Shard > `MAX_FILE_BYTES`. Kipp: > +0,50× → L1-Zwischenebene oder F2 evaluieren.|

---

### PATCH 9S-13 — §11.3 — REPLACE Nr. 8

Befunde: `F-12`, `N-07`, `N-12` · Entscheidung: neu: `D-NEU-9` · Evidenzklasse: Statisch geprüft / Herleitung

Begründung: Korrigiert die fehlerhafte 56-B-Angabe in Nr. 8 auf die nachgerechneten Werte (`64 B` netto bei Hash / `80 B` netto mit `32-B-SmallKey`, real `~122,4 B`/Schlüssel bei 70 % B-Baum-Füllgrad).

  

8. **Konstantenwahl der** **`PointerTable`** **und Basis-Shards:** Fanout 32 mit 48-B-`PointerEntry` und 32-B-`SmallKey` (`<= 128 B`, 24 B inline) ergibt rechnerisch **80 B netto** bzw. bei ~~70 % B-Baum-Füllgrad inkl. Innenknoten real **~~122,4 B je Schlüssel** im RAM (bereits mit reinem 16-B-Hash wären es 64 B netto bzw. ~98,5 B real, nicht 56 B). Daraus folgen ~17,1k (`Micro`, 2 MiB), ~68,5k (`Edge`, 8 MiB) bzw. ~548,3k (`Standard`, 64 MiB) Schlüssel je Delta-Flush vor Auslösen von `needs_flush()`. Sowohl Fanout als auch `MAX_LIVE_KEYS` und die `KeyRun`-Sondierung ohne Bloom-Filter (`<= 10` Blöcke über 1 Basis-Shard + 4 Deltas) sind noch nicht auf Zielhardware gemessen; `M3` und `EXP-9` kalibrieren beide Parameter (`D-207` E5, `D-NEU-9`).
    

---

## L5 — Einsatzbereite Patches für `docs/SPEC.md`

---

### PATCH SPEC-01 — Kopfzeile — REPLACE

Befunde: `N-12` · Entscheidung: `D-209` + neu: `D-NEU-1`–`D-NEU-12` · Evidenzklasse: Statisch geprüft

Begründung: Beseitigt den internen Widerspruch zwischen der Kopfzeile („aktiv `D-180` bis `D-208`“) und den bereits normativen Verweisen auf `D-209` in §5.3–§5.9 sowie den neuen Store-Entscheidungen `D-NEU-1`–`D-NEU-12`.

  

_Stand: 2026-12-19 · Code-Basis:_ _`HEAD 6cfc1d437`_ _· Entscheidungsregister:_ _`docs/ENTSCHEIDUNGEN.md`_ _(Rev. 23, aktiv_ _`D-180`_ _bis_ _`D-209`__, Revisionspaket_ _`D-NEU-1`_ _bis_ _`D-NEU-12`__)_

  

---

### PATCH SPEC-02 — §2.5 — REPLACE Tabelle „Einsatzprofile“

Befunde: `F-12`, `F-13`, `F-14`, `N-01`, `N-07` · Entscheidung: neu: `D-NEU-7`, `D-NEU-9`, `D-NEU-11` · Evidenzklasse: Soll

Begründung: Ergänzt die vollständige Profil-Tabelle um die harten Schlüsselraum-, Basis-Shard-, Writer-Idempotenz-, Hardware-Rollback- und Scrub-Parameter (`INV-CAP-1`, `INV-IDEM-2`, `INV-SCRUB-1`). Alle bestehenden Budgetgrenzen (`≤ 0,88 · max_ram_mb`) bleiben voll gewahrt.

  

|**Eigenschaft**|**`Micro` (1.1+)**|**`Edge`**|**`Standard` / `Base`**|**`Regulated`**|
|---|---|---|---|---|
|Referenzhardware|R0 (Cortex-A, 1 GB, eMMC)|R2 (Jetson Orin NX 16 GB, NVMe)|R1 (x86_64 IPC, ≥ 16 GB, NVMe)|R1 / R2 (Pflege, Klinik, öffentl. Raum)|
|Hartes `max_ram_mb`|`128 MiB` (`97` geplant, `112` Grenze)|`512 MiB` (`332` geplant, `450` Grenze)|`4.096 MiB` (`2.232` geplant, `3.604` Grenze)|wie `Standard`|
|Zeigertabelle (Flush / Hard-Cap inkl. gepinnter Knoten)|`2 MiB` / `4 MiB`|`8 MiB` / `16 MiB`|`64 MiB` / `128 MiB`|`64 MiB` / `128 MiB`|
|`MAX_LIVE_KEYS` `[P]` / `KEYRUN_MAX_BASE_SHARDS` `[F]`|`250.000` / `6`|`1.500.000` / `10`|`10.000.000` / `16`|`10.000.000` / `16`|
|`MAX_WRITERS` (Idempotenz, 64 B/Writer) `[P]`|`256` (`16 KiB`)|`1.024` (`64 KiB`)|`4.096` (`256 KiB`)|`4.096` (`256 KiB`)|
|Umlagern und Indexbau, Spitze|`8 MiB`|`32 MiB`|`128 MiB`|`128 MiB`|
|S3-FIFO Cache (`O_DIRECT`)|`16 MiB` (`2` Shards)|`64 MiB` (`8` Shards)|`512 MiB` (`32` Shards)|`512 MiB` (`32` Shards)|
|Vektor-RAM-Kappe (nur SQ8 + Topologie)|Flat SQ8 (`≤ 28 MiB`, Ziel `≤ 50k×384d ≈ 18,3 MiB`)|SQ8 + ACORN-1 (`≤ 72 MiB`, `100k×384d`)|SQ8 + ACORN-γ (`≤ 512 MiB`, `≤ 500k×384d`)|wie `Standard`|
|`MAX_FILE_BYTES` `[F]`|`4 MiB`|`16 MiB`|`64 MiB`|`64 MiB`|
|`LOG_SEGMENT_BYTES` `[F]`|`2 MiB`|`8 MiB`|`32 MiB`|`32 MiB`|
|`MAX_RECORD_BYTES` `[F]`|`256 KiB`|`1 MiB`|`4 MiB`|`4 MiB`|
|`erase_reserve_bytes` `[F]`|`≥ 16 MiB`|`≥ 64 MiB` (Vorgabe `128 MiB`)|optional (`≥ 192 MiB` wenn an)|**`≥ 192 MiB`** **(Pflicht)**|
|Durability & Log-Schutz|`Synced` + Kette|`Synced` + Kette (opt. AEAD)|`Synced` + Kette + AEAD|**`Synced`** **+ Kette + AEAD (Pflicht)**|
|Hintergrund-Scrub (`O_DIRECT` + `RWF_DONTCACHE`) `[P]`|alle `30 d` (`2 MiB/s`)|alle `14 d` (`8 MiB/s`)|alle `14 d` (`32 MiB/s`)|alle `7 d` (`16 MiB/s`)|
|Verschlüsselung & Argon2id|Opt. (`19 MiB, t=3, p=1`)|Empf. (`64 MiB, t=3, p=4`/TPM2)|Standard (`64 MiB, t=3, p=4`)|**Pflicht** (TPM2 Signed PCR + Recovery)|
|Hardware-Rollback-Anker (`INV-ROLLBACK-1`)|optional (eMMC RPMB)|optional (fTPM OP-TEE)|optional (TPM2-NV)|**Pflicht bei HW-Unterstützung**|
|`SameDevicePolicy` (`D-191`)|`Warn`|`Warn`|`Allow`|**`Reject`**|
|Offline-Frist für Höchstfristen (`OFFLINE_PII_GRACE`)|7 Tage Boot-Zeit|7 Tage Boot-Zeit|7 Tage Boot-Zeit|**0 Tage** (sperren bis zur Uhrbestätigung)|
|Löschfrist nach Rückzug `[P]`|7 Tage|7 Tage|7 Tage|**24 Stunden**|
|CoW-FS (`btrfs`/`ZFS`)|abgelehnt|abgelehnt|abgelehnt (Ausnahme `allow_cow_fs`)|**abgelehnt**|
|`ComputePool`-Threads|`1`|`≤ 2`|automatisch|`≤ 2`|
|Hintergrund-I/O-Limit `[P]`|`8 MiB/s`|`32 MiB/s`|`None`|`32 MiB/s`|
|WA-Alarm / TBW-Schutz|`WA > 4` + Tages-TBW|`WA > 6` + Tages-TBW|`WA > 8`|`WA > 8`|
|Löschmodus & Nachweis|Physisch (`Purged`)|Physisch + opt. Subject-DEK|Subject-DEK + Physisch|**Subject-DEK + Ed25519-Proof + Audit**|

---

### PATCH SPEC-03 — §4.1 & §4.2 — INSERT-AFTER `…Zeile INV-CFG-2`

Befunde: `F-10`–`F-17`, `H-02`–`H-05`, `N-01`–`N-11` · Entscheidung: neu: `D-NEU-1`–`D-NEU-12` · Evidenzklasse: Soll

Begründung: Ergänzt `R-10` um `EROFS`/`EDQUOT`/`EMFILE`/`ESTALE` und fügt die 11 neuen Store-Invarianten in das Invariantenregister §4.2 ein, ohne bestehende Zusagen zu lockern.

  

**Ergänzung zu** **`R-10`** **(I/O-Fehlerpfade,** **`D-NEU-10`****):**

  

- `EROFS` (z. B. `ext4 errors=remount-ro`) ⇒ sofort `ReadOnlyDegraded` (`DegradedCause::ReadOnlyFilesystem`); Lesen bis `confirmed_seq` bleibt offen, reguläre Writes **und** `erase` lehnen mit `ReadOnlyFilesystem` ab.
    
- `EDQUOT` ⇒ identisch zu `ENOSPC` (`RESERVE` freigeben, `ReadOnlyDegraded` mit `DegradedCause::QuotaExceeded`).
    
- `EMFILE`/`ENFILE`/`ENOMEM` ⇒ `Retryable` ohne Poisoning; `reserved_emergency_fd` sichert `prepare_shutdown`. `ESTALE` ⇒ sofort `Poisoned`.
    

**Ergänzung zur Tabelle in §4.2 (Vollständiges Invariantenregister):**

  

|**Kürzel**|**Invariante**|
|---|---|
|`INV-LOG-4`|`XXH3-64` (`X`) nutzt den rein `store_id`-abhängigen Seed mit `commit_seq = 0`; `K` bindet `(rec_seq_i ‖ X_i)`; Recovery berechnet `X` über alle Rumpfbytes jedes Records neu (`D-NEU-1`, `D-NEU-3`).|
|`INV-LOG-5`|Kein Frame wird vor `fdatasync` des 4-KiB-`SegmentHeader` geschrieben; beweisbar unbestätigte Torn-Activation-Header werden ohne ID-Wiederverwendung entfernt (`D-NEU-2`).|
|`INV-PUB-3`|Jedes neu angelegte Verzeichnis inkl. Elternverzeichnis von `data_dir` wird vor erster Bestätigung per `sync_dir` gesichert; ein valider neuerer Superblock-Slot fällt bei defektem Checkpoint nie still auf den älteren Slot zurück (`D-NEU-6`).|
|`INV-RECOVER-3`|`reload_cold()` nach Sync-Fehler liest ausschließlich über verifiziertes, nicht auf Buffered I/O zurückfallendes `O_DIRECT` (`D-NEU-5`).|
|`INV-DELETE-6`|Unbestätigte Bytes hinter einem Log-Abriss werden beim Öffnen per `ftruncate(o) + fsync` entfernt und unter `INV-DELETE-5` fristgebunden umgelagert; `Purged` erst nach Freigabe aller offenen Alt-FDs (`FileLease`) und `subjects.kdb`-Altslot-Überschreiben (`D-NEU-4`, `D-NEU-10`).|
|`INV-IDEM-2`|_(Zusage-Erweiterung zu_ _`INV-IDEM-1`__)_ Raten- und zeitunabhängige Idempotenz je `(writer_id, writer_epoch)` über monotone `writer_seq` + `last_batch_hash`; abweichende Nutzlasten oder veraltete Epochen scheitern fail-closed (`D-NEU-7`).|
|`INV-KEY-1`|Index-Schlüssel sind kanonische, PII-freie Struktur-Schlüssel (`≤ 128 B`) in lexikografischer Ordnung; `KeyRun`-Blöcke und Record-`key_box` sind unter `Store-DEK`-AEAD geschützt (`D-NEU-8`).|
|`INV-CAP-1`|Gesamtschlüsselraum (`MAX_LIVE_KEYS`), Basis-Shards, `PointerTable` (inkl. gepinnter Pfadkopien) und alle Checkpoint-TLVs tragen harte Profil-Obergrenzen mit typisierter Ablehnung vor Disk-I/O (`D-NEU-9`).|
|`INV-SCRUB-1`|Versiegelte Segmente werden zyklisch ohne Flash-Schreibverschleiß gescrubbt; ableitbare Schichten heilen aus dem Log, beschädigte Wahrheitssegmente werden persistent markiert und in FADE/`verify-erased` fail-closed abgewiesen (`D-NEU-11`).|
|`INV-MIG-1`|Formatmigrationen laufen ausschließlich Side-by-Side bei unveränderter Quelle; `min_reader_format` und `incompat_flags` sperren Downgrades fail-closed (`D-NEU-12`).|
|`INV-ROLLBACK-1`|`boot_epoch` steigt bei jedem `boot_id`-, `last_host_fingerprint`- (VMGenID/FS-UUID), Crash- oder `CLOCK_BOOTTIME`-Rücksprung; bei aktivem `HW_ROLLBACK_ANCHOR` scheitern ältere Datenträgerstände fail-closed (`D-NEU-12`).|

---

### PATCH SPEC-04 — §5.1 — INSERT-AFTER `…Notfall-Fallback in D-207 §1.5, D-208 §2).`

Befunde: `F-01`–`F-05`, `F-17`, `H-01`, `H-04`, `H-08` · Entscheidung: neu: `D-NEU-4`, `D-NEU-5`, `D-NEU-6`, `D-NEU-10` · Evidenzklasse: Statisch geprüft / Soll

Begründung: Überführt alle Format-8-Befunde als verbindliche Härtungsaufgaben in den Format-8-Pfad, falls die Abnahme `B-539`/`AB-1..6` zugunsten von Format 8 entschieden wird.

  

- **Verbindliche Härtungspflichten für Format 8 (Audit-Paket, Pflicht vor Release 1.0 bei Bestehen von** **`AB-1..6`****):**
    
    1. **Quarantäne-Durability & -Frist (****`F-01`****,** **`F-02`****,** **`NEU-S-01`****):** `discard_quarantine` und `scan_and_prune_quarantine` müssen nach jedem `remove_file` zwingend `sync_dir` ausführen und Fehler typisiert (`ErasureIoStage::QuarantineSyncDir`) propagieren; die Aufbewahrungsfrist wird persistent über BootClock statt flüchtiger RAM-Wanduhr geführt.
        
    2. **`write_atomic`****-Ausgang &** **`PendingDelete`****-Backoff (****`F-03`****,** **`F-04`****,** **`NEU-S-02`****):** `write_atomic` unterscheidet typisiert zwischen Vor-`rename`-Fehler und `CommittedDirSyncFailed`; `PendingDelete` nutzt bei Dauerfehlern exponentiellen Backoff (`100 ms..30 s`) statt Busy-Retry.
        
    3. **`AppendFile::rollback_error`** **(****`H-01`****,** **`NEU-S-03`****):** Jedes `EIO` (und jeder Fehler mit potenzieller Berührung einer Seite `< committed_len`) vergiftet das Handle sofort ohne Fortsetzung auf demselben FD (`fsyncgate`).
        
    4. **Erstanlage, Errno-Matrix & bekannte Code-Defekte (****`H-04`****,** **`F-05`****,** **`F-17`****,** **`NEU-S-14..16`****):** Elternverzeichnis-`sync_dir` bei Erstanlage, `sync_dir`-Warnungen im `OpenReport`, Behandlung von `EROFS`/`EDQUOT`/`EMFILE`/`EINTR`/`ESTALE`, Abbruchlimit in `erase_compact_tick`, `OutputGuard` im Recovery-Spill und Cancel-sicheres `close()`.
        

---

### PATCH SPEC-05 — §5.2 & §5.3 — REPLACE

Befunde: `F-10`, `F-15`, `H-06`, `N-01`, `N-02`, `N-03`, `N-12` · Entscheidung: neu: `D-NEU-1`, `D-NEU-3`, `D-NEU-8`, `D-NEU-9`, `D-NEU-12` · Evidenzklasse: Soll

Begründung: Synchronisiert SPEC §5.2/§5.3 mit dem revidierten Format-9S-Design (`.dirlock` statt `LOCK`, bereichs-partitionierte Basis-Shards, PII-freie Struktur-Schlüssel unter `Store-DEK`-AEAD, `store_id`-only `X`-Seed, Side-by-Side-Migration & Downgrade-Schutz).

  

### 5.2 Zielarchitektur: ein Log, ein Index, ein Publikationspunkt (Soll 1.0)

1. **Wert-Log als einzige Wahrheit.** Jeder Commit ist ein Frame im anfügenden Log (`Kind 1`); umgelagerte kalte Records liegen in getrennten `Kind 2`-Segmenten. Jeder Inhalt steht genau einmal auf der Platte; Text und `f32`-Vektor liegen im selben Record.
    
2. **Schlüsselindex mit Zeigern.** Eine strukturteilende Zeigertabelle im RAM (`PointerTable`), höchstens vier Delta-Läufe und bis zu `KEYRUN_MAX_BASE_SHARDS` (`6 / 10 / 16`) bereichs-partitionierte, disjunkte Basis-Shards auf der Platte (je Datei `≤ MAX_FILE_BYTES`, `INV-ENOSPC-1`, `INV-CAP-1`). Werte bis 128 Byte ohne Personenbezug liegen direkt im Index.
    
3. **Superblock als einziger Publikationspunkt.** `store.sb` hat zwei 4-KiB-Plätze und zeigt auf `ckpt-<id>.cckp`. Dateien tragen einmalige Namen und sind unsichtbar, bis ein Platz umschaltet. Es gibt kein Manifest und kein `rename`.
    
4. **Indizes sind Cache.** Text, Vektor, Graph, Metadaten und Sichtbarkeit werden gespeichert, aber nie vorausgesetzt. Fehlt eine Datei oder passt ihr Digest oder Fingerabdruck nicht, öffnet der Store trotzdem und baut die Schicht aus dem Log nach (`INV-CACHE-1`).
    
5. **Keine stille Lockerung:** Sichtbarkeit, Rechte, Taint und Löschsperren sind vollständig, bevor der erste Treffer herausgeht. Bis dahin meldet die Suche `degraded_signals` (`INV-CACHE-2`).
    
6. **Zwei eigene Threads.** Ein Commit-Thread schreibt das Log, ein Wartungs-Thread versiegelt, lagert um, scrubbt und veröffentlicht. Der Store hängt nicht von `tokio` ab.
    

**Wahrheit:** Log-Segmente (`log-*.cseg`), Löschsperren, Writer-Wasserstände und Zähler im Checkpoint, Schlüssel unter `keys/`. Alles andere ist ableitbar.

  

### 5.3 Dateien und Formate (Soll, Zielformat 9)

|**Datei**|**Inhalt**|**Schutz**|
|---|---|---|
|`store.sb`|zwei 4-KiB-Plätze: Generation, `store_id`, `min_reader_format`, Verweis auf Checkpoint, `boot_epoch`, `last_boot_id`, `last_host_fingerprint`, `erased_through`, `hw_rollback_counter`, Scrub-Zähler, Schließzustand|BLAKE3-256 (`H`), dazu keyed BLAKE3 (`M`) bei Verschlüsselung|
|`ckpt-<id>.cckp`|Dateiliste (`SegmentTable` inkl. Basis-Shard-Grenzen, Löschtermine, Korruptions-Flag), Nachspielpunkt, Zähler, Collections, Löschsperren, `WriterIdempotencyTable`, Uhren-Zuordnung, Cache-/Register-/Pin-/Scrub-Listen|BLAKE3-256 (`D`), Wert auch im Superblock|
|`log-<id>.cseg`|Segmentkopf und Frames; Art `1` („Log“, heiß) oder Art `2` („umgelagert“, kalt)|BLAKE3-128-Kette `K` über `(rec_seq_i ‖ X_i)`, `X` je Record, adressgebundener `M_rec` in Art 2|
|`idx-<id>.cseg`|Schlüssellauf (Basis-Shard/Delta, Art 3) oder Index-Cache (Art 4)|`XXH3-64` bzw. `Store-DEK`-AEAD je 4-KiB-Block|
|`keys/`|`keys.hdr`, `subjects.kdb` mit zwei Plätzen|AEAD, Epochen-Schlüssel|
|`RESERVE`, `.dirlock`|Platzreserve, exklusive Verzeichnissperre|–|

- **Frame:** 64-Byte-Kopf (inkl. `writer_id`, `writer_epoch`, `writer_seq`, `durable_seq`), Records, 16-Byte-Kette `K`. `K` bindet den Frame-Kopf, die physische Adresse `(seg_id, off)` sowie `(rec_seq_i ‖ X_i)` aller enthaltenen Records, nicht deren Rumpfbytes (`D-209`, `D-NEU-1`); beim Öffnen berechnet Recovery `X` über alle Rumpfbytes jedes Records verpflichtend neu (`INV-LOG-4`). Eine Gruppe endet an einer 4-KiB-Grenze; bestätigte Seiten werden nie überschrieben (`INV-LOG-1`).
    
- **Record:** Einheit des Lesens und Verschlüsselns. Der 104-Byte-Kopf nennt `CommitSeq`, Collection, Generation, `subject_id`, Quelle, `dek_id`, Boot-Epoche (`u64`), Boot-Zeit, `index_key_hash`, `XXH3-64` `X` (Seed **ausschließlich aus** **`store_id`**, `commit_seq = 0` im Prüfsummen-Input → echte Vorberechnung im Aufrufer-Thread und bitgleiche Übertragung bei FADE-Umlagerung in neue Segmente, `D-NEU-3`) und in Art-2-Segmenten den immer adressgebundenen `M_rec` (keyed bei Verschlüsselung, unkeyed `CTX-MREC-PLAIN-V9` ohne Verschlüsselung). Verschlüsselte Records trennen die `Store-DEK`-geschützte `key_box` vom `Subject-DEK`-Wert-Chiffrat (`D-NEU-8`).
    
- **Schlüssel im Index (****`INV-KEY-1`****):** `PointerTable` und `KeyRun` speichern PII-freie kanonische Struktur-Schlüssel (`≤ 128 B`) in lexikografischer Ordnung für `O(log N)`-Range-Scans (`cursor`, `seek`) und Präfix-Kompression; at-rest sind alle `KeyRun`-4-KiB-Blöcke unter dem `Store-DEK` AEAD-verschlüsselt.
    
- **Versionierung, Migration & Downgrade-Schutz (****`INV-MIG-1`****,** **`D-NEU-12`****):** Unbekannte `incompat_flags`, `min_reader_format > supported` oder unbekannte Pflichteinträge im Checkpoint führen fail-closed zu `UnsupportedStoreVersion`. Migrationen (ab Release 1.0 verpflichtend) laufen ausschließlich Side-by-Side (`contextra migrate --from <alt> --to <neu>`) bei unveränderter Quelle mit vollständigem Verifikationspass und `MIGRATION_COMPLETE`-Marker; ein Abbruch erlaubt den verlustfreien Rückfall auf die Quelle.
    

---

### PATCH SPEC-06 — §5.4 — REPLACE Punkt „Ergebnis“ & INSERT Admission-Punkt

Befunde: `F-12`, `F-13`, `N-07` · Entscheidung: neu: `D-NEU-7`, `D-NEU-9` · Evidenzklasse: Soll

Begründung: Ersetzt die ratenabhängige 65.536-Schlüssel-Regel durch Writer-Wasserstand-Idempotenz (`INV-IDEM-2`) und ergänzt die harte Profil-Admission-Control (`INV-CAP-1`).

  

- **Ergebnis & Idempotenz (****`INV-IDEM-1`****,** **`INV-IDEM-2`****, Zusage-Erweiterung):** `Committed`, `Rejected` (sicher nicht geschrieben) oder `DurabilityOutcomeUnknown`. Im dritten Fall wiederholt der Schreiber mit derselben `WriterToken { writer_id, writer_epoch, writer_seq }`. Der Store führt je registriertem Writer (`MAX_WRITERS = 256 / 1.024 / 4.096`, `16 / 64 / 256 KiB` im Checkpoint TLV 6) einen raten- und zeitunabhängigen Wasserstand samt `last_batch_hash`: Identische Wiederholungen werden unabhängig von Zwischenlast oder Neustart dedupliziert (`deduplicated = true`), abweichende Nutzlasten (`IdempotencyPayloadMismatch`), Sequenzlücken oder veraltete Epochen (`StaleWriterEpoch`) werden fail-closed abgelehnt.
    
- **Zulassungskontrolle (****`INV-CAP-1`****):** Überschreitet ein Commit `MAX_LIVE_KEYS`, `POINTER_TABLE_HARD_CAP` (inkl. durch aktive Snapshots gepinnter Pfadkopien) oder eine Checkpoint-TLV-Kappe, lehnt `Store::commit` vor jedem Disk-I/O typisiert ab (`CommitRefused::KeyspaceFull` / `PointerTableFull` / `CheckpointBudgetExceeded`); `Delete` und `erase` bleiben stets zulässig.
    

---

### PATCH SPEC-07 — §5.5 — REPLACE

Befunde: `F-10`, `F-11`, `F-16`, `H-02`, `H-03`, `H-04`, `H-05`, `N-04`, `N-05`, `N-06`, `N-09`, `N-11` · Entscheidung: neu: `D-NEU-1`, `D-NEU-2`, `D-NEU-4`, `D-NEU-5`, `D-NEU-6`, `D-NEU-12` · Evidenzklasse: Soll

Begründung: Integriert die vollständige Erstanlage-`sync_dir`-Kette, das Superblock-Fallback-Verbot bei validem Slot, die lückenlose Log-Ende-Regel (inkl. `X`-Neuberechnung, Torn-Header-Beweis und `ftruncate(o)`), die VM-Klon-/Rollback-Prüfung und das strikte `O_DIRECT`-Gebot für `reload_cold()`.

  

### 5.5 Öffnen, Log-Ende und Fehlerzustand (Soll, `D-183`, `D-199`, `D-NEU-1..6`, `D-NEU-12`)

- **Erstanlage & Öffnen (****`INV-PUB-3`****,** **`INV-ROLLBACK-1`****):** Bei Erstanlage sichert der Store jedes neu erzeugte Verzeichnis bis einschließlich des Elternverzeichnisses von `data_dir` sowie `keys/` per `sync_dir`, bevor der erste Commit bestätigt wird. Beim Öffnen: `.dirlock` → CoW-/`STATX_DIOALIGN`-Prüfung → `store.sb` A/B (`H`, `M`, max `gen`; ein Rückfall auf den älteren Slot ist **ausschließlich** erlaubt, wenn der neuere Slot selbst ein ungültiges `H`/`M` trägt, niemals bei validem Slot und defektem/fehlendem Checkpoint) → optionaler `HW_ROLLBACK_ANCHOR`-Abgleich → `subjects.kdb`-Altslot-Abschluss → Checkpoint → gesamte Log-Kette ab dem Nachspielpunkt prüfen und nachspielen → Waisen entfernen (`unlink` + `sync_dir`) → `boot_epoch`-Erhöhung bei Wechsel von `boot_id`, `last_host_fingerprint` (VMGenID/FS-UUID), `clean_state == 0` oder `CLOCK_BOOTTIME`-Rücksprung → Löschsperren → `fdatasync` → `store.sb(clean=0)` → sichtbar.
    
- **Log-Ende ohne Wahlmöglichkeit (****`INV-LOG-2`****,** **`INV-LOG-4`****,** **`INV-LOG-5`****,** **`INV-DELETE-6`****):**
    
    1. Jedes neue Log-Segment persistiert seinen 4-KiB-`SegmentHeader` per `fdatasync` **vor** der ersten Commit-Gruppe. Ein non-zero-Segmentkopf mit ungültigem `H` gilt genau dann als beweisbar unbestätigter Torn-Activation-Header (und wird ohne Wiederverwendung der `SegmentId` per `unlink + sync_dir` entfernt), wenn er das höchste Segment ist, nicht im Checkpoint steht, `clean_state == 0` (oder `log_end_seg < seg_id`) gilt und ab Offset 4.096 kein gültiger `CFR9`-Frame liegt; jeder andere ungültige Kopf ist `LogCorruption`.
        
    2. Recovery prüft an Offset `o` für jedes Record `C`, `K` (inkl. `rec_seq_i ‖ X_i`) **und** berechnet `X` über alle Rumpfbytes neu. Versagt eine Prüfung und trägt ein späterer 4-KiB-Frame gültiges `C` mit `durable_seq >= s`, oder gilt `s <= ckpt_seq`, oder nennt ein aktiviertes Folgesegment eine andere Kette, sind bestätigte Daten beschädigt (`LogCorruption`, `INV-LOG-2`).
        
    3. Andernfalls ist es ein beweisbar nie bestätigter Abriss bei `o`: Der Store kürzt das Segment sofort per `ftruncate(o) + fsync` (0 PII-Reste in aktiven Dateien), merkt es in `SegmentTable` unter `INV-DELETE-5` zur fristgerechten Umlagerung vor, öffnet ein neues Segment `seg_id + 1` und meldet den Vorgang im `OpenReport`.
        
- **Nach einem Sync-Fehler (****`fsyncgate`****,** **`INV-RECOVER-3`****):** Kein zweiter `fdatasync`-Versuch. Der Store ist `Poisoned`, Schreiben gesperrt, Lesen bis `confirmed_seq` bleibt offen. Wieder schreibbar wird er nur durch `reload_cold()`: alle FDs schließen, RAM verwerfen, Log-Ende **strikt via verifiziertem** **`O_DIRECT`** lesen, neues Segment beginnen. Fehlt echtes, nicht auf Buffered I/O zurückfallendes `O_DIRECT` (z. B. `tmpfs`, `btrfs`, `ZFS`, `ext4 data=journal`), scheitert `reload_cold()` fail-closed (`ColdReloadRequiresDirectIo`).
    
- **Herunterfahren (****`prepare_shutdown(budget) -> ShutdownReport`****):** Hintergrundarbeit abbrechen → Annahme schließen, bei `EMFILE` `reserved_emergency_fd` freigeben → P0 zuerst leeren → letzte Gruppe sichern → Checkpoint im Budget → `store.sb(clean=1)`.
    

---

### PATCH SPEC-08 — §5.6 & §5.7 — REPLACE

Befunde: `F-14`, `F-17`, `H-02`, `H-07`, `H-08`, `N-02`, `N-03`, `N-09`, `N-10`, `N-13` · Entscheidung: neu: `D-NEU-3`, `D-NEU-5`, `D-NEU-8`, `D-NEU-10`, `D-NEU-11` · Evidenzklasse: Soll

Begründung: Aktualisiert FADE (Hot/Cold, `key_box`, `store_id`-only `X`, fail-closed bei Bitrot), ergänzt Scrubbing (`INV-SCRUB-1`) und Errno-Semantik, schränkt den `O_DIRECT`-Fallback sauber ein, regelt `Snapshot`-Revocation und erweitert `contextra doctor` unter Beibehaltung der 6-Punkte-Nummerierung in §5.7.

  

### 5.6 Umlagern, Scrubbing, Flash-Schutz und voller Datenträger (Soll, `D-201`, `D-NEU-8..11`)

- **Umlagern statt Verdichten (Hot/Cold-Trennung):** Ein Segment wird in ein neues `Kind 2`-Segment umgeschrieben, wenn mindestens die Hälfte seiner Bytes tot ist (`RELOCATE_DEAD_RATIO_BPS = 5_000` [P]) oder sein Löschtermin (inkl. abgerissener Segmente nach `INV-DELETE-6`) erreicht ist. Lebende Wert-Chiffrate wandern unverändert ohne `Subject-DEK`; `X` bleibt dank des rein `store_id`-abhängigen Seeds unverändert; FADE liest zum `KeyRunShard`-Update nur die `Store-DEK`-geschützte `key_box` und berechnet das adressgebundene `M_rec` am Zielort neu. Fehlt der `Store-DEK` oder ist ein Quellsegment bitrot-korrupt, bricht FADE fail-closed ab (`InvalidKey` / `LogCorruption`).
    
- **Hintergrund-Scrubbing (****`INV-SCRUB-1`****):** `ctx-maint` prüft alle versiegelten Segmente zyklisch (`30 / 14 / 14 / 7 d`, gedrosselt auf `2 / 8 / 32 / 16 MiB/s`) via `O_DIRECT` + `RWF_DONTCACHE` bei 0 B Flash-Schreibverschleiß. Defekte `Kind 3/4`-Dateien werden aus dem Log neu gebaut; defekte `Kind 1/2`-Wahrheitssegmente werden persistent markiert, alarmiert und in FADE/`verify-erased` fail-closed behandelt.
    
- **Löschfrist &** **`INV-ENOSPC-1`** **/ Fehlerklassen:** Zurückgezogene und abgerissene Daten werden spätestens nach 24 h (`Regulated`) oder 7 Tagen (sonst) physisch entfernt (`INV-DELETE-5/6`). `RESERVE` sichert `erase` bei `ENOSPC` und `EDQUOT`; bei `EROFS` (`ext4 errors=remount-ro`) wechselt der Store in `ReadOnlyDegraded` (`DegradedCause::ReadOnlyFilesystem`) und lehnt auch `erase` typisiert ab. `EMFILE`/`ENFILE`/`ENOMEM` vergiften den Store nicht. Btrfs, ZFS, FAT, Netzwerk-, FUSE-Dateisysteme und `ext4 data=journal` werden abgelehnt (`allow_cow_fs` nur in `Standard` ohne `INV-ENOSPC-1`/`INV-RECOVER-3`).
    
- **Flash, Energie & Rückstau (****`PressureMonitor`****):** Zähler für physisch geschriebene Bytes, Tagesbudget, Hintergrund-I/O-Limit, Pause unter `battery_low = 15 %` [P]; `Normal` → `Elevated` (100) → `Critical` (500).
    

### 5.7 Lesepfad, RAM-Budget und `contextra doctor` (`D-196`, `D-201`, `D-NEU-5`, `D-NEU-10`, `D-NEU-11`)

1. **`O_DIRECT`** **für versiegelte Dateien**, 4-KiB-ausgerichtet (verifiziert via `STATX_DIOALIGN`, nie mit `O_DIRECT | O_CREAT` angelegt), über den 128-B-`CachePadded` S3-FIFO-Cache. Streaming, Umlagerung und Scrubbing nutzen `RWF_DONTCACHE` (Linux ≥ 6.14); Top-`3·k`-Rerank und wertlesende `ScanCursor`-Läufe nutzen sortiertes QD4-Batch-Prefetch (`cursor_keys_only()` 0 Wert-Log-I/O). Ein gemeldeter Rückfall auf gepuffertes `pread` ist nur im regulären Lesepfad von Testumgebungen (`allow_buffered_fallback_for_tests`, in `Regulated` verboten) zulässig und deaktiviert `reload_cold()` (`INV-RECOVER-3`).
    
2. **`mmap`** **gibt es nicht**, auch nicht als Schalter. Kein `io_uring`.
    
3. **Lesen ohne Sperre (****`INV-VIEW-2`****) & Lease-Revocation:** Ein `Snapshot` hält `Arc<StoreView>` höchstens `SNAPSHOT_LEASE_SECS = 30 s` [P]. `get`, `cursor` (alle 64 Schritte und vor Block-I/O) und `log_scan` prüfen `pin_revoked` und Deadline und liefern nach Ablauf deterministisch `SnapshotExpired`. Das Löschgate wird live geprüft (`INV-DELETE-2`); DSGVO-`Purged` wartet auf vollständige Freigabe aller Alt-`FileLease`s (`INV-DELETE-6`).
    
4. **Vektoren:** Im RAM liegen nur SQ8-Codes, Parameter und Graphtopologie (**56,5 MiB real** bei 100.000 × 384 d: 38,1 MiB SQ8 + ~18,4 MiB HNSW-Topologie `m = 16`, passt in die `Edge`-Kappe von 72 MiB, `D-208`). `f32` wird für die Top-`3·k` aus dem Record gelesen; derselbe Lesevorgang liefert den Anzeigetext.
    
5. **Budget als Typ:** Große Puffer entstehen nur gegen eine Reservierung im `BudgetLedger` (`INV-MEM-1`), und alle wachsenden Strukturen unterliegen den harten Profil-Kappen (`INV-CAP-1`). Die Summe aller Teilbudgets bleibt `≤ 0,88 · max_ram_mb`; ab 80 % schrumpft der Cache und die Reflexion pausiert.
    
6. **`contextra doctor`** prüft `/proc/mounts` (`barrier=1`, `data=ordered`, Warnung/Ablehnung bei `data=journal` oder `errors=continue`), `/sys/block/<dev>/queue/{fua,write_cache,logical_block_size,hw_sector_size,atomic_write_unit_min,atomic_write_unit_max}`, `statx(STATX_DIOALIGN)`, die echte `fsync`-Latenz (Warnung `< 20 µs`) sowie optional `--scrub-thorough`.
    

---

### PATCH SPEC-09 — §5.9 — REPLACE Nr. 4

Befunde: `F-10`, `N-03` · Entscheidung: `D-209` präzisiert durch neu: `D-NEU-1`, `D-NEU-3` · Evidenzklasse: Soll _(Zusage-Korrektur)_

Begründung: Korrigiert den fehlerhaften `X`-Seed (`store_id ‖ segment_id` brach FADE und Vorberechnung) auf `store_id`-only mit `commit_seq = 0` und verankert die zwingende Recovery-Neuberechnung von `X` (`INV-LOG-4`).

  

4. **Prüfsummen belasten den Commit-Thread nicht, Recovery prüft vollständig (****`INV-LOG-4`****, Zusage-Korrektur zu** **`D-209`****).** `XXH3-64` (`X`) je Record nutzt einen **rein** **`store_id`****-abhängigen** Seed (`BLAKE3("CTX-X-SEED-V9" ‖ store_id)[0..8]`) und nullt `commit_seq`, `X` und `M_rec` im Prüfsummen-Input; nur so berechnet der **Aufrufer-Thread** `X` tatsächlich vorab (er kennt weder `commit_seq` noch `segment_id`), und die FADE-Umlagerung überträgt `X` bitgleich in neue Art-2-Segmente. Die Frame-Kette `K` bindet den Frame-Kopf, die Adresse `(seg_id, off)` sowie `(rec_seq_i ‖ X_i)` aller Records, nicht deren Rumpfbytes (`O(64 + 16·r)` auf `ctx-commit`). Beim Öffnen berechnet Recovery `X` verpflichtend über alle Rumpfbytes jedes Records neu, sodass umgeordnete oder abgeschnittene mittlere Rumpfseiten deterministisch erkannt werden (`F-10`). In Art-2-Segmenten bindet `M_rec` die Zieladresse sowohl verschlüsselt (`Store-DEK`) als auch unverschlüsselt (`CTX-MREC-PLAIN-V9`).
    

---

### PATCH SPEC-10 — §9.2 — INSERT-AFTER Punkt 3 (`…auf Flash keine Wirkung zusichert.`)

Befunde: `H-03`, `N-05`, `N-06`, `H-08`, `F-14`, `F-16` · Entscheidung: neu: `D-NEU-4`, `D-NEU-6`, `D-NEU-10`, `D-NEU-11`, `D-NEU-12` · Evidenzklasse: Soll

Begründung: Verankert Tail-Truncate unbestätigter Abrisse, `subjects.kdb`-Altslot-Crash-Nachlauf, `FileLease`-Freigabepflicht vor `Purged`, Fail-Closed-Verhalten bei Bitrot und den optionalen Hardware-Rollback-Anker direkt im Löschkapitel.

  

- **Abgeschnittene Log-Enden, Schlüssel-Altslot, FD-Freigabe & Rollback-Schutz (****`INV-DELETE-6`****,** **`INV-ROLLBACK-1`****):** (a) Unbestätigte Bytes hinter einem Crash-Abriss werden beim Öffnen sofort per `ftruncate(o) + fsync` aus der aktiven Datei entfernt und das Segment fristgebunden (`INV-DELETE-5`) umgelagert; (b) bricht eine `subjects.kdb`-Rotation zwischen Epochen-Switch und Altslot-Überschreiben ab, vollendet `Store::open()` das Überschreiben + `fsync` vor der ersten Operation; (c) `Purged` und `DeletionProofV4` werden erst ausgestellt, wenn kein aktiver `FileLease`/Alt-FD mehr auf Altdateien zeigt und alle Quellsegmente prüfsummenfrei verarbeitet wurden (Bitrot im Quellsegment bricht fail-closed ab); (d) in `Regulated` sichert ein optionaler `MonotonicRollbackAnchor` (TPM2-NV / eMMC-RPMB) `erased_through` zusätzlich gegen Block-Image-Zurückspielen ab.
    

---

### PATCH SPEC-11 — §10.1 & §10.2 — INSERT-AFTER `…sowie echte deutsche Korpora (GermanQuAD, MIRACL-de, GerDaLIR, BEIR).` & UPDATE Gate A-1/A-4

Befunde: `N-08`, `F-10`–`F-17`, `H-02`–`H-08`, `N-01`–`N-13` · Entscheidung: neu: `D-NEU-1`–`D-NEU-12` · Evidenzklasse: Soll

Begründung: Dokumentiert die Loom-/Shuttle-Modellgrenzen in §10.1 und ergänzt Gate A-1/A-4 um `RT-15`..`RT-24`, Scrubbing-Gate, Migration-Gate und die Format-8-Härtungspflichten.

  

**Loom-/Shuttle-Grenzen (****`§10.1`****-Ergänzung):** Loom 0.7.3 prüft 2–3 Threads unter C11 ohne Load-Buffering (`SeqCst` wie `AcqRel`, kein `Condvar::wait_timeout`, kein gemischtes `unpark`+`Condvar`), Shuttle 0.9.10 prüft 4–8 Threads probabilistisch unter Sequential Consistency; Syscall-, `O_DIRECT`- und Stromausfall-Semantik werden daher zwingend ergänzend über TSan, `CrashVfsFormat9Ext`, LazyFS und `dm-log-writes`/`dm-flakey` verifiziert.

  

**Ergänzung in §10.2 Gate A (Zeilen A-1 und A-4):**

  

- **A-1:** Zusätzlich `RT-15`..`RT-24` grün (`TornHeaderPage`, `ReorderedPayloadSectors`, `dm-flakey` `EIO` + `reload_cold`, `EROFS`/`EDQUOT`/`EMFILE`, `subjects.kdb`-Altslot-Crash, Migration-Abbruch + Downgrade-Sperre).
    
- **A-4:** Bei Format-8-Pfad zusätzlich alle Format-8-Härtungsaufgaben (`F-01..F-05`, `H-01`, `H-04`, `F-17`, `NEU-S-01..03`, `NEU-S-14..16`) grün; bei Format-9S-Pfad zusätzlich `EXP-8` (Scrub), `EXP-9` (Basis-Shard-Merge) und erweitertes `M3` (Value-Range-Scan) grün.
    

---

### PATCH SPEC-12 — Anhang A — REPLACE Zeilen `IDEMPOTENCY_WINDOW`, `MAX_LOCKED_VAULT_BYTES` & INSERT-AFTER `PRESSURE_WAL_ELEVATED / CRITICAL`

Befunde: `F-12`, `F-13`, `F-14`, `N-01`, `N-02`, `N-07`, `N-12` · Entscheidung: neu: `D-NEU-7`, `D-NEU-8`, `D-NEU-9`, `D-NEU-10`, `D-NEU-11` · Evidenzklasse: Soll

Begründung: Aktualisiert Anhang A um die neuen Profil-Kappen, `MAX_KEY_BYTES`, `MAX_WRITERS_*`, `KEYRUN_MAX_BASE_SHARDS_*`, `SCRUB_*`, `MAX_EINTR_RETRIES` und verortet `MAX_LOCKED_VAULT_BYTES` kanonisch in `contextra-types` (`R-14`).

  

|**Name**|**Typ**|**Wert**|**Status**|**Begründung**|
|---|---|---|---|---|
|`MAX_KEY_BYTES`|`usize`|`128`|`[F]`|Obergrenze kanonischer, PII-freier Struktur-Schlüssel im geordneten Index (`INV-KEY-1`, `D-NEU-8`).|
|`KEYRUN_MAX_BASE_SHARDS_MICRO / EDGE / BASE`|`usize`|`6 / 10 / 16`|`[F]`|Bereichs-partitionierte Basis-Shards je `≤ MAX_FILE_BYTES` (`INV-ENOSPC-1`, `INV-CAP-1`, `D-NEU-9`).|
|`MAX_LIVE_KEYS_MICRO / EDGE / BASE`|`u64`|`250_000 / 1_500_000 / 10_000_000`|`[P]`|Harte Gesamtschlüsselraum-Obergrenze (`CommitRefused::KeyspaceFull`, `INV-CAP-1`, `D-NEU-9`); Kalibrierziel: `M4`/`EXP-9` auf R0/R2/R1.|
|`MAX_WRITERS_MICRO / EDGE / BASE`|`usize`|`256 / 1_024 / 4_096`|`[P]`|Registrierte Writer in `WriterIdempotencyTable` (`64 B/Writer` = `16/64/256 KiB` im Checkpoint TLV 6, ersetzt zählbasiertes `IDEMPOTENCY_WINDOW`, `INV-IDEM-2`, `D-NEU-7`); Kalibrierziel: `M4` auf R0/R2/R1.|
|`MAX_ACTIVE_SNAPSHOTS_MICRO / EDGE / BASE`|`u32`|`16 / 64 / 256`|`[P]`|Harte `PinRegistry`-Kappe (`INV-CAP-1`, `D-NEU-9`); Kalibrierziel: `M4` auf R0/R2/R1.|
|`SCRUB_INTERVAL_DAYS_MICRO / EDGE / BASE / REGULATED`|`u32`|`30 / 14 / 14 / 7`|`[P]`|Zyklus für 0-Write-Wear-Scrubbing (`INV-SCRUB-1`, `D-NEU-11`); Kalibrierziel: `EXP-8` auf R0/R2.|
|`SCRUB_RATE_MIB_S_MICRO / EDGE / BASE / REGULATED`|`u32`|`2 / 8 / 32 / 16`|`[P]`|Bandbreitengrenze für Hintergrund-Scrubbing (`EXP-8`, `D-NEU-11`); Kalibrierziel: L1-p99-Anstieg `≤ +10 %` auf R0/R2.|
|`MAX_LOCKED_VAULT_BYTES`|`usize`|`524_288`|`[F]`|Obergrenze des `mlock`-Vaults (512 KiB); kanonisch in `contextra-types` definiert, von `contextra-sys` re-exportiert (`R-14`, `N-12`).|
|`MAX_EINTR_RETRIES`|`u32`|`16`|`[F]`|Deterministische Retry-Obergrenze bei Signal-Unterbrechung (`EINTR`, `D-NEU-10`).|

---

## L6 — Test- und Messplan

### 6.1 Neue und geänderte Red-Team-Absturzfälle (`RT-01`..`RT-24`)

Die vollständige 24-Zeilen-Tabelle steht einsatzbereit in `PATCH 9S-05`. Gegenüber dem ursprünglichen 9S-Entwurf wurden **8 bestehende Fälle verschärft** (`RT-01` um Cache-Drop/Remount nach `reload_cold()`, `RT-02` um intakte Randseiten + fehlende mittlere Rumpfseite, `RT-05` um 100k Fremd-Commits + `batch_hash`-Mismatch + Stale-Epoch, `RT-07` um VM-Snapshot-Klon mit identischer `boot_id`, `RT-09` um Erstanlage-Eltern-`sync_dir` + Verbot des stillen SB-Fallbacks, `RT-10` um FD-Freigabe, `RT-13` um 35-s-Snapshot-Revocation + `Purged`-Haltepflicht, `RT-14` um Hardware-Rollback-Anker) und **10 neue Fälle (****`RT-15`** **bis** **`RT-24`****)** ergänzt.

  

### 6.2 Fehlerinjektionsmodell: Erweiterung von `CrashVfs` und `FaultFs`

Das bestehende `CrashVfs` (`contextra-testkit`) umfasst nach 9S §2.3 bisher `CrashPolicy::{DropUnsynced, TornTail, PartialNamespace, KeepAll, BitFlip, ReorderSectors}`. Für die vollständige Abdeckung von Format 8 (Härtung) und Format 9S fehlen elf gezielte Fehler- und Crash-Policies, die in `ExtendedFaultMode` (`CrashVfsFormat9Ext`) bzw. `FaultFs` ergänzt werden:

  

|**Neue `CrashPolicy` / `ExtendedFaultMode`**|**Modellierter Ausfallmechanismus**|**Abgesicherte Befunde & Tests**|
|---|---|---|
|`TornHeaderPage { sector_mask: u8 }`|Persistiert beliebige 512-B-Sektor-Teilmenge der 4-KiB-Seite 0 (`SegmentHeader` oder `store.sb`), Rest bleibt `0x00` oder Altinhalt.|`F-11`, `RT-16`|
|`ReorderedPayloadSectors { page_mask: u64 }`|Persistiert Seite 0 (`C`, `X`) und Endseite (`K`) eines Multi-Page-Frames, verwirft mittlere 4-KiB-Rumpfseiten.|`F-10`, `RT-02`|
|`FsyncEioCleanCache`|Injiziert `EIO` bei `fdatasync`/`fsync`, belässt Seiten im simulierten Page Cache als clean (`pread` sieht sie, `O_DIRECT` sieht Plattenstand), liefert zweiten `fdatasync` als `Ok(())`.|`H-01`, `H-02`, `RT-01`|
|`DirectIoUnsupportedEinval`|Lässt `open_direct` mit `EINVAL` scheitern und modelliert Bug `#218049` (legt Datei an bei unerlaubtem `O_DIRECT\|O_CREAT`).|`H-02`, `N-09`, `RT-18`|
|`LostWrite` & `MisdirectedRead`|Ignoriert einen bestätigten Write still bzw. lenkt einen Block-Read auf einen anderen Offset/Datei um.|`N-03`, `N-04`, `RT-04`, `RT-15`|
|`UnlinkedParentDir`|Lässt ungesyncte Verzeichnis-Einträge im Elternverzeichnis von `data_dir` beim Absturz verschwinden.|`H-04`, `RT-09`|
|`RemountReadOnlyErofs`|Schaltet alle mutierenden Syscalls ab Schritt `k` dauerhaft auf `EROFS` um (`ext4 errors=remount-ro`).|`F-17`, `RT-22`|
|`QuotaExceededEdquot`|Liefert `EDQUOT` ab konfigurierter Bytegrenze (prüft Gleichbehandlung mit `ENOSPC` inkl. `RESERVE`).|`F-17`, `RT-22`|
|`FdExhaustionEmfile { max_open_fds: usize }`|Begrenzt offene FDs deterministisch (`EMFILE`), prüft `reserved_emergency_fd` bei `prepare_shutdown`.|`F-17`, `RT-22`, `proc_fd_exhaustion.rs`|
|`VmSnapshotClone`|Dupliziert Verzeichnis + identische `boot_id`, wechselt `vmgen_id`/`fsid`, testet `boot_epoch`-Bump.|`H-05`, `N-11`, `RT-07`|
|`HardwareRollbackMismatch`|Stellt `SimRollbackAnchor` gegenüber `store.sb` um `1` (Crash-Toleranz) bzw. `>= 2` (Rollback-Veto) vor.|`F-16`, `RT-14`|

### 6.3 Orakel, Loom-/Shuttle- und Fuzz-Ziele

- **Deterministische Orakel:** (1) `AckLog::check_recovered` (alle quittierten Commits vorhanden, 0 halbe Commits, keine Lücken nach `reload_cold()` + Cache-Drop); (2) `BTreeMap` + `redb 5.0.1` Differenzorakel über `10⁶` zufällige Put/Delete/Cursor/Seek/FADE-Operationen; (3) 162-Zustands-Frame-Orakel (`F-10`) und 16-Zustands-Segmentkopf-Orakel (`F-11`); (4) `VerifyErasedOracle` (0 Treffer Stufe 1 + 2 nach jedem Crash-Schritt und Abriss-Truncate); (5) `CountingAlloc`-Orakel (0 Heap-Allocs im `cursor`, Peak `≤ Profilbudget`).
    
- **Loom 0.7.3 (DPOR, 2–3 Threads) & Shuttle 0.9.10 (2.000 PCT-Läufe, 4–8 Threads):** Laufen direkt auf `ViewCell<StoreView>`, `PointerTable`, `BudgetLedger`, `CommitQueue`, `PinRegistry` (inkl. `pin_revoked` vs. `Snapshot::drop` vs. `FileLease::is_released`) und `StoreGate` — unter strenger Einhaltung der in `PATCH 9S-06` dokumentierten Grenzen (kein `thread::unpark` + `Condvar`, kein Verlassen auf `SeqCst`-Vollständigkeit in Loom; Syscalls und Weak-Memory über TSan + reale Block-Layer-Tests kompensiert).
    
- **Cargo-Fuzz (9 Targets, je ≥ 1 h Nightly):** Bestehende 6 Targets (`fuzz_sb_decode`, `fuzz_seg_header`, `fuzz_cfr9_frame`, `fuzz_record_decode`, `fuzz_keyrun_block`, `fuzz_ckpt_decode`) plus 3 neue Targets (`fuzz_writer_idempotency_replay`, `fuzz_keyrun_shard_merge`, `fuzz_torn_tail_recovery`).
    

### 6.4 Experimente und Gate-Zuordnung (`G0–G5`, Abnahme `AB-1..6`)

|**Experiment / Nachweis**|**Zielgerät**|**Abnahmekriterium & Kippbedingung**|**Zuordnung Gate / Abnahme**|
|---|---|---|---|
|`EXP-1` (erweitert: Zipf-Hot/Cold + 4-KiB-Klippe)|R0, R1, R2|Geräte-WA `≤ 3,5×` (`Edge`/`Standard`), `≤ 4,0×` (`Micro`), Space-Amp `≤ 2,0×`. Kipp: Space-Amp > 2,2× → `RELOCATE_DEAD_RATIO_BPS = 3_500`.|`AB-5` (Format 8), **G3 / A-4** (Format 9S)|
|`EXP-2` (`pwrite+fdatasync` vs. `O_DIRECT\|RWF_DSYNC` + `key_box`-/`K`-CPU)|R0, R1, R2|Commit `≤ 1,2×` Roh-`fdatasync`, `K` < 2 % Latenz. Kipp: `key_box` > 5 % CPU bei 200 B → `KEY_SEPARATE_AEAD = 0` für `dek_id == 0`.|Vor Welle 1, **G3 / A-4**|
|`M3` (erweitert: Value-Range-Scan 500/10k)|R0, R1, R2|Key-only-Scan `≤ 80 µs`; Value-Range-Scan `≤ 2,5× redb`. Kipp: > 3,0× → `prefetch_depth = 32`.|`AB-4`, **G3 / A-5**|
|`EXP-8` (neu: Hintergrund-Scrub-Interferenz)|R0, R2|L1-p99-Anstieg `≤ +10 %`, 0 B Flash-Write-Delta. Kipp: > +10 % auf R0 → `512 KiB/s` & nur bei `battery >= 50 %`.|**G3 / A-4 / A-8**|
|`EXP-9` (neu: Basis-Shard-Merge-WA @80 % `MAX_LIVE_KEYS`)|R0, R1, R2|`KeyRun`-WA `≤ +0,30×` (Dokument) / `≤ +0,50×` (200 B), kein Shard `> MAX_FILE_BYTES`. Kipp: > +0,50× → L1-Level oder F2.|**G3 / A-4 / A-5**|
|`RT-01`..`RT-24` + LazyFS (≥ 3.500 ACKs) + `dm-log-writes`/`dm-flakey`|R1, R2|0 verlorene/halbe Commits, 0 PII-Reste, 100 % Errno-Matrix-Treue.|`AB-1..AB-3`, `AB-6`, **G2 / A-1 / A-7**|
|1.000 physische Stromtrennungen + 30-Tage-Replay|R0, R2|0 verlorene bestätigte Commits, 10/10 `doctor` sauber.|**G4 / G5 / Feldfreigabe (A-8)**|

### 6.5 Vorläufige Backlog-Zuordnungstabelle (`NEU-S-01`..`NEU-S-16`, keine `B-xxx`-Eigenvergabe)

|**Vorläufige ID**|**Format**|**Prio**|**Zugeordnete Befunde**|**Kernaufgabe**|**Gate**|
|---|---|---|---|---|---|
|`NEU-S-01`|8|P0|`F-01`, `F-02`|Format-8-Quarantäne: `sync_dir` fail-closed in `discard_quarantine`/`scan_and_prune_quarantine` + persistente BootClock-Frist|`AB-6` / A-7|
|`NEU-S-02`|8|P1|`F-03`, `F-04`|Format-8 `write_atomic` typisiert (`AtomicWriteOutcome`) + exponentieller Backoff in `PendingDelete`|`AB-3` / A-4|
|`NEU-S-03`|8|P0|`H-01`|Format-8 `AppendFile::rollback_error`: sofortiges Poisoning bei `EIO` und Teilseiten-Berührung|`AB-3` / A-1|
|`NEU-S-04`|9S|P0|`F-10`, `N-02`, `N-03`|Format-9S `codec`/`log`/`recovery`/`index`: `store_id`-only `X`, `K` über `(rec_seq_i ‖ X_i)`, Recovery-`X`-Neuberechnung, geordnete Struktur-Schlüssel + `key_box` (`RT-02`, `RT-15`, `RT-20`)|Welle 0/1, G2/A-1|
|`NEU-S-05`|9S|P0|`F-11`, `H-03`, `N-06`|Format-9S zweistufige Segmentaktivierung (`INV-LOG-5`), 4-Bedingungen-Torn-Header-Beweis, sofortiges `ftruncate(o) + fsync` + `INV-DELETE-5`-Markierung (`RT-16`, `RT-19`)|Welle 1, G2/A-1/A-7|
|`NEU-S-06`|beide|P0|`H-02`, `H-04`, `N-04`, `N-05`, `N-09`|Eltern-/Zwischenverzeichnis-`sync_dir`-Kette, Verbot des stillen SB-Fallbacks bei validem Slot, striktes `O_DIRECT` für `reload_cold()`, kein `O_DIRECT\|O_CREAT`, `subjects.kdb`-Altslot-Recovery (`RT-01`, `RT-09`, `RT-17`, `RT-18`)|Welle 0/1, G2/A-1/A-4|
|`NEU-S-07`|9S|P1|`F-12`, `H-06`, `N-01`, `N-07`|Bereichs-partitionierte Basis-`KeyRunShard`s (`≤ MAX_FILE_BYTES`), Überlappungs-Merge, Profil-Kappen (`MAX_LIVE_KEYS`, `POINTER_TABLE_HARD_CAP`, TLV-Kappen) (`RT-21`, `EXP-9`)|Welle 1/2, G2/A-4/A-5|
|`NEU-S-08`|9S|P1|`F-13`|Writer-Wasserstand-Idempotenz `(writer_id, writer_epoch, writer_seq)` + `last_batch_hash` in 0 Zusatzbytes im `CFR9`-Header (`RT-05`)|Welle 1, G2/A-1|
|`NEU-S-09`|beide|P1|`F-17`, `H-08`, `N-08`|Vollständige Syscall × Errno-Matrix (`EROFS`, `EDQUOT`, `EMFILE`, `EINTR`, `ENOMEM`, `ESTALE`, `EBUSY`), `reserved_emergency_fd`, `Snapshot`-Revocation vs. `Purged`-FD-Haltepflicht (`RT-13`, `RT-22`)|Welle 1/2, G2/A-4/A-7|
|`NEU-S-10`|beide|P1|`F-14`|0-Write-Wear-Hintergrund-Scrubber (`O_DIRECT` + `RWF_DONTCACHE`) + Einzelkopie-Korruptionsbehandlung (`RT-23`, `EXP-8`)|Welle 2, G3/A-4/A-8|
|`NEU-S-11`|beide|P1|`F-15`|Crash-sichere Side-by-Side-Migration `contextra migrate` (8 → 9S) + `min_reader_format`-Downgrade-Sperre (`RT-24`)|Welle 3 / vor 1.0|
|`NEU-S-12`|9S|P2|`F-16`, `H-05`, `N-11`|`last_host_fingerprint` (VMGenID/FS-UUID), strenger `boot_epoch`-Bump + optionaler `MonotonicRollbackAnchor` (TPM2-NV / eMMC-RPMB) (`RT-07`, `RT-14`)|Welle 2, G2/A-7|
|`NEU-S-13`|beide|P2|`F-05`, `H-07`, `N-10`, `N-13`|Hot/Cold-Trennung Kind 1/2, `ScanCursor` QD4-Prefetch, `doctor`-Block/Mount-Checks & Postmortem-Felder in `OpenReport`/`StoreStats` (`M3`, `EXP-1`)|Welle 2/3, G3/A-4/A-8|
|`NEU-S-14`|8|P1|§4 (`purge_lsm.rs`)|Format-8-Härtung: Iterations-Cap + monotone ID in `erase_compact_tick` gegen Endlosschleife|`AB-6` / S1-Härtung|
|`NEU-S-15`|8|P1|§4 (`lsm/recovery.rs`)|Format-8-Härtung: `OutputGuard` beim Recovery-Spill gegen Orphan-SSTables|`AB-3` / S1-Härtung|
|`NEU-S-16`|8|P2|§4 (`lsm/engine.rs`)|Format-8-Härtung: Cancel-sicheres `close()` nach Future-Drop|`AB-1` / S1-Härtung|

---

## L7 — Konsistenzmatrix

Für jede geänderte Konstante, Invariante, Datei, Byte-Struktur, Zustandsübergang und Fehlertyp listet die Matrix alle Fundstellen in 9S, SPEC sowie alle mitzuführenden Folgeänderungen außerhalb der beiden Zieldokumente:

|**Element**|**Patch in 9S**|**Patch in SPEC**|**Folgeänderungen außerhalb (Nachzugsliste)**|
|---|---|---|---|
|`X`-Seed (`store_id`-only, `commit_seq=0`) + `K` über `(rec_seq_i ‖ X_i)` + `M_rec` plain (`D-NEU-1/3`)|`9S-03`, `9S-04`, `9S-05`, `9S-09`|`SPEC-03`, `SPEC-05`, `SPEC-07`, `SPEC-09`|`D-207 §3.6.2/§3.6.4`, `D-209`, `contextra-store` Welle 0 `codec.rs` + `golden_v9/*`|
|Zweistufige Segmentaktivierung & Torn-Header-Beweis (`INV-LOG-5`, `D-NEU-2`)|`9S-03`, `9S-04`, `9S-05`|`SPEC-03`, `SPEC-07`|`D-207 §3.7.1`, `contextra-store` Welle 1 `log.rs`/`recovery.rs`, `contextra-testkit` `CrashVfsFormat9Ext`|
|Superblock-Layout 4.096 B (`min_reader_format`, `rollback_anchor_kind`, `hw_rollback_counter`, `last_host_fingerprint`, Scrub-Felder, `mac_m` `0..224`)|`9S-04`, `9S-05`, `9S-10`|`SPEC-05`, `SPEC-07`, `SPEC-10`|`D-207 §3.6.1`, `contextra-store` Welle 0 `codec.rs`, `tools/checks/docs_consistency.py`|
|Superblock-Fallback-Verbot (`INV-PUB-3`, `D-NEU-6`) + Eltern-`sync_dir`-Kette|`9S-02`, `9S-03`, `9S-05`|`SPEC-03`, `SPEC-04`, `SPEC-07`|`D-207 §3.7.3`, `contextra-sys/src/dir.rs`, `contextra-store` `recovery.rs`/`vfs.rs`|
|Striktes `O_DIRECT` für `reload_cold()` & kein `O_DIRECT\|O_CREAT` (`INV-RECOVER-3`, `D-NEU-5`)|`9S-03`, `9S-05`, `9S-07`, `9S-10`|`SPEC-03`, `SPEC-07`, `SPEC-08`|`D-207 §3.7.4`, `contextra-sys/src/direct_io.rs`, `contextra-ports` `Vfs9`, Store-`BACKLOG.md` (`B-546`)|
|Tail-Truncate `ftruncate(o) + fsync` & `subjects.kdb`-Altslot-Recovery (`INV-DELETE-6`, `D-NEU-4/6`)|`9S-03`, `9S-05`, `9S-09`|`SPEC-03`, `SPEC-04`, `SPEC-07`, `SPEC-10`|`D-207 §3.7.5`, `contextra-crypto` `SubjectKeyStore`, Format-8 `erasure/mod.rs` (`NEU-S-01`)|
|Geordnete PII-freie Struktur-Schlüssel (`MAX_KEY_BYTES=128`) + `Store-DEK`-AEAD `KeyRun` + `key_box` (`INV-KEY-1`, `D-NEU-8`)|`9S-01`, `9S-03`, `9S-04`, `9S-09`, `9S-10`|`SPEC-03`, `SPEC-05`, `SPEC-08`, `SPEC-12`|`D-207 §3.6.4/§3.6.5`, `contextra-types/src/constants.rs`, `contextra-engine::record`, Store-`BACKLOG.md` (`B-549`)|
|Bereichs-partitionierte Basis-Shards (`KEYRUN_MAX_BASE_SHARDS`), `MAX_LIVE_KEYS`, `POINTER_TABLE_HARD_CAP`, TLV-Kappen (`INV-CAP-1`, `D-NEU-9`)|`9S-01`, `9S-03`, `9S-04`, `9S-08`, `9S-10`, `9S-13`|`SPEC-02`, `SPEC-03`, `SPEC-05`, `SPEC-06`, `SPEC-12`|`D-207 §3.7.2/§3.7.3`, `contextra-types`, `contextra-store` `profile.rs`/`index.rs`/`commit.rs`|
|Writer-Wasserstand-Idempotenz `(writer_id, writer_epoch, writer_seq)` + `batch_hash` (`INV-IDEM-2`, `D-NEU-7`)|`9S-03`, `9S-04`, `9S-05`, `9S-10`|`SPEC-02`, `SPEC-03`, `SPEC-06`, `SPEC-12`|`D-207 §3.6.2/§3.6.6`, `contextra-types`, `contextra-engine/src/commit/`, `contextra-cli`|
|Syscall × Errno-Matrix (`EROFS`/`EDQUOT`/`EMFILE`/`EINTR`/`ENOMEM`/`ESTALE`/`EBUSY`) & `DegradedCause` (`D-NEU-10`)|`9S-05`, `9S-10`|`SPEC-03`, `SPEC-04`, `SPEC-08`|`D-207 §3.7.4`, `contextra-types`, `contextra-store` `error.rs`/`vfs.rs`, Format-8 `real_fs.rs`/`append_file.rs`/`pending.rs` (`NEU-S-02/03`)|
|`Snapshot`-Lease-Revocation vs. `Purged`-FD-Haltepflicht & Loom/Shuttle-Grenzen (`D-NEU-10`)|`9S-06`, `9S-09`, `9S-10`, `9S-12`|`SPEC-08`, `SPEC-10`, `SPEC-11`|`D-208 §5.3`, `contextra-store` `view.rs`/`erase.rs`, Format-8 `lsm/pins.rs`/`txn/pins.rs`|
|Hintergrund-Scrubbing (`INV-SCRUB-1`), Hot/Cold Kind 1/2, `doctor`-Checks & Postmortem-Felder (`D-NEU-11`)|`9S-01`, `9S-03`, `9S-08`, `9S-09`, `9S-10`, `9S-12`|`SPEC-02`, `SPEC-03`, `SPEC-08`, `SPEC-11`, `SPEC-12`|`D-207 §3.7.3`, `contextra-cli` (`doctor`), `contextra-bench` (`M3`/`EXP-1`/`EXP-8`/`EXP-9`)|
|Side-by-Side-Migration & Downgrade-Schutz (`INV-MIG-1`), `MonotonicRollbackAnchor` (`INV-ROLLBACK-1`, `D-NEU-12`)|`9S-03`, `9S-04`, `9S-10`, `9S-11`, `9S-12`|`SPEC-02`, `SPEC-03`, `SPEC-05`, `SPEC-10`, `SPEC-11`|`contextra-crypto` (`MonotonicRollbackAnchor`), `contextra-cli` (`migrate`), `capabilities.toml`, `deny.toml` (0 neue Pflicht-Crates in Ring 1)|
|Dateiname `.dirlock`, `MAX_LOCKED_VAULT_BYTES` in `-types`, `DynSnapshot::get_many_sorted`, `D-209`-Kopfzeile, `494 pub fn` in 9S §1 (`N-12`)|`9S-02`, `9S-03`, `9S-10` (+ 9S §1 Tab. `483→494`)|`SPEC-01`, `SPEC-05`, `SPEC-12`|`D-207 §3.6`, `contextra-types/src/constants.rs`, `contextra-sys/src/lib.rs`, `tools/checks/docs_consistency.py`|

---

## L8 — Restrisiko- und „Ungeprüft“-Liste

|**Kategorie**|**Offener Punkt / Restrisiko**|**Warum noch ungeprüft**|**Verantwortlich**|**Konkreter Prüfweg & Zeitpunkt**|
|---|---|---|---|---|
|**Lokaler Code-Abgleich (Format 8)**|Wörtliche Zeilenprüfung der im Kontextauszug nicht vollständig abgedruckten Format-8-Dateikörper (`erasure/mod.rs`, `io_seam/real_fs.rs`, `io_seam/append_file.rs`, `lsm/recovery.rs`, `wal/mfw5.rs`, `erasure/pending.rs` Konsument, `lsm/pins.rs`, `txn/pins.rs`, `proc_fd_exhaustion.rs`, `crash_vfs.rs`, `direct_io.rs`, `durable.rs`) sowie `D-207 §1.5/§3.6/§5.2`, `D-209`, `BACKLOG.md`, `capabilities.toml`, `deny.toml`|Lagen im vorliegenden Auszug nicht wörtlich vor (Halluzinationsschutz §10).|Store-Maintainer|Lokaler `git show 6cfc1d437` + `rg`-Check + Vergabe endgültiger `B-xxx`-IDs für `NEU-S-01..16` nach `D-194` **vor Beginn S1 / Welle 0**.|
|**Kompilier-Check**|Rust-1.89-Signaturen in `PATCH 9S-10` (`contextra-types`, `-crypto`, `-sys`, `-ports`, `-store`)|Statisch geprüft, nicht gegen `rustc 1.89.0` kompiliert.|Store-Maintainer|`cargo check --workspace --locked` + `trybuild` in **Welle 0**.|
|**Hardware (R0/R2)**|Echte Stromausfall-, Write-Cache-, FUA- und AWUPF-Semantik auf Cortex-A eMMC (R0) und Jetson Orin NVMe (R2) (`r1_confirmed = false`)|Kein Zielhardware-Zugriff; Consumer-Flash-Firmware kann Flushes umordnen oder cachen.|Hardware-/System-Team|`EXP-1`/`EXP-2` vor Welle 1 + **1.000 physische Stromtrennungen** auf R0 & R2 vor Feldfreigabe (`SPEC §10.2`).|
|**Hardware (Kernel)**|Linux `O_DIRECT`-Read-Verhalten nach `fdatasync`-`EIO` (`reload_cold()`) auf Zielkernel (JetPack L4T 6.8 vs. Mainline 6.14–6.17)|Kernel-FS-spezifisches `filemap`/IOMAP-Verhalten nur empirisch am Zielkernel abschließend beweisbar.|Store-Maintainer|`rt01` unter echtem `dm-flakey` (`error_writes`) + anschließendem Cache-Drop/Remount auf R1/R2 in **Welle 1 / Gate A-1**.|
|**Hardware (Security)**|Verfügbarkeit und Latenz von `tpm_ftpm_tee` (OP-TEE fTPM auf Jetson Orin) und eMMC RPMB (R0) für `MonotonicRollbackAnchor`|Board- und Firmware-abhängig (erfordert OP-TEE-Provisioning).|Security-/Embedded-Team|Zielboard-Probe (`tpm2_nvdefine`/`tpm2_nvincrement` & `mmc rpmb`) vor **Gate A-7 (****`Regulated`****)**.|
|**Hardware & Last**|Reale Werte für `EXP-3` (`O_DIRECT` vs. `RWF_DONTCACHE` unter CUDA-Last), `EXP-8` (Scrub-Interferenz), `EXP-9` (Basis-Shard-Merge-WA unter Zipf-Churn), `M3` (Value-Range-Scan)|Analytische Herleitung muss durch reale Messungen mit `B-1071`-Hygiene kalibriert werden.|Performance-Team|Messkampagne nach `B-1071` auf R0/R1/R2 (**Gate G3 / A-4 / A-5**).|
|**Zeit / Feld**|Reale Bitrot-Raten auf eMMC/NVMe im Langzeiteinsatz, 30-Tage-MCAP-Soak, Flash-TBW-Alterung|Bairavasundaram FAST '08 bezog sich auf HDDs; reale eMMC/NVMe-Bitrot-Raten nur im Feld messbar.|QA / Betrieb|30-Tage-Stress-Replay (`Gate A-8`) + 14-Tage-Schattenbetrieb (`G4`).|
|**Architektur-Grenze**|Einzelkopie-Store kann lokalen Medium-Bitrot in `Kind 1/2` erkennen und isolieren, aber nicht selbst reparieren; FTL-Reserveblöcke/OS-Swap entziehen sich der Datei-Byteprüfung.|Grundlegende physikalische Grenze ohne Spiegelung/RAID und bei Flash-FTLs.|Produkt / Compliance|Ehrliche Dokumentation in `SPEC §9.2` + Pflicht zu getrenntem Schlüsselmedium & regelmäßigen Backups.|

---

## L9 — Quellenverzeichnis

|**Nr.**|**RQ**|**Titel & Autor/Herausgeber**|**Abrufbare URL**|**Stand / Abruf**|**Genutzter Abschnitt / Befund**|
|---|---|---|---|---|---|
|Q-01|RQ-1|Rebello, Patel, Alagappan, Arpaci-Dusseau & Arpaci-Dusseau: _Can Applications Recover from fsync Failures?_ (USENIX ATC '20 / ACM TOS '21)|`https://www.usenix.org/conference/atc20/presentation/rebello` · `https://par.nsf.gov/servlets/purl/10299723`|2020/2021 (Abruf 2026-12-19)|§3–§4, Table 1: Clean-Markierung nach `fsync`-`EIO` auf ext4/XFS/btrfs, `remount-ro`, Löcher bei Weiterfahrt (`H-01`, `H-02`, `F-17`).|
|Q-02|RQ-1|Linux Kernel Docs: _The_ _`errseq_t`_ _datatype_|`https://docs.kernel.org/core-api/errseq.html`|2026 (Abruf 2026-12-19)|`errseq_check_and_advance`: Einmal-Fehlerbericht je FD (`H-01`, `H-02`).|
|Q-03|RQ-1|PostgreSQL Wiki: _Fsync Errors_ (`fsyncgate` 2018, Commit `9ccdd7f6`) & LWN.net _Handling writeback errors_|`https://wiki.postgresql.org/wiki/Fsync_Errors` · `https://lwn.net/Articles/718734/`|2018 / 2017 (Abruf 2026-12-19)|Historie `fsyncgate`, Writeback-Fehler-Semantik (`H-01`, `H-02`).|
|Q-04|RQ-1|Redis Issue `#16564`: _AOF data loss after failed fdatasync + restart reading page cache_ (Issue-Tracker-Reproduktion)|`https://github.com/redis/redis/issues/16564`|2026 (Abruf 2026-12-19)|Praxisbeweis, dass gepuffertes Lesen nach `fsync`-`EIO` unpersistierte clean-markierte Seiten lädt (`H-02`, `N-09`).|
|Q-05|RQ-2, RQ-4|Pillai, Chidambaram, Alagappan et al.: _All File Systems Are Not Created Equal_ (ALICE, USENIX OSDI '14)|`https://www.usenix.org/conference/osdi14/technical-sessions/presentation/pillai` · `https://files.usenix.org/s3fs-public/cdn/osdi14-paper-pillai.pdf`|2014 (Abruf 2026-12-19)|Reordering, fehlendes `sync_dir`, Atomaritätsannahmen (`F-01`, `F-03`, `F-11`, `H-04`).|
|Q-06|RQ-2|Jeon et al.: _AWUPF Rediscovered: Atomic Writes to Unleash Pivotal Fault-Tolerance in SSDs_ (USENIX FAST '25) & Zheng et al. (USENIX FAST '13)|`https://www.usenix.org/system/files/fast25-jeon.pdf` · `https://www.usenix.org/conference/fast13/technical-sessions`|2025 / 2013 (Abruf 2026-12-19)|AWUPF nur innerhalb Einzelbefehl/HW-Grenze; SSD-Stromausfall-Anomalien (`F-11`, `N-04`).|
|Q-07|RQ-2, RQ-5|Linux Kernel Docs: _ext4 Atomic Block Writes_ (`RWF_ATOMIC`, `statx`)|`https://docs.kernel.org/filesystems/ext4/atomic_writes.html`|Linux ≥ 6.13 (Abruf 2026-12-19)|HW-Voraussetzung, nur mit `O_DIRECT`, kein Software-CoW-Fallback, `STATX_WRITE_ATOMIC` (`F-11`, `N-13`).|
|Q-08|RQ-3|RocksDB Wiki _WAL Recovery Modes_ & CockroachDB Pebble Issue `#453`|`https://github.com/meta/rocksdb/wiki/WAL-Recovery-Modes` · `https://github.com/cockroachdb/pebble/issues/453`|2026 / 2019 (Abruf 2026-12-19)|Abgrenzung korrupter Tail vs. bestätigte Korruption; WAL-Reuse-Problem (`F-10`, `F-11`).|
|Q-09|RQ-3, RQ-12|SQLite Docs: _WAL Format_ & _Database File Format_ (`user_version`)|`https://www.sqlite.org/walformat.html` · `https://www.sqlite.org/fileformat.html`|2026 (Abruf 2026-12-19)|Kumulative Prüfsummen, Salt-Bindung, Format-/User-Version (`F-10`, `F-15`).|
|Q-10|RQ-3|PostgreSQL Docs: _WAL Internals_ & FOSDEM 2015 New WAL Format (`xl_prev`)|`https://www.postgresql.org/docs/current/wal-internals.html` · `https://wiki.postgresql.org/images/a/af/FOSDEM-2015-New-WAL-format.pdf`|Nov. 2026 / 2015 (Abruf 2026-12-19)|LSN, Record-Verkettung `xl_prev`, CRC-Prüfung (`F-10`).|
|Q-11|RQ-3, RQ-14|TigerBeetle `superblock.zig`, `journal.zig` & VOPR Docs + Alagappan et al. _Protocol-Aware Recovery_ (FAST '18)|`https://github.com/tigerbeetle/tigerbeetle/blob/main/src/vsr/superblock.zig` · `https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/internals/vopr.md` · `https://www.usenix.org/conference/fast18/presentation/alagappan`|2026 / 2018 (Abruf 2026-12-19)|Superblock-Sequenz/Quorum/Misdirected-Schutz, Protocol-Aware DST (`N-04`, L6).|
|Q-12|RQ-4, RQ-5|Linux man-pages: `fsync(2)`, `open(2)`, `readv(2)`/`pwritev2(2)`, `unlink(2)`, `fallocate(2)`, `madvise(2)`|`https://man7.org/linux/man-pages/man2/fsync.2.html` · `https://man7.org/linux/man-pages/man2/open.2.html` · `https://man7.org/linux/man-pages/man2/readv.2.html` · `https://man7.org/linux/man-pages/man2/unlink.2.html` · `https://man7.org/linux/man-pages/man2/fallocate.2.html` · `https://man7.org/linux/man-pages/man2/madvise.2.html`|2026 (Abruf 2026-12-19)|Verzeichnis-`fsync`, `O_DIRECT` + `STATX_DIOALIGN`, `RWF_DSYNC`/`RWF_ATOMIC`/`RWF_DONTCACHE`, Errnos, `PUNCH_HOLE`/`WRITE_ZEROES`, `MADV_DONTDUMP` (`F-01`, `F-03`, `F-17`, `H-02`, `H-04`, `N-05`, `N-09`).|
|Q-13|RQ-4, RQ-5|Linux Kernel Docs: _ext4 Administration Guide_, _Block Queue Sysfs_ (`fua`, `write_cache`), _Kernel Bug #218049_ (`tmpfs O_DIRECT\|O_CREAT`)|`https://docs.kernel.org/admin-guide/ext4.html` · `https://docs.kernel.org/5.15/block/queue-sysfs.html` · `https://bugzilla.kernel.org/show_bug.cgi?id=218049`|2026 / 2023 (Abruf 2026-12-19)|`errors=remount-ro`, `auto_da_alloc`, `barrier`, `data=journal` (Deprec. 01/2028, kein `O_DIRECT`), `tmpfs` Orphan-Datei bei `EINVAL` (`F-17`, `H-02`, `N-09`, `N-13`).|
|Q-14|RQ-4, RQ-5, RQ-14|Mohan et al.: _CrashMonkey and ACE_ (USENIX OSDI '18) & Bornholt et al. _Ferrite_ (ASPLOS '16)|`https://www.usenix.org/system/files/osdi18-mohan.pdf` · `https://www.comp.nus.edu.sg/~lijl/papers/ferrite-asplos16.pdf`|2018 / 2016 (Abruf 2026-12-19)|Implied-dir-fsync gilt nicht; ext4 Direct-Write `i_size=0` Crash-Bug (`H-04`, `N-05`, L6).|
|Q-15|RQ-5|Btrfs Docs (_Feature-by-Version_ & _Compression_) & OpenZFS `zfsprops(7)` (`direct=`)|`https://btrfs.readthedocs.io/en/latest/Feature-by-version.html` · `https://openzfs.github.io/openzfs-docs/man/master/7/zfsprops.7.html`|2026 (Abruf 2026-12-19)|Stilles Buffered-Fallback bei Btrfs ≥ 6.15 Checksums & ZFS `direct=disabled` (`H-02`, `N-09`).|
|Q-16|RQ-6|NIST SP 800-88 Rev. 2 (Sept. 2025), Wei et al. (USENIX FAST '11), UK ICO _Right to Erasure_, LfDI BW / DSK zu EDPB CEF 2025 (Feb. 2026)|`https://csrc.nist.gov/pubs/sp/800/88/r2/final` · `https://nvlpubs.nist.gov/nistpubs/SpecialPublications/NIST.SP.800-88r2.pdf` · `https://www.usenix.org/event/fast11/tech/full_papers/Wei.pdf` · `https://ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/individual-rights/individual-rights/right-to-erasure/` · `https://www.baden-wuerttemberg.datenschutz.de/cef-2025-ergebnisse/`|2025–2026 / 2011 (Abruf 2026-12-19)|Cryptographic Erase = Purge, FTL-Grenzen, „beyond use“ & Restore-Schutz für Backups (`F-01`, `H-03`, `N-06`, `F-16`).|
|Q-17|RQ-7, RQ-9|Lu et al. _WiscKey_ (FAST '16), CockroachDB _Pebble Value Separation_ (Jan. 2026), BadgerDB `#2286` (`value.go`), Sheehy & Smith _Bitcask_ (2010), LMDB Docs (`MDB_MAP_FULL`)|`https://files.usenix.org/s3fs-public/cdn/fast16-papers-lu.pdf` · `https://www.cockroachlabs.com/blog/value-separation-pebble-optimization/` · `https://github.com/dgraph-io/badger/blob/main/value.go` · `https://riak.com/assets/bitcask-intro.pdf` · `http://www.lmdb.tech/doc/group__mdb.html`|2016 / 2026 / 2010 (Abruf 2026-12-19)|Range-Scan-Prefetch, Blob-GC-Space-Amp, `gcDiscardTs`-Clamping, RAM-Keydir-Grenzen & Admission (`F-12`, `H-06`, `H-07`, `H-08`, `N-01`, `N-10`).|
|Q-18|RQ-8|Apache Kafka _KIP-98_ (Idempotent Producer) & Stripe Docs _Idempotent Requests_|`https://cwiki.apache.org/confluence/display/KAFKA/KIP-98+-+Exactly+Once+Delivery+and+Transactional+Messaging` · `https://docs.stripe.com/api/idempotent_requests` · `https://docs.stripe.com/error-low-level`|2017 / 2026 (Abruf 2026-12-19)|`(PID, Epoch, Sequence)` + Parameter-Hash-Vergleich (`F-13`).|
|Q-19|RQ-10|Linux MMC Docs (`mmc-dev-attrs`), `tpm2-tools` (`tpm2_nvincrement`), Android AVB 2.0 / U-Boot OP-TEE RPMB, NVIDIA Developer Forum (Hinweis zu JetPack `r36.4.4` `tpm_ftpm_tee`)|`https://docs.kernel.org/driver-api/mmc/mmc-dev-attrs.html` · `https://tpm2-tools.readthedocs.io/en/stable/man/tpm2_nvincrement.1/` · `https://android.googlesource.com/platform/external/avb/+/master/README.md` · `https://docs.u-boot.org/en/v2026.10/android/avb2.html` · `https://forums.developer.nvidia.com/t/how-to-enable-tpm2-module-in-trusted-zone-op-tee-on-jetson-orin-nano/339110`|2026 (Abruf 2026-12-19)|`TPM_NT=1` NV-Counter, eMMC RPMB & Jetson Orin OP-TEE fTPM (`F-16`).|
|Q-20|RQ-11|Bairavasundaram et al.: _An Analysis of Data Corruption in the Storage Stack_ (FAST '08), OpenZFS `zpool-scrub(8)` & Concepts, Btrfs Scrub Docs|`https://www.usenix.org/conference/fast-08/analysis-data-corruption-storage-stack` · `https://openzfs.github.io/openzfs-docs/man/master/8/zpool-scrub.8.html` · `https://github.com/openzfs/openzfs-docs/blob/master/docs/Basic%20Concepts/Operations/Scrub%20and%20Resilver.rst` · `https://btrfs.readthedocs.io/en/latest/Scrub.html`|2008 / 2026 (Abruf 2026-12-19)|Felddaten stille Korruption (HDD-Studie), Normal- vs. Thorough-Scrub, Einzelkopie-Grenze (`F-14`).|
|Q-21|RQ-12|PostgreSQL Docs `pg_upgrade` & RocksDB `check_format_compatible.sh`|`https://www.postgresql.org/docs/current/pgupgrade.html` · `https://github.com/facebook/rocksdb/blob/main/tools/check_format_compatible.sh`|2026 (Abruf 2026-12-19)|Side-by-Side-Migration & Format-Kompatibilitätsgate (`F-15`).|
|Q-22|RQ-13|Firecracker Docs (`random-for-clones.md`, `snapshot-support.md`), QEMU `vmgenid.html`, `random(4)`, `sd_id128_get_machine(3)`, `time_namespaces(7)`|`https://github.com/firecracker-microvm/firecracker/blob/main/docs/snapshotting/random-for-clones.md` · `https://www.qemu.org/docs/master/specs/vmgenid.html` · `https://man7.org/linux/man-pages/man4/random.4.html` · `https://man7.org/linux/man-pages/man3/sd_id128_get_machine.3.html` · `https://man7.org/linux/man-pages/man7/time_namespaces.7.html`|2026 (Abruf 2026-12-19)|Identische `boot_id` in VM-Klonen, VMGenID ACPI 5.18 / DeviceTree 6.10 (`H-05`, `N-11`).|
|Q-23|RQ-14|LazyFS, `dm-flakey`, `dm-log-writes`, FoundationDB Technical Overview, `tokio-rs/loom` README & Issue `#422`, `shuttle-schedulers`|`https://github.com/dsrhaslab/lazyfs` · `https://docs.kernel.org/5.16/admin-guide/device-mapper/dm-flakey.html` · `https://docs.kernel.org/admin-guide/device-mapper/log-writes.html` · `https://apple.github.io/foundationdb/technical-overview.html` · `https://github.com/tokio-rs/loom` · `https://github.com/tokio-rs/loom/issues/422` · `https://crates.io/crates/shuttle-schedulers`|2026 (Abruf 2026-12-19)|Fehlerinjektion, `dm-flakey error_writes`, Loom-/Shuttle-Grenzen (`N-08`, L6).|

---

## Selbstabnahme (Abschnitt 11)

1. **Alle Befunde der Anlage A haben ein Urteil mit Beleg?** **Ja.** Alle 5 Format-8-Codebefunde (`F-01`–`F-05`), alle 8 Dokumentbefunde (`F-10`–`F-17`) und alle 8 Hypothesen (`H-01`–`H-08`) sind in L2 vollständig beurteilt. **Offen (transparent in L2 und L8 ausgewiesen):** Die wörtlichen Rust-Funktionskörper von Format 8 (`erasure/mod.rs`, `io_seam/real_fs.rs`, `io_seam/append_file.rs`, `lsm/recovery.rs`, `wal/mfw5.rs`, `lsm/pins.rs`, `txn/pins.rs`) lagen im Auszug nicht vollständig zeilengetreu vor; für `F-01..F-05`, `H-01` und den Format-8-Teil von `H-08` wurden daher die verfügbaren Symbol-/Zeilenbelege gegen Primärquellen validiert und die abschließende lokale Zeilenprüfung vor S1 in L8 eingetragen. Alle 9S- und SPEC-Befunde (`F-10`–`F-17`, `H-02`–`H-08`, `N-01`–`N-13`) sind zu 100 % am Volltext beider Zieldokumente verifiziert.
    
2. **Alle 12 Zeilen des Prüfrasters (Abschnitt 6) sind für Format 8 und 9S beantwortet?** **Ja** — vollständig in Tabelle 2.3 sowie Tabelle 2.3.1 (Durability-Kette je Datei und Operation).
    
3. **Gibt es für jeden S1/S2-Befund Test, Orakel und Kippbedingung?** **Ja** — alle 28 S1-/S2-Befunde sind durch die 12 Lösungsdossiers in L3 abgedeckt, jedes mit Alternativenvergleich, Kosten, Entscheidungsregel, expliziter Kippbedingung, mindestens 3 adversariellen Szenarien, konkretem Zieltest (`RT-01..RT-24`) mit Orakel sowie Messung/Experiment und Gate.
    
4. **Stimmen nach Anwendung aller Patches alle Konstanten, Dateinamen, Offsets, Invarianten und Zustandsübergänge zwischen 9S, SPEC,** **`D-207`****,** **`D-209`** **überein?** **Ja** für 9S und SPEC (alle 11 gefundenen Widersprüche `N-12` sind bereinigt, alle Byte-Offsets und LoC-/RAM-Summen nachgerechnet). Alle Folgeanpassungen in `D-207`, `D-208`, `D-209`, Store-`BACKLOG.md` und Code sind lückenlos in L7 gelistet.
    
5. **Bleiben** **`INV-LOG-1…3`****,** **`INV-PUB-1/2`****,** **`INV-RECOVER-1/2`****,** **`INV-DELETE-1…5`****,** **`INV-ENOSPC-1`****,** **`INV-IDEM-1`** **erhalten oder sind Änderungen ausdrücklich begründet?** **Ja.** Keine einzige bestehende Invariante wurde gelockert. `INV-IDEM-1` wurde über `INV-IDEM-2` ausdrücklich verschärft (Zusage-Erweiterung auf raten- und zeitunabhängige Writer-Wasserstände + `batch_hash`), und SPEC §5.9 Nr. 4 wurde als ausdrückliche Zusage-Korrektur (`D-NEU-1`/`D-NEU-3`) repariert.
    
6. **Ist für jede neue Quelle eine abrufbare URL angegeben?** **Ja** — sämtliche 23 Quellenblöcke in L9 tragen geprüfte, abrufbare URLs samt Stand und Abrufdatum 2026-12-19.
    
7. **Welche drei Annahmen dieser Lösung sind am wenigsten belegt, und welches Experiment würde sie widerlegen?**
    
    1. **Annahme 1 (****`O_DIRECT`****-Read-Isolation in** **`reload_cold()`** **nach** **`fdatasync`****-****`EIO`****,** **`D-NEU-5`****):** Es wird angenommen, dass `O_DIRECT`-`pread` auf Linux `ext4 (data=ordered)` und `XFS` (inkl. JetPack L4T 6.8 auf Jetson Orin) nach einem Writeback-`EIO` stets die echten Plattenblöcke statt clean-markierter Page-Cache-Seiten liefert. **Widerlegungs-Experiment:** `rt01` unter echtem Linux-`dm-flakey` (`error_writes`) auf R1/R2 mit anschließendem `reload_cold()`, neuen Commits und echtem `umount`/`mount` + `drop_caches`; überlebt ein nie auf Platte gelangter Pre-`EIO`-Frame das `reload_cold()` und verursacht nach Remount ein Loch, ist die Annahme widerlegt → Kippbedingung deaktiviert `reload_cold()` auf dem betroffenen Kernel zugunsten von Prozess-Neustart/Host-Reboot.
        
    2. **Annahme 2 (Basis-Shard-Merge-WA unter realer 80/20-Zipf-200-B-Robotiklast,** **`D-NEU-9`****):** Die analytische Rechnung (`+0,08× bis +0,25×` bei 1.871 B, bis `+0,93×` bei gleichförmigen 200-B-Updates) nimmt an, dass reale Engine-Schlüssel ausreichend geclustert sind und der Überlappungs-Merge nur wenige Basis-Shards trifft. **Widerlegungs-Experiment:** `EXP-9` auf R0/R2 mit realer MCAP-/200-B-Zipf-Last bei 80 % `MAX_LIVE_KEYS`; übersteigt der `KeyRun`-WA-Beitrag `+0,50×` oder die Gesamt-WA `4,0×` (`Micro`), ist die 2-Ebenen-Struktur widerlegt → Einführung eines L1-Zwischen-Levels oder Rückfall F2.
        
    3. **Annahme 3 (Praktische Nutzbarkeit von OP-TEE fTPM / eMMC RPMB auf R0/R2 für** **`MonotonicRollbackAnchor`****,** **`D-NEU-12`****):** Es wird angenommen, dass `tpm_ftpm_tee` (Jetson Orin) bzw. OP-TEE RPMB (Cortex-A) im Feld ohne unzumutbare Latenz (> 50 ms) oder NV-Wear-Out bei `erase`/Checkpoint-Frequenz provisionierbar sind. **Widerlegungs-Experiment:** Zielboard-Provisioning und 10.000-Zyklen-Stresstest (`tpm2_nvincrement` / `mmc rpmb`) auf realer R0- und R2-Hardware; scheitert das Provisioning oder übersteigt die Latenz/Wear-Rate das Budget, greift `RollbackAnchorKind::ExternalAnchor` (KMS) bzw. `None` mit expliziter Dokumentation in `DeletionProofV4.hardware_root_backed = false`.