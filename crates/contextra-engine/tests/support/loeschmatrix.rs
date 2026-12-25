//! Nachweis-Harness der Löschkette auf Engine-Ebene (`AP1`, `L-1` bis `L-3`).
//!
//! Aufbau: eine Quelle mit Kanarien je Schicht, ein Nachbar, eine Ableitung. Der Scanner liest
//! jede Datei des Datenverzeichnisses über dieselbe `Vfs` wie der Store und entschlüsselt WAL,
//! SSTables und CSG2-Textsegmente selbst. Im Klartextspeicher durchsucht er außerdem jede Datei
//! roh; verschlüsselt belegt eine rohe Bytesuche nichts und zählt deshalb nicht. Versiegelte
//! Werte (`D-229`) öffnet er mit dem Dokument-DEK, solange dieser existiert.
#![allow(clippy::indexing_slicing)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use contextra_crypto::{
    KeyContext, KeyKind, KeyManager, RecordContext, RecordHeader, SecretString, SubjectKeyStore,
};
use contextra_engine::relations::ChunkRelations;
use contextra_engine::{
    CollectionHandle, DerivedPolicy, DocumentWrite, Engine, EngineConfig, EraseOptions, EraseStage,
    ErasureEvidence, ExpectedVersion, IngestChunk,
};
use contextra_ports::{Vfs, VfsOpenOptions, WalOp};
use contextra_store::csg2::{decode_csg2_text, Csg2Reader};
use contextra_store::record::{
    decode_sealed_value, ManifestSource, MetadataScalar, RecordFlags, SealedDocumentManifest,
    SEALED_MANIFEST_VERSION, SEALED_VALUE_VERSION,
};
use contextra_store::sstable::{BlockCache, SstableReader};
use contextra_store::wal::mfw5::{encode_batch_payload, scan_segment_readonly};
use contextra_store::{LsmConfig, StoreEnv, StoreIo};
use contextra_testkit::crash_vfs::CrashVfs;
use contextra_types::{AwaitLevel, DeploymentProfile, TenantId};

use super::support::{key, name};

pub const DIM: u32 = 8;
const PASSPHRASE: &str = "streng-geheim-passphrase-der-loeschmatrix";

pub const QUELLE: &str = "zzkschluesselquelle";
pub const ABLEITUNG: &str = "zzkschluesselableitung";
pub const NACHBAR: &str = "nachbar-bleibt";

const TEXT: &str = "zzktextkanarie";
const TERM: &str = "zzkwortqvhxr";
const META: &str = "zzkmetawert";
const URI: &str = "mem://zzkurikanarie";
const SECTION: &str = "zzkabschnittkanarie";
const DERIVED_TEXT: &str = "zzkableitungstext";

/// Vektor der Quelle: lauter verschiedene Bytes, damit ein Rest byteweise erkennbar ist.
const VEKTOR: [f32; DIM as usize] = [
    0.618_034, 0.754_877, 0.569_840, 0.447_214, 0.362_105, 0.834_992, 0.271_828, 0.914_159,
];

/// Eine Kanarie je Schicht: Name der Schicht und gesuchte Bytes (klein geschrieben).
pub fn kanarien() -> Vec<(&'static str, Vec<u8>)> {
    let hex = |b: &[u8]| {
        b.iter()
            .map(|x| format!("{x:02x}"))
            .collect::<String>()
            .into_bytes()
    };
    let vektor: Vec<u8> = VEKTOR.iter().flat_map(|v| v.to_le_bytes()).collect();
    let digest = blake3::hash(QUELLE.as_bytes());
    let mut out = vec![
        ("text", TEXT.as_bytes().to_vec()),
        ("term", TERM.as_bytes().to_vec()),
        ("metadaten", META.as_bytes().to_vec()),
        ("uri", URI.as_bytes().to_vec()),
        ("abschnitt", SECTION.as_bytes().to_vec()),
        ("vektor", vektor),
        ("ableitung", DERIVED_TEXT.as_bytes().to_vec()),
        ("schluessel", QUELLE.as_bytes().to_vec()),
        ("schluessel-hex", hex(QUELLE.as_bytes())),
        ("schluessel-ableitung", ABLEITUNG.as_bytes().to_vec()),
        // Nur als Rest verboten, nie vorhanden: ungeschlüsselte Hashes (`SPEC §9.2.1`).
        ("hash", digest.as_bytes().to_vec()),
        ("hash-hex", digest.to_hex().as_bytes().to_vec()),
    ];
    for (_, needle) in &mut out {
        needle.make_ascii_lowercase();
    }
    out
}

/// Kanarien, die nur als Rest verboten sind (Hashes, Hex-Form) und vor dem Löschen nicht
/// vorkommen müssen; sie haben deshalb keine Positivkontrolle.
const OHNE_POSITIVKONTROLLE: [&str; 3] = ["hash", "hash-hex", "schluessel-hex"];

/// Wo ein Lauf stattfindet: echtes Dateisystem oder `CrashVfs`, Klartext oder verschlüsselt.
#[derive(Clone)]
pub struct Umgebung {
    pub dir: PathBuf,
    pub vfs: Option<CrashVfs>,
    pub verschluesselt: bool,
}

impl Umgebung {
    fn io(&self) -> StoreIo {
        match &self.vfs {
            Some(v) => StoreIo::new(Arc::new(v.clone())),
            None => StoreEnv::system().io.clone(),
        }
    }

    pub fn config(&self) -> EngineConfig {
        EngineConfig::new(LsmConfig {
            path: self.dir.clone(),
            env: match &self.vfs {
                Some(v) => StoreEnv::with_io(StoreIo::new(Arc::new(v.clone()))),
                None => StoreEnv::system(),
            },
            encryption_passphrase: self
                .verschluesselt
                .then(|| Arc::new(SecretString::new(PASSPHRASE.to_string()))),
            // Billige Schlüsselableitung; die Kosten sind hier nicht Prüfgegenstand.
            profile: Some(DeploymentProfile::Micro),
            ..LsmConfig::default()
        })
    }

    pub async fn anlegen(&self) -> (Engine, CollectionHandle) {
        let engine = Engine::open(self.config()).await.unwrap();
        let col = engine
            .create_collection(TenantId::SYSTEM, name(), DIM, b"fp-v1")
            .await
            .unwrap();
        (engine, col)
    }

    pub async fn oeffnen(&self, ctx: &str) -> (Engine, CollectionHandle) {
        let engine = Engine::open(self.config())
            .await
            .unwrap_or_else(|e| panic!("{ctx}: Öffnen fehlgeschlagen: {e}"));
        let col = engine
            .collection(TenantId::SYSTEM, &name())
            .await
            .unwrap_or_else(|e| panic!("{ctx}: Collection fehlt: {e}"));
        (engine, col)
    }
}

fn chunk(text: String, vector: Vec<f32>, section: &str, meta: Option<&str>) -> IngestChunk {
    IngestChunk {
        chunk_index: 0,
        section_id: section.to_string(),
        text,
        vector: Some(vector),
        metadata: meta
            .map(|m| ("akte".to_string(), MetadataScalar::Str(m.to_string())))
            .into_iter()
            .collect::<BTreeMap<_, _>>(),
        flags: RecordFlags::new(false, 0),
    }
}

fn dokument(doc: &str, uri: &str, chunk: IngestChunk) -> DocumentWrite {
    DocumentWrite {
        collection: name(),
        doc_key: key(doc),
        chunks: vec![chunk],
        source: ManifestSource {
            uri: uri.to_string(),
            mime: "text/plain".to_string(),
            pages: 1,
        },
        acl_labels: Default::default(),
        expected_version: ExpectedVersion::Any,
        embedding_fingerprint: b"fp-v1".to_vec(),
        ingested_at_ms: 1_700_000_000_000,
    }
}

/// Quelle (in SSTable und WAL), Ableitung und Nachbar.
pub async fn befuellen(engine: &Engine, col: &CollectionHandle) {
    let quelle = |fassung: &str| {
        dokument(
            QUELLE,
            URI,
            chunk(
                format!("{TEXT} und {TERM} {fassung}"),
                VEKTOR.to_vec(),
                SECTION,
                Some(META),
            ),
        )
    };
    col.upsert(dokument(
        NACHBAR,
        "mem://nachbar",
        chunk(
            "nachbar bleibt sichtbar".to_string(),
            vec![0.5; DIM as usize],
            "s",
            None,
        ),
    ))
    .await
    .unwrap();
    col.upsert(quelle("alt")).await.unwrap();
    let mut abgeleitet = chunk(
        DERIVED_TEXT.to_string(),
        vec![0.25; DIM as usize],
        "s",
        None,
    );
    ChunkRelations {
        derived_from: vec![key(QUELLE)],
        ..ChunkRelations::default()
    }
    .attach(&mut abgeleitet)
    .unwrap();
    col.upsert(dokument(ABLEITUNG, "mem://ableitung", abgeleitet))
        .await
        .unwrap();
    contextra_ports::StorageEngine::flush(&**engine.storage())
        .await
        .unwrap();
    // Zweite Fassung nach dem Flush: Die Quelle liegt auch im WAL und als Altfassung vor.
    col.upsert(quelle("neu")).await.unwrap();
}

/// Löscht die Quelle samt Ableitung bis `Purged`.
pub async fn loeschen(col: &CollectionHandle) -> contextra_types::Result<()> {
    let options = EraseOptions {
        derived: DerivedPolicy::Cascade,
        ..EraseOptions::default()
    };
    let items = col
        .erase_batch_with_options(vec![key(QUELLE)], AwaitLevel::Purged, &options)
        .await?;
    for item in items {
        let outcome = item.outcome?;
        assert_eq!(outcome.stage, EraseStage::Purged, "{outcome:?}");
    }
    Ok(())
}

/// Befund des Scanners.
#[derive(Debug, Default)]
pub struct Befund {
    /// `(Kanarie, Schicht, Datei)`.
    pub treffer: BTreeSet<(&'static str, &'static str, String)>,
    /// Dateien, die der entschlüsselnde Scanner nicht lesen konnte.
    pub ungelesen: BTreeSet<String>,
    pub dateien: usize,
}

impl Befund {
    pub fn schichten(&self, kanarie: &str) -> BTreeSet<&'static str> {
        self.treffer
            .iter()
            .filter(|t| t.0 == kanarie)
            .map(|t| t.1)
            .collect()
    }

    fn suche(&mut self, schicht: &'static str, datei: &str, bytes: &[u8]) {
        // Vorbelegte Dateien enden in Megabytes aus Nullen; ohne sie zu durchsuchen bleibt
        // die Abbruchmatrix bezahlbar. Der Nachlauf deckt Nadeln ab, die auf Nullen enden.
        let ende = bytes
            .iter()
            .rposition(|b| *b != 0)
            .map_or(0, |i| (i + 64).min(bytes.len()));
        let bytes = bytes[..ende].to_ascii_lowercase();
        for (label, needle) in kanarien() {
            if bytes.windows(needle.len()).any(|w| w == needle) {
                self.treffer.insert((label, schicht, datei.to_string()));
            }
        }
    }
}

fn dateien(vfs: &dyn Vfs, root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut offen = vec![root.to_path_buf()];
    while let Some(dir) = offen.pop() {
        for name in vfs.list_dir(&dir).unwrap() {
            let p = dir.join(name);
            if vfs.list_dir(&p).is_ok() {
                offen.push(p);
            } else {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

fn lesen(vfs: &dyn Vfs, path: &Path) -> Option<Vec<u8>> {
    let Ok(file) = vfs.open(path, &VfsOpenOptions::read_only()) else {
        return None;
    };
    let Ok(Ok(len)) = file.len().map(usize::try_from) else {
        return None;
    };
    let mut buf = vec![0u8; len];
    let mut gelesen = 0;
    while gelesen < buf.len() {
        match file.read_at(&mut buf[gelesen..], gelesen as u64) {
            Ok(n) if n > 0 => gelesen += n,
            _ => return None,
        }
    }
    Some(buf)
}

/// Schlüsselregistratur (`keys.hdr` v2), zum Entschlüsseln beim Durchsuchen.
fn registratur(vfs: &Arc<dyn Vfs>, dir: &Path) -> SubjectKeyStore {
    // Kennung und Schlüssel-Epoche stehen im Kopf des `MANIFEST` v3 ab Byte 32 und 112.
    let manifest = lesen(vfs.as_ref(), &dir.join("MANIFEST")).unwrap();
    SubjectKeyStore::open(
        Arc::clone(vfs),
        dir,
        KeyContext {
            store_id: manifest[32..48].try_into().unwrap(),
            boot_epoch: 0,
            profile: DeploymentProfile::Standard,
        },
        &SecretString::new(PASSPHRASE.to_string()),
        u64::from_le_bytes(manifest[112..120].try_into().unwrap()),
    )
    .unwrap()
}

/// Klartext eines versiegelten Werts oder Manifests; `None`, wenn `wert` nicht versiegelt ist
/// oder sein DEK nicht (mehr) öffnet. Art und Collection stehen nicht im Umschlag: probieren.
fn oeffnen_versiegelt(registratur: &SubjectKeyStore, wert: &[u8]) -> Option<Vec<u8>> {
    let manifest;
    let umschlag = match wert.first().copied()? {
        SEALED_VALUE_VERSION => match decode_sealed_value(wert) {
            Ok(umschlag) => umschlag,
            Err(_) => return None,
        },
        SEALED_MANIFEST_VERSION => {
            let Ok(dekodiert) = SealedDocumentManifest::decode(wert) else {
                return None;
            };
            manifest = dekodiert;
            manifest.sealed_source.as_slice()
        }
        _ => return None,
    };
    let Ok(kopf) = RecordHeader::parse(umschlag) else {
        return None;
    };
    let dek_id = kopf.dek_id;
    let subject_id_hash = registratur.id_of(KeyKind::Document, dek_id)?;
    for col in 1u32..=4 {
        let mut logical_key = TenantId::SYSTEM.as_u64().to_le_bytes().to_vec();
        logical_key.extend_from_slice(&col.to_le_bytes());
        for record_kind in 1u8..=3 {
            let ctx = RecordContext {
                subject_id_hash,
                record_kind,
                logical_key: &logical_key,
            };
            let klartext = registratur.with_cipher(dek_id, |c| c.open(&ctx, umschlag));
            if let Ok(klartext) = klartext {
                return Some(klartext);
            }
        }
    }
    None
}

/// Durchsucht den Stand auf der Platte. Verschlüsselt zählt nur entschlüsselter Inhalt; die
/// rohen Bytes werden trotzdem durchsucht, ein Treffer darin wäre Klartext am Schlüssel vorbei.
pub async fn scannen(env: &Umgebung) -> Befund {
    let io = env.io();
    let vfs = Arc::clone(io.vfs());
    let deks = env.verschluesselt.then(|| registratur(&vfs, &env.dir));
    let km: Option<Arc<KeyManager>> = deks
        .as_ref()
        .map(|r| Arc::new(r.store_key_manager().unwrap()));
    let mut befund = Befund::default();
    // `checkpoint.anchor_tag` im Kopf des `MANIFEST` v3.
    let anker: [u8; 16] = lesen(vfs.as_ref(), &env.dir.join("MANIFEST"))
        .map_or([0; 16], |m| m[96..112].try_into().unwrap());
    let mut kette = anker;
    for path in dateien(vfs.as_ref(), &env.dir) {
        let rel = path
            .strip_prefix(&env.dir)
            .unwrap_or(&path)
            .display()
            .to_string();
        let Some(bytes) = lesen(vfs.as_ref(), &path) else {
            befund.ungelesen.insert(rel);
            continue;
        };
        befund.dateien += 1;
        befund.suche("roh", &rel, &bytes);
        if bytes.starts_with(b"CSG2") {
            let bytes = bytes::Bytes::from(bytes);
            // Alle Segmentarten: Nutzlast entschlüsseln; Textsegmente zusätzlich dekodieren.
            match Csg2Reader::open(bytes.clone(), rel.as_str())
                .and_then(|r| r.read_all_payload(km.as_deref()))
            {
                Ok(payload) => befund.suche("segment", &rel, &payload),
                Err(e) => {
                    befund.ungelesen.insert(format!("{rel}: {e}"));
                }
            }
            if let Ok((_, _, postings)) = decode_csg2_text(bytes, &rel, km.as_deref()) {
                for (term, _) in postings {
                    befund.suche("textsegment", &rel, term.as_bytes());
                }
            }
        } else if rel.ends_with(".wal") {
            // Verschlüsselte Frames sind über Segmentgrenzen verkettet: Vorgänger, Anker aus
            // dem `MANIFEST` oder Anfang.
            let mut ergebnis = Err(String::new());
            for anfang in [kette, anker, [0; 16]] {
                let mut klartext = Vec::new();
                match scan_segment_readonly(&io, &path, km.as_ref(), anfang, |batch| {
                    klartext.extend(encode_batch_payload(batch)?);
                    for op in &batch.ops {
                        let wert: &[u8] = match op {
                            WalOp::PutRecord { record_bytes, .. } => record_bytes,
                            WalOp::PutSealedVector { sealed_bytes, .. } => sealed_bytes,
                            WalOp::PutManifest { manifest_bytes, .. } => manifest_bytes,
                            _ => continue,
                        };
                        if let Some(offen) = deks.as_ref().and_then(|r| oeffnen_versiegelt(r, wert))
                        {
                            klartext.extend(offen);
                        }
                    }
                    Ok(true)
                }) {
                    Ok(ende) => {
                        ergebnis = Ok((ende, klartext));
                        break;
                    }
                    Err(e) => ergebnis = Err(e.to_string()),
                }
            }
            match ergebnis {
                Ok((ende, klartext)) => {
                    kette = ende;
                    befund.suche("wal", &rel, &klartext);
                }
                Err(e) => {
                    befund.ungelesen.insert(format!("{rel}: {e}"));
                }
            }
        } else if rel.ends_with(".sst") {
            let cache = Arc::new(BlockCache::new(1 << 20));
            let eintraege = match SstableReader::open_with_vfs(
                &path,
                cache,
                km.clone(),
                Arc::clone(&vfs),
            )
            .await
            {
                Ok(reader) => reader.iter().await,
                Err(e) => Err(e),
            };
            match eintraege {
                Ok(eintraege) => {
                    for (k, v, _) in eintraege {
                        befund.suche("sstable", &rel, &k);
                        befund.suche("sstable", &rel, &v);
                        if let Some(offen) = deks.as_ref().and_then(|r| oeffnen_versiegelt(r, &v)) {
                            befund.suche("sstable", &rel, &offen);
                        }
                    }
                }
                Err(e) => {
                    befund.ungelesen.insert(format!("{rel}: {e}"));
                }
            }
        }
    }
    befund
}

/// Entschlüsselte logische Sicht: alle Schlüssel und Werte des geöffneten Stores, darunter
/// Katalog, Löschbelege und Absichten.
pub async fn logische_sicht(engine: &Engine, env: &Umgebung) -> Befund {
    let deks = env
        .verschluesselt
        .then(|| registratur(env.io().vfs(), &env.dir));
    let mut befund = Befund::default();
    let mut cursor: Option<Vec<u8>> = None;
    loop {
        let (seite, weiter) = contextra_ports::StorageEngine::scan_prefix_bounded(
            &**engine.storage(),
            b"",
            256,
            cursor.as_deref(),
        )
        .await
        .unwrap();
        for (k, v) in &seite {
            befund.suche("logisch", "kv", k);
            befund.suche("logisch", "kv", v);
            if let Some(offen) = deks.as_ref().and_then(|r| oeffnen_versiegelt(r, v)) {
                befund.suche("logisch", "kv", &offen);
            }
        }
        match weiter {
            Some(w) => cursor = Some(w.to_vec()),
            None => return befund,
        }
    }
}

/// Positivkontrolle: Jede Kanarie ist vor dem Löschen auffindbar, und zwar entschlüsselt.
pub fn pruefe_positivkontrolle(befund: &Befund, env: &Umgebung) {
    assert!(befund.ungelesen.is_empty(), "{:?}", befund.ungelesen);
    for (label, _) in kanarien() {
        let schichten = befund.schichten(label);
        if OHNE_POSITIVKONTROLLE.contains(&label) {
            continue;
        }
        let entschluesselt = schichten.iter().any(|s| *s != "roh");
        assert!(
            entschluesselt,
            "Positivkontrolle {label}: nicht gefunden (verschlüsselt: {})",
            env.verschluesselt
        );
    }
    for (label, schicht) in [
        ("text", "wal"),
        ("text", "sstable"),
        ("vektor", "wal"),
        ("vektor", "sstable"),
        ("term", "textsegment"),
    ] {
        assert!(
            befund.schichten(label).contains(schicht),
            "Positivkontrolle {label}/{schicht}: {:?}",
            befund.schichten(label)
        );
    }
    let roh = befund.treffer.iter().any(|t| t.1 == "roh");
    if env.verschluesselt {
        assert!(
            !roh,
            "Klartext im verschlüsselten Store: {:?}",
            befund.treffer
        );
    } else {
        assert!(roh, "rohe Bytesuche findet im Klartextspeicher nichts");
    }
}

/// Kein Rest auf der Platte und keine ungelesene Datei.
pub async fn pruefe_sauber(env: &Umgebung, ctx: &str) {
    let befund = scannen(env).await;
    assert!(befund.dateien > 0, "{ctx}: nichts gescannt");
    assert!(
        befund.treffer.is_empty(),
        "{ctx}: Rest auf der Platte: {:?}",
        befund.treffer
    );
    assert!(
        befund.ungelesen.is_empty(),
        "{ctx}: nicht prüfbar: {:?}",
        befund.ungelesen
    );
}

/// Metadaten und Bestand nach der Löschung: nichts sichtbar, kein Katalogeintrag, Nachbar da.
pub async fn pruefe_bestand(env: &Umgebung, engine: &Engine, col: &CollectionHandle, ctx: &str) {
    for doc in [QUELLE, ABLEITUNG] {
        assert!(!sichtbar(col, doc).await, "{ctx}: {doc} sichtbar");
        let quelle = engine
            .storage()
            .source_record(TenantId::SYSTEM, col.col_id(), &key(doc))
            .await
            .unwrap();
        assert!(quelle.is_none(), "{ctx}: Katalogeintrag {quelle:?}");
        let evidence = col.erasure_evidence(&key(doc)).await.unwrap();
        assert!(
            matches!(
                evidence,
                ErasureEvidence::Purged { .. } | ErasureEvidence::Unscanned
            ),
            "{ctx}: {doc} {evidence:?}"
        );
    }
    assert!(sichtbar(col, NACHBAR).await, "{ctx}: Nachbar fehlt");
    let logisch = logische_sicht(engine, env).await;
    assert!(
        logisch.treffer.is_empty(),
        "{ctx}: Rest in der logischen Sicht: {:?}",
        logisch.treffer
    );
}

pub async fn sichtbar(col: &CollectionHandle, doc: &str) -> bool {
    super::support::texts(col, doc).await.is_some()
}

/// Wartet ohne eigenen Löschaufruf, bis kein Auftrag und keine Absicht mehr offen ist.
pub async fn warte_auf_abschluss(engine: &Engine, ctx: &str) {
    tokio::time::timeout(Duration::from_secs(30), async {
        loop {
            let offen = engine.erasure_backlog().await.unwrap();
            if offen.is_empty() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("{ctx}: Löschauftrag bleibt offen"));
}
