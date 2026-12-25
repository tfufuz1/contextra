// STAND: 2026-11-08T00:00:00Z
// ZWECK: Comprehensive integration tests for contextra-sys public API and invariants (SPEC §10.1 / INV-SYS-FSYNC-1).
// INVARIANTEN: Zero panic in test harness; verify cross-module contracts and invariants.

#![allow(unsafe_code)]
#![allow(clippy::expect_used)]
#![allow(clippy::unwrap_used)]
#![allow(clippy::indexing_slicing)]

use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use tempfile::tempdir;

use contextra_sys::{
    ensure_fd_limit, set_fd_limit, set_restrictive_file_acl, verify_file_acl_owner_only,
    write_all_durable, Error,
};

#[test]
fn test_durability_file_and_directory_lifecycle() {
    let dir = tempdir().expect("tempdir");
    let file_path = dir.path().join("durable_test.dat");

    {
        let mut file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&file_path)
            .expect("create file");

        let payload = b"contextra_durability_payload_test_data";
        write_all_durable(&mut file, payload).expect("write durable");
    }

    // Verify content written accurately
    {
        let mut file = File::open(&file_path).expect("open file");
        let mut buf = Vec::new();
        file.read_to_end(&mut buf).expect("read content");
        assert_eq!(buf, b"contextra_durability_payload_test_data");
    }

    // Test directory flush
    contextra_sys::sync_dir(dir.path()).expect("sync directory");
}

#[test]
fn test_file_acl_restriction_and_verification() {
    let dir = tempdir().expect("tempdir");
    let file_path = dir.path().join("secure_key.dat");

    {
        let mut file = File::create(&file_path).expect("create file");
        file.write_all(b"secret_key_bytes").expect("write secret");
    }

    // Set ACL (0600 on Unix, DACL on Win32)
    set_restrictive_file_acl(&file_path).expect("set restrictive acl");

    // Verify ownership and restrictive permissions
    let verify_res = verify_file_acl_owner_only(&file_path);
    assert!(
        verify_res.is_ok(),
        "ACL verification must succeed: {:?}",
        verify_res
    );
}

#[test]
fn test_posix_resource_limits() {
    let ok = ensure_fd_limit(256);
    let _ = ok;

    let res = set_fd_limit(512);
    let _ = res;
}

#[test]
fn test_typed_error_conversions() {
    // `EIO`; als Zahl, weil `libc` nur unter Unix eine Abhängigkeit ist.
    let sync_err = Error::SyncFailed(5);
    let io_err: std::io::Error = sync_err.into();
    assert_eq!(io_err.raw_os_error(), Some(5));
}

/// F1.3: tmpfs wird über `statfs` erkannt, nicht über Pfadmuster (rot vor der Umsetzung).
#[cfg(target_os = "linux")]
#[test]
fn fsclass_tmpfs_wird_ueber_statfs_erkannt() {
    use contextra_sys::{classify_filesystem, SysFsClass};
    let shm = std::path::Path::new("/dev/shm");
    if !shm.is_dir() {
        return; // kein tmpfs-Mount auf diesem Host
    }
    // Pfad ohne "tmp"/"shm"-Muster im Namen: nur die Kernel-Auskunft kann ihn einordnen.
    assert_eq!(
        classify_filesystem(&shm.join("nicht_vorhanden/x")),
        SysFsClass::Tmpfs
    );
}

/// Cloud-Sync-Muster bleibt zweite Stufe: Ordner auf lokalem Dateisystem wird `CloudSync`.
#[test]
fn fsclass_cloud_muster_ist_zweite_stufe() {
    use contextra_sys::{classify_filesystem, SysFsClass};
    let cwd = std::env::current_dir().expect("Arbeitsverzeichnis lesbar");
    let dir = tempfile::tempdir_in(cwd).expect("Testverzeichnis anlegbar");
    let p = dir.path().join("Dropbox").join("daten");
    let erwartet = match classify_filesystem(dir.path()) {
        os @ (SysFsClass::Network
        | SysFsClass::Fuse
        | SysFsClass::FatExfat
        | SysFsClass::VirtioFs) => os,
        _ => SysFsClass::CloudSync,
    };
    assert_eq!(classify_filesystem(&p), erwartet);
}
