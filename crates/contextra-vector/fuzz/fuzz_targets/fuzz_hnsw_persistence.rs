#![no_main]
#![allow(
    clippy::disallowed_methods,
    reason = "arbitrary::Arbitrary-Derive und Fuzz-Aufräumen"
)]

use arbitrary::Arbitrary;
use contextra_types::ChunkSlot;
use contextra_vector::{DistanceMetric, RoaringBitmap, SearchRequest, VectorIndex};
use libfuzzer_sys::fuzz_target;
use std::fs::OpenOptions;
use std::io::{Seek, SeekFrom, Write};

#[derive(Arbitrary, Debug)]
struct HnswPersistInput {
    n_vectors: u8,          // 1..=30 (klein halten für Geschwindigkeit)
    dimension: u8,          // 4..=64 (mod 4 für SIMD-Alignment)
    raw_floats: Vec<u8>,    // Rohdaten → reinterpret als f32-Vektoren
    corrupt_offset_pct: u8, // Offset für Datei-Korruption nach persist()
    corrupt_bytes: [u8; 8], // Zu injizierende Bytes
    do_corrupt: bool,       // Ob überhaupt korrupt gemacht werden soll
}

fuzz_target!(|input: HnswPersistInput| {
    let raw_dim = (usize::from(input.dimension) % 61) + 4;
    let dim = ((raw_dim / 4) * 4).max(4);
    let n = (usize::from(input.n_vectors) % 30) + 1;

    let float_chunks: Vec<f32> = input
        .raw_floats
        .chunks_exact(4)
        .filter_map(|chunk| <[u8; 4]>::try_from(chunk).ok())
        .map(|bytes| {
            let f = f32::from_le_bytes(bytes);
            if f.is_finite() {
                f
            } else {
                0.0
            }
        })
        .collect();

    if float_chunks.len() < dim {
        return;
    }

    let mut vectors = Vec::with_capacity(n);
    for chunk in float_chunks.chunks(dim) {
        if chunk.len() == dim {
            vectors.push(chunk.to_vec());
            if vectors.len() == n {
                break;
            }
        }
    }
    if vectors.is_empty() {
        return;
    }

    let mut index = VectorIndex::new(DistanceMetric::Cosine, 8);
    let mut allowed = RoaringBitmap::new();
    for (i, vec) in vectors.iter().enumerate() {
        let Ok(slot_idx) = u32::try_from(i) else {
            break;
        };
        if index.insert(ChunkSlot(slot_idx), vec).is_ok() {
            allowed.insert(slot_idx);
        }
    }
    let upto = u32::try_from(vectors.len()).unwrap_or(u32::MAX);
    let _ = index.build_hnsw_upto(upto);

    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let id = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("fuzz_vec_{}_{}", std::process::id(), id));
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }

    let Ok(path) = index.flush_segment(&dir, 1) else {
        let _ = std::fs::remove_dir_all(&dir);
        return;
    };

    if input.do_corrupt {
        if let Ok(mut file) = OpenOptions::new().read(true).write(true).open(&path) {
            if let Ok(len) = file.metadata().map(|m| m.len()) {
                if len > 0 {
                    let offset = (len * u64::from(input.corrupt_offset_pct % 100)) / 100;
                    let _ = file.seek(SeekFrom::Start(offset));
                    let _res_write = file.write_all(&input.corrupt_bytes);
                    let _res_sync = file.sync_all();
                }
            }
        }
    }

    if let Ok(reloaded) = VectorIndex::open_segment(&dir, 1, 8) {
        let query = vec![0.0f32; dim];
        let req = SearchRequest::new(&query, 5, &allowed);
        let _ = reloaded.search(&req);
    }

    let _ = std::fs::remove_dir_all(&dir);
});
