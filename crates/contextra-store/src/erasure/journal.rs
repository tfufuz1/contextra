//! Durables Auftragsjournal für den Erasure-Kernel (§5).
//!
//! Alle Zugriffe erfolgen ausschließlich über [`StoreIo`] und [`VfsFile`] in `spawn_blocking`.
//! Handgeschriebenes Little-Endian-Binärlayout ohne `serde_json` oder `bincode`.
//!
//! Invarianten: Ein Satz gilt erst nach `append_batch`. Ein unvollständiger letzter Frame wird
//! beim Öffnen abgeschnitten; eine Beschädigung davor macht das Journal korrupt. Der Plan
//! enthält die gelöschten Schlüssel im Klartext, bis die Verdichtung des Journals ihn verwirft.

use crate::io_seam::{write_all_at, StoreIo};
use contextra_crypto::KeyManager;
use contextra_ports::erasure::{
    DocScope, KeyPattern, KeyRevocationTarget, KeyScope, ResolvedScope, Verdict,
};
use contextra_ports::scanner::WitnessLayer;
use contextra_ports::vfs::{VfsFile, VfsOpenOptions};
use contextra_types::{
    DocId, ErasureError, ErasureException, ErasureId, ErasurePolicy, ErasureReason, LayerErrorKind,
    ReinsertPolicy, TargetKind, TenantId,
};
use parking_lot::Mutex;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

const JOURNAL_MAGIC: &[u8; 8] = b"CTXERJ01";
const JOURNAL_VERSION_PLAIN: u16 = 1;
const JOURNAL_VERSION_ENC: u16 = 2;
const JOURNAL_HEADER_LEN: usize = 16;
const FRAME_HEADER_LEN_V1: usize = 8; // len(4) + crc(4)
const FRAME_HEADER_LEN_V2: usize = 32; // ct_len(4) + nonce(12) + tag(16)
const JOURNAL_FILE_KEY_INFO: &[u8] = b"erasure/journal.log";
const JOURNAL_V2_AAD_DOMAIN: &[u8; 8] = b"CTXERJ02";
const JOURNAL_V2_HDR_CHECK_INFO: &[u8] = b"CTXERJ02-hdr-key-check-v1";
const JOURNAL_V2_HDR_CHECK_LEN: usize = 6;

fn journal_v2_aad(frame_offset: u64, ct_len: u32) -> [u8; 20] {
    let mut aad = [0u8; 20];
    let bytes = JOURNAL_V2_AAD_DOMAIN
        .iter()
        .copied()
        .chain(frame_offset.to_le_bytes())
        .chain(ct_len.to_le_bytes());
    for (dst, src) in aad.iter_mut().zip(bytes) {
        *dst = src;
    }
    aad
}

fn journal_v2_key_check(
    file_key: &KeyManager,
) -> Result<[u8; JOURNAL_V2_HDR_CHECK_LEN], ErasureError> {
    let derived = file_key
        .derive_subkey(JOURNAL_V2_HDR_CHECK_INFO)
        .map_err(|e| ErasureError::Io(format!("journal key check failed: {e}")))?;
    let mut check = [0u8; JOURNAL_V2_HDR_CHECK_LEN];
    for (dst, src) in check.iter_mut().zip(derived.iter().copied()) {
        *dst = src;
    }
    Ok(check)
}

fn encode_journal_header_v1() -> [u8; JOURNAL_HEADER_LEN] {
    let mut hdr = [0u8; JOURNAL_HEADER_LEN];
    let bytes = JOURNAL_MAGIC
        .iter()
        .copied()
        .chain(JOURNAL_VERSION_PLAIN.to_le_bytes());
    for (dst, src) in hdr.iter_mut().zip(bytes) {
        *dst = src;
    }
    hdr
}

fn encode_journal_header_v2(
    file_key: &KeyManager,
) -> Result<[u8; JOURNAL_HEADER_LEN], ErasureError> {
    let check = journal_v2_key_check(file_key)?;
    let mut hdr = [0u8; JOURNAL_HEADER_LEN];
    let bytes = JOURNAL_MAGIC
        .iter()
        .copied()
        .chain(JOURNAL_VERSION_ENC.to_le_bytes())
        .chain(check);
    for (dst, src) in hdr.iter_mut().zip(bytes) {
        *dst = src;
    }
    Ok(hdr)
}

/// Dateiname des aktiven Journals im Erasure-Verzeichnis.
pub(crate) const JOURNAL_FILE_NAME: &str = "journal.log";
/// Temporärer Dateiname während der Verdichtung (Rollover).
const JOURNAL_NEW_NAME: &str = "journal.new";

/// Geteilter Journal-Datei-Handle (Blocking-I/O unter `spawn_blocking`).
type SharedJournalFile = Arc<Mutex<Box<dyn VfsFile>>>;

/// Maximale Anzahl an Widerrufszielen pro `KeyPlan`-Record (analog zu [`KeyScope::MAX_RULES`]).
pub(crate) const MAX_KEY_REVOCATION_TARGETS: usize = KeyScope::MAX_RULES;

/// Prüft, ob eine Schlüsselart den bekannten `subjects.kdb`-Konstanten entspricht.
pub(crate) fn is_valid_key_revocation_kind(kind: u8) -> bool {
    matches!(
        kind,
        KeyRevocationTarget::KIND_SUBJECT
            | KeyRevocationTarget::KIND_DOCUMENT
            | KeyRevocationTarget::KIND_HOLD
    )
}

/// Persistierte Länge als `u16`; Überlauf ist ein Kodierungsfehler, keine stille Kürzung.
fn len_u16(len: usize, what: &'static str) -> Result<u16, ErasureError> {
    u16::try_from(len).map_err(|_| ErasureError::InvalidTarget(what))
}

/// Layer-Tag-Kodierung (§5.2, normativ).
pub(crate) fn encode_layer(layer: &WitnessLayer, out: &mut Vec<u8>) -> Result<(), ErasureError> {
    match layer {
        WitnessLayer::LsmMemtable => out.push(1),
        WitnessLayer::SsTableAllLevels => out.push(2),
        WitnessLayer::HnswIndex => out.push(3),
        WitnessLayer::WalAllSegments => out.push(4),
        WitnessLayer::CsrGraph => out.push(5),
        WitnessLayer::EmbeddingCache => out.push(7),
        WitnessLayer::TextSegments => out.push(8),
        WitnessLayer::VectorSegments => out.push(9),
        WitnessLayer::Checkpoints => out.push(10),
        WitnessLayer::Quarantine => out.push(11),
        WitnessLayer::Custom(s) => {
            let b = s.as_bytes();
            if b.len() > 64 {
                return Err(ErasureError::InvalidTarget(
                    "custom layer name exceeds 64 bytes",
                ));
            }
            out.push(0xFF);
            // b.len() ≤ 64 (oben geprüft) ⇒ passt verlustfrei in u8.
            out.push(
                u8::try_from(b.len()).map_err(|_| {
                    ErasureError::InvalidTarget("custom layer name exceeds 64 bytes")
                })?,
            );
            out.extend_from_slice(b);
        }
    }
    Ok(())
}

/// Dekodiert einen Layer-Tag aus `CursorReader`.
pub(crate) fn decode_layer(r: &mut ByteReader<'_>) -> Result<WitnessLayer, ErasureError> {
    let tag = r.read_u8()?;
    match tag {
        1 => Ok(WitnessLayer::LsmMemtable),
        2 => Ok(WitnessLayer::SsTableAllLevels),
        3 => Ok(WitnessLayer::HnswIndex),
        4 => Ok(WitnessLayer::WalAllSegments),
        5 => Ok(WitnessLayer::CsrGraph),
        // 6: reserviert (ehem. KvCacheSegments, entfernt). Nicht wiederverwenden.
        7 => Ok(WitnessLayer::EmbeddingCache),
        8 => Ok(WitnessLayer::TextSegments),
        9 => Ok(WitnessLayer::VectorSegments),
        10 => Ok(WitnessLayer::Checkpoints),
        11 => Ok(WitnessLayer::Quarantine),
        0xFF => {
            let len = r.read_u8()? as usize;
            if len > 64 {
                return Err(ErasureError::Io(
                    "custom layer name exceeds 64 bytes".into(),
                ));
            }
            let bytes = r.read_bytes(len)?;
            let s = std::str::from_utf8(bytes)
                .map_err(|_| ErasureError::Io("invalid utf-8 in custom layer".into()))?;
            Ok(WitnessLayer::Custom(s.to_string()))
        }
        _ => Err(ErasureError::Io("unknown witness layer tag".into())),
    }
}

pub(crate) fn layer_sort_key(layer: &WitnessLayer) -> (u8, &str) {
    match layer {
        WitnessLayer::LsmMemtable => (1, ""),
        WitnessLayer::SsTableAllLevels => (2, ""),
        WitnessLayer::HnswIndex => (3, ""),
        WitnessLayer::WalAllSegments => (4, ""),
        WitnessLayer::CsrGraph => (5, ""),
        WitnessLayer::EmbeddingCache => (7, ""),
        WitnessLayer::TextSegments => (8, ""),
        WitnessLayer::VectorSegments => (9, ""),
        WitnessLayer::Checkpoints => (10, ""),
        WitnessLayer::Quarantine => (11, ""),
        WitnessLayer::Custom(s) => (0xFF, s.as_str()),
    }
}

pub(crate) fn encode_reason(r: &ErasureReason) -> u8 {
    match r {
        ErasureReason::UserRequest => 1,
        ErasureReason::LegalRequest => 2,
        ErasureReason::RetentionExpiry => 3,
        ErasureReason::OperatorAction => 4,
        ErasureReason::TenantOffboarding => 5,
        _ => 1,
    }
}

pub(crate) fn decode_reason(tag: u8) -> ErasureReason {
    match tag {
        1 => ErasureReason::UserRequest,
        2 => ErasureReason::LegalRequest,
        3 => ErasureReason::RetentionExpiry,
        4 => ErasureReason::OperatorAction,
        5 => ErasureReason::TenantOffboarding,
        _ => ErasureReason::UserRequest,
    }
}

fn encode_reinsert_policy(p: ReinsertPolicy) -> u8 {
    match p {
        ReinsertPolicy::Deny => 0,
        ReinsertPolicy::AllowAfterSealed => 1,
    }
}

fn decode_reinsert_policy(tag: u8) -> Result<ReinsertPolicy, ErasureError> {
    match tag {
        0 => Ok(ReinsertPolicy::Deny),
        1 => Ok(ReinsertPolicy::AllowAfterSealed),
        _ => Err(ErasureError::Io("invalid reinsert policy tag".into())),
    }
}

fn encode_target_kind(k: TargetKind) -> u8 {
    match k {
        TargetKind::Document => 1,
        TargetKind::Collection => 2,
        TargetKind::Tenant => 3,
        TargetKind::Subject => 4,
        TargetKind::DocumentReplace => 5,
        TargetKind::Superseded => 6,
        _ => 4,
    }
}

fn decode_target_kind(tag: u8) -> Result<TargetKind, ErasureError> {
    match tag {
        1 => Ok(TargetKind::Document),
        2 => Ok(TargetKind::Collection),
        3 => Ok(TargetKind::Tenant),
        4 => Ok(TargetKind::Subject),
        5 => Ok(TargetKind::DocumentReplace),
        6 => Ok(TargetKind::Superseded),
        _ => Err(ErasureError::Io("invalid target kind tag".into())),
    }
}

pub(crate) fn encode_error_kind(k: LayerErrorKind) -> u8 {
    match k {
        LayerErrorKind::Retryable => 1,
        LayerErrorKind::Permanent => 2,
        LayerErrorKind::Poisoned => 3,
        LayerErrorKind::ScopeViolation => 4,
        LayerErrorKind::Cancelled => 5,
    }
}

pub(crate) fn decode_error_kind(tag: u8) -> Result<LayerErrorKind, ErasureError> {
    match tag {
        1 => Ok(LayerErrorKind::Retryable),
        2 => Ok(LayerErrorKind::Permanent),
        3 => Ok(LayerErrorKind::Poisoned),
        4 => Ok(LayerErrorKind::ScopeViolation),
        5 => Ok(LayerErrorKind::Cancelled),
        _ => Err(ErasureError::Io("invalid layer error kind tag".into())),
    }
}

pub(crate) fn encode_exceptions(
    excs: &[ErasureException],
    out: &mut Vec<u8>,
) -> Result<(), ErasureError> {
    let n = u16::try_from(excs.len())
        .map_err(|_| ErasureError::InvalidTarget("too many exceptions"))?;
    out.extend_from_slice(&n.to_le_bytes());
    for exc in excs {
        match exc {
            ErasureException::OutOfScopeExternalCopies => out.push(1),
            ErasureException::LegalHold { checkpoint } => {
                let b = checkpoint.as_bytes();
                let len = u8::try_from(b.len())
                    .map_err(|_| ErasureError::InvalidTarget("checkpoint name > 255 bytes"))?;
                out.push(2);
                out.push(len);
                out.extend_from_slice(b);
            }
            ErasureException::NotMeasured { layer } => {
                let b = layer.as_bytes();
                let len = u8::try_from(b.len())
                    .map_err(|_| ErasureError::InvalidTarget("layer name > 255 bytes"))?;
                out.push(3);
                out.push(len);
                out.extend_from_slice(b);
            }
            ErasureException::FeatureDisabled { layer } => {
                let b = layer.as_bytes();
                let len = u8::try_from(b.len())
                    .map_err(|_| ErasureError::InvalidTarget("layer name > 255 bytes"))?;
                out.push(4);
                out.push(len);
                out.extend_from_slice(b);
            }
            ErasureException::Unprovenanced { objects } => {
                out.push(5);
                out.extend_from_slice(&objects.to_le_bytes());
            }
            ErasureException::OverlappingSnapshotPinned { min_seq } => {
                out.push(6);
                out.extend_from_slice(&min_seq.to_le_bytes());
            }
            ErasureException::ExternalHardlink { files } => {
                out.push(7);
                out.extend_from_slice(&files.to_le_bytes());
            }
            _ => out.push(1),
        }
    }
    Ok(())
}

pub(crate) fn decode_exceptions(
    r: &mut ByteReader<'_>,
) -> Result<Vec<ErasureException>, ErasureError> {
    let n = r.read_u16()? as usize;
    let mut out = Vec::with_capacity(n.min(256));
    for _ in 0..n {
        let tag = r.read_u8()?;
        match tag {
            1 => out.push(ErasureException::OutOfScopeExternalCopies),
            2 => {
                let len = r.read_u8()? as usize;
                let bytes = r.read_bytes(len)?;
                let s = std::str::from_utf8(bytes)
                    .map_err(|_| ErasureError::Io("invalid utf-8 in LegalHold".into()))?;
                out.push(ErasureException::LegalHold {
                    checkpoint: s.to_string(),
                });
            }
            3 => {
                let len = r.read_u8()? as usize;
                let bytes = r.read_bytes(len)?;
                let s = std::str::from_utf8(bytes)
                    .map_err(|_| ErasureError::Io("invalid utf-8 in NotMeasured".into()))?;
                out.push(ErasureException::NotMeasured {
                    layer: s.to_string(),
                });
            }
            4 => {
                let len = r.read_u8()? as usize;
                let bytes = r.read_bytes(len)?;
                let s = std::str::from_utf8(bytes)
                    .map_err(|_| ErasureError::Io("invalid utf-8 in FeatureDisabled".into()))?;
                out.push(ErasureException::FeatureDisabled {
                    layer: s.to_string(),
                });
            }
            5 => {
                let objects = r.read_u64()?;
                out.push(ErasureException::Unprovenanced { objects });
            }
            6 => {
                let min_seq = r.read_u64()?;
                out.push(ErasureException::OverlappingSnapshotPinned { min_seq });
            }
            7 => {
                let files = r.read_u32()?;
                out.push(ErasureException::ExternalHardlink { files });
            }
            _ => return Err(ErasureError::Io("unknown exception tag".into())),
        }
    }
    Ok(out)
}

pub(crate) fn encode_resolved_scope(scope: &ResolvedScope) -> Result<Vec<u8>, ErasureError> {
    let mut out = Vec::with_capacity(128);
    out.extend_from_slice(&scope.id.0);
    out.push(encode_target_kind(scope.target_kind));
    out.extend_from_slice(&scope.plan_hash);

    let rules = scope.keys.rules();
    let n_rules = u32::try_from(rules.len())
        .map_err(|_| ErasureError::InvalidTarget("too many scope rules"))?;
    out.extend_from_slice(&n_rules.to_le_bytes());
    for (pat, verdict) in rules {
        let v_tag = match verdict {
            Verdict::Out => 0u8,
            Verdict::In => 1u8,
        };
        let k_tag = match pat {
            KeyPattern::Prefix(_) => 1u8,
            KeyPattern::Exact(_) => 2u8,
        };
        out.push(v_tag);
        out.push(k_tag);
        let b = pat.bytes();
        let len =
            u32::try_from(b.len()).map_err(|_| ErasureError::InvalidTarget("pattern too large"))?;
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(b);
    }

    let n_docs = u32::try_from(scope.docs.len())
        .map_err(|_| ErasureError::InvalidTarget("too many doc scopes"))?;
    out.extend_from_slice(&n_docs.to_le_bytes());
    for ds in &scope.docs {
        match ds {
            DocScope::Set {
                tenant,
                collection,
                docs,
            } => {
                out.push(1);
                out.extend_from_slice(&tenant.as_u64().to_le_bytes());
                let cb = collection.as_bytes();
                let clen = u32::try_from(cb.len())
                    .map_err(|_| ErasureError::InvalidTarget("collection name too long"))?;
                out.extend_from_slice(&clen.to_le_bytes());
                out.extend_from_slice(cb);
                let nd = u32::try_from(docs.len())
                    .map_err(|_| ErasureError::InvalidTarget("too many doc ids"))?;
                out.extend_from_slice(&nd.to_le_bytes());
                for doc_id in docs {
                    out.extend_from_slice(&doc_id.0.to_le_bytes());
                }
            }
            DocScope::Collection { tenant, collection } => {
                out.push(2);
                out.extend_from_slice(&tenant.as_u64().to_le_bytes());
                let cb = collection.as_bytes();
                let clen = u32::try_from(cb.len())
                    .map_err(|_| ErasureError::InvalidTarget("collection name too long"))?;
                out.extend_from_slice(&clen.to_le_bytes());
                out.extend_from_slice(cb);
            }
            DocScope::Tenant { tenant } => {
                out.push(3);
                out.extend_from_slice(&tenant.as_u64().to_le_bytes());
            }
        }
    }

    out.extend_from_slice(&scope.unprovenanced.to_le_bytes());
    Ok(out)
}

pub(crate) fn decode_resolved_scope(blob: &[u8]) -> Result<ResolvedScope, ErasureError> {
    let mut r = ByteReader::new(blob);
    let id = ErasureId(r.read_arr32_or_16()?);
    let target_kind = decode_target_kind(r.read_u8()?)?;
    let plan_hash = r.read_arr32()?;

    let n_rules = r.read_u32()? as usize;
    if n_rules > KeyScope::MAX_RULES {
        return Err(ErasureError::Io(
            "rule count exceeds KeyScope::MAX_RULES".into(),
        ));
    }
    let mut rules = Vec::with_capacity(n_rules);
    for _ in 0..n_rules {
        let v_tag = r.read_u8()?;
        let k_tag = r.read_u8()?;
        let len = r.read_u32()? as usize;
        let bytes = r.read_bytes(len)?.to_vec();
        let verdict = match v_tag {
            0 => Verdict::Out,
            1 => Verdict::In,
            _ => return Err(ErasureError::Io("invalid verdict tag".into())),
        };
        let pat = match k_tag {
            1 => KeyPattern::Prefix(bytes),
            2 => KeyPattern::Exact(bytes),
            _ => return Err(ErasureError::Io("invalid pattern kind tag".into())),
        };
        rules.push((pat, verdict));
    }
    let keys = KeyScope::new(rules)?;

    let n_docs = r.read_u32()? as usize;
    let mut docs = Vec::with_capacity(n_docs.min(1024));
    for _ in 0..n_docs {
        let tag = r.read_u8()?;
        match tag {
            1 => {
                let tenant_raw = r.read_u64()?;
                let tenant = TenantId::try_new(tenant_raw)
                    .map_err(|_| ErasureError::Io("invalid tenant id".into()))?;
                let clen = r.read_u32()? as usize;
                let cbytes = r.read_bytes(clen)?;
                let collection = std::str::from_utf8(cbytes)
                    .map_err(|_| ErasureError::Io("invalid collection utf-8".into()))?
                    .to_string();
                let nd = r.read_u32()? as usize;
                let mut set = BTreeSet::new();
                for _ in 0..nd {
                    let doc = DocId(r.read_u64()?);
                    set.insert(doc);
                }
                docs.push(DocScope::Set {
                    tenant,
                    collection,
                    docs: set,
                });
            }
            2 => {
                let tenant_raw = r.read_u64()?;
                let tenant = TenantId::try_new(tenant_raw)
                    .map_err(|_| ErasureError::Io("invalid tenant id".into()))?;
                let clen = r.read_u32()? as usize;
                let cbytes = r.read_bytes(clen)?;
                let collection = std::str::from_utf8(cbytes)
                    .map_err(|_| ErasureError::Io("invalid collection utf-8".into()))?
                    .to_string();
                docs.push(DocScope::Collection { tenant, collection });
            }
            3 => {
                let tenant_raw = r.read_u64()?;
                let tenant = TenantId::try_new(tenant_raw)
                    .map_err(|_| ErasureError::Io("invalid tenant id".into()))?;
                docs.push(DocScope::Tenant { tenant });
            }
            _ => return Err(ErasureError::Io("invalid DocScope tag".into())),
        }
    }

    let unprovenanced = r.read_u64()?;
    if !r.is_empty() {
        return Err(ErasureError::Io("trailing bytes in plan_blob".into()));
    }

    Ok(ResolvedScope {
        id,
        target_kind,
        keys,
        docs,
        plan_hash,
        unprovenanced,
        expected_layers: Vec::new(),
    })
}

/// Alle 16 Journal-Record-Typen (§5.2).
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum JournalRecord {
    Requested {
        id: ErasureId,
        target_hash: [u8; 32],
        reason: ErasureReason,
        policy: ErasurePolicy,
        ts: u64,
    },
    Planned {
        id: ErasureId,
        plan_hash: [u8; 32],
        expected_layers: Vec<WitnessLayer>,
        plan_blob: Vec<u8>,
        unprovenanced: u64,
    },
    GateIntent {
        id: ErasureId,
        ts: u64,
    },
    Gated {
        id: ErasureId,
        gated_seq: u64,
        epoch: u64,
        ts: u64,
    },
    KeysDestroying {
        id: ErasureId,
        vault_generation: u64,
    },
    PurgeStart {
        id: ErasureId,
        ts: u64,
    },
    LayerProgress {
        id: ErasureId,
        layer: WitnessLayer,
        cursor: Vec<u8>,
        units_done: u64,
        bytes_freed: u64,
        attempt: u32,
    },
    StoreProgress {
        id: ErasureId,
        phase: u8,
        cursor: Vec<u8>,
        units_done: u64,
        bytes_freed: u64,
        attempt: u32,
    },
    CollapseKeys {
        id: ErasureId,
        entries: Vec<(Vec<u8>, u64)>,
    },
    TempFile {
        id: ErasureId,
        path: String,
    },
    Verified {
        id: ErasureId,
        witness_root: [u8; 32],
        attempt: u32,
    },
    Sealed {
        id: ErasureId,
        guarantee: u8,
        exceptions: Vec<ErasureException>,
    },
    Completed {
        id: ErasureId,
        ts: u64,
    },
    Failed {
        id: ErasureId,
        layer: Option<WitnessLayer>,
        kind: LayerErrorKind,
        attempt: u32,
    },
    Quarantined {
        id: ErasureId,
        layer: WitnessLayer,
    },
    Summary {
        id_hmac: [u8; 32],
        plan_hmac: [u8; 32],
        guarantee: u8,
        completed_at: u64,
    },
    /// Tag 17: Schlüsselwiderruf vollständig abgeschlossen (`revoke_many` + `MANIFEST` + `overwrite_previous`).
    KeysDestroyed {
        id: ErasureId,
        key_epoch: u64,
    },
    /// Tag 18: Geplante Schlüsselwiderrufe ohne Klartext (atomar mit `Requested` + `Planned`).
    KeyPlan {
        id: ErasureId,
        targets: Vec<KeyRevocationTarget>,
    },
    /// Tag 19: Abschluss mit `purged_seq` (ersetzt Tag 13 beim Schreiben; Tag 13 bleibt lesbar).
    CompletedV2 {
        id: ErasureId,
        ts: u64,
        purged_seq: u64,
    },
}

impl JournalRecord {
    fn encode_body(&self, max_plan_bytes: u32) -> Result<Vec<u8>, ErasureError> {
        let mut body = Vec::with_capacity(96);
        match self {
            Self::Requested {
                id,
                target_hash,
                reason,
                policy,
                ts,
            } => {
                body.push(1);
                body.extend_from_slice(&id.0);
                body.extend_from_slice(target_hash);
                body.push(encode_reason(reason));
                // Reserved legacy checkpoint_policy byte (CTXERJ01 wire compatibility).
                body.push(0);
                body.push(encode_reinsert_policy(policy.reinsert));
                body.extend_from_slice(&policy.sla_secs.to_le_bytes());
                body.push(u8::from(policy.allow_g2_unavailable));
                body.extend_from_slice(&ts.to_le_bytes());
            }
            Self::Planned {
                id,
                plan_hash,
                expected_layers,
                plan_blob,
                unprovenanced,
            } => {
                body.push(2);
                body.extend_from_slice(&id.0);
                body.extend_from_slice(plan_hash);
                let n_layers = u8::try_from(expected_layers.len())
                    .map_err(|_| ErasureError::InvalidTarget("expected_layers > 255"))?;
                body.push(n_layers);
                for layer in expected_layers {
                    encode_layer(layer, &mut body)?;
                }
                let blob_len = u32::try_from(plan_blob.len())
                    .map_err(|_| ErasureError::InvalidTarget("plan_blob exceeds u32"))?;
                body.extend_from_slice(&blob_len.to_le_bytes());
                body.extend_from_slice(plan_blob);
                body.extend_from_slice(&unprovenanced.to_le_bytes());
            }
            Self::GateIntent { id, ts } => {
                body.push(3);
                body.extend_from_slice(&id.0);
                body.extend_from_slice(&ts.to_le_bytes());
            }
            Self::Gated {
                id,
                gated_seq,
                epoch,
                ts,
            } => {
                body.push(4);
                body.extend_from_slice(&id.0);
                body.extend_from_slice(&gated_seq.to_le_bytes());
                body.extend_from_slice(&epoch.to_le_bytes());
                body.extend_from_slice(&ts.to_le_bytes());
            }
            Self::KeysDestroying {
                id,
                vault_generation,
            } => {
                body.push(5);
                body.extend_from_slice(&id.0);
                body.extend_from_slice(&vault_generation.to_le_bytes());
            }
            Self::PurgeStart { id, ts } => {
                body.push(6);
                body.extend_from_slice(&id.0);
                body.extend_from_slice(&ts.to_le_bytes());
            }
            Self::LayerProgress {
                id,
                layer,
                cursor,
                units_done,
                bytes_freed,
                attempt,
            } => {
                if cursor.len() > 256 {
                    return Err(ErasureError::InvalidCursor);
                }
                body.push(7);
                body.extend_from_slice(&id.0);
                encode_layer(layer, &mut body)?;
                body.extend_from_slice(
                    &len_u16(cursor.len(), "journal cursor exceeds 65535 bytes")?.to_le_bytes(),
                );
                body.extend_from_slice(cursor);
                body.extend_from_slice(&units_done.to_le_bytes());
                body.extend_from_slice(&bytes_freed.to_le_bytes());
                body.extend_from_slice(&attempt.to_le_bytes());
            }
            Self::StoreProgress {
                id,
                phase,
                cursor,
                units_done,
                bytes_freed,
                attempt,
            } => {
                if cursor.len() > 256 {
                    return Err(ErasureError::InvalidCursor);
                }
                body.push(8);
                body.extend_from_slice(&id.0);
                body.push(*phase);
                body.extend_from_slice(
                    &len_u16(cursor.len(), "journal cursor exceeds 65535 bytes")?.to_le_bytes(),
                );
                body.extend_from_slice(cursor);
                body.extend_from_slice(&units_done.to_le_bytes());
                body.extend_from_slice(&bytes_freed.to_le_bytes());
                body.extend_from_slice(&attempt.to_le_bytes());
            }
            Self::CollapseKeys { id, entries } => {
                if entries.len() > 1024 {
                    return Err(ErasureError::InvalidTarget("collapse batch > 1024"));
                }
                body.push(9);
                body.extend_from_slice(&id.0);
                body.extend_from_slice(
                    &len_u16(
                        entries.len(),
                        "journal collapse batch exceeds 65535 entries",
                    )?
                    .to_le_bytes(),
                );
                for (k, keep_from) in entries {
                    let klen = u16::try_from(k.len())
                        .map_err(|_| ErasureError::InvalidTarget("collapse key > 64 KiB"))?;
                    body.extend_from_slice(&klen.to_le_bytes());
                    body.extend_from_slice(k);
                    body.extend_from_slice(&keep_from.to_le_bytes());
                }
            }
            Self::TempFile { id, path } => {
                let pb = path.as_bytes();
                let plen = u16::try_from(pb.len())
                    .map_err(|_| ErasureError::InvalidTarget("temp path > 64 KiB"))?;
                body.push(10);
                body.extend_from_slice(&id.0);
                body.extend_from_slice(&plen.to_le_bytes());
                body.extend_from_slice(pb);
            }
            Self::Verified {
                id,
                witness_root,
                attempt,
            } => {
                body.push(11);
                body.extend_from_slice(&id.0);
                body.extend_from_slice(witness_root);
                body.extend_from_slice(&attempt.to_le_bytes());
            }
            Self::Sealed {
                id,
                guarantee,
                exceptions,
            } => {
                body.push(12);
                body.extend_from_slice(&id.0);
                // Reserved legacy ledger_index slot (CTXERJ01 wire compatibility).
                body.extend_from_slice(&(-1i64).to_le_bytes());
                body.push(*guarantee);
                encode_exceptions(exceptions, &mut body)?;
            }
            Self::Completed { id, ts } => {
                body.push(13);
                body.extend_from_slice(&id.0);
                body.extend_from_slice(&ts.to_le_bytes());
            }
            Self::Failed {
                id,
                layer,
                kind,
                attempt,
            } => {
                body.push(14);
                body.extend_from_slice(&id.0);
                match layer {
                    Some(l) => {
                        body.push(1);
                        encode_layer(l, &mut body)?;
                    }
                    None => body.push(0),
                }
                body.push(encode_error_kind(*kind));
                body.extend_from_slice(&attempt.to_le_bytes());
            }
            Self::Quarantined { id, layer } => {
                body.push(15);
                body.extend_from_slice(&id.0);
                encode_layer(layer, &mut body)?;
            }
            Self::Summary {
                id_hmac,
                plan_hmac,
                guarantee,
                completed_at,
            } => {
                body.push(16);
                body.extend_from_slice(id_hmac);
                body.extend_from_slice(plan_hmac);
                body.push(*guarantee);
                body.extend_from_slice(&completed_at.to_le_bytes());
            }
            Self::KeysDestroyed { id, key_epoch } => {
                body.push(17);
                body.extend_from_slice(&id.0);
                body.extend_from_slice(&key_epoch.to_le_bytes());
            }
            Self::KeyPlan { id, targets } => {
                if targets.len() > MAX_KEY_REVOCATION_TARGETS {
                    return Err(ErasureError::InvalidTarget(
                        "key revocation plan exceeds maximum target count (4096)",
                    ));
                }
                body.push(18);
                body.extend_from_slice(&id.0);
                body.extend_from_slice(
                    &len_u16(targets.len(), "key revocation plan exceeds 65535 targets")?
                        .to_le_bytes(),
                );
                for target in targets {
                    if !is_valid_key_revocation_kind(target.kind) {
                        return Err(ErasureError::InvalidTarget("invalid key revocation kind"));
                    }
                    body.push(target.kind);
                    body.extend_from_slice(&target.id_hash);
                }
            }
            Self::CompletedV2 { id, ts, purged_seq } => {
                body.push(19);
                body.extend_from_slice(&id.0);
                body.extend_from_slice(&ts.to_le_bytes());
                body.extend_from_slice(&purged_seq.to_le_bytes());
            }
        }

        let body_len = u32::try_from(body.len())
            .map_err(|_| ErasureError::InvalidTarget("journal frame exceeds u32"))?;
        if body_len > max_plan_bytes {
            return Err(ErasureError::InvalidTarget(
                "journal frame exceeds max_plan_bytes",
            ));
        }
        Ok(body)
    }

    pub(crate) fn encode_frame(&self, max_plan_bytes: u32) -> Result<Vec<u8>, ErasureError> {
        let body = self.encode_body(max_plan_bytes)?;
        let body_len = u32::try_from(body.len())
            .map_err(|_| ErasureError::InvalidTarget("journal frame exceeds u32"))?;
        let crc = crc32fast::hash(&body);
        let mut frame = Vec::with_capacity(FRAME_HEADER_LEN_V1 + body.len());
        frame.extend_from_slice(&body_len.to_le_bytes());
        frame.extend_from_slice(&crc.to_le_bytes());
        frame.extend_from_slice(&body);
        Ok(frame)
    }

    pub(crate) fn encode_frame_v2(
        &self,
        max_plan_bytes: u32,
        frame_offset: u64,
        file_key: &KeyManager,
    ) -> Result<Vec<u8>, ErasureError> {
        let body = self.encode_body(max_plan_bytes)?;
        let ct_len = u32::try_from(body.len())
            .map_err(|_| ErasureError::InvalidTarget("journal frame exceeds u32"))?;
        let aad = journal_v2_aad(frame_offset, ct_len);
        let (ct, nonce, tag) = file_key
            .encrypt_auto_nonce_with_aad(&aad, &body)
            .map_err(|e| ErasureError::Io(format!("journal frame encryption failed: {e}")))?;
        if ct.len() != body.len() {
            return Err(ErasureError::Io(
                "unexpected journal ciphertext length".into(),
            ));
        }
        let mut frame = Vec::with_capacity(FRAME_HEADER_LEN_V2 + ct.len());
        frame.extend_from_slice(&ct_len.to_le_bytes());
        frame.extend_from_slice(&nonce);
        frame.extend_from_slice(&tag);
        frame.extend_from_slice(&ct);
        Ok(frame)
    }

    pub(crate) fn decode_body(body: &[u8]) -> Result<Self, ErasureError> {
        let mut r = ByteReader::new(body);
        let rec_type = r.read_u8()?;
        let rec = match rec_type {
            1 => {
                let id = ErasureId(r.read_arr32_or_16()?);
                let target_hash = r.read_arr32()?;
                let reason = decode_reason(r.read_u8()?);
                let _legacy_checkpoint = r.read_u8()?;
                let reinsert = decode_reinsert_policy(r.read_u8()?)?;
                let sla_secs = r.read_u64()?;
                let allow_g2_unavailable = r.read_u8()? != 0;
                let ts = r.read_u64()?;
                Self::Requested {
                    id,
                    target_hash,
                    reason,
                    policy: ErasurePolicy {
                        reinsert,
                        sla_secs,
                        allow_g2_unavailable,
                    },
                    ts,
                }
            }
            2 => {
                let id = ErasureId(r.read_arr32_or_16()?);
                let plan_hash = r.read_arr32()?;
                let n_layers = r.read_u8()? as usize;
                let mut expected_layers = Vec::with_capacity(n_layers);
                for _ in 0..n_layers {
                    expected_layers.push(decode_layer(&mut r)?);
                }
                let blob_len = r.read_u32()? as usize;
                let plan_blob = r.read_bytes(blob_len)?.to_vec();
                let unprovenanced = r.read_u64()?;
                Self::Planned {
                    id,
                    plan_hash,
                    expected_layers,
                    plan_blob,
                    unprovenanced,
                }
            }
            3 => Self::GateIntent {
                id: ErasureId(r.read_arr32_or_16()?),
                ts: r.read_u64()?,
            },
            4 => Self::Gated {
                id: ErasureId(r.read_arr32_or_16()?),
                gated_seq: r.read_u64()?,
                epoch: r.read_u64()?,
                ts: r.read_u64()?,
            },
            5 => Self::KeysDestroying {
                id: ErasureId(r.read_arr32_or_16()?),
                vault_generation: r.read_u64()?,
            },
            6 => Self::PurgeStart {
                id: ErasureId(r.read_arr32_or_16()?),
                ts: r.read_u64()?,
            },
            7 => {
                let id = ErasureId(r.read_arr32_or_16()?);
                let layer = decode_layer(&mut r)?;
                let clen = r.read_u16()? as usize;
                if clen > 256 {
                    return Err(ErasureError::Io("cursor len > 256".into()));
                }
                let cursor = r.read_bytes(clen)?.to_vec();
                let units_done = r.read_u64()?;
                let bytes_freed = r.read_u64()?;
                let attempt = r.read_u32()?;
                Self::LayerProgress {
                    id,
                    layer,
                    cursor,
                    units_done,
                    bytes_freed,
                    attempt,
                }
            }
            8 => {
                let id = ErasureId(r.read_arr32_or_16()?);
                let phase = r.read_u8()?;
                let clen = r.read_u16()? as usize;
                if clen > 256 {
                    return Err(ErasureError::Io("cursor len > 256".into()));
                }
                let cursor = r.read_bytes(clen)?.to_vec();
                let units_done = r.read_u64()?;
                let bytes_freed = r.read_u64()?;
                let attempt = r.read_u32()?;
                Self::StoreProgress {
                    id,
                    phase,
                    cursor,
                    units_done,
                    bytes_freed,
                    attempt,
                }
            }
            9 => {
                let id = ErasureId(r.read_arr32_or_16()?);
                let n = r.read_u16()? as usize;
                if n > 1024 {
                    return Err(ErasureError::Io("collapse batch > 1024".into()));
                }
                let mut entries = Vec::with_capacity(n);
                for _ in 0..n {
                    let klen = r.read_u16()? as usize;
                    let key = r.read_bytes(klen)?.to_vec();
                    let keep_from = r.read_u64()?;
                    entries.push((key, keep_from));
                }
                Self::CollapseKeys { id, entries }
            }
            10 => {
                let id = ErasureId(r.read_arr32_or_16()?);
                let plen = r.read_u16()? as usize;
                let pbytes = r.read_bytes(plen)?;
                let path = std::str::from_utf8(pbytes)
                    .map_err(|_| ErasureError::Io("invalid utf-8 in TempFile".into()))?
                    .to_string();
                Self::TempFile { id, path }
            }
            11 => Self::Verified {
                id: ErasureId(r.read_arr32_or_16()?),
                witness_root: r.read_arr32()?,
                attempt: r.read_u32()?,
            },
            12 => {
                let id = ErasureId(r.read_arr32_or_16()?);
                let _legacy_ledger_index = r.read_i64()?;
                Self::Sealed {
                    id,
                    guarantee: r.read_u8()?,
                    exceptions: decode_exceptions(&mut r)?,
                }
            }
            13 => Self::Completed {
                id: ErasureId(r.read_arr32_or_16()?),
                ts: r.read_u64()?,
            },
            14 => {
                let id = ErasureId(r.read_arr32_or_16()?);
                let layer_present = r.read_u8()?;
                let layer = if layer_present != 0 {
                    Some(decode_layer(&mut r)?)
                } else {
                    None
                };
                let kind = decode_error_kind(r.read_u8()?)?;
                let attempt = r.read_u32()?;
                Self::Failed {
                    id,
                    layer,
                    kind,
                    attempt,
                }
            }
            15 => Self::Quarantined {
                id: ErasureId(r.read_arr32_or_16()?),
                layer: decode_layer(&mut r)?,
            },
            16 => Self::Summary {
                id_hmac: r.read_arr32()?,
                plan_hmac: r.read_arr32()?,
                guarantee: r.read_u8()?,
                completed_at: r.read_u64()?,
            },
            17 => Self::KeysDestroyed {
                id: ErasureId(r.read_arr32_or_16()?),
                key_epoch: r.read_u64()?,
            },
            18 => {
                let id = ErasureId(r.read_arr32_or_16()?);
                let n = usize::from(r.read_u16()?);
                if n > MAX_KEY_REVOCATION_TARGETS {
                    return Err(ErasureError::Io(
                        "key revocation plan exceeds maximum target count".into(),
                    ));
                }
                let mut targets = Vec::with_capacity(n);
                for _ in 0..n {
                    let kind = r.read_u8()?;
                    if !is_valid_key_revocation_kind(kind) {
                        return Err(ErasureError::Io("invalid key revocation kind".into()));
                    }
                    let id_hash = r.read_arr32_or_16()?;
                    targets.push(KeyRevocationTarget { kind, id_hash });
                }
                Self::KeyPlan { id, targets }
            }
            19 => Self::CompletedV2 {
                id: ErasureId(r.read_arr32_or_16()?),
                ts: r.read_u64()?,
                purged_seq: r.read_u64()?,
            },
            _ => return Err(ErasureError::Io("unknown journal record type".into())),
        };
        if !r.is_empty() {
            return Err(ErasureError::Io("trailing bytes in journal frame".into()));
        }
        Ok(rec)
    }
}

pub(crate) struct ByteReader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> ByteReader<'a> {
    pub(crate) fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.pos >= self.buf.len()
    }

    pub(crate) fn read_bytes(&mut self, len: usize) -> Result<&'a [u8], ErasureError> {
        let end = self
            .pos
            .checked_add(len)
            .ok_or_else(|| ErasureError::Io("offset overflow".into()))?;
        let slice = self
            .buf
            .get(self.pos..end)
            .ok_or_else(|| ErasureError::Io("unexpected EOF in binary layout".into()))?;
        self.pos = end;
        Ok(slice)
    }

    pub(crate) fn read_u8(&mut self) -> Result<u8, ErasureError> {
        let b = self.read_bytes(1)?;
        b.first()
            .copied()
            .ok_or_else(|| ErasureError::Io("unexpected EOF".into()))
    }

    pub(crate) fn read_u16(&mut self) -> Result<u16, ErasureError> {
        let b = self.read_bytes(2)?;
        let arr: [u8; 2] = b
            .try_into()
            .map_err(|_| ErasureError::Io("unexpected EOF".into()))?;
        Ok(u16::from_le_bytes(arr))
    }

    pub(crate) fn read_u32(&mut self) -> Result<u32, ErasureError> {
        let b = self.read_bytes(4)?;
        let arr: [u8; 4] = b
            .try_into()
            .map_err(|_| ErasureError::Io("unexpected EOF".into()))?;
        Ok(u32::from_le_bytes(arr))
    }

    pub(crate) fn read_u64(&mut self) -> Result<u64, ErasureError> {
        let b = self.read_bytes(8)?;
        let arr: [u8; 8] = b
            .try_into()
            .map_err(|_| ErasureError::Io("unexpected EOF".into()))?;
        Ok(u64::from_le_bytes(arr))
    }

    pub(crate) fn read_i64(&mut self) -> Result<i64, ErasureError> {
        let b = self.read_bytes(8)?;
        let arr: [u8; 8] = b
            .try_into()
            .map_err(|_| ErasureError::Io("unexpected EOF".into()))?;
        Ok(i64::from_le_bytes(arr))
    }

    pub(crate) fn read_arr32_or_16(&mut self) -> Result<[u8; 16], ErasureError> {
        let b = self.read_bytes(16)?;
        b.try_into()
            .map_err(|_| ErasureError::Io("unexpected EOF".into()))
    }

    pub(crate) fn read_arr32(&mut self) -> Result<[u8; 32], ErasureError> {
        let b = self.read_bytes(32)?;
        b.try_into()
            .map_err(|_| ErasureError::Io("unexpected EOF".into()))
    }
}

/// Ergebnis beim Öffnen des Journals (§5.4).
#[derive(Debug)]
pub(crate) struct JournalOpenResult {
    pub journal: Journal,
    pub records: Vec<JournalRecord>,
    pub torn_tail_truncated: bool,
    pub corrupt: bool,
}

/// Durables Append-Only-Journal mit Pre-Allokation und Vergiftungsschutz (§5.3).
pub(crate) struct Journal {
    io: StoreIo,
    dir: PathBuf,
    path: PathBuf,
    file: Option<Arc<Mutex<Box<dyn VfsFile>>>>,
    offset: u64,
    reserved_len: u64,
    reserve_bytes: u64,
    max_plan_bytes: u32,
    poisoned: Arc<AtomicBool>,
    /// Abgeleiteter Dateischlüssel (`km.derive_file_key(b"erasure/journal.log")`),
    /// `None` im unverschlüsselten Store.
    file_key: Option<Arc<KeyManager>>,
    /// Header-Version der aktuell auf Platte liegenden Datei (`1` oder `2`).
    on_disk_version: u16,
    /// Records aus einem geöffneten v1-Altbestand im verschlüsselten Store, bis `compact`
    /// oder das erste `append_batch` das Journal atomar nach v2 umschreibt.
    legacy_v1_records: Vec<JournalRecord>,
}

impl std::fmt::Debug for Journal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Journal")
            .field("dir", &self.dir)
            .field("path", &self.path)
            .field("offset", &self.offset)
            .field("reserved_len", &self.reserved_len)
            .field("encrypted", &self.file_key.is_some())
            .field("on_disk_version", &self.on_disk_version)
            .field("poisoned", &self.poisoned.load(Ordering::Relaxed))
            .finish_non_exhaustive()
    }
}

impl Journal {
    /// Öffnet oder erstellt `<dir>/journal.log` im Klartextmodus (`v1`) und liest alle gültigen Frames (§5.4).
    #[cfg(test)]
    pub async fn open(
        io: StoreIo,
        dir: PathBuf,
        reserve_bytes: u64,
        max_plan_bytes: u32,
    ) -> Result<JournalOpenResult, ErasureError> {
        Self::open_with_key(io, dir, reserve_bytes, max_plan_bytes, None).await
    }

    /// Öffnet oder erstellt `<dir>/journal.log` optional mit Store-DEK (`v2`, `AP3-6`).
    ///
    /// - Ohne Schlüssel (`None`): verlangt `v1`, lehnt `v2` fail-closed als korrupt ab.
    /// - Mit Schlüssel (`Some`): schreibt immer `v2` (`journal.log` und `journal.new`); ein
    ///   Altbestand im `v1`-Format wird gelesen und beim nächsten `compact` bzw. Schreibzugriff
    ///   atomar nach `v2` umgeschrieben.
    pub async fn open_with_key(
        io: StoreIo,
        dir: PathBuf,
        reserve_bytes: u64,
        max_plan_bytes: u32,
        key_manager: Option<Arc<KeyManager>>,
    ) -> Result<JournalOpenResult, ErasureError> {
        Self::open_with_key_options(io, dir, reserve_bytes, max_plan_bytes, key_manager, false)
            .await
    }

    /// Wie [`Self::open_with_key`], lehnt aber bei `reject_legacy_v1 == true` (und gesetztem
    /// Schlüssel) ein v1-Klartextjournal fail-closed ab (`INCOMPAT_SEALED_SINCE_GENESIS`).
    pub async fn open_with_key_options(
        io: StoreIo,
        dir: PathBuf,
        reserve_bytes: u64,
        max_plan_bytes: u32,
        key_manager: Option<Arc<KeyManager>>,
        reject_legacy_v1: bool,
    ) -> Result<JournalOpenResult, ErasureError> {
        let file_key = match key_manager {
            Some(km) => Some(Arc::new(
                km.derive_file_key(JOURNAL_FILE_KEY_INFO)
                    .map_err(|e| ErasureError::Io(format!("journal key derivation failed: {e}")))?,
            )),
            None => None,
        };
        let default_version = if file_key.is_some() {
            JOURNAL_VERSION_ENC
        } else {
            JOURNAL_VERSION_PLAIN
        };

        io.create_dir_all(&dir)
            .await
            .map_err(|e| ErasureError::Io(e.to_string()))?;

        let path = dir.join(JOURNAL_FILE_NAME);
        let exists = io
            .exists(&path)
            .await
            .map_err(|e| ErasureError::Io(e.to_string()))?;

        if !exists {
            return Ok(JournalOpenResult {
                journal: Self {
                    io,
                    dir,
                    path,
                    file: None,
                    offset: 0,
                    reserved_len: 0,
                    reserve_bytes,
                    max_plan_bytes,
                    poisoned: Arc::new(AtomicBool::new(false)),
                    file_key,
                    on_disk_version: default_version,
                    legacy_v1_records: Vec::new(),
                },
                records: Vec::new(),
                torn_tail_truncated: false,
                corrupt: false,
            });
        }

        // Bestehende Datei lesen und prüfen.
        let bytes = io
            .read(&path)
            .await
            .map_err(|e| ErasureError::Io(e.to_string()))?;

        if bytes.is_empty() {
            // Leere Datei (0 Bytes) -> lazy bei Bedarf initialisieren.
            return Ok(JournalOpenResult {
                journal: Self {
                    io,
                    dir,
                    path,
                    file: None,
                    offset: 0,
                    reserved_len: 0,
                    reserve_bytes,
                    max_plan_bytes,
                    poisoned: Arc::new(AtomicBool::new(false)),
                    file_key,
                    on_disk_version: default_version,
                    legacy_v1_records: Vec::new(),
                },
                records: Vec::new(),
                torn_tail_truncated: false,
                corrupt: false,
            });
        }

        if bytes.len() < JOURNAL_HEADER_LEN {
            return Ok(JournalOpenResult {
                journal: Self::corrupt_stub(io, dir, path, reserve_bytes, max_plan_bytes),
                records: Vec::new(),
                torn_tail_truncated: false,
                corrupt: true,
            });
        }

        let magic_ok = bytes.get(..8) == Some(JOURNAL_MAGIC.as_slice());
        let file_version = bytes
            .get(8..10)
            .and_then(|s| s.first_chunk::<2>().copied())
            .map(u16::from_le_bytes);
        let expected_v2_check = match file_key.as_deref() {
            Some(fk) => Some(journal_v2_key_check(fk)?),
            None => None,
        };

        let parsed_version = match (magic_ok, file_version, expected_v2_check) {
            (true, Some(JOURNAL_VERSION_PLAIN), _) if !(reject_legacy_v1 && file_key.is_some()) => {
                JOURNAL_VERSION_PLAIN
            }
            (true, Some(JOURNAL_VERSION_ENC), Some(expected_check))
                if bytes.get(10..16) == Some(expected_check.as_slice()) =>
            {
                JOURNAL_VERSION_ENC
            }
            // v2 im unverschlüsselten Store, v1 unter Strict-Mode, falscher Schlüssel,
            // unbekannte Version oder defektes Magic: fail-closed.
            _ => {
                return Ok(JournalOpenResult {
                    journal: Self::corrupt_stub(io, dir, path, reserve_bytes, max_plan_bytes),
                    records: Vec::new(),
                    torn_tail_truncated: false,
                    corrupt: true,
                });
            }
        };

        let frame_overhead = if parsed_version == JOURNAL_VERSION_ENC {
            FRAME_HEADER_LEN_V2
        } else {
            FRAME_HEADER_LEN_V1
        };

        let mut pos = JOURNAL_HEADER_LEN;
        let mut records = Vec::new();
        let mut torn_tail_truncated = false;

        while pos < bytes.len() {
            // Prüfen, ob wir in den vorallokierten Nullbereich am Ende eingetreten sind:
            // Ein gültiges Frame hat len >= 1. `len == 0` bedeutet Ende des geschriebenen Bereichs,
            // sofern der Rest der Datei genullt ist.
            let Some(len_end) = pos.checked_add(4) else {
                torn_tail_truncated = true;
                break;
            };
            let Some(len_slice) = bytes.get(pos..len_end) else {
                // Unvollständiger Frame-Header am Dateiende -> Torn Tail.
                torn_tail_truncated = true;
                break;
            };
            let len_arr: [u8; 4] = match len_slice.try_into() {
                Ok(a) => a,
                Err(_) => {
                    torn_tail_truncated = true;
                    break;
                }
            };
            let payload_len = u32::from_le_bytes(len_arr);
            if payload_len == 0 {
                // Prüfen, ob der gesamte Rest der Datei 0x00 ist (Pre-Allokation).
                let rest = bytes.get(pos..).unwrap_or(&[]);
                if rest.iter().all(|b| *b == 0) {
                    break;
                }
                // Nicht-Null-Bytes nach len==0 -> Korruption in der Mitte!
                return Ok(JournalOpenResult {
                    journal: Self::corrupt_stub(io, dir, path, reserve_bytes, max_plan_bytes),
                    records: Vec::new(),
                    torn_tail_truncated: false,
                    corrupt: true,
                });
            }

            if payload_len > max_plan_bytes {
                // Prüfen, ob es ein Torn Tail am Ende ist oder mitten in der Datei.
                let expected_end = pos
                    .saturating_add(frame_overhead)
                    .saturating_add(payload_len as usize);
                if expected_end >= bytes.len() {
                    torn_tail_truncated = true;
                    break;
                }
                return Ok(JournalOpenResult {
                    journal: Self::corrupt_stub(io, dir, path, reserve_bytes, max_plan_bytes),
                    records: Vec::new(),
                    torn_tail_truncated: false,
                    corrupt: true,
                });
            }

            let Some(body_start) = pos.checked_add(frame_overhead) else {
                torn_tail_truncated = true;
                break;
            };
            let Some(frame_end) = body_start.checked_add(payload_len as usize) else {
                torn_tail_truncated = true;
                break;
            };

            let decoded_plain: Option<Vec<u8>>;
            let body_slice: &[u8];

            if parsed_version == JOURNAL_VERSION_ENC {
                let Some(fk) = file_key.as_deref() else {
                    return Ok(JournalOpenResult {
                        journal: Self::corrupt_stub(io, dir, path, reserve_bytes, max_plan_bytes),
                        records: Vec::new(),
                        torn_tail_truncated: false,
                        corrupt: true,
                    });
                };
                let Some(nonce_end) = len_end.checked_add(12) else {
                    torn_tail_truncated = true;
                    break;
                };
                let Some(nonce_slice) = bytes.get(len_end..nonce_end) else {
                    torn_tail_truncated = true;
                    break;
                };
                let Some(tag_slice) = bytes.get(nonce_end..body_start) else {
                    torn_tail_truncated = true;
                    break;
                };
                let Some(ct) = bytes.get(body_start..frame_end) else {
                    torn_tail_truncated = true;
                    break;
                };
                let (Ok(nonce), Ok(tag)) = (
                    <[u8; 12]>::try_from(nonce_slice),
                    <[u8; 16]>::try_from(tag_slice),
                ) else {
                    torn_tail_truncated = true;
                    break;
                };
                let Ok(frame_offset) = u64::try_from(pos) else {
                    return Ok(JournalOpenResult {
                        journal: Self::corrupt_stub(io, dir, path, reserve_bytes, max_plan_bytes),
                        records: Vec::new(),
                        torn_tail_truncated: false,
                        corrupt: true,
                    });
                };
                let aad = journal_v2_aad(frame_offset, payload_len);
                match fk.decrypt_with_nonce_and_aad(&nonce, &aad, ct, &tag) {
                    Ok(plain) => {
                        decoded_plain = Some(plain);
                        body_slice = match decoded_plain.as_deref() {
                            Some(p) => p,
                            None => &[],
                        };
                    }
                    Err(_) => {
                        let tail = bytes.get(frame_end..).unwrap_or(&[]);
                        if tail.is_empty() || tail.iter().all(|b| *b == 0) {
                            torn_tail_truncated = true;
                            break;
                        }
                        return Ok(JournalOpenResult {
                            journal: Self::corrupt_stub(
                                io,
                                dir,
                                path,
                                reserve_bytes,
                                max_plan_bytes,
                            ),
                            records: Vec::new(),
                            torn_tail_truncated: false,
                            corrupt: true,
                        });
                    }
                }
            } else {
                let Some(crc_slice) = bytes.get(len_end..body_start) else {
                    torn_tail_truncated = true;
                    break;
                };
                let crc_arr: [u8; 4] = match crc_slice.try_into() {
                    Ok(a) => a,
                    Err(_) => {
                        torn_tail_truncated = true;
                        break;
                    }
                };
                let expected_crc = u32::from_le_bytes(crc_arr);
                let Some(body) = bytes.get(body_start..frame_end) else {
                    // Frame ragt über EOF hinaus -> Torn Tail.
                    torn_tail_truncated = true;
                    break;
                };
                let actual_crc = crc32fast::hash(body);
                if actual_crc != expected_crc {
                    // Falsche CRC: Ist dies der letzte Frame (oder folgt nur vorallokiertes Nullpadding)?
                    let tail = bytes.get(frame_end..).unwrap_or(&[]);
                    if tail.is_empty() || tail.iter().all(|b| *b == 0) {
                        torn_tail_truncated = true;
                        break;
                    }
                    // Nach diesem fehlerhaften Frame folgen noch weitere Nicht-Null-Bytes -> Korruption!
                    return Ok(JournalOpenResult {
                        journal: Self::corrupt_stub(io, dir, path, reserve_bytes, max_plan_bytes),
                        records: Vec::new(),
                        torn_tail_truncated: false,
                        corrupt: true,
                    });
                }
                body_slice = body;
            }

            match JournalRecord::decode_body(body_slice) {
                Ok(rec) => {
                    records.push(rec);
                    pos = frame_end;
                }
                Err(_) => {
                    return Ok(JournalOpenResult {
                        journal: Self::corrupt_stub(io, dir, path, reserve_bytes, max_plan_bytes),
                        records: Vec::new(),
                        torn_tail_truncated: false,
                        corrupt: true,
                    });
                }
            }
        }

        // Ein beschädigtes Längenfeld sieht aus wie ein abgerissener Tail. Liegt dahinter
        // noch ein gültiger Frame, würde die Kürzung bestätigte Datensätze vernichten.
        if torn_tail_truncated
            && contains_valid_frame(
                bytes.get(pos..).unwrap_or(&[]),
                pos as u64,
                max_plan_bytes,
                parsed_version,
                file_key.as_deref(),
            )
        {
            return Ok(JournalOpenResult {
                journal: Self::corrupt_stub(io, dir, path, reserve_bytes, max_plan_bytes),
                records: Vec::new(),
                torn_tail_truncated: false,
                corrupt: true,
            });
        }

        let valid_end = pos as u64;
        let io_c = io.clone();
        let path_c = path.clone();
        let tmp = dir.join(JOURNAL_NEW_NAME);
        let current_len = bytes.len() as u64;
        let (file_arc, reserved_len) = tokio::task::spawn_blocking(
            move || -> Result<(SharedJournalFile, u64), ErasureError> {
                let io_error = |e: contextra_types::ContextraError| ErasureError::Io(e.to_string());
                let opts = VfsOpenOptions {
                    read: true,
                    write: true,
                    ..Default::default()
                };
                let final_len = if torn_tail_truncated {
                    let f = io_c.open(&path_c, &opts).map_err(io_error)?;
                    f.set_len(valid_end)
                        .map_err(|e| ErasureError::Io(e.to_string()))?;
                    f.sync_all().map_err(|e| ErasureError::Io(e.to_string()))?;
                    valid_end
                } else {
                    current_len.max(valid_end)
                };
                // Vor jedem Anhängen: Der gelesene Stand kann nach einem gescheiterten
                // `fsync` nur im Page-Cache stehen.
                let mut bytes = bytes;
                bytes.truncate(pos);
                crate::io_seam::harden_frames(
                    &io_c,
                    &path_c,
                    tmp,
                    crate::io_seam::IoWriteCategory::Journal,
                    &crate::io_seam::FramedFile {
                        bytes: &bytes,
                        header_len: JOURNAL_HEADER_LEN,
                        frame_overhead,
                        min_len: final_len,
                    },
                )
                .map_err(io_error)?;
                let f = io_c.open(&path_c, &opts).map_err(io_error)?;
                Ok((Arc::new(Mutex::new(f)), final_len))
            },
        )
        .await
        .map_err(|e| ErasureError::Io(e.to_string()))??;

        let legacy_v1_records = if file_key.is_some() && parsed_version == JOURNAL_VERSION_PLAIN {
            records.clone()
        } else {
            Vec::new()
        };

        Ok(JournalOpenResult {
            journal: Self {
                io,
                dir,
                path,
                file: Some(file_arc),
                offset: valid_end,
                reserved_len,
                reserve_bytes,
                max_plan_bytes,
                poisoned: Arc::new(AtomicBool::new(false)),
                file_key,
                on_disk_version: parsed_version,
                legacy_v1_records,
            },
            records,
            torn_tail_truncated,
            corrupt: false,
        })
    }

    fn corrupt_stub(
        io: StoreIo,
        dir: PathBuf,
        path: PathBuf,
        reserve_bytes: u64,
        max_plan_bytes: u32,
    ) -> Self {
        Self {
            io,
            dir,
            path,
            file: None,
            offset: 0,
            reserved_len: 0,
            reserve_bytes,
            max_plan_bytes,
            poisoned: Arc::new(AtomicBool::new(true)),
            file_key: None,
            on_disk_version: JOURNAL_VERSION_PLAIN,
            legacy_v1_records: Vec::new(),
        }
    }

    /// Schätzt die serialisierte Frame-Größe eines Records (inkl. v1- bzw. v2-Header).
    pub fn estimate_frame_len(&self, rec: &JournalRecord) -> Result<usize, ErasureError> {
        let body = rec.encode_body(self.max_plan_bytes)?;
        let overhead = if self.file_key.is_some() {
            FRAME_HEADER_LEN_V2
        } else {
            FRAME_HEADER_LEN_V1
        };
        Ok(overhead.saturating_add(body.len()))
    }

    pub fn is_poisoned(&self) -> bool {
        self.poisoned.load(Ordering::Acquire)
    }

    pub fn poison(&self) {
        self.poisoned.store(true, Ordering::Release);
    }

    /// `true`, wenn ein verschlüsselter Store auf einem v1-Klartextjournal geöffnet wurde.
    #[cfg(test)]
    pub(crate) fn was_legacy_v1(&self) -> bool {
        self.file_key.is_some() && self.on_disk_version == JOURNAL_VERSION_PLAIN
    }

    #[cfg(test)]
    pub fn offset(&self) -> u64 {
        self.offset
    }

    async fn ensure_initialized(&mut self) -> Result<Arc<Mutex<Box<dyn VfsFile>>>, ErasureError> {
        if let Some(ref f) = self.file {
            return Ok(Arc::clone(f));
        }
        let (hdr, version) = match self.file_key.as_deref() {
            Some(fk) => (encode_journal_header_v2(fk)?, JOURNAL_VERSION_ENC),
            None => (encode_journal_header_v1(), JOURNAL_VERSION_PLAIN),
        };
        self.io.create_dir_all(&self.dir).await.map_err(|_| {
            self.poisoned.store(true, Ordering::Release);
            ErasureError::JournalPoisoned
        })?;
        let io_c = self.io.clone();
        let dir_c = self.dir.clone();
        let path_c = self.path.clone();
        let target_len = self.reserve_bytes.max(JOURNAL_HEADER_LEN as u64);
        let poisoned = Arc::clone(&self.poisoned);
        let file_arc = tokio::task::spawn_blocking(
            move || -> Result<Arc<Mutex<Box<dyn VfsFile>>>, ErasureError> {
                let opts = VfsOpenOptions {
                    read: true,
                    write: true,
                    create: true,
                    ..Default::default()
                };
                let f = io_c.open(&path_c, &opts).map_err(|_| {
                    poisoned.store(true, Ordering::Release);
                    ErasureError::JournalPoisoned
                })?;
                write_all_at(&*f, &hdr, 0).map_err(|_| {
                    poisoned.store(true, Ordering::Release);
                    ErasureError::JournalPoisoned
                })?;
                f.set_len(target_len).map_err(|_| {
                    poisoned.store(true, Ordering::Release);
                    ErasureError::JournalPoisoned
                })?;
                f.sync_all().map_err(|_| {
                    poisoned.store(true, Ordering::Release);
                    ErasureError::JournalPoisoned
                })?;
                io_c.vfs().sync_dir(&dir_c).map_err(|_| {
                    poisoned.store(true, Ordering::Release);
                    ErasureError::JournalPoisoned
                })?;
                if let Some(parent) = dir_c.parent() {
                    if !parent.as_os_str().is_empty() {
                        io_c.vfs().sync_dir(parent).map_err(|_| {
                            poisoned.store(true, Ordering::Release);
                            ErasureError::JournalPoisoned
                        })?;
                    }
                }
                Ok(Arc::new(Mutex::new(f)))
            },
        )
        .await
        .map_err(|_| {
            self.poisoned.store(true, Ordering::Release);
            ErasureError::JournalPoisoned
        })??;

        self.file = Some(Arc::clone(&file_arc));
        self.offset = JOURNAL_HEADER_LEN as u64;
        self.reserved_len = target_len;
        self.on_disk_version = version;
        Ok(file_arc)
    }

    /// Schreibt alle Records als einen zusammenhängenden Puffer + `sync_data` (Write-Ahead, I-2).
    ///
    /// Bei jedem I/O- oder `sync_data`-Fehler wird `poisoned = true` gesetzt.
    pub async fn append_batch(&mut self, records: &[JournalRecord]) -> Result<(), ErasureError> {
        if self.is_poisoned() {
            return Err(ErasureError::JournalPoisoned);
        }
        // Altbestand v1 im verschlüsselten Store: vor dem ersten neuen Eintrag atomar nach v2
        // umschreiben, damit weder v1/v2 gemischt noch neue Records im Klartext geschrieben werden.
        if self.file_key.is_some() && self.on_disk_version == JOURNAL_VERSION_PLAIN {
            let mut migrated = Vec::with_capacity(self.legacy_v1_records.len() + records.len());
            migrated.extend(self.legacy_v1_records.iter().cloned());
            migrated.extend(records.iter().cloned());
            return self.compact(&migrated).await;
        }
        let f_arc = self.ensure_initialized().await?;

        let write_offset = self.offset;
        let mut cur_offset = write_offset;
        let mut buf = Vec::with_capacity(records.len() * 128);
        if let Some(fk) = self.file_key.as_deref() {
            for rec in records {
                let frame = rec.encode_frame_v2(self.max_plan_bytes, cur_offset, fk)?;
                cur_offset = cur_offset
                    .checked_add(frame.len() as u64)
                    .ok_or(ErasureError::JournalPoisoned)?;
                buf.extend_from_slice(&frame);
            }
        } else {
            for rec in records {
                let frame = rec.encode_frame(self.max_plan_bytes)?;
                cur_offset = cur_offset
                    .checked_add(frame.len() as u64)
                    .ok_or(ErasureError::JournalPoisoned)?;
                buf.extend_from_slice(&frame);
            }
        }

        let new_offset = cur_offset;
        let poisoned = Arc::clone(&self.poisoned);
        let need_extend = new_offset > self.reserved_len;
        let new_reserved = if need_extend {
            new_offset.saturating_add(self.reserve_bytes)
        } else {
            self.reserved_len
        };

        let res = tokio::task::spawn_blocking(move || -> Result<(), ErasureError> {
            let f = f_arc.lock();
            if let Err(_e) = write_all_at(&**f, &buf, write_offset) {
                poisoned.store(true, Ordering::Release);
                return Err(ErasureError::JournalPoisoned);
            }
            if need_extend {
                if let Err(_e) = f.set_len(new_reserved) {
                    // Best-effort: wenn set_len fehlschlägt, versuchen wir dennoch sync_data,
                    // sofern write_all_at bereits erfolgreich war. Bei Fehler vergiften.
                    poisoned.store(true, Ordering::Release);
                    return Err(ErasureError::JournalPoisoned);
                }
            }
            if let Err(_e) = f.sync_data() {
                poisoned.store(true, Ordering::Release);
                return Err(ErasureError::JournalPoisoned);
            }
            Ok(())
        })
        .await
        .map_err(|_| {
            self.poisoned.store(true, Ordering::Release);
            ErasureError::JournalPoisoned
        })?;

        res?;
        self.offset = new_offset;
        self.reserved_len = new_reserved;
        Ok(())
    }

    /// Prüft, ob vorab genug Platz (oder Reserve) für einen Eintrag vorhanden ist (§4.2).
    pub fn has_space_for(&self, estimated_bytes: u64) -> bool {
        if self.offset.saturating_add(estimated_bytes) <= self.reserved_len {
            return true;
        }
        match contextra_sys::available_space(&self.dir) {
            Ok(avail) => avail >= estimated_bytes,
            Err(_) => true,
        }
    }

    /// Führt eine atomare Journal-Verdichtung (Rollover) durch (§5.5).
    ///
    /// Schreibt `journal.new` mit den übergebenen Records (bei gesetztem Schlüssel im v2-Format),
    /// ruft `sync_all`, benennt atomar in `journal.log` um und synchronisiert das Verzeichnis.
    pub async fn compact(&mut self, records: &[JournalRecord]) -> Result<(), ErasureError> {
        if self.is_poisoned() {
            return Err(ErasureError::JournalPoisoned);
        }

        let mut buf = Vec::with_capacity(JOURNAL_HEADER_LEN + records.len() * 128);
        let target_version = if let Some(fk) = self.file_key.as_deref() {
            buf.extend_from_slice(&encode_journal_header_v2(fk)?);
            for rec in records {
                let frame_offset =
                    u64::try_from(buf.len()).map_err(|_| ErasureError::JournalPoisoned)?;
                let frame = rec.encode_frame_v2(self.max_plan_bytes, frame_offset, fk)?;
                buf.extend_from_slice(&frame);
            }
            JOURNAL_VERSION_ENC
        } else {
            buf.extend_from_slice(&encode_journal_header_v1());
            for rec in records {
                let frame = rec.encode_frame(self.max_plan_bytes)?;
                buf.extend_from_slice(&frame);
            }
            JOURNAL_VERSION_PLAIN
        };

        let valid_end = buf.len() as u64;
        let target_len = valid_end.max(self.reserve_bytes);
        let new_path = self.dir.join(JOURNAL_NEW_NAME);
        let log_path = self.path.clone();
        let dir_c = self.dir.clone();
        let io_c = self.io.clone();
        let poisoned = Arc::clone(&self.poisoned);

        let new_file_arc = tokio::task::spawn_blocking(
            move || -> Result<Arc<Mutex<Box<dyn VfsFile>>>, ErasureError> {
                let opts_w = VfsOpenOptions {
                    read: true,
                    write: true,
                    create: true,
                    truncate: true,
                    ..Default::default()
                };
                let nf = io_c.open(&new_path, &opts_w).map_err(|_| {
                    poisoned.store(true, Ordering::Release);
                    ErasureError::JournalPoisoned
                })?;
                write_all_at(&*nf, &buf, 0).map_err(|_| {
                    poisoned.store(true, Ordering::Release);
                    ErasureError::JournalPoisoned
                })?;
                nf.set_len(target_len).map_err(|_| {
                    poisoned.store(true, Ordering::Release);
                    ErasureError::JournalPoisoned
                })?;
                nf.sync_all().map_err(|_| {
                    poisoned.store(true, Ordering::Release);
                    ErasureError::JournalPoisoned
                })?;
                drop(nf);

                io_c.vfs().rename(&new_path, &log_path).map_err(|_| {
                    poisoned.store(true, Ordering::Release);
                    ErasureError::JournalPoisoned
                })?;
                io_c.vfs().sync_dir(&dir_c).map_err(|_| {
                    poisoned.store(true, Ordering::Release);
                    ErasureError::JournalPoisoned
                })?;

                let opts_rw = VfsOpenOptions {
                    read: true,
                    write: true,
                    ..Default::default()
                };
                let reopened = io_c.open(&log_path, &opts_rw).map_err(|_| {
                    poisoned.store(true, Ordering::Release);
                    ErasureError::JournalPoisoned
                })?;
                Ok(Arc::new(Mutex::new(reopened)))
            },
        )
        .await
        .map_err(|_| {
            self.poisoned.store(true, Ordering::Release);
            ErasureError::JournalPoisoned
        })??;

        self.file = Some(new_file_arc);
        self.offset = valid_end;
        self.reserved_len = target_len;
        self.on_disk_version = target_version;
        self.legacy_v1_records.clear();
        Ok(())
    }
}

/// `true`, wenn `<dir>/journal.log` existiert und einen v1-Klartextkopf (`CTXERJ01`, v1) trägt.
///
/// Dient dem Strict-Mode (`INCOMPAT_SEALED_SINCE_GENESIS`): In einem ab Genesis versiegelten
/// Store darf niemals ein v1-Klartextjournal liegen (`AP3-8`).
pub(crate) async fn is_legacy_v1_on_disk(
    io: &StoreIo,
    dir: &std::path::Path,
) -> contextra_types::Result<bool> {
    let path = dir.join(JOURNAL_FILE_NAME);
    if !io.exists(&path).await? {
        return Ok(false);
    }
    let vfs = Arc::clone(io.vfs());
    tokio::task::spawn_blocking(move || {
        let file = match vfs.open(&path, &VfsOpenOptions::read_only()) {
            Ok(file) => file,
            Err(contextra_types::ContextraError::NotFound(_)) => return Ok(false),
            Err(contextra_types::ContextraError::Io(e))
                if e.kind() == std::io::ErrorKind::NotFound =>
            {
                return Ok(false);
            }
            Err(e) => return Err(e),
        };
        let mut head = [0u8; JOURNAL_HEADER_LEN];
        let mut filled = 0usize;
        while let Some(rest) = head.get_mut(filled..).filter(|rest| !rest.is_empty()) {
            let n = file
                .read_at(rest, filled as u64)
                .map_err(contextra_types::ContextraError::Io)?;
            if n == 0 {
                break;
            }
            filled = filled.saturating_add(n);
        }
        if filled < 10 {
            return Ok(false);
        }
        let magic_ok = head.get(..8) == Some(JOURNAL_MAGIC.as_slice());
        let version = head
            .get(8..10)
            .and_then(|s| s.first_chunk::<2>().copied())
            .map(u16::from_le_bytes);
        Ok(magic_ok && version == Some(JOURNAL_VERSION_PLAIN))
    })
    .await
    .map_err(|e| {
        contextra_types::ContextraError::Storage(format!("Journal-Versionsprüfung: {e}").into())
    })?
}

/// Sucht an jeder Position hinter dem Bruch nach einem vollständigen Frame mit passender
/// Integritätsprüfung (v1: CRC-32; v2: AEAD mit Positions-AAD) und dekodierbarem Inhalt.
/// Position 0 ist der bereits verworfene Frame selbst.
fn contains_valid_frame(
    tail: &[u8],
    base_offset: u64,
    max_plan_bytes: u32,
    version: u16,
    file_key: Option<&KeyManager>,
) -> bool {
    (1..tail.len()).any(|start| {
        let Some(rest) = tail.get(start..) else {
            return false;
        };
        let Some((len_arr, rest)) = rest.split_first_chunk::<4>() else {
            return false;
        };
        let payload_len = u32::from_le_bytes(*len_arr);
        if payload_len == 0 || payload_len > max_plan_bytes {
            return false;
        }
        if version == JOURNAL_VERSION_ENC {
            let Some(fk) = file_key else {
                return false;
            };
            let Some((nonce, rest)) = rest.split_first_chunk::<12>() else {
                return false;
            };
            let Some((tag, rest)) = rest.split_first_chunk::<16>() else {
                return false;
            };
            let Some(ct) = rest.get(..payload_len as usize) else {
                return false;
            };
            let Ok(delta) = u64::try_from(start) else {
                return false;
            };
            let Some(frame_offset) = base_offset.checked_add(delta) else {
                return false;
            };
            let aad = journal_v2_aad(frame_offset, payload_len);
            match fk.decrypt_with_nonce_and_aad(nonce, &aad, ct, tag) {
                Ok(plain) => JournalRecord::decode_body(&plain).is_ok(),
                Err(_) => false,
            }
        } else {
            let Some((crc_arr, rest)) = rest.split_first_chunk::<4>() else {
                return false;
            };
            let Some(body) = rest.get(..payload_len as usize) else {
                return false;
            };
            crc32fast::hash(body) == u32::from_le_bytes(*crc_arr)
                && JournalRecord::decode_body(body).is_ok()
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use contextra_ports::erasure::KeyPattern;

    fn sample_id(b: u8) -> ErasureId {
        ErasureId([b; 16])
    }

    fn all_sample_records() -> Vec<JournalRecord> {
        let id = sample_id(0x11);
        let scope = ResolvedScope {
            id,
            target_kind: TargetKind::Tenant,
            keys: KeyScope::new(vec![
                (KeyPattern::Prefix(b"t:7:".to_vec()), Verdict::In),
                (KeyPattern::Exact(b"t:7:keep".to_vec()), Verdict::Out),
            ])
            .unwrap(),
            docs: vec![DocScope::Tenant {
                tenant: TenantId::try_new(7).unwrap(),
            }],
            plan_hash: [0x22; 32],
            unprovenanced: 3,
            expected_layers: Vec::new(),
        };
        let plan_blob = encode_resolved_scope(&scope).unwrap();
        vec![
            JournalRecord::Requested {
                id,
                target_hash: [0x33; 32],
                reason: ErasureReason::UserRequest,
                policy: ErasurePolicy {
                    reinsert: ReinsertPolicy::AllowAfterSealed,
                    sla_secs: 3600,
                    allow_g2_unavailable: true,
                },
                ts: 1_000_000,
            },
            JournalRecord::Planned {
                id,
                plan_hash: [0x22; 32],
                expected_layers: vec![
                    WitnessLayer::LsmMemtable,
                    WitnessLayer::SsTableAllLevels,
                    WitnessLayer::WalAllSegments,
                    WitnessLayer::Custom("test-layer".to_string()),
                ],
                plan_blob,
                unprovenanced: 3,
            },
            JournalRecord::GateIntent { id, ts: 1_000_001 },
            JournalRecord::Gated {
                id,
                gated_seq: 42,
                epoch: 7,
                ts: 1_000_002,
            },
            JournalRecord::KeysDestroying {
                id,
                vault_generation: 9,
            },
            JournalRecord::PurgeStart { id, ts: 1_000_003 },
            JournalRecord::LayerProgress {
                id,
                layer: WitnessLayer::HnswIndex,
                cursor: vec![1, 2, 3, 4],
                units_done: 100,
                bytes_freed: 4096,
                attempt: 1,
            },
            JournalRecord::StoreProgress {
                id,
                phase: 2,
                cursor: vec![5, 6],
                units_done: 12,
                bytes_freed: 8192,
                attempt: 1,
            },
            JournalRecord::CollapseKeys {
                id,
                entries: vec![(b"i:term1".to_vec(), 99)],
            },
            JournalRecord::TempFile {
                id,
                path: "sst-001.erase.tmp".to_string(),
            },
            JournalRecord::Verified {
                id,
                witness_root: [0x44; 32],
                attempt: 1,
            },
            JournalRecord::Sealed {
                id,
                guarantee: 0b0000_0111,
                exceptions: vec![
                    ErasureException::OutOfScopeExternalCopies,
                    ErasureException::LegalHold {
                        checkpoint: "cp-1".to_string(),
                    },
                    ErasureException::Unprovenanced { objects: 3 },
                ],
            },
            JournalRecord::Completed { id, ts: 1_000_010 },
            JournalRecord::Failed {
                id,
                layer: Some(WitnessLayer::WalAllSegments),
                kind: LayerErrorKind::Retryable,
                attempt: 2,
            },
            JournalRecord::Quarantined {
                id,
                layer: WitnessLayer::CsrGraph,
            },
            JournalRecord::Summary {
                id_hmac: [0x55; 32],
                plan_hmac: [0x66; 32],
                guarantee: 0b11,
                completed_at: 1_000_010,
            },
        ]
    }

    /// TST-STORE-JRN-1: Round-Trip aller 16 Frame-Typen.
    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[tokio::test]
    async fn test_jrn_1_roundtrip_all_16_types() {
        let dir = tempfile::tempdir().unwrap();
        let io = crate::io_seam::StoreEnv::system().io;
        let records = all_sample_records();

        {
            let opened =
                Journal::open(io.clone(), dir.path().to_path_buf(), 4096, 16 * 1024 * 1024)
                    .await
                    .unwrap();
            assert!(!opened.corrupt);
            let mut j = opened.journal;
            j.append_batch(&records).await.unwrap();
        }

        let reopened = Journal::open(io, dir.path().to_path_buf(), 4096, 16 * 1024 * 1024)
            .await
            .unwrap();
        assert!(!reopened.corrupt);
        assert!(!reopened.torn_tail_truncated);
        assert_eq!(reopened.records, records);

        if let JournalRecord::Planned { plan_blob, .. } = &reopened.records[1] {
            let decoded = decode_resolved_scope(plan_blob).unwrap();
            assert_eq!(decoded.plan_hash, [0x22; 32]);
            assert!(decoded.keys.contains(b"t:7:doc1"));
            assert!(!decoded.keys.contains(b"t:7:keep"));
        } else {
            panic!("expected Planned record");
        }
    }

    /// Ein Kurzschreiben an jeder Schreibstelle (Kopf, Anhang, Verdichtung): Entweder steht am
    /// Ende alles in der Datei, oder das Journal meldet den Fehler und ist vergiftet.
    #[tokio::test]
    async fn kurzschreiben_ist_nie_ein_stiller_erfolg() {
        use contextra_ports::Vfs as _;
        use contextra_testkit::crash_vfs::{CrashPolicy, CrashSeed, CrashVfs};
        use std::path::Path;
        async fn write(io: StoreIo, dir: &Path, records: &[JournalRecord]) -> (Journal, bool) {
            let opened = Journal::open(io, dir.to_path_buf(), 4096, 16 * 1024 * 1024).await;
            let mut j = opened.unwrap().journal;
            let ok = j.append_batch(records).await.is_ok() && j.compact(records).await.is_ok();
            (j, ok)
        }
        let dir = Path::new("/journal");
        let records = all_sample_records();
        for site in 0..3 {
            for keep in [0, 5] {
                let vfs = CrashVfs::new(CrashSeed(1));
                let io = StoreIo::new(Arc::new(vfs.clone()));
                vfs.create_dir_all(dir).unwrap();
                vfs.sync_dir(Path::new("/")).unwrap();
                vfs.short_write(dir, site, keep);
                let (journal, ok) = write(io, dir, &records).await;
                assert_eq!(ok, keep > 0, "Stelle {site}, {keep} Byte");
                assert_eq!(journal.is_poisoned(), !ok, "Stelle {site}, {keep} Byte");
                if ok {
                    let after = vfs.restart(CrashPolicy::DropUnsynced);
                    let io = StoreIo::new(Arc::new(after));
                    let opened = Journal::open(io, dir.to_path_buf(), 4096, 16 * 1024 * 1024);
                    assert_eq!(opened.await.unwrap().records, records, "Stelle {site}");
                }
            }
        }
    }

    /// TST-STORE-JRN-2: Golden-Test für kanonische Frame-Bytes.
    #[test]
    fn test_jrn_2_golden_layout() {
        let rec = JournalRecord::GateIntent {
            id: ErasureId([0xAA; 16]),
            ts: 0x0102_0304_0506_0708,
        };
        let frame = rec.encode_frame(1024).unwrap();
        // body: [type=3] + [16 x 0xAA] + [ts LE] = 25 bytes
        let body_len = u32::from_le_bytes(frame[0..4].try_into().unwrap());
        assert_eq!(body_len, 25);
        assert_eq!(frame[8], 3);
        assert_eq!(&frame[9..25], &[0xAA; 16]);
        assert_eq!(&frame[25..33], &0x0102_0304_0506_0708u64.to_le_bytes());
        let expected_crc = crc32fast::hash(&frame[8..33]);
        assert_eq!(
            u32::from_le_bytes(frame[4..8].try_into().unwrap()),
            expected_crc
        );
    }

    /// TST-STORE-JRN-3: CP-13/CP-14 (Torn Tail vs. Korruption in der Mitte).
    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[tokio::test]
    async fn test_jrn_3_torn_tail_vs_mid_corruption() {
        let dir = tempfile::tempdir().unwrap();
        let io = crate::io_seam::StoreEnv::system().io;
        let id = sample_id(0x01);
        let r1 = JournalRecord::GateIntent { id, ts: 10 };
        let r2 = JournalRecord::PurgeStart { id, ts: 20 };

        let end_after_r1;
        {
            let mut j = Journal::open(io.clone(), dir.path().to_path_buf(), 64, 1024 * 1024)
                .await
                .unwrap()
                .journal;
            j.append_batch(std::slice::from_ref(&r1)).await.unwrap();
            end_after_r1 = j.offset();
            j.append_batch(std::slice::from_ref(&r2)).await.unwrap();
        }

        // CP-13: Torn tail am Ende (CRC-Bitflip im letzten Frame) -> wird gekürzt, r1 bleibt erhalten.
        let log_path = dir.path().join(JOURNAL_FILE_NAME);
        let mut data = std::fs::read(&log_path).unwrap();
        let last_non_zero = data.iter().rposition(|b| *b != 0).unwrap();
        data[last_non_zero] ^= 0xFF;
        std::fs::write(&log_path, &data).unwrap();

        let res_torn = Journal::open(io.clone(), dir.path().to_path_buf(), 64, 1024 * 1024)
            .await
            .unwrap();
        assert!(!res_torn.corrupt);
        assert!(res_torn.torn_tail_truncated);
        assert_eq!(res_torn.records, vec![r1.clone()]);
        assert_eq!(res_torn.journal.offset(), end_after_r1);

        // CP-14: Zweites Frame anhängen und erstes Frame beschädigen -> JournalCorrupt!
        let mut j = res_torn.journal;
        j.append_batch(&[r2]).await.unwrap();
        drop(j);

        let mut data2 = std::fs::read(&log_path).unwrap();
        // Flip a byte inside the first frame body (offset 16 + 8 + 1 = 25)
        data2[25] ^= 0xFF;
        std::fs::write(&log_path, &data2).unwrap();

        let res_corrupt = Journal::open(io, dir.path().to_path_buf(), 64, 1024 * 1024)
            .await
            .unwrap();
        assert!(res_corrupt.corrupt);
        assert!(res_corrupt.journal.is_poisoned());
    }

    /// TST-STORE-JRN-4: Ein Einzelbitflip in einem Frame vor dem letzten darf bestätigte
    /// Folgeframes weder still verwerfen noch ihre Bytes von der Platte kürzen.
    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[tokio::test]
    async fn test_jrn_4_bitflip_vor_dem_letzten_frame_verwirft_nichts_still() {
        let dir = tempfile::tempdir().unwrap();
        let io = crate::io_seam::StoreEnv::system().io;
        let id = sample_id(0x04);
        let soll = vec![
            JournalRecord::GateIntent { id, ts: 10 },
            JournalRecord::PurgeStart { id, ts: 20 },
            JournalRecord::PurgeStart { id, ts: 30 },
            JournalRecord::PurgeStart { id, ts: 40 },
        ];
        let mut enden = vec![JOURNAL_HEADER_LEN];
        {
            let mut j = Journal::open(io.clone(), dir.path().to_path_buf(), 4096, 1024 * 1024)
                .await
                .unwrap()
                .journal;
            for r in &soll {
                j.append_batch(std::slice::from_ref(r)).await.unwrap();
                enden.push(j.offset() as usize);
            }
        }
        let log_path = dir.path().join(JOURNAL_FILE_NAME);
        let original = std::fs::read(&log_path).unwrap();
        let letzter_start = enden[enden.len() - 2];

        let mut verstoesse = Vec::new();
        for offset in JOURNAL_HEADER_LEN..letzter_start {
            for bit in 0..8 {
                let mut data = original.clone();
                data[offset] ^= 1 << bit;
                std::fs::write(&log_path, &data).unwrap();
                let res = Journal::open(io.clone(), dir.path().to_path_buf(), 4096, 1024 * 1024)
                    .await
                    .unwrap();
                drop(res.journal);
                if !res.corrupt || std::fs::read(&log_path).unwrap() != data {
                    verstoesse.push((offset, bit, res.corrupt, res.records.len()));
                }
            }
        }
        assert!(
            verstoesse.is_empty(),
            "{} Flips nicht als Korruption erkannt (offset, bit, corrupt, records): {:?}",
            verstoesse.len(),
            verstoesse.iter().take(8).collect::<Vec<_>>()
        );
    }

    /// TST-STORE-JRN-6: Schnitt an jedem Byte des letzten Frames heilt als Torn Tail,
    /// mit und ohne vorallokierten Nullbereich dahinter.
    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[tokio::test]
    async fn test_jrn_6_schnitt_an_jedem_byte_des_letzten_frames_heilt() {
        let dir = tempfile::tempdir().unwrap();
        let io = crate::io_seam::StoreEnv::system().io;
        let id = sample_id(0x06);
        let soll = vec![
            JournalRecord::GateIntent { id, ts: 10 },
            JournalRecord::PurgeStart { id, ts: 20 },
            JournalRecord::PurgeStart { id, ts: 30 },
        ];
        let mut enden = Vec::new();
        {
            let mut j = Journal::open(io.clone(), dir.path().to_path_buf(), 512, 1024 * 1024)
                .await
                .unwrap()
                .journal;
            for r in &soll {
                j.append_batch(std::slice::from_ref(r)).await.unwrap();
                enden.push(j.offset() as usize);
            }
        }
        let log_path = dir.path().join(JOURNAL_FILE_NAME);
        let original = std::fs::read(&log_path).unwrap();
        let (start, ende) = (enden[1], enden[2]);

        for schnitt in start..ende {
            let mit_nullen = {
                let mut d = original.clone();
                d[schnitt..].fill(0);
                d
            };
            for data in [original[..schnitt].to_vec(), mit_nullen] {
                std::fs::write(&log_path, &data).unwrap();
                let res = Journal::open(io.clone(), dir.path().to_path_buf(), 512, 1024 * 1024)
                    .await
                    .unwrap();
                assert!(!res.corrupt, "Schnitt bei {schnitt}");
                // Fehlende Endbytes, die ohnehin 0x00 sind, stellt das Padding wieder her.
                let unveraendert = data.get(start..ende) == original.get(start..ende);
                let erwartet = if unveraendert { &soll[..] } else { &soll[..2] };
                assert_eq!(res.records, erwartet, "Schnitt bei {schnitt}");
            }
        }
    }

    /// TST-STORE-JRN-5: Rollover/Verdichtung entfernt Zielbytes (Plan-Blob) nach Completed.
    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[tokio::test]
    async fn test_jrn_5_compaction_removes_target_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let io = crate::io_seam::StoreEnv::system().io;
        let canary = b"CANARY_SECRET_USER_KEY_999";
        let id = sample_id(0x77);
        let scope = ResolvedScope {
            id,
            target_kind: TargetKind::Subject,
            keys: KeyScope::new(vec![(KeyPattern::Prefix(canary.to_vec()), Verdict::In)]).unwrap(),
            docs: vec![],
            plan_hash: [0x88; 32],
            unprovenanced: 0,
            expected_layers: Vec::new(),
        };
        let plan_blob = encode_resolved_scope(&scope).unwrap();

        let mut j = Journal::open(io.clone(), dir.path().to_path_buf(), 64, 1024 * 1024)
            .await
            .unwrap()
            .journal;
        j.append_batch(&[
            JournalRecord::Requested {
                id,
                target_hash: [0x11; 32],
                reason: ErasureReason::UserRequest,
                policy: ErasurePolicy::default(),
                ts: 1,
            },
            JournalRecord::Planned {
                id,
                plan_hash: [0x88; 32],
                expected_layers: vec![WitnessLayer::LsmMemtable],
                plan_blob,
                unprovenanced: 0,
            },
            JournalRecord::Completed { id, ts: 2 },
        ])
        .await
        .unwrap();

        let before = std::fs::read(dir.path().join(JOURNAL_FILE_NAME)).unwrap();
        assert!(before.windows(canary.len()).any(|w| w == canary));

        // Verdichten auf Summary
        j.compact(&[JournalRecord::Summary {
            id_hmac: [0xAA; 32],
            plan_hmac: [0xBB; 32],
            guarantee: 0b11,
            completed_at: 2,
        }])
        .await
        .unwrap();

        let after = std::fs::read(dir.path().join(JOURNAL_FILE_NAME)).unwrap();
        assert!(!after.windows(canary.len()).any(|w| w == canary));
    }

    /// `AP3-6`: Verschlüsseltes Journal (`v2`) schreibt weder in `journal.log` noch in
    /// `journal.new` Klartext-`doc_key`-Bytes; falscher oder fehlender Schlüssel schlägt
    /// fail-closed fehl; richtiger Schlüssel rekonstruiert alle Records exakt.
    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[tokio::test]
    async fn test_jrn_enc_v2_roundtrip_no_plaintext_and_fail_closed() {
        use contextra_ports::Vfs as _;
        use contextra_testkit::crash_vfs::{CrashSeed, CrashVfs};
        use std::path::Path;

        let km = Arc::new(KeyManager::try_new("journal-passphrase", &[0x5Au8; 32]).unwrap());
        let wrong_km =
            Arc::new(KeyManager::try_new("wrong-journal-passphrase", &[0x5Au8; 32]).unwrap());
        let canary = b"CANARY_SECRET_DOC_KEY_ENC_V2_4711";

        let id = sample_id(0x99);
        let scope = ResolvedScope {
            id,
            target_kind: TargetKind::Document,
            keys: KeyScope::new(vec![(KeyPattern::Exact(canary.to_vec()), Verdict::In)]).unwrap(),
            docs: vec![],
            plan_hash: [0xAB; 32],
            unprovenanced: 0,
            expected_layers: Vec::new(),
        };
        let plan_blob = encode_resolved_scope(&scope).unwrap();
        let mut records = all_sample_records();
        records.push(JournalRecord::Planned {
            id,
            plan_hash: [0xAB; 32],
            expected_layers: vec![WitnessLayer::LsmMemtable],
            plan_blob,
            unprovenanced: 0,
        });

        let dir = tempfile::tempdir().unwrap();
        let io = crate::io_seam::StoreEnv::system().io;

        // 1. Schreiben im v2-Format: kein Klartext in journal.log.
        {
            let opened = Journal::open_with_key(
                io.clone(),
                dir.path().to_path_buf(),
                4096,
                16 * 1024 * 1024,
                Some(Arc::clone(&km)),
            )
            .await
            .unwrap();
            assert!(!opened.corrupt);
            let mut j = opened.journal;
            j.append_batch(&records).await.unwrap();

            let raw_after_append = std::fs::read(dir.path().join(JOURNAL_FILE_NAME)).unwrap();
            assert_eq!(
                u16::from_le_bytes(raw_after_append[8..10].try_into().unwrap()),
                JOURNAL_VERSION_ENC
            );
            assert!(
                !raw_after_append.windows(canary.len()).any(|w| w == canary),
                "journal.log darf nach append_batch keinen Klartext-doc_key enthalten"
            );

            // Verdichtung mit noch offenem Planned-Record: bleibt v2 und ohne Klartext.
            j.compact(&records).await.unwrap();
            let raw_after_compact = std::fs::read(dir.path().join(JOURNAL_FILE_NAME)).unwrap();
            assert_eq!(
                u16::from_le_bytes(raw_after_compact[8..10].try_into().unwrap()),
                JOURNAL_VERSION_ENC
            );
            assert!(
                !raw_after_compact.windows(canary.len()).any(|w| w == canary),
                "journal.log darf nach compact keinen Klartext-doc_key enthalten"
            );
        }

        // 2. Öffnen ohne Schlüssel (None) -> fail-closed.
        let no_key = Journal::open_with_key(
            io.clone(),
            dir.path().to_path_buf(),
            4096,
            16 * 1024 * 1024,
            None,
        )
        .await
        .unwrap();
        assert!(
            no_key.corrupt,
            "v2 ohne Schlüssel muss fail-closed scheitern"
        );
        assert!(no_key.journal.is_poisoned());

        // 3. Öffnen mit falschem Schlüssel -> fail-closed.
        let wrong = Journal::open_with_key(
            io.clone(),
            dir.path().to_path_buf(),
            4096,
            16 * 1024 * 1024,
            Some(Arc::clone(&wrong_km)),
        )
        .await
        .unwrap();
        assert!(
            wrong.corrupt,
            "v2 mit falschem Schlüssel muss fail-closed scheitern"
        );
        assert!(wrong.journal.is_poisoned());

        // 4. Öffnen mit richtigem Schlüssel -> exakte Rekonstruktion aller Records.
        let reopened = Journal::open_with_key(
            io.clone(),
            dir.path().to_path_buf(),
            4096,
            16 * 1024 * 1024,
            Some(Arc::clone(&km)),
        )
        .await
        .unwrap();
        assert!(!reopened.corrupt);
        assert!(!reopened.torn_tail_truncated);
        assert_eq!(reopened.records, records);

        // 5. Auch journal.new während compact enthält niemals Klartext-doc_key.
        let vfs_dir = Path::new("/enc_journal");
        let mut saw_journal_new = false;
        for at in 1..=10u64 {
            let vfs = CrashVfs::new(CrashSeed(at));
            let vio = StoreIo::new(Arc::new(vfs.clone()));
            vfs.create_dir_all(vfs_dir).unwrap();
            vfs.sync_dir(Path::new("/")).unwrap();
            let mut j = Journal::open_with_key(
                vio,
                vfs_dir.to_path_buf(),
                4096,
                16 * 1024 * 1024,
                Some(Arc::clone(&km)),
            )
            .await
            .unwrap()
            .journal;
            let start = vfs.op_count();
            vfs.crash_after(start + at);
            let _compact_res = j.compact(&records).await;
            let tree = vfs.snapshot_tree();
            for (path, file) in &tree.files {
                if path.ends_with(JOURNAL_NEW_NAME) {
                    saw_journal_new = true;
                }
                for bytes in [file.volatile.as_deref(), file.durable.as_deref()]
                    .into_iter()
                    .flatten()
                {
                    assert!(
                        !bytes.windows(canary.len()).any(|w| w == canary),
                        "{path:?} enthält Klartext-doc_key bei Crash-Op {at}"
                    );
                }
            }
        }
        assert!(
            saw_journal_new,
            "Positivkontrolle: journal.new muss während compact beobachtet worden sein"
        );
    }

    /// `AP3-6`: Ein v1-Altbestand öffnet im verschlüsselten Store lesbar und wird beim nächsten
    /// `compact` atomar auf verschlüsseltes v2 umgeschrieben.
    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[tokio::test]
    async fn test_jrn_v1_legacy_migrates_to_v2_on_compact() {
        let dir = tempfile::tempdir().unwrap();
        let io = crate::io_seam::StoreEnv::system().io;
        let km = Arc::new(KeyManager::try_new("migrate-passphrase", &[0x3Cu8; 32]).unwrap());
        let canary = b"CANARY_LEGACY_V1_MIGRATION_KEY";
        let id = sample_id(0x42);
        let scope = ResolvedScope {
            id,
            target_kind: TargetKind::Document,
            keys: KeyScope::new(vec![(KeyPattern::Exact(canary.to_vec()), Verdict::In)]).unwrap(),
            docs: vec![],
            plan_hash: [0x44; 32],
            unprovenanced: 0,
            expected_layers: Vec::new(),
        };
        let rec = JournalRecord::Planned {
            id,
            plan_hash: [0x44; 32],
            expected_layers: vec![WitnessLayer::LsmMemtable],
            plan_blob: encode_resolved_scope(&scope).unwrap(),
            unprovenanced: 0,
        };

        // Altbestand in v1 schreiben.
        {
            let mut j = Journal::open(io.clone(), dir.path().to_path_buf(), 512, 1024 * 1024)
                .await
                .unwrap()
                .journal;
            j.append_batch(std::slice::from_ref(&rec)).await.unwrap();
        }
        let plain_bytes = std::fs::read(dir.path().join(JOURNAL_FILE_NAME)).unwrap();
        assert!(plain_bytes.windows(canary.len()).any(|w| w == canary));

        // Mit Schlüssel öffnen -> liest v1 fehlerfrei, compact schreibt v2 ohne Klartext.
        let opened = Journal::open_with_key(
            io.clone(),
            dir.path().to_path_buf(),
            512,
            1024 * 1024,
            Some(Arc::clone(&km)),
        )
        .await
        .unwrap();
        assert!(!opened.corrupt);
        assert_eq!(opened.records, vec![rec.clone()]);
        let mut j = opened.journal;
        j.compact(std::slice::from_ref(&rec)).await.unwrap();
        drop(j);

        let enc_bytes = std::fs::read(dir.path().join(JOURNAL_FILE_NAME)).unwrap();
        assert_eq!(
            u16::from_le_bytes(enc_bytes[8..10].try_into().unwrap()),
            JOURNAL_VERSION_ENC
        );
        assert!(!enc_bytes.windows(canary.len()).any(|w| w == canary));

        // Erneut öffnen mit Schlüssel -> identische Daten.
        let reopened =
            Journal::open_with_key(io, dir.path().to_path_buf(), 512, 1024 * 1024, Some(km))
                .await
                .unwrap();
        assert!(!reopened.corrupt);
        assert_eq!(reopened.records, vec![rec]);
    }

    /// `AP3-8`: `reject_legacy_v1 == true` lehnt ein v1-Klartextjournal im verschlüsselten Store
    /// fail-closed ab; `is_legacy_v1_on_disk` meldet `true` für v1 und `false` nach v2-Migration.
    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[tokio::test]
    async fn test_jrn_strict_rejects_legacy_v1() {
        let dir = tempfile::tempdir().unwrap();
        let io = crate::io_seam::StoreEnv::system().io;
        let km = Arc::new(KeyManager::try_new("strict-passphrase", &[0x5Au8; 32]).unwrap());
        let rec = JournalRecord::GateIntent {
            id: sample_id(0x99),
            ts: 123,
        };

        assert!(!is_legacy_v1_on_disk(&io, dir.path()).await.unwrap());
        {
            let mut j = Journal::open(io.clone(), dir.path().to_path_buf(), 512, 1024 * 1024)
                .await
                .unwrap()
                .journal;
            j.append_batch(std::slice::from_ref(&rec)).await.unwrap();
        }
        assert!(is_legacy_v1_on_disk(&io, dir.path()).await.unwrap());

        let strict = Journal::open_with_key_options(
            io.clone(),
            dir.path().to_path_buf(),
            512,
            1024 * 1024,
            Some(Arc::clone(&km)),
            true,
        )
        .await
        .unwrap();
        assert!(strict.corrupt);
        assert!(strict.journal.is_poisoned());

        let compat = Journal::open_with_key(
            io.clone(),
            dir.path().to_path_buf(),
            512,
            1024 * 1024,
            Some(Arc::clone(&km)),
        )
        .await
        .unwrap();
        assert!(!compat.corrupt);
        assert!(compat.journal.was_legacy_v1());
        let mut j = compat.journal;
        j.compact(std::slice::from_ref(&rec)).await.unwrap();
        drop(j);

        assert!(!is_legacy_v1_on_disk(&io, dir.path()).await.unwrap());
        let strict_ok = Journal::open_with_key_options(
            io,
            dir.path().to_path_buf(),
            512,
            1024 * 1024,
            Some(km),
            true,
        )
        .await
        .unwrap();
        assert!(!strict_ok.corrupt);
        assert!(!strict_ok.journal.was_legacy_v1());
        assert_eq!(strict_ok.records, vec![rec]);
    }

    /// `AP5`: Roundtrip der neuen Tags 17 (`KeysDestroyed`), 18 (`KeyPlan`) und 19 (`CompletedV2`)
    /// im Klartextjournal (v1) sowie im verschlüsselten Journal (v2), samt Grenzen.
    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[tokio::test]
    async fn test_jrn_ap5_roundtrip_tags_17_18_19_v1_and_v2() {
        let io = crate::io_seam::StoreEnv::system().io;
        let id = sample_id(0xA5);
        let records = vec![
            JournalRecord::KeyPlan {
                id,
                targets: vec![
                    KeyRevocationTarget {
                        kind: KeyRevocationTarget::KIND_DOCUMENT,
                        id_hash: [0x11; 16],
                    },
                    KeyRevocationTarget {
                        kind: KeyRevocationTarget::KIND_SUBJECT,
                        id_hash: [0x22; 16],
                    },
                    KeyRevocationTarget {
                        kind: KeyRevocationTarget::KIND_HOLD,
                        id_hash: [0x33; 16],
                    },
                ],
            },
            JournalRecord::KeyPlan {
                id,
                targets: Vec::new(),
            },
            JournalRecord::KeysDestroyed { id, key_epoch: 42 },
            JournalRecord::CompletedV2 {
                id,
                ts: 1_700_000_123_456,
                purged_seq: 9_876,
            },
        ];

        // 1. Klartext-Journal (v1)
        let dir_v1 = tempfile::tempdir().unwrap();
        {
            let mut j = Journal::open(
                io.clone(),
                dir_v1.path().to_path_buf(),
                4096,
                16 * 1024 * 1024,
            )
            .await
            .unwrap()
            .journal;
            j.append_batch(&records).await.unwrap();
        }
        let reopened_v1 = Journal::open(
            io.clone(),
            dir_v1.path().to_path_buf(),
            4096,
            16 * 1024 * 1024,
        )
        .await
        .unwrap();
        assert!(!reopened_v1.corrupt);
        assert!(!reopened_v1.torn_tail_truncated);
        assert_eq!(reopened_v1.records, records);

        // 2. Verschlüsseltes Journal (v2) inkl. compact
        let dir_v2 = tempfile::tempdir().unwrap();
        let km = Arc::new(KeyManager::try_new("ap5-journal-pass", &[0xA5u8; 32]).unwrap());
        {
            let mut j = Journal::open_with_key(
                io.clone(),
                dir_v2.path().to_path_buf(),
                4096,
                16 * 1024 * 1024,
                Some(Arc::clone(&km)),
            )
            .await
            .unwrap()
            .journal;
            j.append_batch(&records).await.unwrap();
            j.compact(&records).await.unwrap();
        }
        let reopened_v2 = Journal::open_with_key(
            io,
            dir_v2.path().to_path_buf(),
            4096,
            16 * 1024 * 1024,
            Some(km),
        )
        .await
        .unwrap();
        assert!(!reopened_v2.corrupt);
        assert!(!reopened_v2.torn_tail_truncated);
        assert_eq!(reopened_v2.records, records);

        // 3. Fail-Closed-Grenzen für Tag 18
        let bad_kind = JournalRecord::KeyPlan {
            id,
            targets: vec![KeyRevocationTarget {
                kind: 99,
                id_hash: [0x44; 16],
            }],
        };
        assert!(matches!(
            bad_kind.encode_frame(16 * 1024 * 1024),
            Err(ErasureError::InvalidTarget(_))
        ));

        let too_many = JournalRecord::KeyPlan {
            id,
            targets: vec![
                KeyRevocationTarget {
                    kind: KeyRevocationTarget::KIND_DOCUMENT,
                    id_hash: [0x55; 16],
                };
                MAX_KEY_REVOCATION_TARGETS + 1
            ],
        };
        assert!(matches!(
            too_many.encode_frame(16 * 1024 * 1024),
            Err(ErasureError::InvalidTarget(_))
        ));
    }
}
