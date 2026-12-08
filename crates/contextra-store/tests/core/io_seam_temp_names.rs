//! WP-G1b (`R-4`, `DEC-26`, `S-06`): einheitliches Temp-Schema `.{ziel}.{pid}.{counter}.tmp`,
//! streamendes `copy_durable` und Bereinigung von Temp-Resten (neues und altes Schema).

use contextra_ports::Vfs;
use contextra_store::io_seam::{is_legacy_temp_name, temp_path_for, StoreIo, COPY_CHUNK_BYTES};
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_store::RealFs;
use contextra_testkit::fault_vfs::{FaultConfig, FaultVfs};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tempfile::TempDir;

/// Prüft das Schema `.{ziel}.{pid}.{counter}.tmp` und liefert den Zähler.
fn parse_temp_name(tmp: &Path, target: &Path) -> u64 {
    assert_eq!(
        tmp.parent(),
        target.parent(),
        "Temp-Datei muss im Zielverzeichnis liegen"
    );
    let name = tmp.file_name().unwrap().to_str().unwrap();
    let target_name = target.file_name().unwrap().to_str().unwrap();
    let rest = name
        .strip_prefix(&format!(".{target_name}."))
        .unwrap_or_else(|| panic!("Präfix `.{{ziel}}.` fehlt: {name}"));
    let rest = rest
        .strip_suffix(".tmp")
        .unwrap_or_else(|| panic!("Suffix `.tmp` fehlt: {name}"));
    let (pid, counter) = rest.split_once('.').expect("pid.counter");
    assert_eq!(pid.parse::<u32>().unwrap(), std::process::id());
    counter.parse::<u64>().expect("numerischer Zähler")
}

/// Alle Einträge eines echten Verzeichnisses (sortiert).
fn real_dir_names(dir: &Path) -> Vec<String> {
    RealFs.list_dir(dir).unwrap()
}

#[test]
fn temp_path_for_uses_hidden_pid_counter_tmp_schema() {
    let target = PathBuf::from("/data/db/MANIFEST");
    let a = temp_path_for(&target);
    let b = temp_path_for(&target);
    let ca = parse_temp_name(&a, &target);
    let cb = parse_temp_name(&b, &target);
    assert_ne!(a, b, "jeder Aufruf liefert einen eindeutigen Temp-Pfad");
    assert!(cb > ca, "Zähler ist prozessweit monoton");

    // Relativer Pfad ohne Elternteil: Temp landet im aktuellen Verzeichnis.
    let rel = temp_path_for(Path::new("SALT"));
    assert_eq!(rel.parent(), Some(Path::new(".")));
    assert!(rel
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .starts_with(".SALT."));
}

#[test]
fn legacy_temp_names_are_recognised_but_data_files_are_not() {
    for legacy in [
        "MANIFEST.tmp.1234.7",
        "wal-0001.log.uuid.tmp.99999.12345",
        ".wal_integrity_key.tmp.42.1",
        "sst-000001.sst.tmp.4711",
    ] {
        assert!(
            is_legacy_temp_name(legacy),
            "{legacy} muss als Alt-Temp gelten"
        );
    }
    for keep in [
        "MANIFEST",
        "wal-0001.log",
        "sst-000001.sst",
        "notes.tmp.backup",
        "x.tmp.12.ab",
        "x.tmp.",
        "x.tmp.1.2.3",
    ] {
        assert!(
            !is_legacy_temp_name(keep),
            "{keep} darf nicht entfernt werden"
        );
    }
}

#[test]
fn real_fs_write_atomic_leaves_no_temp_file() {
    let dir = TempDir::new().unwrap();
    let target = dir.path().join("MANIFEST");
    RealFs.write_atomic(&target, b"v1").unwrap();
    RealFs.write_atomic(&target, b"v2-longer").unwrap();
    assert_eq!(std::fs::read(&target).unwrap(), b"v2-longer");
    assert_eq!(real_dir_names(dir.path()), vec!["MANIFEST".to_string()]);
}

#[test]
fn real_fs_write_atomic_failure_before_rename_cleans_temp() {
    let dir = TempDir::new().unwrap();
    // Ziel ist ein nicht-leeres Verzeichnis ⇒ `rename(tmp, ziel)` scheitert nach `sync_all`.
    let target = dir.path().join("occupied");
    std::fs::create_dir(&target).unwrap();
    std::fs::write(target.join("child"), b"x").unwrap();

    let err = RealFs.write_atomic(&target, b"payload");
    assert!(
        err.is_err(),
        "rename auf belegtes Verzeichnis muss fehlschlagen"
    );
    assert_eq!(
        real_dir_names(dir.path()),
        vec!["occupied".to_string()],
        "kein unbereinigtes `.tmp` nach Fehler vor/bei rename"
    );
}

fn pattern(len: usize) -> Vec<u8> {
    (0..len).map(|i| (i % 251) as u8).collect()
}

#[tokio::test]
async fn copy_durable_streams_large_file_on_real_fs() {
    let dir = TempDir::new().unwrap();
    let from = dir.path().join("wal-0001.log");
    let to = dir.path().join("wal-0001.log.bak");
    // > 3 Blöcke und kein Vielfaches der Blockgröße.
    let data = pattern(3 * COPY_CHUNK_BYTES + 1234);
    std::fs::write(&from, &data).unwrap();

    let copied = contextra_store::StoreEnv::system()
        .io
        .copy_durable(&from, &to)
        .await
        .unwrap();
    assert_eq!(copied, data.len() as u64);
    assert_eq!(std::fs::read(&to).unwrap(), data);
    assert_eq!(
        real_dir_names(dir.path()),
        vec!["wal-0001.log".to_string(), "wal-0001.log.bak".to_string()]
    );
}

#[tokio::test]
async fn copy_durable_on_fault_vfs_copies_exact_bytes() {
    let vfs = FaultVfs::new();
    let dir = PathBuf::from("/db");
    let from = dir.join("src");
    let to = dir.join("dst");
    let data = pattern(2 * COPY_CHUNK_BYTES + 17);
    vfs.write_atomic(&from, &data).unwrap();

    let io = StoreIo::new(Arc::new(vfs.clone()));
    assert_eq!(
        io.copy_durable(&from, &to).await.unwrap(),
        data.len() as u64
    );
    assert_eq!(vfs.read(&to).unwrap(), data);
    assert_eq!(
        vfs.list_dir(&dir).unwrap(),
        vec!["dst".to_string(), "src".to_string()]
    );
}

/// Fault zwischen `write_all` und `rename`: `fsync` der Temp-Datei scheitert.
/// Erwartung: Fehler propagiert, Ziel unverändert, keine Temp-Datei übrig.
#[tokio::test]
async fn copy_durable_fsync_fault_before_rename_keeps_target_and_cleans_temp() {
    let vfs = FaultVfs::new();
    let dir = PathBuf::from("/db");
    let from = dir.join("wal");
    let to = dir.join("wal.bak");
    vfs.write_atomic(&from, &pattern(COPY_CHUNK_BYTES + 5))
        .unwrap();
    vfs.write_atomic(&to, b"previous-backup").unwrap();
    vfs.reset_counters();
    vfs.set_config(FaultConfig {
        fail_syncs_after: Some(0),
        ..Default::default()
    });

    let io = StoreIo::new(Arc::new(vfs.clone()));
    assert!(
        io.copy_durable(&from, &to).await.is_err(),
        "fsync-Fehler muss propagieren"
    );

    vfs.set_config(FaultConfig::default());
    assert_eq!(
        vfs.read(&to).unwrap(),
        b"previous-backup",
        "Ziel bleibt unverändert"
    );
    assert_eq!(
        vfs.list_dir(&dir).unwrap(),
        vec!["wal".to_string(), "wal.bak".to_string()],
        "Temp-Datei wird vor dem rename bereinigt"
    );
}

/// Schreibfehler mitten in der Kopie (2. Block): Ziel unverändert; falls die Bereinigung selbst
/// am gestörten Medium scheitert, trägt der Rest das `.tmp`-Schema und wird von der Recovery entfernt.
#[tokio::test]
async fn copy_durable_mid_copy_write_fault_never_touches_target() {
    let vfs = FaultVfs::new();
    let dir = PathBuf::from("/db");
    let from = dir.join("wal");
    let to = dir.join("wal.bak");
    vfs.write_atomic(&from, &pattern(3 * COPY_CHUNK_BYTES))
        .unwrap();
    vfs.write_atomic(&to, b"previous-backup").unwrap();
    vfs.reset_counters();
    vfs.set_config(FaultConfig {
        fail_writes_after: Some(1),
        ..Default::default()
    });

    let io = StoreIo::new(Arc::new(vfs.clone()));
    assert!(io.copy_durable(&from, &to).await.is_err());

    vfs.set_config(FaultConfig::default());
    assert_eq!(vfs.read(&to).unwrap(), b"previous-backup");
    for name in vfs.list_dir(&dir).unwrap() {
        assert!(
            name == "wal"
                || name == "wal.bak"
                || (name.starts_with(".wal.bak.") && name.ends_with(".tmp")),
            "unerwarteter Rest: {name}"
        );
    }
}

#[tokio::test]
async fn copy_durable_missing_source_creates_nothing() {
    let vfs = FaultVfs::new();
    let io = StoreIo::new(Arc::new(vfs.clone()));
    let dir = PathBuf::from("/db");
    assert!(io
        .copy_durable(&dir.join("missing"), &dir.join("dst"))
        .await
        .is_err());
    assert!(vfs.list_dir(&dir).unwrap().is_empty());
}

#[tokio::test]
async fn recovery_removes_new_and_legacy_temp_leftovers() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().to_path_buf();
    {
        let storage = LsmStorage::new(LsmConfig {
            path: path.clone(),
            ..Default::default()
        })
        .await
        .unwrap();
        storage.close().await.unwrap();
    }

    let new_scheme = temp_path_for(&path.join("MANIFEST"));
    let legacy = path.join("MANIFEST.tmp.4242.7");
    let keep = path.join("notes.tmp.backup");
    std::fs::write(&new_scheme, b"torn").unwrap();
    std::fs::write(&legacy, b"torn").unwrap();
    std::fs::write(&keep, b"user data").unwrap();

    let storage = LsmStorage::new(LsmConfig {
        path: path.clone(),
        ..Default::default()
    })
    .await
    .unwrap();
    storage.close().await.unwrap();

    assert!(!new_scheme.exists(), "Rest im neuen Schema wird entfernt");
    assert!(!legacy.exists(), "Rest im Alt-Schema wird entfernt");
    assert!(keep.exists(), "Nicht-Temp-Dateien bleiben erhalten");
}
