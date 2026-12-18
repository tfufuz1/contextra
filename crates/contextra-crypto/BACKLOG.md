# Backlog: `contextra-crypto`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-crypto --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-crypto`).
- **Änderungen wirken auf:** `store`, `engine`, `cli`.
- **Neue Kennungen:** `B-300` bis `B-349`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-300` | P2 | `SubjectKeyRegistry` im getrennten Schlüsselmedium `keys/subjects.kdb` (Wurzel → Epochen-Schlüssel → Store-DEK und Subject-DEK, zwei Plätze, `Hold-DEK`, Mehr-Subjekt-Dokument-DEK, `ctx_emergency_wipe` inkl. Offline-Recovery-Slot) sowie `ScopeKeyring` (`5eb77c97d`) umsetzen. | `B-202` | `D-200`, `D-203` | Soll |
| `B-301` | P2 | Ed25519-`DeletionProof` v4 (Anker v3/v4: `ea157f1cb`, `a11f9e579`, `5b213a3b8`) + kanonisches TLV + `ErasureException::LegalHold` + unabhängiger Verifier + PII-freie HMAC-/Ed25519-Auditkette (`b44620591`) per EPAG portieren. | — | `D-200`, `D-203` | Soll |
| `B-302` | P2 | Krypto-Härtung: Argon2id-Profilparameter (`Micro` 19 MiB / `Edge+` 64 MiB), AES-256-GCM-SIV-AAD-Bindung & Rotationslimit (`2^30`), `KdfParams::DEFAULT` auf `p = 4` (heute 1), TPM2 Signed PCR Policy (`systemd-pcrlock`) + Offline-Recovery-Slot sowie RFC-9180-HPKE-Export/Import. | — | `D-203` | Soll |
| `B-53d` | P4 | `API.md` ist veraltet: aus dem Code neu schreiben oder entfernen und auf Rustdoc verweisen. | — | `D-119` | Statisch geprüft |
| `B-303` | P1 | Record-Verschlüsselung für den Store-Kern: AES-256-GCM-SIV mit BLAKE3-Key-Commitment (32 Byte), AAD nach `D-207` Abschnitt 3.6.4, Schlüsselableitung je `dek_id` und `boot_epoch`. Wycheproof-Vektoren, Test mit zwei Schlüsseln für dasselbe Chiffrat. | `B-539` (Neubau) | `D-203`, `D-207` | Soll |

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

### `B-53d`: `API.md`

- Entfernen nach dem zentralen Vertrag `B-53` in der Wurzel-[`BACKLOG.md`](../../BACKLOG.md).

## Wissen für Änderungen

- `KeyManager::change_passphrase` (`src/keys_file.rs`) verpackt nur den DEK neu und ist vorhanden.
- `keys.hdr` und `keys/subjects.kdb` halten `compat_flags`/`incompat_flags` für Downgrade-Schutz (`D-201`).
