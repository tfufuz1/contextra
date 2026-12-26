//! Treue der Attrappen: Dieselben Suiten und dasselbe Skript laufen gegen das echte
//! Dateisystem (`std::fs`), `FaultVfs` und `CrashVfs`. Abweichungen sind Befunde.
#![cfg(target_os = "linux")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::disallowed_methods
)]

use contextra_ports::{Vfs, VfsFile, VfsOpenOptions};
use contextra_testkit::conformance::{run_vfs_file_suite, run_vfs_suite};
use contextra_testkit::crash_vfs::{CrashSeed, CrashVfs};
use contextra_testkit::FaultVfs;
use contextra_types::{ContextraError, Result};
use std::fs;
use std::io::{self, ErrorKind};
use std::os::unix::fs::{FileExt, MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};

/// Dünner Adapter auf `std::fs` unter einer Wurzel; Fehlerabbildung wie `RealFs` im Store.
struct StdVfs(PathBuf);

fn nf(e: io::Error) -> ContextraError {
    if e.kind() == ErrorKind::NotFound {
        ContextraError::NotFound(e.to_string().into())
    } else {
        ContextraError::Io(e)
    }
}

impl StdVfs {
    fn at(&self, path: &Path) -> PathBuf {
        self.0.join(path)
    }
}

struct StdFile(fs::File);

impl VfsFile for StdFile {
    fn read_at(&self, buf: &mut [u8], offset: u64) -> io::Result<usize> {
        self.0.read_at(buf, offset)
    }
    fn write_at(&self, buf: &[u8], offset: u64) -> io::Result<usize> {
        self.0.write_at(buf, offset)
    }
    fn set_len(&self, len: u64) -> io::Result<()> {
        self.0.set_len(len)
    }
    fn len(&self) -> io::Result<u64> {
        self.0.metadata().map(|m| m.len())
    }
    fn sync_data(&self) -> io::Result<()> {
        self.0.sync_data()
    }
    fn sync_all(&self) -> io::Result<()> {
        self.0.sync_all()
    }
}

impl Vfs for StdVfs {
    fn open(&self, path: &Path, o: &VfsOpenOptions) -> Result<Box<dyn VfsFile>> {
        let file = fs::OpenOptions::new()
            .read(o.read)
            .write(o.write)
            .create(o.create)
            .create_new(o.create_new)
            .truncate(o.truncate)
            .append(o.append)
            .open(self.at(path))
            .map_err(ContextraError::Io)?;
        Ok(Box::new(StdFile(file)))
    }
    fn read(&self, path: &Path) -> Result<Vec<u8>> {
        fs::read(self.at(path)).map_err(nf)
    }
    fn write_atomic(&self, path: &Path, data: &[u8]) -> Result<()> {
        let tmp = self.at(path).with_extension("tmp-treue");
        fs::write(&tmp, data).map_err(ContextraError::Io)?;
        fs::rename(tmp, self.at(path)).map_err(ContextraError::Io)
    }
    fn create_dir_all(&self, path: &Path) -> Result<()> {
        fs::create_dir_all(self.at(path)).map_err(ContextraError::Io)
    }
    fn remove_file(&self, path: &Path) -> Result<()> {
        fs::remove_file(self.at(path)).map_err(nf)
    }
    fn rename(&self, from: &Path, to: &Path) -> Result<()> {
        fs::rename(self.at(from), self.at(to)).map_err(ContextraError::Io)
    }
    fn exists(&self, path: &Path) -> Result<bool> {
        self.at(path).try_exists().map_err(ContextraError::Io)
    }
    fn len(&self, path: &Path) -> Result<u64> {
        fs::metadata(self.at(path)).map(|m| m.len()).map_err(nf)
    }
    fn link_count(&self, path: &Path) -> Result<Option<u64>> {
        fs::metadata(self.at(path))
            .map(|m| Some(m.nlink()))
            .map_err(ContextraError::Io)
    }
    fn set_readonly(&self, path: &Path) -> Result<()> {
        let mut perms = fs::metadata(self.at(path)).map_err(nf)?.permissions();
        perms.set_mode(perms.mode() & !0o222);
        fs::set_permissions(self.at(path), perms).map_err(ContextraError::Io)
    }
    fn list_dir(&self, path: &Path) -> Result<Vec<String>> {
        let mut names = Vec::new();
        for entry in fs::read_dir(self.at(path)).map_err(ContextraError::Io)? {
            let entry = entry.map_err(ContextraError::Io)?;
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
        names.sort();
        Ok(names)
    }
    fn sync_dir(&self, path: &Path) -> Result<()> {
        fs::File::open(self.at(path))
            .and_then(|d| d.sync_all())
            .map_err(nf)
    }
}

/// Ergebnis ohne implementierungsabhängige Texte: nur Fehlerart oder Wert.
fn shape<T: std::fmt::Debug>(r: Result<T>) -> String {
    match r {
        Ok(v) => format!("ok {v:?}"),
        Err(ContextraError::NotFound(_)) => "NotFound".to_string(),
        Err(ContextraError::Io(e)) => format!("Io {:?}", e.kind()),
        Err(other) => format!("other {other}"),
    }
}

fn io_shape<T: std::fmt::Debug>(r: io::Result<T>) -> String {
    shape(r.map_err(ContextraError::Io))
}

fn script(v: &dyn Vfs) -> Vec<(&'static str, String)> {
    let dir = Path::new("t");
    let f = Path::new("t/f");
    let missing = Path::new("t/missing");
    let rw = VfsOpenOptions {
        read: true,
        write: true,
        create: true,
        ..Default::default()
    };
    v.create_dir_all(Path::new("t/sub")).unwrap();
    let file = v.open(f, &rw).unwrap();
    file.write_at(b"abc", 0).unwrap();

    let mut out = Vec::new();
    let mut buf = [0u8; 4];
    out.push(("read past end", io_shape(file.read_at(&mut buf, 9))));
    out.push(("grow", io_shape(file.set_len(5))));
    out.push(("grown content", shape(v.read(f))));
    out.push(("len", shape(v.len(f))));
    out.push(("len missing", shape(v.len(missing))));
    out.push(("read missing", shape(v.read(missing))));
    out.push(("remove missing", shape(v.remove_file(missing))));
    out.push(("rename missing", shape(v.rename(missing, f))));
    let no_write = VfsOpenOptions {
        read: true,
        create: true,
        ..Default::default()
    };
    out.push((
        "create without write",
        shape(v.open(missing, &no_write).map(drop)),
    ));
    out.push(("exists dir", shape(v.exists(dir))));
    out.push(("list", shape(v.list_dir(dir))));
    out.push(("links", shape(v.link_count(f))));
    out.push(("links missing", shape(v.link_count(missing))));
    out.push(("readonly missing", shape(v.set_readonly(missing))));
    out
}

#[test]
fn suiten_bestehen_auf_echtem_dateisystem_und_attrappen() {
    let tmp = tempfile::tempdir().unwrap();
    let real = StdVfs(tmp.path().to_path_buf());
    run_vfs_suite(&real).unwrap();
    run_vfs_file_suite(&real).unwrap();

    let fault = FaultVfs::new();
    run_vfs_suite(&fault).unwrap();
    run_vfs_file_suite(&fault).unwrap();

    let crash = CrashVfs::new(CrashSeed(1));
    run_vfs_suite(&crash).unwrap();
    run_vfs_file_suite(&crash).unwrap();
}

#[test]
fn skript_liefert_ueberall_dasselbe() {
    let tmp = tempfile::tempdir().unwrap();
    let real = script(&StdVfs(tmp.path().to_path_buf()));
    assert_eq!(script(&FaultVfs::new()), real, "FaultVfs");
    assert_eq!(script(&CrashVfs::new(CrashSeed(1))), real, "CrashVfs");
}

/// Schreibschutz: Neuöffnen zum Schreiben scheitert, das alte Handle schreibt weiter. `root`
/// darf trotzdem öffnen; dann ist der Vergleich mit dem echten System nicht möglich.
#[test]
fn schreibschutz_wie_auf_echtem_dateisystem() {
    let tmp = tempfile::tempdir().unwrap();
    let real = StdVfs(tmp.path().to_path_buf());
    let fault = FaultVfs::new();
    let crash = CrashVfs::new(CrashSeed(1));
    let f = Path::new("f");
    let write = VfsOpenOptions {
        write: true,
        ..Default::default()
    };
    let as_seen = |v: &dyn Vfs| {
        v.write_atomic(f, b"sealed").unwrap();
        let old = v.open(f, &write).unwrap();
        v.set_readonly(f).unwrap();
        (
            shape(v.open(f, &write).map(drop)),
            io_shape(old.write_at(b"S", 0)),
        )
    };
    let expected = ("Io PermissionDenied".to_string(), "ok 1".to_string());
    assert_eq!(as_seen(&fault), expected, "FaultVfs");
    assert_eq!(as_seen(&crash), expected, "CrashVfs");
    let on_disk = as_seen(&real);
    if on_disk.0 != "ok ()" {
        assert_eq!(on_disk, expected, "std::fs");
    }
}
