//! # AEAD mit gebundenem Kontext (`aead.rs`, AP2, F2/F3)
//!
//! `seal`/`open` verschlüsseln nie mit dem DEK selbst, sondern nur mit einem per HKDF
//! abgeleiteten Domänen-Teilschlüssel ([`KeyManager::domain_key`]). Die Nonce bleibt intern
//! (Format `nonce[12] ‖ tag[16] ‖ ciphertext`); die [`Aad`] bindet Domäne, Store-ID,
//! Formatversion, Klasse, Datei und Position und verhindert so Block-/Dateitausch.
//!
//! Je Teilschlüssel-Instanz sind höchstens [`MAX_SEALS_PER_KEY`] (2^30) Verschlüsselungen
//! erlaubt; danach liefert `seal` einen Fehler und der Aufrufer beginnt eine neue Datei mit
//! neuer Instanz (F11).

use aes_gcm_siv::aead::AeadInPlace;
use aes_gcm_siv::{Nonce, Tag};
use std::sync::atomic::Ordering;

use crate::crypto::{hkdf_expand, KeyManager};
use crate::error::{CryptoError, Result};

/// `info`-Präfix der Domänenschlüssel.
pub(crate) const DOMAIN_KEY_INFO: &[u8] = b"contextra-domain-key-v1:";

/// Obergrenze der Verschlüsselungen je Teilschlüssel-Instanz (2^30).
pub const MAX_SEALS_PER_KEY: u64 = contextra_types::AEAD_MAX_MESSAGES_PER_SUBKEY;

const NONCE_LEN: usize = 12;
const TAG_LEN: usize = 16;
const AAD_MAGIC: &[u8; 4] = b"CAD1";

/// Schlüsseldomäne; jede Domäne hat einen eigenen Teilschlüssel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Domain {
    /// Write-Ahead-Log-Frames.
    Wal,
    /// `CSG2`-Segmentblöcke.
    Csg2,
    /// Versiegelte Blobs (`sealed_blob`).
    Blob,
    /// SSTable-Blöcke.
    Sst,
}

impl Domain {
    const fn name(self) -> &'static [u8] {
        match self {
            Self::Wal => b"wal",
            Self::Csg2 => b"csg2",
            Self::Blob => b"blob",
            Self::Sst => b"sst",
        }
    }

    const fn tag(self) -> u8 {
        match self {
            Self::Wal => 1,
            Self::Csg2 => 2,
            Self::Blob => 3,
            Self::Sst => 4,
        }
    }
}

/// Authentifizierter Kontext einer Verschlüsselung.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aad<'a> {
    /// Schlüsseldomäne.
    pub domain: Domain,
    /// Zufällige Store-Kennung.
    pub store_id: [u8; 16],
    /// Formatversion der umgebenden Datei.
    pub format_version: u32,
    /// Klasse/Art der Daten (z. B. Blob-Klasse, Abschnitt).
    pub class: &'a [u8],
    /// Dateiname bzw. Segmentkennung.
    pub file: &'a [u8],
    /// Blockoffset oder Sequenznummer.
    pub position: u64,
}

impl Aad<'_> {
    /// Eindeutige Kodierung mit Längenpräfixen.
    fn encode(&self) -> Result<Vec<u8>> {
        let len = |b: &[u8]| {
            u32::try_from(b.len())
                .map_err(|_| CryptoError::InvalidLength("AAD-Feld zu lang".to_string()))
        };
        let mut out = Vec::with_capacity(48 + self.class.len() + self.file.len());
        out.extend_from_slice(AAD_MAGIC);
        out.push(self.domain.tag());
        out.extend_from_slice(&self.store_id);
        out.extend_from_slice(&self.format_version.to_le_bytes());
        out.extend_from_slice(&len(self.class)?.to_le_bytes());
        out.extend_from_slice(self.class);
        out.extend_from_slice(&len(self.file)?.to_le_bytes());
        out.extend_from_slice(self.file);
        out.extend_from_slice(&self.position.to_le_bytes());
        Ok(out)
    }
}

impl KeyManager {
    /// Leitet den Teilschlüssel einer Domäne ab; nur dieser darf `seal`/`open`.
    ///
    /// # Errors
    /// `Crypto` bei HKDF-Fehlern.
    pub fn domain_key(&self, domain: Domain) -> Result<Self> {
        let mut info = Vec::with_capacity(32);
        info.extend_from_slice(DOMAIN_KEY_INFO);
        info.extend_from_slice(domain.name());
        let mut sub = zeroize::Zeroizing::new([0u8; 32]);
        hkdf_expand(&*self.key, &info, &mut *sub)?;
        let mut km = Self::from_key(sub)?;
        km.domain = Some(domain);
        Ok(km)
    }

    fn check_domain(&self, aad: &Aad<'_>) -> Result<()> {
        match self.domain {
            Some(d) if d == aad.domain => Ok(()),
            _ => Err(CryptoError::InvalidInput(
                "seal/open nur mit Domänen-Teilschlüssel passender Domäne".to_string(),
            )),
        }
    }

    /// Vergibt die nächste Nonce `(Basis + Zähler) mod 2^96`.
    ///
    /// Einzige Stelle, an der Nonces entstehen: So gilt die Grenze [`MAX_SEALS_PER_KEY`] für
    /// `seal`, `encrypt_auto_nonce` und `RecordCipher` gemeinsam. Der Zähler beginnt bei 1.
    pub(crate) fn next_nonce(&self) -> Result<[u8; NONCE_LEN]> {
        let counter = self
            .nonce_counter
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |v| {
                (v <= MAX_SEALS_PER_KEY).then(|| v + 1)
            })
            .map_err(|_| {
                CryptoError::Encryption(
                    "Nonce counter exhausted: Teilschlüssel nach 2^30 Verschlüsselungen wechseln"
                        .to_string(),
                )
            })?;
        let wide = self
            .nonce_base
            .wrapping_add(u128::from(counter))
            .to_be_bytes();
        let [_, _, _, _, tail @ ..] = wide;
        Ok(tail)
    }

    /// Verschlüsselt `plain` und liefert `nonce ‖ tag ‖ ciphertext`.
    ///
    /// # Errors
    /// `InvalidInput` bei falscher Domäne; `Encryption` nach 2^30 Aufrufen je Instanz.
    pub fn seal(&self, aad: &Aad<'_>, plain: &[u8]) -> Result<Vec<u8>> {
        self.check_domain(aad)?;
        let aad_bytes = aad.encode()?;
        let nonce = self.next_nonce()?;
        let mut out = Vec::with_capacity(NONCE_LEN + TAG_LEN + plain.len());
        out.extend_from_slice(&nonce);
        out.extend_from_slice(&[0u8; TAG_LEN]);
        out.extend_from_slice(plain);
        let body = out
            .get_mut(NONCE_LEN + TAG_LEN..)
            .ok_or_else(|| CryptoError::Crypto("Puffer".to_string()))?;
        let tag = self
            .cipher
            .encrypt_in_place_detached(Nonce::from_slice(&nonce), &aad_bytes, body)
            .map_err(|_| CryptoError::Encryption("AEAD-Verschlüsselung".to_string()))?;
        out.get_mut(NONCE_LEN..NONCE_LEN + TAG_LEN)
            .ok_or_else(|| CryptoError::Crypto("Puffer".to_string()))?
            .copy_from_slice(&tag);
        Ok(out)
    }

    /// Entschlüsselt ein Ergebnis von [`Self::seal`].
    ///
    /// # Errors
    /// `IntegrityViolation` bei jeder Abweichung (Daten, Kontext, Länge); `InvalidInput` bei
    /// falscher Domäne.
    pub fn open_sealed(&self, aad: &Aad<'_>, sealed: &[u8]) -> Result<Vec<u8>> {
        self.check_domain(aad)?;
        let aad_bytes = aad.encode()?;
        let (nonce, rest) = sealed
            .split_at_checked(NONCE_LEN)
            .ok_or(CryptoError::IntegrityViolation)?;
        let (tag, ct) = rest
            .split_at_checked(TAG_LEN)
            .ok_or(CryptoError::IntegrityViolation)?;
        let mut buf = ct.to_vec();
        self.cipher
            .decrypt_in_place_detached(
                Nonce::from_slice(nonce),
                &aad_bytes,
                &mut buf,
                Tag::from_slice(tag),
            )
            .map_err(|_| CryptoError::IntegrityViolation)?;
        Ok(buf)
    }
}
