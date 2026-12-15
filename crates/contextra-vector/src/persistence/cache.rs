// FILE-CONTEXT
// ZWECK: Byte-budgetierter S3-FIFO-Block-Cache für den `pread`-Lesepfad (D-174, B-13).
// INVARIANTEN: `charged_bytes <= budget_bytes`; kein Lock während des Ladens; Ladefehler werden
// weitergereicht und nie zwischengespeichert; keine Hash-Iteration (Determinismus).

//! S3-FIFO-Block-Cache mit festem Byte-Budget.
//!
//! Drei Warteschlangen: **Small** (Probezeit, etwa 10 % des Budgets), **Main** und **Ghost**
//! (nur Schlüssel kürzlich aus Small verdrängter Blöcke). Ein Block, der erneut gefragt ist, solange
//! er im Ghost steht, geht direkt nach Main. Damit verdrängt ein einmaliger Scan die heißen Blöcke
//! nicht.
//!
//! Gezählt wird je Block die Nutzlast plus [`ENTRY_OVERHEAD`] für die Verwaltung.
//! Unter `cfg(contextra_loom)` läuft der Mutex über Loom (Test `loom_cache`).

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;

#[cfg(contextra_loom)]
use loom::sync::{Mutex, MutexGuard};
#[cfg(not(contextra_loom))]
use parking_lot::{Mutex, MutexGuard};
use zeroize::Zeroize;

/// Standard-Blockgröße des `pread`-Lesepfads.
pub const BLOCK_SIZE: usize = 4096;

/// Standard-Byte-Budget je geöffneter Indexdatei.
pub const DEFAULT_BLOCK_CACHE_BYTES: usize = 64 * 1024 * 1024;

/// Angesetzter Verwaltungsaufwand je zwischengespeichertem Block (Map-Knoten, Arc, Warteschlange).
pub const ENTRY_OVERHEAD: usize = 128;

/// Höchste Zugriffszahl, die ein Eintrag ansammelt.
const MAX_FREQ: u8 = 3;

/// Unveränderlicher Block. Der Inhalt wird beim Freigeben genullt (Löschsemantik).
#[derive(Debug)]
pub(crate) struct Block(Vec<u8>);

impl std::ops::Deref for Block {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        &self.0
    }
}

impl Drop for Block {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

/// Momentaufnahme der Cache-Zähler.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BlockCacheStats {
    /// Konfiguriertes Budget.
    pub budget_bytes: usize,
    /// Belegte Bytes (Nutzlast plus [`ENTRY_OVERHEAD`] je Block).
    pub charged_bytes: usize,
    /// Zwischengespeicherte Blöcke.
    pub blocks: usize,
    /// Treffer.
    pub hits: u64,
    /// Fehlzugriffe, die geladen wurden.
    pub misses: u64,
    /// Verdrängte Blöcke.
    pub evictions: u64,
}

#[derive(Debug)]
struct Entry {
    block: Arc<Block>,
    freq: u8,
}

#[derive(Debug, Default)]
struct State {
    map: BTreeMap<u64, Entry>,
    small: VecDeque<u64>,
    main: VecDeque<u64>,
    ghost: VecDeque<u64>,
    ghost_set: BTreeSet<u64>,
    small_bytes: usize,
    main_bytes: usize,
    hits: u64,
    misses: u64,
    evictions: u64,
}

fn cost(block: &Block) -> usize {
    block.len().saturating_add(ENTRY_OVERHEAD)
}

impl State {
    fn hit(&mut self, key: u64) -> Option<Arc<Block>> {
        let entry = self.map.get_mut(&key)?;
        entry.freq = entry.freq.saturating_add(1).min(MAX_FREQ);
        self.hits = self.hits.saturating_add(1);
        Some(Arc::clone(&entry.block))
    }

    fn insert(&mut self, key: u64, block: Arc<Block>, budget: usize) {
        let need = cost(&block);
        if need > budget {
            return;
        }
        while self.small_bytes.saturating_add(self.main_bytes) > budget - need {
            if !self.evict_one(budget) {
                return;
            }
        }
        if self.ghost_set.remove(&key) {
            self.ghost.retain(|k| *k != key);
            self.main.push_back(key);
            self.main_bytes = self.main_bytes.saturating_add(need);
        } else {
            self.small.push_back(key);
            self.small_bytes = self.small_bytes.saturating_add(need);
        }
        self.map.insert(key, Entry { block, freq: 0 });
    }

    /// Verdrängt genau einen Block. `false`, wenn nichts mehr zu verdrängen ist.
    fn evict_one(&mut self, budget: usize) -> bool {
        loop {
            let from_small =
                !self.small.is_empty() && (self.small_bytes > budget / 10 || self.main.is_empty());
            if from_small {
                let Some(key) = self.small.pop_front() else {
                    return false;
                };
                let Some(entry) = self.map.get_mut(&key) else {
                    continue;
                };
                let size = cost(&entry.block);
                self.small_bytes = self.small_bytes.saturating_sub(size);
                if entry.freq > 0 {
                    entry.freq = 0;
                    self.main.push_back(key);
                    self.main_bytes = self.main_bytes.saturating_add(size);
                    continue;
                }
                self.map.remove(&key);
                self.remember_ghost(key);
            } else {
                let Some(key) = self.main.pop_front() else {
                    return false;
                };
                let Some(entry) = self.map.get_mut(&key) else {
                    continue;
                };
                if entry.freq > 0 {
                    entry.freq -= 1;
                    self.main.push_back(key);
                    continue;
                }
                let size = cost(&entry.block);
                self.main_bytes = self.main_bytes.saturating_sub(size);
                self.map.remove(&key);
            }
            self.evictions = self.evictions.saturating_add(1);
            return true;
        }
    }

    fn remember_ghost(&mut self, key: u64) {
        if self.ghost_set.insert(key) {
            self.ghost.push_back(key);
        }
        let limit = self.map.len().max(1);
        while self.ghost.len() > limit {
            if let Some(old) = self.ghost.pop_front() {
                self.ghost_set.remove(&old);
            }
        }
    }
}

/// Byte-budgetierter Block-Cache. Schlüssel ist die Blocknummer innerhalb einer Datei.
#[derive(Debug)]
pub(crate) struct BlockCache {
    budget: usize,
    state: Mutex<State>,
}

// Ein Abbruch mitten in einer Änderung ist nicht beobachtbar: Die Cache-Methoden paniken nicht,
// und der Ladeabschluss läuft ohne Lock. Ohne diese Zusage verlöre `MmapIndex` `UnwindSafe`.
impl std::panic::RefUnwindSafe for BlockCache {}

impl BlockCache {
    /// Erzeugt einen Cache. Budget `0` schaltet das Zwischenspeichern ab.
    #[must_use]
    pub(crate) fn new(budget_bytes: usize) -> Self {
        Self {
            budget: budget_bytes,
            state: Mutex::new(State::default()),
        }
    }

    #[cfg(not(contextra_loom))]
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock()
    }

    #[cfg(contextra_loom)]
    fn lock(&self) -> MutexGuard<'_, State> {
        // Loom-Mutex: Vergiftung heißt nur, dass ein Modell-Thread paniert ist.
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Liefert den Block `key`; bei Fehlzugriff wird er mit `load` **ohne Lock** geladen.
    ///
    /// # Errors
    /// Reicht den Fehler von `load` unverändert weiter; er wird nicht gespeichert.
    pub(crate) fn get_or_load<E>(
        &self,
        key: u64,
        load: impl FnOnce() -> std::result::Result<Vec<u8>, E>,
    ) -> std::result::Result<Arc<Block>, E> {
        if let Some(block) = self.lock().hit(key) {
            return Ok(block);
        }
        let block = Arc::new(Block(load()?));
        let mut state = self.lock();
        // Ein anderer Thread kann denselben Block inzwischen geladen haben: dessen Kopie gilt.
        if let Some(existing) = state.hit(key) {
            return Ok(existing);
        }
        state.misses = state.misses.saturating_add(1);
        state.insert(key, Arc::clone(&block), self.budget);
        Ok(block)
    }

    /// Aktuelle Zähler.
    #[must_use]
    pub(crate) fn stats(&self) -> BlockCacheStats {
        let state = self.lock();
        BlockCacheStats {
            budget_bytes: self.budget,
            charged_bytes: state.small_bytes.saturating_add(state.main_bytes),
            blocks: state.map.len(),
            hits: state.hits,
            misses: state.misses,
            evictions: state.evictions,
        }
    }
}

/// Lauf: `RUSTFLAGS="--cfg contextra_loom" cargo test -p contextra-vector --release --lib loom_cache`
#[cfg(all(test, contextra_loom))]
mod loom_cache {
    use super::*;

    /// Zwei Leser und eine Verdrängung: richtiger Inhalt, Budget gehalten, jeder Block einmal gezählt.
    #[test]
    fn gleichzeitiges_laden_haelt_budget_und_inhalt() {
        loom::model(|| {
            let budget = ENTRY_OVERHEAD + 1;
            let cache = loom::sync::Arc::new(BlockCache::new(budget));
            let other = cache.clone();
            let thread = loom::thread::spawn(move || {
                for key in [1u64, 2] {
                    let block = other.get_or_load(key, || Ok::<_, ()>(vec![key as u8]));
                    assert_eq!(block.map(|b| b.to_vec()), Ok(vec![key as u8]));
                }
            });
            let block = cache.get_or_load(1, || Ok::<_, ()>(vec![1]));
            assert_eq!(block.map(|b| b.to_vec()), Ok(vec![1]));
            assert!(thread.join().is_ok());
            let stats = cache.stats();
            assert!(stats.charged_bytes <= budget);
            assert_eq!(stats.blocks, 1);
        });
    }
}

#[cfg(all(test, not(contextra_loom)))]
mod tests {
    use super::*;
    use std::convert::Infallible;

    const LEN: usize = 100;
    const COST: usize = LEN + ENTRY_OVERHEAD;

    fn load(cache: &BlockCache, key: u64) -> Arc<Block> {
        cache
            .get_or_load(key, || Ok::<_, Infallible>(vec![key as u8; LEN]))
            .unwrap()
    }

    #[test]
    fn budget_wird_nie_ueberschritten() {
        let cache = BlockCache::new(10 * COST);
        for i in 0..1_000u64 {
            let block = load(&cache, i % 37);
            assert_eq!(block[0], (i % 37) as u8);
            load(&cache, i % 3);
            assert!(cache.stats().charged_bytes <= 10 * COST);
        }
        assert!(cache.stats().evictions > 0);
    }

    #[test]
    fn einmaliger_scan_verdraengt_heisse_bloecke_nicht() {
        let cache = BlockCache::new(10 * COST);
        for _ in 0..3 {
            load(&cache, 1);
            load(&cache, 2);
        }
        for key in 100..200 {
            load(&cache, key);
        }
        let before = cache.stats().hits;
        load(&cache, 1);
        load(&cache, 2);
        assert_eq!(cache.stats().hits, before + 2);
    }

    #[test]
    fn ghost_treffer_fuehrt_nach_main() {
        let cache = BlockCache::new(4 * COST);
        for key in 0..5 {
            load(&cache, key);
        }
        // Block 0 ist aus Small verdrängt und steht im Ghost.
        load(&cache, 0);
        assert!(cache.lock().main.contains(&0));
    }

    #[test]
    fn budget_null_und_uebergrosse_bloecke_werden_nicht_gehalten() {
        for budget in [0, COST - 1] {
            let cache = BlockCache::new(budget);
            assert_eq!(load(&cache, 7)[0], 7);
            assert_eq!(cache.stats().blocks, 0);
            assert_eq!(cache.stats().charged_bytes, 0);
        }
    }

    #[test]
    fn ladefehler_wird_weitergereicht_und_nicht_gespeichert() {
        let cache = BlockCache::new(10 * COST);
        let err = cache.get_or_load(1, || Err::<Vec<u8>, &str>("kaputt"));
        assert_eq!(err.unwrap_err(), "kaputt");
        assert_eq!(cache.stats().blocks, 0);
        assert_eq!(load(&cache, 1)[0], 1);
    }
}
