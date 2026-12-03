//! Architekturprüfungen für das Contextra-Workspace.
//!
//! - Ring-Regel (`docs/SPEC.md` §3.1, `capabilities.toml`): Eine Abhängigkeit darf nie auf einen
//!   höheren Ring zeigen. Ring 0 darf `tokio` nicht enthalten. Tooling-Crates dürfen nicht von
//!   Produktcrates referenziert werden.
//! - Unsafe-Regel (`docs/SPEC.md` §4 `R-2`): `unsafe` steht nur in den Unsafe-Inseln. Jeder
//!   `unsafe`-Block dort trägt einen `// SAFETY:`-Kommentar. Alle übrigen Crates setzen
//!   `forbid(unsafe_code)`.
//!
//! Die Ring-Zuordnung folgt `docs/SPEC.md` §3.1 (`MSA v3.2`) und `capabilities.toml`.
//! `contextra-engine` liegt in Ring 3.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Ring {
    Ring0 = 0,
    Ring1 = 1,
    Ring2 = 2,
    Ring3 = 3,
    Ring4 = 4,
    Tooling = 99,
}

/// Ring-Zuordnung je Workspace-Crate (SPEC §3.1 & capabilities.toml).
pub const RING_TABLE: &[(&str, Ring)] = &[
    ("contextra-types", Ring::Ring0),
    ("contextra-ports", Ring::Ring0),
    ("contextra-sync", Ring::Ring0),
    ("contextra-sys", Ring::Ring0),
    ("contextra-simd", Ring::Ring0),
    ("contextra-mvcc", Ring::Ring0),
    ("contextra-crypto", Ring::Ring0),
    ("contextra-vector", Ring::Ring0),
    ("contextra-text", Ring::Ring0),
    ("contextra-graph", Ring::Ring0),
    ("contextra-rank", Ring::Ring0),
    ("contextra-store", Ring::Ring1),
    ("contextra-checkpoint", Ring::Ring1),
    ("contextra-infer-ollama", Ring::Ring2),
    ("contextra-infer-onnx", Ring::Ring2),
    ("contextra-engine", Ring::Ring3),
    ("contextra-db", Ring::Ring3),
    ("contextra", Ring::Ring4),
    ("contextra-mcp", Ring::Ring4),
    ("contextra-gui", Ring::Ring4),
    ("contextra-cli", Ring::Ring4),
    ("contextra-testkit", Ring::Tooling),
    ("contextra-bench", Ring::Tooling),
];

/// Crates, in denen `unsafe` erlaubt ist (NFR-2).
pub const UNSAFE_ISLANDS: &[&str] = &["contextra-sys", "contextra-simd"];

/// Temporäre Ausnahmen von der Ring-Regel (bis jeweiliges Rückbau-WP abgeschlossen).
pub const ALLOWLIST: &[(&str, &str)] = &[
    ("contextra-text", "tokio"), // Übergangs-Altlast in erasure.rs, Abbau in R0.3a
];

#[derive(Debug, Clone)]
pub struct Krate {
    pub name: String,
    pub dir: PathBuf,
    /// Namen der normalen Abhängigkeiten (`[dependencies]`, nicht dev/build).
    pub deps: Vec<String>,
}

pub fn ring_of(name: &str) -> Option<Ring> {
    RING_TABLE.iter().find(|(n, _)| *n == name).map(|(_, r)| *r)
}

/// Liest `crates/*/Cargo.toml` aus dem Workspace-Root und sammelt Name und normale Abhängigkeiten.
pub fn load_crates(root: &Path) -> Result<Vec<Krate>, String> {
    let crates_dir = root.join("crates");
    let entries = fs::read_dir(&crates_dir).map_err(|e| {
        format!(
            "crates-Verzeichnis nicht lesbar ({}): {e}",
            crates_dir.display()
        )
    })?;
    let mut out = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("Verzeichniseintrag: {e}"))?;
        let dir = entry.path();
        let manifest = dir.join("Cargo.toml");
        if !manifest.is_file() {
            continue;
        }
        let text = fs::read_to_string(&manifest)
            .map_err(|e| format!("{} nicht lesbar: {e}", manifest.display()))?;
        let doc: toml::Table = text
            .parse()
            .map_err(|e| format!("{} ist kein gültiges TOML: {e}", manifest.display()))?;
        let name = doc
            .get("package")
            .and_then(|p| p.get("name"))
            .and_then(|n| n.as_str())
            .ok_or_else(|| format!("{}: [package].name fehlt", manifest.display()))?
            .to_string();
        let deps = doc
            .get("dependencies")
            .and_then(|d| d.as_table())
            .map(|t| {
                t.iter()
                    .map(|(key, val)| {
                        // Umbenannte Abhängigkeiten: `alias = { package = "echter-name" }`
                        val.get("package")
                            .and_then(|p| p.as_str())
                            .unwrap_or(key.as_str())
                            .to_string()
                    })
                    .collect()
            })
            .unwrap_or_default();
        out.push(Krate { name, dir, deps });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

/// Prüft die Ring-Regeln. Gibt eine Liste von Verstößen zurück, leer bedeutet bestanden.
pub fn check_layering(crates: &[Krate]) -> Vec<String> {
    let mut violations = Vec::new();
    for krate in crates {
        let Some(my_ring) = ring_of(&krate.name) else {
            violations.push(format!("{}: nicht in RING_TABLE eingetragen", krate.name));
            continue;
        };
        for dep in &krate.deps {
            if ALLOWLIST
                .iter()
                .any(|(from, to)| *from == krate.name && *to == dep)
            {
                continue;
            }
            if my_ring == Ring::Ring0 && dep == "tokio" {
                violations.push(format!(
                    "Ring 0 verletzt: {} hängt von tokio ab",
                    krate.name
                ));
                continue;
            }
            let Some(dep_ring) = ring_of(dep) else {
                continue; // externe Crates sind hier nicht relevant
            };
            if my_ring == Ring::Tooling {
                continue;
            }
            if dep_ring == Ring::Tooling {
                violations.push(format!(
                    "{} ({:?}) hängt von Tooling-Crate {} ab",
                    krate.name, my_ring, dep
                ));
            } else if dep_ring > my_ring {
                violations.push(format!(
                    "{} ({:?}) hängt von höherem Ring ab: {} ({:?})",
                    krate.name, my_ring, dep, dep_ring
                ));
            }
        }
    }
    violations
}

/// Prüft `capabilities.toml`-Kanten (`may_depend_on`) und `unsafe_island`-Flags
/// für alle Workspace-Crates.
pub fn check_capabilities(root: &Path, crates: &[Krate]) -> Result<Vec<String>, String> {
    let caps_path = root.join("capabilities.toml");
    let caps_text = fs::read_to_string(&caps_path)
        .map_err(|e| format!("{} nicht lesbar: {e}", caps_path.display()))?;
    let caps: toml::Table = caps_text
        .parse()
        .map_err(|e| format!("{} ist kein gültiges TOML: {e}", caps_path.display()))?;

    let ws_path = root.join("Cargo.toml");
    let ws_text = fs::read_to_string(&ws_path)
        .map_err(|e| format!("{} nicht lesbar: {e}", ws_path.display()))?;
    let ws: toml::Table = ws_text
        .parse()
        .map_err(|e| format!("{} ist kein gültiges TOML: {e}", ws_path.display()))?;
    let members: BTreeSet<String> = ws
        .get("workspace")
        .and_then(|w| w.get("members"))
        .and_then(|m| m.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();

    check_capabilities_tables(&caps, &members, root, crates)
}

fn check_capabilities_tables(
    caps: &toml::Table,
    members: &BTreeSet<String>,
    root: &Path,
    crates: &[Krate],
) -> Result<Vec<String>, String> {
    let crate_entries = caps
        .get("crates")
        .and_then(|c| c.as_table())
        .ok_or_else(|| "capabilities.toml: [crates] Tabelle fehlt".to_string())?;

    let mut violations = Vec::new();
    for krate in crates {
        let rel_dir = krate
            .dir
            .strip_prefix(root)
            .unwrap_or(&krate.dir)
            .to_string_lossy()
            .replace('\\', "/");
        let is_workspace_member = members.contains(&rel_dir);

        let Some(entry) = crate_entries.get(&krate.name).and_then(|v| v.as_table()) else {
            if is_workspace_member {
                violations.push(format!(
                    "{}: Workspace-Member fehlt in capabilities.toml",
                    krate.name
                ));
            }
            continue;
        };

        let allowed: BTreeSet<&str> = entry
            .get("may_depend_on")
            .and_then(|v| v.as_array())
            .map(|arr| arr.iter().filter_map(|item| item.as_str()).collect())
            .unwrap_or_default();

        for dep in &krate.deps {
            if dep.starts_with("contextra") && !allowed.contains(dep.as_str()) {
                violations.push(format!(
                    "{}: interne Abhängigkeit '{}' fehlt in capabilities.toml may_depend_on",
                    krate.name, dep
                ));
            }
        }

        let expected_island = UNSAFE_ISLANDS.contains(&krate.name.as_str());
        match entry.get("unsafe_island").and_then(|v| v.as_bool()) {
            Some(actual) if actual == expected_island => {}
            Some(actual) => violations.push(format!(
                "{}: capabilities.toml unsafe_island={actual} weicht von UNSAFE_ISLANDS ({expected_island}) ab",
                krate.name
            )),
            None => violations.push(format!(
                "{}: capabilities.toml unsafe_island fehlt oder ist kein bool",
                krate.name
            )),
        }
    }

    Ok(violations)
}

fn is_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Entfernt Kommentare (`//`, verschachtelte `/* ... */`) sowie String- und Zeichenliterale
/// aus Rust-Quelltext unter Erhalt aller Zeilenumbrüche, damit Zeilennummern exakt bleiben.
pub fn strip_comments_and_strings(src: &str) -> String {
    let bytes = src.as_bytes();
    let len = bytes.len();
    let mut out = Vec::with_capacity(len);
    let mut i = 0;

    while let Some(&b) = bytes.get(i) {
        // Zeilenkommentar // ...
        if b == b'/' && bytes.get(i + 1) == Some(&b'/') {
            while let Some(&cb) = bytes.get(i) {
                if cb == b'\n' {
                    break;
                }
                out.push(b' ');
                i += 1;
            }
            continue;
        }

        // Verschachtelter Blockkommentar /* ... */
        if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
            out.push(b' ');
            out.push(b' ');
            i += 2;
            let mut depth = 1usize;
            while depth > 0 {
                let Some(&cb) = bytes.get(i) else {
                    break;
                };
                if cb == b'/' && bytes.get(i + 1) == Some(&b'*') {
                    depth += 1;
                    out.push(b' ');
                    out.push(b' ');
                    i += 2;
                } else if cb == b'*' && bytes.get(i + 1) == Some(&b'/') {
                    depth -= 1;
                    out.push(b' ');
                    out.push(b' ');
                    i += 2;
                } else {
                    out.push(if cb == b'\n' { b'\n' } else { b' ' });
                    i += 1;
                }
            }
            continue;
        }

        let prev_is_ident = i > 0 && bytes.get(i - 1).copied().is_some_and(is_ident_byte);

        // Raw-String: r"...", r#"..."#, br#"..."#, cr#"..."#
        let raw_prefix = if !prev_is_ident && b == b'r' {
            Some(1usize)
        } else if !prev_is_ident && (b == b'b' || b == b'c') && bytes.get(i + 1) == Some(&b'r') {
            Some(2usize)
        } else {
            None
        };
        if let Some(plen) = raw_prefix {
            let mut hashes = 0usize;
            while bytes.get(i + plen + hashes) == Some(&b'#') {
                hashes += 1;
            }
            if bytes.get(i + plen + hashes) == Some(&b'"') {
                let header_len = plen + hashes + 1;
                out.extend(std::iter::repeat_n(b' ', header_len));
                i += header_len;
                while let Some(&sb) = bytes.get(i) {
                    if sb == b'"' {
                        let mut matched_hashes = 0usize;
                        while matched_hashes < hashes
                            && bytes.get(i + 1 + matched_hashes) == Some(&b'#')
                        {
                            matched_hashes += 1;
                        }
                        if matched_hashes == hashes {
                            out.extend(std::iter::repeat_n(b' ', 1 + hashes));
                            i += 1 + hashes;
                            break;
                        }
                    }
                    out.push(if sb == b'\n' { b'\n' } else { b' ' });
                    i += 1;
                }
                continue;
            }
        }

        // Normales String-Literal: "...", b"...", c"..."
        let str_prefix = if b == b'"' {
            Some(1usize)
        } else if !prev_is_ident && (b == b'b' || b == b'c') && bytes.get(i + 1) == Some(&b'"') {
            Some(2usize)
        } else {
            None
        };
        if let Some(plen) = str_prefix {
            out.extend(std::iter::repeat_n(b' ', plen));
            i += plen;
            while let Some(&sb) = bytes.get(i) {
                if sb == b'\\' {
                    out.push(b' ');
                    i += 1;
                    if let Some(&esc) = bytes.get(i) {
                        out.push(if esc == b'\n' { b'\n' } else { b' ' });
                        i += 1;
                    }
                } else if sb == b'"' {
                    out.push(b' ');
                    i += 1;
                    break;
                } else {
                    out.push(if sb == b'\n' { b'\n' } else { b' ' });
                    i += 1;
                }
            }
            continue;
        }

        // Char-Literal vs. Lifetime: 'x', '\'', '\u{...}', b'x'
        let char_prefix = if b == b'\'' {
            Some(1usize)
        } else if !prev_is_ident && b == b'b' && bytes.get(i + 1) == Some(&b'\'') {
            Some(2usize)
        } else {
            None
        };
        if let Some(plen) = char_prefix {
            let body_start = i + plen;
            if bytes.get(body_start) == Some(&b'\\') {
                // Escaped char literal on the same line: find closing '\'' within 12 bytes
                let mut end = body_start + 2;
                let max_end = (body_start + 14).min(len);
                let mut found = None;
                while end < max_end {
                    let Some(&cb) = bytes.get(end) else {
                        break;
                    };
                    if cb == b'\n' {
                        break;
                    }
                    if cb == b'\'' {
                        found = Some(end + 1);
                        break;
                    }
                    end += 1;
                }
                if let Some(next_i) = found {
                    out.extend(std::iter::repeat_n(b' ', next_i - i));
                    i = next_i;
                    continue;
                }
            } else if let Some(ch) = src.get(body_start..).and_then(|s| s.chars().next()) {
                let ch_len = ch.len_utf8();
                if ch != '\'' && ch != '\n' && bytes.get(body_start + ch_len) == Some(&b'\'') {
                    let total = plen + ch_len + 1;
                    out.extend(std::iter::repeat_n(b' ', total));
                    i += total;
                    continue;
                }
            }
        }

        out.push(b);
        i += 1;
    }

    String::from_utf8(out).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())
}

/// Prüft die Unsafe-Regel. Gibt eine Liste von Verstößen zurück, leer bedeutet bestanden.
pub fn check_unsafe(root: &Path, crates: &[Krate]) -> Vec<String> {
    let mut violations = Vec::new();
    for krate in crates {
        let island = UNSAFE_ISLANDS.contains(&krate.name.as_str());
        let lib_rs = krate.dir.join("src").join("lib.rs");
        if !island {
            match fs::read_to_string(&lib_rs) {
                Ok(text) if text.contains("forbid(unsafe_code)") => {}
                Ok(_) => violations.push(format!(
                    "{}: src/lib.rs setzt kein forbid(unsafe_code)",
                    krate.name
                )),
                Err(e) => violations.push(format!("{}: src/lib.rs nicht lesbar: {e}", krate.name)),
            }
        }
        let mut files = Vec::new();
        collect_rs_files(&krate.dir.join("src"), &mut files);
        for file in files {
            let Ok(raw_text) = fs::read_to_string(&file) else {
                continue;
            };
            let raw_lines: Vec<&str> = raw_text.lines().collect();
            let stripped = strip_comments_and_strings(&raw_text);
            let lines: Vec<&str> = stripped.lines().collect();
            for (idx, line) in lines.iter().enumerate() {
                let code = line.trim();
                if code.is_empty() {
                    continue;
                }
                let is_block = code.contains("unsafe {") || code.ends_with("unsafe");
                let is_fn = code.contains("unsafe fn")
                    || code.contains("unsafe impl")
                    || code.contains("unsafe trait");
                if !is_block && !is_fn {
                    continue;
                }
                let rel = file.strip_prefix(root).unwrap_or(&file).display();
                if !island {
                    violations.push(format!(
                        "{}:{}: unsafe in Nicht-Insel {}",
                        rel,
                        idx + 1,
                        krate.name
                    ));
                    continue;
                }
                if is_block {
                    // SAFETY-Kommentare stehen bei mehrzeiligen Begründungen bis zu 6 Zeilen darüber.
                    let start = idx.saturating_sub(6);
                    let has_safety = raw_lines
                        .get(start..idx)
                        .map(|ctx| ctx.iter().any(|l| l.contains("SAFETY:")))
                        .unwrap_or(false);
                    if !has_safety {
                        violations.push(format!(
                            "{}:{}: unsafe-Block ohne // SAFETY:",
                            rel,
                            idx + 1
                        ));
                    }
                }
            }
        }
    }
    violations
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_rs_files(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn krate(name: &str, deps: &[&str]) -> Krate {
        Krate {
            name: name.to_string(),
            dir: PathBuf::from("/nonexistent"),
            deps: deps.iter().map(|d| d.to_string()).collect(),
        }
    }

    #[test]
    fn erkennt_aufwaerts_abhaengigkeit() {
        let v = check_layering(&[krate("contextra-types", &["contextra-store"])]);
        assert_eq!(v.len(), 1, "{v:?}");
    }

    #[test]
    fn erkennt_tokio_in_ring0() {
        let v = check_layering(&[krate("contextra-ports", &["tokio"])]);
        assert_eq!(v.len(), 1, "{v:?}");
    }

    #[test]
    fn erlaubt_abwaerts_abhaengigkeit() {
        let v = check_layering(&[krate(
            "contextra-db",
            &["contextra-engine", "contextra-types"],
        )]);
        assert!(v.is_empty(), "{v:?}");
    }

    #[test]
    fn strip_comments_and_strings_ignoriert_falschpositive_und_erhaelt_zeilen() {
        let src = concat!(
            "// unsafe { in line comment }\n",
            "/* unsafe { in block /* nested unsafe fn */ comment } */\n",
            "const S: &str = \"unsafe { in string }\";\n",
            "const R: &str = r#\"unsafe { in raw string }\"#;\n",
            "fn f<'a>(_x: &'a str) { let _c = '\"'; }\n",
            "unsafe { real_block(); }\n",
        );
        let stripped = strip_comments_and_strings(src);
        let lines: Vec<&str> = stripped.lines().collect();
        assert_eq!(lines.len(), 6);
        assert!(lines
            .get(0..5)
            .is_some_and(|slice| slice.iter().all(|l| !l.contains("unsafe"))));
        assert!(lines.get(5).is_some_and(|l| l.trim().contains("unsafe {")));
    }

    #[test]
    fn capabilities_erkennt_verbotene_interne_abhaengigkeit() -> Result<(), String> {
        let caps: toml::Table = r#"
[crates.contextra-types]
unsafe_island = false
may_depend_on = []
"#
        .parse()
        .map_err(|e| format!("TOML parse: {e}"))?;
        let members = BTreeSet::from(["crates/contextra-types".to_string()]);
        let crates = [Krate {
            name: "contextra-types".to_string(),
            dir: PathBuf::from("/ws/crates/contextra-types"),
            deps: vec!["contextra-store".to_string()],
        }];
        let v = check_capabilities_tables(&caps, &members, Path::new("/ws"), &crates)?;
        assert_eq!(v.len(), 1, "{v:?}");
        assert!(
            v.first().is_some_and(|msg| msg.contains("contextra-store")),
            "{v:?}"
        );
        Ok(())
    }
}
