//! `SB-31` (AP-1): Eingabegrenzen im Schreibpfad. Eine abgelehnte Anfrage darf den Store weder
//! vergiften noch `flush`, `close` oder das Wiederöffnen blockieren.

use bytes::Bytes;
use contextra_ports::{CommitOutcome, CommitRequest, NoopCommitApplier, StagedOp, StorageEngine};
use contextra_store::lsm::{LsmConfig, LsmStorage, MAX_KEY_SIZE, MAX_VALUE_SIZE};
use contextra_types::ContextraError;
use proptest::prelude::*;
use std::path::Path;
use tempfile::TempDir;

const MIB: usize = 1024 * 1024;

async fn open(dir: &Path) -> LsmStorage {
    let cfg = LsmConfig {
        path: dir.into(),
        max_ram_mb: 1024,
        ..Default::default()
    };
    LsmStorage::open_with_applier(cfg, std::sync::Arc::new(NoopCommitApplier))
        .await
        .expect("open")
}

fn put(key: Vec<u8>, value: Vec<u8>) -> StagedOp {
    StagedOp::KvPut {
        key: Bytes::from(key),
        value: Bytes::from(value),
    }
}

async fn submit(store: &LsmStorage, ops: Vec<StagedOp>) -> CommitOutcome {
    store
        .submit_commit(CommitRequest::SubmitBatch { ops })
        .await
}

async fn assert_rejected(store: &LsmStorage, ops: Vec<StagedOp>, what: &str) {
    let out = submit(store, ops).await;
    assert!(
        matches!(
            out,
            CommitOutcome::Rejected(ContextraError::InvalidInput(_))
        ),
        "{what}: {out:?}"
    );
}

/// Nach jeder Ablehnung: nächster Commit, Flush, `close` und Wiederöffnen.
async fn assert_usable(store: LsmStorage, dir: &Path) {
    let out = submit(&store, vec![put(b"after".to_vec(), b"v".to_vec())]).await;
    assert!(matches!(out, CommitOutcome::Committed(_)), "{out:?}");
    store.flush().await.expect("flush");
    store.close().await.expect("close");
    drop(store); // hält die Verzeichnissperre
    let store = open(dir).await;
    assert_eq!(
        store.get(b"after").await.expect("get"),
        Some(Bytes::from_static(b"v"))
    );
    store.close().await.expect("close nach reopen");
}

#[tokio::test(flavor = "multi_thread")]
async fn sb31_invalid_keys_and_values_are_rejected_without_side_effects() {
    let tmp = TempDir::new().unwrap();
    let store = open(tmp.path()).await;
    let cases: [(&str, StagedOp); 6] = [
        ("leerer Schlüssel", put(Vec::new(), b"v".to_vec())),
        (
            "70000-Byte-Schlüssel",
            put(vec![b'k'; 70_000], b"v".to_vec()),
        ),
        (
            "leerer Lösch-Schlüssel",
            StagedOp::KvDelete { key: Bytes::new() },
        ),
        (
            "Wert über dem Limit",
            put(b"big".to_vec(), vec![0; MAX_VALUE_SIZE + 1]),
        ),
        ("32-MiB-Wert", put(b"mid".to_vec(), vec![0; 32 * MIB])),
        ("65-MiB-Wert", put(b"huge".to_vec(), vec![0; 65 * MIB])),
    ];
    for (what, op) in cases {
        // Die gültige erste Operation darf nicht durchrutschen (Alles-oder-nichts).
        assert_rejected(
            &store,
            vec![put(b"first".to_vec(), b"v".to_vec()), op],
            what,
        )
        .await;
        assert_eq!(store.get(b"first").await.unwrap(), None, "{what}");
    }
    assert_usable(store, tmp.path()).await;
}

/// Jeder Wert liegt im Limit, die Summe sprengt aber den WAL-Frame.
#[tokio::test(flavor = "multi_thread")]
async fn sb31_batch_exceeding_frame_limit_is_rejected_not_poisoned() {
    let tmp = TempDir::new().unwrap();
    let store = open(tmp.path()).await;
    let ops = (0..5)
        .map(|i| put(format!("f{i}").into_bytes(), vec![0; 14 * MIB]))
        .collect();
    assert_rejected(&store, ops, "Frame-Limit").await;
    assert_usable(store, tmp.path()).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn sb31_limits_are_inclusive_and_survive_reopen() {
    let tmp = TempDir::new().unwrap();
    let store = open(tmp.path()).await;
    let key = vec![b'k'; MAX_KEY_SIZE];
    let out = submit(&store, vec![put(key.clone(), vec![7; MAX_VALUE_SIZE])]).await;
    assert!(matches!(out, CommitOutcome::Committed(_)), "{out:?}");
    store.flush().await.expect("flush");
    store.close().await.expect("close");
    drop(store); // hält die Verzeichnissperre
    let store = open(tmp.path()).await;
    assert_eq!(
        store.get(&key).await.unwrap().map(|v| v.len()),
        Some(MAX_VALUE_SIZE)
    );
    store.close().await.unwrap();
}

/// WAL eines früheren Stands mit nicht flushbarem Eintrag: Öffnen lehnt ab und lässt die
/// Datei unverändert.
#[tokio::test(flavor = "multi_thread")]
async fn sb31_legacy_wal_with_oversize_entry_is_rejected_on_open() {
    use contextra_ports::{DurableBatch, WalOp};
    use contextra_store::wal::mfw5::{encode_frame, FrameSite, Mfw5Header, MFW5_FORMAT_VERSION};

    for (key_len, value_len) in [(70_000, 1), (3, 16 * MIB)] {
        let tmp = TempDir::new().unwrap();
        drop(open(tmp.path()).await);
        let batch = DurableBatch {
            commit_seq: contextra_types::CommitSeq::from_wire(1),
            commit_unix_ms: 1,
            ops: vec![WalOp::KvPut {
                key: Bytes::from(vec![b'k'; key_len]),
                value: Bytes::from(vec![0; value_len]),
            }],
            applied_bytes: 0,
        };
        let header = Mfw5Header {
            version: MFW5_FORMAT_VERSION,
            flags: 0,
            first_seq: batch.commit_seq,
            seg_id: 1,
        }
        .encode();
        let (frame, _) = encode_frame(
            &batch,
            FrameSite::after_confirmed(1, header.len() as u64, &[0; 16]),
            &[0; 8],
            0,
            None,
        )
        .unwrap();
        let wal = tmp.path().join("wal_000001.wal");
        let bytes = [header.as_slice(), &frame].concat();
        std::fs::write(&wal, &bytes).unwrap();

        let cfg = LsmConfig {
            path: tmp.path().into(),
            ..Default::default()
        };
        let res = LsmStorage::open_with_applier(cfg, std::sync::Arc::new(NoopCommitApplier)).await;
        match res {
            Err(ContextraError::UnsupportedStoreVersion { found }) => {
                assert!(found.contains("commit_seq 1"), "{found}")
            }
            Err(e) => panic!("falscher Fehler: {e}"),
            Ok(_) => panic!("Open hätte ablehnen müssen ({key_len}/{value_len})"),
        }
        assert_eq!(std::fs::read(&wal).unwrap(), bytes, "WAL verändert");
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(12))]

    #[test]
    fn sb31_key_length_boundaries(
        len in prop_oneof![
            Just(0_usize), Just(1), Just(MAX_KEY_SIZE - 1), Just(MAX_KEY_SIZE),
            Just(MAX_KEY_SIZE + 1), 1_usize..=70_000
        ]
    ) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let tmp = TempDir::new().unwrap();
            let store = open(tmp.path()).await;
            let key = vec![b'k'; len];
            let ops = vec![put(key.clone(), b"v".to_vec())];
            if len == 0 || len > MAX_KEY_SIZE {
                assert_rejected(&store, ops, "Schlüssellänge").await;
            } else {
                let out = submit(&store, ops).await;
                assert!(matches!(out, CommitOutcome::Committed(_)), "{out:?}");
                assert!(store.get(&key).await.unwrap().is_some());
            }
            assert_usable(store, tmp.path()).await;
        });
    }
}
