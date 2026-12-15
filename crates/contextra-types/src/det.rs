//! Deterministische Hash-Container mit fest eingebautem Seed (`B-44a`, `D-185`).

#[allow(
    clippy::disallowed_types,
    reason = "B-44a/D-185: deterministische Aliase mit festem Seed über DetBuildHasher"
)]
use std::collections::{HashMap, HashSet};
use std::hash::BuildHasher;

const SEED_0: u64 = 0x243F_6A88_85A3_08D3;
const SEED_1: u64 = 0x1319_8A2E_0370_7344;
const SEED_2: u64 = 0xA409_3822_299F_31D0;
const SEED_3: u64 = 0x082E_FA98_EC4E_6C89;

/// Deterministischer `BuildHasher` über `ahash` mit fest eingebautem Seed (`D-185`).
#[derive(Clone, Copy, Debug, Default)]
pub struct DetBuildHasher;

impl BuildHasher for DetBuildHasher {
    type Hasher = ahash::AHasher;

    #[inline]
    fn build_hasher(&self) -> Self::Hasher {
        ahash::RandomState::with_seeds(SEED_0, SEED_1, SEED_2, SEED_3).build_hasher()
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
