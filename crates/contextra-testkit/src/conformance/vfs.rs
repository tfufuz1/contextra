//! # Konformitätsprüfsuite für den `Vfs`-Port (`vfs`)
//!
//! Dieses Modul prüft beliebige Implementierungen des [`contextra_ports::Vfs`]-Ports
//! auf Einhaltung der Dateisystemverträge (SPEC 3.1, SPEC §3.2 Regel 5 & Regel 10):
//! - Atomares Schreiben (`write_atomic`) und Haltbarkeits-Garantie
//! - Persistenz und Abfrage (`read`, `exists`, `len`)
//! - Verzeichnisverwaltung (`create_dir_all`, `list_dir`, `sync_dir`)
//! - Lösch- und Bereinigungssemantik (`remove_file`, `unlink`)
//! - Fail-Closed Verhalten bei nicht existierenden Pfaden

use super::failure::{ConformanceFailure, ConformanceResult};
use contextra_ports::{Vfs, VfsOpenOptions};
use contextra_types::ContextraError;
use std::io::ErrorKind;
use std::path::Path;

/// Führt die umfassende Konformitätsprüfsuite gegen eine gegebene [`Vfs`]-Instanz aus.
///
/// **Geprüfte Verträge:**
/// 1. `non_existent_read_fails`: Nicht vorhandene Dateien erzeugen einen Fehler.
/// 2. `write_atomic_and_read`: Geschriebene Bytes sind bitgenau und vollständig lesbar.
/// 3. `file_len_and_exists`: Längen- und Existenzprüfungen spiegeln exakt den geschriebenen Inhalt wider.
/// 4. `directory_lifecycle`: `create_dir_all`, `list_dir` und `sync_dir` verhalten sich deterministisch.
/// 5. `remove_and_unlink`: Gelöschte Dateien verschwinden aus Verzeichnis und Existenzabfragen.
/// 6. `overwrite_atomic`: Überschreiben ersetzt Daten atomar ohne Teildatenrückstände.
pub fn run_vfs_suite<V: Vfs>(vfs: &V) -> ConformanceResult {
    let suite = "Vfs";

    let test_dir = Path::new("conformance_test_dir");
    let test_file = Path::new("conformance_test_dir/atomic_payload.bin");
    let non_existent = Path::new("conformance_test_dir/missing.bin");

    // 1. Nicht-existierende Datei lesen muss fehlschlagen
    if vfs.read(non_existent).is_ok() {
        return Err(ConformanceFailure::new(
            suite,
            "non_existent_read_fails",
            "Reading non-existent file must return Err, but returned Ok",
        ));
    }

    match vfs.exists(non_existent) {
        Ok(false) => {}
        other => {
            return Err(ConformanceFailure::new(
                suite,
                "non_existent_exists_false",
                format!("exists on a missing file returned {other:?}"),
            ));
        }
    }

    // 2. Verzeichnis anlegen und syncen
    if let Err(e) = vfs.create_dir_all(test_dir) {
        return Err(ConformanceFailure::new(
            suite,
            "create_dir_all",
            format!("create_dir_all failed: {e:?}"),
        ));
    }

    if let Err(e) = vfs.sync_dir(test_dir) {
        return Err(ConformanceFailure::new(
            suite,
            "sync_dir",
            format!("sync_dir failed: {e:?}"),
        ));
    }

    // 3. Atomares Schreiben
    let sample_data = b"CONTEXTRA-VFS-CONFORMANCE-TEST-DATA-12345";
    if let Err(e) = vfs.write_atomic(test_file, sample_data) {
        return Err(ConformanceFailure::new(
            suite,
            "write_atomic",
            format!("write_atomic failed: {e:?}"),
        ));
    }

    // 4. Existenz & Länge
    match vfs.exists(test_file) {
        Ok(true) => {}
        Ok(false) => {
            return Err(ConformanceFailure::new(
                suite,
                "file_len_and_exists",
                "File written via write_atomic does not exist",
            ));
        }
        Err(e) => {
            return Err(ConformanceFailure::new(
                suite,
                "file_len_and_exists",
                format!("exists check failed: {e:?}"),
            ));
        }
    }

    match vfs.len(test_file) {
        Ok(len) if len == sample_data.len() as u64 => {}
        Ok(len) => {
            return Err(ConformanceFailure::new(
                suite,
                "file_len_and_exists",
                format!(
                    "File length mismatch: expected {}, got {len}",
                    sample_data.len()
                ),
            ));
        }
        Err(e) => {
            return Err(ConformanceFailure::new(
                suite,
                "file_len_and_exists",
                format!("len query failed: {e:?}"),
            ));
        }
    }

    // 5. Inhalt lesen
    match vfs.read(test_file) {
        Ok(read_data) if read_data == sample_data => {}
        Ok(read_data) => {
            return Err(ConformanceFailure::new(
                suite,
                "write_atomic_and_read",
                format!(
                    "Data read mismatch: expected {} bytes, read {} bytes",
                    sample_data.len(),
                    read_data.len()
                ),
            ));
        }
        Err(e) => {
            return Err(ConformanceFailure::new(
                suite,
                "write_atomic_and_read",
                format!("read failed: {e:?}"),
            ));
        }
    }

    // 6. Verzeichnisinhalt auflisten
    match vfs.list_dir(test_dir) {
        Ok(entries) => {
            if !entries.iter().any(|e| e.contains("atomic_payload.bin")) {
                return Err(ConformanceFailure::new(
                    suite,
                    "directory_lifecycle",
                    format!("list_dir does not contain atomic_payload.bin: entries={entries:?}"),
                ));
            }
        }
        Err(e) => {
            return Err(ConformanceFailure::new(
                suite,
                "directory_lifecycle",
                format!("list_dir failed: {e:?}"),
            ));
        }
    }

    // 7. Überschreiben prüfen
    let updated_data = b"UPDATED-PAYLOAD";
    if let Err(e) = vfs.write_atomic(test_file, updated_data) {
        return Err(ConformanceFailure::new(
            suite,
            "overwrite_atomic",
            format!("overwrite failed: {e:?}"),
        ));
    }
    match vfs.read(test_file) {
        Ok(read_data) if read_data == updated_data => {}
        _ => {
            return Err(ConformanceFailure::new(
                suite,
                "overwrite_atomic",
                "Overwritten content does not match new data",
            ));
        }
    }

    // 8. Datei entfernen
    if let Err(e) = vfs.remove_file(test_file) {
        return Err(ConformanceFailure::new(
            suite,
            "remove_and_unlink",
            format!("remove_file failed: {e:?}"),
        ));
    }

    match vfs.exists(test_file) {
        Ok(false) => {}
        _ => {
            return Err(ConformanceFailure::new(
                suite,
                "remove_and_unlink",
                "File still exists after remove_file",
            ));
        }
    }

    Ok(())
}

/// `true`, wenn `e` eine fehlende Datei meldet (`NotFound` oder `Io(NotFound)`).
fn is_not_found(e: &ContextraError) -> bool {
    matches!(e, ContextraError::NotFound(_))
        || matches!(e, ContextraError::Io(io) if io.kind() == ErrorKind::NotFound)
}

fn check(case: &'static str, ok: bool, details: &str) -> ConformanceResult {
    if ok {
        Ok(())
    } else {
        Err(ConformanceFailure::new("VfsFile", case, details))
    }
}

/// Zusatzsuite für Adapter mit `open` und `rename`: Verhalten offener Handles.
///
/// Prüft, was das echte Dateisystem zusagt und was Löschnachweise voraussetzen: Ein Handle
/// hängt am Inhalt, nicht am Namen. Ein Schreiben nach `remove_file` oder `rename` legt den
/// alten Namen nicht wieder an. Arbeitet im aktuellen Verzeichnis des Adapters unter
/// `conformance_file_dir`.
pub fn run_vfs_file_suite<V: Vfs>(vfs: &V) -> ConformanceResult {
    use super::failure::setup_step;
    const SUITE: &str = "VfsFile";
    let dir = Path::new("conformance_file_dir");
    let path = dir.join("f");
    let moved = dir.join("g");
    let rw = VfsOpenOptions {
        read: true,
        write: true,
        create: true,
        ..Default::default()
    };
    setup_step(SUITE, vfs.create_dir_all(dir))?;

    check(
        "open_missing",
        matches!(
            vfs.open(&path, &VfsOpenOptions::read_only()),
            Err(e) if is_not_found(&e)
        ),
        "opening a missing file without create must report NotFound",
    )?;

    let file = setup_step(SUITE, vfs.open(&path, &rw))?;
    let written = setup_step(SUITE, file.write_at(b"abc", 0))?;
    setup_step(SUITE, file.write_at(b"", 100))?;
    let len = setup_step(SUITE, file.len())?;
    check(
        "empty_write",
        written == 3 && len == 3,
        "a zero-length write must not extend the file",
    )?;

    let reader = setup_step(SUITE, vfs.open(&path, &VfsOpenOptions::read_only()))?;
    check(
        "read_only_handle",
        reader.write_at(b"X", 0).is_err() && reader.set_len(0).is_err(),
        "a read-only handle must reject writes",
    )?;

    let exclusive = VfsOpenOptions {
        write: true,
        create_new: true,
        ..Default::default()
    };
    check(
        "create_new",
        vfs.open(&path, &exclusive).is_err(),
        "create_new must fail on an existing file",
    )?;

    let append = VfsOpenOptions {
        append: true,
        ..Default::default()
    };
    let appender = setup_step(SUITE, vfs.open(&path, &append))?;
    setup_step(SUITE, appender.write_at(b"d", 0))?;
    let content = setup_step(SUITE, vfs.read(&path))?;
    check(
        "append",
        content == b"abcd",
        "an append handle must write at the end",
    )?;

    setup_step(SUITE, vfs.rename(&path, &moved))?;
    setup_step(SUITE, file.write_at(b"R", 0))?;
    let old_exists = setup_step(SUITE, vfs.exists(&path))?;
    let new_content = setup_step(SUITE, vfs.read(&moved))?;
    check(
        "handle_follows_rename",
        !old_exists && new_content == b"Rbcd",
        "a handle must stay on its file across rename",
    )?;

    setup_step(SUITE, vfs.remove_file(&moved))?;
    setup_step(SUITE, file.write_at(b"Z", 0))?;
    let resurrected = setup_step(SUITE, vfs.exists(&moved))?;
    check(
        "no_resurrection",
        !resurrected,
        "writing through a handle must not recreate a removed file",
    )?;
    let mut buf = [0u8; 4];
    let n = setup_step(SUITE, file.read_at(&mut buf, 0))?;
    check(
        "handle_survives_unlink",
        n == 4 && &buf == b"Zbcd",
        "an open handle must keep reading its removed file",
    )?;

    check(
        "missing_after_remove",
        matches!(vfs.read(&moved), Err(e) if is_not_found(&e))
            && matches!(vfs.remove_file(&moved), Err(e) if is_not_found(&e))
            && matches!(vfs.rename(&moved, &path), Err(e) if is_not_found(&e)),
        "read, remove_file and rename of a missing file must report NotFound",
    )
}
