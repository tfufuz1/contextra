//! Gate A-3 (`D-197`, `B-712`): 100 Runden nebenläufiges `upsert` gegen `erase(Purged)`.
//!
//! Prüft gegen den echten plattenbasierten Store (`LsmStorage` + `Engine`), dass:
//! 1. Keine Runde verklemmt (kein Deadlock / Hänger).
//! 2. Kein bestätigtes `upsert` in ein laufendes `erase` fällt und spurlos verloren geht.
//! 3. Nach abschließendem `erase(Purged)` und `close()` keinerlei Klartext-Canaries
//!    in aktiven Dateien des Datenverzeichnisses verbleiben.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use std::sync::Arc;
use std::time::Duration;

use contextra_engine::{EraseStage, ExpectedVersion};
use contextra_types::AwaitLevel;
use support::*;

fn files_containing(dir: &std::path::Path, needle: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                stack.push(p);
            } else if std::fs::read(&p)
                .unwrap()
                .windows(needle.len())
                .any(|w| w == needle)
            {
                out.push(p.display().to_string());
            }
        }
    }
    out
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn gate_a3_hundert_runden_nebenlaeufiges_upsert_und_erase() {
    let dir = tempfile::tempdir().unwrap();
    let mut all_needles: Vec<String> = Vec::with_capacity(100);

    {
        let (engine, col) = open_with(disk_cfg(dir.path())).await;
        let col = Arc::new(col);

        for round in 0..100u32 {
            let doc_name = format!("a3_doc_{}", round % 8);
            let needle = format!("zza3canary{round:04}xyz");
            all_needles.push(needle.clone());

            // Ausgangszustand anlegen, damit `erase` immer echte Arbeit hat.
            col.upsert(write(
                &doc_name,
                &format!("init_{round:04}"),
                1,
                ExpectedVersion::Any,
            ))
            .await
            .unwrap();

            let c_up = Arc::clone(&col);
            let c_er = Arc::clone(&col);
            let d_up = doc_name.clone();
            let d_er = doc_name.clone();
            let n_up = needle.clone();

            let up_handle = tokio::spawn(async move {
                c_up.upsert(write(&d_up, &n_up, 1, ExpectedVersion::Any))
                    .await
            });
            let er_handle =
                tokio::spawn(
                    async move { c_er.erase_with_marks(key(&d_er), AwaitLevel::Purged).await },
                );

            let (up_res, er_res) = tokio::time::timeout(Duration::from_secs(30), async {
                (up_handle.await.unwrap(), er_handle.await.unwrap())
            })
            .await
            .unwrap_or_else(|_| panic!("Runde {round} verklemmt (Timeout > 30s)"));

            let _up_out =
                up_res.unwrap_or_else(|e| panic!("Runde {round} upsert fehlgeschlagen: {e}"));
            let (er_out, _marks) =
                er_res.unwrap_or_else(|e| panic!("Runde {round} erase fehlgeschlagen: {e}"));
            assert_eq!(er_out.stage, EraseStage::Purged);

            // Invariante: Nach beiden Operationen ist das Dokument entweder vollständig
            // leer (`erase` lief zuletzt) oder trägt exakt den neuen Canary (`upsert` lief
            // zuletzt) — niemals der veraltete Ausgangszustand und niemals halb geschrieben.
            let current = texts(&col, &doc_name).await;
            let expected_new = vec![format!("{needle} 0")];
            match current {
                None => {}
                Some(v) if v.is_empty() || v == expected_new => {}
                Some(other) => panic!(
                    "Runde {round}: inkonsistenter Zustand nach nebenläufigem upsert/erase: {other:?}"
                ),
            }
        }

        // Abschließendes Purge aller 8 Dokument-Schlüssel: 0 Reste auf der Platte.
        for idx in 0..8u32 {
            let doc_name = format!("a3_doc_{idx}");
            match col
                .erase_with_marks(key(&doc_name), AwaitLevel::Purged)
                .await
            {
                Ok((out, _)) => assert_eq!(out.stage, EraseStage::Purged),
                Err(contextra_types::ContextraError::NotFound(_)) => {}
                Err(e) => panic!("abschließendes Purge für {doc_name} fehlgeschlagen: {e}"),
            }
        }

        drop(col);
        engine.close().await.unwrap();
    }

    for needle in &all_needles {
        let hits = files_containing(dir.path(), needle.as_bytes());
        assert!(
            hits.is_empty(),
            "Canary {needle} nach abschließendem Purge noch auf der Platte: {hits:?}"
        );
    }
}
