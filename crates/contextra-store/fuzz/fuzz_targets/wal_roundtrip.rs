#![no_main]

use contextra_store::wal::mfw5::{replay_segment_streaming, WalTailPolicy};
use contextra_types::{CommitSeq, DurabilityMode};
use libfuzzer_sys::fuzz_target;
use tempfile::tempdir;

fuzz_target!(|data: &[u8]| {
    #[cfg(feature = "selftest-panic")]
    panic!("WP-B selftest: absichtlicher Rotlauf (R-12)");

    let Ok(dir) = tempdir() else {
        return;
    };
    let wal_path = dir.path().join("wal_000001.wal");
    if std::fs::write(&wal_path, data).is_err() {
        return;
    }
    let quarantine = dir.path().join("wal.quarantine");
    let _ = replay_segment_streaming(
        &contextra_store::StoreEnv::system().io,
        &wal_path,
        &quarantine,
        None,
        WalTailPolicy::Quarantine,
        DurabilityMode::Synced,
        CommitSeq::from_wire(1),
        [0u8; 16],
        |_| Ok(()),
    );
});
