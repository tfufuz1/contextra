#![no_main]

use arbitrary::Arbitrary;
use bytes::Bytes;
use contextra_ports::{DurableBatch, WalOp};
use contextra_store::wal::mfw5::{
    encode_frame, replay_segment_streaming, FrameSite, Mfw5Header, WalTailPolicy,
    MFW5_FORMAT_VERSION,
};
use contextra_types::{CommitSeq, DurabilityMode};
use libfuzzer_sys::fuzz_target;
use tempfile::tempdir;

#[derive(Arbitrary, Debug)]
struct Mfw5MutationInput {
    valid_count: u8,
    truncate_len: u16,
    flip_offset: u16,
    flip_mask: u8,
}

fuzz_target!(|input: Mfw5MutationInput| {
    let Ok(dir) = tempdir() else {
        return;
    };
    let wal_path = dir.path().join("wal_000001.wal");
    let quarantine = dir.path().join("wal.quarantine");

    let count = (input.valid_count % 16).max(1);
    let mut bytes = Mfw5Header {
        version: MFW5_FORMAT_VERSION,
        flags: 0,
        first_seq: CommitSeq::from_wire(1),
        seg_id: 1,
    }
    .encode()
    .to_vec();

    for i in 1..=u64::from(count) {
        let batch = DurableBatch {
            commit_seq: CommitSeq::from_wire(i),
            commit_unix_ms: 1_700_000_000_000 + i,
            ops: vec![WalOp::KvPut {
                key: Bytes::from(format!("fuzz_k_{i}")),
                value: Bytes::from_static(b"fuzz_val"),
            }],
            applied_bytes: 16,
        };
        if let Ok((frame, _)) = encode_frame(
            &batch,
            FrameSite::after_confirmed(1, bytes.len() as u64, &[0u8; 16]),
            &[0u8; 8],
            0,
            None,
        ) {
            bytes.extend_from_slice(&frame);
        }
    }

    if !bytes.is_empty() {
        let off = usize::from(input.flip_offset) % bytes.len();
        bytes[off] ^= input.flip_mask;
        let trunc = usize::from(input.truncate_len);
        if trunc < bytes.len() {
            bytes.truncate(trunc);
        }
    }

    if std::fs::write(&wal_path, &bytes).is_err() {
        return;
    }

    for policy in [WalTailPolicy::Quarantine, WalTailPolicy::Fail] {
        let _ = replay_segment_streaming(
            &contextra_store::StoreEnv::system(),
            &wal_path,
            &quarantine,
            None,
            policy,
            DurabilityMode::Synced,
            CommitSeq::from_wire(1),
            [0u8; 16],
            |_| Ok(()),
        );
    }
});
