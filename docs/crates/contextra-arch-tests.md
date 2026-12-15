# Crate `contextra-arch-tests`

- Ring: Tooling · Reife: – · Pfad: `tests/arch`
- Items: 36 (struct 3, enum 1, union 0, trait 0, type 0, impl 0, fn 32)

## `tests/arch/src/lib.rs`

### L22 · enum · `Ring` · pub
```rust
pub enum Ring {
    Ring0 = 0,
    Ring1 = 1,
    Ring2 = 2,
    Ring3 = 3,
    Ring4 = 4,
    Tooling = 99,
}
```

### L60 · struct · `Ausnahme` · pub
```rust
pub struct Ausnahme {
    pub von: &'static str,
    pub nach: &'static str,
    pub grund: &'static str,
    pub bis: &'static str,
}
```

- L132 · privat · `fn tage_seit_epoche(jahr: i64, monat: i64, tag: i64) -> i64`
- L143 · pub · `pub fn parse_datum(s: &str) -> Option<i64>`
- L165 · privat · `fn heute_tage() -> i64`
- L174 · pub · `pub fn ausnahme_gilt(von: &str, nach: &str) -> bool`
- L182 · pub · `pub fn ausnahme_verstoesse() -> Vec<String>`
- L186 · privat · `fn verstoesse_mit(liste: &[Ausnahme], heute: i64) -> Vec<String>`
### L208 · struct · `Krate` · pub
```rust
pub struct Krate {
    pub name: String,
    pub dir: PathBuf,
    pub deps: Vec<String>,
}
```

- L216 · pub · `pub fn ring_of(name: &str) -> Option<Ring>`
- L227 · pub · `pub fn collect_dep_names(doc: &toml::Table) -> Vec<String>`
- L228 · privat · `fn push_all(out: &mut Vec<String>, table: &toml::Table)`
- L238 · privat · `fn push_kinds(out: &mut Vec<String>, spec: &toml::Table)`
- L262 · pub · `pub fn load_crates(root: &Path) -> Result<Vec<Krate>, String>`
- L302 · pub · `pub fn check_layering(crates: &[Krate]) -> Vec<String>`
- L347 · pub · `pub fn check_capabilities(root: &Path, crates: &[Krate]) -> Result<Vec<String>, String>`
- L375 · privat · `fn check_capabilities_tables( caps: &toml::Table, members: &BTreeSet<String>, root: &Path, crates: &[Krate], ) -> Result<Vec<String>, String>`
- L441 · privat · `fn is_ident_byte(b: u8) -> bool`
- L447 · pub · `pub fn strip_comments_and_strings(src: &str) -> String`
- L617 · pub · `pub fn check_unsafe(root: &Path, crates: &[Krate]) -> Vec<String>`
- L694 · privat · `fn production_prefix(src: &str) -> &str`
- L706 · pub · `pub fn check_d94_seq_rules(root: &Path, crates: &[Krate]) -> (Vec<String>, Vec<String>)`
- L794 · pub · `pub fn check_store_env_injection(root: &Path, crates: &[Krate]) -> Vec<String>`
- L860 · pub · `pub fn check_d93_expect_reasons(root: &Path, crates: &[Krate]) -> Vec<String>`
- L910 · privat · `fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>)`
### L927 · struct · `SyncAusnahme` · pub
```rust
pub struct SyncAusnahme {
    pub pfad: &'static str,
    pub max: usize,
    pub grund: &'static str,
    pub seit: &'static str,
}
```

- L1009 · pub · `pub fn check_sync_ausserhalb_sys( root: &Path, crates: &[Krate], ausnahmen: &[SyncAusnahme], ) -> Vec<String>`
- L1073 · pub · `pub fn check_osrng_allowlist(root: &Path, crates: &[Krate], allowlist: &[&str]) -> Vec<String>`
- L1119 · pub · `pub fn check_schluesseltyp_quelle(src: &str, name: &str) -> Vec<String>`
- L1156 · pub · `pub fn check_schluesseltypen(root: &Path) -> Vec<String>`
- L1170 · pub · `pub fn check_allow_quelle(src: &str) -> Vec<usize>`
- L1190 · pub · `pub fn check_kein_allow(root: &Path, crate_src: &str) -> Vec<String>`
- L1225 · pub · `pub fn check_port_typ_quelle(src: &str, namen: &[(&str, &str)]) -> Vec<String>`
- L1248 · pub · `pub fn check_vec_port_typen(root: &Path, ausstehend: &[&str]) -> Vec<String>`
- L1281 · pub · `pub fn check_async_quelle(src: &str) -> Vec<usize>`
- L1293 · pub · `pub fn check_kein_async(root: &Path, crate_src: &str) -> Vec<String>`

