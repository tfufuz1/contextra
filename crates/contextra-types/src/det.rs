//! Deterministische Hash-Container mit fest eingebautem Seed (`B-44a`, `D-185`).

#[allow(
    clippy::disallowed_types,
    reason = "B-44a/D-185: deterministische Aliase mit festem Seed über DetBuildHasher"
)]
use std::collections::{HashMap, HashSet};
use std::hash::BuildHasher;

/// Fester Seed des Hashers (Pi-Nachkommastellen, nie ändern: bestimmt die Iterationsreihenfolge).
const SEED: u64 = 0x243F_6A88_85A3_08D3;

/// Deterministischer `BuildHasher` über XXH64 mit fest eingebautem Seed (`D-185`).
///
/// XXH64 ist plattformunabhängig spezifiziert. Anders als `ahash` hängt die Ausgabe nicht
/// von Ziel-Features wie `+aes` ab, die Iterationsreihenfolge bleibt auf jeder Zielplattform
/// und in jedem Build gleich (`S4`).
#[derive(Clone, Copy, Debug, Default)]
pub struct DetBuildHasher;

impl BuildHasher for DetBuildHasher {
    type Hasher = twox_hash::XxHash64;

    #[inline]
    fn build_hasher(&self) -> Self::Hasher {
        twox_hash::XxHash64::with_seed(SEED)
    }
}

/// Deterministische Hash-Map mit festem Seed (`Default` baut sie leer).
#[allow(
    clippy::disallowed_types,
    reason = "B-44a/D-185: deterministischer Alias mit festem Seed über DetBuildHasher"
)]
pub type DetMap<K, V> = HashMap<K, V, DetBuildHasher>;

/// Deterministisches Hash-Set mit festem Seed (`Default` baut es leer).
#[allow(
    clippy::disallowed_types,
    reason = "B-44a/D-185: deterministischer Alias mit festem Seed über DetBuildHasher"
)]
pub type DetSet<T> = HashSet<T, DetBuildHasher>;

#[cfg(test)]
mod tests {
    use super::*;

    /// Goldene Reihenfolge: bricht, sobald sich Hash oder Seed ändern.
    #[test]
    fn det_hasher_liefert_feste_werte() {
        let a = DetBuildHasher.hash_one("contextra");
        assert_eq!(a, DetBuildHasher.hash_one("contextra"));
        assert_eq!(
            a, 0x55d9_e12d_4474_6ac6,
            "Hash oder Seed haben sich geändert"
        );
    }

    fn collect_sample() -> String {
        let mut map: DetMap<String, u32> = DetMap::default();
        let mut set: DetSet<String> = DetSet::default();
        for i in 0..64u32 {
            let k = format!("schluessel-{i:03}");
            map.insert(k.clone(), i);
            set.insert(k);
        }
        let map_seq: Vec<String> = map.iter().map(|(k, v)| format!("{k}={v}")).collect();
        let set_seq: Vec<String> = set.iter().cloned().collect();
        format!("MAP:{}\nSET:{}", map_seq.join(","), set_seq.join(","))
    }

    #[test]
    #[allow(
        clippy::disallowed_methods,
        reason = "Subprozess-Marker zur Prüfung der Deterministik über Prozessgrenzen"
    )]
    fn det_map_und_set_liefern_identische_iterationsfolge_ueber_zwei_prozesse() {
        if std::env::var_os("CONTEXTRA_DET_SUBPROCESS").is_some() {
            println!("{}", collect_sample());
            return;
        }
        let exe = std::env::current_exe().expect("current_exe");
        let run = || {
            let out = std::process::Command::new(&exe)
                .arg("--exact")
                .arg("det::tests::det_map_und_set_liefern_identische_iterationsfolge_ueber_zwei_prozesse")
                .arg("--nocapture")
                .env("CONTEXTRA_DET_SUBPROCESS", "1")
                .output()
                .expect("spawn child");
            assert!(out.status.success(), "child failed: {out:?}");
            String::from_utf8(out.stdout).expect("utf8")
        };
        let a = run();
        let b = run();
        assert_eq!(a, b);
    }
}
