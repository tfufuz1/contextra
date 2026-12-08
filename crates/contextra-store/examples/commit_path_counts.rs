#![allow(clippy::expect_used)] // Messhilfe: Fehler sind hier Abbruchgründe, kein Produktionspfad
//! # Zählsonde für den Commit-Pfad (PR 1, Messklasse: belastbar)
//!
//! Führt `writers` gleichzeitige Tasks aus, die je `commits_per_writer` Commits à 1 Put
//! ausführen. Die Sonde ist für `strace -f -c -e trace=fsync,fdatasync` gedacht. Die Zahl der
//! Sync-Syscalls je Commit ergibt sich aus der Differenz zweier Läufe, damit einmaliges Setup
//! (Öffnen, Manifest, Segmentanlage) herausfällt. Die Commits je fsync ergeben sich aus der
//! Gesamtzahl der Commits und der Differenz der fsync-Zählung.
//!
//! Aufruf: `commit_path_counts <commits_per_writer> <writers>`
//! Beispiel: `strace -f -c -e trace=fsync,fdatasync -o out.txt commit_path_counts 101 1`
//!
//! Sicherheitsgrenze: keine `unsafe`-Konstrukte (Workspace-Lint `unsafe_code = deny`).
//! Heap-Allokationen werden nicht hier gezählt, sondern extern über valgrind DHAT.
#![allow(
    clippy::disallowed_methods,
    reason = "D-93 gilt für Produktionscode; Tests werten Ok/Err gezielt aus"
)]

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::TxId;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() {
    let mut args = std::env::args().skip(1);
    let per_writer: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(1);
    let writers: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(1);
    let dir = tempfile::TempDir::new().expect("tempdir");
    let storage = Arc::new(
        LsmStorage::new(LsmConfig {
            path: dir.path().to_path_buf(),
            ..Default::default()
        })
        .await
        .expect("open"),
    );
    let tx_counter = Arc::new(AtomicU64::new(1));
    let mut handles = Vec::new();
    for w in 0..writers {
        let storage = Arc::clone(&storage);
        let tx_counter = Arc::clone(&tx_counter);
        handles.push(tokio::spawn(async move {
            let value = vec![0xA5u8; 128];
            for i in 0..per_writer {
                let id = tx_counter.fetch_add(1, Ordering::SeqCst);
                let tx = TxId::new(id);
                let key = format!("w{w:03}_k{i:08}").into_bytes();
                storage.put(tx, &key, &value).await.expect("put");
                storage.commit(tx).await.expect("commit");
            }
        }));
    }
    for h in handles {
        h.await.expect("writer task");
    }
    println!("commits={}", per_writer * writers);
}
