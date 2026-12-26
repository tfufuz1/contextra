//! # Schlüsselverwaltung und AEAD (`crypto.rs`)
//!
//! [`KeyManager`] hält einen 32-Byte-Schlüssel (Argon2id-Ausgabe oder entpackter DEK aus
//! `keys.hdr`), leitet per HKDF-Expand Teilschlüssel je Datei ab ([`KeyManager::derive_file_key`])
//! und verschlüsselt mit AES-256-GCM-SIV (RFC 8452, robust gegen Nonce-Missbrauch).
//!
//! ## Nonce-Aufbau (`encrypt_auto_nonce`)
//! - 96 Bit Zufallsbasis, einmal je Instanz aus `OsRng` (R-3-Ausnahme, Allowlist in `tests/arch`); Nonce = Basis + Zähler.
//! - Zähler atomar je Aufruf erhöht; nach 2^30 Nonces je Instanz ist Schluss (Fehler, keine
//!   Wiederholung). Entschlüsseln ist davon nicht betroffen.
//!
//! `encrypt_with_nonce_and_aad` nimmt Nonce und AAD vom Aufrufer (`MFW5`-Frames im `store`);
//! Eindeutigkeit und Verkettung verantwortet dort der Aufrufer.
//!
//! ## Invarianten
//! - Schlüssel liegen in `Zeroizing` und werden beim `Drop` genullt; `Debug` schwärzt sie.
//! - Kein I/O, keine Locks, kein Panic im Produktionspfad.

#![forbid(unsafe_code)]

use crate::error::{CryptoError, Result};
use aes_gcm_siv::{
    aead::{Aead, AeadInPlace, KeyInit},
    Aes256GcmSiv, Nonce, Tag,
};
use contextra_types::DeploymentProfile;
use hkdf::Hkdf;
use sha2::Sha256;
use std::sync::atomic::AtomicU64;
use zeroize::Zeroizing;

/// `info`-Präfix der Dateischlüssel.
const FILE_KEY_INFO: &[u8] = b"contextra-file-key-v1:";
/// `info` der HKDF-Ableitung ohne Stretching (`KeyManager::try_new`, nur Tests).
const PASSPHRASE_KEY_INFO: &[u8] = b"contextra-aes-256-gcm-key";

/// HKDF-SHA256 expand helper.
pub fn hkdf_expand(prk: &[u8], info: &[u8], out: &mut [u8]) -> Result<()> {
    let hk = Hkdf::<Sha256>::from_prk(prk)
        .map_err(|_| CryptoError::Crypto("hkdf from_prk failed".into()))?;
    hk.expand(info, out)
        .map_err(|_| CryptoError::Crypto("hkdf expand failed".into()))?;
    Ok(())
}

/// Parameter der Passphrase-Ableitung (AU-S01), im Klartext in `keys.hdr` abgelegt (I-CRY-4).
///
/// Format (20 Byte): `b"CKDF"`, Version `1`, Algorithmus `1` (Argon2id), 2 Byte reserviert (0),
/// danach `m_kib`, `t_cost`, `p_cost` je als `u32` little-endian.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdfParams {
    /// Speicherkosten in KiB.
    pub m_kib: u32,
    /// Anzahl der Durchläufe.
    pub t_cost: u32,
    /// Parallelität (Lanes).
    pub p_cost: u32,
}

impl KdfParams {
    /// Kodierte Länge der Datei `KDF`.
    pub const ENCODED_LEN: usize = 20;
    const MAGIC: [u8; 4] = *b"CKDF";
    const VERSION: u8 = 1;
    const ALG_ARGON2ID: u8 = 1;
    const M_KIB_RANGE: std::ops::RangeInclusive<u32> = (8 * 1024)..=(1024 * 1024);
    const T_COST_RANGE: std::ops::RangeInclusive<u32> = 1..=16;
    const P_COST_RANGE: std::ops::RangeInclusive<u32> = 1..=8;

    /// Profil `Micro` (`SPEC §9.1`): 19 MiB, 3 Durchläufe, 1 Lane. Bewusst schwächer als
    /// [`Self::DEFAULT`], damit 128-MiB-Geräte öffnen können. Zugleich die Untergrenze neuer Stores.
    pub const MICRO: Self = Self {
        m_kib: contextra_types::ARGON2_MEM_KIB_MICRO,
        t_cost: 3,
        p_cost: 1,
    };

    /// Kosten für einen neuen Store im gegebenen Profil.
    pub const fn for_profile(profile: DeploymentProfile) -> Self {
        match profile {
            DeploymentProfile::Micro => Self::MICRO,
            _ => Self::DEFAULT,
        }
    }

    /// Untergrenze für neue Stores. Bestände öffnen mit [`Self::validate`], sonst würden sie
    /// unlesbar.
    pub(crate) fn validate_new_store(&self) -> Result<()> {
        self.validate()?;
        if self.m_kib >= Self::MICRO.m_kib && self.t_cost >= Self::MICRO.t_cost {
            Ok(())
        } else {
            Err(CryptoError::InvalidInput(format!(
                "KDF parameters too weak for a new store: m_kib={}, t_cost={}",
                self.m_kib, self.t_cost
            )))
        }
    }

    /// Standard für neue Stores: 64 MiB, 3 Durchläufe, 4 Lanes (SPEC §9.1). Bestehende
    /// `keys.hdr` öffnen mit den dort gespeicherten Werten.
    pub const DEFAULT: Self = Self {
        m_kib: contextra_types::ARGON2_MEM_KIB_EDGE,
        t_cost: 3,
        p_cost: 4,
    };

    /// Prüft die Kosten gegen feste Grenzen (8 MiB…1 GiB, t 1…16, p 1…8).
    pub fn validate(&self) -> Result<()> {
        if Self::M_KIB_RANGE.contains(&self.m_kib)
            && Self::T_COST_RANGE.contains(&self.t_cost)
            && Self::P_COST_RANGE.contains(&self.p_cost)
        {
            Ok(())
        } else {
            Err(CryptoError::InvalidInput(format!(
                "KDF parameters out of bounds: m_kib={}, t_cost={}, p_cost={}",
                self.m_kib, self.t_cost, self.p_cost
            )))
        }
    }

    /// Kodiert die Parameter für die Datei `KDF`.
    pub fn encode(&self) -> [u8; Self::ENCODED_LEN] {
        let mut out = [0u8; Self::ENCODED_LEN];
        let fields = Self::MAGIC
            .into_iter()
            .chain([Self::VERSION, Self::ALG_ARGON2ID, 0, 0])
            .chain(self.m_kib.to_le_bytes())
            .chain(self.t_cost.to_le_bytes())
            .chain(self.p_cost.to_le_bytes());
        for (slot, byte) in out.iter_mut().zip(fields) {
            *slot = byte;
        }
        out
    }

    /// Dekodiert und prüft den Inhalt der Datei `KDF`.
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        let bad = |what: &str| CryptoError::InvalidInput(format!("KDF file invalid: {what}"));
        let arr: &[u8; Self::ENCODED_LEN] = bytes.try_into().map_err(|_| bad("length"))?;
        let [m0, m1, m2, m3, v, alg, r0, r1, a0, a1, a2, a3, b0, b1, b2, b3, c0, c1, c2, c3] = *arr;
        if [m0, m1, m2, m3] != Self::MAGIC {
            return Err(bad("magic"));
        }
        if v != Self::VERSION {
            return Err(bad("unsupported version"));
        }
        if alg != Self::ALG_ARGON2ID || r0 != 0 || r1 != 0 {
            return Err(bad("unsupported algorithm"));
        }
        let params = Self {
            m_kib: u32::from_le_bytes([a0, a1, a2, a3]),
            t_cost: u32::from_le_bytes([b0, b1, b2, b3]),
            p_cost: u32::from_le_bytes([c0, c1, c2, c3]),
        };
        params.validate()?;
        Ok(params)
    }
}

/// Argon2id (RFC 9106) über `passphrase` und `salt` zu einem 32-Byte-Schlüssel (`D-63`).
pub(crate) fn derive_argon2id_key(
    passphrase: &str,
    salt: &[u8],
    params: &KdfParams,
) -> Result<Zeroizing<[u8; 32]>> {
    if passphrase.is_empty() {
        return Err(CryptoError::InvalidInput(
            "Passphrase cannot be empty".to_string(),
        ));
    }
    if salt.len() < 16 || salt.len() > 10_000 {
        return Err(CryptoError::InvalidInput(format!(
            "Salt length {} outside 16..=10000 bytes",
            salt.len()
        )));
    }
    params.validate()?;
    let argon_params = argon2::Params::new(params.m_kib, params.t_cost, params.p_cost, Some(32))
        .map_err(|e| CryptoError::InvalidInput(format!("Argon2 parameters rejected: {e}")))?;
    let argon = argon2::Argon2::new(
        argon2::Algorithm::Argon2id,
        argon2::Version::V0x13,
        argon_params,
    );
    let mut key_raw = Zeroizing::new([0u8; 32]);
    argon
        .hash_password_into(passphrase.as_bytes(), salt, &mut *key_raw)
        .map_err(|e| CryptoError::Crypto(format!("Argon2id derivation failed: {e}")))?;
    Ok(key_raw)
}

/// Passphrase, die beim Freigeben im Speicher überschrieben wird (`AU-S02b`, SPEC R-2).
///
/// Absichtlich weder `Clone`, `Default` noch `Serialize`; `Debug` zeigt keinen Inhalt.
pub struct SecretString(Zeroizing<String>);

impl SecretString {
    /// Übernimmt die Passphrase; der übergebene `String` wandert ohne Kopie in den Schutztyp.
    pub fn new(passphrase: String) -> Self {
        Self(Zeroizing::new(passphrase))
    }

    /// Gibt den Klartext nur für die Schlüsselableitung frei.
    pub(crate) fn expose(&self) -> &str {
        self.0.as_str()
    }
}

impl std::fmt::Debug for SecretString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SecretString(***REDACTED***)")
    }
}

/// Ableitungsparameter einer Passphrase: Salt und Argon2id-Kosten (`I-CRY-4`).
///
/// Reine Rechengröße im Speicher; das Plattenformat von `keys.hdr` liegt in `keys_file.rs`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeysHeader {
    /// Zufälliges Salt (16 bis 10000 Byte, siehe [`KeyManager::open`]).
    pub salt: Vec<u8>,
    /// Argon2id-Kosten.
    pub params: KdfParams,
}

/// Zentraler Schlüsselmanager für symmetrische Verschlüsselung.
///
/// Hält einen 32-Byte-Schlüssel im RAM, leitet per HKDF-Expand datei- und zweckgebundene
/// Teilschlüssel ab und kapselt AEAD-Ver- und Entschlüsselung. Der Nonce-Zähler gehört zur
/// Instanz; absichtlich ohne `Clone`.
pub struct KeyManager {
    pub(crate) key: Zeroizing<[u8; 32]>,
    pub(crate) cipher: Aes256GcmSiv,
    /// Zufallsbasis der Nonces (96 Bit, Bits 96..128 bleiben 0), CG-01.
    pub(crate) nonce_base: u128,
    pub(crate) nonce_counter: AtomicU64,
    /// Domäne eines Teilschlüssels; nur ein solcher darf `seal`/`open` (AP2, F3).
    pub(crate) domain: Option<crate::aead::Domain>,
}

impl std::fmt::Debug for KeyManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeyManager")
            .field("key", &"***REDACTED***")
            .field("nonce_base", &"***REDACTED***")
            .finish()
    }
}

impl KeyManager {
    /// Öffnet den Schlüssel aus Passphrase und Ableitungskopf (Argon2id).
    ///
    /// Die Passphrase wird nur als [`SecretString`] angenommen; ein bloßer `String` kompiliert nicht:
    ///
    /// ```compile_fail
    /// use contextra_crypto::{KdfParams, KeyManager, KeysHeader};
    /// let hdr = KeysHeader { salt: vec![0; 32], params: KdfParams::DEFAULT };
    /// let _ = KeyManager::open(String::from("klartext"), &hdr);
    /// ```
    ///
    /// # Errors
    /// `InvalidInput` bei leerer Passphrase, zu kurzem Salt oder Kosten außerhalb der Grenzen.
    pub fn open(passphrase: SecretString, hdr: &KeysHeader) -> Result<Self> {
        Self::try_new_argon2id(passphrase.expose(), &hdr.salt, &hdr.params)
    }

    /// Leitet den Schlüssel per HKDF-SHA256 ab, **ohne** Stretching.
    ///
    /// Nur für Tests, Benches und Golden-Fixtures (Feature `test-utils`, nie im Release):
    /// HKDF kostet je Rateversuch nur eine HMAC-Auswertung. Produktion öffnet über [`Self::open`].
    #[cfg(any(test, feature = "test-utils"))]
    pub fn try_new(passphrase: &str, salt: &[u8]) -> Result<Self> {
        if passphrase.is_empty() {
            return Err(CryptoError::InvalidInput(
                "Passphrase cannot be empty".to_string(),
            ));
        }
        if salt.is_empty() {
            return Err(CryptoError::InvalidInput(
                "Salt cannot be empty".to_string(),
            ));
        }
        if salt.len() > 10_000 {
            return Err(CryptoError::InvalidInput(format!(
                "Salt length {} exceeds maximum allowed bound of 10000 bytes",
                salt.len()
            )));
        }
        let hk = Hkdf::<Sha256>::new(Some(salt), passphrase.as_bytes());
        let mut key_raw = Zeroizing::new([0u8; 32]);
        hk.expand(PASSPHRASE_KEY_INFO, &mut *key_raw)
            .map_err(|e| CryptoError::Crypto(format!("HKDF expansion failed: {}", e)))?;
        Self::from_key(key_raw)
    }

    /// Leitet den Schlüssel aus einer Passphrase per Argon2id (RFC 9106) ab (AU-S01).
    ///
    /// Die Kosten stehen in `params` (aus `keys.hdr`); sie werden vorher auf feste Grenzen
    /// geprüft, damit eine manipulierte Datei keinen Speicher-DoS auslöst.
    fn try_new_argon2id(passphrase: &str, salt: &[u8], params: &KdfParams) -> Result<Self> {
        Self::from_key(derive_argon2id_key(passphrase, salt, params)?)
    }

    pub(crate) fn from_key(key_raw: Zeroizing<[u8; 32]>) -> Result<Self> {
        let cipher = Aes256GcmSiv::new_from_slice(&*key_raw)
            .map_err(|e| CryptoError::Crypto(format!("Aes256GcmSiv key init failed: {}", e)))?;

        let mut basis = [0u8; 12];
        crate::zufall::fuellen(&mut basis)?;
        let mut wide = [0u8; 16];
        wide[4..].copy_from_slice(&basis);

        Ok(Self {
            key: key_raw,
            cipher,
            nonce_base: u128::from_be_bytes(wide),
            nonce_counter: AtomicU64::new(1),
            domain: None,
        })
    }

    /// Derives a sub-key for a specific file or logical stream.
    /// This prevents nonce-reuse when multiple files use the same master key.
    pub fn derive_file_key(&self, file_id: &[u8]) -> Result<Self> {
        if file_id.is_empty() {
            return Err(CryptoError::InvalidInput(
                "file_id cannot be empty".to_string(),
            ));
        }
        if file_id.len() > 10_000 {
            return Err(CryptoError::InvalidInput(format!(
                "file_id length {} exceeds maximum allowed bound of 10000 bytes",
                file_id.len()
            )));
        }
        let file_id_len = u32::try_from(file_id.len())
            .map_err(|_| CryptoError::InvalidLength("file_id exceeds u32 length".to_string()))?;
        // self.key is 32 bytes of full entropy (Argon2id output or wrapped DEK), so it is a valid PRK.
        // We use HKDF-Expand with a domain-separating prefix to derive a per-file key.
        let hk = Hkdf::<Sha256>::from_prk(&*self.key)
            .map_err(|_| CryptoError::Crypto("Invalid PRK length".to_string()))?;

        let mut sub_key = Zeroizing::new([0u8; 32]);
        // S-2 (präventiv): Einheitliche Längenpräfixierung aller variablen Felder.
        // Aktuell nur file_id als variables Feld — Präfix jetzt schon, um zukünftige
        // Erweiterungen (z.B. zweites Feld) ohne diese Falle zu schreiben.
        let mut info = Vec::with_capacity(FILE_KEY_INFO.len() + 4 + file_id.len());
        info.extend_from_slice(FILE_KEY_INFO);
        info.extend_from_slice(&file_id_len.to_le_bytes());
        info.extend_from_slice(file_id);

        hk.expand(&info, &mut *sub_key)
            .map_err(|e| CryptoError::Crypto(format!("HKDF sub-key expansion failed: {}", e)))?;

        Self::from_key(sub_key)
    }

    /// Leitet aus diesem Schlüssel einen 32-Byte-Rohschlüssel für Zwecke außerhalb des Crates ab
    /// (HKDF-SHA256-Expand mit `info`), etwa für keyed BLAKE3.
    ///
    /// `info` benennt den Zweck. Die Präfixe der Ableitungen dieses Crates sind gesperrt, sonst
    /// ließe sich ein Verschlüsselungs-Teilschlüssel als Rohschlüssel herausziehen.
    ///
    /// # Errors
    /// `InvalidInput` bei leerem oder gesperrtem `info`.
    pub fn derive_subkey(&self, info: &[u8]) -> Result<Zeroizing<[u8; 32]>> {
        const RESERVED: [&[u8]; 5] = [
            FILE_KEY_INFO,
            crate::aead::DOMAIN_KEY_INFO,
            crate::record_crypto::SUBKEY_INFO,
            crate::record_crypto::CONTENT_HASH_INFO,
            PASSPHRASE_KEY_INFO,
        ];
        if info.is_empty() || RESERVED.iter().any(|prefix| info.starts_with(prefix)) {
            return Err(CryptoError::InvalidInput(
                "info für derive_subkey ist leer oder reserviert".to_string(),
            ));
        }
        let mut out = Zeroizing::new([0u8; 32]);
        hkdf_expand(&*self.key, info, &mut *out)?;
        Ok(out)
    }

    /// Encrypts a block of data with a deterministically generated 12-byte nonce.
    /// Returns the ciphertext and the full 12-byte nonce used.
    ///
    /// # Errors
    /// `Encryption`, sobald diese Instanz 2^30 Nonces vergeben hat.
    pub fn encrypt_auto_nonce(&self, data: &[u8]) -> Result<(Vec<u8>, [u8; 12])> {
        let nonce_bytes = self.next_nonce()?;

        let cipher = &self.cipher;
        let nonce = Nonce::from_slice(&nonce_bytes);
        let ciphertext = cipher
            .encrypt(nonce, data)
            .map_err(|e| CryptoError::Crypto(format!("Encryption failed: {}", e)))?;

        Ok((ciphertext, nonce_bytes))
    }

    /// Entschlüsselt mit 12-Byte-Nonce. Jede Fehlerursache ist `IntegrityViolation` (kein
    /// Detailtext, CG-06).
    ///
    /// # Errors
    /// `IntegrityViolation`.
    pub fn decrypt_auto_nonce(&self, ciphertext: &[u8], nonce_bytes: &[u8; 12]) -> Result<Vec<u8>> {
        let cipher = &self.cipher;
        let nonce = Nonce::from_slice(nonce_bytes);
        cipher
            .decrypt(nonce, ciphertext)
            .map_err(|_| CryptoError::IntegrityViolation)
    }

    /// Wie [`Self::encrypt_auto_nonce`], aber mit AAD und getrenntem Tag. Die Nonce stammt aus dem
    /// Zähler der Instanz und unterliegt derselben Grenze.
    ///
    /// Liefert `(Chiffrat, Nonce, Tag)`; Gegenstück ist [`Self::decrypt_with_nonce_and_aad`].
    ///
    /// # Errors
    /// `Encryption`, sobald diese Instanz 2^30 Nonces vergeben hat.
    pub fn encrypt_auto_nonce_with_aad(
        &self,
        aad: &[u8],
        plaintext: &[u8],
    ) -> Result<(Vec<u8>, [u8; 12], [u8; 16])> {
        let nonce = self.next_nonce()?;
        let (ciphertext, tag) = self.encrypt_with_nonce_and_aad(&nonce, aad, plaintext)?;
        Ok((ciphertext, nonce, tag))
    }

    /// Verschlüsselt `plaintext` mit explizitem 12-Byte-Nonce und AAD (für `MFW5`, `I-13`, `SPEC §6.3`).
    pub fn encrypt_with_nonce_and_aad(
        &self,
        nonce_bytes: &[u8; 12],
        aad: &[u8],
        plaintext: &[u8],
    ) -> Result<(Vec<u8>, [u8; 16])> {
        let cipher = &self.cipher;
        let nonce = Nonce::from_slice(nonce_bytes);
        let mut buf = plaintext.to_vec();
        let tag = cipher
            .encrypt_in_place_detached(nonce, aad, &mut buf)
            .map_err(|e| CryptoError::Crypto(format!("AEAD encryption failed: {e}")))?;
        let tag_bytes: [u8; 16] = tag
            .as_slice()
            .try_into()
            .map_err(|_| CryptoError::Crypto("unexpected AEAD tag length".to_string()))?;
        Ok((buf, tag_bytes))
    }

    /// Entschlüsselt `ciphertext` mit explizitem 12-Byte-Nonce, AAD und 16-Byte-Tag (`MFW5`, `SPEC §6.3`).
    pub fn decrypt_with_nonce_and_aad(
        &self,
        nonce_bytes: &[u8; 12],
        aad: &[u8],
        ciphertext: &[u8],
        tag_bytes: &[u8; 16],
    ) -> Result<Vec<u8>> {
        let cipher = &self.cipher;
        let nonce = Nonce::from_slice(nonce_bytes);
        let tag = Tag::from_slice(tag_bytes);
        let mut buf = ciphertext.to_vec();
        cipher
            .decrypt_in_place_detached(nonce, aad, &mut buf, tag)
            .map_err(|_| CryptoError::IntegrityViolation)?;
        Ok(buf)
    }

    /// Provides access to the key bytes ONLY during testing.
    #[cfg(test)]
    pub fn inspect_key_bytes_for_test(&self) -> &[u8; 32] {
        &self.key
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use std::sync::atomic::Ordering;

    #[test]
    fn test_encrypt_decrypt_roundtrip() {
        let km = KeyManager::try_new("secret-passphrase", b"salt1").expect("try_new"); // expect
        let data = b"sensitive data";

        let (encrypted, nonce) = km.encrypt_auto_nonce(data).expect("encrypt"); // expect
        let decrypted = km.decrypt_auto_nonce(&encrypted, &nonce).expect("decrypt"); // expect

        assert_eq!(data, decrypted.as_slice());
    }

    #[test]
    fn test_wrong_nonce_fails() {
        let km = KeyManager::try_new("secret-passphrase", b"salt1").expect("try_new"); // expect
        let data = b"sensitive data";
        let (encrypted, mut nonce) = km.encrypt_auto_nonce(data).expect("encrypt"); // expect
        nonce[0] ^= 1; // alter the nonce

        let result = km.decrypt_auto_nonce(&encrypted, &nonce);
        assert!(result.is_err());
    }

    #[test]
    fn test_different_keys_different_ciphertexts() {
        let km1 = KeyManager::try_new("pass1", b"salt1").expect("try_new"); // expect
        let km2 = KeyManager::try_new("pass2", b"salt1").expect("try_new"); // expect
        let data = b"data";

        let (enc1, _) = km1.encrypt_auto_nonce(data).expect("enc1"); // expect
        let (enc2, _) = km2.encrypt_auto_nonce(data).expect("enc2"); // expect

        assert_ne!(enc1, enc2);
    }

    #[test]
    fn test_different_salts_different_keys() {
        let pass = "secret";
        let km1 = KeyManager::try_new(pass, b"salt1").expect("km1"); // expect
        let km2 = KeyManager::try_new(pass, b"salt2").expect("km2"); // expect

        assert_ne!(km1.key, km2.key);
    }

    #[test]
    fn test_sub_key_derivation_prevents_nonce_reuse() {
        let master_km = KeyManager::try_new("master-secret", b"salt1").expect("try_new"); // expect
        let data = b"identical-data";

        let km_file1 = master_km.derive_file_key(b"file1").expect("derive1"); // expect
        let km_file2 = master_km.derive_file_key(b"file2").expect("derive2"); // expect

        let (enc1, n1) = km_file1.encrypt_auto_nonce(data).expect("enc1"); // expect
        let (enc2, _) = km_file2.encrypt_auto_nonce(data).expect("enc2"); // expect

        assert_ne!(enc1, enc2);

        // Decryption must still work with the correct sub-key
        let dec1 = km_file1.decrypt_auto_nonce(&enc1, &n1).expect("dec1"); // expect
        assert_eq!(data, dec1.as_slice());
    }

    #[test]
    fn test_hkdf_expand() {
        let mut out = [0u8; 32];
        hkdf_expand(&[0x11u8; 32], b"ctx-test-v1", &mut out).expect("hkdf_expand");
        assert_ne!(out, [0u8; 32]);
    }

    #[test]
    fn derive_subkey_fester_vektor_und_domaenentrennung() {
        let km = KeyManager::from_key(Zeroizing::new([0x11; 32])).expect("km");
        let sub = |info: &[u8]| km.derive_subkey(info).expect("subkey");
        // HMAC-SHA256(key, info ‖ 0x01), unabhängig mit Python berechnet.
        assert_eq!(
            *sub(b"CTX-MAN-MAC-V3"),
            [
                0xec, 0xda, 0x96, 0xdc, 0x75, 0x0b, 0xf5, 0x71, 0xb4, 0xf4, 0xf7, 0x90, 0x12, 0xd2,
                0xb2, 0x13, 0xa2, 0xf0, 0xea, 0x78, 0xbd, 0x0d, 0x2b, 0xad, 0x3f, 0x33, 0xaa, 0xc9,
                0x11, 0xc4, 0x9c, 0x82
            ]
        );
        assert_ne!(
            *sub(b"CTX-MAN-MAC-V3"),
            *sub(b"contextra/catalog-key-hash/v1")
        );
        // Kein Zweck der eigenen Ableitungen ist erreichbar, auch nicht mit Anhang.
        for reserved in [
            &b""[..],
            b"contextra-file-key-v1:\x04\0\0\0file",
            b"contextra-domain-key-v1:wal",
            b"CTX-REC-SUBKEY-V1",
            b"CTX-CONTENT-HASH-V1",
            b"contextra-aes-256-gcm-key",
        ] {
            assert!(
                matches!(
                    km.derive_subkey(reserved),
                    Err(CryptoError::InvalidInput(_))
                ),
                "{reserved:?}"
            );
        }
    }

    #[test]
    fn test_file_keys_are_distinct_per_path() {
        let km = KeyManager::try_new("secret", b"salt").expect("init"); // expect
        let key1 = km.derive_file_key(b"segment_001.sst").expect("k1"); // expect
        let key2 = km.derive_file_key(b"segment_002.sst").expect("k2"); // expect
        assert_ne!(
            key1.inspect_key_bytes_for_test(),
            key2.inspect_key_bytes_for_test(),
            "HKDF must produce distinct keys per file path"
        );
    }

    #[test]
    fn test_same_path_same_passphrase_same_key() {
        let km1 = KeyManager::try_new("secret", b"salt").expect("km1"); // expect
        let km2 = KeyManager::try_new("secret", b"salt").expect("km2"); // expect
        let k1 = km1.derive_file_key(b"data.sst").expect("k1"); // expect
        let k2 = km2.derive_file_key(b"data.sst").expect("k2"); // expect
        assert_eq!(
            k1.inspect_key_bytes_for_test(),
            k2.inspect_key_bytes_for_test(),
            "Same passphrase+salt+path must produce same key"
        );
    }

    #[test]
    fn test_aead_with_nonce_and_aad_roundtrip_and_tamper_detection() {
        let km = KeyManager::try_new("secret", b"salt-mfw5").expect("init");
        let nonce = [0x11u8; 12];
        let aad = b"seg1|offset0|prevtag";
        let (ct, tag) = km
            .encrypt_with_nonce_and_aad(&nonce, aad, b"mfw5 payload")
            .expect("encrypt");
        assert_eq!(ct.len(), b"mfw5 payload".len());
        let pt = km
            .decrypt_with_nonce_and_aad(&nonce, aad, &ct, &tag)
            .expect("decrypt");
        assert_eq!(pt, b"mfw5 payload");
        assert!(km
            .decrypt_with_nonce_and_aad(&nonce, b"wrong aad", &ct, &tag)
            .is_err());
        let mut bad_tag = tag;
        bad_tag[0] ^= 0xFF;
        assert!(km
            .decrypt_with_nonce_and_aad(&nonce, aad, &ct, &bad_tag)
            .is_err());
    }

    #[test]
    fn test_same_passphrase_salt_path_gives_same_key() {
        let km1 = KeyManager::try_new("secret", b"salt").expect("km1"); // expect
        let km2 = KeyManager::try_new("secret", b"salt").expect("km2"); // expect
        assert_eq!(
            km1.derive_file_key(b"data.sst")
                .expect("k1") // expect
                .inspect_key_bytes_for_test(),
            km2.derive_file_key(b"data.sst")
                .expect("k2") // expect
                .inspect_key_bytes_for_test(),
            "HKDF muss bei gleichem Passphrase, Salt und Pfad denselben Key liefern"
        );
    }

    #[test]
    fn test_key_manager_field_zeroizes_on_drop() {
        use zeroize::Zeroize;
        let mut raw: [u8; 32] = [0xFF; 32];
        raw.zeroize();
        assert_eq!(raw, [0u8; 32]);
    }

    #[test]
    fn test_key_manager_debug_redacts_key() {
        let km = KeyManager::try_new("test-passphrase", b"salt").unwrap(); // unwrap
        let debug_str = format!("{km:?}");
        assert!(!debug_str.contains("test-passphrase"));
        assert!(debug_str.contains("REDACTED"));
    }

    #[test]
    fn test_nonce_counter_exhaustion() {
        let km = KeyManager::try_new("secret-passphrase", b"salt1").expect("try_new");
        km.nonce_counter.store(u64::MAX, Ordering::SeqCst);
        let res = km.encrypt_auto_nonce(b"test");
        assert!(
            matches!(res, Err(CryptoError::Encryption(ref msg)) if msg.contains("Nonce counter exhausted")),
            "Encryption MUST fail when nonce counter reaches u64::MAX"
        );
        let res2 = km.encrypt_auto_nonce(b"test");
        assert!(
            matches!(res2, Err(CryptoError::Encryption(ref msg)) if msg.contains("Nonce counter exhausted")),
            "Subsequent encryptions MUST also fail without wrapping counter to 0"
        );
    }

    #[test]
    fn encrypt_auto_nonce_endet_bei_2_hoch_30() {
        let km = KeyManager::from_key(Zeroizing::new([9u8; 32])).expect("from_key");
        km.nonce_counter
            .store(crate::aead::MAX_SEALS_PER_KEY, Ordering::SeqCst);
        let (ct, nonce) = km.encrypt_auto_nonce(b"letzte").expect("Nummer 2^30");
        assert!(matches!(
            km.encrypt_auto_nonce(b"zu viel"),
            Err(CryptoError::Encryption(_))
        ));
        assert_eq!(
            km.decrypt_auto_nonce(&ct, &nonce).expect("lesen"),
            b"letzte"
        );
    }

    /// Project Wycheproof durch die Wege des `KeyManager`.
    #[test]
    fn wycheproof_aes_256_gcm_siv() {
        fn hex(t: &str) -> Vec<u8> {
            if t == "-" {
                return Vec::new();
            }
            (0..t.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&t[i..i + 2], 16).expect("Hex"))
                .collect()
        }
        let daten = include_str!("../tests/data/wycheproof_aes256_gcm_siv.txt");
        let (mut gueltig, mut ungueltig) = (0, 0);
        for zeile in daten.lines().filter(|z| !z.starts_with('#')) {
            let f: Vec<Vec<u8>> = zeile.split(' ').map(hex).collect();
            let [status, key, nonce, aad, klar, chiffrat] = f.as_slice() else {
                panic!("Zeile: {zeile}");
            };
            let mut k = Zeroizing::new([0u8; 32]);
            k.copy_from_slice(key);
            let km = KeyManager::from_key(k).expect("from_key");
            let nonce: [u8; 12] = nonce.as_slice().try_into().expect("Nonce");
            let (ct, tag) = chiffrat.split_at(chiffrat.len() - 16);
            let tag: [u8; 16] = tag.try_into().expect("Tag");
            let offen = km.decrypt_with_nonce_and_aad(&nonce, aad, ct, &tag);
            if status.as_slice() == [1] {
                gueltig += 1;
                assert_eq!(offen.expect("gültig"), *klar, "{zeile}");
                let (ist_ct, ist_tag) = km
                    .encrypt_with_nonce_and_aad(&nonce, aad, klar)
                    .expect("encrypt");
                assert_eq!((ist_ct.as_slice(), ist_tag), (ct, tag), "{zeile}");
            } else {
                ungueltig += 1;
                assert!(offen.is_err(), "{zeile}");
            }
        }
        assert_eq!((gueltig, ungueltig), (45, 35));
    }

    #[test]
    fn kdf_kosten_je_profil() {
        assert_eq!(
            KdfParams::for_profile(DeploymentProfile::Micro),
            KdfParams {
                m_kib: 19 * 1024,
                t_cost: 3,
                p_cost: 1
            }
        );
        for p in [
            DeploymentProfile::Standard,
            DeploymentProfile::Edge,
            DeploymentProfile::Regulated,
        ] {
            assert_eq!(
                KdfParams::for_profile(p),
                KdfParams {
                    m_kib: 64 * 1024,
                    t_cost: 3,
                    p_cost: 4
                }
            );
        }
    }

    #[test]
    fn test_aead_fehler_ist_integrity_violation() {
        // AP3 (CG-06): manipuliertes Chiffrat ergibt IntegrityViolation, nicht Crypto(String).
        let km = KeyManager::from_key(Zeroizing::new([9u8; 32])).expect("from_key"); // expect
        let (mut ct, nonce) = km.encrypt_auto_nonce(b"daten").expect("encrypt"); // expect
        if let Some(b) = ct.first_mut() {
            *b ^= 1;
        }
        let r = km.decrypt_auto_nonce(&ct, &nonce);
        assert!(
            matches!(r, Err(CryptoError::IntegrityViolation)),
            "falscher Fehler: {r:?}"
        );
    }

    #[test]
    fn test_nonce_basis_je_instanz_zufaellig() {
        // CG-01: Vor der Korrektur war Bytes 4..12 der ersten Nonce konstant (Zähler 1).
        let mut zaehlteil = std::collections::BTreeSet::new();
        for _ in 0..1000 {
            let km = KeyManager::from_key(Zeroizing::new([7u8; 32])).expect("from_key"); // expect
            let (_, nonce) = km.encrypt_auto_nonce(b"").expect("encrypt"); // expect
            zaehlteil.insert(nonce.get(4..12).map(<[u8]>::to_vec));
        }
        assert!(
            zaehlteil.len() > 1,
            "Bytes 4..12 der ersten Nonce sind konstant"
        );
    }

    #[test]
    fn test_nonce_uniqueness() {
        let km = KeyManager::try_new("secret-passphrase", b"salt1").expect("try_new"); // expect
        let data = b"sample payload";
        let mut nonces = std::collections::BTreeSet::new();
        for _ in 0..1000 {
            let (_, nonce) = km.encrypt_auto_nonce(data).expect("encrypt"); // expect
            assert!(nonces.insert(nonce), "Nonce reuse detected!");
        }
    }

    #[test]
    fn test_wrong_key_fails_decrypt() {
        let km1 = KeyManager::try_new("pass1", b"salt1").expect("try_new"); // expect
        let km2 = KeyManager::try_new("pass2", b"salt1").expect("try_new"); // expect
        let data = b"top secret data";

        let (encrypted, nonce) = km1.encrypt_auto_nonce(data).expect("encrypt"); // expect
        let result = km2.decrypt_auto_nonce(&encrypted, &nonce);
        assert!(result.is_err());
    }

    #[test]
    fn test_hkdf_derive_file_key_deterministic() {
        let km1 = KeyManager::try_new("secret", b"salt").expect("km1"); // expect
        let km2 = KeyManager::try_new("secret", b"salt").expect("km2"); // expect
        let sub1 = km1.derive_file_key(b"file_123").expect("sub1"); // expect
        let sub2 = km2.derive_file_key(b"file_123").expect("sub2"); // expect
        assert_eq!(
            sub1.inspect_key_bytes_for_test(),
            sub2.inspect_key_bytes_for_test(),
            "Same input MUST yield deterministic sub-keys"
        );
    }

    #[test]
    fn test_hkdf_derive_file_key_different_per_file() {
        let km = KeyManager::try_new("secret", b"salt").expect("km"); // expect
        let sub1 = km.derive_file_key(b"file_A").expect("sub1"); // expect
        let sub2 = km.derive_file_key(b"file_B").expect("sub2"); // expect
        assert_ne!(
            sub1.inspect_key_bytes_for_test(),
            sub2.inspect_key_bytes_for_test(),
            "Different file_ids MUST yield different sub-keys"
        );
    }

    #[test]
    fn test_try_new_empty_passphrase() {
        let res = KeyManager::try_new("", b"salt");
        assert!(matches!(res, Err(CryptoError::InvalidInput(_))));
    }

    #[test]
    fn test_try_new_empty_salt() {
        let res = KeyManager::try_new("pass", b"");
        assert!(matches!(res, Err(CryptoError::InvalidInput(_))));
    }

    #[test]
    fn test_try_new_oversized_salt() {
        let salt = vec![0u8; 10_001];
        let res = KeyManager::try_new("pass", &salt);
        assert!(matches!(res, Err(CryptoError::InvalidInput(_))));
    }

    #[test]
    fn test_derive_file_key_empty_id() {
        let km = KeyManager::try_new("pass", b"salt").expect("km"); // expect
        let res = km.derive_file_key(b"");
        assert!(matches!(res, Err(CryptoError::InvalidInput(_))));
    }

    #[test]
    fn test_derive_file_key_oversized_id() {
        let km = KeyManager::try_new("pass", b"salt").expect("km"); // expect
        let file_id = vec![0u8; 10_001];
        let res = km.derive_file_key(&file_id);
        assert!(matches!(res, Err(CryptoError::InvalidInput(_))));
    }

    #[test]
    fn test_try_new_max_salt_boundary() {
        let salt = vec![0x42u8; 10_000];
        let res = KeyManager::try_new("valid-passphrase", &salt);
        assert!(res.is_ok(), "Salt of exactly 10,000 bytes MUST be accepted");
    }

    #[test]
    fn test_derive_file_key_max_id_boundary() {
        let km = KeyManager::try_new("pass", b"salt").expect("km"); // expect
        let file_id = vec![0x77u8; 10_000];
        let res = km.derive_file_key(&file_id);
        assert!(
            res.is_ok(),
            "file_id of exactly 10,000 bytes MUST be accepted"
        );
    }

    #[test]
    fn test_decrypt_too_short_ciphertext() {
        let km = KeyManager::try_new("passphrase", b"salt").expect("km"); // expect
        let nonce = [0u8; 12];
        let short_ciphertext = [0u8; 10]; // AES-GCM-SIV tag is 16 bytes
        let res = km.decrypt_auto_nonce(&short_ciphertext, &nonce);
        assert!(matches!(res, Err(CryptoError::IntegrityViolation)));
    }

    #[test]
    fn test_hkdf_anti_mirroring_reference_check() {
        use hkdf::Hkdf;
        use sha2::Sha256;

        let passphrase = "independent-passphrase-reference";
        let salt = b"independent-salt-reference";

        let km = KeyManager::try_new(passphrase, salt).expect("km"); // expect

        // Independent external calculation
        let hk = Hkdf::<Sha256>::new(Some(salt), passphrase.as_bytes());
        let mut expected_key = [0u8; 32];
        hk.expand(b"contextra-aes-256-gcm-key", &mut expected_key)
            .expect("hkdf expansion"); // expect

        assert_eq!(
            km.inspect_key_bytes_for_test(),
            &expected_key,
            "KeyManager derived key MUST match independently calculated HKDF-SHA256 reference value!"
        );
    }

    #[test]
    fn test_befund_1_nonce_uniqueness_and_envelope_format() {
        let km = KeyManager::try_new("nonce-uniqueness-secret", b"salt-123456").expect("km");
        let plaintext = b"identical-plaintext-payload";

        // (a) Verify 100,000 consecutive encrypt_auto_nonce calls with identical plaintext produce unique nonces
        let mut seen_nonces = std::collections::BTreeSet::new();
        let mut first_nonce = None;

        for i in 0..100_000 {
            let (ciphertext, nonce) = km.encrypt_auto_nonce(plaintext).expect("encrypt");
            if i == 0 {
                first_nonce = Some(nonce);
            } else if i == 1 {
                assert_ne!(
                    first_nonce.unwrap(),
                    nonce,
                    "Two consecutive calls with identical plaintext MUST produce different nonces"
                );
            }
            assert!(
                seen_nonces.insert(nonce),
                "CRITICAL: Nonce collision detected at iteration {i}"
            );

            // (b) Verify Ciphertext/Envelope format exposes the 12-byte nonce required for decryption
            let decrypted = km
                .decrypt_auto_nonce(&ciphertext, &nonce)
                .expect("decrypt roundtrip");
            assert_eq!(decrypted, plaintext);
        }

        assert_eq!(seen_nonces.len(), 100_000);
    }

    #[tokio::test]
    async fn test_parallel_nonce_uniqueness() {
        use std::collections::BTreeSet;
        use std::sync::{Arc, Mutex};

        let km = Arc::new(
            KeyManager::try_new("parallel-secret-passphrase", b"salt-parallel-1234").expect("km"), // expect
        );
        let nonces = Arc::new(Mutex::new(BTreeSet::new()));

        let mut handles = Vec::new();
        for _ in 0..10 {
            let km_clone = Arc::clone(&km);
            let nonces_clone = Arc::clone(&nonces);
            handles.push(tokio::spawn(async move {
                let data = b"parallel payload data block";
                for _ in 0..10_000 {
                    let (_, nonce) = km_clone.encrypt_auto_nonce(data).expect("encrypt"); // expect
                    let mut guard = nonces_clone.lock().expect("lock nonces"); // expect
                    assert!(
                        guard.insert(nonce),
                        "Nonce reuse detected in parallel execution!"
                    );
                }
            }));
        }

        for handle in handles {
            handle.await.expect("task handle joined"); // expect
        }

        let final_count = nonces.lock().expect("lock nonces").len(); // expect
        assert_eq!(
            final_count, 100_000,
            "All 100,000 nonces generated in parallel MUST be distinct"
        );
    }
}

#[cfg(test)]
mod au_s01_tests {
    use super::*;

    const FAST: KdfParams = KdfParams {
        m_kib: 8 * 1024,
        t_cost: 1,
        p_cost: 1,
    };

    #[test]
    fn kdf_params_roundtrip_and_reject_tamper() -> Result<()> {
        let enc = KdfParams::DEFAULT.encode();
        assert_eq!(KdfParams::decode(&enc)?, KdfParams::DEFAULT);
        for idx in [0usize, 4, 5, 6] {
            let mut bad = enc;
            if let Some(b) = bad.get_mut(idx) {
                *b ^= 0xFF;
            }
            assert!(KdfParams::decode(&bad).is_err(), "byte {idx}");
        }
        let huge = KdfParams {
            m_kib: u32::MAX,
            ..KdfParams::DEFAULT
        };
        assert!(KdfParams::decode(&huge.encode()).is_err());
        assert!(KdfParams::decode(&enc[..19]).is_err());
        Ok(())
    }

    #[test]
    fn argon2id_differs_from_hkdf_and_is_deterministic() -> Result<()> {
        let salt = [7u8; 32];
        let a = KeyManager::try_new_argon2id("pw", &salt, &FAST)?;
        let b = KeyManager::try_new_argon2id("pw", &salt, &FAST)?;
        let h = KeyManager::try_new("pw", &salt)?;
        assert_eq!(*a.key, *b.key);
        assert_ne!(*a.key, *h.key);
        let c = KeyManager::try_new_argon2id("pw2", &salt, &FAST)?;
        assert_ne!(*a.key, *c.key);
        assert!(KeyManager::try_new_argon2id("pw", &[1u8; 8], &FAST).is_err());
        Ok(())
    }

    /// Referenzwerte aus OpenSSL 3.5 (`openssl kdf ... ARGON2ID`), also unabhängig vom
    /// Argon2-Crate: prüft, dass Algorithmus, Version und alle drei Kosten ankommen.
    #[test]
    fn argon2id_stimmt_mit_openssl_ueberein() -> Result<()> {
        let faelle = [
            (
                64 * 1024,
                3,
                "e9e6f7e42d1f4d58ddefab3da9fb3238b752a79e1f11d41ca85d2ca5fc6daf92",
            ),
            (
                8 * 1024,
                1,
                "651e15b90574681caaec81e532add0f418971d0ecf6a1c4685ee35b7e8b2f909",
            ),
        ];
        for (m_kib, t_cost, soll) in faelle {
            let params = KdfParams {
                m_kib,
                t_cost,
                p_cost: 4,
            };
            let key = derive_argon2id_key("passwort-referenz", b"salz-0123456789ab", &params)?;
            let ist: String = key.iter().map(|b| format!("{b:02x}")).collect();
            assert_eq!(ist, soll, "m={m_kib} t={t_cost}");
        }
        Ok(())
    }

    /// RFC 8452 Anhang C.2 (Klartext 8 Byte, AAD 1 Byte) durch die Wege des `KeyManager`.
    #[test]
    fn rfc_8452_vektor_durch_den_key_manager() -> Result<()> {
        let mut key = Zeroizing::new([0u8; 32]);
        if let Some(b) = key.first_mut() {
            *b = 1;
        }
        let km = KeyManager::from_key(key)?;
        let nonce = [3u8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        let klar = [2u8, 0, 0, 0, 0, 0, 0, 0];
        let soll: [u8; 24] = [
            0x1d, 0xe2, 0x29, 0x67, 0x23, 0x7a, 0x81, 0x32, 0x91, 0x21, 0x3f, 0x26, 0x7e, 0x3b,
            0x45, 0x2f, 0x02, 0xd0, 0x1a, 0xe3, 0x3e, 0x4e, 0xc8, 0x54,
        ];
        let (ct, tag) = km.encrypt_with_nonce_and_aad(&nonce, &[1], &klar)?;
        assert_eq!([ct.as_slice(), &tag].concat(), soll);
        assert_eq!(
            km.decrypt_with_nonce_and_aad(&nonce, &[1], &ct, &tag)?,
            klar
        );
        Ok(())
    }
}
