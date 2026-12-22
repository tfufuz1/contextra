//! Diagnose der Speicherumgebung für `contextra doctor` (`B-203`).
//!
//! [`diagnose_storage_env`] liest nur: `/proc`, `/sys` und `getrlimit`, ohne `root`. Was fehlt
//! oder nicht lesbar ist (Container, `hidepid`, andere Plattform), steht als `None` im Bericht
//! und als eigener Hinweis in [`StorageEnvReport::hints`]. Schreibende Messungen macht
//! [`KernelCapabilities::probe`](crate::capabilities::KernelCapabilities::probe).

use std::path::{Path, PathBuf};

use crate::fsclass::{classify_filesystem, SysFsClass};
pub use crate::mounts::MountEntry;
use crate::vault::MAX_LOCKED_VAULT_BYTES;

/// Schreibcache eines Blockgeräts, wie ihn der Kernel behandelt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteCache {
    /// Flüchtiger Cache: Dauerhaft ist erst, was ein Flush bestätigt hat.
    WriteBack,
    /// Kein flüchtiger Cache; der Kernel sendet keine Flush-Befehle.
    WriteThrough,
}

/// Blockgerät unter dem Datenverzeichnis (bei Partitionen das ganze Gerät).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockDevice {
    /// Kernelname, zum Beispiel `nvme0n1`.
    pub name: String,
    /// Schreibcache.
    pub write_cache: Option<WriteCache>,
    /// Das Gerät kann einzelne Schreibzugriffe am Cache vorbei schreiben (FUA).
    pub fua: Option<bool>,
    /// Drehende Platte.
    pub rotational: Option<bool>,
    /// Logische Blockgröße in Bytes.
    pub logical_block_size: Option<u32>,
}

/// Aktiver Swap-Bereich aus `/proc/swaps`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwapArea {
    /// Gerät oder Datei.
    pub path: PathBuf,
    /// Größe in Bytes.
    pub size_bytes: u64,
    /// Davon belegt.
    pub used_bytes: u64,
}

impl SwapArea {
    /// `zram` hält ausgelagerte Seiten komprimiert im Arbeitsspeicher und nicht auf der Platte
    /// (außer mit eingerichtetem `backing_dev`).
    #[must_use]
    pub fn is_zram(&self) -> bool {
        self.path
            .to_str()
            .is_some_and(|pfad| pfad.starts_with("/dev/zram"))
    }
}

/// Weiches `RLIMIT_MEMLOCK`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemlockLimit {
    /// Ohne Grenze.
    Unlimited,
    /// Grenze in Bytes.
    Bytes(u64),
}

/// Auffälligkeit im Bericht. Die Bewertung (warnen, ablehnen) trifft der Aufrufer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum StorageHint {
    /// Dateisystem im Arbeitsspeicher: Nach einem Neustart ist alles weg.
    VolatileFilesystem,
    /// Copy-on-Write: Überschreiben ändert die alten Blöcke nicht.
    CopyOnWrite,
    /// `ext4` mit `data=journal`.
    Ext4DataJournal,
    /// Schreibbarrieren sind abgeschaltet.
    BarriersDisabled,
    /// Swap auf einem Datenträger ist aktiv: Nicht gesperrter Speicher kann dort landen.
    SwapOnDisk,
    /// `RLIMIT_MEMLOCK` liegt unter [`MAX_LOCKED_VAULT_BYTES`].
    MemlockLimitTooLow,
    /// Der Mount des Datenverzeichnisses ist unbekannt.
    MountUnknown,
    /// Ob `ext4` mit `data=journal` läuft, ist unbekannt.
    JournalModeUnknown,
    /// Ob Schreibbarrieren aktiv sind, ist unbekannt.
    BarriersUnknown,
    /// Der Schreibcache des Geräts ist unbekannt.
    WriteCacheUnknown,
    /// Ob Swap aktiv ist, ist unbekannt.
    SwapUnknown,
    /// `RLIMIT_MEMLOCK` ist unbekannt.
    MemlockLimitUnknown,
}

/// Bericht von [`diagnose_storage_env`]. `None` heißt überall: unbekannt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageEnvReport {
    /// Dateisystemklasse.
    pub fs_class: SysFsClass,
    /// Einhängepunkt mit Typ und Optionen.
    pub mount: Option<MountEntry>,
    /// `ext4` mit `data=journal`.
    pub ext4_data_journal: Option<bool>,
    /// Das Dateisystem setzt Schreibbarrieren.
    pub write_barriers: Option<bool>,
    /// Blockgerät unter dem Dateisystem.
    pub block_device: Option<BlockDevice>,
    /// Aktive Swap-Bereiche; eine leere Liste heißt: kein Swap.
    pub swap: Option<Vec<SwapArea>>,
    /// Weiches `RLIMIT_MEMLOCK` dieses Prozesses.
    pub memlock_limit: Option<MemlockLimit>,
}

impl StorageEnvReport {
    /// Auffälligkeiten und Unbekanntes in fester Reihenfolge.
    #[must_use]
    pub fn hints(&self) -> Vec<StorageHint> {
        use StorageHint as H;

        let mut hints = Vec::new();
        let mut melde = |zutreffend: bool, hint: StorageHint| {
            if zutreffend {
                hints.push(hint);
            }
        };
        let fluechtig = self.fs_class == SysFsClass::Tmpfs;
        melde(fluechtig, H::VolatileFilesystem);
        melde(self.fs_class == SysFsClass::CowWithHint, H::CopyOnWrite);
        melde(self.ext4_data_journal == Some(true), H::Ext4DataJournal);
        melde(self.write_barriers == Some(false), H::BarriersDisabled);
        melde(
            self.swap.iter().flatten().any(|bereich| !bereich.is_zram()),
            H::SwapOnDisk,
        );
        let noetig = MAX_LOCKED_VAULT_BYTES as u64;
        melde(
            matches!(self.memlock_limit, Some(MemlockLimit::Bytes(n)) if n < noetig),
            H::MemlockLimitTooLow,
        );

        melde(self.mount.is_none(), H::MountUnknown);
        melde(self.ext4_data_journal.is_none(), H::JournalModeUnknown);
        // Ein flüchtiges Dateisystem hat weder Barrieren noch ein Gerät.
        melde(
            !fluechtig && self.write_barriers.is_none(),
            H::BarriersUnknown,
        );
        let cache = self.block_device.as_ref().and_then(|g| g.write_cache);
        melde(!fluechtig && cache.is_none(), H::WriteCacheUnknown);
        melde(self.swap.is_none(), H::SwapUnknown);
        melde(self.memlock_limit.is_none(), H::MemlockLimitUnknown);
        hints
    }
}

/// Beschreibt die Speicherumgebung von `data_dir`, ohne etwas zu verändern.
///
/// Existiert das Verzeichnis noch nicht, gilt der nächste vorhandene Vorfahr. Die Funktion
/// scheitert nie; nicht Feststellbares ist im Bericht `None`.
#[must_use]
pub fn diagnose_storage_env(data_dir: &Path) -> StorageEnvReport {
    let fs_class = classify_filesystem(data_dir);
    #[cfg(target_os = "linux")]
    {
        let lage = crate::mounts::MountLage::ermittle(data_dir);
        StorageEnvReport {
            fs_class,
            ext4_data_journal: lage.ext4_data_journal(),
            write_barriers: lage.write_barriers(),
            block_device: lage.sysfs_geraet.as_deref().and_then(linux::blockgeraet),
            swap: crate::mounts::lies_oder_unbekannt(Path::new("/proc/swaps"))
                .and_then(|inhalt| linux::parse_swaps(&inhalt)),
            memlock_limit: linux::memlock_limit(),
            mount: lage.mount,
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        StorageEnvReport {
            fs_class,
            mount: None,
            // `ext4` gibt es nur unter Linux.
            ext4_data_journal: Some(false),
            write_barriers: None,
            block_device: None,
            swap: None,
            memlock_limit: None,
        }
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::{BlockDevice, MemlockLimit, SwapArea, WriteCache};
    use crate::mounts::{lies_oder_unbekannt, oktal_dekodiert};
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    use std::path::{Path, PathBuf};

    /// Liest die Angaben zum Gerät `sysfs`. Partitionen haben kein eigenes `queue`; ihr Gerät
    /// ist das Verzeichnis darüber.
    pub(super) fn blockgeraet(sysfs: &Path) -> Option<BlockDevice> {
        let geraet = if sysfs.join("partition").exists() {
            sysfs.parent()?
        } else {
            sysfs
        };
        let name = geraet.file_name()?.to_string_lossy().into_owned();
        let queue = geraet.join("queue");
        let text = |datei: &str| {
            let inhalt = lies_oder_unbekannt(&queue.join(datei))?;
            Some(String::from_utf8_lossy(&inhalt).trim().to_string())
        };
        let schalter = |datei: &str| match text(datei)?.as_str() {
            "0" => Some(false),
            "1" => Some(true),
            _ => None,
        };
        Some(BlockDevice {
            name,
            write_cache: match text("write_cache").as_deref() {
                Some("write back") => Some(WriteCache::WriteBack),
                Some("write through") => Some(WriteCache::WriteThrough),
                _ => None,
            },
            fua: schalter("fua"),
            rotational: schalter("rotational"),
            logical_block_size: text("logical_block_size").and_then(|t| zahl(&t)),
        })
    }

    fn zahl<T: std::str::FromStr>(text: &str) -> Option<T> {
        match text.parse() {
            Ok(wert) => Some(wert),
            Err(_) => {
                tracing::debug!(text, "keine Zahl, Angabe unbekannt");
                None
            }
        }
    }

    /// Parst `/proc/swaps`: Kopfzeile, dann `Name Typ Größe Belegt Priorität` in KiB. Eine
    /// unverständliche Zeile macht die ganze Angabe unbekannt.
    pub(super) fn parse_swaps(inhalt: &[u8]) -> Option<Vec<SwapArea>> {
        let mut zeilen = inhalt.split(|&b| b == b'\n').filter(|z| !z.is_empty());
        if !zeilen.next()?.starts_with(b"Filename") {
            return None;
        }
        zeilen.map(parse_swap_zeile).collect()
    }

    fn parse_swap_zeile(zeile: &[u8]) -> Option<SwapArea> {
        let mut felder = zeile
            .split(u8::is_ascii_whitespace)
            .filter(|feld| !feld.is_empty());
        let path = PathBuf::from(OsString::from_vec(oktal_dekodiert(felder.next()?)));
        let _typ = felder.next()?;
        let mut bytes = || {
            let kib: u64 = zahl(&String::from_utf8_lossy(felder.next()?))?;
            kib.checked_mul(1_024)
        };
        Some(SwapArea {
            path,
            size_bytes: bytes()?,
            used_bytes: bytes()?,
        })
    }

    /// `rlim_t` ist je nach Ziel 32 oder 64 Bit breit; die Erweiterung ist verlustfrei.
    fn auf_u64(wert: impl Into<u64>) -> u64 {
        wert.into()
    }

    pub(super) fn memlock_limit() -> Option<MemlockLimit> {
        let mut limit = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        // SAFETY: `limit` ist initialisiert und gehört allein diesem Aufruf; `getrlimit`
        // schreibt genau eine `rlimit`-Struktur.
        let rc = unsafe { libc::getrlimit(libc::RLIMIT_MEMLOCK, &mut limit) };
        if rc != 0 {
            let error = std::io::Error::last_os_error();
            tracing::debug!(%error, "RLIMIT_MEMLOCK nicht lesbar");
            return None;
        }
        Some(if limit.rlim_cur == libc::RLIM_INFINITY {
            MemlockLimit::Unlimited
        } else {
            MemlockLimit::Bytes(auf_u64(limit.rlim_cur))
        })
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::linux::{blockgeraet, parse_swaps};
    use super::*;
    use StorageHint as H;

    fn unauffaellig() -> StorageEnvReport {
        StorageEnvReport {
            fs_class: SysFsClass::Local,
            mount: Some(MountEntry {
                device: "/dev/sda1".into(),
                mount_point: "/".into(),
                fs_type: "ext4".into(),
                options: vec!["rw".into()],
            }),
            ext4_data_journal: Some(false),
            write_barriers: Some(true),
            block_device: Some(BlockDevice {
                name: "sda".into(),
                write_cache: Some(WriteCache::WriteBack),
                fua: Some(false),
                rotational: Some(false),
                logical_block_size: Some(512),
            }),
            swap: Some(Vec::new()),
            memlock_limit: Some(MemlockLimit::Unlimited),
        }
    }

    #[test]
    fn hinweise_nennen_befunde() {
        assert_eq!(unauffaellig().hints(), []);
        let zram = parse_swaps(b"Filename Type Size Used Priority\n/dev/zram0 partition 8 0 1\n");
        let bericht = StorageEnvReport {
            fs_class: SysFsClass::CowWithHint,
            ext4_data_journal: Some(true),
            write_barriers: Some(false),
            swap: zram.clone(),
            memlock_limit: Some(MemlockLimit::Bytes(524_287)),
            ..unauffaellig()
        };
        assert_eq!(
            bericht.hints(),
            [
                H::CopyOnWrite,
                H::Ext4DataJournal,
                H::BarriersDisabled,
                H::MemlockLimitTooLow
            ]
        );
        let platte = StorageEnvReport {
            swap: parse_swaps(b"Filename Type Size Used Priority\n/swap file 8 0 1\n"),
            memlock_limit: Some(MemlockLimit::Bytes(524_288)),
            ..unauffaellig()
        };
        assert_eq!(platte.hints(), [H::SwapOnDisk]);
    }

    #[test]
    fn unbekanntes_ist_als_unbekannt_ausgewiesen() {
        let bericht = StorageEnvReport {
            mount: None,
            ext4_data_journal: None,
            write_barriers: None,
            block_device: None,
            swap: None,
            memlock_limit: None,
            ..unauffaellig()
        };
        assert_eq!(
            bericht.hints(),
            [
                H::MountUnknown,
                H::JournalModeUnknown,
                H::BarriersUnknown,
                H::WriteCacheUnknown,
                H::SwapUnknown,
                H::MemlockLimitUnknown
            ]
        );
    }

    #[test]
    fn swaps_werden_gelesen() {
        let kopf = "Filename\t\t\t\tType\t\tSize\t\tUsed\t\tPriority\n";
        assert_eq!(parse_swaps(kopf.as_bytes()), Some(Vec::new()));
        let bereiche = parse_swaps(
            format!("{kopf}/swap/mit\\040leer file\t\t13281276\t1782932\t\t-1\n/dev/zram0 partition 4 0 100\n")
                .as_bytes(),
        )
        .unwrap();
        assert_eq!(bereiche[0].path, Path::new("/swap/mit leer"));
        assert_eq!(bereiche[0].size_bytes, 13_281_276 * 1_024);
        assert_eq!(bereiche[0].used_bytes, 1_782_932 * 1_024);
        assert!(!bereiche[0].is_zram() && bereiche[1].is_zram());
        // Unverständliches ist unbekannt und nicht „kein Swap“.
        assert_eq!(parse_swaps(b""), None);
        assert_eq!(
            parse_swaps(format!("{kopf}/swap file viel 0 1\n").as_bytes()),
            None
        );
        assert_eq!(parse_swaps(format!("{kopf}/swap\n").as_bytes()), None);
    }

    #[test]
    #[cfg_attr(miri, ignore = "Dateisystemzugriff")]
    fn partition_fuehrt_zum_geraet_und_fehlendes_ist_unbekannt() {
        let dir = tempfile::tempdir().unwrap();
        let geraet = dir.path().join("sda");
        let partition = geraet.join("sda1");
        std::fs::create_dir_all(geraet.join("queue")).unwrap();
        std::fs::create_dir(&partition).unwrap();
        std::fs::write(partition.join("partition"), "1\n").unwrap();
        std::fs::write(geraet.join("queue/write_cache"), "write through\n").unwrap();
        std::fs::write(geraet.join("queue/fua"), "1\n").unwrap();
        std::fs::write(geraet.join("queue/rotational"), "vielleicht\n").unwrap();
        let erwartet = BlockDevice {
            name: "sda".into(),
            write_cache: Some(WriteCache::WriteThrough),
            fua: Some(true),
            rotational: None,
            logical_block_size: None,
        };
        assert_eq!(blockgeraet(&partition), Some(erwartet.clone()));
        assert_eq!(blockgeraet(&geraet), Some(erwartet));
    }

    #[test]
    #[cfg_attr(miri, ignore = "Dateisystemzugriff")]
    fn laufendes_system() {
        let dir = tempfile::tempdir().unwrap();
        let bericht = diagnose_storage_env(dir.path());
        eprintln!("{bericht:#?}\n{:?}", bericht.hints());
        assert_eq!(bericht.fs_class, classify_filesystem(dir.path()));
        assert!(bericht.mount.is_some());
        assert!(bericht.memlock_limit.is_some());
        // Die Diagnose schreibt nichts.
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }
}
