//! Wiederaufnahme der Löschkette nach Fehlern, Neustart und Datei-Leases (Audit L-01, L-02,
//! L-03, L-05). Ein Auftrag, der nach dem dauerhaften Ausblenden scheitert, endet ohne
//! Eingriff des Aufrufers in `Completed`.
//!
//! `AP1` (`L-1` bis `L-3`): Die Tests `matrix_*` laufen über {Klartext, verschlüsselt} ×
//! {selber Prozess, Neustart, Abbruch an jeder mutierenden I/O-Operation}; Kanarien und Scanner
//! stehen in `support/loeschmatrix.rs`. `SIGKILL` prüft die E2E-Abnahme.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "support/loeschmatrix.rs"]
mod matrix;
mod support;

use std::path::{Path, PathBuf};
use std::time::Duration;

use contextra_engine::{CollectionHandle, Engine, EraseStage, EraseTarget, ExpectedVersion};
use contextra_testkit::crash_vfs::CrashPolicy;
use contextra_types::{AwaitLevel, ChunkSlot, GenerationId};
use support::*;

const CANARY: &str = "zzwiederaufnahme0815";

fn all_files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                stack.push(p);
            } else {
                out.push(p);
            }
        }
    }
    out
}

fn holds_canary(dir: &Path) -> bool {
    all_files(dir).iter().any(|p| {
        std::fs::read(p).is_ok_and(|b| b.windows(CANARY.len()).any(|w| w == CANARY.as_bytes()))
    })
}

async fn erase(col: &CollectionHandle, doc: &str) -> contextra_types::Result<EraseStage> {
    col.erase(
        EraseTarget::Document { doc_key: key(doc) },
        AwaitLevel::Purged,
    )
    .await
    .map(|o| o.stage)
}

/// Wartet ohne weiteren Aufruf, bis kein Löschauftrag mehr offen ist.
async fn wait_no_open_jobs(engine: &Engine) {
    tokio::time::timeout(Duration::from_secs(60), async {
        while !engine.storage().erasure_kernel().open_jobs().is_empty() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("offene Löschaufträge bleiben hängen");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn l01_wiederholung_nach_lease_schliesst_ab() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    col.insert(write("a", CANARY, 2, ExpectedVersion::Absent))
        .await
        .unwrap();
    let lease = engine
        .storage()
        .file_leases()
        .acquire(all_files(dir.path()));
    erase(&col, "a")
        .await
        .expect_err("Lease muss den Abschluss verhindern");
    drop(lease);
    assert_eq!(erase(&col, "a").await.unwrap(), EraseStage::Purged);
    wait_no_open_jobs(&engine).await;
    assert!(!holds_canary(dir.path()));
    drop(col);
    engine.close().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn l01_neustart_setzt_ohne_aufruf_fort() {
    let dir = tempfile::tempdir().unwrap();
    {
        let (engine, col) = open_with(disk_cfg(dir.path())).await;
        col.insert(write("a", CANARY, 2, ExpectedVersion::Absent))
            .await
            .unwrap();
        let _lease = engine
            .storage()
            .file_leases()
            .acquire(all_files(dir.path()));
        erase(&col, "a").await.unwrap_err();
        drop(col);
        // `L-4`: Unter der Lease liegt die Datei noch da, das Schließen ist kein Erfolg.
        let closed = engine.close().await;
        assert!(
            matches!(closed, Err(contextra_types::ContextraError::Conflict(_))),
            "{closed:?}"
        );
    }
    let (engine, col) = reopen(disk_cfg(dir.path())).await;
    wait_no_open_jobs(&engine).await;
    assert!(!holds_canary(dir.path()));
    col.upsert(write("a", "neu", 1, ExpectedVersion::Any))
        .await
        .unwrap();
    drop(col);
    engine.close().await.unwrap();
}

#[tokio::test]
async fn l03_slots_alter_generation_treffen_kein_fremdes_dokument() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    col.insert(write("a", "eins", 1, ExpectedVersion::Absent))
        .await
        .unwrap();
    col.insert(write("b", "zwei", 1, ExpectedVersion::Absent))
        .await
        .unwrap();
    col.delete(&key("a"), ExpectedVersion::Any).await.unwrap();
    assert!(col.compact_now().await.unwrap());
    let res = col
        .erase(
            EraseTarget::Slots {
                gen: GenerationId(0),
                slots: vec![ChunkSlot(0)],
            },
            AwaitLevel::Gated,
        )
        .await;
    col.purge_retired().await.unwrap();
    assert_eq!(texts(&col, "b").await.unwrap(), ["zwei 0"], "{res:?}");
    assert!(
        matches!(res, Err(contextra_types::ContextraError::Conflict(_))),
        "{res:?}"
    );
    drop(col);
    engine.close().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn l05_offener_auftrag_stellt_verdichtung_zurueck() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    col.insert(write("a", CANARY, 1, ExpectedVersion::Absent))
        .await
        .unwrap();
    col.insert(write("b", "zwei", 1, ExpectedVersion::Absent))
        .await
        .unwrap();
    let lease = engine
        .storage()
        .file_leases()
        .acquire(all_files(dir.path()));
    erase(&col, "a").await.unwrap_err();
    assert!(!col
        .compact_now()
        .await
        .expect("zurückgestellt, kein Fehler"));
    drop(lease);
    wait_no_open_jobs(&engine).await;
    assert_eq!(texts(&col, "b").await.unwrap(), ["zwei 0"]);
    drop(col);
    engine.close().await.unwrap();
}

/// L-02: Mehr hängende Löschungen, als das Journal Plätze hat, unter wiederholt gesetzter
/// Lease. Nach der Freigabe bleibt nichts zurück, ohne dass der Aufrufer wiederholt.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn l02_tausend_loeschungen_unter_leases_ohne_rest() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    let docs: Vec<String> = (0..1000).map(|i| format!("d{i}")).collect();
    for chunk in docs.chunks(50) {
        let writes = chunk
            .iter()
            .map(|d| write(d, CANARY, 1, ExpectedVersion::Absent))
            .collect();
        col.upsert_batch(writes).await.unwrap();
    }
    // Die ersten 70 Stapel hängen gleichzeitig: mehr als die 64 Plätze des Journals. Danach
    // kommt und geht die Lease.
    let mut leases = Vec::new();
    let mut gehalten = 0usize;
    for (runde, chunk) in docs.chunks(10).enumerate() {
        if runde == 70 {
            gehalten = engine.erasure_backlog().await.unwrap().pending_documents;
            leases.clear();
        }
        if runde < 70 || runde % 2 == 0 {
            leases.push(
                engine
                    .storage()
                    .file_leases()
                    .acquire(all_files(dir.path())),
            );
        }
        let keys = chunk.iter().map(|d| key(d)).collect();
        // Unter der Lease ist jeder Ausgang außer einem falschen Erfolg zulässig.
        if let Ok(items) = col.erase_batch(keys, AwaitLevel::Purged).await {
            for item in items.iter().filter(|i| i.outcome.is_ok()) {
                // Abgeschlossen, aber ohne Plattenscan (`B-747`).
                assert_eq!(
                    col.erasure_evidence(&item.doc_key).await.unwrap(),
                    contextra_engine::ErasureEvidence::Unscanned
                );
            }
        }
        if runde >= 70 {
            leases.clear();
        }
    }
    assert!(gehalten > 0, "die Lease hat nichts aufgehalten");
    let rest = tokio::time::timeout(Duration::from_secs(100), async {
        loop {
            if let Ok(backlog) = engine.resume_erasures().await {
                if backlog.is_empty() {
                    return backlog;
                }
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await
    .expect("Rückstand bleibt");
    assert_eq!(rest.outstanding_files, 0);
    assert!(!holds_canary(dir.path()));
    drop(col);
    engine.close().await.unwrap();
}

/// L-07: Ein älterer gelesener Stand steht als Ausnahme im Ergebnis.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn l07_gepinnter_snapshot_steht_als_ausnahme_im_ergebnis() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    col.insert(write("a", CANARY, 1, ExpectedVersion::Absent))
        .await
        .unwrap();
    let pin = engine.storage().pin_current();
    let out = col
        .erase(
            EraseTarget::Document { doc_key: key("a") },
            AwaitLevel::Purged,
        )
        .await
        .unwrap();
    assert!(
        out.exceptions.iter().any(|e| matches!(
            e,
            contextra_types::ErasureException::OverlappingSnapshotPinned { .. }
        )),
        "{out:?}"
    );
    drop(pin);
    drop(col);
    engine.close().await.unwrap();
}

/// L-08: Nach `Purged` steht der Dokumentschlüssel nicht mehr im Löschjournal.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn l08_journal_vergisst_den_dokumentschluessel() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    let doc = "personenbezogener-schluessel-77";
    col.insert(write(doc, CANARY, 1, ExpectedVersion::Absent))
        .await
        .unwrap();
    erase(&col, doc).await.unwrap();
    let journal = std::fs::read(dir.path().join("erasure").join("journal.log")).unwrap();
    let hex: String = doc.bytes().map(|b| format!("{b:02x}")).collect();
    for form in [doc.as_bytes(), hex.as_bytes()] {
        assert!(!journal.windows(form.len()).any(|w| w == form));
    }
    drop(col);
    engine.close().await.unwrap();
}

/// L-09: Die gültige Zusage. Ausblenden und Verdichten entfernen keine Bytes, `purge` schon.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn l09_nur_purge_entfernt_bytes_nicht_die_verdichtung() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    col.insert(write("a", CANARY, 1, ExpectedVersion::Absent))
        .await
        .unwrap();
    col.insert(write("b", "bleibt", 1, ExpectedVersion::Absent))
        .await
        .unwrap();
    col.delete(&key("a"), ExpectedVersion::Any).await.unwrap();
    assert!(col.compact_now().await.unwrap());
    assert!(holds_canary(dir.path()), "Verdichten ist keine Löschung");
    col.purge_retired().await.unwrap();
    assert!(!holds_canary(dir.path()));
    assert_eq!(texts(&col, "b").await.unwrap(), ["bleibt 0"]);
    drop(col);
    engine.close().await.unwrap();
}

/// L-12: `delete`, `erase`, `upsert` und Verdichtung gleichzeitig auf denselben Dokumenten:
/// kein Deadlock, kein offener Auftrag, und jedes Dokument bleibt schreibbar.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn l12_gleichzeitige_loeschwege_enden_sauber() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;
    let mut tasks = Vec::new();
    for weg in 0..4u32 {
        let col = col.clone();
        tasks.push(tokio::spawn(async move {
            for runde in 0..12u32 {
                let doc = format!("d{}", runde % 3);
                let res = match weg {
                    0 => col
                        .upsert(write(&doc, CANARY, 2, ExpectedVersion::Any))
                        .await
                        .map(|_| ()),
                    1 => col
                        .delete(&key(&doc), ExpectedVersion::Any)
                        .await
                        .map(|_| ()),
                    2 => erase(&col, &doc).await.map(|_| ()),
                    _ => col.compact_now().await.map(|_| ()),
                };
                use contextra_types::ContextraError as E;
                assert!(
                    matches!(
                        res,
                        Ok(())
                            | Err(E::NotFound(_)
                                | E::Conflict(_)
                                | E::Overloaded { .. }
                                | E::Erased)
                    ),
                    "Weg {weg}: {res:?}"
                );
            }
        }));
    }
    tokio::time::timeout(Duration::from_secs(90), async {
        for task in tasks {
            task.await.unwrap();
        }
    })
    .await
    .expect("Verklemmung");
    wait_no_open_jobs(&engine).await;
    for doc in ["d0", "d1", "d2"] {
        col.upsert(write(doc, "neu", 1, ExpectedVersion::Any))
            .await
            .unwrap();
        assert_eq!(texts(&col, doc).await.unwrap(), ["neu 0"]);
    }
    col.purge_retired().await.unwrap();
    assert!(!holds_canary(dir.path()));
    drop(col);
    engine.close().await.unwrap();
}

// ───────────────────────────── Löschmatrix (`AP1`, `L-1` bis `L-3`) ─────────────────────────

/// Selber Prozess und Neustart: Positivkontrolle je Schicht, `Purged`, kein Rest.
async fn selber_prozess_und_neustart(verschluesselt: bool) {
    let dir = tempfile::tempdir().unwrap();
    let env = matrix::Umgebung {
        dir: dir.path().to_path_buf(),
        vfs: None,
        verschluesselt,
    };
    let (engine, col) = env.anlegen().await;
    matrix::befuellen(&engine, &col).await;
    matrix::pruefe_positivkontrolle(&matrix::scannen(&env).await, &env);
    matrix::loeschen(&col).await.unwrap();
    matrix::pruefe_sauber(&env, "selber Prozess").await;
    matrix::pruefe_bestand(&env, &engine, &col, "selber Prozess").await;
    drop(col);
    engine.close().await.unwrap();
    matrix::pruefe_sauber(&env, "nach dem Schließen").await;

    let (engine, col) = env.oeffnen("Neustart").await;
    matrix::warte_auf_abschluss(&engine, "Neustart").await;
    matrix::pruefe_bestand(&env, &engine, &col, "Neustart").await;
    matrix::pruefe_sauber(&env, "Neustart").await;
    drop(col);
    engine.close().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn matrix_klartext_selber_prozess_und_neustart() {
    selber_prozess_und_neustart(false).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn matrix_verschluesselt_selber_prozess_und_neustart() {
    selber_prozess_und_neustart(true).await;
}

/// Was aus einem untergeschobenen Rest werden muss.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ausgang {
    /// Die Löschung entfernt die Datei und meldet `Purged`.
    Entfernt,
    /// Die Datei bleibt, dafür meldet die Löschung nie Erfolg.
    KeinSiegel,
    /// Temp-Datei einer Metadatendatei auf der Positivliste des Stores: bleibt trotz `Purged`
    /// liegen. Ihr Erzeuger schreibt nie Nutzdaten hinein; die Kanarien hier sind künstlich.
    MetadatenTemp,
}

/// Alle aktiven Verzeichnisse (`L-3`): Untergeschobene Reste in Quarantäne-, Verlust-, `orphan`-
/// und Temp-Dateien verschwinden, oder die Löschung meldet keinen Erfolg.
async fn untergeschobene_reste(verschluesselt: bool) {
    use Ausgang::{Entfernt, KeinSiegel, MetadatenTemp};
    let orte = [
        ("quarantine/rest.sst", Entfernt),
        ("wal.quarantine/rest.wal", Entfernt),
        ("orphan/rest.csg", Entfernt),
        ("erasure/journal.new", Entfernt),
        ("segment-loss/rest.csg", KeinSiegel),
        ("fremd-unbekannt.bin", KeinSiegel),
        (".rest.csg.1.1.tmp", KeinSiegel),
        (".rest.sst.1.1.tmp", KeinSiegel),
        (".MANIFEST.1.1.tmp", MetadatenTemp),
        ("erasure/.journal.log.1.1.tmp", MetadatenTemp),
        ("keys/.subjects.kdb.1.1.tmp", MetadatenTemp),
    ];
    let mut abweichungen = Vec::new();
    for (ort, soll) in orte {
        let dir = tempfile::tempdir().unwrap();
        let env = matrix::Umgebung {
            dir: dir.path().to_path_buf(),
            vfs: None,
            verschluesselt,
        };
        let (engine, col) = env.anlegen().await;
        matrix::befuellen(&engine, &col).await;
        let rest: Vec<u8> = matrix::kanarien().into_iter().flat_map(|k| k.1).collect();
        let pfad = dir.path().join(ort);
        std::fs::create_dir_all(pfad.parent().unwrap()).unwrap();
        std::fs::write(&pfad, &rest).unwrap();

        let ergebnis = matrix::loeschen(&col).await;
        let liegt = std::fs::read(&pfad).is_ok_and(|b| b == rest);
        let ist = match (ergebnis.is_ok(), liegt) {
            (true, false) => Entfernt,
            (false, _) => {
                let evidence = col.erasure_evidence(&key(matrix::QUELLE)).await.unwrap();
                assert!(
                    !matches!(evidence, contextra_engine::ErasureEvidence::Purged { .. }),
                    "{ort}: Fehler, aber Beleg {evidence:?}"
                );
                KeinSiegel
            }
            (true, true) => MetadatenTemp,
        };
        if ist == Entfernt {
            matrix::pruefe_sauber(&env, ort).await;
        }
        if ist != soll {
            abweichungen.push(format!(
                "{ort}: erwartet {soll:?}, ist {ist:?}: {ergebnis:?}"
            ));
        }
        drop(col);
        drop(engine);
    }
    assert!(abweichungen.is_empty(), "{abweichungen:#?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn matrix_klartext_untergeschobene_reste_in_allen_verzeichnissen() {
    untergeschobene_reste(false).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn matrix_verschluesselt_untergeschobene_reste_in_allen_verzeichnissen() {
    untergeschobene_reste(true).await;
}

/// Ausgang eines Abbruchpunkts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Abbruch {
    /// Der Punkt liegt hinter der letzten Operation der Löschung.
    NichtErreicht,
    /// Die Löschung war nicht angenommen: Quelle unberührt, kein Erfolg gemeldet.
    Unberuehrt,
    /// Angenommen: nach dem Öffnen ohne weiteren Aufruf zu Ende gebracht.
    Fortgesetzt,
}

/// Stürzt nach der `punkt`-ten mutierenden Operation der Löschung ab, startet neu und prüft:
/// entweder unberührt (kein Erfolg gemeldet) oder ohne Eingriff bis zum Ende gelöscht.
async fn abbruch_an(punkt: u64, policy: CrashPolicy, verschluesselt: bool) -> Abbruch {
    let ctx = format!("Op {punkt} {policy:?} verschlüsselt={verschluesselt}");
    let (vfs, real) = fresh_vfs(0xC0DE);
    let env = matrix::Umgebung {
        dir: real.path().to_path_buf(),
        vfs: Some(vfs.clone()),
        verschluesselt,
    };
    let (engine, col) = env.anlegen().await;
    matrix::befuellen(&engine, &col).await;
    let basis = vfs.op_count();
    vfs.crash_after(basis + punkt);
    let ergebnis = tokio::time::timeout(Duration::from_secs(30), matrix::loeschen(&col))
        .await
        .unwrap_or_else(|_| panic!("{ctx}: Löschung hängt nach dem Absturz"));
    let erreicht = vfs.is_crashed();
    // Ohne `close`: Das wäre kein Absturz mehr. Der alte Prozess darf nichts mehr schreiben.
    vfs.crash_after(0);
    drop(col);
    drop(engine);

    let env = matrix::Umgebung {
        vfs: Some(vfs.restart(policy)),
        ..env
    };
    let (engine, col) = env.oeffnen(&ctx).await;
    let quelle = key(matrix::QUELLE);
    let beleg = col.erasure_evidence(&quelle).await.unwrap();
    if matches!(beleg, contextra_engine::ErasureEvidence::Purged { .. }) {
        matrix::pruefe_sauber(&env, &format!("{ctx}: Purged direkt nach dem Öffnen")).await;
    }
    matrix::warte_auf_abschluss(&engine, &ctx).await;
    let unberuehrt = matrix::sichtbar(&col, matrix::QUELLE).await;
    if unberuehrt {
        assert!(ergebnis.is_err(), "{ctx}: Erfolg gemeldet, Quelle lebt");
        let beleg = col.erasure_evidence(&quelle).await.unwrap();
        assert_eq!(beleg, contextra_engine::ErasureEvidence::Active, "{ctx}");
        // Derselbe Aufruf bringt die Löschung zu Ende.
        matrix::loeschen(&col)
            .await
            .unwrap_or_else(|e| panic!("{ctx}: Wiederholung: {e}"));
        matrix::warte_auf_abschluss(&engine, &ctx).await;
    } else if matrix::sichtbar(&col, matrix::ABLEITUNG).await {
        // Nicht angenommen, was die Ableitung betrifft, ist nach Annahme der Quelle unzulässig.
        panic!("{ctx}: Quelle gelöscht, Ableitung lebt");
    }
    matrix::pruefe_bestand(&env, &engine, &col, &ctx).await;
    matrix::pruefe_sauber(&env, &ctx).await;
    drop(col);
    engine
        .close()
        .await
        .unwrap_or_else(|e| panic!("{ctx}: Schließen: {e}"));
    match (erreicht, unberuehrt) {
        (false, _) => Abbruch::NichtErreicht,
        (true, true) => Abbruch::Unberuehrt,
        (true, false) => Abbruch::Fortgesetzt,
    }
}

/// Gleichzeitig geprüfte Abbruchpunkte; jeder hat sein eigenes Dateisystem.
const PARALLEL: u64 = 4;

/// Abbruch nach jeder `schritt`-ten mutierenden I/O-Operation der Löschung. Die Umgebungsvariable
/// `CONTEXTRA_MATRIX_SCHRITT` (beim Übersetzen gelesen) überschreibt `schritt`; `1` prüft jeden Punkt (Abnahme). Im
/// Regellauf sind nur Klartext/`DropUnsynced` lückenlos: Verschlüsselt kostet jedes Öffnen die
/// Schlüsselableitung.
async fn abbruchmatrix(verschluesselt: bool, policy: CrashPolicy, schritt: u64) {
    let schritt = option_env!("CONTEXTRA_MATRIX_SCHRITT")
        .map_or(schritt, |s| s.parse().unwrap())
        .max(1);
    let (mut unberuehrt, mut fortgesetzt) = (0u32, 0u32);
    let mut punkt = 0;
    let mut ende = false;
    while !ende {
        let mut lauf = tokio::task::JoinSet::new();
        for _ in 0..PARALLEL {
            lauf.spawn(abbruch_an(punkt, policy.clone(), verschluesselt));
            punkt += schritt;
        }
        while let Some(res) = lauf.join_next().await {
            match res.unwrap_or_else(|e| std::panic::resume_unwind(e.into_panic())) {
                Abbruch::NichtErreicht => ende = true,
                Abbruch::Unberuehrt => unberuehrt += 1,
                Abbruch::Fortgesetzt => fortgesetzt += 1,
            }
        }
    }
    eprintln!(
        "[matrix] verschluesselt={verschluesselt} {policy:?} schritt={schritt}: \
         {unberuehrt} unberührt, {fortgesetzt} fortgesetzt"
    );
    // Positivkontrolle der Matrix: Beide Ausgänge kommen vor.
    assert!(unberuehrt > 0, "kein Abbruch vor der Annahme");
    assert!(fortgesetzt > 0, "kein Abbruch nach der Annahme");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn matrix_klartext_abbruch_an_jeder_operation() {
    abbruchmatrix(false, CrashPolicy::DropUnsynced, 1).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn matrix_verschluesselt_abbruch_an_jeder_operation() {
    abbruchmatrix(true, CrashPolicy::DropUnsynced, 11).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn matrix_klartext_abbruch_mit_teilschreibern() {
    abbruchmatrix(false, CrashPolicy::TornTail { sector: 512 }, 7).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn matrix_verschluesselt_abbruch_mit_teilschreibern() {
    abbruchmatrix(true, CrashPolicy::TornTail { sector: 512 }, 31).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn matrix_klartext_abbruch_mit_teilweisen_verzeichniseintraegen() {
    abbruchmatrix(false, CrashPolicy::PartialNamespace, 7).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn matrix_verschluesselt_abbruch_mit_teilweisen_verzeichniseintraegen() {
    abbruchmatrix(true, CrashPolicy::PartialNamespace, 31).await;
}
