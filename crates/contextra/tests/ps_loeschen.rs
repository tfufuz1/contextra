//! Abnahme G-DEL (PS §6.4, `D-158`): Nach `delete_source` bzw. `purge` und Neustart steht
//! der Inhalt in keiner Datei des Datenordners mehr.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use std::num::NonZeroUsize;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use contextra::{
    scan_bytes, Clock, CollectionName, ContextraError, DiskCheck, DocKey, DocumentWrite,
    EraseStage, ErasureEvidence, ExpectedVersion, IngestChunk, ManifestSource, NotCheckable,
    PurgeBasis, PurgeDeadline, PurgeSchedule, RecordFlags,
};

fn name() -> CollectionName {
    CollectionName::try_new("notizen".to_string()).unwrap()
}

/// Vorkommen von `needle` (ohne Groß-/Kleinschreibung) in allen Dateien unter `dir`.
fn occurrences(dir: &Path, needle: &str) -> usize {
    let needle = needle.to_ascii_lowercase().into_bytes();
    let mut found = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found += occurrences(&path, std::str::from_utf8(&needle).unwrap());
        } else {
            let bytes = std::fs::read(&path).unwrap().to_ascii_lowercase();
            found += bytes.windows(needle.len()).filter(|w| *w == needle).count();
        }
    }
    found
}

const CANARY: &str = "zyxcanary7f3qmarke";
const ALT: &str = "qwvaltfassung9k2mmarke";

#[tokio::test]
async fn delete_source_entfernt_auch_alte_fassungen() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let datei = docs.path().join("geheim.txt");
    std::fs::write(&datei, format!("Erste Fassung mit {ALT} im Text.")).unwrap();
    std::fs::write(docs.path().join("bleibt.txt"), "Dieser Inhalt bleibt.").unwrap();

    let db = contextra::open(data.path()).await.unwrap();
    db.ingest_path(&name(), docs.path()).await.unwrap();
    std::fs::write(&datei, format!("Zweite Fassung mit {CANARY} im Text.")).unwrap();
    db.ingest_path(&name(), docs.path()).await.unwrap();

    let report = db
        .delete_source(&name(), datei.to_str().unwrap(), false)
        .await
        .unwrap();
    assert_eq!(report.stage, Some(EraseStage::Purged), "{report:?}");
    assert_eq!(report.occurrences, 0, "{report:?}");
    assert!(report.files_scanned > 0, "{report:?}");
    db.close().await.unwrap();

    assert_eq!(occurrences(data.path(), CANARY), 0);
    assert_eq!(occurrences(data.path(), ALT), 0);

    // Dieselbe Quelle lässt sich danach wieder aufnehmen.
    let db = contextra::open(data.path()).await.unwrap();
    let report = db.ingest_path(&name(), docs.path()).await.unwrap();
    assert_eq!((report.added, report.unchanged), (1, 1), "{report:?}");
    let hits = db.search_text(&name(), CANARY, 5).await.unwrap().hits;
    assert_eq!(hits.len(), 1);
    db.close().await.unwrap();
}

#[tokio::test]
async fn weiches_loeschen_bleibt_bis_purge() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let datei = docs.path().join("geheim.txt");
    std::fs::write(&datei, format!("Notiz mit {CANARY} im Text.")).unwrap();

    let db = contextra::open(data.path()).await.unwrap();
    db.ingest_path(&name(), docs.path()).await.unwrap();
    let report = db
        .delete_source(&name(), datei.to_str().unwrap(), true)
        .await
        .unwrap();
    assert_eq!(report.stage, Some(EraseStage::Retired), "{report:?}");
    let hits = db.search_text(&name(), CANARY, 5).await.unwrap().hits;
    assert!(hits.is_empty(), "{hits:?}");
    db.close().await.unwrap();
    assert!(occurrences(data.path(), CANARY) > 0, "weich: bleibt liegen");

    // Der Status überlebt den Neustart.
    let db = contextra::open(data.path()).await.unwrap();
    let report = db.purge().await.unwrap();
    assert_eq!(report.stage, Some(EraseStage::Purged), "{report:?}");
    assert_eq!((report.chunks, report.occurrences), (1, 0), "{report:?}");
    db.close().await.unwrap();
    assert_eq!(occurrences(data.path(), CANARY), 0);
}

#[tokio::test]
async fn unbekannte_quelle_ist_not_found() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    std::fs::write(docs.path().join("a.txt"), "Alpha").unwrap();
    let db = contextra::open(data.path()).await.unwrap();
    db.ingest_path(&name(), docs.path()).await.unwrap();
    let err = db
        .delete_source(&name(), "/gibt/es/nicht.txt", false)
        .await
        .unwrap_err();
    assert!(matches!(err, ContextraError::NotFound(_)), "{err:?}");
    db.close().await.unwrap();
}

#[tokio::test]
async fn ingest_retire_und_purge_entfernen_alle_bytes() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let datei = docs.path().join("retire.txt");
    let canary = "wp2-ingest-retire-canary-9f8e7d6c";
    std::fs::write(&datei, format!("Inhalt mit {canary} fuer ingest-retire.")).unwrap();
    std::fs::write(docs.path().join("bleibt.txt"), "Bleibt im Bestand.").unwrap();

    let db = contextra::open(data.path()).await.unwrap();
    db.ingest_path(&name(), docs.path()).await.unwrap();
    // Quelle auf Platte entfernen und erneut ingesten -> Retire.
    std::fs::remove_file(&datei).unwrap();
    let ing = db.ingest_path(&name(), docs.path()).await.unwrap();
    assert_eq!(ing.removed, 1, "{ing:?}");

    let report = db.purge().await.unwrap();
    assert_eq!(report.stage, Some(EraseStage::Purged), "{report:?}");
    assert_eq!(report.occurrences, 0, "{report:?}");
    db.close().await.unwrap();

    assert_eq!(occurrences(data.path(), canary), 0);
}

#[tokio::test]
async fn short_text_is_not_reported_clean() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let datei = docs.path().join("pin.txt");
    std::fs::write(&datei, "PIN 931").unwrap();

    let db = contextra::open(data.path()).await.unwrap();
    db.ingest_path(&name(), docs.path()).await.unwrap();

    let report = db
        .delete_source(&name(), datei.to_str().unwrap(), false)
        .await
        .unwrap();
    assert_eq!(report.stage, Some(EraseStage::Purged), "{report:?}");
    // Kurzer Text (< 8 Byte) wird als ganze Marke gesucht, nie ohne Suche als Clean gemeldet.
    assert!(
        matches!(
            report.disk_check,
            Some(DiskCheck::Clean { files, marks }) if files > 0 && marks >= NonZeroUsize::MIN
        ),
        "{report:?}"
    );

    // Ein leerer Chunk-Text liefert NotPossible(TextTooShort), nie Clean.
    let col = db.collection(&name()).await.unwrap();
    let key = DocKey::try_new(b"leer-doc".to_vec()).unwrap();
    col.upsert(DocumentWrite {
        collection: name(),
        doc_key: key.clone(),
        chunks: vec![IngestChunk {
            chunk_index: 0,
            section_id: "s0".to_string(),
            text: String::new(),
            vector: None,
            metadata: Default::default(),
            flags: RecordFlags::new(false, 0),
        }],
        source: ManifestSource {
            uri: "mem://leer".to_string(),
            mime: "text/plain".to_string(),
            pages: 1,
        },
        acl_labels: Default::default(),
        expected_version: ExpectedVersion::Any,
        embedding_fingerprint: Vec::new(),
        ingested_at_ms: 0,
    })
    .await
    .unwrap();
    let empty_report = db
        .delete_source(&name(), "mem://leer", false)
        .await
        .unwrap();
    assert_eq!(
        empty_report.disk_check,
        Some(DiskCheck::NotPossible(NotCheckable::TextTooShort)),
        "{empty_report:?}"
    );
    db.close().await.unwrap();
}

#[tokio::test]
async fn encrypted_store_is_not_checkable() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let datei = docs.path().join("geheim.txt");
    let canary = "verschluesselte-canary-marke-8x9y";
    std::fs::write(&datei, format!("Geheimer Inhalt: {canary}")).unwrap();

    let db = contextra::builder(data.path())
        .with_encryption_passphrase("streng-geheim-passphrase")
        .build()
        .await
        .unwrap();
    db.ingest_path(&name(), docs.path()).await.unwrap();

    let report = db
        .delete_source(&name(), datei.to_str().unwrap(), false)
        .await
        .unwrap();
    assert_eq!(report.stage, Some(EraseStage::Purged), "{report:?}");
    assert_eq!(
        report.disk_check,
        Some(DiskCheck::NotPossible(NotCheckable::Encrypted)),
        "{report:?}"
    );
    // Eine Bytesuche kann hier nichts sagen; den Beleg trägt das Siegel des Löschkerns
    // (`D-226`).
    let verify = db
        .verify_erased(Some(&name()), datei.to_str().unwrap())
        .await
        .unwrap();
    assert!(
        matches!(
            verify.evidence,
            ErasureEvidence::Purged {
                basis: PurgeBasis::Seal,
                ..
            }
        ),
        "{verify:?}"
    );
    assert_eq!(verify.stage, Some(EraseStage::Purged), "{verify:?}");
    db.close().await.unwrap();

    // Auch die Bytesuche ohne Passphrase erkennt den verschlüsselten Ordner (`keys.hdr`).
    assert!(scan_bytes(data.path(), canary).unwrap().encrypted);
}

#[test]
fn scan_bytes_rejects_empty_target() {
    let data = tempfile::tempdir().unwrap();
    let err = scan_bytes(data.path(), "").unwrap_err();
    assert!(matches!(err, ContextraError::InvalidInput(_)), "{err:?}");
}

/// L-04: `verify_erased` belegt nur, was Journal und Bestand hergeben. Ein Phantasieziel ist
/// unbekannt; eine lebende Datei gilt nie als gelöscht, auch nicht mit Leerzeilen am Ende.
#[tokio::test]
async fn verify_erased_folgt_dem_beleg_nicht_der_bytesuche() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let datei = docs.path().join("lebt.txt");
    std::fs::write(&datei, format!("Inhalt mit {CANARY}\n\n\n")).unwrap();
    let quelle = datei.to_str().unwrap();
    let db = contextra::open(data.path()).await.unwrap();
    db.ingest_path(&name(), docs.path()).await.unwrap();

    let phantasie = db.verify_erased(None, "/gibt/es/nicht").await.unwrap();
    assert_eq!(
        (phantasie.evidence, phantasie.stage),
        (ErasureEvidence::Unknown, None)
    );
    let lebt = db.verify_erased(Some(&name()), quelle).await.unwrap();
    assert_eq!((lebt.evidence, lebt.stage), (ErasureEvidence::Active, None));

    db.delete_source(&name(), quelle, true).await.unwrap();
    let weich = db.verify_erased(None, quelle).await.unwrap();
    assert_eq!(weich.stage, Some(EraseStage::Retired), "{weich:?}");

    db.purge().await.unwrap();
    let fort = db.verify_erased(None, quelle).await.unwrap();
    assert!(
        matches!(&fort.evidence, ErasureEvidence::Purged { erasure_id, .. } if erasure_id.len() == 32),
        "{fort:?}"
    );
    db.close().await.unwrap();

    // Der Beleg überlebt den Neustart; nach erneutem Einlesen lebt die Quelle wieder.
    let db = contextra::open(data.path()).await.unwrap();
    let fort = db.verify_erased(None, quelle).await.unwrap();
    assert_eq!(fort.stage, Some(EraseStage::Purged), "{fort:?}");
    db.ingest_path(&name(), docs.path()).await.unwrap();
    let lebt = db.verify_erased(None, quelle).await.unwrap();
    assert_eq!(lebt.evidence, ErasureEvidence::Active);
    db.close().await.unwrap();
}

/// L-11: Steht derselbe Text noch in einer anderen Quelle, ist das kein Rest der gelöschten.
#[tokio::test]
async fn geteilter_text_ist_kein_rest() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    for datei in ["a.txt", "b.txt"] {
        std::fs::write(docs.path().join(datei), format!("Gleicher Text {CANARY}")).unwrap();
    }
    let db = contextra::open(data.path()).await.unwrap();
    db.ingest_path(&name(), docs.path()).await.unwrap();
    let a = docs.path().join("a.txt");
    let report = db
        .delete_source(&name(), a.to_str().unwrap(), false)
        .await
        .unwrap();
    // Nach der Quelle konnte nicht gesucht werden: kein Rest, aber auch kein `Purged` (`B-862`).
    assert_eq!(report.stage, Some(EraseStage::Purging));
    assert_eq!(report.occurrences, 0, "{report:?}");
    assert_eq!(
        report.disk_check,
        Some(DiskCheck::NotPossible(NotCheckable::SharedText)),
        "{report:?}"
    );
    assert!(report.shared_marks > 0);
    db.close().await.unwrap();
}

/// L-10: Ableitungen halten die Löschung auf, bis der Aufrufer über sie entscheidet.
#[tokio::test]
async fn abgeleitete_dokumente_verlangen_eine_entscheidung() {
    use contextra::{ChunkRelations, DerivedPolicy, SourceEraseOptions};
    let data = tempfile::tempdir().unwrap();
    let db = contextra::open(data.path()).await.unwrap();
    let col = db.create_collection(name(), 0, b"").await.unwrap();
    let key = |s: &str| contextra::DocKey::try_new(s.as_bytes().to_vec()).unwrap();
    let anlegen = |doc: &'static str, aus: Option<&'static str>| {
        let relations = ChunkRelations {
            derived_from: aus.map(key).into_iter().collect(),
            ..ChunkRelations::default()
        };
        let mut chunk = IngestChunk {
            chunk_index: 0,
            section_id: "s".to_string(),
            text: format!("Inhalt von {doc}"),
            vector: None,
            metadata: Default::default(),
            flags: RecordFlags::new(false, 0),
        };
        relations.attach(&mut chunk).unwrap();
        col.upsert(DocumentWrite {
            collection: name(),
            doc_key: key(doc),
            chunks: vec![chunk],
            source: ManifestSource {
                uri: format!("mem://{doc}"),
                mime: "text/plain".to_string(),
                pages: 1,
            },
            acl_labels: Default::default(),
            expected_version: ExpectedVersion::Any,
            embedding_fingerprint: Vec::new(),
            ingested_at_ms: 0,
        })
    };
    anlegen("quelle", None).await.unwrap();
    anlegen("zusammenfassung", Some("quelle")).await.unwrap();
    anlegen("auszug", Some("zusammenfassung")).await.unwrap();

    for soft in [true, false] {
        let err = db
            .delete_source(&name(), "mem://quelle", soft)
            .await
            .unwrap_err();
        assert!(matches!(err, ContextraError::InvalidInput(_)), "{err:?}");
    }
    let mit = |derived| SourceEraseOptions {
        derived,
        confirm_keep_derived: derived == DerivedPolicy::Keep,
        ..SourceEraseOptions::default()
    };
    let kept = db
        .delete_source(&name(), "mem://zusammenfassung", mit(DerivedPolicy::Keep))
        .await
        .unwrap();
    assert_eq!((kept.derived_kept, kept.derived_erased), (1, 0));
    anlegen("zusammenfassung", Some("quelle")).await.unwrap();

    let alle = db
        .delete_source(&name(), "mem://quelle", mit(DerivedPolicy::Cascade))
        .await
        .unwrap();
    assert_eq!(alle.stage, Some(EraseStage::Purged));
    assert_eq!(alle.derived_erased, 2, "{alle:?}");
    db.close().await.unwrap();
    assert_eq!(occurrences(data.path(), "Inhalt von"), 0);
}

#[cfg(unix)]
#[tokio::test]
async fn verify_erased_meldet_hardlink_klone_nach_erase() {
    let data = tempfile::tempdir().unwrap();
    let clone_dir = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let canary = "hardlink-klon-canary-d193-9z8y";
    let datei = docs.path().join("klon_quelle.txt");
    std::fs::write(&datei, format!("Vertraulicher Text: {canary}")).unwrap();

    let db = contextra::builder(data.path()).build().await.unwrap();
    db.ingest_path(&name(), docs.path()).await.unwrap();
    db.close().await.unwrap();

    // Hardlink auf eine existierende Datei im Datenverzeichnis anlegen (simuliert Checkpoint-Klon).
    let mut target_file = None;
    let mut stack = vec![data.path().to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().and_then(|e| e.to_str()) == Some("sst") {
                target_file = Some(path);
                break;
            }
        }
        if target_file.is_some() {
            break;
        }
    }
    let linked_src = target_file.unwrap_or_else(|| data.path().join("MANIFEST"));
    let clone_path = clone_dir.path().join("segment_klon.bin");
    std::fs::hard_link(&linked_src, &clone_path).unwrap();

    let db = contextra::builder(data.path()).build().await.unwrap();
    let report = db
        .delete_source(&name(), datei.to_str().unwrap(), false)
        .await
        .unwrap();
    assert_eq!(report.stage, Some(EraseStage::Purged), "{report:?}");
    db.close().await.unwrap();

    // Im Klon-Verzeichnis ist der Inhalt noch vorhanden (Hardlink-Inode überlebt Unlink).
    let clone_scan = scan_bytes(clone_dir.path(), canary).unwrap();
    assert!(clone_scan.hits > 0, "{clone_scan:?}");

    // Besteht auf einer geprüften Datei in data_dir noch ein Hardlink (nlink > 1), wird er gemeldet.
    let active_file = std::fs::read_dir(data.path())
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.is_file())
        .expect("mindestens eine Datei in data_dir");
    let extra_link = clone_dir.path().join("aktiver_klon.bin");
    std::fs::hard_link(&active_file, &extra_link).unwrap();

    let verify = scan_bytes(data.path(), canary).unwrap();
    assert!(
        verify.hardlinked_files.contains(&active_file),
        "Hardlink auf {active_file:?} nicht gemeldet: {verify:?}"
    );
}

/// Legt einen Rest dorthin, wo das Inventar ihn zulässt (Temp-Name der Schlüsseldatei,
/// `B-571`) und nichts ihn räumt: Nur der Plattenscan kann ihn finden.
fn plant_residue(data_dir: &std::path::Path, text: &str) {
    std::fs::create_dir_all(data_dir.join("keys")).unwrap();
    std::fs::write(data_dir.join("keys/.subjects.kdb.0.0.tmp"), text).unwrap();
}

/// `D-222` Nr. 9: Findet der Plattenscan einen Rest, meldet niemand `Purged`.
#[tokio::test]
async fn gefundener_rest_ergibt_purging() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let text = format!("Notiz mit {CANARY} im Text, die als Rest liegen bleibt.");
    let datei = docs.path().join("geheim.txt");
    std::fs::write(&datei, &text).unwrap();

    let db = contextra::open(data.path()).await.unwrap();
    db.ingest_path(&name(), docs.path()).await.unwrap();
    plant_residue(data.path(), &text);

    let batch = db
        .erase_batch(&name(), vec![datei.to_str().unwrap().to_string()], false)
        .await
        .unwrap();
    assert!(batch.report.occurrences > 0, "{batch:?}");
    assert_eq!(batch.report.stage, Some(EraseStage::Purging), "{batch:?}");
    let detail = batch.sources[0].detail.as_ref().unwrap();
    assert_eq!(detail.stage, EraseStage::Purging);
    db.close().await.unwrap();
}

/// `B-744`: Findet der Plattenscan nach `purge` einen Rest, meldet `verify_erased` nicht
/// `Purged`.
#[tokio::test]
async fn rest_nach_purge_widerlegt_den_beleg() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let text = format!("Notiz mit {CANARY} im Text, die als Rest liegen bleibt.");
    let datei = docs.path().join("geheim.txt");
    std::fs::write(&datei, &text).unwrap();

    let db = contextra::open(data.path()).await.unwrap();
    db.ingest_path(&name(), docs.path()).await.unwrap();
    let source = datei.to_str().unwrap();
    db.delete_source(&name(), source, true).await.unwrap();
    plant_residue(data.path(), &text);

    let report = db.purge().await.unwrap();
    assert!(report.occurrences > 0, "{report:?}");
    assert_eq!(report.stage, Some(EraseStage::Purging), "{report:?}");
    let verify = db.verify_erased(Some(&name()), source).await.unwrap();
    assert_eq!(verify.evidence, ErasureEvidence::Pending, "{verify:?}");
    db.close().await.unwrap();
}

/// `B-747`: Bricht der Ablauf nach dem Purge und vor dem gespeicherten Scanbefund ab, darf der
/// Beleg nicht als `Purged` gelten. Den Absturz ersetzt hier ein Scan, der an einer nicht
/// lesbaren Datei scheitert. Die Kontrolle vor dem Purge endet, sobald alle Marken gefunden
/// sind, und erreicht `keys/` deshalb nicht.
#[cfg(unix)]
#[tokio::test]
async fn abgebrochener_scan_ergibt_nie_purged() {
    use std::os::unix::fs::PermissionsExt;

    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let text = format!("Notiz mit {CANARY} im Text, die als Rest liegen bleibt.");
    let datei = docs.path().join("geheim.txt");
    std::fs::write(&datei, &text).unwrap();

    let db = contextra::open(data.path()).await.unwrap();
    db.ingest_path(&name(), docs.path()).await.unwrap();
    let source = datei.to_str().unwrap();
    db.delete_source(&name(), source, true).await.unwrap();
    plant_residue(data.path(), &text);
    let rest = data.path().join("keys/.subjects.kdb.0.0.tmp");
    std::fs::set_permissions(&rest, std::fs::Permissions::from_mode(0o000)).unwrap();

    let abbruch = db.purge().await;
    std::fs::set_permissions(&rest, std::fs::Permissions::from_mode(0o600)).unwrap();
    assert!(
        abbruch.is_err(),
        "Scan lief trotz Sperre (root?): {abbruch:?}"
    );

    let verify = db.verify_erased(Some(&name()), source).await.unwrap();
    assert!(
        !matches!(verify.evidence, ErasureEvidence::Retired { .. }),
        "Abbruch schon vor dem Purge, der Test prüft nichts: {verify:?}"
    );
    assert_eq!(verify.evidence, ErasureEvidence::Unscanned, "{verify:?}");
    assert_eq!(verify.stage, Some(EraseStage::Purging), "{verify:?}");
    db.close().await.unwrap();

    // Nach dem Neustart kann kein Scan mehr folgen (die Marken sind mit dem Prozess fort):
    // Den Beleg trägt dann das Siegel des Löschkerns (`D-226`). Der eingeschleuste Rest muss
    // vorher weg: Ohne Scan findet ihn niemand, das Siegel prüft keine Inhalte.
    std::fs::remove_file(&rest).unwrap();
    let db = contextra::open(data.path()).await.unwrap();
    db.resume_erasures().await.unwrap();
    let verify = db.verify_erased(Some(&name()), source).await.unwrap();
    assert!(
        matches!(
            verify.evidence,
            ErasureEvidence::Purged {
                basis: PurgeBasis::Seal,
                ..
            }
        ),
        "{verify:?}"
    );
    db.close().await.unwrap();
}

/// `B-583`: `segment-loss/` hält nur leere Vermerke. Ein Rest dort verweigert das Siegel und
/// wird nie als `Purged` gemeldet.
#[tokio::test]
async fn rest_in_segment_loss_wird_nie_als_purged_gemeldet() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let text = format!("Notiz mit {CANARY} im Text, die als Rest liegen bleibt.");
    let datei = docs.path().join("geheim.txt");
    std::fs::write(&datei, &text).unwrap();

    let db = contextra::open(data.path()).await.unwrap();
    db.ingest_path(&name(), docs.path()).await.unwrap();
    let source = datei.to_str().unwrap();
    db.delete_source(&name(), source, true).await.unwrap();
    std::fs::create_dir_all(data.path().join("segment-loss")).unwrap();
    std::fs::write(data.path().join("segment-loss/rest.bin"), &text).unwrap();

    let err = db.purge().await.unwrap_err();
    assert!(err.to_string().contains("segment-loss/rest.bin"), "{err}");
    let verify = db.verify_erased(Some(&name()), source).await.unwrap();
    assert_eq!(verify.evidence, ErasureEvidence::Pending, "{verify:?}");
    db.close().await.unwrap();
}

/// Gestellte Uhr in Sekunden; Wanduhr und monotone Uhr getrennt.
#[derive(Default)]
struct Uhr {
    wand: AtomicU64,
    mono: AtomicU64,
}

impl Uhr {
    fn stelle(&self, wand_s: u64, mono_s: u64) {
        self.wand.store(wand_s, Ordering::SeqCst);
        self.mono.store(mono_s, Ordering::SeqCst);
    }
}

impl Clock for Uhr {
    fn now_unix_nanos(&self) -> u64 {
        self.wand.load(Ordering::SeqCst) * 1_000_000_000
    }
    fn monotonic_nanos(&self) -> u64 {
        self.mono.load(Ordering::SeqCst) * 1_000_000_000
    }
}

/// `INV-DELETE-5`: Weich Gelöschtes verschwindet spätestens zur Frist, ohne dass jemand `purge`
/// ruft; davor bleibt es liegen.
#[tokio::test]
async fn fristlauf_entfernt_weich_geloeschtes_bis_zur_frist() {
    const H: u64 = 3600;
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let datei = docs.path().join("geheim.txt");
    std::fs::write(&datei, format!("Notiz mit {CANARY} im Text.")).unwrap();
    let source = datei.to_str().unwrap();
    let uhr = Arc::new(Uhr::default());
    uhr.stelle(1000 * H, 0);
    let db = oeffnen(data.path(), &uhr).await;
    db.ingest_path(&name(), docs.path()).await.unwrap();

    let mut plan = PurgeSchedule::with_clock(PurgeDeadline::Regulated, uhr.clone());
    assert_eq!(plan.interval(), Duration::from_secs(12 * H));
    // Ohne Zurückgezogenes läuft nichts.
    assert_eq!(plan.run_if_due(&db).await.unwrap(), None);

    db.delete_source(&name(), source, true).await.unwrap();
    uhr.stelle(1011 * H, 11 * H);
    assert_eq!(plan.run_if_due(&db).await.unwrap(), None);
    let davor = db.verify_erased(Some(&name()), source).await.unwrap();
    assert_eq!(davor.stage, Some(EraseStage::Retired), "{davor:?}");
    let doctor = db.doctor().await.unwrap();
    assert_eq!(
        (doctor.retired_records, doctor.oldest_retired_at_ms),
        (1, Some(1000 * H * 1000)),
        "{doctor:?}"
    );

    // Verstellte Uhr: Rückwärts gilt als fällig. Stehende Wanduhr: Die monotone zählt.
    uhr.stelle(999 * H, 11 * H);
    assert!(plan.is_due(&db).await.unwrap());
    uhr.stelle(1000 * H, 22 * H);
    assert!(!plan.is_due(&db).await.unwrap());
    uhr.stelle(1000 * H, 23 * H);
    assert!(plan.is_due(&db).await.unwrap());

    uhr.stelle(1012 * H, 12 * H);
    let lauf = plan.run_if_due(&db).await.unwrap().unwrap();
    assert_eq!(
        (lauf.stage, lauf.chunks),
        (Some(EraseStage::Purged), 1),
        "{lauf:?}"
    );
    assert_eq!(db.doctor().await.unwrap().retired_records, 0);

    db.close().await.unwrap();
    assert_eq!(occurrences(data.path(), CANARY), 0);
}

/// `L-4`: Nach einer Verdichtung ist der Retire-Zeitpunkt unbekannt; die alte Fassung gilt
/// als fällig und bleibt nicht unbemerkt liegen.
#[tokio::test]
async fn frist_nach_verdichtung_ist_sofort_faellig() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let datei = docs.path().join("geheim.txt");
    std::fs::write(&datei, format!("Notiz mit {CANARY} im Text.")).unwrap();
    std::fs::write(docs.path().join("bleibt.txt"), "Dieser Inhalt bleibt.").unwrap();
    let uhr = Arc::new(Uhr::default());
    uhr.stelle(T0, 0);
    let db = oeffnen(data.path(), &uhr).await;
    db.ingest_path(&name(), docs.path()).await.unwrap();
    db.delete_source(&name(), datei.to_str().unwrap(), true)
        .await
        .unwrap();
    assert!(db.compact_now(&name()).await.unwrap());
    db.close().await.unwrap();

    let db = oeffnen(data.path(), &uhr).await;
    let doctor = db.doctor().await.unwrap();
    assert!(doctor.retired_age_unknown > 0, "{doctor:?}");
    let mut plan = PurgeSchedule::with_clock(PurgeDeadline::Regulated, uhr.clone());
    let lauf = plan.run_if_due(&db).await.unwrap().unwrap();
    assert_eq!(lauf.stage, Some(EraseStage::Purged), "{lauf:?}");
    assert_eq!(db.doctor().await.unwrap().retired_records, 0);
    assert_eq!(plan.run_if_due(&db).await.unwrap(), None);
    db.close().await.unwrap();
    assert_eq!(occurrences(data.path(), CANARY), 0);
}

/// `B-594` (F1): Im verschlüsselten Store bleibt das Segment, das sich das gelöschte Dokument
/// mit einem anderen teilt, lesbar: `Purged` gelingt im selben Prozess, mit und ohne Vektoren.
#[tokio::test]
async fn verschluesselt_purged_bei_geteiltem_segment() {
    const PASS: &str = "streng-geheim-passphrase";
    for dim in [0_u32, 4] {
        let data = tempfile::tempdir().unwrap();
        let open = || {
            contextra::builder(data.path())
                .with_encryption_passphrase(PASS)
                .build()
        };
        let db = open().await.unwrap();
        let col = db.create_collection(name(), dim, b"").await.unwrap();
        for (doc, text) in [
            ("/akten/weg", "Akte alpha wegwerfen"),
            ("/akten/bleibt", "Akte beta behalten"),
        ] {
            col.upsert(DocumentWrite {
                collection: name(),
                doc_key: DocKey::try_new(doc.as_bytes().to_vec()).unwrap(),
                chunks: vec![IngestChunk {
                    chunk_index: 0,
                    section_id: "s".to_string(),
                    text: text.to_string(),
                    vector: (dim > 0).then(|| vec![0.5; dim as usize]),
                    metadata: Default::default(),
                    flags: RecordFlags::new(false, 0),
                }],
                source: ManifestSource {
                    uri: doc.to_string(),
                    mime: "text/plain".to_string(),
                    pages: 1,
                },
                acl_labels: Default::default(),
                expected_version: ExpectedVersion::Any,
                embedding_fingerprint: Vec::new(),
                ingested_at_ms: 0,
            })
            .await
            .unwrap();
        }

        let report = db
            .delete_source(&name(), "/akten/weg", false)
            .await
            .unwrap();
        assert_eq!(report.stage, Some(EraseStage::Purged), "{dim}: {report:?}");
        let verify = db.verify_erased(Some(&name()), "/akten/weg").await.unwrap();
        assert!(
            matches!(
                verify.evidence,
                ErasureEvidence::Purged {
                    basis: PurgeBasis::Seal,
                    ..
                }
            ),
            "{verify:?}"
        );
        db.close().await.unwrap();

        let db = open().await.unwrap();
        let hits = db.search_text(&name(), "Akte", 5).await.unwrap().hits;
        assert_eq!(hits.len(), 1, "{dim}: {hits:?}");
        assert_eq!(hits[0].source, "/akten/bleibt");
        db.close().await.unwrap();
    }
}

const STUNDE: u64 = 3600;
/// Fester Beginn der gestellten Zeit (Sekunden seit 1970), weit nach null.
const T0: u64 = 500_000 * STUNDE;

async fn oeffnen(data: &Path, uhr: &Arc<Uhr>) -> contextra::Contextra {
    contextra::builder(data)
        .with_clock(uhr.clone())
        .build()
        .await
        .unwrap()
}

/// `L-4`: Die Frist zählt ab dem Retire-Commit, auch über Neustarts. Ein neuer Prozess bereinigt
/// Junges nicht und Fälliges beim ersten Aufruf, weich Gelöschtes wie Altfassungen.
#[tokio::test]
async fn frist_zaehlt_ab_dem_zurueckziehen_auch_nach_neustart() {
    // Weich gelöscht oder überschrieben; Klartext oder verschlüsselt. Nach dem Retire: sauber
    // geschlossen, ohne Schließen (WAL-Replay) oder mit einer anderen Löschung, die den WAL
    // schneidet.
    for fall in 0..6_u32 {
        let (upsert, encrypted) = (fall % 2 == 1, fall >= 4);
        let data = tempfile::tempdir().unwrap();
        let docs = tempfile::tempdir().unwrap();
        let datei = docs.path().join("geheim.txt");
        std::fs::write(&datei, format!("Notiz mit {CANARY} im Text.")).unwrap();
        let andere = docs.path().join("andere.txt");
        std::fs::write(&andere, "Anderes Dokument.").unwrap();
        let uhr = Arc::new(Uhr::default());
        let open = || async {
            let builder = contextra::builder(data.path()).with_clock(uhr.clone());
            let builder = if encrypted {
                builder.with_encryption_passphrase("streng-geheim-passphrase")
            } else {
                builder
            };
            builder.build().await.unwrap()
        };
        uhr.stelle(T0, 0);
        let db = open().await;
        db.ingest_path(&name(), docs.path()).await.unwrap();
        // Das Alter zählt ab dem Zurückziehen, nicht ab dem Anlegen.
        uhr.stelle(T0 + 100 * STUNDE, 100 * STUNDE);
        if upsert {
            std::fs::write(&datei, "Neue Fassung ohne Marke.").unwrap();
            db.ingest_path(&name(), docs.path()).await.unwrap();
        } else {
            db.delete_source(&name(), datei.to_str().unwrap(), true)
                .await
                .unwrap();
        }
        let weg = T0 + 100 * STUNDE;
        uhr.stelle(weg + STUNDE, 101 * STUNDE);
        match fall / 2 {
            1 => drop(db),
            0 => db.close().await.unwrap(),
            _ => {
                db.delete_source(&name(), andere.to_str().unwrap(), false)
                    .await
                    .unwrap();
                db.close().await.unwrap();
            }
        }

        // Neustart: noch nicht fällig (Frist 24 h, Lauf ab 12 h).
        uhr.stelle(weg + 2 * STUNDE, 0);
        let db = open().await;
        let doctor = db.doctor().await.unwrap();
        assert_eq!(
            (doctor.retired_records, doctor.oldest_retired_at_ms),
            (1, Some(weg * 1000)),
            "{fall}: {doctor:?}"
        );
        let mut plan = PurgeSchedule::with_clock(PurgeDeadline::Regulated, uhr.clone());
        assert_eq!(plan.run_if_due(&db).await.unwrap(), None, "{fall}");
        db.close().await.unwrap();
        assert_eq!(occurrences(data.path(), CANARY) > 0, !encrypted, "{fall}");

        // Neustart nach der halben Frist: fällig beim ersten Aufruf.
        uhr.stelle(weg + 12 * STUNDE, 0);
        let db = open().await;
        let mut plan = PurgeSchedule::with_clock(PurgeDeadline::Regulated, uhr.clone());
        let lauf = plan.run_if_due(&db).await.unwrap().unwrap();
        assert_eq!(
            (lauf.stage, lauf.chunks),
            (Some(EraseStage::Purged), 1),
            "{fall}: {lauf:?}"
        );
        assert_eq!(plan.run_if_due(&db).await.unwrap(), None, "{fall}");
        assert_eq!(db.doctor().await.unwrap().retired_records, 0, "{fall}");
        db.close().await.unwrap();
        assert_eq!(occurrences(data.path(), CANARY), 0, "{fall}");
    }
}

/// `B-763`: Ein Dokument mit eigenem `DocKey` wird nie als „unbekannt“ abgetan, ohne zu sagen,
/// was nicht geprüft werden konnte; unter seinem Schlüssel ist der Beleg auffindbar.
#[tokio::test]
async fn verify_erased_bei_eigenem_dokumentschluessel() {
    let data = tempfile::tempdir().unwrap();
    let db = contextra::open(data.path()).await.unwrap();
    let col = db.create_collection(name(), 0, &[]).await.unwrap();
    col.upsert(DocumentWrite {
        collection: name(),
        doc_key: DocKey::try_new(b"eigener-schluessel".to_vec()).unwrap(),
        chunks: vec![IngestChunk {
            chunk_index: 0,
            section_id: "s".to_string(),
            text: "Akte mit eigenem Schluessel".to_string(),
            vector: None,
            metadata: Default::default(),
            flags: RecordFlags::new(false, 0),
        }],
        source: ManifestSource {
            uri: "mem://akte".to_string(),
            mime: "text/plain".to_string(),
            pages: 1,
        },
        acl_labels: Default::default(),
        expected_version: ExpectedVersion::Any,
        embedding_fingerprint: Vec::new(),
        ingested_at_ms: 0,
    })
    .await
    .unwrap();

    let leer = db.verify_erased(Some(&name()), "mem://akte").await.unwrap();
    assert!(!leer.unchecked_own_keys, "{leer:?}");
    assert_eq!(leer.evidence, ErasureEvidence::Active, "{leer:?}");

    let report = db
        .delete_source(&name(), "mem://akte", false)
        .await
        .unwrap();
    assert_eq!(report.stage, Some(EraseStage::Purged), "{report:?}");

    let nach_uri = db.verify_erased(Some(&name()), "mem://akte").await.unwrap();
    assert_eq!(nach_uri.evidence, ErasureEvidence::Unknown, "{nach_uri:?}");
    assert_eq!(nach_uri.stage, None, "{nach_uri:?}");
    assert!(nach_uri.unchecked_own_keys, "{nach_uri:?}");

    let nach_key = db
        .verify_erased(Some(&name()), "eigener-schluessel")
        .await
        .unwrap();
    assert!(
        matches!(nach_key.evidence, ErasureEvidence::Purged { .. }),
        "{nach_key:?}"
    );
    db.close().await.unwrap();
}

/// `B-767`: Der Scan eines Stapels sagt nichts über ein Dokument, für das dieser Aufruf keine
/// Marke hatte. A ist früher nach dem Purge und vor dem Befund abgebrochen.
#[cfg(unix)]
#[tokio::test]
async fn stapel_ohne_eigene_marke_nennt_kein_content_scan() {
    use std::os::unix::fs::PermissionsExt;

    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let a = docs.path().join("a.txt");
    let text = format!("Notiz mit {CANARY} im Text, die als Rest liegen bleibt.");
    std::fs::write(&a, &text).unwrap();

    let db = contextra::open(data.path()).await.unwrap();
    db.ingest_path(&name(), docs.path()).await.unwrap();
    let a = a.to_str().unwrap().to_string();
    db.delete_source(&name(), &a, true).await.unwrap();
    plant_residue(data.path(), &text);
    let rest = data.path().join("keys/.subjects.kdb.0.0.tmp");
    std::fs::set_permissions(&rest, std::fs::Permissions::from_mode(0o000)).unwrap();
    let abbruch = db.purge().await;
    assert!(
        abbruch.is_err(),
        "Scan lief trotz Sperre (root?): {abbruch:?}"
    );
    std::fs::remove_file(&rest).unwrap();
    let verify = db.verify_erased(Some(&name()), &a).await.unwrap();
    assert_eq!(verify.evidence, ErasureEvidence::Unscanned, "{verify:?}");

    let b = docs.path().join("b.txt");
    std::fs::write(&b, "Ganz anderer Inhalt: Quittenmarmelade im Kellerregal.").unwrap();
    db.ingest_path(&name(), &b).await.unwrap();
    let b = b.to_str().unwrap().to_string();
    let batch = db
        .erase_batch(&name(), vec![a.clone(), b.clone()], false)
        .await
        .unwrap();
    assert!(batch.sources[1].outcome.is_ok(), "{batch:?}");

    let verify = db.verify_erased(Some(&name()), &b).await.unwrap();
    assert!(
        matches!(
            verify.evidence,
            ErasureEvidence::Purged {
                basis: PurgeBasis::ContentScan,
                ..
            }
        ),
        "Positivkontrolle: {verify:?}"
    );
    let verify = db.verify_erased(Some(&name()), &a).await.unwrap();
    assert_eq!(verify.evidence, ErasureEvidence::Unscanned, "{verify:?}");
    db.close().await.unwrap();
}

/// `B-767`: Sind alle Marken eines Dokuments durch gespeicherte Quellen gedeckt, wurde nach
/// ihm nicht gesucht, auch wenn der Scan der übrigen sauber ist.
#[tokio::test]
async fn purge_nennt_fuer_geteilten_text_kein_content_scan() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let geteilt = "Gleichlautender Absatz ueber die Quittenmarmelade im Kellerregal.";
    let [a, lebt, b] = ["a.txt", "lebt.txt", "b.txt"].map(|n| docs.path().join(n));
    std::fs::write(&a, geteilt).unwrap();
    std::fs::write(&lebt, geteilt).unwrap();
    std::fs::write(&b, format!("Notiz mit {CANARY}, die nur hier steht.")).unwrap();

    let db = contextra::open(data.path()).await.unwrap();
    db.ingest_path(&name(), docs.path()).await.unwrap();
    let (a, b) = (a.to_str().unwrap(), b.to_str().unwrap());
    db.delete_source(&name(), a, true).await.unwrap();
    db.delete_source(&name(), b, true).await.unwrap();
    let report = db.purge().await.unwrap();
    assert!(report.shared_marks > 0, "Aufbau prüft nichts: {report:?}");
    assert!(
        matches!(report.disk_check, Some(DiskCheck::Clean { .. })),
        "Aufbau prüft nichts: {report:?}"
    );

    let verify = db.verify_erased(Some(&name()), b).await.unwrap();
    assert!(
        matches!(
            verify.evidence,
            ErasureEvidence::Purged {
                basis: PurgeBasis::ContentScan,
                ..
            }
        ),
        "Positivkontrolle: {verify:?}"
    );
    let verify = db.verify_erased(Some(&name()), a).await.unwrap();
    assert_eq!(verify.evidence, ErasureEvidence::Unscanned, "{verify:?}");
    db.close().await.unwrap();
}

/// `B-862`: Konnte der Scan eines Klartextspeichers nach dem Dokument nicht suchen, meldet die
/// Löschung nicht mehr als der Beleg.
#[tokio::test]
async fn nicht_pruefbarer_scan_meldet_nicht_purged() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    for datei in ["a.txt", "b.txt"] {
        std::fs::write(docs.path().join(datei), format!("Gleicher Text {CANARY}")).unwrap();
    }
    let db = contextra::open(data.path()).await.unwrap();
    db.ingest_path(&name(), docs.path()).await.unwrap();
    let a = docs.path().join("a.txt");
    let a = a.to_str().unwrap();

    let batch = db
        .erase_batch(&name(), vec![a.to_string()], false)
        .await
        .unwrap();
    let verify = db.verify_erased(Some(&name()), a).await.unwrap();
    assert_eq!(verify.evidence, ErasureEvidence::Unscanned, "{verify:?}");
    assert_eq!(batch.report.stage, verify.stage, "{batch:?}");
    let detail = batch.sources[0].detail.as_ref().unwrap();
    assert_eq!(detail.stage, EraseStage::Purging, "{batch:?}");

    // Die Wiederholung findet nichts mehr zu löschen und behauptet ebenfalls nicht mehr.
    if let Ok(report) = db.delete_source(&name(), a, false).await {
        assert_ne!(report.stage, Some(EraseStage::Purged), "{report:?}");
    }
    db.close().await.unwrap();
}

/// `D-229` Nr. 2: Im verschlüsselten neuen Store steht die URI in keinem Schlüssel; Löschen und
/// Nachweis über die Quelle finden das Dokument auch nach dem logischen Löschen und Neustart.
/// Ein `install.key` im Klartext entsteht nicht (`#A3`).
#[tokio::test]
async fn verschluesselter_store_fuehrt_die_quelle_unter_einem_mac() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let datei = docs.path().join("qwurikanarie4t1z.txt");
    std::fs::write(&datei, format!("Notiz mit {CANARY} im Text.")).unwrap();
    let quelle = datei.to_str().unwrap();
    let open = || {
        contextra::builder(data.path())
            .with_encryption_passphrase("test-passphrase")
            .build()
    };

    let db = open().await.unwrap();
    db.ingest_path(&name(), docs.path()).await.unwrap();
    let col = db.collection(&name()).await.unwrap();
    let principal = contextra::Principal::for_tenant(col.tenant());
    let sources = col.sources(&principal).unwrap();
    assert_eq!(sources.len(), 1, "{sources:?}");
    let (key, source) = &sources[0];
    assert!(source.uri.ends_with("qwurikanarie4t1z.txt"), "{source:?}");
    let key = std::str::from_utf8(key.as_bytes()).unwrap();
    assert_eq!(key.len(), 64, "{key}");
    assert!(!key.contains("qwurikanarie4t1z"), "{key}");
    assert!(!data.path().join("install.key").exists());
    drop(col);

    let report = db.delete_source(&name(), quelle, true).await.unwrap();
    assert_eq!(report.stage, Some(EraseStage::Retired), "{report:?}");
    db.close().await.unwrap();

    let db = open().await.unwrap();
    let report = db.delete_source(&name(), quelle, false).await.unwrap();
    assert_eq!(report.stage, Some(EraseStage::Purged), "{report:?}");
    let verify = db.verify_erased(None, quelle).await.unwrap();
    assert_eq!(verify.stage, Some(EraseStage::Purged), "{verify:?}");
    db.close().await.unwrap();
}

/// `AP5`: Die freien Fassadenfunktionen `store_id`, `proof_verifying_key`, `deletion_proof`
/// und `verify_deletion_proof` liefern und prüfen den signierten `DeletionProofV4` auch
/// extern ohne geöffnete Datenbank (`I-FAS-2`-konform).
#[tokio::test]
async fn ap5_fassade_beleg_und_externes_verify_deletion_proof() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let datei = docs.path().join("beleg_quelle.txt");
    std::fs::write(&datei, format!("Vertraulicher Inhalt mit {CANARY}")).unwrap();
    let quelle = datei.to_str().unwrap();

    let db = contextra::builder(data.path())
        .with_encryption_passphrase("ap5-fassade-passphrase")
        .build()
        .await
        .unwrap();
    db.ingest_path(&name(), docs.path()).await.unwrap();

    let sid = contextra::store_id(&db);
    let vk = contextra::proof_verifying_key(&db).await.unwrap();
    let doctor = db.doctor().await.unwrap();
    assert_eq!(doctor.store_id, sid);
    assert_eq!(doctor.proof_verifying_key, Some(vk));

    let report = db.delete_source(&name(), quelle, false).await.unwrap();
    assert_eq!(report.stage, Some(EraseStage::Purged), "{report:?}");

    let proof_bytes = contextra::deletion_proof(&db, &name(), quelle)
        .await
        .unwrap()
        .expect("verschlüsselter v2-Store muss DeletionProofV4 liefern");
    assert!(proof_bytes.len() >= 271, "len={}", proof_bytes.len());
    db.close().await.unwrap();

    // Externe Prüfung ohne geöffnete Datenbank.
    let verified = contextra::verify_deletion_proof(&proof_bytes, &vk, &sid).unwrap();
    let claim = verified.claim();
    assert_eq!(claim.store_id, sid);
    assert_ne!(claim.guarantee_flags & contextra::GUARANTEE_GATED, 0);
    assert_ne!(claim.guarantee_flags & contextra::GUARANTEE_PURGED, 0);
    assert_ne!(
        claim.guarantee_flags & contextra::GUARANTEE_CRYPTO_ERASED,
        0
    );

    // Negative Prüfungen: Manipulation, fremder Schlüssel, fremde store_id.
    let mut tampered = proof_bytes.clone();
    let last = tampered.len() - 1;
    tampered[last] ^= 0x01;
    assert!(contextra::verify_deletion_proof(&tampered, &vk, &sid).is_err());

    let mut wrong_vk = vk;
    wrong_vk[0] ^= 0xFF;
    assert!(contextra::verify_deletion_proof(&proof_bytes, &wrong_vk, &sid).is_err());

    let mut wrong_sid = sid;
    wrong_sid[0] ^= 0xFF;
    assert!(contextra::verify_deletion_proof(&proof_bytes, &vk, &wrong_sid).is_err());
}

/// `B-764`: `Contextra::purge()` entfernt abgelaufene Löschbelege (`erase-receipt:`) und
/// Löschnachweise (`erase-proof:`) physisch; danach meldet `verify_erased` ehrlich `Unknown`.
#[tokio::test]
async fn b764_purge_entfernt_abgelaufene_belege() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let datei = docs.path().join("ttl_quelle.txt");
    std::fs::write(&datei, format!("Vertrauliche Akte {CANARY}")).unwrap();
    let quelle = datei.to_str().unwrap();

    let uhr = Arc::new(Uhr::default());
    uhr.stelle(T0, 0);
    let erasure_cfg = contextra::ErasureConfig {
        receipt_retention: Some(Duration::from_secs(60)),
        ..contextra::ErasureConfig::default()
    };

    let db = contextra::builder(data.path())
        .with_encryption_passphrase("b764-fassade-passphrase")
        .with_clock(uhr.clone())
        .with_erasure_config(erasure_cfg)
        .build()
        .await
        .unwrap();
    db.ingest_path(&name(), docs.path()).await.unwrap();
    let report = db.delete_source(&name(), quelle, false).await.unwrap();
    assert_eq!(report.stage, Some(EraseStage::Purged), "{report:?}");

    // Vor Fristablauf (+30 s) bleiben Beleg und Proof erhalten.
    uhr.stelle(T0 + 30, 30);
    db.purge().await.unwrap();
    let vor = db.verify_erased(Some(&name()), quelle).await.unwrap();
    assert_eq!(vor.stage, Some(EraseStage::Purged), "{vor:?}");
    assert!(
        contextra::deletion_proof(&db, &name(), quelle)
            .await
            .unwrap()
            .is_some(),
        "Proof darf vor Fristablauf nicht entfernt werden"
    );

    // Nach Fristablauf (+120 s) entfernt `purge()` Beleg und Proof physisch.
    uhr.stelle(T0 + 120, 120);
    db.purge().await.unwrap();
    let nach = db.verify_erased(Some(&name()), quelle).await.unwrap();
    assert_eq!(nach.evidence, ErasureEvidence::Unknown, "{nach:?}");
    assert_eq!(nach.stage, None, "{nach:?}");
    assert!(
        contextra::deletion_proof(&db, &name(), quelle)
            .await
            .unwrap()
            .is_none(),
        "Proof muss nach Fristablauf entfernt sein"
    );
    db.close().await.unwrap();
}

/// `B-765`: `DerivedPolicy::Keep` ohne `confirm_keep_derived = true` wird überall mit
/// `PolicyViolation` abgewiesen; mit Bestätigung gelingt das Behalten der Ableitung.
#[tokio::test]
async fn b765_keep_derived_ohne_bestaetigung_ist_policy_violation() {
    use contextra::{ChunkRelations, DerivedPolicy, SourceEraseOptions};

    let data = tempfile::tempdir().unwrap();
    let db = contextra::open(data.path()).await.unwrap();
    let col = db.create_collection(name(), 0, b"").await.unwrap();
    let key = |s: &str| DocKey::try_new(s.as_bytes().to_vec()).unwrap();

    for (doc, parent) in [("q1", None), ("d1", Some("q1"))] {
        let relations = ChunkRelations {
            derived_from: parent.map(key).into_iter().collect(),
            ..ChunkRelations::default()
        };
        let mut chunk = IngestChunk {
            chunk_index: 0,
            section_id: "s".to_string(),
            text: format!("B765 Inhalt von {doc}"),
            vector: None,
            metadata: Default::default(),
            flags: RecordFlags::new(false, 0),
        };
        relations.attach(&mut chunk).unwrap();
        col.upsert(DocumentWrite {
            collection: name(),
            doc_key: key(doc),
            chunks: vec![chunk],
            source: ManifestSource {
                uri: format!("mem://{doc}"),
                mime: "text/plain".to_string(),
                pages: 1,
            },
            acl_labels: Default::default(),
            expected_version: ExpectedVersion::Any,
            embedding_fingerprint: Vec::new(),
            ingested_at_ms: 0,
        })
        .await
        .unwrap();
    }

    let unconfirmed = SourceEraseOptions {
        derived: DerivedPolicy::Keep,
        confirm_keep_derived: false,
        ..SourceEraseOptions::default()
    };

    let err_del = db
        .delete_source(&name(), "mem://q1", unconfirmed.clone())
        .await
        .unwrap_err();
    assert!(
        matches!(err_del, ContextraError::PolicyViolation(_)),
        "delete_source ohne Bestätigung: {err_del:?}"
    );

    let err_batch = db
        .erase_batch(&name(), vec!["mem://q1".to_string()], unconfirmed.clone())
        .await
        .unwrap_err();
    assert!(
        matches!(err_batch, ContextraError::PolicyViolation(_)),
        "erase_batch ohne Bestätigung: {err_batch:?}"
    );

    let err_drop = contextra::drop_collection(&db, &name(), unconfirmed.clone())
        .await
        .unwrap_err();
    assert!(
        matches!(err_drop, ContextraError::PolicyViolation(_)),
        "drop_collection ohne Bestätigung: {err_drop:?}"
    );

    let err_tenant = contextra::erase_tenant(&db, unconfirmed).await.unwrap_err();
    assert!(
        matches!(err_tenant, ContextraError::PolicyViolation(_)),
        "erase_tenant ohne Bestätigung: {err_tenant:?}"
    );

    // Mit ausdrücklicher Bestätigung wird die Quelle gelöscht und die Ableitung behalten.
    let confirmed = SourceEraseOptions {
        derived: DerivedPolicy::Keep,
        confirm_keep_derived: true,
        ..SourceEraseOptions::default()
    };
    let report = db
        .delete_source(&name(), "mem://q1", confirmed)
        .await
        .unwrap();
    assert_eq!(report.stage, Some(EraseStage::Purged), "{report:?}");
    assert_eq!((report.derived_kept, report.derived_erased), (1, 0));
    db.close().await.unwrap();
}

/// `AP6`: Freie Fassadenfunktionen `drop_collection` und `erase_tenant` löschen physisch,
/// schützen `"default"` bei `drop_collection`, melden niemals fälschlich `DiskCheck::Clean`
/// und kennzeichnen verschlüsselte Stores ehrlich als `NotCheckable::Encrypted`.
#[tokio::test]
async fn ap6_fassade_drop_collection_und_erase_tenant() {
    use contextra::{ErasureReason, SourceEraseOptions};

    let data = tempfile::tempdir().unwrap();
    let default_col = CollectionName::try_new("default".to_string()).unwrap();
    let projekte = CollectionName::try_new("projekte".to_string()).unwrap();
    let archiv = CollectionName::try_new("archiv".to_string()).unwrap();

    let db = contextra::open(data.path()).await.unwrap();
    for (col_name, id, canary) in [
        (&default_col, "def1", "ap6-default-kanarie-1111"),
        (&projekte, "prj1", "ap6-projekte-kanarie-2222"),
        (&archiv, "arc1", "ap6-archiv-kanarie-3333"),
    ] {
        let col = db
            .create_collection(col_name.clone(), 0, b"")
            .await
            .unwrap();
        col.upsert(DocumentWrite {
            collection: col_name.clone(),
            doc_key: DocKey::try_new(id.as_bytes().to_vec()).unwrap(),
            chunks: vec![IngestChunk {
                chunk_index: 0,
                section_id: "s0".to_string(),
                text: format!("Vertraulicher Text {canary}"),
                vector: None,
                metadata: Default::default(),
                flags: RecordFlags::new(false, 0),
            }],
            source: ManifestSource {
                uri: format!("mem://{id}"),
                mime: "text/plain".to_string(),
                pages: 1,
            },
            acl_labels: Default::default(),
            expected_version: ExpectedVersion::Any,
            embedding_fingerprint: Vec::new(),
            ingested_at_ms: 0,
        })
        .await
        .unwrap();
    }

    // `"default"` darf nicht einzeln gedroppt werden.
    let err_default = contextra::drop_collection(&db, &default_col, SourceEraseOptions::default())
        .await
        .unwrap_err();
    assert!(
        matches!(err_default, ContextraError::InvalidInput(_)),
        "{err_default:?}"
    );

    // Einzelne Collection droppen: physisch entfernt, übrige unberührt, nie `DiskCheck::Clean`.
    let dropped = contextra::drop_collection(
        &db,
        &projekte,
        SourceEraseOptions {
            reason: ErasureReason::OperatorAction,
            ..SourceEraseOptions::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(dropped.stage, Some(EraseStage::Purged), "{dropped:?}");
    assert!(dropped.chunks >= 1, "{dropped:?}");
    assert!(
        !matches!(dropped.disk_check, Some(DiskCheck::Clean { .. })),
        "{dropped:?}"
    );
    let remaining = db.collections().await.unwrap();
    assert!(!remaining.contains(&projekte), "{remaining:?}");
    assert!(remaining.contains(&default_col), "{remaining:?}");
    assert!(remaining.contains(&archiv), "{remaining:?}");

    // Gesamten Mandanten löschen (inkl. `"default"` und `"archiv"`).
    let tenant_report = contextra::erase_tenant(
        &db,
        SourceEraseOptions {
            reason: ErasureReason::TenantOffboarding,
            ..SourceEraseOptions::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(
        tenant_report.stage,
        Some(EraseStage::Purged),
        "{tenant_report:?}"
    );
    assert!(
        !matches!(tenant_report.disk_check, Some(DiskCheck::Clean { .. })),
        "{tenant_report:?}"
    );
    assert!(db.collections().await.unwrap().is_empty());
    db.close().await.unwrap();

    assert_eq!(occurrences(data.path(), "ap6-projekte-kanarie-2222"), 0);
    assert_eq!(occurrences(data.path(), "ap6-default-kanarie-1111"), 0);
    assert_eq!(occurrences(data.path(), "ap6-archiv-kanarie-3333"), 0);

    // Verschlüsselter Store meldet ehrlich `NotCheckable::Encrypted`.
    let enc_dir = tempfile::tempdir().unwrap();
    let enc_db = contextra::builder(enc_dir.path())
        .with_encryption_passphrase("ap6-enc-passphrase-mindestens-32-bytes")
        .build()
        .await
        .unwrap();
    let col = enc_db
        .create_collection(projekte.clone(), 0, b"")
        .await
        .unwrap();
    col.upsert(DocumentWrite {
        collection: projekte.clone(),
        doc_key: DocKey::try_new(b"enc1".to_vec()).unwrap(),
        chunks: vec![IngestChunk {
            chunk_index: 0,
            section_id: "s0".to_string(),
            text: "Verschluesselter Text".to_string(),
            vector: None,
            metadata: Default::default(),
            flags: RecordFlags::new(false, 0),
        }],
        source: ManifestSource {
            uri: "mem://enc1".to_string(),
            mime: "text/plain".to_string(),
            pages: 1,
        },
        acl_labels: Default::default(),
        expected_version: ExpectedVersion::Any,
        embedding_fingerprint: Vec::new(),
        ingested_at_ms: 0,
    })
    .await
    .unwrap();
    let enc_drop = contextra::drop_collection(&enc_db, &projekte, SourceEraseOptions::default())
        .await
        .unwrap();
    assert_eq!(enc_drop.stage, Some(EraseStage::Purged), "{enc_drop:?}");
    assert_eq!(
        enc_drop.disk_check,
        Some(DiskCheck::NotPossible(NotCheckable::Encrypted)),
        "{enc_drop:?}"
    );
    enc_db.close().await.unwrap();
}

/// `B-778`: Eine Quelle kann mehrere Dokumente tragen; Vorschau und Löschen erfassen alle.
#[tokio::test]
async fn quelle_mit_mehreren_dokumenten_wird_ganz_geloescht() {
    for passphrase in [None, Some("b778-passphrase")] {
        let data = tempfile::tempdir().unwrap();
        let mut builder = contextra::builder(data.path());
        if let Some(passphrase) = passphrase {
            builder = builder.with_encryption_passphrase(passphrase);
        }
        let db = builder.build().await.unwrap();
        let col = db.create_collection(name(), 0, b"").await.unwrap();
        let quelle = "mem://doppelt";
        for (key, text) in [("eins", CANARY), ("zwei", ALT)] {
            col.upsert(DocumentWrite {
                collection: name(),
                doc_key: DocKey::try_new(key.as_bytes().to_vec()).unwrap(),
                chunks: vec![IngestChunk {
                    chunk_index: 0,
                    section_id: "s0".to_string(),
                    text: format!("Akte mit {text} im Text."),
                    vector: None,
                    metadata: std::collections::BTreeMap::new(),
                    flags: RecordFlags::new(false, 0),
                }],
                source: ManifestSource {
                    uri: quelle.to_string(),
                    mime: "text/plain".to_string(),
                    pages: 1,
                },
                acl_labels: std::collections::BTreeSet::new(),
                expected_version: ExpectedVersion::Any,
                embedding_fingerprint: Vec::new(),
                ingested_at_ms: 0,
            })
            .await
            .unwrap();
        }
        let vorschau = contextra::erase_preview(
            &col,
            &[quelle.to_string()],
            &contextra::EraseOptions::default(),
        )
        .await
        .unwrap();
        assert_eq!(vorschau.len(), 2, "{vorschau:?}");

        let report = db.delete_source(&name(), quelle, false).await.unwrap();
        assert_eq!(report.stage, Some(EraseStage::Purged), "{report:?}");
        assert_eq!(report.chunks, 2, "{report:?}");
        for text in [CANARY, ALT] {
            assert!(db
                .search_text(&name(), text, 5)
                .await
                .unwrap()
                .hits
                .is_empty());
            assert_eq!(occurrences(data.path(), text), 0, "{text}");
        }
        db.close().await.unwrap();
    }
}

/// `B-779`: Der Fristlauf entfernt abgelaufene Belege auch ohne zurückgezogene Daten.
#[tokio::test]
async fn fristlauf_entfernt_abgelaufene_belege_ohne_rueckstand() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    let datei = docs.path().join("ttl.txt");
    std::fs::write(&datei, format!("Akte {CANARY}")).unwrap();
    let quelle = datei.to_str().unwrap();

    let uhr = Arc::new(Uhr::default());
    uhr.stelle(T0, 0);
    let db = contextra::builder(data.path())
        .with_clock(uhr.clone())
        .with_erasure_config(contextra::ErasureConfig {
            receipt_retention: Some(Duration::from_secs(60)),
            ..contextra::ErasureConfig::default()
        })
        .build()
        .await
        .unwrap();
    db.ingest_path(&name(), docs.path()).await.unwrap();
    db.delete_source(&name(), quelle, false).await.unwrap();
    assert_eq!(db.doctor().await.unwrap().retired_records, 0);

    uhr.stelle(T0 + 120, 120);
    let mut frist = PurgeSchedule::with_clock(PurgeDeadline::Base, uhr.clone());
    assert!(frist.run_if_due(&db).await.unwrap().is_none());
    let nach = db.verify_erased(Some(&name()), quelle).await.unwrap();
    assert_eq!(nach.evidence, ErasureEvidence::Unknown, "{nach:?}");
    db.close().await.unwrap();
}
