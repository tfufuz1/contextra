//! Einhängepunkt und Mountoptionen eines Verzeichnisses aus `/proc` (`B-203`, `B-204`).
//!
//! `/proc/mounts` allein genügt für `ext4` nicht: Seit Linux 4.19 fehlt dort `data=…`, wenn der
//! Modus dem im Superblock gespeicherten Standard entspricht (`tune2fs -o journal_data`). Die
//! vollständige Liste steht in `/proc/fs/ext4/<gerät>/options`. Fehlt auch sie, ist der Modus
//! unbekannt und nicht etwa unbedenklich.

use std::path::PathBuf;

/// Eintrag aus `/proc/mounts`; Oktalfolgen (`\040` für das Leerzeichen) sind aufgelöst.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountEntry {
    /// Quelle, zum Beispiel `/dev/nvme0n1p3`.
    pub device: String,
    /// Einhängepunkt.
    pub mount_point: PathBuf,
    /// Dateisystemtyp, zum Beispiel `ext4`.
    pub fs_type: String,
    /// Mountoptionen in der Reihenfolge des Kernels.
    pub options: Vec<String>,
}

#[cfg(target_os = "linux")]
pub(crate) use linux::{lies_oder_unbekannt, oktal_dekodiert, MountLage};

#[cfg(target_os = "linux")]
mod linux {
    use super::MountEntry;
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    use std::path::{Path, PathBuf};

    /// Verzeichnis mit Verweisen `major:minor` auf die Blockgeräte.
    const SYS_DEV_BLOCK: &str = "/sys/dev/block";

    /// Was der Kernel über den Einhängepunkt eines Verzeichnisses sagt. `None` heißt unbekannt.
    #[derive(Debug, Default)]
    pub(crate) struct MountLage {
        pub(crate) mount: Option<MountEntry>,
        /// Vollständige Optionen des `ext4`-Treibers, auch die Standardwerte.
        pub(crate) ext4_optionen: Option<Vec<String>>,
        /// Verzeichnis des Blockgeräts unter `/sys` (Partition oder ganzes Gerät).
        pub(crate) sysfs_geraet: Option<PathBuf>,
    }

    impl MountLage {
        /// Fragt `/proc` und `/sys` für `dir` (oder dessen nächsten existierenden Vorfahr) ab.
        pub(crate) fn ermittle(dir: &Path) -> Self {
            use std::os::unix::fs::MetadataExt;

            let pfad = match std::fs::canonicalize(crate::probe::nearest_existing(dir)) {
                Ok(pfad) => pfad,
                Err(e) => {
                    tracing::debug!(error = %e, "Datenverzeichnis nicht auflösbar, Mount unbekannt");
                    return Self::default();
                }
            };
            let mount = lies_oder_unbekannt(Path::new("/proc/mounts"))
                .and_then(|inhalt| finde_mount(&inhalt, &pfad));
            let sysfs_geraet = match std::fs::metadata(&pfad) {
                Ok(meta) => sysfs_geraet(Path::new(SYS_DEV_BLOCK), meta.dev()),
                Err(e) => {
                    tracing::debug!(error = %e, "Gerätenummer nicht lesbar");
                    None
                }
            };
            let ext4_optionen = sysfs_geraet
                .as_deref()
                .and_then(Path::file_name)
                .map(|name| Path::new("/proc/fs/ext4").join(name).join("options"))
                .and_then(|datei| lies_oder_unbekannt(&datei))
                .map(|inhalt| {
                    String::from_utf8_lossy(&inhalt)
                        .lines()
                        .map(str::to_string)
                        .collect()
                });
            Self {
                mount,
                ext4_optionen,
                sysfs_geraet,
            }
        }

        /// Ob `ext4` auch Nutzdaten über das Journal schreibt; `None` heißt unbekannt.
        pub(crate) fn ext4_data_journal(&self) -> Option<bool> {
            // Der Treiber wird über die Gerätenummer gefunden und kennt auch die Standardwerte.
            if let Some(modus) = self.ext4_optionen.as_deref().and_then(data_modus) {
                return Some(modus == "journal");
            }
            let mount = self.mount.as_ref()?;
            // Der `ext4`-Treiber bedient auch `ext3`.
            if !matches!(mount.fs_type.as_str(), "ext3" | "ext4") {
                return Some(false);
            }
            data_modus(&mount.options).map(|modus| modus == "journal")
        }

        /// Ob das Dateisystem Schreibbarrieren setzt; `None` heißt unbekannt.
        pub(crate) fn write_barriers(&self) -> Option<bool> {
            // Zuerst die vollständige Liste des Treibers, dann die aus `/proc/mounts`.
            let treiber = self.ext4_optionen.iter().flatten();
            let mounts = self.mount.iter().flat_map(|mount| &mount.options);
            for option in treiber.chain(mounts) {
                match option.as_str() {
                    "nobarrier" | "barrier=0" => return Some(false),
                    "barrier" | "barrier=1" => return Some(true),
                    _ => {}
                }
            }
            // `xfs` und `btrfs` weisen nur die Abweichung (`nobarrier`) aus.
            match self.mount.as_ref()?.fs_type.as_str() {
                "xfs" | "btrfs" => Some(true),
                _ => None,
            }
        }
    }

    fn data_modus(optionen: &[String]) -> Option<&str> {
        optionen
            .iter()
            .find_map(|option| option.strip_prefix("data="))
    }

    /// Liest eine Datei aus `/proc` oder `/sys`. Fehlt sie oder ist sie nicht lesbar (Container,
    /// `hidepid`), ist die Angabe unbekannt; das ist kein Fehler der Diagnose.
    pub(crate) fn lies_oder_unbekannt(datei: &Path) -> Option<Vec<u8>> {
        match std::fs::read(datei) {
            Ok(inhalt) => Some(inhalt),
            Err(e) => {
                tracing::debug!(datei = %datei.display(), error = %e, "nicht lesbar, Angabe unbekannt");
                None
            }
        }
    }

    /// Verzeichnis des Blockgeräts mit der Gerätenummer `dev`. Dateisysteme ohne eigenes Gerät
    /// (`tmpfs`, `overlayfs`, `btrfs`) haben keines.
    pub(super) fn sysfs_geraet(basis: &Path, dev: u64) -> Option<PathBuf> {
        let verweis = basis.join(format!("{}:{}", libc::major(dev), libc::minor(dev)));
        match std::fs::canonicalize(&verweis) {
            Ok(pfad) => Some(pfad),
            Err(e) => {
                tracing::debug!(verweis = %verweis.display(), error = %e, "kein Blockgerät");
                None
            }
        }
    }

    /// Eintrag mit dem längsten Einhängepunkt über `pfad` (absolut, ohne Symlinks). Bei gleicher
    /// Länge gilt der spätere Eintrag, denn er verdeckt den früheren.
    pub(super) fn finde_mount(mounts: &[u8], pfad: &Path) -> Option<MountEntry> {
        mounts
            .split(|&b| b == b'\n')
            .filter_map(parse_zeile)
            .filter(|mount| pfad.starts_with(&mount.mount_point))
            .max_by_key(|mount| mount.mount_point.components().count())
    }

    /// Felder sind durch genau ein Leerzeichen getrennt; Leerraum in Namen ist oktal kodiert.
    fn parse_zeile(zeile: &[u8]) -> Option<MountEntry> {
        let mut felder = zeile.split(|&b| b == b' ');
        let mut feld = || felder.next().filter(|f| !f.is_empty()).map(oktal_dekodiert);
        let text = |bytes: Vec<u8>| String::from_utf8_lossy(&bytes).into_owned();
        Some(MountEntry {
            device: feld().map(text)?,
            mount_point: feld().map(|bytes| PathBuf::from(OsString::from_vec(bytes)))?,
            fs_type: feld().map(text)?,
            options: feld().map(text)?.split(',').map(str::to_string).collect(),
        })
    }

    /// Löst `\ooo` (drei Oktalziffern, höchstens `\377`) auf; alles andere bleibt unverändert.
    pub(crate) fn oktal_dekodiert(feld: &[u8]) -> Vec<u8> {
        let mut aus = Vec::with_capacity(feld.len());
        let mut rest = feld;
        while let Some((&erstes, danach)) = rest.split_first() {
            if let [b'\\', a @ b'0'..=b'3', b @ b'0'..=b'7', c @ b'0'..=b'7', hinter @ ..] = rest {
                aus.push(((a - b'0') << 6) | ((b - b'0') << 3) | (c - b'0'));
                rest = hinter;
            } else {
                aus.push(erstes);
                rest = danach;
            }
        }
        aus
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::linux::{finde_mount, oktal_dekodiert, sysfs_geraet, MountLage};
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    const MOUNTS: &str = "\
/dev/root / ext4 rw,noatime 0 0
proc /proc proc rw,nosuid 0 0
/dev/sda1 /daten ext4 rw,data=journal 0 0
/dev/sdb1 /daten/mit\\040leer\\134zeichen ext4 rw,data=ordered,nobarrier 0 0
tmpfs /daten/tmp tmpfs rw 0 0
/dev/sdc1 /xfs xfs rw,attr2 0 0
/dev/sdd1 /alt ext3 rw,data=writeback,barrier=1 0 0
kaputt
";

    fn lage(pfad: &str, ext4_optionen: Option<&[&str]>) -> MountLage {
        MountLage {
            mount: finde_mount(MOUNTS.as_bytes(), Path::new(pfad)),
            ext4_optionen: ext4_optionen.map(|o| o.iter().map(ToString::to_string).collect()),
            sysfs_geraet: None,
        }
    }

    #[test]
    fn data_journal_wird_erkannt() {
        assert_eq!(lage("/daten/ctx", None).ext4_data_journal(), Some(true));
        assert_eq!(lage("/alt/ctx", None).ext4_data_journal(), Some(false));
        assert_eq!(lage("/xfs/ctx", None).ext4_data_journal(), Some(false));
        assert_eq!(
            lage("/daten/tmp/ctx", None).ext4_data_journal(),
            Some(false)
        );
    }

    /// `/proc/mounts` ohne `data=` sagt nichts: Der Standard im Superblock kann `journal` sein.
    #[test]
    fn fehlende_angabe_ist_unbekannt_statt_unbedenklich() {
        assert_eq!(lage("/ctx", None).ext4_data_journal(), None);
        assert_eq!(MountLage::default().ext4_data_journal(), None);
        assert_eq!(MountLage::default().write_barriers(), None);
        assert_eq!(lage("/ctx", None).write_barriers(), None);
        let journal = lage("/ctx", Some(&["rw", "barrier", "data=journal"]));
        assert_eq!(journal.ext4_data_journal(), Some(true));
        assert_eq!(journal.write_barriers(), Some(true));
        let ordered = lage("/ctx", Some(&["rw", "nobarrier", "data=ordered"]));
        assert_eq!(ordered.ext4_data_journal(), Some(false));
        assert_eq!(ordered.write_barriers(), Some(false));
    }

    #[test]
    fn barrieren_aus_mountoptionen() {
        assert_eq!(lage("/xfs/a", None).write_barriers(), Some(true));
        assert_eq!(lage("/alt/a", None).write_barriers(), Some(true));
        assert_eq!(lage("/daten/tmp", None).write_barriers(), None);
        let leer = lage("/daten/mit leer\\zeichen/a", None);
        assert_eq!(leer.write_barriers(), Some(false));
    }

    #[test]
    fn laengster_passender_mountpunkt_gewinnt() {
        let punkt = |pfad: &str| {
            finde_mount(MOUNTS.as_bytes(), Path::new(pfad))
                .unwrap()
                .mount_point
        };
        assert_eq!(punkt("/daten"), Path::new("/daten"));
        assert_eq!(punkt("/daten/x/y"), Path::new("/daten"));
        // Nur ganze Pfadteile zählen.
        assert_eq!(punkt("/datenbank"), Path::new("/"));
        let leer = "/daten/mit leer\\zeichen";
        assert_eq!(punkt(&format!("{leer}/ctx")), Path::new(leer));
        assert_eq!(finde_mount(b"", Path::new("/daten")), None);
    }

    #[test]
    fn spaeterer_mount_verdeckt_frueheren() {
        let mounts = b"/dev/a /m ext4 rw,data=journal 0 0\n/dev/b /m xfs rw 0 0\n";
        assert_eq!(
            finde_mount(mounts, Path::new("/m/x")).unwrap().device,
            "/dev/b"
        );
    }

    #[test]
    fn oktalfolgen() {
        for (roh, erwartet) in [
            (
                &b"a\\040b\\011c\\012d\\134e\\043"[..],
                &b"a b\tc\nd\\e#"[..],
            ),
            (b"\\303\\244", "ä".as_bytes()),
            (b"\\377", b"\xff"),
            // Keine gültigen Folgen bleiben stehen.
            (b"\\400 \\08x \\04", b"\\400 \\08x \\04"),
            (b"\\", b"\\"),
            (b"", b""),
        ] {
            assert_eq!(oktal_dekodiert(roh), erwartet, "{roh:?}");
        }
    }

    #[test]
    fn pfad_ohne_utf8_bleibt_erhalten() {
        let mount = finde_mount(
            b"/dev/a /m\\377 ext4 rw 0 0\n",
            Path::new(std::ffi::OsStr::from_bytes(b"/m\xff/x")),
        )
        .unwrap();
        assert_eq!(mount.mount_point.as_os_str().as_bytes(), b"/m\xff");
    }

    #[test]
    #[cfg_attr(miri, ignore = "Dateisystemzugriff")]
    fn sysfs_verweis_wird_aufgeloest() {
        let dir = tempfile::tempdir().unwrap();
        let geraet = dir.path().join("sda1");
        std::fs::create_dir(&geraet).unwrap();
        std::os::unix::fs::symlink(&geraet, dir.path().join("8:1")).unwrap();
        let gefunden = sysfs_geraet(dir.path(), libc::makedev(8, 1)).unwrap();
        assert_eq!(gefunden.file_name(), geraet.file_name());
        assert_eq!(sysfs_geraet(dir.path(), libc::makedev(0, 43)), None);
    }

    /// Auf dem laufenden System findet sich immer ein Einhängepunkt über dem Testverzeichnis.
    #[test]
    #[cfg_attr(miri, ignore = "Dateisystemzugriff")]
    fn laufendes_system_liefert_einen_mount() {
        let dir = tempfile::tempdir().unwrap();
        let mount = MountLage::ermittle(dir.path()).mount.unwrap();
        assert!(dir
            .path()
            .canonicalize()
            .unwrap()
            .starts_with(&mount.mount_point));
        // Auch ein noch nicht angelegtes Verzeichnis lässt sich einordnen.
        let spaeter = MountLage::ermittle(&dir.path().join("neu/tief"));
        assert_eq!(spaeter.mount, Some(mount));
    }
}
