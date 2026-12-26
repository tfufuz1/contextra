//! `keys.hdr`: zufälliger DEK, umhüllt mit einem Argon2id-KEK (SPEC §6.8, `D-63`, `W-92`).
//!
//! Aufbau (94 Byte): `b"CKH1" | kdf_id:u8 | m_kib:u32le | t:u32le | p:u8 | salt[16] | nonce[12]
//! | wrapped_dek[48] | crc32:u32le`. Die Felder bis einschließlich `salt` sind AAD der Umhüllung,
//! `crc32` deckt alle vorherigen 90 Byte. Geschrieben wird nur über `Vfs::write_atomic_private` (0600, `D-123`).

use std::path::Path;
use std::sync::{Mutex, PoisonError};

use aes_gcm_siv::aead::{Aead, KeyInit, Payload};
use aes_gcm_siv::{Aes256GcmSiv, Nonce};
use zeroize::Zeroizing;

use contextra_ports::Vfs;
use contextra_types::ContextraError;

use crate::crypto::{derive_argon2id_key, KdfParams, KeyManager, SecretString};
use crate::error::{CryptoError, Result};

/// Dateiname im Store-Verzeichnis.
pub const KEYS_FILE: &str = "keys.hdr";
const MAGIC: [u8; 4] = *b"CKH1";
const KDF_ARGON2ID: u8 = 1;
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 12;
const WRAPPED_LEN: usize = 48;
const AAD_LEN: usize = 14 + SALT_LEN;
const BODY_LEN: usize = AAD_LEN + NONCE_LEN + WRAPPED_LEN;
const FILE_LEN: usize = BODY_LEN + 4;

/// Sperrdatei einer laufenden oder unvollständigen Vernichtung (`B-320`).
pub(crate) const WIPE_MARKER: &str = "keys.wipe";

/// Lehnt jedes Öffnen und Anlegen ab, solange eine Vernichtung in `dir` nicht abgeschlossen ist:
/// Schlüsseldateien, die sich nicht überschreiben ließen, liegen dann noch da.
pub(crate) fn ensure_not_wiping(vfs: &dyn Vfs, dir: &Path) -> Result<()> {
    if vfs.exists(&dir.join(WIPE_MARKER))? {
        return Err(CryptoError::Crypto(
            "Vernichtung der Schlüssel nicht abgeschlossen, wipe_medium wiederholen".to_string(),
        ));
    }
    Ok(())
}

/// Serialisiert Passphrasenwechsel: Lesen und Ersetzen von `keys.hdr` bilden sonst keine Einheit,
/// und zwei Wechsel mit derselben alten Passphrase meldeten beide Erfolg. Prozessübergreifend
/// schützt die Verzeichnissperre des Stores.
static WECHSEL: Mutex<()> = Mutex::new(());

/// Gleiche Meldung für jeden Entsperrfehler: kein Hinweis, ob Passphrase oder Daten falsch sind.
pub(crate) fn unlock_failed() -> CryptoError {
    CryptoError::InvalidInput("keys.hdr: Entsperren fehlgeschlagen".to_string())
}

pub(crate) fn corrupt(what: &str) -> CryptoError {
    CryptoError::Crypto(format!("keys.hdr beschädigt: {what}"))
}

pub(crate) struct Parsed {
    pub(crate) params: KdfParams,
    salt: [u8; SALT_LEN],
    nonce: [u8; NONCE_LEN],
    wrapped: [u8; WRAPPED_LEN],
}

fn encode(
    params: &KdfParams,
    salt: &[u8; SALT_LEN],
    nonce: &[u8; NONCE_LEN],
    wrapped: &[u8],
) -> Vec<u8> {
    let mut out = Vec::with_capacity(FILE_LEN);
    out.extend_from_slice(&MAGIC);
    out.push(KDF_ARGON2ID);
    out.extend_from_slice(&params.m_kib.to_le_bytes());
    out.extend_from_slice(&params.t_cost.to_le_bytes());
    // `validate()` begrenzt `p_cost` auf 1…8, die Verengung auf `u8` verliert nichts.
    out.push(u8::try_from(params.p_cost).unwrap_or(u8::MAX));
    out.extend_from_slice(salt);
    out.extend_from_slice(nonce);
    out.extend_from_slice(wrapped);
    let crc = crc32fast::hash(&out);
    out.extend_from_slice(&crc.to_le_bytes());
    out
}

fn parse(bytes: &[u8]) -> Result<Parsed> {
    if bytes.len() != FILE_LEN {
        return Err(corrupt("Länge"));
    }
    let (body, crc) = bytes.split_at(BODY_LEN);
    let crc: [u8; 4] = crc.try_into().map_err(|_| corrupt("Länge"))?;
    if crc32fast::hash(body) != u32::from_le_bytes(crc) {
        return Err(corrupt("Prüfsumme"));
    }
    let (magic, rest) = body.split_at(4);
    if magic != MAGIC {
        return Err(corrupt("Magic"));
    }
    let (fixed, rest) = rest.split_at(10);
    let (kdf_id, m_t_p) = fixed.split_first().ok_or_else(|| corrupt("Länge"))?;
    if *kdf_id != KDF_ARGON2ID {
        return Err(corrupt("KDF-Kennung"));
    }
    let word = |i: usize| -> Result<u32> {
        let slice = m_t_p.get(i..i + 4).ok_or_else(|| corrupt("Länge"))?;
        let b: [u8; 4] = slice.try_into().map_err(|_| corrupt("Länge"))?;
        Ok(u32::from_le_bytes(b))
    };
    let p = *m_t_p.get(8).ok_or_else(|| corrupt("Länge"))?;
    let params = KdfParams {
        m_kib: word(0)?,
        t_cost: word(4)?,
        p_cost: u32::from(p),
    };
    params.validate()?;
    let (salt, rest) = rest.split_at(SALT_LEN);
    let (nonce, wrapped) = rest.split_at(NONCE_LEN);
    Ok(Parsed {
        params,
        salt: salt.try_into().map_err(|_| corrupt("Salt"))?,
        nonce: nonce.try_into().map_err(|_| corrupt("Nonce"))?,
        wrapped: wrapped.try_into().map_err(|_| corrupt("DEK"))?,
    })
}

fn wrap(kek: &[u8; 32], aad: &[u8], nonce: &[u8; NONCE_LEN], dek: &[u8; 32]) -> Result<Vec<u8>> {
    let cipher = Aes256GcmSiv::new_from_slice(kek)
        .map_err(|e| CryptoError::Crypto(format!("KEK-Initialisierung: {e}")))?;
    cipher
        .encrypt(Nonce::from_slice(nonce), Payload { msg: dek, aad })
        .map_err(|_| CryptoError::Crypto("DEK-Umhüllung fehlgeschlagen".to_string()))
}

fn unwrap_dek(kek: &[u8; 32], aad: &[u8], p: &Parsed) -> Result<Zeroizing<[u8; 32]>> {
    let cipher = Aes256GcmSiv::new_from_slice(kek).map_err(|_| unlock_failed())?;
    let plain = Zeroizing::new(
        cipher
            .decrypt(
                Nonce::from_slice(&p.nonce),
                Payload {
                    msg: &p.wrapped,
                    aad,
                },
            )
            .map_err(|_| unlock_failed())?,
    );
    if plain.len() != 32 {
        return Err(unlock_failed());
    }
    // Direkt in den Schutzpuffer kopieren: ein Zwischenarray bliebe ungenullt auf dem Stack.
    let mut dek = Zeroizing::new([0u8; 32]);
    dek.copy_from_slice(&plain);
    Ok(dek)
}

/// Liest eine Schlüsseldatei von höchstens `max` Byte. Die Länge wird vor der Allokation geprüft:
/// Wer die Datei schreiben kann, bestimmte sonst den Speicherbedarf beim Öffnen.
pub(crate) fn read_bounded(vfs: &dyn Vfs, path: &Path, max: usize) -> Result<Vec<u8>> {
    let max = u64::try_from(max).map_err(|_| CryptoError::IntegrityViolation)?;
    if vfs.len(path)? > max {
        return Err(CryptoError::Crypto(format!(
            "Schlüsseldatei größer als {max} Byte"
        )));
    }
    Ok(vfs.read(path)?)
}

pub(crate) fn read_parsed(vfs: &dyn Vfs, dir: &Path) -> Result<(Vec<u8>, Parsed)> {
    ensure_not_wiping(vfs, dir)?;
    let path = &dir.join(KEYS_FILE);
    if !vfs.exists(path)? {
        return Err(CryptoError::Storage(
            ContextraError::UnsupportedStoreVersion {
                found: "verschlüsselter Store ohne keys.hdr".into(),
            },
        ));
    }
    let bytes = read_bounded(vfs, path, FILE_LEN)?;
    let parsed = parse(&bytes)?;
    Ok((bytes, parsed))
}

pub(crate) fn unwrap_with_passphrase(
    bytes: &[u8],
    parsed: &Parsed,
    passphrase: &SecretString,
) -> Result<Zeroizing<[u8; 32]>> {
    let kek = derive_argon2id_key(passphrase.expose(), &parsed.salt, &parsed.params)?;
    let aad = bytes.get(..AAD_LEN).ok_or_else(|| corrupt("Länge"))?;
    unwrap_dek(&kek, aad, parsed)
}

fn seal_file(dek: &[u8; 32], passphrase: &SecretString, params: &KdfParams) -> Result<Vec<u8>> {
    let mut salt = [0u8; SALT_LEN];
    let mut nonce = [0u8; NONCE_LEN];
    crate::zufall::fuellen(&mut salt)?;
    crate::zufall::fuellen(&mut nonce)?;
    let kek = derive_argon2id_key(passphrase.expose(), &salt, params)?;
    // AAD = die ersten `AAD_LEN` Byte der fertigen Datei; dafür zuerst mit leerer Umhüllung kodieren.
    let vorlage = encode(params, &salt, &nonce, &[0u8; WRAPPED_LEN]);
    let aad = vorlage.get(..AAD_LEN).ok_or_else(|| corrupt("Länge"))?;
    let wrapped = wrap(&kek, aad, &nonce, dek)?;
    Ok(encode(params, &salt, &nonce, &wrapped))
}

impl KeyManager {
    /// Legt `keys.hdr` mit neuem Zufalls-DEK an und liefert den `KeyManager` dazu.
    ///
    /// `dir` muss bereits dauerhaft existieren (Aufgabe des Aufrufers inkl. `sync_dir`).
    ///
    /// # Errors
    /// `InvalidInput` bei leerer Passphrase, unzulässigen Kosten oder wenn `keys.hdr` schon
    /// existiert (ein vorhandener DEK wird nie überschrieben); `Storage` bei Schreibfehlern.
    pub fn create(
        vfs: &dyn Vfs,
        dir: &Path,
        passphrase: &SecretString,
        params: &KdfParams,
    ) -> Result<Self> {
        params.validate_new_store()?;
        ensure_not_wiping(vfs, dir)?;
        let path = dir.join(KEYS_FILE);
        if vfs.exists(&path)? {
            return Err(CryptoError::InvalidInput(
                "keys.hdr existiert bereits".to_string(),
            ));
        }
        let mut dek = Zeroizing::new([0u8; 32]);
        crate::zufall::fuellen(dek.as_mut_slice())?;
        let file = seal_file(&dek, passphrase, params)?;
        vfs.write_atomic_private(&path, &file)?;
        Self::from_key(dek)
    }

    /// Entsperrt `keys.hdr` mit der Passphrase.
    ///
    /// # Errors
    /// `UnsupportedStoreVersion` ohne `keys.hdr` (`D-92`); `InvalidInput` mit immer gleicher
    /// Meldung bei falscher Passphrase; `Crypto` bei beschädigter Datei.
    pub fn unlock(vfs: &dyn Vfs, dir: &Path, passphrase: &SecretString) -> Result<Self> {
        let (bytes, parsed) = read_parsed(vfs, dir)?;
        Self::from_key(unwrap_with_passphrase(&bytes, &parsed, passphrase)?)
    }

    /// Ändert die Passphrase: nur der KEK ist neu, der DEK bleibt (`W-92`). Die Datei wird per
    /// `write_atomic` ersetzt; bei Fehler oder Absturz bleibt die alte oder die neue gültig.
    ///
    /// # Errors
    /// Wie [`Self::unlock`]; die Datei bleibt dann unverändert.
    pub fn change_passphrase(
        vfs: &dyn Vfs,
        dir: &Path,
        old: &SecretString,
        new: SecretString,
    ) -> Result<()> {
        let path = dir.join(KEYS_FILE);
        let _wechsel = WECHSEL.lock().unwrap_or_else(PoisonError::into_inner);
        let (bytes, parsed) = read_parsed(vfs, dir)?;
        let dek = unwrap_with_passphrase(&bytes, &parsed, old)?;
        let file = seal_file(&dek, &new, &parsed.params)?;
        vfs.write_atomic_private(&path, &file)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use contextra_testkit::crash_vfs::{CrashSeed, CrashVfs};

    #[test]
    fn zu_grosse_schluesseldatei_wird_vor_dem_lesen_abgelehnt() {
        let vfs = CrashVfs::new(CrashSeed(1));
        let path = Path::new("/k");
        vfs.write_atomic(path, &[0; 17]).unwrap();
        assert!(read_bounded(&vfs, path, 16).is_err());
        assert_eq!(read_bounded(&vfs, path, 17).unwrap().len(), 17);
    }
}
