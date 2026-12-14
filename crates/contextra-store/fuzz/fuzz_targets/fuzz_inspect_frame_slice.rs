#![no_main]

use arbitrary::Arbitrary;
use contextra_store::wal::mfw5::{fuzz_inspect_frame_slice, Mfw5Header, MFW5_FLAG_ENCRYPTED};
use contextra_store::wal::KeyManager;
use contextra_types::CommitSeq;
use libfuzzer_sys::fuzz_target;
use std::sync::OnceLock;

static TEST_KM: OnceLock<Option<KeyManager>> = OnceLock::new();

#[derive(Arbitrary, Debug)]
struct FrameFuzzInput<'a> {
    encrypted: bool,
    with_key_manager: bool,
    seg_id: u32,
    first_seq: u64,
    frame_offset: u64,
    prev_tag: [u8; 16],
    buf: &'a [u8],
}

fuzz_target!(|input: FrameFuzzInput<'_>| {
    let km = if input.with_key_manager {
        TEST_KM
            .get_or_init(|| {
                KeyManager::try_new("fuzz-passphrase", b"fuzz-salt-1234567890123456789012").ok()
            })
            .as_ref()
    } else {
        None
    };

    let header = Mfw5Header {
        version: 5,
        flags: if input.encrypted {
            MFW5_FLAG_ENCRYPTED
        } else {
            0
        },
        first_seq: CommitSeq::from_wire(input.first_seq),
        seg_id: input.seg_id,
    };

    fuzz_inspect_frame_slice(input.buf, header, input.frame_offset, &input.prev_tag, km);
});
