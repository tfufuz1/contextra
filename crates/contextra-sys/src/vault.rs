//! Speicher für Schlüsselmaterial: gesperrt, vom Core-Dump ausgenommen, beim Freigeben genullt
//! (`B-202`, `SPEC §9.1`).
//!
//! - Linux: eigene anonyme Seiten (`mmap` → `MADV_DONTDUMP` → `MADV_WIPEONFORK` → `mlock`).
//!   Freigegeben wird in der Reihenfolge nullen, `munlock`, `munmap`.
//! - Andere Plattformen: genullter Heap-Puffer ohne Sperre. Er wird ebenso genullt und
//!   freigegeben, der Zustand ist immer [`VaultLockStatus::DegradedUnlocked`].
//!
//! `mlockall` wird nie aufgerufen. Die Obergrenze [`MAX_LOCKED_VAULT_BYTES`] gilt je Prozess für
//! alle Regionen, auch für nicht gesperrte: Sonst wüchse der Verbrauch gerade dort unbegrenzt, wo
//! die Sperre fehlt. Gezählt werden ganze Seiten.

use core::fmt;
use core::sync::atomic::{compiler_fence, AtomicUsize, Ordering};
use std::io;

use thiserror::Error;

/// Obergrenze aller Tresor-Regionen eines Prozesses in Bytes (512 KiB, `SPEC Anhang A`).
///
/// Kanonisch ist `contextra_types::MAX_LOCKED_VAULT_BYTES`. `contextra-sys` hat keine Kante
/// dorthin (`may_depend_on = []`); `tests/arch` prüft die Gleichheit.
pub const MAX_LOCKED_VAULT_BYTES: usize = 524_288;

/// Von lebenden Regionen belegte Bytes. `AcqRel` hält die Reihenfolge „Speicher freigegeben,
/// dann Kontingent zurückgegeben“ für den nächsten Reservierenden sichtbar.
static BELEGT: AtomicUsize = AtomicUsize::new(0);

/// Fehler beim Anlegen einer [`LockedRegion`].
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum SysVaultError {
    /// Die Region passt nicht mehr in [`MAX_LOCKED_VAULT_BYTES`].
    #[error("vault request of {requested} bytes exceeds the 512 KiB cap ({current} bytes in use)")]
    CapExceeded {
        /// Angeforderte Nutzbytes.
        requested: usize,
        /// Bereits belegte Bytes (ganze Seiten).
        current: usize,
    },
    /// Eine Region ohne Bytes ist ein Aufruferfehler.
    #[error("vault length must be non-zero")]
    ZeroLength,
    /// Das Betriebssystem stellt keinen Speicher bereit.
    #[error("vault memory allocation failed: {0}")]
    MmapFailed(#[source] io::Error),
    /// Die Seiten ließen sich nicht vom Core-Dump ausnehmen.
    #[error("madvise(MADV_DONTDUMP) failed: {0}")]
    DontDumpFailed(#[source] io::Error),
    /// `mlock` wurde verweigert, und die Politik verlangt gesperrten Speicher.
    #[error("memory lock denied (errno {errno}), but the policy requires locked memory")]
    MemlockDenied {
        /// Fehlernummer von `mlock`; `0`, wenn die Plattform keine Sperre anbietet.
        errno: i32,
    },
}

/// Verhalten, wenn `mlock` verweigert wird (meist `RLIMIT_MEMLOCK`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VaultPinPolicy {
    /// Ohne Sperre weiterarbeiten; [`LockedRegion::status`] weist das aus.
    DegradeIfDenied,
    /// Mit [`SysVaultError::MemlockDenied`] abbrechen (Profil `Regulated`).
    RequireLocked,
}

/// Tatsächlicher Zustand einer [`LockedRegion`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VaultLockStatus {
    /// Die Seiten sind gesperrt und gelangen nicht in den Swap.
    Locked,
    /// Die Seiten sind nicht gesperrt und können ausgelagert werden.
    DegradedUnlocked {
        /// Fehlernummer von `mlock`; `0`, wenn die Plattform keine Sperre anbietet.
        errno: i32,
    },
}

/// Anteil einer Region an [`MAX_LOCKED_VAULT_BYTES`]; `Drop` gibt ihn zurück.
struct Kontingent(usize);

impl Kontingent {
    /// Reserviert `bytes` (ganze Seiten) für eine Anforderung von `requested` Nutzbytes.
    fn reserviere(bytes: usize, requested: usize) -> Result<Self, SysVaultError> {
        BELEGT
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, |belegt| {
                belegt
                    .checked_add(bytes)
                    .filter(|&neu| neu <= MAX_LOCKED_VAULT_BYTES)
            })
            .map(|_| Self(bytes))
            .map_err(|current| SysVaultError::CapExceeded { requested, current })
    }
}

impl Drop for Kontingent {
    fn drop(&mut self) {
        BELEGT.fetch_sub(self.0, Ordering::AcqRel);
    }
}

/// Rundet `len` auf ganze Seiten auf; ein Überlauf sprengt die Obergrenze in jedem Fall.
fn auf_seiten(len: usize, seite: usize) -> Result<usize, SysVaultError> {
    len.checked_next_multiple_of(seite)
        .ok_or_else(|| SysVaultError::CapExceeded {
            requested: len,
            current: BELEGT.load(Ordering::Acquire),
        })
}

/// Überschreibt `bytes` so, dass der Compiler die Schreibzugriffe vor dem Freigeben nicht streicht.
fn ueberschreibe_mit_nullen(bytes: &mut [u8]) {
    for byte in bytes.iter_mut() {
        // SAFETY: `byte` ist eine gültige, ausgerichtete und exklusive Referenz auf ein `u8`.
        unsafe { core::ptr::write_volatile(byte, 0) };
    }
    compiler_fence(Ordering::SeqCst);
    #[cfg(test)]
    tests::merke_nullung(bytes);
}

/// Anonyme Seiten eines `mmap`-Aufrufs.
#[cfg(target_os = "linux")]
struct Seiten {
    ptr: core::ptr::NonNull<u8>,
    len: usize,
    map_len: usize,
    gesperrt: bool,
}

#[cfg(target_os = "linux")]
// SAFETY: `Seiten` besitzt die Abbildung allein; sie ist an keinen Thread gebunden.
unsafe impl Send for Seiten {}
#[cfg(target_os = "linux")]
// SAFETY: `&Seiten` gewährt nur Lesezugriff, Schreiben verlangt `&mut Seiten`.
unsafe impl Sync for Seiten {}

#[cfg(target_os = "linux")]
impl Seiten {
    fn seitengroesse() -> Result<usize, SysVaultError> {
        // SAFETY: `sysconf` liest nur eine Systemkonstante und meldet Fehler mit -1.
        let roh = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
        match usize::try_from(roh) {
            Ok(seite) if seite > 0 => Ok(seite),
            _ => Err(SysVaultError::MmapFailed(io::Error::last_os_error())),
        }
    }

    /// Bildet `map_len` genullte Seiten ab (`map_len >= len > 0`, Vielfaches der Seitengröße).
    fn anlegen(len: usize, map_len: usize) -> Result<Self, SysVaultError> {
        // SAFETY: Neue private anonyme Abbildung ohne Wunschadresse und ohne Datei; der Kernel
        // wählt einen freien Bereich, bestehender Speicher bleibt unberührt.
        let roh = unsafe {
            libc::mmap(
                core::ptr::null_mut(),
                map_len,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                -1,
                0,
            )
        };
        if roh == libc::MAP_FAILED {
            return Err(SysVaultError::MmapFailed(io::Error::last_os_error()));
        }
        // Ohne Wunschadresse liefert `mmap` nie Adresse 0.
        let ptr = core::ptr::NonNull::new(roh.cast::<u8>())
            .ok_or_else(|| SysVaultError::MmapFailed(io::Error::other("mmap returned null")))?;
        Ok(Self {
            ptr,
            len,
            map_len,
            gesperrt: false,
        })
    }

    fn madvise(&mut self, advice: libc::c_int) -> io::Result<()> {
        // SAFETY: `ptr`/`map_len` beschreiben genau die eigene Abbildung. Aufgerufen wird nur mit
        // `MADV_DONTDUMP` und `MADV_WIPEONFORK`, die ihren Inhalt in diesem Prozess nicht ändern.
        let rc = unsafe { libc::madvise(self.ptr.as_ptr().cast(), self.map_len, advice) };
        if rc == 0 {
            Ok(())
        } else {
            Err(io::Error::last_os_error())
        }
    }

    /// Sperrt die Seiten gegen Auslagern. Bei Fehlschlag die Fehlernummer.
    fn sperren(&mut self) -> Result<(), i32> {
        // SAFETY: `ptr`/`map_len` beschreiben genau die eigene Abbildung.
        let rc = unsafe { libc::mlock(self.ptr.as_ptr().cast(), self.map_len) };
        if rc == 0 {
            self.gesperrt = true;
            return Ok(());
        }
        Err(io::Error::last_os_error()
            .raw_os_error()
            .unwrap_or(libc::ENOMEM))
    }

    fn as_slice(&self) -> &[u8] {
        // SAFETY: `ptr` zeigt auf `map_len >= len` vom Kernel genullte Bytes, die bis `Drop`
        // abgebildet bleiben; `&self` schließt gleichzeitiges Schreiben aus.
        unsafe { core::slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
    }

    fn as_mut_slice(&mut self) -> &mut [u8] {
        // SAFETY: wie `as_slice`; `&mut self` macht den Zugriff exklusiv.
        unsafe { core::slice::from_raw_parts_mut(self.ptr.as_ptr(), self.len) }
    }

    fn alle_bytes_mut(&mut self) -> &mut [u8] {
        // SAFETY: `ptr` zeigt auf genau `map_len` abgebildete Bytes; `&mut self` macht den
        // Zugriff exklusiv.
        unsafe { core::slice::from_raw_parts_mut(self.ptr.as_ptr(), self.map_len) }
    }
}

#[cfg(target_os = "linux")]
impl Drop for Seiten {
    /// Reihenfolge: nullen, solange die Seiten gesperrt sind; dann entsperren; dann freigeben.
    /// `Drop` kann Fehler nicht zurückgeben, deshalb werden sie protokolliert.
    fn drop(&mut self) {
        ueberschreibe_mit_nullen(self.alle_bytes_mut());
        if self.gesperrt {
            // SAFETY: `ptr`/`map_len` wurden genau so an `mlock` übergeben und sind noch abgebildet.
            if unsafe { libc::munlock(self.ptr.as_ptr().cast(), self.map_len) } != 0 {
                tracing::warn!(error = %io::Error::last_os_error(), "munlock des Tresors fehlgeschlagen");
            }
        }
        // SAFETY: `ptr`/`map_len` stammen aus `mmap`, werden genau einmal freigegeben, und wegen
        // `&mut self` in `drop` lebt keine Referenz auf die Seiten mehr.
        if unsafe { libc::munmap(self.ptr.as_ptr().cast(), self.map_len) } != 0 {
            tracing::warn!(error = %io::Error::last_os_error(), "munmap des Tresors fehlgeschlagen");
        }
    }
}

/// Heap-Puffer, der vor dem Freigeben genullt wird (Plattformen ohne Linux-`mlock`-Pfad).
#[cfg(any(not(target_os = "linux"), test))]
struct Heap(crate::direct_io::AlignedBuffer);

#[cfg(any(not(target_os = "linux"), test))]
impl Drop for Heap {
    fn drop(&mut self) {
        ueberschreibe_mit_nullen(self.0.as_aligned_mut_slice());
    }
}

/// Herkunft der Bytes; jede Variante nullt und gibt sich in ihrem eigenen `Drop` frei.
enum Speicher {
    #[cfg(target_os = "linux")]
    Seiten(Seiten),
    #[cfg(any(not(target_os = "linux"), test))]
    Heap(Heap),
}

/// Exklusiver Speicherbereich für Schlüsselmaterial (`R-2`, `B-202`).
///
/// Bewusst ohne `Clone`, `Default` und Serialisierung; `Debug` zeigt den Inhalt nicht. Beim
/// Freigeben werden alle Seiten mit Nullen überschrieben.
///
/// **Grenzen:** Kopien, die der Aufrufer anlegt, schützt die Region nicht. Ist
/// [`status`](Self::status) nicht [`VaultLockStatus::Locked`], können Seiten im Swap landen.
/// Ruhezustand (Suspend-to-Disk) schreibt auch gesperrte Seiten auf die Platte.
pub struct LockedRegion {
    // Reihenfolge ist Freigabereihenfolge: erst der Speicher, dann das Kontingent.
    speicher: Speicher,
    _kontingent: Kontingent,
    status: VaultLockStatus,
    wiped_on_fork: bool,
}

impl fmt::Debug for LockedRegion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LockedRegion")
            .field("len", &self.len())
            .field("status", &self.status)
            .field("bytes", &"***REDACTED***")
            .finish()
    }
}

impl LockedRegion {
    /// Legt eine genullte Region mit `len` Nutzbytes an.
    ///
    /// # Errors
    /// - [`SysVaultError::ZeroLength`] bei `len == 0`.
    /// - [`SysVaultError::CapExceeded`], wenn alle Regionen zusammen mehr als
    ///   [`MAX_LOCKED_VAULT_BYTES`] belegen würden.
    /// - [`SysVaultError::MmapFailed`]/[`SysVaultError::DontDumpFailed`] bei Fehlern des Kernels.
    /// - [`SysVaultError::MemlockDenied`], wenn `mlock` scheitert und `policy`
    ///   [`VaultPinPolicy::RequireLocked`] ist.
    #[cfg(target_os = "linux")]
    pub fn new(len: usize, policy: VaultPinPolicy) -> Result<Self, SysVaultError> {
        if len == 0 {
            return Err(SysVaultError::ZeroLength);
        }
        let map_len = auf_seiten(len, Seiten::seitengroesse()?)?;
        let kontingent = Kontingent::reserviere(map_len, len)?;
        // Ab hier räumt `Drop` bei jedem Fehler auf.
        let mut seiten = Seiten::anlegen(len, map_len)?;
        seiten
            .madvise(libc::MADV_DONTDUMP)
            .map_err(SysVaultError::DontDumpFailed)?;
        // Erst ab Linux 4.14; `wiped_on_fork` weist das Ergebnis aus.
        let wiped_on_fork = match seiten.madvise(libc::MADV_WIPEONFORK) {
            Ok(()) => true,
            Err(e) => {
                tracing::debug!(error = %e, "MADV_WIPEONFORK nicht verfügbar");
                false
            }
        };
        let status = match (seiten.sperren(), policy) {
            (Ok(()), _) => VaultLockStatus::Locked,
            (Err(errno), VaultPinPolicy::DegradeIfDenied) => {
                VaultLockStatus::DegradedUnlocked { errno }
            }
            (Err(errno), VaultPinPolicy::RequireLocked) => {
                return Err(SysVaultError::MemlockDenied { errno });
            }
        };
        Ok(Self {
            speicher: Speicher::Seiten(seiten),
            _kontingent: kontingent,
            status,
            wiped_on_fork,
        })
    }

    /// Legt eine genullte Region mit `len` Nutzbytes auf dem Heap an (ohne Sperre).
    ///
    /// # Errors
    /// - [`SysVaultError::ZeroLength`] bei `len == 0`.
    /// - [`SysVaultError::MemlockDenied`] mit `errno == 0` bei [`VaultPinPolicy::RequireLocked`].
    /// - [`SysVaultError::CapExceeded`], wenn alle Regionen zusammen mehr als
    ///   [`MAX_LOCKED_VAULT_BYTES`] belegen würden.
    /// - [`SysVaultError::MmapFailed`], wenn der Puffer nicht angelegt werden kann.
    #[cfg(not(target_os = "linux"))]
    pub fn new(len: usize, policy: VaultPinPolicy) -> Result<Self, SysVaultError> {
        Self::auf_heap(len, policy)
    }

    #[cfg(any(not(target_os = "linux"), test))]
    fn auf_heap(len: usize, policy: VaultPinPolicy) -> Result<Self, SysVaultError> {
        if len == 0 {
            return Err(SysVaultError::ZeroLength);
        }
        if policy == VaultPinPolicy::RequireLocked {
            return Err(SysVaultError::MemlockDenied { errno: 0 });
        }
        let kontingent = Kontingent::reserviere(auf_seiten(len, crate::direct_io::IO_ALIGN)?, len)?;
        let puffer =
            crate::direct_io::AlignedBuffer::new_zeroed(len).map_err(SysVaultError::MmapFailed)?;
        Ok(Self {
            speicher: Speicher::Heap(Heap(puffer)),
            _kontingent: kontingent,
            status: VaultLockStatus::DegradedUnlocked { errno: 0 },
            wiped_on_fork: false,
        })
    }

    /// Ob die Seiten gesperrt sind.
    #[must_use]
    pub const fn status(&self) -> VaultLockStatus {
        self.status
    }

    /// Ob ein Kindprozess nach `fork` Nullen statt des Inhalts sieht (Linux ab 4.14).
    #[must_use]
    pub const fn wiped_on_fork(&self) -> bool {
        self.wiped_on_fork
    }

    /// Nutzlänge in Bytes.
    #[must_use]
    pub fn len(&self) -> usize {
        self.as_slice().len()
    }

    /// Immer `false`, denn Regionen ohne Bytes gibt es nicht.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.as_slice().is_empty()
    }

    /// Lesezugriff auf den Nutzbereich.
    #[must_use]
    pub fn as_slice(&self) -> &[u8] {
        match &self.speicher {
            #[cfg(target_os = "linux")]
            Speicher::Seiten(seiten) => seiten.as_slice(),
            #[cfg(any(not(target_os = "linux"), test))]
            Speicher::Heap(heap) => heap.0.as_slice(),
        }
    }

    /// Schreibzugriff auf den Nutzbereich.
    #[must_use]
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        match &mut self.speicher {
            #[cfg(target_os = "linux")]
            Speicher::Seiten(seiten) => seiten.as_mut_slice(),
            #[cfg(any(not(target_os = "linux"), test))]
            Speicher::Heap(heap) => heap.0.as_mut_slice(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::sync::{Mutex, MutexGuard, PoisonError};

    /// Die Obergrenze gilt je Prozess; Tests, die sie ausmessen, laufen nacheinander.
    static ALLEIN: Mutex<()> = Mutex::new(());

    fn allein() -> MutexGuard<'static, ()> {
        ALLEIN.lock().unwrap_or_else(PoisonError::into_inner)
    }

    thread_local! {
        /// Länge und Ergebnis der letzten Nullung, gelesen vor dem Freigeben.
        static NULLUNG: Cell<Option<(usize, bool)>> = const { Cell::new(None) };
    }

    pub(super) fn merke_nullung(bytes: &[u8]) {
        NULLUNG.set(Some((bytes.len(), bytes.iter().all(|&b| b == 0))));
    }

    #[test]
    #[cfg_attr(miri, ignore = "mlock/madvise fehlen in Miri")]
    fn vault_lehnt_ueber_512_kib_ab() {
        let _allein = allein();
        let fehler = LockedRegion::new(MAX_LOCKED_VAULT_BYTES + 1, VaultPinPolicy::DegradeIfDenied)
            .unwrap_err();
        assert!(
            matches!(
                fehler,
                SysVaultError::CapExceeded {
                    requested: 524_289,
                    current: 0
                }
            ),
            "{fehler:?}"
        );
        assert!(matches!(
            LockedRegion::new(usize::MAX, VaultPinPolicy::DegradeIfDenied),
            Err(SysVaultError::CapExceeded { .. })
        ));
        // Genau die Obergrenze passt, und nach dem Freigeben passt sie wieder.
        for _ in 0..2 {
            let voll =
                LockedRegion::new(MAX_LOCKED_VAULT_BYTES, VaultPinPolicy::DegradeIfDenied).unwrap();
            assert_eq!(voll.len(), MAX_LOCKED_VAULT_BYTES);
            assert!(matches!(
                LockedRegion::new(1, VaultPinPolicy::DegradeIfDenied),
                Err(SysVaultError::CapExceeded {
                    requested: 1,
                    current: MAX_LOCKED_VAULT_BYTES
                })
            ));
        }
        assert_eq!(BELEGT.load(Ordering::Acquire), 0);
    }

    #[test]
    fn leere_region_ist_ein_fehler() {
        assert!(matches!(
            LockedRegion::new(0, VaultPinPolicy::DegradeIfDenied),
            Err(SysVaultError::ZeroLength)
        ));
        assert!(matches!(
            LockedRegion::auf_heap(0, VaultPinPolicy::DegradeIfDenied),
            Err(SysVaultError::ZeroLength)
        ));
    }

    /// Der Kernel bestätigt Sperre, Dump-Ausschluss und Fork-Schutz; nach dem Freigeben sind
    /// die Seiten weg.
    #[cfg(target_os = "linux")]
    #[test]
    #[cfg_attr(miri, ignore = "mlock/madvise fehlen in Miri")]
    fn kernel_bestaetigt_schutz_und_freigabe() {
        fn vm_flags(adresse: usize) -> Option<String> {
            let smaps = std::fs::read_to_string("/proc/self/smaps").unwrap();
            let mut im_bereich = false;
            for zeile in smaps.lines() {
                let kopf = zeile.split(' ').next().and_then(|b| b.split_once('-'));
                if let Some((von, bis)) = kopf {
                    if let (Ok(von), Ok(bis)) = (
                        usize::from_str_radix(von, 16),
                        usize::from_str_radix(bis, 16),
                    ) {
                        im_bereich = (von..bis).contains(&adresse);
                    }
                }
                if im_bereich {
                    if let Some(flags) = zeile.strip_prefix("VmFlags:") {
                        return Some(flags.to_string());
                    }
                }
            }
            None
        }

        let _allein = allein();
        let mut region = LockedRegion::new(5_000, VaultPinPolicy::DegradeIfDenied).unwrap();
        assert!(region.as_slice().iter().all(|&b| b == 0));
        region.as_mut_slice().fill(0xA7);
        assert_eq!(region.as_slice()[4_999], 0xA7);
        let adresse = region.as_slice().as_ptr() as usize;
        let flags = vm_flags(adresse).unwrap();
        let hat = |flag: &str| flags.split_whitespace().any(|f| f == flag);
        assert!(hat("dd"), "MADV_DONTDUMP fehlt: {flags}");
        assert_eq!(hat("wf"), region.wiped_on_fork(), "{flags}");
        assert_eq!(
            hat("lo"),
            region.status() == VaultLockStatus::Locked,
            "{flags}"
        );
        drop(region);
        // Genullt wurden ganze Seiten, nicht nur die 5000 Nutzbytes.
        let (laenge, nur_nullen) = NULLUNG.take().unwrap();
        assert!(laenge >= 8_192 && nur_nullen, "{laenge} {nur_nullen}");
        assert!(vm_flags(adresse).is_none_or(|flags| !flags.contains("dd")));
        assert_eq!(BELEGT.load(Ordering::Acquire), 0);
    }

    /// Der Heap-Zweig der übrigen Plattformen: nutzbar, begrenzt, genullt, freigegeben (Miri
    /// prüft hier auch auf Lecks und ungültige Zugriffe).
    #[test]
    fn heap_zweig_nullt_und_gibt_frei() {
        let _allein = allein();
        assert!(matches!(
            LockedRegion::auf_heap(32, VaultPinPolicy::RequireLocked),
            Err(SysVaultError::MemlockDenied { errno: 0 })
        ));
        let mut region = LockedRegion::auf_heap(32, VaultPinPolicy::DegradeIfDenied).unwrap();
        assert_eq!(
            region.status(),
            VaultLockStatus::DegradedUnlocked { errno: 0 }
        );
        assert!(!region.wiped_on_fork());
        region.as_mut_slice().fill(0x5C);
        assert_eq!(region.as_slice(), &[0x5C; 32]);
        // Auch nicht gesperrte Regionen zählen zur Obergrenze.
        assert!(matches!(
            LockedRegion::auf_heap(MAX_LOCKED_VAULT_BYTES, VaultPinPolicy::DegradeIfDenied),
            Err(SysVaultError::CapExceeded { current: 4_096, .. })
        ));
        drop(region);
        assert_eq!(NULLUNG.take(), Some((4_096, true)));
        assert_eq!(BELEGT.load(Ordering::Acquire), 0);
    }

    #[test]
    fn debug_zeigt_keinen_inhalt() {
        let _allein = allein();
        let mut region = LockedRegion::auf_heap(4, VaultPinPolicy::DegradeIfDenied).unwrap();
        region.as_mut_slice().copy_from_slice(b"GEHE");
        let text = format!("{region:?}");
        assert!(text.contains("***REDACTED***"), "{text}");
        assert!(!text.contains("GEHE") && !text.contains("71, 69"), "{text}");
    }
}
