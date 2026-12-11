//! Sicht auf die im Abfrageumfang sichtbaren Kanten, ohne den Graphen zu kopieren (`GX-16`).
//!
//! # Zweck
//! Forward-Push und Dense lesen Kanten nur über [`ScopedView::for_each_edge`]. Die Sicht
//! filtert nach Herkunft (`SourceScope`, `D-150`), gelöschten Zielen, Platzhaltern und
//! Gewicht ≤ 0. Sie liest CSR- und Pending-Kanten direkt; der Lesepfad muss deshalb nie
//! kompaktieren und nimmt nie den Schreiber-Lock (`I-GRA-7`).

use super::types::DeletedView;
use crate::csr::inner::cow::CowVec;
use crate::csr::GraphInner;
use contextra_ports::SourceScope;

pub(crate) struct ScopedView<'a> {
    pub(crate) inner: &'a GraphInner,
    /// `None`: jede Kante ist sichtbar. Dann dürfen die vorberechneten Gewichtssummen des
    /// Graphen genutzt werden.
    scope: Option<&'a dyn SourceScope>,
    pub(crate) deleted: &'a DeletedView,
}

impl<'a> ScopedView<'a> {
    pub(crate) fn new(
        inner: &'a GraphInner,
        scope: Option<&'a dyn SourceScope>,
        deleted: &'a DeletedView,
    ) -> Self {
        Self {
            inner,
            scope,
            deleted,
        }
    }

    /// `true`, wenn der Knoten an der Rechnung teilnimmt (Entität vorhanden, nicht gelöscht).
    #[inline]
    pub(crate) fn is_live(&self, node: usize) -> bool {
        !self.deleted.contains(node) && self.inner.entity_at(node).is_some()
    }

    /// Ruft `f(ziel, gewicht)` für jede sichtbare Kante des Knotens auf, erst CSR, dann Pending.
    pub(crate) fn for_each_edge(&self, node: usize, mut f: impl FnMut(usize, f32)) {
        let allows = |source| self.scope.is_none_or(|scope| scope.allows(source));
        for (edge_idx, target, weight) in self.inner.csr_edges(node) {
            if weight > 0.0 && self.is_live(target) && allows(self.inner.source_doc_id_at(edge_idx))
            {
                f(target, weight);
            }
        }
        if let Some(pending) = self.inner.pending_edges.get(&node) {
            for edge in pending {
                if edge.weight > 0.0 && self.is_live(edge.target) && allows(edge.source_doc_id) {
                    f(edge.target, edge.weight);
                }
            }
        }
    }

    /// Summe der sichtbaren Ausgangsgewichte. Unter einem Scope zählen unsichtbare Kanten
    /// nicht mit, sonst flösse ihr Gewicht in die Normierung (Leck über Scores, `D-100`).
    pub(crate) fn out_weight_sum(&self, node: usize) -> f32 {
        let mut sum = 0.0f32;
        self.for_each_edge(node, |_, weight| sum += weight);
        sum
    }

    /// Die vorberechneten Summen des Graphen gelten nur ohne Scope, ohne Löschungen und
    /// ohne Pending-Kanten.
    pub(crate) fn precomputed_sums(&self) -> Option<&'a CowVec<f32>> {
        let inner = self.inner;
        let usable = self.scope.is_none()
            && self.deleted.is_empty()
            && inner.pending_edge_count == 0
            && inner.out_weight_sums.len() >= inner.reverse_map.len();
        usable.then_some(&inner.out_weight_sums)
    }
}
