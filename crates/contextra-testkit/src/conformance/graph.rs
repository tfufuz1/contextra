//! # Konformitätsprüfsuite für den `GraphIndex`-Port (`conformance/graph`)
//!
//! Der Port ist lesend und synchron (`I-GRA-4`). Die Suite baut jede Fixture über eine
//! Fabrik aus Entitäten und Kanten; wie die Implementierung schreibt, ist nicht Teil
//! des Vertrags.
//!
//! ## Getestete Verträge
//! 1. **Mehrstufige Traversierung:** `traverse_at` findet Knoten über zwei Hops, nicht drei.
//! 2. **Selbstkanten:** Eine Kante auf sich selbst führt nicht in eine Endlosschleife.
//! 3. **Mehrere Anker:** `multi_traverse_at` vereinigt die Treffer, absteigend nach Score.
//! 4. **PPR:** Der Seed trägt Masse, unerreichbare Knoten tragen keine.
//! 5. **Statistik:** `stats` zählt Entitäten und Kanten.
//! 6. **Herkunfts-Scope (`D-150`, `E-53`):** Kanten aus nicht erlaubten Quelldokumenten
//!    sind in `traverse_at` und PPR unsichtbar.

use super::failure::{ConformanceFailure, ConformanceResult};
use contextra_ports::{AllSources, AllowedSources, GraphIndex};
use contextra_types::{DocId, Edge, Entity, EntityId, PprConfig};

const SUITE: &str = "GraphIndex";
/// Scope ohne Einschränkung der Herkunft.
const AKTUELL: &AllSources = &AllSources;

fn fehler(test: &'static str, msg: String) -> ConformanceFailure {
    ConformanceFailure::new(SUITE, test, msg)
}

fn eid(id: u64) -> Result<EntityId, ConformanceFailure> {
    EntityId::try_new(id).ok_or_else(|| fehler("id", format!("invalid zero EntityId: {id}")))
}

fn knoten(id: u64) -> Result<Entity, ConformanceFailure> {
    Ok(Entity::new(eid(id)?, format!("N{id}"), "Concept"))
}

fn kante(from: u64, to: u64) -> Result<Edge, ConformanceFailure> {
    Ok(Edge::new(eid(from)?, eid(to)?, "link"))
}

fn ids(treffer: &[(EntityId, f32)]) -> Vec<EntityId> {
    treffer.iter().map(|(id, _)| *id).collect()
}

// ANCHOR[contextra-testkit:CONF-GRAPH-SUITE-001]
/// Prüft eine [`GraphIndex`]-Implementierung gegen den lesenden Port-Vertrag.
///
/// `factory(entities, edges)` liefert einen Graphen, in dem genau diese Entitäten und
/// Kanten bestätigt sind.
pub fn run_graph_index_suite<F, G>(factory: F) -> ConformanceResult
where
    F: Fn(&[Entity], &[Edge]) -> G,
    G: GraphIndex,
{
    // 1. Kette 100 -> 101 -> 102 -> 103: zwei Hops erreichen 101 und 102, nicht 103.
    {
        let graph = factory(
            &[knoten(100)?, knoten(101)?, knoten(102)?, knoten(103)?],
            &[kante(100, 101)?, kante(101, 102)?, kante(102, 103)?],
        );
        let t = graph
            .traverse_at(eid(100)?, 2, AKTUELL)
            .map_err(|e| fehler("traversal", format!("traverse_at failed: {e:?}")))?;
        let got = ids(&t);
        if !got.contains(&eid(101)?) || !got.contains(&eid(102)?) || got.contains(&eid(103)?) {
            return Err(fehler(
                "traversal",
                format!("2-hop traversal expected exactly 101 and 102, got {got:?}"),
            ));
        }
    }

    // 2. Selbstkante: terminiert und liefert höchstens den Knoten selbst.
    {
        let graph = factory(&[knoten(50)?], &[kante(50, 50)?]);
        let t = graph
            .traverse_at(eid(50)?, 3, AKTUELL)
            .map_err(|e| fehler("self_loop", format!("traverse_at failed: {e:?}")))?;
        let id50 = eid(50)?;
        if ids(&t).iter().any(|id| *id != id50) {
            return Err(fehler("self_loop", format!("unexpected nodes: {t:?}")));
        }
    }

    // 3. Zwei Anker 1 -> 2 und 3 -> 4: beide Ziele, absteigend sortiert.
    {
        let graph = factory(
            &[knoten(1)?, knoten(2)?, knoten(3)?, knoten(4)?],
            &[kante(1, 2)?, kante(3, 4)?],
        );
        let t = graph
            .multi_traverse_at(&[eid(1)?, eid(3)?], 1, AKTUELL)
            .map_err(|e| fehler("multi_traverse", format!("multi_traverse_at failed: {e:?}")))?;
        let got = ids(&t);
        if !got.contains(&eid(2)?) || !got.contains(&eid(4)?) {
            return Err(fehler(
                "multi_traverse",
                format!("expected 2 and 4, got {got:?}"),
            ));
        }
        if t.windows(2).any(|w| matches!(w, [a, b] if a.1 < b.1)) {
            return Err(fehler(
                "multi_traverse",
                format!("not sorted descending: {t:?}"),
            ));
        }
    }

    // 4. PPR: Seed 10 -> 11, isolierter Knoten 12 bekommt keine Masse.
    {
        let graph = factory(&[knoten(10)?, knoten(11)?, knoten(12)?], &[kante(10, 11)?]);
        let r = graph
            .personalized_page_rank_at(&[eid(10)?], &PprConfig::default(), AKTUELL)
            .map_err(|e| fehler("ppr", format!("personalized_page_rank_at failed: {e:?}")))?;
        let id10 = eid(10)?;
        let id11 = eid(11)?;
        let id12 = eid(12)?;
        let masse = |target: EntityId| {
            r.iter()
                .find(|(e, _)| *e == target)
                .map_or(0.0, |(_, s)| *s)
        };
        if masse(id10) <= 0.0 || masse(id11) <= 0.0 || masse(id12) > 0.0 {
            return Err(fehler(
                "ppr",
                format!("unexpected rank distribution: {r:?}"),
            ));
        }
    }

    // 6. Herkunfts-Scope: 20 -> 21 aus Dokument 1, 20 -> 22 aus Dokument 2; erlaubt ist nur 1.
    {
        let mit_quelle = |from, to, doc| -> Result<Edge, ConformanceFailure> {
            let mut e = kante(from, to)?;
            e.source_doc_id = Some(DocId::new(doc));
            Ok(e)
        };
        let graph = factory(
            &[knoten(20)?, knoten(21)?, knoten(22)?],
            &[mit_quelle(20, 21, 1)?, mit_quelle(20, 22, 2)?],
        );
        let scope = AllowedSources([DocId::new(1)].into_iter().collect());
        let t = graph
            .traverse_at(eid(20)?, 1, &scope)
            .map_err(|e| fehler("source_scope", format!("traverse_at failed: {e:?}")))?;
        if ids(&t) != vec![eid(21)?] {
            return Err(fehler(
                "source_scope",
                format!("traverse_at expected only 21, got {t:?}"),
            ));
        }
        let r = graph
            .personalized_page_rank_at(&[eid(20)?], &PprConfig::default(), &scope)
            .map_err(|e| fehler("source_scope", format!("ppr failed: {e:?}")))?;
        let id22 = eid(22)?;
        if r.iter().any(|(id, s)| *id == id22 && *s > 0.0) {
            return Err(fehler(
                "source_scope",
                format!("ppr gave mass to node behind disallowed source: {r:?}"),
            ));
        }
    }

    // 5. Statistik.
    {
        let graph = factory(&[knoten(1)?, knoten(2)?], &[kante(1, 2)?]);
        let s = graph
            .stats()
            .map_err(|e| fehler("stats", format!("stats failed: {e:?}")))?;
        if s.num_entities != 2 || s.num_edges != 1 {
            return Err(fehler(
                "stats",
                format!("expected 2 entities and 1 edge, got {s:?}"),
            ));
        }
    }

    Ok(())
}
