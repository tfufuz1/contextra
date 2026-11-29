use contextra_durable_fs::journal::{AppendOnlyJournal, JournalSyncPolicy};
use criterion::{criterion_group, criterion_main, Criterion};
use tempfile::tempdir;

fn bench_journal_append(c: &mut Criterion) {
    contextra_testkit::bench_support::require_real_fsync()
        .expect("durability benchmarks require a validated fsync medium");
    let mut group = c.benchmark_group("journal_append");

    group.bench_function("append_always_sync", |b| {
        let dir = tempdir().expect("tempdir");
        let path = dir.path().join("always.log");
        let mut journal = AppendOnlyJournal::open_with_policy(
            &path,
            JournalSyncPolicy::Always,
            std::sync::Arc::new(contextra_durable_fs::AtomicHealthState::new()),
        )
        .expect("open");

        let payload = [0xAAu8; 128];
        b.iter(|| {
            journal.append(&payload).expect("append");
        });
    });

    group.bench_function("append_no_sync", |b| {
        let dir = tempdir().expect("tempdir");
        let path = dir.path().join("manual.log");
        let mut journal = AppendOnlyJournal::open_with_policy(
            &path,
            JournalSyncPolicy::Manual,
            std::sync::Arc::new(contextra_durable_fs::AtomicHealthState::new()),
        )
        .expect("open");

        let payload = [0xAAu8; 128];
        b.iter(|| {
            journal.append(&payload).expect("append");
        });
    });

    group.bench_function("append_manual_flush_every_64", |b| {
        let dir = tempdir().expect("tempdir");
        let path = dir.path().join("manual-batched.log");
        let mut journal = AppendOnlyJournal::open_with_policy(
            &path,
            JournalSyncPolicy::Manual,
            std::sync::Arc::new(contextra_durable_fs::AtomicHealthState::new()),
        )
        .expect("open");

        let payload = [0xAAu8; 128];
        let mut pending = 0usize;
        b.iter(|| {
            journal.append(&payload).expect("append");
            pending += 1;
            if pending == 64 {
                journal.flush().expect("flush");
                pending = 0;
            }
        });
    });

    group.finish();
}

criterion_group!(benches, bench_journal_append);
criterion_main!(benches);
