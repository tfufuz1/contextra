//! WP-L1 (`D-27`, `DEC-43`): Statischer Wächter gegen untracked Hintergrund-Tasks.
//!
//! Interne Hintergrund-Tasks eines Stores laufen ausschließlich über
//! `lsm::lifetime::StoreSpawner` (TaskTracker + CancellationToken + Sperranteil). Produktionscode
//! darf daher weder `tokio::spawn`/`tokio::task::spawn` noch OS-Threads starten oder eigene
//! `TaskTracker` anlegen. `spawn_blocking` ist erlaubt: es wird überall direkt `await`et.
//!
//! Dokumentierte Ausnahmen (Obergrenzen, dürfen nur sinken):
//! - `lsm/lifetime.rs`: die einzige Stelle, die einen `TaskTracker` anlegt.
//! - `lsm/observer.rs`: `AsyncObserverAdapter::new` gibt den `JoinHandle` an den Aufrufer
//!   zurück (nicht fire-and-forget); `BoundedObserverWorker` besitzt seinen Thread-Handle,
//!   der Thread endet mit dem Schließen des Kanals.
//! - `wal/flusher.rs`: Flusher-Actor; Handle in `Wal::flusher_task`, endet mit dem Sender,
//!   hält per `WalConfig::keep_alive` den Sperranteil (Join/Drain folgt in `WP-W1`).
//! - `wal/fault.rs`: `Latch::release_after`, nur unter Feature `fault-injection` (Testhilfe).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const PATTERNS: &[&str] = &[
    "tokio::spawn(",
    "tokio::task::spawn(",
    "std::thread::spawn(",
    "thread::spawn(",
    "thread::Builder::new(",
    "TaskTracker::new(",
];

const ALLOWED: &[(&str, usize)] = &[
    ("lsm/lifetime.rs", 1),
    ("lsm/observer.rs", 2),
    ("wal/fault.rs", 1),
    ("wal/flusher.rs", 1),
];

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n == "tests") {
                continue;
            }
            collect(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name == "tests.rs" || name.ends_with("_tests.rs") {
                continue;
            }
            out.push(path);
        }
    }
}

/// Zählt Produktionszeilen mit Spawn-Mustern; endet am ersten `#[cfg(test)] mod x {` und
/// ignoriert Zeilenkommentare (auch Doc-Kommentare).
fn production_spawns(source: &str) -> usize {
    let lines: Vec<&str> = source.lines().collect();
    let mut count = 0;
    for (i, line) in lines.iter().enumerate() {
        // Testmodul-Gate: nacktes `#[cfg(test)]` oder `#[cfg(all(test, …))]` (z. B. `txn/`,
        // dort mit `not(contextra_loom)`); dazwischenliegende Attribute (`#[allow(…)]`)
        // zählen nicht als Code.
        let t = line.trim();
        if t == "#[cfg(test)]" || t.starts_with("#[cfg(all(test") {
            let next = lines[i + 1..].iter().find(|l| {
                let l = l.trim();
                !l.is_empty() && !l.starts_with("#[")
            });
            if next.is_some_and(|l| {
                let t = l.trim_start();
                let t = t.strip_prefix("pub ").unwrap_or(t);
                t.starts_with("mod ") && t.trim_end().ends_with('{')
            }) {
                break;
            }
        }
        let code = line.split("//").next().unwrap_or("");
        // `tokio::spawn(` würde sonst zusätzlich als `thread::spawn(` o. Ä. gezählt.
        if PATTERNS.iter().any(|p| code.contains(p)) {
            count += 1;
        }
    }
    count
}

#[test]
fn production_code_has_no_untracked_spawn() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    collect(&src, &mut files);
    assert!(!files.is_empty(), "keine Quelldateien gefunden");

    let allowed: BTreeMap<&str, usize> = ALLOWED.iter().copied().collect();
    let mut violations = Vec::new();
    for file in files {
        let rel = file
            .strip_prefix(&src)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let used = production_spawns(&fs::read_to_string(&file).unwrap());
        let limit = allowed.get(rel.as_str()).copied().unwrap_or(0);
        if used > limit {
            violations.push(format!(
                "{rel}: {used} Spawn-Stellen, erlaubt {limit} (WP-L1: StoreSpawner nutzen)"
            ));
        }
    }
    assert!(violations.is_empty(), "{}", violations.join("\n"));
}

#[test]
fn guard_detects_spawn_patterns() {
    assert_eq!(production_spawns("fn f() { tokio::spawn(async {}); }"), 1);
    assert_eq!(production_spawns("// tokio::spawn(x)\nfn f() {}"), 0);
    assert_eq!(
        production_spawns("fn f() {}\n#[cfg(test)]\nmod tests {\n tokio::spawn(x);\n}"),
        0
    );
    assert_eq!(production_spawns("let h = std::thread::spawn(|| {});"), 1);
    assert_eq!(production_spawns("tokio::task::spawn_blocking(f)"), 0);
}
