//! SSTable V5 (`WP-P1r`): `bloom_hash_id` im Footer, Abwärtskompatibilität, Korruption, Crash.
#![allow(
    clippy::disallowed_methods,
    reason = "D-93 gilt für Produktionscode; Tests werten Ok/Err gezielt aus"
)]

use contextra_ports::Vfs;
use contextra_store::sstable::{BlockCache, BloomHash, SstableBuilder, SstableReader};
use contextra_testkit::crash_vfs::{CrashPolicy, CrashSeed, CrashVfs};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tempfile::TempDir;

const KEYS: usize = 600;

fn key(i: usize) -> Vec<u8> {
    format!("v5-key-{i:05}").into_bytes()
}

fn cache() -> Arc<BlockCache> {
    Arc::new(BlockCache::new(1 << 20))
}

async fn build(path: &Path, version: u16) {
    let mut builder = SstableBuilder::create(path).await.expect("create");
    builder.set_format_version(version);
    for i in 0..KEYS {
        builder
            .add(&key(i), b"value", i as u64 + 1, 1)
            .await
            .expect("add");
    }
    builder.finish().await.expect("finish");
}

async fn assert_all_keys(reader: &SstableReader) {
    for i in 0..KEYS {
        assert!(
            reader.get(&key(i)).await.expect("get").is_some(),
            "false negative for key {i}"
        );
    }
}

/// Byte-Position von `bloom_hash_id`: 7 Bytes vor Dateiende (id, version u16, magic u32).
fn patch_hash_id(path: &Path, id: u8) {
    let mut bytes = std::fs::read(path).expect("read");
    let pos = bytes.len() - 7;
    *bytes.get_mut(pos).expect("footer") = id;
    std::fs::write(path, bytes).expect("write");
}

#[test]
fn bloom_hash_ids_are_stable() {
    assert_eq!(BloomHash::from_id(0).expect("0"), BloomHash::Blake3Legacy);
    assert_eq!(BloomHash::from_id(1).expect("1"), BloomHash::Xxh3_128);
    assert!(BloomHash::from_id(2).is_err());
    // Persistente Bits: XXH3-128 darf sich nie still ändern.
    let h = twox_hash::XxHash3_128::oneshot(b"golden");
    assert_eq!(
        BloomHash::Xxh3_128.pair(b"golden"),
        (h as u64, (h >> 64) as u64 | 1)
    );
}

#[tokio::test]
async fn default_writer_emits_v5_and_reads_back() {
    let dir = TempDir::new().expect("tmp");
    let path = dir.path().join("a.sst");
    build(&path, 5).await;
    let reader = SstableReader::open(&path, cache()).await.expect("open");
    assert_eq!(reader.format_version, 5);
    assert_all_keys(&reader).await;
    assert!(reader.get(b"v5-key-absent").await.expect("get").is_none());
}

#[tokio::test]
async fn v4_input_is_rewritten_as_v5() {
    let dir = TempDir::new().expect("tmp");
    let old = dir.path().join("old.sst");
    build(&old, 4).await;
    let reader = SstableReader::open(&old, cache()).await.expect("open v4");
    assert_eq!(reader.format_version, 4);
    assert_all_keys(&reader).await;

    let new = dir.path().join("new.sst");
    let mut builder = SstableBuilder::create(&new).await.expect("create");
    for (k, v, seq) in reader.iter().await.expect("iter") {
        builder.add(&k, &v, seq, 1).await.expect("add");
    }
    builder.finish().await.expect("finish");
    let rewritten = SstableReader::open(&new, cache()).await.expect("open v5");
    assert_eq!(rewritten.format_version, 5);
    assert_all_keys(&rewritten).await;
}

#[tokio::test]
async fn unknown_or_flipped_hash_id_fails_to_open() {
    let dir = TempDir::new().expect("tmp");
    // 2/255: unbekannt. 0: bekannt, passt aber nicht zu den XXH3-Bits.
    for id in [2u8, 255, 0] {
        let path = dir.path().join(format!("bad-{id}.sst"));
        build(&path, 5).await;
        patch_hash_id(&path, id);
        let result = SstableReader::open(&path, cache()).await;
        assert!(result.is_err(), "hash id {id} must be rejected");
    }
}

#[tokio::test]
async fn v5_writer_crash_never_exposes_partial_table() {
    let dir = PathBuf::from("/db");
    let path = dir.join("t.sst");
    let write = |vfs: CrashVfs| {
        let path = path.clone();
        async move {
            let mut builder = SstableBuilder::create_with_vfs(&path, None, Arc::new(vfs))
                .await
                .ok()?;
            for i in 0..KEYS {
                builder.add(&key(i), b"value", i as u64 + 1, 1).await.ok()?;
            }
            builder.finish().await.ok()
        }
    };
    let prepare = || {
        let vfs = CrashVfs::new(CrashSeed(0x5757));
        vfs.create_dir_all(&dir).expect("mkdir");
        vfs.sync_dir(Path::new("/")).expect("sync root");
        vfs
    };

    let probe = prepare();
    let base = probe.op_count();
    assert!(write(probe.clone()).await.is_some());
    let total = probe.op_count();

    let mut survived = 0;
    for point in base..=total {
        for policy in [
            CrashPolicy::DropUnsynced,
            CrashPolicy::TornTail { sector: 512 },
            CrashPolicy::PartialNamespace,
        ] {
            let vfs = prepare();
            vfs.crash_after(point);
            let acked = write(vfs.clone()).await.is_some();
            let after = Arc::new(vfs.restart(policy));
            match SstableReader::open_with_vfs(&path, cache(), None, after).await {
                Ok(reader) => {
                    assert_eq!(reader.format_version, 5);
                    assert_all_keys(&reader).await;
                    survived += 1;
                }
                Err(e) => assert!(!acked, "acked table lost at op {point}: {e}"),
            }
        }
    }
    assert!(survived > 0);
}
