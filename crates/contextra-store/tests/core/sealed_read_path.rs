//! Lesepfad versiegelter SSTables (`WP-P2`, `INV-SEAL-1`): kein Blocking-Pool, Zero-Copy-Map,
//! Freigabe der Abbildung, `multi_get_at` gleich Einzelzugriffen.

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_store::sstable::{BlockCache, SstableBuilder, SstableReader};
use contextra_store::StoreEnv;
use contextra_types::TxId;
use std::path::Path;
use std::sync::mpsc;
use std::sync::Arc;
use std::time::Duration;
use tempfile::TempDir;

fn key(i: usize) -> Vec<u8> {
    format!("sealed-key-{i:05}").into_bytes()
}

async fn build(path: &Path, n: usize) {
    let mut builder = SstableBuilder::create(path).await.expect("create");
    for i in 0..n {
        builder
            .add(&key(i), &[7u8; 128], i as u64 + 1, 1)
            .await
            .expect("add");
    }
    builder.finish().await.expect("finish");
}

/// `mmap` ist seit `D-196` abgewählt und nur noch ausdrücklich erhältlich.
async fn open(path: &Path, cache: Arc<BlockCache>, use_mmap: bool) -> SstableReader {
    let vfs = Arc::clone(StoreEnv::system().io.vfs());
    let reader = SstableReader::open_with_vfs_opts(path, cache, None, vfs, use_mmap)
        .await
        .expect("open");
    assert_eq!(reader.is_memory_mapped(), use_mmap);
    reader
}

#[test]
fn read_path_sources_never_use_the_blocking_pool() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/sstable");
    for file in ["reader.rs", "reader_ext.rs", "stream.rs"] {
        let text = std::fs::read_to_string(src.join(file)).expect("source");
        let hits = text
            .lines()
            .filter(|l| !l.trim_start().starts_with("//") && l.contains("spawn_blocking"))
            .count();
        assert_eq!(hits, 0, "{file} uses spawn_blocking");
    }
}

/// Laufzeitnachweis: Der einzige Blocking-Thread ist belegt; Öffnen, Punktzugriff,
/// Scan und Stream müssen trotzdem fertig werden.
#[test]
fn reads_complete_while_the_blocking_pool_is_saturated() {
    for use_mmap in [false, true] {
        reads_complete_while_saturated(use_mmap);
    }
}

fn reads_complete_while_saturated(use_mmap: bool) {
    let dir = TempDir::new().expect("tmp");
    let path = dir.path().join("t.sst");
    let rt = tokio::runtime::Builder::new_current_thread()
        .max_blocking_threads(1)
        .enable_all()
        .build()
        .expect("runtime");
    rt.block_on(async {
        build(&path, 2_000).await;
        let (release, parked) = mpsc::channel::<()>();
        let blocker = tokio::task::spawn_blocking(move || parked.recv());

        let reads = async {
            let cache = Arc::new(BlockCache::new(1));
            let reader = Arc::new(open(&path, cache, use_mmap).await);
            assert!(reader.get(&key(1_234)).await.expect("get").is_some());
            let all = reader
                .scan_range(std::ops::Bound::Unbounded, std::ops::Bound::Unbounded)
                .await
                .expect("scan");
            assert_eq!(all.len(), 2_000);
            let mut stream = reader.stream().await.expect("stream");
            let mut streamed = Vec::new();
            while let Some((k, v, ..)) = stream.next().await.expect("next") {
                streamed.push((k, v));
            }
            let scanned: Vec<_> = all.into_iter().map(|(k, v, ..)| (k, v)).collect();
            assert_eq!(streamed, scanned);
        };
        let finished = tokio::time::timeout(Duration::from_secs(30), reads).await;
        release.send(()).expect("release");
        blocker.await.expect("join").expect("recv");
        finished.expect("read path waited for the blocking pool");
    });
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn dropping_the_last_reader_releases_the_mapping() {
    let dir = TempDir::new().expect("tmp");
    let path = dir.path().join("released-after-drop.sst");
    build(&path, 500).await;
    let mapped = || {
        std::fs::read_to_string("/proc/self/maps")
            .expect("maps")
            .contains("released-after-drop.sst")
    };
    let cache = Arc::new(BlockCache::new(1 << 20));
    let reader = open(&path, Arc::clone(&cache), true).await;
    let value = reader.get(&key(3)).await.expect("get").expect("hit");
    drop(value);
    assert!(!cache.is_empty() && mapped());
    drop(reader);
    assert_eq!(cache.len(), 0, "cached slices must go with the reader");
    assert!(!mapped(), "mapping still alive after the last reader");
}

#[tokio::test]
async fn multi_get_at_matches_individual_reads() {
    let dir = TempDir::new().expect("tmp");
    let store = LsmStorage::new(LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    })
    .await
    .expect("open");
    let mut tx = 1u64;
    let mut commit = |ids: Vec<usize>, delete: bool| {
        let tx_id = TxId::new(tx);
        tx += 1;
        let store = &store;
        async move {
            for i in ids {
                if delete {
                    store.delete(tx_id, &key(i)).await.expect("delete");
                } else {
                    let value = format!("v{i}-{}", tx_id.0);
                    store
                        .put(tx_id, &key(i), value.as_bytes())
                        .await
                        .expect("put");
                }
            }
            store.commit(tx_id).await.expect("commit");
        }
    };
    commit((0..100).collect(), false).await;
    store.force_flush().await.expect("flush 1");
    commit((0..100).step_by(3).collect(), false).await;
    commit((0..100).step_by(7).collect(), true).await;
    store.force_flush().await.expect("flush 2");
    let old_seq = store.last_seq_no().await.expect("seq");
    commit((0..100).step_by(5).collect(), false).await; // bleibt in der MemTable

    // Unsortiert, mit Duplikaten und fehlenden Schlüsseln.
    let owned: Vec<Vec<u8>> = [99, 0, 7, 7, 15, 3, 500, 42, 35, 1]
        .into_iter()
        .map(key)
        .collect();
    let keys: Vec<&[u8]> = owned.iter().map(Vec::as_slice).collect();
    for seq in [old_seq, store.last_seq_no().await.expect("seq")] {
        let batch = store.multi_get_at(&keys, seq).await.expect("multi_get_at");
        assert_eq!(batch.len(), keys.len());
        for (k, got) in keys.iter().zip(batch) {
            assert_eq!(got, store.get_at_seq(k, seq).await.expect("get"));
        }
    }
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn sstable_direct_io_unaligned_und_eof_lesen() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp");
    std::fs::create_dir_all(&base).expect("target/tmp");
    let dir = tempfile::Builder::new()
        .prefix("ctx-b546-")
        .tempdir_in(&base)
        .expect("tempdir");
    let path = dir.path().join("direct-unaligned.sst");
    let mut builder = SstableBuilder::create(&path).await.expect("create");
    for i in 0..300usize {
        let k = format!("d/{i:04}");
        let v = vec![(i % 251) as u8; 17 + (i % 97)];
        builder
            .add(k.as_bytes(), &v, i as u64 + 1, 1)
            .await
            .expect("add");
    }
    builder.finish().await.expect("finish");

    let cache = Arc::new(BlockCache::new(1 << 20));
    let reader = open(&path, cache, false).await;
    assert!(!reader.is_memory_mapped());
    // Auf ext4/NVMe ist `O_DIRECT` aktiv; auf einem tmpfs-Bind-Mount greift der Fallback.
    for i in 0..300usize {
        let k = format!("d/{i:04}");
        let expected = vec![(i % 251) as u8; 17 + (i % 97)];
        let (got, _, _) = reader.get(k.as_bytes()).await.expect("get").expect("hit");
        assert_eq!(got.as_ref(), expected.as_slice());
    }
    let all = reader
        .scan_range(std::ops::Bound::Unbounded, std::ops::Bound::Unbounded)
        .await
        .expect("scan");
    assert_eq!(all.len(), 300);
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn sstable_direct_io_tmpfs_fallback() {
    let shm = Path::new("/dev/shm");
    if !shm.is_dir() {
        return;
    }
    let dir = tempfile::Builder::new()
        .prefix("ctx-b546-shm-")
        .tempdir_in(shm)
        .expect("shm tempdir");
    let path = dir.path().join("tmpfs.sst");
    build(&path, 50).await;
    let cache = Arc::new(BlockCache::new(1 << 20));
    let reader = open(&path, cache, false).await;
    assert!(!reader.is_memory_mapped());
    assert!(reader.get(&key(42)).await.expect("get").is_some());
}

#[tokio::test]
async fn sstable_get_blocks_sync_qd4_und_qd1() {
    let dir = TempDir::new().expect("tmp");
    let path = dir.path().join("qd.sst");
    build(&path, 1_000).await;
    let cache = Arc::new(BlockCache::new(1 << 20));
    let reader = open(&path, cache, false).await;
    let offsets = reader.block_ranges();
    assert!(offsets.len() >= 2, "erwarte mehrere Blöcke");
    let mut out_qd4: Vec<Option<bytes::Bytes>> = vec![None; offsets.len()];
    reader.get_blocks_sync(&offsets, &mut out_qd4).expect("qd4");
    assert!(out_qd4.iter().all(Option::is_some));

    let mut out_qd1: Vec<Option<bytes::Bytes>> = vec![None; offsets.len()];
    reader
        .get_blocks_sync_with_qd(&offsets, &mut out_qd1, 1)
        .expect("qd1");
    assert_eq!(out_qd4, out_qd1);
}

#[cfg(target_os = "linux")]
#[expect(
    clippy::disallowed_methods,
    reason = "D-93/none-is-meaning: cgroup memory.stat ist außerhalb von cgroup v2 optional; None überspringt die Messung"
)]
fn read_cgroup_file_bytes() -> Option<u64> {
    let cg = std::fs::read_to_string("/proc/self/cgroup").ok()?;
    let rel = cg.lines().next()?.rsplit(':').next()?;
    let stat_path = format!("/sys/fs/cgroup{rel}/memory.stat");
    let stat = std::fs::read_to_string(stat_path).ok()?;
    for line in stat.lines() {
        let mut parts = line.split_whitespace();
        if parts.next() == Some("file") {
            return parts.next()?.parse().ok();
        }
    }
    None
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn sstable_direct_io_hat_keinen_page_cache_zuwachs() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp");
    std::fs::create_dir_all(&base).expect("target/tmp");
    let dir = tempfile::Builder::new()
        .prefix("ctx-b546-pc-")
        .tempdir_in(&base)
        .expect("tempdir");
    let path = dir.path().join("page-cache.sst");
    build(&path, 500).await;

    let cache = Arc::new(BlockCache::new(1 << 20));
    let reader = open(&path, cache, false).await;
    assert!(!reader.is_memory_mapped());
    let before = read_cgroup_file_bytes();
    for i in 0..200usize {
        assert!(reader.get(&key(i)).await.expect("get").is_some());
    }
    if let (Some(b), Some(a)) = (before, read_cgroup_file_bytes()) {
        // Schranke analog `rt08`: 2 * LOG_SEGMENT_BYTES + 16 MiB (hier 64 MiB).
        let growth = a.saturating_sub(b);
        let limit = 2 * 22 * 1024 * 1024 + 16 * 1024 * 1024;
        assert!(growth <= limit, "Page-Cache-Zuwachs {growth} B > {limit} B");
    }
}
