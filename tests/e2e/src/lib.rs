//! Harness der Produkt-Abnahme (`docs/SPEC.md` §10.4). Spricht ausschließlich
//! über Prozessgrenzen mit dem Binary; keine internen Abhängigkeiten.

#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use serde_json::{json, Value};

/// Fehler als Klartext: erscheint unverändert in der Testausgabe.
pub type Res<T = ()> = Result<T, String>;

const REPLY_TIMEOUT: Duration = Duration::from_secs(30);

/// Bricht mit `msg` ab, wenn `cond` nicht gilt.
///
/// # Errors
/// `msg`, falls `cond` falsch ist.
pub fn ensure(cond: bool, msg: impl Into<String>) -> Res {
    if cond {
        Ok(())
    } else {
        Err(msg.into())
    }
}

#[expect(
    clippy::disallowed_methods,
    reason = "Testharness: Binary-Pfad kommt per Umgebungsvariable (SPEC §10.4)"
)]
fn env_path(key: &str) -> Option<PathBuf> {
    std::env::var_os(key).map(PathBuf::from)
}

/// Wurzel der Fixtures.
#[must_use]
pub fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/e2e")
}

/// `CONTEXTRA_BIN`, sonst `target/release/contextra`.
///
/// # Errors
/// Wenn die Datei fehlt.
pub fn contextra_bin() -> Res<PathBuf> {
    let path = env_path("CONTEXTRA_BIN").unwrap_or_else(|| {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/release")
            .join(format!("contextra{}", std::env::consts::EXE_SUFFIX))
    });
    ensure(
        path.is_file(),
        format!(
            "Binary fehlt: {} (cargo build --release -p contextra-cli)",
            path.display()
        ),
    )?;
    Ok(path)
}

/// Kommando ohne geerbte `CONTEXTRA_*`-/Provider-Variablen.
fn clean_command(bin: &Path) -> Command {
    let mut cmd = Command::new(bin);
    for key in [
        "CONTEXTRA_EMBEDDING_PROVIDER",
        "EMBEDDING_PROVIDER",
        "CONTEXTRA_EMBEDDING_BASE_URL",
        "CONTEXTRA_LLM_PROVIDER",
        "LLM_PROVIDER",
        "CONTEXTRA_MCP_ALLOW_WRITE",
    ] {
        cmd.env_remove(key);
    }
    cmd
}

/// CLI-Aufruf `contextra <args> --data-dir <data>`.
///
/// # Errors
/// Binary fehlt, startet nicht oder wird nicht gestartet.
pub fn cli_command(data: &Path, args: &[OsString]) -> Res<Command> {
    let mut cmd = clean_command(&contextra_bin()?);
    cmd.args(args).arg("--data-dir").arg(data);
    Ok(cmd)
}

/// Führt einen CLI-Aufruf aus und liefert stdout.
///
/// # Errors
/// Exit-Code ≠ 0.
pub fn cli(data: &Path, args: &[OsString]) -> Res<String> {
    let out = cli_command(data, args)?
        .output()
        .map_err(|e| format!("Start fehlgeschlagen: {e}"))?;
    ensure(
        out.status.success(),
        format!(
            "contextra {args:?}: {}\nstderr: {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        ),
    )?;
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// `contextra search <query> --json`: Trefferliste.
///
/// # Errors
/// Aufruf schlägt fehl oder liefert keine Trefferliste.
pub fn cli_search(data: &Path, query: &str) -> Res<Vec<Value>> {
    let out = cli(data, &["search".into(), query.into(), "--json".into()])?;
    let value: Value =
        serde_json::from_str(&out).map_err(|e| format!("search: kein JSON ({e}): {out}"))?;
    hits(&value)
}

/// Trefferliste aus Array oder `{"results": [...]}`.
///
/// # Errors
/// Weder Array noch `results`.
pub fn hits(value: &Value) -> Res<Vec<Value>> {
    value
        .as_array()
        .or_else(|| value.get("results").and_then(Value::as_array))
        .cloned()
        .ok_or_else(|| format!("keine Trefferliste: {value}"))
}

/// Treffer, deren Inhalt `needle` enthält.
#[must_use]
pub fn containing<'a>(found: &'a [Value], needle: &str) -> Vec<&'a Value> {
    found
        .iter()
        .filter(|hit| hit.to_string().contains(needle))
        .collect()
}

/// Meldet die Antwort `degraded: [.. "vector" ..]` auf beliebiger Ebene?
#[must_use]
pub fn is_degraded(value: &Value) -> bool {
    match value {
        Value::Object(map) => map.iter().any(|(k, v)| {
            (k == "degraded"
                && v.as_array()
                    .is_some_and(|a| a.iter().any(|x| x == "vector")))
                || is_degraded(v)
        }),
        Value::Array(items) => items.iter().any(is_degraded),
        _ => false,
    }
}

/// MCP-Server über Stdio.
pub struct Mcp {
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<String>,
    stderr: Arc<Mutex<String>>,
    next_id: u64,
}

impl Mcp {
    /// Startet `contextra mcp` und führt `initialize` aus.
    ///
    /// `CONTEXTRA_MCP_BIN` ersetzt das Binary durch den Alt-Server
    /// `contextra-mcp-server` (nur Diagnose, kein Abnahmenachweis).
    ///
    /// # Errors
    /// Start oder `initialize` schlägt fehl; stderr des Servers liegt bei.
    pub fn start(data: &Path, env: &[(&str, &str)]) -> Res<Self> {
        Self::start_with(data, env, &[])
    }

    /// Wie [`Mcp::start`] mit zusätzlichen Schaltern (z. B. `--allow-erase`).
    ///
    /// # Errors
    /// Wie [`Mcp::start`].
    pub fn start_with(data: &Path, env: &[(&str, &str)], flags: &[&str]) -> Res<Self> {
        let mut cmd = match env_path("CONTEXTRA_MCP_BIN") {
            Some(legacy) => {
                let mut cmd = clean_command(&legacy);
                cmd.arg("--db-path");
                cmd
            }
            None => {
                let mut cmd = clean_command(&contextra_bin()?);
                cmd.args(["mcp", "--data-dir"]);
                cmd
            }
        };
        cmd.arg(data)
            .arg("--allow-write")
            .args(flags)
            .envs(env.iter().copied())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = cmd
            .spawn()
            .map_err(|e| format!("MCP-Start fehlgeschlagen: {e}"))?;
        let stdin = child.stdin.take().ok_or("kein stdin")?;
        let stdout = child.stdout.take().ok_or("kein stdout")?;
        let mut err_pipe = child.stderr.take().ok_or("kein stderr")?;

        let (tx, lines) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let Ok(line) = line else { break };
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        let stderr = Arc::new(Mutex::new(String::new()));
        let sink = Arc::clone(&stderr);
        thread::spawn(move || {
            let mut chunk = [0_u8; 4096];
            while let Ok(n @ 1..) = err_pipe.read(&mut chunk) {
                if let (Ok(mut s), Some(bytes)) = (sink.lock(), chunk.get(..n)) {
                    s.push_str(&String::from_utf8_lossy(bytes));
                }
            }
        });

        let mut mcp = Self {
            child,
            stdin,
            lines,
            stderr,
            next_id: 0,
        };
        mcp.request(
            "initialize",
            json!({
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": { "name": "e2e", "version": "0" }
            }),
        )?;
        Ok(mcp)
    }

    fn fail(&mut self, what: &str) -> String {
        thread::sleep(Duration::from_millis(200));
        let status = self.child.try_wait();
        let stderr = match self.stderr.lock() {
            Ok(s) => s.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        };
        format!("{what}; Exit: {status:?}\nstderr: {}", stderr.trim())
    }

    fn request(&mut self, method: &str, params: Value) -> Res<Value> {
        self.next_id += 1;
        let req = json!({"jsonrpc": "2.0", "id": self.next_id, "method": method, "params": params});
        if writeln!(self.stdin, "{req}")
            .and_then(|()| self.stdin.flush())
            .is_err()
        {
            return Err(self.fail(&format!("{method}: Server nimmt keine Anfrage an")));
        }
        let line = match self.lines.recv_timeout(REPLY_TIMEOUT) {
            Ok(line) => line,
            Err(e) => return Err(self.fail(&format!("{method}: keine Antwort ({e})"))),
        };
        let reply: Value = serde_json::from_str(&line)
            .map_err(|e| format!("{method}: kein JSON ({e}): {line}"))?;
        reply
            .get("result")
            .cloned()
            .ok_or_else(|| format!("{method}: Fehlerantwort {reply}"))
    }

    /// Schickt `tools/call`, ohne auf die Antwort zu warten (Abbruch während der Ausführung).
    ///
    /// # Errors
    /// Der Server nimmt die Anfrage nicht an.
    pub fn send(&mut self, tool: &str, args: Value) -> Res {
        self.next_id += 1;
        let req = json!({"jsonrpc": "2.0", "id": self.next_id, "method": "tools/call",
            "params": {"name": tool, "arguments": args}});
        writeln!(self.stdin, "{req}")
            .and_then(|()| self.stdin.flush())
            .map_err(|e| self.fail(&format!("{tool}: nicht gesendet ({e})")))
    }

    /// Antwort auf [`Mcp::send`] liegt schon vor?
    #[must_use]
    pub fn answered(&self) -> bool {
        self.lines.try_recv().is_ok()
    }

    /// `tools/call`; liefert das JSON aus `content[0].text`.
    ///
    /// # Errors
    /// Protokollfehler oder `isError`.
    pub fn call(&mut self, tool: &str, args: Value) -> Res<Value> {
        let result = self.request("tools/call", json!({"name": tool, "arguments": args}))?;
        ensure(
            result.get("isError").and_then(Value::as_bool) != Some(true),
            format!("{tool}: {result}"),
        )?;
        let text = result
            .pointer("/content/0/text")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("{tool}: ohne content: {result}"))?;
        serde_json::from_str(text).map_err(|e| format!("{tool}: kein JSON ({e}): {text}"))
    }
}

impl Drop for Mcp {
    fn drop(&mut self) {
        // Aufräumen: der Prozess kann bereits beendet sein.
        drop(self.child.kill());
        drop(self.child.wait());
    }
}

/// Minimaler Ollama-Ersatz (`/api/embed`, `/api/embeddings`, `/api/tags`, `/api/show`).
pub struct FakeOllama {
    /// Basis-URL.
    pub url: String,
    seen: Arc<Mutex<String>>,
    attempts: Arc<std::sync::atomic::AtomicUsize>,
}

const DIM: usize = 8;

impl FakeOllama {
    /// Startet auf einem freien lokalen Port.
    ///
    /// # Errors
    /// Kein Port verfügbar.
    pub fn start() -> Res<Self> {
        Self::start_inner(false)
    }

    /// Startet einen Fake-Ollama-Server, der beim Embedden ungültiges JSON liefert
    /// (simuliert einen endgültigen `ComputationFailed`-Fehler, `B-1001`).
    ///
    /// # Errors
    /// Kein Port verfügbar.
    pub fn start_with_invalid_embed() -> Res<Self> {
        Self::start_inner(true)
    }

    fn start_inner(invalid_embed: bool) -> Res<Self> {
        let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
        let url = format!(
            "http://{}",
            listener.local_addr().map_err(|e| e.to_string())?
        );
        let seen = Arc::new(Mutex::new(String::new()));
        let log = Arc::clone(&seen);
        let attempts = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let attempts_bg = Arc::clone(&attempts);
        thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(stream) = stream else { break };
                // Abgebrochene Verbindungen sind für den Test ohne Belang.
                drop(serve(stream, &log, &attempts_bg, invalid_embed));
            }
        });
        Ok(Self {
            url,
            seen,
            attempts,
        })
    }

    /// Wurde `needle` zum Einbetten geschickt?
    #[must_use]
    pub fn embedded(&self, needle: &str) -> bool {
        self.seen.lock().is_ok_and(|s| s.contains(needle))
    }

    /// Anzahl empfangener Embed-Anfragen.
    #[must_use]
    pub fn embed_attempts(&self) -> usize {
        self.attempts.load(std::sync::atomic::Ordering::SeqCst)
    }
}

fn serve(
    stream: TcpStream,
    log: &Mutex<String>,
    attempts: &std::sync::atomic::AtomicUsize,
    invalid_embed: bool,
) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream);
    let mut request_line = String::new();
    reader.read_line(&mut request_line)?;
    let mut length = 0_usize;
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
    let mut body = vec![0_u8; length];
    reader.read_exact(&mut body)?;
    let request: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    let vector = vec![0.5_f32; DIM];
    let reply = if request_line.contains("/api/embeddings") {
        let prev = attempts.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        record(log, &request);
        if invalid_embed && prev >= 1 {
            "{not-json".to_string()
        } else {
            json!({ "embedding": vector }).to_string()
        }
    } else if request_line.contains("/api/embed") {
        let prev = attempts.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        record(log, &request);
        if invalid_embed && prev >= 1 {
            "{not-json".to_string()
        } else {
            let count = request
                .get("input")
                .and_then(Value::as_array)
                .map_or(1, Vec::len);
            json!({ "embeddings": vec![vector; count] }).to_string()
        }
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

fn record(log: &Mutex<String>, request: &Value) {
    if let Ok(mut s) = log.lock() {
        s.push_str(&request.to_string());
    }
}
