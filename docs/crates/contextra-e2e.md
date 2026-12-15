# Crate `contextra-e2e`

- Ring: Tooling · Reife: alpha · Pfad: `tests/e2e`
- Items: 26 (struct 2, enum 0, union 0, trait 0, type 1, impl 3, fn 20)

## `tests/e2e/src/lib.rs`

### L19 · type · `Res` · pub
```rust
pub type Res<T = ()> = Result<T, String>;
```

- L27 · pub · `pub fn ensure(cond: bool, msg: impl Into<String>) -> Res`
- L39 · privat · `fn env_path(key: &str) -> Option<PathBuf>`
- L45 · pub · `pub fn fixtures() -> PathBuf`
- L53 · pub · `pub fn contextra_bin() -> Res<PathBuf>`
- L70 · privat · `fn clean_command(bin: &Path) -> Command`
- L89 · pub · `pub fn cli_command(data: &Path, args: &[OsString]) -> Res<Command>`
- L99 · pub · `pub fn cli(data: &Path, args: &[OsString]) -> Res<String>`
- L118 · pub · `pub fn cli_search(data: &Path, query: &str) -> Res<Vec<Value>>`
- L129 · pub · `pub fn hits(value: &Value) -> Res<Vec<Value>>`
- L139 · pub · `pub fn containing<'a>(found: &'a [Value], needle: &str) -> Vec<&'a Value>`
- L148 · pub · `pub fn is_degraded(value: &Value) -> bool`
### L162 · struct · `Mcp` · pub
```rust
pub struct Mcp {
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<String>,
    stderr: Arc<Mutex<String>>,
    next_id: u64,
}
```

### L170 · impl · `Mcp`
```rust
impl Mcp {
    pub fn start(data: &Path, env: &[(&str, &str)]) -> Res<Self>
    fn fail(&mut self, what: &str) -> String
    fn request(&mut self, method: &str, params: Value) -> Res<Value>
    pub fn call(&mut self, tool: &str, args: Value) -> Res<Value>
}
```

### L291 · impl · `Drop for Mcp`
```rust
impl Drop for Mcp {
    fn drop(&mut self)
}
```

### L300 · struct · `FakeOllama` · pub
```rust
pub struct FakeOllama {
    pub url: String,
    seen: Arc<Mutex<String>>,
}
```

### L308 · impl · `FakeOllama`
```rust
impl FakeOllama {
    pub fn start() -> Res<Self>
    pub fn embedded(&self, needle: &str) -> bool
}
```

- L338 · privat · `fn serve(stream: TcpStream, log: &Mutex<String>) -> std::io::Result<()>`
- L381 · privat · `fn record(log: &Mutex<String>, request: &Value)`

