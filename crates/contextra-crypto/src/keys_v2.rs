//! `keys.hdr` v2 (`CKH2`, `D-215`): Passphrase-Slot und asymmetrischer Recovery-Slot um den Epoch-KEK.
//!
//! Fest 256 Byte, little-endian:
//!
//! | Offset | Länge | Feld |
//! | --- | --- | --- |
//! | 0 | 4 | `b"CKH2"` |
//! | 4 | 4 | `file_len` = 256 |
//! | 8 | 4 | `compat_flags` (unbekannte Bits bleiben erhalten) |
//! | 12 | 4 | `incompat_flags`, Bit 0 = Recovery-Slot |
//! | 16 | 16 | `store_id` |
//! | 32 | 8 | `epoch_kek_id` |
//! | 40 | 4 | `kdf_id`, `p_cost`, 2 reserviert |
//! | 44 | 8 | `m_kib`, `t_cost` |
//! | 52 | 16 | `salt` |
//! | 68 | 60 | `nonce_pass`, `wrapped_pass` |
//! | 128 | 64 | `recovery_public` R, `ephemeral_public` E |
//! | 192 | 60 | `nonce_rec`, `wrapped_rec` |
//! | 252 | 4 | `crc32` über `0..252` |
//!
//! Der Recovery-Slot ist asymmetrisch (X25519), damit eine Rotation ohne das offline liegende
//! Geheimnis beide Slots neu umhüllen kann.

use aes_gcm_siv::aead::{Aead, KeyInit, Payload};
use aes_gcm_siv::{Aes256GcmSiv, Nonce};
use curve25519_dalek::montgomery::MontgomeryPoint;
use hkdf::Hkdf;
use sha2::Sha256;
use zeroize::{Zeroize, Zeroizing};

use contextra_types::ContextraError;

use crate::crypto::KdfParams;
use crate::error::{CryptoError, Result};
use crate::keys_file::{corrupt, unlock_failed};

/// Feste Länge von `keys.hdr` v2.
pub(crate) const KEYS_V2_LEN: usize = 256;
const MAGIC: [u8; 4] = *b"CKH2";
const FILE_LEN_FIELD: u32 = 256;
const INCOMPAT_RECOVERY: u32 = 1;
const KDF_ARGON2ID: u8 = 1;
const RECOVERY_INFO: &[u8] = b"CTX-KH2-RECOVERY-V1";

/// Recovery-Geheimnis als 64 Hex-Zeichen, genau einmal an den Betreiber ausgegeben.
///
/// Wird nie gespeichert. Ohne `Clone`; `Debug` zeigt keinen Inhalt.
pub struct RecoverySecret(Zeroizing<String>);

impl RecoverySecret {
    /// Die 64 Hex-Zeichen zur einmaligen Anzeige.
    pub fn as_hex(&self) -> &str {
        self.0.as_str()
    }
}

impl std::fmt::Debug for RecoverySecret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("RecoverySecret(***REDACTED***)")
    }
}

/// Öffentliche Felder eines `keys.hdr` v2; die Umhüllungen entstehen bei jedem Schreiben neu.
#[derive(Debug, Clone)]
pub(crate) struct HeaderV2 {
    pub(crate) compat_flags: u32,
    pub(crate) store_id: [u8; 16],
    pub(crate) epoch_kek_id: u64,
    pub(crate) params: KdfParams,
    pub(crate) salt: [u8; 16],
    pub(crate) recovery_public: Option<[u8; 32]>,
}

/// Gelesene Datei: Kopf plus die Rohbytes für AAD und Umhüllungen.
pub(crate) struct ParsedV2 {
    pub(crate) header: HeaderV2,
    bytes: [u8; KEYS_V2_LEN],
}

/// Schreibt `src` an `offset`; ein zu kleiner Puffer ist ein Fehler statt eines Panics.
pub(crate) fn put(buf: &mut [u8], offset: usize, src: &[u8]) -> Result<()> {
    offset
        .checked_add(src.len())
        .and_then(|end| buf.get_mut(offset..end))
        .ok_or_else(|| CryptoError::InvalidLength("Puffer zu klein".to_string()))?
        .copy_from_slice(src);
    Ok(())
}

/// Liest `N` Byte ab `offset`.
pub(crate) fn take<const N: usize>(buf: &[u8], offset: usize) -> Result<[u8; N]> {
    buf.get(offset..)
        .and_then(|rest| rest.first_chunk::<N>())
        .copied()
        .ok_or_else(|| CryptoError::InvalidLength("Puffer zu klein".to_string()))
}

fn slice(buf: &[u8], start: usize, end: usize) -> Result<&[u8]> {
    buf.get(start..end)
        .ok_or_else(|| CryptoError::InvalidLength("Puffer zu klein".to_string()))
}

fn cipher(key: &[u8; 32]) -> Result<Aes256GcmSiv> {
    Aes256GcmSiv::new_from_slice(key)
        .map_err(|_| CryptoError::Crypto("KEK-Initialisierung".to_string()))
}

fn wrap(key: &[u8; 32], nonce: &[u8; 12], aad: &[u8], plain: &[u8; 32]) -> Result<Vec<u8>> {
    cipher(key)?
        .encrypt(Nonce::from_slice(nonce), Payload { msg: plain, aad })
        .map_err(|_| CryptoError::Crypto("Epoch-KEK-Umhüllung fehlgeschlagen".to_string()))
}

/// Jeder Fehler liefert dieselbe Meldung.
fn open_wrapped(
    key: &[u8; 32],
    nonce: &[u8; 12],
    aad: &[u8],
    wrapped: &[u8],
) -> Result<Zeroizing<[u8; 32]>> {
    let plain = Zeroizing::new(
        cipher(key)?
            .decrypt(Nonce::from_slice(nonce), Payload { msg: wrapped, aad })
            .map_err(|_| unlock_failed())?,
    );
    if plain.len() != 32 {
        return Err(unlock_failed());
    }
    let mut out = Zeroizing::new([0u8; 32]);
    out.copy_from_slice(&plain);
    Ok(out)
}

fn recovery_kek(
    shared: &[u8; 32],
    ephemeral: &[u8; 32],
    public: &[u8; 32],
) -> Result<Zeroizing<[u8; 32]>> {
    let mut info = Vec::with_capacity(RECOVERY_INFO.len() + 64);
    info.extend_from_slice(RECOVERY_INFO);
    info.extend_from_slice(ephemeral);
    info.extend_from_slice(public);
    let mut out = Zeroizing::new([0u8; 32]);
    Hkdf::<Sha256>::new(None, shared)
        .expand(&info, &mut *out)
        .map_err(|_| CryptoError::Crypto("hkdf expand failed".into()))?;
    Ok(out)
}

fn shared_secret(point: [u8; 32], scalar: &[u8; 32]) -> Zeroizing<[u8; 32]> {
    let mut product = MontgomeryPoint(point).mul_clamped(*scalar);
    let out = Zeroizing::new(product.to_bytes());
    product.zeroize();
    out
}

/// AAD des Passphrase-Slots: Kopf bis `salt` und `R`, damit ein ausgetauschtes `R` auffällt.
fn pass_aad(file: &[u8]) -> Result<Vec<u8>> {
    let mut aad = slice(file, 0, 68)?.to_vec();
    aad.extend_from_slice(slice(file, 128, 160)?);
    Ok(aad)
}

/// AAD des Recovery-Slots: `Datei[0..40] ‖ R ‖ E`.
fn rec_aad(file: &[u8]) -> Result<Vec<u8>> {
    let mut aad = slice(file, 0, 40)?.to_vec();
    aad.extend_from_slice(slice(file, 128, 192)?);
    Ok(aad)
}

/// Erzeugt ein Recovery-Paar: das Geheimnis für den Betreiber und `R` für die Datei.
pub(crate) fn generate_recovery() -> Result<(RecoverySecret, [u8; 32])> {
    let mut secret = Zeroizing::new([0u8; 32]);
    crate::zufall::fuellen(secret.as_mut_slice())?;
    let public = MontgomeryPoint::mul_base_clamped(*secret).to_bytes();
    let mut hex = Zeroizing::new(String::with_capacity(64));
    for byte in secret.iter() {
        for nibble in [byte >> 4, byte & 0x0f] {
            hex.push(char::from_digit(u32::from(nibble), 16).ok_or_else(unlock_failed)?);
        }
    }
    Ok((RecoverySecret(hex), public))
}

fn decode_secret(hex: &str) -> Result<Zeroizing<[u8; 32]>> {
    if hex.len() != 64 {
        return Err(unlock_failed());
    }
    let mut out = Zeroizing::new([0u8; 32]);
    for (byte, pair) in out.iter_mut().zip(hex.as_bytes().chunks_exact(2)) {
        for &c in pair {
            let nibble = char::from(c).to_digit(16).ok_or_else(unlock_failed)?;
            let nibble = u8::try_from(nibble).map_err(|_| unlock_failed())?;
            *byte = (*byte << 4) | nibble;
        }
    }
    Ok(out)
}

impl HeaderV2 {
    /// Kodiert die Datei und umhüllt `epoch_kek` in beiden Slots mit frischen Nonces und `e`.
    pub(crate) fn seal(&self, kek_pass: &[u8; 32], epoch_kek: &[u8; 32]) -> Result<Vec<u8>> {
        let mut file = vec![0u8; KEYS_V2_LEN];
        put(&mut file, 0, &MAGIC)?;
        put(&mut file, 4, &FILE_LEN_FIELD.to_le_bytes())?;
        put(&mut file, 8, &self.compat_flags.to_le_bytes())?;
        let incompat = if self.recovery_public.is_some() {
            INCOMPAT_RECOVERY
        } else {
            0
        };
        put(&mut file, 12, &incompat.to_le_bytes())?;
        put(&mut file, 16, &self.store_id)?;
        put(&mut file, 32, &self.epoch_kek_id.to_le_bytes())?;
        let p_cost = u8::try_from(self.params.p_cost)
            .map_err(|_| CryptoError::InvalidInput("p_cost zu groß".to_string()))?;
        put(&mut file, 40, &[KDF_ARGON2ID, p_cost])?;
        put(&mut file, 44, &self.params.m_kib.to_le_bytes())?;
        put(&mut file, 48, &self.params.t_cost.to_le_bytes())?;
        put(&mut file, 52, &self.salt)?;

        if let Some(public) = self.recovery_public {
            let mut ephemeral_secret = Zeroizing::new([0u8; 32]);
            crate::zufall::fuellen(ephemeral_secret.as_mut_slice())?;
            let ephemeral = MontgomeryPoint::mul_base_clamped(*ephemeral_secret).to_bytes();
            let shared = shared_secret(public, &ephemeral_secret);
            if shared.iter().all(|&b| b == 0) {
                return Err(CryptoError::InvalidInput(
                    "Recovery-Schlüssel ungültig".to_string(),
                ));
            }
            let kek_rec = recovery_kek(&shared, &ephemeral, &public)?;
            let mut nonce = [0u8; 12];
            crate::zufall::fuellen(&mut nonce)?;
            put(&mut file, 128, &public)?;
            put(&mut file, 160, &ephemeral)?;
            put(&mut file, 192, &nonce)?;
            let wrapped = wrap(&kek_rec, &nonce, &rec_aad(&file)?, epoch_kek)?;
            put(&mut file, 204, &wrapped)?;
        }

        let mut nonce = [0u8; 12];
        crate::zufall::fuellen(&mut nonce)?;
        put(&mut file, 68, &nonce)?;
        let wrapped = wrap(kek_pass, &nonce, &pass_aad(&file)?, epoch_kek)?;
        put(&mut file, 80, &wrapped)?;

        let crc = crc32fast::hash(slice(&file, 0, 252)?);
        put(&mut file, 252, &crc.to_le_bytes())?;
        Ok(file)
    }
}

impl ParsedV2 {
    /// Die gelesene Datei, unverändert.
    pub(crate) fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Prüfreihenfolge nach `D-215`: Länge, CRC, Magic, Flags, KDF-Grenzen; AEAD erst beim Öffnen.
    pub(crate) fn parse(file: &[u8]) -> Result<Self> {
        let bytes: [u8; KEYS_V2_LEN] = file.try_into().map_err(|_| corrupt("Länge"))?;
        let crc = u32::from_le_bytes(take(&bytes, 252)?);
        if crc32fast::hash(slice(&bytes, 0, 252)?) != crc {
            return Err(corrupt("Prüfsumme"));
        }
        if take::<4>(&bytes, 0)? != MAGIC {
            return Err(corrupt("Magic"));
        }
        let incompat = u32::from_le_bytes(take(&bytes, 12)?);
        if incompat & !INCOMPAT_RECOVERY != 0 {
            return Err(CryptoError::Storage(
                ContextraError::UnsupportedStoreVersion {
                    found: "keys.hdr mit unbekanntem Incompat-Bit".into(),
                },
            ));
        }
        if u32::from_le_bytes(take(&bytes, 4)?) != FILE_LEN_FIELD {
            return Err(corrupt("Längenfeld"));
        }
        let [kdf_id, p_cost, r0, r1] = take::<4>(&bytes, 40)?;
        if kdf_id != KDF_ARGON2ID || r0 != 0 || r1 != 0 {
            return Err(corrupt("KDF-Kennung"));
        }
        let params = KdfParams {
            m_kib: u32::from_le_bytes(take(&bytes, 44)?),
            t_cost: u32::from_le_bytes(take(&bytes, 48)?),
            p_cost: u32::from(p_cost),
        };
        params.validate()?;
        let recovery_public = if incompat & INCOMPAT_RECOVERY != 0 {
            let public: [u8; 32] = take(&bytes, 128)?;
            if public == [0; 32] {
                return Err(corrupt("Recovery-Slot"));
            }
            Some(public)
        } else {
            if slice(&bytes, 128, 252)?.iter().any(|&b| b != 0) {
                return Err(corrupt("Recovery-Slot ohne Flag"));
            }
            None
        };
        Ok(Self {
            header: HeaderV2 {
                compat_flags: u32::from_le_bytes(take(&bytes, 8)?),
                store_id: take(&bytes, 16)?,
                epoch_kek_id: u64::from_le_bytes(take(&bytes, 32)?),
                params,
                salt: take(&bytes, 52)?,
                recovery_public,
            },
            bytes,
        })
    }

    /// Öffnet den Passphrase-Slot.
    pub(crate) fn open_passphrase(&self, kek_pass: &[u8; 32]) -> Result<Zeroizing<[u8; 32]>> {
        open_wrapped(
            kek_pass,
            &take(&self.bytes, 68)?,
            &pass_aad(&self.bytes)?,
            slice(&self.bytes, 80, 128)?,
        )
    }

    /// Öffnet den Recovery-Slot mit dem Hex-Geheimnis des Betreibers.
    pub(crate) fn open_recovery(&self, secret_hex: &str) -> Result<Zeroizing<[u8; 32]>> {
        let public = self.header.recovery_public.ok_or_else(unlock_failed)?;
        let secret = decode_secret(secret_hex)?;
        if MontgomeryPoint::mul_base_clamped(*secret).to_bytes() != public {
            return Err(unlock_failed());
        }
        let ephemeral: [u8; 32] = take(&self.bytes, 160)?;
        let shared = shared_secret(ephemeral, &secret);
        if shared.iter().all(|&b| b == 0) {
            return Err(unlock_failed());
        }
        let kek_rec = recovery_kek(&shared, &ephemeral, &public)?;
        open_wrapped(
            &kek_rec,
            &take(&self.bytes, 192)?,
            &rec_aad(&self.bytes)?,
            slice(&self.bytes, 204, 252)?,
        )
    }
}
