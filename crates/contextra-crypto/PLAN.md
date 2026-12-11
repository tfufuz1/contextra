<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-crypto`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-crypto` (`crates/contextra-crypto`) |
| Ring/Klasse | 0 / A |
| Disposition | umbauen (`D-131`); Kern fertig, jetzt Restaufräumen und Messung |
| Stand | 11.12.2026, `HEAD dd639cc` (Revision 2, ersetzt die Fassung vom 08.12.2026) |
| Reifegrad | Kern vorhanden und getestet; offen: Argon2id auf R1 |
| Entscheidungen | D-131, D-63, D-92, D-123, D-125, D-152, D-151 (offen, RF-1) |
| Befunde | `W-58`, `AU-S02b`, Wurzel `P6` (`F1.6`), `RP-4`, `RP-1` |
| SPEC | §3.1, §6.8, §4 R-2, R-3, R-7, R-8 |

## 2. Zweck und Abgrenzung

Schlüsselverwaltung und Verschlüsselung: `KeyManager` (Argon2id → KEK, HKDF-SHA256 → Teilschlüssel, AES-256-GCM-SIV mit 4-Byte-Zufallspräfix je Instanz und Zähler), `KeysHeader`/`keys.hdr` (`CKH1`, 94 Byte: `create`, `unlock`, `change_passphrase`), `SecretString`, `hkdf_expand`, `ledger_mac` (HMAC-SHA256 für das Lösch-Ledger), `InstallKey` (`install.key` für Packer-Marker).

**Nicht Aufgabe dieses Crates:**

- Krypto-Shredding je Dokument (`D-61`, `D-125`)
- Signaturen (`D-61`)
- Netzverschlüsselung (macht `rustls` in `infer-http`)
- Formatwissen von WAL, Segmenten, SST (Frames und Verkettung entscheidet `store`; hier nur die Primitive)
- eigene Dateisystemzugriffe (alle Dateien über den `Vfs`-Port: `write_atomic[_private]`)

## 3. Ist-Stand

Zählung am HEAD `dd639cc`: **6** Dateien unter `src/` (`crypto.rs` 993, `keys_file.rs` 224, `error.rs` 109, `install.rs` 76, `wal_completeness.rs` 70, `lib.rs` 46), **1 518** Zeilen `src`, **1 050** Zeilen `tests/` (10 Testdateien), 1 Bench (`crypto_benchmarks`), Fuzz-Target `decrypt_fuzz`, **26** `pub fn` (Ziel ≤ 30 erreicht). `#![forbid(unsafe_code)]`; die drei `unsafe`-Treffer im `src` sind Kommentare und das Attribut selbst. Nutzer: `store` (`csg2`, `sealed_blob`, `wal/mfw5`, `lsm/recovery`, `lsm/config`, `erasure/mod`), `engine` (`InstallKey`, `SecretString`).

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| Argon2id-KEK | ✔ | ✔ | ✔ | ◐ | `crypto.rs:167`; Bench `argon2id_derive`: 0,72–0,84 s auf Entwicklungsrechner, R1-Messung offen (Wurzel `P6.3`) |
| `MFW5`-AEAD (`encrypt_auto_nonce`, `*_with_nonce_and_aad`) | ✔ | ✔ | ✔ | – | `crypto.rs:407…470`, Golden-Fixtures im `store` |
| `ledger_mac`, `hkdf_expand` | ✔ | ✔ | ◐ | – | `crypto.rs:59/68`; Nutzer `store/src/erasure/mod.rs` |
| ohne `WalHmac` | ✔ | ✔ | ✔ | – | `WalHmac`, `IntegrityVerifier`, `WalEntrySnapshot`, `wal_completeness.rs` gelöscht (Schritt 6); Entfernungsliste in `tests/arch` |
| `keys.hdr` als einzige Schlüsselquelle | ✔ | ◐ | ✔ | – | `keys_file.rs`: `create`/`unlock`/`change_passphrase`, `CrashVfs`-Test; `store/lsm/recovery.rs` liest `keys.hdr` ohne Schreibzugriff beim Öffnen; alte `SALT`/`KDF`-Dateien nur noch im Kommentar (Wurzel `P6.1`) |
| Passphrase als `SecretString` | ✔ | ✔ | ✔ | – | `LsmConfig::encryption_passphrase: Option<Arc<SecretString>>`; `engine` ruft `SecretString::new(passphrase)`; `try_new(&str, salt)` nur noch hinter `cfg(test)`/Feature `test-utils` (alle Nutzer waren Testcode, Golden-Fixtures byte-identisch); `try_new_argon2id` privat (Schritt 7) |
| `InstallKey` | ✔ | ✔ | ◐ | – | `install.rs` (76); Rechte 0600 über `Vfs::write_atomic_private` (Unix-Test grün); Windows-ACL-Test nicht ausgeführt |
| Zufall nur über `Rng`-Port (R-3) | ✔ | ✔ | ✔ | – | `OsRng` nur für Schlüsselmaterial: `crypto.rs` (Nonce-Präfix), `keys_file.rs` (Salt, Nonce, DEK), `install.rs`, zusätzlich `store/src/key_source.rs` (`OsKeyMaterialSource`, Löschkern); Gate `tests/arch` `r3_osrng_nur_in_allowlist`, Register `D-152` (Schritt 8) |
| Konstantzeit-Vergleich | ✔ | ✔ | ✔ | – | AEAD-Tag-Prüfung in `aes-gcm-siv`; `subtle` entfallen (Schritt 6) |
| Test-Hilfen nicht im Release | ✔ | ✔ | ✔ | – | `inspect_key_bytes_for_test` ist `#[cfg(test)]`; `export_dek`/`emergency_wipe` entfernt (Schritt 6) |

**Bekannte Defekte und Abweichungen:**

- ~~Tote Oberfläche~~ (Schritt 6 erledigt): `wal_completeness`, `integrity_key`, `export_dek`, `emergency_wipe` (samt `wiped`-Flag und `OnceLock`-Cipher), `try_new_random_salt`, `CryptoKey`-Alias entfernt; Store baut unverändert.
- `API.md` nennt noch `WalHmac`, `IntegrityVerifier` und `MFW3` (generiert, Rang 6; bei nächstem Lauf neu erzeugen).
- ~~Prozessnotizen im Code~~ (Schritt 9 erledigt).
- `sha2` ist hier **legitim** (HKDF-SHA256, HMAC-SHA256); die Wurzel-Regel „`sha2` entfernen“ (`P7.6`) betrifft `types`, nicht `crypto`. Zu klären im Register (`R-7`): welche `sha2`-Nutzung bleibt gewollt.
- `crc32fast` wird nur für `keys.hdr` genutzt (CRC-32, passend zu R-8).
- Argon2id ist nicht auf R1 gemessen; Parameter (64 MiB, t = 3, p = 1) sind Startwerte (`D-117`).

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | `contextra-ports` (`Vfs`), `contextra-types` | `ports`, `types` | `capabilities.toml: may_depend_on = ['contextra-ports', 'contextra-types']` |
| Nutzer | `store`, `engine` | `store`, `engine` | `D-123` |
| extern | `thiserror`, `sha2`, `hmac`, `crc32fast`, `aes-gcm-siv`, `hkdf`, `argon2` (ohne Default, `alloc`), `rand`, `zeroize` | unverändert (`subtle` in Schritt 6 entfernt) | R-7, R-8 |
| dev | `contextra-testkit`, `tempfile`, `tokio` (`full`, `test-util`), `proptest`, `criterion`, `loom` | `loom` (genutzt in `tests/integration.rs`) und `tokio` (`nonce_stress`) bleiben | – |

## 5. Zielarchitektur

```
contextra-crypto/src/
  crypto.rs       KeyManager, KdfParams, KeysHeader, SecretString, hkdf_expand, ledger_mac
                  (ggf. aufteilen in key_manager.rs / aead.rs / kdf.rs, nur wenn eine Datei > 600 Zeilen bleibt)
  keys_file.rs    keys.hdr (CKH1): create / unlock / change_passphrase
  install.rs      InstallKey::load_or_create(&dyn Vfs, dir); marker(&self, text) -> Result<[u8; 8]>
  error.rs        CryptoError, Result
```

```rust
/// Ziel-Konstruktor: nur noch SecretString und KeysHeader (kein &str-Pfad im Release).
impl KeyManager {
    pub fn open(passphrase: SecretString, hdr: &KeysHeader) -> Result<Self>;
}
```

Schlüsseltypen: kein `Clone`, `Default`, `Serialize`; `Debug` geschwärzt (R-2, `tests/arch`-Typliste). Keine Locks. Nonce-Vergabe über einen Atomzähler je `KeyManager` (Zähler + 4-Byte-Zufallspräfix, Verkettung/AAD entscheidet `store`).

**Zufall (R-3):** Zufall für Schlüsselmaterial (Salt, DEK, Nonce-Präfix, `install.key`) stammt aus dem Betriebssystem (`OsRng`). Das ist beabsichtigt; ein deterministischer `Rng` darf Schlüssel **nie** erzeugen. Die Ausnahme steht im Register (`D-152`) und in `tests/arch` als **Allowlist** (`crypto/src/{crypto, keys_file, install}.rs`) festgehalten, damit sie nicht zum Schlupfloch wird. Für Tests mit festen Schlüsseln gibt es `KeyManager::from_key` (`pub(crate)`) und Golden-Vektoren.

## 6. Datenformate und Persistenz

- `keys.hdr` (`CKH1`, 94 Byte: Magic, Version, Argon2id-Parameter, Salt, Nonce, verpackter DEK, CRC-32; SPEC §6.8, `D-63`).
- `install.key` (32 Zufallsbytes, nur Eigentümer, `write_atomic_private`; `D-123`).
- Beide gehören zu `store_format` (der Code steht auf 7, `spec/02`/`spec/03` auf 6, Widerspruch offen: Wurzel RF-1, `D-151`). Eine Änderung an Layout, Längen oder Parametern ist **Formatänderung** und braucht Rückfrage (CLAUDE.md).
- Passphrasenwechsel: nur KEK neu, DEK bleibt; `keys.hdr` über `write_atomic` (`W-92`).

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| EIO beim Schreiben von `keys.hdr`/`install.key` | `Err`; alte Datei bleibt gültig | `CrashVfs`-Test (`keys_file.rs`) |
| Falsche Passphrase | `ContextraError` Klasse `Input`, kein Hinweis auf Teilergebnis | `secret_passphrase`, `keys_file` |
| Store mit Verschlüsselung ohne `keys.hdr` | `UnsupportedStoreVersion` (`D-92`) | Ablehnungs-Fixture im `store` |
| Manipulierter oder abgeschnittener Frame | Entschlüsselung scheitert mit `CryptoError`, kein Teilergebnis | `decrypt_fuzz`, `key_separation_and_edge_cases` |
| Nonce-Wiederverwendung | nicht möglich: Zähler je Instanz, Zählerüberlauf liefert Fehler statt Wiederholung | `nonce_reuse`, `nonce_stress` |
| Abbruch, Poison | synchron, kein Lock; Schlüssel in `Zeroizing` | – |

## 8. Invarianten und Garantiegrenzen

1. **I-CRY-1** Kein Schlüsselmaterial in `Debug`, Logs oder Fehlermeldungen (`D-125`).
2. **I-CRY-2** Gleicher Text + gleicher `install_key` ⇒ gleicher Marker.
3. **I-CRY-3** Jeder `MFW5`-Frame ist an seinen Vorgänger gebunden (Verkettung über AAD; Umsetzung im `store`, hier nur Primitive mit AAD-Parameter).
4. **I-CRY-4** Argon2id-Parameter stehen in `keys.hdr`, nie implizit.
5. **I-CRY-5** Nonce-Eindeutigkeit: (Präfix, Zähler) wiederholt sich je Schlüssel nie; Zählerüberlauf ist Fehler (R-1, R-9).
6. **I-CRY-6** Schlüsselzufall stammt nur aus `OsRng` (Allowlist `OSRNG_ALLOWLIST` in `tests/arch`, siehe Kap. 5; enthält auch `store/src/key_source.rs`).
7. **I-CRY-7** Kein Test-Hook im Release-API (`*_for_test` nur `#[cfg(test)]`).

**Garantiegrenze:** Schutz gegen forensische Datenträgeranalyse nur mit aktivierter Verschlüsselung und Vernichtung des Schlüssels für den **ganzen Store** (SPEC §5.5 Nr. 4). Vektoren gelten als Klartext (`D-125`, I-17). Derivate (`.csg`-Segmente, Indexe) sind erst mit `T-ENC-1` (Wurzel `P3.7`, RF-9) im Verschlüsselungsumfang belegt.

## 9. Öffentliche API

Ziel: `KeyManager` (`open`, `encrypt_*`, `decrypt_*`, `derive_file_key`), `KdfParams`, `KeysHeader`, `SecretString`, `hkdf_expand`, `ledger_mac`, `InstallKey`, `keys_file::{create, unlock, change_passphrase}`, `CryptoError`. Ziel ≤ 25 `pub fn` (HEAD 26; das alte Ziel ≤ 30 ist erreicht). Entfallen: `verify_wal_chain_completeness`, `integrity_key`, `export_dek`, `emergency_wipe`, `try_new_random_salt`, `CryptoKey`-Alias, die `&str`-Konstruktoren. `API.md` ist generiert (Rang 6) und neu zu erzeugen.

## 10. Umsetzungsschritte

Ein Schritt = ein PR, direkt auf `main`. Test zuerst, rot aus dem genannten Grund. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 ✔ | `F1.6` | `WalHmac` entfernen | `wp1_abgeschlossene_entfernungen_bleiben_absent` | erledigt | S | 100 % |
| 2 ✔ | `F1.6` | `SecretString`, `KeysHeader`, `KeyManager::open`; R-2-Typliste | Compile-Test | erledigt | S | 0 % |
| 3 ✔ | `F2.3`/`D-123` | `InstallKey` mit `load_or_create`, Marker, 0600 über `write_atomic_private` | Marker- und Rechte-Tests | erledigt; Windows/macOS ungeprüft | S | 0 % |
| 4 ✔ | `F1.6` | `keys.hdr` (`CKH1`) mit Passphrasenwechsel und Crash-Test | `CrashVfs`-Test | erledigt | M | 0 % |
| 5 ◐ | `F1.6` | Ableitungszeit messen | Bench `argon2id_derive` | **R1 offen**: Entwicklungsrechner 0,78 s; Ziel ≤ 1 s (Wurzel `P6.3`), sonst m = 32 MiB | S | 0 % |
| 6 ✔ | `RP-4` | **Tote Oberfläche entfernen:** `wal_completeness.rs`, `verify_wal_chain_completeness`, `subtle`-Abhängigkeit, Testdatei und `API.md`-Zeilen; `integrity_key`, `export_dek`, `emergency_wipe`, `try_new_random_salt`, `CryptoKey`-Alias nach Compiler-Lauf (`pub` → `pub(crate)`, `dead_code`) prüfen und löschen oder `#[cfg(test)]` | `tests/arch` Entfernungsliste um `wal_completeness` erweitern (rot: Datei vorhanden); `cargo check --workspace --all-targets` zeigt Brüche | Symbole weg oder `cfg(test)`, Store baut | S | ca. 150 Zeilen `src` + 1 Testdatei |
| 7 ✔ | `F1.6` | **`&str`-Konstruktoren entfernen:** `try_new(&str, salt)` und `try_new_argon2id(&str, …)` durch `open(SecretString, &KeysHeader)` bzw. `from_key` ersetzen; `store`-Nutzer (`csg2.rs`, `sealed_blob.rs`, `wal/mfw5.rs`, Bench und Tests) auf `open`/Fixture-Schlüssel umstellen; `SecretString::new(String)` bleibt, Konstruktion aus Config | Compile-Test: `KeyManager::try_new(&str, …)` kompiliert nicht mehr (rot: kompiliert); Arch-Typliste R-2 | Store-Tests grün, Golden-Fixtures byte-identisch (I-21) | M | ca. 60 Zeilen `crypto`, Anpassungen im `store` |
| 8 ✔ | `F1.6` | **Zufall-Allowlist (R-3):** `tests/arch` listet `OsRng` nur in `crypto/src/{crypto, keys_file, install}.rs`; Register-Eintrag (neuer `D-151+`) | Arch-Test rot, wenn `OsRng` in einer weiteren Datei vorkommt (Rot-Probe R-12) | Gate grün | S | 0 % |
| 9 ✔ | `F1.6` | Prozessnotizen („BEFUND: Re-verified …“) in `crypto.rs:867…873` entfernen; `crypto.rs` nur dann aufteilen, wenn nach Schritt 6/7 > 600 Zeilen bleiben | Zeilenzahl-Zähler | `crypto.rs` ohne Audit-Kommentare | S | ca. 10 Zeilen |
| 10 | `F1.6` (`P6.1`) | `SALT`/`KDF`-Reste im `store` (Kommentar `recovery.rs:45`) und alte Dateinamen aus Doku entfernen; Test: Store ohne `keys.hdr` mit Verschlüsselung wird abgelehnt (`D-92`) | Ablehnungs-Fixture (rot, falls Altpfad existiert) | `T-ENC-2` grün | S | – |
| 11 | `F0.5` | Windows/macOS: ACL-Test für `install.key`/`keys.hdr` auf Runnern ausführen | CI-Job rot ohne Runner | Test grün auf drei OS | S | 0 % |
| 12 | `P3.7` | Verschlüsselungsumfang abgeleiteter Dateien (RF-9): `crypto` stellt `derive_file_key(file_id)` bereit; Nutzer: `store` (Segmente) | `T-ENC-1` (keine Klartextterme in `.csg`) | grün | M | 0 % |

**Reihenfolge:** 6 und 8 sofort (klein, kein Format); 7 danach (berührt `store`); 5 und 11 benötigen Messgerät/Runner und laufen parallel; 12 erst nach `store` `P3`.

## 11. Teststrategie

- Golden-Vektoren für AEAD und HKDF (`rfc_vectors`), Nonce-Tests (`nonce_reuse`, `nonce_stress`), Schlüsseltrennung (`key_separation_and_edge_cases`, `namespace_isolation`).
- Fuzz-Target `decrypt_fuzz` (≥ 10 Min. ohne Panic).
- Crash-Tests für `keys.hdr` über alle Crashpunkte (`CrashVfs`).
- Arch-Gates: Schlüsseltypen (R-2), `OsRng`-Allowlist, kein `*_for_test` im Release-API.
- Zerolisierung: Test, dass `Zeroizing`-Puffer nach `drop` genullt sind (soweit beobachtbar), kein `Clone` auf Schlüsseltypen.
- Nonce-Zähler (`AtomicU64`, Erschöpfung ist Fehler, `crypto.rs:409…420`) wird mit `nonce_stress` (tokio) und `tests/integration.rs` (`loom`) geprüft; `loom` bleibt, solange dieser Test existiert.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| R-2 Typliste | `tests/arch` (`r2_schluesseltypen_…`) | 0 Verstöße | ✔ (`KeyManager`, `SecretString`, `InstallKey`) |
| Argon2id | `cargo bench -p contextra-crypto -- argon2id_derive` auf R1 | ≤ 1 s, sonst m = 32 MiB | Entwicklungsrechner 0,78 s; R1 offen |
| Entfernungsliste | `tests/arch` `wp1_abgeschlossene_entfernungen_bleiben_absent` | `WalHmac`, `wal_completeness` absent | ✔ (Rot-Probe vor Schritt 6) |
| `OsRng`-Allowlist | `tests/arch` `r3_osrng_nur_in_allowlist` | nur Allowlist (4 Dateien), veraltete Einträge rot | ✔ (Rot-Probe: `key_source.rs` gefunden) |
| Ungenutzte Abhängigkeiten | `tools/cc/unused_deps.sh` | Liste leer | grün erwartet nach Schritt 6 (`subtle`) |
| Fuzz | `decrypt_fuzz` | ≥ 10 Min. ohne Panic | vorhanden |
| `pub fn` | Zähltest | ≤ 25 | 21 nach Schritt 6 |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| Verlust von `install.key` | Marker ändern sich, Prefix-Cache kalt | Datei wird neu erzeugt; kein Datenverlust |
| Verlust von `keys.hdr` | Store unlesbar | `doctor` warnt; Sicherung enthält `keys.hdr` |
| Umstellung der `&str`-Konstruktoren ändert Bytes | Golden-Fixtures brechen (I-21) | Test vor Änderung mit Fixtures aus altem Code; je Nutzer ein PR |
| Entfernen von `integrity_key` o. a. bricht Store-Test | Build rot | `pub(crate)`/`cfg(test)` zuerst, löschen nach grünem Workspace |
| Argon2id > 1 s auf R1 | Start verzögert | m = 32 MiB als Rückfall; Parameter stehen im `keys.hdr`, nicht im Code (I-CRY-4), bestehende Stores bleiben lesbar |
| `OsRng` blockiert/scheitert (Entropie) | Schlüsselerzeugung scheitert | Fehler statt Fallback auf schwachen Zufall; kein `unwrap` |
| Windows-ACL ungeprüft | Datei evtl. gruppenlesbar | Runner (Schritt 11); bis dahin Plattformaussage in Doku einschränken |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-store` | Nutzer von `KeyManager::try_new(&str)` umstellen (Schritt 7); `wal_completeness` hat keinen Aufrufer (Schritt 6); `derive_file_key` für Segmente (Schritt 12); `SALT`/`KDF`-Reste (Schritt 10) | `crates/contextra-store/PLAN.md` §14 |
| `contextra-engine` | `InstallKey::marker`, `SecretString`; Engine übergibt Passphrase nur als `SecretString` | `crates/contextra-engine/PLAN.md` §14 |
| `contextra-ports` | `Vfs::write_atomic_private` bleibt fail-closed | `crates/contextra-ports/PLAN.md` §14 |
| `contextra-arch-tests` | Entfernungsliste, `OsRng`-Allowlist, Typliste R-2 | `tests/arch/PLAN.md` §14 |
| `contextra-testkit` | `FaultVfs`/`CrashVfs` für `keys.hdr`-Tests | `crates/contextra-testkit/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-131 |
| 09.12.2026 | `3a055b970` | Schritt 1: `wal_crypto.rs` (`WalHmac`, `IntegrityVerifier`, `WalEntrySnapshot`) entfernt; Fuzz-Target `decrypt_fuzz` | D-131, W-58 |
| 09.12.2026 | `3a055b970` | Schritt 2: `SecretString`, `KeysHeader`, `KeyManager::open`; R-2-Typliste mit Selbsttest | D-131, AU-S02b |
| 09.12.2026 | `3a055b970` | Schritt 3 teilweise: `InstallKey`; Rechte 0600 offen | D-123 |
| 09.12.2026 | `3a055b970` | Schritt 4: `keys.hdr` (`CKH1`) mit `create`/`unlock`/`change_passphrase`; Crash-Test | D-63, W-92 |
| 09.12.2026 | `3a055b970` | Schritt 5: Bench `argon2id_derive` 0,78 s auf Entwicklungsrechner; R1 offen | D-63 |
| 09.12.2026 | `plan/crypto-s6` | Schritt 3 Rest: `InstallKey` über `Vfs::write_atomic_private` | D-123 |
| 11.12.2026 | `dd639cc` | **Revision 2:** Ist-Stand neu gezählt (1 518 Zeilen, 26 `pub fn`); `store` übergibt Passphrase bereits als `Arc<SecretString>`, Defekt der Vorfassung geschlossen; neu: tote Oberfläche (`wal_completeness`, `integrity_key`, `export_dek` …, Schritt 6), `&str`-Konstruktoren (Schritt 7), `OsRng`-Allowlist als R-3-Ausnahme (Schritt 8), Prozessnotizen (Schritt 9), `SALT`/`KDF`-Reste (Schritt 10), Windows-/macOS-Test (Schritt 11), Verschlüsselungsumfang Derivate (Schritt 12); Klarstellung: `sha2` bleibt hier (HKDF/HMAC) | D-131, Wurzel-PLAN Rev. 2 |
| 11.12.2026 | – | Schritt 6: tote Oberfläche entfernt (`wal_completeness`, `subtle`, `integrity_key`, `export_dek`, `emergency_wipe`, `try_new_random_salt`, `CryptoKey`); `KeyManager` ohne `wiped`/`OnceLock`, `derive_file_key` über `from_key`; Prozessnotizen `REVIEW-PASS/BEFUND` aus `crypto.rs` entfernt (Schritt 9 Kommentarteil); `src` 1 312 Zeilen, `crypto.rs` 860, 21 `pub fn` | RP-4 |
| 11.12.2026 | – | Schritt 8 (Gate): `check_osrng_allowlist` mit Selbsttest; Rot-Probe fand `store/src/key_source.rs` (legitime Schlüsselquelle des Löschkerns) → in die Allowlist aufgenommen. Register-Eintrag (`D-151+`) offen, braucht Freigabe. Nebenbei: `tests/arch/src/lib.rs` Clippy `items_after_test_module` behoben | R-3 |
| 11.12.2026 | – | Schritt 7: Befund am Code: alle `try_new`-Aufrufer außerhalb von `crypto` sind Testcode. `try_new` bleibt byte-identisch (Golden-Fixtures `format_golden_compat`, `csg2_format` grün), aber nur unter `cfg(any(test, feature = "test-utils"))`; `store` aktiviert das Feature nur als dev-dependency, Fuzz-Crate ebenso; `try_new_argon2id` privat. Statt Compile-fail-Doctest (Feature-Vereinigung macht ihn wirkungslos) prüft die CI `Release Feature Boundary` jetzt auch `test-utils` (Rot-Probe mit `--features contextra-crypto/test-utils`) | F1.6 |
| 11.12.2026 | – | Schritt 9: restliche Prozessnotizen (`STAND`/`SESSION`/`ANCHOR`/`REVIEW-PASS`/`AI-NOTE`) entfernt; Kopf von `crypto.rs` und `lib.rs` sachlich korrigiert (Nonce-Suffix ist Zähler, `KDF`-Datei → `keys.hdr`, Nutzerliste). Keine Aufteilung: Produktionsteil von `crypto.rs` ≈ 420 Zeilen (< 600) | F1.6 |
| 11.12.2026 | – | Schritt 8 abgeschlossen: Register-Eintrag `D-152` (Schlüsselzufall nur aus `OsRng`, Allowlist); `D-151` bleibt für RF-1 vorgemerkt | D-152 |
