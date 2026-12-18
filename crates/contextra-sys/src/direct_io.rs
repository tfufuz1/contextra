//! Ausgerichtete Puffer (`O_DIRECT`) und Seiten-Cache-Hinweise (`posix_fadvise`) (`SPEC §5.7`, `B-201`).
//!
//! Kapselt 4-KiB-ausgerichtete Heap-Puffer ([`AlignedBuffer`]), `O_DIRECT`-Nur-Lese-Zugriffe
//! sowie `POSIX_FADV_DONTNEED`/`POSIX_FADV_RANDOM` in sicheren Rust-Schnittstellen.

use std::alloc::{alloc_zeroed, dealloc, handle_alloc_error, Layout};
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
    /// Bei `len == 0` erfolgt keine Heap-Allokation (`NonNull::dangling` mit 4-KiB-Ausrichtung).
    /// Gibt [`io::ErrorKind::InvalidInput`] zurück, wenn `len` beim Aufrunden auf [`IO_ALIGN`]
    /// überläuft.
    pub fn new_zeroed(len: usize) -> io::Result<Self> {
        if len == 0 {
            let layout = Layout::from_size_align(0, IO_ALIGN)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
            // SAFETY: `IO_ALIGN` ist eine Zweierpotenz (> 0); ein gedangelter, ausgerichteter
            // Zeiger ist für Slice-Länge 0 gültig und wird in `Drop` nicht freigegeben.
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
            handle_alloc_error(layout);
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
/// Lehnt das Dateisystem `O_DIRECT` ab (z. B. `tmpfs` mit `EINVAL`), wird ein Fehler mit
/// [`io::ErrorKind::Unsupported`] zurückgegeben.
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

/// Liest an einem [`IO_ALIGN`]-ausgerichteten `offset` in die volle ausgerichtete Kapazität von `buf`.
#[cfg(unix)]
pub fn pread_aligned(file: &File, offset: u64, buf: &mut AlignedBuffer) -> io::Result<usize> {
    use std::os::unix::fs::FileExt;

    if offset % (IO_ALIGN as u64) != 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "pread_aligned erfordert ein 4-KiB-ausgerichtetes Offset",
        ));
    }
    let slice = buf.as_aligned_mut_slice();
    if slice.is_empty() {
        return Ok(0);
    }
    file.read_at(slice, offset)
}

/// Liest an einem [`IO_ALIGN`]-ausgerichteten `offset` in die volle ausgerichtete Kapazität von `buf`.
#[cfg(not(unix))]
pub fn pread_aligned(_file: &File, _offset: u64, _buf: &mut AlignedBuffer) -> io::Result<usize> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "pread_aligned nur unter Unix unterstützt",
    ))
}

/// Meldet dem Kernel (`POSIX_FADV_DONTNEED`), dass Seiten im Bereich `[offset, offset + len)`
/// nach dem Versiegeln aus dem Page Cache verdrängt werden dürfen.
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

/// Meldet dem Kernel (`POSIX_FADV_RANDOM`), dass auf `file` wahlfrei gelesen wird (kein Read-Ahead).
#[cfg(target_os = "linux")]
pub fn fadvise_random(file: &File) -> io::Result<()> {
    use std::os::unix::io::AsRawFd;

    // SAFETY: `file.as_raw_fd()` ist ein gültiger, geöffneter Dateideskriptor für die Dauer des Aufrufs.
    let rc = unsafe { libc::posix_fadvise(file.as_raw_fd(), 0, 0, libc::POSIX_FADV_RANDOM) };
    if rc == 0 {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(rc))
    }
}

/// No-op auf Nicht-Linux-Plattformen.
#[cfg(not(target_os = "linux"))]
pub fn fadvise_random(_file: &File) -> io::Result<()> {
    Ok(())
}

/// Reserviert physischen Speicherplatz für `[offset, offset + len)` via `fallocate(0)` (`B-205`, `B-540`).
///
/// Ermöglicht < 5 ms Startzeit für `EraseReserve::fill()` statt synchroner 128-MiB-Nullung.
/// Liefert `Unsupported`, falls das Dateisystem `fallocate` nicht unterstützt (`EOPNOTSUPP`/`ENOSYS`).
#[cfg(target_os = "linux")]
pub fn fallocate_reserve(file: &File, offset: u64, len: u64) -> io::Result<()> {
    use std::os::unix::io::AsRawFd;

    if len == 0 {
        return Ok(());
    }
    let off = libc::off_t::try_from(offset)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "offset overflow"))?;
    let length = libc::off_t::try_from(len)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "len overflow"))?;
    loop {
        // SAFETY: `file.as_raw_fd()` ist ein gültiger, geöffneter Dateideskriptor für die Dauer des Aufrufs.
        let rc = unsafe { libc::fallocate(file.as_raw_fd(), 0, off, length) };
        if rc == 0 {
            return Ok(());
        }
        let err = io::Error::last_os_error();
        if err.kind() == io::ErrorKind::Interrupted {
            continue;
        }
        if matches!(err.raw_os_error(), Some(libc::EOPNOTSUPP | libc::ENOSYS)) {
            return Err(io::Error::new(io::ErrorKind::Unsupported, err));
        }
        return Err(err);
    }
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
    loop {
        // SAFETY: `file.as_raw_fd()` ist gültig und `iovs` zeigt auf `iovcnt` gültige `IoSlice`-Einträge (ABI-kompatibel zu `libc::iovec`).
        let n = unsafe {
            libc::pwritev2(
                file.as_raw_fd(),
                iovs.as_ptr().cast::<libc::iovec>(),
                iovcnt,
                off,
                flags,
            )
        };
        if n >= 0 {
            return usize::try_from(n)
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "write count overflow"));
        }
        let err = io::Error::last_os_error();
        if err.kind() == io::ErrorKind::Interrupted {
            continue;
        }
        if matches!(
            err.raw_os_error(),
            Some(libc::EOPNOTSUPP | libc::ENOSYS | libc::EINVAL)
        ) {
            return Err(io::Error::new(io::ErrorKind::Unsupported, err));
        }
        return Err(err);
    }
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
                fadvise_random(&f).unwrap();
                let mut buf = AlignedBuffer::new_zeroed(IO_ALIGN).unwrap();
                let n = pread_aligned(&f, IO_ALIGN as u64, &mut buf).unwrap();
                assert_eq!(n, IO_ALIGN);
                assert_eq!(buf[0], 0x22);
                assert_eq!(buf[1], 0x5A);
            }
            Err(e) => {
                // Auf Dateisystemen ohne O_DIRECT (z. B. tmpfs) ist Unsupported der erwartete Vertrag.
                assert_eq!(
                    e.kind(),
                    io::ErrorKind::Unsupported,
                    "unexpected open_direct_readonly error: {e}"
                );
            }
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
