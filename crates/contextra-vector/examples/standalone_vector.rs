//! Eigenständiges Beispiel für `contextra-vector`.
//!
//! Fügt Vektoren in die Fassade [`VectorIndex`] ein, baut den HNSW-Präfix und
//! sucht mit einer `allowed`-Menge (Treffer ⊆ `allowed`, `I-VEC-1`).

use contextra_vector::types::{ChunkSlot, DistanceMetric};
use contextra_vector::{SearchRequest, VectorIndex};
use roaring::RoaringBitmap;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut index = VectorIndex::new(DistanceMetric::Cosine, 1);
    let vectors: [[f32; 4]; 3] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.9, 0.1, 0.0, 0.0],
    ];
    let mut allowed = RoaringBitmap::new();
    for (slot, v) in (0u32..).zip(vectors.iter()) {
        index.insert(ChunkSlot(slot), v)?;
        allowed.insert(slot);
    }
    index.build_hnsw_prefix(index.len())?;

    let query = [1.0f32, 0.05, 0.0, 0.0];
    let hits = index.search(&SearchRequest::new(&query, 2, &allowed).with_ef(16))?;
    for (slot, dist) in hits {
        println!("Slot {} — Distanz {dist:.4}", slot.0);
    }
    Ok(())
}
