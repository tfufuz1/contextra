//! `install.key`: 32 Zufallsbytes je Installation für Packer-Marker (`D-123`, `I-CRY-2`).
//!
//! Die Datei liegt im Store-Verzeichnis und wird über `Vfs::write_atomic_private` geschrieben:
//! nur der Eigentümer darf sie lesen (Unix `0600`, Windows Eigentümer-ACL), schon an der
//! Temp-Datei, ohne Fenster mit Standardrechten. Die Rechte setzt die `Vfs`-Implementierung
//! (`RealFs`); ein Vfs ohne diese Fähigkeit liefert `Unsupported` statt still Standardrechten.

use std::path::Path;

use hmac::{Hmac, Mac};
use sha2::Sha256;
use zeroize::{Zeroize, Zeroizing};

use contextra_ports::Vfs;

use crate::error::{CryptoError, Result};

/// Dateiname im Store-Verzeichnis.
pub const INSTALL_KEY_FILE: &str = "install.key";
const KEY_LEN: usize = 32;
const INSTALL_KEY_DERIVE_INFO: &[u8] = b"CTX-INSTALL-KEY-V2";
const MARKER_DOMAIN: &[u8] = b"contextra/install-key/marker/v1\0";
const URI_DOC_KEY_DOMAIN: &[u8] = b"contextra/install-key/uri-doc-key/v1\0";
const COMMIT_EPOCH_DOMAIN: &[u8] = b"contextra/commit-epoch/v1\0";
const PROOF_SUBJECT_HASH_DOMAIN: &[u8] = b"contextra/proof-subject-hash/v1\0";

/// Installationsschlüssel. Kein `Clone`, `Default` oder `Serialize` (SPEC R-2).
pub struct InstallKey(Zeroizing<[u8; KEY_LEN]>);

impl std::fmt::Debug for InstallKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("InstallKey(***REDACTED***)")
    }
}

impl InstallKey {
    /// `dir` muss bereits dauerhaft existieren. Lädt `dir/install.key` oder legt die Datei mit 32 Zufallsbytes (`OsRng`) neu an.
    ///
    /// Eine vorhandene Datei mit falscher Länge wird nie still ersetzt, sonst änderten sich alle
    /// Marker unbemerkt.
    ///
    /// # Errors
    /// `Storage` bei Lese-/Schreibfehlern (eine alte Datei bleibt dann unverändert),
    /// `InvalidInput` bei beschädigter Datei.
    pub fn load_or_create(vfs: &dyn Vfs, dir: &Path) -> Result<Self> {
        let path = dir.join(INSTALL_KEY_FILE);
        if vfs.exists(&path)? {
            let wrong_len = |len: u64| {
                CryptoError::InvalidInput(format!(
                    "{INSTALL_KEY_FILE} hat {len} statt {KEY_LEN} Byte"
                ))
            };
            // Länge vor dem Lesen: Wer die Datei schreiben kann, bestimmte sonst den Speicher.
            let len = vfs.len(&path)?;
            if u64::try_from(KEY_LEN) != Ok(len) {
                return Err(wrong_len(len));
            }
            let bytes = Zeroizing::new(vfs.read(&path)?);
            if bytes.len() != KEY_LEN {
                return Err(wrong_len(u64::try_from(bytes.len()).unwrap_or(u64::MAX)));
            }
            let mut key = Zeroizing::new([0u8; KEY_LEN]);
            key.copy_from_slice(&bytes);
            return Ok(Self(key));
        }
        let mut key = Zeroizing::new([0u8; KEY_LEN]);
        crate::zufall::fuellen(key.as_mut_slice())?;
        vfs.write_atomic_private(&path, key.as_slice())?;
        Ok(Self(key))
    }

    /// Leitet den Installationsschlüssel deterministisch aus dem Store-Schlüssel ab, ohne eine
    /// Klartext-`install.key`-Datei im verschlüsselten Store abzulegen (`#A3`).
    ///
    /// # Errors
    /// `Crypto` bei Fehlern der Schlüsselableitung.
    pub fn from_store_key(km: &crate::KeyManager) -> Result<Self> {
        let key = km.derive_subkey(INSTALL_KEY_DERIVE_INFO)?;
        Ok(Self(key))
    }

    /// Deterministischer 8-Byte-Marker zu `text` (`HMAC-SHA256`, erste 8 Byte).
    ///
    /// # Errors
    /// `Crypto`, falls die MAC-Initialisierung scheitert (bei 32-Byte-Schlüssel nicht erwartet).
    pub fn marker(&self, text: &str) -> Result<[u8; 8]> {
        let mut mac = <Hmac<Sha256> as Mac>::new_from_slice(self.0.as_slice())
            .map_err(|e| CryptoError::Crypto(format!("Marker-MAC: {e}")))?;
        mac.update(MARKER_DOMAIN);
        mac.update(text.as_bytes());
        let digest = mac.finalize().into_bytes();
        let mut out = [0u8; 8];
        for (slot, byte) in out.iter_mut().zip(digest.iter()) {
            *slot = *byte;
        }
        Ok(out)
    }

    /// Deterministischer 32-Byte-Dokumentenschlüssel für `uri` (`HMAC-SHA256`).
    ///
    /// # Errors
    /// `Crypto`, falls die MAC-Initialisierung scheitert.
    pub fn uri_doc_key(&self, uri: &str) -> Result<[u8; 32]> {
        let mut mac = <Hmac<Sha256> as Mac>::new_from_slice(self.0.as_slice())
            .map_err(|e| CryptoError::Crypto(format!("URI-Doc-Key-MAC: {e}")))?;
        mac.update(URI_DOC_KEY_DOMAIN);
        mac.update(uri.as_bytes());
        let digest = mac.finalize().into_bytes();
        digest
            .as_slice()
            .try_into()
            .map_err(|_| CryptoError::Crypto("URI-Doc-Key-Länge".to_string()))
    }

    /// Berechnet den epochengebundenen `subject_hash` für einen Löschnachweis (`#A9`).
    ///
    /// Leitet zuerst per HMAC-SHA256 über `b"contextra/commit-epoch/v1\0" ‖ commit_epoch_le`
    /// einen Epochen-Commitment-Schlüssel ab und berechnet damit den `subject_hash` über
    /// `(tenant, col, doc_key)`. Das trennt das Beleg-Commitment kryptographisch von
    /// [`Self::uri_doc_key`].
    ///
    /// # Errors
    /// `InvalidLength` bei zu langem `doc_key`, `Crypto` bei MAC-Fehlern.
    pub fn proof_subject_hash(
        &self,
        commit_epoch: u64,
        tenant: u64,
        col: u32,
        doc_key: &[u8],
    ) -> Result<[u8; 32]> {
        let doc_key_len = u32::try_from(doc_key.len())
            .map_err(|_| CryptoError::InvalidLength("doc_key zu lang".to_string()))?;

        let mut epoch_mac = <Hmac<Sha256> as Mac>::new_from_slice(self.0.as_slice())
            .map_err(|e| CryptoError::Crypto(format!("Commit-Epoch-MAC: {e}")))?;
        epoch_mac.update(COMMIT_EPOCH_DOMAIN);
        epoch_mac.update(&commit_epoch.to_le_bytes());
        let mut epoch_raw = epoch_mac.finalize().into_bytes();
        // Direkt in den Schutzpuffer: Ein Zwischenarray bliebe ungenullt auf dem Stack.
        let mut epoch_key = Zeroizing::new([0u8; 32]);
        epoch_key.copy_from_slice(&epoch_raw);
        epoch_raw.as_mut_slice().zeroize();

        let mut sub_mac = <Hmac<Sha256> as Mac>::new_from_slice(epoch_key.as_slice())
            .map_err(|e| CryptoError::Crypto(format!("Proof-Subject-Hash-MAC: {e}")))?;
        sub_mac.update(PROOF_SUBJECT_HASH_DOMAIN);
        sub_mac.update(&tenant.to_le_bytes());
        sub_mac.update(&col.to_le_bytes());
        sub_mac.update(&doc_key_len.to_le_bytes());
        sub_mac.update(doc_key);
        let digest = sub_mac.finalize().into_bytes();
        digest
            .as_slice()
            .try_into()
            .map_err(|_| CryptoError::Crypto("Proof-Subject-Hash-Länge".to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::KeyManager;

    fn key_from_bytes(bytes: [u8; 32]) -> InstallKey {
        let km = KeyManager::from_key(Zeroizing::new(bytes)).unwrap();
        InstallKey::from_store_key(&km).unwrap()
    }

    #[test]
    fn from_store_key_ist_deterministisch_und_schluesselgebunden() {
        let a1 = key_from_bytes([0x11; 32]);
        let a2 = key_from_bytes([0x11; 32]);
        let b = key_from_bytes([0x22; 32]);
        assert_eq!(a1.marker("x").unwrap(), a2.marker("x").unwrap());
        assert_ne!(a1.marker("x").unwrap(), b.marker("x").unwrap());
    }

    #[test]
    fn uri_doc_key_trennt_uris_und_schluessel() {
        let a = key_from_bytes([0x11; 32]);
        let b = key_from_bytes([0x22; 32]);
        let k1 = a.uri_doc_key("file:///a.txt").unwrap();
        let k2 = a.uri_doc_key("file:///a.txt").unwrap();
        let k3 = a.uri_doc_key("file:///b.txt").unwrap();
        let kb = b.uri_doc_key("file:///a.txt").unwrap();
        assert_eq!(k1, k2);
        assert_ne!(k1, k3);
        assert_ne!(k1, kb);
    }

    #[test]
    fn proof_subject_hash_trennt_epoche_mandant_sammlung_doc_und_uri_doc_key() {
        let k = key_from_bytes([0x33; 32]);
        let uri_key = k.uri_doc_key("doc://1").unwrap();
        let base = k.proof_subject_hash(1, 10, 2, b"doc://1").unwrap();
        assert_eq!(base, k.proof_subject_hash(1, 10, 2, b"doc://1").unwrap());
        assert_ne!(base, uri_key);
        assert_ne!(base, k.proof_subject_hash(2, 10, 2, b"doc://1").unwrap());
        assert_ne!(base, k.proof_subject_hash(1, 11, 2, b"doc://1").unwrap());
        assert_ne!(base, k.proof_subject_hash(1, 10, 3, b"doc://1").unwrap());
        assert_ne!(base, k.proof_subject_hash(1, 10, 2, b"doc://2").unwrap());
        let other = key_from_bytes([0x44; 32]);
        assert_ne!(
            base,
            other.proof_subject_hash(1, 10, 2, b"doc://1").unwrap()
        );
    }
}
