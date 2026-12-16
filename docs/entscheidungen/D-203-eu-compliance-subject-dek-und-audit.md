# D-203 — EU-Compliance-Konvergenz: Subject-DEK CryptoShred, zweistufiges verify-erased, Audit-Log und CRA

**Status:** Angenommen, 2026-12-16 · **Ergänzt:** `D-01`, `D-34`, `D-101`, `D-158`, `D-191`, `D-193`, `D-197` · **SPEC:** §5.2, §9

## Kontext
Für Physical-AI- und B2B-RAG-Systeme in Europa greifen vier Rechtsrahmen gleichzeitig: **DSGVO** (Art. 5, 9, 17, 25, 32), **EU-Maschinenverordnung (EU) 2023/1230** (ab 20.01.2027, 1–5 Jahre Rückverfolgbarkeit), **EU AI Act (EU) 2024/1689** (Art. 12/19/26, ≥ 6 Monate automatisches Logging) und **Cyber Resilience Act (EU) 2024/2847** (24h-Meldepflicht seit 11.09.2026, volle SBOM-/Konformitätspflicht ab 11.12.2027), flankiert von **DIN EN ISO/IEC 27555:2025-09** und **NIST SP 800-88 Rev. 2**. Ein Segment-DEK widerspricht der gezielten Einzelsubjekt-Löschung (`erase_subject`), ein bloßer Rohbyte-Scan von `verify-erased` versagt bei aktivierter Verschlüsselung, und kalendarische Aufbewahrungspflichten kollidieren ohne Trennung mit Art. 17 DSGVO.

## Entscheidung
1. **Dreistufige Schlüsselhierarchie & getrenntes Schlüsselmedium für Subject-DEK `CryptoShred` (`STORE_FORMAT = 8` unverändert):**
   - `KEK (Argon2id / TPM2 Signed PCR Policy + Offline-Recovery-Slot) → Store-DEK (keys.hdr) → Subject-DEK`.
   - **Kein zirkuläres CryptoShred:** `SubjectKeyRegistry` und Widerrufsliste liegen **niemals** im Daten-WAL oder in Daten-SSTables, sondern in einer **separaten, isoliert verwalteten Schlüsseldatei** (`keys/subjects.kdb`, optional externes KMS / TPM2-NV-Index) außerhalb des Daten-WAL. Beim Widerruf wird der Subject-DEK entfernt und `keys/subjects.kdb` unter einem neuen Epoch-KEK atomar neu geschrieben (sodass alte Daten-Backups/Snapshots ohne das aktuelle Schlüsselmedium unlesbar bleiben).
   - **Abgeleitete Daten & Mehr-Subjekt-Dokumente:** `Subject-DEK` verschlüsselt die kanonischen Dokument-/Chunk-Payloads. Geteilte Indexstrukturen (BM25-Postings, SQ8-Codes, HNSW, `RelationIndex`) sind at-rest mit dem `Store-DEK` verschlüsselt und werden bei `erase_subject` physisch bereinigt (`Purged`, geprüft in `verify-erased` Stufe 1). Dokumente mit mehreren Betroffenen (`|subject_ids| > 1`) erhalten einen dedizierten Dokument-DEK in `keys/subjects.kdb`, der unabhängig von einzelnen Subject-DEKs widerrufen wird.
   - **Kollisionsfreiheit mit `LegalHold`:** Beim Anlegen eines `LegalHold` werden betroffene Dokumente atomar auf einen separaten `Hold-DEK(hold_id)` umgeschlüsselt, sodass `erase_subject` den `Subject-DEK` für alle übrigen Daten sofort vernichten kann, ohne `LegalHold`-Beweismittel unlesbar zu machen.
   - **`ctx_emergency_wipe`:** Vernichtet alle RAM-Schlüssel **und** überschreibt/entfernt `keys.hdr` (inklusive **sämtlicher** Slots: Passphrase, TPM2 **und** Offline-Recovery-Slot) sowie `keys/subjects.kdb` + TPM2-Handle-Eviction, sodass auch ein extern aufbewahrtes Recovery-Geheimnis den zufälligen Store-DEK nicht mehr wiederherstellen kann.
2. **Zweistufiges `verify-erased` & explizite Garantiegrenze (`D-101`):**
   - **Stufe 1 (strukturell entschlüsselt):** Prüfung aller aktiven Layer (`WAL`, `MemTable`, `SSTables`, `CSG2`, `HNSW`, `Relations/Graph`, `Manifest`, `SubjectKeyRegistry`-Widerruf) inklusive Positiv-Kontroll-Selbsttest gegen blinde Scanner.
   - **Stufe 2 (Rohbyte-/Canary-Pass):** Scan der aktiven Dateien in `data_dir` auf Klartext-Lecks.
   - **Garantiegrenze:** Die Byte-Verifikation deckt ausschließlich aktive Dateien im `data_dir` ab — **nicht** Dateisystem-Journals (`ext4 jbd2`), CoW-Snapshots, SSD-/eMMC-FTL-Reserveblöcke, OS-Swap, Core-Dumps oder externe Backups. Diese Ebenen werden risikoadäquat durch Subject-DEK-`CryptoShred` adressiert.
3. **Extern prüfbarer Ed25519-`DeletionProof` v3/v4:**
   - Erstellung erst **nach** `EraseStage::Purged` (`INV-DELETE-1`) **und** vollständig geleerter persistenter Graph-Löschqueue für dieses Subjekt (`pending_graph_ops(subject) == 0`; vorher bleibt Status `EraseStage::Purging`). Bindung an `LayerWitness`-Digests, kanonisches TLV, kein Klartext, unabhängige Prüfung via `contextra verify-proof`.
   - Im Profil `Regulated` ist der private Ed25519-Signaturschlüssel hardwaregebunden (TPM2 / Secure Element).
4. **Art.-17-Ableitungskaskade für Konsolidierung (EDPB Opinion 28/2024):**
   - Jede konsolidierte Zusammenfassung speichert `derived_from: BTreeSet<DocId>`. Bei `erase` einer Quelle greift als sicherer **Default** die sofortige Sperrung (`Gated`) und **physische Löschung aller transitiven Ableitungen** (konsistent mit `_ctx.relations`). Eine deterministische Neuberechnung von Stufe-1-Zentroiden aus verbleibenden Quellen läuft ausschließlich als optionaler, nachgelagerter Hintergrund-Job *nach* abgeschlossener Löschung.
5. **Normenkonflikt-Auflösung & asymmetrischer Offline-Konservatismus (DSGVO vs. AI Act / MaschinenVO):**
   - Kognitives Vergessen nutzt `CommitSeq`. Rechtliche Aufbewahrung nutzt kalendarische `RetentionClass`: `StandardPii(max_ttl_days = 30)`, `StatutoryLog(min_retention_days: 180 / 365 / 1825)` und `LegalHold(reason_id)`.
   - **Asymmetrischer Offline-Konservatismus bei fehlender verifizierter Wanduhr:** Für **Mindestfristen** (`StatutoryLog`) zählt offline nur akkumulierte `CLOCK_BOOTTIME` (konservativ: nie zu früh löschen). Für **Höchstfristen** (`StandardPii`) zählt ausgeschaltete Lagerzeit mit — daher ist für `Regulated` eine batteriegepufferte RTC oder signierter NTS-Sync Pflicht (`contextra doctor`-Gate); bei unbestätigter Wanduhr greift nach Synchronisation sofortiger rückwirkender Abbau (über `boot_epoch → wall_offset`) bzw. eine harte `OFFLINE_PII_GRACE`-Obergrenze.
   - Das manipulationssichere Compliance-Audit-Log (HMAC-verkettet + Ed25519-Kettenkopf) ist streng **PII-frei** (nur opake Ereignis-IDs, Software-/Modell-Fingerabdrücke, Policy-Entscheidungen, Konfidenzwerte, gesalzene Hash-Commitments).
   - Inhalte unter gesetzlicher Aufbewahrungspflicht wechseln bei Löschantrag in `EraseStage::Restricted` (Verarbeitungseinschränkung nach Art. 17 Abs. 3 lit. b DSGVO / DIN EN ISO/IEC 27555:2025-09) und werden im `DeletionProof` als `ErasureException::LegalHold` protokolliert.
6. **Kryptografie-Härtung & CRA-Gate:**
   - **Argon2id (RFC 9106 / OWASP):** `Micro`: `m = 19.456 KiB (19 MiB), t = 3, p = 1`; `Edge / Standard / Regulated`: `m = 65.536 KiB (64 MiB), t = 3, p = 4`; 16-B-CSPRNG-Salt, 32-B-KEK.
   - **AES-256-GCM-SIV:** Zwingende AAD-Bindung `domain_tag ‖ store_id ‖ format_ver ‖ blob_class ‖ file_id ‖ offset_or_seq`; konservative Schlüsselrotation bei `2^30` Nachrichten oder `2^36` Blöcken (1 TiB).
   - **WAL-`prev_tag`-Chaining:** Im verschlüsselten Betrieb (`Regulated` Pflicht) geht der 16-B-AEAD-Tag des Vorgänger-Frames direkt als AAD-Präfix in den nächsten WAL-Frame ein und wird im Manifest (`WalCheckpoint`) verankert.
   - **TPM2-OTA-Schutz:** `KeySource::Tpm2` nutzt TPM2 Signed PCR Policies (`systemd-pcrlock` / `systemd-creds --tpm2-public-key`) + Offline-Recovery-Slot (kein naives statisches PCR-Sealing).
   - **Export/Import (RFC 9180 HPKE):** Envelope Encryption (`DHKEM(X25519, HKDF-SHA256)`, `HKDF-SHA256`, `AES-256-GCM`, optional Argon2id-Passphrase-Wrapping), Ed25519-signiertes Manifest; der Store-DEK verlässt das Gerät nie.
   - **`mlock`:** Wiederherstellung in Unsafe-Insel `contextra-sys` (`4e4d6e915`).
   - **CRA-Gate (`R-7`):** Automatische CycloneDX-1.6-SBOM je Release-Artefakt + `cargo deny check` + `cargo audit` (0 Advisories).

## Abnahme
`verify-erased` Positiv-Kontroll- und Verschlüsselungstests grün; `verify-proof` extern ohne Contextra-Runtime grün; `LegalHold` → `EraseStage::Restricted`-Test grün; HPKE-Export/Import-Roundtrip grün; CycloneDX-SBOM + `cargo deny check` in CI grün.
