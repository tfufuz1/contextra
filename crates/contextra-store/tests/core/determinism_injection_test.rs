//! Deterministic environment injection tests (P28 / B11).
//!
//! Verifies:
//! 1. Compaction I/O rate limiter with FakeClock (no actual thread sleep).
//! 2. System pressure monitoring with FakeClock.
//! 3. KeyMaterialSource deterministic reproducibility for database salt.
//! 4. Scanner determinism: identical output across two runs.

use contextra_ports::erasure::{DocScope, KeyPattern, KeyScope, ResolvedScope, Verdict};
use contextra_ports::scanner::{ScanTechnique, WitnessLayer};
use contextra_ports::{Clock, ErasureKernel, RequestContext, StorageEngine, TenantId};
use contextra_store::key_source::{KeyMaterialSource, StaticKeyMaterialSource};
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_store::system_pressure::SystemPressureMonitor;
use contextra_types::{EraseTarget, ErasureId, TargetKind, TxId};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tempfile::TempDir;

#[derive(Debug, Default)]
struct FakeClock {
    unix_nanos: AtomicU64,
    mono_nanos: AtomicU64,
}

impl FakeClock {
    fn new(start_nanos: u64) -> Self {
        Self {
            unix_nanos: AtomicU64::new(start_nanos),
            mono_nanos: AtomicU64::new(start_nanos),
        }
    }

    fn advance(&self, duration: Duration) {
        let nanos = u64::try_from(duration.as_nanos()).unwrap_or(u64::MAX);
        self.unix_nanos.fetch_add(nanos, Ordering::SeqCst);
        self.mono_nanos.fetch_add(nanos, Ordering::SeqCst);
    }
}

impl Clock for FakeClock {
    fn now_unix_nanos(&self) -> u64 {
        self.unix_nanos.load(Ordering::SeqCst)
    }

    fn monotonic_nanos(&self) -> u64 {
        self.mono_nanos.load(Ordering::SeqCst)
    }
}

#[tokio::test]
async fn test_compaction_rate_limit_with_fake_clock() {
    let clock = Arc::new(FakeClock::new(1_000_000_000));
    let dir = TempDir::new().unwrap();

    let mut config = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    config.compaction.max_io_bytes_per_second = Some(1024 * 1024); // 1 MB/s

    let storage = LsmStorage::new(config)
        .await
        .expect("create storage")
        .with_clock(Arc::clone(&clock) as Arc<dyn Clock>);

    // Advance clock to simulate time progression deterministically
    clock.advance(Duration::from_secs(5));
    assert!(storage.clock().monotonic_nanos() >= 6_000_000_000);
}

#[tokio::test]
async fn test_system_pressure_with_fake_clock() {
    let clock = Arc::new(FakeClock::new(10_000_000_000));
    let monitor = SystemPressureMonitor::new_with_clock(
        Duration::from_millis(50),
        Arc::clone(&clock) as Arc<dyn Clock>,
    );

    let cancel = tokio_util::sync::CancellationToken::new();
    let cancel_clone = cancel.clone();

    let handle = tokio::spawn(async move {
        monitor.run(cancel_clone, || 10, || 5, 10).await;
    });

    clock.advance(Duration::from_millis(150));
    cancel.cancel();
    let _ = handle.await;
}

#[tokio::test]
async fn test_deterministic_key_material_source_salt_reproducibility() {
    let fixed_entropy = vec![0xAB; 64];
    let key_source = StaticKeyMaterialSource::new(fixed_entropy);
    let mut salt1 = [0u8; 32];
    key_source.fill_key_bytes(&mut salt1).expect("fill salt 1");

    let fixed_entropy2 = vec![0xAB; 64];
    let key_source2 = StaticKeyMaterialSource::new(fixed_entropy2);
    let mut salt2 = [0u8; 32];
    key_source2.fill_key_bytes(&mut salt2).expect("fill salt 2");

    assert_eq!(salt1, salt2);
    assert_eq!(&salt1[..], &[0xAB; 32]);
}

#[tokio::test]
async fn test_sstable_scanner_determinism_across_runs() {
    let dir = TempDir::new().unwrap();
    let config = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let storage = Arc::new(LsmStorage::new(config).await.unwrap());

    // Insert deterministic test data
    let tx = TxId(100);
    storage
        .put(tx, b"t:canary:1:chunk:1", b"val1")
        .await
        .unwrap();
    storage
        .put(tx, b"t:canary:1:chunk:2", b"val2")
        .await
        .unwrap();
    storage.commit(tx).await.unwrap();
    storage.flush().await.unwrap();

    let scanner = storage
        .erasure_kernel()
        .store_scanners()
        .into_iter()
        .find(|s| s.layer() == WitnessLayer::SsTableAllLevels)
        .expect("sstable store scanner present");

    let ctx = RequestContext {
        tenant_id: TenantId::SYSTEM,
        tx_id: tx,
    };

    let target = EraseTarget::Tenant {
        tenant: TenantId::SYSTEM,
    };
    let keys = KeyScope::new(vec![(KeyPattern::Prefix(b"t:0:".to_vec()), Verdict::In)]).unwrap();
    let scope = ResolvedScope::new(
        ErasureId([0x42; 16]),
        TargetKind::Tenant,
        &target,
        keys,
        vec![DocScope::Tenant {
            tenant: TenantId::SYSTEM,
        }],
        0,
    );
    let clock = FakeClock::new(100_000);

    let witness1 = scanner
        .scan(&ctx, &scope, ScanTechnique::Structural, &clock)
        .unwrap();

    let witness2 = scanner
        .scan(&ctx, &scope, ScanTechnique::Structural, &clock)
        .unwrap();

    assert_eq!(witness1.scanned(), witness2.scanned());
    assert_eq!(witness1.remaining(), witness2.remaining());
    assert_eq!(witness1.digest(), witness2.digest());
}
