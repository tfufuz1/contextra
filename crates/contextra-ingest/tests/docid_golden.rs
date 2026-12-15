//! Golden-Test (B-25, D-178): Serialisierung von `DocId`/`ContextChunk` bleibt byteidentisch,
//! unabhängig davon, ob `DocId` lokal oder aus `contextra-types` stammt.

use contextra_ingest::{ContextChunk, DocId};

#[test]
fn doc_id_serialisiert_als_nackte_zahl() -> Result<(), serde_json::Error> {
    assert_eq!(serde_json::to_string(&DocId::new(42))?, "42");
    assert_eq!(serde_json::from_str::<DocId>("7")?, DocId::new(7));
    // Display bewusst nicht gepinnt: `contextra_types::DocId` druckt `DocId(n)`, die entfernte
    // lokale Hülle `n`. In ingest ungenutzt, keine Plattenformat-Wirkung (B-25).
    assert_eq!(DocId::from(9).inner(), 9);
    Ok(())
}

#[test]
fn chunk_json_golden() -> Result<(), serde_json::Error> {
    let chunk = ContextChunk {
        doc_id: DocId::new(42),
        content: "x".into(),
        relevance: 0.5,
        token_count: 1,
        metadata: None,
        contextual_prefix: None,
        links: Vec::new(),
    };
    assert_eq!(
        serde_json::to_string(&chunk)?,
        r#"{"doc_id":42,"content":"x","relevance":0.5,"token_count":1,"metadata":null,"contextual_prefix":null,"links":[]}"#
    );
    Ok(())
}
