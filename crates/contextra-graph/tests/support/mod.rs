//! Zentrale Test-Helfer (TASKS.md F1.1): geprüfter Zugriff statt `[]`.
//! `#[track_caller]` meldet bei Fehlzugriff die Zeile des aufrufenden Tests.

use ahash::AHashMap as HashMap;
use std::fmt::Debug;
use std::hash::Hash;

#[track_caller]
pub fn at<T>(slice: &[T], index: usize) -> &T {
    let len = slice.len();
    slice
        .get(index)
        .unwrap_or_else(|| panic!("Index {index} außerhalb der Länge {len}"))
}

#[track_caller]
pub fn at_mut<T>(slice: &mut [T], index: usize) -> &mut T {
    let len = slice.len();
    slice
        .get_mut(index)
        .unwrap_or_else(|| panic!("Index {index} außerhalb der Länge {len}"))
}

#[track_caller]
pub fn value<'a, K: Eq + Hash + Debug, V>(map: &'a HashMap<K, V>, key: &K) -> &'a V {
    map.get(key)
        .unwrap_or_else(|| panic!("Schlüssel {key:?} fehlt"))
}
