//! Fähigkeiten von Kernel und Dateisystem, zur Laufzeit gemessen (`B-204`, `D-196`, `D-211`).
//!
//! [`KernelCapabilities::probe`] führt echte Systemaufrufe auf einer Probedatei im
//! Datenverzeichnis aus. Kernelversionen werden nicht ausgewertet, weil Backports und
//! Mountoptionen sie wertlos machen.
//!
//! Das Ergebnis sind Tatsachen. Ob ein Dateisystem abgelehnt wird, entscheidet der Aufrufer.

use std::io;
use std::path::Path;

use crate::direct_io::IO_ALIGN;
use crate::fsclass::{classify_filesystem, SysFsClass};

/// Kleinste gemeldete Ausrichtung; [`IO_ALIGN`] als `u32`.
const MIN_DIO_ALIGN: u32 = 4_096;
const _: () = assert!(MIN_DIO_ALIGN as usize == IO_ALIGN);

/// Ob die Messung stattfinden konnte. Ohne vollständige Messung heißt `false` in
/// [`KernelCapabilities`] „nicht nachgewiesen“ und nicht „nicht vorhanden“.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeOutcome {
    /// Alle Aufrufe wurden ausgeführt.
    Measured,
    /// Die Probedatei war nicht schreibbar: Platte oder Kontingent voll (`ENOSPC`, `EDQUOT`)
    /// oder nur lesbar eingehängt (`EROFS`).
    NoWritableSpace {
        /// Fehlernummer des Betriebssystems.
        errno: i32,
    },
    /// Diese Plattform hat keine Messung.
    UnsupportedPlatform,
}

/// Erkannte Fähigkeiten eines Datenverzeichnisses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KernelCapabilities {
    /// Dateisystemklasse des Verzeichnisses.
    pub fs_class: SysFsClass,
    /// `ext4` mit `data=journal`; `None` heißt nicht feststellbar, also nicht unbedenklich.
    pub ext4_data_journal: Option<bool>,
    /// `pwritev2(RWF_DSYNC)`.
    pub rwf_dsync: bool,
    /// `pwritev2(RWF_DONTCACHE)` (Linux ab 6.14).
    pub rwf_dontcache: bool,
    /// Der Kernel schreibt 4 KiB unteilbar (`STATX_WRITE_ATOMIC`, Linux ab 6.11).
    pub rwf_atomic: bool,
    /// Kleinste unteilbare Schreibgröße in Bytes, `0` ohne [`rwf_atomic`](Self::rwf_atomic).
    pub atomic_write_unit_min: u32,
    /// Größte unteilbare Schreibgröße in Bytes, `0` ohne [`rwf_atomic`](Self::rwf_atomic).
    pub atomic_write_unit_max: u32,
    /// `fallocate(FALLOC_FL_WRITE_ZEROES)` (Linux ab 6.17).
    pub falloc_write_zeroes: bool,
    /// `O_DIRECT` liest nachweislich am Page Cache vorbei: lokales Dateisystem, sicher kein
    /// `data=journal`, und eine Probelesung mit [`IO_ALIGN`] gelang. Ein erfolgreiches `open`
    /// genügt nicht, denn `tmpfs` nimmt `O_DIRECT` an und liest trotzdem aus dem Speicher.
    pub dio_supported: bool,
    /// Ausrichtung des Puffers für `O_DIRECT` in Bytes, mindestens [`IO_ALIGN`].
    pub dio_mem_align: u32,
    /// Ausrichtung von Offset und Länge für `O_DIRECT` in Bytes, mindestens [`IO_ALIGN`].
    pub dio_offset_align: u32,
    /// Ob die Messung stattfand.
    pub outcome: ProbeOutcome,
}

impl KernelCapabilities {
    /// Misst die Fähigkeiten des vorhandenen Verzeichnisses `data_dir`.
    ///
    /// Ist kein Platz für die Probedatei oder das Dateisystem nur lesbar, liefert die Funktion
    /// zurückhaltende Werte und nennt den Grund in [`outcome`](Self::outcome). So bleibt ein
    /// Store auf voller Platte zu öffnen, und das Löschen kann Platz schaffen.
    ///
    /// # Errors
    /// Jeder andere Fehler wird gemeldet, vor allem `EIO`: Ein Gerätefehler ist keine fehlende
    /// Fähigkeit. Die Probedatei ist auch dann entfernt.
    pub fn probe(data_dir: &Path) -> io::Result<Self> {
        let fs_class = classify_filesystem(data_dir);
        #[cfg(target_os = "linux")]
        {
            linux::probe(data_dir, fs_class, &linux::probedatei_anlegen)
        }
        #[cfg(not(target_os = "linux"))]
        {
            // `ext4` gibt es nur unter Linux.
            Ok(Self::zurueckhaltend(
                fs_class,
                Some(false),
                ProbeOutcome::UnsupportedPlatform,
            ))
        }
    }

    /// Nichts gilt als vorhanden.
    fn zurueckhaltend(
        fs_class: SysFsClass,
        ext4_data_journal: Option<bool>,
        outcome: ProbeOutcome,
    ) -> Self {
        Self {
            fs_class,
            ext4_data_journal,
            rwf_dsync: false,
            rwf_dontcache: false,
            rwf_atomic: false,
            atomic_write_unit_min: 0,
            atomic_write_unit_max: 0,
            falloc_write_zeroes: false,
            dio_supported: false,
            dio_mem_align: MIN_DIO_ALIGN,
            dio_offset_align: MIN_DIO_ALIGN,
            outcome,
        }
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::{KernelCapabilities, ProbeOutcome, MIN_DIO_ALIGN};
    use crate::direct_io::{self, AlignedBuffer, IO_ALIGN};
    use crate::fsclass::SysFsClass;
    use crate::mounts::MountLage;
    use std::fs::{File, OpenOptions};
    use std::io;
    use std::os::unix::fs::{FileExt, OpenOptionsExt};
    use std::os::unix::io::AsRawFd;
    use std::path::Path;

    /// Zielname der Probedatei; auf der Platte heißt sie `.ctx-cap-probe.<pid>.<seq>.tmp`.
    pub(super) const PROBE_STEM: &str = "ctx-cap-probe";
    /// Zwei Blöcke: einer je geprüftem Schreibflag.
    const PROBE_LEN: usize = 2 * IO_ALIGN;

    /// Legt die Probedatei an; als Parameter geführt, damit Tests Fehler an dieser Stelle zeigen.
    pub(super) type Anlegen = dyn Fn(&Path) -> io::Result<File>;

    /// `O_EXCL`: Eine vorhandene Datei oder ein Symlink wird nie überschrieben.
    pub(super) fn probedatei_anlegen(pfad: &Path) -> io::Result<File> {
        OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(pfad)
    }

    pub(super) fn probe(
        data_dir: &Path,
        fs_class: SysFsClass,
        anlegen: &Anlegen,
    ) -> io::Result<KernelCapabilities> {
        let journal = MountLage::ermittle(data_dir).ext4_data_journal();
        let grundwerte =
            KernelCapabilities::zurueckhaltend(fs_class, journal, ProbeOutcome::Measured);
        match messe_mit_datei(data_dir, grundwerte, anlegen) {
            Ok(caps) => Ok(caps),
            Err(e) => match kein_platz(&e) {
                Some(errno) => {
                    tracing::warn!(error = %e, "Fähigkeiten nicht messbar, zurückhaltende Werte");
                    Ok(KernelCapabilities {
                        outcome: ProbeOutcome::NoWritableSpace { errno },
                        ..grundwerte
                    })
                }
                None => Err(e),
            },
        }
    }

    /// Fehlernummer, wenn die Messung nur mangels beschreibbarem Platz scheiterte.
    pub(super) fn kein_platz(e: &io::Error) -> Option<i32> {
        e.raw_os_error()
            .filter(|errno| matches!(*errno, libc::ENOSPC | libc::EDQUOT | libc::EROFS))
    }

    fn messe_mit_datei(
        data_dir: &Path,
        grundwerte: KernelCapabilities,
        anlegen: &Anlegen,
    ) -> io::Result<KernelCapabilities> {
        // Reste eines abgestürzten Laufs; ein paralleler Lauf darf schneller gewesen sein.
        ohne_fehlende_datei(crate::durable::sweep_stale_tmp(data_dir, PROBE_STEM).map(drop))?;
        let pfad = crate::durable::unique_tmp_path(&data_dir.join(PROBE_STEM));
        let messung = anlegen(&pfad).and_then(|datei| messe(&pfad, datei, grundwerte));
        // Auch nach einem Fehler, und auch wenn `anlegen` selbst scheiterte.
        let entfernt = match &messung {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(()),
            _ => ohne_fehlende_datei(std::fs::remove_file(&pfad)),
        };
        match (messung, entfernt) {
            (Ok(caps), Ok(())) => Ok(caps),
            (Err(e), Ok(())) | (Ok(_), Err(e)) => Err(e),
            // Platzmangel darf einen echten Fehler nicht verdecken.
            (Err(messfehler), Err(entfernfehler)) => Err(if kein_platz(&messfehler).is_some() {
                entfernfehler
            } else {
                messfehler
            }),
        }
    }

    fn ohne_fehlende_datei(ergebnis: io::Result<()>) -> io::Result<()> {
        match ergebnis {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            sonst => sonst,
        }
    }

    fn messe(
        pfad: &Path,
        datei: File,
        mut caps: KernelCapabilities,
    ) -> io::Result<KernelCapabilities> {
        // Zuerst belegen: Platzmangel zeigt sich hier und nicht als fehlende Fähigkeit.
        datei.write_all_at(&[0u8; PROBE_LEN], 0)?;
        caps.falloc_write_zeroes = unterstuetzt(direct_io::fallocate_write_zeroes(
            &datei,
            0,
            PROBE_LEN as u64,
        ))?;

        let muster = [0xA5u8; IO_ALIGN];
        datei.write_all_at(&muster, 0)?;
        datei.write_all_at(&muster, IO_ALIGN as u64)?;
        let block = [io::IoSlice::new(&muster)];
        caps.rwf_dsync = unterstuetzt(direct_io::pwritev2_dsync(&datei, &block, 0))?;
        caps.rwf_dontcache = unterstuetzt(direct_io::pwritev2_dontcache(
            &datei,
            &block,
            IO_ALIGN as u64,
        ))?;

        let angaben = statx_angaben(&datei)?;
        if let Some((min, max)) = angaben.atomar {
            // Unteilbar gebraucht wird genau ein Block.
            if min > 0 && min <= MIN_DIO_ALIGN && max >= MIN_DIO_ALIGN {
                caps.rwf_atomic = true;
                caps.atomic_write_unit_min = min;
                caps.atomic_write_unit_max = max;
            }
        }
        if let Some((mem, offset)) = angaben.dio {
            caps.dio_mem_align = mem.max(MIN_DIO_ALIGN);
            caps.dio_offset_align = offset.max(MIN_DIO_ALIGN);
            // `ext4` meldet hier 0, sobald Nutzdaten über das Journal laufen. Ein Wert > 0
            // widerlegt `data=journal` deshalb auch ohne lesbares `/proc`.
            if mem > 0 && offset > 0 && caps.fs_class == SysFsClass::Local {
                caps.ext4_data_journal = caps.ext4_data_journal.or(Some(false));
            }
        }

        // `O_DIRECT` erst nach Sync, Verdrängen und Schließen des gepufferten Zugriffs (`N-09`).
        crate::durability::durable_flush_file(&datei, true)?;
        direct_io::fadvise_dontneed(&datei, 0, PROBE_LEN as u64)?;
        drop(datei);

        let verweigert = angaben
            .dio
            .is_some_and(|(mem, offset)| mem == 0 || offset == 0);
        let ausrichtung_passt =
            caps.dio_mem_align == MIN_DIO_ALIGN && caps.dio_offset_align == MIN_DIO_ALIGN;
        caps.dio_supported = caps.fs_class == SysFsClass::Local
            && caps.ext4_data_journal == Some(false)
            && !verweigert
            && ausrichtung_passt
            && liest_direkt(pfad)?;
        Ok(caps)
    }

    /// Ob die Probedatei mit `O_DIRECT` vollständig und richtig zurückkommt.
    fn liest_direkt(pfad: &Path) -> io::Result<bool> {
        let datei = match direct_io::open_direct_readonly(pfad) {
            Ok(datei) => datei,
            Err(e) => return unterstuetzt(Err::<(), _>(e)),
        };
        let mut puffer = AlignedBuffer::new_zeroed(PROBE_LEN)?;
        match direct_io::pread_aligned_slice(&datei, 0, &mut puffer, 0, PROBE_LEN) {
            Ok(n) => Ok(n == PROBE_LEN && puffer.iter().all(|&b| b == 0xA5)),
            Err(e) => unterstuetzt(Err::<(), _>(e)),
        }
    }

    /// Übersetzt „kennt der Kernel nicht“ in `false`. `EPERM` kommt von Seccomp-Filtern in
    /// Containern, die unbekannte Aufrufe so ablehnen. Alles andere bleibt ein Fehler.
    pub(super) fn unterstuetzt<T>(ergebnis: io::Result<T>) -> io::Result<bool> {
        match ergebnis {
            Ok(_) => Ok(true),
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::Unsupported
                        | io::ErrorKind::InvalidInput
                        | io::ErrorKind::PermissionDenied
                ) =>
            {
                Ok(false)
            }
            Err(e) => Err(e),
        }
    }

    /// Angaben aus `statx`; `None`, wenn Kernel oder Dateisystem sie nicht liefern.
    #[derive(Debug, Default, Clone, Copy)]
    struct StatxAngaben {
        /// Ausrichtung von Puffer und Offset. `0` heißt: kein `O_DIRECT` auf dieser Datei.
        dio: Option<(u32, u32)>,
        /// Kleinste und größte unteilbare Schreibgröße.
        atomar: Option<(u32, u32)>,
    }

    /// Zeitstempel in `struct statx`.
    #[derive(Default)]
    #[repr(C)]
    struct RawStatxTimestamp {
        tv_sec: i64,
        tv_nsec: u32,
        reserved: i32,
    }

    /// `struct statx` aus `include/uapi/linux/stat.h`. Eigene Fassung, weil die in `libc` je nach
    /// C-Bibliothek die neueren Felder nicht hat. Größe 256, Ausrichtung 8.
    #[derive(Default)]
    #[repr(C, align(8))]
    struct RawStatx {
        stx_mask: u32,
        stx_blksize: u32,
        stx_attributes: u64,
        stx_nlink: u32,
        stx_uid: u32,
        stx_gid: u32,
        stx_mode: u16,
        spare0: u16,
        stx_ino: u64,
        stx_size: u64,
        stx_blocks: u64,
        stx_attributes_mask: u64,
        stx_atime: RawStatxTimestamp,
        stx_btime: RawStatxTimestamp,
        stx_ctime: RawStatxTimestamp,
        stx_mtime: RawStatxTimestamp,
        stx_rdev_major: u32,
        stx_rdev_minor: u32,
        stx_dev_major: u32,
        stx_dev_minor: u32,
        stx_mnt_id: u64,
        stx_dio_mem_align: u32,
        stx_dio_offset_align: u32,
        stx_subvol: u64,
        stx_atomic_write_unit_min: u32,
        stx_atomic_write_unit_max: u32,
        stx_atomic_write_segments_max: u32,
        stx_dio_read_offset_align: u32,
        stx_atomic_write_unit_max_opt: u32,
        spare2: u32,
        spare3: [u64; 8],
    }

    // Offsets nach den Kommentaren in `linux/stat.h` (0x90, 0x98, 0xa8, 0xc0, 0x100).
    const _: () = {
        assert!(core::mem::size_of::<RawStatx>() == 256);
        assert!(core::mem::align_of::<RawStatx>() == 8);
        assert!(core::mem::offset_of!(RawStatx, stx_ino) == 0x20);
        assert!(core::mem::offset_of!(RawStatx, stx_atime) == 0x40);
        assert!(core::mem::offset_of!(RawStatx, stx_mnt_id) == 0x90);
        assert!(core::mem::offset_of!(RawStatx, stx_dio_mem_align) == 0x98);
        assert!(core::mem::offset_of!(RawStatx, stx_dio_offset_align) == 0x9c);
        assert!(core::mem::offset_of!(RawStatx, stx_atomic_write_unit_min) == 0xa8);
        assert!(core::mem::offset_of!(RawStatx, stx_atomic_write_unit_max) == 0xac);
        assert!(core::mem::offset_of!(RawStatx, spare3) == 0xc0);
    };

    /// `STATX_DIOALIGN` und `STATX_WRITE_ATOMIC` aus `linux/stat.h`.
    const STATX_DIOALIGN: u32 = 0x0000_2000;
    const STATX_WRITE_ATOMIC: u32 = 0x0001_0000;

    fn statx_angaben(datei: &File) -> io::Result<StatxAngaben> {
        let mut stx = RawStatx::default();
        // SAFETY: Der Deskriptor ist für die Dauer des Aufrufs offen, der Pfad ist eine leere
        // nullterminierte Zeichenkette (`AT_EMPTY_PATH`). `stx` ist initialisiert, gehört allein
        // diesem Aufruf und hat Größe (256) und Ausrichtung (8) von `struct statx`; der Kernel
        // schreibt höchstens diese 256 Bytes, und jedes Bitmuster ist für die Felder gültig.
        // Alle Argumente haben die Breite eines Registers, wie `syscall` es verlangt.
        let rc = unsafe {
            libc::syscall(
                libc::SYS_statx,
                libc::c_long::from(datei.as_raw_fd()),
                c"".as_ptr(),
                libc::c_long::from(libc::AT_EMPTY_PATH),
                libc::c_ulong::from(STATX_DIOALIGN | STATX_WRITE_ATOMIC),
                core::ptr::from_mut(&mut stx),
            )
        };
        if rc != 0 {
            // Kernel vor 4.11 oder Seccomp-Filter: keine Angaben.
            return unterstuetzt(Err::<(), _>(io::Error::last_os_error()))
                .map(|_| StatxAngaben::default());
        }
        let gemeldet = |bit: u32| stx.stx_mask & bit != 0;
        Ok(StatxAngaben {
            dio: gemeldet(STATX_DIOALIGN)
                .then_some((stx.stx_dio_mem_align, stx.stx_dio_offset_align)),
            atomar: gemeldet(STATX_WRITE_ATOMIC)
                .then_some((stx.stx_atomic_write_unit_min, stx.stx_atomic_write_unit_max)),
        })
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::linux::{kein_platz, probe, probedatei_anlegen, unterstuetzt, PROBE_STEM};
    use super::*;
    use crate::durability::fault_injection::FailFsync;
    use std::path::PathBuf;

    fn probedateien(dir: &Path) -> Vec<PathBuf> {
        std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.to_string_lossy().contains(PROBE_STEM))
            .collect()
    }

    /// Verzeichnis auf `tmpfs`; auf Linux ist mindestens einer der Orte eines.
    fn tmpfs_verzeichnis() -> tempfile::TempDir {
        let ort = ["/dev/shm", "/run/lock", "/tmp"]
            .into_iter()
            .map(Path::new)
            .find(|p| p.is_dir() && classify_filesystem(p) == SysFsClass::Tmpfs)
            .expect("kein tmpfs für den Test gefunden");
        tempfile::tempdir_in(ort).unwrap()
    }

    #[test]
    #[cfg_attr(miri, ignore = "Dateisystemzugriff")]
    fn misst_und_raeumt_auf() {
        let dir = tempfile::tempdir().unwrap();
        let caps = KernelCapabilities::probe(dir.path()).unwrap();
        eprintln!("{caps:?}");
        assert_eq!(caps.outcome, ProbeOutcome::Measured);
        assert_eq!(caps.fs_class, classify_filesystem(dir.path()));
        assert!(caps.dio_mem_align >= MIN_DIO_ALIGN && caps.dio_offset_align >= MIN_DIO_ALIGN);
        assert!(probedateien(dir.path()).is_empty());
        if caps.dio_supported {
            assert_eq!(caps.fs_class, SysFsClass::Local);
            assert_eq!(caps.ext4_data_journal, Some(false));
        }
    }

    /// `tmpfs` nimmt `O_DIRECT` seit Linux 6.6 an, liest aber aus dem Speicher.
    #[test]
    #[cfg_attr(miri, ignore = "Dateisystemzugriff")]
    fn tmpfs_hat_kein_echtes_o_direct() {
        let dir = tmpfs_verzeichnis();
        let caps = KernelCapabilities::probe(dir.path()).unwrap();
        assert_eq!(caps.fs_class, SysFsClass::Tmpfs);
        assert_eq!(caps.outcome, ProbeOutcome::Measured);
        assert!(!caps.dio_supported, "{caps:?}");
        assert_eq!(caps.ext4_data_journal, Some(false));
    }

    #[test]
    #[cfg_attr(miri, ignore = "Dateisystemzugriff")]
    fn ohne_platz_zurueckhaltende_werte_statt_abbruch() {
        let dir = tempfile::tempdir().unwrap();
        for errno in [libc::ENOSPC, libc::EDQUOT, libc::EROFS] {
            let caps = probe(dir.path(), SysFsClass::Local, &move |_: &Path| {
                Err(io::Error::from_raw_os_error(errno))
            })
            .unwrap();
            assert_eq!(caps.outcome, ProbeOutcome::NoWritableSpace { errno });
            assert_eq!(
                caps,
                KernelCapabilities::zurueckhaltend(
                    SysFsClass::Local,
                    caps.ext4_data_journal,
                    caps.outcome
                )
            );
        }
    }

    /// Anlegen gelingt, erst das Schreiben trifft auf `ENOSPC` (`/dev/full`).
    #[test]
    #[cfg_attr(miri, ignore = "Dateisystemzugriff")]
    fn platzmangel_beim_schreiben_entfernt_die_probedatei() {
        let dir = tempfile::tempdir().unwrap();
        let caps = probe(dir.path(), SysFsClass::Local, &|pfad: &Path| {
            probedatei_anlegen(pfad)?;
            std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open("/dev/full")
        })
        .unwrap();
        assert_eq!(
            caps.outcome,
            ProbeOutcome::NoWritableSpace {
                errno: libc::ENOSPC
            }
        );
        assert!(probedateien(dir.path()).is_empty());
    }

    #[test]
    #[cfg_attr(miri, ignore = "Dateisystemzugriff")]
    fn geraetefehler_wird_gemeldet_und_datei_entfernt() {
        let dir = tempfile::tempdir().unwrap();
        let anlegen = probe(dir.path(), SysFsClass::Local, &move |_: &Path| {
            Err(io::Error::from_raw_os_error(libc::EIO))
        });
        assert_eq!(anlegen.unwrap_err().raw_os_error(), Some(libc::EIO));

        let fehler = {
            let _guard = FailFsync::new(libc::EIO);
            KernelCapabilities::probe(dir.path()).unwrap_err()
        };
        assert_eq!(fehler.raw_os_error(), Some(libc::EIO));
        assert!(probedateien(dir.path()).is_empty());

        // Verzögerte Belegung: `ENOSPC` erst beim Sync.
        let _guard = FailFsync::new(libc::ENOSPC);
        let caps = KernelCapabilities::probe(dir.path()).unwrap();
        assert_eq!(
            caps.outcome,
            ProbeOutcome::NoWritableSpace {
                errno: libc::ENOSPC
            }
        );
        assert!(!caps.rwf_dsync, "Teilergebnisse gelten nicht: {caps:?}");
        assert!(probedateien(dir.path()).is_empty());
    }

    #[test]
    #[cfg_attr(miri, ignore = "Dateisystemzugriff")]
    fn fremde_dateien_bleiben_reste_verschwinden() {
        let dir = tempfile::tempdir().unwrap();
        // Rest eines beendeten Prozesses (PID über jeder Obergrenze) und eine Nutzerdatei.
        let rest = dir.path().join(format!(".{PROBE_STEM}.4294967295.0.tmp"));
        let fremd = dir.path().join(format!("{PROBE_STEM}.txt"));
        std::fs::write(&rest, b"alt").unwrap();
        std::fs::write(&fremd, b"bleibt").unwrap();
        KernelCapabilities::probe(dir.path()).unwrap();
        assert_eq!(probedateien(dir.path()), [fremd]);

        // `O_EXCL`: Eine vorhandene Datei wird weder überschrieben noch entfernt.
        let belegt = dir.path().join("belegt");
        std::fs::write(&belegt, b"inhalt").unwrap();
        let fehler = probedatei_anlegen(&belegt).unwrap_err();
        assert_eq!(fehler.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(std::fs::read(&belegt).unwrap(), b"inhalt");
    }

    #[test]
    #[cfg_attr(miri, ignore = "Dateisystemzugriff")]
    fn fehlendes_verzeichnis_ist_ein_fehler() {
        let dir = tempfile::tempdir().unwrap();
        let fehler = KernelCapabilities::probe(&dir.path().join("fehlt")).unwrap_err();
        assert_eq!(fehler.kind(), io::ErrorKind::NotFound);
    }

    #[test]
    fn fehlerklassen() {
        let os = io::Error::from_raw_os_error;
        assert_eq!(kein_platz(&os(libc::ENOSPC)), Some(libc::ENOSPC));
        assert_eq!(kein_platz(&os(libc::EIO)), None);
        assert_eq!(kein_platz(&os(libc::EACCES)), None);
        assert!(unterstuetzt(Ok(1)).unwrap());
        for errno in [libc::EOPNOTSUPP, libc::EINVAL, libc::ENOSYS, libc::EPERM] {
            assert!(!unterstuetzt::<()>(Err(os(errno))).unwrap(), "{errno}");
        }
        assert!(unterstuetzt::<()>(Err(os(libc::EIO))).is_err());
        assert!(unterstuetzt::<()>(Err(os(libc::ENOSPC))).is_err());
    }
}
