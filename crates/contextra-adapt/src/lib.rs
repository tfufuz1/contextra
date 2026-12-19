//! Adaptive Module (SPEC 1.2). Jedes Modul liegt hinter einem Feature, das
//! standardmäßig aus ist. Aktive Wirkung auf Produktivpfade setzt die
//! Schattenpflicht `INV-ROB-8` voraus: erst Schattenlauf, dann Umschaltung.
//! Das Crate enthält nur reine Berechnungen, keine Uhr, kein I/O, keine Persistenz.
#![forbid(unsafe_code)]

#[cfg(feature = "pid")]
pub mod pid;

#[cfg(feature = "lyapunov")]
pub mod lyapunov;

#[cfg(feature = "rie-greedy")]
pub mod rie_greedy;

#[cfg(feature = "shadow-mode")]
pub mod shadow_mode;

#[cfg(feature = "drift")]
pub mod drift;

#[cfg(feature = "bandit")]
pub mod bandit;
#[cfg(feature = "flow-thompson")]
pub mod flow_thompson;

#[cfg(feature = "offpolicy")]
pub mod offpolicy;

#[cfg(test)]
mod tests {
    const CARGO_TOML: &str = include_str!("../Cargo.toml");
    const LIB_RS: &str = include_str!("lib.rs");

    /// Feature-Namen aus dem Abschnitt `[features]` (ohne `default`).
    fn feature_namen() -> Vec<&'static str> {
        CARGO_TOML
            .lines()
            .skip_while(|l| l.trim() != "[features]")
            .skip(1)
            .take_while(|l| !l.trim_start().starts_with('['))
            .filter_map(|l| l.split_once('=').map(|(k, _)| k.trim()))
            .filter(|k| !k.is_empty() && !k.starts_with('#') && *k != "default")
            .collect()
    }

    #[test]
    fn default_feature_liste_ist_leer() {
        assert!(
            CARGO_TOML
                .lines()
                .any(|l| l.replace(' ', "") == "default=[]"),
            "adaptive Module müssen standardmäßig aus sein (INV-ROB-8)"
        );
    }

    #[test]
    fn jedes_feature_blendet_genau_ein_modul_ein() {
        let namen = feature_namen();
        assert!(!namen.is_empty(), "Feature-Abschnitt nicht gefunden");
        for name in namen {
            let marker = format!("#[cfg(feature = \"{name}\")]");
            assert_eq!(
                LIB_RS.matches(&marker).count(),
                1,
                "Feature `{name}` ist nicht genau einmal in lib.rs verdrahtet"
            );
        }
    }

    #[test]
    fn crate_verbietet_unsafe() {
        assert!(LIB_RS.contains("#![forbid(unsafe_code)]"));
    }
}
