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

/// Je Kanarie die Dateien, die sie tragen.
fn occurrences(data: &Path, canaries: &[String]) -> Res<Vec<(String, Vec<String>)>> {
    let mut found: Vec<(String, Vec<String>)> =
        canaries.iter().map(|c| (c.clone(), Vec::new())).collect();
    for path in files(data)? {
        let bytes = io(&path, std::fs::read(&path))?;
        // `str::contains` statt eigener Fensterschleife: Die vorkompilierte Standardbibliothek
        // sucht auch im Debug-Testlauf schnell. Die Kanarien sind reines ASCII.
        let mut text = String::from_utf8_lossy(&bytes).into_owned();
        text.make_ascii_lowercase();
        // Dateiname zählt mit: auch er ist Teil dessen, was auf dem Medium bleibt.
        let name = path
            .strip_prefix(data)
            .unwrap_or(&path)
            .display()
            .to_string();
        let lower_name = name.to_ascii_lowercase();
        for (canary, hits) in &mut found {
            let needle = stem(canary);
            if text.contains(needle) || lower_name.contains(needle) {
                hits.push(name.clone());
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
    let left: Vec<(String, Vec<String>)> = occurrences(data, canaries)?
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
    restart_and_compact(data, filler_corpus("nach")?.path())?;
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
        if let Err(e) = restart_and_compact(data.path(), filler_corpus("kill")?.path())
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
    restart_and_compact(data.path(), filler_corpus("nach")?.path())?;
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
        if let Err(e) = restart_and_compact(data.path(), filler_corpus("kill")?.path())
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
