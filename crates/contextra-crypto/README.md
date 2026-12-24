# contextra-crypto

> Beschreibend (Rang 6). Verbindlich sind [`docs/SPEC.md`](../../docs/SPEC.md), [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) und [`capabilities.toml`](../../capabilities.toml). Offene Arbeit steht nur in [`BACKLOG.md`](../../BACKLOG.md).

Kryptographische Primitive, AEAD, Schlüsselableitung, Integritätsketten und geheime Container (Klasse A, Ring 0).

## Rolle in einem Satz
`contextra-crypto` stellt I/O-freie kryptographische Primitive, symmetrische/asymmetrische Schlüsselcontainer, Integritätsprüfketten und Nonce-sichere AEAD-Verschlüsselung nach RFC 8452 bereit.

## Ring, Klasse & Reifegrad
- **Ring:** Ring 0 (Kryptographie & Kernprimitive, I/O-frei im Kern)
- **Klasse:** Klasse A (Baukasten-Baustein, vollständig autark)
- **Reifegrad:** `stable`
- **Abhängigkeiten:** `contextra-types`, `contextra-ports`, `contextra-sys` (gesperrter Speicher, `D-215`).
- **Lints:** `#![forbid(unsafe_code)]`, Zero-Panic in Produktionscode (`zero_panic_analyzer`).

## Sicherheitsmodell & Bedrohungsmodell
- **Vertraulichkeit & Authentizität:** AES-256-GCM-SIV (RFC 8452) bietet Nonce-Misuse-Resistance gegen versehentliche Nonce-Wiederverwendung und authentifiziert Header/Metadaten vollständig über Associated Data (AAD).
- **Timing-Orakel-Schutz (INV-CRYPTO-CONSTANT-TIME-1):** Die AEAD-Tag-Prüfung erfolgt in konstanter Zeit innerhalb von `aes-gcm-siv`; das Crate selbst vergleicht keine Geheimnisse.
- **Speicherhygiene (INV-CRYPTO-ZEROIZE-1):** Alle Schlüsselstrukturen (`SecretKey`, `Secret`, `VolatileEncryptionKey`, `UnitKey`, `Dek`) implementieren `ZeroizeOnDrop` und werden bei Freigabe deterministisch genullt. Sensible Daten werden in `Debug` und `Display` als `[REDACTED]` maskiert.
- **Bekannte Lücke:** AES-256-GCM-SIV bindet ein Chiffrat nicht an genau einen Schlüssel. Der neue Store-Kern ergänzt deshalb ein BLAKE3-Key-Commitment (**Soll**, `B-303`, `D-207`).
- **Schlüsselregistratur:** `SubjectKeyStore` hält Subjekt-, Dokument- und Hold-DEKs getrennt von den Daten in `keys/subjects*.kdb`, `keys.hdr` v2 mit optionalem Recovery-Slot (`D-215`, `D-221`). Neue verschlüsselte Stores nutzen sie für den Store-DEK (`D-229` Teilschritt 2); Dokument-DEKs legt noch niemand an; eine Kryptolöschung gibt es im Produkt nicht.
- **Löschnachweis (Baustein):** `DeletionProofV4`, Ed25519 über kanonisches TLV (`D-216`). Store, Engine, Fassade und CLI erzeugen ihn noch nicht ([`docs/BETRIEB-LOESCHUNG.md`](../../docs/BETRIEB-LOESCHUNG.md)).
- **Nicht-Ziele:** Kein Nachweis physischer Vernichtung auf dem Medium (`SPEC §9.2`); die Löschkette selbst liegt nicht in diesem Crate.

## Minimalbeispiel (Autarker Einsatz)

```rust
use contextra_crypto::aead::{seal_record_with_nonce, open_record};
use contextra_crypto::dek::Dek;
use contextra_crypto::secret::SecretKey;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dek = Dek::new([0x42u8; 32]);
    let doc_id = [0x11u8; 16];
    let key_meta = b"user_record_key";
    let nonce = [0x99u8; 12];
    let plaintext = b"Sensible Nutzlast";

    // 1. Versiegeln mit AES-256-GCM-SIV und AAD-Bindung
    let envelope = seal_record_with_nonce(&dek, doc_id, key_meta, plaintext, nonce)?;

    // 2. Öffnen und Authentifizieren
    let opened = open_record(&dek, key_meta, &envelope)?;
    assert_eq!(opened.as_slice(), plaintext);

    Ok(())
}
```
