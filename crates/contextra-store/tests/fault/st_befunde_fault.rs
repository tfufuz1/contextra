//! Rot-Tests der Store-Befunde `ST-xx` mit Fehlerinjektion (`docs/fehlerinventar.md` §1.11).

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::{ContextraError, TxId};
use std::collections::BTreeMap;
use std::path::Path;

/// Dateiname → Inhalt aller Dateien im Verzeichnis (ohne Sperrdateien).
fn snapshot_dir(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    for e in std::fs::read_dir(dir).unwrap() {
        let e = e.unwrap();
        let name = e.file_name().to_string_lossy().into_owned();
        if e.file_type().unwrap().is_file() && name != ".dirlock" && name != "LOCK" {
            out.insert(name, std::fs::read(e.path()).unwrap());
        }
    }
    out
}

/// ST-06: Nach `fsync`-EIO ist der Store vergiftet. `flush`, `close` und Drop dürfen das
/// Verzeichnis nicht mehr verändern; das WAL ist die einzige Beweislage.
#[tokio::test]
async fn st06_poison_blocks_flush() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let s = LsmStorage::open(cfg.clone()).await.unwrap();
    s.put(TxId::new(1), b"a", b"1").await.unwrap();
    s.commit(TxId::new(1)).await.unwrap();

    let _f = s.faults().fail_next_syncs(1, libc::EIO);
    s.put(TxId::new(2), b"b", b"2").await.unwrap();
    let err = s.commit(TxId::new(2)).await.unwrap_err();
    assert!(
        matches!(err, ContextraError::DurabilityOutcomeUnknown { .. }),
        "{err:?}"
    );
    assert!(s.is_poisoned());
    let before = snapshot_dir(dir.path());

    let flushed = s.flush().await;
    assert!(
        matches!(flushed, Err(ContextraError::Poisoned { .. })),
        "flush nach Poison: {flushed:?}"
    );
    assert!(matches!(
        s.close().await,
        Err(ContextraError::Poisoned { .. })
    ));
    drop(s);
    assert_eq!(
        before.keys().collect::<Vec<_>>(),
        snapshot_dir(dir.path()).keys().collect::<Vec<_>>()
    );
    assert!(before == snapshot_dir(dir.path()), "Dateiinhalte verändert");
}
