// FILE-CONTEXT
// ZWECK: Runtime stall test for MFW5 streaming WAL replay to detect non-linear (O(n²)) regressions.

#![allow(
    clippy::disallowed_methods,
    reason = "Stresstest misst Wanduhr-Latenz für Replay-Durchsatz"
)]

use bytes::Bytes;
use contextra_ports::{DurableBatch, WalOp};
use contextra_store::lsm::RecoveryPolicy;
use contextra_store::wal::mfw5::{
    encode_frame, replay_segment_streaming, FrameSite, Mfw5Header, WalTailPolicy,
    MFW5_FORMAT_VERSION,
};
use contextra_types::{CommitSeq, DurabilityMode};
use std::io::{BufWriter, Write};
use std::time::Instant;
use tempfile::tempdir;

const TOTAL_FRAMES: u64 = 200_000;
const WINDOW_SIZE: u64 = 20_000;

#[test]
fn test_wal_recovery_linear_throughput_no_runtime_stall() {
    let dir = tempdir().expect("create tempdir");
    let wal_path = dir.path().join("wal_000001.wal");
    let quarantine_dir = dir.path().join("wal.quarantine");

    {
        let file = std::fs::File::create(&wal_path).expect("create WAL file");
        let mut writer = BufWriter::with_capacity(8 * 1024 * 1024, file);
        let hdr = Mfw5Header {
            version: MFW5_FORMAT_VERSION,
            flags: 0,
            first_seq: CommitSeq::from_wire(1),
            seg_id: 1,
        }
        .encode();
        writer.write_all(&hdr).expect("write MFW5 header");

        let mut offset = hdr.len() as u64;
        for seq in 1..=TOTAL_FRAMES {
            let batch = DurableBatch {
                commit_seq: CommitSeq::from_wire(seq),
                commit_unix_ms: 1_700_000_000_000 + seq,
                ops: vec![WalOp::KvPut {
                    key: Bytes::from_static(b"k"),
                    value: Bytes::from_static(b"v"),
                }],
                applied_bytes: 2,
            };
            let (frame, _) = encode_frame(
                &batch,
                FrameSite::after_confirmed(1, offset, &[0u8; 16]),
                &[0u8; 8],
                0,
                None,
            )
            .expect("encode frame");
            writer.write_all(&frame).expect("write frame");
            offset += frame.len() as u64;
        }
        writer.flush().expect("flush synthetic MFW5 WAL");
    }

    let start = Instant::now();
    let mut count = 0u64;
    let mut window_timestamps = Vec::new();
    let (_hdr, rep) = replay_segment_streaming(
        &contextra_store::StoreEnv::system(),
        &wal_path,
        &quarantine_dir,
        None,
        WalTailPolicy::Fail,
        DurabilityMode::Synced,
        CommitSeq::from_wire(1),
        [0u8; 16],
        |_batch| {
            count += 1;
            if count % WINDOW_SIZE == 0 {
                window_timestamps.push((count, Instant::now()));
            }
            Ok(())
        },
    )
    .expect("streaming replay");

    assert_eq!(rep.frames_replayed, TOTAL_FRAMES);
    assert_eq!(count, TOTAL_FRAMES);

    let mut durations_ms = Vec::new();
    let mut prev = start;
    for (_, ts) in window_timestamps {
        durations_ms.push(ts.duration_since(prev).as_secs_f64() * 1000.0);
        prev = ts;
    }
    let baseline = durations_ms[0].max(0.001);
    let last = *durations_ms.last().unwrap_or(&baseline);
    assert!(
        last < baseline * 5.0 + 50.0,
        "Streaming MFW5 replay degraded non-linearly: first window={baseline:.2}ms, last={last:.2}ms"
    );
}
