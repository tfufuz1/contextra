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

1. TLV (`tag u8 | len u16 LE | value`): genau die Tags `0x01..=0x0D` in dieser Reihenfolge, feste Längen laut §6.4 (Tag `0x01`: 2 Byte), kein Byte danach.
2. `version == 4`, Signaturalgorithmus `== 1` (siehe unten).
3. `exceptions_blob`: `count u16`, je Eintrag `code u8` in `1..=4`, `len u16 = 32`, `detail_hash`; Länge exakt `2 + 35 * count`; Einträge nach `(code, detail_hash)` **streng** aufsteigend (keine Duplikate); höchstens 1 872.
4. `guarantee_flags`: nur Bits `0..=4`; `GATED` immer gesetzt; zusätzlich muss `PURGED` oder `RESTRICTED_LEGAL_HOLD` gesetzt sein (reiner `LegalHold` ergibt `Restricted` statt `Purged`, `SPEC §9.2.1 L-8`); ohne `PURGED` sind `CRYPTO_ERASED` und `HW_ROOT_BACKED` verboten (`InvalidInput`); `HW_ROOT_BACKED` nur mit `CRYPTO_ERASED`; `RESTRICTED_LEGAL_HOLD` genau dann, wenn eine Ausnahme mit `code = 2` vorliegt.
5. `gated_seq <= purged_seq`.
6. `store_id == expected_store_id`, `verifying_key == expected_key`.
7. `expected_key` ist ein gültiger Punkt und `!is_weak()`, dann `verify_strict`.

Schritte 1 bis 5 gelten ebenso für `sign`: Was der Prüfer ablehnt, wird nie unterschrieben (dort `InvalidInput`). Der Prüfer meldet Formatfehler (1 bis 5) als `InvalidInput`, Abweichungen in 6 und 7 als `IntegrityViolation`.

## Signaturalgorithmus (`B-313`, Nachtrag 2026-12-25)

Tag `0x01` ist `version u8 ‖ algorithm u8`; der Beleg ohne Ausnahmen hat damit 271 statt 270 Byte, alle Offsets ab Tag `0x02` liegen ein Byte weiter als in §6.4 ursprünglich. `1` steht für Ed25519 mit `verify_strict`, jede andere Kennung wird als `InvalidInput` abgelehnt, bevor ein weiteres Feld gedeutet wird. Die Kennung steht mit unter der Signatur. Grund: Ein Format ohne Kennung ließe einen Verfahrenswechsel nur über Längenraten zu. Geändert wurde vor dem Einfrieren; es gibt keine ausgestellten Belege, weil kein Löschweg v4 erzeugt (`SPEC §9.2`). Verworfen: eigenes Tag (verschöbe alle Tag-Nummern), Kennung in `0x0C` (stünde hinter den Feldern, deren Deutung sie bestimmt).

## Kanonische `witness_merkle_root` (`#A6`, Nachtrag 2026-12-25)

Tag `0x0A` (`witness_merkle_root`) wird kanonisch über `compute_witness_merkle_root(&[WitnessLeaf])` berechnet: Eine Kopie der `WitnessLeaf { layer_tag: u8, technique: u8, remaining: u64, digest: [u8; 32] }` wird deterministisch nach `(layer_tag, technique, remaining, digest)` sortiert und mit BLAKE3 über `b"CTX-WITNESS-ROOT-V4" ‖ count(u32le)` gefolgt von je `layer_tag ‖ technique ‖ remaining(u64le) ‖ digest` gehasht. Damit ergibt derselbe Satz Schicht-Zeugen unabhängig von der Sammelreihenfolge denselben 32-Byte-Digest.

## Grenzen der Zusage

- Der Beleg besagt: Der Inhaber dieses Store-Schlüssels hat erklärt, die Löschung ausgeführt zu haben. Wer den Store entsperren kann, kann beliebige Belege unterschreiben; eine unabhängige Bezeugung ist er nicht.
- Er belegt nicht, dass das Medium Bytes physisch vernichtet hat (`SPEC §9.2`).
- Ein Schlüsselwechsel ist in v4 nicht vorgesehen. Geht die `kdb` verloren, bleiben alte Belege mit dem festgehaltenen Schlüssel prüfbar, neue gibt es nicht.

## Abnahme

Tests in `B-301`: Beleg eines fremden Schlüssels mit eigenem Tag `0x0C` wird abgelehnt; falsche `store_id`; vertauschte Tags, unbekanntes Tag, ein Byte zu viel; jede unzulässige Flag-Kombination; gleicher Sachverhalt ergibt bytegleiche Belege.
