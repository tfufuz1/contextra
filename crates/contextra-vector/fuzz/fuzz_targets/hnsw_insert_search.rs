#![no_main]
#![allow(clippy::disallowed_methods, reason = "arbitrary::Arbitrary-Derive")]

use arbitrary::Arbitrary;
use contextra_types::ChunkSlot;
use contextra_vector::{DistanceMetric, RoaringBitmap, SearchRequest, VectorIndex};
use libfuzzer_sys::fuzz_target;

#[derive(Arbitrary, Debug)]
pub enum HnswFuzzOp {
    Insert { slot: u16, embedding: Vec<f32> },
    Search { query: Vec<f32>, k: usize },
    Delete { slot: u16 },
}

#[derive(Arbitrary, Debug)]
pub struct HnswFuzzInput {
    pub flat_threshold: u8,
    pub ops: Vec<HnswFuzzOp>,
}

fuzz_target!(|input: HnswFuzzInput| {
    let threshold = usize::from(input.flat_threshold).max(4);
    let mut index = VectorIndex::new(DistanceMetric::Cosine, threshold);
    let mut allowed = RoaringBitmap::new();

    for op in input.ops.into_iter().take(30) {
        match op {
            HnswFuzzOp::Insert { slot, embedding } => {
                let s = ChunkSlot(u32::from(slot));
                if index.insert(s, &embedding).is_ok() {
                    allowed.insert(s.0);
                }
            }
            HnswFuzzOp::Search { query, k } => {
                let req = SearchRequest::new(&query, k.min(64), &allowed);
                let _ = index.search(&req);
            }
            HnswFuzzOp::Delete { slot } => {
                let s = ChunkSlot(u32::from(slot));
                let _ = index.delete(s);
                allowed.remove(s.0);
            }
        }
    }
});
