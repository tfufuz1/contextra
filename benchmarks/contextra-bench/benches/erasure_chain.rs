//! Löschketten-Benchmarks (`L-1` bis `L-9`, `SPEC §9.2.1`) über die öffentliche Engine-API.
//!
//! Gemessen wird je Operation nur der Aufruf selbst (`iter_custom`, Zeit nur um die
//! Löschung bzw. das Schreiben/Lesen). Vor und nach jeder gemessenen Strecke prüft der Bench
//! die Wirkung: vorher auffindbar, nachher nicht; die erreichte Stufe stimmt; Nachbarn
//! bleiben erhalten; nach dem Schließen steht der Klartext nicht (oder, bei
//! `Purged`, nicht mehr) auf der Platte. Ist eine Prüfung falsch, bricht der Bench ab.
//!
//! Gemessen (je Iteration ein frischer Store unter `BENCH_DATA_DIR`):
//! 1. `retire_delete_plain`: `CollectionHandle::delete` (logisches Ausblenden, `Retired`).
//! 2. `erase_purged_plain`: `erase(Document, Purged)` mit Plattenscan.
//! 3. `erase_cryptoerased_encrypted`: `erase(Document, CryptoErased)` auf verschlüsseltem Store.
//! 4. `drop_collection_plain`: `Engine::drop_collection` bis `Purged`.
//! 5. `erase_tenant_plain`: `Engine::erase_tenant` bis `Purged`, fremder Mandant bleibt.
//! 6. `seal_write_plain` / `seal_write_encrypted`: `upsert_batch` von 16 Dokumenten.
//! 7. `seal_read_plain` / `seal_read_encrypted`: `get` von 16 Dokumenten.
//!
//! Nicht hier: `verify_erased`, `delete_source`, `purge`, `ingest_path` und `doctor` liegen nur
//! in der Facade `contextra`, die `contextra-bench` laut `capabilities.toml` nicht nutzen darf.
//! Die Laufzeit ist bewusst klein gehalten: Jede Iteration braucht einen frischen Store.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::disallowed_methods
)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use contextra_engine::{
    CollectionHandle, DocumentWrite, Engine, EngineConfig, EraseOptions, EraseStage, EraseTarget,
    ExpectedVersion, IngestChunk, ManifestSource, Principal, RecordFlags, ScopeOpts, SearchQuery,
};
use contextra_store::LsmConfig;
use contextra_testkit::bench_support;
use contextra_types::{AwaitLevel, CollectionName, ContextraError, DocKey, TenantId};
use criterion::measurement::WallTime;
use criterion::{criterion_group, criterion_main, BenchmarkGroup, Criterion};
use tempfile::TempDir;
use tokio::runtime::{Builder, Runtime};

/// Mandant der Messcollection.
const TENANT: TenantId = TenantId(1);
/// Fremder Mandant für die Prüfung, dass `erase_tenant` nur seinen Mandanten entfernt.
const ANDERER: TenantId = TenantId(2);
const COL: &str = "loeschkette";
const FREMD_COL: &str = "fremd";
/// Dokumente je Store; klein, damit jede Iteration schnell ist.
const DOKUMENTE: usize = 16;
/// Index des Dokuments im fremden Mandanten; eigener Bereich, damit Markierungen nicht kollidieren.
const FREMD_INDEX: usize = 1000;
/// Reine Text-Collection ohne Embedding (wie die Facade ohne Provider).
const FINGERPRINT: &[u8] = &[];
const PASSPHRASE: &str = "bench-passphrase-loeschkette";

/// Basisverzeichnis auf dem Messmedium, einmal geprüft (wie `engine_core_bench`).
fn basis() -> PathBuf {
    static BASIS: OnceLock<PathBuf> = OnceLock::new();
    BASIS
        .get_or_init(|| {
            let basis = bench_support::bench_data_dir().expect("BENCH_DATA_DIR nicht auflösbar");
            bench_support::require_real_fsync_in(&basis)
                .expect("erasure_chain benötigt ein echtes Blockmedium mit wirksamem fsync");
            basis
        })
        .clone()
}

fn schluessel(i: usize) -> String {
    format!("doc-{i:06}")
}

fn schluessel_key(i: usize) -> DocKey {
    DocKey::try_new(schluessel(i).into_bytes()).expect("doc_key")
}

/// Eindeutige, kleingeschriebene Marke; sie steht im Klartext des Chunks und ist per Volltext findbar.
fn marke(i: usize) -> String {
    format!("loeschkettemarke{i:06}")
}

fn dokument(col: &CollectionHandle, i: usize) -> DocumentWrite {
    DocumentWrite {
        collection: col.name().clone(),
        doc_key: schluessel_key(i),
        chunks: vec![IngestChunk {
            chunk_index: 0,
            section_id: "s0".to_string(),
            text: marke(i),
            vector: None,
            metadata: BTreeMap::new(),
            flags: RecordFlags::new(false, 0),
        }],
        source: ManifestSource {
            uri: format!("bench://{}", schluessel(i)),
            mime: "text/plain".to_string(),
            pages: 1,
        },
        acl_labels: BTreeSet::new(),
        expected_version: ExpectedVersion::Absent,
        embedding_fingerprint: Vec::new(),
        ingested_at_ms: 0,
    }
}

async fn oeffnen(pfad: &Path, verschluesselt: bool) -> Result<Engine, ContextraError> {
    let mut config = EngineConfig::new(LsmConfig {
        path: pfad.to_path_buf(),
        ..LsmConfig::default()
    });
    if verschluesselt {
        config = config.with_passphrase(PASSPHRASE.to_string());
    }
    Engine::open(config).await
}

/// Ein frischer Store mit einer Collection; `dir` hält das Verzeichnis bis zum Schließen.
struct Labor {
    engine: Engine,
    col: CollectionHandle,
    name: CollectionName,
    dir: TempDir,
}

impl Labor {
    async fn neu(verschluesselt: bool) -> Self {
        let dir = TempDir::new_in(basis()).expect("TempDir im Messmedium");
        let engine = oeffnen(dir.path(), verschluesselt)
            .await
            .expect("Engine öffnen");
        let name = CollectionName::try_new(COL).expect("Collection-Name");
        let col = engine
            .create_collection(TENANT, name.clone(), 0, FINGERPRINT)
            .await
            .expect("Collection anlegen");
        Self {
            engine,
            col,
            name,
            dir,
        }
    }

    /// Schreibt alle Messdokumente in einem Commit (Vorbereitung, nicht gemessen).
    async fn fuelle(&self) {
        let docs: Vec<DocumentWrite> = (0..DOKUMENTE).map(|i| dokument(&self.col, i)).collect();
        self.col.upsert_batch(docs).await.expect("Schreiben");
    }

    /// Schließt den Store und gibt das Verzeichnis für den Plattenscan frei.
    async fn schliesse(self) -> TempDir {
        let Labor {
            engine, col, dir, ..
        } = self;
        drop(col);
        engine.close().await.expect("Engine schließen");
        dir
    }
}

/// Liefert `true`, wenn `i` im Mandanten `mandant` über die Suche auftaucht.
async fn findet(col: &CollectionHandle, mandant: TenantId, i: usize) -> bool {
    let mut query = SearchQuery::new(mandant, 32);
    query.text = Some(marke(i));
    let res = col.search(query).await.expect("Suche");
    res.hits
        .iter()
        .any(|h| h.doc_key.as_bytes() == schluessel(i).as_bytes())
}

/// Liefert `true`, wenn das Dokument nicht mehr lesbar ist (`NotFound` oder `Erased`).
async fn ist_geloescht(col: &CollectionHandle, i: usize) -> bool {
    matches!(
        col.get(
            &schluessel_key(i),
            &Principal::for_tenant(TENANT),
            ScopeOpts::default()
        )
        .await,
        Err(ContextraError::NotFound(_) | ContextraError::Erased)
    )
}

/// Liest den Text des ersten Chunks eines Dokuments.
async fn lese_text(col: &CollectionHandle, i: usize) -> Result<String, ContextraError> {
    let doc = col
        .get(
            &schluessel_key(i),
            &Principal::for_tenant(TENANT),
            ScopeOpts::default(),
        )
        .await?;
    doc.chunks
        .first()
        .map(|c| c.text.clone())
        .ok_or_else(|| ContextraError::Internal("Dokument ohne Chunk".into()))
}

/// Prüft vor der Messung, dass alle Dokumente auffindbar sind.
fn vorher_sichtbar(rt: &Runtime, col: &CollectionHandle) {
    for i in 0..DOKUMENTE {
        assert!(
            rt.block_on(findet(col, TENANT, i)),
            "vorher nicht auffindbar: Dokument {i}"
        );
    }
}

/// Sucht rekursiv im Datenverzeichnis nach den Bytes `marke` (Klartext auf der Platte).
fn enthaelt(pfad: &Path, marke: &[u8]) -> bool {
    let mut gefunden = false;
    for eintrag in std::fs::read_dir(pfad).expect("Datenverzeichnis lesbar") {
        let p = eintrag.expect("Verzeichniseintrag").path();
        if p.is_dir() {
            gefunden |= enthaelt(&p, marke);
        } else {
            let bytes = std::fs::read(&p).expect("Datei lesbar");
            gefunden |= bytes.windows(marke.len()).any(|w| w == marke);
        }
    }
    gefunden
}

/// Gruppe mit bewusst kleiner Messzeit: Jede Iteration braucht einen frischen Store.
fn gruppe(c: &mut Criterion) -> BenchmarkGroup<'_, WallTime> {
    let mut g = c.benchmark_group("erasure_chain");
    g.sample_size(10)
        .warm_up_time(Duration::from_millis(100))
        .measurement_time(Duration::from_millis(1));
    g
}

fn retire(c: &mut Criterion, rt: &Runtime) {
    let mut group = gruppe(c);
    group.bench_function("retire_delete_plain", |b| {
        b.iter_custom(|iters| {
            let mut summe = Duration::ZERO;
            for _ in 0..iters {
                let lab = rt.block_on(Labor::neu(false));
                rt.block_on(lab.fuelle());
                vorher_sichtbar(rt, &lab.col);
                let ziel = 3;
                let key = schluessel_key(ziel);
                let t0 = Instant::now();
                rt.block_on(lab.col.delete(&key, ExpectedVersion::Any))
                    .expect("Retire: delete");
                summe += t0.elapsed();
                assert!(
                    !rt.block_on(findet(&lab.col, TENANT, ziel)),
                    "Retire: Dokument nach delete noch auffindbar"
                );
                assert!(
                    rt.block_on(ist_geloescht(&lab.col, ziel)),
                    "Retire: Dokument nach delete noch lesbar"
                );
                assert!(
                    rt.block_on(findet(&lab.col, TENANT, ziel + 1)),
                    "Retire: Nachbar verschwunden"
                );
                rt.block_on(lab.schliesse());
            }
            summe
        })
    });
    group.finish();
}

fn erase_purged(c: &mut Criterion, rt: &Runtime) {
    let mut group = gruppe(c);
    group.bench_function("erase_purged_plain", |b| {
        b.iter_custom(|iters| {
            let mut summe = Duration::ZERO;
            for _ in 0..iters {
                let lab = rt.block_on(Labor::neu(false));
                rt.block_on(lab.fuelle());
                vorher_sichtbar(rt, &lab.col);
                let ziel = 5;
                let t0 = Instant::now();
                let outcome = rt
                    .block_on(lab.col.erase(
                        EraseTarget::Document {
                            doc_key: schluessel_key(ziel),
                        },
                        AwaitLevel::Purged,
                    ))
                    .expect("erase Purged");
                summe += t0.elapsed();
                assert_eq!(outcome.stage, EraseStage::Purged, "Stufe nicht Purged");
                assert!(
                    !rt.block_on(findet(&lab.col, TENANT, ziel)),
                    "Purged: Dokument noch auffindbar"
                );
                assert!(
                    rt.block_on(ist_geloescht(&lab.col, ziel)),
                    "Purged: Dokument noch lesbar"
                );
                assert!(
                    rt.block_on(findet(&lab.col, TENANT, ziel + 1)),
                    "Purged: Nachbar verschwunden"
                );
                let dir = rt.block_on(lab.schliesse());
                assert!(
                    !enthaelt(dir.path(), marke(ziel).as_bytes()),
                    "Purged: Klartext steht nach dem Schließen noch auf der Platte"
                );
            }
            summe
        })
    });
    group.finish();
}

fn erase_cryptoerased(c: &mut Criterion, rt: &Runtime) {
    let mut group = gruppe(c);
    group.bench_function("erase_cryptoerased_encrypted", |b| {
        b.iter_custom(|iters| {
            let mut summe = Duration::ZERO;
            for _ in 0..iters {
                let lab = rt.block_on(Labor::neu(true));
                rt.block_on(lab.fuelle());
                assert!(
                    lab.engine.supports_crypto_erased(),
                    "CryptoErased nicht belegbar (keys.hdr v2 / versiegelt fehlt)"
                );
                vorher_sichtbar(rt, &lab.col);
                let ziel = 7;
                let t0 = Instant::now();
                let outcome = rt
                    .block_on(lab.col.erase(
                        EraseTarget::Document {
                            doc_key: schluessel_key(ziel),
                        },
                        AwaitLevel::CryptoErased,
                    ))
                    .expect("erase CryptoErased");
                summe += t0.elapsed();
                assert!(
                    matches!(outcome.stage, EraseStage::CryptoErased | EraseStage::Purged),
                    "Stufe unter CryptoErased: {:?}",
                    outcome.stage
                );
                assert!(
                    !rt.block_on(findet(&lab.col, TENANT, ziel)),
                    "CryptoErased: Dokument noch auffindbar"
                );
                assert!(
                    rt.block_on(ist_geloescht(&lab.col, ziel)),
                    "CryptoErased: Dokument noch lesbar"
                );
                assert!(
                    rt.block_on(findet(&lab.col, TENANT, ziel + 1)),
                    "CryptoErased: Nachbar verschwunden"
                );
                let dir = rt.block_on(lab.schliesse());
                // Verschlüsselungs-Vorbedingung: Der Klartext darf nie auf der Platte stehen.
                assert!(
                    !enthaelt(dir.path(), marke(ziel).as_bytes()),
                    "Verschlüsselter Store schreibt Klartext auf die Platte"
                );
            }
            summe
        })
    });
    group.finish();
}

fn drop_collection(c: &mut Criterion, rt: &Runtime) {
    let mut group = gruppe(c);
    group.bench_function("drop_collection_plain", |b| {
        b.iter_custom(|iters| {
            let mut summe = Duration::ZERO;
            for _ in 0..iters {
                let lab = rt.block_on(Labor::neu(false));
                rt.block_on(lab.fuelle());
                vorher_sichtbar(rt, &lab.col);
                let t0 = Instant::now();
                let outcome = rt
                    .block_on(lab.engine.drop_collection(
                        TENANT,
                        &lab.name,
                        &EraseOptions::default(),
                    ))
                    .expect("drop_collection");
                summe += t0.elapsed();
                assert_eq!(
                    outcome.stage,
                    EraseStage::Purged,
                    "drop: Stufe nicht Purged"
                );
                assert!(
                    matches!(
                        rt.block_on(lab.engine.collection(TENANT, &lab.name)),
                        Err(ContextraError::NotFound(_))
                    ),
                    "drop: Collection noch vorhanden"
                );
                assert!(
                    !rt.block_on(lab.engine.collections(TENANT))
                        .expect("collections")
                        .contains(&lab.name),
                    "drop: Collection noch im Katalog"
                );
                let dir = rt.block_on(lab.schliesse());
                for i in 0..DOKUMENTE {
                    assert!(
                        !enthaelt(dir.path(), marke(i).as_bytes()),
                        "drop: Klartext von Dokument {i} noch auf der Platte"
                    );
                }
            }
            summe
        })
    });
    group.finish();
}

fn erase_tenant(c: &mut Criterion, rt: &Runtime) {
    let mut group = gruppe(c);
    group.bench_function("erase_tenant_plain", |b| {
        b.iter_custom(|iters| {
            let mut summe = Duration::ZERO;
            for _ in 0..iters {
                let lab = rt.block_on(Labor::neu(false));
                rt.block_on(lab.fuelle());
                vorher_sichtbar(rt, &lab.col);
                // Fremder Mandant mit eigenem Dokument: muss die Löschung überleben.
                let fremd_name = CollectionName::try_new(FREMD_COL).expect("Collection-Name");
                let fremd = rt
                    .block_on(lab.engine.create_collection(
                        ANDERER,
                        fremd_name.clone(),
                        0,
                        FINGERPRINT,
                    ))
                    .expect("fremder Mandant anlegen");
                rt.block_on(fremd.upsert_batch(vec![dokument(&fremd, FREMD_INDEX)]))
                    .expect("fremdes Dokument schreiben");
                assert!(
                    rt.block_on(findet(&fremd, ANDERER, FREMD_INDEX)),
                    "fremdes Dokument vorher nicht auffindbar"
                );
                drop(fremd);
                let t0 = Instant::now();
                let outcome = rt
                    .block_on(lab.engine.erase_tenant(TENANT, &EraseOptions::default()))
                    .expect("erase_tenant");
                summe += t0.elapsed();
                assert_eq!(
                    outcome.stage,
                    EraseStage::Purged,
                    "erase_tenant: Stufe nicht Purged"
                );
                assert!(
                    rt.block_on(lab.engine.collections(TENANT))
                        .expect("collections")
                        .is_empty(),
                    "erase_tenant: Mandant hat noch Collections"
                );
                let fremd2 = rt
                    .block_on(lab.engine.collection(ANDERER, &fremd_name))
                    .expect("fremder Mandant wurde mitgelöscht");
                assert!(
                    rt.block_on(findet(&fremd2, ANDERER, FREMD_INDEX)),
                    "erase_tenant: fremdes Dokument verloren"
                );
                drop(fremd2);
                let dir = rt.block_on(lab.schliesse());
                for i in 0..DOKUMENTE {
                    assert!(
                        !enthaelt(dir.path(), marke(i).as_bytes()),
                        "erase_tenant: Klartext von Dokument {i} noch auf der Platte"
                    );
                }
            }
            summe
        })
    });
    group.finish();
}

fn seal_write(c: &mut Criterion, rt: &Runtime) {
    let mut group = gruppe(c);
    for (name, verschluesselt) in [("seal_write_plain", false), ("seal_write_encrypted", true)] {
        group.bench_function(name, |b| {
            b.iter_custom(|iters| {
                let mut summe = Duration::ZERO;
                for _ in 0..iters {
                    let lab = rt.block_on(Labor::neu(verschluesselt));
                    let docs: Vec<DocumentWrite> =
                        (0..DOKUMENTE).map(|i| dokument(&lab.col, i)).collect();
                    assert!(
                        !rt.block_on(findet(&lab.col, TENANT, 0)),
                        "vor dem Schreiben bereits auffindbar"
                    );
                    let t0 = Instant::now();
                    rt.block_on(lab.col.upsert_batch(docs))
                        .expect("upsert_batch");
                    summe += t0.elapsed();
                    vorher_sichtbar(rt, &lab.col);
                    let dir = rt.block_on(lab.schliesse());
                    if verschluesselt {
                        assert!(
                            !enthaelt(dir.path(), marke(0).as_bytes()),
                            "verschlüsselter Store schreibt Klartext"
                        );
                    } else {
                        assert!(
                            enthaelt(dir.path(), marke(0).as_bytes()),
                            "geschriebener Klartext fehlt nach dem Schließen auf der Platte"
                        );
                    }
                }
                summe
            })
        });
    }
    group.finish();
}

fn seal_read(c: &mut Criterion, rt: &Runtime) {
    let mut group = gruppe(c);
    for (name, verschluesselt) in [("seal_read_plain", false), ("seal_read_encrypted", true)] {
        group.bench_function(name, |b| {
            b.iter_custom(|iters| {
                let mut summe = Duration::ZERO;
                for _ in 0..iters {
                    let lab = rt.block_on(Labor::neu(verschluesselt));
                    rt.block_on(lab.fuelle());
                    vorher_sichtbar(rt, &lab.col);
                    let mut texte = Vec::with_capacity(DOKUMENTE);
                    let t0 = Instant::now();
                    for i in 0..DOKUMENTE {
                        texte.push(rt.block_on(lese_text(&lab.col, i)).expect("get"));
                    }
                    summe += t0.elapsed();
                    for (i, text) in texte.iter().enumerate() {
                        assert_eq!(text, &marke(i), "Lesepfad liefert falschen Text");
                    }
                    rt.block_on(lab.schliesse());
                }
                summe
            })
        });
    }
    group.finish();
}

fn erasure_chain(c: &mut Criterion) {
    let rt = Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("Tokio-Laufzeit");
    retire(c, &rt);
    erase_purged(c, &rt);
    erase_cryptoerased(c, &rt);
    drop_collection(c, &rt);
    erase_tenant(c, &rt);
    seal_write(c, &rt);
    seal_read(c, &rt);
}

criterion_group!(benches, erasure_chain);
criterion_main!(benches);
