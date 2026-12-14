//! Metadatenfilter (`SearchQuery.filter`, `PLAN.md` Schritt 10, `E-2`).
//!
//! Prüft Vor-Top-k-Filterung, Neustart-Beständigkeit (`close` und `drop`),
//! Grenzprüfung (`validate_bounds`) und Äquivalenz zum Flat-Scan mit `FilterExpr::evaluate`.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod support;

use std::collections::BTreeMap;

use contextra_engine::{
    DocumentWrite, ExpectedVersion, IngestChunk, MetadataScalar, RecordFlags, SearchQuery,
};
use contextra_store::record::ManifestSource;
use contextra_types::{
    CollectionName, ContextraError, DocKey, FilterExpr, TenantId, MAX_FILTER_DEPTH,
};
use proptest::prelude::*;
use serde_json::json;
use support::*;

fn write_with_meta(
    doc: &str,
    text: &str,
    vec: Vec<f32>,
    metadata: BTreeMap<String, MetadataScalar>,
    expected_version: ExpectedVersion,
) -> DocumentWrite {
    DocumentWrite {
        collection: CollectionName::try_new("default".to_string()).unwrap(),
        doc_key: DocKey::try_new(doc.as_bytes().to_vec()).unwrap(),
        chunks: vec![IngestChunk {
            chunk_index: 0,
            section_id: "s0".to_string(),
            text: text.to_string(),
            vector: Some(vec),
            metadata,
            flags: RecordFlags::new(false, 0),
        }],
        source: ManifestSource {
            uri: format!("mem://{doc}"),
            mime: "text/plain".to_string(),
            pages: 1,
        },
        acl_labels: Default::default(),
        expected_version,
        embedding_fingerprint: b"fp-v1".to_vec(),
        ingested_at_ms: 1_700_000_000_000,
    }
}

fn meta(entries: Vec<(&str, MetadataScalar)>) -> BTreeMap<String, MetadataScalar> {
    entries
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect()
}

fn scalar_to_json(s: &MetadataScalar) -> serde_json::Value {
    match s {
        MetadataScalar::Null => serde_json::Value::Null,
        MetadataScalar::Bool(b) => serde_json::Value::Bool(*b),
        MetadataScalar::Int(i) => json!(*i),
        MetadataScalar::FloatBits(bits) => serde_json::Number::from_f64(f64::from_bits(*bits))
            .map_or(serde_json::Value::Null, serde_json::Value::Number),
        MetadataScalar::Str(st) => serde_json::Value::String(st.clone()),
    }
}

/// Schritt 10: `k = 1` mit Filter liefert den passenden Treffer, auch wenn ein
/// nicht-passender Treffer einen höheren Vektor-Score hat (Filter vor Top-k).
#[tokio::test]
async fn filter_applies_before_topk() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;

    col.insert(write_with_meta(
        "best_score_wrong_cat",
        "rust engine",
        vec![1.0, 0.0],
        meta(vec![("category", MetadataScalar::Str("other".into()))]),
        ExpectedVersion::Absent,
    ))
    .await
    .unwrap();

    col.insert(write_with_meta(
        "lower_score_right_cat",
        "rust engine",
        vec![0.6, 0.8],
        meta(vec![("category", MetadataScalar::Str("target".into()))]),
        ExpectedVersion::Absent,
    ))
    .await
    .unwrap();

    let mut q = SearchQuery::new(TenantId::SYSTEM, 1);
    q.vector = Some(vec![1.0, 0.0]);
    q.filter = Some(FilterExpr::Eq {
        field: "category".into(),
        value: json!("target"),
    });

    let res = col.search(q).await.unwrap();
    assert_eq!(res.hits.len(), 1);
    assert_eq!(res.hits[0].doc_key, key("lower_score_right_cat"));

    drop(col);
    engine.close().await.unwrap();
}

/// Schritt 10: Metadatenfilter überlebt sauberes `close` sowie `drop` ohne `close`.
#[tokio::test]
async fn filter_survives_reopen() {
    let dir = tempfile::tempdir().unwrap();
    {
        let (engine, col) = open_with(disk_cfg(dir.path())).await;
        col.insert(write_with_meta(
            "d1",
            "alpha beta",
            vec![1.0, 0.0],
            meta(vec![
                ("lang", MetadataScalar::Str("rust".into())),
                ("rating", MetadataScalar::Int(5)),
            ]),
            ExpectedVersion::Absent,
        ))
        .await
        .unwrap();
        col.insert(write_with_meta(
            "d2",
            "alpha beta",
            vec![0.9, 0.1],
            meta(vec![
                ("lang", MetadataScalar::Str("python".into())),
                ("rating", MetadataScalar::Int(3)),
            ]),
            ExpectedVersion::Absent,
        ))
        .await
        .unwrap();
        drop(col);
        engine.close().await.unwrap();
    }

    // 1. Nach sauberem close:
    {
        let (engine, col) = reopen(disk_cfg(dir.path())).await;
        let mut q = SearchQuery::new(TenantId::SYSTEM, 10);
        q.text = Some("alpha".into());
        q.filter = Some(FilterExpr::And(
            Box::new(FilterExpr::Eq {
                field: "lang".into(),
                value: json!("rust"),
            }),
            Box::new(FilterExpr::Gte {
                field: "rating".into(),
                value: json!(5),
            }),
        ));
        let res = col.search(q).await.unwrap();
        assert_eq!(
            res.hits.iter().map(|h| &h.doc_key).collect::<Vec<_>>(),
            vec![&key("d1")]
        );
        // Drop ohne close:
        drop(col);
        drop(engine);
    }

    // 2. Nach drop ohne close (WAL-Replay):
    let (engine, col) = reopen(disk_cfg(dir.path())).await;
    let mut q = SearchQuery::new(TenantId::SYSTEM, 10);
    q.vector = Some(vec![1.0, 0.0]);
    q.filter = Some(FilterExpr::Eq {
        field: "lang".into(),
        value: json!("python"),
    });
    let res = col.search(q).await.unwrap();
    assert_eq!(
        res.hits.iter().map(|h| &h.doc_key).collect::<Vec<_>>(),
        vec![&key("d2")]
    );
    drop(col);
    engine.close().await.unwrap();
}

/// Schritt 10: Operatoren und Grenzprüfung (`validate_bounds`).
#[tokio::test]
async fn filter_operators_and_bounds() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = open_with(disk_cfg(dir.path())).await;

    col.insert(write_with_meta(
        "f1",
        "daten",
        vec![1.0, 0.0],
        meta(vec![
            ("category", MetadataScalar::Str("tech".into())),
            ("lang", MetadataScalar::Str("rust".into())),
            ("rating", MetadataScalar::Int(5)),
            ("active", MetadataScalar::Bool(true)),
        ]),
        ExpectedVersion::Absent,
    ))
    .await
    .unwrap();
    col.insert(write_with_meta(
        "f2",
        "daten",
        vec![0.8, 0.2],
        meta(vec![
            ("category", MetadataScalar::Str("tech".into())),
            ("lang", MetadataScalar::Str("python".into())),
            ("rating", MetadataScalar::Int(3)),
            ("active", MetadataScalar::Bool(true)),
        ]),
        ExpectedVersion::Absent,
    ))
    .await
    .unwrap();
    col.insert(write_with_meta(
        "f3",
        "daten",
        vec![0.0, 1.0],
        meta(vec![
            ("category", MetadataScalar::Str("hobby".into())),
            ("rating", MetadataScalar::Int(2)),
            ("active", MetadataScalar::Bool(false)),
        ]),
        ExpectedVersion::Absent,
    ))
    .await
    .unwrap();

    let run = |filter: FilterExpr| {
        let mut q = SearchQuery::new(TenantId::SYSTEM, 10);
        q.vector = Some(vec![1.0, 0.0]);
        q.filter = Some(filter);
        let col = col.clone();
        async move {
            col.search(q)
                .await
                .unwrap()
                .hits
                .into_iter()
                .map(|h| h.doc_key)
                .collect::<Vec<_>>()
        }
    };

    assert_eq!(
        run(FilterExpr::In {
            field: "lang".into(),
            values: vec![json!("rust"), json!("python")],
        })
        .await,
        vec![key("f1"), key("f2")]
    );
    assert_eq!(
        run(FilterExpr::Exists {
            field: "lang".into(),
            exists: false,
        })
        .await,
        vec![key("f3")]
    );
    assert_eq!(
        run(FilterExpr::Not(Box::new(FilterExpr::Eq {
            field: "category".into(),
            value: json!("hobby"),
        })))
        .await,
        vec![key("f1"), key("f2")]
    );

    let mut deep = FilterExpr::Exists {
        field: "a".into(),
        exists: true,
    };
    for _ in 0..MAX_FILTER_DEPTH {
        deep = FilterExpr::Not(Box::new(deep));
    }
    let mut q = SearchQuery::new(TenantId::SYSTEM, 5);
    q.vector = Some(vec![1.0, 0.0]);
    q.filter = Some(deep);
    let err = col.search(q).await.unwrap_err();
    assert!(matches!(err, ContextraError::InvalidInput(_)), "{err:?}");

    drop(col);
    engine.close().await.unwrap();
}

fn arb_filter() -> impl Strategy<Value = FilterExpr> {
    let leaf = prop_oneof![
        prop_oneof![Just("tech"), Just("hobby"), Just("science")].prop_map(|v| FilterExpr::Eq {
            field: "category".into(),
            value: json!(v),
        }),
        prop_oneof![Just("tech"), Just("hobby")].prop_map(|v| FilterExpr::Ne {
            field: "category".into(),
            value: json!(v),
        }),
        (1i64..6).prop_map(|v| FilterExpr::Gt {
            field: "rating".into(),
            value: json!(v),
        }),
        (1i64..6).prop_map(|v| FilterExpr::Lte {
            field: "rating".into(),
            value: json!(v),
        }),
        any::<bool>().prop_map(|b| FilterExpr::Eq {
            field: "active".into(),
            value: json!(b),
        }),
        any::<bool>().prop_map(|b| FilterExpr::Exists {
            field: "rating".into(),
            exists: b,
        }),
    ];
    leaf.prop_recursive(3, 8, 2, |inner| {
        prop_oneof![
            (inner.clone(), inner.clone())
                .prop_map(|(a, b)| FilterExpr::And(Box::new(a), Box::new(b))),
            (inner.clone(), inner.clone())
                .prop_map(|(a, b)| FilterExpr::Or(Box::new(a), Box::new(b))),
            inner.prop_map(|a| FilterExpr::Not(Box::new(a))),
        ]
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(16))]

    /// Proptest: Gefilterte Suche liefert exakt dieselbe Treffermenge wie Flat-Scan mit
    /// `FilterExpr::evaluate` als Nachfilter.
    #[test]
    fn filtered_search_matches_flat_scan_postfilter(filter in arb_filter()) {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async move {
            let dir = tempfile::tempdir().unwrap();
            let (engine, col) = open_with(disk_cfg(dir.path())).await;

            let docs = vec![
                ("d0", meta(vec![("category", MetadataScalar::Str("tech".into())), ("rating", MetadataScalar::Int(5)), ("active", MetadataScalar::Bool(true))])),
                ("d1", meta(vec![("category", MetadataScalar::Str("tech".into())), ("rating", MetadataScalar::Int(2)), ("active", MetadataScalar::Bool(false))])),
                ("d2", meta(vec![("category", MetadataScalar::Str("hobby".into())), ("rating", MetadataScalar::Int(4)), ("active", MetadataScalar::Bool(true))])),
                ("d3", meta(vec![("category", MetadataScalar::Str("science".into())), ("active", MetadataScalar::Bool(true))])),
            ];
            for (name, m) in &docs {
                col.insert(write_with_meta(
                    name,
                    "suchtext",
                    vec![1.0, 0.0],
                    m.clone(),
                    ExpectedVersion::Absent,
                ))
                .await
                .unwrap();
            }

            let mut expected: Vec<DocKey> = docs
                .iter()
                .filter(|(_, m)| {
                    let obj: serde_json::Map<String, serde_json::Value> = m
                        .iter()
                        .map(|(k, v)| (k.clone(), scalar_to_json(v)))
                        .collect();
                    filter.evaluate(&serde_json::Value::Object(obj))
                })
                .map(|(name, _)| key(name))
                .collect();
            expected.sort();

            let mut q = SearchQuery::new(TenantId::SYSTEM, 10);
            q.vector = Some(vec![1.0, 0.0]);
            q.filter = Some(filter);
            let mut got: Vec<DocKey> = col
                .search(q)
                .await
                .unwrap()
                .hits
                .into_iter()
                .map(|h| h.doc_key)
                .collect();
            got.sort();

            prop_assert_eq!(got, expected);
            drop(col);
            engine.close().await.unwrap();
            Ok(())
        })?;
    }
}
