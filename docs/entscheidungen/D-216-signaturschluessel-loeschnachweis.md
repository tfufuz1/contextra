# D-216 — Signaturschlüssel des Löschnachweises v4: eigener Zufalls-Seed je Store, Prüfer mit festem Vertrauensanker

**Status:** Angenommen 2026-12-22 · **Ergänzt:** `D-203` · **Ergänzt:** `docs/SPEC-IMPL-DR1.md` §6.4 (TLV-Layout gilt, soweit hier nichts anderes steht) · **SPEC:** §9.1, §9.2

## Kontext

Der Beleg trägt im Tag `0x0C` seinen öffentlichen Schlüssel. Prüft man die Signatur damit, kann jeder einen beliebigen Beleg erzeugen und selbst unterschreiben. Die Herkunft des privaten Schlüssels war offen.

## Verworfen

- **Ableitung aus dem Store-DEK oder der Passphrase:** koppelt die Identität des Belegs an Datenschlüssel; der v1-DEK liegt in alten `keys.hdr`-Kopien, Passphrasen wechseln.
- **Schlüssel aus dem Beleg beim ersten Sehen übernehmen (TOFU) im Prüfer:** vertraut genau dem, was geprüft werden soll.
- **Externer HSM- oder KMS-Schlüssel:** in 1.0 kein zweiter Nutzer; später über eine neue Entscheidung.

## Festlegung

### Herkunft und Ablage

- Seed: 32 Byte aus `OsRng`, erzeugt **einmal** beim Anlegen (oder bei der Migration) von `keys/subjects.kdb`. `SigningKey::from_bytes(seed)`.
- Eintrag in Shard 0: `kind = 5` (`SigningSeed`), `flags = ACTIVE`, `reserved = 0`, `dek_id = u32::MAX` (für DEKs gesperrt), `id_hash = [0; 16]`, `key_material = seed`, `created_epoch` = Epoche der Erzeugung. Genau einer je Store.
- Er wird bei jeder Rotation unverändert übernommen und liegt im RAM nur in der `LockedRegion` (`D-215`). `emergency_wipe` vernichtet ihn mit.
- Fehlt der Eintrag in einer vorhandenen `kdb` oder gibt es zwei, ist das `IntegrityViolation`. Es wird nie still ein neuer erzeugt.

### Vertrauensanker

Der Store gibt den öffentlichen Schlüssel (32 Byte, Hex) zusammen mit `store_id` aus. Der Betreiber hält beide **außerhalb** des Stores fest, spätestens vor dem ersten Löschauftrag. Die Prüfschnittstelle verlangt beide als Pflichtparameter:

```rust
DeletionProofV4::decode_and_verify(
    bytes: &[u8],
    expected_key: &[u8; 32],
    expected_store_id: &[u8; 16],
) -> Result<DeletionProofV4>
```

Die Signatur wird mit `expected_key` geprüft, nie mit dem Schlüssel aus dem Beleg. Tag `0x0C` dient nur dem Vergleich. Unterzeichnet wird `b"CTX-DEL-PROOF-V4" ‖ Bytes aller TLVs 0x01..=0x0C`, mit `try_sign`; geprüft mit `verify_strict`.

### Prüfreihenfolge, jeder Verstoß ist ein Fehler

1. TLV (`tag u8 | len u16 LE | value`): genau die Tags `0x01..=0x0D` in dieser Reihenfolge, feste Längen laut §6.4, kein Byte danach.
2. `version == 4`.
3. `exceptions_blob`: `count u16`, je Eintrag `code u8` in `1..=4`, `len u16 = 32`, `detail_hash`; Länge exakt `2 + 35 * count`; Einträge nach `(code, detail_hash)` **streng** aufsteigend (keine Duplikate); höchstens 1 872.
4. `guarantee_flags`: nur Bits `0..=4`; `GATED` und `PURGED` immer gesetzt (ein Beleg entsteht erst nach dem physischen Löschen); `HW_ROOT_BACKED` nur mit `CRYPTO_ERASED`; `RESTRICTED_LEGAL_HOLD` genau dann, wenn eine Ausnahme mit `code = 2` vorliegt.
5. `gated_seq <= purged_seq`.
6. `store_id == expected_store_id`, `verifying_key == expected_key`.
7. `expected_key` ist ein gültiger Punkt und `!is_weak()`, dann `verify_strict`.

Schritte 1 bis 5 gelten ebenso für `sign`: Was der Prüfer ablehnt, wird nie unterschrieben (dort `InvalidInput`). Der Prüfer meldet Formatfehler (1 bis 5) als `InvalidInput`, Abweichungen in 6 und 7 als `IntegrityViolation`.

## Grenzen der Zusage

- Der Beleg besagt: Der Inhaber dieses Store-Schlüssels hat erklärt, die Löschung ausgeführt zu haben. Wer den Store entsperren kann, kann beliebige Belege unterschreiben; eine unabhängige Bezeugung ist er nicht.
- Er belegt nicht, dass das Medium Bytes physisch vernichtet hat (`SPEC §9.2`).
- Ein Schlüsselwechsel ist in v4 nicht vorgesehen. Geht die `kdb` verloren, bleiben alte Belege mit dem festgehaltenen Schlüssel prüfbar, neue gibt es nicht.

## Abnahme

Tests in `B-301`: Beleg eines fremden Schlüssels mit eigenem Tag `0x0C` wird abgelehnt; falsche `store_id`; vertauschte Tags, unbekanntes Tag, ein Byte zu viel; jede unzulässige Flag-Kombination; gleicher Sachverhalt ergibt bytegleiche Belege.
