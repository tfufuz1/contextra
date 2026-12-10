//! Eigenständiges Beispiel für `contextra-graph` (M10).
//!
//! Zeigt den autarken Einsatz des CSR-Graphen für Traversierung
//! ohne externe Server, Dateisysteme oder höhere Ringe.

use contextra_graph::CsrGraph;
use contextra_types::{Edge, Entity, EntityId, TxId};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    contextra_graph::test_doubles::block_on(run())
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Contextra Graph: Autarker Baustein ===");

    // 1. In-Memory CSR Graph instanziieren
    let graph = CsrGraph::new();
    let tx = TxId::new(1);

    let e_rust = EntityId::from("lang_rust");
    let e_systems = EntityId::from("topic_systems");
    let e_rag = EntityId::from("topic_rag");

    // 2. Entitäten anlegen
    graph
        .add_entity(tx, Entity::new(e_rust, "Rust", "Language"))
        .await?;
    graph
        .add_entity(tx, Entity::new(e_systems, "Systems Programming", "Field"))
        .await?;
    graph
        .add_entity(
            tx,
            Entity::new(e_rag, "Retrieval-Augmented Generation", "AI"),
        )
        .await?;

    // 3. Gerichtete Relationen mit Gewichten einfügen
    graph
        .add_edge(
            tx,
            Edge::new(e_rust, e_systems, "enables").with_weight(0.95),
        )
        .await?;
    graph
        .add_edge(tx, Edge::new(e_systems, e_rag, "powers").with_weight(0.85))
        .await?;

    graph.commit(tx);

    // 4. Traversierung ausführen
    let neighbors = graph.neighbors(e_rust);
    println!("Direkte Nachbarn von Rust: {neighbors:?}");

    // 5. Multi-Hop-Traversierung (BFS mit Score-Abfall)
    let reachable = graph.traverse(e_rust, 3)?;
    println!("Erreichbar ab Rust (3 Hops): {reachable:?}");

    Ok(())
}
