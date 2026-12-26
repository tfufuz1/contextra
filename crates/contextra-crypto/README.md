# contextra-crypto

> Beschreibend (Rang 6). Verbindlich sind [`docs/SPEC.md`](../../docs/SPEC.md), [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) und [`capabilities.toml`](../../capabilities.toml). Offene Arbeit steht nur in [`BACKLOG.md`](../../BACKLOG.md).

Kryptographische Primitive, AEAD, Schlüsselableitung, Schlüsselregistratur und Löschnachweis (Klasse A, Ring 0).

## Rolle in einem Satz
`contextra-crypto` verschlüsselt mit AES-256-GCM-SIV (RFC 8452), leitet Schlüssel ab, verwaltet die widerrufbaren DEKs eines Stores und unterschreibt Löschnachweise.

## Ring, Klasse & Reifegrad
- **Ring:** 0. Dateizugriffe laufen nur über den `Vfs`-Port; Ausnahme ist `CredentialFileProvider`, der die Datei selbst öffnet, um Rechte und Gerät zu prüfen.
- **Klasse:** A
- **Reifegrad:** `beta` (`capabilities.toml`)
- **Abhängigkeiten:** `contextra-types`, `contextra-ports`, `contextra-sys` (gesperrter Speicher, `D-215`).
- **Lints:** `#![forbid(unsafe_code)]`, Zero-Panic im Produktionscode.

## Sicherheitsmodell & Bedrohungsmodell
- **Vertraulichkeit & Authentizität:** AES-256-GCM-SIV (RFC 8452) bietet Nonce-Misuse-Resistance gegen versehentliche Nonce-Wiederverwendung und authentifiziert Header/Metadaten vollständig über Associated Data (AAD).
- **Vergleiche:** AEAD-Tags und Commitments werden in konstanter Zeit verglichen.
- **Speicherhygiene:** Schlüssel liegen in `Zeroizing` oder in gesperrten Regionen (`LockedRegion`) und werden bei Freigabe genullt; `Debug` schwärzt sie. Nicht genullt werden die HMAC- und HKDF-Zwischenzustände der Abhängigkeiten (`B-319`).
- **Key-Commitment:** AES-256-GCM-SIV allein bindet ein Chiffrat nicht an genau einen Schlüssel; Record-Umschläge und Schlüsseltabellen tragen deshalb zusätzlich ein BLAKE3-Commitment (`B-303`). Die Wege des `KeyManager` tun das nicht.
- **Schlüsselregistratur:** `SubjectKeyStore` hält Subjekt-, Dokument- und Hold-DEKs getrennt von den Daten in `keys/subjects*.kdb`, `keys.hdr` v2 mit optionalem Recovery-Slot (`D-215`, `D-221`).
- **Vernichtung:** `SubjectKeyStore::wipe_medium` meldet erst Erfolg, wenn alle Schlüsseldateien überschrieben, entfernt und die Verzeichnisse synchronisiert sind. Bis dahin liegt die Sperrdatei `keys.wipe`, und der Bestand lässt sich weder öffnen noch neu anlegen (`B-320`).
- **Löschnachweis (Baustein):** `DeletionProofV4`, Ed25519 über kanonisches TLV (`D-216`, [`docs/BETRIEB-LOESCHUNG.md`](../../docs/BETRIEB-LOESCHUNG.md)).
- **Nicht-Ziele:** Kein Nachweis physischer Vernichtung auf dem Medium (`SPEC §9.2`); die Löschkette selbst liegt nicht in diesem Crate.

## Minimalbeispiel

Ein Record-Umschlag ohne Store. Im Store liefert `SubjectKeyStore` den DEK und die `RecordCipher`.

```rust
use std::num::NonZeroU32;

use contextra_crypto::{RecordCipher, RecordContext};

fn main() -> contextra_crypto::Result<()> {
    // DEK, Store-Kennung, DEK-Kennung, Schlüssel-Epoche, Boot-Epoche.
    let cipher = RecordCipher::new(&[0x42; 32], [0x11; 16], NonZeroU32::MIN, 1, 1)?;
    let place = RecordContext {
        subject_id_hash: [0x22; 16],
        record_kind: 1,
        logical_key: b"doc-1",
    };
    let envelope = cipher.seal(&place, b"Sensible Nutzlast")?;
    assert_eq!(cipher.open(&place, &envelope)?, b"Sensible Nutzlast");
    Ok(())
}
```
