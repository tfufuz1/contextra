//! Geshardete Copy-on-Write-Maps für die Hyperkanten-Strukturen von `GraphInner` (`N9-GRAPH-3`).
//!
//! # Zweck
//! `InnerWriteGuard::drop` veröffentlicht nach jeder Mutation einen `GraphInner`-Klon. Eine als
//! `Arc<Map>` gehaltene Map ist danach doppelt referenziert, und jedes `Arc::make_mut` kopierte
//! sie vollständig (O(E+N)). `CowShardMap` verteilt die Einträge auf 64 × 64 Shards, jeder
//! Shard ist ein eigener `Arc<BTreeMap>`.
//!
//! # Komplexität
//! - `clone`: ein `Arc`-Klon der Wurzel, O(1) in E.
//! - Mutation: klont zwei 64er-Pointer-Arrays und einen Shard (≈ E / 4096 Einträge), nie die Map.
//! - Satz-Werte (`CowSetMap`) liegen als `Arc<BTreeSet>`: der Shard-Klon kopiert nur `Arc`s,
//!   die Mutation kopiert genau die Menge des betroffenen Schlüssels (O(Grad)).
//!
//! # Determinismus
//! Shard-Zuordnung über einen festen Hasher (keine Zufallsseeds), Shards sind `BTreeMap`:
//! die Iterationsreihenfolge ist für gleiche Inhalte stets gleich (Shard-Index, dann Schlüssel).

use std::collections::{BTreeMap, BTreeSet};
use std::hash::{Hash, Hasher};
use std::sync::Arc;

const SIDE: usize = 64;

type Shard<K, V> = Arc<BTreeMap<K, V>>;
type Row<K, V> = Arc<[Option<Shard<K, V>>; SIDE]>;
type Root<K, V> = Arc<[Option<Row<K, V>>; SIDE]>;

/// Fester, seedloser Hasher für die Shard-Zuordnung.
#[derive(Default)]
struct ShardHasher(u64);

impl Hasher for ShardHasher {
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0.rotate_left(5) ^ u64::from(b)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        }
    }

    #[inline]
    fn write_u64(&mut self, v: u64) {
        self.0 = (self.0.rotate_left(5) ^ v).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    }

    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }
}

#[inline]
fn coords<K: Hash>(key: &K) -> (usize, usize) {
    let mut h = ShardHasher::default();
    key.hash(&mut h);
    let v = h.finish().wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 52; // 12 Bit
    (((v >> 6) & 63) as usize, (v & 63) as usize)
}

/// Zweistufig geshardete Copy-on-Write-Map (`BTreeMap`-Shards).
pub struct CowShardMap<K: Ord + Hash + Clone, V: Clone> {
    root: Root<K, V>,
    len: usize,
}

impl<K: Ord + Hash + Clone, V: Clone> Clone for CowShardMap<K, V> {
    fn clone(&self) -> Self {
        Self {
            root: self.root.clone(),
            len: self.len,
        }
    }
}

impl<K: Ord + Hash + Clone, V: Clone> Default for CowShardMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Ord + Hash + Clone, V: Clone> CowShardMap<K, V> {
    pub fn new() -> Self {
        Self {
            root: Arc::new(std::array::from_fn(|_| None)),
            len: 0,
        }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.len
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Anzahl belegter Plätze; ohne Kapazitätsbegriff bei `BTreeMap` gleich `len`.
    #[inline]
    pub fn capacity(&self) -> usize {
        self.len
    }

    #[inline]
    fn shard(&self, key: &K) -> Option<&BTreeMap<K, V>> {
        let (top, sub) = coords(key);
        self.root
            .get(top)?
            .as_ref()?
            .get(sub)?
            .as_ref()
            .map(|s| &**s)
    }

    #[inline]
    pub fn get(&self, key: &K) -> Option<&V> {
        self.shard(key)?.get(key)
    }

    #[inline]
    pub fn contains_key(&self, key: &K) -> bool {
        self.get(key).is_some()
    }

    /// Veränderlicher Shard; klont nur das Pfad-Array und den Shard (nie die Map).
    fn shard_mut(&mut self, key: &K) -> Option<&mut BTreeMap<K, V>> {
        let (top, sub) = coords(key);
        let row = Arc::make_mut(&mut self.root)
            .get_mut(top)?
            .get_or_insert_with(|| Arc::new(std::array::from_fn(|_| None)));
        let shard = Arc::make_mut(row)
            .get_mut(sub)?
            .get_or_insert_with(|| Arc::new(BTreeMap::new()));
        Some(Arc::make_mut(shard))
    }

    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let prev = self.shard_mut(&key)?.insert(key, value);
        if prev.is_none() {
            self.len += 1;
        }
        prev
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        if !self.contains_key(key) {
            return None;
        }
        let removed = self.shard_mut(key)?.remove(key);
        if removed.is_some() {
            self.len -= 1;
        }
        removed
    }

    /// Veränderlicher Zugriff; klont nichts, wenn der Schlüssel fehlt.
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        if !self.contains_key(key) {
            return None;
        }
        self.shard_mut(key)?.get_mut(key)
    }

    /// Eintrag mit `Default` anlegen, falls er fehlt, und veränderlich zurückgeben.
    pub fn get_or_default_mut(&mut self, key: K) -> Option<&mut V>
    where
        V: Default,
    {
        if !self.contains_key(&key) {
            self.len += 1;
        }
        Some(self.shard_mut(&key)?.entry(key).or_default())
    }

    /// Alle Einträge in deterministischer Reihenfolge (Shard-Index, dann Schlüssel).
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.root
            .iter()
            .flatten()
            .flat_map(|row| row.iter().flatten())
            .flat_map(|shard| shard.iter())
    }

    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.iter().map(|(k, _)| k)
    }

    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.iter().map(|(_, v)| v)
    }
}

/// `Schlüssel -> geordnete Menge` mit teilbaren Mengen (`Arc<BTreeSet>`).
pub struct CowSetMap<K: Ord + Hash + Clone, I: Ord + Clone> {
    map: CowShardMap<K, Arc<BTreeSet<I>>>,
}

impl<K: Ord + Hash + Clone, I: Ord + Clone> Clone for CowSetMap<K, I> {
    fn clone(&self) -> Self {
        Self {
            map: self.map.clone(),
        }
    }
}

impl<K: Ord + Hash + Clone, I: Ord + Clone> Default for CowSetMap<K, I> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Ord + Hash + Clone, I: Ord + Clone> CowSetMap<K, I> {
    pub fn new() -> Self {
        Self {
            map: CowShardMap::new(),
        }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.map.len()
    }

    #[allow(dead_code)]
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    #[inline]
    pub fn capacity(&self) -> usize {
        self.map.capacity()
    }

    #[inline]
    pub fn get(&self, key: &K) -> Option<&BTreeSet<I>> {
        self.map.get(key).map(|s| &**s)
    }

    /// Fügt `member` zur Menge von `key` hinzu.
    pub fn insert_member(&mut self, key: K, member: I) {
        if let Some(set) = self.map.get_or_default_mut(key) {
            Arc::make_mut(set).insert(member);
        }
    }

    /// Entfernt `member`; leere Mengen werden samt Schlüssel entfernt.
    pub fn remove_member(&mut self, key: &K, member: &I) {
        let now_empty = match self.map.get_mut(key) {
            Some(set) => {
                if set.contains(member) {
                    Arc::make_mut(set).remove(member);
                }
                set.is_empty()
            }
            None => return,
        };
        if now_empty {
            self.map.remove(key);
        }
    }

    /// Entfernt den Schlüssel samt Menge.
    pub fn remove_key(&mut self, key: &K) {
        self.map.remove(key);
    }

    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.map.keys()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &BTreeSet<I>)> {
        self.map.iter().map(|(k, v)| (k, &**v))
    }

    pub fn values(&self) -> impl Iterator<Item = &BTreeSet<I>> {
        self.map.values().map(|v| &**v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_roundtrip_and_clone_isolation() {
        let mut m: CowShardMap<u64, u64> = CowShardMap::new();
        for i in 0..10_000 {
            m.insert(i, i * 2);
        }
        let snap = m.clone();
        m.insert(5, 99);
        m.remove(&6);
        assert_eq!(snap.get(&5), Some(&10));
        assert_eq!(snap.get(&6), Some(&12));
        assert_eq!(m.get(&5), Some(&99));
        assert_eq!(m.get(&6), None);
        assert_eq!(m.len(), 9_999);
        assert_eq!(snap.len(), 10_000);
    }

    #[test]
    fn iteration_is_deterministic_and_complete() {
        let mut a: CowShardMap<u64, ()> = CowShardMap::new();
        let mut b: CowShardMap<u64, ()> = CowShardMap::new();
        for i in 0..500 {
            a.insert(i, ());
        }
        for i in (0..500).rev() {
            b.insert(i, ());
        }
        let ka: Vec<_> = a.keys().copied().collect();
        let kb: Vec<_> = b.keys().copied().collect();
        assert_eq!(ka, kb);
        assert_eq!(ka.len(), 500);
    }

    #[test]
    fn set_map_removes_empty_keys() {
        let mut m: CowSetMap<u64, u64> = CowSetMap::new();
        m.insert_member(1, 10);
        m.insert_member(1, 11);
        let snap = m.clone();
        m.remove_member(&1, &10);
        m.remove_member(&1, &11);
        assert!(m.get(&1).is_none());
        assert_eq!(m.len(), 0);
        assert_eq!(snap.get(&1).map(BTreeSet::len), Some(2));
    }
}
