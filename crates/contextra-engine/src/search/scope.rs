//! # Modul: search::scope
//!
//! **Zweck:** `QueryScope` als einziger Lese-Eingang der Engine (`SPEC §8.2`, `D-71`, `I-ENG-2`).
//!
//! `allowed = Sichtbar(seq) ∩ AccessFilter(Principal) ∖ Taint(falls exclude_tainted)
//!            ∖ G1-gesperrt ∩ FilterIndex(Metadaten) ∩ RelationScope`
//!
//! Die Menge steht fest, bevor ein Signal rechnet (`INV-SEARCH-3`). Ersetzte Fassungen fehlen
//! schon in `Sichtbar(seq)`: Der neue Stand zieht ihre Slots im selben Commit zurück.
//!
//! `QueryScope` ist bewusst **nicht** `Clone`. Alle Signale und die Hydration erhalten
//! `&QueryScope` derselben Instanz.

use std::collections::BTreeSet;
use std::sync::Arc;

use contextra_store::txn::SnapshotGuard;
use contextra_types::{ChunkSlot, CommitSeq, ContextraError, FilterExpr, Result, TenantId};
use roaring::RoaringBitmap;

use crate::apply::view_slot::{ConsistentSnapshot, PrevPinGuard};
use crate::apply::views::{CollectionView, ReaderGuard};
use crate::erasure::ErasureGate;
use crate::relations::RelationScope;

/// Identität und ACL-Labels eines Aufrufers (`D-54`).
#[derive(Debug, Clone, PartialEq, Eq)]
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

/// Fachliche Einschränkungen einer Anfrage, zusätzlich zu den Zugriffsregeln.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Constraints<'a> {
    pub(crate) metadata: Option<&'a FilterExpr>,
    pub(crate) relation: Option<&'a RelationScope>,
}

/// Ergebnis der Zulassung eines Lesezugriffs. Wer einen Scope will, muss den zweiten Fall
/// behandeln.
pub(crate) enum Admission {
    Granted(QueryScope),
    /// Die `MandatorySync`-Schichten sind noch im Aufbau (`Z-9`, `F-01`, `D-184`).
    Rebuilding(CommitSeq),
}

impl Admission {
    /// Für Lesewege ohne eigene Antwortform: Der Aufbau ist ein vorübergehender Zustand.
    pub(crate) fn require(self) -> Result<QueryScope> {
        match self {
            Self::Granted(scope) => Ok(scope),
            Self::Rebuilding(_) => Err(ContextraError::Overloaded {
                retry_after_ms: 100,
            }),
        }
    }
}

/// Die drei Bedingungen jedes Lesezugriffs mit [`Principal`], an **einer** Stelle (`B-736`):
/// eigener Mandant (`EN-2`), gültiger Pin (`D-103`), Sicherheitsschichten bereit (`Z-9`).
/// `Some` heißt: nicht zugelassen, weil noch im Aufbau.
fn admit(
    view: &CollectionView,
    pin: &SnapshotGuard,
    principal: &Principal,
) -> Result<Option<Admission>> {
    // I-ENG-9: Keine Auskunft, ob die Collection existiert.
    if principal.tenant != view.tenant {
        return Err(ContextraError::NotFound("collection".into()));
    }
    pin.check_valid()?;
    Ok((!view.is_security_index_ready()).then(|| Admission::Rebuilding(pin.commit_seq())))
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
    /// Hält `ViewSlot::previous`, solange ein Pin `< current.cutover_seq()` aktiv ist (`B-714`).
    _prev_guard: Option<PrevPinGuard<CollectionView>>,
}

impl QueryScope {
    /// Baut einen `QueryScope` aus einem [`ConsistentSnapshot`], dem `Principal`, dem
    /// `ErasureGate` und den `ScopeOpts`. Fachliche Filter legt [`Self::narrowed`] darüber.
    pub(crate) fn build(
        snapshot: ConsistentSnapshot<SnapshotGuard, CollectionView>,
        principal: &Principal,
        gate: Arc<ErasureGate>,
        opts: ScopeOpts,
    ) -> Result<Admission> {
        let ConsistentSnapshot {
            pin,
            view,
            _prev_guard,
        } = snapshot;
        if let Some(refused) = admit(&view, &pin, principal)? {
            return Ok(refused);
        }
        let seq = pin.commit_seq();
        let reader = view.enter(seq);

        // 1. Sichtbare Slots am CommitSeq.
        let max_slot = view.next_slot.load(std::sync::atomic::Ordering::Acquire);
        let visible = view.vis.visible_bitmap(seq, max_slot);

        // 2. Zugriffsregeln (gemeinsam mit `build_points`).
        let allowed = apply_rules(&view, principal, &gate, opts, visible);
        Ok(Admission::Granted(Self::assemble(
            pin,
            reader,
            _prev_guard,
            view,
            gate,
            principal,
            opts,
            allowed,
        )))
    }

    /// Wie [`Self::build`], prüft aber nur die übergebenen `slots` (`B-704`): Kosten hängen von
    /// der Zahl der Slots ab, nicht von der Größe der Collection. Das Ergebnis gleicht
    /// `build(..).allowed ∩ slots` ohne Metadatenfilter.
    pub(crate) fn build_points(
        snapshot: ConsistentSnapshot<SnapshotGuard, CollectionView>,
        principal: &Principal,
        gate: Arc<ErasureGate>,
        opts: ScopeOpts,
        slots: &[ChunkSlot],
    ) -> Result<Admission> {
        let ConsistentSnapshot {
            pin,
            view,
            _prev_guard,
        } = snapshot;
        if let Some(refused) = admit(&view, &pin, principal)? {
            return Ok(refused);
        }
        let seq = pin.commit_seq();
        let reader = view.enter(seq);

        let max_slot = view.next_slot.load(std::sync::atomic::Ordering::Acquire);
        let visible: RoaringBitmap = slots
            .iter()
            .filter(|s| s.0 < max_slot && view.vis.visible(**s, seq))
            .map(|s| s.0)
            .collect();

        let allowed = apply_rules(&view, principal, &gate, opts, visible);
        Ok(Admission::Granted(Self::assemble(
            pin,
            reader,
            _prev_guard,
            view,
            gate,
            principal,
            opts,
            allowed,
        )))
    }

    /// Schneidet die fachlichen Einschränkungen heraus. `None`: `should_stop` hat abgebrochen.
    /// Der Scope geht dabei verloren, damit niemand mit halb gebautem Filter sucht (`D-186`).
    pub(crate) fn narrowed(
        mut self,
        constraints: Constraints<'_>,
        should_stop: &dyn Fn() -> bool,
    ) -> Option<Self> {
        if should_stop() {
            return None;
        }
        {
            let state = self.view.state.read();
            // Metadatenfilter vor Score und Top-k (`E-2`).
            if let Some(expr) = constraints.metadata {
                self.allowed = state.metadata.eval(expr, &self.allowed, should_stop)?;
            }
            if let Some(scope) = constraints.relation {
                self.allowed = state.relations.slots_of(
                    &scope.entity,
                    &self.allowed,
                    &scope.time,
                    should_stop,
                )?;
            }
        }
        Some(self)
    }

    #[allow(clippy::too_many_arguments)]
    fn assemble(
        pin: SnapshotGuard,
        reader: ReaderGuard,
        prev_guard: Option<PrevPinGuard<CollectionView>>,
        view: Arc<CollectionView>,
        gate: Arc<ErasureGate>,
        principal: &Principal,
        opts: ScopeOpts,
        allowed: RoaringBitmap,
    ) -> Self {
        Self {
            seq: pin.commit_seq(),
            tenant: principal.tenant,
            allowed,
            exclude_tainted: opts.exclude_tainted,
            view,
            gate,
            principal: principal.clone(),
            _pin: pin,
            _reader: reader,
            _prev_guard: prev_guard,
        }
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

/// Die Zugriffsregeln des `QueryScope` in **einer** Funktion (`B-704`): ACL (`D-54`),
/// Taint-Ausschluss und G1-Sperre. `visible` sind die am Lesestand sichtbaren Kandidaten
/// (alle Slots in `build`, nur die angefragten in `build_points`).
fn apply_rules(
    view: &CollectionView,
    principal: &Principal,
    gate: &ErasureGate,
    opts: ScopeOpts,
    mut allowed: RoaringBitmap,
) -> RoaringBitmap {
    let state = view.state.read();

    // ACL: Dokumente ohne Label oder mit einem Label des Principals.
    let mut acl_allowed = &allowed & &state.no_acl;
    for label in &principal.labels {
        if let Some(bm) = state.acl_by_label.get(label.as_ref()) {
            acl_allowed |= &allowed & bm;
        }
    }
    allowed = acl_allowed;

    if opts.exclude_tainted {
        allowed -= &state.tainted;
    }

    // G1-gesperrte Slots (ErasureGate).
    let blocked = gate.blocked_bitmap(principal.tenant, view.col, view.gen);
    allowed -= &blocked;
    allowed
}
