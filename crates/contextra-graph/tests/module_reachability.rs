//! F0.5: Jede `.rs`-Datei unter `src/` muss über eine `mod`-Deklaration erreichbar sein.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn collect_sources(dir: &Path, out: &mut BTreeSet<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("read_dir") {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            collect_sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.insert(path);
        }
    }
}

/// Verfolgt die `mod name;`-Deklarationen (inklusive `#[path = "..."]`) ab `file`.
fn walk(file: &Path, reached: &mut BTreeSet<PathBuf>) {
    if !reached.insert(file.to_path_buf()) {
        return;
    }
    let source = std::fs::read_to_string(file).expect("read source");
    let parent = file.parent().expect("parent");
    let stem = file.file_stem().and_then(|s| s.to_str()).expect("stem");
    let child_dir = if matches!(stem, "lib" | "mod") {
        parent.to_path_buf()
    } else {
        parent.join(stem)
    };
    let mut explicit_path: Option<String> = None;
    for line in source.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix("#[path = \"") {
            explicit_path = rest.split('"').next().map(str::to_owned);
            continue;
        }
        let declaration = match line.strip_prefix("pub") {
            Some(rest) => rest.split_once(' ').map_or(line, |(_, tail)| tail),
            None => line,
        };
        let Some(name) = declaration
            .strip_prefix("mod ")
            .and_then(|r| r.strip_suffix(';'))
        else {
            if !line.starts_with("#[") {
                explicit_path = None;
            }
            continue;
        };
        let target = match explicit_path.take() {
            Some(p) => parent.join(p),
            None => {
                let flat = child_dir.join(format!("{name}.rs"));
                if flat.is_file() {
                    flat
                } else {
                    child_dir.join(name).join("mod.rs")
                }
            }
        };
        assert!(target.is_file(), "{}: mod {name} fehlt", file.display());
        walk(&target, reached);
    }
}

#[test]
fn every_source_file_is_reachable_from_lib() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut all = BTreeSet::new();
    collect_sources(&src, &mut all);
    let mut reached = BTreeSet::new();
    walk(&src.join("lib.rs"), &mut reached);
    let orphans: Vec<_> = all.difference(&reached).collect();
    assert!(orphans.is_empty(), "verwaiste Quelldateien: {orphans:?}");
}
