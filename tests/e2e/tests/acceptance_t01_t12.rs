//! Automatisierte E2E-Abnahme `T-01` bis `T-12` gegen das Release-Binary (`B-1005`, `L-9`).
//!
//! Läuft ausschließlich unter `--features acceptance` gegen `target/release/contextra`
//! (ohne Testfeatures, `SPEC §10.4`, `R-11`). Alle Prüfpunkte enthalten explizite
//! Positivkontrollen und aussagekräftige Fehlermeldungen.

#![cfg(feature = "acceptance")]
#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::Arc;
use std::thread;
#[cfg(target_os = "linux")]
use std::time::{Duration, Instant};

use contextra_e2e::{
    cli, cli_command, cli_search, containing, contextra_bin, ensure, hits, Mcp, Res,
};
use serde_json::{json, Value};

const KEY_SECRET_A: &str = "ein-geheimnis-mit-mindestens-32-bytes-laenge-store-a";
const KEY_SECRET_B: &str = "ein-zweites-geheimnis-mindestens-32-bytes-lang-store-b";

/// Einzigartiger 8-D-Vektor für das Ziel-Dokument in `T-02` (unverwechselbare IEEE-754-LE-Bytes).
const TARGET_VECTOR: [f32; 8] = [
    0.137_254_9,
    -0.419_607_85,
    0.725_490_2,
    -0.286_274_52,
    0.611_764_7,
    -0.533_333_36,
    0.349_019_62,
    -0.827_451,
];

/// Klar getrennter Vektor für das behaltene Dokument in `T-02`.
const OTHER_VECTOR: [f32; 8] = [-0.25, 0.5, -0.75, 0.125, -0.625, 0.375, -0.875, 0.25];

// --- Allgemeine Hilfsfunktionen ---------------------------------------------------------

fn tmp() -> Res<tempfile::TempDir> {
    tempfile::tempdir().map_err(|e| e.to_string())
}

fn io<T>(what: &Path, result: std::io::Result<T>) -> Res<T> {
    result.map_err(|e| format!("{}: {e}", what.display()))
}

fn run_cli(data: &Path, args: &[OsString]) -> Res<Output> {
    cli_command(data, args)?
        .output()
        .map_err(|e| format!("CLI-Start fehlgeschlagen ({args:?}): {e}"))
}

/// Führt das Release-Binary ohne `--data-dir` und ohne geerbte `CONTEXTRA_*`-Variablen aus
/// (z. B. für Offline-`verify-proof`).
fn run_cli_standalone(args: &[OsString]) -> Res<Output> {
    let mut cmd = Command::new(contextra_bin()?);
    for key in [
        "CONTEXTRA_EMBEDDING_PROVIDER",
        "EMBEDDING_PROVIDER",
        "CONTEXTRA_EMBEDDING_BASE_URL",
        "CONTEXTRA_LLM_PROVIDER",
        "LLM_PROVIDER",
        "CONTEXTRA_MCP_ALLOW_WRITE",
        "CONTEXTRA_PROFILE",
        "CONTEXTRA_KEY_FILE",
        "CONTEXTRA_PASSPHRASE",
    ] {
        cmd.env_remove(key);
    }
    cmd.args(args)
        .output()
        .map_err(|e| format!("CLI-Start fehlgeschlagen ({args:?}): {e}"))
}

fn parse_json(label: &str, bytes: &[u8]) -> Res<Value> {
    let text = String::from_utf8_lossy(bytes);
    serde_json::from_str(&text).map_err(|e| format!("{label}: kein gültiges JSON ({e}): {text}"))
}

fn fmt_output(out: &Output) -> String {
    format!(
        "exit={:?} stdout={} stderr={}",
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).trim(),
        String::from_utf8_lossy(&out.stderr).trim()
    )
}

fn expect_exit(out: &Output, expected: i32, context: &str) -> Res {
    ensure(
        out.status.code() == Some(expected),
        format!(
            "{context}: erwartete Exit {expected}, erhielt {}",
            fmt_output(out)
        ),
    )
}

fn write_key_file(dir: &Path, name: &str, secret: &str) -> Res<PathBuf> {
    let path = dir.join(name);
    io(&path, std::fs::write(&path, secret))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        io(
            &path,
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)),
        )?;
    }
    Ok(path)
}

fn keyed(key_file: &Path, args: &[&str]) -> Vec<OsString> {
    let mut all: Vec<OsString> = args.iter().map(Into::into).collect();
    all.push("--key-file".into());
    all.push(key_file.as_os_str().to_os_string());
    all
}

fn path_str(path: &Path) -> Res<String> {
    path.to_str()
        .map(str::to_string)
        .ok_or_else(|| format!("Pfad ist kein UTF-8: {}", path.display()))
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

#[cfg(target_os = "linux")]
fn copy_store(from: &Path) -> Res<tempfile::TempDir> {
    let to = tmp()?;
    for path in files(from)? {
        let rel = path.strip_prefix(from).map_err(|e| e.to_string())?;
        let target = to.path().join(rel);
        if let Some(parent) = target.parent() {
            io(parent, std::fs::create_dir_all(parent))?;
        }
        io(&path, std::fs::copy(&path, &target))?;
    }
    Ok(to)
}

fn mcp_finds(mcp: &mut Mcp, canary: &str) -> Res<bool> {
    let reply = mcp.call("contextra_search", json!({"query": canary, "k": 20}))?;
    Ok(!containing(&hits(&reply)?, canary).is_empty())
}

// --- Multi-Encoding-, Hash- & Vektor-Forensik -------------------------------------------

fn stem(canary: &str) -> &str {
    canary
        .get(..canary.len().saturating_sub(2))
        .unwrap_or(canary)
}

/// Exakte Bytefolgensuche (Boyer-Moore-Horspool) ohne Indexing/Slicing (`R-1`).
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

fn build_needles(canaries: &[&str], vectors: &[&[f32]]) -> Vec<MultiNeedle> {
    let mut needles = Vec::with_capacity(canaries.len().saturating_add(vectors.len()));
    for &canary in canaries {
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
        if canary_lower != canary {
            raw_patterns.push(("sha256-lower", sha256(canary_lower.as_bytes()).to_vec()));
        }
        needles.push(MultiNeedle {
            label: canary.to_string(),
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

fn raw_occurrences_multi_encoding(
    data: &Path,
    canaries: &[&str],
    vectors: &[&[f32]],
) -> Res<Vec<(String, Vec<String>)>> {
    let needles = build_needles(canaries, vectors);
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

fn assert_absent_multi(data: &Path, canaries: &[&str], vectors: &[&[f32]], phase: &str) -> Res {
    let left: Vec<_> = raw_occurrences_multi_encoding(data, canaries, vectors)?
        .into_iter()
        .filter(|(_, hits)| !hits.is_empty())
        .collect();
    ensure(left.is_empty(), format!("{phase}: LÖSCHREST {left:?}"))
}

// --- Deterministischer lokaler Ollama-Ersatz für eindeutige f32-Embeddings --------------

struct DeterministicOllama {
    url: String,
}

impl DeterministicOllama {
    fn start(trigger: &'static str) -> Res<Self> {
        let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
        let url = format!(
            "http://{}",
            listener.local_addr().map_err(|e| e.to_string())?
        );
        let trigger = Arc::new(trigger.to_string());
        thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(stream) = stream else { break };
                drop(serve_ollama(stream, &trigger));
            }
        });
        Ok(Self { url })
    }
}

fn vector_for_text(text: &str, trigger: &str) -> Vec<f32> {
    if text.contains(trigger) {
        TARGET_VECTOR.to_vec()
    } else {
        OTHER_VECTOR.to_vec()
    }
}

fn serve_ollama(stream: TcpStream, trigger: &str) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream);
    let mut request_line = String::new();
    reader.read_line(&mut request_line)?;
    let mut length = 0usize;
    loop {
        let mut header = String::new();
        reader.read_line(&mut header)?;
        if header.trim().is_empty() {
            break;
        }
        if let Some((name, value)) = header.split_once(':') {
            if name.eq_ignore_ascii_case("content-length") {
                length = value.trim().parse().unwrap_or(0);
            }
        }
    }
    let mut body = vec![0u8; length];
    reader.read_exact(&mut body)?;
    let request: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    let reply = if request_line.contains("/api/embeddings") {
        let prompt = request
            .get("prompt")
            .and_then(Value::as_str)
            .unwrap_or_default();
        json!({ "embedding": vector_for_text(prompt, trigger) }).to_string()
    } else if request_line.contains("/api/embed") {
        let embeddings: Vec<Vec<f32>> = match request.get("input") {
            Some(Value::Array(items)) => items
                .iter()
                .map(|v| vector_for_text(v.as_str().unwrap_or_default(), trigger))
                .collect(),
            Some(Value::String(text)) => vec![vector_for_text(text, trigger)],
            _ => vec![OTHER_VECTOR.to_vec()],
        };
        json!({ "embeddings": embeddings }).to_string()
    } else {
        json!({ "models": [{ "name": "nomic-embed-text:latest" }] }).to_string()
    };
    let mut stream = reader.into_inner();
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}",
        reply.len()
    )
}

// --- T-01: Sofortige Lesesperre nach delete / erase --stage retired / MCP gated ---------

fn t01_cli_delete_und_erase_retired() -> Res {
    const KEPT: &str = "bleibtbestehent01";
    const CANARY_A: &str = "kqzt01deletevwx";
    const CANARY_B: &str = "kqzt01retiredvwx";

    let data = tmp()?;
    let docs = tmp()?;
    let root = io(docs.path(), std::fs::canonicalize(docs.path()))?;
    let file_a = root.join("ziel-a.md");
    let file_b = root.join("ziel-b.md");
    let kept = root.join("bleibt.md");
    io(
        &file_a,
        std::fs::write(&file_a, format!("Inhalt {CANARY_A}.\n")),
    )?;
    io(
        &file_b,
        std::fs::write(&file_b, format!("Inhalt {CANARY_B}.\n")),
    )?;
    io(&kept, std::fs::write(&kept, format!("Vermerk {KEPT}.\n")))?;
    cli(data.path(), &["ingest".into(), root.into()])?;

    let src_a = path_str(&file_a)?;
    let src_b = path_str(&file_b)?;
    for canary in [CANARY_A, CANARY_B, KEPT] {
        let found = cli_search(data.path(), canary)?;
        ensure(
            !containing(&found, canary).is_empty(),
            format!("T-01 Positivkontrolle: {canary} vor Löschung nicht gefunden"),
        )?;
    }

    // 1. `contextra delete` -> Retired, Exit 0, sofort nicht mehr suchbar, `verify-erased` Exit 7.
    let del = run_cli(
        data.path(),
        &["delete".into(), src_a.clone().into(), "--json".into()],
    )?;
    expect_exit(&del, 0, "T-01 CLI delete")?;
    let del_json = parse_json("T-01 delete", &del.stdout)?;
    ensure(
        del_json
            .get("stage")
            .and_then(Value::as_str)
            .map(str::to_ascii_lowercase)
            .as_deref()
            == Some("retired"),
        format!("T-01 delete meldet nicht retired: {del_json}"),
    )?;
    ensure(
        containing(&cli_search(data.path(), CANARY_A)?, CANARY_A).is_empty(),
        "T-01: Treffer nach CLI delete sofort noch sichtbar",
    )?;
    ensure(
        !containing(&cli_search(data.path(), KEPT)?, KEPT).is_empty(),
        "T-01: behaltenes Dokument nach delete verschwunden",
    )?;
    let verify_a = run_cli(
        data.path(),
        &[
            "verify-erased".into(),
            src_a.clone().into(),
            "--json".into(),
        ],
    )?;
    expect_exit(&verify_a, 7, "T-01 verify-erased nach delete")?;
    let verify_a_json = parse_json("T-01 verify-erased A", &verify_a.stdout)?;
    ensure(
        verify_a_json.get("evidence").and_then(Value::as_str) == Some("retired"),
        format!("T-01 verify-erased nach delete nicht retired: {verify_a_json}"),
    )?;

    // 2. `contextra erase --stage retired` -> Exit 0, sofort nicht mehr suchbar, `verify-erased` Exit 7.
    let retired = run_cli(
        data.path(),
        &[
            "erase".into(),
            src_b.clone().into(),
            "--stage".into(),
            "retired".into(),
            "--json".into(),
        ],
    )?;
    expect_exit(&retired, 0, "T-01 CLI erase --stage retired")?;
    let retired_json = parse_json("T-01 erase retired", &retired.stdout)?;
    ensure(
        retired_json.get("stage").and_then(Value::as_str) == Some("retired"),
        format!("T-01 erase --stage retired meldet nicht retired: {retired_json}"),
    )?;
    ensure(
        containing(&cli_search(data.path(), CANARY_B)?, CANARY_B).is_empty(),
        "T-01: Treffer nach erase --stage retired sofort noch sichtbar",
    )?;
    let verify_b = run_cli(
        data.path(),
        &[
            "verify-erased".into(),
            src_b.clone().into(),
            "--json".into(),
        ],
    )?;
    expect_exit(
        &verify_b,
        7,
        "T-01 verify-erased nach erase --stage retired",
    )?;

    // 3. Erst `erase --stage purged` bringt beide Quellen auf `purged` (Exit 0).
    let purged = run_cli(
        data.path(),
        &[
            "erase".into(),
            src_a.clone().into(),
            src_b.clone().into(),
            "--stage".into(),
            "purged".into(),
            "--json".into(),
        ],
    )?;
    expect_exit(&purged, 0, "T-01 CLI erase --stage purged")?;
    for src in [&src_a, &src_b] {
        let v = run_cli(
            data.path(),
            &["verify-erased".into(), src.into(), "--json".into()],
        )?;
        expect_exit(&v, 0, "T-01 verify-erased nach purge")?;
        let vj = parse_json("T-01 verify-erased nach purge", &v.stdout)?;
        ensure(
            vj.get("evidence").and_then(Value::as_str) == Some("purged"),
            format!("T-01 verify-erased nach purge nicht purged: {vj}"),
        )?;
    }
    Ok(())
}

fn t01_mcp_await_gated() -> Res {
    const KEPT: &str = "bleibtbestehent01";
    const CANARY_MCP: &str = "kqzt01mcpgatedvwx";

    let mcp_data = tmp()?;
    {
        let mut mcp = Mcp::start_with(mcp_data.path(), &[], &["--allow-erase"])?;
        mcp.call(
            "contextra_insert",
            json!({"id": "mcp-t01", "text": format!("Vertraulich {CANARY_MCP}.")}),
        )?;
        mcp.call(
            "contextra_insert",
            json!({"id": "mcp-bleibt", "text": format!("Oeffentlich {KEPT}.")}),
        )?;
        ensure(
            mcp_finds(&mut mcp, CANARY_MCP)?,
            "T-01 MCP Positivkontrolle: Kanarie vor gated-erase nicht gefunden",
        )?;
        let gated = mcp.call(
            "contextra_erase",
            json!({
                "scope": "document",
                "id": "mcp-t01",
                "confirm": true,
                "reason": "user_request",
                "await": "gated"
            }),
        )?;
        ensure(
            gated.get("gated").and_then(Value::as_bool) == Some(true)
                && gated.get("purged").and_then(Value::as_bool) == Some(false),
            format!("T-01 MCP await=gated lieferte unerwartete Antwort: {gated}"),
        )?;
        ensure(
            !mcp_finds(&mut mcp, CANARY_MCP)?,
            "T-01 MCP: Treffer nach await=gated sofort noch sichtbar",
        )?;
        ensure(
            mcp_finds(&mut mcp, KEPT)?,
            "T-01 MCP: behaltenes Dokument nach gated-erase verschwunden",
        )?;
        let status = mcp.call("contextra_erase_status", json!({"id": "mcp-t01"}))?;
        ensure(
            status.get("state").and_then(Value::as_str) != Some("purged"),
            format!("T-01 MCP: await=gated darf noch nicht purged melden: {status}"),
        )?;
    }
    let v_mcp = run_cli(
        mcp_data.path(),
        &["verify-erased".into(), "mcp-t01".into(), "--json".into()],
    )?;
    expect_exit(&v_mcp, 7, "T-01 CLI verify-erased nach MCP await=gated")?;

    let purge_mcp = run_cli(
        mcp_data.path(),
        &[
            "erase".into(),
            "mcp-t01".into(),
            "--stage".into(),
            "purged".into(),
            "--json".into(),
        ],
    )?;
    expect_exit(
        &purge_mcp,
        0,
        "T-01 CLI erase --stage purged nach MCP gated",
    )?;
    let v_mcp_purged = run_cli(
        mcp_data.path(),
        &["verify-erased".into(), "mcp-t01".into(), "--json".into()],
    )?;
    expect_exit(&v_mcp_purged, 0, "T-01 verify-erased nach finalem purge")
}

#[test]
fn t01_sofortige_lesesperre_nach_delete_und_erase_gated() -> Res {
    t01_cli_delete_und_erase_retired()?;
    t01_mcp_await_gated()
}

// --- T-02: Rohdatei-, Vektor-, UTF-16- und Hash-Forensik --------------------------------

fn check_scanner_self_positive(canary: &str) -> Res {
    let expected_abc: [u8; 32] = [
        0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea, 0x41, 0x41, 0x40, 0xde, 0x5d, 0xae, 0x22,
        0x23, 0xb0, 0x03, 0x61, 0xa3, 0x96, 0x17, 0x7a, 0x9c, 0xb4, 0x10, 0xff, 0x61, 0xf2, 0x00,
        0x15, 0xad,
    ];
    ensure(
        sha256(b"abc") == expected_abc,
        "T-02: SHA-256-Selbsttest gegen FIPS-180-4-Vektor fehlgeschlagen",
    )?;
    let samples: [(&str, Vec<u8>, &str); 5] = [
        ("utf8", stem(canary).as_bytes().to_vec(), "[utf8]"),
        ("utf16le", utf16_le(stem(canary)), "[utf16le]"),
        ("utf16be", utf16_be(stem(canary)), "[utf16be]"),
        ("sha256", sha256(canary.as_bytes()).to_vec(), "[sha256]"),
        ("f32-le", f32_le_bytes(&TARGET_VECTOR), "[f32-le]"),
    ];
    for (name, payload, tag) in samples {
        let probe = tmp()?;
        let file = probe.path().join(format!("{name}.bin"));
        io(&file, std::fs::write(&file, payload))?;
        let found = raw_occurrences_multi_encoding(probe.path(), &[canary], &[&TARGET_VECTOR])?;
        ensure(
            found
                .iter()
                .any(|(_, hits)| hits.iter().any(|h| h.contains(tag))),
            format!("T-02 Scanner-Positivkontrolle {name} ({tag}) fehlgeschlagen: {found:?}"),
        )?;
    }
    Ok(())
}

#[test]
fn t02_rohdatei_vektor_utf16_und_hash_forensik() -> Res {
    const CANARY: &str = "KqzVektorT02Vwx";
    const KEPT: &str = "BleibtBestehenT02";

    check_scanner_self_positive(CANARY)?;

    let ollama = DeterministicOllama::start(CANARY)?;
    let data = tmp()?;
    let docs = tmp()?;
    let root = io(docs.path(), std::fs::canonicalize(docs.path()))?;
    let target_file = root.join("vektor-ziel.md");
    let kept_file = root.join("bleibt.md");
    io(
        &target_file,
        std::fs::write(&target_file, format!("# Bericht\n\nGeheimtext {CANARY}.\n")),
    )?;
    io(
        &kept_file,
        std::fs::write(&kept_file, format!("# Oeffentlich\n\nVermerk {KEPT}.\n")),
    )?;

    cli(
        data.path(),
        &[
            "ingest".into(),
            root.into(),
            "--embedder".into(),
            "ollama".into(),
            "--embed-url".into(),
            ollama.url.clone().into(),
        ],
    )?;

    // Positivkontrolle vor `erase`: UTF-8-Text UND IEEE-754-f32-LE-Vektorbytes müssen im data_dir liegen.
    let before =
        raw_occurrences_multi_encoding(data.path(), &[CANARY], &[&TARGET_VECTOR, &OTHER_VECTOR])?;
    let has_tag = |label: &str, tag: &str| {
        before
            .iter()
            .any(|(k, hits)| k == label && hits.iter().any(|h| h.contains(tag)))
    };
    ensure(
        has_tag(CANARY, "[utf8]"),
        format!("T-02 Positivkontrolle: UTF-8-Kanarie vor erase nicht auf Platte: {before:?}"),
    )?;
    ensure(
        has_tag("vector[0]", "[f32-le]"),
        format!(
            "T-02 Positivkontrolle: TARGET_VECTOR (f32-LE) vor erase nicht auf Platte: {before:?}"
        ),
    )?;
    ensure(
        has_tag("vector[1]", "[f32-le]"),
        format!(
            "T-02 Positivkontrolle: OTHER_VECTOR (f32-LE) vor erase nicht auf Platte: {before:?}"
        ),
    )?;

    // Physische Löschung des Ziel-Dokuments.
    let src = path_str(&target_file)?;
    let out = run_cli(
        data.path(),
        &[
            "erase".into(),
            src.clone().into(),
            "--stage".into(),
            "purged".into(),
            "--json".into(),
        ],
    )?;
    expect_exit(&out, 0, "T-02 erase --stage purged")?;

    // Forensik nach `erase --stage purged`: 0 Treffer für UTF-8, UTF-16LE/BE, SHA-256 und f32-LE!
    assert_absent_multi(
        data.path(),
        &[CANARY],
        &[&TARGET_VECTOR],
        "T-02 nach erase --stage purged",
    )?;
    let verify = run_cli(data.path(), &["verify-erased".into(), src.into()])?;
    expect_exit(&verify, 0, "T-02 verify-erased")?;

    // Behaltenes Dokument (Text + OTHER_VECTOR) bleibt intakt.
    ensure(
        !containing(&cli_search(data.path(), KEPT)?, KEPT).is_empty(),
        "T-02: behaltenes Dokument nach erase nicht mehr auffindbar",
    )?;
    let after_kept = raw_occurrences_multi_encoding(data.path(), &[], &[&OTHER_VECTOR])?;
    ensure(
        after_kept.iter().any(|(_, hits)| !hits.is_empty()),
        format!("T-02: Vektor des behaltenen Dokuments versehentlich entfernt: {after_kept:?}"),
    )
}

// --- T-04: Verschlüsselter Store über MCP + Privacy-by-Default + SIGKILL ----------------

#[cfg(target_os = "linux")]
fn run_t04_encrypted_mcp_sigkill(key_file: &Path) -> Res {
    const KILL_ID: &str = "dok-t04-sigkill";
    const KILL_CANARY: &str = "kqzt04sigkillvwx";
    const KEPT: &str = "bleibtbestehent04kill";
    const KILL_POINTS: [u32; 3] = [10, 45, 80];

    let key_str = path_str(key_file)?;
    let flags = ["--allow-erase", "--key-file", key_str.as_str()];
    let base = tmp()?;
    {
        let mut mcp = Mcp::start_with(base.path(), &[], &flags)?;
        mcp.call(
            "contextra_insert",
            json!({"id": "bleibt", "text": format!("Vermerk {KEPT}.")}),
        )?;
        mcp.call(
            "contextra_insert",
            json!({"id": KILL_ID, "text": format!("Geheimtext {KILL_CANARY}.")}),
        )?;
        ensure(
            mcp_finds(&mut mcp, KILL_CANARY)?,
            "T-04 SIGKILL Positivkontrolle: Kanarie nicht auffindbar",
        )?;
    }

    // Referenzdauer auf Kopie messen (Privacy-by-Default: ohne `await`).
    let req = json!({
        "scope": "document",
        "id": KILL_ID,
        "confirm": true,
        "reason": "user_request"
    });
    let probe = copy_store(base.path())?;
    let mut full = {
        let mut mcp = Mcp::start_with(probe.path(), &[], &flags)?;
        #[expect(
            clippy::disallowed_methods,
            reason = "Testharness: Dauer für SIGKILL messen"
        )]
        let start = Instant::now();
        mcp.call("contextra_erase", req.clone())?;
        start.elapsed().max(Duration::from_millis(1))
    };

    for percent in KILL_POINTS {
        let data = copy_store(base.path())?;
        {
            let mut mcp = Mcp::start_with(data.path(), &[], &flags)?;
            mcp.send("contextra_erase", req.clone())?;
            let delay = full * percent / 100;
            thread::sleep(delay);
            if mcp.answered() {
                full = full.min(delay).max(Duration::from_millis(1));
            }
        } // `Drop` beendet `contextra mcp` mit SIGKILL.

        let resume = run_cli(data.path(), &keyed(key_file, &["erase", "--resume"]))?;
        expect_exit(
            &resume,
            0,
            &format!("T-04 verschlüsselt MCP SIGKILL ({percent} %) erase --resume"),
        )?;

        let mut mcp = Mcp::start_with(data.path(), &[], &flags)?;
        let mut status = mcp.call("contextra_erase_status", json!({"id": KILL_ID}))?;
        if status.get("state").and_then(Value::as_str) == Some("active") {
            ensure(
                mcp_finds(&mut mcp, KILL_CANARY)?,
                format!("T-04 SIGKILL ({percent} %): active aber nicht auffindbar"),
            )?;
            mcp.call("contextra_erase", req.clone())?;
            status = mcp.call("contextra_erase_status", json!({"id": KILL_ID}))?;
        }
        ensure(
            status.get("state").and_then(Value::as_str) == Some("purged")
                && status.get("basis").and_then(Value::as_str) == Some("seal"),
            format!("T-04 SIGKILL ({percent} %): erwartete purged+seal, erhielt {status}"),
        )?;
        ensure(
            !mcp_finds(&mut mcp, KILL_CANARY)?,
            format!("T-04 SIGKILL ({percent} %): gelöschte Kanarie noch auffindbar"),
        )?;
        ensure(
            mcp_finds(&mut mcp, KEPT)?,
            format!("T-04 SIGKILL ({percent} %): behaltenes Dokument fehlt"),
        )?;
        drop(mcp);
        assert_absent_multi(
            data.path(),
            &[KILL_CANARY],
            &[],
            &format!("T-04 SIGKILL ({percent} %)"),
        )?;
    }
    Ok(())
}

#[test]
fn t04_mcp_verschluesselt_erase_und_sigkill() -> Res {
    const DOC_ID: &str = "dok-t04-weg";
    const CANARY: &str = "kqzt04mcpkryptvwx";
    const KEPT: &str = "bleibtbestehent04";

    let keys = tmp()?;
    let key_file = write_key_file(keys.path(), "key", KEY_SECRET_A)?;
    let key_str = path_str(&key_file)?;
    let flags = ["--allow-erase", "--key-file", key_str.as_str()];
    let data = tmp()?;

    {
        let mut mcp = Mcp::start_with(data.path(), &[], &flags)?;
        mcp.call(
            "contextra_insert",
            json!({"id": "bleibt", "text": format!("Oeffentlich {KEPT}.")}),
        )?;
        mcp.call(
            "contextra_insert",
            json!({"id": DOC_ID, "text": format!("Verschluesselt {CANARY}.")}),
        )?;
        ensure(
            mcp_finds(&mut mcp, CANARY)?,
            "T-04 Positivkontrolle: Kanarie vor erase im verschlüsselten MCP nicht auffindbar",
        )?;

        // Privacy by Default: `await` bewusst weggelassen -> muss `purged` erzwingen.
        let reply = mcp.call(
            "contextra_erase",
            json!({
                "scope": "document",
                "id": DOC_ID,
                "confirm": true,
                "reason": "user_request"
            }),
        )?;
        ensure(
            reply.get("state").and_then(Value::as_str) == Some("purged")
                && reply.get("purged").and_then(Value::as_bool) == Some(true),
            format!("T-04: Privacy-by-Default contextra_erase meldet nicht purged: {reply}"),
        )?;

        let status = mcp.call("contextra_erase_status", json!({"id": DOC_ID}))?;
        ensure(
            status.get("state").and_then(Value::as_str) == Some("purged")
                && status.get("purged").and_then(Value::as_bool) == Some(true)
                && status.get("basis").and_then(Value::as_str) == Some("seal"),
            format!("T-04: contextra_erase_status meldet nicht purged+seal: {status}"),
        )?;
        ensure(
            !mcp_finds(&mut mcp, CANARY)?,
            "T-04: gelöschte Kanarie im verschlüsselten MCP weiter auffindbar",
        )?;
        ensure(
            mcp_finds(&mut mcp, KEPT)?,
            "T-04: behaltenes Dokument im verschlüsselten MCP verschwunden",
        )?;
    }

    assert_absent_multi(data.path(), &[CANARY], &[], "T-04 verschlüsselt MCP")?;

    #[cfg(target_os = "linux")]
    run_t04_encrypted_mcp_sigkill(&key_file)?;

    Ok(())
}

// --- T-05: Inventar-Fremddatei & Unix-Hardlink -> Exit 7 --------------------------------

#[cfg(unix)]
fn write_sstable_filler(dir: &Path) -> Res {
    // 18 × 512 KiB = 9 MiB > 8-MiB-Memtable -> erzwingt Flush in echte `.sst`-Datei(en).
    for idx in 0..18usize {
        let mut text = String::with_capacity(512 * 1024 + 128);
        let mut line = 0usize;
        while text.len() < 512 * 1024 {
            text.push_str(&format!(
                "T05 Fuellzeile {idx} {line}: Datensatz fuer SSTable-Flush protokolliert.\n\n"
            ));
            line += 1;
        }
        let path = dir.join(format!("fuell-t05-{idx:02}.txt"));
        io(&path, std::fs::write(&path, text))?;
    }
    Ok(())
}

#[cfg(unix)]
fn check_t05_hardlink_on_active_sstable() -> Res {
    const CANARY: &str = "kqzt05hardlinkvwx";
    let data = tmp()?;
    let docs = tmp()?;
    let filler = tmp()?;
    let extern_dir = tmp()?;

    let root = io(docs.path(), std::fs::canonicalize(docs.path()))?;
    let target = root.join("ziel-hardlink.md");
    io(
        &target,
        std::fs::write(&target, format!("Vertraulich {CANARY}.\n")),
    )?;
    cli(data.path(), &["ingest".into(), root.into()])?;
    write_sstable_filler(filler.path())?;
    cli(data.path(), &["ingest".into(), filler.path().into()])?;

    // Positivkontrolle: mindestens eine aktive `.sst`-Datei existiert und trägt die Kanarie.
    let ssts: Vec<PathBuf> = files(data.path())?
        .into_iter()
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("sst"))
        .collect();
    ensure(
        !ssts.is_empty(),
        "T-05(b) Positivkontrolle: keine aktive .sst-Datei nach Flush gefunden",
    )?;
    let needle = stem(CANARY).to_ascii_lowercase();
    let mut linked_target_sst = false;
    for sst in &ssts {
        let bytes = io(sst, std::fs::read(sst))?;
        let text = String::from_utf8_lossy(&bytes).to_ascii_lowercase();
        if text.contains(&needle) {
            linked_target_sst = true;
        }
        let name = sst
            .file_name()
            .ok_or_else(|| format!("SSTable ohne Dateiname: {}", sst.display()))?;
        io(sst, std::fs::hard_link(sst, extern_dir.path().join(name)))?;
    }
    ensure(
        linked_target_sst,
        "T-05(b) Positivkontrolle: Kanarie lag in keiner verlinkten .sst-Datei",
    )?;

    let src = path_str(&target)?;
    let erase_out = run_cli(
        data.path(),
        &[
            "erase".into(),
            src.clone().into(),
            "--stage".into(),
            "purged".into(),
            "--json".into(),
        ],
    )?;
    expect_exit(&erase_out, 7, "T-05(b) erase mit Hardlink auf SSTable")?;
    let stdout_text = String::from_utf8_lossy(&erase_out.stdout);
    ensure(
        stdout_text.contains("ExternalHardlink"),
        format!(
            "T-05(b): ExternalHardlink fehlt in erase-Ausgabe: {}",
            fmt_output(&erase_out)
        ),
    )?;

    let verify_out = run_cli(
        data.path(),
        &["verify-erased".into(), src.into(), "--json".into()],
    )?;
    expect_exit(
        &verify_out,
        7,
        "T-05(b) verify-erased nach Hardlink auf SSTable",
    )
}

#[test]
fn t05_inventar_fremddatei_und_hardlink_exit_7() -> Res {
    const CANARY: &str = "kqzt05fremdvwx";

    // (a) Fremddatei `fremd-alarm.txt` im `data_dir` -> Exit 7 (kein stilles `Purged`).
    let data = tmp()?;
    let docs = tmp()?;
    let root = io(docs.path(), std::fs::canonicalize(docs.path()))?;
    let target = root.join("ziel-fremd.md");
    io(
        &target,
        std::fs::write(&target, format!("Vertraulich {CANARY}.\n")),
    )?;
    cli(data.path(), &["ingest".into(), root.into()])?;

    let foreign = data.path().join("fremd-alarm.txt");
    io(&foreign, std::fs::write(&foreign, b"unbekannte datei"))?;

    let src = path_str(&target)?;
    let erase_out = run_cli(
        data.path(),
        &[
            "erase".into(),
            src.clone().into(),
            "--stage".into(),
            "purged".into(),
            "--json".into(),
        ],
    )?;
    expect_exit(&erase_out, 7, "T-05(a) erase mit fremd-alarm.txt")?;
    if !erase_out.stdout.is_empty() {
        if let Ok(json) = parse_json("T-05(a) erase", &erase_out.stdout) {
            ensure(
                json.get("stage").and_then(Value::as_str) != Some("purged"),
                format!("T-05(a): darf bei Fremddatei nie purged melden: {json}"),
            )?;
        }
    }
    let verify_blocked = run_cli(
        data.path(),
        &["verify-erased".into(), src.clone().into(), "--json".into()],
    )?;
    expect_exit(
        &verify_blocked,
        7,
        "T-05(a) verify-erased mit fremd-alarm.txt",
    )?;

    // Gegenkontrolle: Nach Entfernen der Fremddatei gelingt die Bereinigung (Exit 0).
    io(&foreign, std::fs::remove_file(&foreign))?;
    let resume = run_cli(data.path(), &["erase".into(), "--resume".into()])?;
    expect_exit(&resume, 0, "T-05(a) erase --resume ohne Fremddatei")?;
    let verify_ok = run_cli(data.path(), &["verify-erased".into(), src.clone().into()])?;
    if verify_ok.status.code() != Some(0) {
        let retry = run_cli(
            data.path(),
            &[
                "erase".into(),
                src.clone().into(),
                "--stage".into(),
                "purged".into(),
            ],
        )?;
        expect_exit(
            &retry,
            0,
            "T-05(a) zweiter erase nach Entfernen der Fremddatei",
        )?;
        let verify_final = run_cli(data.path(), &["verify-erased".into(), src.into()])?;
        expect_exit(
            &verify_final,
            0,
            "T-05(a) verify-erased nach Gegenkontrolle",
        )?;
    }

    // (b) Unix-Hardlink auf eine aktive SSTable.
    #[cfg(unix)]
    check_t05_hardlink_on_active_sstable()?;

    Ok(())
}

// --- T-06: Derived-Policy über CLI und MCP ----------------------------------------------

fn t06_cli_derived_flags() -> Res {
    const CANARY_CASC: &str = "kqzt06cascadevwx";
    const CANARY_KEEP: &str = "kqzt06keepvwx";
    const KEPT: &str = "bleibtbestehent06";

    let data = tmp()?;
    let docs = tmp()?;
    let root = io(docs.path(), std::fs::canonicalize(docs.path()))?;
    let f_casc = root.join("quelle-cascade.md");
    let f_keep = root.join("quelle-keep.md");
    let f_kept = root.join("bleibt.md");
    io(
        &f_casc,
        std::fs::write(&f_casc, format!("Inhalt {CANARY_CASC}.\n")),
    )?;
    io(
        &f_keep,
        std::fs::write(&f_keep, format!("Inhalt {CANARY_KEEP}.\n")),
    )?;
    io(
        &f_kept,
        std::fs::write(&f_kept, format!("Vermerk {KEPT}.\n")),
    )?;
    cli(data.path(), &["ingest".into(), root.into()])?;

    let src_casc = path_str(&f_casc)?;
    let src_keep = path_str(&f_keep)?;

    // Widersprüchliche Flags -> Exit 2 auf `erase` und `delete`.
    for cmd_name in ["erase", "delete"] {
        let conflict = run_cli(
            data.path(),
            &[
                cmd_name.into(),
                src_casc.clone().into(),
                "--cascade".into(),
                "--keep-derived".into(),
            ],
        )?;
        expect_exit(
            &conflict,
            2,
            &format!("T-06 {cmd_name} --cascade --keep-derived muss Exit 2 liefern"),
        )?;
    }

    // `--dry-run --cascade` liefert Vorschau (Exit 0) und löscht noch nichts.
    let preview = run_cli(
        data.path(),
        &[
            "erase".into(),
            src_casc.clone().into(),
            "--dry-run".into(),
            "--cascade".into(),
            "--json".into(),
        ],
    )?;
    expect_exit(&preview, 0, "T-06 erase --dry-run --cascade")?;
    let preview_json = parse_json("T-06 preview", &preview.stdout)?;
    ensure(
        preview_json.get("dry_run").and_then(Value::as_bool) == Some(true)
            && preview_json
                .pointer("/sources/0/found")
                .and_then(Value::as_bool)
                == Some(true),
        format!("T-06 dry-run unerwartet: {preview_json}"),
    )?;
    ensure(
        !containing(&cli_search(data.path(), CANARY_CASC)?, CANARY_CASC).is_empty(),
        "T-06: dry-run darf nichts löschen",
    )?;

    // `erase --stage purged --cascade` -> Exit 0, 0 Kanarien-Reste auf Platte.
    let casc = run_cli(
        data.path(),
        &[
            "erase".into(),
            src_casc.clone().into(),
            "--stage".into(),
            "purged".into(),
            "--cascade".into(),
            "--json".into(),
        ],
    )?;
    expect_exit(&casc, 0, "T-06 CLI erase --cascade")?;
    let casc_json = parse_json("T-06 cascade", &casc.stdout)?;
    ensure(
        casc_json.get("stage").and_then(Value::as_str) == Some("purged")
            && casc_json.get("derived_kept").and_then(Value::as_u64) == Some(0),
        format!("T-06 cascade unerwartet: {casc_json}"),
    )?;
    assert_absent_multi(data.path(), &[CANARY_CASC], &[], "T-06 CLI nach --cascade")?;
    let v_casc = run_cli(data.path(), &["verify-erased".into(), src_casc.into()])?;
    expect_exit(&v_casc, 0, "T-06 verify-erased nach --cascade")?;

    // `erase --stage purged --keep-derived` -> Exit 0, 0 Kanarien-Reste auf Platte.
    let keep = run_cli(
        data.path(),
        &[
            "erase".into(),
            src_keep.clone().into(),
            "--stage".into(),
            "purged".into(),
            "--keep-derived".into(),
            "--json".into(),
        ],
    )?;
    expect_exit(&keep, 0, "T-06 CLI erase --keep-derived")?;
    assert_absent_multi(
        data.path(),
        &[CANARY_KEEP],
        &[],
        "T-06 CLI nach --keep-derived",
    )?;
    let v_keep = run_cli(data.path(), &["verify-erased".into(), src_keep.into()])?;
    expect_exit(&v_keep, 0, "T-06 verify-erased nach --keep-derived")?;

    ensure(
        !containing(&cli_search(data.path(), KEPT)?, KEPT).is_empty(),
        "T-06 CLI: behaltenes Dokument fehlt",
    )
}

fn t06_mcp_derived_policy() -> Res {
    const KEPT: &str = "bleibtbestehent06";
    const MCP_CASC: &str = "kqzt06mcpcascvwx";
    const MCP_KEEP: &str = "kqzt06mcpkeepvwx";

    let mcp_data = tmp()?;
    {
        let mut mcp = Mcp::start_with(mcp_data.path(), &[], &["--allow-erase"])?;
        mcp.call(
            "contextra_insert",
            json!({"id": "m-casc", "text": format!("Text {MCP_CASC}.")}),
        )?;
        mcp.call(
            "contextra_insert",
            json!({"id": "m-keep", "text": format!("Text {MCP_KEEP}.")}),
        )?;
        mcp.call(
            "contextra_insert",
            json!({"id": "m-bleibt", "text": format!("Text {KEPT}.")}),
        )?;

        let bad = mcp.call(
            "contextra_erase",
            json!({
                "scope": "document",
                "id": "m-casc",
                "confirm": true,
                "reason": "user_request",
                "derived": "ungueltig"
            }),
        );
        ensure(
            bad.is_err(),
            format!("T-06 MCP: ungültiges derived muss scheitern: {bad:?}"),
        )?;

        let dry = mcp.call(
            "contextra_erase_dry_run",
            json!({"scope": "document", "id": "m-casc", "derived": "cascade"}),
        )?;
        ensure(
            dry.get("dry_run").and_then(Value::as_bool) == Some(true),
            format!("T-06 MCP dry_run unerwartet: {dry}"),
        )?;

        for (id, policy) in [("m-casc", "cascade"), ("m-keep", "keep")] {
            let res = mcp.call(
                "contextra_erase",
                json!({
                    "scope": "document",
                    "id": id,
                    "confirm": true,
                    "reason": "user_request",
                    "derived": policy
                }),
            )?;
            ensure(
                res.get("state").and_then(Value::as_str) == Some("purged"),
                format!("T-06 MCP erase ({policy}) nicht purged: {res}"),
            )?;
            let st = mcp.call("contextra_erase_status", json!({"id": id}))?;
            ensure(
                st.get("state").and_then(Value::as_str) == Some("purged")
                    && st.get("derived_kept").and_then(Value::as_u64) == Some(0),
                format!("T-06 MCP erase_status ({policy}) unerwartet: {st}"),
            )?;
        }
        ensure(
            mcp_finds(&mut mcp, KEPT)?,
            "T-06 MCP: behaltenes Dokument verschwunden",
        )?;
    }
    assert_absent_multi(
        mcp_data.path(),
        &[MCP_CASC, MCP_KEEP],
        &[],
        "T-06 MCP nach cascade/keep",
    )
}

#[test]
fn t06_derived_policy_cli_und_mcp() -> Res {
    // Hinweis: `ChunkRelations::derived_from` ist derzeit nur über Engine-/Fassaden-API
    // anlegbar (abgedeckt in `contextra/tests/ps_loeschen.rs`); dieser E2E-Test prüft
    // das vollständige CLI-/MCP-Policy-Verhalten (`--cascade`, `--keep-derived`, `derived`)
    // inkl. Exit-Codes, Dry-Run und 0 Kanarien-Resten nach `--cascade`.
    t06_cli_derived_flags()?;
    t06_mcp_derived_policy()
}

// --- T-09: Betriebsprofil `--profile regulated` & `doctor` Exit 7 -----------------------

#[test]
fn t09_regulated_profile_und_doctor_exit_7() -> Res {
    const CANARY: &str = "kqzt09regulatedvwx";

    // Ungültiges Profil -> Exit 2 (per CLI-Flag und per Umgebungsvariable).
    let unused_dir = tmp()?;
    let bad_flag = run_cli(
        unused_dir.path(),
        &["--profile".into(), "foo".into(), "doctor".into()],
    )?;
    expect_exit(&bad_flag, 2, "T-09 --profile foo muss Exit 2 liefern")?;

    let mut bad_env_cmd = cli_command(unused_dir.path(), &["doctor".into()])?;
    bad_env_cmd.env("CONTEXTRA_PROFILE", "foo");
    let bad_env = bad_env_cmd
        .output()
        .map_err(|e| format!("T-09 CONTEXTRA_PROFILE=foo Start fehlgeschlagen: {e}"))?;
    expect_exit(
        &bad_env,
        2,
        "T-09 CONTEXTRA_PROFILE=foo muss Exit 2 liefern",
    )?;

    // Gültiges `--profile regulated` für `ingest`, `delete`, `doctor`.
    let data = tmp()?;
    let docs = tmp()?;
    let root = io(docs.path(), std::fs::canonicalize(docs.path()))?;
    let file = root.join("reguliert.md");
    io(&file, std::fs::write(&file, format!("Akte {CANARY}.\n")))?;
    let src = path_str(&file)?;

    let ing = run_cli(
        data.path(),
        &[
            "--profile".into(),
            "regulated".into(),
            "ingest".into(),
            root.into(),
        ],
    )?;
    expect_exit(&ing, 0, "T-09 ingest --profile regulated")?;

    let del = run_cli(
        data.path(),
        &[
            "delete".into(),
            src.clone().into(),
            "--profile".into(),
            "regulated".into(),
            "--json".into(),
        ],
    )?;
    expect_exit(&del, 0, "T-09 delete --profile regulated")?;
    let del_json = parse_json("T-09 delete regulated", &del.stdout)?;
    ensure(
        del_json
            .get("stage")
            .and_then(Value::as_str)
            .map(str::to_ascii_lowercase)
            .as_deref()
            == Some("retired"),
        format!("T-09 delete regulated meldet nicht retired: {del_json}"),
    )?;

    let doc_ok = run_cli(
        data.path(),
        &[
            "doctor".into(),
            "--profile".into(),
            "regulated".into(),
            "--json".into(),
        ],
    )?;
    expect_exit(&doc_ok, 0, "T-09 doctor --profile regulated (gesund)")?;
    let doc_ok_json = parse_json("T-09 doctor regulated", &doc_ok.stdout)?;
    ensure(
        doc_ok_json
            .get("retired_records")
            .and_then(Value::as_u64)
            .is_some_and(|n| n >= 1),
        format!("T-09 doctor regulated muss retired_records >= 1 melden: {doc_ok_json}"),
    )?;

    // Beschädigte WAL-Datei -> `doctor --profile regulated` liefert Exit 7.
    let corrupt_wal = data.path().join("wal_000099.wal");
    io(
        &corrupt_wal,
        std::fs::write(&corrupt_wal, b"corrupt-wal-t09"),
    )?;
    let doc_bad = run_cli(
        data.path(),
        &[
            "doctor".into(),
            "--profile".into(),
            "regulated".into(),
            "--json".into(),
        ],
    )?;
    expect_exit(
        &doc_bad,
        7,
        "T-09 doctor --profile regulated bei WAL-Befund",
    )?;
    let doc_bad_json = parse_json("T-09 doctor WAL-Befund", &doc_bad.stdout)?;
    ensure(
        doc_bad_json.get("wal_findings").and_then(Value::as_bool) == Some(true),
        format!("T-09 doctor meldet wal_findings nicht true: {doc_bad_json}"),
    )
}

// --- T-10: Signierter DeletionProofV4 & Offline-`verify-proof` (Exit 0 & Exit 8) --------

fn read_doctor_proof_identity(data: &Path, key_file: &Path) -> Res<(String, String)> {
    let out = run_cli(data, &keyed(key_file, &["doctor", "--json"]))?;
    expect_exit(&out, 0, "doctor --json für store_id & proof_verifying_key")?;
    let json = parse_json("doctor --json", &out.stdout)?;
    let store_id = json
        .get("store_id")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("doctor --json liefert kein Feld `store_id`: {json}"))?
        .to_string();
    let pubkey = json
        .get("proof_verifying_key")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("doctor --json liefert kein Feld `proof_verifying_key`: {json}"))?
        .to_string();
    ensure(
        store_id.len() == 32 && store_id.bytes().all(|b| b.is_ascii_hexdigit()),
        format!("store_id ist kein 32-Zeichen-Hex-String: {store_id:?}"),
    )?;
    ensure(
        pubkey.len() == 64 && pubkey.bytes().all(|b| b.is_ascii_hexdigit()),
        format!("proof_verifying_key ist kein 64-Zeichen-Hex-String: {pubkey:?}"),
    )?;
    Ok((store_id, pubkey))
}

fn verify_proof_exit(proof: &Path, pubkey: &str, store_id: &str) -> Res<Output> {
    run_cli_standalone(&[
        "verify-proof".into(),
        proof.as_os_str().to_os_string(),
        "--pubkey".into(),
        pubkey.into(),
        "--store-id".into(),
        store_id.into(),
    ])
}

#[test]
fn t10_deletion_proof_v4_verify_proof_exit_0_und_exit_8() -> Res {
    const CANARY: &str = "kqzt10proofv4vwx";

    let keys = tmp()?;
    let key_a = write_key_file(keys.path(), "key-a", KEY_SECRET_A)?;
    let key_b = write_key_file(keys.path(), "key-b", KEY_SECRET_B)?;

    // Store A: Ingest -> Erase (Purged) -> doctor --json -> verify-erased --proof-out.
    let data_a = tmp()?;
    let docs_a = tmp()?;
    let root_a = io(docs_a.path(), std::fs::canonicalize(docs_a.path()))?;
    let target_a = root_a.join("beleg-ziel.md");
    io(
        &target_a,
        std::fs::write(&target_a, format!("Kryptografisch belegt {CANARY}.\n")),
    )?;
    let root_a_str = path_str(&root_a)?;
    let src_a = path_str(&target_a)?;

    let ing_a = run_cli(data_a.path(), &keyed(&key_a, &["ingest", &root_a_str]))?;
    expect_exit(&ing_a, 0, "T-10 ingest Store A")?;

    let erase_a = run_cli(
        data_a.path(),
        &keyed(&key_a, &["erase", &src_a, "--stage", "purged", "--json"]),
    )?;
    expect_exit(&erase_a, 0, "T-10 erase --stage purged Store A")?;

    let (store_id_a, pubkey_a) = read_doctor_proof_identity(data_a.path(), &key_a)?;

    let proof_dir = tmp()?;
    let proof_path = proof_dir.path().join("beleg.bin");
    let proof_str = path_str(&proof_path)?;
    let verify_out = run_cli(
        data_a.path(),
        &keyed(
            &key_a,
            &["verify-erased", &src_a, "--proof-out", &proof_str, "--json"],
        ),
    )?;
    expect_exit(&verify_out, 0, "T-10 verify-erased --proof-out")?;
    let verify_json = parse_json("T-10 verify-erased", &verify_out.stdout)?;
    ensure(
        verify_json.get("evidence").and_then(Value::as_str) == Some("purged")
            && verify_json.get("basis").and_then(Value::as_str) == Some("seal"),
        format!("T-10 verify-erased meldet nicht purged+seal: {verify_json}"),
    )?;

    let proof_bytes = io(&proof_path, std::fs::read(&proof_path))?;
    ensure(
        proof_bytes.len() >= 271,
        format!(
            "T-10 Positivkontrolle: DeletionProofV4 zu kurz ({} Bytes, erwartet >= 271)",
            proof_bytes.len()
        ),
    )?;

    // 1. Gültiger Beleg -> Exit 0.
    let ok = verify_proof_exit(&proof_path, &pubkey_a, &store_id_a)?;
    expect_exit(&ok, 0, "T-10 verify-proof gültiger Beleg")?;

    // 2. 1-Bit-Flip im Beleg (Mitte und Signatur-Ende) -> Exit 8.
    for (label, idx) in [
        ("Mitte", proof_bytes.len() / 2),
        ("Ende", proof_bytes.len().saturating_sub(1)),
    ] {
        let mut flipped = proof_bytes.clone();
        if let Some(byte) = flipped.get_mut(idx) {
            *byte ^= 0x01;
        }
        let flipped_path = proof_dir.path().join(format!("beleg-flip-{label}.bin"));
        io(&flipped_path, std::fs::write(&flipped_path, &flipped))?;
        let res = verify_proof_exit(&flipped_path, &pubkey_a, &store_id_a)?;
        expect_exit(&res, 8, &format!("T-10 verify-proof 1-Bit-Flip ({label})"))?;
    }

    // Store B liefert einen kryptografisch gültigen fremden Ed25519-Pubkey und eine fremde store_id.
    let data_b = tmp()?;
    let ing_b = run_cli(data_b.path(), &keyed(&key_b, &["ingest", &root_a_str]))?;
    expect_exit(&ing_b, 0, "T-10 ingest Store B")?;
    let (store_id_b, pubkey_b) = read_doctor_proof_identity(data_b.path(), &key_b)?;
    ensure(
        pubkey_a != pubkey_b && store_id_a != store_id_b,
        "T-10 Positivkontrolle: Store A und Store B müssen verschiedene Schlüssel/store_ids haben",
    )?;

    // 3. Fremder Pubkey -> Exit 8.
    let wrong_key = verify_proof_exit(&proof_path, &pubkey_b, &store_id_a)?;
    expect_exit(&wrong_key, 8, "T-10 verify-proof fremder Pubkey")?;

    // 4. Falsche store_id -> Exit 8.
    let wrong_store = verify_proof_exit(&proof_path, &pubkey_a, &store_id_b)?;
    expect_exit(&wrong_store, 8, "T-10 verify-proof falsche store_id")
}

// --- T-12: Exit-Code-Matrix (0, 2, 3, 7, 8, 10) & Linux-VmLck-Härtung -------------------

#[cfg(target_os = "linux")]
fn parse_u64_opt(s: &str) -> Option<u64> {
    #[expect(
        clippy::disallowed_methods,
        reason = "D-93/test-only: optionaler Zahlparser für /proc/status-Zeile"
    )]
    s.parse::<u64>().ok()
}

#[cfg(target_os = "linux")]
fn parse_vmlck_kb(status_text: &str) -> Option<u64> {
    status_text
        .lines()
        .find(|line| line.starts_with("VmLck:"))
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(parse_u64_opt)
}

#[cfg(target_os = "linux")]
fn parse_memlock_soft_limit(limits_text: &str) -> Option<u64> {
    let line = limits_text
        .lines()
        .find(|l| l.starts_with("Max locked memory"))?;
    let rest = line.strip_prefix("Max locked memory")?.trim();
    let soft = rest.split_whitespace().next()?;
    if soft == "unlimited" {
        return Some(u64::MAX);
    }
    parse_u64_opt(soft)
}

#[cfg(target_os = "linux")]
fn check_linux_vmlck_on_encrypted_mcp(data: &Path, key_file: &Path) -> Res {
    use std::process::Stdio;

    let mut cmd = Command::new(contextra_bin()?);
    for key in [
        "CONTEXTRA_EMBEDDING_PROVIDER",
        "EMBEDDING_PROVIDER",
        "CONTEXTRA_EMBEDDING_BASE_URL",
        "CONTEXTRA_LLM_PROVIDER",
        "LLM_PROVIDER",
        "CONTEXTRA_MCP_ALLOW_WRITE",
        "CONTEXTRA_PROFILE",
        "CONTEXTRA_KEY_FILE",
        "CONTEXTRA_PASSPHRASE",
    ] {
        cmd.env_remove(key);
    }
    cmd.args(["mcp", "--data-dir"])
        .arg(data)
        .args(["--allow-write", "--key-file"])
        .arg(key_file)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("T-12 verschlüsseltes MCP Start fehlgeschlagen: {e}"))?;
    let pid = child.id();
    let mut stdin = child.stdin.take().ok_or("T-12 MCP: kein stdin")?;
    let stdout = child.stdout.take().ok_or("T-12 MCP: kein stdout")?;
    let mut stderr_pipe = child.stderr.take().ok_or("T-12 MCP: kein stderr")?;

    let init = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2024-11-05",
            "capabilities": {},
            "clientInfo": { "name": "t12-vmlck", "version": "0" }
        }
    });
    writeln!(stdin, "{init}")
        .and_then(|()| stdin.flush())
        .map_err(|e| format!("T-12 MCP initialize schreiben fehlgeschlagen: {e}"))?;

    let mut reader = BufReader::new(stdout);
    let mut line = String::new();
    reader
        .read_line(&mut line)
        .map_err(|e| format!("T-12 MCP initialize lesen fehlgeschlagen: {e}"))?;
    let reply = parse_json("T-12 MCP initialize", line.as_bytes())?;
    ensure(
        reply.get("result").is_some(),
        format!("T-12 MCP initialize fehlgeschlagen: {reply}"),
    )?;

    // Prozess läuft jetzt mit geöffnetem, verschlüsseltem Store -> `/proc/<pid>/status` prüfen.
    let status_path = PathBuf::from(format!("/proc/{pid}/status"));
    let status_text = io(&status_path, std::fs::read_to_string(&status_path))?;
    let vmlck_kb = parse_vmlck_kb(&status_text)
        .ok_or_else(|| format!("T-12: keine VmLck-Zeile in {}", status_path.display()))?;

    let limits_path = PathBuf::from(format!("/proc/{pid}/limits"));
    let soft_limit = match std::fs::read_to_string(&limits_path) {
        Ok(txt) => parse_memlock_soft_limit(&txt),
        Err(_) => None,
    };
    if soft_limit == Some(0) {
        eprintln!(
            "T-12 Hinweis: RLIMIT_MEMLOCK ist im Testcontainer 0 (VmLck={vmlck_kb} kB); \
             mlock kann dort vom Kernel nicht gewährt werden"
        );
    } else {
        ensure(
            vmlck_kb > 0,
            format!(
                "T-12: erwartete VmLck > 0 kB im verschlüsselten MCP (RLIMIT_MEMLOCK={soft_limit:?}), \
                 erhielt VmLck={vmlck_kb} kB"
            ),
        )?;
    }

    // Geordnetes Schließen über stdin-EOF -> muss sauber mit Exit 0 enden.
    drop(stdin);
    let status = child
        .wait()
        .map_err(|e| format!("T-12 MCP wait fehlgeschlagen: {e}"))?;
    let mut stderr_buf = String::new();
    if let Err(e) = stderr_pipe.read_to_string(&mut stderr_buf) {
        stderr_buf.push_str(&format!("<stderr nicht lesbar: {e}>"));
    }
    ensure(
        status.code() == Some(0),
        format!(
            "T-12 verschlüsseltes MCP endete nach EOF nicht mit Exit 0: {status}, stderr: {}",
            stderr_buf.trim()
        ),
    )
}

#[test]
fn t12_exit_code_matrix_und_vmlck_haertung() -> Res {
    let data = tmp()?;
    let docs = tmp()?;
    let root = io(docs.path(), std::fs::canonicalize(docs.path()))?;
    let doc_a = root.join("matrix.md");
    io(&doc_a, std::fs::write(&doc_a, "Inhalt kqzt12matrixvwx.\n"))?;
    let src_a = path_str(&doc_a)?;
    cli(data.path(), &["ingest".into(), root.clone().into()])?;

    // Exit 0: gesunder Store.
    let exit_0 = run_cli(data.path(), &["doctor".into()])?;
    expect_exit(&exit_0, 0, "T-12 Matrix Exit 0 (doctor)")?;

    // Exit 2: Eingabe-/Konfigurationsfehler.
    let exit_2_empty = run_cli(data.path(), &["verify-erased".into(), "".into()])?;
    expect_exit(&exit_2_empty, 2, "T-12 Matrix Exit 2 (leeres Ziel)")?;
    let exit_2_profile = run_cli(
        data.path(),
        &["--profile".into(), "foo".into(), "doctor".into()],
    )?;
    expect_exit(&exit_2_profile, 2, "T-12 Matrix Exit 2 (ungültiges Profil)")?;
    let exit_2_crypto = run_cli(
        data.path(),
        &[
            "erase".into(),
            src_a.clone().into(),
            "--stage".into(),
            "crypto-erased".into(),
        ],
    )?;
    expect_exit(
        &exit_2_crypto,
        2,
        "T-12 Matrix Exit 2 (--stage crypto-erased)",
    )?;

    // Exit 3: NotFound.
    let exit_3_del = run_cli(
        data.path(),
        &["delete".into(), "nicht-vorhandene-quelle-t12".into()],
    )?;
    expect_exit(&exit_3_del, 3, "T-12 Matrix Exit 3 (delete unbekannt)")?;
    let exit_3_ver = run_cli(
        data.path(),
        &["verify-erased".into(), "nicht-vorhandene-quelle-t12".into()],
    )?;
    expect_exit(
        &exit_3_ver,
        3,
        "T-12 Matrix Exit 3 (verify-erased unbekannt)",
    )?;

    // Exit 7: nicht belegte Löschung (nur Retired) und WAL-Integritätsbefund.
    let del_ok = run_cli(data.path(), &["delete".into(), src_a.clone().into()])?;
    expect_exit(&del_ok, 0, "T-12 Vorbereitung delete für Exit 7")?;
    let exit_7_retired = run_cli(data.path(), &["verify-erased".into(), src_a.into()])?;
    expect_exit(
        &exit_7_retired,
        7,
        "T-12 Matrix Exit 7 (retired statt purged)",
    )?;

    let corrupt_wal = data.path().join("wal_000099.wal");
    io(
        &corrupt_wal,
        std::fs::write(&corrupt_wal, b"corrupt-wal-t12"),
    )?;
    let exit_7_wal = run_cli(data.path(), &["doctor".into()])?;
    expect_exit(&exit_7_wal, 7, "T-12 Matrix Exit 7 (beschädigtes WAL)")?;

    // Verschlüsselter Store für Exit 8 (`verify-proof`), Exit 10 (Policy) und Linux `VmLck`.
    let keys = tmp()?;
    let valid_key = write_key_file(keys.path(), "key-valid", KEY_SECRET_A)?;
    let enc_data = tmp()?;
    let root_str = path_str(&root)?;
    let ing_enc = run_cli(enc_data.path(), &keyed(&valid_key, &["ingest", &root_str]))?;
    expect_exit(&ing_enc, 0, "T-12 verschlüsselter Store ingest")?;

    // Exit 8: ungültiger Löschnachweis an `verify-proof`.
    let (store_id, pubkey) = read_doctor_proof_identity(enc_data.path(), &valid_key)?;
    let bogus_proof = keys.path().join("ungueltiger-beleg.bin");
    io(&bogus_proof, std::fs::write(&bogus_proof, [0x42u8; 271]))?;
    let exit_8 = verify_proof_exit(&bogus_proof, &pubkey, &store_id)?;
    expect_exit(&exit_8, 8, "T-12 Matrix Exit 8 (verify-proof ungültig)")?;

    // Exit 10: PolicyViolation (zu offene Rechte 0o644 auf `--key-file` und Key im `data_dir`).
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        let open_key = keys.path().join("key-zu-offen");
        io(&open_key, std::fs::write(&open_key, KEY_SECRET_A))?;
        io(
            &open_key,
            std::fs::set_permissions(&open_key, std::fs::Permissions::from_mode(0o644)),
        )?;
        let exit_10_perm = run_cli(enc_data.path(), &keyed(&open_key, &["doctor"]))?;
        expect_exit(
            &exit_10_perm,
            10,
            "T-12 Matrix Exit 10 (--key-file mit 0o644)",
        )?;

        let inside_key = write_key_file(enc_data.path(), "key-im-store", KEY_SECRET_A)?;
        let exit_10_inside = run_cli(enc_data.path(), &keyed(&inside_key, &["doctor"]))?;
        expect_exit(
            &exit_10_inside,
            10,
            "T-12 Matrix Exit 10 (--key-file innerhalb data_dir)",
        )?;
        io(&inside_key, std::fs::remove_file(&inside_key))?;
    }

    // Linux `VmLck`-Härtungsprüfung während aktivem verschlüsseltem `contextra mcp`.
    #[cfg(target_os = "linux")]
    check_linux_vmlck_on_encrypted_mcp(enc_data.path(), &valid_key)?;

    Ok(())
}
