# Backlog: `contextra-crypto`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-crypto --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-crypto`).
- **Änderungen wirken auf:** `store`, `engine`, `cli`.
- **Neue Kennungen:** `B-300` bis `B-349`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-300` | P2 | `SubjectKeyRegistry` im getrennten Schlüsselmedium `keys/subjects.kdb` (Wurzel → Epochen-Schlüssel → Store-DEK und Subject-DEK, zwei Plätze, `Hold-DEK`, Mehr-Subjekt-Dokument-DEK, `ctx_emergency_wipe` inkl. Offline-Recovery-Slot) sowie `ScopeKeyring` (`5eb77c97d`) umsetzen. Aufbau `keys.hdr` v2, Recovery-Slot und Tresor nach `D-215`, Seed-Eintrag nach `D-216`. | — | `D-200`, `D-203`, `D-215`, `D-216` | Soll |
| `B-301` | P2 | Ed25519-`DeletionProof` v4 (`ed25519-dalek = "=3.0.0"` ohne `"std"`, `curve25519-dalek = ">=5.1.0"` gegen `RUSTSEC-2026-0620`, ausschließlich `VerifyingKey::verify_strict`; Anker v3/v4: `ea157f1cb`, `a11f9e579`, `5b213a3b8`) + kanonisches TLV (`270 B`, `0x01..=0x0D`) + `ErasureException::LegalHold` + unabhängiger Verifier + PII-freie HMAC-/Ed25519-Auditkette (`b44620591`) per EPAG portieren. Schlüsselherkunft, Prüfschnittstelle und Fehlerfälle nach `D-216`. | `B-300` (Seed-Ablage) | `D-200`, `D-203`, `D-211`, `D-216` | Soll |
| `B-302` | P2 | Krypto-Härtung, Rest: TPM2 Signed PCR Policy (`systemd-pcrlock`, als weiterer Slot in `keys.hdr`, `D-215`) und RFC-9180-HPKE-Export/Import. | `B-300` | `D-203`, `D-211`, `D-215` | Soll |
| `B-304` | P1 | Befunde der Angreiferprüfung außerhalb dieses Crates umsetzen (Liste unten unter „Befunde für `store`, `engine` und Doku“), zuerst SSTable-Blöcke ohne AAD. | — | `SPEC §9.1` | Statisch geprüft |
| `B-307` | P2 | Blattdateien `keys/subjects-{nr:04x}.kdb` nach `D-221`: `LeafKek` in der Wurzel, Füllen der Reihe nach, Widerruf schreibt höchstens ein Blatt und die Wurzel, Verzeichnis ohne Schlüsselmaterial. Absturztests laut Abnahme der Entscheidung. Muss vor dem Anschluss an den Store stehen, sonst endet ein Store bei 512 Schlüsseln. | `B-300` | `D-221` | Soll |
| `B-310` | P3 | `src/crypto.rs`, `KeyManager::next_nonce` ist nicht öffentlich. Wer `encrypt_with_nonce_and_aad` mit Zähler-Nonce nutzt, verschlüsselt deshalb vorher leere Daten, nur um eine Nonce zu ziehen (`contextra-store`: `src/sealed_blob.rs`, `seal`; `src/sstable/block_codec.rs`, `seal`, je Datenblock). Gewünscht: `next_nonce` öffentlich oder `encrypt_auto_nonce_with_aad`. Danach den Umweg im Store entfernen. | — | `DR1-10` | Statisch geprüft |
| `B-308` | P3 | Sammelanlage von DEKs (`ensure_keys`) für den Ingest: Einzeln kostet ein neuer DEK im Blatt vier `fdatasync` und zwei neu geschriebene Tabellen. | `B-307` | `D-221` | Statisch geprüft |
| `B-309` | P3 | `ledger_mac` (`src/crypto.rs:43`) hat außer Unit-Test und Benchmark keinen Aufrufer mehr. Entweder für die Auditkette aus `B-301` nutzen oder samt Reexport, Test und Benchmark entfernen. | `B-301` (Auditkette) | — | Statisch geprüft |

## Stand und Lücken `B-300`, `B-301`, `B-307` (2026-12-22)

**Stand:** Code und Tests liegen ungetrackt im Arbeitsbaum (`src/{kdb,keys_v2,leaves,subject_keys,deletion_proof}.rs`, `tests/{subject_keys,subject_keys_leaves,deletion_proof}.rs`), nicht eingebunden, nie übersetzt. Einbindung, Läufe und Rot-Proben warten auf das Prüf-Token.

Noch nicht geschrieben, obwohl die Aufgabe es nennt:

- `B-300`: `ScopeKeyring` (`5eb77c97d`).
- `B-301`: PII-freie HMAC-/Ed25519-Auditkette (`b44620591`).

Lücken im Entwurf (alle statisch geprüft):

- **Dokument-DEK:** Der Eintrag trägt nur eine `id_hash`, die des Dokuments, und keinen Bezug zu den Subjekten. `revoke(Subject, …)` lässt ihn stehen. Der Store muss die betroffenen Dokumente kennen und `revoke(Document, …)` selbst aufrufen, sonst bleiben Mehr-Subjekt-Dokumente nach der Löschung lesbar.
- **`HOLD_PROTECTED`** (Eintragsflag `0x02`): Weder `SPEC-IMPL-DR1 §6.2` noch eine Entscheidung legt die Bedeutung fest. Der Entwurf setzt es an jedem `Hold`-DEK und wertet es nirgends aus; `revoke(Hold, …)` wird nicht verhindert. Vor dem Einfrieren des Formats festlegen oder das Bit streichen.
- **`D-215`** nennt für die Ausgabe des Recovery-Geheimnisses `SecretString`. Dessen Inhalt ist außerhalb des Crates nicht lesbar; der Entwurf gibt `RecoverySecret` mit `as_hex()` aus. Text im Commit von `B-300` angleichen.
- **`SubjectKeyStore::create`** prüft nur, ob `keys.hdr` fehlt, und ersetzt eine vorhandene `subjects.kdb` (nötig nach abgebrochenem Anlegen). Fehlt nur `keys.hdr`, vernichtet der Aufruf alle Schlüssel. Der Store darf ihn nie aufrufen, wenn sein `MANIFEST` schon eine Epoche trägt.
- **Ohne Test:** Beim Öffnen mit offener Rotation wird `keys.hdr` neu geschrieben, weil ein `rename` vor gescheitertem `sync_dir` nur im Seitencache stehen kann. `CrashVfs` behandelt `write_atomic_private` als unteilbar und kann das nicht nachstellen.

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

- Erledigt `B-302`-Teil `p = 4` (`78cf043d5`): Bestände mit `p = 1` öffnen mit den gespeicherten Kosten, auch nach Passphrasenwechsel (`bestand_mit_p1_oeffnet_weiter`, Golden-Bytes vom Stand `6dcb1f4a2`); Format unverändert. `change_passphrase` hebt alte Kosten bewusst nicht an. Ohne das `parallel`-Feature von `argon2` rechnen die 4 Lanes nacheinander.
- Erledigt Wettlauf beim Passphrasenwechsel (`78cf043d5`): prozessweite Sperre `WECHSEL`; vorher meldeten zwei Wechsel Erfolg (`gleichzeitige_wechsel_melden_nur_einen_erfolg`). Prozessübergreifend schützt nur die Verzeichnissperre des Stores.
- Erledigt Credential-Puffer (`8b6a90d05`): vorab reserviert (`geheimnispuffer_waechst_nie`), UTF-8 geliehen geprüft.
- Die Obergrenze `m_kib <= 1 GiB` aus `keys.hdr` erlaubt einem Angreifer mit Schreibzugriff, kleine Geräte beim Öffnen zum Speicherabbruch zu bringen; eine engere Grenze braucht das Profil.
- Record-Verschlüsselung (`B-303`): `src/record_crypto.rs`, Byte-Layout und AAD stehen im Modulkopf, `format_entspricht_der_beschreibung` hält sie fest. Je DEK und Prozess genau eine `RecordCipher`, sonst gibt es zwei Zähler; Eigentümer wird die Registratur (`B-300`). Der Zähler überlebt keinen Neustart, die Nonces trennt die Zufallsbasis. Noch ohne Aufrufer (`store`, `DR1-10`/`DR1-14`).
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
