//! Gemeinsamer Zustand der Löschkette einer Engine-Instanz.
//!
//! Genau ein Weg führt einen Auftrag von jedem erreichten Journalzustand bis `Completed`
//! ([`super::kernel::drive_job`]). Ihn benutzen `erase`, der Neustart und der
//! Wiederaufnahme-Worker; [`ErasureDriver::run`] lässt immer nur einen davon arbeiten.
//!
//! Dauerhafte Marken im Store, beide als freie KV-Schlüssel außerhalb von `t:…:c:…`:
//!
//! - **Absicht** (`erase-intent:`): entsteht im selben Commit wie das Retire einer Löschung bis
//!   `Purged` und schließt die Lücke bis zum Journal-Auftrag. Ihr Schlüssel gehört zum Auftrag
//!   und wird mit den Daten physisch entfernt.
//! - **Löschbeleg** (`erase-receipt:`): entsteht nach `Completed`. Der Schlüssel ist ein MAC mit
//!   dem Installationsschlüssel, der Beleg nennt also kein Dokument im Klartext.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::AtomicU64;
use std::sync::Arc;

use bytes::Bytes;
use contextra_crypto::InstallKey;
use contextra_types::{
    CatalogColId, CollectionName, ContextraError, DocKey, ErasureId, ErasurePolicy, ErasureReason,
    ReinsertPolicy, Result, TenantId,
};
use parking_lot::Mutex;
use tokio::sync::{watch, Notify};

use super::EraseOptions;

/// Präfix aller Absichten.
pub(crate) const INTENT_PREFIX: &[u8] = b"erase-intent:";
const RECEIPT_PREFIX: &str = "erase-receipt:";
const MARK_VERSION: u8 = 1;

/// Prozesslokaler Zustand; wird von der `Engine` besessen und an jedes Handle geteilt.
#[derive(Default)]
pub(crate) struct ErasureDriver {
    /// Nur ein Bereinigungslauf zugleich. Rang: nach den Dokumentsperren.
    pub(crate) run: tokio::sync::Mutex<()>,
    /// Weckt den Wiederaufnahme-Worker.
    pub(crate) wake: Notify,
    /// Beendet Worker und laufende Bereinigungen an der nächsten Tick-Grenze.
    stop: watch::Sender<bool>,
    /// Gescheiterte Läufe des Workers seit dem Öffnen.
    pub(crate) failures: AtomicU64,
    /// Collections, deren Verdichtung ein Löschauftrag zurückgestellt hat.
    pub(crate) deferred: Mutex<BTreeSet<(TenantId, CatalogColId)>>,
    /// Fundstellen je Dokument in abgelösten Generationen.
    pub(crate) old_generations: Mutex<BTreeMap<(TenantId, CatalogColId), Arc<OldGenerations>>>,
}

impl ErasureDriver {
    pub(crate) fn request_stop(&self) {
        self.stop.send_replace(true);
    }

    pub(crate) fn is_stopped(&self) -> bool {
        *self.stop.borrow()
    }

    /// Kehrt zurück, sobald der Stopp verlangt ist, auch wenn er vor dem Aufruf kam. Worker und
    /// laufende Bereinigungen warten unabhängig voneinander.
    pub(crate) async fn stopped(&self) {
        let mut rx = self.stop.subscribe();
        // Der Sender gehört `self` und lebt damit länger als dieses Warten.
        while !*rx.borrow_and_update() {
            if rx.changed().await.is_err() {
                return;
            }
        }
    }
}

/// Fundstellen `(Hash des Dokumentschlüssels, Generation, Slot)` aller Generationen vor `upto`,
/// sortiert. Abgelöste Generationen erhalten nie neue Datensätze, der Index veraltet daher nur
/// durch Löschungen; ein fehlender Datensatz wird beim Nachlesen übersprungen.
#[derive(Default)]
pub(crate) struct OldGenerations {
    pub(crate) upto: u64,
    pub(crate) entries: Vec<(u64, u64, u32)>,
}

impl OldGenerations {
    pub(crate) fn hash(doc_key: &DocKey) -> u64 {
        blake3::hash(doc_key.as_bytes())
            .as_bytes()
            .first_chunk::<8>()
            .map_or(0, |b| u64::from_be_bytes(*b))
    }

    /// Mögliche Fundstellen eines Dokuments; der Aufrufer prüft den Schlüssel im Datensatz.
    pub(crate) fn candidates(&self, doc_key: &DocKey) -> impl Iterator<Item = (u64, u32)> + '_ {
        let want = Self::hash(doc_key);
        let start = self.entries.partition_point(|(h, _, _)| *h < want);
        self.entries
            .iter()
            .skip(start)
            .take_while(move |(h, _, _)| *h == want)
            .map(|(_, gen, slot)| (*gen, *slot))
    }
}

/// Schlüssel der Absicht für ein Dokument.
pub(crate) fn intent_key(tenant: TenantId, col: CatalogColId, doc_key: &DocKey) -> Bytes {
    let mut key = INTENT_PREFIX.to_vec();
    key.extend_from_slice(format!("{}:{}:", tenant.as_u64(), col.as_u32()).as_bytes());
    key.extend_from_slice(doc_key.as_bytes());
    Bytes::from(key)
}

fn malformed(what: &str) -> ContextraError {
    ContextraError::Serialization(format!("{what} der Löschkette nicht lesbar").into())
}

/// Umkehrung von [`intent_key`].
pub(crate) fn decode_intent_key(key: &[u8]) -> Result<(TenantId, CatalogColId, DocKey)> {
    let rest = key
        .strip_prefix(INTENT_PREFIX)
        .ok_or_else(|| malformed("Absichtsschlüssel"))?;
    let mut parts = rest.splitn(3, |b| *b == b':');
    let mut number = || {
        let bad = || malformed("Absichtsschlüssel");
        let part = parts.next().ok_or_else(bad)?;
        let text = std::str::from_utf8(part).map_err(|_| bad())?;
        text.parse::<u64>().map_err(|_| bad())
    };
    let tenant = TenantId(number()?);
    let col = u32::try_from(number()?).map_err(|_| malformed("Absichtsschlüssel"))?;
    let doc = parts.next().ok_or_else(|| malformed("Absichtsschlüssel"))?;
    Ok((tenant, CatalogColId(col), DocKey::try_new(doc.to_vec())?))
}

/// Wert der Absicht: Grund, Richtlinie und Name der Collection, damit die Wiederaufnahme den
/// Auftrag so stellt, wie der Aufrufer ihn wollte.
pub(crate) fn encode_intent(options: &EraseOptions, name: &CollectionName) -> Result<Bytes> {
    let reason = match options.reason {
        ErasureReason::UserRequest => 1u8,
        ErasureReason::LegalRequest => 2,
        ErasureReason::RetentionExpiry => 3,
        ErasureReason::OperatorAction => 4,
        ErasureReason::TenantOffboarding => 5,
        other => {
            return Err(ContextraError::InvalidInput(
                format!("Löschgrund {other:?} wird nicht unterstützt").into(),
            ))
        }
    };
    let reinsert = match options.policy.reinsert {
        ReinsertPolicy::Deny => 0u8,
        ReinsertPolicy::AllowAfterSealed => 1,
    };
    let mut out = vec![
        MARK_VERSION,
        reason,
        reinsert,
        u8::from(options.policy.allow_g2_unavailable),
    ];
    out.extend_from_slice(&options.policy.sla_secs.to_le_bytes());
    out.extend_from_slice(name.as_str().as_bytes());
    Ok(Bytes::from(out))
}

/// Umkehrung von [`encode_intent`].
pub(crate) fn decode_intent(value: &[u8]) -> Result<(EraseOptions, CollectionName)> {
    let bad = || malformed("Absicht");
    let (head, rest) = value.split_first_chunk::<4>().ok_or_else(bad)?;
    let (sla, name) = rest.split_first_chunk::<8>().ok_or_else(bad)?;
    let [version, reason, reinsert, allow_g2] = *head;
    if version != MARK_VERSION {
        return Err(bad());
    }
    let options = EraseOptions {
        reason: match reason {
            1 => ErasureReason::UserRequest,
            2 => ErasureReason::LegalRequest,
            3 => ErasureReason::RetentionExpiry,
            4 => ErasureReason::OperatorAction,
            5 => ErasureReason::TenantOffboarding,
            _ => return Err(bad()),
        },
        policy: ErasurePolicy {
            reinsert: match reinsert {
                0 => ReinsertPolicy::Deny,
                1 => ReinsertPolicy::AllowAfterSealed,
                _ => return Err(bad()),
            },
            sla_secs: u64::from_le_bytes(*sla),
            allow_g2_unavailable: allow_g2 != 0,
        },
        // Über Ableitungen hat schon der Aufruf entschieden.
        derived: super::DerivedPolicy::Keep,
    };
    let name = std::str::from_utf8(name).map_err(|_| bad())?;
    Ok((options, CollectionName::try_new(name.to_string())?))
}

/// Löschbeleg eines Dokuments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Receipt {
    pub(crate) id: ErasureId,
    pub(crate) completed_at_ms: u64,
    /// Die Wiederaufnahme hat den Auftrag beendet: Der Aufrufer von `erase` kennt nur den
    /// Fehler und darf beim Wiederholen Erfolg statt `NotFound` erhalten.
    pub(crate) resumed: bool,
}

impl Receipt {
    pub(crate) fn key(
        install_key: &InstallKey,
        tenant: TenantId,
        col: CatalogColId,
        doc_hex: &str,
    ) -> Result<Bytes> {
        let mut key = RECEIPT_PREFIX.to_string();
        for part in 0..2u8 {
            let marker = install_key
                .marker(&format!(
                    "erase-receipt/{part}/{}/{}/{doc_hex}",
                    tenant.as_u64(),
                    col.as_u32()
                ))
                .map_err(|e| ContextraError::Internal(format!("Löschbeleg: {e}").into()))?;
            for byte in marker {
                key.push_str(&format!("{byte:02x}"));
            }
        }
        Ok(Bytes::from(key))
    }

    pub(crate) fn encode(&self) -> Bytes {
        let mut out = vec![MARK_VERSION, u8::from(self.resumed)];
        out.extend_from_slice(&self.id.0);
        out.extend_from_slice(&self.completed_at_ms.to_le_bytes());
        Bytes::from(out)
    }

    pub(crate) fn decode(value: &[u8]) -> Result<Self> {
        let bad = || malformed("Löschbeleg");
        let (head, rest) = value.split_first_chunk::<2>().ok_or_else(bad)?;
        let (id, at) = rest.split_first_chunk::<16>().ok_or_else(bad)?;
        let [version, resumed] = *head;
        if version != MARK_VERSION {
            return Err(bad());
        }
        Ok(Self {
            id: ErasureId(*id),
            completed_at_ms: u64::from_le_bytes(<[u8; 8]>::try_from(at).map_err(|_| bad())?),
            resumed: resumed != 0,
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn absicht_und_beleg_sind_verlustfrei() {
        let doc = DocKey::try_new(b"a:b:\xff".to_vec()).unwrap();
        let key = intent_key(TenantId(7), CatalogColId(3), &doc);
        assert_eq!(
            decode_intent_key(&key).unwrap(),
            (TenantId(7), CatalogColId(3), doc)
        );
        let options = EraseOptions {
            reason: ErasureReason::LegalRequest,
            policy: ErasurePolicy {
                reinsert: ReinsertPolicy::AllowAfterSealed,
                sla_secs: 9,
                allow_g2_unavailable: true,
            },
            derived: crate::erasure::DerivedPolicy::Keep,
        };
        let name = CollectionName::try_new("default".to_string()).unwrap();
        let (got, got_name) = decode_intent(&encode_intent(&options, &name).unwrap()).unwrap();
        assert_eq!((got.reason, got.policy), (options.reason, options.policy));
        assert_eq!(got_name, name);
        let receipt = Receipt {
            id: ErasureId([5; 16]),
            completed_at_ms: 42,
            resumed: true,
        };
        assert_eq!(Receipt::decode(&receipt.encode()).unwrap(), receipt);
        assert!(Receipt::decode(b"x").is_err());
        assert!(decode_intent(b"\x02").is_err());
    }
}
