//! `B-545`: Vektoren unter eigenem Schlüssel und Stapellesen.
//!
//! Der Vektor liegt neben dem `ChunkRecord`, wird mit ihm geschrieben und mit ihm gelöscht,
//! auch wenn der Löschauftrag nur den Datensatz nennt.

use crate::wps_erase_segments::{drive_purge, victim_scope, VICTIM};
use crate::wps_flush_delta::{put_chunks, setup, DeltaApplier, DIM};
use bytes::Bytes;
use contextra_ports::{ErasureId, StorageEngine};
use contextra_store::record::{decode_vector_into, record_key, vector_key};
use contextra_store::{LsmConfig, LsmStorage};
use contextra_types::{CatalogColId, ChunkSlot, ContextraError, GenerationId, TenantId, TxId};
use std::sync::Arc;

fn vkey(slot: u32) -> Bytes {
    vector_key(
        TenantId::SYSTEM,
        CatalogColId(1),
        GenerationId(0),
        ChunkSlot(slot),
    )
}

fn rkey(slot: u32) -> Bytes {
    record_key(
        TenantId::SYSTEM,
        CatalogColId(1),
        GenerationId(0),
        ChunkSlot(slot),
    )
}

fn cfg(dir: &std::path::Path) -> LsmConfig {
    LsmConfig {
        path: dir.to_path_buf(),
        ..Default::default()
    }
}

async fn open(cfg: LsmConfig) -> LsmStorage {
    LsmStorage::open_with_applier(cfg, Arc::new(DeltaApplier::default()))
        .await
        .unwrap()
}

/// Vektoren der Slots über den Stapelleser, wie es das Rescoring tut.
async fn vectors(store: &LsmStorage, slots: &[u32]) -> Vec<Option<Vec<f32>>> {
    let keys: Vec<Bytes> = slots.iter().map(|s| vkey(*s)).collect();
    let refs: Vec<&[u8]> = keys.iter().map(|k| k.as_ref()).collect();
    let reader = store.open_batch_reader(u64::MAX).await;
    reader
        .get_many(&refs)
        .unwrap()
        .into_iter()
        .map(|v| {
            v.map(|bytes| {
                let mut out = Vec::new();
                assert_eq!(decode_vector_into(&bytes, &mut out).unwrap(), DIM);
                out
            })
        })
        .collect()
}

fn expected(slot: u32) -> Option<Vec<f32>> {
    Some((0..DIM).map(|d| (slot * DIM + d) as f32).collect())
}

/// Lesbar aus MemTable, SSTable und WAL-Replay; die Reihenfolge der Anfrage bleibt erhalten.
#[cfg_attr(miri, ignore = "requires OS fsync")]
#[tokio::test]
async fn vector_is_readable_from_memtable_sst_and_replay() {
    let dir = tempfile::tempdir().unwrap();
    let store = open(cfg(dir.path())).await;
    setup(&store).await;
    put_chunks(&store, 0, 300).await;
    let slots = [299, 0, 7, 1000, 7, 150];
    let want = [
        expected(299),
        expected(0),
        expected(7),
        None,
        expected(7),
        expected(150),
    ];
    assert_eq!(vectors(&store, &slots).await, want, "MemTable");
    drop(store);

    let store = open(cfg(dir.path())).await;
    assert_eq!(vectors(&store, &slots).await, want, "WAL-Replay");
    store.force_flush().await.unwrap();
    assert_eq!(vectors(&store, &slots).await, want, "SSTable");
    store.close().await.unwrap();
    drop(store);

    let store = open(cfg(dir.path())).await;
    assert_eq!(vectors(&store, &slots).await, want, "SSTable nach Öffnen");
    store.close().await.unwrap();
}

/// Der Stapelleser liefert auf jedem Stand dasselbe wie Einzelzugriffe: Versionen über
/// mehrere Tabellen, Tombstones, MemTable und Schlüssel, deren Versionen Blöcke füllen.
#[cfg_attr(miri, ignore = "requires OS fsync")]
#[tokio::test]
async fn batch_reader_matches_single_reads() {
    let dir = tempfile::tempdir().unwrap();
    let store = LsmStorage::open(cfg(dir.path())).await.unwrap();
    let key = |i: usize| format!("k{i:04}").into_bytes();
    let mut seqs = Vec::new();
    let mut tx = 0u64;
    for round in 0..4usize {
        tx += 1;
        for i in (round..120).step_by(round + 1) {
            if (i + round) % 7 == 0 {
                store.delete(TxId::new(tx), &key(i)).await.unwrap();
            } else {
                let value = format!("{round}-{i}").repeat(40);
                store
                    .put(TxId::new(tx), &key(i), value.as_bytes())
                    .await
                    .unwrap();
            }
        }
        store.commit(TxId::new(tx)).await.unwrap();
        // Viele Versionen eines Schlüssels: Sie reichen über Blockgrenzen.
        for n in 0..30usize {
            tx += 1;
            let value = format!("viele-{round}-{n}").repeat(40);
            store
                .put(TxId::new(tx), b"k0050", value.as_bytes())
                .await
                .unwrap();
            store.commit(TxId::new(tx)).await.unwrap();
        }
        let seq = store.open_batch_reader(u64::MAX).await.seq().as_u64();
        // Sonst verwirft der Flush die Versionen dieses Stands (`SnapshotExpired`).
        store.snapshot_registry.pin(seq);
        seqs.push(seq);
        if round < 3 {
            store.force_flush().await.unwrap();
        }
    }
    let keys: Vec<Vec<u8>> = (0..130).rev().map(key).collect();
    let refs: Vec<&[u8]> = keys.iter().map(Vec::as_slice).collect();
    for seq in seqs {
        let batch = store.open_batch_reader(seq).await.get_many(&refs).unwrap();
        for (k, got) in refs.iter().zip(batch) {
            let single = store.get_at_seq(k, seq).await.unwrap();
            assert_eq!(got, single, "{} @ {seq}", String::from_utf8_lossy(k));
        }
    }
    store.close().await.unwrap();
}

/// Record und Vektor gehören immer zum selben Löschauftrag: Der Auftrag nennt nur den
/// Datensatz, nach dem Purge ist auch der Vektor aus allen Dateien verschwunden.
#[cfg_attr(miri, ignore = "requires OS fsync")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn erasing_the_record_erases_its_vector() {
    let dir = tempfile::tempdir().unwrap();
    let store = open(cfg(dir.path())).await;
    setup(&store).await;
    put_chunks(&store, 0, VICTIM + 10).await;
    store.force_flush().await.unwrap();
    // Offen gehaltener Leser: Das Gate muss auch ihn sofort sperren.
    let reader = store.open_batch_reader(u64::MAX).await;
    assert!(reader.get_many(&[&vkey(VICTIM)]).unwrap()[0].is_some());

    let kernel = store.erasure_kernel();
    let id = ErasureId([0x45; 16]);
    let (req, scope) = victim_scope(id);
    kernel.accept(&req, &scope).await.unwrap();
    kernel.publish_gate(id).await.unwrap();
    assert!(
        reader.get_many(&[&vkey(VICTIM)]).unwrap()[0].is_none(),
        "Vektor nach Restricted noch sichtbar"
    );
    drop(reader);
    drive_purge(&store, id).await;
    assert_eq!(vectors(&store, &[VICTIM]).await, [None]);
    assert_eq!(
        vectors(&store, &[VICTIM + 1]).await,
        [expected(VICTIM + 1)],
        "Nachbar unverändert"
    );
    drop(kernel);
    store.close().await.unwrap();
    drop(store);

    // Die Komponenten des Opfers stehen in keiner Datei mehr.
    let needle: Vec<u8> = expected(VICTIM)
        .unwrap()
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect();
    for entry in std::fs::read_dir(dir.path()).unwrap() {
        let path = entry.unwrap().path();
        if path.is_file() {
            let bytes = std::fs::read(&path).unwrap();
            assert!(
                !bytes.windows(needle.len()).any(|w| w == needle),
                "Vektorrest in {}",
                path.display()
            );
        }
    }
}

/// Der Vektorschlüssel ist über die freie KV-Schnittstelle nicht beschreibbar; ein Bestand
/// ohne Vektorschlüssel (vor `B-545`) liefert `None` statt eines Fehlers.
#[cfg_attr(miri, ignore = "requires OS fsync")]
#[tokio::test]
async fn vector_key_is_reserved_and_absence_is_none() {
    let dir = tempfile::tempdir().unwrap();
    let store = LsmStorage::open(cfg(dir.path())).await.unwrap();
    store.put(TxId::new(1), &vkey(0), b"x").await.unwrap();
    assert!(store.commit(TxId::new(1)).await.is_err());
    let absent = store
        .open_batch_reader(u64::MAX)
        .await
        .get_many(&[&vkey(0), &rkey(0)])
        .unwrap();
    assert_eq!(absent, [None, None]);
    let invalid: Result<_, ContextraError> =
        store.open_batch_reader(u64::MAX).await.get_many(&[b""]);
    assert!(invalid.is_err());
    store.close().await.unwrap();
}
