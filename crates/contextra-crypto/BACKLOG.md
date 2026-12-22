# Backlog: `contextra-crypto`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-crypto --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-crypto`).
- **Änderungen wirken auf:** `store`, `engine`, `cli`.
- **Neue Kennungen:** `B-300` bis `B-349`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-300` | P2 | `SubjectKeyRegistry` im getrennten Schlüsselmedium `keys/subjects.kdb` (Wurzel → Epochen-Schlüssel → Store-DEK und Subject-DEK, zwei Plätze, `Hold-DEK`, Mehr-Subjekt-Dokument-DEK, `ctx_emergency_wipe` inkl. Offline-Recovery-Slot) sowie `ScopeKeyring` (`5eb77c97d`) umsetzen. | `B-202`, `B-305` | `D-200`, `D-203` | Soll |
| `B-301` | P2 | Ed25519-`DeletionProof` v4 (`ed25519-dalek = "=3.0.0"` ohne `"std"`, `curve25519-dalek = ">=5.1.0"` gegen `RUSTSEC-2026-0620`, ausschließlich `VerifyingKey::verify_strict`; Anker v3/v4: `ea157f1cb`, `a11f9e579`, `5b213a3b8`) + kanonisches TLV (`270 B`, `0x01..=0x0D`) + `ErasureException::LegalHold` + unabhängiger Verifier + PII-freie HMAC-/Ed25519-Auditkette (`b44620591`) per EPAG portieren. | `B-305` | `D-200`, `D-203`, `D-211` | Soll |
| `B-302` | P2 | Krypto-Härtung: Argon2id-Profilparameter (`Micro` 19 MiB `t=3, p=1` / `Edge+` 64 MiB `t=3, p=4`, `SPEC §9.1` maßgeblich), AES-256-GCM-SIV-AAD-Bindung & Rotationslimit (`2^30`; `encrypt_auto_nonce` zählt bis `u64::MAX`, nur `seal` begrenzt), TPM2 Signed PCR Policy (`systemd-pcrlock`) + Offline-Recovery-Slot sowie RFC-9180-HPKE-Export/Import. | — | `D-203`, `D-211` | Soll |
| `B-304` | P1 | Befunde der Angreiferprüfung außerhalb dieses Crates umsetzen (Liste unten unter „Befunde für `store`, `engine` und Doku“), zuerst SSTable-Blöcke ohne AAD. | — | `SPEC §9.1` | Statisch geprüft |
| `B-303` | P1 | Record-Verschlüsselung für `Single-Truth-8R` (Phase 2 `WS-3` `C3.4`, `D-211`): AES-256-GCM-SIV mit BLAKE3-Key-Commitment (32 Byte, `CMT-4`), ortsunabhängige AAD (`store_id + subject_id_hash + key_epoch + dek_id + record_kind`), Schlüsselableitung je `dek_id` und `boot_epoch`. Wycheproof-Vektoren, Test mit zwei Schlüsseln für dasselbe Chiffrat. | — | `D-203`, `D-207`, `D-211` | Soll |
| `B-305` | P1 | **Zwei Entscheidungen vor `DR1-08`/`DR1-09`:** (1) Recovery-Slot: die vorgesehenen 102 Byte fassen nur eine Umhüllung; dazu gehört die Kante `crypto` → `sys` in `capabilities.toml`, falls `vault::LockedRegion` hier genutzt wird. (2) Herkunft des Ed25519-Signaturschlüssels für `DeletionProof` v4. Beides als Entscheidung unter `docs/entscheidungen/` festhalten, erst dann `B-300` und `B-301` beginnen. | — | `docs/SPEC-IMPL-DR1.md` §1.3 | Soll |
| `B-306` | P4 | Dev-Abhängigkeit `proptest` ist ungenutzt: vor dem Entfernen mit `rg proptest crates/contextra-crypto` bestätigen, `Cargo.lock` mitziehen, `cargo deny --locked check`. | — | — | Statisch geprüft |

## Befunde für `store`, `engine` und Doku (`B-304`)

Alle statisch am Code geprüft, ohne Angriffstest.

- SSTable-Blöcke werden ohne AAD verschlüsselt (`contextra-store/src/sstable/builder.rs:480`, `reader.rs:957`): gleich lange Blöcke innerhalb einer Datei lassen sich unbemerkt tauschen, weil die CRC im Klartext mitwandert. Abhilfe: Datei und Blockoffset als AAD (`encrypt_with_nonce_and_aad`), mit Lesepfad für Bestände.
- Zurückrollen ganzer Dateien (`keys.hdr`, SSTable, `sealed_blob`; AAD dort nur Magic und Klasse) wird nicht erkannt. Eine alte Kopie von `keys.hdr` samt alter Passphrase öffnet auch alle späteren Daten, weil der DEK beim Wechsel bleibt.
- Der DEK ist zugleich AEAD-Schlüssel der WAL-Frames und HKDF-PRK der Dateischlüssel (keine Domänentrennung für WAL).
- Der WAL-Nonce-Präfix `boot_random` kommt aus `SeededRng::from_entropy` (`lsm/actor.rs:394`, `io_seam/env.rs:34`), laut `contextra-ports/src/rng.rs` ausdrücklich nicht kryptografisch.
- `store` legt `keys.hdr` immer mit `KdfParams::DEFAULT` an (`lsm/recovery.rs:72`); das `Micro`-Profil (19 MiB, `p = 1`) aus `SPEC §9.1` ist nicht angeschlossen.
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

### `B-301` & `B-302`: EPAG-Anker

- Verifizierte Git-Anker: `ea157f1cb` (`deletion_proof/verify.rs`), `a11f9e579` (`canon.rs`), `5b213a3b8` (`proof_v4_independent_verifier.rs`), `b44620591` (`chain.rs`), `e86159566` (`wp32_spec_tests.rs`), `5eb77c97d` (`scope_keyring.rs`).
- **Purify:** Zero-Panic (`R-1`), keine `Clone`/`Default`/`Serialize` auf Schlüsseltypen (`R-2`), `checked_*`-Arithmetik.

### `B-301`: Ed25519-`DeletionProof` v4

- **Inhalt.** Kanonisches TLV + `ErasureExtent`-Bindung, Anker v3/v4 (`ea157f1cb`, `a11f9e579`, `5b213a3b8`).
- **Kanonizität ist die eigentliche Aufgabe.** Eine Signatur über eine nicht-kanonische Kodierung ist wertlos: Zwei Kodierungen desselben Sachverhalts ergäben zwei gültige Beweise, und ein Prüfer könnte den Umfang der Löschung nicht eindeutig rekonstruieren. Deshalb: feste Feldreihenfolge, längenpräfigierte Werte, keine optionalen Felder ohne festen Platz, Ablehnung unbekannter Tags (fail-closed) statt Überspringen.
- **Kein Personenbezug im Beweis.** Der `DeletionProof` wird aufbewahrt, um eine Löschung zu belegen — er darf deshalb selbst keine Klartextkennung der betroffenen Person enthalten, sonst überlebt genau das die Löschung. Nur Hashes und `SubjectId`-Bezüge.
- **Roter Test zuerst.** Ein Negativtest je Manipulation: geänderter Umfang, vertauschte Felder, unbekanntes Tag, abgeschnittene Nachricht — jeder muss die Prüfung scheitern lassen. Plus ein Test, der zwei Kodierungen desselben Sachverhalts als bytegleich erwartet.
- **Garantiegrenze.** Der Beweis belegt, was Contextra getan hat, nicht was das Medium physisch tat (`SPEC` §9.2). Die Formulierung im Beweis und in der Doku darf nichts anderes behaupten (`D-101`, Gate `K7`).

### `B-302`: Krypto-Härtung

- **Argon2id je Profil:** `Micro` 19 MiB, `Edge` und höher 64 MiB (`ARGON2_MEM_KIB_*` in `contextra-types`, `R-14`). Der kleinere Wert ist ein bewusster Kompromiss für 128-MiB-Geräte und wird als solcher dokumentiert, nicht als gleichwertig dargestellt.
- **AEAD-AAD-Bindung:** Die zugehörigen Daten binden den Record an seinen Platz und seine Schlüsselgeneration, sodass ein an anderer Stelle eingesetztes Chiffrat nicht entschlüsselt. Zusammen mit dem 32-Byte-Key-Commitment (`CMT-4`) verhindert das Schlüsselverwechslung.
- **Rotation:** `AEAD_MAX_MESSAGES_PER_SUBKEY = 1 << 30` ist eine **harte** Grenze — beim Erreichen wird rotiert, nicht weitergeschrieben. Ein Zähler, der nur warnt, erfüllt die Zusage nicht.
- **Fallstrick.** Die Umlagerung kopiert Chiffrate unverändert (`SPEC` §5.6). Die AAD darf deshalb **nichts** enthalten, was sich beim Umlagern ändert — insbesondere keinen Datei-Offset. Das ist derselbe Grund, aus dem `D-209` den `XXH3-64`-Seed adressunabhängig gemacht hat.

## Wissen für Änderungen

- Erledigt `B-302`-Teil `p = 4` (`78cf043d5`): Bestände mit `p = 1` öffnen mit den gespeicherten Kosten, auch nach Passphrasenwechsel (`bestand_mit_p1_oeffnet_weiter`, Golden-Bytes vom Stand `6dcb1f4a2`); Format unverändert. `change_passphrase` hebt alte Kosten bewusst nicht an. Ohne das `parallel`-Feature von `argon2` rechnen die 4 Lanes nacheinander.
- Erledigt Wettlauf beim Passphrasenwechsel (`78cf043d5`): prozessweite Sperre `WECHSEL`; vorher meldeten zwei Wechsel Erfolg (`gleichzeitige_wechsel_melden_nur_einen_erfolg`). Prozessübergreifend schützt nur die Verzeichnissperre des Stores.
- Erledigt Credential-Puffer (`8b6a90d05`): vorab reserviert (`geheimnispuffer_waechst_nie`), UTF-8 geliehen geprüft.
- Die Obergrenze `m_kib <= 1 GiB` aus `keys.hdr` erlaubt einem Angreifer mit Schreibzugriff, kleine Geräte beim Öffnen zum Speicherabbruch zu bringen; eine engere Grenze braucht das Profil.
- Ohne Aufrufer in Produktion: `aead.rs` (`seal`, `open_sealed`, `domain_key`), `KdfParams::encode`/`decode`, `KeyManager::open`.
- `KeyManager::change_passphrase` (`src/keys_file.rs`) verpackt nur den DEK neu und ist vorhanden.
- `keys.hdr` und `keys/subjects.kdb` halten `compat_flags`/`incompat_flags` für Downgrade-Schutz (`D-201`).

## Reihenfolge und Korrekturen aus `DR1` (2026-12-22)

Einzelheiten: `docs/SPEC-IMPL-DR1.md` §1.3 geht dem übrigen Text der Datei vor.

- `DR1-07` (`B-303`) ist sofort startbar. Umschlagkopf `ver, dek_id, key_epoch, boot_epoch` (ohne `boot_epoch` ist der Record nach Neustart unlesbar), `key_epoch` = `created_epoch` des DEK, AAD aus Kopf und logischem Schlüssel, ein Zähler je Teilschlüssel, KDF-Grenze nur für neue Stores.
- `DR1-08` (`B-300`, wartet auf `B-305`): Schreibreihenfolge Slot → `keys.hdr` → `MANIFEST` → Nullen. Genullt wird erst, wenn der aktive Slot entschlüsselt und geprüft ist; `keys.hdr` = `MANIFEST` + 1 ist zulässig.
- `DR1-09` (`B-301`, wartet auf `B-305`): Prüfung verlangt erwarteten Schlüssel und `store_id` als Parameter, vertraut nie dem Schlüssel im Beleg; `try_sign`; unzulässige Flag-Kombinationen ablehnen.
- Danach folgen im Store `DR1-12` bis `DR1-18`. Der Schlüsseltresor steht bereit: `contextra_sys::vault::LockedRegion` (`DR1-05`).
