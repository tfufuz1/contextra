//! `B-528`: Absturzzyklen gegen das ganze [`LsmStorage`] über [`CrashVfs`].
//!
//! Eine über den Seed wiederholbare Folge aus Einzel- und Gruppen-Commits, Löschungen,
//! Flush, Verdichtung, Checkpoint und Neustart läuft, bis das Dateisystem abstürzt. Ein
//! Modell hält fest, was bestätigt wurde. Die Prüfung nutzt nur öffentliche Schnittstellen
//! und kennt weder Dateinamen noch Formate, damit sie die Umschaltung auf das neue
//! `MANIFEST` unverändert absichert.
//!
//! Länger laufen: `CONTEXTRA_CRASH_CYCLES=20000`. Ein Fehler nennt Seed und Absturzstelle.

use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use contextra_ports::{StorageEngine, Vfs, VfsFile, VfsOpenOptions};
use contextra_store::{CompactionConfig, LsmConfig, LsmStorage, StoreEnv, StoreIo};
use contextra_testkit::crash_vfs::{CrashPolicy, CrashSeed, CrashVfs};
use contextra_types::{Result, TxId};

const DEFAULT_CYCLES: usize = 600;
const STEPS: usize = 28;
const KEYS: u64 = 24;

const POLICIES: [CrashPolicy; 6] = [
    CrashPolicy::DropUnsynced,
    CrashPolicy::TornTail { sector: 1 },
    CrashPolicy::TornTail { sector: 512 },
    CrashPolicy::PartialNamespace,
    CrashPolicy::ReorderSectors { sector: 512 },
    CrashPolicy::KeepAll,
];

/// SplitMix64: kein Zufall außer dem Seed.
struct Rand(u64);

impl Rand {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z ^ (z >> 31)) % n.max(1)
    }
}

/// `None` = Löschung.
type Tx = Vec<(Vec<u8>, Option<Vec<u8>>)>;
type State = BTreeMap<Vec<u8>, Vec<u8>>;

#[derive(Default)]
struct Model {
    /// Bestätigter Stand.
    acked: State,
    /// Beim Absturz offene Transaktionen: ganz da oder ganz weg.
    in_flight: Vec<Tx>,
    /// Bestätigte Checkpoints: Sequenz und Stand dazu.
    pins: VecDeque<(u64, State)>,
}

fn apply(state: &mut State, tx: &Tx) {
    for (k, v) in tx {
        match v {
            Some(v) => state.insert(k.clone(), v.clone()),
            None => state.remove(k),
        };
    }
}

fn key(i: u64) -> Vec<u8> {
    format!("k/{i:03}").into_bytes()
}

/// `count` Transaktionen mit untereinander verschiedenen Schlüsseln, damit sich jede
/// für sich als ganz angewandt oder ganz fehlend erkennen lässt.
fn make_txs(rng: &mut Rand, step: usize, count: u64) -> Vec<Tx> {
    let base = rng.below(KEYS);
    let mut next = 0;
    (0..count)
        .map(|_| {
            (0..1 + rng.below(3))
                .map(|_| {
                    let k = key((base + next) % KEYS);
                    next += 1;
                    let value = (rng.below(5) != 0).then(|| {
                        let mut v = format!("v{step}-{next}-").into_bytes();
                        let pad = [0, 40, 700][rng.below(3) as usize];
                        v.resize(v.len() + pad, b'x');
                        v
                    });
                    (k, value)
                })
                .collect()
        })
        .collect()
}

fn config(vfs: Arc<dyn Vfs>, dir: &Path) -> LsmConfig {
    LsmConfig {
        path: dir.to_path_buf(),
        env: StoreEnv::with_io(StoreIo::new(vfs)),
        // Klein, damit auch die Hintergrundpfade (Auto-Flush, Verdichtung) laufen.
        memtable_size_limit: 8 * 1024,
        max_ram_mb: 64,
        compaction: CompactionConfig {
            min_sstables_per_tier: 2,
            l0_compaction_trigger: 2,
            ..Default::default()
        },
        ..Default::default()
    }
}

async fn open(vfs: Arc<dyn Vfs>, dir: &Path) -> Result<LsmStorage> {
    LsmStorage::open(config(vfs, dir)).await
}

async fn commit(store: &LsmStorage, id: TxId, tx: &Tx) -> Result<()> {
    for (k, v) in tx {
        match v {
            Some(v) => store.put(id, k, v).await?,
            None => store.delete(id, k).await?,
        }
    }
    store.commit(id).await
}

/// Fährt das Skript bis zum Ende oder zum Absturz. `Err` ist ein Befund: ein Fehler,
/// obwohl das Dateisystem noch lebte.
async fn run_script(
    seed: u64,
    crash: &CrashVfs,
    vfs: &Arc<dyn Vfs>,
    dir: &Path,
    model: &mut Model,
    trace: &mut Vec<String>,
) -> std::result::Result<(), String> {
    macro_rules! step {
        ($what:expr, $res:expr) => {
            match $res {
                Ok(v) => v,
                Err(_) if crash.is_crashed() => return Ok(()),
                Err(e) => return Err(format!("{} scheiterte ohne Absturz: {e}", $what)),
            }
        };
    }

    let mut rng = Rand(seed);
    let mut store = step!("open", open(Arc::clone(vfs), dir).await);
    let mut next_tx = 1;
    for step in 0..STEPS {
        match rng.below(16) {
            0..=7 => {
                // Ein Drittel: nebenläufige Commits, die der Writer gruppieren darf.
                let count = if rng.below(3) == 0 { 3 } else { 1 };
                let mut txs = make_txs(&mut rng, step, count);
                trace.push(format!("{step}: {count} Commit(s)"));
                let ids: Vec<TxId> = (0..count).map(|i| TxId::new(next_tx + i)).collect();
                next_tx += count;
                let results = match (txs.as_slice(), ids.as_slice()) {
                    ([a, b, c], [i, j, k]) => {
                        let (a, b, c) = tokio::join!(
                            commit(&store, *i, a),
                            commit(&store, *j, b),
                            commit(&store, *k, c)
                        );
                        vec![a, b, c]
                    }
                    _ => vec![commit(&store, ids[0], &txs[0]).await],
                };
                let mut failed = None;
                for (tx, res) in txs.drain(..).zip(results) {
                    match res {
                        Ok(()) => apply(&mut model.acked, &tx),
                        Err(e) => {
                            model.in_flight.push(tx);
                            failed = Some(e);
                        }
                    }
                }
                if let Some(e) = failed {
                    step!("commit", Err::<(), _>(e));
                }
            }
            8 | 9 => {
                trace.push(format!("{step}: flush"));
                step!("flush", store.flush().await);
            }
            10 | 11 => {
                trace.push(format!("{step}: flush + Verdichtung"));
                step!("flush", store.flush().await);
                step!("compaction", store.maybe_compact().await);
            }
            12 => {
                let seq = step!("last_seq_no", store.last_seq_no().await);
                trace.push(format!("{step}: Checkpoint {seq}"));
                if !model.pins.iter().any(|(s, _)| *s == seq) {
                    step!("pin", store.pin_checkpoint(seq).await);
                    model.pins.push_back((seq, model.acked.clone()));
                }
            }
            13 => {
                if let Some(seq) = model.pins.front().map(|(s, _)| *s) {
                    trace.push(format!("{step}: Checkpoint {seq} lösen"));
                    // Ob ein abgebrochenes Lösen wirkte, ist offen: nicht mehr prüfen.
                    model.pins.pop_front();
                    step!("unpin", store.unpin_checkpoint(seq).await);
                }
            }
            _ => {
                trace.push(format!("{step}: Neustart"));
                step!("close", store.close().await);
                drop(store);
                store = step!("reopen", open(Arc::clone(vfs), dir).await);
                next_tx = next_tx.max(step!("last_tx_id", store.last_tx_id().await).0 + 1);
            }
        }
    }
    // Ein Fehler hier ist nur nach dem Absturz hinnehmbar.
    step!("close", store.close().await);
    Ok(())
}

async fn read_all(store: &LsmStorage) -> std::result::Result<State, String> {
    let mut state = State::new();
    let scanned = store
        .scan_prefix(b"k/")
        .await
        .map_err(|e| format!("scan: {e}"))?;
    for (k, v) in scanned {
        state.insert(k.to_vec(), v.to_vec());
    }
    for i in 0..KEYS {
        let k = key(i);
        let got = store.get(&k).await.map_err(|e| format!("get: {e}"))?;
        if got.as_deref() != state.get(&k).map(Vec::as_slice) {
            return Err(format!("get und scan widersprechen sich bei Schlüssel {i}"));
        }
    }
    Ok(state)
}

fn diff(want: &State, got: &State) -> String {
    let show = |v: Option<&Vec<u8>>| {
        v.map_or_else(
            || "-".to_owned(),
            |v| String::from_utf8_lossy(v).trim_end_matches('x').to_owned(),
        )
    };
    (0..KEYS)
        .map(key)
        .filter(|k| want.get(k) != got.get(k))
        .map(|k| {
            format!(
                "{}: erwartet {}, gelesen {}",
                String::from_utf8_lossy(&k),
                show(want.get(&k)),
                show(got.get(&k))
            )
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// Vergleicht den wiederhergestellten Stand mit dem Modell, schreibt weiter und prüft nach
/// Flush, Verdichtung und erneutem Öffnen noch einmal (spätes Wiederauftauchen).
async fn verify(vfs: &CrashVfs, dir: &Path, model: &Model) -> std::result::Result<(), String> {
    let disk: Arc<dyn Vfs> = Arc::new(vfs.clone());
    let store = open(Arc::clone(&disk), dir)
        .await
        .map_err(|e| format!("Öffnen nach Absturz: {e} ({e:?})"))?;
    let got = read_all(&store).await?;

    let mut want = model.acked.clone();
    for tx in &model.in_flight {
        let present = tx.iter().filter(|(k, v)| got.get(k) == v.as_ref()).count();
        let absent = tx
            .iter()
            .filter(|(k, _)| got.get(k) == model.acked.get(k))
            .count();
        if present == tx.len() {
            apply(&mut want, tx);
        } else if absent != tx.len() {
            return Err(format!("unbestätigte Transaktion halb sichtbar: {tx:?}"));
        }
    }
    if got != want {
        return Err(format!("bestätigter Stand verletzt: {}", diff(&want, &got)));
    }

    for (seq, state) in &model.pins {
        for i in 0..KEYS {
            let k = key(i);
            let at = store
                .get_at_seq(&k, *seq)
                .await
                .map_err(|e| format!("Checkpoint {seq} unlesbar: {e}"))?;
            if at.as_deref() != state.get(&k).map(Vec::as_slice) {
                return Err(format!("Checkpoint {seq} verändert bei Schlüssel {i}"));
            }
        }
    }

    let tx = TxId::new(
        store
            .last_tx_id()
            .await
            .map_err(|e| format!("last_tx_id: {e}"))?
            .0
            + 1,
    );
    let extra: Tx = vec![(key(0), Some(b"nach".to_vec())), (key(1), None)];
    commit(&store, tx, &extra)
        .await
        .map_err(|e| format!("Commit nach Wiederanlauf: {e}"))?;
    apply(&mut want, &extra);
    store.flush().await.map_err(|e| format!("flush: {e}"))?;
    store
        .maybe_compact()
        .await
        .map_err(|e| format!("Verdichtung: {e}"))?;
    store.close().await.map_err(|e| format!("close: {e}"))?;
    drop(store);
    let store = open(disk, dir)
        .await
        .map_err(|e| format!("zweites Öffnen: {e}"))?;
    let again = read_all(&store).await?;
    store.close().await.map_err(|e| format!("close: {e}"))?;
    if again != want {
        return Err(format!("zweites Öffnen: {}", diff(&want, &again)));
    }
    Ok(())
}

struct Cycle {
    seed: u64,
    /// Absturz nach dieser mutierenden Operation; `u64::MAX`: erst nach dem Skript.
    crash_at: u64,
    policy: CrashPolicy,
    /// Zweiter Absturz während des Wiederanlaufs, als Anteil seiner Operationen.
    recovery_crash: Option<u64>,
    /// Positivkontrolle: `fdatasync` verschlucken.
    swallow_sync: bool,
}

/// Ein Absturzzyklus auf eigener Laufzeit, damit keine Hintergrund-Tasks überleben.
/// Liefert die Zahl der mutierenden Operationen des ersten Laufs.
fn run_cycle(c: &Cycle) -> std::result::Result<u64, String> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    let real = tempfile::tempdir().map_err(|e| e.to_string())?;
    let dir: PathBuf = real.path().to_path_buf();
    let crash = CrashVfs::new(CrashSeed(c.seed ^ c.crash_at.rotate_left(17)));
    crash.create_dir_all(&dir).map_err(|e| e.to_string())?;
    crash.sync_dir(Path::new("/")).map_err(|e| e.to_string())?;
    if c.crash_at != u64::MAX {
        crash.crash_after(c.crash_at);
    }
    let vfs: Arc<dyn Vfs> = if c.swallow_sync {
        Arc::new(NoSync(crash.clone()))
    } else {
        Arc::new(crash.clone())
    };

    let mut model = Model::default();
    let mut trace = Vec::new();
    let outcome = rt.block_on(async {
        tokio::time::timeout(Duration::from_secs(30), async {
            run_script(c.seed, &crash, &vfs, &dir, &mut model, &mut trace).await?;
            let ops = crash.op_count();
            // Alte Instanz ist gedroppt; auch ohne erreichten Absturzpunkt jetzt abbrechen.
            crash.crash_after(0);

            let mut disk = crash.restart(c.policy.clone());
            if let Some(share) = c.recovery_crash {
                let probe = crash.restart(c.policy.clone());
                if let Ok(store) = open(Arc::new(probe.clone()), &dir).await {
                    let recovery_ops = probe.op_count();
                    store.close().await.map_err(|e| format!("close: {e}"))?;
                    drop(store);
                    disk.crash_after(share % (recovery_ops + 1));
                    // Darf scheitern: Der Absturz trifft den Wiederanlauf.
                    let interrupted = open(Arc::new(disk.clone()), &dir).await;
                    if let Err(e) = &interrupted {
                        if !disk.is_crashed() {
                            return Err(format!("Wiederanlauf ohne Absturz gescheitert: {e}"));
                        }
                    }
                    drop(interrupted);
                    disk.crash_after(0);
                    disk = disk.restart(c.policy.clone());
                }
                // Scheitert schon die Probe, meldet `verify` denselben Fehler.
            }
            verify(&disk, &dir, &model).await.map(|()| ops)
        })
        .await
        .unwrap_or_else(|_| Err("Zyklus hängt (30 s)".to_owned()))
    });
    outcome.map_err(|e| {
        format!(
            "seed {} crash_after {} {:?} recovery {:?}: {e}\nAblauf: {}",
            c.seed,
            c.crash_at,
            c.policy,
            c.recovery_crash,
            trace.join(" | ")
        )
    })
}

/// Ein unlesbarer Wert ist ein Fehler, sonst liefe still nur das Standardbudget.
#[allow(clippy::disallowed_methods)] // Testbudget aus der Umgebung, keine Kernlogik.
fn cycle_budget() -> usize {
    match std::env::var("CONTEXTRA_CRASH_CYCLES") {
        Err(std::env::VarError::NotPresent) => DEFAULT_CYCLES,
        value => value
            .map_err(|e| e.to_string())
            .and_then(|v| v.parse().map_err(|e| format!("{v:?}: {e}")))
            .unwrap_or_else(|e| panic!("CONTEXTRA_CRASH_CYCLES ist keine Zahl: {e}")),
    }
}

/// Erst je ein Zyklus an jeder Stelle eines Skripts, dann zufällige Stellen weiterer Skripte.
#[test]
fn b528_absturzzyklen_gegen_lsm_storage() {
    let budget = cycle_budget().max(300);
    let cycle = |seed, crash_at, n: usize, recovery: Option<u64>| Cycle {
        seed,
        crash_at,
        policy: POLICIES[n % POLICIES.len()].clone(),
        recovery_crash: recovery,
        swallow_sync: false,
    };

    let total = run_cycle(&cycle(1, u64::MAX, 0, None)).unwrap();
    assert!(total > 50, "Skript schreibt kaum: {total} Operationen");
    // Höchstens zwei Drittel des Budgets; bei längerem Skript gleichmäßig ausgedünnt.
    let stride = (total + 1).div_ceil(budget as u64 * 2 / 3).max(1);
    let mut done = 0;
    let mut rng = Rand(0x0528);
    for at in (0..=total).step_by(stride as usize) {
        let recovery = (done % 3 == 0).then(|| rng.below(u64::MAX));
        run_cycle(&cycle(1, at, done, recovery)).unwrap();
        done += 1;
    }
    let exhaustive = done;

    let mut seed = 2;
    while done < budget {
        let ops = run_cycle(&cycle(seed, u64::MAX, done, None)).unwrap();
        done += 1;
        for _ in 0..15.min(budget.saturating_sub(done)) {
            let recovery = (rng.below(2) == 0).then(|| rng.below(u64::MAX));
            run_cycle(&cycle(seed, rng.below(ops + 1), done, recovery)).unwrap();
            done += 1;
        }
        seed += 1;
    }
    println!("B-528: {done} Zyklen, davon {exhaustive} über {total} Stellen (Schritt {stride}), {} Skripte", seed - 1);
}

/// Positivkontrolle (`R-12`): Ein Prüfling ohne `fdatasync` muss auffallen.
#[test]
fn b528_positivkontrolle_verschluckter_sync_faellt_auf() {
    // Abstürze mitten im Skript: Ein beendeter Lauf schriebe beim `close` alles in SSTables und
    // `MANIFEST`, und beide sichert `fsync`, nicht `fdatasync`.
    let finding = (1..=8).find_map(|seed| {
        let cycle = |crash_at, swallow_sync| Cycle {
            seed,
            crash_at,
            policy: CrashPolicy::DropUnsynced,
            recovery_crash: None,
            swallow_sync,
        };
        let ops = run_cycle(&cycle(u64::MAX, false)).unwrap();
        (1..8).find_map(|part| run_cycle(&cycle(ops * part / 8, true)).err())
    });
    let finding = finding.expect("Prüfung ist blind: fehlender Sync blieb unbemerkt");
    println!("B-528 Rot-Probe: {finding}");
}

/// [`CrashVfs`], dessen Dateien `fdatasync` nur vortäuschen. `sync_all` bleibt, damit der
/// Store entsteht und erst die bestätigten Daten fehlen.
struct NoSync(CrashVfs);

struct NoSyncFile(Box<dyn VfsFile>);

impl VfsFile for NoSyncFile {
    fn read_at(&self, buf: &mut [u8], offset: u64) -> std::io::Result<usize> {
        self.0.read_at(buf, offset)
    }
    fn write_at(&self, buf: &[u8], offset: u64) -> std::io::Result<usize> {
        self.0.write_at(buf, offset)
    }
    fn set_len(&self, len: u64) -> std::io::Result<()> {
        self.0.set_len(len)
    }
    fn len(&self) -> std::io::Result<u64> {
        self.0.len()
    }
    fn sync_data(&self) -> std::io::Result<()> {
        Ok(())
    }
    fn sync_all(&self) -> std::io::Result<()> {
        self.0.sync_all()
    }
}

impl Vfs for NoSync {
    fn open(&self, path: &Path, opts: &VfsOpenOptions) -> Result<Box<dyn VfsFile>> {
        Ok(Box::new(NoSyncFile(self.0.open(path, opts)?)))
    }
    fn read(&self, path: &Path) -> Result<Vec<u8>> {
        self.0.read(path)
    }
    fn write_atomic(&self, path: &Path, data: &[u8]) -> Result<()> {
        self.0.write_atomic(path, data)
    }
    fn write_atomic_private(&self, path: &Path, data: &[u8]) -> Result<()> {
        self.0.write_atomic_private(path, data)
    }
    fn create_dir_all(&self, path: &Path) -> Result<()> {
        self.0.create_dir_all(path)
    }
    fn remove_file(&self, path: &Path) -> Result<()> {
        self.0.remove_file(path)
    }
    fn rename(&self, from: &Path, to: &Path) -> Result<()> {
        self.0.rename(from, to)
    }
    fn exists(&self, path: &Path) -> Result<bool> {
        self.0.exists(path)
    }
    fn len(&self, path: &Path) -> Result<u64> {
        self.0.len(path)
    }
    fn list_dir(&self, path: &Path) -> Result<Vec<String>> {
        self.0.list_dir(path)
    }
    fn sync_dir(&self, path: &Path) -> Result<()> {
        self.0.sync_dir(path)
    }
}
