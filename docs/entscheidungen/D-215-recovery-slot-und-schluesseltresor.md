# D-215 — `keys.hdr` v2 mit eigenem Recovery-Slot, Schlüssel im Tresor von `contextra-sys`

**Status:** Angenommen 2026-12-22 · **Ergänzt:** `D-191`, `D-200`, `D-203` · **Ersetzt:** in `docs/SPEC-IMPL-DR1.md` §6.2 die Größe `102 B` von `keys.hdr` v2 · **SPEC:** §9.1, §9.2

## Kontext

`keys.hdr` v1 (`CKH1`, 94 Byte) hüllt den Store-DEK mit einem Argon2id-Schlüssel ein. Der Bauplan sah v2 mit 102 Byte vor: v1 plus `epoch_kek_id`. Das fasst genau eine Umhüllung, verlangt ist aber zusätzlich ein Offline-Recovery-Slot (`SPEC §9.1`).

Die Epochen-Rotation (`revoke_subject`) erzeugt einen neuen Epoch-KEK, während das Recovery-Geheimnis offline liegt. Ein symmetrischer Recovery-Slot ließe sich dann nicht neu umhüllen.

## Verworfen

- **Stabiler Wurzelschlüssel, den beide Slots umhüllen** (wie ein LUKS-Volume-Key): Eine alte Kopie von `keys.hdr` mit alter Passphrase ergäbe den Wurzelschlüssel und damit auch alle späteren Epochen. Genau diesen Befund aus `B-304` soll der Epochenwechsel schließen.
- **Recovery-Geheimnis online halten:** dann ist es kein Offline-Slot.

## Festlegung

Der Recovery-Slot ist **asymmetrisch** (X25519): Die Rotation braucht nur den öffentlichen Schlüssel. Beide Slots umhüllen direkt den Epoch-KEK.

### Aufbau `keys.hdr` v2, fest 256 Byte, little-endian

| Offset | Länge | Feld |
| --- | --- | --- |
| 0 | 4 | `b"CKH2"` |
| 4 | 4 | `file_len: u32` = 256 |
| 8 | 4 | `compat_flags: u32` = 0; unbekannte Bits werden gelesen und erhalten |
| 12 | 4 | `incompat_flags: u32`; Bit 0 = Recovery-Slot vorhanden; jedes andere Bit: `UnsupportedStoreVersion` |
| 16 | 16 | `store_id` |
| 32 | 8 | `epoch_kek_id: u64`, ab 1 |
| 40 | 1 | `kdf_id` = 1 (Argon2id) |
| 41 | 1 | `p_cost: u8` |
| 42 | 2 | reserviert, 0 |
| 44 | 4 | `m_kib: u32` |
| 48 | 4 | `t_cost: u32` |
| 52 | 16 | `salt` |
| 68 | 12 | `nonce_pass` |
| 80 | 48 | `wrapped_pass`: AES-256-GCM-SIV(Epoch-KEK) mit Tag am Ende |
| 128 | 32 | `recovery_public` (`R`) |
| 160 | 32 | `ephemeral_public` (`E`) |
| 192 | 12 | `nonce_rec` |
| 204 | 48 | `wrapped_rec`: AES-256-GCM-SIV(Epoch-KEK) mit Tag am Ende |
| 252 | 4 | `crc32` über Byte `0..252` |

Ohne Recovery-Slot sind Byte `128..252` null und Bit 0 gelöscht; jede andere Kombination ist beschädigt.

### Schlüsselherkunft

- **Epoch-KEK:** 32 Byte aus `OsRng`, je Epoche neu, aus nichts abgeleitet.
- **Passphrase-Slot:** `KEK_pass = Argon2id(passphrase, salt, m_kib, t_cost, p_cost)`. `AAD = Datei[0..68] ‖ Datei[128..160]`. Damit ist `R` gebunden: Wer `R` austauscht, um künftige KEKs mitzulesen, macht den Passphrase-Slot ungültig.
- **Recovery-Geheimnis** `r`: 32 Byte aus `OsRng`, dem Betreiber einmal als 64 Hex-Zeichen (`RecoverySecret::as_hex()`) übergeben, nie gespeichert. `R = X25519_base(r)` (`curve25519-dalek >= 5.1.0`, `MontgomeryPoint::mul_base_clamped`).
- **Recovery-Slot**, bei jedem Schreiben der Datei neu: `e` aus `OsRng`, `E = X25519_base(e)`, `ss = X25519(e, R)`; ein `ss` aus lauter Nullen ist ein Fehler. `KEK_rec = HKDF-SHA256(salt = leer, ikm = ss, info = "CTX-KH2-RECOVERY-V1" ‖ E ‖ R)`, `AAD = Datei[0..40] ‖ R ‖ E`.

### Abläufe

- **Entsperren:** Prüfreihenfolge Länge, CRC, Magic, Flags, KDF-Grenzen (`KdfParams::validate`), dann AEAD. Jeder AEAD-Fehler hat dieselbe Meldung.
- **Recovery:** `X25519_base(r) == R` prüfen, `ss = X25519(r, E)`, Epoch-KEK entpacken. Danach zwingend neue Passphrase setzen.
- **Rotation:** neuer Epoch-KEK, beide Slots neu, `epoch_kek_id + 1`. `KEK_pass` bleibt dafür bis zum Schließen im Tresor; Argon2id läuft nicht erneut.
- **Passphrasenwechsel:** neues `salt`, neuer `KEK_pass`, **und** Rotation. Der Recovery-Slot bleibt für den Betreiber gültig.
- **Recovery-Slot anlegen, ersetzen, entfernen:** nur im entsperrten Store, Datei neu schreiben, ohne Rotation.
- **Migration von v1:** Der v1-DEK wird zum `StoreDek`-Eintrag in `keys/subjects.kdb` (er verschlüsselt weiter die Bestände), die Argon2id-Kosten bleiben. Reihenfolge wie bei jeder Rotation: `kdb`-Slot, `keys.hdr`, `MANIFEST`, dann Nullen. Bis zum `rename` auf v2 gilt v1; v1 bleibt lesbar.
- **Schreiben** nur über `Vfs::write_atomic_private`. `keys.hdr.epoch_kek_id` darf dem `MANIFEST` um 1 voraus sein; kleiner oder um mehr voraus ist ein Fehler (Rollback beziehungsweise fremde Datei). Die `kdb` wird mit der Epoche aus `keys.hdr` gewählt.
- **Anlegen:** Eine vorhandene `subjects.kdb` ohne `keys.hdr` wird nur ersetzt, wenn der Aufrufer belegt, dass sein `MANIFEST` keine Epoche trägt (`NoAnchoredEpoch`); sonst `SubjectKeysExist`. Ein Verlust von `keys.hdr` vernichtet so nicht durch erneutes Anlegen alle Schlüssel.
- **Fehlerfälle:** falsche Länge, CRC, Magic, reserviertes Byte, Slot-Flag-Widerspruch: `Crypto` („keys.hdr beschädigt“). Unbekanntes Incompat-Bit: `UnsupportedStoreVersion`. Falsche Passphrase oder falsches Recovery-Geheimnis: `InvalidInput` mit gleicher Meldung. Fehlende Datei: `UnsupportedStoreVersion`.

### Kante `contextra-crypto` → `contextra-sys`

Ja, sie steht in `capabilities.toml`; `B-300` trägt die Cargo-Abhängigkeit ein. Ohne sie gäbe es im `forbid(unsafe_code)`-Crate keinen gesperrten Speicher.

- In `vault::LockedRegion` liegen alle dauerhaft gehaltenen Geheimnisse: `KEK_pass`, Epoch-KEK, die DEK-Tabelle (Klartext der `kdb`) und der Signatur-Seed (`D-216`). Kurzlebige Werte (`r`, `e`, `ss`, `KEK_rec`) liegen in `Zeroizing`.
- Die Obergrenze gilt je Prozess (512 KiB, ganze Seiten). Deshalb wenige große Regionen statt einer je Schlüssel. `CapExceeded` ist ein Fehler, kein Rückfall auf den Heap.
- Politik: `Regulated` `RequireLocked`, sonst `DegradeIfDenied` mit Ausweis des Zustands.

### Eintragsflags in `keys/subjects*.kdb`

Nur `0x01 = ACTIVE` ist vergeben und immer gesetzt. Alle übrigen Bits sind reserviert und müssen 0 sein, sonst `IntegrityViolation`. Das im Bauplan vorgesehene `0x02 = HOLD_PROTECTED` entfällt: Keine Stelle legte seine Bedeutung fest oder wertete es aus, und `kind = 4` kennzeichnet einen `Hold`-DEK bereits. Ein späterer Leser bekommt das Bit mit einer neuen Entscheidung.

## Grenzen der Zusage

- Abgeleitete Teilschlüssel und AES-Rundenschlüssel (`RecordCipher`, `KeyManager`) liegen außerhalb des Tresors; sie werden beim Freigeben genullt, aber nicht gesperrt.
- Alte Kopien von `keys.hdr` **und** `kdb` samt damaliger Passphrase oder `r` öffnen den damaligen Stand. Unveränderte DEKs, auch der Store-DEK, schützen dann auch spätere Daten.
- Überschreiben vernichtet auf SSD, CoW- und Journal-Dateisystemen nichts garantiert (`SPEC §9.2`).
- Wer `keys.hdr` schreiben kann, kann einen eigenen Recovery-Slot-Inhalt einsetzen; er passt nicht zur `kdb` und führt zum Fehler, nicht zum Mitlesen.

## Abnahme

Tests in `B-300`: Rotation ohne `r`, danach Recovery mit `r`; ausgetauschtes `R` lässt das Entsperren scheitern; alte Passphrase öffnet nach dem Wechsel die neue `kdb` nicht; v1-Bestand (`bestand_mit_p1_oeffnet_weiter`) öffnet und migriert; Absturz nach jedem Schritt.
