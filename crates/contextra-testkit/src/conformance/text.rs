//! # Konformitätsprüfsuite für den `TextIndex`-Port (`conformance/text`)
//!
//! Dieses Modul testet die vertraglichen Zusicherungen (Contract Invariants)
//! für Volltextindizes des [`TextIndexUnderTest`]-Vertrags.
//!
//! ## Getestete Verträge
//! 1. **Indexierung & Wiederauffindbarkeit:** Eingefügte Dokumente können über Teilwörter gefunden werden.
//! 2. **Entfernung (Never retrievable):** Gelöschte und bestätigte Dokumente tauchen bei Folgesuchen nie mehr auf.
//! 3. **Normalisierung von Umlauten und ß:** Findet "Köln" über "Köln" und "Grüße" über "grüsse".
//! 4. **Leere Suchanfrage:** Leere Strings als Abfrage führen zu einer leeren Trefferliste ohne Fehler/Panic.

use super::failure::setup_step;
use super::failure::{ConformanceFailure, ConformanceResult};
use crate::index_api::TextIndexUnderTest;
use contextra_types::{DocId, TxId};
use std::future::Future;

// ANCHOR[contextra-testkit:CONF-TEXT-SUITE-001]
/// Führt die vollständige Konformitätsprüfung für eine [`TextIndexUnderTest`]-Implementierung durch.
///
/// **Parameter:**
/// - `factory`: Asynchrone Closure, die eine frische Textindex-Instanz erzeugt.
///
/// **Ablauf:**
/// 1. Test 1: Dokument anlegen, committen und per Begriff suchen.
/// 2. Test 2: Dokument löschen und Unauffindbarkeit verifizieren.
/// 3. Test 3: Normalisierung deutscher Umlaute und `ß` prüfen.
/// 4. Test 4: Verhalten bei leerer Suchanfrage (`""`) testen.
///
/// **Rückgabe:** `Ok(())` bei Vertragskonformität, andernfalls `Err(ConformanceFailure)`.
pub async fn run_text_index_suite<F, Fut, T>(factory: F) -> ConformanceResult
where
    F: Fn() -> Fut,
    Fut: Future<Output = T>,
    T: TextIndexUnderTest,
{
    let suite = "TextIndex";

    // Test 1: Indexing & search
    {
        let index = factory().await;
        let tx = TxId::new(1);
        let doc_text = "Rust async concurrency and high performance storage";
        if let Err(e) = index.insert(tx, DocId(10), doc_text) {
            return Err(ConformanceFailure::new(
                suite,
                "indexing_and_search",
                format!("insert failed: {e:?}"),
            ));
        }
        setup_step(suite, index.commit(tx))?;

        let search_res = match index.search("concurrency", 5) {
            Ok(r) => r,
            Err(e) => {
                return Err(ConformanceFailure::new(
                    suite,
                    "indexing_and_search",
                    format!("search failed: {e:?}"),
                ))
            }
        };

        let first_doc = search_res.first().map(|d| d.doc_id);
        if first_doc != Some(DocId(10)) {
            return Err(ConformanceFailure::new(
                suite,
                "indexing_and_search",
                format!("expected DocId(10), got {search_res:?}"),
            ));
        }
    }

    // Test 2: Deletion => never retrievable again
    {
        let index = factory().await;
        let tx1 = TxId::new(10);
        setup_step(
            suite,
            index.insert(tx1, DocId(1), "secret confidential document"),
        )?;
        setup_step(suite, index.commit(tx1))?;

        let tx2 = TxId::new(11);
        if let Err(e) = index.delete(tx2, DocId(1)) {
            return Err(ConformanceFailure::new(
                suite,
                "delete_never_retrievable",
                format!("delete failed: {e:?}"),
            ));
        }
        setup_step(suite, index.commit(tx2))?;

        let search_res = match index.search("confidential", 5) {
            Ok(r) => r,
            Err(e) => {
                return Err(ConformanceFailure::new(
                    suite,
                    "delete_never_retrievable",
                    format!("search after delete failed: {e:?}"),
                ))
            }
        };
        if search_res.iter().any(|d| d.doc_id == DocId(1)) {
            return Err(ConformanceFailure::new(
                suite,
                "delete_never_retrievable",
                format!("deleted document DocId(1) still found in search: {search_res:?}"),
            ));
        }
    }

    // Test 3: Umlaute / ß normalization
    {
        let index = factory().await;
        let tx = TxId::new(20);
        setup_step(
            suite,
            index.insert(tx, DocId(100), "Herzliche Grüße aus Köln am Rhein"),
        )?;
        setup_step(suite, index.commit(tx))?;

        let search_umlaute = match index.search("Köln", 5) {
            Ok(r) => r,
            Err(e) => {
                return Err(ConformanceFailure::new(
                    suite,
                    "umlaute_ß_normalization",
                    format!("search Köln failed: {e:?}"),
                ))
            }
        };
        if search_umlaute.is_empty() {
            return Err(ConformanceFailure::new(
                suite,
                "umlaute_ß_normalization",
                "search for 'Köln' returned empty",
            ));
        }

        let search_ss = match index.search("grüsse", 5) {
            Ok(r) => r,
            Err(e) => {
                return Err(ConformanceFailure::new(
                    suite,
                    "umlaute_ß_normalization",
                    format!("search grüsse failed: {e:?}"),
                ))
            }
        };
        if search_ss.is_empty() {
            return Err(ConformanceFailure::new(
                suite,
                "umlaute_ß_normalization",
                "search for 'grüsse' matching 'Grüße' returned empty",
            ));
        }
    }

    // Test 4: Empty query handling
    {
        let index = factory().await;
        let tx = TxId::new(30);
        setup_step(suite, index.insert(tx, DocId(1), "Sample text content"))?;
        setup_step(suite, index.commit(tx))?;

        let empty_search = match index.search("", 10) {
            Ok(r) => r,
            Err(e) => {
                return Err(ConformanceFailure::new(
                    suite,
                    "empty_query",
                    format!("search with empty string query failed: {e:?}"),
                ))
            }
        };
        if !empty_search.is_empty() {
            return Err(ConformanceFailure::new(
                suite,
                "empty_query",
                format!("empty query returned hits: {empty_search:?}"),
            ));
        }
    }

    Ok(())
}
