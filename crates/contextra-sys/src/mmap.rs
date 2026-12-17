// STAND: 2026-11-08T00:00:00Z
// ZWECK: Read-only memory mapping facade over memmap2 (Ring 0 / SPEC §10.1 / INV-IO-1 / INV-ENCRYPT-REST-2)
// INVARIANTEN: Zero panic; typed error propagation; read-only mapping; bounded bounds checks
// SIEHE AUCH: docs/SPEC.md §7.7, §10.1

//! # Modul: Nur-Lese-Speicherabbildung (`mmap`)
//!
//! Dieses Modul stellt eine sichere Fassade für speicherabgebildete Dateien (Memory-Mapped I/O)
//! bereit, basierend auf der Crate `memmap2`.
//!
//! ## Ring-Zugehörigkeit und Verwendung
//! - **Ring 0 (Kern / Unsafe-Insel):** Kapselt den `unsafe`-Aufruf `memmap2::Mmap::map(file)`.
//! - **Verwendung im System:** Wird von `contextra-vector` (DiskANN-Vektorindizes) und
//!   `contextra-store` (SSTables) verwendet, um große Datenmengen extrem speichereffizient
//!   direkt aus dem Betriebssystem-Seitencache (Page Cache) ohne Heap-Kopien (Zero-Copy) zu lesen.
//!
//! ## Sicherheitsinvariante: Striktes Read-Only
//! Da mehrere Threads oder Prozesse gleichzeitig auf die Speicherabbildung zugreifen können,
//! wird ausschließlich eine unveränderliche Speicherabbildung ([`memmap2::Mmap`]) erzeugt.
//! Schreibende Speicherabbildungen (`MmapMut`) sind hier bewusst ausgeschlossen, um
//! Data Races (Datenwettläufe) im Rust-Adressraum auszuschließen.

use std::fs::File;
use std::io;

use crate::error::{Error, Result};

/// Typ der Nur-Lese-Abbildung aus [`mmap_readonly`]; Aufrufer brauchen so keine eigene
/// `memmap2`-Abhängigkeit (einziger Weg zur Abbildung führt über `sys`).
pub type ReadOnlyMap = memmap2::Mmap;

// ANCHOR[contextra-sys:MMAP-READONLY-001]
/// Erstellt eine unveränderliche Nur-Lese-Speicherabbildung (Read-Only Memory Map) für eine geöffnete Datei.
///
/// # Vorbedingung
/// Solange die Abbildung lebt, darf niemand (auch kein anderer Prozess) die Datei ändern oder
/// kürzen. Der Typ erzwingt das nicht (ES-4): eine Änderung verändert Daten hinter `&[u8]`, ein
/// Kürzen beendet den Prozess beim Zugriff mit `SIGBUS`. Aufrufer bilden deshalb nur
/// unveränderliche Dateien ab und halten die Verzeichnissperre ([`crate::DirLock`]).
pub fn mmap_readonly(file: &File) -> io::Result<ReadOnlyMap> {
    // SAFETY: `file` ist für die Dauer des Aufrufs offen. Dass sich die Datei danach nicht ändert,
    // sichert der Aufrufer zu (siehe „Vorbedingung“).
    unsafe { memmap2::Mmap::map(file) }
}

// ANCHOR[contextra-sys:MMAP-TYPINVARIANT-001]
/// Typzustands-Marker: Zeigt an, dass eine Datei vollständig versiegelt, unveränderlich
/// und prüfsummenverifiziert ist (gemäß INV-IO-1 und INV-ENCRYPT-REST-2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SealedReadOnly;

/// Typzustands-Marker: Zeigt an, dass eine Datei noch unversiegelt oder potenziell veränderlich ist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unsealed;

/// Ein typisierter Dateiwächter, der den Versiegelungszustand einer Datei zur Compilezeit
/// und Laufzeit abbildet.
#[derive(Debug)]
pub struct SealedFile<State = SealedReadOnly> {
    file: File,
    expected_len: u64,
    _marker: std::marker::PhantomData<State>,
}

impl SealedFile<SealedReadOnly> {
    /// Erstellt eine versiegelte Dateireferenz nach erfolgreicher Integritäts- und Prüfsummenverifikation.
    pub fn new_verified(file: File, expected_len: u64) -> io::Result<Self> {
        let meta = file.metadata()?;
        if meta.len() != expected_len {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "SealedFile verification failed: expected length {}, actual length {}",
                    expected_len,
                    meta.len()
                ),
            ));
        }
        Ok(Self {
            file,
            expected_len,
            _marker: std::marker::PhantomData,
        })
    }

    /// Gibt eine Referenz auf die zugrundeliegende [`File`] zurück.
    pub fn as_file(&self) -> &File {
        &self.file
    }

    /// Gibt die verifizierte Dateilänge in Bytes zurück.
    pub fn verified_len(&self) -> u64 {
        self.expected_len
    }

    /// Mappt die versiegelte Datei über die typgesicherte [`SealedMap`]-Abstraktion.
    pub fn map_readonly(&self) -> io::Result<SealedMap> {
        SealedMap::map_sealed(self)
    }
}

// ANCHOR[contextra-sys:MMAP-SEALED-MAP-001]
/// Sichere Nur-Lese-Speicherabbildung für versiegelte, unveränderliche Dateien (INV-IO-1).
#[derive(Debug)]
pub struct SealedMap {
    inner: memmap2::Mmap,
}

impl SealedMap {
    /// Mappt eine nachweislich versiegelte Datei in den virtuellen Adressraum.
    pub fn map_sealed(file: &SealedFile<SealedReadOnly>) -> io::Result<Self> {
        let inner = mmap_readonly(file.as_file())?;
        let mapped_len = inner.len() as u64;
        if mapped_len != file.verified_len() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "Mmap length mismatch: mapped {} bytes, expected {} bytes",
                    inner.len(),
                    file.verified_len()
                ),
            ));
        }
        Ok(Self { inner })
    }

    /// Liest einen Teilbereich der Speicherabbildung mit sicherer Grenzenprüfung.
    pub fn get_subslice(&self, offset: usize, len: usize) -> Result<&[u8]> {
        let end = offset.checked_add(len).ok_or_else(|| {
            Error::InvalidInput("slice offset + len overflowed usize".to_string())
        })?;
        self.inner
            .get(offset..end)
            .ok_or_else(|| Error::InvalidInput("slice bounds exceed mmap length".to_string()))
    }

    /// Gibt den gesamten Speicherinhalt als Byte-Slice zurück.
    pub fn as_slice(&self) -> &[u8] {
        &self.inner[..]
    }

    /// Hinweis an den Kernel: wahlfreie Zugriffe (kein Readahead). Auf Nicht-Unix wirkungslos.
    pub fn advise_random(&self) -> io::Result<()> {
        #[cfg(unix)]
        self.inner.advise(memmap2::Advice::Random)?;
        Ok(())
    }

    /// Hinweis an den Kernel: die ganze Abbildung wird gleich gelesen (Scan, Compaction).
    /// Auf Nicht-Unix wirkungslos.
    pub fn advise_will_need(&self) -> io::Result<()> {
        #[cfg(unix)]
        self.inner.advise(memmap2::Advice::WillNeed)?;
        Ok(())
    }

    /// Gibt die Länge der Speicherabbildung in Bytes zurück.
    pub fn len(&self) -> usize {
        self.inner.len()
    }

    /// Prüft, ob die Speicherabbildung leer ist (0 Bytes).
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
}

impl std::ops::Deref for SealedMap {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        &self.inner[..]
    }
}

impl AsRef<[u8]> for SealedMap {
    fn as_ref(&self) -> &[u8] {
        &self.inner[..]
    }
}

// ANCHOR[contextra-sys:MMAP-TESTS-001]
#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    #[cfg_attr(miri, ignore = "requires OS mmap")]
    fn test_mmap_readonly() -> std::result::Result<(), Box<dyn std::error::Error>> {
        let dir = std::env::temp_dir();
        let path = dir.join(format!(
            "contextra_sys_mmap_test_{}.bin",
            std::process::id()
        ));
        {
            let mut file = File::create(&path)?;
            file.write_all(b"contextra mmap readonly test payload")?;
        }
        let file = File::open(&path)?;
        let mmap = mmap_readonly(&file)?;
        assert_eq!(&mmap[..], b"contextra mmap readonly test payload");
        let _ = std::fs::remove_file(path);
        Ok(())
    }

    #[test]
    #[cfg_attr(miri, ignore = "requires OS mmap")]
    fn test_mmap_readonly_empty_file() -> std::result::Result<(), Box<dyn std::error::Error>> {
        let dir = std::env::temp_dir();
        let path = dir.join(format!(
            "contextra_sys_mmap_empty_{}.bin",
            std::process::id()
        ));
        {
            File::create(&path)?;
        }
        let file = File::open(&path)?;
        let mmap = mmap_readonly(&file)?;
        assert!(mmap.is_empty());
        let _ = std::fs::remove_file(path);
        Ok(())
    }

    #[test]
    #[cfg_attr(miri, ignore = "requires OS mmap")]
    fn test_mmap_readonly_large_file() -> std::result::Result<(), Box<dyn std::error::Error>> {
        let dir = std::env::temp_dir();
        let path = dir.join(format!(
            "contextra_sys_mmap_large_{}.bin",
            std::process::id()
        ));
        let payload = vec![0xABu8; 1024 * 1024]; // 1 MiB
        {
            let mut file = File::create(&path)?;
            file.write_all(&payload)?;
        }
        let file = File::open(&path)?;
        let mmap = mmap_readonly(&file)?;
        assert_eq!(mmap.len(), 1024 * 1024);
        assert_eq!(&mmap[..], &payload[..]);
        let _ = std::fs::remove_file(path);
        Ok(())
    }

    #[test]
    #[cfg_attr(miri, ignore = "requires OS mmap")]
    fn test_mmap_readonly_access_boundary() -> std::result::Result<(), Box<dyn std::error::Error>> {
        let dir = std::env::temp_dir();
        let path = dir.join(format!(
            "contextra_sys_mmap_bound_{}.bin",
            std::process::id()
        ));
        {
            let mut file = File::create(&path)?;
            file.write_all(b"short payload")?;
        }
        let file = File::open(&path)?;
        let mmap = mmap_readonly(&file)?;
        assert_eq!(mmap.get(..13), Some(&b"short payload"[..]));
        assert_eq!(mmap.get(13), None);
        let _ = std::fs::remove_file(path);
        Ok(())
    }

    #[test]
    #[cfg_attr(miri, ignore = "requires OS mmap")]
    fn test_sealed_map_and_file() -> std::result::Result<(), Box<dyn std::error::Error>> {
        let dir = std::env::temp_dir();
        let path = dir.join(format!(
            "contextra_sys_sealed_map_test_{}.bin",
            std::process::id()
        ));
        let payload = b"sealed payload verified content";
        {
            let mut file = File::create(&path)?;
            file.write_all(payload)?;
        }

        let file = File::open(&path)?;
        let sealed_file = SealedFile::new_verified(file, payload.len() as u64)?;
        assert_eq!(sealed_file.verified_len(), payload.len() as u64);

        let sealed_map = sealed_file.map_readonly()?;
        assert_eq!(sealed_map.len(), payload.len());
        assert_eq!(&sealed_map[..], payload);
        assert_eq!(sealed_map.as_slice(), payload);

        let sub = sealed_map.get_subslice(7, 7)?;
        assert_eq!(sub, b"payload");

        sealed_map.advise_random()?;
        sealed_map.advise_will_need()?;

        let err_overflow = sealed_map.get_subslice(usize::MAX, 1);
        assert!(err_overflow.is_err());

        let err_oob = sealed_map.get_subslice(20, 100);
        assert!(err_oob.is_err());

        let file_wrong = File::open(&path)?;
        let res_wrong = SealedFile::new_verified(file_wrong, payload.len() as u64 + 10);
        assert!(res_wrong.is_err());

        let _ = std::fs::remove_file(path);
        Ok(())
    }
}
