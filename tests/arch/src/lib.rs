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
#![allow(
    clippy::disallowed_methods,
    reason = "D-93 gilt für Produktionscode; Tests werten Ok/Err gezielt aus"
)]

pub mod public_api_ast;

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
    ("contextra-sys", Ring::Ring0),
    ("contextra-simd", Ring::Ring0),
    ("contextra-crypto", Ring::Ring0),
    ("contextra-vector", Ring::Ring0),
    ("contextra-text", Ring::Ring0),
    ("contextra-store", Ring::Ring1),
    ("contextra-infer-http", Ring::Ring2),
    ("contextra-ingest", Ring::Ring2),
    ("contextra-engine", Ring::Ring3),
    ("contextra", Ring::Ring4),
    ("contextra-mcp", Ring::Ring4),
    ("contextra-cli", Ring::Ring4),
    ("contextra-testkit", Ring::Tooling),
    ("contextra-bench", Ring::Tooling),
];

/// Crates, in denen `unsafe` erlaubt ist (NFR-2).
pub const UNSAFE_ISLANDS: &[&str] = &["contextra-sys", "contextra-simd"];

/// Befristete Ausnahme von Ring- und Capability-Regeln (F4-07). Jede Ausnahme braucht eine
/// Begründung und ein Ablaufdatum; nach `bis` ist sie rot. Entscheidungen über die Kanten trifft
/// der Auftraggeber (`capabilities.toml` ist für diesen Schritt gesperrt).
#[derive(Debug, Clone, Copy)]
pub struct Ausnahme {
    pub von: &'static str,
    pub nach: &'static str,
    pub grund: &'static str,
    /// Letzter gültiger Tag im Format `YYYY-MM-DD`.
    pub bis: &'static str,
}

const AUSNAHME_BIS: &str = "2027-04-30";

const HARNESS_GRUND: &str = "Test-Harness contextra-testkit als Dev-Dependency; in capabilities.toml may_depend_on nicht eingetragen. Auftraggeber entscheidet: Kante zulassen oder Harness auslagern.";
const TOKIO_DEV_GRUND: &str = "tokio nur als Dev-Dependency fuer async-Tests in einer Ring-0-Crate. Auftraggeber entscheidet: Dev-Kante zulassen oder Tests verschieben.";

/// Offene Ausnahmen (Stand F4-07). Abschluss erst nach Auftraggeber-Entscheidung.
pub const ALLOWLIST: &[Ausnahme] = &[
    Ausnahme {
        von: "contextra-crypto",
        nach: "contextra-testkit",
        grund: HARNESS_GRUND,
        bis: AUSNAHME_BIS,
    },
    Ausnahme {
        von: "contextra-engine",
        nach: "contextra-testkit",
        grund: HARNESS_GRUND,
        bis: AUSNAHME_BIS,
    },
    Ausnahme {
        von: "contextra-store",
        nach: "contextra-testkit",
        grund: HARNESS_GRUND,
        bis: AUSNAHME_BIS,
    },
    Ausnahme {
        von: "contextra-sys",
        nach: "contextra-testkit",
        grund: HARNESS_GRUND,
        bis: AUSNAHME_BIS,
    },
    Ausnahme {
        von: "contextra-crypto",
        nach: "tokio",
        grund: TOKIO_DEV_GRUND,
        bis: AUSNAHME_BIS,
    },
    Ausnahme {
        von: "contextra-ports",
        nach: "tokio",
        grund: TOKIO_DEV_GRUND,
        bis: AUSNAHME_BIS,
    },
    Ausnahme {
        von: "contextra-vector",
        nach: "contextra-sys",
        grund: "nur Dev-Dependency (CountingAlloc in den Allokationstests); die Produktionskante sperrt public_api_gate::vector_hat_keine_produktionskante_zu_sys",
        bis: AUSNAHME_BIS,
    },
    Ausnahme {
        von: "contextra-vector",
        nach: "tokio",
        grund: TOKIO_DEV_GRUND,
        bis: AUSNAHME_BIS,
    },
];

/// Tage seit 1970-01-01 für ein gregorianisches Datum (Howard-Hinnant-Algorithmus, ohne Zeitbibliothek).
fn tage_seit_epoche(jahr: i64, monat: i64, tag: i64) -> i64 {
    let y = if monat <= 2 { jahr - 1 } else { jahr };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if monat > 2 { monat - 3 } else { monat + 9 };
    let doy = (153 * mp + 2) / 5 + tag - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Parst `YYYY-MM-DD` zu Tagen seit Epoche; `None` bei ungültigem Format.
pub fn parse_datum(s: &str) -> Option<i64> {
    let parts: Vec<&str> = s.split('-').collect();
    match parts.as_slice() {
        [j, m, t] => {
            let (Ok(jahr), Ok(monat), Ok(tag)) =
                (j.parse::<i64>(), m.parse::<i64>(), t.parse::<i64>())
            else {
                return None;
            };
            if (1..=12).contains(&monat) && (1..=31).contains(&tag) {
                Some(tage_seit_epoche(jahr, monat, tag))
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Heutiger Tag seit Epoche. Nur für die Ablaufprüfung der Ausnahmen: der Arch-Crate hat keinen
/// Clock-Port, und dies ist kein Messzeitpunkt im Produktionspfad.
#[allow(clippy::disallowed_methods)]
fn heute_tage() -> i64 {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    i64::try_from(secs / 86_400).unwrap_or(0)
}

/// Gilt eine nicht abgelaufene Ausnahme für kante `von -> nach`?
pub fn ausnahme_gilt(von: &str, nach: &str) -> bool {
    let heute = heute_tage();
    ALLOWLIST.iter().any(|a| {
        a.von == von && a.nach == nach && parse_datum(a.bis).is_some_and(|bis| heute <= bis)
    })
}

/// Verstöße in der Ausnahmeliste selbst: abgelaufen, ungültiges Datum oder ohne Begründung.
pub fn ausnahme_verstoesse() -> Vec<String> {
    verstoesse_mit(ALLOWLIST, heute_tage())
}

fn verstoesse_mit(liste: &[Ausnahme], heute: i64) -> Vec<String> {
    let mut out = Vec::new();
    for a in liste {
        if a.grund.trim().is_empty() {
            out.push(format!("Ausnahme {}->{}: Begründung fehlt", a.von, a.nach));
        }
        match parse_datum(a.bis) {
            None => out.push(format!(
                "Ausnahme {}->{}: Ablaufdatum '{}' ungültig (YYYY-MM-DD)",
                a.von, a.nach, a.bis
            )),
            Some(bis) if heute > bis => out.push(format!(
                "Ausnahme {}->{} abgelaufen (bis {})",
                a.von, a.nach, a.bis
            )),
            Some(_) => {}
        }
    }
    out
}

#[derive(Debug, Clone)]
pub struct Krate {
    pub name: String,
    pub dir: PathBuf,
    /// Namen aller Abhängigkeiten: `[dependencies]`, `[dev-dependencies]`,
    /// `[build-dependencies]` und `[target.*.…]` (F4-07: alle Abhängigkeitsarten).
    pub deps: Vec<String>,
}

pub fn ring_of(name: &str) -> Option<Ring> {
    RING_TABLE.iter().find(|(n, _)| *n == name).map(|(_, r)| *r)
}

/// Abhängigkeitstabellen, die geprüft werden (F4-07).
const DEP_TABLES: &[&str] = &["dependencies", "dev-dependencies", "build-dependencies"];

/// Verzeichnisse, in denen Workspace-Crates liegen: `crates/*` und `benchmarks/*`.
const CRATE_PARENTS: &[&str] = &["crates", "benchmarks"];

/// Sammelt die Paketnamen aller Abhängigkeiten eines Manifests, unabhängig von der Art.
pub fn collect_dep_names(doc: &toml::Table) -> Vec<String> {
    fn push_all(out: &mut Vec<String>, table: &toml::Table) {
        for (key, val) in table {
            // Umbenannte Abhängigkeiten: `alias = { package = "echter-name" }`
            let name = val
                .get("package")
                .and_then(|p| p.as_str())
                .unwrap_or(key.as_str());
            out.push(name.to_string());
        }
    }
    fn push_kinds(out: &mut Vec<String>, spec: &toml::Table) {
        for table in DEP_TABLES {
            if let Some(t) = spec.get(*table).and_then(|d| d.as_table()) {
                push_all(out, t);
            }
        }
    }

    let mut out = Vec::new();
    push_kinds(&mut out, doc);
    if let Some(targets) = doc.get("target").and_then(|t| t.as_table()) {
        for (_cfg, spec) in targets {
            if let Some(spec) = spec.as_table() {
                push_kinds(&mut out, spec);
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

/// Liest `crates/*/Cargo.toml` und `benchmarks/*/Cargo.toml` aus dem Workspace-Root und sammelt
/// Name und alle Abhängigkeiten. `crates/` ist Pflicht; `benchmarks/` darf fehlen.
pub fn load_crates(root: &Path) -> Result<Vec<Krate>, String> {
    let mut out = Vec::new();
    for parent in CRATE_PARENTS {
        let dir_root = root.join(parent);
        if *parent != "crates" && !dir_root.is_dir() {
            continue;
        }
        let entries = fs::read_dir(&dir_root).map_err(|e| {
            format!(
                "{parent}-Verzeichnis nicht lesbar ({}): {e}",
                dir_root.display()
            )
        })?;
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
            let deps = collect_dep_names(&doc);
            out.push(Krate { name, dir, deps });
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

/// Prüft die Ring-Regeln. Gibt eine Liste von Verstößen zurück, leer bedeutet bestanden.
pub fn check_layering(crates: &[Krate]) -> Vec<String> {
    let mut violations = ausnahme_verstoesse();
    for krate in crates {
        let Some(my_ring) = ring_of(&krate.name) else {
            violations.push(format!("{}: nicht in RING_TABLE eingetragen", krate.name));
            continue;
        };
        for dep in &krate.deps {
            if dep == &krate.name {
                continue; // Selbstbezug (Feature-Test-Konstrukt in Dev-Dependencies)
            }
            if ausnahme_gilt(&krate.name, dep) {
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
            if dep == &krate.name || ausnahme_gilt(&krate.name, dep) {
                continue;
            }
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

/// Cargo-Verzeichnisse neben `src/`, deren Code in Nicht-Inseln ebenfalls ohne `unsafe` auskommt.
/// `forbid(unsafe_code)` in `src/lib.rs` wirkt dort nicht (eigene Crate-Wurzeln).
const UNSAFE_FREIE_ZUSATZVERZEICHNISSE: &[&str] = &["tests", "benches", "examples"];

/// `true`, wenn `code` (ohne Kommentare und Strings) das Schlüsselwort `unsafe` enthält.
/// `unsafe_code` und andere längere Bezeichner zählen nicht.
fn enthaelt_unsafe_wort(code: &str) -> bool {
    let bytes = code.as_bytes();
    code.match_indices("unsafe").any(|(at, wort)| {
        let davor = at.checked_sub(1).and_then(|i| bytes.get(i));
        let danach = bytes.get(at.saturating_add(wort.len()));
        !davor.is_some_and(|&b| is_ident_byte(b)) && !danach.is_some_and(|&b| is_ident_byte(b))
    })
}

/// `unsafe` in `tests/`, `benches/` und `examples/` der Nicht-Inseln (`DR2-15`).
fn check_unsafe_zusatzverzeichnisse(root: &Path, krate: &Krate) -> Vec<String> {
    let mut violations = Vec::new();
    let mut files = Vec::new();
    for dir in UNSAFE_FREIE_ZUSATZVERZEICHNISSE {
        collect_rs_files(&krate.dir.join(dir), &mut files);
    }
    for file in files {
        let rel = file.strip_prefix(root).unwrap_or(&file).display();
        let text = match fs::read_to_string(&file) {
            Ok(text) => text,
            Err(e) => {
                violations.push(format!("{rel}: nicht lesbar: {e}"));
                continue;
            }
        };
        for (idx, line) in strip_comments_and_strings(&text).lines().enumerate() {
            if enthaelt_unsafe_wort(line) {
                violations.push(format!(
                    "{rel}:{}: unsafe in Nicht-Insel {}",
                    idx + 1,
                    krate.name
                ));
            }
        }
    }
    violations
}

/// Prüft die Unsafe-Regel. Gibt eine Liste von Verstößen zurück, leer bedeutet bestanden.
pub fn check_unsafe(root: &Path, crates: &[Krate]) -> Vec<String> {
    let mut violations = Vec::new();
    for krate in crates {
        let island = UNSAFE_ISLANDS.contains(&krate.name.as_str());
        if !island {
            violations.extend(check_unsafe_zusatzverzeichnisse(root, krate));
        }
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

/// Geschlossene Kategorienliste für `D-93` `#[expect(..., reason = "D-93/<kategorie>: ...")]`.
const D93_CATEGORIES: &[&str] = &[
    "receiver-gone",
    "none-is-meaning",
    "best-effort-telemetry",
    "port-impl",
    "v3-rueckbau",
];

/// Liefert den Produktionscode einer Quelldatei: Kommentare, Literale und jedes Element unter
/// einem reinen Test-`cfg` sind durch Leerzeichen ersetzt, Zeilennummern bleiben gleich.
///
/// Code hinter einem Testelement zählt weiter als Produktionscode.
fn production_code(src: &str) -> String {
    let mut code = strip_comments_and_strings(src).into_bytes();
    let mut i = 0;
    while let Some(&b) = code.get(i) {
        if b != b'#' {
            i += 1;
            continue;
        }
        let Some(attr) = attribute_at(&code, i) else {
            i += 1;
            continue;
        };
        if !attr.test_only {
            i = attr.end;
            continue;
        }
        let end = if attr.inner {
            code.len()
        } else {
            item_end(&code, attr.end)
        };
        for c in code.iter_mut().take(end).skip(i) {
            if *c != b'\n' {
                *c = b' ';
            }
        }
        i = end;
    }
    String::from_utf8_lossy(&code).into_owned()
}

/// Ein Attribut `#[…]` oder `#![…]`; `end` liegt hinter der schließenden Klammer.
struct Attribute {
    end: usize,
    inner: bool,
    test_only: bool,
}

fn attribute_at(code: &[u8], start: usize) -> Option<Attribute> {
    let inner = code.get(start + 1) == Some(&b'!');
    let open = start + 1 + usize::from(inner);
    if code.get(open) != Some(&b'[') {
        return None;
    }
    let mut depth = 0usize;
    for (pos, b) in code.iter().enumerate().skip(open) {
        match b {
            b'[' => depth += 1,
            b']' => {
                depth -= 1;
                if depth == 0 {
                    let text: String = String::from_utf8_lossy(code.get(open + 1..pos)?)
                        .split_whitespace()
                        .collect();
                    return Some(Attribute {
                        end: pos + 1,
                        inner,
                        test_only: is_test_only_cfg(&text),
                    });
                }
            }
            _ => {}
        }
    }
    None
}

/// `cfg(test)` und `cfg(all(…, test, …))` gibt es nur im Testbau. `cfg(any(test, …))` kann auch
/// ohne Testbau aktiv sein und bleibt Produktionscode.
fn is_test_only_cfg(attr: &str) -> bool {
    fn requires_test(predicate: &str) -> bool {
        if predicate == "test" {
            return true;
        }
        let Some(args) = predicate
            .strip_prefix("all(")
            .and_then(|p| p.strip_suffix(')'))
        else {
            return false;
        };
        let mut depth = 0usize;
        args.split(|c| {
            match c {
                '(' => depth += 1,
                ')' => depth = depth.saturating_sub(1),
                _ => {}
            }
            c == ',' && depth == 0
        })
        .any(requires_test)
    }
    attr.strip_prefix("cfg(")
        .and_then(|p| p.strip_suffix(')'))
        .is_some_and(requires_test)
}

/// Ende des Elements ab `pos`: hinter `;`, dem schließenden `}` des Rumpfs oder (Feld, Variante,
/// Argument) dem Komma; spätestens vor der schließenden Klammer des Umgebenden.
fn item_end(code: &[u8], mut pos: usize) -> usize {
    loop {
        while code.get(pos).is_some_and(u8::is_ascii_whitespace) {
            pos += 1;
        }
        match attribute_at(code, pos) {
            Some(attr) if !attr.inner => pos = attr.end,
            _ => break,
        }
    }
    let head = String::from_utf8_lossy(code.get(pos..).unwrap_or_default());
    let word = head
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .find(|w| !w.is_empty() && !matches!(*w, "pub" | "crate" | "super" | "in"))
        .unwrap_or_default();
    // Diese Elemente dürfen Kommas enthalten (Generika), `let` & Co. auch Blöcke vor dem `;`.
    let only_semicolon = matches!(word, "let" | "const" | "static" | "type" | "use");
    let is_const_fn = word == "const" && head.split_whitespace().take(4).any(|w| w == "fn");
    let is_item = only_semicolon
        || matches!(
            word,
            "fn" | "mod"
                | "struct"
                | "enum"
                | "union"
                | "impl"
                | "trait"
                | "unsafe"
                | "async"
                | "extern"
                | "macro_rules"
        );
    let mut depth = 0usize;
    for (i, b) in code.iter().enumerate().skip(pos) {
        match b {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' if depth == 0 => return i,
            b')' | b']' => depth -= 1,
            b'}' => {
                depth -= 1;
                if depth == 0 && (!only_semicolon || is_const_fn) {
                    return i + 1;
                }
            }
            b';' if depth == 0 => return i + 1,
            b',' if depth == 0 && !is_item => return i + 1,
            _ => {}
        }
    }
    code.len()
}

/// Prüft `D-94` Teil 1 (`CommitSeq::from_wire` nur in WAL-/Manifest-/Katalog-Dekodierern und `vis_table.rs`)
/// und Teil 2 (kein `u64::MAX` in Produktionsdateien mit `CommitSeq`, `QueryScope` oder `TxId`,
/// außer genau einmal `const NEVER` in `vis_table.rs`).
pub fn check_d94_seq_rules(root: &Path, crates: &[Krate]) -> (Vec<String>, Vec<String>) {
    let mut part1_violations = Vec::new();
    let mut part2_violations = Vec::new();

    for krate in crates {
        if krate.name == "contextra-testkit" {
            continue;
        }
        let mut files = Vec::new();
        collect_rs_files(&krate.dir.join("src"), &mut files);
        for file in files {
            let rel = file
                .strip_prefix(root)
                .unwrap_or(&file)
                .display()
                .to_string();
            if rel.contains("/tests/") || rel.ends_with("_tests.rs") || rel.ends_with("/tests.rs") {
                continue;
            }
            let Ok(raw_text) = fs::read_to_string(&file) else {
                continue;
            };
            let stripped = production_code(&raw_text);
            let is_vis_table = rel.ends_with("vis_table.rs");
            let is_wire_decoder = is_vis_table
                || rel.contains("/wal/")
                || rel.contains("/manifest/")
                || rel.ends_with("/wal.rs")
                || rel.ends_with("/manifest.rs")
                // Dekodierer der Katalogzeilen in der SSTable (`B-585`, SPEC-IMPL-DR1 §2.3).
                || rel == "crates/contextra-store/src/lsm/catalog_kv.rs";

            // Teil 1: CommitSeq::from_wire Allowlist
            if !is_wire_decoder {
                for (idx, line) in stripped.lines().enumerate() {
                    if line.contains("CommitSeq::from_wire")
                        || line.contains("from_wire(") && line.contains("CommitSeq")
                    {
                        part1_violations.push(format!(
                            "{rel}:{}: CommitSeq::from_wire außerhalb WAL/Manifest/Katalog/vis_table.rs",
                            idx + 1
                        ));
                    }
                }
            }

            // Teil 2: u64::MAX Verbot bei Sequenzbezug
            let uses_seq_types = stripped.contains("CommitSeq")
                || stripped.contains("QueryScope")
                || stripped.contains("TxId");
            if !uses_seq_types {
                continue;
            }

            let mut max_hits = Vec::new();
            for (idx, line) in stripped.lines().enumerate() {
                if line.contains("u64::MAX") {
                    max_hits.push((idx + 1, line.to_string()));
                }
            }

            if is_vis_table {
                let valid = max_hits.len() <= 1
                    && max_hits
                        .first()
                        .is_none_or(|(_, l)| l.contains("const NEVER"));
                if !valid {
                    part2_violations.push(format!(
                        "{rel}: vis_table.rs darf höchstens ein `const NEVER = u64::MAX` enthalten, gefunden: {}",
                        max_hits.len()
                    ));
                }
            } else {
                for (line_no, _) in max_hits {
                    part2_violations.push(format!(
                        "{rel}:{line_no}: u64::MAX verboten in Produktionsdatei mit CommitSeq/QueryScope/TxId (D-94)"
                    ));
                }
            }
        }
    }

    (part1_violations, part2_violations)
}

/// Prüft ST-15 (injizierte Umgebung): Im Produktionscode von `contextra-store` erzeugt nur
/// `src/io_seam/` das echte Dateisystem und nur `src/io_seam/env.rs` Systemuhr und Entropie. Der Öffnungspfad unter `src/lsm/`
/// darf zusätzlich keine Bequemlichkeitskonstruktoren nutzen, die intern `StoreEnv::system()`
/// verwenden; er muss alles aus `LsmConfig::env` ableiten (`config.rs` setzt nur den Default).
pub fn check_store_env_injection(root: &Path, crates: &[Krate]) -> Vec<String> {
    const NUR_ENV: &[&str] = &["SystemClock"];
    const NUR_IO_SEAM: &[&str] = &["RealFs", "StoreIo::default"];
    const NICHT_IM_OEFFNUNGSPFAD: &[&str] = &[
        "StoreEnv::system",
        "SnapshotRegistry::new(",
        "TxBuffer::new(",
        "new_with_config_ext(",
        "SystemPressureMonitor::new(",
        "Manifest::open(",
        "Manifest::load(",
        "SstableReader::open(",
        "SstableBuilder::create(",
    ];
    let mut violations = Vec::new();
    let Some(store) = crates.iter().find(|k| k.name == "contextra-store") else {
        return vec!["contextra-store nicht gefunden".to_string()];
    };
    let mut files = Vec::new();
    collect_rs_files(&store.dir.join("src"), &mut files);
    for file in files {
        let rel = file
            .strip_prefix(root)
            .unwrap_or(&file)
            .display()
            .to_string();
        if rel.contains("/tests/") || rel.ends_with("tests.rs") || rel.ends_with("/io_seam/env.rs")
        {
            continue;
        }
        let Ok(raw) = fs::read_to_string(&file) else {
            continue;
        };
        let stripped = production_code(&raw);
        let io_seam = rel.contains("/io_seam/") || rel.ends_with("/io_seam.rs");
        let oeffnungspfad = rel.contains("/src/lsm/") && !rel.ends_with("/lsm/config.rs");
        for (idx, line) in stripped.lines().enumerate() {
            if line.trim_start().starts_with("pub use ") {
                continue; // Re-Export erzeugt nichts.
            }
            for (pats, ort, erlaubt) in [
                (NUR_ENV, "io_seam/env.rs", false),
                (NUR_IO_SEAM, "io_seam/", io_seam),
            ] {
                for pat in pats.iter().filter(|pat| !erlaubt && line.contains(**pat)) {
                    violations.push(format!("{rel}:{}: `{pat}` nur in {ort} (ST-15)", idx + 1));
                }
            }
            if oeffnungspfad {
                for pat in NICHT_IM_OEFFNUNGSPFAD {
                    if line.contains(pat) {
                        violations.push(format!(
                            "{rel}:{}: `{pat}` umgeht LsmConfig::env im Öffnungspfad (ST-15)",
                            idx + 1
                        ));
                    }
                }
            }
        }
    }
    violations
}

/// Prüft `D-93`: Jedes `#[expect(...)]` für die drei D-93-Lints muss eine gültige
/// Kategorie (`D-93/<kategorie>: <grund>`) tragen.
pub fn check_d93_expect_reasons(root: &Path, crates: &[Krate]) -> Vec<String> {
    let mut violations = Vec::new();
    let d93_lints = [
        "let_underscore_must_use",
        "disallowed_methods",
        "let_underscore_future",
    ];

    for krate in crates {
        let mut files = Vec::new();
        collect_rs_files(&krate.dir.join("src"), &mut files);
        for file in files {
            let Ok(raw_text) = fs::read_to_string(&file) else {
                continue;
            };
            let rel = file
                .strip_prefix(root)
                .unwrap_or(&file)
                .display()
                .to_string();
            for (idx, line) in raw_text.lines().enumerate() {
                let trimmed = line.trim();
                if !trimmed.contains("expect(") {
                    continue;
                }
                let matches_d93_lint = d93_lints.iter().any(|lint| trimmed.contains(lint));
                if !matches_d93_lint {
                    continue;
                }
                let Some(marker) = trimmed.find("D-93/") else {
                    violations.push(format!(
                        "{rel}:{}: D-93 #[expect] ohne \"D-93/<kategorie>: <grund>\"",
                        idx + 1
                    ));
                    continue;
                };
                let rest = trimmed.get(marker + "D-93/".len()..).unwrap_or("");
                let cat = rest.split(':').next().unwrap_or("");
                if !D93_CATEGORIES.contains(&cat) || !rest.contains(':') {
                    violations.push(format!(
                        "{rel}:{}: ungültige D-93-Kategorie '{cat}'",
                        idx + 1
                    ));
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

/// Ausnahme vom Gate „kein `sync_all`/`sync_data` außerhalb `contextra-sys`“ (`D-109`, sys Schritt 1).
/// Die Liste darf nur sinken: Eintrag ohne Treffer ist rot, ebenso eine höhere Trefferzahl.
#[derive(Debug, Clone, Copy)]
pub struct SyncAusnahme {
    /// Pfad relativ zum Workspace-Wurzelverzeichnis.
    pub pfad: &'static str,
    /// Höchstzahl erlaubter Aufrufe in dieser Datei (Produktionscode).
    pub max: usize,
    pub grund: &'static str,
    /// Eintragsdatum `YYYY-MM-DD`.
    pub seit: &'static str,
}

/// Offene Ausnahmen, Stand 2026-12-09.
pub const SYNC_AUSNAHMEN: &[SyncAusnahme] = &[
    SyncAusnahme {
        pfad: "benchmarks/contextra-bench/src/block_io_anteile.rs",
        max: 2,
        grund: "Zählendes Vfs reicht Sync-Aufrufe an den Port VfsFile weiter (B-584)",
        seit: "2026-12-23",
    },
    SyncAusnahme {
        pfad: "crates/contextra-crypto/src/subject_keys.rs",
        max: 1,
        grund: "Aufruf über den Port VfsFile, nicht über std::fs; Schreibfolge nach D-215/D-221",
        seit: "2026-12-23",
    },
    SyncAusnahme {
        pfad: "crates/contextra-testkit/src/contract/conformance.rs",
        max: 2,
        grund: "Konformanzsuite prüft VfsFile-Verhalten; Ablösung mit store V0",
        seit: "2026-12-09",
    },
    SyncAusnahme {
        pfad: "crates/contextra-store/src/sstable/builder.rs",
        max: 1,
        grund: "Store-Durable-Pfad außerhalb sys; Ablösung mit store V0/V3E (D-109)",
        seit: "2026-12-09",
    },
    SyncAusnahme {
        pfad: "crates/contextra-store/src/manifest/rollover.rs",
        max: 1,
        grund: "Store-Durable-Pfad außerhalb sys; Ablösung mit store V0/V3E (D-109)",
        seit: "2026-12-09",
    },
    SyncAusnahme {
        pfad: "crates/contextra-store/src/manifest/core.rs",
        max: 1,
        grund: "Store-Durable-Pfad außerhalb sys; Ablösung mit store V0/V3E (D-109)",
        seit: "2026-12-09",
    },
    SyncAusnahme {
        pfad: "crates/contextra-store/src/wal/mfw5.rs",
        max: 2,
        grund: "Store-Durable-Pfad außerhalb sys; Ablösung mit store V0/V3E (D-109)",
        seit: "2026-12-09",
    },
    SyncAusnahme {
        pfad: "crates/contextra-store/src/io_seam.rs",
        max: 2,
        grund: "Store-Durable-Pfad außerhalb sys; Ablösung mit store V0/V3E (D-109)",
        seit: "2026-12-09",
    },
    SyncAusnahme {
        pfad: "crates/contextra-store/src/io_seam/append_file.rs",
        max: 4,
        grund: "Store-Durable-Pfad außerhalb sys; Ablösung mit store V0/V3E (D-109)",
        seit: "2026-12-09",
    },
    SyncAusnahme {
        pfad: "crates/contextra-store/src/io_seam/real_fs.rs",
        max: 2,
        grund: "`sync_written` wählt auf dem `VfsFile`-Port; echte Syncs laufen über sys (D-109)",
        seit: "2026-12-09",
    },
    SyncAusnahme {
        pfad: "crates/contextra-store/src/erasure/journal.rs",
        max: 4,
        grund: "Store-Durable-Pfad außerhalb sys; Ablösung mit store V0/V3E (D-109)",
        seit: "2026-12-09",
    },
    SyncAusnahme {
        pfad: "crates/contextra-testkit/src/bench_support.rs",
        max: 1,
        grund: "Bench-Hilfe; auf sys umstellen oder entfernen",
        seit: "2026-12-09",
    },
];

/// Zählt `.sync_all(`/`.sync_data(` im Produktionscode aller Crates außer `contextra-sys`
/// und vergleicht mit `ausnahmen`.
pub fn check_sync_ausserhalb_sys(
    root: &Path,
    crates: &[Krate],
    ausnahmen: &[SyncAusnahme],
) -> Vec<String> {
    let mut violations = Vec::new();
    let mut gezaehlt: Vec<(String, usize)> = Vec::new();
    for krate in crates.iter().filter(|k| k.name != "contextra-sys") {
        let mut files = Vec::new();
        collect_rs_files(&krate.dir.join("src"), &mut files);
        for file in files {
            let rel = file
                .strip_prefix(root)
                .unwrap_or(&file)
                .display()
                .to_string();
            if rel.contains("/tests/") || rel.ends_with("tests.rs") {
                continue;
            }
            let Ok(raw) = fs::read_to_string(&file) else {
                continue;
            };
            let stripped = production_code(&raw);
            let n =
                stripped.matches(".sync_all(").count() + stripped.matches(".sync_data(").count();
            if n > 0 {
                gezaehlt.push((rel, n));
            }
        }
    }
    for (rel, n) in &gezaehlt {
        match ausnahmen.iter().find(|a| a.pfad == rel) {
            None => violations.push(format!(
                "{rel}: {n}× sync_all/sync_data außerhalb contextra-sys (D-109)"
            )),
            Some(a) if *n > a.max => violations.push(format!(
                "{rel}: {n} Aufrufe, Ausnahme erlaubt höchstens {} (Liste darf nur sinken)",
                a.max
            )),
            Some(_) => {}
        }
    }
    for a in ausnahmen {
        if !gezaehlt.iter().any(|(rel, _)| rel == a.pfad) {
            violations.push(format!(
                "{}: Ausnahme (seit {}) ohne Treffer, bitte aus SYNC_AUSNAHMEN streichen",
                a.pfad, a.seit
            ));
        }
    }
    violations
}

/// Dateien, deren Produktionscode `OsRng` nutzen darf (SPEC R-3, `contextra-crypto` PLAN Schritt 8):
/// Schlüsselmaterial stammt nur aus dem Betriebssystem, nie aus dem deterministischen `Rng`-Port.
/// Jede weitere Fundstelle ist rot; ein Eintrag ohne Treffer ebenfalls.
pub const OSRNG_ALLOWLIST: &[&str] = &[
    // Zentrale Betriebssystem-Zufallsquelle für Schlüsselmaterial (CG-05, R-3).
    "crates/contextra-crypto/src/zufall.rs",
    // `OsKeyMaterialSource`: Schlüsselquelle des Löschkerns (`erasure`), fail-closed.
    "crates/contextra-store/src/key_source.rs",
];

/// Sucht `OsRng` im Produktionscode aller Crates (ohne Kommentare, Strings und `#[cfg(test)]`-Rest).
pub fn check_osrng_allowlist(root: &Path, crates: &[Krate], allowlist: &[&str]) -> Vec<String> {
    let mut treffer: Vec<String> = Vec::new();
    for krate in crates {
        let mut files = Vec::new();
        collect_rs_files(&krate.dir.join("src"), &mut files);
        for file in files {
            let rel = file
                .strip_prefix(root)
                .unwrap_or(&file)
                .display()
                .to_string();
            if rel.contains("/tests/") || rel.ends_with("tests.rs") {
                continue;
            }
            let Ok(raw) = fs::read_to_string(&file) else {
                continue;
            };
            if production_code(&raw).contains("OsRng") {
                treffer.push(rel);
            }
        }
    }
    let mut violations: Vec<String> = treffer
        .iter()
        .filter(|rel| !allowlist.contains(&rel.as_str()))
        .map(|rel| format!("{rel}: OsRng außerhalb der Allowlist (R-3)"))
        .collect();
    for erlaubt in allowlist {
        if !treffer.iter().any(|rel| rel == erlaubt) {
            violations.push(format!(
                "{erlaubt}: Allowlist-Eintrag ohne Treffer, bitte aus OSRNG_ALLOWLIST streichen"
            ));
        }
    }
    violations
}

/// Typen mit Schlüsselmaterial (SPEC R-2, `contextra-crypto` PLAN Schritt 2): Datei und Typname.
pub const SCHLUESSELTYPEN: &[(&str, &str)] = &[
    ("crates/contextra-crypto/src/crypto.rs", "KeyManager"),
    ("crates/contextra-crypto/src/crypto.rs", "SecretString"),
    ("crates/contextra-crypto/src/install.rs", "InstallKey"),
    ("crates/contextra-sys/src/vault.rs", "LockedRegion"),
];

/// Prüft einen Quelltext: `name` darf weder `Clone`, `Default` noch `Serialize` bekommen
/// (abgeleitet oder per `impl`), und `Debug` muss von Hand geschrieben sein (geschwärzt).
pub fn check_schluesseltyp_quelle(src: &str, name: &str) -> Vec<String> {
    let src = strip_comments_and_strings(src);
    let mut out = Vec::new();
    let marker = format!("struct {name}");
    let Some(pos) = src.find(&marker) else {
        return vec![format!("{name}: Typ nicht gefunden")];
    };
    let before = src.get(..pos).unwrap_or_default();
    let item_start = before.rfind(['}', ';']).map_or(0, |i| i + 1);
    let attrs = before.get(item_start..).unwrap_or_default();
    for verboten in ["Clone", "Default", "Serialize", "Debug"] {
        if attrs.contains("derive") && attrs.contains(verboten) {
            out.push(format!("{name}: `#[derive({verboten})]` verboten (R-2)"));
        }
    }
    for line in src.lines() {
        let l = line.trim();
        if l.starts_with("impl") && l.contains(&format!("for {name}")) {
            for verboten in ["Clone", "Default", "Serialize"] {
                if l.contains(verboten) {
                    out.push(format!("{name}: `impl {verboten}` verboten (R-2)"));
                }
            }
        }
    }
    let manuell = src
        .lines()
        .any(|l| l.trim().starts_with("impl") && l.contains("Debug for") && l.contains(name));
    if !manuell {
        out.push(format!(
            "{name}: handgeschriebenes geschwärztes `Debug` fehlt (R-2)"
        ));
    }
    out
}

/// Wendet [`check_schluesseltyp_quelle`] auf [`SCHLUESSELTYPEN`] an.
pub fn check_schluesseltypen(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for (datei, name) in SCHLUESSELTYPEN {
        match std::fs::read_to_string(root.join(datei)) {
            Ok(src) => out.extend(check_schluesseltyp_quelle(&src, name)),
            Err(e) => out.push(format!("{datei}: nicht lesbar: {e}")),
        }
    }
    out
}

/// Findet `#[allow(…)]`/`#![allow(…)]` im Produktionscode einer Quelldatei (`VEC-WP-01`).
/// Ausgenommen ist ein `allow`, dem unmittelbar `#[cfg(test)]` vorangeht (Testmodul-Deklaration).
/// Liefert die 1-basierten Zeilennummern der Verstöße.
pub fn check_allow_quelle(src: &str) -> Vec<usize> {
    let mut out = Vec::new();
    let mut vorher_cfg_test = false;
    for (i, zeile) in src.lines().enumerate() {
        let t = zeile.trim_start();
        if t.starts_with("//") || t.is_empty() {
            continue;
        }
        let ist_allow = t.starts_with("#[allow(") || t.starts_with("#![allow(");
        if ist_allow && !vorher_cfg_test {
            out.push(i.saturating_add(1));
        }
        // Mehrere Attribute hintereinander unter `#[cfg(test)]` bleiben ausgenommen.
        vorher_cfg_test = t.starts_with("#[cfg(test)]") || (ist_allow && vorher_cfg_test);
    }
    out
}

/// Gate „kein `#[allow]` im Produktionscode“ für ein Crate-`src`-Verzeichnis (`VEC-WP-01`).
/// Dateien `tests.rs` und `*_tests.rs` sind Testmodule und ausgenommen.
pub fn check_kein_allow(root: &Path, crate_src: &str) -> Vec<String> {
    let mut dateien = Vec::new();
    collect_rs_files(&root.join(crate_src), &mut dateien);
    dateien.sort();
    let mut out = Vec::new();
    for pfad in dateien {
        let stamm = pfad.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        if stamm == "tests" || stamm.ends_with("_tests") {
            continue;
        }
        match fs::read_to_string(&pfad) {
            Ok(src) => out.extend(
                check_allow_quelle(&src)
                    .into_iter()
                    .map(|z| format!("{}:{z}: #[allow] im Produktionscode", pfad.display())),
            ),
            Err(e) => out.push(format!("{}: nicht lesbar: {e}", pfad.display())),
        }
    }
    out
}

/// Port-Typen, die `contextra-vector` nicht selbst definieren darf (`VEC-WP-10`).
pub const VEC_PORT_TYPEN: &[(&str, &str)] = &[
    ("trait", "Clock"),
    ("trait", "Rng"),
    ("trait", "MetricsSink"),
    ("struct", "SeededRng"),
    ("struct", "NoopMetricsSink"),
    ("trait", "Maintain"),
    ("struct", "DocId"),
    ("struct", "TxId"),
];

/// Findet Definitionen `pub? trait|struct <Name>` aus `namen` in einem Quelltext.
pub fn check_port_typ_quelle(src: &str, namen: &[(&str, &str)]) -> Vec<String> {
    let mut out = Vec::new();
    for zeile in src.lines() {
        let t = zeile.trim_start();
        let t = t
            .strip_prefix("pub(crate) ")
            .or_else(|| t.strip_prefix("pub "))
            .unwrap_or(t);
        for (art, name) in namen {
            let Some(rest) = t.strip_prefix(art).and_then(|r| r.strip_prefix(' ')) else {
                continue;
            };
            let folgt = rest.strip_prefix(name).and_then(|r| r.chars().next());
            if matches!(folgt, Some(' ' | ':' | '(' | '{' | ';' | '<')) {
                out.push(format!("{art} {name}"));
            }
        }
    }
    out
}

/// Gate `no_local_port_types` für `contextra-vector`; `ausstehend` darf nur schrumpfen
/// (ein Eintrag ohne Treffer ist rot).
pub fn check_vec_port_typen(root: &Path, ausstehend: &[&str]) -> Vec<String> {
    let mut dateien = Vec::new();
    collect_rs_files(&root.join("crates/contextra-vector/src"), &mut dateien);
    dateien.sort();
    let mut gefunden: Vec<String> = Vec::new();
    let mut out = Vec::new();
    for pfad in dateien {
        let Ok(src) = fs::read_to_string(&pfad) else {
            out.push(format!("{}: nicht lesbar", pfad.display()));
            continue;
        };
        for v in check_port_typ_quelle(&production_code(&src), VEC_PORT_TYPEN) {
            let name = v.split(' ').nth(1).unwrap_or("").to_string();
            if !ausstehend.contains(&name.as_str()) {
                out.push(format!("{}: lokale Port-Definition `{v}`", pfad.display()));
            }
            gefunden.push(name);
        }
    }
    for a in ausstehend {
        if !gefunden.iter().any(|g| g == a) {
            out.push(format!(
                "Ausnahme `{a}` hat keinen Treffer mehr; aus der Liste streichen"
            ));
        }
    }
    out
}

/// Muster, die im synchronen Ring-0-Kern verboten sind (`VEC-WP-11`).
pub const ASYNC_MUSTER: &[&str] = &["async fn", "async move", ".await", "block_on("];

/// Liefert die 1-basierten Zeilen mit `async`-Mustern; Kommentarzeilen sind ausgenommen.
pub fn check_async_quelle(src: &str) -> Vec<usize> {
    src.lines()
        .enumerate()
        .filter(|(_, zeile)| {
            let t = zeile.trim_start();
            !t.starts_with("//") && ASYNC_MUSTER.iter().any(|m| t.contains(m))
        })
        .map(|(i, _)| i.saturating_add(1))
        .collect()
}

/// Gate „kein `async`/`.await`/`block_on`“ für ein ganzes `src`-Verzeichnis inklusive Testmodulen.
pub fn check_kein_async(root: &Path, crate_src: &str) -> Vec<String> {
    let mut dateien = Vec::new();
    collect_rs_files(&root.join(crate_src), &mut dateien);
    dateien.sort();
    let mut out = Vec::new();
    for pfad in dateien {
        match fs::read_to_string(&pfad) {
            Ok(src) => out.extend(
                check_async_quelle(&src)
                    .into_iter()
                    .map(|z| format!("{}:{z}: async im Ring-0-Kern", pfad.display())),
            ),
            Err(e) => out.push(format!("{}: nicht lesbar: {e}", pfad.display())),
        }
    }
    out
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
        // contextra-types steht nicht in der Ausnahmeliste.
        let v = check_layering(&[krate("contextra-types", &["tokio"])]);
        assert_eq!(v.len(), 1, "{v:?}");
    }

    #[test]
    fn erkennt_tooling_dev_dependency_in_produktcrate() {
        let v = check_layering(&[krate("contextra-types", &["contextra-testkit"])]);
        assert_eq!(v.len(), 1, "{v:?}");
    }

    #[test]
    fn selbstbezug_ist_keine_kante() {
        let v = check_layering(&[krate("contextra-text", &["contextra-text"])]);
        assert!(v.is_empty(), "{v:?}");
    }

    #[test]
    fn ausnahmeliste_ist_gueltig_und_nicht_abgelaufen() {
        assert!(
            ausnahme_verstoesse().is_empty(),
            "{:?}",
            ausnahme_verstoesse()
        );
    }

    #[test]
    fn abgelaufene_und_fehlerhafte_ausnahmen_sind_rot() {
        const ABGELAUFEN: Ausnahme = Ausnahme {
            von: "a",
            nach: "b",
            grund: "x",
            bis: "2020-01-01",
        };
        const OHNE_GRUND: Ausnahme = Ausnahme {
            von: "a",
            nach: "c",
            grund: " ",
            bis: "2099-01-01",
        };
        const DATUM_KAPUTT: Ausnahme = Ausnahme {
            von: "a",
            nach: "d",
            grund: "x",
            bis: "2027-13-01",
        };
        let v = verstoesse_mit(
            &[ABGELAUFEN, OHNE_GRUND, DATUM_KAPUTT],
            parse_datum("2026-12-05").unwrap_or(0),
        );
        assert_eq!(v.len(), 3, "{v:?}");
    }

    #[test]
    fn datumsparser_zaehlt_tage_korrekt() {
        assert_eq!(parse_datum("1970-01-01"), Some(0));
        assert_eq!(parse_datum("1970-01-02"), Some(1));
        // 2000 ist Schaltjahr: 28.02. -> 01.03. sind zwei Tage.
        let a = parse_datum("2000-02-28").unwrap_or(0);
        let b = parse_datum("2000-03-01").unwrap_or(0);
        assert_eq!(b - a, 2);
        assert_eq!(parse_datum("abc"), None);
        assert_eq!(parse_datum("2027-00-10"), None);
    }

    #[test]
    fn dependency_kinds_werden_gesammelt() {
        let doc: toml::Table = r#"
            [package]
            name = "x"
            [dependencies]
            a = "1"
            [dev-dependencies]
            contextra-testkit = { path = "../t" }
            [build-dependencies]
            b = "1"
            [target.'cfg(unix)'.dependencies]
            c = "1"
            [target.'cfg(windows)'.dev-dependencies]
            renamed = { package = "contextra-engine", path = "../e" }
        "#
        .parse()
        .unwrap_or_default();
        let deps = collect_dep_names(&doc);
        for want in ["a", "contextra-testkit", "b", "c", "contextra-engine"] {
            assert!(deps.iter().any(|d| d == want), "{want} fehlt in {deps:?}");
        }
    }

    #[test]
    fn loader_liest_benchmarks_mit() -> Result<(), String> {
        let root = std::env::temp_dir().join(format!("arch-loader-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("crates/c1"))
            .and_then(|_| fs::create_dir_all(root.join("benchmarks/b1")))
            .map_err(|e| e.to_string())?;
        fs::write(
            root.join("crates/c1/Cargo.toml"),
            "[package]\nname = \"c1\"\n",
        )
        .map_err(|e| e.to_string())?;
        fs::write(
            root.join("benchmarks/b1/Cargo.toml"),
            "[package]\nname = \"b1\"\n[dev-dependencies]\nx = \"1\"\n",
        )
        .map_err(|e| e.to_string())?;
        let crates = load_crates(&root)?;
        let _ = fs::remove_dir_all(&root);
        let b1 = crates.iter().find(|k| k.name == "b1").ok_or("b1 fehlt")?;
        if !b1.deps.iter().any(|d| d == "x") {
            return Err(format!("dev-dep x fehlt: {:?}", b1.deps));
        }
        if !crates.iter().any(|k| k.name == "c1") {
            return Err("c1 fehlt".into());
        }
        Ok(())
    }

    #[test]
    fn erlaubt_abwaerts_abhaengigkeit() {
        let v = check_layering(&[krate("contextra", &["contextra-engine", "contextra-types"])]);
        assert!(v.is_empty(), "{v:?}");
    }

    #[test]
    fn unsafe_gate_prueft_tests_benches_und_examples() -> Result<(), String> {
        let root = std::env::temp_dir().join(format!("arch-unsafe-{}", std::process::id()));
        // Rest eines abgebrochenen früheren Laufs; fehlt das Verzeichnis, ist das der Normalfall.
        if root.exists() {
            fs::remove_dir_all(&root).map_err(|e| e.to_string())?;
        }
        let write = |rel: &str, text: &str| -> Result<(), String> {
            let path = root.join(rel);
            let parent = path.parent().ok_or("Pfad ohne Elternverzeichnis")?;
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            fs::write(path, text).map_err(|e| e.to_string())
        };
        for name in ["c1", "contextra-sys"] {
            write(
                &format!("crates/{name}/Cargo.toml"),
                &format!("[package]\nname = \"{name}\"\n"),
            )?;
            write(
                &format!("crates/{name}/src/lib.rs"),
                "#![forbid(unsafe_code)]\n",
            )?;
        }
        write("crates/c1/tests/a.rs", "fn f() {\n    unsafe { g() }\n}\n")?;
        write("crates/c1/benches/sub/b.rs", "unsafe impl Send for X {}\n")?;
        write("crates/c1/examples/c.rs", "unsafe extern \"C\" {}\n")?;
        write(
            "crates/c1/tests/ok.rs",
            "#![allow(unsafe_code)]\n// unsafe { g() }\nconst S: &str = \"unsafe {\";\n",
        )?;
        write(
            "crates/contextra-sys/tests/s.rs",
            "// SAFETY: x\nunsafe fn f() {}\n",
        )?;

        let v = check_unsafe(&root, &load_crates(&root)?);
        fs::remove_dir_all(&root).map_err(|e| e.to_string())?;
        for erwartet in ["tests/a.rs:2:", "benches/sub/b.rs:1:", "examples/c.rs:1:"] {
            assert!(v.iter().any(|m| m.contains(erwartet)), "{erwartet}: {v:?}");
        }
        assert_eq!(v.len(), 3, "{v:?}");
        Ok(())
    }

    #[test]
    fn produktionscode_hinter_testelementen_bleibt_sichtbar() {
        let src = concat!(
            "#[cfg(test)]\nuse a::{b, c};\n",
            "fn p1() {}\n",
            "#[cfg(all(feature = \"x\", test))]\n#[allow(dead_code)]\nfn t1<A, B>(a: [u8; 2]) { t2(); }\n",
            "struct S {\n    #[cfg(test)]\n    t3: u8,\n    p2: u8,\n}\n",
            "#[cfg(any(test, feature = \"x\"))]\nfn p3() {}\n",
            "#[cfg(not(test))]\nfn p4() {}\n",
            "#[cfg(all(any(test, unix), unix))]\nfn p5() {}\n",
            "fn p6() {\n    #[cfg(test)]\n    let t4 = if x { 1 } else { t5 };\n    p7();\n}\n",
            "#[cfg(test)]\npub(crate) const fn t6() {}\nfn p8() {}\n",
            "#[cfg(test)]\nmod t7 { fn t8() { \"}\"; } }\nfn p9() {}\n",
        );
        let code = production_code(src);
        assert_eq!(code.lines().count(), src.lines().count());
        for n in 1..=9 {
            assert!(code.contains(&format!("p{n}")), "p{n} fehlt:\n{code}");
        }
        for n in 1..=8 {
            assert!(!code.contains(&format!("t{n}")), "t{n} blieb:\n{code}");
        }
        assert!(!production_code("#![cfg(test)]\nfn t() {}\n").contains("fn"));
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

    #[test]
    fn d93_prueft_geschlossene_kategorien() -> Result<(), String> {
        let root = std::env::temp_dir().join(format!("arch-d93-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("crates/c1/src")).map_err(|e| e.to_string())?;
        fs::write(
            root.join("crates/c1/Cargo.toml"),
            "[package]\nname = \"c1\"\n",
        )
        .map_err(|e| e.to_string())?;
        fs::write(
            root.join("crates/c1/src/lib.rs"),
            concat!(
                "#[expect(clippy::let_underscore_must_use, reason = \"D-93/receiver-gone: ok\")]\n",
                "fn ok_fn() {}\n",
                "#[expect(clippy::let_underscore_must_use, reason = \"no category\")]\n",
                "fn bad_fn() {}\n",
            ),
        )
        .map_err(|e| e.to_string())?;
        let crates = load_crates(&root)?;
        let v = check_d93_expect_reasons(&root, &crates);
        let _ = fs::remove_dir_all(&root);
        assert_eq!(v.len(), 1, "{v:?}");
        Ok(())
    }

    #[test]
    fn d94_erkennt_u64_max_und_from_wire_verstoesse() -> Result<(), String> {
        let root = std::env::temp_dir().join(format!("arch-d94-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("crates/c1/src/wal")).map_err(|e| e.to_string())?;
        fs::write(
            root.join("crates/c1/Cargo.toml"),
            "[package]\nname = \"c1\"\n",
        )
        .map_err(|e| e.to_string())?;
        fs::write(
            root.join("crates/c1/src/lib.rs"),
            "fn f() -> CommitSeq { let _ = u64::MAX; CommitSeq::from_wire(1) }\n",
        )
        .map_err(|e| e.to_string())?;
        fs::write(
            root.join("crates/c1/src/vis_table.rs"),
            "const NEVER: u64 = u64::MAX;\nfn g() -> CommitSeq { CommitSeq::from_wire(1) }\n",
        )
        .map_err(|e| e.to_string())?;
        fs::write(
            root.join("crates/c1/src/wal/dec.rs"),
            "fn h() -> CommitSeq { CommitSeq::from_wire(1) }\n",
        )
        .map_err(|e| e.to_string())?;
        let crates = load_crates(&root)?;
        let (p1, p2) = check_d94_seq_rules(&root, &crates);
        let _ = fs::remove_dir_all(&root);
        assert_eq!(
            p1.len(),
            1,
            "expected 1 part1 violation in lib.rs, got {p1:?}"
        );
        assert_eq!(
            p2.len(),
            1,
            "expected 1 part2 violation in lib.rs, got {p2:?}"
        );
        Ok(())
    }

    #[test]
    fn r3_osrng_gate_erkennt_verstoesse_und_veraltete_eintraege() -> Result<(), String> {
        let root = std::env::temp_dir().join(format!("arch-r3-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("crates/c1/src")).map_err(|e| e.to_string())?;
        fs::write(
            root.join("crates/c1/Cargo.toml"),
            "[package]\nname = \"c1\"\n",
        )
        .map_err(|e| e.to_string())?;
        fs::write(
            root.join("crates/c1/src/lib.rs"),
            "fn f() { rand::rngs::OsRng.fill_bytes(&mut [0u8; 4]); }\n",
        )
        .map_err(|e| e.to_string())?;
        fs::write(
            root.join("crates/c1/src/nur_kommentar.rs"),
            "// OsRng\n#[cfg(test)]\nfn t() { rand::rngs::OsRng; }\n",
        )
        .map_err(|e| e.to_string())?;
        let crates = load_crates(&root)?;
        let rot = check_osrng_allowlist(&root, &crates, &[]);
        let gruen = check_osrng_allowlist(&root, &crates, &["crates/c1/src/lib.rs"]);
        let stale =
            check_osrng_allowlist(&root, &crates, &["crates/c1/src/lib.rs", "crates/c2/x.rs"]);
        let _ = fs::remove_dir_all(&root);
        assert_eq!(rot.len(), 1, "nur lib.rs zählt: {rot:?}");
        assert!(gruen.is_empty(), "{gruen:?}");
        assert_eq!(stale.len(), 1, "veralteter Eintrag ist rot: {stale:?}");
        Ok(())
    }

    #[test]
    fn d109_erkennt_sync_all_ausserhalb_sys_und_veraltete_ausnahmen() -> Result<(), String> {
        let root = std::env::temp_dir().join(format!("arch-d109-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for c in ["c1", "contextra-sys"] {
            fs::create_dir_all(root.join(format!("crates/{c}/src"))).map_err(|e| e.to_string())?;
            fs::write(
                root.join(format!("crates/{c}/Cargo.toml")),
                format!("[package]\nname = \"{c}\"\n"),
            )
            .map_err(|e| e.to_string())?;
            fs::write(
                root.join(format!("crates/{c}/src/lib.rs")),
                "fn f(x: std::fs::File) { x.sync_all().ok(); }\n// x.sync_data()\n#[cfg(test)]\nfn t(x: std::fs::File) { x.sync_data().ok(); }\n",
            )
            .map_err(|e| e.to_string())?;
        }
        let crates = load_crates(&root)?;
        let rot = check_sync_ausserhalb_sys(&root, &crates, &[]);
        let ok_ausnahme = SyncAusnahme {
            pfad: "crates/c1/src/lib.rs",
            max: 1,
            grund: "t",
            seit: "2026-12-09",
        };
        let gruen = check_sync_ausserhalb_sys(&root, &crates, &[ok_ausnahme]);
        let veraltet = SyncAusnahme {
            pfad: "crates/c2/src/lib.rs",
            max: 1,
            grund: "t",
            seit: "2026-12-09",
        };
        let stale = check_sync_ausserhalb_sys(&root, &crates, &[ok_ausnahme, veraltet]);
        let _ = fs::remove_dir_all(&root);
        assert_eq!(
            rot.len(),
            1,
            "nur c1 zählt, sys/Kommentar/cfg(test) nicht: {rot:?}"
        );
        assert!(gruen.is_empty(), "{gruen:?}");
        assert_eq!(stale.len(), 1, "{stale:?}");
        Ok(())
    }
}
