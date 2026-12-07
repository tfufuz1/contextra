# PLAN — `contextra-crypto`

> Rev. 10 · Stand 2026-12-07 · HEAD `55e121e26` · Ring 0/A · bleibt eigenes Crate (`D-77`: Schlüsselgrenze, Golden-Vektoren)
> Norm: `docs/SPEC.md` §6.3, §6.8; `D-06`, `D-63`, `D-67`, `D-81`.
> Alte Fassung (Befunde `S-*`/`A-*`/`H-*`, Modul-Soll, Golden-Vektoren §5.3, Schrittfolgen `CR-01`…`CR-09`): `git show ad9f3cd99:crates/contextra-crypto/PLAN.md`. **Golden-Vektoren sind normativ.** Bei Arbeit an `CR-02`, `CR-07` oder `CR-08` §5 dort lesen.

## Auftrag

Das Crate besitzt jedes kryptographische Byte-Layout: WAL-MAC, Block-AAD und Schlüsselhülle `CKH1`. Es macht kein I/O. Store und MCP bauen keine MAC-Eingaben selbst.

## Entscheidungen (gelten weiter)

- `DEC-01` Ein Ort je Layout.
- `DEC-03` Der Verifier-Zustand ist ein `ChainCursor { last_hmac, last_seq }`.
- `DEC-04` Nonce = 96-Bit-Basis + Zähler, Limit 2⁴⁸ je Instanz.
- `DEC-05` `KeyManager` ist unveränderlich; Löschen erfolgt per `Drop`.
- `DEC-06` `aes`/`polyval` mit `zeroize`.
- `DEC-07` Eigener `Entropy`-Trait; die Kante zu `ports` entfällt.
- `DEC-08` `CKH1` ist hier implementiert, I/O-frei.
- `DEC-09` `CryptoError` ≤ 24 B.
- `DEC-10` Nur RustCrypto.
- `DEC-11` Keine Features.
- `DEC-12` Loom ist nicht anwendbar.

**Rev. 10 (`D-81`):** Verschlüsselte `MFW5`-Segmente nutzen AES-256-GCM-SIV je Batch-Frame mit `nonce = boot_random[8 B] ‖ frame_counter_u32le[4 B]` und `aad = seg_id:u32le ‖ frame_offset:u64le ‖ prev_tag:[u8; 16]` (kein doppelter HMAC-SHA256-Pass); `MFW3` bleibt Read-Only-Legacy.

## Formate (Kurzform)

- **`MFW5`-Frame-AEAD:** Schlüssel per HKDF-Expand (`contextra-wal-aead-v5`), `nonce[12] ‖ ct ‖ tag[16]`, AAD-Verkettung über `prev_tag` + Manifest-`anchor_tag`/`retired_hwm_seq` (`CR-07`). Legacy-`MFW3`: Domain `contextra-wal-v1`.
- **Dateischlüssel:** info `contextra-file-key-v1:` ‖ u32le(len) ‖ file_id.
- **Block-AAD V5:** `ctx-sst-block-v5` ‖ u32le(len) ‖ file_id ‖ u64le(offset). Frame = `nonce[12] ‖ ct ‖ tag[16]`.
- **`CKH1`** (94 B): Magic, `kdf_id`, Argon2id `m_kib`/`t`/`p`, Salt 16, Nonce 12, `wrapped_dek` 48 (AES-256-GCM-SIV, AAD = Bytes 0..30), CRC-32 über 0..90.

## Arbeit

| ID | `TASKS`-ID | Inhalt | Gate |
| --- | --- | --- | --- |
| `CR-01` | `WP-03` | Fuzz-Manifest baut, Seed-Korpus, Dev-Deps `tokio`/`loom`/`ports` raus | `cargo fuzz build` + 60 s Smoke; `cargo tree` ohne `ports`/`tokio` |
| `CR-02` | `WP-04` | Golden-Netz zuerst, dann Fehlermodell ≤ 24 B | `format_golden` grün |
| `CR-03` | `NEU-CR-1` | Schlüsselhygiene: `Zeroizing`, `Entropy`, `emergency_wipe`/`export_dek` raus; Store- und MCP-Anpassung | `ZeroizeOnDrop`-Assert |
| `CR-04` | – | `wal_crypto/` additiv; Differenzial ≥ 10 000 Fälle gegen Alt-Pfad | `wal_mac_v3` ≤ 0,70× Basis |
| `CR-05` | `V3` | Store auf neue API **mit Batch-Frame**; `WalHmac`, `IntegrityVerifier`, `WalEntrySnapshot` löschen | `rg` leer; `format_golden_compat`, `wal_replay_parity` |
| `CR-06` | – | AAD mit Offset (verschobener Frame ⇒ `OpenFailed`) | Property Bitflip |
| `CR-07` | – | **P0** High-Water-Mark `retired_hwm` im Manifest, vor Segmentlöschung | Rot-Test Tail-Abschnitt ⇒ `WalTruncationDetected`; Crash-Test |
| `CR-08` | `F1.6` | `CKH1`, Migration `SALT` → `keys.hdr` (Tabelle in alter Fassung §6) | Golden `CKH1`, Fuzz `key_header_parse_fuzz` |
| `CR-09` | – | Konsolidierung, ≤ 1 100 Produktionszeilen | Messung |
| `loom__crypto` | – | Runner meldet „n/a“ mit Begründung `DEC-12` | Runner |

## Grenzen

Bei `LegacyAdopted` bleibt der DEK aus Passphrase + altem Salt berechenbar, solange Kopien des alten Salts existieren. Keine Aussage zu Backups oder Medienresten (Regel 8).
