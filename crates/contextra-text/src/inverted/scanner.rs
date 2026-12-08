// FILE-CONTEXT: TextIndex Storage & Memory Layer Scanner (§12.7.4, INV-WITNESS-MINT-1).
// ZWECK: Stellt den LayerScanner für WitnessLayer::TextIndex bereit.
// INVARIANTEN: Scan-Messungen laufen unabhängig vom Löschcode; Positivkontrolle vorab zwingend.
// NICHT-OFFENSICHTLICH: Scans read both LSM storage keys and in-memory ResidentPostingIndex entries directly.
// HOTSPOTS: scan_units, run_positive_control

//! Speicher- und RAM-Scanner für den Textindex zur Verifikation physischer Bereinigungen.
//!
//! # Ring-Zuordnung
//! Ring 0 (Kern).
//!
//! # Funktionsweise & Positivkontrolle
//! Implementiert den [`LayerScanner`]-Port für `WitnessLayer::TextIndex`.
//! Scannt sowohl LSM-Speicherschlüssel als auch RAM-Einträge im [`crate::posting_list::ResidentPostingIndex`].
//! Vor jedem Scan wird zwingend eine Positivkontrolle mit einem temporären Kanarienvogel-Dokument
//! durchgeführt, um Fehlalarme (False Negatives) auszuschließen.

use crate::inverted::index_struct::InvertedIndex;
use crate::posting_list::{Posting, PostingList};
use contextra_ports::erasure::{DocScope, ResolvedScope};
use contextra_ports::scanner::{LayerScanner, ScanSession, WitnessLayer};
use contextra_ports::StorageEngine;
use contextra_types::{ContextraError, DocId, RequestContext, Result};
use std::collections::BTreeSet;
use std::sync::Arc;

// ANCHOR[contextra-text:SCAN-001]
/// Geparstes Zielobjekt (Dokument-ID oder Kollektion) für den Scanner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParsedTextTarget {
    Document(DocId),
    Collection(String),
}

impl ParsedTextTarget {
    /// Parses a target ID string into document ID or collection namespace.
    pub fn parse(target_id: &str) -> Self {
        if let Some(rest) = target_id.strip_prefix("doc:") {
            if let Ok(id) = rest.parse::<u64>() {
                return ParsedTextTarget::Document(DocId::new(id as _));
            }
        }
        if let Some(rest) = target_id.strip_prefix("doc_id:") {
            if let Ok(id) = rest.parse::<u64>() {
                return ParsedTextTarget::Document(DocId::new(id as _));
            }
        }
        #[cfg(not(feature = "docid-128"))]
        if let Ok(id) = target_id.parse::<u64>() {
            return ParsedTextTarget::Document(DocId::new(id as _));
        }
        #[cfg(feature = "docid-128")]
        if let Ok(id) = target_id.parse::<u128>() {
            return ParsedTextTarget::Document(DocId::new(id as _));
        }
        if let Some(rest) = target_id.strip_prefix("collection:") {
            return ParsedTextTarget::Collection(rest.to_string());
        }
        if let Some(rest) = target_id.strip_prefix("ns:") {
            return ParsedTextTarget::Collection(rest.to_string());
        }
        if let Some(rest) = target_id.strip_prefix("namespace:") {
            return ParsedTextTarget::Collection(rest.to_string());
        }
        ParsedTextTarget::Collection(target_id.to_string())
    }
}

/// Helper function to check if a byte slice contains a sub-slice.
/// Executes an async block safely inside synchronous scanner methods.
fn block_on_async<F: std::future::Future + Send + 'static>(f: F) -> F::Output
where
    F::Output: Send + 'static,
{
    futures::executor::block_on(f)
}

/// Löschumfang: betroffene Dokumente, betroffene Terme, gesamte Kollektion.
type ErasureScope = (BTreeSet<DocId>, BTreeSet<String>, bool);

fn default_doc_hit(doc: DocId, targets: &BTreeSet<DocId>) -> bool {
    targets.contains(&doc)
}

// ANCHOR[contextra-text:SCAN-002]
/// Scanner zur Feststellung verbleibender Restdaten im Textindex.
pub struct TextScanner<S: StorageEngine + 'static> {
    index: Arc<InvertedIndex<S>>,
    erasure_scope: Arc<parking_lot::RwLock<Option<ErasureScope>>>,
    /// Dokument-Treffer `(Dokument, Ziel-Dokumente)`; Scan und Positivkontrolle nutzen
    /// dasselbe (KA-01).
    doc_hit: fn(DocId, &BTreeSet<DocId>) -> bool,
}

impl<S: StorageEngine + 'static> TextScanner<S> {
    // ANCHOR[contextra-text:SCAN-003]
    /// Erzeugt einen neuen `TextScanner` für den übergebenen invertierten Index.
    pub fn new(index: Arc<InvertedIndex<S>>) -> Self {
        Self {
            index,
            erasure_scope: Arc::new(parking_lot::RwLock::new(None)),
            doc_hit: default_doc_hit,
        }
    }

    /// Installs the in-memory document/term needles for an active erasure witness.
    pub(crate) fn set_erasure_scope(
        &self,
        docs: BTreeSet<DocId>,
        terms: BTreeSet<String>,
        whole_collection: bool,
    ) {
        *self.erasure_scope.write() = Some((docs, terms, whole_collection));
    }

    /// Testhilfe: ersetzt den Dokument-Treffer, z. B. durch einen blinden Scanner.
    #[cfg(test)]
    pub(crate) fn with_doc_hit(mut self, doc_hit: fn(DocId, &BTreeSet<DocId>) -> bool) -> Self {
        self.doc_hit = doc_hit;
        self
    }

    // ANCHOR[contextra-text:SCAN-007]
    // Positivkontrolle (KA-01): Derselbe Klassifizierer wie im Scan muss einen Kanarien-
    // Eintrag (Posting-Liste mit dem Kanarien-Dokument) als Rest erkennen. Rein im Speicher,
    // der Scan schreibt nichts in den Store.
    fn run_positive_control(&self, session: &mut ScanSession) -> Result<()> {
        let canary_doc = DocId::new(999_999_999u64 as _);
        let terms_prefix = self.index.key("plb:");
        let legacy_prefix = self.index.key("pl:");
        let mut key = terms_prefix.clone();
        key.extend_from_slice(b"ctx_canary_term");
        let value = PostingList::new(vec![Posting::new(canary_doc, 1, 1)]).encode_compact()?;
        let mut terms = BTreeSet::new();
        let hit = self.classify_entry(
            &key,
            &value,
            &terms_prefix,
            &legacy_prefix,
            &BTreeSet::from([canary_doc]),
            false,
            &mut terms,
        )?;
        if hit != Some(true) {
            return Err(ContextraError::Internal(
                "Positive control check failed: canary document was not detected".into(),
            ));
        }
        session.record_unit(
            *blake3::hash(b"text_canary_positive_control").as_bytes(),
            false,
        );
        session.record_control_match();
        Ok(())
    }

    /// Klassifiziert einen Index-Eintrag: `None` = kein Text-Eintrag, sonst `Some(Rest?)`.
    /// Gefundene Terme landen in `terms`.
    #[allow(clippy::too_many_arguments)]
    fn classify_entry(
        &self,
        key: &[u8],
        value: &[u8],
        terms_prefix: &[u8],
        legacy_prefix: &[u8],
        scope_docs: &BTreeSet<DocId>,
        whole_collection: bool,
        terms: &mut BTreeSet<String>,
    ) -> Result<Option<bool>> {
        let hit = |doc: DocId| (self.doc_hit)(doc, scope_docs);
        if key.starts_with(terms_prefix) {
            let raw_term_bytes = key
                .get(terms_prefix.len()..)
                .ok_or_else(|| ContextraError::Internal("Invalid text dictionary key".into()))?;
            let raw_term = std::str::from_utf8(raw_term_bytes)
                .map_err(|_| ContextraError::Internal("Invalid text dictionary key".into()))?;
            terms.insert(raw_term.to_owned());
            let postings = PostingList::decode_compact(value)?;
            return Ok(Some(
                whole_collection || postings.as_slice().iter().any(|p| hit(p.doc_id())),
            ));
        }
        if !key.starts_with(legacy_prefix) {
            return Ok(None);
        }
        let suffix = key
            .get(legacy_prefix.len()..)
            .ok_or_else(|| ContextraError::Internal("Invalid legacy text key".into()))?;
        let Some(split) = suffix.iter().rposition(|b| *b == b':') else {
            return Ok(None);
        };
        let term_bytes = suffix
            .get(..split)
            .ok_or_else(|| ContextraError::Internal("Invalid legacy text key".into()))?;
        let id_bytes = suffix
            .get(split + 1..)
            .ok_or_else(|| ContextraError::Internal("Invalid legacy document key".into()))?;
        let term = std::str::from_utf8(term_bytes)
            .map_err(|_| ContextraError::Internal("Invalid legacy text key".into()))?;
        let id_raw = std::str::from_utf8(id_bytes)
            .map_err(|_| ContextraError::Internal("Invalid legacy document key".into()))?;
        #[cfg(not(feature = "docid-128"))]
        let id = id_raw.parse::<u64>().map(|v| DocId::new(v as _));
        #[cfg(feature = "docid-128")]
        let id = id_raw.parse::<u128>().map(|v| DocId::new(v as _));
        let id = id.map_err(|_| ContextraError::Internal("Invalid legacy document id".into()))?;
        terms.insert(term.to_owned());
        Ok(Some(whole_collection || hit(id)))
    }
}

impl<S: StorageEngine + 'static> LayerScanner for TextScanner<S> {
    fn layer(&self) -> WitnessLayer {
        WitnessLayer::text()
    }

    fn scan_units(
        &self,
        session: &mut ScanSession,
        _ctx: &RequestContext,
        scope: &ResolvedScope,
    ) -> Result<()> {
        // Step 1: Run mandatory positive control
        self.run_positive_control(session)?;

        // Record structural index layer unit
        let mut hasher = blake3::Hasher::new();
        hasher.update(b"index_structure:");
        hasher.update(self.index.prefix());
        let index_unit_hash: [u8; 32] = *hasher.finalize().as_bytes();
        session.record_unit(index_unit_hash, false);

        // Step 2: Scan physical LSM storage entries for index namespace.
        // If ReadGate has the entire collection/tenant prefix blocked, treat LSM entries as empty
        // here (StoreScanners verify physical store cleanup independently) and still scan RAM.
        let index_prefix = self.index.prefix().to_vec();
        let storage = self.index.storage().clone();
        let raw_entries =
            match block_on_async(async move { storage.scan_prefix(&index_prefix).await }) {
                Ok(entries) => entries,
                Err(ContextraError::Erased) => Vec::new(),
                Err(err) => return Err(err),
            };

        let (scope_docs, scope_terms, whole_collection) =
            if let Some(installed) = self.erasure_scope.read().clone() {
                installed
            } else {
                let mut docs = BTreeSet::new();
                let mut whole = false;
                for d in &scope.docs {
                    match d {
                        DocScope::Tenant { .. } => whole = true,
                        DocScope::Collection { collection, .. }
                            if collection == self.index.namespace() =>
                        {
                            whole = true;
                        }
                        DocScope::Set {
                            collection,
                            docs: ids,
                            ..
                        } if collection == self.index.namespace() => {
                            for id in ids {
                                docs.insert(DocId::new(id.inner() as _));
                            }
                        }
                        _ => {}
                    }
                }
                (docs, BTreeSet::new(), whole)
            };

        let mut allowed_terms = scope_terms;
        let terms_prefix = self.index.key("plb:");
        let legacy_prefix = self.index.key("pl:");
        for (key, value) in &raw_entries {
            let Some(residual) = self.classify_entry(
                key,
                value,
                &terms_prefix,
                &legacy_prefix,
                &scope_docs,
                whole_collection,
                &mut allowed_terms,
            )?
            else {
                continue;
            };
            let mut hasher = blake3::Hasher::new();
            hasher.update(key);
            hasher.update(value);
            session.record_unit(*hasher.finalize().as_bytes(), residual);
        }
        let resident_terms: BTreeSet<String> = if allowed_terms.is_empty() {
            self.index.resident_index.terms().into_iter().collect()
        } else {
            allowed_terms.into_iter().collect()
        };
        for term in resident_terms {
            if let Some(list) = self.index.resident_index.get(&term) {
                let residual = whole_collection
                    || list
                        .as_slice()
                        .iter()
                        .any(|p| (self.doc_hit)(p.doc_id(), &scope_docs));
                let mut hasher = blake3::Hasher::new();
                hasher.update(b"resident:");
                hasher.update(term.as_bytes());
                session.record_unit(*hasher.finalize().as_bytes(), residual);
            }
        }

        Ok(())
    }
}

// ANCHOR[contextra-text:SCAN-008]
/// Erzeugt eine instanziierte Implementierung des [`LayerScanner`]-Ports für den Textindex.
pub fn text_scanner<S: StorageEngine + 'static>(
    index: Arc<InvertedIndex<S>>,
) -> Arc<dyn LayerScanner> {
    Arc::new(TextScanner::new(index))
}

#[cfg(test)]
mod ka01_tests {
    use super::TextScanner;
    use crate::inverted::index_struct::InvertedIndex;
    use crate::inverted::tests::mock::MockStorage;
    use contextra_ports::clock::SystemClock;
    use contextra_ports::erasure::{
        DocScope, EraseTarget, ErasureId, KeyScope, ResolvedScope, TargetKind,
    };
    use contextra_ports::scanner::{LayerScanner, ScanTechnique};
    use contextra_types::{DocId, RequestContext, TenantId, TxId};
    use std::collections::BTreeSet;
    use std::sync::Arc;

    /// KA-01: Ein blinder Text-Scanner (erkennt nie ein Dokument) darf keinen Nachweis erzeugen.
    #[test]
    fn blind_text_scanner_never_mints_witness() {
        let index = Arc::new(InvertedIndex::new(Arc::new(MockStorage::new()), "ns"));
        let tenant = TenantId::SYSTEM;
        let target = EraseTarget::Document {
            tenant,
            collection: "ns".to_string(),
            key: "doc:7".to_string(),
        };
        let scope = ResolvedScope::new(
            ErasureId([0x03; 16]),
            TargetKind::Document,
            &target,
            KeyScope::default(),
            vec![DocScope::Set {
                tenant,
                collection: "ns".to_string(),
                docs: BTreeSet::from([DocId::new(7)]),
            }],
            0,
        );
        let ctx = RequestContext::new(tenant, TxId::new(2));
        let clock = SystemClock::new();
        let seeing = TextScanner::new(Arc::clone(&index));
        assert!(seeing
            .scan(&ctx, &scope, ScanTechnique::IndexIntrospection, &clock)
            .is_ok());
        let blind = TextScanner::new(index).with_doc_hit(|_, _| false);
        assert!(
            blind
                .scan(&ctx, &scope, ScanTechnique::IndexIntrospection, &clock)
                .is_err(),
            "blinder Text-Scanner darf keinen Nachweis liefern"
        );
    }
}
