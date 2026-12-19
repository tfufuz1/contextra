> **Nicht normativ (`D-210`).** Recherche-Entwurf mit Chat-Artefakten und überholter 192-MiB-Reserveformel. Verbindlich sind `docs/SPEC.md` und `docs/Contextra-Store_Format_9S.md`.

# Contextra — Einheitliche Architektur- und Implementierungsspezifikation (v11.0)

> **Geltungsbereich und Evidenzklassen:** Dieses Dokument ist der alleinige, eigenständige Architektur-, Produkt-, Format- und Implementierungsvertrag für **Contextra** (B2B-DSGVO-RAG und autarkes Physical-AI-Langzeitgedächtnis). Parameter werden strikt klassifiziert als **`[F]`** **(Festlegung — Vertragswert, Änderung erfordert neue Spezifikationsversion)** oder **`[P]`** **(Startwert — begründet gewählt, muss vor Freigabe auf Zielhardware kalibriert werden)**. Freigaben folgen der verbindlichen Leiter **G0** (Skelett) → **G1** (Feature-Flag, Default aus) → **G2** (Unit-/Property-/Differenz-/Fehlerinjektionstests grün) → **G3** (gepaarte Messung auf Referenzhardware gegen einfachere Baseline gewonnen) → **G4** (≥ 14 Tage Replay/Schattenbetrieb ohne Regression) → **G5** (Standard im Zielprofil) [cite: 1]. Keine Funktion wird Standard ohne bestandenes G3-Gate [cite: 1].
> 
>   

---

## 1. Systemauftrag, Produktversprechen und Einsatzprofile

### 1.1 Mission, Versprechen und dauerhafte Nicht-Ziele

Contextra ist eine **eingebettete, crash-sichere, budgetgebundene Wissens-, Retrieval- und Langzeitgedächtnis-Engine in Rust** (Toolchain Rust `1.89.0`, Edition 2021) für zwei gleichrangige Einsatzwelten auf genau einem gehärteten Speicherkern [cite: 1]:

  

1. **Lokales DSGVO-RAG (B2B-OEM, Kanzleien, Kliniken, Mittelstand):** Deutsche und mehrsprachige Volltextsuche (BM25/Block-Max-WAND), optionale Vektorsuche, verifizierbare physische Löschung (`Purged`), Subject-DEK-Kryptolöschung (`CryptoErased`) und extern prüfbare Ed25519-Löschnachweise — vollständig offline [cite: 1].
    
2. **Autarkes Physical-AI-Langzeitgedächtnis (Robotik, Embedded-KI auf ARM64/x86_64):** Deadline-gebundener Anytime-Abruf, lock-freier Beobachtungs-Ingest, monotones Zeitmodell ohne Wanduhr-Abhängigkeit, bitemporale Relationen/Wissensgraph und deterministische Kognition — unter harten RAM-, Flash- und Energiebudgets [cite: 1].
    

**Sechs verbindliche Produktversprechen:**

  

1. **Crash-sicher:** Jeder Commit ist genau ein atomarer Log-Frame mit monotoner `CommitSeq`; nach jedem Stromausfall startet der Store konsistent ohne halbe oder verlorene bestätigte Commits [cite: 1].
    
2. **Budgetgebunden:** RAM (`max_ram_mb`), Schlüsselraum, CPU-Fristen, Flash-Schreibvolumen (`WA`, TBW) und Hintergrund-I/O sind typ- und zulassungsseitig hart begrenzt [cite: 1, 2, 3].
    
3. **Nie im Regelkreis:** Contextra erzeugt niemals Aktor-Steuerbefehle und liegt niemals im Pfad einer Sicherheitsfunktion [cite: 1].
    
4. **Erklärbar und deterministisch:** Jedes Ergebnis trägt Herkunft, Zeit, Vertrauensstufe und Signal-Provenienz; gleiche Eingabe + Zustand + Seed liefern über x86_64 und ARM64 bit-identische Ergebnisse [cite: 1].
    
5. **Nachweisbar löschbar:** Physische Entfernung aus allen aktiven Dateien im `data_dir` plus Subject-DEK-Kryptolöschung und extern prüfbarer Ed25519-`DeletionProof` innerhalb einer ehrlich dokumentierten Garantiegrenze [cite: 1, 2].
    
6. **Offline:** Kein Netzwerkport im Kern, keine Cloud-Pflicht und kein Cloud-Egress-Pfad im gesamten Kern und Robotikprofil [cite: 1].
    

**Dauerhafte Nicht-Ziele:** Echtzeitsteuerung/Aktorik, Rohsensor-/Audio-/Video-Verarbeitung, In-Process-LLM-Inferenz im Kern, WASM-Merge-Operatoren, verteiltes 2PC/SSI, austauschbare Storage-Backends im Produktivpfad, GUI, eigene Benutzerverwaltung, Cloud-Egress im Kern und Rechtsberatung [cite: 1].

  

### 1.2 Auflösung der sechs Dual-Purpose-Zielkonflikte

|**Zielkonflikt**|**Verbindliche Lösung**|
|---|---|
|**1. Backups/Checkpoints vs. Art. 17 DSGVO**|Backup-Wiederherstellung ist fest an eine Tombstone-Restore-Sperre gekoppelt (`backup.ckpt_seq < current_erased_through` wird fail-closed abgelehnt). In `Regulated` sind unbereinigte Hardlinks im `data_dir` verboten [cite: 1, 2].|
|**2. Konsolidierung & Graph vs. Art. 17 DSGVO**|Harte Provenienzpflicht (`derived_from` / `provenance_docs`). `erase` sperrt betroffene Ableitungen sofort (`Gated`) und löscht standardmäßig alle transitiven Ableitungen physisch; optionale deterministische Neuberechnung von Stufe-1-Zentroiden läuft erst nachgelagert nach abgeschlossener Löschung. Automatische Relationsextraktion ist in `Regulated` standardmäßig aus [cite: 1].|
|**3. Wanduhr (Audit/TTL) vs. Offline-BootClock**|Ordnung, `TimeIndex` und kognitiver Verfall nutzen ausschließlich `CommitSeq` bzw. `(boot_epoch, CLOCK_BOOTTIME)` [cite: 1]. Kalendarische Rechtsfristen nutzen `RetentionClass` mit **asymmetrischem Offline-Konservatismus**: Mindestfristen zählen offline nur akkumulierte `CLOCK_BOOTTIME` (nie zu früh löschen); Höchstfristen fordern in `Regulated` eine batteriegepufferte RTC oder signierten NTS-Sync plus sofortige Sperrung bei unbestätigter Uhr [cite: 1].|
|**4. Office-Ingest & Fachwortschätze vs. Edge-Footprint**|Optionale Cargo-Features `ingest-office` (DOCX/PDF/RTF/LaTeX/E-Mail) und `domain-vocabs` (juristische/medizinische Wortschätze): im B2B-Build an, im Robotik-Edge-Build per `--no-default-features` abwählbar [cite: 1].|
|**5. Cloud-Egress vs. Offline-Garantie**|Striktes Egress-Verbot im Kern und Robotikprofil; lokale Inferenz ausschließlich über `localhost` oder Unix-Socket [cite: 1].|
|**6. Adaptivität vs. Determinismus & Sicherheit**|Vollständige Isolation in einem optionalen, standardmäßig deaktivierten Adaptivitäts-Crate (≤ 2 % CPU-Budget), verpflichtender Schattenmodus, harte Klemmen und automatischer Rückfall auf feste Baselines [cite: 1].|

### 1.3 Vier kanonische Erweiterungsnähte

Jede B2B-, Retrieval-, Graph- und Robotik-Funktion bindet ausschließlich über vier architektonisch erzwungene Nähte an [cite: 1]:

  

1. **Persistenz-Naht (****`CommitSink`** **+** **`CommitApplier`** **+** **`_ctx.`****-Präfix):** Alle Zustände (Dokumente, `_ctx.*`-Beobachtungen, `_ctx.relations`, Konsolidierungs-Provenienz, `RetentionPin`, versionierte Adaptivitätszustände) laufen ausschließlich als atomare Batches durch den einen Schreibweg des Stores; nur Schlüssel gehen den isolierten Weg nach `keys/` [cite: 1]. Index-Dateien werden über den Port `IndexCache` als verlustfrei ableitbarer Cache abgelegt [cite: 1, 2].
    
2. **Lese- und Frist-Naht (****`QueryScope`** **+** **`SearchBudget`** **+** **`SearchLimiter`****):** Kein Modul greift unter Umgehung der Sicht auf den Store zu. Jeder Lesezugriff pinnt genau eine atomare `(CommitSeq, GenerationId)`-Sicht, berechnet vorab die zulässige Slot-Menge als `RoaringBitmap` und prüft alle 64 Schritte kooperativ das `DeadlineGuard` [cite: 1, 2].
    
3. **Lösch- und Nachweis-Naht (****`ErasureLayer`** **+** **`LayerScanner`** **+ Provenienz-Kaskade):** Jedes zustandsbehaftete Modul implementiert `ErasureLayer` sowie `LayerScanner` und besteht die 7-teilige Konformanz-Suite (Idempotenz bis Gate-Treue) [cite: 1].
    
4. **Fassaden- und Profil-Naht (Sub-Handles +** **`DeploymentProfile`****):** Die öffentliche Fassade `Contextra` bleibt auf maximal 20 Methoden begrenzt; Domänen-APIs werden über geborgte Sub-Handles (`observations()`, `relations()`, `maintenance()`, `compliance()`) exponiert [cite: 1].
    

### 1.4 Einsatzprofile und Ressourcenbudgets

Jedes Einsatzprofil erfüllt streng die RAM-Grenze

  

$$\sum \text{Teilbudgets} \le 0{,}88 \cdot \text{max\_ram\_mb}$$

(mindestens 12 % Sicherheitsmarge) sowie die `ENOSPC`-Reservekopplung

  

$$B_{\min} = \lceil 1{,}15 \cdot (\text{MAX\_FILE\_BYTES} + \text{LOG\_SEGMENT\_BYTES} + 4\text{ MiB}) \rceil, \quad \text{erase\_reserve\_bytes} \ge \lceil 1{,}33 \cdot B_{\min} \rceil$$

wobei ungültige Kombinationen im Builder fail-closed abgelehnt werden und Überschreibungen Grenzen nur verschärfen dürfen [cite: 1, 2]. Im Profil `Micro` läuft Argon2id (19 MiB) in einer getrennten Boot-Phase 1 _vor_ Allokation von Cache, Zeigertabelle, Vektor-Index und Umlagerungspuffer und gibt seinen genullten Arbeitsbereich vor Phase 2 vollständig frei [cite: 1].

  

|**Eigenschaft**|**`Micro`**|**`Edge`**|**`Standard`**|**`Regulated`**|
|---|---|---|---|---|
|Referenzhardware|Cortex-A53/A55, 1 GB RAM, 32 GB eMMC `ext4` (R0)|Jetson Orin NX 16 GB, NVMe `ext4` (R2)|x86_64 IPC, ≥ 16 GB RAM, NVMe `ext4` (R1)|R1 / R2 (Klinik, Pflege, regulierter Raum)|
|Hartes `max_ram_mb` (geplant / 88-%-Grenze)|128 MiB (97 / 112 MiB)|512 MiB (332 / 450 MiB)|4.096 MiB (2.232 / 3.604 MiB)|4.096 MiB (2.232 / 3.604 MiB)|
|Zeigertabelle RAM (Flush-Schwelle / Hard-Cap inkl. gepinnter Knoten)|2 MiB / 4 MiB|8 MiB / 16 MiB|64 MiB / 128 MiB|64 MiB / 128 MiB|
|`MAX_LIVE_KEYS` `[P]` / `KEYRUN_MAX_BASE_SHARDS` `[F]`|250.000 / 6 (je ≤ 4 MiB)|1.500.000 / 10 (je ≤ 16 MiB)|10.000.000 / 16 (je ≤ 64 MiB)|10.000.000 / 16 (je ≤ 64 MiB)|
|`MAX_WRITERS` (Idempotenz, 64 B/Writer) `[P]`|256 (16 KiB)|1.024 (64 KiB)|4.096 (256 KiB)|4.096 (256 KiB)|
|`MAX_ACTIVE_SNAPSHOTS` `[P]`|16|64|256|256|
|Umlagern und Indexbau, Spitze|8 MiB|32 MiB|128 MiB|128 MiB|
|S3-FIFO Block-Cache (`O_DIRECT`)|16 MiB (2 Shards)|64 MiB (8 Shards)|512 MiB (32 Shards)|512 MiB (32 Shards)|
|Vektor-RAM-Kappe (SQ8 + Topologie)|Flat SQ8 ≤ 28 MiB (≤ 50k×384d)|SQ8 + ACORN-1 ≤ 72 MiB (100k×384d ≈ 56,5 MiB)|SQ8 + ACORN-γ ≤ 512 MiB (≤ 500k×384d)|wie `Standard`|
|`MAX_FILE_BYTES` `[F]` / `LOG_SEGMENT_BYTES` `[F]`|4 MiB / 2 MiB|16 MiB / 8 MiB|64 MiB / 32 MiB|64 MiB / 32 MiB|
|`MAX_RECORD_BYTES` `[F]` / `MAX_FRAME_BYTES` `[F]`|256 KiB / 512 KiB|1 MiB / 2 MiB|4 MiB / 8 MiB|4 MiB / 8 MiB|
|`erase_reserve_bytes` `[F]`|≥ 16 MiB|≥ 64 MiB (Vorgabe 128 MiB)|optional (≥ 192 MiB wenn an)|≥ 192 MiB (Pflicht)|
|Durability & Verschlüsselung|`Synced` + Kette; AEAD opt. (`Argon2id 19 MiB, t=3, p=1`)|`Synced` + Kette; AEAD empfohlen (`64 MiB, t=3, p=4`/TPM2)|`Synced` + Kette + AEAD (`64 MiB, t=3, p=4`)|`Synced` + Kette + AEAD Pflicht (TPM2 Signed PCR + Recovery)|
|Hardware-Rollback-Anker|optional (eMMC RPMB)|optional (OP-TEE fTPM)|optional (TPM2-NV)|Pflicht bei HW-Unterstützung|
|Hintergrund-Scrub (`O_DIRECT` + `RWF_DONTCACHE`) `[P]`|alle 30 d (2 MiB/s)|alle 14 d (8 MiB/s)|alle 14 d (32 MiB/s)|alle 7 d (16 MiB/s)|
|`SameDevicePolicy` / Offline-PII-Karenz / Löschfrist `[P]`|`Warn` / 7 d Boot / 7 d|`Warn` / 7 d Boot / 7 d|`Allow` / 7 d Boot / 7 d|`Reject` / 0 d (sperren) / 24 h|
|CoW-FS (`btrfs`/`ZFS`) & `ext4 data=journal`|abgelehnt|abgelehnt|abgelehnt (Ausnahme `allow_cow_fs`)|strikt abgelehnt|
|`ComputePool`-Threads / Hintergrund-I/O-Limit `[P]`|1 / 8 MiB/s|≤ 2 / 32 MiB/s|automatisch / unbegrenzt|≤ 2 / 32 MiB/s|
|WA-Alarm / Löschmodus|`WA > 4` + Tages-TBW / `Purged`|`WA > 6` + Tages-TBW / `Purged` + opt. DEK|`WA > 8` / Subject-DEK + `Purged`|`WA > 8` / Subject-DEK + Ed25519-Proof + Audit|

[cite: 1, 2, 3]

  

---

## 2. Architekturbewertung: Nutzen, Kompromisse und Umsetzbarkeit der Kernansätze

Alle tragenden Designentscheidungen von Contextra wurden systematisch auf technischen Nutzen, reale Zielkonflikte (Kompromisse) und praktische Umsetzbarkeit unter Rust 1.89 und Linux geprüft:

  

|**Kernansatz**|**Nutzen**|**Kompromisse & Risiken**|**Umsetzbarkeit & verbindliche Kippbedingung**|
|---|---|---|---|
|**1. Ein Wert-Log als einzige Wahrheit + bereichs-partitionierter Zeigerindex (WiscKey-Klasse)**|Beseitigt doppelte Datenhaltung (Text + `f32`-Vektor liegen einmalig im selben Record), halbiert bis drittelt Geräte-WA (Ziel 1,6–3,5× statt ~6–30×) und trennt kleine Schlüssel (≤ 128 B) sauber von großen Nutzlasten [cite: 1, 2, 4]. Bereichs-partitionierte Basis-Shards (≤ `MAX_FILE_BYTES`) garantieren `ENOSPC`-Fähigkeit bis 10M Schlüssel [cite: 3].|Value-Range-Scans lösen Zufallslesen im Wert-Log aus; bei ungebündelten 200-B-Records führt 4-KiB-Ausrichtung zu 21,6–42,1× WA [cite: 2, 4]. Erfordert P0-Coalescing, `LatestValue`-Register, Hot/Cold-Trennung (`Kind 1` vs. `Kind 2`) und QD4-Batch-Prefetch [cite: 2, 5].|**Hoch** (~14.780 Prod-LoC, rein synchron, 0 `unsafe`). Kippbedingung: Übersteigt der `KeyRun`-Merge-WA-Beitrag unter 200-B-Last `+0,50×`, wird eine L1-Zwischenebene ergänzt [cite: 3].|
|**2. 2×4-KiB-Ping-Pong-Superblock (****`store.sb`****) ohne Manifest/****`rename`** **+** **`DurableFileWitness`**|Einziger atomarer Publikationspunkt eliminiert Manifest-/Datei-Drift strukturell; Typensystem (`DurableFileWitness`) erzwingt `fsync + sync_dir` vor jeder Referenz [cite: 1, 2]. Verbot des stillen Fallbacks bei validem neuerem Slot + defektem Checkpoint verhindert stillen Rollback von Commits und Löschnachweisen [cite: 6].|Erfordert strikte Eltern-/Zwischenverzeichnis-`sync_dir`-Kette bei Erstanlage und einmalige 64-Bit-Dateinamen ohne Wiederverwendung [cite: 2, 7]. Hängt auf unzuverlässiger Consumer-Hardware an ehrlicher Platten-Flush-Semantik [cite: 8, 9].|**Hoch** (~920 LoC). Kippbedingung: Weisen reale Stromtrennungen simultanen Verlust beider Slots nach, Erweiterung auf 3 Slots (12 KiB) [cite: 2].|
|**3.** **`O_DIRECT`** **+ 128-B-****`CachePadded`** **S3-FIFO (kein** **`mmap`****, kein** **`io_uring`****)**|Verhindert `SIGBUS`-Prozesstode bei vollem Datenträger/`EIO` sowie OS-Page-Cache-Verdrängung von GPU-Speicher auf Unified-Memory-Systemen (Jetson); 128-B-Shard-Padding beseitigt False Sharing bei 32 Threads; scan-resistenter S3-FIFO schlägt LRU [cite: 1, 2].|`O_DIRECT` scheitert auf `tmpfs`/FUSE und fällt auf Btrfs (Checksums), ZFS (`direct=disabled`) und `ext4 data=journal` still auf Buffered I/O zurück [cite: 10, 11, 12, 13, 14]. Auf halb-duplexem eMMC drohen höhere Kalt-Tail-Latenzen [cite: 2].|**Hoch** (~640 LoC, 0 `unsafe` im Store). Kippbedingung: Ist `O_DIRECT` im Kalt-p99 > 1,3× langsamer als `pread + RWF_DONTCACHE` auf NVMe und eMMC, wechselt nur der reguläre Lesepfad auf `BufferedNoCache` — `reload_cold()` bleibt strikt `O_DIRECT` [cite: 2].|
|**4. Lock-freier Lesepfad über strukturteilende** **`PointerTable`** **+** **`ViewCell`**|Ein atomares Laden liefert konsistent `(visible_seq, generations, pointer_table, key_runs, segments)` mit 0 Locks und 0 Retries [cite: 1, 2]. Pfadkopie-B-Baum (Fanout 32) hält Commit-Kosten bei `O(k · log32 n)` statt `O(n)` [cite: 2]. Live-`ReadGate` (1 `Relaxed`-Atomic) macht Löschungen sofort wirksam [cite: 2].|~122,4 B RAM je Schlüssel im aktiven RAM-Delta bei 70 % Füllgrad (statt naiver 56 B); lange Snapshots pinnen alte Pfadkopien [cite: 3]. Erfordert harte `POINTER_TABLE_HARD_CAP` im `BudgetLedger` sowie deterministische `Snapshot`-Revocation nach 30 s [cite: 2, 3].|**Hoch** (`arc-swap` in Prod, `RwLock` unter Loom/Shuttle-Fassade für 100 % Modellprüfbarkeit) [cite: 2]. Kippbedingung: Advisory in `arc-swap` → 1-Typ-Rückfall auf `RwLock` [cite: 2].|
|**5.** **`store_id`****-only** **`XXH3-64`** **(****`X`****) +** **`K`** **über** **`(rec_seq_i, X_i)`** **+ Recovery-****`X`****-Prüfung**|Entlastet den Ein-Schreiber-Commit-Thread vollständig von `O(n)`-Nutzbyte-Hashing (Aufrufer berechnet `X` parallel vorab; FADE kopiert `X` bitgleich ohne Neuberechnung); Recovery berechnet `X` über alle Rumpfbytes neu und schließt Multi-Sektor-Reordering-Lücken lückenlos (0 False-Accepts über 162 Zustände) [cite: 2, 3].|Unverschlüsselte Stores haben auf Rumpfbytes 64-Bit-Korruptionsschutz (`XXH3-64`) statt kryptografischer MAC; Art-2-Segmente brauchen immer adressgebundenes `M_rec` (auch unverschlüsselt) [cite: 2, 3]. Recovery kostet +2–3 ms bei 10k Frames (8–15 GB/s `XXH3`).|**Hoch** (0 Zusatzbytes im Layout). Kippbedingung: Kostet BLAKE3-Vollscan < 2 % Commit-Latenz und wird kryptografischer Plaintext-Rumpfschutz gefordert, wechselt `K` auf Vollscan [cite: 2].|
|**6. Zweistufige Segmentaktivierung & sofortiges Tail-Truncate (****`ftruncate`****)**|Trennt 512e-Torn-Writes des `SegmentHeader` beweisbar von bestätigter Korruption (0 falsch-fatale Starts über 16 Zustände) und entfernt nie bestätigte PII-Reste hinter Abrissen bereits beim Öffnen vor der ersten Antwort [cite: 3].|+1 `fdatasync` je neuem Log-Segment (alle 2–32 MiB = < 0,03 % amortisierte Latenz); +1–3 ms bei Crash-Open [cite: 3].|**Hoch** (~140 LoC). Kippbedingung: Liefert `ftruncate` auf Ziel-FS Fehler, Fallback auf `fallocate(PUNCH_HOLE \| KEEP_SIZE)` + sofortige FADE-Priorisierung [cite: 15].|
|**7. Raten- und zeitunabhängige Writer-Wasserstand-Idempotenz**|Ersetzt das bei 10k Commits/s nach 6,5 s ablaufende 65k-Eintragsfenster durch `(writer_id, writer_epoch, writer_seq)` + `last_batch_hash`; spart 8× bis 32× RAM/Checkpoint-Platz (16–256 KiB statt 512–2.048 KiB) bei 0 Zusatzbytes im 64-B-Frame-Header [cite: 3, 16, 17].|Aufrufer muss stabile `WriterId` bzw. Epochen-Inkrement je Neustart verwalten; pro Writer wird standardmäßig 1 ausstehender Sequenzschritt nachverfolgt [cite: 16, 18].|**Hoch** (~130 LoC). Kippbedingung: Bei Bedarf an parallelen In-Flight-Batches je Writer wird ein 5-Einträge-Ringpuffer (320 B/Writer) ergänzt.|
|**8. Geordnete PII-freie Struktur-Schlüssel +** **`key_box`** **+ getrenntes 2-Slot-Schlüsselmedium**|Vereint echte lexikografische Range-Scans (`cursor`, `seek`), 40–60 % Präfix-Kompression, At-Rest-Verschlüsselung aller `KeyRun`-Blöcke (`Store-DEK`), O(1)-Subject-DEK-Kryptolöschung (`CryptoErased`) und schlüssellose FADE-Umlagerung (`Purged`) [cite: 1, 2, 3].|+28 bis +32 B Overhead je Record mit eigenem `Subject-DEK` (`+1,7 %` bei 1.871 B); Fachschichten dürfen niemals Klartext-PII in Struktur-Schlüssel legen [cite: 2, 3]. FADE benötigt weiterhin den `Store-DEK` [cite: 2].|**Hoch** (mit `AES-256-GCM-SIV` + `CMT-4` Key Commitment). Kippbedingung: Bei `dek_id == 0` entfällt `key_box` (`KEY_SEPARATE_AEAD = 0`, 248 B Overhead).|
|**9. 0-Write-Wear-Scrubbing & Einzelkopie-Ehrlichkeit**|Entdeckt stillen Bitrot in selten gelesenen versiegelten Segmenten zyklisch ohne Flash-Verschleiß (`O_DIRECT + RWF_DONTCACHE`); ableitbare Schichten (`Kind 3/4`) heilen automatisch aus dem Log [cite: 3, 19, 20, 21].|Ohne lokale Spiegelung/Parität kann Bitrot in Wahrheitssegmenten (`Kind 1/2`) nur erkannt, markiert und fail-closed isoliert, nicht selbst geheilt werden [cite: 21].|**Hoch** (~290 LoC; 17–68 min alle 7–30 Tage). Kippbedingung: > +10 % L1-p99-Anstieg auf eMMC → Drosselung auf 512 KiB/s nur im Ladefenster (`battery >= 50 %`).|
|**10. SQ8-resident +** **`f32`****-Log-Rerank + segmentiertes HNSW/ACORN-1 + Cross-ISA-Determinismus**|Senkt Vektor-RAM bei 100k×384d auf 56,5 MiB (passt in `Edge`-Kappe 72 MiB), holt `f32`-Qualität zusammen mit Anzeigetext in einem Log-I/O zurück und garantiert bitgleiche Rankings über AVX-512, AVX2, NEON und Scalar (`i32`-Akkumulation + FMA-freies `f64`-Rescoring) [cite: 1].|Top-`3·k`-Rerank verursacht Random-Reads auf langsamer eMMC; daher im `Micro`/L1-Pfad deaktiviert [cite: 1, 2].|**Hoch** (Hardware-Kerne bereits im SIMD-Crate verankert) [cite: 1].|
|**11. Viersäulen-Thread-Topologie (0** **`tokio`** **im Speicherkern)**|Entkoppelt L0-Steuerebene (`rtrb`-SPSC-Ring + P0-Coalescing, ≤ 50–100 µs, 0 Allocs), Suche (`ComputePool` mit getrennten L1-/L2-Permits) und Disk-Sync (`ctx-commit`/`ctx-maint`) vollständig; verhindert Executor-Starvation [cite: 1, 2].|Erhöht Thread-Anzahl um 2 dedizierte Store-Threads + `ComputePool`; erfordert Executor-agnostisches `CommitTicket` (`wait` + `Future`) [cite: 2].|**Hoch** (beseitigt `tokio` komplett aus Ring 0 und Ring 1) [cite: 2].|
|**12. Isolierte Schatten-Adaptivität (Velocity-PI, JSD+Catoni-CUSUM, Cholesky-LinUCB)**|Passt Poolgrößen, Cache-Druck und Fusionsgewichte kontrolliert an wechselnde Lasten an, ohne je Determinismus oder Latenz-SLAs zu gefährden [cite: 1].|Erhöhter Validierungsbedarf (≥ 1.000 IPS-Entscheidungen mit 95-%-CI > 0 und ≥ 14 Tage Schattenbetrieb vor Aktivierung) [cite: 1].|**Mittel** (bewusst auf Ausbaustufe 1.2 hinter Feature-Flag und ≤ 2 % CPU-Budget verlagert) [cite: 1].|

---

## 3. Schichtenmodell, Crate-Topologie und Engineering-Regeln

### 3.1 Fünf-Ringe-Architektur und erlaubte Abhängigkeiten

Abhängigkeiten zeigen ausschließlich in denselben oder einen niedrigeren Ring (statisch durch Architekturtests erzwungen). Ring 0 und Ring 1 enthalten kein `tokio`; `unsafe` ist ausschließlich in drei markierten Unsafe-Inseln erlaubt (`contextra-sys`, `contextra-simd`, ab 1.1 `contextra-ffi`), alle übrigen Crates tragen `#![forbid(unsafe_code)]` [cite: 1, 2].

  

|**Ring**|**Crate**|**Rolle & Konsolidierungsstand**|**Erlaubte interne Kanten**|**Externe Schlüssel-Abhängigkeiten (Prod)**|
|---|---|---|---|---|
|**Ring 0**|`contextra-types`|Einzige Quelle für Domänentypen, `NonZero*`-IDs, Profile, `ContextraError`, `DetMap`/`DetSet` (`XXH3-64`), alle Kernkonstanten|keine|`blake3`, `crc32fast`, `twox-hash`, `serde`, `serde_json`, `thiserror`|
|**Ring 0**|`contextra-sys`|**Unsafe-Insel 1:** `rustix`-basierte Syscalls (`fsync`, `fdatasync`, `sync_dir`, `DirLock`, `O_DIRECT` + `STATX_DIOALIGN`, `RWF_DSYNC`/`RWF_DONTCACHE`/`RWF_ATOMIC`, `fallocate`, `statfs`, `CLOCK_BOOTTIME`, `mlock`-`LockedSecret<N>`, `CountingAlloc`); kein `mmap`|keine|`rustix`, `libc` (minimaler Flag-Fallback), `windows-sys`, `thiserror`, `tracing`|
|**Ring 0**|`contextra-simd`|**Unsafe-Insel 2:** Distanzkerne (`f32`, `u8`/SQ8, gemischt) für AVX-512, AVX2, ARM64-NEON, Scalar mit Laufzeit-Dispatch|keine|keine|
|**Ring 0**|`contextra-ports`|Rein synchrone Speicher-Ports (`KvRead`, `KvCursor`, `CommitSink`/`CommitHandle`, `CommitApplier`, `IndexCache`, `BackupSource`, `Vfs9`/`VfsFile9`), Lösch-/Scanner-/Zeit-/Metrik-Ports|`types`|`blake3`, `bytes`, `serde`, `thiserror` (`futures-util` nur opt-in `async-ports`)|
|**Ring 0**|`contextra-crypto`|`AES-256-GCM-SIV`, `CMT-4` Key Commitment, `HKDF-SHA256`, `Argon2id`, `KeyProvider`, `SubjectKeyStore`, `EpochKeyAnchor`, `MonotonicRollbackAnchor`, Ed25519-`DeletionProofV4`, HPKE (RFC 9180), `Zeroize`|`ports`, `types`|`aes-gcm-siv`, `argon2`, `blake3`, `ed25519-dalek` (`curve25519-dalek ≥ 5.1.0`), `hkdf`, `sha2`, `zeroize`, `rustix`|
|**Ring 0**|`contextra-text`|Synchroner Volltext-Kern: BM25/BM25F, Block-Max-WAND, `search_stoppable`, deutscher/mehrsprachiger Analyzer + Komposita-Zerlegung, Feature `domain-vocabs`|`ports`, `types`|std-basiert, deterministisch|
|**Ring 0**|`contextra-vector`|Flat-SQ8 + segmentiertes HNSW + ACORN-1/γ, `AdaptiveEf`, optional DiskANN/RaBitQ; persistiert ausschließlich über `IndexCache` (keine Kante zu `contextra-sys`)|`ports`, `simd`, `types`|keine System-/mmap-Deps|
|**Ring 0**|`contextra-graph`|CSR-Graph (`DetMap`), gewichtetes Forward-Push-PPR, Hyperkanten, Leiden, Edge-Reinforcement, `GraphErasure` (Feature `graph`, ab 1.1)|`ports`, `types`|deterministische Container|
|**Ring 1**|`contextra-store`|Einheitlicher Speicherkern (Wert-Log, Zeigerindex, Superblock/Checkpoint, S3-FIFO, FADE-Löschkern, Scrubber, integriertes `BackupSource`); 0 `tokio`, 0 `ahash`, 0 `rand`, 0 `parking_lot`, 0 `serde`|`crypto`, `ports`, `sys`, `types`|`arc-swap`, `blake3`, `bytes`, `crc32fast`, `thiserror`, `tracing`|
|**Ring 2**|`contextra-ingest`|Einziger strukturbewusster Chunker, Ressourcen-Limits gegen ZIP-/XML-Bomben, Feature `ingest-office`|`types`|Format-Parser (opt-in)|
|**Ring 2**|`contextra-infer-http`|Lokaler HTTP-/Unix-Socket-Embedder (`localhost`-only), Circuit Breaker, Modellfingerabdruck-Bindung|`ports`, `types`|lokaler HTTP-Client|
|**Ring 3**|`contextra-engine`|Fach-Records (`ChunkRecord`, `DocumentManifest`), Collections, `EngineApplier`, Pre-Scope-Hybridsuche, Fusion, Kalibrierung, Packer, Löschkette, `_ctx.relations`, Habituation, Decay, Konsolidierung, `ClmScratchpad`|`crypto`, `ports`, `store`, `text`, `types`, `vector`|`roaring` u. a.|
|**Ring 3**|`contextra-adapt`|Isolierte Schatten-Adaptivität (Velocity-PI, Homöostat, JSD+Catoni-CUSUM, Cholesky-LinUCB, FC-TS, IPS; Feature aus, ab 1.2)|keine|rein mathematisch, 0 I/O|
|**Ring 4**|`contextra`, `contextra-cli`, `contextra-mcp`, `contextra-ffi`|Öffentliche Fassade (≤ 20 Methoden + Sub-Handles, keine direkte Kante zu `contextra-store`), CLI (inkl. `doctor`, `migrate`), Stdio-MCP-Server, **Unsafe-Insel 3** C-ABI (`contextra-ffi`, ab 1.1)|`engine`, `ingest`, `infer-http`, `ports`, `types`|CLI/MCP/FFI-Bindungen|
|**Tooling**|`contextra-testkit`, `tests/arch`, `tests/e2e`, `contextra-bench`, `storebench`|`CrashVfs`, `MemStore`, Konformanzsuiten, Architektur-Gates, E2E-Abnahme gegen Release-Binary, Benchmarks|`ports`, `types` (+ Testziele)|`loom`, `shuttle`, `proptest`, `redb` (Orakel), `kani`|

[cite: 1, 2]

  

### 3.2 Verbindliche Engineering-Regeln

1. **Zero-Panic & Overflow-Schutz:** Produktionscode verbietet per Clippy-`-F`-Gate `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `unreachable`, `indexing_slicing`, `string_slice`, `await_holding_lock` und `await_holding_refcell_ref`. Parser, Codecs, Krypto und Budget-Accounting verwenden strikt `checked_*`/`saturating_*`; `[profile.release]` und `[profile.bench]` setzen `overflow-checks = true` [cite: 1].
    
2. **Unsafe-Inseln & Geheimnisse:** Jeder `unsafe`-Block trägt einen `// SAFETY:`-Nachweis. Schlüsseltypen implementieren weder `Clone`, `Default` noch `Serialize`, nur geschwärztes `Debug`, und `ZeroizeOnDrop` [cite: 1].
    
3. **Determinismus & Cross-ISA:** Zeit nur über `Clock`/`BootClock`, Zufall über `Rng` (`OsRng` nur für Krypto/Salts), keine Zufalls-Hashmaps in Entscheidungslogik (`DetMap`/`BTreeMap`). SQ8-Bulk-Scans akkumulieren bit-exakt in `i32`, Top-`3·k`-`f32`-Rescoring nutzt eine feste, FMA-freie `f64`-Reduktion für bit-identische Rankings auf x86_64 und ARM64 [cite: 1].
    
4. **Durable Write &** **`fsyncgate`****:** Alle dauerhaften Dateioperationen laufen über `contextra-sys`. Nach einem `fdatasync`/`fsync`-`EIO` ist der Store sofort `Poisoned` — **kein** zweiter Sync-Versuch auf demselben FD, weil Linux fehlgeschlagene Page-Cache-Seiten nach Writeback-Fehler als sauber markiert [cite: 1, 22, 23].
    
5. **Compile-Time-Lock-Rangordnung:** Ein `RankedMutex<T, const RANK: u16>` erzwingt streng steigende Lock-Ränge zur Übersetzungszeit; `LockScope<const HELD: u16>` ist `!Send + !Sync`, sodass kein Lock über Thread- oder `await`-Grenzen gehalten werden kann [cite: 2].
    
6. **Fehlerdesign & Typ-Invarianten:** `size_of::<ContextraError>() <= 24`; neue Varianten nur am Ende; PII-freie strukturierte Fehlerstufen (`ErasureIoStage`) plus optionales `os_errno` ohne Dateipfade oder Nutzdaten; Null-IDs werden durch `NonZeroU64`/`NonZeroU32`-Newtypes ausgeschlossen [cite: 1, 2].
    
7. **Prüfsummenstrategie:** `BLAKE3` für Dateidigests, Superblock, Frame-Kette, `M_rec` und `CMT-4`; `XXH3-64` (über Ring 0) für Record-Prüfsumme `X`, unverschlüsselte Index-Blöcke und Cache-Keys; `CRC-32 IEEE` ausschließlich für den 60-B-Frame-Kopf. Kein `CRC-32C` [cite: 1, 2].
    
8. **Lieferkette & Build-Profile:** Gepinnte Toolchain (`Rust 1.89.0`), `--locked` überall, `cargo deny check` + `cargo audit` (0 Advisories, 0 _yanked_ Crates), automatische CycloneDX-1.6-SBOM. `contextra-ffi` baut ausschließlich mit `panic = "unwind"` (erzwungen durch `#[cfg(panic = "abort")] compile_error!`) [cite: 1, 2].
    
9. **Eine Definition je Konstante:** Jede Kernkonstante existiert genau einmal in `contextra-types` [cite: 1, 2].
    

### 3.3 Vollständiges Invariantenregister

|**Kürzel**|**Verbindliche Invariante**|
|---|---|
|`INV-LAYER-1/2`, `INV-UNSAFE-1`|Abhängigkeiten zeigen nur nach unten; Ring 0/1 sind frei von `tokio`; `unsafe` nur in `contextra-sys`, `contextra-simd`, `contextra-ffi` [cite: 1].|
|`INV-TENANT-1/2`|`TenantId(0)` ist reserviert (`SYSTEM`, kein `Default`); strikt 1 Mandant je Store-Verzeichnis, eigener `store_id` und eigener `Store-DEK` [cite: 1].|
|`INV-COMMIT-1/2`|Ein Commit ist genau ein atomarer Log-Frame mit monotoner `CommitSeq`; ein Slot ist bei Snapshot `s` sichtbar gdw. `ins_seq <= s < ret_seq` [cite: 1].|
|`INV-LOG-1/2/3`|Bestätigte Log-Seiten werden nie überschrieben, Segmente nie wiederverwendet; bestätigte Korruption wird nie still gekürzt; `visible_seq <= confirmed_seq` [cite: 1].|
|`INV-LOG-4`|`XXH3-64` (`X`) nutzt den rein `store_id`-abhängigen Seed mit `commit_seq = 0`; `K` bindet `(rec_seq_i ‖ X_i)`; Recovery berechnet `X` über alle Rumpfbytes jedes Records verpflichtend neu [cite: 2, 3].|
|`INV-LOG-5`|Kein Commit-Frame wird vor `fdatasync` des 4-KiB-`SegmentHeader` geschrieben; beweisbar unbestätigte Torn-Activation-Header werden ohne ID-Wiederverwendung entfernt [cite: 3].|
|`INV-PUB-1/2/3`|Keine Datei wird vor `fsync + sync_dir` (`DurableFileWitness`) referenziert; Altdateien verschwinden erst nach Superblock-Switch; jedes neue Verzeichnis inkl. Elternverzeichnis von `data_dir` wird vor erster Bestätigung gesynct; ein valider neuerer Superblock-Slot fällt bei defektem Checkpoint nie still auf den älteren Slot zurück [cite: 1, 6, 7].|
|`INV-RECOVER-1/2/3`|Nach Absturz sind alle bestätigten Commits sichtbar, kein unbestätigter halb sichtbar; gelöschte Dateien tauchen nicht wieder auf; `reload_cold()` nach Sync-Fehler liest ausschließlich über verifiziertes, nicht auf Buffered I/O zurückfallendes `O_DIRECT` [cite: 1, 22, 24].|
|`INV-VIEW-2`|`Arc<StoreView>` trägt alle Lese-Daten (`visible_seq`, `generations`, strukturteilende `PointerTable` mit `O(k · log32 n)`-Publikation, `KeyRunSet`, `SegmentMap`); nur `ReadGate` wird live geprüft (`INV-DELETE-2`) [cite: 1, 2].|
|`INV-KEY-1`|Index-Schlüssel sind kanonische, PII-freie Struktur-Schlüssel (`≤ 128 B`) in lexikografischer Ordnung; at-rest sind alle `KeyRun`-Blöcke und Record-`key_box`-Bereiche unter `Store-DEK`-AEAD geschützt [cite: 2, 3].|
|`INV-CAP-1`, `INV-MEM-1`, `INV-ENOSPC-1`|Große Puffer entstehen nur gegen `Reservation<'_>` im `BudgetLedger`; alle RAM- und Checkpoint-Strukturen tragen harte Profil-Kappen mit Ablehnung vor Disk-I/O; `MAX_FILE_BYTES` und `RESERVE` garantieren `erase` bei 100 % Füllstand (CoW-FS abgelehnt) [cite: 1, 2, 3].|
|`INV-IDEM-1/2`, `INV-ID-1`|Raten- und zeitunabhängige Idempotenz je `(writer_id, writer_epoch)` über monotone `writer_seq` + `last_batch_hash`; `segment_id`, `subject_id`, `dek_id`, `CommitSeq` werden nie wiederverwendet [cite: 1, 3, 16, 17].|
|`INV-CACHE-1/2`, `INV-COMPACT-1`|Jede Index-Cache-Datei kann fehlen, ohne falsche Antworten zu erzeugen; fehlende Signale melden `degraded_signals`; Tilgungen werden erst entfernt, wenn kein Snapshot und keine ältere Fassung sie braucht (`BadgerDB #2286`-Clamping) [cite: 1, 25].|
|`INV-DELETE-1..6`, `INV-INLINE-1`|PII steht nie direkt inline im Index; `erase` blendet sofort aus (`ReadGate`), widerruft `Subject-DEK`, lagert FADE-konform um, kürzt unbestätigte Log-Abrisse beim Öffnen per `ftruncate(o) + fsync`, entfernt Altdateien erst nach 2 Checkpoints und 0 offenen `FileLease`-FDs, prüft zweistufig (`verify-erased`) und stellt erst nach leerer Graph-Löschqueue `DeletionProofV4` aus; Frist 24 h (`Regulated`) / 7 d [cite: 1, 2, 26].|
|`INV-SCRUB-1`, `INV-MIG-1`, `INV-ROLLBACK-1`|Versiegelte Segmente werden zyklisch ohne Schreibverschleiß gescrubbt (ableitbare Schichten heilen, Wahrheits-Bitrot fail-closed); Migrationen laufen ausschließlich Side-by-Side mit `min_reader_format`-Downgrade-Schutz; `boot_epoch` steigt bei jedem `boot_id`-/VMGenID-/FS-UUID-/Crash-/Uhr-Rücksprung, und ein aktiver `HW_ROLLBACK_ANCHOR` lehnt ältere Stände fail-closed ab [cite: 21, 27, 28, 29].|
|`INV-LOCK-1`, `INV-ASYNC-1`, `INV-CFG-1/2`|Compile-Time-Lock-Ordnung; kein async File-I/O im Store; ungültige Konfigurationen oder fehlendes Profil verhindern den Start fail-closed [cite: 1, 2].|
|`INV-SEARCH-1/2/3`, `INV-VEC-DEL-1`, `INV-GRAPH-DEL-1`, `INV-GRAPH-LOCAL-1`|Alle Signale einer Suche lesen denselben `CommitSeq`; Pre-Scope greift vor Signalausführung; keine Ghost-Pointer nach Vektor-/Graph-Löschung; lokale Graph-Löschkosten proportional zur Nachbarschaft (≤ 1.000 Hyperkanten synchron, Rest persistente Queue) [cite: 1].|
|`INV-ROB-1..9`, `INV-PID-1`, `INV-CLM-1`, `INV-EGRESS-1`, `INV-MCP-1/2`|Keine Aktorik; nie blockierende Steuerebene; Herkunft Pflicht; Vertrauensgrenze (`Perceived` wird nie automatisch `Verified`); monotone Boot-Zeit; budgetierter Hintergrund; `RetentionPin`-Schutz; Schattenpflicht für Adaptivität; P0-Coalescing mit sofortigem `CTX_ERR_P0_OVERFLOW`; Anti-Windup; gehashte `ClmScratchpad`-Auditkette; kein Egress; fail-closed MCP-Rechte [cite: 1].|

---

## 4. Speicherkern: Architektur, Byte-Formate, Protokolle und Schnittstellen

### 4.1 Architektur, Dateien und Thread-Modell

Der Speicherkern (`contextra-store`, `#![forbid(unsafe_code)]`, 0 `tokio`) betreibt genau **zwei eigene OS-Threads** [cite: 1, 2]:

  

- **`ctx-commit`** **(Ein-Schreiber):** Alleiniger Besitzer des aktiven Log-Segments (`Kind 1`), von `CommitSeq`, Kettenwert `K`, `WriterIdempotencyTable`, aktiver `PointerTable`, `KeyVersion`-Prüfung und `LatestValue`-Registern. Bündelt Schreibspuren `P0..P3` (Solo-Schreiber und `P0Safety`: `0 µs` Wartezeit; ab ≥ 2 parallelen Schreibern max. `250 µs` / 16 Commits / 256 KiB; 1/8-Quote für niedrige Spuren), schreibt auf 4-KiB-Grenzen mit exakt einem `fdatasync` und publiziert strikt in der Ordnung `confirmed_seq` → `PointerTable` → `ViewCell::store(Release)` → `CommitTicket`/`SeqWaiter` → `ApplyQueue` (entkoppelt an den `ComputePool`) [cite: 1, 2].
    
- **`ctx-maint`** **(gedrosselter Wartungs-Thread,** **`IoRateLimit`** **8 / 32 MiB/s):** Führt Segment-Pre-Warming ab 50 % Füllstand, Delta-`KeyRun`-Flushes, überlappungsbasierte Basis-Shard-Merges, Hot/Cold-FADE-Umlagerung (`Kind 1 → Kind 2`), `IndexCache`-Persistenz (`Kind 4`), Checkpoint-/Superblock-Publikation (`RANK_PUBLISH`), Subject-DEK-Widerruf (`RANK_KEYS`), 0-Write-Wear-Hintergrund-Scrubbing und Altdatei-Bereinigung nach `PinRegistry`-/`BackupLease`-Freigabe aus [cite: 2, 3].
    

|**Datei / Verzeichnis im `data_dir`**|**Namensschema & Größe**|**Eigentümer**|**Integrität & Sync-Regel**|
|---|---|---|---|
|`.dirlock`|`0 B`|`open()` / `close(self)`|Exklusives `flock(2)`, bleibt beim `Drop` bestehen (kein Inode-Race) [cite: 2].|
|`store.sb`|Exakt `8.192 B` (2 × 4.096 B)|`ctx-maint` / `open()`|Gepuffert vorab angelegt + `fsync` + `sync_dir`; schreibt nur inaktiven Slot (`gen & 1`), `fdatasync` (+ opt. `RWF_ATOMIC` bei HW-AWUPF); `BLAKE3-256` `H` + keyed `M` [cite: 2, 30].|
|`ckpt-{id:016x}.cckp`|Variabel (`≤ MAX_FILE_BYTES`)|`ctx-maint`|Einmalige 64-Bit-ID, `fsync` + `sync_dir` → `DurableFileWitness`; `BLAKE3-256` `D` im Superblock gespiegelt [cite: 2].|
|`log-{id:016x}.cseg` (Art 1/2)<br><br>`idx-{id:016x}.cseg` (Art 3/4)|`≤ MAX_FILE_BYTES` (25 Zeichen)|`ctx-commit` (Art 1) / `ctx-maint` (Art 2–4)|Zwei Präfixe trennen Wahrheit (`log-`) von ableitbaren Indizes (`idx-`) ohne Öffnen jeder Datei (Clean-Open ≤ 15 ms); `kind` im Kopf ist fail-closed verbindlich; keine Wiederverwendung [cite: 1, 2].|
|`RESERVE`|`16 / 64 / 192 MiB`|`budget.rs`|Per `fallocate(0)` + `fsync` + `sync_dir`; nur bei `ENOSPC`/`EDQUOT` für Löschung freigegeben [cite: 1, 2].|
|`keys/keys.hdr`, `keys/subjects.kdb`|`0600` (vorzugsweise externes Volume / TPM2-NV / KMS)|`contextra-crypto`|`keys.hdr` (Argon2id + Store-DEK + Offline-Recovery), `subjects.kdb` (2-Slot-Ping-Pong unter Epochen-KEK); niemals im Log oder Checkpoint [cite: 1, 2].|

**Verbindliche Erstanlage- und Durability-Kette:** Vor dem ersten bestätigten Commit eines neuen Stores führt `open()` streng sequenziell aus: (1) jedes neu angelegte Zwischenverzeichnis von oben nach unten `create_dir` → `sync_dir(parent)`; (2) `create_dir(data_dir)` → `sync_dir(parent(data_dir))` (scheitert `sync_dir(parent)` nur mit `EACCES`/`EROFS` auf schreibgeschütztem Root-Mount, wird `parent_dir_synced = false` im `OpenReport` protokolliert; jeder andere Fehler bricht ab); (3) `.dirlock` + `flock` + `sync_dir(data_dir)`; (4) bei Verschlüsselung `create_dir(keys/)` → `sync_dir(data_dir)` → `keys.hdr` + `subjects.kdb` + `fsync` + `sync_dir(keys/)`; (5) initialer Checkpoint `ckpt-0000000000000000.cckp` + `fsync` + `sync_dir(data_dir)`; (6) `store.sb` (8.192 B, Slot 0 Gen 0 und Slot 1 Gen 1) + `fsync` + `sync_dir(data_dir)`; (7) `RESERVE` per `fallocate(0)` + `fsync` + `sync_dir(data_dir)` [cite: 2, 7, 31, 32]. Jede neue Datei wird gepuffert erzeugt, vorallokiert und per `fsync + sync_dir` gesichert, niemals mit `O_DIRECT | O_CREAT` (vermeidet Orphan-Dateien bei `EINVAL` auf nicht-`O_DIRECT`-Dateisystemen und `i_size = 0`-Verlust bei Dateiverlängerung) [cite: 11, 33, 34].

  

### 4.2 Vollständige Byte-Formate (Speicherformat v9)

Alle Ganzzahlen sind **Little Endian**; alle reservierten Bytes sind zwingend `0x00` (`CodecError::NonZeroReserved`). Kein Dekoder alloziert Puffer aufgrund ungeprüfter Längenfelder vor Grenzen- und Prüfsummenprüfung [cite: 2].

  

#### 4.2.1 Superblock `store.sb` (8.192 B = 2 × 4.096 B, Slot = `generation & 1`)

|**Offset**|**Länge**|**Feld**|**Typ**|**Schutz**|**Semantik & Parser-Regel**|
|---|---|---|---|---|---|
|0|8|`magic`|`[u8; 8]`|H, M|`b"CTXSB009"`|
|8|4|`format_version`|`u32`|H, M|`9` (sonst `UnsupportedStoreVersion`)|
|12|4|`profile_id`|`u32`|H, M|Explizite Abbildung `1=Micro, 2=Edge, 3=Standard, 4=Regulated` (nie `as u32`); `0` oder `>= 5` → `UnsupportedProfile`|
|16|8|`generation`|`u64`|H, M|Strikt monoton; `(generation & 1) == slot_idx`|
|24|16|`store_id`|`[u8; 16]`|H, M|Einmalige 128-Bit-Zufalls-ID beim Anlegen|
|40|4|`incompat_flags`|`u32`|H, M|Bit 0 `ENCRYPTED`, Bit 1 `SUBJECT_DEK`, Bit 2 `INLINE_VALUES`, Bit 3 `WRITER_IDEM`, Bit 4 `ORDERED_KEYRUN`, Bit 5 `HW_ROLLBACK_ANCHOR`; unbekanntes Bit → `UnsupportedStoreVersion`|
|44|4|`compat_flags`|`u32`|H, M|Bit 0 `SCRUB_ENABLED`, Bit 1 `CLONE_GUARD_VMGENID`; unbekannte Bits ignoriert|
|48|8|`ckpt_id`|`u64`|H, M|Aktive Datei `ckpt-{ckpt_id:016x}.cckp`|
|56|8|`ckpt_seq`|`u64`|H, M|`CommitSeq` des Checkpoints|
|64|32|`ckpt_blake3`|`[u8; 32]`|H, M|`BLAKE3-256` über `ckpt` (`0..ckpt_len - 32`)|
|96|8|`ckpt_len`|`u64`|H, M|Exakte Byte-Länge (`<= MAX_FILE_BYTES`)|
|104|8|`boot_epoch`|`u64`|H, M|Monotoner Epochenzähler (`INV-ROLLBACK-1`)|
|112|16|`last_boot_id`|`[u8; 16]`|H, M|`/proc/sys/kernel/random/boot_id`|
|128|8|`epoch_kek_id`|`u64`|H, M|Aktive KEK-Epoche (`keys/subjects.kdb`)|
|136|8|`erased_through`|`u64`|H, M|Höchste vollständig physisch bereinigte `CommitSeq`|
|144|1|`clean_state`|`u8`|H, M|`0 = Running`, `1 = CleanClosed`|
|145|1|`min_reader_format`|`u8`|H, M|`9`; lehnt ältere Binaries fail-closed ab (`INV-MIG-1`)|
|146|1|`rollback_anchor_kind`|`u8`|H, M|`0=None, 1=Tpm2NvCounter, 2=EmmcRpmb, 3=ExternalAnchor`|
|147|5|`reserved_0`|`[u8; 5]`|H, M|Zwingend `0x00`|
|152|8|`log_end_seg`|`u64`|H, M|Letztes Log-Segment bei `clean_state == 1`|
|160|8|`log_end_off`|`u64`|H, M|4-KiB-ausgerichtetes Log-Ende bei `clean_state == 1`|
|168|16|`log_end_chain`|`[u8; 16]`|H, M|Kettenwert `K` am sauberen Ende|
|184|8|`hw_rollback_counter`|`u64`|H, M|Gespiegelter Hardware-Zählerstand (`0` ohne Anker)|
|192|16|`last_host_fingerprint`|`[u8; 16]`|H, M|`BLAKE3-128("CTX-HOST-FP-V9" ‖ boot_id ‖ machine_id ‖ vmgenid ‖ statfs_fsid)`|
|208|8|`last_scrub_epoch_s`|`u64`|H, M|Akkumulierte Boot-Sekunden des letzten vollständigen Scrubs|
|216|8|`scrub_corrupt_count`|`u64`|H, M|Persistente Anzahl unreparierter korrupter Wahrheitssegmente|
|224|32|`mac_m`|`[u8; 32]`|H|**M:** `BLAKE3-keyed("CTX-SB-MAC-V9", Store-DEK)` über `0..224` (unverschlüsselt `0x00`); `H` gültig + `M` falsch → `InvalidKey`|
|256|3.808|`reserved_1`|`[u8; 3808]`|H|Zwingend `0x00`|
|4.064|32|`hash_h`|`[u8; 32]`|–|**H:** `BLAKE3-256` über `0..4064`|

[cite: 2, 3]

  

#### 4.2.2 Segmentkopf `log-/idx-{id:016x}.cseg` (4.096 B) und Frame `CFR9` (`64 + n + 16` B)

|**Struktur**|**Offset**|**Länge**|**Feld**|**Schutz**|**Semantik**|
|---|---|---|---|---|---|
|`SegmentHeader` (4.096 B)|0 / 8 / 12 / 14|8 / 4 / 2 / 2|`magic` / `format` / `kind` / `flags`|H|`b"CTXSG009"`, `9`, `kind` (`1=Log`, `2=Reloc`, `3=KeyRun`, `4=IndexCache`), `flags` (Bit 0 `SEALED` [nur Art 2/3/4, nie In-Place-Overwrite auf Art 1], Bit 1 `SUBJECT_CLUSTERED`, Bit 2 `MULTI_COLLECTION_CACHE`, Bit 3 `KEYRUN_BASE_SHARD`)|
|`SegmentHeader`|16 / 32 / 40 / 48|16 / 8 / 8 / 8|`store_id` / `segment_id` / `first_seq` / `boot_epoch`|H|Fremddatei- & Namensbindung|
|`SegmentHeader`|56 / 72 / 76 / 80 / 96|16 / 4 / 4 / 16 / 8|`prev_seg_chain` / `cipher_id` / `index_kind` / `fingerprint` / `covered_seq`|H|`cipher_id`: `0=Plain`, `1=AES-256-GCM-SIV+CMT4`, `2=reserviert XChaCha20`; `index_kind` (`1..=5`), `fingerprint` & `covered_seq` nur Art 4|
|`SegmentHeader`|104 / 4.064|3.960 / 32|`reserved` / `hash_h`|H / –|`0x00` bzw. `BLAKE3-256` über `0..4064`; unaktivierte Log-Segmente starten mit `0x00` auf `0..8192`; Aktivierung erfolgt stets mit eigenem `fdatasync` vor dem ersten Frame|
|`Frame CFR9` (`64+n+16 B`)|0 / 4 / 8 / 16|4 / 4 / 8 / 8|`magic` / `payload_len` / `commit_seq` / `durable_seq`|C, K|`b"CFR9"` (`0x00000000` = unbeschriebenes Ende); `durable_seq` = höchste beim Schreiben bereits bestätigte `CommitSeq`|
|`Frame CFR9`|24 / 32 / 40 / 44 / 46 / 48 / 56|8 / 8 / 4 / 2 / 2 / 8 / 4|`writer_id` / `writer_seq` / `record_count` / `flags` / `writer_epoch` / `wall_ms` / `res_1`|C, K|`writer_id == 0` = ohne Idempotenz; sonst Writer-Wasserstand (`INV-IDEM-2`); `flags` (Bit 0 `GROUP_START`, Bit 1 `GROUP_END`, Bit 2 `SYSTEM`); `wall_ms: i64` (`i64::MIN` = unbekannt); `res_1 = 0x00`|
|`Frame CFR9`|60 / 64 / 64+n|4 / `n` / 16|`header_crc32` (`C`) / `records` / `chain_k` (`K`)|K / X+K / –|**C:** `CRC-32 IEEE(frame[0..60] ‖ store_id ‖ seg_id ‖ off)`. **K:** `BLAKE3-128` (keyed mit `Store-DEK` bei `cipher_id != 0`) über `prev_chain ‖ store_id ‖ seg_id ‖ off ‖ frame[0..64] ‖ (rec_seq_1 ‖ X_1) ‖ … ‖ (rec_seq_r ‖ X_r)`. Gruppe auf 4 KiB genullt.|

[cite: 2, 3]

  

#### 4.2.3 Record (104-B-Kopf + `key_box` + `crypto_hdr` + `body`), `KeyRunShard` und Checkpoint

|**Offset**|**Länge**|**Feld (Record)**|**Schutz**|**Semantik & Verschlüsselung (`key_box` + `CMT-4`)**|
|---|---|---|---|---|
|0 / 4 / 5 / 6|4 / 1 / 1 / 2|`total_len` / `kind` / `flags` / `key_len`|A, X|`total_len % 8 == 0`; `kind` `1..=9` (`Put`, `Tombstone`, `Catalog`, `EraseRequest`, `EraseComplete`, `TimeAnchor`, `GenerationBump`, `RetentionPin`, `RegisterSet`); `flags` Bit 0 `ENCRYPTED`, Bit 1 `RETENTION_PINNED`, Bit 2 `KEY_SEPARATE_AEAD`; `key_len <= 128`|
|8 / 16 / 20 / 24|8 / 4 / 4 / 8|`commit_seq` / `col_id` / `gen_id` / `subject_id`|K/M_rec (`commit_seq`); A, X (Rest)|`commit_seq` bei `AAD` **und** `X` genullt → Vorberechnung im Aufrufer-Thread & bitgleiche FADE-Umlagerung; geschützt durch `K` (Art 1) und `M_rec` (Art 2). `subject_id == 0` = kein Personenbezug|
|32 / 36 / 40 / 48|4 / 4 / 8 / 8|`source_id` / `dek_id` / `boot_epoch` / `boottime_ns`|A, X|`dek_id == 0` = Store-DEK; `boot_epoch: u64`|
|56 / 57 / 58 / 64|1 / 1 / 6 / 16|`lane` / `retention_class` / `reserved` / `index_key_hash`|A, X (+ M_rec)|`reserved = 0x00`; `index_key_hash = BLAKE3-128(index_key_mac_key, key)`|
|80 / 88|8 / 16|`checksum_x` (`X`) / `record_mac` (`M_rec`)|K / –|**X:** `XXH3-64` mit Seed `u64::from_le_bytes(BLAKE3("CTX-X-SEED-V9" ‖ store_id)[0..8])` über den Record mit genulltem `commit_seq = 0`, `X = 0`, `M_rec = 0`. **`M_rec`****:** `0x00` in Art 1; in Art 2 immer adressgebunden — verschlüsselt `BLAKE3-128(Store-DEK, store_id ‖ seg_id ‖ off ‖ rec[0..88])`, unverschlüsselt `BLAKE3-128("CTX-MREC-PLAIN-V9" ‖ store_id ‖ seg_id ‖ off ‖ rec[0..88])`.|
|104 / …|variabel|`key_box` (opt.) + `crypto_hdr` (opt.) + `body`|A, X|**Plain (****`ENCRYPTED=0`****):** `key ‖ value ‖ 8-B-Pad` (184 B Frame-Overhead). **Encrypted (****`KEY_SEPARATE_AEAD=1`****):** (1) `key_box`: `key_nonce[12] ‖ AES-256-GCM-SIV(Store-DEK, key) ‖ key_tag[16] ‖ 8-B-Pad` (`AAD_key = rec[0..8] ‖ 0u64 ‖ rec[16..80] ‖ store_id ‖ b"KEY"`); (2) `crypto_hdr` (48 B: `val_nonce[12] ‖ cmt4[32] ‖ res[4]`) + `AES-256-GCM-SIV(val_record_key, value) ‖ val_tag[16] ‖ 8-B-Pad` (`AAD_val` analog mit `b"VAL"`). Overhead je 1-Record-Frame: typisch 280 B (248 B bei `dek_id == 0` mit `KEY_SEPARATE_AEAD=0`). `record_key = HKDF-SHA256(DEK, store_id ‖ dek_id ‖ boot_epoch)`.|

[cite: 2, 3]

  

- **`KeyRunShard`** **(****`Kind 3`****):** 4-KiB-Header `CTXSG009` → sortierte 4-KiB-Datenblöcke mit Präfix-Kompression über kanonische PII-freie Struktur-Schlüssel (`shared: u16`, `unshared: u16`, `key_suffix`, `commit_seq: u64` absteigend, `key_version: u64`, `flags: u8` [`TOMBSTONE`, `INLINE` nur bei `subject_id == 0 && len <= 128`, `RETENTION_PINNED`], 16-B-`Lsn` oder Inline-Wert; Restart-Punkt alle 16 Einträge; 32-B-Block-Trailer `XXH3-64` bzw. bei `ENCRYPTED=1` zwingend `Store-DEK`-AEAD inkl. Fence-Block) → 4-KiB-Fence-Block (`min_key`, `max_key`, Separatoren) → 64-B-Footer (`b"KRN9END\0"` + `BLAKE3-256`) [cite: 2, 3]. Basis-Ebene umfasst `≤ KEYRUN_MAX_BASE_SHARDS` disjunkte Shards (`≤ MAX_FILE_BYTES`), Delta-Ebene `≤ 4` Deltas (Worst-Case-Punktlesen ≤ 10 Blöcke) [cite: 2, 3].
    
- **Checkpoint (****`ckpt-{id:016x}.cckp`****,** **`≤ MAX_FILE_BYTES`****):** 64-B-Kopf (`b"CTXCK009"`, `format=9`, `flags`, `store_id`, `ckpt_id`, `ckpt_seq`, `body_len`, `prev_ckpt_id`) + TLV-Rumpf (`type: u16`, `flags: u16`, `len: u32`, `data`; Pflicht-TLVs: `1=SegmentTable` [inkl. Shard-Grenzen, `earliest_purge_deadline`, `truncated_tail_bytes`, `corrupt_flag`, `last_scrub_epoch_s`], `2=ReplayAnchor`, `3=Counters` [inkl. `live_keys`], `4=Collections`, `5=ErasureGates`, `6=WriterIdempotencyTable` [64 B/Writer], `7=BootClockMap`; optionale TLVs: `8=IndexCaches`, `9=LatestValueRegisters`, `10=RetentionPins`, `11=ScrubState`) + 32 B `BLAKE3-256` `D` [cite: 2, 3].
    

### 4.3 Zustandsautomat, Syscall-Fehlerklassen-Matrix und Recovery-Regeln

`StoreInner::health` ist ein lock-freies `AtomicU8` (`Running=0, ReadOnlyDegraded=1, Poisoned=2, Draining=3, Closed=4`), ergänzt durch ein atomares `DegradedCause` (`NoSpace=1, QuotaExceeded=2, ReadOnlyFilesystem=3`) [cite: 2].

  

|**Fehlerklasse (`errno`)**|**Schreib-/Sync-Pfad (`pwrite`, `fdatasync`, `fsync`, `fallocate`, `ftruncate`)**|**Namespace-Pfad (`open`, `unlink`, `sync_dir`, `mkdir`)**|**Lesepfad (`pread`)**|**Folgezustand & Wiederholbarkeit**|
|---|---|---|---|---|
|`EIO` / Short-Write|Sofort `Poisoned` (kein zweiter Sync-Versuch, `fsyncgate`); offene Tickets `DurabilityOutcomeUnknown`|Vor Publikation: Abbruch (Datei bleibt Waise, kein SB-Switch) → `Retryable`; nach `store.sb`: `Poisoned`|`StoreError::Io` (auf `store.sb`/`ckpt`: fatal; auf versiegeltem Datenblock: Bitrot-Verdacht)|Schreib-/SB-Sync: `Poisoned` (nur `reload_cold`)|
|`ENOSPC` / `EDQUOT`|`RESERVE` freigeben → `ReadOnlyDegraded` (`NoSpace \| QuotaExceeded`); Lesen & `erase` bleiben offen|`create`/`fallocate` → `ReadOnlyDegraded`; `unlink` → Retry|–|`ReadOnlyDegraded` (rückkehrbar nach `erase`)|
|`EROFS`|Sofort `ReadOnlyDegraded` (`ReadOnlyFilesystem`); bei `fdatasync`: `Poisoned` für unbestätigte Gruppe|Sofort `ReadOnlyDegraded` (`ReadOnlyFilesystem`); `erase` lehnt mit `ReadOnlyFilesystem` ab|–|Nicht im Prozess heilbar (`close()` + Remount)|
|`EINTR`|Deterministischer Retry-Loop bis `MAX_EINTR_RETRIES = 16` (mit Offset-Fortschritt); darüber → `Poisoned`|Retry-Loop bis 16, danach `Retryable`|Retry-Loop bis 16|Kein Zustandswechsel im Budget|
|`EMFILE` / `ENFILE`|Rotation: `Retryable`, kein `Poisoned`|`StoreError::FdExhausted` (`Retryable`), **kein** **`Poisoned`**; `reserved_emergency_fd` sichert `prepare_shutdown`|`StoreError::FdExhausted` (`Retryable`)|`Running` bleibt erhalten|
|`ENOMEM`|Vor Write: `BudgetExhausted`; nach Write: `Poisoned`|`BudgetExhausted` (`Retryable`), Cache schrumpfen|`BudgetExhausted` (`Retryable`)|`Running` bleibt erhalten|
|`ESTALE`|Sofort `Poisoned`|Sofort `Poisoned`|`Poisoned`|Nur `close()` + Remount|
|`EBUSY`|Auf aktivem Log: `Poisoned`|`flock`: `AlreadyLocked`; `unlink`: `Retryable` mit exponentiellem Backoff (`100 ms..30 s`)|`Retryable`|Kein Busy-Spin|
|`EINVAL`|`O_DIRECT`: prüfe `STATX_DIOALIGN`; in `reload_cold()` → `ColdReloadRequiresDirectIo`|Nie `O_DIRECT\|O_CREAT`; in `Regulated` fatal `UnsupportedFilesystem`|`ColdReloadRequiresDirectIo`|Fail-closed auf ungeeignetem FS|

[cite: 2, 7, 12, 34, 35]

  

**Lückenlose Öffnungs-, Superblock- und Log-Ende-Regel (****`open()`** **an 4-KiB-Offset** **`o`****, erwartete** **`CommitSeq = s`****):**

  

1. **Superblock-Auswahl (kein stiller Rollback):** Wähle den Slot mit maximaler `generation`, dessen `H` und (bei Verschlüsselung) `M` gültig sind. Ein Rückfall auf den älteren Slot ist **ausschließlich** zulässig, wenn der neuere Slot selbst ungültiges `H`/`M` trägt (Torn Write). Ist der neuere Slot kryptografisch valide, dessen `ckpt` fehlt oder beschädigt ist, bricht `open()` zwingend fail-closed ab (`MissingCheckpoint` / `CorruptSuperblock`) [cite: 2, 6].
    
2. **Rollback-Anker & Schlüssel-Nachlauf:** Bei `HW_ROLLBACK_ANCHOR` muss `sb.hw_rollback_counter >= anchor.read_counter() - 1` gelten (sonst `RollbackDetected`; Differenz 1 heilt einen Absturz zwischen `increment` und `fdatasync(store.sb)` und wird sofort nachgezogen). Anschließend überschreibt `open()` einen inaktiven `subjects.kdb`-Slot mit `epoch < epoch_kek_id` samt `fsync` [cite: 2, 28].
    
3. **Segmentkopf-Prüfung (Offset** **`0..4096`****):** (a) `0..8192 == 0x00`, höchste Datei, nicht im Checkpoint → unaktiviertes Prewarm-Segment. (b) `0..4096 != 0x00` mit ungültigem `H`: Sind **alle vier** Bedingungen erfüllt — höchste `log-*.cseg`-Datei, nicht in `ckpt.segment_table`, `clean_state == 0` oder `log_end_seg < seg_id`, kein gültiger `CFR9`-Frame ab Offset 4.096 — liegt ein beweisbar unbestätigter Torn-Activation-Header vor → `unlink + sync_dir`, Zähler im `OpenReport`, neues Segment `seg_id + 1`; fehlt auch nur eine Bedingung → `Err(LogCorruption)` [cite: 3].
    
4. **Frame- und Rumpfprüfung an Offset** **`o`****:** Ein Frame ist genau dann vollständig gültig, wenn `magic == b"CFR9"`, `C` gültig ist, `commit_seq == s`, für **jedes** Record die über alle Rumpfbytes neu berechnete Prüfsumme `X_calc == X_stored` gilt und `K` über `prev_chain ‖ store_id ‖ seg_id ‖ off ‖ frame[0..64] ‖ (rec_seq_1 ‖ X_1) … (rec_seq_r ‖ X_r)` gültig ist [cite: 3].
    
5. **Verzweigung am Log-Ende:** Ist der Frame an `o` nicht vollständig gültig: (a) aktiviertes Folgesegment mit `prev_seg_chain == K_vor(o)` → weiter im Folgesegment; (b) `s <= ckpt_seq` **oder** aktiviertes Folgesegment mit abweichender Kette **oder** irgendeine spätere 4-KiB-Seite mit gültigem `C` und `durable_seq >= s` → `Err(LogCorruption)`; (c) sonst beweisbar nie bestätigter Abriss → sofort `ftruncate(o) + fsync(seg)`, Vormerkung unter `INV-DELETE-5` (`truncated_tail_bytes > 0`), neues Segment `seg_id + 1`, Meldung im `OpenReport` [cite: 2, 3].
    
6. **Kaltes Neuladen nach** **`Poisoned`** **(****`reload_cold`****):** Erfordert `direct_io_verified == true` (geprüft über `fs_class`, `/proc/mounts`, `statx(STATX_DIOALIGN)` und realen 4-KiB-Probe-Read; ausgeschlossen: `tmpfs`, `overlayfs`, `FUSE`, `NFS`, `ZFS`, `btrfs`, `ext4 data=journal`). Ohne verifiziertes `O_DIRECT` scheitert `reload_cold()` fail-closed mit `ColdReloadRequiresDirectIo`. Ein gemeldeter `pread`-Rückfall gilt ausschließlich für den regulären Lesepfad in Testumgebungen (`allow_buffered_fallback_for_tests`, in `Regulated` verboten) [cite: 2, 10, 12, 13, 22, 24, 34].
    

### 4.4 Nebenläufigkeit, Lock-Ränge, Idempotenz, Admission und Scrubbing

**Compile-Time-Lock-Rangordnung (streng steigend, Disk-I/O im Kern nur unter Rang 20 und selten Rang 50):**

`5 DOC_STRIPES (Engine, nur bis Gated) → 10 RANK_LANES (P0..P3, µs) → 20 RANK_PUBLISH (Checkpoint/Superblock, nur ctx-maint) → 30 RANK_VIEW (0-Lock ArcSwap in Prod; RwLock unter Loom/Shuttle) → 40 INDEX_BUILD → 45 INDEX_GRAPH → 50 RANK_KEYS (subjects.kdb) → 60 RANK_PINS (PinRegistry) → 70 RANK_CACHE_SHARD (einzelner S3-FIFO-Shard)` [cite: 1, 2].

  

**`Snapshot`****-Revocation &** **`FileLease`****:** `PinRegistry` kappt aktive Snapshots (`16 / 64 / 256`). Jeder `Snapshot` prüft bei `get`, `get_many_sorted`, `cursor.advance()` (alle 64 Schritte und vor Block-I/O) sowie `log_scan` das atomare `pin_revoked` und `deadline_mono_ns` (`30 s`) → deterministisches `SnapshotExpired`. Bei regulärer Umlagerung widerruft `ctx-maint` abgelaufene Pins und löscht Altdateien nach 100 ms Grace-Tick; bei DSGVO-`Purged` wartet `execute_erase` zwingend auf `FileLease::is_released() == true` (0 offene Alt-FDs) und meldet sonst fail-closed `EraseBlockedByLeakedSnapshot` [cite: 2, 26].

  

**Writer-Wasserstand-Idempotenz (****`INV-IDEM-2`****):** Jeder Writer (`MAX_WRITERS = 256 / 1.024 / 4.096`, 64 B/Writer im RAM und Checkpoint TLV 6) sendet `WriterToken { writer_id, writer_epoch, writer_seq }`: `writer_epoch < stored` → `StaleWriterEpoch`; gleiche Epoche + `writer_seq == last_writer_seq` + gleicher `batch_hash` → `Committed { seq, deduplicated: true }`; abweichender `batch_hash` → `IdempotencyPayloadMismatch`; `writer_seq < last` → `IdempotencySequenceSuperseded`; `writer_seq > last + 1` → `IdempotencySequenceGap` [cite: 3, 16, 17].

  

**Admission-Control & Basis-Shard-Merge (****`INV-CAP-1`****):** Überschreitungen von `MAX_LIVE_KEYS`, `POINTER_TABLE_HARD_CAP` (inkl. gepinnter Pfadkopien), `MAX_WRITERS`, `MAX_ACTIVE_SNAPSHOTS`, `MAX_REGISTERS` (`64/256/1.024`), `MAX_RETENTION_PINS` (`1.024/8.192/65.536`), `MAX_BOOT_EPOCHS_IN_CKPT` (`256/1.024/4.096`), `MAX_PENDING_ERASURES` (`16/64/256`) oder `ApplyQueue` (`1/4/16 MiB`) werden vor Disk-I/O typisiert abgelehnt (`Delete`/`erase` bleiben stets offen) [cite: 3]. Bei 4 Delta-Läufen verschmilzt `ctx-maint` ausschließlich überlappende Basis-Shards und splittet Ausgaben bei `0,85 · MAX_FILE_BYTES` [cite: 3].

  

**Hintergrund-Scrubbing (****`INV-SCRUB-1`****):** `ctx-maint` prüft alle versiegelten Segmente zyklisch (`30 / 14 / 14 / 7 d`, gedrosselt auf `2 / 8 / 32 / 16 MiB/s`, Pause bei Vordergrundlast oder `battery < 15 %`) per `O_DIRECT + RWF_DONTCACHE` (0 B Flash-Write-Wear) [cite: 3]. Normal-Scrub prüft Header, `C`/`K`, `X`, `M_rec`, `KeyRun`-Blöcke und `ckpt`-Digests ohne `Subject-DEK`; on-demand `Thorough` prüft zusätzlich `CMT-4` und Entschlüsselung [cite: 20]. Defekte `Kind 3/4`-Dateien werden aus dem Log neu gebaut; defekte `Kind 1/2`-Wahrheitssegmente werden persistent als `corrupt` markiert (`scrub_corrupt_count += 1`), alarmiert und brechen FADE/`verify-erased` fail-closed ab (`LogCorruption`), bis ein Backup-Restore oder explizit protokolliertes `erase --allow-corrupt-source` erfolgt [cite: 21].

  

**Side-by-Side-Migration & Downgrade-Schutz (****`INV-MIG-1`****):** Jede Hauptformat-Migration (`contextra migrate --from <alt> --to <neu> --profile <P>`) öffnet die Quelle unter `.dirlock` rein lesend (Vorab-Prüfung `free_bytes >= 1,25 · size(alt) + RESERVE`, keine offenen Löschaufträge), streamt lebende Einträge/Metadaten/`erased_through` in das neue Verzeichnis, prüft Schlüsselzahl + sortierten BLAKE3-Gesamtdigest, schließt sauber (`clean_state = 1`) und schreibt `MIGRATION_COMPLETE + fsync + sync_dir`. Bei Abbruch bleibt die Quelle 100 % unverändert rückfallfähig; `min_reader_format` und `incompat_flags` sperren ältere Binaries fail-closed [cite: 27, 36, 37].

  

### 4.5 Kanonische synchrone Ports und Kern-API (Rust 1.89)

```rust
//! Synchrone Kern-Ports (`contextra-ports`, Ring 0, `#![forbid(unsafe_code)]`, 0 `tokio`).

pub trait KvCursor: Send {
    fn advance(&mut self) -> Result<Option<(&[u8], &[u8])>>;
    fn seek(&mut self, target: &[u8]) -> Result<()>;
}

pub trait KvRead: Send + Sync {
    fn seq(&self) -> CommitSeq;
    fn get(&self, key: &[u8]) -> Result<Option<Bytes>>;
    fn cursor<'a>(
        &'a self,
        start: Bound<&'a [u8]>,
        end: Bound<&'a [u8]>,
        stop: &'a (dyn Fn() -> bool + Send + Sync),
    ) -> Result<Box<dyn KvCursor + 'a>>;
}

pub trait CommitHandle: Send + Sync {
    fn wait(self: Box<Self>) -> Result<CommitSeq>;
    fn wait_timeout(self: Box<Self>, timeout: Duration) -> Result<Option<CommitSeq>>;
    fn poll_seq(&self) -> Option<Result<CommitSeq>>;
}

pub trait CommitSink: Send + Sync {
    fn submit_opaque(&self, lane: WriteLane, ops: &[OpaqueOp<'_>]) -> Result<Box<dyn CommitHandle>>;
    fn commit_opaque_blocking(&self, lane: WriteLane, ops: &[OpaqueOp<'_>]) -> Result<CommitSeq> {
        self.submit_opaque(lane, ops)?.wait()
    }
}

pub trait CommitApplier: Send + Sync {
    fn apply(&self, view: &DurableView<'_>) -> Result<()>;
    fn on_generation_cutover(
        &self,
        col: CatalogColId,
        old_gen: GenerationId,
        new_gen: GenerationId,
        cutover_seq: CommitSeq,
    ) -> Result<()> {
        let _ = (col, old_gen, new_gen, cutover_seq);
        Ok(())
    }
}

pub trait IndexCache: Send + Sync {
    fn load(&self, kind: IndexKind, expected_fingerprint: [u8; 16]) -> Result<Option<Box<dyn CacheReader>>>;
    fn store(
        &self,
        kind: IndexKind,
        covered_seq: CommitSeq,
        fingerprint: [u8; 16],
        source: &mut dyn BlockSource,
    ) -> Result<()>;
    fn invalidate(&self, kind: IndexKind) -> Result<()>;
}

pub trait BackupSource: Send + Sync {
    fn begin_backup(&self) -> Result<(BackupManifest, Box<dyn BackupLease>)>;
    fn verify_restore_eligible(&self, manifest: &BackupManifest, current_erased_through: CommitSeq) -> Result<()>;
}
```

Der Store `Store<P: Profile>` (samt 0-Cost-Type-Erasure `DynStore` für CLI/FFI) stellt die flache Kern-API bereit: `open`, `commit(lane, batch) -> Result<CommitTicket, CommitRefused>`, `register_writer`, `snapshot` (mit `get`, 0-Alloc-`get_many_sorted(&keys, &mut out)`, `cursor`, `cursor_keys_only`, `log_scan`), `seq_waiter`, `latest`, `resolve_seq_at_boottime`/`wall_ms`, `update_wall_trust`, `plan_erase`, `execute_erase(plan, Irreversible)`, `verify_erased`, `enforce_purge_deadlines`, `scrub_now`, `read_gate`, `health`, `degraded_cause`, `stats`, `budget_ledger`, `reload_cold`, `prepare_shutdown` und besitznehmendes `close(self)` sowie `inspect_store_readonly` [cite: 2].

  

---

## 5. Hybrid-Retrieval, Ingest, Weltmodell und deterministische Kognition

### 5.1 Normative 8-stufige Hybrid-Suchpipeline

Jedes Signal ist einzeln abschaltbar; **BM25-only** ist ein vollwertiger Betriebsmodus [cite: 1].

  

1. **Grenze:** `k ← min(k, MAX_SEARCH_K)` (`MAX_SEARCH_K = 1.000 [F]`) [cite: 1].
    
2. **Atomarer Snapshot-Pin:** Ein einheitlicher `(CommitSeq, GenerationId)`-Stand über `Store::snapshot()` (0 Locks, 0 Retries); Deadline-Prüfung startet sofort (Ablauf in Vorphase → leere Treffer, `deadline_hit = true`, `DegradedSignal::Scope`) [cite: 1, 2].
    
3. **Pre-Scope (vor jeder Signalausführung):** Einmalige Berechnung der gültigen Slot-Menge als `RoaringBitmap`: $$\text{allowed} = \text{VisTable}(\text{seq}) \setminus \text{ErasureGate} \setminus \text{Superseded} \cap \text{MetadataIndex}(\Phi) \cap \text{TimeWindow} \cap \text{ValidityWindow} \cap \text{MemoryType} \cap \text{TrustMin} \cap \text{Scope}$$ Mandanten-, Scope-, Taint- und Löschprüfungen entfallen niemals aus Zeitgründen [cite: 1].
    
4. **Parallele Signale auf** **`ComputePool`** **(****`DeadlineGuard`****-Prüfung alle 64 Schritte):**
    
    - **Vektorsignal:** ARM64-NEON (`sdot`/`udot`, `vmull_u8`) und AVX2/AVX-512 4-Vektor-Batch-Kerne, L2-Normalisierung beim Insert, branchlose Finite-Prüfung, bit-exakte `i32`-Akkumulation + FMA-freies `f64`-Top-`3·k`-Rescoring [cite: 1]. Für `|allowed| ≤ 5.000 [P]` exakter SQ8-SIMD-Scan + `f32`-Nachbewertung aus dem Log-Record (im `Micro`/L1-Pfad auf eMMC ohne Nachbewertung) [cite: 1]. Darüber segmentiertes HNSW (unveränderliche 4k–32k-Segmente + Flat-Tail ≤ 4.096, ParlayANN-Build, `calibrate_ef()` mit `RECALL_EF_FLOOR = 128 [P]`, `Patience`-Early-Stop, ACORN-1 in `Edge`, optional ACORN-γ in `Standard`/`Regulated`) mit Nachbarschaftsreparatur bei Löschung und Rebuild ab 10 % Tombstones [cite: 1].
        
    - **Textsignal:** BM25 (`k1 = 1,5`, `b = 0,75 [F]`) + Block-Max-WAND (ergebnisgleich zu erschöpfend, Tie-Break `DocId`) + `search_stoppable` auf `allowed`; deutscher/mehrsprachiger Analyzer (NFC, Umlaut-/Eszett-Faltung, atomare URL-/E-Mail-/Kennungs-Token, DP-Komposita-Zerlegung, optional `domain-vocabs`) [cite: 1].
        
    - **Relations-/Graph-Signal (ab 1.1):** Anker aus Anfrage oder Top-Text-/Vektortreffern; fehlende Anker melden explizit `DegradedSignal` [cite: 1].
        
5. **Fusion (auf** **`3·k`** **Kandidaten, Kürzung auf** **`k`** **erst danach):** Weighted RRF (`RRF_K = 60 [F]`) oder `FusionMode::Convex` (normalisierte Rohscores); jeder Treffer trägt `SignalContribution { raw_score, rank, rrf_contribution }`; ab 1.1 optional `DiBuD` (G3-Gate: ≥ 99 % Top-10-Gleichheit bei ≥ 30 % weniger Zugriffen) [cite: 1].
    
6. **Optionaler Reranker (ab 1.1, Default aus, nie in** **`Micro`****):** Anytime-Cross-Encoder mit Deadline [cite: 1].
    
7. **Rohfeature-Kalibrierung & Abstention (ab 1.1):** Operiert zwingend auf vornormalisierten **Rohsignal-Features** (`top1_cosine_sim`, `top1_bm25_len_norm`, `margin_top1_top2`, `multi_signal_overlap`, opt. `rerank_logit`), niemals auf RRF-Rangscores; Split-Conformal-/Platt-/PAVA-Kalibrierung (`τ_abstain = 0,35 [P]`, Gate `ECE ≤ 0,05`, `AUROC ≥ 0,80`, Falschablehnung ≤ 5 %) [cite: 1].
    
8. **Kontext-Packer & Prompt-Injection-Rahmung:** `chars_per_token = 2,5 [F]`, präfixstabile Anordnung (Regeln zuerst), inhaltsgebundene Marke `hex16(BLAKE3-keyed(install_key, Blocktext))`; Treffer sind stets untrusted Daten [cite: 1].
    

### 5.2 Ingest und lokale Inferenz

- **Einziger Chunker (****`contextra-ingest`****):** Strukturbewusste Zerlegung (150–250 Wörter `[P]`, Codeblöcke/Tabellen ungetrennt, harte Ressourcenbudgets gegen ZIP-/XML-Bomben, `MAX_INGEST_DOC_BYTES = 10 MiB [F]` vor Zerlegung in Records `≤ MAX_RECORD_BYTES`). Optionale Office-/E-Mail-Extraktoren hinter Feature `ingest-office` [cite: 1].
    
- **Lokale Inferenz & Lizenz-Policy:** Ausschließlich `localhost` oder Unix-Socket (`5 s` Connect / `30 s` Request / max. 3 Retries `[F]`, Circuit Breaker). Modellfingerabdruck wird atomar mit `CreateCollection` im selben Log-Frame gebunden (`ModelMismatch` bei Abweichung); Modellwechsel atomar über neue `GenerationId`. Produkt-Presets schließen nicht-kommerzielle Modelle (CC-BY-NC) aus und nutzen MIT/Apache-2.0-Referenzmodelle (`multilingual-e5-small`/`nomic-embed-text-v2` auf R0, `Qwen3-Embedding-0.6B`/`BGE-M3` auf R2/R1) [cite: 1].
    

### 5.3 Weltmodell (Relationen & Graph) und deterministische Kognition (ab 1.1)

- **Vertikale Verschmelzung:** Ebene 1 speichert Chunk-gebundene Entitäten, gerichtete Relationen, Hyperkanten (2–64 Teilnehmer `[F]`), bitemporales `TimeScope` (`valid_at_ms`/`known_at_ms`), `derived_from`-Lineage und PathRAG-Pfadsuche in `_ctx.relations` + `RelationIndex` (`ErasureLayer` + `LayerScanner`). Ebene 2 (`contextra-graph`, Feature `graph`, Default aus bis G3) beschleunigt große Graphen (≥ 100k Kanten) über `CsrGraph` (~16 B/Kante, ~24 B/Knoten) mit gewichtetem Forward-Push-PPR (`r(u) / max(out_weight_sum(u), ε_w) > ε`, Dangling-Node-Behandlung, `hyperedge_decay = 0,8 [P]`), Provenienz-Refcounts (`provenance_docs: BTreeSet<DocId>`), lokaler Löschkaskade (≤ 1.000 Hyperkanten synchron, Rest persistente Queue), Leiden-Communities, Kantenverstärkung und Widerspruchsregister (`CONTRADICTS` löscht nie; `Perceived` überschreibt nie `Verified`/`HumanProvided`) [cite: 1].
    
- **Gedächtnistypen, Habituation, Verfall & Konsolidierung:** `Episodic` (Exponential, `h = 10.000` Commits `[P]`), `Semantic` (kein Verfall), `Procedural` (korrigierter `StepFloor`: $\max(0{,}5, 0{,}5^{\text{elapsed}/h_{\text{proc}}})$ gdw. `access_count >= 50`, sonst $0{,}5^{\text{elapsed}/h_{\text{proc}}}$), `Working` (Exponential `h = 500`, TTL 50.000); `DECAY_DELETE_THRESHOLD = 0,05 [F]` [cite: 1]. Clean-Room-Habituation (`max_cosine >= 0,97` binnen 60 s `boottime_ns`, aus in `Micro`) schreibt Einträge fort statt neu anzulegen [cite: 1]. Schlafzyklus-Konsolidierung (Leerlauf + Akku ≥ 50 %, optimistisch auf `base_seq`) bildet in Stufe 1 deterministische Cluster (`θ_cons = 0,90 [P]`) mit Transitivity Veto (alle Paare `sim >= 0,80 [P]`) und strikter `derived_from`-Kaskade; Stufe 2 (generativ, ab 1.2) fordert `GroundingValidator` [cite: 1]. `ClmScratchpad` führt gepinnten Basiskontext + `ZeroizeOnDrop`-Scratchpad mit hash-verkettetem Auditlog [cite: 1].
    

---

## 6. Physical-AI-Laufzeit, C-ABI, ROS-2 und Schatten-Adaptivität

### 6.1 Latenzklassen, Viersäulen-Thread-Topologie und monotones Zeitmodell

|**Klasse**|**Zweck**|**Zielbudget `[P]`**|**Beteiligung von Contextra**|
|---|---|---|---|
|**L0 Reflex**|Sicherheitsstopp, Regelkreis|≤ 1 ms|**Niemals (****`INV-ROB-1`****)**|
|**L1 Schnellabruf**|Aufgabenkontext, „Wo liegt X?“|≤ 20 ms|Nur Text/SQ8-Cache, eigener `L1_PERMIT`|
|**L2 Deliberation**|Planung, Dialog, Ursachenanalyse|≤ 100–500 ms|Volle Hybridsuche, eigener `L2_PERMIT`|
|**L3 Reflexion**|Decay, Konsolidierung, Umlagerung, Scrub|Minuten, unterbrechbar|Hintergrund, I/O- und TBW-gedrosselt|

[cite: 1]

  

**Viersäulen-Topologie:** (1) **Steuerebenen-Ingest (****`try_observe`****):** Vorallokierter, lock- und allokationsfreier `rtrb`-SPSC-Ringpuffer (≤ 8 MiB aus `BudgetLedger`, `P0_QUEUE_RATIO = 0,5 [F]`) zwischen isolierten `PREEMPT_RT`-Kernen und Housekeeping-Kernen (`p99,9 ≤ 50 µs` auf R1/R2 bzw. `≤ 100 µs` auf R0, 0 Allocs); identische P0-Fluten je `(source_id, event_code)` werden koalesziert, Sättigung distinkter P0-Ereignisse liefert ohne Blockieren sofort `CTX_ERR_P0_OVERFLOW` + Alarm [cite: 1]. (2) **Interne Tokio-I/O-Runtime** (1 / 2 / 4 Worker) ausschließlich für Leerungs-Task, Fristen und lokale HTTP-Embedder [cite: 1]. (3) **Getrennter** **`ComputePool`** mit getrennten Semaphoren (`L1_PERMITS` vs. `L2_PERMITS`) — kein Tokio-Worker rechnet Suche, kein Compute-Thread ruft `block_on` auf [cite: 1]. (4) **Kooperatives** **`DeadlineGuard`** auf `CLOCK_BOOTTIME` alle 64 Schritte [cite: 1].

  

**Monotones Zeitmodell & VM-Klon-Schutz:** `store.sb` führt `(boot_epoch, last_boot_id, last_host_fingerprint)`. `boot_epoch` steigt streng monoton bei jedem Wechsel von `boot_id` oder `last_host_fingerprint` (erfasst `machine_id`, ACPI-/DeviceTree-`VMGenID` und `statfs_fsid` gegen VM-Snapshot-Klone), bei `clean_state == 0` sowie bei jedem `CLOCK_BOOTTIME`-Rücksprung [cite: 1, 3, 29]. Beobachtungen speichern `{boot_epoch, boottime_ns, wall_ns: Option<i64>}` unter `_ctx.`; die Wanduhr ordnet niemals und trägt den expliziten Vertrauensgrad `WallTrust::{Untrusted, Rtc, Synced}` [cite: 1].

  

### 6.2 Gehärtete C-ABI (`contextra-ffi`, ab 1.1) und ROS-2-Brücke

- **`contextra-ffi`** **(Unsafe-Insel 3,** **`cbindgen`****-Gate):** Baut zwingend mit `panic = "unwind"`, wrappt jede `extern "C"`-Funktion in `catch_unwind` (setzt Handle auf `Poisoned` und liefert `CTX_ERR_PANIC`), verlangt `uint32_t struct_size` in allen Eingabe-Structs, nutzt explizite `ctx_str { ptr, len }` ohne NUL-Pflicht, verbietet `deadline_ms` auf `ctx_try_observe`, liefert `CTX_ERR_BUSY` bei `ctx_close` unter aktiven Aufrufen und verpflichtet zu `ctx_emergency_wipe` (sofortige Zeroize-Vernichtung aller RAM-Keys + Überschreiben/Entfernen von `keys.hdr` inkl. Offline-Recovery-Slot und `keys/subjects.kdb` + TPM2-Handle-Eviction) [cite: 1].
    
- **Externe ROS-2-Brücke:** Lifecycle-Knoten mit `MultiThreadedExecutor` + getrennten `CallbackGroups`, best-effort Topic für Beobachtungen, Services für `recall`/`search` und zwingend **ROS-2-Actions** (Progress-Feedback + Cancel) für `erase_subject` und `export` [cite: 1].
    

### 6.3 Isolierte Schatten-Adaptivität (`contextra-adapt`, ab 1.2)

Vollständig optional, Default aus, ≤ 2 % CPU-Budget, verpflichtender Schattenmodus und automatischer Rückfall auf feste Baselines (`Cascade`) [cite: 1]:

  

- **Velocity-PI-Latenzregler (strukturelles Anti-Windup):** $$\Delta u_t = k_p (e_t - e_{t-1}) + k_i \cdot e_t \cdot \Delta t, \quad \text{pool}_t = \text{clamp}\!\left(\text{pool}_{t-1} + \text{round}(\Delta u_t \cdot (\text{pool}_{\max} - \text{pool}_{\min})), \text{pool}_{\min}, \text{pool}_{\max}\right)$$ mit $k_p \in [0{,}25; 0{,}40]$, $k_i \in [0{,}30; 0{,}35]$ `[P]` und Totband $|e_t| < 0{,}03$ [cite: 1].
    
- **Homöostat:** Regelt p95-Latenz, RAM (`≤ 80 %`), `WA` + Tages-TBW, Temperatur, Akku (`≥ 15 %`) und WAL-Tiefe [cite: 1].
    
- **Drift-Erkennung (JSD-CUSUM + Catoni-CUSUM):** Symmetrische Jensen-Shannon-Divergenz $J_t = \text{JSD}(P_{\text{basis}} \parallel P_t) \in [0, \ln 2]$ im einseitigen CUSUM $G_t = \max(0, G_{t-1} + (J_t - J_{\text{ref}} - \delta_J)) > h_J$, gekoppelt mit Catoni-CUSUM [cite: 1].
    
- **Cholesky-Discounted-LinUCB & FC-TS:** Direkte `f64`-Cholesky-Faktorisierung (`d ≤ 16`, Feature-Normierung `[-1, 1]`, $A_a \leftarrow \gamma_b A_a + (1 - \gamma_b)\lambda I + x x^\top$ mit $\gamma_b \in [0{,}995; 0{,}9995]$) sowie Flow-korrigiertes Thompson Sampling; Freigabe erst nach Off-Policy-IPS (`M = 10`, ≥ 1.000 Entscheidungen, untere 95-%-Bootstrap-CI > 0) [cite: 1].
    

---

## 7. Kryptografie, verifizierbares Löschen, EU-Compliance und Schnittstellen

### 7.1 Kryptografie-Architektur und Rollback-Schutz

- **Dreistufige Schlüsselhierarchie & getrenntes Schlüsselmedium:** `Wurzel (Argon2id / TPM2 Signed PCR Policy / KMS + Offline-Recovery-Slot) → Epochen-KEK (neu je Widerruf) → Store-DEK / Subject-DEK / Dokument-DEK (bei Mehr-Subjekt-Dokumenten) / Hold-DEK (bei LegalHold)` [cite: 1]. `keys/subjects.kdb` liegt niemals im Daten-Log oder Checkpoint [cite: 1].
    
- **3-Phasen-Epochen-Rotation mit Crash-Nachlauf:** (1) Neuen Slot unter `KEK_{e+1}` schreiben + `fsync(subjects.kdb)` → (2) atomarer `EpochKeyAnchor`-Switch (TPM2-NV/KMS) auf `e + 1` → (3) alten Slot vollständig überschreiben + `fsync(subjects.kdb)` + RAM-Cache zeroizen. Bei Absturz zwischen (2) und (3) vollendet `Store::open()` Schritt (3) zwingend vor Rückgabe des Handles [cite: 1, 2].
    
- **Record-AEAD, Key Commitment &** **`mlock`****-Vault:** `AES-256-GCM-SIV` (96-Bit-CSPRNG-Nonces, Rotation bei `2^30` Nachrichten oder `2^36` Blöcken) mit 32-B-`BLAKE3`-Key-Commitment (`CMT-4` über `"CTX-COMMIT-V1" ‖ nonce ‖ AAD ‖ tag`) [cite: 1, 2]. `LockedSecret<N>` pinnt ausschließlich Schlüsselmaterial und Krypto-Scratchpads (≤ 512 KiB) via `mlock(2)` + `MADV_DONTDUMP`, niemals `mlockall` [cite: 1, 2].
    
- **Hardware-Rollback-Schutz (****`INV-ROLLBACK-1`****):** Optionaler `MonotonicRollbackAnchor` (TPM-2.0-NV-Counter `TPM_NT=1`, eMMC RPMB über OP-TEE oder externes KMS) wird bei `execute_erase`, KEK-Rotation und Anchor-Checkpoints (nie je Commit) inkrementiert und verhindert unbemerktes Zurückspielen ganzer Datenträger-Images [cite: 28, 38, 39].
    
- **Export/Import:** RFC-9180-HPKE (`DHKEM(X25519, HKDF-SHA256)`, `AES-256-GCM`) mit Ed25519-signiertem Manifest; der `Store-DEK` verlässt das System nie; Importe starten stets mit `trust = Perceived` [cite: 1].
    

### 7.2 Verifizierbares Löschen, Normenkonvergenz und ehrliche Garantiegrenze

1. **5-stufiges Modell:** `Retired` (logischer Tombstone) → `Gated` (sofortige Sperre über `ReadGate` inkl. aller Ableitungen) → `CryptoErased` (Subject-DEK-Widerruf in `subjects.kdb`) → `Purged` (physische Entfernung aus allen aktiven Dateien im `data_dir`) bzw. `Restricted` (Umschlüsselung auf `Hold-DEK` bei `LegalHold`) [cite: 1, 2].
    
2. **Ein-Weg-FADE-Löschlauf (absturz-fortsetzbar):** (1) Umfang + `derived_from`-Kaskade auflösen, `EraseRequest` committen, `ReadGate` aktivieren; (2) Subject-DEK in 3 Phasen widerrufen; (3) betroffene (und durch Frist/Abriss fällige) Segmente in `Kind 2` umlagern (Wert-Chiffrate ohne `Subject-DEK`, `key_box` mit `Store-DEK`, `X` unverändert, neues `M_rec`, `KeyRun`/`IndexCache` ohne gelöschte Einträge; Bitrot in Quelle bricht fail-closed ab; Tombstone-Clamping gegen Resurrection); (4) **zwei** Checkpoints (`N` und `N + 1`) über `store.sb` publizieren, HW-Anker fortschreiben, auf `FileLease::is_released() == true` warten (0 offene Alt-FDs), Altdateien per `unlink + sync_dir` entfernen; (5) zweistufiges `verify_erased` (Stufe 1 strukturell entschlüsselt inkl. Positivkontrolle; Stufe 2 Rohbyte-Canary über alle aktiven Dateien in `data_dir`), `EraseComplete` committen und erst nach geleerter Graph-Löschqueue (`pending_graph_ops == 0`) Ed25519-`DeletionProofV4` (inkl. `hardware_root_backed`) ausstellen [cite: 1, 2, 25].
    
3. **Asymmetrischer Offline-Konservatismus & Audit-Log:** `RetentionClass::{StandardPii, StatutoryLog, LegalHold, Ephemeral}`. Mindestfristen zählen offline nur akkumulierte `CLOCK_BOOTTIME`; Höchstfristen fordern in `Regulated` RTC/NTS-Sync (`OFFLINE_PII_GRACE = 0 d`, Sperrung ohne bestätigte Uhr; automatisches Löschen nur bei `WallTrust >= Rtc` und Drift ≤ 1 h `[P]`) [cite: 1]. Das Compliance-Audit-Log ist HMAC-/Ed25519-verkettet und vollständig PII-frei (nur opake IDs, Modellfingerabdrücke und gesalzene Hash-Commitments) [cite: 1].
    
4. **Ehrliche Garantiegrenze:** `verify-erased` garantiert 0 Byte-Reste ausschließlich in aktiven Dateien des `data_dir` [cite: 1, 2]. Nicht erfasst sind Dateisystem-Journals (`ext4 jbd2`), Copy-on-Write-Snapshots (durch `statfs`-Sperre abgelehnt), SSD-/eMMC-FTL-Reserveblöcke, OS-Swap, Core-Dumps, Prozessspeicher bis zur Freigabe und externe Backups; diese Ebenen werden risikoadäquat ausschließlich durch Subject-DEK-Kryptolöschung (NIST SP 800-88 Rev. 2) unter der Betriebsvoraussetzung eines **getrennt** geführten Schlüsselmediums abgedeckt [cite: 1, 2, 40, 41].
    

### 7.3 Öffentliche Schnittstellen (Rust-Fassade, CLI, MCP)

- **Rust-Fassade (****`contextra`****):** ≤ 20 Methoden auf `Contextra` plus Sub-Handles (`observations()`, `relations()`, `maintenance()`, `compliance()`) [cite: 1].
    
- **CLI (****`contextra`****):** `ingest`, `search`, `delete` (logisches Retire), `erase --stage purged`, `verify-erased`, `verify-proof`, `export`/`import`, `migrate`, `doctor` (prüft `/proc/mounts` auf `barrier=1`/`data=ordered` und lehnt `data=journal`/`errors=continue` ab, prüft `/sys/block/<dev>/queue/{fua,write_cache,logical_block_size,hw_sector_size,atomic_write_unit_min,atomic_write_unit_max}`, `statx(STATX_DIOALIGN)`, reale `fsync`-Latenz `< 20 µs`-Warnung, RTC/NTS in `Regulated`, optional `--scrub-thorough`), `wal inspect`, `eval`, `mcp`. Exit-Codes: `0` Erfolg, `2` Input, `3` Config, `4` I/O, `5` Corruption, `6` Capacity, `7` Fund bei `verify-erased`, `8` Nachweis ungültig, `9` Deadline überschritten, `10` Policy-Verletzung [cite: 1, 12, 34, 42].
    
- **MCP (****`contextra-mcp`****, Stdio, kein Netzwerk-Listener):** Standard (Read-Only): `contextra_search`, `contextra_recall`, `contextra_get`, `contextra_collections`, `contextra_explain`, `contextra_erase_status`, `contextra_erase_dry_run`; `--allow-write`: `insert`, `upsert`, `delete`, `create_collection`, `drop_collection` (`confirm: true`), `compact`/`consolidate`; `--allow-erase` + `confirm: true`: `contextra_erase` [cite: 1].
    

---

## 8. Verifikation, Messhygiene, Freigabe-Gates und ehrliche Restrisiken

### 8.1 Verifikationspyramide und Fehlerinjektionsmodell

1. **24 verbindliche Red-Team-Absturzfälle (als rote Tests vor Implementierung):** Decken ab: `fsync`-`EIO` + `reload_cold()` + Cache-Drop/Remount; Multi-Sektor-Reordering in Frames > 4 KiB (intakte Randseiten, fehlende mittlere Rumpfseite); 100 % volles `ext4` + `erase`; Fremdsegment-Swap; Writer-Idempotenz über 100k Fremd-Commits + Neustart + Payload-Mismatch + Stale-Epoch; Subjekt-Neuanlage ohne Altdaten-Entschlüsselung; Wanduhrsprünge ±5 Jahre + VM-Snapshot-Klon (`VMGenID`/`fsid`); Jetson-UMA-Page-Cache-Grenze; Absturz an jedem Erstanlage-/Publikations-Syscall + Verbot des stillen SB-Fallbacks bei defektem Checkpoint; Crash nach jedem Löschschritt; 500-ms-`fdatasync`-Hang ohne Leser-Stall; 250k-Scan + defekter `Kind 4`-Cache; 35-s-Snapshot-Revocation + `Purged`-FD-Haltepflicht + Tombstone-Clamping; Backup-`E-9`- & Hardware-Rollback-Veto; FADE-`X`-Invarianz & Art-2-`M_rec` plain/enc; 16-Zustands-Segmentkopf-Torn-Activation; `subjects.kdb`-Altslot-Crash-Nachlauf; `reload_cold()`-Ablehnung ohne verifiziertes `O_DIRECT`; Abriss-Truncate + 0-Canary-Nachweis; geordneter Cursor + `key_box`-FADE; `MAX_LIVE_KEYS`/Basis-Shard-Split/`PointerTableFull`; vollständige 7-Errno-Matrix (`EROFS`, `EDQUOT`, `EMFILE`, `EINTR`, `ENOMEM`, `ESTALE`, `EBUSY`); Bitrot-Scrub in `Kind 3/4` vs. `Kind 1/2`; Side-by-Side-Migration-Abbruch + Downgrade-Sperre [cite: 2, 3].
    
2. **Real-FS- & Block-Layer-Prüfung:** Byte-Offset-Vollmatrix + Sektor-Teilmengen im erweiterten `CrashVfs`, **LazyFS** (≥ 300 Zyklen, ≥ 3.500 ACKs, 0 Verluste), **`dm-log-writes`** (`--check fua`) + **`dm-flakey`** (`error_writes`), sowie **1.000 physische Stromtrennungen** auf R0 und R2 vor Feldfreigabe [cite: 1, 2, 43, 44].
    
3. **Nebenläufigkeit, Sanitizer & formale Prüfung:** `loom` (2–3 Threads, DPOR) und `shuttle` (4–8 Threads, 2.000 PCT-Läufe) auf `ViewCell`, `PointerTable`, `BudgetLedger`, `CommitQueue`, `PinRegistry` und `StoreGate` — mit expliziter Beachtung ihrer Grenzen (Loom behandelt `SeqCst` wie `AcqRel`, modelliert kein Load-Buffering, stubbt `Condvar::wait_timeout`, kein gemischtes `unpark`+`Condvar`; Shuttle nutzt Sequential Consistency ohne Weak-Memory/Syscalls) [cite: 2, 45, 46, 47]. Ergänzt durch ASan+LSan+UBSan+TSan auf allen Targets, **Miri** (Stacked + Tree Borrows) auf reinen Logik-Modulen, **Kani** für 6 panik-/überlauffreie Codec- und Budget-Beweise, **9 Cargo-Fuzz-Targets** (je ≥ 1 h Nightly), Differenztests gegen `BTreeMap` und `redb` (`10⁶` Ops), **`cargo-mutants`** (100 % auf Löschpfad, ≥ 85 % auf Codec/Recovery/Publish) sowie `trybuild`-Compile-Fail-Tests [cite: 2].
    

### 8.2 Messhygiene und Freigabe-Gates

**Verbindliche Messhygiene:** Kein `tmpfs` (harte `fsync`-Echtheitsprüfung), `MemorySwapMax=0` (≥ 1 Swap-Seite = ungültig), `no_turbo=1`, Governor `performance`, Start `< 75 °C`, Pause `≥ 85 °C`, Abbruch `≥ 88 °C`, `n ≥ 5` (Vergleichsläufe `n ≥ 10`), Kaltcache per `POSIX_FADV_DONTNEED`, `HdrHistogram` mit Coordinated-Omission-Korrektur, `cgroup v2 memory.current` + `CountingAlloc` [cite: 1, 2]. Geräte-WA wird ausschließlich über `/sys/block/*/stat` (`sectors_written`) gemessen und gegen cgroup v2 `io.stat`, `nvme smart-log` und `mmc extcsd read` gegengeprüft:

  

$$\text{WA}_{\text{Gerät}} = \frac{\Delta \text{sectors\_written}_{/\text{sys/block/*/stat}} \cdot 512}{\sum \text{logical\_payload\_bytes}}$$

[cite: 2]

  

- **Gate 1.0 (Verified Core & Compliance Bridge):** Alle 24 Red-Team-Tests + LazyFS (≥ 3.500 ACKs) + `dm-log-writes`/`dm-flakey` grün; Zero-Panic, Unsafe, Ring-Architektur, Cross-ISA-SHA-256 bitgleich, CRA-SBOM grün; 100 Runden paralleles `upsert`/`erase` ohne Verlust/Reste; Clean Open ≤ 15 ms Kern / ≤ 50 ms Produkt (`Edge`/`Standard`, ≤ 300 ms `Micro`), Crash-Open (10k) ≤ 500 ms, RSS @100k×384d ≤ 220 MiB Ziel (≤ 250 MiB Gate), Geräte-WA ≤ 3,5× (`Edge`/`Standard`) / ≤ 4,0× (`Micro`), Scrub-L1-p99-Anstieg ≤ +10 %, 100 Erases @30k ≤ 5 s; getrenntes Schlüsselmedium + `Hold-DEK` + `verify-erased` + Ed25519-`DeletionProofV4` + PII-freies Audit-Log + HPKE + `mlock`-Vault grün; 30-Tage-Stress-Replay ohne Regression. **Feldfreigabe zusätzlich:** 1.000 harte Stromtrennungen auf R0 und R2 [cite: 1, 2].
    
- **Gate 1.1 (Physical AI, C-ABI, Weltmodell & Kognition):** L1 ≤ 20 ms / L2 ≤ 100–500 ms (p99-Überschreitung ≤ 5 ms); `try_observe` p99,9 ≤ 50 µs (R1/R2) / ≤ 100 µs (R0), 0 Allocs, `PREEMPT_RT` `cyclictest` Max ≤ 150 µs (R2) / ≤ 250 µs (R0); `prepare_shutdown` 0 hängende Tickets; C-ABI ASan/LSan/UBSan + `panic = "unwind"` + `ctx_emergency_wipe` + ROS-2-Actions grün; Kalibrierung (`ECE ≤ 0,05`, `AUROC ≥ 0,80`), DE-Hybrid-Gate (`Δ nDCG@10 ≥ +0,03`), Graph-Gate (`Δ nDCG@10 ≥ +0,02`), Konsolidierung Stufe 1 (`≥ 5×` Verdichtung, `≤ 3 %` Fehler) und ≥ 14 Tage Pilot-Replay grün [cite: 1].
    
- **Gate 1.2 (Schatten-Adaptivität & Großskalierung):** Jedes Adaptivitäts-Modul besteht G3 + G4 (≥ 14 Tage Schattenbetrieb, ≤ 2 % CPU, IPS 95-%-CI > 0); DiskANN (`RAM ≤ max_ram_mb`), RaBitQ (Recall-Verlust ≤ 0,01 bei ≥ 4× weniger RAM) und Stufe-2-Konsolidierung + GASP (-50 % unbelegte Aussagen) bestehen jeweils G3 + G4 [cite: 1].
    

### 8.3 Ehrliche Hardware- und Betriebsgrenzen (offene Kalibrierpunkte)

Vier Systemeigenschaften lassen sich nicht allein statisch beweisen, sondern erst durch Zielhardware-Messung vor Feldfreigabe abschließen: (1) reales Flush-/FUA-/AWUPF-Verhalten und Geräte-WA auf Cortex-A-eMMC (R0) und Jetson Orin NVMe (R2) — geprüft durch 1.000 physische Stromtrennungen und `WA`-Messläufe [cite: 2, 8]; (2) `O_DIRECT`-Read-Isolation nach `fdatasync`-`EIO` auf dem konkreten Zielkernel — geprüft durch `dm-flakey` + Remount (bei Gegenbeweis Deaktivierung von `reload_cold()` auf diesem Kernel zugunsten Prozess-Neustart/Reboot) [cite: 22, 24]; (3) reale Basis-Shard-Merge-WA unter 80/20-Zipf-200-B-Robotiklast bei 80 % `MAX_LIVE_KEYS` sowie `O_DIRECT` vs. `RWF_DONTCACHE` unter CUDA-Last auf Jetson [cite: 2, 3]; (4) Provisionierbarkeit und Latenz von OP-TEE fTPM / eMMC RPMB für `MonotonicRollbackAnchor` auf Zielboards [cite: 38, 39].

  

---

## 9. Anhang: Kanonische Kernkonstanten (einzige Quelle: `contextra-types`)

|**Konstante**|**Typ**|**Wert**|**Klasse**|**Zweck**|
|---|---|---|---|---|
|`STORE_FORMAT_V9`|`u32`|`9`|`[F]`|Aktuelle Speicherformat-Version [cite: 2].|
|`IO_ALIGN`|`usize`|`4_096`|`[F]`|Ausrichtung aller versiegelten Dateien, Blöcke, Superblock-Plätze und Log-Gruppen [cite: 1, 2].|
|`MAX_KEY_BYTES`|`usize`|`128`|`[F]`|Obergrenze kanonischer, PII-freier Struktur-Schlüssel im geordneten Index [cite: 3].|
|`INLINE_VALUE_MAX`|`usize`|`128`|`[P]`|Größter PII-freier Inline-Wert direkt im `KeyRun` [cite: 1, 2].|
|`MAX_INGEST_DOC_BYTES`|`usize`|`10 MiB`|`[F]`|Rohdokument-Grenze vor dem Chunker [cite: 1].|
|`MAX_RECORD_BYTES_MICRO / EDGE / BASE`|`usize`|`256 KiB / 1 MiB / 4 MiB`|`[F]`|Profilabhängige Record-Grenze (`<= 0,25 · LOG_SEGMENT_BYTES`) [cite: 1].|
|`MAX_FILE_BYTES_MICRO / EDGE / BASE`|`u64`|`4 / 16 / 64 MiB`|`[F]`|Harte Dateigrößen-Kappe für `INV-ENOSPC-1` [cite: 1].|
|`LOG_SEGMENT_BYTES_MICRO / EDGE / BASE`|`u64`|`2 / 8 / 32 MiB`|`[F]`|Vorab genullte, nie wiederverwendete Log-Segmentgrößen [cite: 1].|
|`ERASE_RESERVE_MIN_MICRO / EDGE / BASE`|`u64`|`16 / 64 / 192 MiB`|`[F]`|Garantiertes Umlagern bei 100 % Füllstand [cite: 1, 3].|
|`KEYRUN_MAX_DELTAS` / `KEYRUN_RESTART_INTERVAL`|`usize`|`4` `[F]` / `16` `[P]`|`[F]/[P]`|Max. Delta-Läufe und Präfix-Restart-Abstand [cite: 1, 2].|
|`KEYRUN_MAX_BASE_SHARDS_MICRO / EDGE / BASE`|`usize`|`6 / 10 / 16`|`[F]`|Max. bereichs-partitionierte Basis-Shards (je ≤ `MAX_FILE_BYTES`) [cite: 3].|
|`MAX_LIVE_KEYS_MICRO / EDGE / BASE`|`u64`|`250_000 / 1_500_000 / 10_000_000`|`[P]`|Harte Gesamtschlüsselraum-Grenze (`CommitRefused::KeyspaceFull`) [cite: 3].|
|`MAX_WRITERS_MICRO / EDGE / BASE`|`usize`|`256 / 1_024 / 4_096`|`[P]`|Kapazität der `WriterIdempotencyTable` (`16 / 64 / 256 KiB`) [cite: 3].|
|`MAX_ACTIVE_SNAPSHOTS_MICRO / EDGE / BASE`|`u32`|`16 / 64 / 256`|`[P]`|Harte `PinRegistry`-Obergrenze [cite: 3].|
|`PT_FANOUT` / `PT_ENTRY_BYTES`|`usize`|`32` `[P]` / `48` `[F]`|`[P]/[F]`|Strukturteilender B-Baum-Verzweigungsgrad und Zeigereintragsgröße [cite: 1].|
|`GROUP_WINDOW_US_MAX` / `GROUP_MAX_ITEMS`|`u64` / `usize`|`250` / `16`|`[P]`|Adaptives Sammeln (Solo/P0 = `0 µs`, ab ≥ 2 Schreibern ≤ `250 µs`) [cite: 1, 2].|
|`SNAPSHOT_LEASE_SECS`|`u64`|`30`|`[P]`|Höchstlebensdauer eines Lese-Snapshots vor deterministischer Revocation [cite: 1, 2].|
|`RELOCATE_DEAD_RATIO_BPS`|`u16`|`5_000`|`[P]`|Anteil toter Bytes (50,00 % ganzzahlig) als FADE-Auslöser [cite: 1, 2].|
|`PURGE_DEADLINE_HOURS_REGULATED / BASE`|`u32`|`24 / 168`|`[P]`|Physische Löschfrist nach Rückzug oder Log-Abriss [cite: 1, 2].|
|`OFFLINE_PII_GRACE_DAYS_REGULATED / BASE`|`u8`|`0 / 7`|`[F]`|Offline-Karenz für PII-Höchstfristen [cite: 1, 2].|
|`SCRUB_INTERVAL_DAYS_MICRO / EDGE / BASE / REGULATED`|`u32`|`30 / 14 / 14 / 7`|`[P]`|Zyklus für 0-Write-Wear-Hintergrund-Scrubbing [cite: 3].|
|`SCRUB_RATE_MIB_S_MICRO / EDGE / BASE / REGULATED`|`u32`|`2 / 8 / 32 / 16`|`[P]`|Bandbreitenlimit des Hintergrund-Scrubbers [cite: 3].|
|`MAX_LOCKED_VAULT_BYTES`|`usize`|`524_288`|`[F]`|Obergrenze des `mlock`-Vaults für Schlüsselmaterial (512 KiB) [cite: 1, 2].|
|`MAX_EINTR_RETRIES`|`u32`|`16`|`[F]`|Deterministische Retry-Grenze bei `EINTR` [cite: 7].|
|`AEAD_MAX_MESSAGES_PER_SUBKEY`|`u64`|`1 << 30`|`[F]`|Konservative Subkey-Rotationsschwelle für `AES-256-GCM-SIV` [cite: 1].|
|`ARGON2_MEM_KIB_MICRO / EDGE`|`u32`|`19_456 / 65_536`|`[F]`|Argon2id-Speicherhärte (`t=3`, `p=1` bzw. `p=4`) [cite: 1].|
|`MAX_SEARCH_K` / `MAX_BATCH_DOCS`|`usize`|`1_000` `[F]` / `64` `[P]`|`[F]/[P]`|API-Suchgrenze und Batch-Ingest-Limit [cite: 1].|
|`EXACT_SQ8_SCAN_THRESHOLD` / `HNSW_MIN_VECTORS`|`usize`|`5_000` / `5_000`|`[P]`|Crossover-Schwelle zwischen exaktem SQ8-Scan und segmentiertem HNSW [cite: 1].|
|`FLAT_TAIL_FLUSH_THRESHOLD` / `MAX_HNSW_SEGMENT_VECTORS`|`usize`|`4_096` / `32_768`|`[P]`|Flat-Tail-Kappe und maximale HNSW-Segmentgröße [cite: 1].|
|`HNSW_M` / `EF_CONSTRUCTION` / `EF_SEARCH` / `RECALL_EF_FLOOR`|`usize`|`16` `[F]` / `200` / `64` / `128` `[P]`|`[F]/[P]`|HNSW-/ACORN-Parameter [cite: 1].|
|`RRF_K` / `BM25_K1` / `BM25_B`|`f64`|`60.0` / `1.5` / `0.75`|`[F]`|Fusions- und Volltext-Scoring-Konstanten [cite: 1].|
|`DEADLINE_CHECK_STRIDE` / `P0_QUEUE_RATIO`|`usize` / `f64`|`64` `[P]` / `0.5` `[F]`|`[P]/[F]`|Kooperative Deadline-Prüfung und reservierte P0-Ringhälfte [cite: 1].|
|`MAX_VISITED_NODES` / `MAX_HYPEREDGE_PARTICIPANTS`|`usize`|`10_000` / `64`|`[F]`|Graph-Traversierungs- und Hyperkanten-Grenzen [cite: 1].|
|`DECAY_DELETE_THRESHOLD` / `CHARS_PER_TOKEN`|`f64`|`0.05` / `2.5`|`[F]`|Verfallsschwelle und konservative Tokenschätzung [cite: 1].|
|`PRESSURE_WAL_ELEVATED` / `CRITICAL`|`usize`|`100` / `500`|`[P]`|Rückstau-Schwellen wartender Commits [cite: 1].|

Would you like me to do a more in-depth research instead and propose a research plan?

  

**Quellen**

1. [SPEC.md](https://contribution.usercontent.google.com/download?c=CgxiYXJkX3N0b3JhZ2USTxIMcmVxdWVzdF9kYXRhGj8KMDRmYWJiNmMwNWY0N2UzNjkwMDA2NjJmMjgyNjRhOTdkMDhiYmVkYTI5MTA5Y2NkMxILEgcQgMH12oIXGAE&filename=SPEC.md&opi=103135050)
2. [WiscKey: Separating Keys from Values in SSD-conscious Storage](https://files.usenix.org/s3fs-public/cdn/fast16-papers-lu.pdf)
3. [Value Separation in Pebble: Storage Engine Optimization](https://www.cockroachlabs.com/blog/value-separation-pebble-optimization/)
4. [github.com](https://github.com/tigerbeetle/tigerbeetle/blob/main/src/vsr/superblock.zig)
5. [man7.org](https://man7.org/linux/man-pages/man2/fsync.2.html)
6. [Atomic Writes to Unleash Pivotal Fault-Tolerance in SSDs - USENIX](https://www.usenix.org/system/files/fast25-jeon.pdf)
7. [FAST '13 Technical Sessions | USENIX](https://www.usenix.org/conference/fast13/technical-sessions)
8. [zfsprops.7 — OpenZFS documentation](https://openzfs.github.io/openzfs-docs/man/master/7/zfsprops.7.html)
9. [218049 – tmpfs: O_DIRECT | O_CREATE open reports open failure](https://bugzilla.kernel.org/show_bug.cgi?id=218049)
10. [docs.kernel.org](https://docs.kernel.org/admin-guide/ext4.html)
11. [Compression — BTRFS documentation - Read the Docs](https://btrfs.readthedocs.io/en/latest/Compression.html)
12. [Changes (feature/version) - BTRFS documentation](https://btrfs.readthedocs.io/en/latest/Feature-by-version.html)
13. [fallocate(2) - Linux manual page - man7.org](https://man7.org/linux/man-pages/man2/fallocate.2.html)
14. [Read/Process/Write with Kafka Transactions | by Karl Sorensen](https://medium.com/digitalis-io-blog/read-process-write-with-kafka-transactions-29bc0a70febd)
15. [Idempotent requests | Stripe API Reference](https://docs.stripe.com/api/idempotent_requests)
16. [Advanced error handling | Stripe Documentation](https://docs.stripe.com/error-low-level)
17. [An Analysis of Data Corruption in the Storage Stack - USENIX](https://www.usenix.org/conference/fast-08/analysis-data-corruption-storage-stack)
18. [zpool-scrub.8 — OpenZFS documentation](https://openzfs.github.io/openzfs-docs/man/master/8/zpool-scrub.8.html)
19. [Scrub and Resilver.rst - openzfs-docs - GitHub](https://github.com/openzfs/openzfs-docs/blob/master/docs/Basic%20Concepts/Operations/Scrub%20and%20Resilver.rst)
20. [Can Applications Recover from fsync Failures?](https://par.nsf.gov/servlets/purl/10299723)
21. [The errseq_t datatype - The Linux Kernel documentation](https://docs.kernel.org/core-api/errseq.html)
22. [[BUG] With appendfsync always, writes acknowledged after a failed](https://github.com/redis/redis/issues/16564)
23. [github.com](https://github.com/dgraph-io/badger/blob/main/value.go)
24. [unlink(2) - Linux manual page - man7.org](https://man7.org/linux/man-pages/man2/unlink.2.html)
25. [Documentation: 19: pg_upgrade - PostgreSQL](https://www.postgresql.org/docs/current/pgupgrade.html)
26. [tpm2_nvincrement - tpm2-tools - Read the Docs](https://tpm2-tools.readthedocs.io/en/stable/man/tpm2_nvincrement.1/)
27. [github.com](https://github.com/firecracker-microvm/firecracker/blob/main/docs/snapshotting/random-for-clones.md)
28. [docs.kernel.org](https://docs.kernel.org/filesystems/ext4/atomic_writes.html)
29. [All File Systems Are Not Created Equal - USENIX](https://files.usenix.org/s3fs-public/conference/protected-files/osdi14_slides_pillai.pdf)
30. [Specifying and Checking File System Crash-Consistency Models](https://www.comp.nus.edu.sg/~lijl/papers/ferrite-asplos16.pdf)
31. [Finding Crash-Consistency Bugs with Bounded Black-Box ... - arXiv](https://arxiv.org/html/1810.02904v1)
32. [man7.org](https://man7.org/linux/man-pages/man2/open.2.html)
33. [write(2) - Linux manual page - man7.org](https://man7.org/linux/man-pages/man2/write.2.html)
34. [Database File Format - SQLite](https://www.sqlite.org/fileformat.html)
35. [rocksdb/tools/check_format_compatible.sh at main - GitHub](https://github.com/facebook/rocksdb/blob/main/tools/check_format_compatible.sh)
36. [Android Verified Boot 2.0 - The U-Boot Documentation](https://docs.u-boot.org/en/v2026.10/android/avb2.html)
37. [How to enable TPM2 module in Trusted Zone (OP-TEE) on Jetson](https://forums.developer.nvidia.com/t/how-to-enable-tpm2-module-in-trusted-zone-op-tee-on-jetson-orin-nano/339110)
38. [Reliably Erasing Data From Flash-Based Solid State Drives - USENIX](https://www.usenix.org/event/fast11/tech/full_papers/Wei.pdf)
39. [Guidelines for Media Sanitization - NIST Technical Series Publications](https://nvlpubs.nist.gov/nistpubs/SpecialPublications/NIST.SP.800-88r2.pdf)
40. [Queue sysfs files - The Linux Kernel documentation](https://docs.kernel.org/5.15/block/queue-sysfs.html)
41. [dm-flakey - The Linux Kernel documentation](https://docs.kernel.org/5.16/admin-guide/device-mapper/dm-flakey.html)
42. [LazyFS: A FUSE Filesystem with an internal dedicated page cache](https://github.com/dsrhaslab/lazyfs)
43. [Condvar::{wait, notify_*} interfere with the thread::park() token #422](https://github.com/tokio-rs/loom/issues/422)
44. [tokio-rs/loom: Concurrency permutation testing tool for Rust. - GitHub](https://github.com/tokio-rs/loom)
45. [shuttle-schedulers - crates.io: Rust Package Registry](https://crates.io/crates/shuttle-schedulers)