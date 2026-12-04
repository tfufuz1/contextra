# PLAN.md — `contextra-crypto`

> **Rev. 10 (2026-12-04):** Vollständige Neufassung als Implementierungsspezifikation. Ersetzt Rev. 8/9 (`WP-01`…`WP-04` alt; der Rückbau `D-29` ist am HEAD erledigt).
> **Basis:** `HEAD e038727`, sauberer Arbeitsbaum · Ring 0 / Klasse A / `beta` · Normen: `docs/SPEC.md` (MSA v4.0, bis `E-47`), `docs/ENTSCHEIDUNGEN.md`, `capabilities.toml`. Bei Widerspruch gewinnt `docs/SPEC.md`; Abweichungen dieser Spezifikation sind in §10 als Erratum `E-48` ausformuliert und werden mit dem jeweiligen Paket eingetragen (`AGENTS.md` Regel 1).
> **Pfade** relativ zu `crates/contextra-crypto/`, sofern nicht mit `crates/`, `docs/` oder `/` beginnend.

## 0. Lesekarte

| Du willst | Lies |
| --- | --- |
| Ist-Stand und Befunde | §1, §2 |
| Zielarchitektur und API | §3, §4 |
| Persistenzformate und Golden-Vektoren | §5 |
| Dein Arbeitspaket | §6 (nur dein `CR-xx`) |
| Tests, Messung, Gates | §7, §8 |
| Pflichten der Konsumenten | §9 |
| Normänderungen, Doku, DoD | §10, §11 |

---

## 1. Ist-Stand (gemessen am 2026-12-04)

| Prüfung | Ergebnis |
| --- | --- |
| `cargo clippy -p contextra-crypto --all-targets --locked -- -D warnings` (1.89.0) | PASS |
| `cargo test -p contextra-crypto --locked` | PASS: 47 Unit- + 46 Integrationstests |
| `cargo fmt -p contextra-crypto --check` | PASS |
| `cargo deny check` (Workspace) | PASS, mit befristeter `bincode`-Ausnahme (nicht aus diesem Crate) |
| `cargo metadata --manifest-path fuzz/Cargo.toml` | **FAIL:** `lints.workspace` ohne `workspace.lints` |
| Produktionscode `src/` (ohne Testmodule) | ≈ 740 Zeilen; 1621 Zeilen mit Tests |
| Direkte Konsumenten | nur `contextra-store` und `contextra-mcp` |
| Zeilenabdeckung, Loom, Miri, Fuzz-Lauf | **in dieser Revision nicht gemessen** (Rev. 9 nennt 91,5 % Zeilen) |

### 1.1 Probemessungen

Host: Cloud-Container, Intel Xeon 2,10 GHz, 2 vCPU, `--release`, `lto = "thin"`, Median aus 7 Läufen (Argon2: 5). **Nicht R1**; nur Verhältnisse sind übertragbar. Die Prototypen liefen außerhalb des Repositories.

| Operation | Ist | Prototyp Ziel-Design |
| --- | --- | --- |
| WAL-MAC je Record, Wert 64 B (`WalHmac::new` + Updates) | 364 ns, zusätzlich 68 ns für die `WalEntrySnapshot`-Kopie | 234–236 ns, keine Kopie (≈ −46 %) |
| WAL-MAC je Record, Wert 4 KiB | 2 916 ns + 2 006 ns Kopie | 2 714–2 859 ns (≈ −43 %) |
| Seal 4 KiB: `encrypt_auto_nonce` + Kopie in Frame | 3,63 µs | 3,57 µs in-place (kein relevanter Gewinn) |
| Seal 64 KiB | 45,1 µs | 46,8 µs (Streuung, kein Gewinn) |
| Seal 1 MiB | 937 µs | 866 µs (≈ −8 %, eine Allokation weniger) |
| Open 4 KiB / 64 KiB / 1 MiB | 3,4 µs / 47,9 µs / 710 µs | – |
| `derive_file_key` | 713 ns | – |
| Argon2id `m=64 MiB, t=3, p=1` + Wrap | – | 127–132 ms |

**Folgerung.** Der lohnende Hebel liegt im WAL-Replay (HMAC-Zustand vorberechnen, Records borgen). Die AEAD-Leistung wird von der Primitive bestimmt; ein In-place-Pfad wird nur wegen AAD und Allokationsfreiheit eingeführt, nicht als Leistungsversprechen.

---

## 2. Befunde

Belegart: **P** = per Probeprogramm ausgeführt, **B** = per Befehl geprüft, **C** = aus dem Code gelesen (jedes Paket beginnt hier mit dem roten Test).

### 2.1 Sicherheit und Korrektheit

| ID | Prio | Befund | Beleg | Art | Paket |
| --- | --- | --- | --- | --- | --- |
| `S-1` | P0 | **Trunkierungsprüfung ist bei vorhandenen SSTables wirkungslos.** `check_hmac = expected_hwm`, sobald `valid_manifest_sstables` nicht leer ist; verglichen wird dann der Wert mit sich selbst. Die API (zwei beliebige `[u8; 32]`) lässt das zu. | `crates/contextra-store/src/lsm/recovery.rs:397-417` | C | `CR-07`, §9 |
| `S-2` | P0 | **AES-Rundenschlüssel werden nicht gelöscht.** Feature `aes/zeroize` ist nicht aktiv; `Aes256GcmSiv` hält den expandierten Schlüssel in `aes::Aes256`. Verletzt `INV-CRYPTO-ZEROIZE-1`, auch nach `emergency_wipe`. | `cargo tree -e features`; `aes-0.8.4/src/autodetect.rs:194` | B | `CR-03` |
| `S-3` | P1 | **Keine Bindung von Chiffraten an ihren Ort.** Kein AAD; ein verschlüsselter Block entschlüsselt an jeder Position desselben Dateischlüssels. Die CRC im Klartext bindet die Position ebenfalls nicht. Folge für SSTables (falscher Block wird gelesen) ist abgeleitet, nicht getestet. | `src/crypto.rs:232-271`; `crates/contextra-store/src/sstable/builder.rs:475` | P (Crate), C (Store) | `CR-06` |
| `S-4` | P1 | **Verifier-Handoff verliert den Sequenzschutz.** `set_last_hmac` ohne `set_last_seq_no`: Nach Übergabe wird `seq=3` nach `seq=10` akzeptiert. Der Store übergibt nur den HMAC. Wirksam im Legacy-Fallback (Default aus). | `src/wal_crypto.rs:129`; `crates/contextra-store/src/wal/io.rs:272,420`, `replay.rs:298` | P | `CR-04`, `CR-05` |
| `S-5` | P1 | `WalEntrySnapshot` leitet `Debug` ab und schreibt Schlüssel und Werte im Klartext. | `src/wal_crypto.rs:78-80` | P | `CR-05` (Typ entfällt) |
| `S-6` | P1 | Passphrase → Schlüssel per HKDF, nicht speicherhart (`D-63`, `F1.6`). | `src/crypto.rs:100-123` | C | `CR-08` |
| `S-7` | P2 | Nonce = 32-Bit-Zufallspräfix je Instanz + Zähler ab 1. Derselbe Dateischlüssel wird je Öffnen neu instanziiert; Präfixkollision folgt der 32-Bit-Geburtstagsschranke (≈ 50 % bei ~77 000 Instanzen eines Schlüssels). GCM-SIV begrenzt den Schaden, vermeidbar ist er trotzdem. | `src/crypto.rs:127-135, 232-262` | C | `CR-03` |
| `S-8` | P2 | `OsRng.fill_bytes` panikt bei Entropiefehler (Zero-Panic). | `src/crypto.rs:128,149,194` | C | `CR-03` |
| `S-9` | P2 | `integrity_key()` liefert ein nacktes `[u8; 32]`; Kopien bleiben im Speicher. | `src/crypto.rs:206` | C | `CR-03` |

### 2.2 Schnittstellen, Logik, Fehlermodell

| ID | Prio | Befund | Beleg | Art | Paket |
| --- | --- | --- | --- | --- | --- |
| `A-1` | P1 | **Das WAL-MAC-Layout existiert zweimal:** Schreiben im Store (`compute_checksum_v3/_v2`), Prüfen im Crate. Drift bricht jedes Replay. | `crates/contextra-store/src/wal/encode.rs:155-225`; `src/wal_crypto.rs:149-314` | C | `CR-04`, `CR-05` |
| `A-2` | P1 | `WalEntrySnapshot` erlaubt ungültige Zustände (`op_type: u8`, Felder je Op ungenutzt und unauthentisiert) und erzwingt Kopien von Key/Value. | `src/wal_crypto.rs:80-89` | C | `CR-04` |
| `A-3` | P1 | Fehlerbrücke verliert Typen: `WalTruncationDetected` → `Crypto(String)`; `Storage(NotFound)` → `Crypto("storage or I/O error: …")`. | `src/error.rs:55, 68-76` | P | `CR-02` |
| `A-4` | P2 | `IntegrityVerifier::new` akzeptiert einen leeren Schlüssel und scheitert erst beim ersten Record. | `src/wal_crypto.rs:115` | P | `CR-04` |
| `A-5` | P2 | `emergency_wipe(&mut self)` ist bei `Arc<KeyManager>` nicht aufrufbar und im einzigen Aufrufer (`McpSandbox::drop`) gleichbedeutend mit `drop`. `wiped: AtomicBool` und `OnceLock` sind dadurch Komplexität ohne Nutzen. | `src/crypto.rs:81-86, 274-279`; `crates/contextra-mcp/src/sandbox.rs:454` | C | `CR-03` |
| `A-6` | P2 | Ungenutzte Fläche: `export_dek` (0 Konsumenten), `try_new_random_salt` (nur Tests), Varianten `Encryption/Decryption/Aead/IntegrityViolation/Storage` weitgehend ohne Erzeuger; Entschlüsselungsfehler heißen `Crypto(String)`. | `rg` über `crates/` | B | `CR-02`, `CR-03` |
| `A-7` | P2 | `McpSandbox` leitet seinen Sitzungsschlüssel über eine hex-kodierte Zufalls-„Passphrase“ ab. | `crates/contextra-mcp/src/sandbox.rs:290-300, 463-470` | C | `CR-03` |

### 2.3 Hygiene, Tests, Dokumentation

| ID | Prio | Befund | Paket |
| --- | --- | --- | --- |
| `H-1` | P0 | Fuzz-Manifest nicht parsebar (`B-04`). | `CR-01` |
| `H-2` | P1 | `contextra-ports` ist Dependency ohne jede Nutzung in `src/`, `tests/`, `benches/`. | `CR-01` |
| `H-3` | P2 | Dev-Deps `contextra-testkit`, `tempfile`, `loom` ungenutzt; `tokio` (full) nur für zwei Thread-Tests und deshalb Wrapper-Ausnahme in `/deny.toml`. | `CR-01` |
| `H-4` | P1 | `README.md`: Beispiel nutzt gelöschte Module (`aead`, `dek`, `secret`), Reife `stable`, „keine internen Abhängigkeiten“. `API.md`: falsche HKDF-Info (`contextra-wal-integrity-v1`, richtig `contextra-hmac-sha256-key`), falsche Snapshot-Felder, falsche `WalHmac`-Längenregel, IST-Spalte der Features veraltet. `src/lib.rs`: falsche Konsumentenliste. `src/crypto.rs`: Prozess-Kommentarblöcke (`REVIEW-PASS[n/3]`). `AGENTS.md` verweist auf fehlende `STATUS.md`/`SPEC.md`. | `CR-01`, `CR-09` |
| `H-5` | P2 | Tests doppelt (Nonce-Eindeutigkeit 4×), `rfc_vectors.rs` prüft Fremd-Crates statt unserer API, keine Golden-Vektoren für Persistenzformate; Einbindung per `#[path]`-Liste. | `CR-02`, `CR-09` |
| `H-6` | P2 | `NEU-CR-1`: `0600` für `.wal_integrity_key` ist im Store bereits implementiert (`wal/hmac.rs`, `read_key_file`). Offen bleibt nur `Zeroizing` (`S-9`). Datei-I/O gehört nicht in dieses Crate. | `TASKS.md` bereinigen (`CR-01`) |

---

## 3. Verbindliche Entscheidungen

| ID | Entscheidung | Begründung / verworfene Alternative |
| --- | --- | --- |
| `DEC-01` | Das Crate besitzt **alle** kryptographischen Byte-Layouts: WAL-MAC (V2/V3), Block-AAD, Schlüsselheader. Store und MCP bauen keine MAC-Eingaben selbst. | Eine Quelle, ein Golden-Test. |
| `DEC-02` | WAL-API arbeitet auf geborgten, typisierten Records; der HMAC-Zustand wird einmal je Schlüssel vorbereitet und geklont. | Gemessen §1.1. |
| `DEC-03` | Verifier-Zustand ist ein unteilbarer `ChainCursor { last_hmac, last_seq }`. Einzel-Setter entfallen. | Schließt `S-4` durch den Typ. |
| `DEC-04` | Nonce = (96-Bit-Zufallsbasis je Instanz + Zähler) mod 2⁹⁶; Limit 2⁴⁸ Seals je Instanz. Format unverändert (Nonce steht beim Chiffrat), keine Migration. | Rein zufällige Nonce je Nachricht verworfen: Syscall je Block. |
| `DEC-05` | `KeyManager` ist nach Konstruktion unveränderlich: Cipher als Feld, kein `wiped`, kein `OnceLock`, Löschen = `Drop`. | `A-5`. |
| `DEC-06` | `aes` und `polyval` werden direkte Abhängigkeiten mit Feature `zeroize`. `hmac`/`sha2` 0.10 löschen ihren internen Zustand nicht; das wird als Grenze dokumentiert, nicht kaschiert. | `S-2`. Eigene Krypto bleibt verboten. |
| `DEC-07` | Zufall: crate-privater Trait `Entropy` (Produktion: `OsRng::try_fill_bytes`). `contextra_ports::Rng` wird **nicht** verwendet (unfehlbar, laut Doku nicht für Schlüssel). Kante `ports` entfällt. | `S-8`, `H-2`. Tests injizieren deterministische Quelle. |
| `DEC-08` | Schlüsselhülle nach `D-63` liegt hier, I/O-frei: Crate liefert und liest 94 Byte, der Store persistiert. | Ring 0 ohne I/O. |
| `DEC-09` | `CryptoError` ≤ 24 B, ohne `Storage`-Variante; Brücke nutzt `.into()` und ist damit vor und nach `F1.3` (`Box<str>`) gültig. | Alte Abhängigkeit „WP-04 wartet auf `types`“ entfällt. |
| `DEC-10` | Primitive bleiben RustCrypto. `aws-lc-rs`/`ring` werden nicht eingeführt: C-Build, zusätzliche Supply-Chain-Fläche (`R-7`). Ein Leistungsvergleich mit ihnen wurde **nicht** gemessen; es wird kein Überlegenheitsanspruch erhoben. | |
| `DEC-11` | Keine Cargo-Features. V2/V1-Lesepfade bleiben immer kompiliert (Regel 3); das Gate für den Legacy-Schlüssel bleibt im Store (`legacy-wal-key`). | |
| `DEC-12` | Loom ist **nicht anwendbar**: Nach `CR-03` ist der einzige geteilte Zustand ein `AtomicU64::fetch_update` ohne abhängige Speicherzugriffe. Nachweis: Thread-Test auf Eindeutigkeit. Runner führt `loom__crypto` als „n/a“ mit dieser Begründung, nicht als `SKIPPED`. | |

---

## 4. Zielarchitektur

### 4.1 Module

```text
src/
├── lib.rs              Re-Exports, Crate-Doku, #![forbid(unsafe_code)]
├── error.rs            CryptoError, WalViolation, WalFault, HeaderFault, Brücke
├── entropy.rs          pub(crate) trait Entropy, OsEntropy
├── labels.rs           pub(crate) alle HKDF-/HMAC-Domain-Strings (einzige Stelle)
├── kdf.rs              hkdf_expand, ledger_mac
├── crypto.rs           KeyManager (AEAD, Teilschlüssel), NonceSeq, BlockAad
├── key_header.rs       CKH1: create / adopt_legacy / open / rewrap (Argon2id)
├── wal_crypto/
│   ├── mod.rs          Re-Exports, WalHmac (Übergang, entfällt in CR-05)
│   ├── record.rs       WalOpRef, WalRecordRef, WalFormat
│   ├── mac.rs          WalMacKey (einziges MAC-Layout)
│   └── chain.rs        ChainCursor, ChainLink, ChainVerifier
└── wal_completeness.rs HighWaterMarkProbe
```

Öffentliche Modulpfade `crypto`, `wal_crypto`, `wal_completeness` bleiben (Konsumenten importieren sie). Obergrenze: **≤ 1 100 Zeilen** Produktionscode, je Datei ≤ 300; Unit-Tests je Modul ≤ 150 Zeilen, alles Weitere nach `tests/`. Das hebt die Zielgröße „~830 LOC“ an (Schlüsselhülle `D-63`), siehe `E-48`.

Abhängigkeitsrichtung intern: `labels, entropy, error` ← `kdf` ← `crypto` ← `key_header`; `wal_crypto` ← `error, labels`; `wal_completeness` ← `error`. `wal_crypto` kennt `crypto` nicht; die Brücke ist `KeyManager::wal_mac_key()`.

### 4.2 Abhängigkeiten (Soll)

```toml
[dependencies]
thiserror = { workspace = true }
sha2 = "0.10"
hmac = "0.12"
hkdf = "0.12"
aes-gcm-siv = "0.11"
aes = { version = "0.8", features = ["zeroize"] }
polyval = { version = "0.6", features = ["zeroize"] }
argon2 = { version = "=0.5.3", default-features = false, features = ["alloc", "zeroize"] }  # ab CR-08
crc32fast = { workspace = true }                                                          # ab CR-08
subtle = "2.6"
rand = { workspace = true }
zeroize = { version = "1.8.2", features = ["zeroize_derive"] }
contextra-types = { workspace = true }

[dev-dependencies]
proptest = "1.4"
criterion = { workspace = true }
```

In `/Cargo.toml` ergänzen: `[profile.dev.package.argon2]` und `[profile.dev.package.blake2]` mit `opt-level = 3` (sonst werden verschlüsselte Debug-Tests unbrauchbar langsam).

### 4.3 `crypto`

```rust
pub const NONCE_LEN: usize = 12;
pub const TAG_LEN: usize = 16;
pub const SEALED_OVERHEAD: usize = NONCE_LEN + TAG_LEN;

pub struct KeyManager { key: Zeroizing<[u8; 32]>, cipher: Aes256GcmSiv, nonces: NonceSeq }

impl KeyManager {
    /// Alt-Ableitung (HKDF). Nur für Migration, Bestandsfixtures und Tests.
    pub fn try_new(passphrase: &str, salt: &[u8]) -> Result<Self>;
    /// Zufälliger Schlüssel (Sitzungen, Sandbox).
    pub fn generate() -> Result<Self>;
    pub fn from_dek(dek: Zeroizing<[u8; 32]>) -> Result<Self>;
    pub fn derive_file_key(&self, file_id: &[u8]) -> Result<Self>;
    pub fn integrity_key(&self) -> Result<Zeroizing<[u8; 32]>>;
    pub fn wal_mac_key(&self) -> Result<WalMacKey>;

    /// Hängt `nonce ‖ ct ‖ tag` an `out` an. Bei Fehler hat `out` wieder die alte Länge,
    /// der angehängte Klartext ist vorher genullt.
    pub fn seal_into(&self, aad: &[u8], plaintext: &[u8], out: &mut Vec<u8>) -> Result<()>;
    pub fn open(&self, aad: &[u8], frame: &[u8]) -> Result<Vec<u8>>;

    /// Bestandsformat (leeres AAD); dünne Wrapper über denselben Kern.
    pub fn encrypt_auto_nonce(&self, data: &[u8]) -> Result<(Vec<u8>, [u8; 12])>;
    pub fn decrypt_auto_nonce(&self, ct: &[u8], nonce: &[u8; 12]) -> Result<Vec<u8>>;
}
// Debug: nur "KeyManager { key: ***REDACTED*** }"

/// Kanonisches AAD für SSTable-Blöcke ab Format V5.
pub struct BlockAad(Vec<u8>);
impl BlockAad {
    pub fn sstable_v5(file_id: &[u8], block_offset: u64) -> Result<Self>;
    pub fn as_bytes(&self) -> &[u8];
}
```

Nonce-Kern (Reihenfolge `Relaxed` genügt, es hängt kein weiterer Speicher daran):

```rust
const MASK96: u128 = (1u128 << 96) - 1;
const MAX_SEALS: u64 = 1 << 48;

struct NonceSeq { base: u128, used: AtomicU64 }
impl NonceSeq {
    fn next(&self) -> Result<[u8; 12]> {
        let n = self.used
            .fetch_update(Relaxed, Relaxed, |n| (n < MAX_SEALS).then(|| n + 1))
            .map_err(|_| CryptoError::NonceExhausted)?;
        let [_, _, _, _, nonce @ ..] = (self.base.wrapping_add(u128::from(n)) & MASK96).to_be_bytes();
        Ok(nonce)
    }
}
```

Eingabegrenzen (unverändert): `passphrase` nicht leer; `salt`, `file_id` 1…10 000 Byte; als `const MAX_CONTEXT_LEN` einmal definiert.

### 4.4 `wal_crypto`

```rust
pub enum WalFormat { V2 /* nur Bestandslesen */, V3 }

#[derive(Clone, Copy)]
pub enum WalOpRef<'a> {
    Put { key: &'a [u8], value: &'a [u8] },
    Delete { key: &'a [u8] },
    TxEnd { committed: bool },
}   // Debug manuell: nur Op-Name und Längen

#[derive(Clone, Copy, Debug)]
pub struct WalRecordRef<'a> { pub tx_id: u64, pub seq_no: u64, pub op: WalOpRef<'a> }

pub struct WalMacKey(Hmac<Sha256>);            // Zustand nach b"contextra-wal-v1"
impl WalMacKey {
    pub fn from_bytes(key: &[u8; 32]) -> Result<Self>;
    pub fn mac(&self, format: WalFormat, prev: &[u8; 32], rec: &WalRecordRef<'_>) -> Result<[u8; 32]>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChainCursor { last_hmac: [u8; 32], last_seq: Option<u64> }
impl ChainCursor { pub const GENESIS: Self; pub fn last_hmac(&self) -> &[u8; 32]; pub fn last_seq(&self) -> Option<u64>; }

pub struct ChainLink { pub checksum: [u8; 32], pub prev_hmac: [u8; 32] }

pub struct ChainVerifier { key: WalMacKey, cursor: ChainCursor }
impl ChainVerifier {
    pub fn new(key: WalMacKey) -> Self;
    pub fn resume(key: WalMacKey, cursor: ChainCursor) -> Self;   // Schlüsselwechsel
    pub fn cursor(&self) -> ChainCursor;
    pub fn verify(&mut self, format: WalFormat, rec: &WalRecordRef<'_>, link: &ChainLink, offset: u64) -> Result<()>;
    /// V1 hat keine prüfbare MAC. Übernimmt den Zustand ohne jede Authentisierung.
    pub fn accept_unauthenticated_v1(&mut self, seq_no: u64, checksum: [u8; 32]);
}
```

Prüfreihenfolge in `verify` (identisch zum Ist): (1) `seq ≤ last` → `NonMonotonicSeq`; (2) `seq > last.saturating_add(1)` → `SeqGap`; (3) MAC berechnen; (4) `checksum` **und** `prev_hmac` mit `ct_eq`, Ergebnisse als `Choice` mit `&` verknüpfen (kein Kurzschluss); (5) erst dann Cursor fortschreiben. Ein Fehler lässt den Cursor unverändert. Die dichte Sequenzregel bleibt (Register, `test_sequence_number_gap_rejected`); die Gap-Regel `D-56` (Torn Tail vs. Korruption) ist Store-Logik.

Referenzkern `mac` (als Prototyp über 1 200 Fälle gegen die heutige Verifikation äquivalent):

```rust
let mut m = self.0.clone();
m.update(prev);
m.update(&rec.seq_no.to_le_bytes());
if v3 { m.update(&rec.tx_id.to_le_bytes()); }
// field(): bei V3 u32-LE-Länge (try_from, sonst InvalidInput) + Bytes; bei V2 nur Bytes
match rec.op {
    Put { key, value } => { m.update(&[0]); field(&mut m, key)?; field(&mut m, value)?; }
    Delete { key }     => { m.update(&[1]); field(&mut m, key)?; }
    TxEnd { committed }=> { m.update(&[2]); m.update(&[u8::from(committed)]); }
}
```

### 4.5 `wal_completeness`

```rust
pub struct HighWaterMarkProbe { expected: [u8; 32], tail: [u8; 32], seen: bool }
impl HighWaterMarkProbe {
    pub fn new(expected: [u8; 32]) -> Self;        // expected == 0³² gilt als gesehen (Genesis)
    pub fn observe(&mut self, record_hmac: &[u8; 32]);
    /// `retired_anchor`: vom Aufrufer dauerhaft gespeicherte Marke, bis zu der WAL-Segmente
    /// nach erfolgreichem Flush gelöscht wurden.
    pub fn finish(self, retired_anchor: Option<&[u8; 32]>) -> Result<()>;
}
```

`Ok` genau dann, wenn die Marke beobachtet wurde **oder** `retired_anchor` ihr gleicht. Alle Vergleiche mit `ct_eq`. Das Vorhandensein von SSTables ist kein Kriterium. Grenze (bleibt dokumentiert): Wer WAL und Manifest konsistent zurücksetzt, wird nicht erkannt.

### 4.6 `key_header` (`D-63`)

```rust
pub const KEY_HEADER_LEN: usize = 94;
pub struct KdfParams { pub m_kib: u32, pub t: u32, pub p: u8 }
impl KdfParams { pub const DEFAULT: Self = Self { m_kib: 65_536, t: 3, p: 1 }; }
pub enum KeyOrigin { Fresh, LegacyAdopted }

pub fn create(passphrase: &str, params: KdfParams) -> Result<([u8; KEY_HEADER_LEN], KeyManager)>;
pub fn adopt_legacy(passphrase: &str, legacy_salt: &[u8], params: KdfParams) -> Result<([u8; KEY_HEADER_LEN], KeyManager)>;
pub fn open(header: &[u8], passphrase: &str) -> Result<(KeyManager, KeyOrigin, KdfParams)>;
pub fn rewrap(header: &[u8], old: &str, new: &str, params: KdfParams) -> Result<[u8; KEY_HEADER_LEN]>;
```

Regeln: Passphrase 1…4 096 Byte. Grenzen für `params`, beim Erzeugen **und** beim Lesen: `m_kib` 19 456…262 144, `t` 2…10, `p` 1…4. Lesereihenfolge: Länge → Magic → CRC → `kdf_id` → Parametergrenzen → erst dann Speicher reservieren → ableiten → entpacken. Argon2 mit eigenem `Vec<argon2::Block>` (`try_reserve_exact`, `hash_password_into_with_memory`), Blöcke danach `zeroize()`. `rewrap` erzeugt neues Salt und neue Nonce, erhält DEK und `kdf_id`. Entpackfehler = `KeyUnwrapFailed` (falsche Passphrase und Manipulation sind nicht unterscheidbar). Billige Testparameter nur über crate-private `#[cfg(test)]`-Funktion; die öffentlichen Grenzen werden nie gelockert.

### 4.7 `error`

```rust
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum CryptoError {
    InvalidInput(Box<str>),
    SealFailed,
    OpenFailed,
    NonceExhausted,
    EntropyUnavailable,
    KdfFailed,
    KeyHeader(HeaderFault),           // Length | Magic | Crc | KdfId | Params
    KeyUnwrapFailed,
    WalCorruption(Box<WalViolation>), // { offset: u64, fault: WalFault }
    WalTruncationDetected(Box<WalTruncation>), // { expected: [u8;32], actual: [u8;32] }
}
pub enum WalFault { NonMonotonicSeq { got: u64, last: u64 }, SeqGap { expected: u64, got: u64 }, MacMismatch { seq: u64 } }
const _: () = assert!(core::mem::size_of::<CryptoError>() <= 24);
```

`Display` von `WalFault` bleibt wortgleich zum Ist (`Duplicate or non-monotonic sequence number {got} (last: {last})`, `Sequence gap detected: expected {expected}, got {got}`, `HMAC mismatch for seq {seq}`). Brücke: `InvalidInput` → `ContextraError::InvalidInput(m.into_string().into())`; `WalCorruption` → `ContextraError::wal_corruption(offset, fault.to_string())`; `WalTruncationDetected` → `ContextraError::wal_truncation_detected(expected, actual)`; Rest → `ContextraError::Crypto(e.to_string().into())`. Clippy `useless_conversion` vor `F1.3` an genau diesen Zeilen mit begründetem `#[allow]`.

---

## 5. Persistenzformate und Golden-Vektoren

Alle Werte unten wurden aus dem heutigen Code bzw. dem Prototyp erzeugt und **unabhängig in Python** (`hmac`, `cryptography` AES-GCM-SIV, `argon2-cffi`, `zlib`) nachgerechnet: 11/11 identisch. Sie sind Regressionsanker (der `CKH1`-Vektor wird öffentlich über `open` geprüft, die Erzeugung mit fester Entropie im Unit-Test) und dürfen nur mit Erratum und Migration geändert werden.

### 5.1 Ableitungen

| Zweck | Konstruktion |
| --- | --- |
| Alt-Hauptschlüssel | HKDF-SHA256(salt, passphrase), info `contextra-aes-256-gcm-key` |
| Dateischlüssel | HKDF-Expand(PRK = Schlüssel), info `contextra-file-key-v1:` ‖ u32le(len) ‖ file_id |
| WAL-Integritätsschlüssel | HKDF-Expand(PRK = Schlüssel), info `contextra-hmac-sha256-key` |
| WAL-MAC-Domain | erster HMAC-Block `contextra-wal-v1` |
| Block-AAD V5 (neu) | `ctx-sst-block-v5` ‖ u32le(len) ‖ file_id ‖ u64le(offset) |
| Versiegelter Frame | `nonce[12] ‖ ct ‖ tag[16]` |

### 5.2 `CKH1` (94 Byte)

| Offset | Feld |
| --- | --- |
| 0..4 | `CKH1` |
| 4 | `kdf_id`: `1` = Argon2id v1.3, frischer DEK · `2` = Argon2id v1.3, DEK aus Alt-HKDF übernommen |
| 5..9 / 9..13 / 13 | `m_kib` u32le / `t` u32le / `p` u8 |
| 14..30 | Salt |
| 30..42 | Nonce |
| 42..90 | `wrapped_dek` (AES-256-GCM-SIV, Schlüssel = Argon2id-KEK, **AAD = Bytes 0..30**) |
| 90..94 | CRC-32 IEEE über 0..90, u32le |

### 5.3 Golden-Vektoren

WAL-MAC: Integritätsschlüssel `11`×32, `prev` = 0³², `seq_no=1`, `tx_id=7`; Put(`key`,`value`), Delete(`key`), TxEnd(true).

```text
v3 put    20b31778c9863e40c4e2735d440454266cb6d105723ce3b4f77f8050f4f9dc1c
v3 del    49fdc55ef0d055f9b1e3629fa587940b760f19cacfd4457f4616f8599c8b7fff
v3 txend  cc2f34359dc0538b5fd262518149cc53b8f73e7a84eb6d52d84de6fa766716c0
v2 put    dbfa04cbb8fd9fa55df82259f3406378d1df193340b64d89893f9a9bf58bf64e
v2 del    f63bb1eb3fb507639f5349a471a5d03adacdb7da544a470110f986ed3a5e0fd7
v2 txend  7229c5945d37ab325d82b316a6213097456c6c723d76cec9954443c72655016d
```

Schlüssel: `try_new("correct horse", b"0123456789abcdef")`, `file_id = b"wal-1"`.

```text
master               df33c9c8134b09af2be7192e880a621a7a5292203e8bfea7c1cb016265577446
integrity(master)    dc27c8641a87d735e4e608be6954e960c7fd0c41d627e9aced20b256c88125f7
file_key(wal-1)      728e04ab60c7d3b4ef00df449395b6f94c4233a880a3e8bd71c9186f2d5bd1a1
integrity(file_key)  b1aa4f0d1df864bb3786d9540e7a60dc9fb577b814a9cb68f388abc002a58466
```

`CKH1`: `kdf_id=1`, Defaults, Salt `22`×16, Nonce `33`×12, DEK = `master` von oben, Passphrase `correct horse`:

```text
434b483101000001000300000001222222222222222222222222222222223333
3333333333333333333323d5d5669056c574346f5217ba11fd3ed3ca75d3d89e
3741cc3f43936336b4fa55266a6014bcec222b9c234d0192fb598e596494
```

Zusätzlich Pflicht: RFC-8452-Vektor C.2 (8 Byte Klartext) über `from_dek(01 00…)` + `decrypt_auto_nonce` mit Nonce `03 00…` (prüft **unsere** API).

---

## 6. Arbeitspakete

Regeln: ein Paket = ein PR (`AGENTS.md` Regel 10), Rot vor Grün, jedes neue Gate einmal absichtlich brechen (`R-12`). Pakete mit Konsumentenänderung nennen die Dateien vollständig.

```text
CR-01 ──► CR-02 ──► CR-03 ──► CR-04 ──► CR-05
                      │                   │
                      │                   └──► CR-07 (F1.4, mit store)
                      ├──► CR-06 (F1.4, SSTable V5)
                      └──► CR-08 (F1.6)
CR-09 zuletzt (Konsolidierung, Messung, Abschluss)
```

| Paket | Phase | Prio | Befunde | Konsumentenänderung |
| --- | --- | --- | --- | --- |
| `CR-01` Hygiene und Fuzz | `F0.5` | P0 | `H-1`–`H-4`, `H-6` | `/deny.toml`, `capabilities.toml` |
| `CR-02` Golden-Netz und Fehlermodell | `F1.3`-unabhängig | P1 | `A-3`, `A-6`, `H-5` | store (Match-Arme) |
| `CR-03` Schlüsselhygiene | `F1.4` | P0 | `S-2`, `S-7`–`S-9`, `A-5`–`A-7` | store, mcp |
| `CR-04` WAL-Kern (additiv) | `F1.4` | P1 | `A-1`, `A-2`, `A-4`, `S-4` | keine |
| `CR-05` Store-Umstellung, Alt-API löschen | `F1.4` | P1 | `A-1`, `S-4`, `S-5` | store |
| `CR-06` AAD-Versiegelung | `F1.4` | P1 | `S-3` | keine (Store folgt §9) |
| `CR-07` High-Water-Mark | `F1.4` | P0 | `S-1` | store (Manifest) |
| `CR-08` Schlüsselhülle | `F1.6` | P1 | `S-6` | store, `/Cargo.toml` |
| `CR-09` Konsolidierung und Messung | `F4.1`-Vorlauf | P2 | `H-4`, `H-5` | Runner |

`CR-07` ist P0, hängt aber an `CR-05` und einer Manifeständerung. Der rote Store-Test (`CR-07` Schritt 1) wird **sofort** angelegt und in `TASKS.md` als offener P0 geführt.

### `CR-01` — Hygiene und Fuzz-Manifest

**Dateien:** `Cargo.toml`, `fuzz/Cargo.toml`, `fuzz/fuzz_targets/*`, `src/lib.rs`, `README.md`, `API.md`, `AGENTS.md`, `TASKS.md`, `capabilities.fragment.toml`, `/capabilities.toml`, `/deny.toml`, `docs/SPEC.md` (§3.1, Anhang A).

1. Rot: `cargo metadata --manifest-path crates/contextra-crypto/fuzz/Cargo.toml --no-deps` scheitert.
2. `fuzz/Cargo.toml`: `[lints] workspace = true` entfernen; Dependencies `contextra-types`, `-ports`, `-testkit` entfernen.
3. Seed-Korpus `fuzz/corpus/wal_hmac_chain_verify_fuzz/`: gültige Kette, abgeschnittene Kette, vertauschte Einträge.
4. `Cargo.toml`: `contextra-ports`, Dev-Deps `contextra-testkit`, `tempfile`, `loom`, `tokio` entfernen; die zwei `#[tokio::test]` (`src/crypto.rs`, `tests/nonce_stress.rs`) auf `std::thread::scope` umstellen; `cfg(not(loom))` in `tests/integration.rs` entfernen.
5. `/deny.toml`: Wrapper-Eintrag `contextra-crypto` unter `tokio` streichen.
6. Abhängigkeit synchron (Regel 2): `capabilities.toml` `may_depend_on = ['contextra-types']`, Beschreibung „Schlüsselverwaltung, AEAD, WAL-Integrität“; `docs/SPEC.md` §3.1 und `E-48`. `capabilities.fragment.toml` angleichen.
7. Doku: `README.md`-Beispiel durch Einbindung eines kompilierenden Beispiels ersetzen (`#![doc = include_str!("../README.md")]` als Doctest); `API.md` laut `H-4` korrigieren; `src/lib.rs`-Kopf: Konsumenten = `store`, `mcp`; `FILE-CONTEXT`- und `REVIEW-PASS`-Blöcke löschen; `AGENTS.md`: Verweise auf `STATUS.md`/`SPEC.md` entfernen; `TASKS.md`: `NEU-CR-1`, `loom__crypto` gemäß `H-6`, `DEC-12` ersetzen durch `CR-xx`.

**Gate:** `cargo fuzz build` und 60 s Smoke ohne Crash; `cargo tree -p contextra-crypto -e normal,dev` ohne `contextra-ports`/`tokio`; `cargo test -p arch-tests` (bzw. `tests/arch`), `cargo deny check`, `cargo test --doc -p contextra-crypto`.

### `CR-02` — Golden-Netz und Fehlermodell

1. Zuerst, gegen unveränderten Code: `tests/integration/format_golden.rs` mit §5.3 (ohne `CKH1`). Muss sofort grün sein.
2. Rot: `truncation_maps_to_typed_variant`, `error_size_le_24`.
3. `src/error.rs` auf §4.7 umbauen; `KeyHeader`/`KdfFailed` erst in `CR-08`. `WalFault` ist `#[non_exhaustive]` und trägt bis `CR-05` zusätzlich `UnsupportedOp(u8)` (Display `Unsupported op_type {n}`) für die Alt-API. `verify_wal_chain_completeness` liefert die Variante mit Hashes.
4. Konsumenten: `rg -n 'CryptoError::' crates/contextra-{store,mcp}` und Match-Arme anpassen.

**Gate:** `./scripts/verify.sh -p contextra-crypto`; `cargo test -p contextra-store --locked`; `cargo check -p contextra-mcp --all-targets --locked`.

### `CR-03` — Schlüsselhygiene

1. Rot: Compile-Assert `fn z<T: zeroize::ZeroizeOnDrop>() {} z::<aes::Aes256>();` · `nonce_base_uses_96_bits` (deterministische `Entropy`) · `entropy_failure_is_error_not_panic`.
2. `Cargo.toml`: `aes`, `polyval` mit `zeroize`.
3. `entropy.rs`, `labels.rs`, `kdf.rs` anlegen; `hkdf_expand`/`ledger_mac` verschieben (Re-Export unverändert).
4. `KeyManager` gemäß §4.3: privater Konstruktor `from_parts(key, &mut dyn Entropy)`; `cipher` als Feld; `NonceSeq`; `emergency_wipe`, `wiped`, `OnceLock`, `export_dek`, `try_new_random_salt` und Alias `CryptoKey` entfernen (`inspect_key_bytes_for_test` wird `pub(crate)` unter `#[cfg(test)]`; die Golden-Werte `master` und `file_key` prüft ein Unit-Test darüber, die `integrity`-Werte der Integrationstest); `generate`, `from_dek` ergänzen; `integrity_key` → `Zeroizing`.
5. `mcp/src/sandbox.rs`: `KeyManager::generate()`; `generate_sandbox_crypto_material`, `mod hex` und `emergency_wipe`-Aufruf entfernen; ungenutzte Dep `rand` dort prüfen.
6. `store`: `get_integrity_key`, `load_or_create_integrity_key*`, `fallback_integrity_key` auf `Zeroizing<[u8; 32]>` (`wal/hmac.rs`, `wal/mod.rs`, `wal/io.rs`, `wal/replay.rs`); Key-Puffer beim Lesen der Datei ebenfalls `Zeroizing`.

**Gate:** alle drei Crates grün; `format_golden` unverändert grün; Bench `derive_file_key` ≤ 1,1× Basis.

### `CR-04` — WAL-Kern (additiv)

1. Rot: `handoff_keeps_sequence_guard` (heute rot, `S-4`), `record_debug_redacts_payload`.
2. `wal_crypto/` gemäß §4.4 neben der Alt-API anlegen; `KeyManager::wal_mac_key`.
3. Differenzial-Property (≥ 10 000 Fälle): `WalMacKey::mac` == Alt-Pfad für V2 und V3; `ChainVerifier` und `IntegrityVerifier` liefern dasselbe Urteil über zufällig mutierte Ketten.
4. Alt-`IntegrityVerifier` intern auf das neue Layout umleiten (crate-privater `WalMacKey`-Konstruktor für Schlüssel beliebiger Länge 1…10 000, nur bis `CR-05`), damit im Crate nur noch ein Layout existiert. Der Differenzialtest aus Schritt 3 wird vor der Umleitung grün ausgeführt; danach sichern die Golden-Vektoren.

**Gate:** Differenzial und Golden grün; Bench `wal_mac_v3/64` ≤ 0,70× der Basis „`WalHmac` + Snapshot-Kopie“, `/4096` ≤ 0,70×.

### `CR-05` — Store-Umstellung und Alt-API löschen

**Store-Dateien:** `src/wal/{encode,replay,io,hmac}.rs`, `src/wal/tests/{hmac_tests,replay_tests,encode_tests}.rs`.

1. `WalOp::as_record_ref(seq_no)` im Store; `compute_checksum_v3/_v2` rufen nur noch `WalMacKey::mac` (Signatur darf `&WalMacKey` nehmen; ein Schlüsselobjekt je Batch, nicht je Eintrag).
2. Replay-Pfade: `ChainVerifier`; Legacy-Fallback = `ChainVerifier::resume(legacy, verifier.cursor())`. Die drei duplizierten Fallback-Blöcke (`io.rs` ×2, `replay.rs` ×1) in **eine** Funktion `verify_with_legacy_fallback` zusammenführen.
3. Crate: `WalHmac`, `IntegrityVerifier`, `WalEntrySnapshot`, `skip_hmac_verify_legacy`, Setter löschen; Beispiel, Fuzz-Target, Tests auf neue API.

**Gate:** `cargo test -p contextra-store --locked` inkl. `format_golden_compat`, `wal_replay_parity`, Feature `legacy-wal-key`; `rg 'WalHmac|IntegrityVerifier|WalEntrySnapshot' crates --glob '*.rs'` leer.

### `CR-06` — AAD-Versiegelung

1. Rot: `relocated_frame_is_rejected` (Seal mit `BlockAad(f, 0)`, Open mit Offset 4096 → `OpenFailed`).
2. `seal_into`, `open`, `BlockAad` gemäß §4.3; In-place über `encrypt_in_place_detached` und `get_mut`-Bereiche, ohne Indexierung. Alt-Methoden delegieren.
3. Property: Roundtrip; jedes Bitflip in AAD, Nonce, CT, Tag → `OpenFailed`; `seal_into` erhält vorhandenes Präfix; Frames < 28 Byte → `InvalidInput`.

**Gate:** Bench `seal_into/1MiB` ≤ 1,0× `encrypt_auto_nonce` + Frame-Kopie; Golden grün.

### `CR-07` — High-Water-Mark

1. Rot (Store): Daten schreiben → flush → weitere Commits → WAL-Tail hinter der Marke bis vor sie abschneiden → Öffnen **muss** `WalTruncationDetected` liefern. Gegenprobe: reguläre Segmentlöschung nach Flush öffnet fehlerfrei.
2. Crate: `HighWaterMarkProbe` (§4.5) mit Wahrheitstabellen-Test; `verify_wal_chain_completeness` löschen.
3. Store: Manifestfeld `retired_hwm`, dauerhaft im selben Manifest-Commit **vor** dem Löschen von Segmenten. `recovery.rs`: `observe` je Record, `finish(retired_hwm)`; die SSTable-Ausnahme entfällt.
4. Migration (Regel 3): Manifest ohne `retired_hwm` und mit SSTables wird genau einmal wie bisher akzeptiert (Warnung `hwm_unverified_legacy_manifest`), danach wird das Feld geschrieben. Fixture alt/neu, `CrashVfs` zwischen Manifest-Commit und Segmentlöschung.

**Gate:** Rot-Test grün, Crash-Test grün, `cargo test -p contextra-store --features fault-injection`.

### `CR-08` — Schlüsselhülle (`F1.6`)

1. Rot: `CKH1`-Golden (§5.3), Header-Fehlerklassen, Rewrap erhält DEK, `adopt_legacy` entschlüsselt einen mit `try_new` versiegelten Frame.
2. `key_header.rs` gemäß §4.6; Dependencies und Profile gemäß §4.2.
3. Fuzz-Target `key_header_parse_fuzz`: `open` mit beliebigen Bytes; um die KDF-Kosten zu umgehen, ist der Parser eine eigene Funktion `parse(&[u8]) -> Result<ParsedHeader>`, unter `cfg(fuzzing)` öffentlich.
4. Store-Protokoll (`lsm/recovery.rs`, `lsm/engine.rs`), Ableitung in `spawn_blocking`:

| Vorgefunden | Aktion |
| --- | --- |
| `keys.hdr` | `open`; ein verbliebenes `SALT` löschen + `sync_dir` |
| nur `SALT` | `adopt_legacy` → `write_atomic(keys.hdr)` → `sync_dir` → `SALT` löschen → `sync_dir` |
| leeres Verzeichnis | `create` → `write_atomic` → `sync_dir` |
| nicht leer, beides fehlt | Fehler, nichts anlegen |

Crash an jeder Stelle führt in eine Zeile der Tabelle. `keys.hdr` zählt für `directory_is_pristine` wie `SALT`. Checkpoint/Restore kopiert `keys.hdr`.

5. **Ehrliche Garantie:** Bei `LegacyAdopted` ist der DEK weiterhin aus Passphrase + altem Salt berechenbar. Das Entfernen von `SALT` nimmt späteren Kopien diesen Weg; für vorhandene Backups, Snapshots oder Medienreste gilt das nicht. `contextra doctor` meldet die Herkunft. Kein Text behauptet Argon2-Schutz für solche Altkopien.
6. Gate-Skript: Produktionscode außerhalb der Migration ruft `KeyManager::try_new` nicht auf.

**Gate:** Fixture alt/neu, Crash-Matrix zwischen allen Schritten, Ableitung ≤ 1 s auf R1 (Probe: ≈ 0,13 s), Fuzz 60 s.

### `CR-09` — Konsolidierung und Messung

1. Tests auf §7 umziehen, Altdateien löschen; jede gelöschte Prüfung ist in der Zuordnungstabelle §7.2 nachgewiesen.
2. Benches §8, Beispiel auf neue API (`seal_into`/`open`, `ChainVerifier`).
3. `API.md` neu aus §4/§5; `README.md`, `AGENTS.md`, `TASKS.md`, `PLAN.md` synchron; `tools/generate_interface_spec.py` Zeile 55 und 508 („Deletion-Proofs“) berichtigen.
4. `cargo llvm-cov -p contextra-crypto`: Zeilen ≥ 95 %; `cargo mutants -p contextra-crypto`: keine überlebende Mutante in `wal_crypto/`, `key_header.rs`, `NonceSeq` (fehlende Werkzeuge im Bericht als nicht gelaufen ausweisen).

---

## 7. Testarchitektur

### 7.1 Zielbild: Unit-Tests + **ein** Integrationsbinary

```text
tests/integration/main.rs        (mod-Deklarationen, keine #[path]-Liste)
├── kat.rs              RFC 8452 über KeyManager; RFC 5869/4231 über hkdf_expand/ledger_mac
├── format_golden.rs    §5.3
├── aead.rs             Roundtrip, Manipulation, AAD, Grenzen, 0 B / 16 MiB
├── derivation.rs       Domänentrennung, Determinismus, file_id-Grenzen
├── nonce.rs            1 × 1 Mio. parallel über std::thread::scope; Instanzisolation
├── wal_chain.rs        Lücke, Duplikat, Umordnung, Handoff, Cursor unverändert bei Fehler, V1/V2
├── completeness.rs     Wahrheitstabelle HighWaterMarkProbe
├── key_header.rs       Fehlerklassen, Grenzen, Rewrap, Adoption
├── errors.rs           Brücke je Variante, Größen-Assert, keine Geheimnisse in Display/Debug
└── props.rs            Roundtrip, Bitflip, V3 kollisionsfrei, V2-Kollision als dokumentierte Grenze
```

`Cargo.toml`: `[[test]] name = "integration" path = "tests/integration/main.rs"`. Testdateien beginnen nicht mit generischen Textblöcken; Namen beschreiben das Verhalten.

### 7.2 Zuordnung Alt → Neu

| Alt | Neu |
| --- | --- |
| `rfc_vectors.rs` | `kat.rs` |
| `nonce_reuse.rs`, `nonce_stress.rs`, Nonce-Tests in `src/crypto.rs` | `nonce.rs`, `derivation.rs` |
| `namespace_isolation.rs`, `key_separation_and_edge_cases.rs` | `derivation.rs`, `aead.rs` (100-MiB-Test → 16 MiB) |
| `anti_tamper_matrix.rs` | `aead.rs`, `wal_chain.rs` |
| `wal_integrity_audit.rs`, Tests in `src/wal_crypto.rs` | `wal_chain.rs` (Testnamen `test_sequence_number_gap_rejected` bleibt, wird im Register referenziert) |
| `wal_completeness_tests.rs` | `completeness.rs` |
| `proptests.rs`, `proptest_wal_hmac_v2_collision.rs` | `props.rs` |

### 7.3 Invarianten → Nachweis

| Invariante | Nachweis |
| --- | --- |
| `INV-CRYPTO-ZEROIZE-1` | Compile-Asserts `ZeroizeOnDrop` für `aes::Aes256` und Schlüsseltypen; Grenze HMAC/SHA-2 dokumentiert |
| `INV-CRYPTO-CONSTANT-TIME-1` | `rg`-Gate: kein `==`/`!=` auf `hmac`, `checksum`, `tag`, `key` in `src/`; Zeitverhalten wird nicht behauptet, nur die `subtle`-Nutzung |
| Nonce-Eindeutigkeit | `nonce.rs`, Exhaustion bei `MAX_SEALS` |
| Formatstabilität | `format_golden.rs` |
| Zero-Panic, kein `unsafe` | Workspace-Lints, `forbid(unsafe_code)`, Fuzz |
| Keine Klartexte in Ausgaben | `errors.rs`: Kanarienwert in Key/Value/Passphrase taucht in keinem `Debug`/`Display` auf |

### 7.4 Fuzz

`wal_chain_verify_fuzz` (umbenannt), `key_header_parse_fuzz`, `aead_open_fuzz` (`open` mit beliebigen Bytes: nie Panik, nie `Ok`). Alle bauen in CI (§10.1 der SPEC).

---

## 8. Messung

`benches/crypto_benchmarks.rs`, feste Namen (Baselines sind geschützt, Regel 6):

| Gruppe | Größen | Gate (Verhältnis, gleicher Host, CV < 15 %) |
| --- | --- | --- |
| `seal_into` | 4 KiB, 64 KiB, 1 MiB | ≤ 1,05× Basis; 1 MiB ≤ 1,0× |
| `open` | wie oben | ≤ 1,05× |
| `wal_mac_v3` | 64 B, 256 B, 4 KiB | ≤ 0,70× Alt bei 64 B und 4 KiB |
| `wal_replay_chain` | 10 000 Records à 256 B | Durchsatz melden; nach `CR-05` ≤ 0,70× Alt |
| `derive_file_key` | – | ≤ 1,1× |
| `integrity_key` | – | ≤ 1,1× |
| `key_header_open` | Defaults | ≤ 1 s auf R1 (absolut) |

Der alte Bench `hkdf_key_derivation_latency` misst `try_new` und wird `legacy_try_new` genannt. Die Basis („Alt“) wird **vor** `CR-03` mit den neuen Benchnamen aufgenommen und unter `evidence/` abgelegt. R1-Werte entstehen erst auf R1; die Zahlen in §1.1 sind keine Baseline.

---

## 9. Schnittstellenvertrag mit Konsumenten

| Konsument | Muss | Paket |
| --- | --- | --- |
| `store` WAL | MAC nur über `WalMacKey`; ein Cursor je Kette; Fallback über `resume` | `CR-05` |
| `store` Recovery | `HighWaterMarkProbe` + persistiertes `retired_hwm`; keine Ausnahme wegen SSTables | `CR-07` |
| `store` SSTable V5 (`F1.4`/`F3.2`) | Blöcke mit `seal_into(BlockAad::sstable_v5(file_id, offset))`; V4 weiter über `decrypt_auto_nonce`. `file_id` wie bisher der Dateiname; Umbenennen verschlüsselter SSTables bleibt verboten. Test: zwei Blöcke tauschen → Fehler | Store-Paket, in `crates/contextra-store/TASKS.md` eintragen |
| `store` `MFW3`-Frames | bleiben ohne AAD; Reihenfolge sichert die HMAC-Kette im Klartext. Kein Formatwechsel | – |
| `store` Schlüssel | Protokoll aus `CR-08` | `CR-08` |
| `store` Erasure | `hkdf_expand`, `ledger_mac` unverändert | – |
| `mcp` Sandbox | `KeyManager::generate` | `CR-03` |
| `contextra-types` (`F1.3`) | keine Vorbedingung | – |

---

## 10. Normänderungen: Erratum `E-48` (Text zum Eintragen)

Jeder Punkt wird mit dem genannten Paket in `docs/SPEC.md` (und Register) eingetragen, mit `Datei:Zeile`-Beleg am dann gültigen HEAD. Diese Fassung ist die Entscheidungsvorlage; wirksam wird sie mit dem Merge des PR durch den Maintainer.

1. **§3.1 (`CR-01`):** `contextra-crypto` hängt nur noch von `types` ab; Inhalt „`KeyManager`, Schlüsselhülle, WAL-Integrität, `hkdf_expand`/`ledger_mac`“.
2. **§6.8 / `D-63` (`CR-08`):** AAD = Header-Bytes 0..30; `kdf_id` 1/2; Parametergrenzen; `SALT` wird nach dauerhaftem `keys.hdr` gelöscht; Garantiegrenze für übernommene DEKs.
3. **§6.3 (`CR-07`):** Manifestfeld `retired_hwm`; Trunkierungsprüfung unabhängig von SSTables.
4. **§6.4 (`CR-06`):** SSTable V5 bindet jeden verschlüsselten Block per AAD an Datei und Offset.
5. **`D-29` (`CR-09`):** Zielgröße „~830 LOC“ wird ersetzt durch Obergrenze 1 100 Zeilen Produktionscode.

---

## 11. Definition of Done

**Je Paket:** `./scripts/verify.sh -p contextra-crypto` mit Exit 0; bei `pub`-Änderung zusätzlich `cargo test -p contextra-store --locked` und `cargo check -p contextra-mcp --all-targets --locked`; Rot-Lauf im PR-Bericht; `API.md`, `TASKS.md`, `PROGRESS.log` synchron; Bericht nennt nicht gelaufene Prüfungen.

**Crate gesamt:**

- [ ] `S-1`…`S-9`, `A-1`…`A-7`, `H-1`…`H-6` jeweils mit Test oder Gate geschlossen
- [ ] Ein WAL-MAC-Layout im gesamten Workspace
- [ ] Golden-Vektoren §5.3 grün; `MFW2`/`MFW3`-Fixtures lesbar
- [ ] Ein Integrationsbinary; drei Fuzz-Targets bauen; Zeilenabdeckung ≥ 95 %
- [ ] Bench-Gates §8 mit abgelegtem Beleg
- [ ] ≤ 1 100 Zeilen Produktionscode, 0 `unsafe`, 0 Panics, 0 ungenutzte Dependencies
- [ ] Keine Aussage über Garantien jenseits von `AGENTS.md` Regel 8

### Bekannte, bewusst akzeptierte Grenzen

HMAC-/SHA-2-Zustände werden nicht genullt · Swap, Core-Dumps und Compiler-Kopien sind nicht abgedeckt · `V2` ist ohne Längenpräfixe kollisionsfähig und wird nur gelesen · `V1` ist unauthentisiert · konsistentes Zurücksetzen von WAL **und** Manifest ist nicht erkennbar · ohne Passphrase liegt `.wal_integrity_key` neben dem WAL und schützt nur gegen Zufallsfehler.