//! Selbsttests des Canary-Scanners.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use contextra_testkit::canary::*;
use std::fs;

#[test]
fn needles_are_deterministic_and_distinct() {
    let a = Canary::from_seed(1, 0x0102_0304_0506_0708);
    assert_eq!(a, Canary::from_seed(1, 0x0102_0304_0506_0708));
    assert_ne!(a.value_needle, Canary::from_seed(2, 1).value_needle);
    assert_eq!(a.value_needle.len(), VALUE_NEEDLE_LEN);
    assert_eq!(a.doc_id_needles[0], [8, 7, 6, 5, 4, 3, 2, 1]);
    assert_eq!(a.doc_id_needles[1], [1, 2, 3, 4, 5, 6, 7, 8]);
    assert_eq!(a.doc_id_needles[2], b"72623859790382856");
    assert_eq!(a.doc_id_needles[3], b"0102030405060708");
}

#[test]
fn finds_content_across_chunk_boundaries_once_and_in_names() {
    let dir = tempfile::tempdir().unwrap();
    let c = Canary::from_seed(3, 77_777_777);
    let n = c.value_needle.as_slice();
    fs::create_dir(dir.path().join("sub")).unwrap();
    let offsets = [0usize, 65_536 - 20, 65_536, 200_000 - n.len()];
    let mut data = vec![0u8; 200_000];
    for o in [offsets[0], offsets[1], offsets[3]] {
        data[o..o + n.len()].copy_from_slice(n);
    }
    fs::write(dir.path().join("sub/blob.bin"), &data).unwrap();
    let hits = scan_tree(dir.path(), &[n], ScanOpts::default()).unwrap();
    let got: Vec<u64> = hits.iter().filter_map(|h| h.offset).collect();
    assert_eq!(got, [0, 65_516, 199_952]);

    // Kurze Nadel neben langer: Treffer im Übertrag darf nicht doppelt zählen.
    let mut data = vec![0u8; 70_000];
    data[65_530..65_533].copy_from_slice(b"zzq");
    fs::write(dir.path().join("sub/blob.bin"), &data).unwrap();
    let hits = scan_tree(dir.path(), &[n, b"zzq"], ScanOpts::default()).unwrap();
    assert_eq!(hits.len(), 1);

    let named = dir
        .path()
        .join(String::from_utf8(c.key_needle.clone()).unwrap());
    fs::write(&named, b"").unwrap();
    let hits = scan_tree(dir.path(), &[&c.key_needle], ScanOpts::default()).unwrap();
    assert_eq!((hits.len(), hits[0].offset), (1, None));
    let excluded = ScanOpts {
        exclude: vec![named],
        ..Default::default()
    };
    assert!(scan_tree(dir.path(), &[&c.key_needle], excluded)
        .unwrap()
        .is_empty());
}

#[test]
fn scan_is_fail_closed() {
    let dir = tempfile::tempdir().unwrap();
    assert!(scan_tree(&dir.path().join("missing"), &[b"x"], ScanOpts::default()).is_err());
    assert!(scan_tree(dir.path(), &[], ScanOpts::default()).is_err());
    assert!(scan_tree(dir.path(), &[b""], ScanOpts::default()).is_err());
}

#[test]
fn canary_scan_finds_json_escaped_bytes_and_classifies_sealed_wals() {
    let dir = tempfile::tempdir().unwrap();
    let canary = Canary {
        value_needle: b"alpha\nbeta".to_vec(),
        key_needle: b"secret-key".to_vec(),
        doc_id_needles: vec![b"unused".to_vec()],
    };
    let wal = dir.path().join("wal-1.wal.sealed.42");
    fs::write(&wal, br#"{"value":"alpha\nbeta"}"#).unwrap();

    let hits = canary_scan(dir.path(), &canary).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].path, wal);
    assert_eq!(hits[0].offset, Some(10));
    assert_eq!(hits[0].kind, FileKind::SealedWal);
}

/// `B-769`: Leere Dateien werden nicht geöffnet (Modus 0 steht für die Sperre unter Windows);
/// mit Inhalt bleibt eine nicht lesbare Datei ein Fehler.
#[cfg(unix)]
#[test]
#[cfg_attr(miri, ignore = "requires OS permissions")]
fn unreadable_file_passes_only_when_empty() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let lock = dir.path().join(".dirlock");
    let mode = |m| std::fs::set_permissions(&lock, std::fs::Permissions::from_mode(m)).unwrap();
    std::fs::write(&lock, b"").unwrap();
    mode(0);
    let hits = contextra_testkit::canary::scan_tree(dir.path(), &[b"needle"], Default::default());
    assert!(hits.unwrap().is_empty());
    mode(0o600);
    std::fs::write(&lock, b"needle").unwrap();
    mode(0);
    // Wer trotz Modus 0 lesen darf (root), kann den Fall nicht nachstellen.
    if std::fs::File::open(&lock).is_err() {
        contextra_testkit::canary::scan_tree(dir.path(), &[b"needle"], Default::default())
            .unwrap_err();
    }
}

#[test]
fn classify_ordnet_jede_dateiart_zu() {
    for (path, kind) in [
        ("quarantine/000001.sst", FileKind::Quarantine),
        ("MANIFEST", FileKind::Manifest),
        ("MANIFEST.old", FileKind::Manifest),
        (".MANIFEST.1.2.tmp", FileKind::Manifest),
        ("000001.sst", FileKind::Sst),
        ("000001.sst.tmp", FileKind::Sst),
        ("a.wal.sealed.3", FileKind::SealedWal),
        ("a.wal.sealed", FileKind::SealedWal),
        ("a.wal", FileKind::Wal),
        ("wal-0001.log", FileKind::Wal),
        ("pending-delete.list", FileKind::PendingDelete),
        ("erasure.journal", FileKind::Journal),
        ("x.tmp", FileKind::Temp),
        (".tmpAbc", FileKind::Temp),
        ("keys/subjects.kdb", FileKind::Other),
    ] {
        assert_eq!(classify(std::path::Path::new(path)), kind, "{path}");
    }
}
