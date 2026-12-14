//! # Modul: search::scope
//!
//! **Zweck:** `QueryScope` als einziger Lese-Eingang der Engine (`SPEC §8.2`, `D-71`, `I-ENG-2`).
//!
//! `allowed = Sichtbar(seq) ∩ FilterIndex(Metadaten, Zeit) ∩ AccessFilter(Principal)
//!            ∖ G1-gesperrt ∖ Taint(falls exclude_tainted) ∖ Ersetzt(seq)`
//!
//! `QueryScope` ist bewusst **nicht** `Clone`. Alle Signale und die Hydration erhalten
//! `&QueryScope` derselben Instanz.

use std::collections::BTreeSet;
use std::sync::Arc;

use contextra_store::txn::SnapshotGuard;
use contextra_types::{CommitSeq, FilterExpr, Result, TenantId};
use roaring::RoaringBitmap;

use crate::apply::views::{CollectionView, ReaderGuard};
use crate::erasure::ErasureGate;

/// Identität und ACL-Labels eines Aufrufers (`D-54`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Principal {
    /// Mandant des Aufrufers.
    pub tenant: TenantId,
    /// ACL-Labels, die der Aufrufer besitzt.
    pub labels: BTreeSet<Box<str>>,
}

impl Principal {
    /// Erzeugt einen Principal für einen Mandanten ohne zusätzliche ACL-Labels.
    pub fn for_tenant(tenant: TenantId) -> Self {
        Self {
            tenant,
            labels: BTreeSet::new(),
        }
    }

    /// Prüft die ACL-Regel (`D-54`): Dokument ohne Label ist erlaubt, sonst muss
    /// der Schnitt mit den Principal-Labels nicht leer sein.
    pub fn allows(&self, doc_labels: &BTreeSet<String>) -> bool {
        if doc_labels.is_empty() {
            return true;
        }
        doc_labels.iter().any(|l| self.labels.contains(l.as_str()))
    }
}

/// Optionen für den Aufbau eines `QueryScope`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScopeOpts {
    /// Tainted Chunks ausschließen (Standard: `true`).
    pub exclude_tainted: bool,
}

impl Default for ScopeOpts {
    fn default() -> Self {
        Self {
            exclude_tainted: true,
        }
    }
}

/// Einziger Lese-Eingang für alle Signale, Direktzugriffe (`get`, `explain`, `export`)
/// und die Hydration (`I-ENG-2`). Bewusst nicht `Clone`.
pub struct QueryScope {
    pub(crate) seq: CommitSeq,
    pub(crate) tenant: TenantId,
    pub(crate) allowed: RoaringBitmap,
    pub(crate) exclude_tainted: bool,
    pub(crate) view: Arc<CollectionView>,
    pub(crate) gate: Arc<ErasureGate>,
    pub(crate) principal: Principal,
    pub(crate) _pin: SnapshotGuard,
    /// Hält die Postings dieses Lesestands.
    _reader: ReaderGuard,
}

impl QueryScope {
    /// Baut einen `QueryScope` aus einem `SnapshotGuard`, der fixierten `CollectionView`,
    /// einem optionalen Metadaten-Filter-Bitmap, dem `Principal`, dem `ErasureGate` und
    /// den `ScopeOpts`.
    pub(crate) fn build(
        pin: SnapshotGuard,
        view: Arc<CollectionView>,
        filter: Option<&FilterExpr>,
        principal: &Principal,
        gate: Arc<ErasureGate>,
        opts: ScopeOpts,
    ) -> Result<Self> {
        pin.check_valid()?;
        let seq = pin.commit_seq();
        let reader = view.enter(seq);

        // 1. Sichtbare Slots am CommitSeq.
        let max_slot = view.next_slot.load(std::sync::atomic::Ordering::Acquire);
        let mut allowed = view.vis.visible_bitmap(seq, max_slot);

        // 2. ACL-Filter (D-54), Taint-Ausschluss, G1-Sperre und Metadatenfilter (`E-2`).
        {
            let state = view.state.read();
            let mut acl_allowed = state.no_acl.clone();
            for label in &principal.labels {
                if let Some(bm) = state.acl_by_label.get(label.as_ref()) {
                    acl_allowed |= bm;
                }
            }
            allowed &= &acl_allowed;

            // Taint-Ausschluss.
            if opts.exclude_tainted {
                allowed -= &state.tainted;
            }

            // G1-gesperrte Slots (ErasureGate).
            let blocked = gate.blocked_bitmap(principal.tenant, view.col, view.gen);
            allowed -= &blocked;

            // Metadatenfilter vor Score und Top-k (`E-2`).
            if let Some(expr) = filter {
                allowed = state.metadata.eval(expr, &allowed);
            }
        }

        Ok(Self {
            seq,
            tenant: principal.tenant,
            allowed,
            exclude_tainted: opts.exclude_tainted,
            view,
            gate,
            principal: principal.clone(),
            _pin: pin,
            _reader: reader,
        })
    }

    /// Prüft vor einem Zugriff, ob der Pin abgelaufen ist (`D-103`).
    pub fn check_not_expired(&self) -> Result<()> {
        self._pin.check_valid()
    }

    /// Liefert den `CommitSeq` dieses Scopes.
    pub fn seq(&self) -> CommitSeq {
        self.seq
    }

    /// Liefert den Mandanten dieses Scopes.
    pub fn tenant(&self) -> TenantId {
        self.tenant
    }

    /// Liefert die zulässige Slot-Bitmap (`allowed`).
    pub fn allowed(&self) -> &RoaringBitmap {
        &self.allowed
    }

    /// Prüft, ob ein bestimmter Slot im Scope sichtbar ist.
    pub fn contains_slot(&self, slot: contextra_types::ChunkSlot) -> bool {
        self.allowed.contains(slot.0)
    }
}
