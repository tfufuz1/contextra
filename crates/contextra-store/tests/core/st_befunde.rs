//! Rot-Tests der Store-Befunde `ST-xx` (`docs/fehlerinventar.md` §1.11).
//!
//! Jeder Test lief zuerst rot aus dem benannten Grund (R-12). Solange das zugehörige Paket
//! offen ist, trägt er `#[ignore = "ST-xx offen (Paket Sx)"]`; das Paket entfernt das Ignore.

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::TxId;

fn cfg(path: &std::path::Path) -> LsmConfig {
    LsmConfig {
        path: path.to_path_buf(),
        ..Default::default()
    }
}

/// ST-01: Replay-Flush beim Öffnen hebt den Wasserstand über das WAL, ohne es zu kürzen;
/// das nächste Öffnen scheitert dauerhaft mit `WalCorruption`.
#[tokio::test]
async fn st01_replay_flush_reopen_idempotent() {
    let dir = tempfile::tempdir().unwrap();
    let value = vec![0xA5u8; 16 * 1024];
    {
        let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
        for i in 1..=40u64 {
            s.put(TxId::new(i), format!("k{i:03}").as_bytes(), &value)
                .await
                .unwrap();
            s.commit(TxId::new(i)).await.unwrap();
        }
        drop(s); // Absturz ohne close()
    }
    let small = LsmConfig {
        max_ram_mb: 1,
        ..cfg(dir.path())
    };
    for round in 0..5 {
        let s = LsmStorage::open(small.clone())
            .await
            .unwrap_or_else(|e| panic!("Öffnen {round} scheitert: {e:?}"));
        for i in 1..=40u64 {
            assert_eq!(
                s.get(format!("k{i:03}").as_bytes())
                    .await
                    .unwrap()
                    .as_deref(),
                Some(value.as_slice()),
                "Runde {round}, Schlüssel {i}"
            );
        }
        drop(s);
    }
}

/// ST-25: SIGKILL zwischen Anlegen eines neuen WAL-Segments und dem ersten Schreiben
/// hinterlässt eine leere Datei ohne Header. Daraus wurde nie etwas bestätigt; das
/// Öffnen darf daran nicht scheitern, und spätere Commits müssen dauerhaft bleiben.
#[tokio::test]
async fn st25_empty_tail_segment_after_crash_opens() {
    let dir = tempfile::tempdir().unwrap();
    {
        let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
        for i in 1..=3u64 {
            s.put(TxId::new(i), format!("k{i}").as_bytes(), b"v")
                .await
                .unwrap();
            s.commit(TxId::new(i)).await.unwrap();
        }
        drop(s);
    }
    let max_seg = std::fs::read_dir(dir.path())
        .unwrap()
        .map(Result::unwrap)
        .filter_map(|e| {
            let name = e.file_name().into_string().unwrap();
            name.strip_prefix("wal_")?
                .strip_suffix(".wal")?
                .parse::<u32>()
                .map(Some)
                .unwrap()
        })
        .max()
        .unwrap();
    std::fs::File::create(dir.path().join(format!("wal_{:06}.wal", max_seg + 1))).unwrap();

    for round in 0..2u64 {
        let s = LsmStorage::open(cfg(dir.path()))
            .await
            .unwrap_or_else(|e| panic!("Öffnen {round} scheitert: {e:?}"));
        for i in 1..=3u64 {
            assert_eq!(
                s.get(format!("k{i}").as_bytes()).await.unwrap().as_deref(),
                Some(b"v".as_slice())
            );
        }
        let tx = TxId::new(100 + round);
        s.put(tx, format!("n{round}").as_bytes(), b"w")
            .await
            .unwrap();
        s.commit(tx).await.unwrap();
        for r in 0..=round {
            assert_eq!(
                s.get(format!("n{r}").as_bytes()).await.unwrap().as_deref(),
                Some(b"w".as_slice())
            );
        }
        drop(s);
    }
}
