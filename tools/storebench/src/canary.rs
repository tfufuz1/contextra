//! Löschkanarien-Versuch (`D-225`): eigener Store (Fassade) gegen `SQLite` als reinen KV-Speicher.
//!
//! Je Variante: Bestand laden, Kanarie einfügen und überschreiben, in einem eigenen Prozess
//! löschen, diesen an jeder Schreibstelle mit `SIGKILL` abbrechen (`strace`-Injektion), neu
//! starten, fortsetzen und alle Dateien nach den Marken durchsuchen.

use std::collections::{BTreeMap, BTreeSet};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::time::Instant;

use contextra::{
    AwaitLevel, CollectionName, Contextra, ContextraError, DocKey, DocumentWrite, EraseTarget,
    ExpectedVersion, IngestChunk, ManifestSource, MetadataScalar, RecordFlags, SearchQuery,
};
use contextra_text::{analyze, Analysis, AnalyzerConfig, Lang};
use rand::rngs::StdRng;
use rand::{Rng, RngCore, SeedableRng};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

use crate::corpus::generate_chunk;
use crate::measure::copy_dir_reflink;

const DIM: usize = 16;
const SEED: u64 = 42;
const PASSPHRASE: &str = "storebench-kanarie-passphrase";
const COLLECTION: &str = "bench";
const FINGERPRINT: &[u8] = b"storebench-v1";
const CANARY_KEY: &str = "kanarie-schluessel-Qm4Tz9Lc2Xv";
const CANARY_URI: &str = "mem://quelle-Hs7Wn3Pd8Rk";
const CONTROL_KEY: &str = "kontrolle-schluessel-Vb6Ny1Gf5Jt";
const CONTROL_URI: &str = "mem://kontrolle-Yc2Kh8Mz4Qa";
const CONTROL_WORD: &str = "Kontrollwort8Fq3Zr6Wb1";
const DB_FILE: &str = "kv.sqlite";

/// Syscalls, die Dateiinhalt oder Verzeichniseinträge ändern oder dauerhaft machen.
const WRITE_CALLS: &str = "write,pwrite64,writev,pwritev,pwritev2,fsync,fdatasync,\
sync_file_range,ftruncate,fallocate,rename,renameat,renameat2,unlink,unlinkat";

fn internal(msg: impl std::fmt::Display) -> ContextraError {
    ContextraError::Internal(msg.to_string().into())
}

fn sql(e: rusqlite::Error) -> ContextraError {
    internal(format!("sqlite: {e}"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Engine {
    Own,
    Kv,
}

impl Engine {
    fn name(self) -> &'static str {
        match self {
            Self::Own => "own",
            Self::Kv => "kv",
        }
    }
}

/// Eine Fassung der Kanarie: Text, Metadatum und ein eindeutiger Einheitsvektor.
struct Version {
    word: &'static str,
    meta: &'static str,
    vector: Vec<f32>,
}

fn unit_vector(seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let raw: Vec<f32> = (0..DIM).map(|_| rng.gen_range(-1.0_f32..1.0)).collect();
    let norm = raw.iter().map(|v| v * v).sum::<f32>().sqrt();
    raw.iter().map(|v| v / norm).collect()
}

fn version(n: u8) -> Version {
    if n == 1 {
        Version {
            word: "Altfassung7Kp2Xm9Rt4",
            meta: "Altmetadatum3Hd8Vq5Ls",
            vector: unit_vector(0x0a11),
        }
    } else {
        Version {
            word: "Neufassung5Bw1Jn6Cg",
            meta: "Neumetadatum9Tz4Fy2Ek",
            vector: unit_vector(0x0b22),
        }
    }
}

fn text_of(word: &str) -> String {
    format!("Vertraulicher Nachweis mit Marke {word} fuer die Loeschpruefung.")
}

fn terms_of(text: &str) -> Result<Vec<String>, ContextraError> {
    let cfg = AnalyzerConfig {
        lang: Lang::De,
        ..Default::default()
    };
    let mut analysis = Analysis::default();
    analyze(text, &cfg, &mut analysis).map_err(internal)?;
    Ok(analysis
        .terms
        .iter()
        .map(|t| t.as_str().to_string())
        .collect())
}

struct Mark {
    name: String,
    needle: Vec<u8>,
    control: bool,
}

fn word_marks(
    marks: &mut Vec<Mark>,
    name: &str,
    word: &str,
    control: bool,
) -> Result<(), ContextraError> {
    let mut forms = BTreeSet::from([word.to_string(), word.to_lowercase()]);
    marks.push(Mark {
        name: name.to_string(),
        needle: word.as_bytes().to_vec(),
        control,
    });
    forms.remove(word);
    // Terme des Analyzers, wie sie ein Textindex ablegt; kurze Teile kämen zufällig vor.
    let terms = terms_of(word)?;
    // Nur Zufallsanteile (mit Ziffer): Wörter wie „schluessel“ stehen auch in der Kontrolle.
    forms.extend(
        terms
            .into_iter()
            .filter(|t| t.len() >= 8 && t.bytes().any(|b| b.is_ascii_digit())),
    );
    forms.remove(word);
    for form in forms {
        marks.push(Mark {
            name: format!("{name}-term"),
            needle: form.into_bytes(),
            control,
        });
    }
    Ok(())
}

fn vector_marks(marks: &mut Vec<Mark>, name: &str, vector: &[f32]) {
    // Fenster aus je vier Komponenten: Ein Speicher darf den Vektor auch gestückelt ablegen.
    for window in vector.chunks_exact(4) {
        marks.push(Mark {
            name: name.to_string(),
            needle: window.iter().flat_map(|v| v.to_le_bytes()).collect(),
            control: false,
        });
    }
}

fn marks() -> Result<Vec<Mark>, ContextraError> {
    let mut out = Vec::new();
    for (n, label) in [(1u8, "alt"), (2u8, "neu")] {
        let v = version(n);
        word_marks(&mut out, &format!("{label}-text"), v.word, false)?;
        word_marks(&mut out, &format!("{label}-metadatum"), v.meta, false)?;
        vector_marks(&mut out, &format!("{label}-vektor"), &v.vector);
    }
    word_marks(&mut out, "schluessel", CANARY_KEY, false)?;
    word_marks(&mut out, "uri", CANARY_URI, false)?;
    word_marks(&mut out, "kontrolle-text", CONTROL_WORD, true)?;
    Ok(out)
}

// ---------------------------------------------------------------------------------------------
// SQLite als KV

/// Stellvertreter für Wertverschlüsselung: `ChaCha12`-Schlüsselstrom je Satz, ohne Echtheitsschutz.
/// Für die Bytesuche zählt nur, dass auf der Platte kein Klartext liegt.
fn crypt(value: &mut [u8], nonce: u64) {
    let mut seed = [0u8; 32];
    for (slot, byte) in seed
        .iter_mut()
        .zip(PASSPHRASE.bytes().chain(std::iter::repeat(0)))
    {
        *slot = byte;
    }
    for (slot, byte) in seed.iter_mut().zip(nonce.to_le_bytes()) {
        *slot ^= byte;
    }
    let mut stream = vec![0u8; value.len()];
    StdRng::from_seed(seed).fill_bytes(&mut stream);
    for (v, s) in value.iter_mut().zip(stream) {
        *v ^= s;
    }
}

#[derive(Serialize, Deserialize)]
struct KvRecord {
    text: String,
    metadata: BTreeMap<String, String>,
    uri: String,
    /// Roh angehängt statt als JSON-Zahlenfeld, damit die Bytesuche den Vektor findet.
    #[serde(skip)]
    vector: Vec<u8>,
}

impl KvRecord {
    fn encode(&self) -> Result<Vec<u8>, ContextraError> {
        let head = serde_json::to_vec(self).map_err(internal)?;
        let len = u32::try_from(head.len()).map_err(internal)?;
        Ok([&len.to_le_bytes()[..], &head, &self.vector].concat())
    }

    fn decode(value: &[u8]) -> Result<Self, ContextraError> {
        let broken = || internal("kv: Satz zu kurz");
        let (len, rest) = value.split_first_chunk::<4>().ok_or_else(broken)?;
        let len = usize::try_from(u32::from_le_bytes(*len)).map_err(internal)?;
        let (head, vector) = rest.split_at_checked(len).ok_or_else(broken)?;
        let mut record: Self = serde_json::from_slice(head).map_err(internal)?;
        record.vector = vector.to_vec();
        Ok(record)
    }
}

struct KvStore {
    conn: Connection,
    encrypted: bool,
}

/// Obere Grenze eines Präfix-Bereichs; alle Präfixe enden auf das Trennbyte 0.
fn prefix_end(prefix: &[u8]) -> Vec<u8> {
    let mut end = prefix.to_vec();
    if let Some(last) = end.last_mut() {
        *last = 1;
    }
    end
}

fn kv_key(parts: &[&[u8]]) -> Vec<u8> {
    let mut key = Vec::new();
    for part in parts {
        key.extend_from_slice(part);
        key.push(0);
    }
    key
}

impl KvStore {
    fn open(dir: &Path, encrypted: bool) -> Result<Self, ContextraError> {
        std::fs::create_dir_all(dir)?;
        let conn = Connection::open(dir.join(DB_FILE)).map_err(sql)?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = FULL;
             PRAGMA secure_delete = ON;
             PRAGMA temp_store = MEMORY;
             CREATE TABLE IF NOT EXISTS kv(key BLOB PRIMARY KEY, value BLOB) WITHOUT ROWID;",
        )
        .map_err(sql)?;
        Ok(Self { conn, encrypted })
    }

    /// Neue Fassung; ältere bleiben für Lesen zu früherem Stand erhalten.
    fn put(&mut self, doc: &str, seq: u64, record: &KvRecord) -> Result<(), ContextraError> {
        let mut value = record.encode()?;
        if self.encrypted {
            crypt(&mut value, seq);
        }
        let tx = self.conn.transaction().map_err(sql)?;
        {
            let mut ins = tx
                .prepare_cached("INSERT OR REPLACE INTO kv(key, value) VALUES (?1, ?2)")
                .map_err(sql)?;
            ins.execute(params![
                kv_key(&[b"d", doc.as_bytes(), &seq.to_be_bytes()]),
                value
            ])
            .map_err(sql)?;
            for term in terms_of(&record.text)? {
                let key = kv_key(&[b"t", term.as_bytes(), doc.as_bytes()]);
                ins.execute(params![key, Vec::<u8>::new()]).map_err(sql)?;
            }
            let uri_key = kv_key(&[b"u", record.uri.as_bytes()]);
            ins.execute(params![uri_key, doc.as_bytes()]).map_err(sql)?;
        }
        tx.commit().map_err(sql)
    }

    /// Alle Fassungen mit `seq`, aufsteigend.
    fn versions(&self, doc: &str) -> Result<Vec<(Vec<u8>, u64, KvRecord)>, ContextraError> {
        let prefix = kv_key(&[b"d", doc.as_bytes()]);
        let mut stmt = self
            .conn
            .prepare_cached("SELECT key, value FROM kv WHERE key >= ?1 AND key < ?2 ORDER BY key")
            .map_err(sql)?;
        let rows = stmt
            .query_map(params![prefix, prefix_end(&prefix)], |row| {
                Ok((row.get::<_, Vec<u8>>(0)?, row.get::<_, Vec<u8>>(1)?))
            })
            .map_err(sql)?;
        let mut out = Vec::new();
        for row in rows {
            let (key, mut value) = row.map_err(sql)?;
            let seq_bytes = key
                .get(prefix.len()..prefix.len().saturating_add(8))
                .and_then(|s| s.first_chunk::<8>())
                .ok_or_else(|| internal("kv: Schluessel ohne Sequenz"))?;
            let seq = u64::from_be_bytes(*seq_bytes);
            if self.encrypted {
                crypt(&mut value, seq);
            }
            let record = KvRecord::decode(&value)?;
            out.push((key, seq, record));
        }
        Ok(out)
    }

    /// Löscht alle Fassungen samt Index in einer Transaktion und setzt den Merker.
    fn erase(&mut self, doc: &str) -> Result<(), ContextraError> {
        let versions = self.versions(doc)?;
        if !versions.is_empty() {
            let tx = self.conn.transaction().map_err(sql)?;
            {
                let mut del = tx
                    .prepare_cached("DELETE FROM kv WHERE key = ?1")
                    .map_err(sql)?;
                for (key, _, record) in &versions {
                    for term in terms_of(&record.text)? {
                        del.execute(params![kv_key(&[b"t", term.as_bytes(), doc.as_bytes()])])
                            .map_err(sql)?;
                    }
                    del.execute(params![kv_key(&[b"u", record.uri.as_bytes()])])
                        .map_err(sql)?;
                    del.execute(params![key]).map_err(sql)?;
                }
            }
            // Ohne Personenbezug: Offen ist nach dem Commit nur noch der Checkpoint.
            tx.execute(
                "INSERT OR REPLACE INTO kv(key, value) VALUES (?1, x'')",
                params![kv_key(&[b"m"])],
            )
            .map_err(sql)?;
            tx.commit().map_err(sql)?;
        }
        self.finish()
    }

    /// Schließt eine angenommene Löschung ab: WAL leeren, dann den Merker entfernen.
    fn finish(&mut self) -> Result<(), ContextraError> {
        let marker = kv_key(&[b"m"]);
        let pending: i64 = self
            .conn
            .query_row(
                "SELECT count(*) FROM kv WHERE key = ?1",
                params![marker],
                |r| r.get(0),
            )
            .map_err(sql)?;
        if pending == 0 {
            return Ok(());
        }
        let busy: i64 = self
            .conn
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |r| r.get(0))
            .map_err(sql)?;
        if busy != 0 {
            return Err(internal("kv: Checkpoint blockiert, Loeschung bleibt offen"));
        }
        self.conn
            .execute("DELETE FROM kv WHERE key = ?1", params![marker])
            .map_err(sql)?;
        Ok(())
    }

    fn close(self) -> Result<(), ContextraError> {
        self.conn.close().map_err(|(_, e)| sql(e))
    }
}

// ---------------------------------------------------------------------------------------------
// Eigener Store über die Fassade

fn runtime() -> Result<tokio::runtime::Runtime, ContextraError> {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .map_err(internal)
}

async fn own_open(dir: &Path, encrypted: bool) -> Result<Contextra, ContextraError> {
    let builder = contextra::builder(dir);
    if encrypted {
        builder.with_encryption_passphrase(PASSPHRASE).build().await
    } else {
        builder.build().await
    }
}

fn collection() -> Result<CollectionName, ContextraError> {
    CollectionName::try_new(COLLECTION.to_string())
}

fn write_of(
    key: &str,
    uri: &str,
    text: String,
    meta: &str,
    vector: Vec<f32>,
) -> Result<DocumentWrite, ContextraError> {
    Ok(DocumentWrite {
        collection: collection()?,
        doc_key: DocKey::try_new(key.as_bytes().to_vec())?,
        chunks: vec![IngestChunk {
            chunk_index: 0,
            section_id: "s0".to_string(),
            text,
            vector: Some(vector),
            metadata: BTreeMap::from([("merkmal".to_string(), MetadataScalar::Str(meta.into()))]),
            flags: RecordFlags::new(false, 0),
        }],
        source: ManifestSource {
            uri: uri.to_string(),
            mime: "text/plain".to_string(),
            pages: 1,
        },
        acl_labels: BTreeSet::new(),
        expected_version: ExpectedVersion::Any,
        embedding_fingerprint: FINGERPRINT.to_vec(),
        ingested_at_ms: 0,
    })
}

// ---------------------------------------------------------------------------------------------
// Phasen

/// Ein Schreibvorgang der Last: `(Schlüssel, URI, Text, Metadatum, Vektor)`.
type Doc = (String, String, String, String, Vec<f32>);

fn canary_doc(n: u8) -> Doc {
    let v = version(n);
    (
        CANARY_KEY.into(),
        CANARY_URI.into(),
        text_of(v.word),
        v.meta.into(),
        v.vector,
    )
}

/// `count` Dokumente, Kanarie, `count`/2, Überschreiben der Kanarie, `count`/2.
fn load_plan(count: usize) -> impl Iterator<Item = Doc> {
    let total = count.saturating_mul(2);
    let background = move |i: usize| {
        let c = generate_chunk(SEED, i, total, DIM);
        let uri = format!("mem://{}", c.doc_key);
        (c.doc_key, uri, c.text, "allgemein".to_string(), c.vector)
    };
    let half = count.saturating_add(count / 2);
    let control = (
        CONTROL_KEY.to_string(),
        CONTROL_URI.to_string(),
        text_of(CONTROL_WORD),
        "bleibt".to_string(),
        unit_vector(0x0c33),
    );
    std::iter::once(control)
        .chain((0..count).map(background))
        .chain(std::iter::once(canary_doc(1)))
        .chain((count..half).map(background))
        .chain(std::iter::once(canary_doc(2)))
        .chain((half..total).map(background))
}

fn load(engine: Engine, dir: &Path, encrypted: bool, count: usize) -> Result<(), ContextraError> {
    match engine {
        Engine::Own => runtime()?.block_on(async {
            let db = own_open(dir, encrypted).await?;
            let handle = db
                .create_collection(
                    collection()?,
                    u32::try_from(DIM).map_err(internal)?,
                    FINGERPRINT,
                )
                .await?;
            for (key, uri, text, meta, vector) in load_plan(count) {
                handle
                    .upsert(write_of(&key, &uri, text, &meta, vector)?)
                    .await?;
            }
            db.close().await
        }),
        Engine::Kv => {
            let mut kv = KvStore::open(dir, encrypted)?;
            for (seq, (key, uri, text, meta, vector)) in (1u64..).zip(load_plan(count)) {
                let record = KvRecord {
                    text,
                    metadata: BTreeMap::from([("merkmal".to_string(), meta)]),
                    uri,
                    vector: vector.iter().flat_map(|v| v.to_le_bytes()).collect(),
                };
                kv.put(&key, seq, &record)?;
            }
            kv.close()
        }
    }
}

/// Was ein Prozess über die Löschung behauptet.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Claim {
    /// Ein Aufruf hat `Purged` gemeldet.
    purged: bool,
    /// Zustandsangaben in Aufrufreihenfolge.
    states: Vec<String>,
    millis: f64,
    write_bytes: u64,
    control_present: bool,
}

fn process_write_bytes() -> Result<u64, ContextraError> {
    let io = std::fs::read_to_string("/proc/self/io")?;
    io.lines()
        .find_map(|l| l.strip_prefix("write_bytes: "))
        .ok_or_else(|| internal("/proc/self/io ohne write_bytes"))?
        .trim()
        .parse()
        .map_err(internal)
}

async fn own_delete_source(db: &Contextra, claim: &mut Claim) -> Result<bool, ContextraError> {
    match db.delete_source(&collection()?, CANARY_URI, false).await {
        Ok(report) => {
            let purged = report.stage == Some(contextra::EraseStage::Purged);
            claim.purged |= purged;
            claim.states.push(format!(
                "delete_source: stage={:?} disk={:?}",
                report.stage, report.disk_check
            ));
            Ok(true)
        }
        Err(e) => {
            claim.states.push(format!("delete_source: Fehler {e}"));
            Ok(false)
        }
    }
}

/// Zustand nach Schlüssel und nach Quelle. `true`: Ein Aufrufer würde erneut löschen (Dokument
/// lebt, ist nur ausgeblendet oder die Löschung ist ohne Plattenscan-Beleg). `verify_erased` findet eine gelöschte Quelle mit eigenem Schlüssel nicht mehr,
/// deshalb zählt zusätzlich der Beleg nach Schlüssel.
async fn own_verify(db: &Contextra, claim: &mut Claim) -> Result<bool, ContextraError> {
    let by_source = db.verify_erased(Some(&collection()?), CANARY_URI).await?;
    let key = DocKey::try_new(CANARY_KEY.as_bytes().to_vec())?;
    let by_key = db
        .collection(&collection()?)
        .await?
        .erasure_evidence(&key)
        .await?;
    claim.purged |= by_source.stage == Some(contextra::EraseStage::Purged)
        || matches!(by_key, contextra::ErasureEvidence::Purged { .. });
    claim.states.push(format!(
        "verify(uri)={:?} beleg(key)={by_key:?}",
        by_source.evidence
    ));
    Ok(matches!(
        by_key,
        contextra::ErasureEvidence::Active
            | contextra::ErasureEvidence::Retired { .. }
            | contextra::ErasureEvidence::Pending
            | contextra::ErasureEvidence::Unscanned
    ))
}

fn delete(engine: Engine, dir: &Path, encrypted: bool) -> Result<Claim, ContextraError> {
    let mut claim = Claim::default();
    let before = process_write_bytes()?;
    #[expect(
        clippy::disallowed_methods,
        reason = "Messwerkzeug: Wandzeit der Löschung"
    )]
    let start = Instant::now();
    match engine {
        Engine::Own => runtime()?.block_on(async {
            let db = own_open(dir, encrypted).await?;
            own_delete_source(&db, &mut claim).await?;
            db.close().await
        })?,
        Engine::Kv => {
            let mut kv = KvStore::open(dir, encrypted)?;
            kv.erase(CANARY_KEY)?;
            kv.close()?;
            claim.purged = true;
        }
    }
    claim.millis = start.elapsed().as_secs_f64() * 1000.0;
    claim.write_bytes = process_write_bytes()?.saturating_sub(before);
    Ok(claim)
}

/// Neustart nach Abbruch: fortsetzen; fehlt der Beleg, wie ein Aufrufer erneut löschen.
fn recover(engine: Engine, dir: &Path, encrypted: bool) -> Result<Claim, ContextraError> {
    let mut claim = Claim::default();
    match engine {
        Engine::Own => runtime()?.block_on(async {
            let db = own_open(dir, encrypted).await?;
            match db.resume_erasures().await {
                Ok(b) => claim.states.push(format!("resume: offen={}", b.open_jobs)),
                Err(e) => claim.states.push(format!("resume: Fehler {e}")),
            }
            let alive = own_verify(&db, &mut claim).await?;
            let handle = db.collection(&collection()?).await?;
            if alive && !own_delete_source(&db, &mut claim).await? {
                let key = DocKey::try_new(CANARY_KEY.as_bytes().to_vec())?;
                match handle
                    .erase(EraseTarget::Document { doc_key: key }, AwaitLevel::Purged)
                    .await
                {
                    Ok(o) => claim
                        .states
                        .push(format!("erase(key): stage={:?}", o.stage)),
                    Err(e) => claim.states.push(format!("erase(key): Fehler {e}")),
                }
            }
            match db.resume_erasures().await {
                Ok(b) => claim.states.push(format!("resume: offen={}", b.open_jobs)),
                Err(e) => claim.states.push(format!("resume: Fehler {e}")),
            }
            own_verify(&db, &mut claim).await?;
            let mut query = SearchQuery::new(db.tenant(), 3);
            query.text = Some(CONTROL_WORD.to_string());
            claim.control_present = !handle.search(query).await?.hits.is_empty();
            db.close().await
        })?,
        Engine::Kv => {
            let mut kv = KvStore::open(dir, encrypted)?;
            kv.finish()?;
            if !kv.versions(CANARY_KEY)?.is_empty() {
                claim
                    .states
                    .push("Dokument noch da, erneut geloescht".into());
                kv.erase(CANARY_KEY)?;
            }
            claim.purged = true;
            claim.control_present = !kv.versions(CONTROL_KEY)?.is_empty();
            kv.close()?;
        }
    }
    Ok(claim)
}

// ---------------------------------------------------------------------------------------------
// Bytesuche

/// Treffer je `(Datei, Marke)` über alle Dateien unter `root`, Inhalt und Dateiname.
fn scan(root: &Path, marks: &[Mark]) -> Result<BTreeMap<(String, String), usize>, ContextraError> {
    let mut by_first: Vec<Vec<&Mark>> = vec![Vec::new(); 256];
    for mark in marks {
        if let Some(slot) = mark
            .needle
            .first()
            .and_then(|b| by_first.get_mut(usize::from(*b)))
        {
            slot.push(mark);
        }
    }
    let mut hits = BTreeMap::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir)? {
            let path = entry?.path();
            let file = path
                .strip_prefix(root)
                .map_err(internal)?
                .to_string_lossy()
                .into_owned();
            let name = file.clone().into_bytes();
            for mark in marks {
                if name.windows(mark.needle.len()).any(|w| w == mark.needle) {
                    *hits
                        .entry((format!("Name:{file}"), mark.name.clone()))
                        .or_insert(0) += 1;
                }
            }
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let bytes = std::fs::read(&path)?;
            for (pos, first) in bytes.iter().enumerate() {
                let Some(candidates) = by_first.get(usize::from(*first)) else {
                    continue;
                };
                for mark in candidates {
                    if bytes
                        .get(pos..)
                        .is_some_and(|rest| rest.starts_with(&mark.needle))
                    {
                        *hits.entry((file.clone(), mark.name.clone())).or_insert(0) += 1;
                    }
                }
            }
        }
    }
    Ok(hits)
}

fn dir_bytes(root: &Path) -> Result<u64, ContextraError> {
    let mut total = 0;
    for entry in std::fs::read_dir(root)? {
        let entry = entry?;
        let meta = entry.metadata()?;
        total += if meta.is_dir() {
            dir_bytes(&entry.path())?
        } else {
            meta.len()
        };
    }
    Ok(total)
}

// ---------------------------------------------------------------------------------------------
// Koordinator

/// Ein Fall: `db/` ist das Datenverzeichnis, `tmp/` das `TMPDIR` der Prozesse. Beide werden
/// durchsucht.
struct Case {
    root: PathBuf,
}

impl Case {
    fn fresh(base: &Path, root: PathBuf) -> Result<Self, ContextraError> {
        if root.exists() {
            std::fs::remove_dir_all(&root)?;
        }
        std::fs::create_dir_all(root.join("tmp"))?;
        copy_dir_reflink(base, &root.join("db"))?;
        Ok(Self { root })
    }

    /// Eigener PID-Namensraum: Temp-Dateien tragen die PID im Namen und heißen so in jedem Lauf
    /// gleich, sonst träfe `strace -P` sie nicht. `sh` hält PID 1, damit ein Signal wirkt.
    fn command(&self, program: &Path) -> Command {
        let mut cmd = Command::new("unshare");
        cmd.args(["-U", "-r", "-p", "-f", "--mount-proc"])
            .args(["sh", "-c", "\"$@\"; exit $?", "sh"])
            .arg(program);
        cmd.env("TMPDIR", self.root.join("tmp"))
            .env("SQLITE_TMPDIR", self.root.join("tmp"));
        cmd
    }
}

fn phase_args(phase: &str, engine: Engine, dir: &Path, encrypted: bool) -> Vec<String> {
    vec![
        phase.to_string(),
        engine.name().to_string(),
        dir.to_string_lossy().into_owned(),
        encrypted.to_string(),
    ]
}

fn run_phase(mut cmd: Command, args: &[String]) -> Result<Claim, ContextraError> {
    let out = cmd.args(args).stderr(Stdio::piped()).output()?;
    if !out.status.success() {
        return Err(internal(format!(
            "{args:?}: {} {}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        )));
    }
    serde_json::from_slice(&out.stdout).map_err(internal)
}

/// Ein Abbruchpunkt: der `n`-te Aufruf von `call` eines Threads auf `file` (relativ zum Fall).
type Point = (String, String, usize);

/// Schreibstelle ohne Zähler und Zufallsteile: gezählt werden Stellen, nicht Dateien.
fn class_of(file: &str) -> String {
    let mut class = String::new();
    for c in file.chars() {
        let c = if c.is_ascii_digit() { '#' } else { c };
        if !(c == '#' && class.ends_with('#')) {
            class.push(c);
        }
    }
    class
}

/// Eine Zeile des Protokolls von `strace -y`: Thread, Syscall und betroffene Datei des Falls.
fn parse_call(line: &str, root: &str) -> Option<(u32, String, String)> {
    let (tid, rest) = line.split_once(' ')?;
    let Ok(tid) = tid.parse() else {
        return None;
    };
    let (call, args) = rest.trim_start().split_once('(')?;
    let start = args.find(root)?;
    let tail = args.get(start.saturating_add(root.len())..)?;
    let end = tail.find(['>', '"']).unwrap_or(tail.len());
    let file = tail.get(..end)?.trim_start_matches('/');
    let file = file.trim_end_matches(" (deleted)").to_string();
    Some((tid, call.to_string(), file))
}

struct Trace {
    points: BTreeSet<Point>,
    sites: BTreeSet<(String, String)>,
}

fn read_trace(path: &Path, root: &Path) -> Result<Trace, ContextraError> {
    let text = String::from_utf8_lossy(&std::fs::read(path)?).into_owned();
    let root = root.to_string_lossy().into_owned();
    let mut counts: BTreeMap<(u32, String, String), usize> = BTreeMap::new();
    let mut trace = Trace {
        points: BTreeSet::new(),
        sites: BTreeSet::new(),
    };
    for (tid, call, file) in text.lines().filter_map(|l| parse_call(l, &root)) {
        let n = counts.entry((tid, call.clone(), file.clone())).or_insert(0);
        *n += 1;
        trace.sites.insert((call.clone(), class_of(&file)));
        trace.points.insert((call, file, *n));
    }
    Ok(trace)
}

/// `true`: durch die Injektion (`SIGKILL`) beendet; `strace` und `sh` reichen das Signal oder
/// den Code 137 durch. Jeder andere Fehlschlag (fehlendes `strace`, Panik, Fehler der
/// Löschung) ist kein Abbruch und macht den Fall fehlerhaft.
fn killed_by_injection(status: ExitStatus) -> Result<bool, String> {
    if status.success() {
        Ok(false)
    } else if status.signal() == Some(9) || status.code() == Some(137) {
        Ok(true)
    } else {
        Err(format!("Loeschprozess ohne SIGKILL gescheitert: {status}"))
    }
}

/// Gründe, aus denen eine Variante nicht bestanden ist. `required` sind die Marken, die vor dem
/// Löschen im Klartext auffindbar sein müssen; fehlt eine, sagt „keine Treffer“ nichts.
fn failures(v: &Variant, required: &BTreeSet<String>) -> Vec<String> {
    let count = |f: fn(&Trial) -> bool| v.trials.iter().filter(|t| f(t)).count();
    let mut out = Vec::new();
    for (n, what) in [
        (count(|t| !t.canary_hits.is_empty()), "Faelle mit Treffern"),
        (count(|t| t.error.is_some()), "Faelle mit Fehler"),
        (count(|t| !t.control_present), "Faelle ohne Kontrolle"),
    ] {
        if n > 0 {
            out.push(format!("{n} {what}"));
        }
    }
    if count(|t| t.killed) == 0 {
        out.push("kein einziger Abbruch".into());
    }
    if !v.encrypted {
        let blind: Vec<&String> = required.difference(&v.marks_before).collect();
        if !blind.is_empty() {
            out.push(format!("vor dem Loeschen nicht gefunden: {blind:?}"));
        }
    }
    out
}

/// Wählt höchstens `max` Abbruchpunkte (mindestens je Schreibstelle den ersten und letzten),
/// den Rest gleichmäßig verteilt.
fn select_points(trace: &Trace, max: usize) -> Vec<Point> {
    let mut chosen = BTreeSet::new();
    for (call, class) in &trace.sites {
        let mut of_site = trace
            .points
            .iter()
            .filter(|(c, f, _)| c == call && class_of(f) == *class);
        if let Some(first) = of_site.next() {
            chosen.insert(first.clone());
            if let Some(last) = of_site.next_back() {
                chosen.insert(last.clone());
            }
        }
    }
    let rest: Vec<&Point> = trace
        .points
        .iter()
        .filter(|p| !chosen.contains(*p))
        .collect();
    let room = max.saturating_sub(chosen.len()).min(rest.len());
    for i in 0..room {
        if let Some(p) = rest.get(i * rest.len() / room) {
            chosen.insert((*p).clone());
        }
    }
    chosen.into_iter().collect()
}

#[derive(Debug, Serialize)]
struct Trial {
    point: String,
    killed: bool,
    site: Option<String>,
    claimed_purged: bool,
    states: Vec<String>,
    canary_hits: Vec<(String, String, usize)>,
    control_present: bool,
    error: Option<String>,
}

#[derive(Debug, Serialize)]
struct Variant {
    engine: &'static str,
    encrypted: bool,
    documents: usize,
    bytes_before: u64,
    marks_before: BTreeSet<String>,
    marks_missing_before: BTreeSet<String>,
    delete_millis: f64,
    delete_write_bytes: u64,
    sites_total: usize,
    sites_hit: usize,
    points_total: usize,
    trials: Vec<Trial>,
}

fn split_hits(
    hits: BTreeMap<(String, String), usize>,
    marks: &[Mark],
) -> (Vec<(String, String, usize)>, bool) {
    let control: BTreeSet<&str> = marks
        .iter()
        .filter(|m| m.control)
        .map(|m| m.name.as_str())
        .collect();
    let mut canary = Vec::new();
    let mut control_found = false;
    for ((file, mark), n) in hits {
        if control.contains(mark.as_str()) {
            control_found = true;
        } else {
            canary.push((file, mark, n));
        }
    }
    (canary, control_found)
}

struct Runner {
    exe: PathBuf,
    out: PathBuf,
    count: usize,
    max_points: usize,
    marks: Vec<Mark>,
}

impl Runner {
    /// Fortsetzen, neu starten, durchsuchen; `claim` ist die Behauptung eines unterbrochenen
    /// oder vollständigen Löschlaufs.
    fn finish_trial(
        &self,
        case: &Case,
        engine: Engine,
        encrypted: bool,
        mut trial: Trial,
    ) -> Result<Trial, ContextraError> {
        let db = case.root.join("db");
        let args = phase_args("canary-recover", engine, &db, encrypted);
        match run_phase(case.command(&self.exe), &args) {
            Ok(claim) => {
                trial.claimed_purged |= claim.purged;
                trial.control_present = claim.control_present;
                trial.states.extend(claim.states);
            }
            Err(e) => match &mut trial.error {
                Some(prev) => prev.push_str(&format!("; recover: {e}")),
                None => trial.error = Some(e.to_string()),
            },
        }
        let (canary, control_found) = split_hits(scan(&case.root, &self.marks)?, &self.marks);
        trial.canary_hits = canary;
        if !encrypted {
            trial.control_present &= control_found;
        }
        Ok(trial)
    }

    fn variant(&self, engine: Engine, encrypted: bool) -> Result<Variant, ContextraError> {
        let label = format!(
            "{}-{}",
            engine.name(),
            if encrypted { "verschluesselt" } else { "klar" }
        );
        eprintln!("[kanarie] {label}: laden");
        let dir = self.out.join(&label);
        let base = dir.join("basis");
        if dir.exists() {
            std::fs::remove_dir_all(&dir)?;
        }
        std::fs::create_dir_all(&dir)?;
        load(engine, &base, encrypted, self.count)?;

        let before = scan(&base, &self.marks)?;
        let found: BTreeSet<String> = before.keys().map(|(_, m)| m.clone()).collect();
        let missing: BTreeSet<String> = self
            .marks
            .iter()
            .map(|m| m.name.clone())
            .filter(|n| !found.contains(n))
            .collect();
        eprintln!("[kanarie] {label}: vor dem Loeschen gefunden {found:?}, fehlt {missing:?}");

        // Voller Lauf unter strace ohne Injektion: liefert die Schreibstellen.
        let case = Case::fresh(&base, dir.join("fall"))?;
        let trace_file = dir.join("trace.txt");
        let mut strace = case.command(Path::new("strace"));
        strace
            .args(["-f", "-y", "-qq", "-s", "0", "-o"])
            .arg(&trace_file)
            .arg("-e")
            .arg(format!("trace={WRITE_CALLS}"))
            .arg(&self.exe);
        let args = phase_args("canary-delete", engine, &case.root.join("db"), encrypted);
        let claim = run_phase(strace, &args)?;
        let trace = read_trace(&trace_file, &case.root)?;
        if trace.points.is_empty() {
            return Err(internal("Kanarie: keine Schreibstelle im strace-Protokoll"));
        }
        let points = select_points(&trace, self.max_points);
        let points_total = trace.points.len();

        let mut trials = vec![self.finish_trial(
            &case,
            engine,
            encrypted,
            Trial {
                point: "ohne Abbruch".into(),
                killed: false,
                site: None,
                claimed_purged: claim.purged,
                states: claim.states.clone(),
                canary_hits: Vec::new(),
                control_present: false,
                error: None,
            },
        )?];
        let mut sites_hit = BTreeSet::new();
        eprintln!(
            "[kanarie] {label}: {} Abbruchpunkte aus {points_total}, {} Schreibstellen",
            points.len(),
            trace.sites.len()
        );
        for (call, file, n) in points {
            let case = Case::fresh(&base, dir.join("fall"))?;
            let kill_trace = dir.join("abbruch.txt");
            let mut strace = case.command(Path::new("strace"));
            strace
                .args(["-f", "-y", "-qq", "-s", "0", "-o"])
                .arg(&kill_trace)
                .arg("-e")
                .arg(format!("trace={WRITE_CALLS}"))
                .arg("-e")
                .arg(format!("inject={call}:signal=SIGKILL:when={n}"))
                // `-P` zählt nur Aufrufe auf diese Datei: jede Stelle ist gezielt erreichbar.
                .arg("-P")
                .arg(case.root.join(&file))
                .arg(&self.exe)
                .args(phase_args(
                    "canary-delete",
                    engine,
                    &case.root.join("db"),
                    encrypted,
                ));
            let out = strace.stderr(Stdio::piped()).output()?;
            let (killed, launch_error) = match killed_by_injection(out.status) {
                Ok(killed) => (killed, None),
                Err(e) => (
                    false,
                    Some(format!("{e}: {}", String::from_utf8_lossy(&out.stderr))),
                ),
            };
            // Die abgebrochene Stelle ist der letzte Aufruf der gewählten Art.
            let text = String::from_utf8_lossy(&std::fs::read(&kill_trace)?).into_owned();
            let root = case.root.to_string_lossy().into_owned();
            let site = text
                .lines()
                .rev()
                .filter(|l| l.contains(&format!("{call}(")))
                .find_map(|l| parse_call(l, &root))
                .map(|(_, c, f)| (c, class_of(&f)));
            if killed {
                if let Some(s) = &site {
                    sites_hit.insert(s.clone());
                }
            }
            // Vor dem Neustart meldet ein getöteter Prozess nichts.
            let claimed = !killed
                && launch_error.is_none()
                && serde_json::from_slice::<Claim>(&out.stdout)
                    .map_err(internal)?
                    .purged;
            trials.push(self.finish_trial(
                &case,
                engine,
                encrypted,
                Trial {
                    point: format!("{call} {file} #{n}"),
                    killed,
                    site: site.map(|(c, class)| format!("{c} {class}")),
                    claimed_purged: claimed,
                    states: Vec::new(),
                    canary_hits: Vec::new(),
                    control_present: false,
                    error: launch_error,
                },
            )?);
        }

        let bad = trials.iter().filter(|t| !t.canary_hits.is_empty()).count();
        eprintln!(
            "[kanarie] {label}: {} Faelle, {bad} mit Treffern",
            trials.len()
        );
        Ok(Variant {
            engine: engine.name(),
            encrypted,
            documents: self.count.saturating_mul(2),
            bytes_before: dir_bytes(&base)?,
            marks_before: found,
            marks_missing_before: missing,
            delete_millis: claim.millis,
            delete_write_bytes: claim.write_bytes,
            sites_total: trace.sites.len(),
            sites_hit: sites_hit.intersection(&trace.sites).count(),
            points_total,
            trials,
        })
    }
}

fn summary(v: &Variant, failed: &[String]) -> String {
    let killed = v.trials.iter().filter(|t| t.killed).count();
    let with_hits = v
        .trials
        .iter()
        .filter(|t| !t.canary_hits.is_empty())
        .count();
    let false_purged = v
        .trials
        .iter()
        .filter(|t| t.claimed_purged && !t.canary_hits.is_empty())
        .count();
    let never_purged = v.trials.iter().filter(|t| !t.claimed_purged).count();
    let errors = v.trials.iter().filter(|t| t.error.is_some()).count();
    let lost = v.trials.iter().filter(|t| !t.control_present).count();
    let verdict = match (failed.is_empty(), v.encrypted) {
        // Ohne Positivkontrolle für Chiffretext belegt ein verschlüsselter Lauf nur,
        // dass kein Klartext liegt (`B-1106`).
        (true, true) => "NUR_KLARTEXTFREIHEIT".to_string(),
        (true, false) => "BESTANDEN".to_string(),
        (false, _) => format!("FEHLGESCHLAGEN ({})", failed.join("; ")),
    };
    format!(
        "{} {}: faelle={} getoetet={killed} mit_treffern={with_hits} falsches_purged={false_purged} \
         nie_purged={never_purged} fehler={errors} kontrolle_fehlt={lost} stellen={}/{} \
         punkte={} bytes={} loeschen_ms={:.0} loeschen_bytes={} urteil={verdict}",
        v.engine,
        if v.encrypted { "verschluesselt" } else { "klar" },
        v.trials.len(),
        v.sites_hit,
        v.sites_total,
        v.points_total,
        v.bytes_before,
        v.delete_millis,
        v.delete_write_bytes,
    )
}

/// Einstieg für `storebench canary-…`.
///
/// `canary-run <Ausgabeordner> <Dokumente je Haelfte> <maximale Abbruchpunkte> [own|kv]`
///
/// # Fehler
/// Falsche Argumente, E/A-Fehler oder ein gescheiterter Unterprozess.
pub fn main(args: &[String]) -> Result<(), ContextraError> {
    let arg = |i: usize| {
        args.get(i)
            .map(String::as_str)
            .ok_or_else(|| ContextraError::InvalidInput("canary: Argument fehlt".into()))
    };
    let engine_of = |s: &str| match s {
        "own" => Ok(Engine::Own),
        "kv" => Ok(Engine::Kv),
        other => Err(ContextraError::InvalidInput(
            format!("canary: unbekannte Engine {other}").into(),
        )),
    };
    let cmd = arg(0)?;
    if cmd == "canary-run" {
        let out = PathBuf::from(arg(1)?);
        std::fs::create_dir_all(&out)?;
        let runner = Runner {
            exe: std::env::current_exe()?,
            out: out.canonicalize()?,
            count: arg(2)?.parse().map_err(internal)?,
            max_points: arg(3)?.parse().map_err(internal)?,
            marks: marks()?,
        };
        let engines = match args.get(4) {
            Some(e) => vec![engine_of(e)?],
            None => vec![Engine::Kv, Engine::Own],
        };
        let required: BTreeSet<String> = runner
            .marks
            .iter()
            .filter(|m| !m.control && !m.name.ends_with("-term"))
            .map(|m| m.name.clone())
            .collect();
        let mut lines = Vec::new();
        let mut red = 0usize;
        for engine in engines {
            for encrypted in [false, true] {
                let path = runner
                    .out
                    .join(format!("{}-{encrypted}.json", engine.name()));
                // Sonst gälte nach einem Abbruch das Ergebnis des Vorlaufs.
                match std::fs::remove_file(&path) {
                    Ok(()) => {}
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                    Err(e) => return Err(e.into()),
                }
                match runner.variant(engine, encrypted) {
                    Ok(v) => {
                        let json = serde_json::to_string_pretty(&v).map_err(internal)?;
                        std::fs::write(&path, json)?;
                        let failed = failures(&v, &required);
                        red += usize::from(!failed.is_empty());
                        lines.push(summary(&v, &failed));
                    }
                    Err(e) => {
                        red += 1;
                        lines.push(format!(
                            "{} verschluesselt={encrypted}: ABGEBROCHEN {e}",
                            engine.name()
                        ));
                    }
                }
                eprintln!("[kanarie] {}", lines.last().map_or("", String::as_str));
            }
        }
        println!("{}", lines.join("\n"));
        if red > 0 {
            return Err(internal(format!(
                "Kanarie: {red} Variante(n) nicht bestanden"
            )));
        }
        return Ok(());
    }
    let engine = engine_of(arg(1)?)?;
    let dir = PathBuf::from(arg(2)?);
    let encrypted = arg(3)? == "true";
    let claim = match cmd {
        "canary-delete" => delete(engine, &dir, encrypted)?,
        "canary-recover" => recover(engine, &dir, encrypted)?,
        other => {
            return Err(ContextraError::InvalidInput(
                format!("canary: unbekanntes Kommando {other}").into(),
            ))
        }
    };
    println!("{}", serde_json::to_string(&claim).map_err(internal)?);
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn trial(killed: bool) -> Trial {
        Trial {
            point: "write db #1".into(),
            killed,
            site: None,
            claimed_purged: false,
            states: Vec::new(),
            canary_hits: Vec::new(),
            control_present: true,
            error: None,
        }
    }

    fn variant(encrypted: bool, found: &[&str], trials: Vec<Trial>) -> Variant {
        Variant {
            engine: "own",
            encrypted,
            documents: 2,
            bytes_before: 1,
            marks_before: found.iter().map(ToString::to_string).collect(),
            marks_missing_before: BTreeSet::new(),
            delete_millis: 0.0,
            delete_write_bytes: 0,
            sites_total: 1,
            sites_hit: 1,
            points_total: 1,
            trials,
        }
    }

    #[test]
    fn nur_sigkill_zaehlt_als_abbruch() {
        // Wartestatus: Signal in den unteren Bits, Exit-Code ab Bit 8.
        assert_eq!(killed_by_injection(ExitStatus::from_raw(0)), Ok(false));
        assert_eq!(killed_by_injection(ExitStatus::from_raw(9)), Ok(true));
        assert_eq!(
            killed_by_injection(ExitStatus::from_raw(137 << 8)),
            Ok(true)
        );
        assert!(killed_by_injection(ExitStatus::from_raw(1 << 8)).is_err());
        assert!(killed_by_injection(ExitStatus::from_raw(127 << 8)).is_err());
    }

    #[test]
    fn blinde_oder_leere_laeufe_sind_nicht_bestanden() {
        let required = BTreeSet::from(["neu-text".to_string()]);
        let ok = variant(false, &["neu-text"], vec![trial(true)]);
        assert!(failures(&ok, &required).is_empty());
        // Die Bytesuche sah die Marke schon vor dem Löschen nicht.
        let blind = variant(false, &[], vec![trial(true)]);
        assert_eq!(failures(&blind, &required).len(), 1);
        // Verschlüsselt ist genau das erwartet; das Urteil bleibt eingeschränkt.
        let sealed = variant(true, &[], vec![trial(true)]);
        assert!(failures(&sealed, &required).is_empty());
        assert!(summary(&sealed, &[]).ends_with("urteil=NUR_KLARTEXTFREIHEIT"));
        let no_kill = variant(false, &["neu-text"], vec![trial(false)]);
        assert_eq!(failures(&no_kill, &required), ["kein einziger Abbruch"]);
        let mut leak = trial(true);
        leak.canary_hits.push(("wal".into(), "neu-text".into(), 1));
        let leak = variant(false, &["neu-text"], vec![leak]);
        assert_eq!(failures(&leak, &required), ["1 Faelle mit Treffern"]);
    }

    /// Kontrollprobe und Löschung des KV-Zuschnitts: erst gefunden, danach nur die Kontrolle.
    #[test]
    fn kv_loeschung_entfernt_alle_fassungen() {
        let dir = tempfile::tempdir().unwrap();
        let marks = marks().unwrap();
        load(Engine::Kv, dir.path(), false, 50).unwrap();
        let (before, control) = split_hits(scan(dir.path(), &marks).unwrap(), &marks);
        assert!(!before.is_empty() && control);
        delete(Engine::Kv, dir.path(), false).unwrap();
        let (after, control) = split_hits(scan(dir.path(), &marks).unwrap(), &marks);
        assert!(after.is_empty(), "{after:?}");
        assert!(control);
    }
}
