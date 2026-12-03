//! # Hilfswerkzeuge fuer den Store (Ring 1)
//!
//! Stellt universelle Hilfsfunktionen bereit, insbesondere fuer deterministische
//! Hashberechnungen und Byte-Konvertierungen.

// FILE-CONTEXT: Utility functions for contextra-store (fsync helpers, etc.) (TS: 2026-08-29T17:17:31Z) (SESSION: 8f882f1f)
//! Utility functions for storage engine operations.

use contextra_types::{ContextraError, Result};
use std::fmt;
use std::path::Path;

#[cfg(not(contextra_loom))]
use crate::lsm::config::DurabilityMode;

pub(crate) use crate::fsync::fsync_parent_dir;

/// Kapselung eines versiegelten Datensatzes.
#[derive(Clone, PartialEq, Eq)]
pub struct SealedEnvelope {
    payload: Vec<u8>,
}

impl SealedEnvelope {
    /// Erzeugt einen neuen [`SealedEnvelope`].
    #[must_use]
    pub fn new(payload: Vec<u8>) -> Self {
        Self { payload }
    }

    /// Liefert die Rohdaten des Umschlags.
    #[must_use]
    pub fn payload(&self) -> &[u8] {
        &self.payload
    }
}

impl fmt::Debug for SealedEnvelope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SealedEnvelope([REDACTED, len={}])", self.payload.len())
    }
}

/// Lokaler Trait zur Versiegelung von Datensätzen (Ersatz für externe Krypto-Kopplungen).
pub trait RecordSealer: Send + Sync {
    /// Versiegelt Klartextdaten deterministisch oder mit Umschlag.
    ///
    /// # Errors
    /// Liefert einen Fehler zurück, falls die Versiegelung fehlschlägt.
    fn seal(&self, key: &[u8], plaintext: &[u8]) -> Result<SealedEnvelope>;

    /// Öffnet einen versiegelten Datensatz.
    ///
    /// # Errors
    /// Liefert einen Fehler zurück, falls die Entsiegelung fehlschlägt.
    fn open(&self, key: &[u8], envelope: &[u8]) -> Result<Vec<u8>>;
}

/// Lokaler Trait zur Authentisierung von Datensätzen und Blöcken.
pub trait RecordAuthenticator: Send + Sync {
    /// Berechnet ein Authentisierungs-Tag über gegebene Daten.
    ///
    /// # Errors
    /// Liefert einen Fehler zurück, falls das Tag nicht erzeugt werden kann.
    fn authenticate(&self, key: &[u8], data: &[u8]) -> Result<[u8; 32]>;

    /// Verifiziert ein Authentisierungs-Tag gegen gegebene Daten.
    ///
    /// # Errors
    /// Liefert einen Fehler zurück, falls die Verifikation fehlschlägt.
    fn verify(&self, key: &[u8], data: &[u8], expected_tag: &[u8; 32]) -> Result<bool>;
}

/// Typgelöschter Lebensdauer-Anteil (WP-L1): hält z. B. die Verzeichnissperre eines Stores,
/// solange ein nicht getrackter, aber besitzgebundener Hintergrund-Task (WAL-Flusher) läuft.
pub(crate) type KeepAlive = std::sync::Arc<dyn std::any::Any + Send + Sync>;

/// Sperre des Datenverzeichnisses.
///
/// Hält `.dirlock` ([`contextra_sys::DirLock`]) und zusätzlich die bisherige Sperrdatei
/// `LOCK`, damit eine ältere Version nicht parallel auf dasselbe Verzeichnis zugreift.
/// Beide Dateien bleiben beim `Drop` liegen (`R-4`).
#[cfg(not(contextra_loom))]
#[derive(Debug)]
// ANCHOR[contextra-store:ROOT-UTIL-001]
pub(crate) struct StoreDirLock {
    _locks: Option<(contextra_sys::DirLock, contextra_sys::DirLock)>,
}

#[cfg(not(contextra_loom))]
impl StoreDirLock {
    /// Versucht genau einmal, das Verzeichnis exklusiv zu sperren.
    ///
    /// `Ok(None)` heißt: ein anderer Halter besitzt die Sperre; der Aufrufer entscheidet
    /// über gebundenes Warten (`lsm::lifetime::acquire_dir_lock`).
    ///
    /// # Errors
    /// I/O-Fehler beim Anlegen der Sperrdateien; fehlende Sperrunterstützung bei
    /// jedem persistierenden `DurabilityMode`.
    pub(crate) fn try_acquire(dir: &Path, durability_mode: DurabilityMode) -> Result<Option<Self>> {
        let both = contextra_sys::DirLock::try_acquire(dir).and_then(|current| {
            let legacy = contextra_sys::DirLock::try_acquire_file(dir.join("LOCK"))?;
            Ok((current, legacy))
        });
        match both {
            Ok(locks) => Ok(Some(Self {
                _locks: Some(locks),
            })),
            Err(contextra_sys::Error::AlreadyLocked { .. }) => Ok(None),
            Err(contextra_sys::Error::Unsupported(what))
                if durability_mode == DurabilityMode::MemoryOnly =>
            {
                tracing::warn!(
                    "Dateisperre auf diesem Dateisystem nicht unterstützt ({}); fahre ohne Sperre fort: {what}",
                    dir.display()
                );
                Ok(Some(Self { _locks: None }))
            }
            Err(e) => Err(ContextraError::Storage(format!(
                "Verzeichnissperre in {} fehlgeschlagen: {e}",
                dir.display()
            ))),
        }
    }
}

/// Prozessweiter Zaehler fuer eindeutige Temp-Dateinamen (`MANIFEST.new.*`, `.wal_integrity_key.tmp.*`).
///
/// Liegt bewusst in `util` und nicht hinter einem `cfg(not(contextra_loom))`-Modul, weil produktiver Code
/// in `wal` darauf zugreift. Ein `std`-Atomic ist hier beabsichtigt: der Zaehler ist kein
/// Synchronisationsprotokoll, und Loom-Atomics sind nicht `const`-initialisierbar.
static TEMP_FILE_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

pub(crate) fn next_temp_file_counter() -> u64 {
    TEMP_FILE_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

// ── Panikfreie Byte- und Konvertierungshelfer (WP-G1, `R-1`) ────────────────
//
// Persistierte Formate (SSTable, WAL, Manifest, Journal) werden ausschließlich
// über diese Helfer dekodiert: Ein zu kurzer Puffer oder eine nicht darstellbare
// Länge ist Korruption und liefert `ContextraError::Storage`, nie einen Panic.
// Unter `cfg(contextra_loom)` sind nicht alle Verbraucher eingebunden.

/// Liefert `buf[start..end]` oder einen `Storage`-Korruptionsfehler.
///
/// # Errors
/// `ContextraError::Storage`, wenn der Bereich ungültig ist oder über `buf` hinausreicht.
#[cfg_attr(contextra_loom, allow(dead_code))]
pub(crate) fn slice_at<'a>(
    buf: &'a [u8],
    start: usize,
    end: usize,
    what: &str,
) -> Result<&'a [u8]> {
    buf.get(start..end).ok_or_else(|| {
        ContextraError::Storage(format!(
            "corrupted {what}: range {start}..{end} out of {}",
            buf.len()
        ))
    })
}

/// Liefert `buf[start..start + N]` als Array oder einen `Storage`-Korruptionsfehler.
///
/// # Errors
/// `ContextraError::Storage`, wenn `start + N` überläuft oder über `buf` hinausreicht.
#[cfg_attr(contextra_loom, allow(dead_code))]
pub(crate) fn array_at<const N: usize>(buf: &[u8], start: usize, what: &str) -> Result<[u8; N]> {
    let end = start
        .checked_add(N)
        .ok_or_else(|| ContextraError::Storage(format!("corrupted {what}: offset overflow")))?;
    let s = slice_at(buf, start, end, what)?;
    <[u8; N]>::try_from(s).map_err(|_| ContextraError::Storage(format!("corrupted {what}: width")))
}

/// Liest ein `u16` (Little Endian) an `start`.
///
/// # Errors
/// `ContextraError::Storage` bei zu kurzem Puffer.
#[cfg_attr(contextra_loom, allow(dead_code))]
pub(crate) fn le_u16_at(buf: &[u8], start: usize, what: &str) -> Result<u16> {
    array_at::<2>(buf, start, what).map(u16::from_le_bytes)
}

/// Liest ein `u32` (Little Endian) an `start`.
///
/// # Errors
/// `ContextraError::Storage` bei zu kurzem Puffer.
#[cfg_attr(contextra_loom, allow(dead_code))]
pub(crate) fn le_u32_at(buf: &[u8], start: usize, what: &str) -> Result<u32> {
    array_at::<4>(buf, start, what).map(u32::from_le_bytes)
}

/// Liest ein `u64` (Little Endian) an `start`.
///
/// # Errors
/// `ContextraError::Storage` bei zu kurzem Puffer.
#[cfg_attr(contextra_loom, allow(dead_code))]
pub(crate) fn le_u64_at(buf: &[u8], start: usize, what: &str) -> Result<u64> {
    array_at::<8>(buf, start, what).map(u64::from_le_bytes)
}

/// Wandelt eine persistierte `u64`-Länge/-Position in `usize`.
///
/// # Errors
/// `ContextraError::Storage`, wenn der Wert auf dieser Plattform nicht darstellbar ist
/// (z. B. > 4 GiB auf 32-Bit-Zielen) — das ist für persistierte Längen Korruption.
#[cfg_attr(contextra_loom, allow(dead_code))]
pub(crate) fn usize_from_u64(v: u64, what: &str) -> Result<usize> {
    usize::try_from(v)
        .map_err(|_| ContextraError::Storage(format!("{what} {v} exceeds platform usize")))
}

/// Bildet einen 64-Bit-Hash auf `0..m` ab (`m > 0` vorausgesetzt, sonst `0`).
///
/// Das Modulo wird in `u64` gerechnet; auf 64-Bit-Zielen ist das bit-identisch zu
/// `(h as usize) % m` (persistierte Bloom-Bitpositionen bleiben kompatibel).
#[cfg_attr(contextra_loom, allow(dead_code))]
#[inline]
#[must_use]
pub(crate) fn hash_index(h: u64, m: usize) -> usize {
    let m64 = m as u64; // usize → u64 ist auf allen unterstützten Zielen verlustfrei
    if m64 == 0 {
        return 0;
    }
    // Ergebnis < m ≤ usize::MAX, die Konvertierung kann daher nicht scheitern.
    usize::try_from(h % m64).unwrap_or(0)
}

/// Sättigende Konvertierung `f64 → u64` für Zähler, Raten und Metriken.
///
/// Dokumentierte Sättigung: `NaN` und negative Werte → `0`, Werte ≥ `u64::MAX` → `u64::MAX`,
/// Nachkommastellen werden abgeschnitten. **Nicht** für persistierte Formate verwenden.
#[cfg_attr(contextra_loom, allow(dead_code))]
#[inline]
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "f64→u64 per `as` ist in Rust definiert sättigend; einzige zentrale Stelle"
)]
pub(crate) fn saturating_f64_to_u64(x: f64) -> u64 {
    x as u64
}

/// Sättigende Konvertierung `f64 → usize` (Semantik wie [`saturating_f64_to_u64`]).
#[cfg_attr(contextra_loom, allow(dead_code))]
#[inline]
#[must_use]
pub(crate) fn saturating_f64_to_usize(x: f64) -> usize {
    usize::try_from(saturating_f64_to_u64(x)).unwrap_or(usize::MAX)
}

/// Sättigende Konvertierung `u128 → u64` für Dauer-Metriken (z. B. `as_nanos()`).
#[cfg_attr(contextra_loom, allow(dead_code))]
#[inline]
#[must_use]
pub(crate) fn saturating_u128_to_u64(x: u128) -> u64 {
    u64::try_from(x).unwrap_or(u64::MAX)
}
