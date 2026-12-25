//! # Canary-Prüfer für `T-DEL-1` (`canary`)
//!
//! Eindeutige Nadeln und ein byteweiser Scan eines Verzeichnisbaums. Der Scan ist
//! **fail-closed**: nicht lesbare Pfade sind ein Fehler, nie „0 Treffer“.
//!
//! Ein Scan ohne Treffer beweist nur dann etwas, wenn derselbe Scan *vor* dem Löschen
//! Treffer liefert (Negativkontrolle, Spezifikation 13 §7).

use crate::crash_vfs::XorShift;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

/// Länge der Wertnadel in Bytes.
pub const VALUE_NEEDLE_LEN: usize = 48;

/// Nadeln eines Canary-Dokuments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Canary {
    /// 48 eindeutige Bytes (druckbares ASCII, auch als Text-/Term-Inhalt verwendbar).
    pub value_needle: Vec<u8>,
    /// Eindeutiger Dokumentschlüssel.
    pub key_needle: Vec<u8>,
    /// `DocId` als LE, BE, Dezimal und Hex.
    pub doc_id_needles: Vec<Vec<u8>>,
}

impl Canary {
    /// Deterministisch aus `seed`; `doc_id` ist die vom System vergebene ID.
    ///
    /// Kleine `doc_id`s ergeben kurze Dezimalnadeln mit zufälligen Treffern; Tests
    /// sollten große IDs verwenden.
    pub fn from_seed(seed: u64, doc_id: u64) -> Self {
        const ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
        let mut rng = XorShift::new(seed);
        let mut token = |prefix: &str, len: usize| {
            let mut out = prefix.as_bytes().to_vec();
            while out.len() < len {
                let i = usize::try_from(rng.below(ALPHABET.len() as u64)).unwrap_or(0);
                out.push(ALPHABET.get(i).copied().unwrap_or(b'x'));
            }
            out
        };
        Self {
            value_needle: token("CNRY", VALUE_NEEDLE_LEN),
            key_needle: token("cnry-key-", 32),
            doc_id_needles: vec![
                doc_id.to_le_bytes().to_vec(),
                doc_id.to_be_bytes().to_vec(),
                doc_id.to_string().into_bytes(),
                format!("{doc_id:016x}").into_bytes(),
            ],
        }
    }
}

/// Optionen des Scans.
#[derive(Debug, Clone, Default)]
pub struct ScanOpts {
    /// Dokumentiert die Absicht; dateigestützte Mappings sind Dateiinhalt und werden
    /// ohnehin gelesen. Anonymer Speicher (Heap, Swap) wird **nie** durchsucht.
    pub include_mmap_regions: bool,
    /// Ausgenommene Pfade samt Unterbaum.
    pub exclude: Vec<PathBuf>,
}

/// Dateiarten, die der Canary-Scan fuer Loesch-Nachweise unterscheidet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FileKind {
    Wal,
    SealedWal,
    Sst,
    Manifest,
    Journal,
    Quarantine,
    PendingDelete,
    Temp,
    Other,
}

/// Klassifiziert einen Pfad relativ zum Datenverzeichnis.
pub fn classify(relative: &Path) -> FileKind {
    let components: Vec<_> = relative.components().collect();
    if components
        .first()
        .is_some_and(|component| component.as_os_str() == std::ffi::OsStr::new("quarantine"))
    {
        return FileKind::Quarantine;
    }

    let name = relative
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    // `.MANIFEST.*.tmp` ist die noch nicht umbenannte nächste Fassung.
    if name == "MANIFEST" || name.starts_with("MANIFEST.") || name.starts_with(".MANIFEST.") {
        return FileKind::Manifest;
    }
    if name.ends_with(".sst") || name.contains(".sst.") {
        return FileKind::Sst;
    }
    if name.contains(".wal.sealed.") || name.ends_with(".wal.sealed") {
        return FileKind::SealedWal;
    }
    if name.ends_with(".wal") || name.starts_with("wal") || name.contains(".wal.") {
        return FileKind::Wal;
    }
    if name == "pending-delete.list" || name.starts_with("pending-delete") {
        return FileKind::PendingDelete;
    }
    if name.contains("journal") {
        return FileKind::Journal;
    }
    if name.ends_with(".tmp") || name.contains(".tmp.") || name.starts_with(".tmp") {
        return FileKind::Temp;
    }
    FileKind::Other
}

/// Fundstelle.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Hit {
    /// Datei (bei Namenstreffern der Pfad selbst).
    pub path: PathBuf,
    /// Byteposition im Inhalt; `None` = Treffer im Dateinamen oder Linkziel.
    pub offset: Option<u64>,
    /// Index in `needles`.
    pub needle: usize,
    /// Klassifikation des Fundorts anhand des relativen Dateipfads.
    pub kind: FileKind,
}

const CHUNK: usize = 64 * 1024;

fn positions<'a>(hay: &'a [u8], needle: &'a [u8]) -> impl Iterator<Item = usize> + 'a {
    hay.windows(needle.len())
        .enumerate()
        .filter(move |(_, w)| *w == needle)
        .map(|(i, _)| i)
}

fn scan_name(path: &Path, name: &[u8], needles: &[&[u8]], hits: &mut Vec<Hit>) {
    for (i, needle) in needles.iter().enumerate() {
        if positions(name, needle).next().is_some() {
            hits.push(Hit {
                path: path.to_path_buf(),
                offset: None,
                needle: i,
                kind: FileKind::Other,
            });
        }
    }
}

fn scan_file(path: &Path, needles: &[&[u8]], hits: &mut Vec<Hit>) -> io::Result<()> {
    let overlap = needles.iter().map(|n| n.len()).max().unwrap_or(1) - 1;
    let mut file = fs::File::open(path)?;
    let mut buf: Vec<u8> = Vec::with_capacity(CHUNK + overlap);
    let mut base = 0u64;
    loop {
        let carried = buf.len();
        let n = (&mut file).take(CHUNK as u64).read_to_end(&mut buf)?;
        if n == 0 {
            return Ok(());
        }
        for (i, needle) in needles.iter().enumerate() {
            for pos in positions(&buf, needle) {
                // Treffer vollständig im Übertrag wurden schon gemeldet.
                if pos + needle.len() > carried {
                    hits.push(Hit {
                        path: path.to_path_buf(),
                        offset: Some(base + pos as u64),
                        needle: i,
                        kind: FileKind::Other,
                    });
                }
            }
        }
        let drop = buf.len().saturating_sub(overlap);
        buf.drain(..drop);
        base += drop as u64;
    }
}

/// Wie [`std::fs::read`], öffnet aber leere Dateien nicht zum Lesen: Windows sperrt die (leeren)
/// Sperrdateien einer offenen Datenbank verbindlich.
///
/// # Errors
/// Fehlende oder nicht lesbare Datei.
pub fn read_file(path: &Path) -> io::Result<Vec<u8>> {
    if fs::metadata(path)?.len() == 0 {
        return Ok(Vec::new());
    }
    fs::read(path)
}

/// Durchsucht `root` rekursiv (Inhalte, Namen, Linkziele). Symlinks werden nicht verfolgt.
///
/// # Errors
/// Fehlende Wurzel, nicht lesbare Einträge, Spezialdateien, leere Nadelliste oder
/// leere Nadel.
pub fn scan_tree(root: &Path, needles: &[&[u8]], opts: ScanOpts) -> io::Result<Vec<Hit>> {
    if needles.is_empty() || needles.iter().any(|n| n.is_empty()) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "needles must be non-empty",
        ));
    }
    let mut hits = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(path) = stack.pop() {
        if opts.exclude.iter().any(|e| path.starts_with(e)) {
            continue;
        }
        let meta = fs::symlink_metadata(&path)?;
        if let Ok(rel) = path.strip_prefix(root) {
            if let Some(name) = rel.file_name() {
                scan_name(&path, name.as_encoded_bytes(), needles, &mut hits);
            }
        }
        if meta.is_dir() {
            for entry in fs::read_dir(&path)? {
                stack.push(entry?.path());
            }
        } else if meta.is_file() {
            // Leere Dateien haben keine Bytes; die leeren Sperrdateien sind unter Windows
            // verbindlich gesperrt (`B-769`).
            if meta.len() > 0 {
                scan_file(&path, needles, &mut hits)?;
            }
        } else if meta.file_type().is_symlink() {
            let target = fs::read_link(&path)?;
            scan_name(
                &path,
                target.as_os_str().as_encoded_bytes(),
                needles,
                &mut hits,
            );
        } else {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                format!("cannot scan special file {}", path.display()),
            ));
        }
    }
    for hit in &mut hits {
        if let Ok(relative) = hit.path.strip_prefix(root) {
            hit.kind = classify(relative);
        }
    }
    hits.sort();
    Ok(hits)
}

/// Scannt einen Canary sowohl in seiner Rohform als auch in JSON-escaped UTF-8-Darstellung.
///
/// Binäre Nadeln werden unverändert gesucht; ihre JSON-Variante wird nur ergänzt, wenn
/// die Bytes gültiges UTF-8 sind.
pub fn canary_scan(root: &Path, canary: &Canary) -> io::Result<Vec<Hit>> {
    let mut needles = vec![canary.value_needle.as_slice(), canary.key_needle.as_slice()];
    needles.extend(canary.doc_id_needles.iter().map(Vec::as_slice));

    let originals = needles.clone();
    let escaped: Vec<Vec<u8>> = originals
        .iter()
        .filter_map(|needle| json_escape_contents(needle))
        .filter(|encoded| !originals.contains(&encoded.as_slice()))
        .collect();
    needles.extend(escaped.iter().map(Vec::as_slice));
    scan_tree(root, &needles, ScanOpts::default())
}

#[expect(
    clippy::disallowed_methods,
    reason = "D-93/none-is-meaning: Nicht-UTF-8 heißt kein JSON-Inhalt, der Kanarienvogel greift dann nicht"
)]
fn json_escape_contents(bytes: &[u8]) -> Option<Vec<u8>> {
    let text = std::str::from_utf8(bytes).ok()?;
    let mut escaped = Vec::with_capacity(bytes.len());
    for character in text.chars() {
        match character {
            '"' => escaped.extend_from_slice(br#"\""#),
            '\\' => escaped.extend_from_slice(br"\\"),
            '\u{08}' => escaped.extend_from_slice(br"\b"),
            '\u{0c}' => escaped.extend_from_slice(br"\f"),
            '\n' => escaped.extend_from_slice(br"\n"),
            '\r' => escaped.extend_from_slice(br"\r"),
            '\t' => escaped.extend_from_slice(br"\t"),
            c if c <= '\u{1f}' => {
                let code = c as u32;
                escaped.extend_from_slice(format!("\\u{code:04x}").as_bytes());
            }
            c => {
                let mut encoded = [0; 4];
                escaped.extend_from_slice(c.encode_utf8(&mut encoded).as_bytes());
            }
        }
    }
    Some(escaped)
}
