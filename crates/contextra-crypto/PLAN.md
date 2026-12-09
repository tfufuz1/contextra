<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-crypto`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-crypto` (`crates/contextra-crypto`) |
| Ring/Klasse | 0 / A |
| Disposition | umbauen (`D-131`) |
| Stand | 08.12.2026, `HEAD ec076072c` |
| Reifegrad | Kern vorhanden; `WalHmac` als Rest |
| Entscheidungen | D-131, D-63, D-92, D-123, D-125 |
| Befunde | `W-58`, `AU-S02b` |
| SPEC | §3.1, §6.8, §4 R-2 |

## 2. Zweck und Abgrenzung

Schlüsselverwaltung und Verschlüsselung: `KeyManager` (Argon2id → KEK, HKDF → Teilschlüssel), AEAD für `MFW5`-Frames (AES-256-GCM-SIV), `ledger_mac` für das Lösch-Ledger, `install_key` für Packer-Marker.

**Nicht Aufgabe dieses Crates:**

- Krypto-Shredding je Dokument (`D-61`, `D-125`)
- Signaturen (`D-61`)
- Netzverschlüsselung (macht `rustls` in `infer-http`)

## 3. Ist-Stand

Zählung am HEAD (`rg --files -t rust`, `wc -l`, `rg -c 'pub fn'`): **19** Rust-Dateien, **3586** Zeilen gesamt, davon **1843** unter `src/`, **31** `pub fn`. 11 Testdateien, 1 Bench, Fuzz vorhanden.

**Module:** `crypto.rs` (`KdfParams` Zeile 86, `try_new_argon2id`), `wal_crypto.rs` (`WalHmac` Zeile 38)

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| Argon2id-KEK | ✔ | ✔ | ✔ | ◐ | `crypto.rs`; Bench `argon2id_derive`: 0,72–0,84 s auf Entwicklungsrechner (nicht R1) |
| `MFW5`-AEAD | ✔ | ✔ | ✔ | – | Fixtures in `store` |
| `ledger_mac` | ✔ | ✔ | ◐ | – | Nutzer `store/src/erasure` |
| ohne `WalHmac` | ✔ | ✔ | ✔ | – | `wal_crypto.rs` gelöscht (Schritt 1); Arch-Test `wp1_abgeschlossene_entfernungen_bleiben_absent` |
| `install_key` | ✔ | ✔ | ◐ | – | `install.rs`; Marker und Laden/Anlegen getestet; Rechte 0600 über `Vfs::write_atomic_private` (Unix-Test grün; Windows-ACL-Test vorhanden, nicht ausgeführt) |
| Passphrase als `SecretString` | ✔ | ✔ | ✔ | – | `AU-S02b`; `KeyManager::open`, `KeysHeader` (nur Salt + Kosten, kein Plattenformat); Übergang: `try_new*(&str)` bleibt für `store` bis dessen Config `SecretString` führt |
| Passphrasenwechsel, `keys.hdr` | ✔ | ✔ | ✔ | – | `keys_file.rs`: `create`/`unlock`/`change_passphrase`, Format SPEC §6.8 (`CKH1`, 94 Byte); `CrashVfs`-Test mit Rot-Probe |

**Bekannte Defekte und Abweichungen:**

- `store` übergibt die Passphrase noch als `String` (`LsmConfig::encryption_passphrase`); `try_new*(&str)` bleibt bis zum Store-Gegenstück.

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | `ports`, `types` | `ports`, `types` | – |
| Nutzer | `store` | `store`, `engine` | `install_key` für Marker (`D-123`) |

**Externe Abhängigkeiten:** `argon2` 0.5, `aes-gcm-siv`, `hkdf`, `sha2` (HKDF/HMAC), `zeroize`, `blake3`.

## 5. Zielarchitektur

```
contextra-crypto/src/
  key_manager.rs  KeyManager::open(passphrase: SecretString, hdr: &KeysHeader) -> Result<Self>
                  derive(purpose: KeyPurpose) -> SubKey     // HKDF-SHA256
  aead.rs         seal_frame / open_frame (MFW5, verkettet)
  ledger.rs       ledger_mac(key, bytes) -> [u8; 32]
  install.rs      InstallKey::load_or_create(dir) -> Result<Self>; marker(&self, text) -> Result<[u8; 8]>
```
Schlüsseltypen: kein `Clone`, `Default`, `Serialize`; `Debug` geschwärzt (R-2, `tests/arch` Typliste).

## 6. Datenformate und Persistenz

`keys.hdr` (Argon2id-Parameter, Salt, verpackter DEK; `D-63`), `install.key` (32 Zufallsbytes, Rechte nur Eigentümer, `write_atomic_private`; `D-123`). Beide Teil von `store_format` 6 (`D-111`). Passphrasenwechsel: nur KEK neu, DEK bleibt; `keys.hdr` über `write_atomic` (`W-92`).

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| EIO beim Schreiben von `keys.hdr`/`install.key` | `Err`; alte Datei bleibt gültig | Crash-Test Schritt 4 |
| Falsche Passphrase | `ContextraError` Klasse `Input`, kein Hinweis auf Teilergebnis | Unit-Test |
| Store ohne `keys.hdr` bei aktivierter Verschlüsselung | `UnsupportedStoreVersion` (`D-92`) | Ablehnungs-Fixture |
| Abbruch, Poison | synchron; kein Lock | – |

## 8. Invarianten und Garantiegrenzen

1. **I-CRY-1** Kein Schlüsselmaterial in `Debug`, Logs oder Fehlermeldungen (`D-125`).
2. **I-CRY-2** Gleicher Blocktext + gleicher `install_key` ⇒ gleicher Marker.
3. **I-CRY-3** Jeder `MFW5`-Frame ist an seinen Vorgänger gebunden (Verkettung).
4. **I-CRY-4** Argon2id-Parameter stehen in `keys.hdr`, nie implizit.

**Garantiegrenze:** Schutz gegen forensische Datenträgeranalyse nur mit aktivierter Verschlüsselung und Vernichtung des Schlüssels für den ganzen Store (SPEC §5.5 Nr. 4).

## 9. Öffentliche API

`KeyManager`, `KdfParams`, `SubKey`, AEAD-Funktionen, `ledger_mac`, `InstallKey`. Ziel ≤ 30 `pub fn`.

## 10. Umsetzungsschritte

Ein Schritt = ein PR. Der Test des Schritts wird zuerst geschrieben und ist rot aus dem genannten Grund; danach die einfachste korrekte Umsetzung. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. „Rückbau“ = Anteil gelöschter Zeilen.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `F1.6` | `WalHmac` entfernen | `tests/arch` Entfernungsliste um `WalHmac` erweitern (rot) | Symbol weg, Store-Tests grün | S | 100 % |
| 2 | `F1.6` | Passphrase als `SecretString` (`zeroize`) | Compile-Test: `KeyManager::open(String)` kompiliert nicht mehr (rot: kompiliert) | Typliste `R-2` erweitert | S | 0 % |
| 3 | `F2.3` | `InstallKey` mit `load_or_create`, Marker-Funktion | Test gleicher Text ⇒ gleicher Marker; Datei 0600 (rot: Typ fehlt) | grün auf drei OS | S | 0 % |
| 4 | `F1.6` | Passphrasenwechsel mit Crash-Test (`CrashVfs` vor/nach `rename`) | Test: nach Absturz öffnet alte oder neue Passphrase, nie keine (rot: Funktion fehlt) | grün | M | 0 % |
| 5 | `F1.6` | Ableitungszeit messen | Bench `argon2id_derive` auf R1 (rot: fehlt) | ≤ 1 s, sonst m = 32 MiB | S | 0 % |

## 11. Teststrategie

- Golden-Vektoren für AEAD und HKDF.
- Fuzz auf `open_frame`.
- Crash-Tests für `keys.hdr`.
- Arch-Gate Schlüsseltypen.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| R-2 Typliste | `tests/arch` (`r2_schluesseltypen_…`) | 0 Verstöße | ✔ (`KeyManager`, `SecretString`) |
| Argon2id | Bench R1 (`cargo bench -p contextra-crypto -- argon2id_derive`) | ≤ 1 s | Entwicklungsrechner 0,78 s; R1 offen |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| Verlust von `install.key` | Marker ändern sich, Prefix-Cache kalt | Datei wird neu erzeugt; kein Datenverlust |
| Verlust von `keys.hdr` | Store unlesbar | `doctor` warnt; Sicherung enthält `keys.hdr` |
| `InstallKey`: Rechte 0600 | `install.key` evtl. gruppenlesbar | behoben: `Vfs::write_atomic_private` (Variante B); Windows/macOS nicht geprüft |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-engine` | `InstallKey::marker` (crypto Schritt 3) | `crates/contextra-engine/PLAN.md` §14 |
| `contextra-store` | `WalHmac` entfällt (crypto Schritt 1) | `crates/contextra-store/PLAN.md` §14 |
| `contextra-arch-tests` | Schlüsseltypen (crypto Schritt 2) | `tests/arch/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-131 |
| 09.12.2026 | `3a055b970` | Schritt 1: `wal_crypto.rs` (`WalHmac`, `IntegrityVerifier`, `WalEntrySnapshot`), 4 Testdateien, altes Fuzz-Target entfernt; neues Fuzz-Target `decrypt_fuzz` | D-131, W-58 |
| 09.12.2026 | `3a055b970` | Schritt 2: `SecretString`, `KeysHeader`, `KeyManager::open`; R-2-Typliste in `tests/arch` mit Selbsttest | D-131, AU-S02b |
| 09.12.2026 | `3a055b970` | Schritt 3 teilweise: `InstallKey` (`load_or_create(&dyn Vfs, dir)`, `marker -> Result`), Typliste erweitert; Rechte 0600 offen | D-123 |
| 09.12.2026 | `3a055b970` | Schritt 4: `keys.hdr` (`CKH1`) mit `create`/`unlock`/`change_passphrase`, `crc32fast` als Abhängigkeit; Crash-Test über alle Crashpunkte und Politiken; `create` legt das Verzeichnis nicht mehr an (dauerhaft vorab, Aufrufer) | D-63, W-92 |
| 09.12.2026 | `3a055b970` | Schritt 5: Bench `argon2id_derive` (Standard 64 MiB, t=3, p=1): 0,78 s Median auf Entwicklungsrechner; R1-Messung offen, Parameter unverändert | D-63 |
| 09.12.2026 | `plan/crypto-s6` | Schritt 3 Rest: `InstallKey` schreibt über `Vfs::write_atomic_private` (0600 / Eigentümer-ACL schon an der Temp-Datei, kein Rechtefenster); Variante B, keine neue Kante | D-123 |
