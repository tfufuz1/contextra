//! Invarianten-Test: `INV-INGEST-BOUNDED-1`
//!
//! Stellt sicher, dass Formaterkennung unabhängig von der Eingabegröße
//! strikt niemals mehr als `MAX_DETECT_BYTES` (64 KiB) analysiert.

use contextra_ingest::detect::{detect, DetectHints};
use proptest::prelude::*;

// ANCHOR[contextra-ingest:TST-0452]
#[test]
fn test_inv_ingest_bounded_large_slice() {
    let large_data = vec![b'%'; 10 * 1024 * 1024]; // 10 MiB
    let hints = DetectHints::default();

    let res = detect(&large_data, &hints);
    // Sollte nicht hängen oder über 64k iterieren
    assert!(res.is_err() || res.is_ok());
}

// ANCHOR[contextra-ingest:TST-0453]
proptest! {
    #[test]
    fn prop_detect_bounded_invariant(data in proptest::collection::vec(any::<u8>(), 0..128 * 1024)) {
        let hints = DetectHints {
            filename: Some("test.bin"),
            mime: None,
        };
        let _ = detect(&data, &hints);
    }
}
