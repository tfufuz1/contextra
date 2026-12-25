//! # Modul: search::hydrate
//!
//! **Zweck:** Einmalige Hydration der Top-k-Treffer nach der Fusion (`I-ENG-3`, `AP-7`)
//! mit ACL-Zweitprüfung.

use contextra_store::record::record_key;
use contextra_store::record::MetadataScalar;
use contextra_store::LsmStorage;
use contextra_types::{ChunkSlot, ContextraError, DocKey, Result, TxId};

use crate::search::fusion::FusedHit;
use crate::search::scope::QueryScope;

/// Hydratisierter Suchtreffer nach Fusion und ACL-Zweitprüfung.
#[derive(Debug, Clone)]
pub struct HydratedHit {
    pub slot: ChunkSlot,
    pub doc_key: DocKey,
    pub chunk_index: u32,
    pub text: String,
    pub score: f64,
    pub taint: bool,
    pub section_id: String,
    /// Quell-URI aus dem Manifest (`PS-F08`).
    pub source: String,
    /// Seite aus den Chunk-Metadaten `page`, falls das Format Seiten kennt.
    pub page: Option<u32>,
}

/// Führt **genau eine** Hydrationsphase für die fusionierten Top-k-Treffer aus
/// (`I-ENG-3`) und führt eine ACL-Zweitprüfung am Manifest durch (`I-ENG-4`).
///
/// `should_stop` wird vor jedem Lesezugriff gefragt. Nach einem Abbruch (zweiter Rückgabewert
/// `true`) fehlen die noch nicht geladenen Treffer; die geladenen durchlaufen jede Prüfung.
pub async fn hydrate_once(
    storage: &LsmStorage,
    scope: &QueryScope,
    fused: &[FusedHit],
    should_stop: &(dyn Fn() -> bool + Sync),
) -> Result<(Vec<HydratedHit>, bool)> {
    scope.check_not_expired()?;
    if fused.is_empty() {
        return Ok((Vec::new(), false));
    }

    // Nur Slots zulassen, die im Scope erlaubt sind (defensive Zweitprüfung).
    let filtered: Vec<FusedHit> = fused
        .iter()
        .copied()
        .filter(|h| scope.contains_slot(h.slot))
        .collect();
    if filtered.is_empty() {
        return Ok((Vec::new(), false));
    }

    let mut raw_values = Vec::with_capacity(filtered.len());
    let mut stopped = false;
    for hit in &filtered {
        if should_stop() {
            stopped = true;
            break;
        }
        let key = record_key(scope.tenant, scope.view.col, scope.view.gen, hit.slot);
        let val = storage
            .get_at_seq_tracked(TxId::new(0), &key, scope.seq.as_u64())
            .await?;
        raw_values.push(val);
    }

    // Vor der Sicht-Sperre öffnen: Versiegelte Datensätze brauchen die Registratur (`await`).
    let present: Vec<_> = raw_values.iter().flatten().cloned().collect();
    let mut records = crate::sealed::decode_records(storage, scope.tenant, scope.view.col, present)
        .await?
        .into_iter();

    let state = scope.view.state.read();
    let mut results = Vec::with_capacity(filtered.len());

    for (hit, maybe_bytes) in filtered.into_iter().zip(raw_values.into_iter()) {
        // Je gelesenem Wert steht genau ein Ergebnis an; auch ein gesperrter verbraucht seins.
        let decoded = maybe_bytes.as_ref().and_then(|_| records.next());
        // Wurde der Slot während der laufenden Suche über G1 gesperrt/gelöscht, wird er
        // sauber übersprungen statt als Invariantenbruch gemeldet.
        if scope
            .gate
            .is_blocked(scope.tenant, scope.view.col, scope.view.gen, hit.slot)
        {
            continue;
        }
        // Ein im Scope sichtbarer Slot ohne lesbaren Datensatz ist ein Invariantenbruch,
        // kein leerer Treffer (`D-93`, EN-7).
        let record = decoded.ok_or_else(|| {
            ContextraError::Internal(
                format!("sichtbarer Slot {} ohne ChunkRecord", hit.slot.0).into(),
            )
        })??;
        let is_tainted = record.flags.tainted || state.tainted.contains(hit.slot.0);
        if scope.exclude_tainted && is_tainted {
            continue;
        }
        // ACL-Zweitprüfung gegen das aktuelle Manifest (I-ENG-4).
        let manifest = state.manifests.get(&record.doc_key);
        if manifest.is_some_and(|m| !scope.principal.allows(&m.acl_labels)) {
            continue;
        }
        let source = manifest.map(|m| m.source.uri.clone()).unwrap_or_default();
        let page = match record.metadata.get("page") {
            Some(&MetadataScalar::Int(n)) => u32::try_from(n).into_iter().next(),
            _ => None,
        };
        results.push(HydratedHit {
            slot: hit.slot,
            doc_key: record.doc_key,
            chunk_index: record.chunk_index,
            text: record.text,
            score: hit.score,
            taint: is_tainted,
            section_id: record.section_id,
            source,
            page,
        });
    }

    Ok((results, stopped))
}
