//! AEAD-Hülle für abgeleitete Einzeldateien (`actor_state-*`, `time_index-*`) und für die
//! Index- und Bloom-Abschnitte von SSTables (`B-21`), WPS-09 Teil B (E-2).
//!
//! In verschlüsselten Stores liegt keine dieser Dateien im Klartext. Aufbau:
//! `b"CSB1" | class:u8 | nonce[12] | tag[16] | ciphertext`. Schlüssel ist ein HKDF-Teilschlüssel
//! je Dateiklasse (`KeyManager::derive_file_key`), AAD sind Magic und Klasse; eine vertauschte
//! Datei (Klasse A unter Name B) scheitert damit an der Prüfung.
//!
//! Ohne Schlüssel bleibt die Datei Klartext. Mit Schlüssel wird Klartext beim Lesen abgelehnt
//! (kein stiller Rückfall, der eine untergeschobene Datei annähme).

use contextra_crypto::KeyManager;
use contextra_types::{ContextraError, Result};

const MAGIC: [u8; 4] = *b"CSB1";
const NONCE_LEN: usize = 12;
const TAG_LEN: usize = 16;
const HEADER_LEN: usize = MAGIC.len() + 1 + NONCE_LEN + TAG_LEN;

/// Dateiklasse; bestimmt Teilschlüssel und AAD.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BlobClass {
    /// `actor_state-<seq>.bin`
    ActorState,
    /// `time_index-<seq>.bin`
    TimeIndex,
    /// Indexabschnitt einer SSTable (Blockgrenzen = Schlüssel im Klartext, `SB-22`, `B-21`).
    SstIndex,
    /// Bloom-Abschnitt einer SSTable (Mitgliedschafts-Orakel, `SB-22`, `B-21`).
    SstBloom,
}

impl BlobClass {
    fn id(self) -> u8 {
        match self {
            Self::ActorState => 1,
            Self::TimeIndex => 2,
            Self::SstIndex => 3,
            Self::SstBloom => 4,
        }
    }

    fn info(self) -> &'static [u8] {
        match self {
            Self::ActorState => b"contextra/blob/actor_state/v1",
            Self::TimeIndex => b"contextra/blob/time_index/v1",
            Self::SstIndex => b"contextra/blob/sst_index/v1",
            Self::SstBloom => b"contextra/blob/sst_bloom/v1",
        }
    }

    fn aad(self) -> [u8; 5] {
        let [a, b, c, d] = MAGIC;
        [a, b, c, d, self.id()]
    }
}

fn corrupt(class: BlobClass, what: &str) -> ContextraError {
    ContextraError::Crypto(format!("{class:?}-Datei: {what}").into())
}

/// `true`, wenn `stored` mit der Kennung der AEAD-Hülle beginnt.
pub(crate) fn is_sealed(stored: &[u8]) -> bool {
    stored.starts_with(&MAGIC)
}

/// Verschlüsselt `plain`, wenn ein Schlüssel vorliegt; sonst unverändert.
pub(crate) fn seal(km: Option<&KeyManager>, class: BlobClass, plain: &[u8]) -> Result<Vec<u8>> {
    let Some(km) = km else {
        return Ok(plain.to_vec());
    };
    let sub = km.derive_file_key(class.info())?;
    // Nonce aus dem Zähler des Teilschlüssels (wie CSG2); AES-GCM-SIV bleibt auch bei einer
    // Wiederholung über Prozessgrenzen vertraulich bis auf Gleichheit identischer Klartexte.
    let (cipher, nonce, tag) = sub.encrypt_auto_nonce_with_aad(&class.aad(), plain)?;
    let mut out = Vec::with_capacity(HEADER_LEN + cipher.len());
    out.extend_from_slice(&MAGIC);
    out.push(class.id());
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&tag);
    out.extend_from_slice(&cipher);
    Ok(out)
}

/// Gegenstück zu [`seal`].
///
/// # Errors
/// `Crypto`, wenn mit Schlüssel keine gültige Hülle vorliegt (auch bei Klartext) oder die
/// AEAD-Prüfung scheitert.
pub(crate) fn open(km: Option<&KeyManager>, class: BlobClass, stored: &[u8]) -> Result<Vec<u8>> {
    let Some(km) = km else {
        return Ok(stored.to_vec());
    };
    let (head, cipher) = stored
        .split_at_checked(HEADER_LEN)
        .ok_or_else(|| corrupt(class, "zu kurz für die AEAD-Hülle"))?;
    let (magic, rest) = head.split_at(MAGIC.len());
    let (class_id, rest) = rest.split_at(1);
    let (nonce, tag) = rest.split_at(NONCE_LEN);
    if magic != MAGIC || class_id != [class.id()] {
        return Err(corrupt(class, "keine AEAD-Hülle oder falsche Klasse"));
    }
    let nonce: [u8; NONCE_LEN] = nonce
        .try_into()
        .map_err(|_| corrupt(class, "Nonce-Länge"))?;
    let tag: [u8; TAG_LEN] = tag.try_into().map_err(|_| corrupt(class, "Tag-Länge"))?;
    let sub = km.derive_file_key(class.info())?;
    sub.decrypt_with_nonce_and_aad(&nonce, &class.aad(), cipher, &tag)
        .map_err(|_| corrupt(class, "AEAD-Prüfung fehlgeschlagen"))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    fn km() -> KeyManager {
        KeyManager::try_new("blob-test", &[7u8; 32]).unwrap()
    }

    #[test]
    fn roundtrip_and_no_plaintext() {
        let k = km();
        let plain = b"GEHEIMER_AKTORZUSTAND".to_vec();
        let s = seal(Some(&k), BlobClass::ActorState, &plain).unwrap();
        assert!(!s.windows(plain.len()).any(|w| w == plain.as_slice()));
        assert_eq!(open(Some(&k), BlobClass::ActorState, &s).unwrap(), plain);
    }

    #[test]
    fn rejects_plaintext_wrong_class_and_bitflip() {
        let k = km();
        assert!(open(
            Some(&k),
            BlobClass::TimeIndex,
            b"klartext-ohne-huelle-xxxxxxxxxxxx"
        )
        .is_err());
        let s = seal(Some(&k), BlobClass::ActorState, b"abc").unwrap();
        assert!(open(Some(&k), BlobClass::TimeIndex, &s).is_err());
        let mut flip = s.clone();
        if let Some(b) = flip.last_mut() {
            *b ^= 1;
        }
        assert!(open(Some(&k), BlobClass::ActorState, &flip).is_err());
        let other = KeyManager::try_new("anders", &[7u8; 32]).unwrap();
        assert!(open(Some(&other), BlobClass::ActorState, &s).is_err());
    }

    #[test]
    fn without_key_is_identity() {
        assert_eq!(seal(None, BlobClass::TimeIndex, b"x").unwrap(), b"x");
        assert_eq!(open(None, BlobClass::TimeIndex, b"x").unwrap(), b"x");
    }
}
