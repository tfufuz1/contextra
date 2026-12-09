#![no_main]
//! `WPS-02`: Der `CSG2`-Dekoder darf auf beliebigen Bytes nie paniken; Fehler sind
//! `SegmentCorrupt` oder `Ok`. Ohne Schlüssel, damit der Fuzzer Header/Index/Blöcke erreicht.

use bytes::Bytes;
use contextra_store::csg2::{decode_csg2_text, decode_csg2_vector, decode_csg2_vis, Csg2Reader};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let bytes = Bytes::copy_from_slice(data);
    if let Ok(reader) = Csg2Reader::open(bytes.clone(), "fuzz.csg") {
        let _ = reader.read_all_payload(None);
    }
    let _ = decode_csg2_vector(bytes.clone(), "fuzz.csg", None);
    let _ = decode_csg2_text(bytes.clone(), "fuzz.csg", None);
    let _ = decode_csg2_vis(bytes, "fuzz.csg", None);
});
