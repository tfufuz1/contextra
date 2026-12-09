//! `install.key`: 32 Zufallsbytes je Installation für Packer-Marker (`D-123`, `I-CRY-2`).
//!
//! Die Datei liegt im Store-Verzeichnis und wird über `Vfs::write_atomic_private` geschrieben:
//! nur der Eigentümer darf sie lesen (Unix `0600`, Windows Eigentümer-ACL), schon an der
//! Temp-Datei, ohne Fenster mit Standardrechten. Die Rechte setzt die `Vfs`-Implementierung
//! (`RealFs`); ein Vfs ohne diese Fähigkeit liefert `Unsupported` statt still Standardrechten.

use std::path::Path;

use hmac::{Hmac, Mac};
use rand::RngCore;
use sha2::Sha256;
use zeroize::Zeroizing;

use contextra_ports::Vfs;

use crate::error::{CryptoError, Result};

/// Dateiname im Store-Verzeichnis.
pub const INSTALL_KEY_FILE: &str = "install.key";
const KEY_LEN: usize = 32;
const MARKER_DOMAIN: &[u8] = b"contextra/install-key/marker/v1\0";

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
            let bytes = Zeroizing::new(vfs.read(&path)?);
            let key: [u8; KEY_LEN] = bytes.as_slice().try_into().map_err(|_| {
                CryptoError::InvalidInput(format!(
                    "{INSTALL_KEY_FILE} hat {} statt {KEY_LEN} Byte",
                    bytes.len()
                ))
            })?;
            return Ok(Self(Zeroizing::new(key)));
        }
        let mut key = Zeroizing::new([0u8; KEY_LEN]);
        rand::rngs::OsRng.fill_bytes(key.as_mut_slice());
        vfs.write_atomic_private(&path, key.as_slice())?;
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
}
