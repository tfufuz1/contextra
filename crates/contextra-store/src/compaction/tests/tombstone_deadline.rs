//! # Grabstein-Frist (`DR1-13`)
//!
//! Vergleicht die Verdichtung echter SSTables mit einem Modell aller geschriebenen Versionen.

use super::*;
use contextra_ports::Clock;
use contextra_testkit::ManualClock;
use proptest::prelude::*;
use std::collections::BTreeMap;

const DEADLINE: Duration = Duration::from_secs(3_600);
const KEYS: u8 = 8;

type Tables = Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>;

struct Fixture {
    dir: TempDir,
    clock: Arc<ManualClock>,
    registry: Arc<SnapshotRegistry>,
    cache: Arc<BlockCache>,
    engine: CompactionEngine,
    tables: Tables,
    seq: u64,
    flushes: u64,
}

impl Fixture {
    fn new() -> Self {
        let clock = Arc::new(ManualClock::new(1_000_000_000_000));
        let registry = Arc::new(SnapshotRegistry::new());
        let cache = create_block_cache(1);
        let engine = CompactionEngine::new(
            CompactionConfig {
                min_sstables_per_tier: 3,
                size_ratio: 2.0,
                tombstone_deadline: DEADLINE,
                ..CompactionConfig::default()
            },
            Arc::clone(&registry),
            Arc::clone(&cache),
            None,
            Arc::new(contextra_ports::ResourceTracker::new(
                contextra_ports::ResourceBudget {
                    memory_limit: 64 * 1024 * 1024,
                },
            )),
            None,
        )
        .with_clock(Arc::clone(&clock) as Arc<dyn Clock>);
        Self {
            dir: TempDir::new().unwrap(),
            clock,
            registry,
            cache,
            engine,
            tables: Arc::new(crate::lsm::lock_order::OrderedRwLock::new(
                crate::lsm::lock_order::RANK_SSTABLES_RWLOCK,
                Vec::new(),
            )),
            seq: 0,
            flushes: 0,
        }
    }

    fn now_ms(&self) -> u64 {
        self.clock.now_unix_nanos() / 1_000_000
    }

    /// Schreibt eine SSTable wie der Flush: Schlüssel aufsteigend, Versionen absteigend.
    async fn flush(&mut self, entries: &BTreeMap<u8, Vec<(u64, Option<u8>)>>) {
        self.flushes += 1;
        let path = self.dir.path().join(format!("flush-{}.sst", self.flushes));
        let mut builder = SstableBuilder::create(&path).await.unwrap();
        let mut tombstones = false;
        for (key, versions) in entries {
            for (seq, value) in versions.iter().rev() {
                let (bytes, seq) = match value {
                    Some(v) => (vec![*v; 40], *seq),
                    None => (Vec::new(), *seq | TOMBSTONE_BIT),
                };
                tombstones |= value.is_none();
                builder.add(&[b'k', *key], &bytes, seq, 0).await.unwrap();
            }
        }
        builder.finish().await.unwrap();
        let reader = SstableReader::open(&path, Arc::clone(&self.cache))
            .await
            .unwrap();
        if tombstones {
            reader.set_oldest_tombstone_ms(self.now_ms());
        }
        self.tables.write().await.push(Arc::new(reader));
    }

    /// Verdichtet bis zur Ruhe. Kommt sie nicht, wählt die Frist ein Fenster ohne Fortschritt.
    async fn settle(&self) {
        for _ in 0..100 {
            let compacted = self
                .engine
                .maybe_compact(&self.tables, self.dir.path())
                .await
                .unwrap();
            if !compacted {
                return;
            }
        }
        panic!("Verdichtung kommt nicht zur Ruhe");
    }

    /// Lesbarer Wert bei `seq`: die jüngste Tabelle mit einer sichtbaren Version entscheidet.
    async fn read(&self, key: u8, seq: u64) -> Option<u8> {
        for table in self.tables.read().await.iter().rev() {
            if let Some((value, found, _)) = table.get_at(&[b'k', key], seq, 0).await.unwrap() {
                return (found & TOMBSTONE_BIT == 0).then(|| value[0]);
            }
        }
        None
    }

    async fn tombstones(&self) -> usize {
        let mut count = 0;
        for table in self.tables.read().await.iter() {
            let entries = table.iter().await.unwrap();
            let own = entries.iter().filter(|e| e.2 & TOMBSTONE_BIT != 0).count();
            assert_eq!(own > 0, table.oldest_tombstone_ms() != 0, "Stempel fehlt");
            count += own;
        }
        count
    }
}

#[derive(Debug, Clone)]
enum Step {
    Put(u8, u8),
    Delete(u8),
    Flush,
    Hold,
    Release,
    Wait(u16),
    Compact,
}

fn steps() -> impl Strategy<Value = Vec<Step>> {
    let step = prop_oneof![
        5 => (0..KEYS, any::<u8>()).prop_map(|(k, v)| Step::Put(k, v)),
        3 => (0..KEYS).prop_map(Step::Delete),
        4 => Just(Step::Flush),
        1 => Just(Step::Hold),
        1 => Just(Step::Release),
        2 => (0u16..5_000).prop_map(Step::Wait),
        2 => Just(Step::Compact),
    ];
    prop::collection::vec(step, 1..80)
}

type Model = BTreeMap<u8, Vec<(u64, Option<u8>)>>;

fn expected(model: &Model, key: u8, seq: u64) -> Option<u8> {
    let versions = model.get(&key)?;
    versions.iter().rev().find(|(s, _)| *s <= seq)?.1
}

async fn check_reads(fx: &Fixture, flushed: &Model, held: &[(u64, crate::txn::SnapshotGuard)]) {
    for seq in held.iter().map(|(s, _)| *s).chain([fx.seq]) {
        for key in 0..KEYS {
            assert_eq!(
                fx.read(key, seq).await,
                expected(flushed, key, seq),
                "Schlüssel {key} bei Sequenz {seq}"
            );
        }
    }
}

async fn run(steps: Vec<Step>) {
    let mut fx = Fixture::new();
    let (mut flushed, mut pending) = (Model::new(), Model::new());
    let mut held = Vec::new();
    for step in steps.into_iter().chain([Step::Flush]) {
        match step {
            Step::Put(key, value) => {
                fx.seq += 1;
                pending.entry(key).or_default().push((fx.seq, Some(value)));
            }
            Step::Delete(key) => {
                fx.seq += 1;
                pending.entry(key).or_default().push((fx.seq, None));
            }
            Step::Flush if !pending.is_empty() => {
                fx.flush(&pending).await;
                for (key, versions) in std::mem::take(&mut pending) {
                    flushed.entry(key).or_default().extend(versions);
                }
            }
            // Ein Snapshot sieht im Store immer alles bis zu seiner Sequenz, also nur Geflushtes.
            Step::Hold if pending.is_empty() => {
                held.push((fx.seq, fx.registry.register(fx.seq)));
            }
            Step::Release => {
                if !held.is_empty() {
                    held.remove(0);
                }
            }
            Step::Wait(seconds) => fx.clock.advance(Duration::from_secs(u64::from(seconds))),
            Step::Compact => fx.settle().await,
            Step::Flush | Step::Hold => {}
        }
        if pending.is_empty() {
            check_reads(&fx, &flushed, &held).await;
        }
    }
    held.clear();
    fx.clock.advance(DEADLINE);
    fx.settle().await;
    check_reads(&fx, &flushed, &held).await;
    assert_eq!(fx.tombstones().await, 0, "Grabstein überlebt die Frist");
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 32, ..ProptestConfig::default() })]

    #[test]
    #[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]
    fn frist_entfernt_grabsteine_und_nie_etwas_lesbares(steps in steps()) {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(run(steps));
    }
}

fn versions(entries: &[(u8, u64, Option<u8>)]) -> Model {
    let mut out = Model::new();
    for (key, seq, value) in entries {
        out.entry(*key).or_default().push((*seq, *value));
    }
    out
}

/// Eine einzelne Tabelle erreicht nie eine Größenstufe; nur die Frist räumt sie auf.
#[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]
#[tokio::test]
async fn frist_verdichtet_auch_eine_einzelne_tabelle() {
    let mut fx = Fixture::new();
    fx.seq = 3;
    fx.flush(&versions(&[(1, 1, Some(7)), (1, 2, None), (2, 3, Some(9))]))
        .await;
    fx.clock.advance(DEADLINE - Duration::from_secs(1));
    fx.settle().await;
    assert_eq!(fx.tombstones().await, 1, "vor der Frist passiert nichts");

    fx.clock.advance(Duration::from_secs(1));
    fx.settle().await;
    assert_eq!(fx.tombstones().await, 0);
    let left = fx.tables.read().await[0].iter().await.unwrap();
    assert_eq!(left.len(), 1, "auch der verdeckte Wert ist weg: {left:?}");
    assert_eq!(fx.read(2, 3).await, Some(9));
}

/// Ein Snapshot unter dem Grabstein hält den alten Wert fest, danach greift die Frist sofort.
#[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]
#[tokio::test]
async fn gehaltener_snapshot_schiebt_auf_und_verliert_nichts() {
    let mut fx = Fixture::new();
    fx.seq = 1;
    fx.flush(&versions(&[(1, 1, Some(7))])).await;
    let guard = fx.registry.register(1);
    fx.seq = 2;
    fx.flush(&versions(&[(1, 2, None)])).await;
    fx.clock.advance(DEADLINE * 3);
    fx.settle().await;
    assert_eq!(fx.read(1, 1).await, Some(7));
    assert_eq!(fx.read(1, 2).await, None);
    assert_eq!(fx.tombstones().await, 1);

    drop(guard);
    fx.settle().await;
    assert_eq!(fx.tombstones().await, 0);
    assert_eq!(fx.read(1, 2).await, None);
}

/// Ein Snapshot auf dem Grabstein selbst hält ihn nicht fest: Er sieht ohnehin nichts Älteres.
#[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]
#[tokio::test]
async fn snapshot_auf_dem_grabstein_haelt_ihn_nicht_fest() {
    let mut fx = Fixture::new();
    fx.seq = 2;
    fx.flush(&versions(&[(1, 1, Some(7)), (1, 2, None)])).await;
    let _guard = fx.registry.register(2);
    fx.clock.advance(DEADLINE);
    fx.settle().await;
    assert_eq!(fx.tombstones().await, 0);
    assert_eq!(fx.read(1, 2).await, None);
}

/// Passt das Fenster nicht in den Speicher, meldet die Runde es, statt still nichts zu tun.
#[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]
#[tokio::test]
async fn zu_grosses_fenster_wird_gemeldet_und_haelt_die_daten() {
    let mut fx = Fixture::new();
    fx.engine = CompactionEngine::new(
        CompactionConfig {
            max_peak_memory_bytes: Some(1),
            tombstone_deadline: DEADLINE,
            ..CompactionConfig::default()
        },
        Arc::clone(&fx.registry),
        Arc::clone(&fx.cache),
        None,
        Arc::new(contextra_ports::ResourceTracker::new(
            contextra_ports::ResourceBudget {
                memory_limit: 64 * 1024 * 1024,
            },
        )),
        None,
    )
    .with_clock(Arc::clone(&fx.clock) as Arc<dyn Clock>);
    fx.seq = 2;
    fx.flush(&versions(&[(1, 1, Some(7)), (1, 2, None)])).await;
    fx.clock.advance(DEADLINE);
    let result = fx.engine.maybe_compact(&fx.tables, fx.dir.path()).await;
    assert!(
        matches!(
            result,
            Err(contextra_types::ContextraError::MemoryBudgetExceeded { .. })
        ),
        "{result:?}"
    );
    assert_eq!(fx.read(1, 1).await, Some(7));
}
