//! Determinismus-Gate (`B-44e`, `D-185`): `AHashMap`/`AHashSet` nie mit Zufalls-Seed.
//!
//! `clippy.toml` verbietet die `new`-Konstruktoren, `default()` ist eine Trait-Methode und
//! für Clippy nicht fassbar.
//!
//! **Geprüft:** Aufrufpfade `AHashMap::default` und `AHashSet::default` (auch mit Turbofish) in
//! `crates/*/src/**`, ohne `#[cfg(test)]`-Elemente, `tests.rs` und `tests/`.
//!
//! **Nicht geprüft:** `Default` über `#[derive(Default)]`, Typannotation oder
//! `unwrap_or_default`, sowie Aufrufe in Makro-Argumenten.

// Gate-Test: Ein unlesbarer Quelltext soll ihn abbrechen.
#![allow(clippy::expect_used)]

use std::fs;
use std::path::{Path, PathBuf};
use syn::visit::{self, Visit};

#[derive(Default)]
struct Funde(usize);

fn nur_test(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("cfg")
            && a.parse_args::<syn::Path>()
                .is_ok_and(|p| p.is_ident("test"))
    })
}

impl<'ast> Visit<'ast> for Funde {
    fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
        if !nur_test(&m.attrs) {
            visit::visit_item_mod(self, m);
        }
    }

    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        if !nur_test(&f.attrs) {
            visit::visit_item_fn(self, f);
        }
    }

    fn visit_expr_path(&mut self, e: &'ast syn::ExprPath) {
        let namen: Vec<String> = e
            .path
            .segments
            .iter()
            .map(|s| s.ident.to_string())
            .collect();
        if let [.., typ, methode] = namen.as_slice() {
            if (typ == "AHashMap" || typ == "AHashSet") && methode == "default" {
                self.0 += 1;
            }
        }
        visit::visit_expr_path(self, e);
    }
}

fn funde(quelle: &str) -> usize {
    let datei = syn::parse_file(quelle).expect("Quelltext muss parsen");
    let mut f = Funde::default();
    f.visit_file(&datei);
    f.0
}

fn rust_dateien(dir: &Path, out: &mut Vec<PathBuf>) {
    for eintrag in fs::read_dir(dir).expect("Verzeichnis lesbar") {
        let pfad = eintrag.expect("Eintrag lesbar").path();
        if pfad.is_dir() {
            if !pfad.ends_with("tests") {
                rust_dateien(&pfad, out);
            }
        } else if pfad.extension().is_some_and(|e| e == "rs") && !pfad.ends_with("tests.rs") {
            out.push(pfad);
        }
    }
}

#[test]
fn gate_erkennt_default_und_uebergeht_testcode() {
    assert_eq!(funde("fn f() { let s = ahash::AHashSet::default(); }"), 1);
    assert_eq!(funde("fn f() { AHashMap::<u8, u8>::default(); }"), 1);
    assert_eq!(
        funde("#[cfg(test)] mod t { fn f() { AHashMap::default(); } }"),
        0
    );
}

#[test]
fn produktionscode_ohne_zufalls_hasher() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates");
    let mut dateien = Vec::new();
    for eintrag in fs::read_dir(&crates).expect("crates/ lesbar") {
        let src = eintrag.expect("Eintrag lesbar").path().join("src");
        if src.is_dir() {
            rust_dateien(&src, &mut dateien);
        }
    }
    assert!(dateien.len() > 100, "zu wenig Dateien: {}", dateien.len());
    let treffer: Vec<&PathBuf> = dateien
        .iter()
        .filter(|d| funde(&fs::read_to_string(d).expect("Datei lesbar")) > 0)
        .collect();
    assert!(
        treffer.is_empty(),
        "AHashMap/AHashSet::default() hat einen Zufalls-Seed, DetMap/DetSet nehmen: {treffer:#?}"
    );
}
