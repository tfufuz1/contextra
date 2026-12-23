//! `B-952`: Budget der öffentlichen Funktionen auf dem Syntaxbaum.
//!
//! Die Selbsttests arbeiten mit Quelltext-Fixtures im Speicher; die Rot-Probe legt
//! zusätzliche Funktionen nur im Speicher über die echte `lib.rs`.
#![allow(
    clippy::disallowed_methods,
    clippy::expect_used,
    clippy::panic,
    reason = "Testcode: ein Fehlschlag ist der Befund"
)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use contextra_arch_tests::public_api_ast::{analyze, Report};

// Schranken = gezählter Stand (2026-12-22, während DR2-05 läuft), ohne Spielraum. Senken ist
// immer richtig, Anheben braucht eine Begründung. Ziel der SPEC-IMPL-DR2 §6.4 (nach `B-356`
// <= 96) ist erreicht.
// Opt-in: 6 `rabitq`, 2 `adaptive-ef`.
const STANDARD_BUDGET: usize = 87;
const OPT_IN_BUDGET: usize = 8;
const HIDDEN_BUDGET: usize = 0;

/// Re-Exporte fremder Crates; ihre Funktionen zählt das Gate nicht, deshalb ist die
/// Liste festgeschrieben.
const EXTERNAL: &[&str] = &[
    "contextra_ports::Clock",
    "contextra_ports::MetricsSink",
    "contextra_ports::NoopMetricsSink",
    "contextra_ports::Rng",
    "contextra_ports::SeededRng",
    "contextra_types::ChunkSlot",
    "contextra_types::DEADLINE_CHECK_STRIDE",
    "contextra_types::DistanceMetric",
    "contextra_types::RECALL_EF_FLOOR",
    "roaring::RoaringBitmap",
];

fn vector_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/contextra-vector")
}

/// `std`, `core`, `alloc` und alle Abhängigkeiten aus der `Cargo.toml`.
fn extern_crates(manifest: &str) -> BTreeSet<String> {
    let table: toml::Table = manifest.parse().expect("Cargo.toml ist TOML");
    let mut names: BTreeSet<String> = ["std", "core", "alloc"].map(String::from).into();
    let targets = table.get("target").and_then(|t| t.as_table());
    let roots = std::iter::once(&table).chain(
        targets
            .into_iter()
            .flat_map(|t| t.values())
            .filter_map(|v| v.as_table()),
    );
    for root in roots {
        if let Some(deps) = root.get("dependencies").and_then(|d| d.as_table()) {
            names.extend(deps.keys().map(|k| k.replace('-', "_")));
        }
    }
    names
}

/// Analysiert `contextra-vector`; `append` wird im Speicher an `lib.rs` angehängt.
fn vector_report(append: &str) -> Report {
    let dir = vector_dir();
    let manifest = std::fs::read_to_string(dir.join("Cargo.toml")).expect("Cargo.toml lesbar");
    let lib = dir.join("src/lib.rs");
    let read = |path: &Path| {
        let text = std::fs::read_to_string(path).ok()?;
        Some(if path == lib {
            format!("{text}\n{append}")
        } else {
            text
        })
    };
    analyze(&read, &lib, &extern_crates(&manifest)).expect("contextra-vector analysierbar")
}

fn violations(report: &Report) -> Vec<String> {
    let mut out = Vec::new();
    for (label, set, budget) in [
        ("Standard-API", &report.standard, STANDARD_BUDGET),
        ("Opt-in-API", &report.opt_in, OPT_IN_BUDGET),
        ("doc(hidden)", &report.hidden, HIDDEN_BUDGET),
    ] {
        if set.len() > budget {
            out.push(format!("{label}: {} pub fn (> {budget})", set.len()));
        }
    }
    let allowed: BTreeSet<&str> = EXTERNAL.iter().copied().collect();
    out.extend(
        report
            .external
            .iter()
            .filter(|e| !allowed.contains(e.as_str()))
            .map(|e| format!("neuer Fremd-Re-Export: {e}")),
    );
    out
}

#[test]
fn vector_haelt_das_budget() {
    let report = vector_report("");
    for (label, set) in [
        ("standard", &report.standard),
        ("opt_in", &report.opt_in),
        ("hidden", &report.hidden),
        ("external", &report.external),
    ] {
        println!("== {label}: {}", set.len());
        for name in set {
            println!("{label} {name}");
        }
    }
    let found = violations(&report);
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn rot_probe_pub_fn_in_oeffentlichem_modul() {
    let report = vector_report("pub mod rot_probe { pub fn zusaetzlich() {} }");
    assert!(report.standard.contains("crate::rot_probe::zusaetzlich"));
    assert!(violations(&report)
        .iter()
        .any(|v| v.starts_with("Standard-API")));
}

#[test]
fn rot_probe_pub_use_aus_privatem_modul() {
    let report = vector_report(
        "mod rot_probe { pub fn zusaetzlich() {} pub fn verborgen() {} }\n\
         pub use rot_probe::zusaetzlich;",
    );
    assert!(report.standard.contains("crate::rot_probe::zusaetzlich"));
    assert!(!report.standard.contains("crate::rot_probe::verborgen"));
    assert!(violations(&report)
        .iter()
        .any(|v| v.starts_with("Standard-API")));
}

// --- Fixtures ---------------------------------------------------------------------------

fn run(files: &[(&str, &str)]) -> Result<Report, String> {
    let map: BTreeMap<PathBuf, String> = files
        .iter()
        .map(|(p, s)| (PathBuf::from(p), (*s).to_string()))
        .collect();
    let externs = ["std", "fremd"].map(String::from).into();
    analyze(&|p| map.get(p).cloned(), Path::new("src/lib.rs"), &externs)
}

fn lib(source: &str) -> Report {
    run(&[("src/lib.rs", source)]).expect("Fixture analysierbar")
}

fn names(set: &BTreeSet<String>) -> Vec<&str> {
    set.iter()
        .map(|s| s.strip_prefix("crate::").unwrap_or(s))
        .collect()
}

#[test]
fn modulbaum_datei_modrs_inline_und_path() {
    let report = run(&[
        (
            "src/lib.rs",
            "pub mod a; pub mod b; pub mod c { pub mod d; }\n\
             #[path = \"anders/x.rs\"] pub mod e;",
        ),
        ("src/a.rs", "pub mod k; #[path = \"neben.rs\"] pub mod n;"),
        ("src/a/k.rs", "pub fn in_a_k() {}"),
        ("src/neben.rs", "pub fn neben() {}"),
        ("src/b/mod.rs", "pub mod k;"),
        ("src/b/k.rs", "pub fn in_b_k() {}"),
        ("src/c/d.rs", "pub fn in_c_d() {}"),
        ("src/anders/x.rs", "pub mod y; pub fn x() {}"),
        ("src/anders/y.rs", "pub fn y() {}"),
    ])
    .expect("Fixture analysierbar");
    assert_eq!(
        names(&report.standard),
        [
            "a::k::in_a_k",
            "a::n::neben",
            "b::k::in_b_k",
            "c::d::in_c_d",
            "e::x",
            "e::y::y"
        ]
    );
}

#[test]
fn mehrzeilige_signaturen_und_sichtbarkeit() {
    let report = lib(
        "pub\n  const\n fn a() {}\n pub(crate) fn b() {} fn c() {}\n\
         mod privat { pub fn d() {} }\n\
         pub struct S; impl S { pub\n fn m(&self) {} pub(super) fn n(&self) {} }\n\
         struct P; impl P { pub fn nie(&self) {} }",
    );
    assert_eq!(names(&report.standard), ["S::m", "a"]);
}

#[test]
fn cfg_test_faellt_weg_feature_ist_opt_in() {
    let report = lib("#[cfg(test)] pub fn t() {}\n\
         #[cfg(all(test, feature = \"x\"))] pub mod fehlt_ohne_fehler;\n\
         #[cfg(any(test, feature = \"x\"))] pub fn utils() {}\n\
         #[cfg(feature = \"y\")] pub mod opt { pub fn o() {} }\n\
         #[cfg(not(test))] pub fn immer() {}\n\
         #[cfg(not(feature = \"z\"))] pub fn ohne_z() {}\n\
         #[cfg(unix)] pub fn plattform() {}\n\
         pub struct S;\n\
         #[cfg(test)] impl S { pub fn nur_test() {} }\n\
         impl S { #[cfg(feature = \"x\")] pub fn m() {} }\n\
         #[doc(hidden)] pub fn versteckt() {}");
    assert_eq!(names(&report.standard), ["immer", "ohne_z", "plattform"]);
    assert_eq!(names(&report.opt_in), ["S::m", "opt::o", "utils"]);
    assert_eq!(names(&report.hidden), ["versteckt"]);
}

#[test]
fn pub_use_aus_privaten_modulen_umbenannt_und_glob() {
    let report = lib("mod a { pub fn eins() {} pub fn verborgen() {}\n\
                  pub struct T; impl T { pub fn m() {} } }\n\
         mod b { pub fn zwei() {} pub mod tief { pub fn drei() {} } pub(crate) fn intern() {} }\n\
         mod c { pub use super::b::tief::drei as vier; }\n\
         pub use a::{eins as uno, T as U};\n\
         pub use b::*;\n\
         pub use c::vier;\n\
         pub use self::a::eins;");
    assert_eq!(
        names(&report.standard),
        ["a::T::m", "a::eins", "b::tief::drei", "b::zwei"]
    );
}

#[test]
fn inhaerente_methoden_oeffentlicher_typen() {
    let report = lib(
        "mod m { pub struct Zurueck; pub struct Feld; pub struct Nie;\n\
                  impl Zurueck { pub fn z(&self) {} }\n\
                  impl Feld { pub fn f(&self) {} }\n\
                  impl Nie { pub fn n(&self) {} } }\n\
         mod impls { impl crate::S { pub fn fern(&self) {} } }\n\
         pub struct S { pub feld: m::Feld, privat: m::Nie }\n\
         pub struct G<T>(T);\n\
         impl G<u8> { pub fn neu() {} } impl G<u16> { pub fn neu() {} }\n\
         pub type A = S; impl A { pub fn alias(&self) {} }\n\
         pub fn gib() -> Option<m::Zurueck> { None }\n\
         impl Clone for S { fn clone(&self) -> Self { loop {} } }",
    );
    assert_eq!(
        names(&report.standard),
        [
            "G<u16>::neu",
            "G<u8>::neu",
            "S::alias",
            "S::fern",
            "gib",
            "m::Feld::f",
            "m::Zurueck::z"
        ]
    );
}

#[test]
fn fremde_re_exporte_werden_ausgewiesen() {
    let report = lib("pub use fremd::Typ; pub use fremd::modul::*;");
    assert_eq!(
        report.external.iter().collect::<Vec<_>>(),
        ["fremd::Typ", "fremd::modul::*"]
    );
}

#[test]
fn nicht_aufloesbares_ist_ein_fehler() {
    for source in [
        "pub mod fehlt;",
        "pub use unbekannt::f;",
        "mod a {} pub use a::fehlt;",
        "include!(\"x.rs\");",
        "macro_rules! m { () => { pub fn f() {} } } m!();",
        "macro_rules! m { ($i:item) => { $i } } m!(pub fn f() {});",
        "pub struct S; impl S { fremd::erzeuge!(); }",
        "#[erzeuge_funktionen] pub struct S;",
        "#[cfg_attr(unix, path = \"u.rs\")] pub mod x {}",
        "pub struct S; const _: () = { impl S { pub fn f() {} } };",
        "pub struct S; fn f() { impl S { pub fn g() {} } }",
        "impl Fehlt { pub fn f() {} }",
        "pub fn (",
    ] {
        assert!(
            run(&[("src/lib.rs", source)]).is_err(),
            "kein Fehler: {source}"
        );
    }
}

#[test]
fn harmlose_makros_brechen_nicht() {
    let report = lib("macro_rules! m { ($t:ty) => { impl Clone for $t {} } }\n\
         pub struct S; m!(S); thread_local!(static X: u8 = 0); pub fn f() {}");
    assert_eq!(names(&report.standard), ["f"]);
}

/// `B-356`: Der Index schreibt keine Dateien. `contextra-sys` ist nur noch Dev-Dependency
/// (Allokationszähler); die Ausnahme in `ALLOWLIST` darf keine Produktionskante verdecken.
#[test]
fn vector_hat_keine_produktionskante_zu_sys() {
    let manifest = std::fs::read_to_string(vector_dir().join("Cargo.toml")).expect("Cargo.toml");
    assert!(!extern_crates(&manifest).contains("contextra_sys"));
}
