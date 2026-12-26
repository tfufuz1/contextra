//! Abnahme der Löschkette (`B-1003`, `D-222`): Nach `Purged` trägt keine Datei im
//! Datenverzeichnis eine Kanarie der gelöschten Quelle, auch nicht nach Abbruch,
//! Neustart und Verdichtung.
//!
//! Gesucht wird ohne Rücksicht auf Groß- und Kleinschreibung nach dem Kanarienwort ohne
//! seine letzten zwei Zeichen, damit auch ein gestemmter Term als Rest zählt. Vor jeder
//! Löschung muss dieselbe Suche jede Kanarie finden, sonst beweist der Lauf nichts.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::thread;
use std::time::{Duration, Instant};

use contextra_e2e::{cli, cli_command, cli_search, containing, ensure, hits, Mcp, Res};
use serde_json::{json, Value};

/// Mehr als die Memtable der Fassade (8 MiB), damit die Kanarien in SSTables landen.
const FILLER_FILES: usize = 24;
const FILLER_BYTES: usize = 512 * 1024;
/// Kompakter Nachlade-Korpus (1 × 64 KiB) für `restart_and_compact` in den SIGKILL-Runden:
/// erzeugt einen echten Schreibvorgang + Generationswechsel mit `contextra_compact`, ohne
/// in jeder der 20 Abbruch-Iterationen erneut 12 MiB zu ingestieren (`B-1004`).
const COMPACT_FILLER_BYTES: usize = 64 * 1024;
/// Abbruchzeitpunkte als Anteil (in Prozent) der Dauer einer ungestörten Löschung.
const KILL_AT: [u32; 10] = [2, 10, 20, 35, 50, 65, 75, 85, 92, 98];

fn tmp() -> Res<tempfile::TempDir> {
    tempfile::tempdir().map_err(|e| e.to_string())
}

fn io<T>(what: &Path, result: std::io::Result<T>) -> Res<T> {
    result.map_err(|e| format!("{}: {e}", what.display()))
}

fn files(dir: &Path) -> Res<Vec<PathBuf>> {
    let mut found = Vec::new();
    for entry in io(dir, std::fs::read_dir(dir))? {
        let entry = io(dir, entry)?;
        let path = entry.path();
        if io(&path, entry.file_type())?.is_dir() {
            found.extend(files(&path)?);
        } else {
            found.push(path);
        }
    }
    found.sort();
    Ok(found)
}

fn stem(canary: &str) -> &str {
    canary
        .get(..canary.len().saturating_sub(2))
        .unwrap_or(canary)
}

/// Exakte Bytefolgensuche (Boyer-Moore-Horspool) ohne Indexing/Slicing (`R-1`) und
/// schnell genug für mehrstellige MiB-Dateien im Debug-Testprofil (`B-1004`).
fn contains_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    let m = needle.len();
    if m == 0 {
        return true;
    }
    if m > haystack.len() {
        return false;
    }
    let last_idx = m - 1;
    let Some(&needle_last) = needle.last() else {
        return false;
    };
    let mut shift = [m; 256];
    for (idx, &byte) in needle.iter().take(last_idx).enumerate() {
        if let Some(slot) = shift.get_mut(usize::from(byte)) {
            *slot = last_idx - idx;
        }
    }
    let mut pos = 0usize;
    while let Some(end) = pos.checked_add(m) {
        if end > haystack.len() {
            break;
        }
        let Some(&hay_last) = haystack.get(end - 1) else {
            break;
        };
        if hay_last == needle_last && haystack.get(pos..end) == Some(needle) {
            return true;
        }
        let step = shift.get(usize::from(hay_last)).copied().unwrap_or(1);
        pos = pos.saturating_add(step);
    }
    false
}

/// Reines Rust-SHA-256 nach FIPS 180-4 ohne externe Abhängigkeiten und ohne `[]`-Indexing.
fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a_2f98,
        0x7137_4491,
        0xb5c0_fbcf,
        0xe9b5_dba5,
        0x3956_c25b,
        0x59f1_11f1,
        0x923f_82a4,
        0xab1c_5ed5,
        0xd807_aa98,
        0x1283_5b01,
        0x2431_85be,
        0x550c_7dc3,
        0x72be_5d74,
        0x80de_b1fe,
        0x9bdc_06a7,
        0xc19b_f174,
        0xe49b_69c1,
        0xefbe_4786,
        0x0fc1_9dc6,
        0x240c_a1cc,
        0x2de9_2c6f,
        0x4a74_84aa,
        0x5cb0_a9dc,
        0x76f9_88da,
        0x983e_5152,
        0xa831_c66d,
        0xb003_27c8,
        0xbf59_7fc7,
        0xc6e0_0bf3,
        0xd5a7_9147,
        0x06ca_6351,
        0x1429_2967,
        0x27b7_0a85,
        0x2e1b_2138,
        0x4d2c_6dfc,
        0x5338_0d13,
        0x650a_7354,
        0x766a_0abb,
        0x81c2_c92e,
        0x9272_2c85,
        0xa2bf_e8a1,
        0xa81a_664b,
        0xc24b_8b70,
        0xc76c_51a3,
        0xd192_e819,
        0xd699_0624,
        0xf40e_3585,
        0x106a_a070,
        0x19a4_c116,
        0x1e37_6c08,
        0x2748_774c,
        0x34b0_bcb5,
        0x391c_0cb3,
        0x4ed8_aa4a,
        0x5b9c_ca4f,
        0x682e_6ff3,
        0x748f_82ee,
        0x78a5_636f,
        0x84c8_7814,
        0x8cc7_0208,
        0x90be_fffa,
        0xa450_6ceb,
        0xbef9_a3f7,
        0xc671_78f2,
    ];
    let mut state: [u32; 8] = [
        0x6a09_e667,
        0xbb67_ae85,
        0x3c6e_f372,
        0xa54f_f53a,
        0x510e_527f,
        0x9b05_688c,
        0x1f83_d9ab,
        0x5be0_cd19,
    ];
    let bit_len = u64::try_from(data.len())
        .unwrap_or(u64::MAX)
        .wrapping_mul(8);
    let mut padded = Vec::with_capacity(data.len().saturating_add(72));
    padded.extend_from_slice(data);
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for block in padded.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (dst, chunk) in w.iter_mut().take(16).zip(block.chunks_exact(4)) {
            if let Ok(arr) = <[u8; 4]>::try_from(chunk) {
                *dst = u32::from_be_bytes(arr);
            }
        }
        for i in 16..64 {
            let w15 = w.get(i - 15).copied().unwrap_or(0);
            let w2 = w.get(i - 2).copied().unwrap_or(0);
            let w16 = w.get(i - 16).copied().unwrap_or(0);
            let w7 = w.get(i - 7).copied().unwrap_or(0);
            let s0 = w15.rotate_right(7) ^ w15.rotate_right(18) ^ (w15 >> 3);
            let s1 = w2.rotate_right(17) ^ w2.rotate_right(19) ^ (w2 >> 10);
            if let Some(slot) = w.get_mut(i) {
                *slot = w16.wrapping_add(s0).wrapping_add(w7).wrapping_add(s1);
            }
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = state;
        for (&wi, &ki) in w.iter().zip(K.iter()) {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(ki)
                .wrapping_add(wi);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (dst, add) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *dst = dst.wrapping_add(add);
        }
    }

    let mut out = [0u8; 32];
    for (dst, word) in out.chunks_exact_mut(4).zip(state) {
        dst.copy_from_slice(&word.to_be_bytes());
    }
    out
}

fn utf16_le(s: &str) -> Vec<u8> {
    s.encode_utf16().flat_map(u16::to_le_bytes).collect()
}

fn utf16_be(s: &str) -> Vec<u8> {
    s.encode_utf16().flat_map(u16::to_be_bytes).collect()
}

fn f32_le_bytes(vector: &[f32]) -> Vec<u8> {
    vector.iter().flat_map(|v| v.to_le_bytes()).collect()
}

struct MultiNeedle {
    label: String,
    utf8_exact: String,
    utf8_lower: String,
    raw_patterns: Vec<(&'static str, Vec<u8>)>,
}

fn build_multi_needles(canaries: &[String], vectors: &[&[f32]]) -> Vec<MultiNeedle> {
    let mut needles = Vec::with_capacity(canaries.len().saturating_add(vectors.len()));
    for canary in canaries {
        let exact = stem(canary).to_string();
        let lower = exact.to_ascii_lowercase();
        let canary_lower = canary.to_ascii_lowercase();
        let mut raw_patterns = vec![
            ("utf16le", utf16_le(&exact)),
            ("utf16be", utf16_be(&exact)),
            ("sha256", sha256(canary.as_bytes()).to_vec()),
            ("sha256-stem", sha256(exact.as_bytes()).to_vec()),
        ];
        if lower != exact {
            raw_patterns.push(("utf16le-lower", utf16_le(&lower)));
            raw_patterns.push(("utf16be-lower", utf16_be(&lower)));
        }
        if canary_lower != *canary {
            raw_patterns.push(("sha256-lower", sha256(canary_lower.as_bytes()).to_vec()));
        }
        needles.push(MultiNeedle {
            label: canary.clone(),
            utf8_exact: exact,
            utf8_lower: lower,
            raw_patterns,
        });
    }
    for (idx, vector) in vectors.iter().enumerate() {
        needles.push(MultiNeedle {
            label: format!("vector[{idx}]"),
            utf8_exact: String::new(),
            utf8_lower: String::new(),
            raw_patterns: vec![("f32-le", f32_le_bytes(vector))],
        });
    }
    needles
}

/// Je Kanarie die Dateien, die sie im UTF-8-Klartext oder Dateinamen tragen (Positivkontrolle
/// und Verteilung WAL vs. SSTable).
fn occurrences(data: &Path, canaries: &[String]) -> Res<Vec<(String, Vec<String>)>> {
    let mut found: Vec<(String, Vec<String>)> =
        canaries.iter().map(|c| (c.clone(), Vec::new())).collect();
    for path in files(data)? {
        let bytes = io(&path, std::fs::read(&path))?;
        // `str::contains` statt eigener Fensterschleife: Die vorkompilierte Standardbibliothek
        // sucht auch im Debug-Testlauf schnell. Die Kanarien sind reines ASCII.
        let exact_text = String::from_utf8_lossy(&bytes);
        let lower_text = exact_text.to_ascii_lowercase();
        // Dateiname zählt mit: auch er ist Teil dessen, was auf dem Medium bleibt.
        let name = path
            .strip_prefix(data)
            .unwrap_or(&path)
            .display()
            .to_string();
        let lower_name = name.to_ascii_lowercase();
        for (canary, hits) in &mut found {
            let needle = stem(canary);
            let lower_needle = needle.to_ascii_lowercase();
            if exact_text.contains(needle)
                || lower_text.contains(&lower_needle)
                || name.contains(needle)
                || lower_name.contains(&lower_needle)
            {
                hits.push(name.clone());
            }
        }
    }
    Ok(found)
}

/// Rohdatei-Forensik über alle Darstellungen (`B-1004`):
/// - UTF-8 (exakt & lowercase, inkl. Dateiname),
/// - UTF-16LE und UTF-16BE,
/// - ungesalzener SHA-256-Digest (32 Rohbytes),
/// - IEEE-754-`f32`-LE-Bytefolgen von Vektoren.
fn raw_occurrences_multi_encoding(
    data: &Path,
    canaries: &[String],
    vectors: &[&[f32]],
) -> Res<Vec<(String, Vec<String>)>> {
    let needles = build_multi_needles(canaries, vectors);
    let mut found: Vec<(String, Vec<String>)> = needles
        .iter()
        .map(|n| (n.label.clone(), Vec::new()))
        .collect();
    for path in files(data)? {
        let bytes = io(&path, std::fs::read(&path))?;
        let exact_text = String::from_utf8_lossy(&bytes);
        let lower_text = exact_text.to_ascii_lowercase();
        let name = path
            .strip_prefix(data)
            .unwrap_or(&path)
            .display()
            .to_string();
        let lower_name = name.to_ascii_lowercase();
        for (needle, (_, hits)) in needles.iter().zip(found.iter_mut()) {
            if !needle.utf8_exact.is_empty()
                && (exact_text.contains(&needle.utf8_exact)
                    || lower_text.contains(&needle.utf8_lower)
                    || name.contains(&needle.utf8_exact)
                    || lower_name.contains(&needle.utf8_lower))
            {
                hits.push(format!("{name} [utf8]"));
            }
            for (encoding, pattern) in &needle.raw_patterns {
                if contains_bytes(&bytes, pattern) {
                    hits.push(format!("{name} [{encoding}]"));
                }
            }
        }
    }
    Ok(found)
}

/// Positivkontrolle: jede Kanarie liegt wirklich im Klartext auf der Platte.
fn assert_present(data: &Path, canaries: &[String], phase: &str) -> Res {
    let missing: Vec<String> = occurrences(data, canaries)?
        .into_iter()
        .filter(|(_, hits)| hits.is_empty())
        .map(|(canary, _)| canary)
        .collect();
    ensure(
        missing.is_empty(),
        format!("{phase}: Positivkontrolle ungültig, nicht gefunden: {missing:?}"),
    )
}

fn assert_absent(data: &Path, canaries: &[String], phase: &str) -> Res {
    let left: Vec<(String, Vec<String>)> = raw_occurrences_multi_encoding(data, canaries, &[])?
        .into_iter()
        .filter(|(_, hits)| !hits.is_empty())
        .collect();
    ensure(left.is_empty(), format!("{phase}: LÖSCHREST {left:?}"))
}

fn copy_store(from: &Path) -> Res<tempfile::TempDir> {
    let to = tmp()?;
    for path in files(from)? {
        let target = to
            .path()
            .join(path.strip_prefix(from).map_err(|e| e.to_string())?);
        if let Some(parent) = target.parent() {
            io(parent, std::fs::create_dir_all(parent))?;
        }
        io(&path, std::fs::copy(&path, &target))?;
    }
    Ok(to)
}

fn filler_corpus(tag: &str) -> Res<tempfile::TempDir> {
    let dir = tmp()?;
    for file in 0..FILLER_FILES {
        let mut text = String::with_capacity(FILLER_BYTES + 128);
        let mut line = 0;
        while text.len() < FILLER_BYTES {
            text.push_str(&format!(
                "Protokollzeile {tag} {file} {line}: Messwert abgezeichnet und abgelegt.\n\n"
            ));
            line += 1;
        }
        let path = dir.path().join(format!("fuell-{tag}-{file:02}.txt"));
        io(&path, std::fs::write(&path, text))?;
    }
    Ok(dir)
}

/// Kompakter 64-KiB-Korpus (1 Datei) für Verdichtungs- und Generationswechsel-Prüfungen
/// nach dem Löschen (`B-1004`).
fn compact_probe_corpus(tag: &str) -> Res<tempfile::TempDir> {
    let dir = tmp()?;
    let mut text = String::with_capacity(COMPACT_FILLER_BYTES + 128);
    let mut line = 0;
    while text.len() < COMPACT_FILLER_BYTES {
        text.push_str(&format!(
            "Verdichtungsprobe {tag} {line}: Nachfolgegeneration protokolliert.\n\n"
        ));
        line += 1;
    }
    let path = dir.path().join(format!("probe-{tag}.txt"));
    io(&path, std::fs::write(&path, text))?;
    Ok(dir)
}

fn ingest(data: &Path, folder: &Path) -> Res {
    cli(data, &["ingest".into(), folder.into()]).map(drop)
}

/// Neustart, Verdichtung über MCP, weitere Schreibvorgänge mit Flush.
fn restart_and_compact(data: &Path, filler: &Path) -> Res {
    {
        let mut mcp = Mcp::start(data, &[])?;
        mcp.call("contextra_compact", json!({"force": true}))?;
    }
    ingest(data, filler)?;
    let mut mcp = Mcp::start(data, &[])?;
    mcp.call("contextra_compact", json!({"force": true}))?;
    Ok(())
}

/// War der Befehl nach `delay` schon fertig, ist `delay` die neue Obergrenze seiner Dauer. So
/// treffen die späteren Abbruchpunkte auch dann, wenn die Referenz unter Last gemessen wurde.
fn shorter(full: Duration, delay: Duration) -> Duration {
    full.min(delay).max(Duration::from_millis(1))
}

// --- CLI -------------------------------------------------------------------------------

struct CliStore {
    data: tempfile::TempDir,
    _corpus: tempfile::TempDir,
    source: String,
    canaries: Vec<String>,
}

const KEPT: &str = "bleibtbestehenkanarie";

fn prepare_cli() -> Res<CliStore> {
    let data = tmp()?;
    let corpus = tmp()?;
    let root = io(corpus.path(), std::fs::canonicalize(corpus.path()))?;
    let folder = root.join("kqzverzeichnisvwx");
    io(&folder, std::fs::create_dir(&folder))?;
    let file = folder.join("kqzdateinamevwx.md");
    let kept = root.join("behalten.md");
    io(&kept, std::fs::write(&kept, format!("Vermerk {KEPT}.\n")))?;
    let old = "# Titel kqzalttitelvwx\n\nText kqzalttextvwx der alten Fassung.\n";
    io(&file, std::fs::write(&file, old))?;
    ingest(data.path(), &root)?;
    let new = "# Titel kqztitelvwx\n\nText kqztextvwx der neuen Fassung.\n";
    io(&file, std::fs::write(&file, new))?;
    ingest(data.path(), &root)?;

    let canaries: Vec<String> = [
        "kqzverzeichnisvwx",
        "kqzdateinamevwx",
        "kqztitelvwx",
        "kqztextvwx",
    ]
    .map(String::from)
    .to_vec();
    // Vor dem Flush liegt alles im WAL, danach auch in SSTables.
    assert_present(data.path(), &canaries, "CLI nach ingest")?;
    ingest(data.path(), filler_corpus("cli")?.path())?;
    assert_present(data.path(), &canaries, "CLI vor erase")?;
    let distribution = occurrences(data.path(), &canaries)?;
    ensure(
        distribution
            .iter()
            .all(|(_, f)| f.iter().any(|n| !n.starts_with("wal_"))),
        format!("Kanarien nur im WAL, Flush fehlt: {distribution:?}"),
    )?;
    for canary in ["kqztitelvwx", "kqztextvwx"] {
        let found = cli_search(data.path(), canary)?;
        ensure(
            !containing(&found, canary).is_empty(),
            format!("{canary} vor erase nicht auffindbar: {found:?}"),
        )?;
    }
    let source = file.to_str().ok_or("Pfad ist kein UTF-8")?.to_string();
    Ok(CliStore {
        data,
        _corpus: corpus,
        source,
        canaries,
    })
}

/// Die alte Fassung wird mitgeprüft, ihre Positivkontrolle lief beim Aufbau nicht: Sie
/// darf schon durch das Überschreiben verschwunden sein.
fn cli_canaries_with_old(store: &CliStore) -> Vec<String> {
    let mut all = store.canaries.clone();
    all.extend(["kqzalttitelvwx", "kqzalttextvwx"].map(String::from));
    all
}

fn erase_args(source: &str) -> Vec<OsString> {
    vec![
        "erase".into(),
        source.into(),
        "--stage".into(),
        "purged".into(),
    ]
}

fn verify_exit(data: &Path, source: &str) -> Res<Option<i32>> {
    let args: [OsString; 2] = ["verify-erased".into(), source.into()];
    let out = cli_command(data, &args)?
        .output()
        .map_err(|e| format!("CLI-Start fehlgeschlagen: {e}"))?;
    Ok(out.status.code())
}

fn check_purged(data: &Path, store: &CliStore, phase: &str) -> Res {
    let canaries = cli_canaries_with_old(store);
    assert_absent(data, &canaries, phase)?;
    let code = verify_exit(data, &store.source)?;
    ensure(
        code == Some(0),
        format!("{phase}: verify-erased liefert {code:?}"),
    )?;
    let found = cli_search(data, KEPT)?;
    ensure(
        !containing(&found, KEPT).is_empty(),
        format!("{phase}: behaltenes Dokument fehlt: {found:?}"),
    )
}

#[test]
fn b1003_cli_erase_leaves_no_canary() -> Res {
    let store = prepare_cli()?;
    let data = store.data.path();
    let reports = tmp()?;
    let report = reports.path().join("bericht.json");
    let mut args = erase_args(&store.source);
    args.extend(["--report".into(), report.clone().into()]);
    cli(data, &args)?;
    check_purged(data, &store, "CLI direkt nach erase")?;
    let text = io(&report, std::fs::read_to_string(&report))?;
    for canary in cli_canaries_with_old(&store) {
        ensure(
            !text.contains(stem(&canary)),
            format!("Löschbericht nennt {canary}: {text}"),
        )?;
    }
    restart_and_compact(data, compact_probe_corpus("nach")?.path())?;
    check_purged(data, &store, "CLI nach Neustart und Verdichtung")
}

/// Nach einem Abbruch: fortsetzen. Entweder ist die Löschung belegt und restlos, oder sie
/// wurde nie angenommen; dann ist die Quelle vollständig da und eine neue Löschung gelingt.
fn recover_and_check(data: &Path, store: &CliStore, phase: &str) -> Res {
    cli(data, &["erase".into(), "--resume".into()]).map_err(|e| format!("{phase}: {e}"))?;
    let code = verify_exit(data, &store.source)?;
    if code != Some(0) {
        let found = cli_search(data, "kqztextvwx")?;
        ensure(
            !containing(&found, "kqztextvwx").is_empty(),
            format!(
                "{phase}: weder belegt gelöscht noch vollständig vorhanden (verify-erased {code:?}): {found:?}"
            ),
        )?;
        cli(data, &erase_args(&store.source)).map_err(|e| format!("{phase}: {e}"))?;
    }
    check_purged(data, store, phase)
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "SIGKILL: nur Linux")]
fn b1003_cli_erase_survives_sigkill() -> Res {
    let store = prepare_cli()?;
    let probe = copy_store(store.data.path())?;
    #[expect(clippy::disallowed_methods, reason = "Testharness: Dauer messen")]
    let start = Instant::now();
    cli(probe.path(), &erase_args(&store.source))?;
    let mut full = start.elapsed();

    let kill_probe = compact_probe_corpus("kill")?;
    let mut interrupted = 0;
    let mut failures = Vec::new();
    for percent in KILL_AT {
        let data = copy_store(store.data.path())?;
        let mut child = cli_command(data.path(), &erase_args(&store.source))?
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| e.to_string())?;
        let delay = full * percent / 100;
        thread::sleep(delay);
        if child.try_wait().map_err(|e| e.to_string())?.is_none() {
            interrupted += 1;
        } else {
            full = shorter(full, delay);
        }
        child.kill().map_err(|e| e.to_string())?;
        child.wait().map_err(|e| e.to_string())?;
        let phase = format!("CLI SIGKILL bei {percent} % von {full:?}");
        if let Err(e) = recover_and_check(data.path(), &store, &phase) {
            failures.push(e);
            continue;
        }
        if let Err(e) = restart_and_compact(data.path(), kill_probe.path())
            .and_then(|()| check_purged(data.path(), &store, &format!("{phase}, verdichtet")))
        {
            failures.push(e);
        }
    }
    ensure(failures.is_empty(), failures.join("\n"))?;
    ensure(
        interrupted >= KILL_AT.len() / 2,
        format!("nur {interrupted} Abbrüche trafen die laufende Löschung ({full:?})"),
    )
}

// --- CLI verschlüsselt ------------------------------------------------------------------

/// Abbruchzeitpunkte des verschlüsselten Laufs: vor, während und nach dem Löschlauf.
const KILL_AT_ENCRYPTED: [u32; 5] = [2, 35, 65, 85, 98];

struct EncryptedStore {
    data: tempfile::TempDir,
    _corpus: tempfile::TempDir,
    /// Schlüsseldatei außerhalb des Datenverzeichnisses.
    keys: tempfile::TempDir,
    source: String,
}

fn keyed(keys: &Path, args: &[&str]) -> Vec<OsString> {
    let mut all: Vec<OsString> = args.iter().map(Into::into).collect();
    all.push("--key-file".into());
    all.push(keys.join("key").into());
    all
}

fn prepare_encrypted() -> Res<EncryptedStore> {
    let data = tmp()?;
    let corpus = tmp()?;
    let keys = tmp()?;
    let key = keys.path().join("key");
    io(
        &key,
        std::fs::write(&key, "ein-geheimnis-mit-mindestens-32-bytes-laenge"),
    )?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        io(
            &key,
            std::fs::set_permissions(&key, std::fs::Permissions::from_mode(0o600)),
        )?;
    }
    let root = io(corpus.path(), std::fs::canonicalize(corpus.path()))?;
    let file = root.join("kqzdateinamevwx.md");
    let kept = root.join("behalten.md");
    io(&kept, std::fs::write(&kept, format!("Vermerk {KEPT}.\n")))?;
    io(&file, std::fs::write(&file, "Text kqztextvwx.\n"))?;
    let filler = filler_corpus("krypt")?;
    for folder in [root.as_path(), filler.path()] {
        let folder = folder.to_str().ok_or("Pfad ist kein UTF-8")?;
        cli(data.path(), &keyed(keys.path(), &["ingest", folder]))?;
    }
    let source = file.to_str().ok_or("Pfad ist kein UTF-8")?.to_string();
    Ok(EncryptedStore {
        data,
        _corpus: corpus,
        keys,
        source,
    })
}

fn encrypted_search(data: &Path, keys: &Path, needle: &str) -> Res<bool> {
    let out = cli(data, &keyed(keys, &["search", needle, "--json"]))?;
    let value: Value = serde_json::from_str(&out).map_err(|e| e.to_string())?;
    Ok(!containing(&hits(&value)?, needle).is_empty())
}

/// Verschlüsselt belegt das Siegel allein (`D-226`); der Beleg muss das sagen.
fn check_encrypted(data: &Path, store: &EncryptedStore, phase: &str) -> Res {
    let keys = store.keys.path();
    let out = cli(
        data,
        &keyed(keys, &["verify-erased", &store.source, "--json"]),
    )
    .map_err(|e| format!("{phase}: {e}"))?;
    let report: Value = serde_json::from_str(&out).map_err(|e| e.to_string())?;
    ensure(
        report.get("evidence").and_then(Value::as_str) == Some("purged")
            && report.get("basis").and_then(Value::as_str) == Some("seal"),
        format!("{phase}: {report}"),
    )?;
    assert_absent(
        data,
        &["kqztextvwx", "kqzdateinamevwx"].map(String::from),
        phase,
    )?;
    ensure(
        !encrypted_search(data, keys, "kqztextvwx")?,
        format!("{phase}: gelöschter Text auffindbar"),
    )?;
    ensure(
        encrypted_search(data, keys, KEPT)?,
        format!("{phase}: behaltenes Dokument fehlt"),
    )
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "SIGKILL: nur Linux")]
fn b1003_cli_encrypted_erase_survives_sigkill() -> Res {
    let store = prepare_encrypted()?;
    let keys = store.keys.path();
    let erase = keyed(keys, &["erase", &store.source, "--stage", "purged"]);
    let probe = copy_store(store.data.path())?;
    #[expect(clippy::disallowed_methods, reason = "Testharness: Dauer messen")]
    let start = Instant::now();
    cli(probe.path(), &erase)?;
    let mut full = start.elapsed();
    check_encrypted(probe.path(), &store, "verschlüsselt ohne Abbruch")?;

    let mut interrupted = 0;
    let mut failures = Vec::new();
    for percent in KILL_AT_ENCRYPTED {
        let data = copy_store(store.data.path())?;
        let mut child = cli_command(data.path(), &erase)?
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| e.to_string())?;
        let delay = full * percent / 100;
        thread::sleep(delay);
        if child.try_wait().map_err(|e| e.to_string())?.is_none() {
            interrupted += 1;
        } else {
            full = shorter(full, delay);
        }
        child.kill().map_err(|e| e.to_string())?;
        child.wait().map_err(|e| e.to_string())?;
        let phase = format!("verschlüsselt, SIGKILL bei {percent} % von {full:?}");
        let outcome = cli(data.path(), &keyed(keys, &["erase", "--resume"])).and_then(|_| {
            // Nie angenommen: Die Quelle ist vollständig da und wird erneut gelöscht.
            if encrypted_search(data.path(), keys, "kqztextvwx")? {
                cli(data.path(), &erase)?;
            }
            check_encrypted(data.path(), &store, &phase)
        });
        if let Err(e) = outcome {
            failures.push(format!("{phase}: {e}"));
        }
    }
    ensure(failures.is_empty(), failures.join("\n"))?;
    ensure(
        interrupted >= KILL_AT_ENCRYPTED.len() / 2,
        format!("nur {interrupted} Abbrüche trafen die laufende Löschung ({full:?})"),
    )
}

// --- MCP -------------------------------------------------------------------------------

const ID: &str = "kqzschluesselvwx";
const ALLOW_ERASE: [&str; 1] = ["--allow-erase"];
const MCP_CANARIES: [&str; 5] = [
    ID,
    "kqzmcptitelvwx",
    "kqzmcptextvwx",
    "kqzmetafeldvwx",
    "kqzmetawertvwx",
];
const MCP_OLD_CANARIES: [&str; 3] = ["kqzmcpalttextvwx", "kqzaltfeldvwx", "kqzaltwertvwx"];

fn mcp_canaries(list: &[&str]) -> Vec<String> {
    list.iter().map(|c| (*c).to_string()).collect()
}

fn mcp_all() -> Vec<String> {
    let mut all = mcp_canaries(&MCP_CANARIES);
    all.extend(mcp_canaries(&MCP_OLD_CANARIES));
    all
}

fn erase_request() -> Value {
    json!({"scope": "document", "id": ID, "confirm": true,
        "reason": "user_request", "await": "purged"})
}

fn mcp_finds(mcp: &mut Mcp, canary: &str) -> Res<bool> {
    let reply = mcp.call("contextra_search", json!({"query": canary, "k": 20}))?;
    Ok(!containing(&hits(&reply)?, canary).is_empty())
}

fn prepare_mcp() -> Res<tempfile::TempDir> {
    let data = tmp()?;
    {
        let mut mcp = Mcp::start(data.path(), &[])?;
        mcp.call(
            "contextra_insert",
            json!({"id": "bleibt", "text": format!("Vermerk {KEPT}.")}),
        )?;
        mcp.call(
            "contextra_insert",
            json!({"id": ID, "text": "Text kqzmcpalttextvwx der alten Fassung.",
                "metadata": {"kqzaltfeldvwx": "kqzaltwertvwx"}}),
        )?;
        assert_present(
            data.path(),
            &mcp_canaries(&MCP_OLD_CANARIES),
            "MCP alte Fassung",
        )?;
        mcp.call(
            "contextra_upsert",
            json!({"id": ID,
                "text": "## Titel kqzmcptitelvwx\n\nText kqzmcptextvwx der neuen Fassung.",
                "metadata": {"kqzmetafeldvwx": "kqzmetawertvwx"}}),
        )?;
        ensure(
            mcp_finds(&mut mcp, "kqzmcptextvwx")?,
            "MCP: Text vor erase nicht auffindbar",
        )?;
    }
    ingest(data.path(), filler_corpus("mcp")?.path())?;
    let canaries = mcp_canaries(&MCP_CANARIES);
    assert_present(data.path(), &canaries, "MCP vor erase")?;
    let distribution = occurrences(data.path(), &canaries)?;
    ensure(
        distribution
            .iter()
            .all(|(_, f)| f.iter().any(|n| !n.starts_with("wal_"))),
        format!("Kanarien nur im WAL, Flush fehlt: {distribution:?}"),
    )?;
    Ok(data)
}

fn mcp_check_purged(data: &Path, phase: &str) -> Res {
    assert_absent(data, &mcp_all(), phase)?;
    let mut mcp = Mcp::start(data, &[])?;
    let status = mcp.call("contextra_erase_status", json!({"id": ID}))?;
    ensure(
        status.get("state").and_then(Value::as_str) == Some("purged"),
        format!("{phase}: Status {status}"),
    )?;
    ensure(
        mcp_finds(&mut mcp, KEPT)?,
        format!("{phase}: behaltenes Dokument fehlt"),
    )
}

#[test]
fn b1003_mcp_erase_leaves_no_canary() -> Res {
    let data = prepare_mcp()?;
    {
        let mut mcp = Mcp::start_with(data.path(), &[], &ALLOW_ERASE)?;
        let reply = mcp.call("contextra_erase", erase_request())?;
        ensure(
            reply.get("state").and_then(Value::as_str) == Some("purged"),
            format!("erase meldet nicht purged: {reply}"),
        )?;
        // Bei laufendem Server: Die Zusage gilt mit der Antwort, nicht erst nach dem Beenden.
        assert_absent(data.path(), &mcp_all(), "MCP bei laufendem Server")?;
    }
    mcp_check_purged(data.path(), "MCP nach Neustart")?;
    restart_and_compact(data.path(), compact_probe_corpus("nach")?.path())?;
    mcp_check_purged(data.path(), "MCP nach Verdichtung")
}

fn mcp_recover_and_check(data: &Path, phase: &str) -> Res {
    cli(data, &["erase".into(), "--resume".into()]).map_err(|e| format!("{phase}: {e}"))?;
    let status = {
        let mut mcp = Mcp::start_with(data, &[], &ALLOW_ERASE)?;
        let status = mcp.call("contextra_erase_status", json!({"id": ID}))?;
        if status.get("state").and_then(Value::as_str) == Some("active") {
            ensure(
                mcp_finds(&mut mcp, "kqzmcptextvwx")?,
                format!("{phase}: aktiv, aber nicht auffindbar"),
            )?;
            mcp.call("contextra_erase", erase_request())?;
        }
        status
    };
    mcp_check_purged(data, &format!("{phase} (nach Resume: {status})"))
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "SIGKILL: nur Linux")]
fn b1003_mcp_erase_survives_sigkill() -> Res {
    let store = prepare_mcp()?;
    let probe = copy_store(store.path())?;
    let mut full = {
        let mut mcp = Mcp::start_with(probe.path(), &[], &ALLOW_ERASE)?;
        #[expect(clippy::disallowed_methods, reason = "Testharness: Dauer messen")]
        let start = Instant::now();
        mcp.call("contextra_erase", erase_request())?;
        start.elapsed().max(Duration::from_millis(1))
    };

    let kill_probe = compact_probe_corpus("kill")?;
    let mut interrupted = 0;
    let mut failures = Vec::new();
    for percent in KILL_AT {
        let data = copy_store(store.path())?;
        {
            let mut mcp = Mcp::start_with(data.path(), &[], &ALLOW_ERASE)?;
            mcp.send("contextra_erase", erase_request())?;
            let delay = full * percent / 100;
            thread::sleep(delay);
            if mcp.answered() {
                full = shorter(full, delay);
            } else {
                interrupted += 1;
            }
        } // `Drop` beendet den Server mit SIGKILL.
        let phase = format!("MCP SIGKILL bei {percent} % von {full:?}");
        if let Err(e) = mcp_recover_and_check(data.path(), &phase) {
            failures.push(e);
            continue;
        }
        if let Err(e) = restart_and_compact(data.path(), kill_probe.path())
            .and_then(|()| mcp_check_purged(data.path(), &format!("{phase}, verdichtet")))
        {
            failures.push(e);
        }
    }
    ensure(failures.is_empty(), failures.join("\n"))?;
    ensure(
        interrupted >= KILL_AT.len() / 2,
        format!("nur {interrupted} Abbrüche trafen die laufende Löschung ({full:?})"),
    )
}

/// Positiv- und Negativkontrolle für `raw_occurrences_multi_encoding` (`B-1004`):
/// UTF-8 (exakt & lowercase), UTF-16LE, UTF-16BE, ungesalzenes SHA-256 (inkl. FIPS-180-4-Vektor)
/// und IEEE-754-`f32`-LE-Vektorbytes.
#[test]
fn b1004_multi_encoding_scanner_positivkontrolle() -> Res {
    // FIPS 180-4 Standardvektor SHA-256("abc").
    let expected_abc: [u8; 32] = [
        0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea, 0x41, 0x41, 0x40, 0xde, 0x5d, 0xae, 0x22,
        0x23, 0xb0, 0x03, 0x61, 0xa3, 0x96, 0x17, 0x7a, 0x9c, 0xb4, 0x10, 0xff, 0x61, 0xf2, 0x00,
        0x15, 0xad,
    ];
    ensure(
        sha256(b"abc") == expected_abc,
        "SHA-256-Selbsttest gegen FIPS-180-4-Vektor \"abc\" fehlgeschlagen",
    )?;

    let canary = "KqzScannerProbeVwx".to_string();
    let vector: [f32; 4] = [0.137_254_9, -0.419_607_85, 0.725_490_2, -0.827_451];
    let cases: [(&str, Vec<u8>, &str); 6] = [
        ("utf8-exact", stem(&canary).as_bytes().to_vec(), "[utf8]"),
        (
            "utf8-lower",
            stem(&canary).to_ascii_lowercase().as_bytes().to_vec(),
            "[utf8]",
        ),
        ("utf16le", utf16_le(stem(&canary)), "[utf16le]"),
        ("utf16be", utf16_be(stem(&canary)), "[utf16be]"),
        ("sha256", sha256(canary.as_bytes()).to_vec(), "[sha256]"),
        ("f32-le", f32_le_bytes(&vector), "[f32-le]"),
    ];
    for (name, payload, tag) in cases {
        let dir = tmp()?;
        let mut blob = vec![0xAAu8; 64];
        blob.extend_from_slice(&payload);
        blob.extend_from_slice(&[0x55u8; 64]);
        let path = dir.path().join(format!("{name}.bin"));
        io(&path, std::fs::write(&path, blob))?;
        let found =
            raw_occurrences_multi_encoding(dir.path(), std::slice::from_ref(&canary), &[&vector])?;
        let matched = found
            .iter()
            .any(|(_, hits)| hits.iter().any(|h| h.contains(tag)));
        ensure(
            matched,
            format!("Positivkontrolle {name} ({tag}) nicht erkannt: {found:?}"),
        )?;
    }

    // Negativkontrolle auf fremdem Inhalt.
    let clean = tmp()?;
    let clean_file = clean.path().join("sauber.bin");
    io(
        &clean_file,
        std::fs::write(&clean_file, b"voellig fremder inhalt ohne treffer"),
    )?;
    let clean_hits: Vec<_> = raw_occurrences_multi_encoding(clean.path(), &[canary], &[&vector])?
        .into_iter()
        .filter(|(_, hits)| !hits.is_empty())
        .collect();
    ensure(
        clean_hits.is_empty(),
        format!("Negativkontrolle meldet Fehlalarm: {clean_hits:?}"),
    )
}
