//! Kryptografischer Zufall aus dem Betriebssystem (`OsRng`), fehlbar statt paniken (CG-05).
//!
//! Scheitert die Entropiequelle, bricht die Operation mit `CryptoError::Crypto` ab.
//! Es gibt keinen Rückfall auf einen anderen Zufall.

use rand::RngCore;

use crate::error::{CryptoError, Result};

/// Füllt `buf` mit Zufallsbytes aus dem Betriebssystem.
///
/// # Errors
/// `Crypto`, falls das Betriebssystem keine Zufallsbytes liefert.
pub(crate) fn fuellen(buf: &mut [u8]) -> Result<()> {
    rand::rngs::OsRng
        .try_fill_bytes(buf)
        .map_err(|e| CryptoError::Crypto(format!("OS-Zufall nicht verfügbar: {e}")))
}
