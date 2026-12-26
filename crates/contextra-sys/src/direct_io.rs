//! Ausgerichtete Puffer (`O_DIRECT`) und Seiten-Cache-Hinweise (`posix_fadvise`) (`SPEC §5.7`, `B-201`).
//!
//! Kapselt 4-KiB-ausgerichtete Heap-Puffer ([`AlignedBuffer`]), `O_DIRECT`-Nur-Lese-Zugriffe
//! sowie `POSIX_FADV_DONTNEED` in sicheren Rust-Schnittstellen.

use std::alloc::{alloc_zeroed, dealloc, Layout};
use std::fs::File;
use std::io;
use std::ops::{Deref, DerefMut};
use std::path::Path;
use std::ptr::NonNull;

/// Geforderte Ausrichtung für `O_DIRECT`-Puffer und -Offsets (`SPEC Anhang A: IO_ALIGN`).
pub const IO_ALIGN: usize = 4_096;

/// Heap-Puffer mit fester [`IO_ALIGN`]-Ausrichtung (4 KiB) für `O_DIRECT`-Operationen.
///
/// Die tatsächliche Allokation wird auf das nächste Vielfache von [`IO_ALIGN`] aufgerundet,
/// damit der Puffer stets blockausgerichtet an den Kernel übergeben werden kann.
pub struct AlignedBuffer {
    ptr: NonNull<u8>,
    len: usize,
    layout: Layout,
}

// SAFETY: `AlignedBuffer` besitzt exklusiven Heap-Speicher ohne Thread-Bindung.
unsafe impl Send for AlignedBuffer {}
// SAFETY: Unveränderliche Referenzen (`&AlignedBuffer`) gewähren nur gemeinsamen Lesezugriff.
unsafe impl Sync for AlignedBuffer {}

impl AlignedBuffer {
    /// Legt einen genullten, [`IO_ALIGN`]-ausgerichteten Puffer mit `len` Nutzbytes an.
    ///
    /// Bei `len == 0` erfolgt keine Heap-Allokation; der Zeiger wird dann nie herausgegeben.
    ///
    /// # Errors
    /// [`io::ErrorKind::InvalidInput`], wenn `len` beim Aufrunden auf [`IO_ALIGN`] überläuft;
    /// [`io::ErrorKind::OutOfMemory`], wenn der Allokator ablehnt. Kein Abbruch: `len` kann aus
    /// einem beschädigten Längenfeld auf der Platte stammen.
    pub fn new_zeroed(len: usize) -> io::Result<Self> {
        if len == 0 {
            let layout = Layout::from_size_align(0, IO_ALIGN)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
            // `dangling` ist nicht 4-KiB-ausgerichtet: Alle Zugriffe liefern bei Länge 0 eine
            // eigene leere Slice, und `Drop` gibt nichts frei.
            let ptr = NonNull::dangling();
            return Ok(Self {
                ptr,
                len: 0,
                layout,
            });
        }

        let aligned_cap = round_up_align(len).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "AlignedBuffer length overflow")
        })?;
        let layout = Layout::from_size_align(aligned_cap, IO_ALIGN)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;

        // SAFETY: `layout.size() > 0` und `layout.align() == IO_ALIGN` (Zweierpotenz).
        let raw = unsafe { alloc_zeroed(layout) };
        let Some(ptr) = NonNull::new(raw) else {
            return Err(io::ErrorKind::OutOfMemory.into());
        };
        Ok(Self { ptr, len, layout })
    }

    /// Nutzlänge in Bytes.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Prüft, ob der Puffer leer ist.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Tatsächlich allozierte, auf [`IO_ALIGN`] aufgerundete Kapazität in Bytes.
    #[must_use]
    pub const fn capacity(&self) -> usize {
        self.layout.size()
    }

    /// Unveränderlicher Zugriff auf den Nutzbereich.
    #[must_use]
    pub fn as_slice(&self) -> &[u8] {
        if self.len == 0 {
            return &[];
        }
        // SAFETY: `self.ptr` zeigt auf `self.layout.size() >= self.len` initialisierte Bytes,
        // deren Lebensdauer an `&self` gebunden ist.
        unsafe { std::slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
    }

    /// Veränderlicher Zugriff auf den Nutzbereich.
    #[must_use]
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        if self.len == 0 {
            return &mut [];
        }
        // SAFETY: `self.ptr` ist exklusiv im Besitz von `self` und zeigt auf
        // `self.layout.size() >= self.len` initialisierte Bytes.
        unsafe { std::slice::from_raw_parts_mut(self.ptr.as_ptr(), self.len) }
    }

    /// Veränderlicher Zugriff auf die volle, [`IO_ALIGN`]-ausgerichtete Kapazität.
    #[must_use]
    pub fn as_aligned_mut_slice(&mut self) -> &mut [u8] {
        let cap = self.layout.size();
        if cap == 0 {
            return &mut [];
        }
        // SAFETY: `self.ptr` ist exklusiv im Besitz von `self` und wurde mit `alloc_zeroed`
        // über `cap` Bytes vollständig initialisiert.
        unsafe { std::slice::from_raw_parts_mut(self.ptr.as_ptr(), cap) }
    }
}

impl Deref for AlignedBuffer {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        self.as_slice()
    }
}

impl DerefMut for AlignedBuffer {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.as_mut_slice()
    }
}

impl Drop for AlignedBuffer {
    fn drop(&mut self) {
        if self.layout.size() > 0 {
            // SAFETY: `self.ptr` wurde mit genau `self.layout` über `alloc_zeroed` alloziert
            // und wird in `Drop` genau einmal freigegeben.
            unsafe {
                dealloc(self.ptr.as_ptr(), self.layout);
            }
        }
    }
}

/// Rundet `len` auf das nächste Vielfache von [`IO_ALIGN`] auf (`None` bei Überlauf).
#[must_use]
pub const fn round_up_align(len: usize) -> Option<usize> {
    let rem = len % IO_ALIGN;
    if rem == 0 {
        Some(len)
    } else {
        len.checked_add(IO_ALIGN - rem)
    }
}

/// Öffnet eine Datei nur lesend mit `O_DIRECT` (Linux).
///
/// Lehnt das Dateisystem `O_DIRECT` mit `EINVAL` ab, wird ein Fehler mit
/// [`io::ErrorKind::Unsupported`] zurückgegeben.
///
/// Ein `Ok` beweist nicht, dass am Page Cache vorbei gelesen wird: `tmpfs` nimmt `O_DIRECT` seit
/// Linux 6.6 an, `ext4` mit `data=journal` ebenso, und beide lesen trotzdem gepuffert. Den
/// Nachweis führt [`KernelCapabilities::probe`](crate::capabilities::KernelCapabilities::probe)
/// (`dio_supported`).
#[cfg(target_os = "linux")]
pub fn open_direct_readonly(path: &Path) -> io::Result<File> {
    use std::fs::OpenOptions;
    use std::os::unix::fs::OpenOptionsExt;

    match OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECT)
        .open(path)
    {
        Ok(file) => Ok(file),
        Err(e) if e.raw_os_error() == Some(libc::EINVAL) => {
            Err(io::Error::new(io::ErrorKind::Unsupported, e))
        }
        Err(e) => Err(e),
    }
}

/// Öffnet eine Datei nur lesend mit `O_DIRECT` (auf Nicht-Linux-Plattformen nicht unterstützt).
#[cfg(not(target_os = "linux"))]
pub fn open_direct_readonly(_path: &Path) -> io::Result<File> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "O_DIRECT nur unter Linux unterstützt",
    ))
}

/// Liest an einem [`IO_ALIGN`]-ausgerichteten `offset` in die volle ausgerichtete Kapazität von
/// `buf`; Kurzlesungen und `EINTR` wie bei [`pread_aligned_slice`].
///
/// # Errors
/// Siehe [`pread_aligned_slice`].
pub fn pread_aligned(file: &File, offset: u64, buf: &mut AlignedBuffer) -> io::Result<usize> {
    let kapazitaet = buf.capacity();
    pread_aligned_slice(file, offset, buf, 0, kapazitaet)
}

/// Obergrenze der Wiederholungen nach `EINTR` in Folge (`SPEC Anhang A: MAX_EINTR_RETRIES`).
#[cfg(unix)]
const MAX_EINTR_RETRIES: u32 = 16;

/// Führt `aufruf` aus und wiederholt ihn nach `EINTR` höchstens [`MAX_EINTR_RETRIES`]-mal.
#[cfg(unix)]
fn mit_eintr_grenze<T>(mut aufruf: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    for _ in 0..MAX_EINTR_RETRIES {
        match aufruf() {
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            sonst => return sonst,
        }
    }
    aufruf()
}

/// Liest `[file_offset, file_offset + len)` in `buf[buf_offset .. buf_offset + len]`, ohne
/// Speicher anzulegen.
///
/// `file_offset`, `buf_offset` und `len` müssen Vielfache von [`IO_ALIGN`] sein, und der Bereich
/// muss in [`AlignedBuffer::capacity`] liegen. Damit bleibt jeder Teilzugriff für `O_DIRECT`
/// ausgerichtet. Ausgerichtete Kurzlesungen werden fortgesetzt, `EINTR` höchstens 16-mal in
/// Folge wiederholt.
///
/// Gibt die gelesenen Bytes zurück. Weniger als `len` heißt Dateiende: Mit `O_DIRECT` endet eine
/// Lesung nur dort auf einem nicht ausgerichteten Rest. Der Puffer dahinter bleibt unverändert.
///
/// # Errors
/// [`io::ErrorKind::InvalidInput`] bei verletzter Ausrichtung oder einem Bereich außerhalb des
/// Puffers, sonst der Fehler des Betriebssystems.
#[cfg(unix)]
pub fn pread_aligned_slice(
    file: &File,
    file_offset: u64,
    buf: &mut AlignedBuffer,
    buf_offset: usize,
    len: usize,
) -> io::Result<usize> {
    use std::os::unix::fs::FileExt;

    let ungueltig = |grund| io::Error::new(io::ErrorKind::InvalidInput, grund);
    if file_offset % (IO_ALIGN as u64) != 0 || buf_offset % IO_ALIGN != 0 || len % IO_ALIGN != 0 {
        return Err(ungueltig(
            "pread_aligned_slice erfordert 4-KiB-ausgerichtete Offsets und Längen",
        ));
    }
    let ziel = buf_offset
        .checked_add(len)
        .and_then(|ende| buf.as_aligned_mut_slice().get_mut(buf_offset..ende))
        .ok_or_else(|| ungueltig("pread_aligned_slice: Bereich außerhalb des Puffers"))?;
    lies_bis_dateiende(ziel, file_offset, |teil, offset| file.read_at(teil, offset))
}

/// Fallback auf Plattformen ohne `pread`.
#[cfg(not(unix))]
pub fn pread_aligned_slice(
    _file: &File,
    _file_offset: u64,
    _buf: &mut AlignedBuffer,
    _buf_offset: usize,
    _len: usize,
) -> io::Result<usize> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "pread_aligned_slice nur unter Unix unterstützt",
    ))
}

/// Füllt `ziel` ab `offset` über `read_at` bis zum Dateiende.
#[cfg(unix)]
fn lies_bis_dateiende(
    ziel: &mut [u8],
    offset: u64,
    mut read_at: impl FnMut(&mut [u8], u64) -> io::Result<usize>,
) -> io::Result<usize> {
    let mut gelesen = 0usize;
    while let Some(rest) = ziel.get_mut(gelesen..).filter(|rest| !rest.is_empty()) {
        let ab = offset
            .checked_add(gelesen as u64)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "offset overflow"))?;
        let n = mit_eintr_grenze(|| read_at(rest, ab))?;
        gelesen = gelesen.saturating_add(n);
        if n == 0 || n % IO_ALIGN != 0 {
            break;
        }
    }
    Ok(gelesen)
}

/// Meldet dem Kernel (`POSIX_FADV_DONTNEED`), dass Seiten im Bereich `[offset, offset + len)`
/// nach dem Versiegeln aus dem Page Cache verdrängt werden dürfen.
///
/// `len == 0` heißt nach POSIX „bis zum Dateiende“. Noch nicht zurückgeschriebene Seiten bleiben
/// im Cache; wer sie loswerden will, synchronisiert vorher.
#[cfg(target_os = "linux")]
pub fn fadvise_dontneed(file: &File, offset: u64, len: u64) -> io::Result<()> {
    use std::os::unix::io::AsRawFd;

    let off = libc::off_t::try_from(offset)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "offset overflow"))?;
    let length = libc::off_t::try_from(len)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "len overflow"))?;
    let rc = {
        // SAFETY: `file.as_raw_fd()` ist ein gültiger, geöffneter Dateideskriptor für die Dauer des Aufrufs.
        unsafe { libc::posix_fadvise(file.as_raw_fd(), off, length, libc::POSIX_FADV_DONTNEED) }
    };
    if rc == 0 {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(rc))
    }
}

/// No-op auf Nicht-Linux-Plattformen.
#[cfg(not(target_os = "linux"))]
pub fn fadvise_dontneed(_file: &File, _offset: u64, _len: u64) -> io::Result<()> {
    Ok(())
}

/// Reserviert physischen Speicherplatz für `[offset, offset + len)` via `fallocate(0)` (`B-205`, `B-540`).
///
/// Ermöglicht < 5 ms Startzeit für `EraseReserve::fill()` statt synchroner 128-MiB-Nullung.
/// Liefert `Unsupported`, falls das Dateisystem `fallocate` nicht unterstützt (`EOPNOTSUPP`/`ENOSYS`).
#[cfg(target_os = "linux")]
pub fn fallocate_reserve(file: &File, offset: u64, len: u64) -> io::Result<()> {
    fallocate_mode(file, 0, offset, len)
}

/// Belegt `[offset, offset + len)` mit geschriebenen Nullblöcken
/// (`FALLOC_FL_WRITE_ZEROES`, Linux ab 6.17): Spätere Schreibzugriffe ändern keine Extents mehr.
///
/// Liefert `Unsupported`, wenn Kernel, Dateisystem oder Gerät das nicht können.
#[cfg(target_os = "linux")]
pub fn fallocate_write_zeroes(file: &File, offset: u64, len: u64) -> io::Result<()> {
    /// `linux/falloc.h`; fehlt in `libc`.
    const FALLOC_FL_WRITE_ZEROES: libc::c_int = 0x80;
    fallocate_mode(file, FALLOC_FL_WRITE_ZEROES, offset, len)
}

/// Fallback auf Nicht-Linux-Plattformen.
#[cfg(not(target_os = "linux"))]
pub fn fallocate_write_zeroes(_file: &File, _offset: u64, _len: u64) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "fallocate_write_zeroes is only supported on Linux",
    ))
}

#[cfg(target_os = "linux")]
fn fallocate_mode(file: &File, mode: libc::c_int, offset: u64, len: u64) -> io::Result<()> {
    use std::os::unix::io::AsRawFd;

    if len == 0 {
        return Ok(());
    }
    let off = libc::off_t::try_from(offset)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "offset overflow"))?;
    let length = libc::off_t::try_from(len)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "len overflow"))?;
    mit_eintr_grenze(|| {
        // SAFETY: `file.as_raw_fd()` ist ein gültiger, geöffneter Dateideskriptor für die Dauer des Aufrufs.
        let rc = unsafe { libc::fallocate(file.as_raw_fd(), mode, off, length) };
        if rc == 0 {
            Ok(())
        } else {
            Err(io::Error::last_os_error())
        }
    })
    .map_err(|err| {
        if matches!(err.raw_os_error(), Some(libc::EOPNOTSUPP | libc::ENOSYS)) {
            io::Error::new(io::ErrorKind::Unsupported, err)
        } else {
            err
        }
    })
}

/// Fallback auf Nicht-Linux-Plattformen.
#[cfg(not(target_os = "linux"))]
pub fn fallocate_reserve(_file: &File, _offset: u64, _len: u64) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "fallocate_reserve is only supported on Linux",
    ))
}

#[cfg(target_os = "linux")]
fn pwritev2_flags(
    file: &File,
    iovs: &[io::IoSlice<'_>],
    offset: u64,
    flags: libc::c_int,
) -> io::Result<usize> {
    use std::os::unix::io::AsRawFd;

    if iovs.is_empty() {
        return Ok(0);
    }
    let off = libc::off_t::try_from(offset)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "offset overflow"))?;
    let iovcnt = libc::c_int::try_from(iovs.len())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "iovec count overflow"))?;
    mit_eintr_grenze(|| {
        // SAFETY: `file.as_raw_fd()` ist gültig und `iovs` zeigt auf `iovcnt` gültige
        // `IoSlice`-Einträge (ABI-kompatibel zu `libc::iovec`); der Kernel liest nur.
        let n = unsafe {
            libc::pwritev2(
                file.as_raw_fd(),
                iovs.as_ptr().cast::<libc::iovec>(),
                iovcnt,
                off,
                flags,
            )
        };
        // Negativ ist genau der Fehlerfall -1.
        usize::try_from(n).map_err(|_| io::Error::last_os_error())
    })
    .map_err(|err| {
        if matches!(
            err.raw_os_error(),
            Some(libc::EOPNOTSUPP | libc::ENOSYS | libc::EINVAL)
        ) {
            io::Error::new(io::ErrorKind::Unsupported, err)
        } else {
            err
        }
    })
}

/// Positional-Vectored-Write mit `RWF_DSYNC` (`B-205`, für `O_DIRECT | RWF_DSYNC` Log-Writes).
#[cfg(target_os = "linux")]
pub fn pwritev2_dsync(file: &File, iovs: &[io::IoSlice<'_>], offset: u64) -> io::Result<usize> {
    pwritev2_flags(file, iovs, offset, libc::RWF_DSYNC)
}

/// Fallback auf Nicht-Linux-Plattformen.
#[cfg(not(target_os = "linux"))]
pub fn pwritev2_dsync(_file: &File, _iovs: &[io::IoSlice<'_>], _offset: u64) -> io::Result<usize> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "pwritev2_dsync is only supported on Linux",
    ))
}

/// Positional-Vectored-Write mit Linux-6.14-`RWF_DONTCACHE` (`0x80`) für Streaming/Compaction (`B-205`).
///
/// Liefert `Unsupported` auf älteren Kerneln ohne `RWF_DONTCACHE`.
#[cfg(target_os = "linux")]
pub fn pwritev2_dontcache(file: &File, iovs: &[io::IoSlice<'_>], offset: u64) -> io::Result<usize> {
    const LINUX_RWF_DONTCACHE: libc::c_int = 0x0000_0080;
    pwritev2_flags(file, iovs, offset, LINUX_RWF_DONTCACHE)
}

/// Fallback auf Nicht-Linux-Plattformen.
#[cfg(not(target_os = "linux"))]
pub fn pwritev2_dontcache(
    _file: &File,
    _iovs: &[io::IoSlice<'_>],
    _offset: u64,
) -> io::Result<usize> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "pwritev2_dontcache is only supported on Linux",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aligned_buffer_is_4k_aligned_and_zeroed() {
        let mut buf = AlignedBuffer::new_zeroed(5_000).unwrap();
        assert_eq!(buf.len(), 5_000);
        assert_eq!(buf.capacity(), 8_192);
        assert_eq!((buf.as_ptr() as usize) % IO_ALIGN, 0);
        assert!(buf.as_slice().iter().all(|&b| b == 0));

        buf.as_mut_slice()[0] = 0xAB;
        buf.as_mut_slice()[4_999] = 0xCD;
        assert_eq!(buf[0], 0xAB);
        assert_eq!(buf[4_999], 0xCD);
    }

    #[test]
    fn aligned_buffer_zero_length_does_not_allocate() {
        let mut buf = AlignedBuffer::new_zeroed(0).unwrap();
        assert!(buf.is_empty());
        assert_eq!(buf.capacity(), 0);
        assert_eq!(buf.as_slice(), &[]);
        assert_eq!(buf.as_mut_slice(), &mut []);
        assert_eq!(buf.as_aligned_mut_slice(), &mut []);
    }

    #[test]
    fn round_up_align_handles_edges_and_overflow() {
        assert_eq!(round_up_align(0), Some(0));
        assert_eq!(round_up_align(1), Some(IO_ALIGN));
        assert_eq!(round_up_align(IO_ALIGN), Some(IO_ALIGN));
        assert_eq!(round_up_align(IO_ALIGN + 1), Some(IO_ALIGN * 2));
        assert_eq!(round_up_align(usize::MAX - IO_ALIGN + 2), None);
        assert_eq!(round_up_align(usize::MAX), None);
    }

    #[test]
    fn aligned_buffer_rejects_overflow_and_supports_deref_mut() {
        let err = AlignedBuffer::new_zeroed(usize::MAX).err().unwrap();
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput);

        let mut buf = AlignedBuffer::new_zeroed(IO_ALIGN * 3 + 17).unwrap();
        assert_eq!(buf.len(), IO_ALIGN * 3 + 17);
        assert_eq!(buf.capacity(), IO_ALIGN * 4);
        assert_eq!((buf.as_ptr() as usize) % IO_ALIGN, 0);
        // DerefMut + Deref über Seitengrenzen hinweg
        buf[0] = 0x12;
        buf[IO_ALIGN] = 0x34;
        buf[IO_ALIGN * 3 + 16] = 0x56;
        assert_eq!(buf[0], 0x12);
        assert_eq!(buf[IO_ALIGN], 0x34);
        assert_eq!(buf[IO_ALIGN * 3 + 16], 0x56);
    }

    /// Eine Länge aus einem beschädigten Feld darf den Prozess nicht beenden.
    #[test]
    #[cfg_attr(miri, ignore = "Miri bricht bei Speichererschöpfung ab")]
    fn abgelehnte_allokation_ist_ein_fehler() {
        let riesig = 1usize << (usize::BITS - 2);
        let fehler = AlignedBuffer::new_zeroed(riesig).err().unwrap();
        assert_eq!(fehler.kind(), io::ErrorKind::OutOfMemory);
    }

    #[cfg(target_os = "linux")]
    #[cfg_attr(miri, ignore)]
    #[test]
    fn pread_aligned_rejects_unaligned_offset_and_handles_empty_buf() {
        let base = std::path::PathBuf::from("target/sys-direct-io-test");
        std::fs::create_dir_all(&base).unwrap();
        let dir = tempfile::tempdir_in(&base).unwrap();
        let path = dir.path().join("edge.bin");
        std::fs::write(&path, vec![0x33u8; IO_ALIGN]).unwrap();
        let f = File::open(&path).unwrap();

        let mut buf = AlignedBuffer::new_zeroed(IO_ALIGN).unwrap();
        let err = pread_aligned(&f, 1, &mut buf).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput);

        let mut empty = AlignedBuffer::new_zeroed(0).unwrap();
        assert_eq!(pread_aligned(&f, 0, &mut empty).unwrap(), 0);

        let err_off = fadvise_dontneed(&f, u64::MAX, 0).unwrap_err();
        assert_eq!(err_off.kind(), io::ErrorKind::InvalidInput);
        let err_len = fadvise_dontneed(&f, 0, u64::MAX).unwrap_err();
        assert_eq!(err_len.kind(), io::ErrorKind::InvalidInput);
    }

    /// Datei mit `len` Bytes, deren Inhalt vom Block abhängt; liest höchstens `kurz` Bytes je Aufruf.
    #[cfg(unix)]
    fn datei(len: usize, kurz: usize) -> impl FnMut(&mut [u8], u64) -> io::Result<usize> {
        move |ziel, offset| {
            let offset = usize::try_from(offset).unwrap();
            let n = ziel.len().min(kurz).min(len.saturating_sub(offset));
            for (i, b) in ziel[..n].iter_mut().enumerate() {
                *b = 1 + u8::try_from((offset + i) / IO_ALIGN).unwrap();
            }
            Ok(n)
        }
    }

    #[cfg(unix)]
    #[test]
    fn ausgerichtete_kurzlesungen_werden_fortgesetzt() {
        let mut puffer = AlignedBuffer::new_zeroed(3 * IO_ALIGN).unwrap();
        let ziel = puffer.as_aligned_mut_slice();
        let n = lies_bis_dateiende(ziel, 0, datei(3 * IO_ALIGN, IO_ALIGN)).unwrap();
        assert_eq!(n, 3 * IO_ALIGN);
        for (i, block) in ziel.chunks(IO_ALIGN).enumerate() {
            assert!(block.iter().all(|&b| usize::from(b) == i + 1));
        }
    }

    #[cfg(unix)]
    #[test]
    fn nicht_ausgerichteter_rest_ist_dateiende() {
        let mut ziel = vec![0u8; 3 * IO_ALIGN];
        let mut aufrufe = 0;
        let mut quelle = datei(IO_ALIGN + 100, usize::MAX);
        let n = lies_bis_dateiende(&mut ziel, 0, |teil, offset| {
            aufrufe += 1;
            quelle(teil, offset)
        })
        .unwrap();
        // Ein weiterer Aufruf hätte ein nicht ausgerichtetes Offset und unter `O_DIRECT` `EINVAL`.
        assert_eq!((n, aufrufe), (IO_ALIGN + 100, 1));
        assert!(ziel[n..].iter().all(|&b| b == 0));
        // Dateiende genau auf der Blockgrenze.
        let n = lies_bis_dateiende(&mut ziel, 0, datei(IO_ALIGN, usize::MAX)).unwrap();
        assert_eq!(n, IO_ALIGN);
    }

    #[cfg(unix)]
    #[test]
    fn eintr_wird_begrenzt_wiederholt() {
        let mut ziel = vec![0u8; IO_ALIGN];
        for (stoerungen, erfolg) in [(MAX_EINTR_RETRIES, true), (MAX_EINTR_RETRIES + 1, false)] {
            let mut offen = stoerungen;
            let mut quelle = datei(IO_ALIGN, usize::MAX);
            let ergebnis = lies_bis_dateiende(&mut ziel, 0, |teil, offset| {
                if offen > 0 {
                    offen -= 1;
                    return Err(io::ErrorKind::Interrupted.into());
                }
                quelle(teil, offset)
            });
            assert_eq!(ergebnis.is_ok(), erfolg, "{stoerungen}");
        }
        let fehler = lies_bis_dateiende(&mut ziel, 0, |_, _| Err(io::Error::other("EIO")));
        assert!(fehler.is_err());
    }

    #[cfg(target_os = "linux")]
    #[cfg_attr(miri, ignore)]
    #[test]
    fn pread_aligned_slice_liest_in_die_mitte_des_puffers() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("slice.bin");
        let mut inhalt = vec![0x11u8; IO_ALIGN];
        inhalt.resize(IO_ALIGN + 700, 0x22);
        std::fs::write(&path, &inhalt).unwrap();
        File::open(&path).unwrap().sync_all().unwrap();

        let mut puffer = AlignedBuffer::new_zeroed(4 * IO_ALIGN).unwrap();
        let gepuffert = File::open(&path).unwrap();
        for datei in std::iter::once(gepuffert).chain(open_direct_readonly(&path)) {
            puffer.as_mut_slice().fill(0xEE);
            let n = pread_aligned_slice(&datei, 0, &mut puffer, IO_ALIGN, 3 * IO_ALIGN).unwrap();
            assert_eq!(n, IO_ALIGN + 700);
            assert!(puffer[..IO_ALIGN].iter().all(|&b| b == 0xEE));
            assert_eq!(puffer[IO_ALIGN..IO_ALIGN + n], inhalt);

            for (file_offset, buf_offset, len) in [
                (1, 0, IO_ALIGN),
                (0, 512, IO_ALIGN),
                (0, 0, 100),
                (0, IO_ALIGN, 4 * IO_ALIGN),
                (0, usize::MAX - IO_ALIGN + 1, IO_ALIGN),
            ] {
                let fehler = pread_aligned_slice(&datei, file_offset, &mut puffer, buf_offset, len)
                    .unwrap_err();
                assert_eq!(fehler.kind(), io::ErrorKind::InvalidInput);
            }
            assert_eq!(
                pread_aligned_slice(&datei, 0, &mut puffer, 0, 0).unwrap(),
                0
            );
        }
    }

    #[cfg(target_os = "linux")]
    #[cfg_attr(miri, ignore)]
    #[test]
    fn direct_io_and_fadvise_on_real_fs() {
        use std::io::Write;

        let base = std::path::PathBuf::from("target/sys-direct-io-test");
        std::fs::create_dir_all(&base).unwrap();
        let dir = tempfile::tempdir_in(&base).unwrap();
        let path = dir.path().join("aligned.bin");

        let mut payload = vec![0x5Au8; IO_ALIGN * 2];
        payload[0] = 0x11;
        payload[IO_ALIGN] = 0x22;
        {
            let mut f = File::create(&path).unwrap();
            f.write_all(&payload).unwrap();
            f.sync_all().unwrap();
            fadvise_dontneed(&f, 0, payload.len() as u64).unwrap();
        }

        match open_direct_readonly(&path) {
            Ok(f) => {
                let mut buf = AlignedBuffer::new_zeroed(IO_ALIGN).unwrap();
                let n = pread_aligned(&f, IO_ALIGN as u64, &mut buf).unwrap();
                assert_eq!(n, IO_ALIGN);
                assert_eq!(buf[0], 0x22);
                assert_eq!(buf[1], 0x5A);
            }
            Err(e) => {
                // Auf Dateisystemen ohne O_DIRECT ist Unsupported der erwartete Vertrag.
                assert_eq!(
                    e.kind(),
                    io::ErrorKind::Unsupported,
                    "unexpected open_direct_readonly error: {e}"
                );
            }
        }
    }

    /// Jeder Syscall-Fehler erreicht den Aufrufer; „kann das Dateisystem nicht“ ist `Unsupported`.
    #[cfg(target_os = "linux")]
    #[cfg_attr(miri, ignore)]
    #[test]
    fn syscall_fehler_werden_gemeldet() {
        // `procfs` kennt kein `O_DIRECT`.
        let ohne = open_direct_readonly(Path::new("/proc/version")).unwrap_err();
        assert_eq!(ohne.kind(), io::ErrorKind::Unsupported);
        let fehlt = open_direct_readonly(Path::new("/proc/fehlt")).unwrap_err();
        assert_eq!(fehlt.kind(), io::ErrorKind::NotFound);

        let (_leser, schreiber) = io::pipe().unwrap();
        let pipe = File::from(std::os::fd::OwnedFd::from(schreiber));
        let block = [1u8; 8];
        let iov = [io::IoSlice::new(&block)];
        for fehler in [
            fadvise_dontneed(&pipe, 0, 8).unwrap_err(),
            fallocate_reserve(&pipe, 0, 8).unwrap_err(),
            pwritev2_dsync(&pipe, &iov, 0).unwrap_err(),
        ] {
            assert_eq!(fehler.raw_os_error(), Some(libc::ESPIPE), "{fehler}");
        }
        // Leere Aufträge erreichen den Kernel nicht.
        fallocate_reserve(&pipe, 0, 0).unwrap();
        assert_eq!(pwritev2_dsync(&pipe, &[], 0).unwrap(), 0);
        for fehler in [
            fallocate_reserve(&pipe, u64::MAX, 1).unwrap_err(),
            fallocate_reserve(&pipe, 0, u64::MAX).unwrap_err(),
            pwritev2_dsync(&pipe, &iov, u64::MAX).unwrap_err(),
        ] {
            assert_eq!(fehler.kind(), io::ErrorKind::InvalidInput);
        }
    }

    #[cfg(target_os = "linux")]
    #[cfg_attr(miri, ignore)]
    #[test]
    fn fallocate_reserve_and_pwritev2_work_on_real_fs() {
        use std::os::unix::fs::MetadataExt;

        let base = std::path::PathBuf::from("target/sys-direct-io-test");
        std::fs::create_dir_all(&base).unwrap();
        let dir = tempfile::tempdir_in(&base).unwrap();
        let path = dir.path().join("reserve.bin");

        let f = std::fs::OpenOptions::new()
            .create(true)
            .truncate(true)
            .read(true)
            .write(true)
            .open(&path)
            .unwrap();
        match fallocate_reserve(&f, 0, 1024 * 1024) {
            Ok(()) => {
                let meta = f.metadata().unwrap();
                assert_eq!(meta.len(), 1024 * 1024);
                assert!(meta.blocks() > 0);
            }
            Err(e) => {
                assert_eq!(e.kind(), io::ErrorKind::Unsupported);
            }
        }

        let buf = [0x77u8; 512];
        let iov = [io::IoSlice::new(&buf)];
        match pwritev2_dsync(&f, &iov, 0) {
            Ok(n) => assert_eq!(n, 512),
            Err(e) => assert_eq!(e.kind(), io::ErrorKind::Unsupported),
        }
        match pwritev2_dontcache(&f, &iov, 512) {
            Ok(n) => assert_eq!(n, 512),
            Err(e) => assert_eq!(e.kind(), io::ErrorKind::Unsupported),
        }
    }
}
