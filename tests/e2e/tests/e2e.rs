//! `E2E-0`..`E2E-3` nach `docs/SPEC.md` §10.4. Siehe `tests/e2e/README.md`.

use std::ffi::OsString;
use std::path::Path;
use std::process::Stdio;
use std::thread;
use std::time::{Duration, Instant};

use contextra_e2e::{
    cli, cli_command, cli_search, containing, ensure, fixtures, hits, is_degraded, FakeOllama, Mcp,
    Res,
};
use serde_json::{json, Value};

fn tmp() -> Res<tempfile::TempDir> {
    tempfile::tempdir().map_err(|e| e.to_string())
}

fn source_of(hit: &Value) -> Res<String> {
    hit.get("source")
        .or_else(|| hit.pointer("/metadata/source"))
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| format!("Treffer ohne Quelle: {hit}"))
}

/// ingest → search mit Quelle → delete → leer → Neustart → leer.
fn ingest_search_delete(folder: &Path, expected: &[(&str, &str)]) -> Res {
    let data = tmp()?;
    cli(data.path(), &["ingest".into(), folder.into()])?;
    for (canary, file) in expected {
        let found = cli_search(data.path(), canary)?;
        let hit = *containing(&found, canary)
            .first()
            .ok_or_else(|| format!("{canary} nicht gefunden: {found:?}"))?;
        let source = source_of(hit)?;
        ensure(
            source.ends_with(file),
            format!("{canary}: Quelle {source} statt {file}"),
        )?;
        cli(data.path(), &["delete".into(), source.into()])?;
        // Jeder Aufruf ist ein neuer Prozess; die zweite Runde belegt den Neustart.
        for phase in ["nach delete", "nach Neustart"] {
            let rest = cli_search(data.path(), canary)?;
            ensure(
                containing(&rest, canary).is_empty(),
                format!("{canary} {phase} noch auffindbar: {rest:?}"),
            )?;
        }
    }
    Ok(())
}

#[test]
fn e2e_0_ingest_search_delete_restart() -> Res {
    ingest_search_delete(
        &fixtures().join("text"),
        &[
            ("zaunkoenigmarkdown", "kanarie.md"),
            ("rohrdommeltext", "notiz.txt"),
        ],
    )
}

#[test]
fn e2e_0_pdf_docx() -> Res {
    // Fixtures `binary/kanarie.{pdf,docx}` liegen unter `tests/fixtures/e2e/binary`.
    ingest_search_delete(
        &fixtures().join("binary"),
        &[
            ("wiedehopfpdf", "kanarie.pdf"),
            ("neuntoeterdocx", "kanarie.docx"),
        ],
    )
}

const SECTIONS: [&str; 4] = ["kiebitzeins", "kiebitzzwei", "kiebitzdrei", "kiebitzvier"];

fn long_document() -> String {
    SECTIONS
        .iter()
        .map(|canary| {
            let filler = "Die Wartung der Anlage folgt dem Pruefplan. ".repeat(60);
            format!("## Abschnitt {canary}\n\n{canary} {filler}\n\n")
        })
        .collect()
}

fn mcp_search(mcp: &mut Mcp, query: &str) -> Res<Value> {
    mcp.call("contextra_search", json!({"query": query, "k": 20}))
}

#[test]
fn e2e_1_mcp_delete_removes_all_chunks() -> Res {
    let data = tmp()?;
    let ollama = FakeOllama::start()?;
    // `CONTEXTRA_E2E_PROVIDER=mock` nur für die Diagnose gegen den Alt-Server.
    #[expect(
        clippy::disallowed_methods,
        reason = "Testharness: Diagnose-Schalter für den Alt-Server"
    )]
    let provider = std::env::var("CONTEXTRA_E2E_PROVIDER").unwrap_or_else(|_| "ollama".into());
    let env = [
        ("CONTEXTRA_EMBEDDING_PROVIDER", provider.as_str()),
        ("CONTEXTRA_EMBEDDING_BASE_URL", ollama.url.as_str()),
    ];
    let mut mcp = Mcp::start(data.path(), &env)?;

    mcp.call(
        "contextra_insert",
        json!({"id": "beifang", "text": "Ein unbeteiligtes Dokument ueber Lagerhaltung."}),
    )?;
    let inserted = mcp.call(
        "contextra_insert",
        json!({"id": "handbuch", "text": long_document()}),
    )?;
    let chunks = inserted
        .get("chunks_inserted")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    ensure(chunks >= 3, format!("weniger als 3 Chunks: {inserted}"))?;
    for canary in SECTIONS {
        let found = hits(&mcp_search(&mut mcp, canary)?)?;
        ensure(
            !containing(&found, canary).is_empty(),
            format!("{canary} vor delete nicht auffindbar"),
        )?;
    }

    mcp.call("contextra_delete", json!({"id": "handbuch"}))?;
    drop(mcp);

    let mut mcp = Mcp::start(data.path(), &env)?;
    let mut leftovers = Vec::new();
    for canary in SECTIONS {
        let found = hits(&mcp_search(&mut mcp, canary)?)?;
        leftovers.extend(
            containing(&found, canary)
                .iter()
                .filter_map(|hit| hit.get("id").map(Value::to_string)),
        );
    }
    ensure(
        leftovers.is_empty(),
        format!("Rest-Chunks nach delete: {leftovers:?}"),
    )
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "SPEC §10.4: nur Linux")]
fn e2e_2_degraded_then_backfill() -> Res {
    let data = tmp()?;
    let canary = "bekassinepending";
    let query = json!({"query": canary});
    {
        let mut mcp = Mcp::start(data.path(), &[])?;
        mcp.call(
            "contextra_insert",
            json!({"id": "ohne-vektor", "text": format!("Vermerk {canary} ohne Embedder.")}),
        )?;
        let reply = mcp.call("contextra_search", query.clone())?;
        ensure(
            !containing(&hits(&reply)?, canary).is_empty(),
            format!("BM25 findet {canary} nicht: {reply}"),
        )?;
        ensure(
            is_degraded(&reply),
            format!("degraded: [\"vector\"] fehlt: {reply}"),
        )?;
    }

    let ollama = FakeOllama::start()?;
    let mut mcp = Mcp::start(
        data.path(),
        &[
            ("CONTEXTRA_EMBEDDING_PROVIDER", "ollama"),
            ("CONTEXTRA_EMBEDDING_BASE_URL", ollama.url.as_str()),
        ],
    )?;
    for _ in 0..100 {
        if ollama.embedded(canary) {
            break;
        }
        thread::sleep(Duration::from_millis(100));
    }
    ensure(ollama.embedded(canary), "pending wurde nicht nachgeholt")?;
    // Das Nachholen läuft im Hintergrund: Der Embedder ist gefragt, bevor der Commit sichtbar ist.
    let mut reply = mcp.call("contextra_search", query.clone())?;
    for _ in 0..100 {
        if !is_degraded(&reply) {
            break;
        }
        thread::sleep(Duration::from_millis(100));
        reply = mcp.call("contextra_search", query.clone())?;
    }
    ensure(
        !containing(&hits(&reply)?, canary).is_empty() && !is_degraded(&reply),
        format!("nach Nachholen weiter degraded oder leer: {reply}"),
    )
}

const BULK_DOCS: usize = 2000;
const SAMPLE_STEP: usize = 97;

fn bulk_canaries(i: usize) -> (String, String) {
    // Nur Buchstaben, damit der Tokenizer das Kanarienwort nicht zerlegt.
    let tag: String = format!("{i:04}")
        .bytes()
        .map(|d| char::from(b'a' + (d - b'0')))
        .collect();
    (format!("kopf{tag}"), format!("ende{tag}"))
}

/// Wahr, sobald ein WAL-Segment den ersten `MFW5`-Frame physisch trägt.
///
/// Das Segment wird in 1-MiB-Schritten vorab genullt; die bloße Existenz der Datei
/// sagt nichts über einen Commit. Header: 24 Byte (`MFW5_HEADER_LEN`), danach folgt der
/// Frame-Sync `0xC7F5_A5C7` (Little-Endian, `wal/mfw5.rs`).
fn wal_has_written_frame(data: &Path) -> Res<bool> {
    use std::io::{Read, Seek, SeekFrom};
    const MFW5_HEADER_LEN: u64 = 24;
    const MFW5_SYNC_LE: [u8; 4] = 0xC7F5_A5C7u32.to_le_bytes();
    let Ok(entries) = std::fs::read_dir(data) else {
        return Ok(false);
    };
    for entry in entries {
        let path = entry.map_err(|e| e.to_string())?.path();
        let is_wal = path
            .file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with("wal_"));
        if !is_wal {
            continue;
        }
        let Ok(mut file) = std::fs::File::open(&path) else {
            continue;
        };
        if file.seek(SeekFrom::Start(MFW5_HEADER_LEN)).is_err() {
            continue;
        }
        let mut magic = [0u8; 4];
        if file.read_exact(&mut magic).is_ok() && magic == MFW5_SYNC_LE {
            return Ok(true);
        }
    }
    Ok(false)
}

#[test]
#[cfg_attr(
    not(any(target_os = "linux", target_os = "windows")),
    ignore = "SPEC §10.4: Linux und Windows"
)]
fn e2e_3_kill_during_bulk_ingest() -> Res {
    let corpus = tmp()?;
    let data = tmp()?;
    let filler = "Messwert protokolliert und abgezeichnet. ".repeat(120);
    for i in 0..BULK_DOCS {
        let (head, tail) = bulk_canaries(i);
        std::fs::write(
            corpus.path().join(format!("doc{i:04}.md")),
            format!("# Protokoll\n\n{head}\n\n{filler}\n\n## Schluss\n\n{filler}\n\n{tail}\n"),
        )
        .map_err(|e| e.to_string())?;
    }

    let ingest: [OsString; 2] = ["ingest".into(), corpus.path().into()];
    let mut child = cli_command(data.path(), &ingest)?
        .stdout(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    // Erst killen, wenn der Ingest committet (erster WAL-Frame liegt vor, Collection angelegt).
    // Ein fester Zeitpunkt trifft die Startphase (nur `RESERVE`, kein WAL): Dort gibt es
    // noch keine Collection, `search` meldet zu Recht Exit 3 und der Test prüfte nichts.
    #[expect(
        clippy::disallowed_methods,
        reason = "Testharness: Wanduhr-Frist für das Warten auf den ersten WAL-Frame"
    )]
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            return Err(if status.success() {
                "ingest endete vor dem Kill: Korpus zu klein oder Kill zu spät".into()
            } else {
                format!("ingest scheitert vor dem Kill: {status}")
            });
        }
        if wal_has_written_frame(data.path())? {
            break;
        }
        ensure(
            start.elapsed() < Duration::from_secs(60),
            "ingest legt binnen 60 s keinen WAL-Frame",
        )?;
        thread::sleep(Duration::from_millis(20));
    }
    thread::sleep(Duration::from_millis(150));
    if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
        return Err(format!("ingest endete vor dem Kill: {status}"));
    }
    // `kill` ist unter Unix SIGKILL, unter Windows TerminateProcess.
    child.kill().map_err(|e| e.to_string())?;
    child.wait().map_err(|e| e.to_string())?;

    let present = |canary: &str| -> Res<bool> {
        Ok(!containing(&cli_search(data.path(), canary)?, canary).is_empty())
    };
    for i in (0..BULK_DOCS).step_by(SAMPLE_STEP) {
        let (head, tail) = bulk_canaries(i);
        ensure(
            present(&head)? == present(&tail)?,
            format!("halbes Dokument sichtbar: doc{i:04}.md"),
        )?;
    }

    cli(data.path(), &ingest)?;
    for i in (0..BULK_DOCS).step_by(SAMPLE_STEP) {
        let (head, tail) = bulk_canaries(i);
        ensure(
            present(&head)? && present(&tail)?,
            format!("nach Wiederaufnahme unvollständig: doc{i:04}.md"),
        )?;
    }
    Ok(())
}

fn run_exit_code(data: &Path, args: &[OsString]) -> Res<Option<i32>> {
    let out = cli_command(data, args)?
        .output()
        .map_err(|e| format!("CLI-Start fehlgeschlagen: {e}"))?;
    Ok(out.status.code())
}

#[test]
fn e2e_exit_codes_entsprechen_d110() -> Res {
    let data = tmp()?;
    cli(
        data.path(),
        &["ingest".into(), fixtures().join("text").into()],
    )?;

    // 0: ok
    ensure(
        run_exit_code(data.path(), &["doctor".into()])? == Some(0),
        "doctor auf gesundem Store muss Exit 0 liefern",
    )?;

    // 2: Input (leeres verify-erased-Ziel)
    ensure(
        run_exit_code(data.path(), &["verify-erased".into(), "".into()])? == Some(2),
        "leeres verify-erased-Ziel muss Exit 2 liefern",
    )?;

    // 3: NotFound (unbekannte Quelle)
    ensure(
        run_exit_code(
            data.path(),
            &["delete".into(), "nicht-vorhandene-quelle".into()],
        )? == Some(3),
        "unbekannte Quelle muss Exit 3 liefern",
    )?;

    // 6: Degraded (nicht erreichbarer Embedder im doctor)
    ensure(
        run_exit_code(
            data.path(),
            &[
                "doctor".into(),
                "--embedder".into(),
                "ollama".into(),
                "--embed-url".into(),
                "http://127.0.0.1:9".into(),
            ],
        )? == Some(6),
        "nicht erreichbarer Embedder im doctor muss Exit 6 liefern",
    )?;

    // 4: Conflict (Verzeichnissperre durch laufenden MCP-Server belegt)
    {
        let _mcp = Mcp::start(data.path(), &[])?;
        ensure(
            run_exit_code(
                data.path(),
                &["ingest".into(), fixtures().join("text").into()],
            )? == Some(4),
            "belegte Verzeichnissperre muss Exit 4 liefern",
        )?;
    }

    // 7: Integrity (beschädigte WAL-Datei im doctor)
    std::fs::write(data.path().join("wal_000099.wal"), b"corrupt-wal-bytes")
        .map_err(|e| e.to_string())?;
    ensure(
        run_exit_code(data.path(), &["doctor".into()])? == Some(7),
        "beschädigtes WAL im doctor muss Exit 7 liefern",
    )?;

    // 1: Internal (ungültiger Datenpfad unter /dev/null)
    ensure(
        run_exit_code(Path::new("/dev/null/unmoeglich"), &["doctor".into()])? == Some(1),
        "I/O-Fehler unter /dev/null muss Exit 1 liefern",
    )?;

    Ok(())
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "SPEC §10.4: nur Linux")]
fn e2e_2_permanent_embed_error_stops_backfill() -> Res {
    let data = tmp()?;
    let canary = "permerrorbackfill";
    let query = json!({"query": canary});
    {
        let mut mcp = Mcp::start(data.path(), &[])?;
        mcp.call(
            "contextra_insert",
            json!({"id": "perm-doc", "text": format!("Vermerk {canary} dauerhaft.")}),
        )?;
    }

    let ollama = FakeOllama::start_with_invalid_embed()?;
    let mut mcp = Mcp::start(
        data.path(),
        &[
            ("CONTEXTRA_EMBEDDING_PROVIDER", "ollama"),
            ("CONTEXTRA_EMBEDDING_BASE_URL", ollama.url.as_str()),
        ],
    )?;
    // Erster Embed-Aufruf ist die Start-Probe; danach folgt der Backfill-Versuch (ggf. inkl. Endpunkt-Fallback).
    for _ in 0..100 {
        if ollama.embed_attempts() >= 2 {
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }
    ensure(
        ollama.embed_attempts() >= 2,
        "Backfill hat Embedder nie aufgerufen",
    )?;
    thread::sleep(Duration::from_millis(500));
    let settled = ollama.embed_attempts();
    thread::sleep(Duration::from_millis(500));
    let after = ollama.embed_attempts();
    ensure(
        settled == after && after <= 3,
        format!("Endgültiger Fehler wurde wiederholt (vorher {settled}, nachher {after})"),
    )?;
    let reply = mcp.call("contextra_search", query)?;
    ensure(
        !containing(&hits(&reply)?, canary).is_empty() && is_degraded(&reply),
        format!("Suche muss BM25-Treffer im degradierten Modus liefern: {reply}"),
    )
}
