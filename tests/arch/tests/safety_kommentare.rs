//! SAFETY-Gate (R-2, I-SIMD-2): Jedes `unsafe`-Konstrukt in den Unsafe-Inseln ist begründet.
//!
//! **Geprüft:** `unsafe { … }`, `unsafe fn`-Definitionen, `unsafe impl`/`trait`/`extern` in
//! `src/**` aller [`UNSAFE_ISLANDS`].
//!
//! **Nicht geprüft:** Funktionszeigertypen `unsafe fn(…)` sowie `unsafe` in Kommentaren und
//! Strings.
//!
//! **Erfüllt**, wenn der zusammenhängende Kommentarblock unmittelbar über dem Konstrukt
//! `SAFETY:` enthält (bei `unsafe fn` und `unsafe trait` auch `# Safety`). Attribute dürfen
//! dazwischen stehen, Leerzeilen und Code beenden den Block. Eine feste Zeilenzahl gäbe es bei
//! längeren Begründungen Fehlalarme, deshalb zählt der Block.

use contextra_arch_tests::{strip_comments_and_strings, UNSAFE_ISLANDS};
use std::fs;
use std::path::{Path, PathBuf};

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// `Some(true)`: Definition, für die auch `# Safety` genügt; `Some(false)`: Block oder `impl`;
/// `None`: kein prüfpflichtiges Konstrukt. `rest` ist der Code nach dem Wort `unsafe`.
fn classify(rest: &str) -> Option<bool> {
    let rest = rest.trim_start();
    if let Some(after_fn) = rest.strip_prefix("fn") {
        // `unsafe fn(…)` ist ein Typ, `unsafe fn name` eine Definition.
        return after_fn.trim_start().starts_with(is_ident).then_some(true);
    }
    Some(rest.starts_with("trait"))
}

fn is_justified(lines: &[&str], site: usize, accepts_doc_section: bool) -> bool {
    let mut in_attribute = false;
    for line in lines.iter().take(site).rev() {
        let line = line.trim();
        if line.starts_with("//") {
            if line.contains("SAFETY:") || (accepts_doc_section && line.contains("# Safety")) {
                return true;
            }
        } else if line.starts_with("#[") {
            in_attribute = false;
        } else if line.ends_with(']') {
            // Ende eines mehrzeiligen Attributs.
            in_attribute = true;
        } else if !in_attribute {
            return false;
        }
    }
    false
}

/// Zeilennummern (ab 1) aller unbegründeten `unsafe`-Konstrukte.
fn unjustified(source: &str) -> Vec<usize> {
    let code = strip_comments_and_strings(source);
    let code_lines: Vec<&str> = code.lines().collect();
    let lines: Vec<&str> = source.lines().collect();
    let mut found = Vec::new();
    for (idx, line) in code_lines.iter().enumerate() {
        for (at, word) in line.match_indices("unsafe") {
            let before = line.get(..at).and_then(|s| s.chars().next_back());
            let rest = line.get(at + word.len()..).unwrap_or("");
            if before.is_some_and(is_ident) || rest.starts_with(is_ident) {
                continue;
            }
            if let Some(accepts_doc_section) = classify(rest) {
                if !is_justified(&lines, idx, accepts_doc_section) {
                    found.push(idx + 1);
                }
            }
        }
    }
    found
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.is_dir() {
            rust_files(&path, out)?;
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
    Ok(())
}

#[test]
fn unsafe_blocks_haben_safety_kommentar() -> Result<(), String> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates");
    let mut violations = Vec::new();
    for island in UNSAFE_ISLANDS {
        let mut files = Vec::new();
        rust_files(&crates.join(island).join("src"), &mut files)?;
        files.sort();
        for file in files {
            let source = fs::read_to_string(&file).map_err(|e| e.to_string())?;
            violations.extend(
                unjustified(&source)
                    .into_iter()
                    .map(|line| format!("{}:{line}", file.display())),
            );
        }
    }
    assert!(
        violations.is_empty(),
        "{} unsafe ohne SAFETY-Kommentar:\n{}",
        violations.len(),
        violations.join("\n")
    );
    Ok(())
}

#[test]
fn safety_gate_erkennt_verstoesse() {
    assert_eq!(unjustified("fn f() {\n    unsafe { g() }\n}"), [2]);
    assert_eq!(unjustified("unsafe fn f() {}"), [1]);
    assert_eq!(unjustified("unsafe impl Send for X {}"), [1]);
    // Leerzeile und Code trennen die Begründung ab.
    assert_eq!(unjustified("// SAFETY: a\n\nunsafe { g() }"), [3]);
    assert_eq!(unjustified("// SAFETY: a\nlet x = 1;\nunsafe { g() }"), [3]);
    // `# Safety` begründet eine Definition, keinen Block.
    assert_eq!(unjustified("/// # Safety\nunsafe { g() }"), [2]);
}

#[test]
fn safety_gate_ohne_fehlalarme() {
    for source in [
        "// SAFETY: a\nunsafe { g() }",
        "// SAFETY: lange Begründung\n// 2\n// 3\n// 4\n// 5\nunsafe { g() }",
        "// SAFETY: a\n#[inline]\n#[target_feature(enable = \"avx2\")]\nunsafe fn f() {}",
        "// SAFETY: a\n#[cfg(any(\n    unix,\n    windows\n))]\nunsafe fn f() {}",
        "/// # Safety\n/// CPU muss AVX2 melden.\npub unsafe fn f() {}",
        "struct T { k: unsafe fn(&[u8]) -> u32 }",
        "// unsafe { g() }\n/* unsafe fn f() */",
        "let s = \"unsafe { g() }\";",
        "#![allow(unsafe_code)]\n#![deny(unsafe_op_in_unsafe_fn)]",
    ] {
        assert_eq!(unjustified(source), [0usize; 0], "{source}");
    }
}

/// Wert von `pub const {name}: usize = …;` ohne Unterstriche.
fn usize_konstante(source: &str, name: &str) -> Result<usize, String> {
    let code = strip_comments_and_strings(source);
    let (wert, _) = code
        .split_once(&format!("pub const {name}: usize ="))
        .and_then(|(_, rest)| rest.split_once(';'))
        .ok_or_else(|| format!("{name} fehlt"))?;
    let wert = wert.trim();
    wert.replace('_', "")
        .parse()
        .map_err(|e| format!("{name} ist kein Literal ({wert}): {e}"))
}

/// `contextra-sys` hat keine Kante zu `contextra-types` (`may_depend_on = []`) und spiegelt die
/// Obergrenze des Tresors deshalb (`R-14`, `B-202`). Dieser Test hält beide gleich.
#[test]
fn vault_obergrenze_gleich_in_sys_und_types() -> Result<(), String> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates");
    let lies = |datei: &str| {
        let source = fs::read_to_string(crates.join(datei)).map_err(|e| format!("{datei}: {e}"))?;
        usize_konstante(&source, "MAX_LOCKED_VAULT_BYTES").map_err(|e| format!("{datei}: {e}"))
    };
    assert_eq!(
        lies("contextra-sys/src/vault.rs")?,
        lies("contextra-types/src/constants.rs")?
    );
    Ok(())
}

#[test]
fn konstantenvergleich_liest_nur_echten_code() {
    let name = "GRENZE";
    assert_eq!(
        usize_konstante("pub const GRENZE: usize = 524_288;", name),
        Ok(524_288)
    );
    assert!(usize_konstante("// pub const GRENZE: usize = 1;", name).is_err());
    assert!(usize_konstante("pub const GRENZE: usize = A * 2;", name).is_err());
}
