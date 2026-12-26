# Backlog: `contextra-crypto`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-crypto --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-crypto`).
- **Änderungen wirken auf:** `store`, `engine`, `cli`.
- **Neue Kennungen:** `B-300` bis `B-349`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-300` | P2 | Rest: `ScopeKeyring` (`5eb77c97d`). Registratur, `keys.hdr` v2 und Recovery-Slot sind umgesetzt. Erst schreiben, wenn es einen Nutzer gibt. | erster Nutzer | `D-200`, `D-203`, `D-215` | Soll |
| `B-301` | P2 | Rest: PII-freie HMAC-/Ed25519-Auditkette (`b44620591`). `DeletionProof` v4 samt Prüfer ist umgesetzt. Erst schreiben, wenn es einen Nutzer gibt. | erster Nutzer | `D-203`, `D-216` | Soll |
| `B-302` | P2 | Krypto-Härtung, Rest: TPM2 Signed PCR Policy (`systemd-pcrlock`, als weiterer Slot in `keys.hdr`, `D-215`) und RFC-9180-HPKE-Export/Import. | `B-300` | `D-203`, `D-211`, `D-215` | Soll |
| `B-304` | P1 | Befunde der Angreiferprüfung außerhalb dieses Crates umsetzen (Liste unten unter „Befunde für `store`, `engine` und Doku“); SSTable-AAD erledigt. | — | `SPEC §9.1` | Statisch geprüft |
| `B-308` | P3 | Rest: Ingest-Zeit vorher und nachher messen. `ensure_keys` steht (Sync-Werte unten); Aufrufer ist `LsmStorage::ensure_document_keys`, die noch kein Schreibpfad nutzt. | `D-229` Teilschritt 5 | `D-221`, `D-229` | Soll |
| `B-311` | P3 | `README.md`: Minimalbeispiel und Typnamen (`aead::seal_record_with_nonce`, `dek::Dek`, `secret::SecretKey`, `UnitKey`, Reifegrad `stable`) gibt es im Code nicht oder widersprechen `capabilities.toml` (`beta`). | — | — | Statisch geprüft |

## Lücken der Registratur (statisch geprüft)

- **Dokument-DEK:** Der Eintrag trägt nur eine `id_hash`, die des Dokuments, und keinen Bezug zu den Subjekten. `revoke(Subject, …)` lässt ihn stehen. Der Store muss die betroffenen Dokumente kennen und `revoke(Document, …)` selbst aufrufen, sonst bleiben Mehr-Subjekt-Dokumente nach der Löschung lesbar.
- **Ohne Test:** Beim Öffnen mit offener Rotation wird `keys.hdr` neu geschrieben, weil ein `rename` vor gescheitertem `sync_dir` nur im Seitencache stehen kann. `CrashVfs` behandelt `write_atomic_private` als unteilbar und kann das nicht nachstellen.

- Windows (`B-771`): `CredentialFileProvider` lehnt ohne Unix absichtlich mit `CapabilityUnsupported` ab; der Test erwartet das jetzt je Plattform (auf Windows ungeprüft).

## Befunde für `store`, `engine` und Doku (`B-304`)

Alle statisch am Code geprüft, ohne Angriffstest.

- SSTable-Blöcke: erledigt ab Format 6 (AAD aus Datei und Offset, `contextra-store/src/sstable/block_codec.rs`, `D-229` Nr. 4).
- Zurückrollen ganzer Dateien (`keys.hdr`, SSTable, `sealed_blob`; AAD dort nur Magic und Klasse) wird nicht erkannt. Eine alte Kopie von `keys.hdr` samt alter Passphrase öffnet auch alle späteren Daten, weil der DEK beim Wechsel bleibt.
- Der DEK ist zugleich AEAD-Schlüssel der WAL-Frames und HKDF-PRK der Dateischlüssel (keine Domänentrennung für WAL).
- Der WAL-Nonce-Präfix `boot_random` kommt aus `SeededRng::from_entropy` (`lsm/actor.rs:394`, `io_seam/env.rs:34`), laut `contextra-ports/src/rng.rs` ausdrücklich nicht kryptografisch.
- Erledigt (`D-229` Teilschritt 2): Neue Stores leiten mit `KdfParams::for_profile` ab.
- Ohne Passphrase und mit entferntem `keys.hdr` hält `preflight` (`lsm/recovery.rs:186`) das Verzeichnis für unverschlüsselt. Ob danach Daten verändert werden (WAL-Abschneiden), ist ungeprüft.
- `docs/SPEC.md:474` und `docs/OFFENE_BEFUNDE_UND_BENCHMARKS.md:101` nennen noch `p = 1`.

## Spezifikationen

### `B-300`: Getrenntes Schlüsselmedium `keys/subjects.kdb` (kein zirkuläres `CryptoShred`)

- **Zieldateien:** `src/subject_keys.rs` (neu), `src/keys_file.rs`, `src/lib.rs`.
- **Verbindliche Regeln (`D-203`):**
  1. `SubjectKeyRegistry` und Widerrufsliste liegen **niemals** im Daten-WAL oder in Daten-SSTables, sondern in `keys/subjects.kdb` (mit `mlock`-Schutz, `R-2` Zeroize).
  2. Bei `revoke_subject(subject_id)` wird der Subject-DEK entfernt und `keys/subjects.kdb` unter einem neuen Epoch-KEK atomar neu verschlüsselt (`write_atomic` + `sync_dir`).
  3. **Mehr-Subjekt-Dokumente (`|subject_ids| > 1`):** erhalten einen dedizierten Dokument-DEK in `keys/subjects.kdb`.
  4. **`LegalHold`-Kollisionsfreiheit:** `rekey_for_legal_hold(doc_id, hold_id)` überträgt den Schutz auf einen `Hold-DEK(hold_id)` bevor der `Subject-DEK` vernichtet wird.
  5. **`emergency_wipe()`:** Zeroize aller RAM-Keys + Überschreiben/Löschen von `keys.hdr` (**alle** Slots inkl. Offline-Recovery-Slot) + `keys/subjects.kdb` + TPM2-Handle-Eviction.
- **Tests:** Nach `revoke_subject` scheitert die Entschlüsselung selbst auf einer vor dem Widerruf gezogenen Kopie von Daten-SSTables; `LegalHold`-Dokument bleibt nach `Subject-DEK`-Widerruf lesbar; `emergency_wipe` verhindert Recovery auch mit bekanntem Recovery-Passwort.

### `B-301`: EPAG-Anker

- Verifizierte Git-Anker: `ea157f1cb` (`deletion_proof/verify.rs`), `a11f9e579` (`canon.rs`), `5b213a3b8` (`proof_v4_independent_verifier.rs`), `b44620591` (`chain.rs`), `e86159566` (`wp32_spec_tests.rs`), `5eb77c97d` (`scope_keyring.rs`).
- **Purify:** Zero-Panic (`R-1`), keine `Clone`/`Default`/`Serialize` auf Schlüsseltypen (`R-2`), `checked_*`-Arithmetik.

### `B-301`: Ed25519-`DeletionProof` v4

- **Inhalt.** Kanonisches TLV + `ErasureExtent`-Bindung, Anker v3/v4 (`ea157f1cb`, `a11f9e579`, `5b213a3b8`).
- **Kanonizität ist die eigentliche Aufgabe.** Eine Signatur über eine nicht-kanonische Kodierung ist wertlos: Zwei Kodierungen desselben Sachverhalts ergäben zwei gültige Beweise, und ein Prüfer könnte den Umfang der Löschung nicht eindeutig rekonstruieren. Deshalb: feste Feldreihenfolge, längenpräfigierte Werte, keine optionalen Felder ohne festen Platz, Ablehnung unbekannter Tags (fail-closed) statt Überspringen.
- **Kein Personenbezug im Beweis.** Der `DeletionProof` wird aufbewahrt, um eine Löschung zu belegen — er darf deshalb selbst keine Klartextkennung der betroffenen Person enthalten, sonst überlebt genau das die Löschung. Nur Hashes und `SubjectId`-Bezüge.
- **Roter Test zuerst.** Ein Negativtest je Manipulation: geänderter Umfang, vertauschte Felder, unbekanntes Tag, abgeschnittene Nachricht — jeder muss die Prüfung scheitern lassen. Plus ein Test, der zwei Kodierungen desselben Sachverhalts als bytegleich erwartet.
- **Garantiegrenze.** Der Beweis belegt, was Contextra getan hat, nicht was das Medium physisch tat (`SPEC` §9.2). Die Formulierung im Beweis und in der Doku darf nichts anderes behaupten (`D-101`, Gate `K7`).

## Wissen für Änderungen

- `overlayfs` ohne `xino` meldet für Dateien das `st_dev` der Schicht, für Verzeichnisse das des Overlays. Die Gerätetrennung der Credential-Datei prüft dort deshalb auch das Elternverzeichnis (2026-12-25, vorher griff `SameDevicePolicy::Reject` im Container nicht).

- Registratur (`B-300`, `B-307`): Schreibfolge im Modulkopf von `src/subject_keys.rs`. Jede Blattänderung erzeugt einen neuen Blatt-KEK, sonst öffnete eine alte Kopie der Wurzel spätere Einträge und zwei Plätze derselben Epoche wären nicht unterscheidbar. `wipe_medium` braucht keine Schlüssel und ist wiederholbar. Höchstens 1.024 `RecordCipher` liegen im Cache.
- Erledigt `B-313`, `B-314`, `#A4`, `#A6` sowie Fundament für `AP3-5..8`/`AP5` (2026-12-25):
  - `DeletionProofV4` (`D-216`): Tag `0x01` trägt `[version=4, algorithm=1]` (271 B ohne Ausnahmen, unbekannter Algorithmus fail-closed `InvalidInput`); `#A4` (`L-8`): `GUARANTEE_GATED` immer Pflicht, dazu `GUARANTEE_PURGED` oder `GUARANTEE_RESTRICTED_LEGAL_HOLD`, ohne `PURGED` sind `CRYPTO_ERASED`/`HW_ROOT_BACKED` verboten; `#A6`: `WitnessLeaf` + `compute_witness_merkle_root` (`b"CTX-WITNESS-ROOT-V4"`, kanonisch sortiert, BLAKE3).
  - Sammelwiderruf (`AP3-7`/`AP5`): `KeyTable::without_many`, `SubjectKeyStore::contains_any`, `revoke_many` (einzige Epochen-Rotation über Wurzel + betroffene Blätter, max. 1 Blatt zusätzlich zur Wurzel im Tresor; `revoke` delegiert) und `revoke_many_if_present`. Negativprobe `src/subject_keys/negativprobe_tests.rs` repariert (Vor-Verankerungs-Prüfung übergibt beide KEK-Sätze) und um Wurzel+2-Blätter-Widerruf erweitert.
  - Inhalts-Hash (`AP3-5`): `RecordCipher::keyed_content_hash` (`b"CTX-CONTENT-HASH-V1" ‖ store_id ‖ dek_id`, bewusst ohne `boot_epoch`; Präfix in `KeyManager::derive_subkey`-Sperrliste).
  - `InstallKey` (`#A3`, `#A9`, `AP3-8`): `from_store_key` (`derive_subkey(b"CTX-INSTALL-KEY-V2")`), `uri_doc_key` und epochengetrenntes `proof_subject_hash`.
  - Rot-Proben verifiziert: (a) Algorithmus-Prüfung entfernt, (b) `zero_other_slot` ausgesetzt, (c) `revoke_many` ohne Entfernen, (d) `#A4` `PURGED` erzwungen — jeweils erwarteter Test rot.
- Sammelanlage (`B-308`, `D-229` Teilschritt 1, 2026-12-24): `ensure_keys(kind, ids)` braucht `2k + 2` Sync-Aufrufe für `k` vorhandene Blätter, ein neues Blatt zusätzlich Datei- und Verzeichnis-Sync. Gültig wird alles mit der einen Wurzel. `ensure_key` ist derselbe Weg mit einer Kennung. Gemessen im Test für 64 neue DEKs (einzeln → gesammelt): nur Wurzel 128 → 2, ein Blatt 256 → 4, zwei Blätter 256 → 6. Scheitert erst das Nullen der alten Plätze, meldet der Aufruf einen Fehler, obwohl die Schlüssel schon dauerhaft sind (Instanz gesperrt, neu öffnen; Wiederholen ist idempotent).
- Obergrenze (`leaves::check_capacity`): 520.199 DEKs, davon halten andere Arten als `Hold` den unbelegten Teil von 1.021 Plätzen frei (höchstens 519.178). Vorher kommt `ContextraError::LimitExceeded`, ohne Schreibzugriff; das gilt auch für `ensure_key` (vorher `InvalidInput`).
- Für den Store (`D-229`): `ids(kind)` zählt ohne I/O auf, `with_ciphers` liest je Schlüsseldatei einmal; die Reihenfolge der Aufrufe folgt den Dateien, nicht der Eingabe. Ungemessen: Öffnungs- und Lesezeit bei vielen Blättern (`L-9`, `AB-6`).
- Rot-Proben Sammelanlage: Schleife über Einzelanlagen (Sync-Zählung, Absturz, Sammelöffnen rot), Blätter erst nach der Wurzel (Absturzpunkt 14, `KeepAll`, Öffnen scheitert), ohne `check_capacity` (`Ok(519179)`).
- `create` ersetzt eine vorhandene `subjects.kdb` nur mit `NoAnchoredEpoch::from_manifest(0)`. Der Store muss die Epoche 1 verankern, bevor er mit `store_key_manager` Daten verschlüsselt: Das Methodenpaar erzwingt das nicht. `contextra-store/src/lsm/keys.rs` tut das.
- Für den Store ergänzt (`D-229` Teilschritt 3): `id_of(kind, dek_id)` liefert die Kennung zum Umschlagkopf ohne I/O (das Verzeichnis führt je `dek_id` Datei, Art und Kennung), `store_id()` die Kennung des Stores.
- Für den Store ergänzt (2026-12-24): `inspect_keys_header` (Format, `store_id`, Epoche ohne Passphrase, nicht authentifiziert) und `verify_passphrase`; `change_passphrase` prüft die alte Passphrase nicht selbst.
- Schlüsseldateien werden nur über `keys_file::read_bounded` gelesen (Länge vor Allokation); neue Lesestellen ebenso.
- Stand 2026-12-23: Einbindung `50135808d`, danach `dcaa3b1ae` (`HOLD_PROTECTED` gestrichen), `f7680dce8` (`NoAnchoredEpoch`), `bae1a964f` (`B-310`), `572fa7da6` (`B-309`), `80de88a7f` (begrenzte Längen). Crate-Suite (147 Tests), beide Clippy-Läufe und `cargo deny` grün. `ed25519-dalek 3` bringt `sha2 0.11`/`digest 0.11` doppelt in den Baum (nur Warnung).
- Löschnachweis v4 (`B-301`): `src/deletion_proof.rs`; Prüfer nimmt Schlüssel und `store_id` nur vom Aufrufer.
- Rot-Proben (2026-12-23): Für das Neuschreiben vor dem Nullen, die offene Rotation, die Blattschleife, Blatt vor Wurzel, `dek_id`-Kollision, Flag-Prüfung, AAD mit `R` und den erwarteten Schlüssel im Prüfer wurde je ein Test rot gezeigt.
- Erledigt `B-302`-Teil `p = 4` (`78cf043d5`): Bestände mit `p = 1` öffnen mit den gespeicherten Kosten, auch nach Passphrasenwechsel (`bestand_mit_p1_oeffnet_weiter`, Golden-Bytes vom Stand `6dcb1f4a2`); Format unverändert. `change_passphrase` hebt alte Kosten bewusst nicht an. Ohne das `parallel`-Feature von `argon2` rechnen die 4 Lanes nacheinander.
- Erledigt Wettlauf beim Passphrasenwechsel (`78cf043d5`): prozessweite Sperre `WECHSEL`; vorher meldeten zwei Wechsel Erfolg (`gleichzeitige_wechsel_melden_nur_einen_erfolg`). Prozessübergreifend schützt nur die Verzeichnissperre des Stores.
- Erledigt Credential-Puffer (`8b6a90d05`): vorab reserviert (`geheimnispuffer_waechst_nie`), UTF-8 geliehen geprüft.
- Die Obergrenze `m_kib <= 1 GiB` aus `keys.hdr` erlaubt einem Angreifer mit Schreibzugriff, kleine Geräte beim Öffnen zum Speicherabbruch zu bringen; eine engere Grenze braucht das Profil.
- Record-Verschlüsselung (`B-303`): `src/record_crypto.rs`, Byte-Layout und AAD stehen im Modulkopf, `format_entspricht_der_beschreibung` hält sie fest. Je DEK und Prozess genau eine `RecordCipher`, sonst gibt es zwei Zähler; Eigentümer wird die Registratur (`B-300`). Der Zähler überlebt keinen Neustart, die Nonces trennt die Zufallsbasis. Noch ohne Aufrufer (`store`, `DR1-10`/`DR1-14`).
- Rohschlüssel für andere Crates: `KeyManager::derive_subkey(info)`. Wer in diesem Crate eine neue HKDF-Ableitung unter einem `KeyManager`-Schlüssel oder DEK einführt, trägt ihr Präfix in die Sperrliste dort ein.
- Zähler-Nonce mit AAD: `KeyManager::encrypt_auto_nonce_with_aad`; `next_nonce` bleibt privat.
- Alle Nonces kommen aus `KeyManager::next_nonce` (Grenze `2^30`); `encrypt_with_nonce_and_aad` (WAL) zählt nicht, dort verantwortet der Aufrufer.
- Neue Stores: `KeyManager::create` lehnt Kosten unter `KdfParams::MICRO` ab; `KdfParams::for_profile` wählt je Profil. Öffnen prüft nur `validate`.
- Ohne Aufrufer in Produktion: `aead.rs` (`seal`, `open_sealed`, `domain_key`), `KdfParams::encode`/`decode`, `KeyManager::open`.
- `KeyManager::change_passphrase` (`src/keys_file.rs`) verpackt nur den DEK neu und ist vorhanden.
- `keys.hdr` und `keys/subjects.kdb` halten `compat_flags`/`incompat_flags` für Downgrade-Schutz (`D-201`).

## Reihenfolge und Korrekturen aus `DR1` (2026-12-22)

Einzelheiten: `docs/SPEC-IMPL-DR1.md` §1.3 geht dem übrigen Text der Datei vor.

- `DR1-08` (`B-300`, `D-215`): Schreibreihenfolge Slot → `keys.hdr` → `MANIFEST` → Nullen. Genullt wird erst, wenn der aktive Slot entschlüsselt und geprüft ist; `keys.hdr` = `MANIFEST` + 1 ist zulässig.
- `DR1-09` (`B-301`, `D-216`): Prüfung verlangt erwarteten Schlüssel und `store_id` als Parameter, vertraut nie dem Schlüssel im Beleg; `try_sign`; unzulässige Flag-Kombinationen ablehnen.
- Danach folgen im Store `DR1-12` bis `DR1-18`. Der Schlüsseltresor steht bereit: `contextra_sys::vault::LockedRegion` (`DR1-05`).

## Abgebrochene Prüfwelle 2026-12-26

Arbeit auf Wunsch des Besitzers abgebrochen. Zweig `wt/prod-crypto` (`30d4400bd`, Worktree `../contextra-wt/prod-crypto`), **nicht in `main`**. B-311, B-315 bis B-318 und B-320 samt Benches und Tests sind committet. Der Prüflauf wurde abgebrochen, ein Abschlussbericht fehlt: als ungeprüft behandeln. Vor dem Merge alle Läufe einschließlich store und engine wiederholen.

Nächster Schritt: Zweig auf `main` rebasen, Tests, beide Clippy-Läufe, Zero-Panic-Lauf und Rot-Proben ausführen, erst dann integrieren.

Befunde aus dieser Welle, für `main` offen:

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-315` | P1 | `subject_keys.rs:wipe_file`: Fehlt die Datei, wird das Verzeichnis nicht synchronisiert. Nach entferntem, noch nicht dauerhaftem Eintrag meldet `wipe_medium` Erfolg, und `keys.hdr` kann nach Stromausfall wiederkehren. | — | `L-1`…`L-9` | Statisch geprüft |
| `B-316` | P1 | `subject_keys.rs:sign_deletion_proof`: unterschreibt auch nach einem Schreibfehler (Zustand auf dem Medium unbekannt) und für eine `key_epoch`, die nie erreicht wurde. | — | `D-216` | Statisch geprüft |
| `B-317` | P3 | `install.rs:load_or_create` liest `install.key` unbegrenzt ein; `proof_subject_hash` lässt eine Kopie des Epochenschlüssels auf dem Stack. | — | `SPEC §4 R-2` | Statisch geprüft |
| `B-318` | P2 | `record_crypto.rs:open`: Records früherer Boot-Epochen ziehen je Aufruf OS-Zufall für eine nie benutzte Nonce-Basis; Lesen scheitert ohne Entropie und kostet einen Systemaufruf. | — | — | Statisch geprüft |
| `B-319` | P3 | Bekannte Grenze: HMAC- und HKDF-Zwischenzustände (`sha2 0.10`, `hkdf 0.12`) werden beim Freigeben nicht genullt. | neue Version der Abhängigkeiten | `SPEC §4 R-2` | Statisch geprüft |
| `B-320` | P2 | `subject_keys.rs:wipe_file`: Scheitert das Überschreiben, wird die Datei trotzdem entfernt; der erste Aufruf meldet den Fehler, die Wiederholung `Ok`, obwohl nie überschrieben wurde. Entfernen oder für einen zweiten Versuch stehen lassen ist abzuwägen. | Entscheidung Besitzer | `SPEC §9.2` | Statisch geprüft |
