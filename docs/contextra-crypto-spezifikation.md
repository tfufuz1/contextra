# contextra-crypto – Ist-Analyse und Soll-Spezifikation

| | |
|---|---|
| **Dokument-ID** | SPEC-CRYPTO-001, Version 1.0 |
| **Stand** | 2026-11-29 |
| **Analysierter Stand** | `tfufuz1/contextra`, HEAD `56f2fd43b`, Crate `crates/contextra-crypto` v0.1.0 |
| **Rolle des Crates** | Ring 0 / Klasse A, laut README „stable“ |
| **Zweck** | Belegter Ist-Zustand, Widerspruchs- und Befundregister, normativer Soll-Zustand, Migrations- und Umsetzungsplan |

---

## 0. Lesehinweise und Evidenzgrad

**Was ich getan habe.** Ich habe das Repository geklont und alle 22 Quelldateien unter `src/` (ca. 6,5k Zeilen inkl. Inline-Tests) gelesen. Dazu `Cargo.toml`, `Cargo.lock`, README, AGENTS.md, `capabilities.fragment.toml`, die Workspace-Konfiguration (Lints, `deny.toml`, `clippy.toml`), `docs/SPEC.md` §3.1, die Erasure-Spezifikation, `ENTSCHEIDUNGEN.md` und die Aufrufer in `contextra-store` und `contextra-mcp`.

**Was ich nicht tun konnte.** In der Sandbox ist keine Rust-Toolchain verfügbar. Es wurden **weder gebaut noch Tests, Clippy, `cargo deny`, Fuzzing oder Mutationstests ausgeführt**. Alle Befunde stammen aus statischer Code-Lektüre.

**Nur teilweise oder gar nicht gelesen:** `deletion_proof/verifier.rs`, `deletion_proof/creation.rs::issue` (V5-Ausstellung), `deletion_proof/types.rs` (nur die Strukturen), `kv_shredding.rs::encrypt_with_group/decrypt_with_group`, der Inhalt von `tests/`, `benches/` und `fuzz/` (nur Namen und Größen).

| Kennzeichen | Bedeutung |
|---|---|
| **[V]** | Am Quelltext belegt (Datei und Funktion genannt) |
| **[H]** | Hypothese, begründet, aber nicht belegt |
| **[A]** | Annahme, muss vor Umsetzung geprüft werden |

Für jeden kritischen und hohen Befund steht in Anhang C ein kleiner Reproduktionstest. Wer eine Toolchain hat, kann ihn in Minuten ausführen. **Bis dahin gelten die Befunde als „gelesen, nicht ausgeführt“.**

Schweregrade: **K** = kritisch (Sicherheits- oder Datenverlust-Garantie real gebrochen), **H** = hoch, **M** = mittel, **N** = niedrig.

---

## 1. Management-Zusammenfassung

Der Kern (`secret`, `aead`, `dek`, `erasure_root`) ist sauber gebaut: kleine Funktionen, panikfreie Parser, Zeroize-Wrapper und Testvektoren. Das größere Problem sind **Vertragsbrüche zwischen Dokumentation, Invarianten und Code** sowie mehrere **Fail-open-Stellen** an Sicherheitsgrenzen. 23 Befunde (2 K, 8 H, 11 M, 2 N) und 20 Widersprüche sind erfasst. Die wichtigsten:

1. **F-01 (K):** Nach `KeyManager::emergency_wipe()` bleibt der Manager benutzbar und verschlüsselt anschließend mit einem **Null-Schlüssel**.
2. **F-04 (K):** Das `RevocationLog` behandelt eine **leere Datei als „keine Widerrufe“** und erkennt kein Zurückspielen eines älteren, gültigen Stands. Beides hebt Crypto-Shredding auf.
3. **F-14 (H):** `verify_chain_with_anchor` prüft eine Anker-Signatur **gar nicht**, wenn kein Schlüssel übergeben wird, und liefert trotzdem `Ok(true)`.
4. **F-15 (H):** Die V5-Signatur der Löschnachweise deckt `graph_repair`, `wal_chain_receipt` und `audit_chain_position` **nicht** ab. Diese Felder sind manipulierbar, ohne dass die Signatur bricht.
5. **F-07 (H):** Produktiv nutzt der Store den **ungedehnten HKDF-Pfad** (`try_new`). Der Argon2id-Pfad hat in Store und MCP keinen Aufrufer. `KdfHeader::from_bytes` erzwingt keine Parameter-Untergrenzen und keine Obergrenzen.
6. **F-17 (H):** `default = ["legacy-erasure", "test-utils"]`. `test-utils` ist standardmäßig an und exponiert `inspect_key_bytes_for_test()` sowie `KdfParams::new_for_test()` in der öffentlichen API.
7. **F-02 (M):** Die Behauptung „(Schlüssel, Nonce)-Kollisionen sind unmöglich“ ist falsch. Der 4-Byte-Zufallspräfix plus Zähler ab 1 ist **nicht neustartfest**. Dank AES-GCM-SIV ist der Schaden begrenzt (Gleichheitsleck), die Invariante ist trotzdem verletzt.

**Gesamturteil:** „stable“ ist für den Ist-Zustand nicht gerechtfertigt. Die Hotfixes in WP-C0 sind klein und formatkompatibel. Die tieferen Änderungen (Schlüsselschema, Envelope, WAL-Kette, Proof v6) brauchen eine Migration (§8).

---

## 2. Ist-Zustand

### 2.1 Einordnung

| Quelle | Aussage zum Crate |
|---|---|
| `docs/SPEC.md` §3.1 | Ring 0/A, ca. 6,5k LOC, „AES-256-GCM-SIV, HMAC, KDF, `ErasureRoot`“, Obergrenze `ports, types`, Unsafe verboten |
| `README.md` | Ring 0/A, **„keine internen `contextra-*` Abhängigkeiten“**, Reifegrad `stable` |
| `capabilities.fragment.toml` | `may_depend_on = []`, `transitional = ["legacy-erasure", "contextra-types", "contextra-ports"]` |
| `Cargo.toml` | Abhängig von `contextra-types` und `contextra-ports`; `default = ["legacy-erasure","test-utils"]` |
| Erasure-Spezifikation E9 / SPEC E-32 | `KeyRegistry`, `RevocationLog`, `kv_shredding.rs` sollen **zurückgebaut und neu zugeschnitten** werden |

### 2.2 Modulinventar

| Modul | Zeilen | Inhalt | Feature | Produktiv genutzt von |
|---|---:|---|---|---|
| `secret.rs` | 144 | `SecretKey<N>`, `Secret<T>` (Zeroize, Redaction, kein Serialize) | – | intern |
| `dek.rs` | 153 | `UnitKey`, `Dek`, `derive_dek`, `wrap_dek/unwrap_dek` | – | intern |
| `aead.rs` | 190 | Record-Envelope v2 (AES-256-GCM-SIV) | – | [A] Store |
| `kdf.rs` | 329 | `KdfHeader` v1, `KdfParams`, Argon2id, `hkdf_expand`, `ledger_mac` | – | Store (`hkdf_expand`, `ledger_mac`) |
| `crypto.rs` | 705 | `KeyManager`: Passphrase→Schlüssel, `encrypt_auto_nonce`, `derive_file_key` | – | Store (WAL, SSTable), MCP (Sandbox) |
| `anti_tamper.rs` | 191 | `VolatileEncryptionKey`, `constant_time_compare`, `Blake3Chain` | – | intern |
| `wal_crypto.rs` | 1163 | `KmsProvider`, `LocalKeyManagerKms`, `EncryptedWal`, `WalHmac`, `IntegrityVerifier` (v2/v3) | – | Store (WAL) |
| `wal_completeness.rs` | 75 | Gleichheitsprüfung Tail-HMAC gegen High-Water-Mark | – | Store |
| `audit_chain.rs` | 430 | BLAKE3-Kette, Ed25519-Kopfsignatur, Anker, Commitments | teils `legacy-erasure` | [A] Store |
| `erasure_root.rs` | 74 | `ErasureRoot::derive` mit `ErasureLabel` | – | **kein Aufrufer** (Store ruft `hkdf_expand` direkt) |
| `kv_shredding.rs` | 613 | `KeyRegistry`, Gruppen-KEK, Record-DEK | `legacy-erasure` | nur `crates/contextra/tests` |
| `revocation_log.rs` | 531 | Signierter, verketteter Widerrufslog über `Vfs` | `legacy-erasure` | nur über `KeyRegistry` |
| `ed25519_proof.rs` | 244 | Schlüsselpaar, Sign/Verify v3, `SignatureVersion` | `legacy-erasure` | nur Tests |
| `deletion_proof/*` | 1447 | `DeletionProof` V1/V2/V3/V5, Ausstellung, Verifikation | `legacy-erasure` | nur `crates/contextra/tests` |

Zahlen aus `grep`: ca. 250 `#[test]`-Funktionen (ohne `proptest!`-Makros), 3 Fuzz-Targets, 2 Benches, Python-Kreuzimplementierung (`crypto_crossimpl_python.rs`), RFC-Vektoren (`rfc_vectors.rs`).

### 2.3 Abhängigkeiten und Build-Konfiguration

- Kryptographie: `aes-gcm-siv 0.11.1`, `hkdf 0.12.4`, `hmac`, `sha2`, `argon2 0.5.3` (ohne Default-Features), `ed25519-dalek 2.2.0`, `blake3`, `subtle 2.6.1`, `zeroize 1.9.0`.
- **In `src/` nicht referenziert:** `lru`, `regex`, `tracing` (in `tests/` ungeprüft). `serde_json` und `parking_lot` nur vereinzelt.
- `Cargo.lock` enthält `rand` 0.8.8 **und** 0.9.5.
- `bincode 1.3.3` dient auch zur Bildung **signierter** Bytes (Audit-Kette, Deletion-Proofs).
- `loom` steht in den dev-dependencies, **kein Test nutzt es**. Nebenläufigkeit wird nur mit `tokio::test`-Stresstests geprüft.
- Workspace-Lints: `unsafe_code = deny`, `unwrap_used`, `expect_used`, `panic`, **`indexing_slicing = deny`**.
- `.github/` enthält nur `erasure-gates.yml`. Ein Workflow, der `cargo test/clippy/deny` für dieses Crate ausführt, ist im Repository nicht vorhanden.

### 2.4 Schlüsselhierarchie im Ist-Zustand

```
Passphrase ──HKDF(salt)──────────────► KeyManager.key  (AES-Schlüssel UND HKDF-PRK)      [legacy, produktiv]
Passphrase ──Argon2id(KdfHeader)─────► KeyManager.key                                   [kein Aufrufer in Store/MCP]
KeyManager.key
  ├─ AES-256-GCM-SIV direkt            (encrypt_auto_nonce: Nonce = 4 B Zufall ‖ 8 B Zähler)
  ├─ Expand("contextra-file-key-v1:"‖len‖file_id) ─► Datei-KeyManager (neuer Zufallspräfix, Zähler ab 1)
  ├─ Expand("contextra-hmac-sha256-key")  ─► Integritätsschlüssel (WAL-HMAC)
  └─ Expand("deletion-proof")             ─► Löschnachweis-HMAC-Schlüssel
UnitKey ──Expand("ctx/dek/v2"‖SHA256(Salze)‖doc)──► Dek ──AES-GCM-SIV──► Record-Envelope v2
ErasureRoot ──Expand(Label‖context)──► Ledger-/Journal-/Vault-/Job-Schlüssel   [Store umgeht das]
```

### 2.5 Formate im Ist-Zustand

- **Record-Envelope v2:** `ver(1)=2 ‖ alg(1)=1 ‖ doc(16) ‖ nonce(12) ‖ ct ‖ tag(16)`. AAD = `"ctx/rec/v2" ‖ doc ‖ key_bytes`.
- **KDF-Header v1:** `"MFKD" ‖ ver=1 ‖ kdf_id=1 ‖ m(4) ‖ t(4) ‖ p(4) ‖ salt_len(4) ‖ salt`, unauthentifiziert.
- **WAL-HMAC v3:** `HMAC(k, "contextra-wal-v1" ‖ prev ‖ seq LE ‖ tx LE ‖ op ‖ len32 LE ‖ key ‖ len32 LE ‖ value)`. v2 ohne Längenpräfixe, gleiche Domäne.
- **DeletionProof V5:** `bincode`-Serialisierung von Rust-Typen, konkateniert, ohne Domänen-Tag und ohne drei Felder (siehe F-15).

---

## 3. Widerspruchsregister

Ein Widerspruch ist eine Stelle, an der zwei Quellen (README, Rustdoc, SPEC, Code, Konfiguration) nicht zusammenpassen. Die Auflösung steht im Soll (§5) und im Plan (§9).

| ID | Aussage A | Aussage B | Auflösung |
|---|---|---|---|
| W-01 | README: „keine internen `contextra-*` Abhängigkeiten“ | `Cargo.toml`: `contextra-types`, `contextra-ports`; Fragment: `may_depend_on = []`; SPEC: „ports, types“ | R-ARCH-2, R-ARCH-4 |
| W-02 | README Nicht-Ziel: keine „DSGVO-Löschketten“/Nachweiserstellung | `lib.rs` Hauptaufgaben 4+5 und Default-Feature `legacy-erasure` exportieren Deletion-Proofs und Shredding | R-ARCH-2, R-ARCH-3 |
| W-03 | INV-CRYPTO-ZEROIZE-1: „Alle Schlüsseltypen … deterministisch genullt“ | Stack-/Heap-Kopien bleiben stehen (F-08); `DerivedKey`, `SubKey`, `GroupKek` haben öffentliche Felder und Klone | R-MEM-1…3 |
| W-04 | INV-CRYPTO-CONSTANT-TIME-1: „ausnahmslos `ConstantTimeEq`“ | `verify_chain` und `RevocationLog` vergleichen Hashes mit `!=`; WAL-Prüfung nutzt `||` mit Short-Circuit | R-AUD-6, R-WAL-7 |
| W-05 | `lib.rs`-Kopf: „8-Byte-Zufallssuffix + 4-Byte-Präfix“ | `crypto.rs`: 4 B Zufallspräfix + 8 B Zähler; Modul-Doc: „Kollisionen unmöglich“; `lib.rs`-Doc: „deterministische Nonce“ | R-NON-1…3 |
| W-06 | `aead.rs`: „Version, Algorithmus, Doc-ID im AAD gebunden“ | Version und Algorithmus stehen **nicht** im AAD | R-AEAD-1 |
| W-07 | `aead.rs`: „einheitlicher Fehler, kein Orakel“ | Verschiedene Meldungen für Länge/Version/Algorithmus/Tag | R-AEAD-3 |
| W-08 | `wal_crypto.rs`-Kopf: „ChaCha20Poly1305 / AES-GCM-SIV“ | Nur AES-GCM-SIV implementiert | R-ARCH-4 |
| W-09 | `deletion_proof/chain.rs`: „Änderung, Löschung, Einfügung, Umordnung, Kürzung erkannt“ | Geprüft wird nur, dass Zeitstempel nicht fallen | R-SIG-4 |
| W-10 | `wal_completeness.rs`: „Validiert die Vollständigkeit über ein gesamtes Segment“ | Es werden nur zwei 32-Byte-Werte verglichen | R-WAL-4 |
| W-11 | `lib.rs`: `#[allow(deprecated)]` an den Legacy-Exports | Kein Legacy-Modul trägt `#[deprecated]` (nur `verify_and_update_v2`) | R-API-4 |
| W-12 | `kdf.rs`: AI-NOTE „KDF-MIGRATION [OPEN]“ verlangt `try_new_with_kdf` im Store | Store ruft `CryptoKey::try_new(&hex::encode(passphrase), &salt)` | R-KDF-4, WP-C4 |
| W-13 | README: Reifegrad `stable`, Klasse A „vollständig autark“ | Default-Features ziehen Legacy-Erasure und Test-Hooks; E-32 plant Rückbau | R-ARCH-3 |
| W-14 | INV-KEYPURPOSE-1: „HKDF-Domänentrennung zwingend“ | Fünf Labelstile: `contextra-…`, `ctx/…/vN`, `ctx-…-v1`, `deletion-proof`, `Contextra-v1-…`; zwei verschiedene Ableitungen für denselben Zweck | R-KEY-2, R-KEY-3 |
| W-15 | `lib.rs`: „Lock-free & I/O-free“ | `kv_shredding` nutzt `std::sync::RwLock`; `RevocationLog` schreibt über `Vfs`; `crypto.rs` nutzt Atomics und `OnceLock` | R-ARCH-1, R-CON-2 |
| W-16 | AGENTS.md: „LRU-Caching nur mit Zeroize der Einträge“ | `lru` ist Abhängigkeit, wird in `src/` nicht verwendet | R-ARCH-4 |
| W-17 | `mutants-guarantees.toml` referenziert `src/deletion_proof.rs` | Es existiert nur das Verzeichnis `src/deletion_proof/` | WP-C9 |
| W-18 | `error.rs`: „Nahtlose Integration in `ContextraError`“ | `From<CryptoError>` bildet `Storage(e)` auf `Crypto(String)` ab und verliert die Fehlerart | R-ERR-2 |
| W-19 | Magic-Bytes `"MFKD"` („Contextra Key Derivation“) | Namensschema sonst `ctx`/`contextra` | Formatname bleibt (eingefroren), in Anhang B vermerkt |
| W-20 | SPEC A-2: Schlüssel „ausschließlich über `ErasureRoot::derive()`“ | Store ruft `hkdf_expand(&prk, b"ctx-ledger-mac-v1", …)` und `b"ctx-erasure-log-v1"` direkt | R-KEY-2, WP-C2 |

---

## 4. Befundregister

Spalte „Prod“: Wird der betroffene Pfad in Produktionscode außerhalb von `contextra-crypto` genutzt? **ja** = in Store oder MCP gefunden, **Legacy** = nur Tests oder Feature `legacy-erasure`, **?** = nicht geprüft.

### 4.1 Kritisch

**F-01 – `emergency_wipe` lässt den `KeyManager` mit Null-Schlüssel weiterarbeiten** · K · [V] · Prod: ?
`crypto.rs`: `emergency_wipe` nullt die Schlüsselbytes, verwirft den Cipher-Cache und setzt den Zähler auf 0. `cipher()` baut den Cipher bei leerem Cache **lazy aus `self.key.as_bytes()`** neu, also aus lauter Nullen. `encrypt_auto_nonce` gelingt danach und liefert gültigen Chiffretext unter einem allgemein bekannten Schlüssel. Der Unit-Test prüft nur, dass die Bytes null sind. Auswirkung: Daten werden nach einem „Notfall-Wipe“ stillschweigend praktisch unverschlüsselt geschrieben. Soll: R-KEY-5 (terminaler Zustand `Wiped`).

**F-04 – `RevocationLog`: leere Datei gleich „keine Widerrufe“, kein Rollback-Schutz** · K · [V] · Prod: Legacy
`revocation_log.rs::open_or_create`: Existiert die Datei, ist ihr Inhalt aber leer (`!contents.is_empty()` ist false), entsteht ein leeres Log ohne Fehler. Ein Absturz mit abgeschnittener Datei oder ein Angreifer mit Schreibzugriff **hebt damit alle Widerrufe auf**. Zusätzlich ist ein älterer, in sich gültiger Stand (Präfix der Kette) nicht von einem aktuellen unterscheidbar, es gibt keinen externen Anker. Weitere Mängel: `append` serialisiert und schreibt bei jedem Eintrag das **gesamte Log** (O(n) pro Append, Klon der Vektoren) und hält dabei beide Schreib-Locks über die I/O; `verify` statt `verify_strict`. Soll: R-SHR-1…4.

### 4.2 Hoch

**F-05 – `KeyRegistry`: nicht neustartfest, Record-Shredding umgehbar, Payload-Relabeling** · H · [V] · Prod: Legacy
(a) KEK und DEKs entstehen zufällig (`OsRng`) und liegen nur im RAM (`groups`). Es gibt Getter für die gewrappten Schlüssel, **aber keine Rehydrierung**. Nach einem Neustart erzeugt `get_or_derive` einen **neuen** KEK, `decrypt_record` scheitert (`Group … missing`). Das ist Datenverlust, sobald jemand die Registry produktiv nutzt.
(b) `EncryptedRecordPayload` enthält `wrapped_dek` und `dek_nonce` selbst. `revoke_record` zerstört nur die RAM-Kopie. Solange die Payload-Kopie persistiert und der Gruppen-KEK existiert, ist der Datensatz entschlüsselbar. Der Registry-Check greift nur, wenn der Record-Eintrag im Speicher steht. **Per-Record-Shredding ist kryptographisch nicht wirksam**, nur Gruppen-Shredding (KEK-Vernichtung) ist es.
(c) `record_id` und `group_id` stehen unauthentifiziert im Payload und fließen in keine AAD. Ein Payload lässt sich unter anderer Record-ID „umetikettieren“.
(d) `std::sync::RwLock` mit schweigend verschluckten Lock-Fehlern (`if let Ok(..)`), siehe F-18.
Soll: R-SHR-5, R-SHR-6.

**F-07 – KDF: ungedehnter Legacy-Pfad produktiv, Header ohne Policy** · H · [V] · Prod: ja
(a) `KeyManager::try_new` = `HKDF(salt, passphrase)`, ohne Passwort-Dehnung. Der Store ruft genau das auf (`CryptoKey::try_new(&hex::encode(passphrase), &salt)`). `try_new_with_kdf` (Argon2id) hat in `contextra-store/src` und `contextra-mcp/src` keinen Aufrufer.
(b) `KdfHeader::from_bytes` baut `KdfParams` **direkt** und umgeht `KdfParams::new`, es gibt also keine Untergrenzen-Prüfung. Ein manipulierter Header kann `m_cost = 8` setzen (Downgrade).
(c) Es gibt **keine Obergrenzen**. `m_cost_kib` bis `u32::MAX` (ca. 4 TiB) ist ein Speicher-DoS, bevor irgendetwas authentifiziert wird.
(d) Der Header ist nicht authentifiziert, und es gibt keinen Key-Check-Wert.
(e) `KdfParams::new_for_test` ist über das Default-Feature `test-utils` öffentlich (F-17).
Soll: R-KDF-1…5.

**F-08 – Zeroize-Lücken (INV-CRYPTO-ZEROIZE-1 nicht erfüllt)** · H · [V] · Prod: ja
- Kopien von `Copy`-Arrays bleiben auf dem Stack: `key_raw` in `try_new/try_new_with_kdf`, `sub_key` in `derive_file_key`, `let key_raw = derived.0`, `out` in `derive_dek`, `secret_bytes` in `DeletionProofKeyPair::generate_with_rng`.
- `unwrap_dek`: entschlüsseltes `pt: Vec<u8>` wird nicht genullt. `decrypt_record`: `dek_bytes` (Vec) ebenfalls nicht.
- Öffentliche Rückgaben ohne Zeroize: `KeyManager::integrity_key()`, `derive_deletion_proof_key()`, `derive_deletion_proof_key_for_tenant()` liefern `[u8; 32]`. `decrypt_auto_nonce` und `EncryptedWal::decrypt_chunk` liefern `Vec<u8>`. `decrypt_chunk` kopiert den `Zeroizing`-Puffer mit `.to_vec()` in einen ungeschützten Vec.
- `KeyManager::export_dek()` und `KmsProvider::get_key()` geben den **Hauptschlüssel** heraus.
- Öffentliche Felder und `Clone` bei Schlüsseltypen (`SubKey`, `GroupKek`, `RecordDek`, `DerivedKey`, `UnitKey.0`, `Dek.0`).
- [A] Ob der `Aes256GcmSiv`-Cipher seinen Schlüsselplan beim Drop nullt, hängt am `zeroize`-Feature der AES-Crates. Die Lock-Datei zeigt `zeroize` als Abhängigkeit von `aes-gcm-siv`, die Aktivierung für `aes` ist zu prüfen.
Soll: R-MEM-1…5, R-KEY-4.

**F-11 – WAL-Integrität: kein Segment-/Start-Anker, geteilte Domäne, Downgrade-Primitive** · H · [V] · Prod: ja
- `IntegrityVerifier` startet immer mit `prev = 0` und akzeptiert den ersten Eintrag mit beliebigem `seq_no`. Es gibt keinen kryptographischen Bezug zu Segment-ID, Start-Sequenz oder Vorgänger-Segment. Das Ersetzen, Entfernen oder Wiedereinspielen **ganzer Segmente** mit intakter Kette wird nicht erkannt. Die Erkennung hängt vollständig am Manifest (F-12).
- `set_last_hmac` und `set_last_seq_no` erlauben dem Aufrufer, unauthentifizierten Zustand einzuschleusen. `skip_hmac_verify_legacy` setzt `last_hmac` auf die **ungeprüfte** `checksum` des Eintrags, ein Downgrade-Primitiv, falls die Wahl der Verifikationsvariante nicht ihrerseits authentifiziert ist.
- v2 und v3 benutzen **dieselbe** Domäne `"contextra-wal-v1"`; v2 hat keine Längenpräfixe (bekannt: `proptest_wal_hmac_v2_collision.rs`).
- `key.len() as u32` / `value.len() as u32` schneiden Längen ab; bei Eintragsgrößen über 4 GiB entstehen mehrdeutige Eingaben.
- Beim `TxEnd`-Eintrag geht nur das erste Wertbyte in den MAC, `key` und weitere Wertbytes sind unauthentifiziert formbar.
- Zwei Prüfungen (`checksum`, `prev_hmac`) laufen mit `||`, also mit Short-Circuit.
Soll: R-WAL-1…7.

**F-13 – `KmsProvider`: Rotation vernichtet den alten Schlüssel, Zustand nicht persistent, Schlüssel exportierbar** · H · [V] · Prod: ?
`LocalKeyManagerKms::rotate_key` ersetzt `self.key_manager` durch `derive_file_key("rotation-epoch-N")`. Der vorige Schlüssel ist weg, Chiffretexte tragen **keine Schlüsselversion**, mit dem Rotieren wird Altbestand unlesbar. `rotation_counter` startet nach einem Neustart bei 0, die Kette ist nicht reproduzierbar. Die Epochenschlüssel sind verkettet (Kompromittierung von Epoche n gibt alle späteren frei). `rotation_counter += 1` ist unter `overflow-checks = true` ein möglicher Panic. `get_key` und `export_dek` machen die Schnittstelle zu einem Schlüssel-Export statt zu einer KMS-Abstraktion; `wrap_key` verschlüsselt beliebige Daten. `wrap_key(non-empty id)` ruft pro Aufruf `derive_file_key` auf, damit steht der Zähler immer bei 1 (F-02). Soll: R-KEY-6, R-WAL-6.

**F-14 – `AuditChain`: Fail-open-Verifikation, Wire-Format von `bincode`, offene Mutation** · H · [V] · Prod: [A]
- `verify_chain_with_anchor`: Trägt der Anker eine Signatur, aber `verifying_key` ist `None`, wird die Signatur **übersprungen** und das Ergebnis hängt nur an der Kette. Ein unsignierter Anker ist beliebig fälschbar. Der Rückgabetyp `Result<bool>` lädt dazu ein, `Ok(false)` zu übersehen.
- Kopfsignatur über `chain_index ‖ head_hash` ohne Domänen-Tag, ohne Chain-ID. Wird derselbe Ed25519-Schlüssel für Deletion-Proofs oder Widerrufslog benutzt, sind Kreuz-Protokoll-Signaturen möglich [H].
- `DataClass` geht über `bincode::serialize` in den Eintragshash, das ist der u32-Variantenindex. Umordnen oder Einfügen einer Variante ändert alle Hashes.
- `AuditChain` leitet `Deserialize` ab. `entries` ist `pub`, `head_hash` privat, eine deserialisierte Kette ist unverifiziert und mutierbar.
- Commitment `BLAKE3(salt ‖ attr)` ohne Domäne und Längenpräfix: Salt/Attribut-Grenze mehrdeutig.
- `self.entries[last_idx]` und `self.entries[anchor_idx]` sind Indexzugriffe trotz `indexing_slicing = deny`.
Soll: R-AUD-1…6.

**F-15 – Deletion-Proofs: unvollständig signierte Felder, `bincode` als Wire-Format, drei Verifikationspfade** · H · [V] · Prod: Legacy
- `construct_v5_payload` enthält **nicht** `graph_repair`, `wal_chain_receipt`, `audit_chain_position` (und nicht `integrity_warning`). Diese Felder sind frei änderbar, ohne dass die Signatur bricht.
- `construct_v3_payload` hat weder Version noch Domäne und lässt optionale Felder einfach weg; es trennt `wal_chain_receipt` (32 B) und `audit_chain_position` (8 B) nur über die Länge.
- Signierte Bytes entstehen aus `bincode::serialize` von Rust-Enums und -Structs. Das Wire-Format hängt an der Deklarationsreihenfolge der Typen. „Externe Verifikation durch Dritte“ (Modul-Kopf `ed25519_proof.rs`) ist so nur mit dem Rust-Quelltext reproduzierbar.
- `signature_version` hat `serde(default = 1)`. Fehlt das Feld, wird die **schwächste** Version angenommen.
- `verify`, `verify_external`, `DeletionProofVerifier::verify_standalone` sind drei Pfade [V für die ersten beiden, A für verifier.rs].
- `verify_proof_sequence` prüft nur Zeitstempel-Monotonie (W-09).
- Zwei Ableitungen für den Proof-Schlüssel mit verschiedenen Labels (`"deletion-proof"` in `crypto.rs`, `"Contextra-v1-DeletionProof-Key-Derivation"` in `key_derivation.rs`), die zweite gibt `contextra_types::Result` statt `CryptoError` zurück.
Soll: R-SIG-1…7.

**F-17 – Default-Features liefern Test-Hooks und Legacy-Erasure aus** · H · [V] · Prod: ja
`default = ["legacy-erasure","test-utils"]`. Mit `test-utils` sind `KeyManager::inspect_key_bytes_for_test() -> &[u8;32]`, `VolatileEncryptionKey::inspect_key_bytes_for_test` und `KdfParams::new_for_test` Teil der öffentlichen API jedes abhängigen Crates, das die Default-Features nutzt. Die vorhandene CI-Regel (`release-feature-boundary`, SPEC §3.2 Regel 2) behandelt `test-hooks`, `fault-injection`, `memory-only-storage` des Stores, nicht `contextra-crypto/test-utils`. Soll: R-ARCH-3.

### 4.3 Mittel

| ID | Befund | Ort | Soll |
|---|---|---|---|
| **F-02** | **Nonce-Schema nicht neustartfest.** 4-Byte-Zufallspräfix + Zähler ab 1 pro `KeyManager`-Instanz; `derive_file_key`/`try_new` erzeugen bei gleichem Schlüssel neue Instanzen mit neuem Präfix und Zähler 1. Bei N Instanzen mit demselben Schlüssel treten Präfix-Kollisionen nach ca. 2^16 Instanzen auf (Geburtstagsgrenze, 32 Bit). `LocalKeyManagerKms::wrap_key` leitet **pro Aufruf** einen neuen Dateischlüssel ab, Zähler also immer 1. Folge unter GCM-SIV: Gleichheitsleck bei identischem (Klartext, AAD), keine Schlüsselpreisgabe. **Eskaliert zu H**, falls der Cipher getauscht wird (die Doku nennt ChaCha20-Poly1305). | `crypto.rs`, `wal_crypto.rs` | R-NON-1…4 |
| **F-03** | **`seal_record` schluckt Fehler:** `seal_record_with_rng(...).unwrap_or_default()` liefert bei Fehler einen **leeren Vec**. Ein Aufrufer würde einen leeren Envelope persistieren. Eintrittswahrscheinlichkeit sehr gering (AES-GCM-SIV schlägt nur bei Überlänge fehl), Auswirkung Datenverlust. `pub use aead::*` exportiert die Funktion. | `aead.rs` | R-AEAD-4 |
| **F-06** | **Schlüsseltrennung:** `KeyManager.key` ist zugleich AES-Schlüssel und HKDF-PRK für Datei-, Integritäts- und Proof-Schlüssel. | `crypto.rs` | R-KEY-1 |
| **F-09** | **AEAD-Bindung:** Version und Algorithmus stehen nicht im AAD (W-06). `open_record` bekommt die Doc-ID **aus dem Envelope** statt vom Aufrufer, Austausch zwischen Dokumenten wird nur durch den Pro-Dokument-DEK verhindert. `encrypt_auto_nonce`/WAL-Chunks haben **gar keine AAD** (kein Bezug zu Datei, Position, Epoche): Umsortieren, Auslassen und Wiedereinspielen einzelner Chunks erkennt nur die darüberliegende HMAC-Kette. | `aead.rs`, `crypto.rs`, `wal_crypto.rs` | R-AEAD-1/2, R-WAL-6 |
| **F-10** | **`derive_dek`: `None` und `Some([0;32])` kollidieren** (`a.s` wird als 32 Nullbytes kodiert). Außerdem heißt der Mechanismus „Salt“, geht aber nur in `info` ein (kein HKDF-Extract). | `dek.rs` | R-KEY-3 |
| **F-12** | **`verify_wal_chain_completeness`:** reiner Gleichheitstest zweier Werte. Er unterscheidet nicht „WAL kürzer als Manifest“ (Kürzung) von „WAL länger“ (legitime Einträge nach dem Checkpoint). Ohne Kettenprüfung vom HWM bis zum Tail bleibt das Ergebnis mehrdeutig. | `wal_completeness.rs` | R-WAL-4 |
| **F-16** | **`ErasureRoot::derive`:** `info = label ‖ context` ohne Längenpräfix (die vier Labels sind aktuell präfixfrei, das ist nicht strukturell garantiert). Store umgeht die API (W-20). | `erasure_root.rs`, Store | R-KEY-2/3 |
| **F-18** | **Nebenläufigkeit:** `std::sync::RwLock` mit Poisoning in `kv_shredding`, `parking_lot` in `revocation_log`. Fehler werden mit `if let Ok(..)` verschluckt (`with_revocation_log`, `revoke_record`, `encrypt_record`). I/O unter gehaltenen Locks (`RevocationLog::append`). Doppelte Widerrufe können doppelte Log-Einträge erzeugen. Keine Loom-Tests trotz `loom`-Dependency und `cfg(loom)` in den Lints. | `kv_shredding.rs`, `revocation_log.rs` | R-CON-1…5 |
| **F-19** | **Gates:** Kein Workflow für `cargo test/clippy/deny/fuzz/loom/mutants` im Repository. Fuzz-Crate und `mutants-guarantees.toml` laufen nur manuell; letzteres zeigt auf eine nicht mehr existierende Datei (W-17). | `.github/`, `mutants-guarantees.toml` | §10 |
| **F-20** | **Lint-Konformität unverifiziert [H]:** Workspace verbietet `indexing_slicing`; Produktionscode in `kdf.rs` (`&bytes[0..4]`, `bytes[4]`, …), `crypto.rs` (`nonce_bytes[0..4]`), `audit_chain.rs`, `deletion_proof/chain.rs` indexiert direkt. In `deletion_proof/verifier.rs` steht ein `unwrap()` im Produktionspfad (Fundstelle nur per grep, Kontext ungeprüft). Ob `#[allow]` an anderer Stelle greift, ist ohne Clippy-Lauf offen. | mehrere | WP-C0, §10 |
| **F-21** | **Ed25519 nicht strikt:** Alle Verifikationen nutzen `verify`, nicht `verify_strict` (Audit-Kopf, Widerrufslog, Deletion-Proofs). Schwache Schlüssel (kleine Ordnung) und nicht-kanonische Signaturen werden nicht abgelehnt. | `audit_chain.rs`, `revocation_log.rs`, `ed25519_proof.rs`, `verification.rs` | R-SIG-1 |

### 4.4 Niedrig

| ID | Befund | Soll |
|---|---|---|
| **F-22** | **Fehlermodell:** `CryptoError` besteht großteils aus `String`-Varianten (`Aead(String)`, `Crypto(String)` …) und ist nicht maschinenlesbar. `From<CryptoError> for ContextraError` verliert `Storage(e)` (W-18). Fehlerpfade geben teils Details wie `{e}` aus. | R-ERR-1/2 |
| **F-23** | **Abhängigkeitshygiene:** `lru`, `regex`, `tracing` in `src/` ungenutzt; zwei `rand`-Hauptversionen in der Lock-Datei; `tokio` taucht in `deny.toml` als Übergangs-Wrapper für dieses Crate auf (TRANSITION E29, bis 2027-04-30), obwohl es nur in Unit-Tests (`#[tokio::test]`) vorkommt [A]. | WP-C1 |

### 4.5 Was gut ist (bewusst erhalten)

- `SecretKey` implementiert `Debug/Display` redaktiert, `Serialize` schlägt hart fehl, Gleichheit läuft über `ConstantTimeEq`.
- `KdfHeader::from_bytes` ist total (keine Panics), prüft Magic, Version, Längen vor dem Slicing.
- `ErasureLabel` ist eingefroren und `#[non_exhaustive]`.
- `RevocationLog::append` persistiert **vor** dem Aktualisieren des RAM-Zustands (fail-closed-Richtung stimmt, nur die Durchführung hat Lücken).
- `verify_and_update` delegiert auf v3, nicht v2.
- RFC-Testvektoren, Python-Kreuzimplementierung, Proptests und drei Fuzz-Targets existieren.


---

## 5. Soll-Zustand

### 5.1 Ziele und Nicht-Ziele

**Ziele.** `contextra-crypto` ist ein *kleiner, überprüfbarer* Ring-0-Baustein, der
(1) Schlüssel ableitet und hält, (2) Daten authentifiziert verschlüsselt, (3) Integritätsketten und Signaturen prüft und (4) die kryptographischen **Bausteine** für Crypto-Erase liefert. Er ist deterministisch testbar, panikfrei, fail-closed und seine persistierten Formate sind unabhängig vom Rust-Quelltext spezifiziert.

**Nicht-Ziele.**
- Keine Dateisystem-, Netz-, Uhr- oder Umgebungs-I/O im Kern. Persistenz und Durability gehören `contextra-store` (§7).
- Keine rechtlichen Compliance-Aussagen (README-Nicht-Ziel bleibt).
- Kein Schutz gegen einen Angreifer mit Lesezugriff auf den laufenden Prozessspeicher, keine Hardware-Seitenkanäle, keine Post-Quanten-Primitive.
- Kein eigenes KMS. Externe KMS/HSM werden über einen Trait angebunden, der Schlüssel **nicht** herausgibt (R-KEY-6).
- Keine neuen kryptographischen Konstruktionen. Es werden nur geprüfte Primitive aus bestehenden Crates komponiert (AES-256-GCM-SIV, HKDF-SHA256, HMAC-SHA256, Argon2id, Ed25519, BLAKE3, SHA-256).

### 5.2 Invarianten (normativ, jede hat einen Test, siehe §6)

| ID | Invariante |
|---|---|
| **INV-CRYPTO-CONSTANT-TIME-1** *(präzisiert, ID bleibt)* | Vergleiche, deren Ergebnis von geheimen Werten oder von angreifer-gelieferten MAC-/Tag-/Signaturwerten abhängt, laufen mit `subtle::ConstantTimeEq` und ohne Short-Circuit. Öffentliche Hash-Kettenvergleiche dürfen `==` nutzen. *(Löst W-04.)* |
| **INV-CRYPTO-ZEROIZE-1** *(präzisiert)* | Jedes Geheimnis, das das Crate erzeugt, hält oder zurückgibt, liegt in einem Zeroize-Typ. Temporäre Puffer sind `Zeroizing`. Die dokumentierten Grenzen (Swap, Core-Dump, Compiler-Kopien in Registern) bleiben. *(W-03)* |
| **INV-CRYPTO-NOPANIC-1** | Kein `unwrap`, `expect`, direktes Indexieren, unchecked Arithmetik oder `panic!` in Produktionscode. Parser sind total. |
| **INV-CRYPTO-FAILCLOSED-1** | Fehlt für eine Verifikation eine Voraussetzung (Schlüssel, Anker, Version, Policy), ist das Ergebnis ein Fehler, nie ein Erfolg. Verifikations-APIs geben `Result<(), E>` oder `Result<Verified, E>` zurück, **nie** `Result<bool>`. |
| **INV-CRYPTO-NONCE-1** | Pro (Schlüssel, Epoche) werden höchstens 2^32 Nachrichten verschlüsselt. Nonces sind zufällige 96 Bit. Kollisionswahrscheinlichkeit ≤ 2^-33 je Schlüssel. Nonce-Wiederverwendung wird durch GCM-SIV abgemildert, ist aber nie ein Designmittel. |
| **INV-CRYPTO-DOMAIN-1** | Jede Ableitung, jeder MAC, jede Signatur und jeder Hash hat eine eigene Domäne aus der Label-Registry (Anhang A). Variable Felder sind längenpräfixiert. |
| **INV-CRYPTO-BIND-1** | Jeder Chiffretext ist an einen vom **Aufrufer** gelieferten Kontext gebunden (Zweck, Objekt, Position, Epoche). |
| **INV-CRYPTO-MONOTONE-1** | Ein Widerruf ist monoton: Einmal widerrufen bleibt widerrufen. Ein Zurückspielen eines älteren Standes wird über einen externen Anker erkannt. |
| **INV-CRYPTO-WIRE-1** | Jedes persistierte oder signierte Format hat Versionsfeld, Golden-Bytes, eine von Rust unabhängige Beschreibung (Anhang B) und einen Reader für Version N-1. |
| **INV-CRYPTO-PURE-1** | Der Kern hat keine I/O, keine Uhr, keine Umgebungsvariablen. Zufall kommt nur aus dem Modul `rng`. *(ADR-098)* |
| **INV-CRYPTO-NOINVENT-1** | Neue kryptographische Konstruktionen erfordern eine ADR und externe Review. |

### 5.3 Bedrohungsmodell

| # | Angreifer / Ereignis | Schutzziel | Mechanismus | Restrisiko / Grenze |
|---|---|---|---|---|
| A1 | Liest Dateien offline | Vertraulichkeit | AES-256-GCM-SIV, Schlüsselhierarchie | Metadatenlängen sichtbar |
| A2 | Schreibt Dateien offline, ohne Schlüssel | Integrität | AEAD-Kontextbindung, WAL-Kette v4, signierter Anker | – |
| A3 | Spielt ältere gültige Dateien oder Segmente zurück | Aktualität | Segment-Genesis (R-WAL-2), externer Anker (R-SHR-3, R-AUD-3) | Anker muss unabhängig vom manipulierten Medium liegen |
| A4 | Liest Speicher nach Prozessende (Swap, Core-Dump, Cold-Boot) | Schlüsselvertraulichkeit | Zeroize-on-Drop, `Wiped`-Zustand | Kein mlock im Crate (D-3) |
| A5 | Stiehlt Verzeichnis, rät Passphrase | Passphrase-Härte | Argon2id mit Policy, KCV statt Entschlüsselungsversuch | Schwache Passphrase bleibt schwach |
| A6 | Manipuliert Header oder Metadaten | DoS- und Downgrade-Schutz | Policy-Ober-/Untergrenzen *vor* Argon2, KCV-Authentifizierung | – |
| A7 | Misst Zeit bei Verifikation | Seitenkanal | `ct_eq`, einheitliche Fehler | Mikroarchitektur nicht abgedeckt |
| A8 | Erzwingt Weiterbetrieb nach Notfall-Wipe | Fail-closed | Terminaler Zustand `Wiped` (R-KEY-5) | – |
| A9 | Will Unwiederherstellbarkeit nach Löschung | Crypto-Erase | KEK-/DEK-Vernichtung, monotoner Widerruf, Vault (R-SHR) | Nur zusammen mit Medienebene (E10) als „unwiederherstellbar“ ausweisbar |
| A10 | Operator mit Zugriff auf laufenden Prozess | – | **nicht im Modell** | Außerhalb des Scopes |

### 5.4 Architektur

Die Schichtung ist verbindlich, Dateinamen sind ein Vorschlag.

```
contextra-crypto/src/
  lib.rs        explizite Re-Exports (kein pub use x::*)
  error.rs      typisierter CryptoError (R-ERR)
  rng.rs        CryptoRng-Trait, OsRng-Adapter; deterministischer Test-RNG nur mit test-utils
  mem.rs        SecretKey<N>, Secret<T>, Zeroizing-Helfer
  label.rs      Label-Registry + Info-Builder (R-KEY-2/3)
  kdf.rs        Argon2id, KdfHeader v1(read)/v2, KdfPolicy, HKDF
  keys.rs       MasterKey, RootPrk, KeyScheme, KeyRing, KeyManager (Fassade), Zustand Wiped
  aead.rs       Envelope v2(read)/v3, AeadContext, NonceBudget
  wal.rs        Integrität v3(read)/v4, Chunk-Verschlüsselung, Segment-Status
  audit.rs      Kette v1(read)/v2, Anker
  sig.rs        kanonisches TLV (CTXENC1), Ed25519 strict, SignKeyPurpose
  erasure/      [Feature legacy-erasure, später erasure-v2] vault, revocation (rein), proof v1..v6
```

**Abhängigkeiten.** Der Kern nutzt höchstens `contextra-types`. `contextra-ports` (`Clock`, `Vfs`) nur hinter `legacy-erasure`/`erasure-v2` und nur, solange dort noch I/O liegt (R-SHR-1 entfernt `Vfs` aus dem Crate). Das deckt sich mit SPEC §3.1 („ports, types“) und löst W-01.

**Features.** `default = []`. `legacy-erasure` (opt-in, Store und Engine aktivieren explizit bis E-32 abgeschlossen ist), `test-utils` (nie transitiv in Release), `key-export` (nur für Migration), `legacy-passphrase-hkdf`, `legacy-wal`, `legacy-proof-hmac`, `cloud-egress-guard` (bestehend).

### 5.5 Normative Anforderungen

Schlüsselwörter **MUSS**, **DARF NICHT**, **SOLL** nach RFC 2119. Die Spalte „Behebt“ verweist auf Befunde (F), Widersprüche (W) und Bedrohungen (A). „Nachweis“ verweist auf Tests (§6).

#### Architektur und Qualität (ARCH)

| ID | Anforderung | Behebt | Nachweis |
|---|---|---|---|
| R-ARCH-1 | Der Kern ist synchron, I/O-frei und ohne Uhr, Umgebung und Netz (INV-CRYPTO-PURE-1). Zufall nur über `rng.rs`. `tokio` ist keine normale Dependency. Bis zum Rückbau von RevocationLog-I/O gilt dies für alle Module außer `erasure/`. | W-15, F-23 | Gate `crypto-purity`, T-ARCH-1 |
| R-ARCH-2 | Modulschichtung gemäß §5.4. `contextra-ports` nur hinter Erasure-Features. | W-01, W-02 | `cargo tree`-Gate |
| R-ARCH-3 | `default = []`. `test-utils` DARF NICHT im Release-Abhängigkeitsbaum erscheinen. CI-Gate `release-feature-boundary` wird um `contextra-crypto/test-utils` erweitert. `inspect_key_bytes_for_test` und `new_for_test` existieren nur unter `cfg(any(test, feature = "test-utils"))`. | F-17, W-13 | T-ARCH-2 |
| R-ARCH-4 | README, `lib.rs`-Doc, `capabilities.fragment.toml` und SPEC §3.1 werden aus **einer** Quelle abgeleitet. Das Gate `doc-truth` prüft Abhängigkeitsliste, Feature-Liste, Algorithmenliste (kein ChaCha20 solange nicht implementiert) und dass jede INV-ID mindestens einen Test hat. Ungenutzte Abhängigkeiten (`lru`, `regex`, `tracing`) werden entfernt. | W-01, W-08, W-16, F-23 | Gate `doc-truth`, `cargo udeps` |

#### Schlüsselhierarchie (KEY)

| ID | Anforderung | Behebt | Nachweis |
|---|---|---|---|
| R-KEY-1 | **Schlüsselschema v2:** `MasterKey` (aus Argon2id oder extern) wird nie direkt als Cipher- oder MAC-Schlüssel benutzt. `RootPrk = Expand(MasterKey, Info(P_ROOT))`. Alle Unterschlüssel (`enc`, `mac`, `file/<id>`, `epoch/<n>`, `kcv`) entstehen aus `RootPrk`. Das Schema v1 bleibt als `KeyScheme::V1Compat` (eingefrorene Labels) nur zum Lesen und Migrieren. | F-06 | T-KEY-5 |
| R-KEY-2 | Die **Label-Registry** (Anhang A) ist die einzige Quelle für Labels. Labels sind unveränderlich. Format neuer Labels: `ctx/<zweck>/v<N>`. Der Store ruft `ErasureRoot::derive` statt `hkdf_expand` mit Literalen. | W-14, W-20, F-16 | T-KEY-2, T-KEY-3 |
| R-KEY-3 | **Info-Kodierung** für HKDF/MAC: `info = u8(1) ‖ lp16(label) ‖ { lp32(feld) }*`, mit `lp16/lp32` = Big-Endian-Längenpräfix. Optionale Felder werden als `0x00` (fehlt) oder `0x01 ‖ lp32(wert)` kodiert. Freie Konkatenation ist verboten. | F-10, F-16 | T-KEY-3, T-KEY-4 |
| R-KEY-4 | Öffentliche Signaturen geben Schlüsselmaterial nur als `SecretKey<N>` oder `Zeroizing<..>` zurück. `export_dek`/`get_key` existieren nur hinter Feature `key-export`. | F-08, W-03 | T-MEM-1 |
| R-KEY-5 | `KeyManager::emergency_wipe` setzt den Manager in den **terminalen Zustand `Wiped`**. Jede Operation (`encrypt`, `decrypt`, `derive_*`, `integrity_key`, Cipher-Aufbau) liefert `CryptoError::KeyWiped`. `Drop` nach Wipe ist idempotent. Zusätzlich gibt es einen `KillSwitch` (`Arc<AtomicBool>`), den jede Operation vorab prüft (Cross-Thread-Wipe). | F-01, A8 | T-KEY-1, T-CON-1 |
| R-KEY-6 | **Epochen und KMS:** `KeyRing` leitet Epochenschlüssel **unabhängig** ab (`K_e = Expand(RootPrk, Info(P_EPOCH, u32 e))`, nicht verkettet). Chiffretexte tragen die Epoche (R-AEAD-1). Der Aufrufer persistiert `current_epoch`. `retire(e)` verbietet die Ableitung (der persistente Vermerk ist Sache des Stores, siehe R-SHR-3/4). Das KMS-Trait arbeitet mit Operationen (`seal`, `open`, `mac`) statt mit Schlüsselherausgabe. | F-13 | T-KEY-6 |

#### Nonces (NON)

| ID | Anforderung | Behebt | Nachweis |
|---|---|---|---|
| R-NON-1 | Alle Schlüssel, die einen Neustart überleben (deterministisch abgeleitet), nutzen **zufällige 96-Bit-Nonces** aus dem `CryptoRng`. Das Präfix-plus-Zähler-Schema entfällt. | F-02, W-05 | T-NON-1 |
| R-NON-2 | Jede Schlüsselinstanz führt einen `NonceBudget`: `fetch_add(1, Relaxed)` und Prüfung des **zurückgegebenen** Werts; ab 2^32 liefert die Operation `NonceBudgetExhausted`. Strukturell wird das Budget über Schlüssel pro Datei/Segment/Epoche begrenzt (Store-Vertrag: höchstens 2^24 Chunks je `file_id`). | F-02 | T-NON-2, T-CON-2 |
| R-NON-3 | Dokumentation und Rustdoc DÜRFEN NICHT „unmöglich“ behaupten. Formulierung: „Kollisionswahrscheinlichkeit ≤ 2^-33 je Schlüssel bei ≤ 2^32 Nachrichten; GCM-SIV mildert Wiederverwendung auf ein Gleichheitsleck ab.“ | W-05 | `doc-truth` |
| R-NON-4 | Das Setzen einer expliziten Nonce (`seal_with_nonce`) existiert nur für Known-Answer-Tests (`cfg(any(test, feature = "test-utils"))`). Das README-Beispiel wird auf die Produktions-API umgestellt. | F-02 | T-AEAD-1 |

#### AEAD (AEAD)

| ID | Anforderung | Behebt | Nachweis |
|---|---|---|---|
| R-AEAD-1 | **Envelope v3** (Anhang B): `ver ‖ alg ‖ epoch(4) ‖ nonce(12) ‖ ct ‖ tag`. AAD = `Info(P_AEAD_AAD) ‖ ver ‖ alg ‖ epoch ‖ lp32(context)`. `context` ist ein typisierter, kanonisch kodierter `AeadContext { zweck, doc, file, seq }`. | W-06, F-09 | T-AEAD-3 |
| R-AEAD-2 | `open` verlangt den **erwarteten** Kontext vom Aufrufer. Die Doc-ID im Envelope (falls vorhanden) ist nur ein Hinweis und geht nicht in die Entscheidung ein. | F-09 | T-AEAD-3 |
| R-AEAD-3 | Jede Format-, Kontext- oder Tag-Verletzung beim `open` ergibt denselben Fehler `Authentication`. Nur eine unbekannte Version oder ein unbekannter Algorithmus ergibt `UnsupportedVersion` (öffentliche Information). | W-07 | T-AEAD-2 |
| R-AEAD-4 | `seal` ist fallibel (`Result<Vec<u8>>`). Keine Funktion darf Fehler zu leeren oder Standardwerten verschlucken (`unwrap_or_default` auf Krypto-Ergebnissen ist verboten, Gate per `grep`). `seal_record` (Convenience ohne Result) wird entfernt. | F-03 | T-AEAD-4 |
| R-AEAD-5 | Größenlimit: `MAX_PLAINTEXT = 1 GiB` je Envelope (konservativ gegenüber dem GCM-SIV-Limit von 2^36 Byte). Prüfung vor der Verschlüsselung: `InvalidLength`. | F-03 | T-AEAD-6 |
| R-AEAD-6 | v2-Envelopes bleiben lesbar (`open_v2_compat`, Ergebnis markiert `legacy = true`). Geschrieben wird v3 erst nach Cutover (§8). | Migration | T-AEAD-5 |
| R-AEAD-7 | Cipher-Instanzen werden einmal je Schlüssel gebaut und im Schlüsselhandle gehalten. Gate: `cargo tree -e features -i aes` zeigt das `zeroize`-Feature. [A] | F-08 | T-MEM-3 |

#### KDF (KDF)

| ID | Anforderung | Behebt | Nachweis |
|---|---|---|---|
| R-KDF-1 | **Header v2** (Anhang B): `"MFKD" ‖ ver=2 ‖ kdf_id ‖ argon2_ver(0x13) ‖ m ‖ t ‖ p ‖ salt_len ‖ salt ‖ kcv(32)`. `kcv = HMAC-SHA256(Expand(MasterKey, Info(P_KCV)), header_ohne_kcv)`. Das authentifiziert den Header und prüft die Passphrase, ohne einen Entschlüsselungsversuch zu brauchen. | F-07 | T-KDF-2 |
| R-KDF-2 | `KdfPolicy { min, max }` wird **immer** in `from_bytes` und bei jeder Ableitung geprüft, und zwar **vor** dem Argon2-Lauf. Untergrenzen: m ≥ 19 456 KiB, t ≥ 2, p ≥ 1 (OWASP). Standard-Obergrenzen: m ≤ 1 048 576 KiB, t ≤ 10, p ≤ 16, Salt 16…64 Byte. Konstruktion außerhalb der Policy nur mit `test-utils`. | F-07, F-17 | T-KDF-1 |
| R-KDF-3 | Header v1 (ohne KCV) wird read-only akzeptiert, wenn die Policy erfüllt ist. Der Store erzeugt danach einen v2-Header (§8). | F-07 | T-KDF-4 |
| R-KDF-4 | `KeyManager::try_new` (HKDF aus Passphrase) wird `#[deprecated]` und liegt hinter `legacy-passphrase-hkdf`. Für bereits hochentropische Schlüssel gibt es `KeyManager::from_master(SecretKey<32>)`. Der Store migriert auf Argon2id (WP-C4). | F-07, W-12 | T-KDF-5 |
| R-KDF-5 | Passphrasen werden als `&[u8]` oder `SecretString` (Zeroizing) übergeben. Die Unicode-Normalisierung ist **Aufruferpflicht** und dokumentiert (Entscheidung D-2). | F-07 | Doku |

#### Speicherhygiene (MEM)

| ID | Anforderung | Behebt | Nachweis |
|---|---|---|---|
| R-MEM-1 | `SecretKey<N>` ist weder `Copy` noch `Clone`. Explizites `duplicate()`. Konstruktoren `from_fn(\|buf\| …)` und `from_zeroizing(Zeroizing<[u8;N]>)` verhindern Stack-Kopien. Felder sind privat. Gleichheit nur über `ConstantTimeEq`. | F-08, W-03 | T-MEM-1 (trybuild) |
| R-MEM-2 | Jeder temporäre Schlüsselpuffer (HKDF-Ausgabe, Argon2-Ausgabe, entpackte DEK, Signatur-Seed) ist `Zeroizing`. Gate `secret-flow`: grep nach `[0u8; 32]` und `[0u8; N]` in `src/` ohne `Zeroizing`/`SecretKey` in derselben Anweisung, mit Baseline, die nur sinken darf. | F-08 | T-MEM-2 |
| R-MEM-3 | Entschlüsselte Klartexte sind `Zeroizing<Vec<u8>>` (`decrypt_chunk`, `decrypt_auto_nonce`, `unwrap_dek`). Kein `.to_vec()` auf einem `Zeroizing`-Puffer. | F-08 | T-MEM-2 |
| R-MEM-4 | `Debug` und `Display` zeigen nie Inhalt. `Serialize` schlägt fehl. `Deserialize` wird für Geheimnisse nicht implementiert. | W-03 | bestehende Tests |
| R-MEM-5 | `mlock`, `MADV_DONTDUMP` und Ähnliches liegen **außerhalb** des Crates (`contextra-sys`, optionaler Port `SecretPages`, D-3). Das Crate verspricht nur Zeroize-on-Drop nach bestem Bemühen und dokumentiert die Grenzen. | A4 | Doku |

#### WAL-Integrität (WAL)

| ID | Anforderung | Behebt | Nachweis |
|---|---|---|---|
| R-WAL-1 | **Kette v4:** `MAC = HMAC(k_mac, Info(P_WAL_ENTRY) ‖ prev(32) ‖ seq(u64 BE) ‖ tx(u64 BE) ‖ op(u8) ‖ lp64(key) ‖ lp64(value))`. Für `TxEnd` muss `value` genau 1 Byte (`0`/`1`) lang und `key` leer sein, sonst Fehler. Eigene Domäne, getrennt von v2/v3. | F-11 | T-WAL-3 |
| R-WAL-2 | **Segment-Genesis:** `genesis = HMAC(k_mac, Info(P_WAL_GENESIS) ‖ segment_id ‖ start_seq ‖ prev_segment_tail)`. Der Verifier startet mit `expect_start(segment_id, start_seq, prev_tail)`. Es gibt keinen Start „irgendwo“ mehr. Das Setzen von `last_hmac`/`last_seq` von außen ist nur über einen verifizierten `ResumeToken` möglich. | F-11, A3 | T-WAL-1, T-WAL-2 |
| R-WAL-3 | Längenfelder werden geprüft (`len ≤ u32::MAX` bzw. u64), nie mit `as` abgeschnitten. | F-11 | T-WAL-5 |
| R-WAL-4 | `verify_segment(tail, hwm, seq) → SegmentStatus::{Exact, Behind{missing}, Ahead{extra}}`. `Behind` ⇒ `WalTruncationDetected`. `Ahead` ist nur gültig, wenn die Kette vom HWM bis zum Tail verifiziert wurde. Der Rustdoc-Text „gesamtes Segment“ entfällt bzw. wird korrekt. | F-12, W-10 | T-WAL-6 |
| R-WAL-5 | `skip_hmac_verify_legacy` entfällt aus der Standard-API. Legacy-Replay nur hinter `legacy-wal` und nur mit einem `LegacyWalToken`, den allein der **authentifizierte** Versions-Header-Parser (Manifest-MAC) erzeugen kann. | F-11 | T-WAL-7 |
| R-WAL-6 | **Chunk-Verschlüsselung:** AAD = `Info(P_WAL_CHUNK) ‖ lp32(file_id) ‖ chunk_index(u64 BE) ‖ epoch(4)`. `encrypt_chunk(index, payload)` und `decrypt_chunk(index, data)`. Der erwartete Index kommt vom Aufrufer (Reihenfolge-, Auslassungs- und Replay-Erkennung auf Krypto-Ebene). | F-09, F-13 | T-WAL-4 |
| R-WAL-7 | MAC- und `prev`-Prüfung laufen ohne Short-Circuit (`Choice`-Kombination), ein einheitlicher Fehler. | F-11, W-04 | T-WAL-8 |

#### Audit-Kette (AUD)

| ID | Anforderung | Behebt | Nachweis |
|---|---|---|---|
| R-AUD-1 | Eintragshash mit `blake3::Hasher::new_derive_key("ctx/audit-entry/v2")`. Felder längenpräfixiert. `DataClass` über eine **feste `wire_tag()`-Tabelle** (Anhang B), nicht über `bincode`. Genesis-`prev = H(chain_id)`. | F-14 | T-AUD-2 |
| R-AUD-2 | `AuditChain.entries` ist privat. `Deserialize` nur über `TryFrom<Raw>` mit vollständiger Verifikation. Mutation nur über `append`. | F-14 | T-AUD-3 |
| R-AUD-3 | Verifikation liefert `Result<(), AuditError>`. Die Anker-Policy ist explizit: `AnchorPolicy::{HashOnly, Signed(VerifyingKey)}`. Ein Anker mit Signatur ohne Schlüssel ist ein Fehler, kein Erfolg. | F-14, INV-FAILCLOSED | T-AUD-1 |
| R-AUD-4 | Kopfsignatur über `Info(P_AUDIT_HEAD) ‖ chain_id ‖ index ‖ head`, mit `verify_strict`. Der Audit-Signaturschlüssel ist ein eigener `SignKeyPurpose::AuditHead` und DARF NICHT mit dem Deletion-Proof-Schlüssel identisch sein. | F-14, F-21 | T-AUD-5 |
| R-AUD-5 | Commitment = `blake3::Hasher::new_derive_key("ctx/audit-commitment/v1") ‖ lp32(salt) ‖ lp32(attr)`. Salt ≥ 16 Byte, sonst Fehler. | F-14 | T-AUD-4 |
| R-AUD-6 | Hash-Vergleiche öffentlicher Kettenwerte dürfen `==` nutzen. Die Invariante INV-CRYPTO-CONSTANT-TIME-1 ist entsprechend präzisiert (§5.2). | W-04 | `doc-truth` |

#### Signaturen und Beweise (SIG)

| ID | Anforderung | Behebt | Nachweis |
|---|---|---|---|
| R-SIG-1 | Alle Ed25519-Verifikationen nutzen `verify_strict`. Öffentliche Schlüssel mit kleiner Ordnung (`is_weak()`) werden abgelehnt. | F-21 | T-SIG-1 |
| R-SIG-2 | Jede Signatur-Payload beginnt mit einer Domäne aus der Registry (`P_SIG_REVOCATION`, `P_AUDIT_HEAD`, `P_SIG_PROOF`). Je Zweck ein eigener Schlüssel (`SignKeyPurpose`). | F-14, F-15 | T-SIG-4 |
| R-SIG-3 | Signierte Bytes entstehen aus dem **kanonischen TLV-Format CTXENC1** (Anhang B), nie aus `bincode` oder `serde`. | F-14, F-15 | T-SIG-3 |
| R-SIG-4 | **Proof v6** signiert **alle** Felder (inkl. `graph_repair`, `wal_chain_receipt`, `audit_chain_position`, `custody`, `measurements`, `uncovered_layers`, `prev_proof_hash`). `verify_proof_sequence` prüft die Hashverkettung über `prev_proof_hash`; Zeitstempel sind nur Plausibilität. v1…v5 bleiben verifizierbar, das Ergebnis weist `unauthenticated_fields` aus (v5: die drei fehlenden Felder). | F-15, W-09 | T-SIG-2, T-SIG-3 |
| R-SIG-5 | **Ein** Verifikationspfad: `Verifier::verify(&DeletionProof) -> Result<VerifiedProof, VerifyError>`. `verify`, `verify_external` und `verify_standalone` delegieren dorthin. | F-15 | T-SIG-5 |
| R-SIG-6 | Fehlendes `signature_version` ist ein Fehler. Der Serde-Default `1` existiert nur hinter `legacy-proof-hmac`. | F-15 | T-SIG-6 |
| R-SIG-7 | Signaturschlüssel liegen in einem Zeroize-Wrapper. Der Seed-Puffer ist `Zeroizing`. Schlüsselerzeugung über `CryptoRng`. Es gibt **eine** Ableitung des Proof-Schlüssels (die Registry-Variante). | F-08, F-15, W-14 | T-MEM-2 |

#### Crypto-Shredding und Widerruf (SHR), abgestimmt mit Erasure-Spec E9 und SPEC E-32

| ID | Anforderung | Behebt | Nachweis |
|---|---|---|---|
| R-SHR-1 | `RevocationLog` wird **rein**: Typ `RevocationState` (Append, Replay, Verify), **kein `Vfs` im Crate**. Records sind einzeln gerahmt (`len ‖ record ‖ sig`). Der Store hängt O(1) an und führt `fsync` aus, statt die ganze Datei neu zu schreiben. Zeitstempel kommen über den `Clock`-Port vom Aufrufer. | F-04, F-18 | T-SHR-3 |
| R-SHR-2 | `Absent` und `Empty/Corrupt` werden unterschieden. Eine leere oder abgeschnittene Datei ist `RevocationLogCorrupt`, außer der Store bestätigt die Erstanlage (kein Journal, kein Ledger vorhanden, Invariante I-7 der Erasure-Spec). | F-04 | T-SHR-1 |
| R-SHR-3 | **Rollback-Schutz:** `RevocationHead { seq, hash }` wird vom Store zusätzlich im Manifest und im Audit-Anker persistiert. `verify_against(anchor)` fordert `state.len > anchor.seq` und Hashgleichheit an `anchor.seq`. | F-04, A3 | T-SHR-2 |
| R-SHR-4 | **Reihenfolge-Vertrag (Store):** (1) Record anhängen + `fsync`, (2) Anker aktualisieren + `fsync`, (3) RAM-Zustand setzen + Zeroize, (4) Schlüsseldatei löschen + `sync_dir`. Ein Absturz nach (1) führt beim Replay zu `Revoked` (fail-closed). `is_revoked` ist monoton. | INV-MONOTONE-1 | T-SHR-4, CP-C1…C5 |
| R-SHR-5 | **DEK-Tresor:** `wrapped_dek` steht **nicht** im Payload. Der Payload trägt nur `dek_ref`. Per-Record-Shredding = Tresor-Eintrag vernichten. Der KEK-Wrap hat AAD (`group_id`, `record_id`, `epoch`). Der Datenblock hat AAD mit `record_id` und `group_id` (Relabel-Schutz). | F-05 | T-SHR-5 |
| R-SHR-6 | **Persistenz:** `KeyVault::load(wrapped)` rehydriert Schlüssel. `get` ist fail-closed (`KeyMissing`). `create` ist ein eigener Aufruf, der nur mit einem `KeyCreate`-Journalvermerk erlaubt ist. Es gibt kein stilles Neuerzeugen. | F-05 | T-SHR-6 |

#### Fehlermodell (ERR)

| ID | Anforderung | Behebt | Nachweis |
|---|---|---|---|
| R-ERR-1 | `CryptoError` ist typisiert und `#[non_exhaustive]`: `Authentication`, `InvalidLength{what, expected, actual}`, `UnsupportedVersion{what, found}`, `PolicyViolation(PolicyKind)`, `KeyWiped`, `KeyRevoked`, `KeyMissing`, `NonceBudgetExhausted`, `Integrity(IntegrityKind)`, `WalCorruption{offset, kind}`, `Kdf(KdfKind)`, `Internal(&'static str)`, `Storage(ContextraError)`. Keine freien Strings mit Eingabedaten. `Display` und `Debug` enthalten nie Schlüssel, Klartext oder Tags. | F-22 | T-ERR-2 |
| R-ERR-2 | `From<CryptoError> for ContextraError` erhält die Struktur: `Storage(e)` ↦ `e` unverändert, `Authentication`/`Integrity` ↦ `ContextraError::Crypto` mit stabilem Code, `WalCorruption` ↦ `WalCorruption`. Rundlauf-Test. | W-18, F-22 | T-ERR-1 |

#### Nebenläufigkeit (CON)

| ID | Anforderung | Behebt | Nachweis |
|---|---|---|---|
| R-CON-1 | Alle öffentlichen Typen dokumentieren `Send`/`Sync` und haben Compile-Zeit-Asserts. | F-18 | T-CON-3 |
| R-CON-2 | Locks sind `parking_lot` (kein Poisoning). Fehler werden nicht mit `if let Ok(..)` verschluckt. **Lockordnung:** `Vault.groups` → `RevocationState`, nie umgekehrt. Kein Lock über I/O, `await` oder fremde Callbacks. Kritische Abschnitte sind O(1) oder O(log n). | F-18, W-15 | T-CON-2, Review |
| R-CON-3 | Widerruf ist linearisierbar. Nach Rückkehr von `revoke()` sieht kein Leser den Schlüssel noch als aktiv (Loom-Modell). Doppelte Widerrufe sind idempotent (keine doppelten Records). | F-18 | T-CON-2 |
| R-CON-4 | Zähler: `fetch_add(1, Relaxed)` mit Budgetprüfung am Rückgabewert. Ein Überlauf ist unmöglich (u64 gegen Budget 2^32). Der heutige `fetch_update` mit `u64::MAX`-Sonderfall entfällt. | F-02 | T-CON-1 |
| R-CON-5 | `wipe` verlangt `&mut self` (exklusiver Zugriff). Der geteilte Notfallpfad läuft über den `KillSwitch` (R-KEY-5). | F-01 | T-CON-1 |

#### Durability, Formate und API

| ID | Anforderung | Behebt | Nachweis |
|---|---|---|---|
| R-DUR-1 | Das Crate selbst führt keine I/O aus. Die Durability-Verträge (R-SHR-4, R-WAL-4, R-NON-2) stehen in §7 und werden im Store per Crash-Test (CP-C1…C5) geprüft. | A3, A9 | CP-C1…C5 |
| R-DUR-2 | Jedes persistierte Format hat Version, Golden-Datei in `tests/golden/`, unabhängige Beschreibung (Anhang B) und einen Reader für N-1 (INV-CRYPTO-WIRE-1). | INV-WIRE-1 | T-WIRE-1 |
| R-API-1 | Kein Glob-Reexport. `pub use aead::*` wird durch eine explizite Liste ersetzt. | F-03 | `cargo public-api` |
| R-API-2 | `#[non_exhaustive]` auf öffentlichen Enums und Strukturen, die wachsen. `cargo-semver-checks` in CI. | – | Gate |
| R-API-3 | Sensible Konstruktoren und Test-Hooks nie in Default-Features (siehe R-ARCH-3). | F-17 | T-ARCH-2 |
| R-API-4 | Deprecation-Pfad: ein Release mit `#[deprecated]` und Migrationshinweis, danach Entfernung. `#[allow(deprecated)]` in `lib.rs` entfällt, sobald die Attribute stimmen. | W-11 | Gate |

---

## 6. Teststrategie

**Grundsatz:** Jede Invariante und jede Anforderung hat mindestens einen Test, der bei absichtlicher Verletzung **rot** wird (Mutationstest). Tests für Formate sind Golden-Bytes plus eine zweite, unabhängige Implementierung (Python-Kreuztest, existiert bereits).

### 6.1 Testmatrix

| Bereich | ID | Test | Art |
|---|---|---|---|
| Schlüssel | T-KEY-1 | `wiped_manager_rejects_all_operations` (encrypt, decrypt, derive, integrity) | Unit |
| | T-KEY-2 | `label_registry_frozen` gegen Golden-Datei; kein Label ist nach Kodierung Präfix eines anderen | Golden |
| | T-KEY-3 | `info_encoding_injective` | Proptest |
| | T-KEY-4 | `optional_field_none_differs_from_zero` (F-10) | Unit |
| | T-KEY-5 | Schlüsseltrennung: `enc ≠ mac ≠ file/x ≠ epoch/n`; KAT-Golden | Golden |
| | T-KEY-6 | Epochen unabhängig ableitbar; `retire` verbietet Ableitung; Rotation lässt alte Epoche lesbar | Unit |
| Nonce | T-NON-1 | 200 000 Instanzen, gleicher Schlüssel: Nonce-Eindeutigkeit hängt nicht am Zähler (Zufalls-Nonces) | Statistisch |
| | T-NON-2 | `budget_exhaustion_returns_error` (Test-Konstruktor setzt Zähler nahe 2^32) | Unit |
| AEAD | T-AEAD-1 | RFC-8452-KAT (bestehend `rfc_vectors.rs`, beibehalten) | KAT |
| | T-AEAD-2 | Jedes einzelne Byte des Envelopes umgedreht ⇒ `Authentication` | Exhaustiv |
| | T-AEAD-3 | Kontextaustausch (doc, file, seq, epoch) ⇒ `Authentication` | Proptest |
| | T-AEAD-4 | `seal` ohne `unwrap_or_default`; Fehlerinjektion liefert `Err`, nie leeren Vec | Unit |
| | T-AEAD-5 | Golden-Bytes v2 und v3, v2 lesbar | Golden |
| | T-AEAD-6 | Größenlimit | Unit |
| KDF | T-KDF-1 | Policy: `m = u32::MAX` wird **vor** Argon2 abgelehnt (Zeitlimit 50 ms); Untergrenzen | Unit |
| | T-KDF-2 | Header-Manipulation (jedes Byte) wird per KCV erkannt | Exhaustiv |
| | T-KDF-3 | RFC-9106-Argon2id-KAT (bestehend `kdf_argon2id.rs`, inhaltlich ungeprüft) | KAT |
| | T-KDF-4 | v1-Header read-only akzeptiert, v2 geschrieben | Golden |
| | T-KDF-5 | `try_new` nur mit Feature, `#[deprecated]` | Compile |
| Speicher | T-MEM-1 | `trybuild`: `SecretKey` ist `!Clone`, `!Copy`, nicht serialisierbar | Compile-fail |
| | T-MEM-2 | Gate `secret-flow` (Baseline nur sinkend) | Statisch |
| | T-MEM-3 | `cargo tree -e features -i aes` enthält `zeroize` | Gate |
| WAL | T-WAL-1 | Fremdes Segment (gültige Kette, falsche Genesis) wird abgelehnt | Unit |
| | T-WAL-2 | Entfernen/Einfügen eines ganzen Segments erkannt | Unit |
| | T-WAL-3 | v2, v3, v4: kein Eintrag verifiziert unter zwei Versionen (Domänentrennung) | Proptest |
| | T-WAL-4 | Chunk umsortiert, ausgelassen, wiedereingespielt ⇒ Fehler | Unit |
| | T-WAL-5 | `len > u32::MAX` ⇒ Fehler statt Abschneiden | Unit |
| | T-WAL-6 | `SegmentStatus::{Exact, Behind, Ahead}` | Unit |
| | T-WAL-7 | Legacy ohne Token nicht aufrufbar | Compile-fail |
| | T-WAL-8 | Beide Prüfungen werden immer ausgeführt | Unit |
| Audit | T-AUD-1 | Signierter Anker ohne Schlüssel ⇒ Fehler | Unit |
| | T-AUD-2 | `DataClass`-Tags eingefroren (Golden) | Golden |
| | T-AUD-3 | Manipulierte, deserialisierte Kette wird abgelehnt | Proptest |
| | T-AUD-4 | Commitment: unterschiedliche Salt/Attr-Splits ergeben verschiedene Werte | Proptest |
| | T-AUD-5 | Kopfsignatur nicht gegen Deletion-Proof-Schlüssel verifizierbar | Unit |
| Signaturen | T-SIG-1 | Wycheproof-Ed25519-Vektoren (strict), schwache Schlüssel | KAT |
| | T-SIG-2 | v5: `unauthenticated_fields` enthält die drei Felder | Unit |
| | T-SIG-3 | v6: **jedes** Feld einzeln mutiert ⇒ Verifikation scheitert (Reflexion über alle Felder) | Property |
| | T-SIG-4 | Signaturen sind nicht zweckübergreifend verwendbar | Unit |
| | T-SIG-5 | Alle Verifikationsaufrufe liefern identische Ergebnisse | Differenz |
| | T-SIG-6 | Fehlendes `signature_version` ⇒ Fehler | Unit |
| Shredding | T-SHR-1 | Leere Datei ⇒ `RevocationLogCorrupt`; Erstanlage nur mit Bestätigung | Unit |
| | T-SHR-2 | Zurückgespielter älterer Stand ⇒ Fehler über Anker | Unit |
| | T-SHR-3 | Abgeschnittener letzter Record (Torn Tail) | Unit |
| | T-SHR-4 | Widerruf monoton, Loom-Modell Widerruf ∥ Lesen | Loom |
| | T-SHR-5 | Per-Record-Shredding nicht umgehbar durch Payload-Kopie | Unit |
| | T-SHR-6 | Neustart: Tresor rehydriert, kein stilles Neuerzeugen | Unit |
| Fehler | T-ERR-1 | `From`-Rundlauf erhält `Storage(e)` | Unit |
| | T-ERR-2 | Kein Schlüssel-Hex in `format!("{err:?}")` | Proptest |
| Nebenläufigkeit | T-CON-1 | Loom: `KillSwitch` ∥ `encrypt` | Loom |
| | T-CON-2 | Loom: NonceBudget-Zähler, Widerruf ∥ `get` | Loom |
| | T-CON-3 | `Send`/`Sync`-Asserts | Compile |
| Architektur | T-ARCH-1 | `crypto-purity`: keine `std::fs`, `std::net`, `std::env`, `SystemTime`, `Instant` im Kern | Gate |
| | T-ARCH-2 | `test-utils` nicht im Release-Baum | Gate |
| Formate | T-WIRE-1 | Golden-Dateien und Python-Kreuztest für jedes persistierte Format | Golden |

### 6.2 Fuzzing, Loom, Mutation

- **Fuzz-Targets** (bestehend: `wal_hmac_chain_verify_fuzz`, `deletion_proof_tamper`, `deletion_proof_verify_external_fuzz`). Neu: `envelope_open`, `kdf_header_from_bytes`, `audit_verify_chain`, `revocation_replay`, `canonical_tlv_decode`, `wal_chunk_decrypt`. CI-Smoke je Target 60 s, nächtlicher Lauf 30 min.
- **Loom:** Die `loom`-Dependency wird erstmals genutzt (T-CON-1/2, T-SHR-4). Aufruf: `RUSTFLAGS="--cfg loom" cargo test -p contextra-crypto --lib loom_`.
- **Mutationstests:** `mutants-guarantees.toml` wird auf die neuen Pfade angepasst (W-17). Pflichtziele: `keys`, `aead`, `kdf`, `wal`, `audit`, `sig`, `erasure`. Die Überlebensquote der Mutanten in `aead`, `keys`, `sig` und `erasure/revocation` muss 0 sein.

---

## 7. Verträge mit Nachbarn

Das Crate führt keine I/O aus. Die folgenden Pflichten liegen bei `contextra-store` und `contextra-engine` und werden dort getestet.

| Vertrag | Pflicht des Aufrufers | Quelle |
|---|---|---|
| **V-1 Widerrufsreihenfolge** | (1) Record anhängen + `fsync`; (2) `RevocationHead` im Manifest und im Audit-Anker persistieren + `fsync`; (3) RAM-Zustand setzen, Schlüssel zeroizen; (4) Schlüsseldatei löschen + `sync_dir`. | R-SHR-4 |
| **V-2 Erstanlage** | Das Widerrufslog wird nur angelegt, wenn weder Journal noch Ledger existieren (I-7). Sonst Start verweigern. | R-SHR-2, Erasure-Spec A-2 |
| **V-3 Anker** | Der Anker (Audit-Kopf, `RevocationHead`, WAL-HWM) liegt auf einem Medium, das ein Angreifer mit Schreibzugriff auf die Datendateien nicht gleichzeitig zurücksetzen kann. Diese Garantie liefert **nicht** dieses Crate. | R-SHR-3, R-AUD-3 |
| **V-4 Chunk-Budget** | Höchstens 2^24 Chunks je `file_id` und Epoche. `chunk_index` ist streng monoton je Datei. | R-NON-2, R-WAL-6 |
| **V-5 Schlüsselepoche** | Der Store persistiert `current_epoch` im MAC-geschützten Manifest. | R-KEY-6 |
| **V-6 Versionsauswahl** | Die Wahl der WAL- und Envelope-Version steht im authentifizierten Manifest. Kein Downgrade ohne gültigen Token. | R-WAL-5 |
| **V-7 Torn Tail** | Ein unvollständiger letzter Revocation-Record darf der Store nur verwerfen, wenn der Anker ihn nicht abdeckt. | R-SHR-1 |
| **V-8 Erasure-Wurzel** | Alle Schlüssel für Journal, Ledger, Vault und Job kommen über `ErasureRoot::derive`. | R-KEY-2, W-20 |

**Neue Crash-Punkte** (Erweiterung der CP-Liste der Erasure-Spezifikation, jeweils über `CrashVfs` nach jedem `fsync`/`rename`):

| ID | Crash-Punkt | Erwartung |
|---|---|---|
| CP-C1 | nach Record-Append, vor Anker-Update | Replay setzt `Revoked`, Anker wird nachgezogen |
| CP-C2 | nach Anker-Update, vor Zeroize/Löschung | Replay zeroized und löscht nach |
| CP-C3 | Torn Tail im Widerrufslog | Verwerfen nur ohne Ankerabdeckung, sonst Start verweigert |
| CP-C4 | leere Widerrufsdatei bei vorhandenem Journal | Start verweigert |
| CP-C5 | Widerrufslog auf älteren Stand zurückgesetzt | Start verweigert (Anker) |

---

## 8. Migrations- und Kompatibilitätsplan

**Leitregeln** (aus AGENTS.md: „Jede Änderung an Schlüsselformaten ist ein Migrationsfall“):
1. **Erst lesen, dann schreiben.** Jede neue Version wird zuerst von allen Readern akzeptiert, bevor ein Writer sie erzeugt.
2. **Der Umschalter ist Konfiguration**, kein Code-Merge (`envelope_write_version`, `wal_write_version`, `proof_write_version`).
3. **Die Version steht in einem authentifizierten Container** (Manifest-MAC, V-6). Ein Downgrade ohne gültigen Token ist ausgeschlossen.
4. **Kein Big-Bang.** Umschlüsseln passiert lazy bei Compaction und WAL-Rotation.
5. **Nach dem Write-Switch ist ein Downgrade für neue Dateien nicht möglich.** Das wird in den Release Notes ausgewiesen.

| Phase | Inhalt | Format-Änderung | Rückweg |
|---|---|---|---|
| **M-0** (WP-C0) | Hotfixes aus §9: `Wiped`-Zustand, `seal` fallibel, leere Widerrufsdatei = Fehler, Anker-Fail-open, Default-Features, KDF-Policy, `verify_strict`, Clippy-Lauf | **keine** (Verhalten strenger, Bytes gleich) | Revert |
| **M-1** (WP-C1) | Doku-Wahrheit, entfernte Dependencies, Gate `doc-truth` | keine | Revert |
| **M-2** (WP-C2) | Label-Registry und Info-Builder; `KeyScheme::V2`; Store nutzt `ErasureRoot::derive`. Bestehende Verzeichnisse bleiben `V1Compat` (eingefrorene Labels). Neue Verzeichnisse beginnen mit V2. | Schlüsselschema je Verzeichnis (Manifest-Feld `key_scheme`) | Reader V1+V2 |
| **M-3** (WP-C3) | **Envelope v3** (Epoche, Kontext-AAD). Reader v2+v3. Writer v3 nach Canary-Phase (zwei Releases grün, Golden und Python-Kreuztest grün). | Envelope | Writer zurück auf v2 |
| **M-4** (WP-C4) | **KDF v2 und Passphrasen-Umstieg** (siehe unten) | Header v2, neue Schlüsselepoche | Epoche 0 bleibt lesbar |
| **M-5** (WP-C5) | **WAL v4** (Genesis, Chunk-AAD) ab der nächsten Segmentgrenze; v3-Segmente werden mit dem v3-Verifier plus nachträglich aus dem Manifest abgeleiteter Genesis verifiziert | WAL-Segment | Writer zurück auf v3 |
| **M-6** (WP-C6) | **Audit v2** mit Brücken-Record (`prev = head_v1`, Typ-Tag); alte Kette bleibt mit dem v1-Verifier prüfbar | Audit-Kette | Reader v1+v2 |
| **M-7** (WP-C7) | **Proof v6**; v1…v5 bleiben read-only verifizierbar | Proof | Reader v1…v6 |
| **M-8** (WP-C8) | Shredding-Umbau (Vault, reines `RevocationState`) im Rahmen E9/E-32; Datenmigration `payload.wrapped_dek` → Vault | Payload, Widerrufslog | siehe unten |

**Passphrasen-Umstieg (M-4).** Der Wechsel von `HKDF(passphrase)` auf `Argon2id(passphrase)` liefert einen *anderen* Hauptschlüssel. Der Umstieg ist deshalb ein Umschlüsseln, kein Formatupdate:

1. Beim ersten Öffnen mit Passphrase wird der Legacy-Schlüssel (HKDF) als **Epoche 0** im `KeyRing` geführt (nur lesen).
2. Es wird ein Header v2 mit Argon2id erzeugt und daraus **Epoche 1** abgeleitet. Neue Schreibvorgänge nutzen Epoche 1.
3. Compaction und WAL-Rotation verschlüsseln Epoche-0-Daten nach Epoche 1 um. Der Store meldet, wenn keine Epoche-0-Daten mehr existieren.
4. Dann wird Epoche 0 **retired** (R-KEY-6, mit Vermerk nach V-5) und `legacy-passphrase-hkdf` kann entfallen.

*Restrisiko:* Bis Schritt 4 schützt der ungedehnte HKDF-Schlüssel Altdaten weiter. Das wird in den Release Notes genannt. Ein optionales Offline-Werkzeug (`rewrap`) kann Schritt 3 erzwingen.

**Migrationsrisiken.**

| Risiko | Gegenmaßnahme |
|---|---|
| Umschlüsselungskosten bei großen Beständen | Lazy bei Compaction, Rate-Limit, Fortschrittsmetrik |
| Mischzustand mehrerer Formate | Dual-Reader, Differenztest „alter gegen neuer Decoder“ |
| Anker fehlt (V-3) | Start verweigern, kein stilles Neuanlegen |
| Golden-Drift | Golden-Dateien sind im Repository eingecheckt, Änderung nur per ADR |
| Bestehende Header unter Policy-Untergrenze (z. B. aus `new_for_test`) | Beim Start klarer Fehler `PolicyViolation` plus Hinweis auf `rewrap` |

---

## 9. Umsetzungsplan

Größen: **S** ≤ 2 Tage, **M** ≤ 1 Woche, **L** ≤ 3 Wochen, **XL** > 3 Wochen (Einschätzung, nicht belegt). Reihenfolge: C0 → C1 → C2 → (C3 ∥ C4) → C5 → C6 → C7 → C8; C9 läuft von Beginn an parallel.

| WP | Inhalt | Behebt | Abhängig von | Größe | Abnahme (DoD) |
|---|---|---|---|---|---|
| **WP-C0** Sofortmaßnahmen | **Zuerst** die Reproduktionstests aus Anhang C ausführen und die Befunde bestätigen oder widerlegen. Dann: `Wiped`-Zustand (F-01); `seal_record` fallibel (F-03); leere Widerrufsdatei und Anker-Fail-open (F-04, F-14); Default-Features `[]` (F-17); `KdfHeader::from_bytes` mit Policy (F-07 b,c); `verify_strict` (F-21); `cargo clippy -D warnings` einmal grün bekommen (F-20); `wal_completeness`-Doku korrigieren (W-10) | F-01, F-03, F-04, F-07 b/c, F-14, F-17, F-20, F-21 | – | M | Alle Anhang-C-Tests von „zeigt Fehler“ auf „grün“ gedreht; Clippy und Tests grün; Workspace baut mit explizit gesetzten Features |
| **WP-C1** Wahrheit und Hygiene | README, `lib.rs`, Fragment, SPEC §3.1 aus einer Quelle; ungenutzte Dependencies entfernen; `mutants-guarantees.toml` korrigieren; `tokio`-Eintrag in `deny.toml` prüfen; Reifegrad von `stable` auf `beta` | W-01, W-02, W-05, W-08, W-11, W-13, W-16, W-17, F-23 | C0 | S | Gate `doc-truth` grün; `cargo udeps` sauber |
| **WP-C2** Schlüsselschema | `label.rs` (Registry, Info-Builder), `KeyScheme`, `RootPrk`, Typen ohne `Copy`/`Clone`, `Zeroizing`-Rückgaben, `ErasureRoot` im Store, ein Proof-Schlüssel | F-06, F-08, F-10, F-16, W-03, W-14, W-20 | C0 | L | T-KEY-*, T-MEM-*; Gate `secret-flow` mit sinkender Baseline; Store nutzt kein `hkdf_expand` mit Literalen mehr |
| **WP-C3** AEAD und Nonce | Envelope v3, `AeadContext`, `NonceBudget`, Zufalls-Nonces, v2-Compat | F-02, F-09 (AEAD-Teil), W-06, W-07 | C2 | M | T-AEAD-*, T-NON-*; Python-Kreuztest für v3 |
| **WP-C4** KDF | Header v2 mit KCV, `KdfPolicy`, Passphrasen-Umstieg (M-4) im Store | F-07, W-12 | C2 | L | T-KDF-*; Store-Integrationstest „Legacy-Verzeichnis öffnen und migrieren“ |
| **WP-C5** WAL und KMS | Kette v4, Genesis, `ResumeToken`, `SegmentStatus`, Chunk-AAD, `KeyRing` mit Epochen, KMS-Trait ohne Schlüsselherausgabe | F-09, F-11, F-12, F-13 | C3, C4 | XL | T-WAL-*, T-KEY-6; CP-Fälle im Store; Fuzz `wal_chunk_decrypt` |
| **WP-C6** Audit | Kette v2, `AnchorPolicy`, private Felder, `TryFrom` | F-14 | C2 | M | T-AUD-* |
| **WP-C7** Signaturen und Beweise | CTXENC1, Proof v6, ein Verifier, `SignKeyPurpose`, v5-Befund ausweisen | F-15, F-21 | C2, C6 | L | T-SIG-*, Python-Kreuztest für v6 |
| **WP-C8** Shredding | `RevocationState` (rein), Vault, Rehydrierung, Rollback-Schutz, Loom-Modelle; Rückbau `KeyRegistry` im Rahmen E-32 | F-04 (vollständig), F-05, F-18 | C2, C6, Store-Arbeit (E9, E10) | XL | T-SHR-*, T-CON-*, CP-C1…C5 |
| **WP-C9** Verifikation und CI | Gates aus §10, neue Fuzz-Targets, Loom-Tests, Mutationsziele, Golden-Dateien, `release-feature-boundary` erweitern | F-19, F-25* | läuft parallel | L | Alle Gates in §10 blockierend außer „nightly“ |

\* Es gibt keinen F-25; die Zeile nennt die Lücke „kein CI für dieses Crate“, entspricht F-19.

**Gesamtabnahme des Crates (Definition of Done):**
1. Jede Invariante aus §5.2 und jede Anforderung aus §5.5 hat einen benannten Test, der bei absichtlicher Verletzung rot wird.
2. Alle Gates aus §10 sind grün; Baselines sinken nur.
3. Keine offene Befund-ID mit Schweregrad K oder H.
4. Golden-Dateien und Python-Kreuztest für jedes persistierte Format.
5. README und `lib.rs` sind aus derselben Quelle wie die Fragmente erzeugt und enthalten keine der Aussagen aus dem Widerspruchsregister.
6. Der Reifegrad wird erst nach dieser Liste wieder auf `stable` gesetzt.

---

## 10. Qualitäts-Gates und CI

Im Repository existiert nur `erasure-gates.yml`. Alle folgenden Gates sind neu zu verdrahten (WP-C9). „Blockierend“ heißt: Merge nur bei grün.

| Gate | Befehl / Prüfung | Takt | Blockierend |
|---|---|---|---|
| G-C1 Tests | `cargo test -p contextra-crypto --locked` in drei Konfigurationen: Default, `--no-default-features`, `--all-features` | jeder PR | ja |
| G-C2 Clippy | `cargo clippy -p contextra-crypto --all-targets --all-features -- -D warnings` (inkl. `indexing_slicing`, `unwrap_used`, `expect_used`, `panic`) | jeder PR | ja |
| G-C3 Supply Chain | `cargo deny check` und `cargo audit` | jeder PR | ja |
| G-C4 Unused Deps | `cargo +nightly udeps -p contextra-crypto` | jeder PR | ja |
| G-C5 SemVer | `cargo semver-checks -p contextra-crypto` | jeder PR | ja |
| G-C6 Loom | `RUSTFLAGS="--cfg loom" cargo test -p contextra-crypto --lib loom_` | jeder PR | ja |
| G-C7 Fuzz-Smoke | je Target 60 s; nächtlich 30 min | PR / nightly | PR ja |
| G-C8 Mutation | `cargo mutants --config mutants-guarantees.toml -p contextra-crypto` auf Pflichtzielen | wöchentlich | Überlebende = 0 |
| G-C9 `doc-truth` | Dependency-/Feature-/Algorithmenliste und INV→Test-Abdeckung | jeder PR | ja |
| G-C10 `crypto-purity` | kein `std::fs`, `std::net`, `std::env`, `SystemTime`, `Instant` im Kern; `rand::thread_rng` verboten | jeder PR | ja |
| G-C11 `secret-flow` | Roh-Arrays für Geheimnisse ohne `Zeroizing`; Baseline sinkt nur | jeder PR | ja |
| G-C12 Label und Golden | Label-Registry und alle Golden-Dateien unverändert, sonst ADR-Verweis im PR | jeder PR | ja |
| G-C13 Feature-Grenze | `test-utils`, `key-export` und `legacy-*` nicht im Release-Baum (`cargo tree -e features`) | jeder PR | ja |
| G-C14 Kreuztest | Python-Referenz für Envelope, KDF-Header, Proof, Audit | jeder PR | ja |
| G-C15 Fehlerverschlucken | `grep`-Gate: `unwrap_or_default`, `unwrap_or(`, `.ok()` auf Krypto-Ergebnissen im Produktionscode | jeder PR | ja |

---

## 11. Offene Entscheidungen

| ID | Frage | Optionen | Empfehlung |
|---|---|---|---|
| D-1 | Nonce-Schema | (a) zufällig 96 Bit plus Budget; (b) Präfix + persistenter Zähler | (a), weil neustartfest ohne Persistenzpflicht (R-NON-1) |
| D-2 | Passphrasen-Normalisierung | (a) im Crate (NFKC); (b) Aufruferpflicht | (b), dokumentiert; vermeidet Unicode-Abhängigkeit im Ring 0 |
| D-3 | Speicherschutz (mlock, DONTDUMP) | (a) im Crate; (b) Port `SecretPages` in `contextra-sys` | (b), weil `unsafe` im Crate verboten ist |
| D-4 | Zuschnitt | (a) Erasure-Code als Feature im Crate; (b) eigenes Crate `contextra-erasure-crypto` | (a) bis E-32 abgeschlossen ist, danach (b) prüfen; der Kern schrumpft dann auf ca. die Hälfte |
| D-5 | Anker-Medium (V-3) | Manifest, Audit-Anker, externer Zeuge (TPM, Remote) | Manifest plus Audit-Anker verpflichtend; externer Zeuge optional für *Regulated* |
| D-6 | Argon2-Obergrenzen | feste Konstanten oder konfigurierbare Policy | Policy konfigurierbar, Defaults aus R-KDF-2 |
| D-7 | Signaturagilität | nur Ed25519 oder Algorithmus-ID im Format | Algorithmus-ID im Format (ein Byte), implementiert wird nur Ed25519 |
| D-8 | `bincode` | (a) überall abschaffen; (b) nur für signierte Bytes verbieten | (b) sofort, (a) mittelfristig prüfen |
| D-9 | Reifegrad und Versionierung | `stable` beibehalten oder zurückstufen | Zurück auf `beta`, Crate-Version 0.2.0 für die brechenden Änderungen aus M-0 |
| D-10 | `rand`-Versionen | auf 0.9 vereinheitlichen oder bei 0.8 bleiben | Zuerst prüfen, welche Abhängigkeit 0.9 zieht; keine Änderung ohne Kompatibilität mit `ed25519-dalek`/`argon2`-RNG-Traits [A] |

---

## 12. Rückverfolgbarkeit

| Befund | Grad | Anforderungen | WP | Tests |
|---|---|---|---|---|
| F-01 | K | R-KEY-5, R-CON-5 | C0 | T-KEY-1, T-CON-1 |
| F-04 | K | R-SHR-1…4 | C0 (Teilfix), C8 | T-SHR-1…4, CP-C1…C5 |
| F-05 | H | R-SHR-5, R-SHR-6 | C8 | T-SHR-5, T-SHR-6 |
| F-07 | H | R-KDF-1…5 | C0 (b, c), C4 | T-KDF-1…5 |
| F-08 | H | R-MEM-1…3, R-KEY-4, R-AEAD-7 | C2 | T-MEM-1…3 |
| F-11 | H | R-WAL-1…3, R-WAL-5, R-WAL-7 | C5 | T-WAL-1…3, 5, 7, 8 |
| F-13 | H | R-KEY-6, R-WAL-6 | C5 | T-KEY-6, T-WAL-4 |
| F-14 | H | R-AUD-1…6 | C0 (Fail-open), C6 | T-AUD-1…5 |
| F-15 | H | R-SIG-2…7 | C7 | T-SIG-2…6 |
| F-17 | H | R-ARCH-3, R-API-3 | C0 | T-ARCH-2 |
| F-02 | M | R-NON-1…4, R-CON-4 | C3 | T-NON-1, T-NON-2, T-CON-2 |
| F-03 | M | R-AEAD-4, R-AEAD-5, R-API-1 | C0, C3 | T-AEAD-4, T-AEAD-6 |
| F-06 | M | R-KEY-1 | C2 | T-KEY-5 |
| F-09 | M | R-AEAD-1, R-AEAD-2, R-WAL-6 | C3, C5 | T-AEAD-3, T-WAL-4 |
| F-10 | M | R-KEY-3 | C2 | T-KEY-4 |
| F-12 | M | R-WAL-4 | C5 | T-WAL-6 |
| F-16 | M | R-KEY-2, R-KEY-3 | C2 | T-KEY-2, T-KEY-3 |
| F-18 | M | R-CON-1…3 | C8 | T-CON-1…3 |
| F-19 | M | §10 | C9 | alle Gates |
| F-20 | M | INV-CRYPTO-NOPANIC-1 | C0 | G-C2 |
| F-21 | M | R-SIG-1 | C0, C7 | T-SIG-1 |
| F-22 | N | R-ERR-1, R-ERR-2 | C2 | T-ERR-1, T-ERR-2 |
| F-23 | N | R-ARCH-4 | C1 | G-C4 |

**Widersprüche:** W-01, W-02, W-08, W-13, W-16 → WP-C1; W-03, W-14, W-20 → WP-C2; W-05, W-06, W-07 → WP-C3; W-12 → WP-C4; W-04, W-10 → WP-C0/C5/C6; W-09 → WP-C7; W-11 → WP-C1; W-15 → WP-C8; W-17 → WP-C1/C9; W-18 → WP-C2; W-19 bleibt bewusst (Format eingefroren).

**Selbstkonsistenz dieser Spezifikation:** Jede R-ID hat mindestens einen Test oder ein Gate; jede F-ID verweist auf mindestens eine R-ID; jede WP-ID taucht in §8 und §9 auf. Bei Änderungen an einer dieser Tabellen müssen alle drei geprüft werden.

---

## Anhang A – Label-Registry

### A.1 Eingefrorene Labels (Ist, bleiben gültig für `V1Compat` und Bestandsdaten)

| Label / Kodierung | Verwendung | Fundstelle |
|---|---|---|
| `contextra-aes-256-gcm-key` (HKDF-Expand-Info, Salt = Benutzer-Salt) | Hauptschlüssel aus Passphrase | `crypto.rs::try_new` |
| `contextra-file-key-v1:` ‖ `u32 LE len` ‖ `file_id` | Dateischlüssel | `crypto.rs::derive_file_key` |
| `contextra-hmac-sha256-key` | Integritätsschlüssel | `crypto.rs::integrity_key` |
| `deletion-proof` | HMAC-Schlüssel V1/V2-Beweise | `crypto.rs::derive_deletion_proof_key` |
| `Contextra-v1-DeletionProof-Key-Derivation` (HKDF-Salt), Info = `tenant_id u64 BE` | Mandanten-Beweisschlüssel | `deletion_proof/key_derivation.rs` |
| `ctx/dek/v2`, `ctx/dek-salt/v2` (SHA-256-Eingabe), `ctx/dek-wrap/v1` (AAD) | DEK-Ableitung und -Wrap | `dek.rs` |
| `ctx/rec/v2` (AAD-Präfix) | Record-Envelope v2 | `aead.rs` |
| `contextra-wal-v1` (erster HMAC-Block) | WAL-HMAC v2/v3 | `wal_crypto.rs::WalHmac` |
| `rotation-epoch-{n}` (als `file_id`) | KMS-Rotation | `wal_crypto.rs::rotate_key` |
| `ctx-ledger-mac-v1`, `ctx-erasure-log-v1`, `ctx-vault-epoch-v1`, `ctx-erasure-job-v1` | Erasure-Schlüssel | `erasure_root.rs` |
| `MFKD` | KDF-Header-Magic | `kdf.rs` |

### A.2 Neue Labels (Soll, ab Schema v2)

Format `ctx/<zweck>/v<N>`. Einmal veröffentlicht, nie geändert.

| Konstante | Label | Zweck |
|---|---|---|
| `P_ROOT` | `ctx/root-prk/v2` | `RootPrk` aus `MasterKey` |
| `P_ENC` | `ctx/enc/v2` | Allgemeiner AEAD-Schlüssel |
| `P_MAC` | `ctx/mac-integrity/v2` | WAL-/Manifest-MAC-Schlüssel |
| `P_FILE` | `ctx/file-key/v2` | Dateischlüssel (Feld: `file_id`) |
| `P_EPOCH` | `ctx/epoch-key/v2` | Epochenschlüssel (Feld: `u32 epoch`) |
| `P_KCV` | `ctx/kcv/v2` | Key-Check-Wert im KDF-Header |
| `P_AEAD_AAD` | `ctx/aead-aad/v3` | AAD-Präfix Envelope v3 |
| `P_WAL_ENTRY` | `ctx/wal-entry/v4` | WAL-Eintrags-MAC |
| `P_WAL_GENESIS` | `ctx/wal-genesis/v4` | Segment-Genesis |
| `P_WAL_CHUNK` | `ctx/wal-chunk/v1` | AAD für WAL-Chunks |
| `P_AUDIT_ENTRY` | `ctx/audit-entry/v2` | Audit-Eintragshash |
| `P_AUDIT_HEAD` | `ctx/audit-head/v2` | Audit-Kopfsignatur |
| `P_AUDIT_COMMIT` | `ctx/audit-commitment/v1` | Commitment |
| `P_SIG_REVOCATION` | `ctx/sig-revocation/v2` | Widerrufs-Record-Signatur |
| `P_SIG_PROOF` | `ctx/sig-deletion-proof/v6` | Proof-v6-Signatur |
| `P_VAULT_KEK_AAD` | `ctx/vault-kek-aad/v1` | AAD für KEK-Wrap |
| `P_VAULT_DEK_AAD` | `ctx/vault-dek-aad/v1` | AAD für DEK-Wrap |

**Registry-Regeln:** (1) Kein Label ist nach Kodierung (`u8(1) ‖ lp16(label)`) Präfix eines anderen. (2) Jede Konstante hat einen Golden-Testvektor (Eingabe, Info-Bytes, Ausgabe). (3) Eine Änderung ist nur per ADR möglich.

---

## Anhang B – Byte-Layouts

Alle neuen Formate: Big-Endian. `lp16(x) = u16 BE len ‖ x`, `lp32(x) = u32 BE len ‖ x`, `lp64(x) = u64 BE len ‖ x`.

### B.1 Record-Envelope

**v2 (Ist, nur lesen):**

| Offset | Länge | Feld |
|---:|---:|---|
| 0 | 1 | `ver = 2` |
| 1 | 1 | `alg = 1` (AES-256-GCM-SIV) |
| 2 | 16 | `doc` |
| 18 | 12 | `nonce` |
| 30 | n+16 | `ct ‖ tag` |

AAD: `"ctx/rec/v2" ‖ doc ‖ key_bytes`.

**v3 (Soll):**

| Offset | Länge | Feld |
|---:|---:|---|
| 0 | 1 | `ver = 3` |
| 1 | 1 | `alg = 1` |
| 2 | 4 | `epoch` |
| 6 | 12 | `nonce` |
| 18 | n+16 | `ct ‖ tag` |

AAD: `Info(P_AEAD_AAD) ‖ ver ‖ alg ‖ epoch ‖ lp32(context)`.
`context` (kanonisch): `purpose(u8) ‖ flags(u8) ‖ [doc(16) wenn Bit0] ‖ [lp32(file_id) wenn Bit1] ‖ [seq(u64) wenn Bit2]`.
Mindestlänge: 18 + 16 Byte. Maximale Klartextlänge: 1 GiB.

### B.2 KDF-Header

**v1 (Ist, nur lesen):** `"MFKD"(4) ‖ ver=1 ‖ kdf_id=1 ‖ m(4) ‖ t(4) ‖ p(4) ‖ salt_len(4) ‖ salt`.

**v2 (Soll):** `"MFKD"(4) ‖ ver=2 ‖ kdf_id=1 ‖ argon2_ver=0x13 ‖ m(4) ‖ t(4) ‖ p(4) ‖ salt_len(4) ‖ salt ‖ kcv(32)`.
`kcv = HMAC-SHA256(Expand(MasterKey, Info(P_KCV)), Bytes[0 .. Ende_salt])`.
Prüfreihenfolge: Länge, Magic, Version, **Policy**, dann erst Argon2, dann KCV-Vergleich (`ct_eq`).

### B.3 WAL-Eintrags-MAC

**v3 (Ist):** `HMAC(k, "contextra-wal-v1" ‖ prev ‖ seq LE ‖ tx LE ‖ [op=0: 0x00 ‖ len32 LE ‖ key ‖ len32 LE ‖ value] | [op=1: 0x01 ‖ len32 LE ‖ key] | [op=2: 0x02 ‖ committed])`.

**v4 (Soll):** `HMAC(k_mac, Info(P_WAL_ENTRY) ‖ prev(32) ‖ seq(8) ‖ tx(8) ‖ op(1) ‖ lp64(key) ‖ lp64(value))`; bei `op = 2` gilt `key = ""` und `value ∈ {0x00, 0x01}`.
**Genesis:** `HMAC(k_mac, Info(P_WAL_GENESIS) ‖ lp32(segment_id) ‖ start_seq(8) ‖ prev_segment_tail(32))`.
**Chunk-AAD:** `Info(P_WAL_CHUNK) ‖ lp32(file_id) ‖ chunk_index(8) ‖ epoch(4)`.

### B.4 Audit-Eintrag v2

Hasher: `blake3::Hasher::new_derive_key("ctx/audit-entry/v2")`, danach `index(8) ‖ lp32(schema_id) ‖ rules_hash(32) ‖ data_class(u8) ‖ doc_id(8) ‖ tx_id(8) ‖ prev(32) ‖ [0x00 | 0x01 ‖ commitment(32)]`. Genesis-`prev = BLAKE3(chain_id)`.

**`DataClass`-Tags (eingefroren, entsprechen der heutigen Deklarationsreihenfolge):**

| Variante | Tag |
|---|---:|
| `Public` | 0 |
| `Internal` | 1 |
| `Confidential` | 2 |
| `Restricted` | 3 |
| `Personal` | 4 |
| `SpecialCategoryPersonal` | 5 |

### B.5 Kanonisches Format CTXENC1 (signierte Bytes)

`payload = lp16(P_SIG_xxx) ‖ { tag(u8) ‖ lp32(wert) }*` mit **aufsteigenden, eindeutigen** Tags. Ein fehlendes optionales Feld bedeutet: der Tag fehlt. Unbekannte Tags ⇒ Ablehnung. Jedes Wertfeld hat eine feste, hier spezifizierte Kodierung (Ganzzahlen BE, Enums als eingefrorene `u8`-Tags).

**Proof v6, Tag-Tabelle:**

| Tag | Feld | Kodierung |
|---:|---|---|
| 1 | `signature_version` | `u8 = 6` |
| 2 | `scope` | `kind(u8: 1 Document, 2 Collection, 3 Tenant) ‖ tenant_id ‖ [collection_id] ‖ [doc_id]`, Breiten aus `contextra-types` [A] |
| 3 | `deleted_keys_hash` | 32 Byte |
| 4 | `deleted_after_tx` | `u64` |
| 5 | `timestamp` | `u64` |
| 6 | `custody` | `u8` |
| 7 | `covered_layers` | `u32 count ‖ u8 Layer-Tag*` (Layer-Tag-Tabelle aus `types.rs` einfrieren [A]) |
| 8 | `excluded_scopes` | `u32 count ‖ u8*` |
| 9 | `graph_repair` | `u32 count ‖ Einträge` (Format bei WP-C7 festlegen) |
| 10 | `wal_chain_receipt` | optional, 32 Byte |
| 11 | `audit_chain_position` | optional, `u64` |
| 12 | `measurements` | `u32 count ‖ Einträge` (Format bei WP-C7) |
| 13 | `uncovered_layers` | `u32 count ‖ Einträge` (Format bei WP-C7) |
| 14 | `prev_proof_hash` | optional, 32 Byte |

Die mit **[A]** markierten Typbreiten und Layer-Tabellen habe ich nicht vollständig gelesen (`types.rs`). Sie sind vor WP-C7 aus dem Quelltext zu übernehmen und dann einzufrieren.

---

## Anhang C – Reproduktionstests (nicht ausgeführt)

Diese Tests gehören in `crates/contextra-crypto/tests/`. API-Namen stammen aus dem Quelltext. Wo die Signatur abweicht, ist sie anzupassen. **Sie sind so geschrieben, dass sie heute den Fehler zeigen und nach dem Fix grün sind.**

**F-01 – Wipe, dann Verschlüsselung unter Null-Schlüssel**

```rust
use aes_gcm_siv::{aead::{Aead, KeyInit}, Aes256GcmSiv, Nonce};
use contextra_crypto::KeyManager;

#[test]
fn f01_wiped_manager_must_not_encrypt() {
    let mut km = KeyManager::try_new("pass-phrase", b"salt-salt").unwrap();
    km.emergency_wipe();
    // Soll: Err(KeyWiped). Ist (laut Quelltext): Ok.
    let r = km.encrypt_auto_nonce(b"secret");
    assert!(r.is_err(), "F-01: Verschlüsselung nach Wipe gelang");
    // Beweis, falls Ok: Chiffretext ist mit dem Null-Schlüssel lesbar.
    if let Ok((ct, nonce)) = r {
        let zero = Aes256GcmSiv::new_from_slice(&[0u8; 32]).unwrap();
        let pt = zero.decrypt(Nonce::from_slice(&nonce), ct.as_slice()).unwrap();
        assert_eq!(pt, b"secret");
    }
}
```

**F-02 – Nonce-Kollisionen zwischen Dateischlüssel-Instanzen**

```rust
#[test]
fn f02_file_key_instances_collide_on_nonce() {
    use std::collections::HashSet;
    let master = KeyManager::try_new("pass-phrase", b"salt-salt").unwrap();
    let mut seen = HashSet::new();
    let mut collisions = 0u32;
    for _ in 0..200_000 {
        let km = master.derive_file_key(b"segment_000001.wal").unwrap();
        let (_, nonce) = km.encrypt_auto_nonce(b"x").unwrap();
        if !seen.insert(nonce) { collisions += 1; }
    }
    // Erwartung bei 32-Bit-Präfix: N²/(2·2³²) ≈ 4,7 Kollisionen,
    // also mindestens eine mit ca. 99 % Wahrscheinlichkeit.
    println!("collisions = {collisions}");
}
```

**F-04 – Leere Widerrufsdatei gilt als „keine Widerrufe“**

```rust
// TestVfs wie in revocation_log.rs (tests) bzw. tests/revocation_log_vfs.rs
let vfs: Arc<dyn Vfs> = Arc::new(TestVfs::new());
vfs.write_atomic(&path, b"").unwrap();                 // leere Datei
let log = RevocationLog::open_or_create(vfs, &path, clock, None, vk);
// Ist (laut Quelltext): Ok(leeres Log). Soll: Err(RevocationLogCorrupt).
assert!(log.is_err());
```

**F-07 (b, c) – KDF-Header ohne Policy**

```rust
use contextra_crypto::kdf::KdfHeader;

#[test]
fn f07_header_accepts_out_of_policy_params() {
    let mut b = KdfHeader::generate_default().unwrap().to_bytes();
    b[6..10].copy_from_slice(&u32::MAX.to_be_bytes());  // m_cost = ~4 TiB
    b[10..14].copy_from_slice(&1u32.to_be_bytes());     // t_cost unter Minimum 2
    // Ist: Ok. Soll: Err(PolicyViolation), bevor irgendein Argon2-Lauf stattfindet.
    assert!(KdfHeader::from_bytes(&b).is_err());
}
```

**F-14 – Signierter Anker ohne Schlüssel wird nicht geprüft**

```rust
use contextra_crypto::audit_chain::{AuditChain, AuditChainHeadSignature, AuditHeadAnchor, DataClass};
use contextra_types::{DocId, TxId};

#[test]
fn f14_signed_anchor_without_key_must_fail() {
    let mut chain = AuditChain::new();
    chain.append("schema", [0u8; 32], DataClass::Internal, DocId::from(1), TxId(1), None).unwrap();
    let head = chain.head_hash();
    let forged = AuditChainHeadSignature { chain_index: 0, head_hash: head, signature: vec![0u8; 64] };
    let anchor = AuditHeadAnchor::with_signature(0, head, forged);
    // Ist (laut Quelltext): Ok(true). Soll: Err(...).
    assert!(chain.verify_chain_with_anchor(&anchor, None).is_err());
}
```

**F-15 – V5-Beweis: ungeschützte Felder**

1. Mit `DeletionProof::issue(...)` einen V5-Beweis erzeugen und mit `verify_external` prüfen (Ok).
2. `proof.wal_chain_receipt = Some([7; 32]); proof.audit_chain_position = Some(42);` setzen (und `graph_repair` ändern).
3. Erneut `verify_external`: **Ist** laut `construct_v5_payload`: weiterhin Ok. **Soll** (Proof v6 oder `unauthenticated_fields`): Fehler bzw. Ausweis der Felder.

**F-17 – `test-utils` im Release-Baum**

```bash
cargo tree -p contextra-store -e features | grep -n "contextra-crypto" -A3
cargo tree -p contextra-mcp   -e features | grep -n "test-utils"
```
Soll: kein Treffer für `test-utils` in Release-Artefakten.
