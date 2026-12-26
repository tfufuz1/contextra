//! Metadaten-Filterausdruck-DSL und In-Memory-Evaluierungs-Engine.
//!
//! # Architektur-Rolle: Ring 0 (Prädikaten-Auswertung)
//!
//! Bei der Vektor-, Text- oder Hybridsuche müssen Dokumente häufig nach Metadaten
//! vor- oder nachgefiltert werden (z. B. Mandant, Kategorie, Datum, Preis, Tags).
//!
//! Dieses Modul stellt mit `FilterExpr` einen abstrakten Syntaxbaum (AST) bereit,
//! der relationale (`Eq`, `Ne`, `Gt`, `Gte`, `Lt`, `Lte`, `In`, `NotIn`, `Exists`)
//! und logische Operatoren (`And`, `Or`, `Not`) rein im Speicher gegen `serde_json::Value` auswertet.

// FILE-CONTEXT
// STAND: 2026-08-30T18:51:56Z (SESSION: e459bd5f)
// ZWECK: Kanonische Metadata Filter DSL (FilterExpr) und Evaluierungs-Engine.
// INVARIANTEN: Reines In-Memory Evaluieren gegen serde_json::Value ohne Nebenwirkungen.
// HOTSPOTS: 20-220
// NICHT-OFFENSICHTLICH: Legacy MetadataFilter aus contextra-engine konvertiert verlustfrei in FilterExpr.
// SIEHE AUCH: rules/tag_taxonomy.md, DECISIONS.md

use crate::{ContextraError, Result};
use serde::{Deserialize, Serialize};

/// Maximale Verschachtelungstiefe eines Filterausdrucks (Schutz vor Stack-Überlauf).
pub const MAX_FILTER_DEPTH: usize = 16;

/// Maximale Knotenzahl eines Filterausdrucks (Schutz vor unbegrenzter Allokation).
pub const MAX_FILTER_NODES: usize = 128;

/// Maximale Zahl von Werten je `In`/`NotIn`-Liste (S11: Schutz vor Quadratik bei der Auswertung).
pub const MAX_FILTER_VALUES: usize = 256;

/// Metadata filter expressions for pre/post filtering.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
// ANCHOR[contextra-types:FILTER-EXPR]
pub enum FilterExpr {
    /// Exact match: field == value
    Eq {
        /// Target metadata field name.
        field: String,
        /// Expected field value.
        value: serde_json::Value,
    },
    /// Not equal: field != value
    Ne {
        /// Target metadata field name.
        field: String,
        /// Disallowed field value.
        value: serde_json::Value,
    },
    /// Greater than: field > value
    Gt {
        /// Target metadata field name.
        field: String,
        /// Comparison threshold value.
        value: serde_json::Value,
    },
    /// Greater than or equal: field >= value
    Gte {
        /// Target metadata field name.
        field: String,
        /// Comparison threshold value.
        value: serde_json::Value,
    },
    /// Less than: field < value
    Lt {
        /// Target metadata field name.
        field: String,
        /// Comparison threshold value.
        value: serde_json::Value,
    },
    /// Less than or equal: field <= value
    Lte {
        /// Target metadata field name.
        field: String,
        /// Comparison threshold value.
        value: serde_json::Value,
    },
    /// In set: field IN (values)
    In {
        /// Target metadata field name.
        field: String,
        /// List of candidate matching values.
        values: Vec<serde_json::Value>,
    },
    /// Not in set: field NOT IN (values)
    NotIn {
        /// Target metadata field name.
        field: String,
        /// List of candidate matching values.
        values: Vec<serde_json::Value>,
    },
    /// Field existence check
    Exists {
        /// Target metadata field name.
        field: String,
        /// Whether the field should exist (true) or not (false).
        exists: bool,
    },
    /// Logical AND
    And(Box<FilterExpr>, Box<FilterExpr>),
    /// Logical OR
    Or(Box<FilterExpr>, Box<FilterExpr>),
    /// Logical NOT
    Not(Box<FilterExpr>),
}

/// Zahl in exakter Darstellung: ganze Zahlen als `i128` (deckt `i64` und `u64` ab), sonst `f64`.
// Vergleichswerte sind Nutzdaten (Namen, Kennungen): `Debug` zeigt Operator und Feld, bei
// Listen die Länge, nie die Werte.
impl std::fmt::Debug for FilterExpr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (op, field, values) = match self {
            Self::Eq { field, .. } => ("Eq", field, 1),
            Self::Ne { field, .. } => ("Ne", field, 1),
            Self::Gt { field, .. } => ("Gt", field, 1),
            Self::Gte { field, .. } => ("Gte", field, 1),
            Self::Lt { field, .. } => ("Lt", field, 1),
            Self::Lte { field, .. } => ("Lte", field, 1),
            Self::In { field, values } => ("In", field, values.len()),
            Self::NotIn { field, values } => ("NotIn", field, values.len()),
            Self::Exists { field, exists } => {
                return f
                    .debug_struct("Exists")
                    .field("field", field)
                    .field("exists", exists)
                    .finish();
            }
            Self::And(l, r) => return f.debug_tuple("And").field(l).field(r).finish(),
            Self::Or(l, r) => return f.debug_tuple("Or").field(l).field(r).finish(),
            Self::Not(inner) => return f.debug_tuple("Not").field(inner).finish(),
        };
        f.debug_struct(op)
            .field("field", field)
            .field("values", &values)
            .finish()
    }
}

enum ExactNum {
    Int(i128),
    Float(f64),
}

fn exact_num(n: &serde_json::Number) -> Option<ExactNum> {
    if let Some(i) = n.as_i64() {
        Some(ExactNum::Int(i128::from(i)))
    } else if let Some(u) = n.as_u64() {
        Some(ExactNum::Int(i128::from(u)))
    } else {
        n.as_f64().map(ExactNum::Float)
    }
}

/// Exakter Vergleich einer Gleitkommazahl mit einer ganzen Zahl ohne Rundung auf `f64`.
fn cmp_float_int(f: f64, i: i128) -> Option<std::cmp::Ordering> {
    use std::cmp::Ordering;
    // 2^127 ist als f64 exakt darstellbar; darüber/darunter liegt jede `i128`.
    const GRENZE: f64 = 170_141_183_460_469_231_731_687_303_715_884_105_728.0;
    if f.is_nan() {
        return None;
    }
    if f >= GRENZE {
        return Some(Ordering::Greater);
    }
    if f <= -GRENZE {
        return Some(Ordering::Less);
    }
    // `trunc` ist exakt, der Cast verlustfrei (|f| < 2^127).
    #[allow(clippy::cast_possible_truncation)]
    let t = f.trunc() as i128;
    match t.cmp(&i) {
        Ordering::Equal => {
            let rest = f - f.trunc();
            if rest > 0.0 {
                Some(Ordering::Greater)
            } else if rest < 0.0 {
                Some(Ordering::Less)
            } else {
                Some(Ordering::Equal)
            }
        }
        andere => Some(andere),
    }
}

/// Exakter, totaler Vergleich zweier JSON-Zahlen (`i64`, `u64`, `f64`), ohne Verlust über `2^53`.
pub fn compare_numbers(
    a: &serde_json::Number,
    b: &serde_json::Number,
) -> Option<std::cmp::Ordering> {
    match (exact_num(a)?, exact_num(b)?) {
        (ExactNum::Int(x), ExactNum::Int(y)) => Some(x.cmp(&y)),
        (ExactNum::Float(x), ExactNum::Float(y)) => x.partial_cmp(&y),
        (ExactNum::Float(x), ExactNum::Int(y)) => cmp_float_int(x, y),
        (ExactNum::Int(x), ExactNum::Float(y)) => {
            cmp_float_int(y, x).map(std::cmp::Ordering::reverse)
        }
    }
}

/// Gleichheit mit exaktem Zahlenvergleich: `1` und `1.0` sind gleich, `2^53+1` und `2^53` nicht.
fn json_eq(a: &serde_json::Value, b: &serde_json::Value) -> bool {
    match (a, b) {
        (serde_json::Value::Number(x), serde_json::Value::Number(y)) => {
            compare_numbers(x, y) == Some(std::cmp::Ordering::Equal)
        }
        _ => a == b,
    }
}

fn compare_values(a: &serde_json::Value, b: &serde_json::Value) -> Option<std::cmp::Ordering> {
    match (a, b) {
        (serde_json::Value::Number(an), serde_json::Value::Number(bn)) => compare_numbers(an, bn),
        (serde_json::Value::String(as_str), serde_json::Value::String(bs_str)) => {
            as_str.partial_cmp(bs_str)
        }
        _ => None,
    }
}

impl FilterExpr {
    /// Prüft Tiefe (`MAX_FILTER_DEPTH`) und Knotenzahl (`MAX_FILTER_NODES`).
    ///
    /// # Errors
    /// `InvalidInput`, wenn eine der Grenzen überschritten ist.
    pub fn validate_bounds(&self) -> Result<()> {
        fn walk(expr: &FilterExpr, depth: usize, nodes: &mut usize) -> Result<()> {
            *nodes = nodes.saturating_add(1);
            if *nodes > MAX_FILTER_NODES {
                return Err(ContextraError::invalid_input(format!(
                    "Filter node count exceeds maximum allowed limit of {MAX_FILTER_NODES}"
                )));
            }
            if depth > MAX_FILTER_DEPTH {
                return Err(ContextraError::invalid_input(format!(
                    "Filter depth exceeds maximum allowed limit of {MAX_FILTER_DEPTH}"
                )));
            }
            let next = depth.saturating_add(1);
            if let FilterExpr::In { values, .. } | FilterExpr::NotIn { values, .. } = expr {
                if values.len() > MAX_FILTER_VALUES {
                    return Err(ContextraError::invalid_input(format!(
                        "Filter value list exceeds maximum allowed limit of {MAX_FILTER_VALUES}"
                    )));
                }
            }
            match expr {
                FilterExpr::And(l, r) | FilterExpr::Or(l, r) => {
                    walk(l, next, nodes)?;
                    walk(r, next, nodes)
                }
                FilterExpr::Not(inner) => walk(inner, next, nodes),
                _ => Ok(()),
            }
        }
        walk(self, 1, &mut 0)
    }

    /// Evaluates the filter expression against a JSON metadata object.
    pub fn evaluate(&self, metadata: &serde_json::Value) -> bool {
        match self {
            FilterExpr::Eq { field, value } => {
                if let Some(actual) = metadata.get(field) {
                    json_eq(actual, value)
                } else {
                    false
                }
            }
            FilterExpr::Ne { field, value } => {
                if let Some(actual) = metadata.get(field) {
                    !json_eq(actual, value)
                } else {
                    true
                }
            }
            FilterExpr::Gt { field, value } => {
                if let Some(actual) = metadata.get(field) {
                    compare_values(actual, value) == Some(std::cmp::Ordering::Greater)
                } else {
                    false
                }
            }
            FilterExpr::Gte { field, value } => {
                if let Some(actual) = metadata.get(field) {
                    matches!(
                        compare_values(actual, value),
                        Some(std::cmp::Ordering::Greater | std::cmp::Ordering::Equal)
                    )
                } else {
                    false
                }
            }
            FilterExpr::Lt { field, value } => {
                if let Some(actual) = metadata.get(field) {
                    compare_values(actual, value) == Some(std::cmp::Ordering::Less)
                } else {
                    false
                }
            }
            FilterExpr::Lte { field, value } => {
                if let Some(actual) = metadata.get(field) {
                    matches!(
                        compare_values(actual, value),
                        Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
                    )
                } else {
                    false
                }
            }
            FilterExpr::In { field, values } => {
                if let Some(actual) = metadata.get(field) {
                    if let Some(arr) = actual.as_array() {
                        values.iter().any(|v| arr.iter().any(|a| json_eq(a, v)))
                    } else {
                        values.iter().any(|v| json_eq(actual, v))
                    }
                } else {
                    false
                }
            }
            FilterExpr::NotIn { field, values } => {
                if let Some(actual) = metadata.get(field) {
                    if let Some(arr) = actual.as_array() {
                        !values.iter().any(|v| arr.iter().any(|a| json_eq(a, v)))
                    } else {
                        !values.iter().any(|v| json_eq(actual, v))
                    }
                } else {
                    true
                }
            }
            FilterExpr::Exists { field, exists } => {
                let is_present = metadata.get(field).is_some();
                is_present == *exists
            }
            FilterExpr::And(left, right) => left.evaluate(metadata) && right.evaluate(metadata),
            FilterExpr::Or(left, right) => left.evaluate(metadata) || right.evaluate(metadata),
            FilterExpr::Not(expr) => !expr.evaluate(metadata),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn zahlenvergleich_ist_exakt_ueber_2_hoch_53() {
        let meta = json!({"n": 9_007_199_254_740_993_i64, "f": 1.0, "u": u64::MAX});
        let gt = |f: &str, v: serde_json::Value| {
            FilterExpr::Gt {
                field: f.into(),
                value: v,
            }
            .evaluate(&meta)
        };
        let lte = |f: &str, v: serde_json::Value| {
            FilterExpr::Lte {
                field: f.into(),
                value: v,
            }
            .evaluate(&meta)
        };
        // 2^53+1 > 2^53 (früher: gt false, lte true)
        assert!(gt("n", json!(9_007_199_254_740_992_i64)));
        assert!(!lte("n", json!(9_007_199_254_740_992_i64)));
        assert!(gt("u", json!(i64::MAX)));
        // 1 == 1.0 konsistent in Eq, Gte und Lte
        let eq = FilterExpr::Eq {
            field: "f".into(),
            value: json!(1),
        };
        assert!(eq.evaluate(&meta));
        assert!(FilterExpr::Gte {
            field: "f".into(),
            value: json!(1)
        }
        .evaluate(&meta));
        assert!(FilterExpr::Lte {
            field: "f".into(),
            value: json!(1)
        }
        .evaluate(&meta));
        assert!(!gt("f", json!(1)));
        assert!(gt("f", json!(0.5)));
    }

    #[test]
    fn in_liste_ist_begrenzt() {
        let werte = |n: usize| (0..n).map(|i| json!(i)).collect::<Vec<_>>();
        let ok = FilterExpr::In {
            field: "a".into(),
            values: werte(MAX_FILTER_VALUES),
        };
        assert!(ok.validate_bounds().is_ok());
        let zu_gross = FilterExpr::NotIn {
            field: "a".into(),
            values: werte(MAX_FILTER_VALUES + 1),
        };
        assert!(zu_gross.validate_bounds().is_err());
    }

    #[test]
    fn validate_bounds_limits_depth_and_nodes() {
        let leaf = || FilterExpr::Exists {
            field: "a".into(),
            exists: true,
        };
        let mut deep = leaf();
        for _ in 0..MAX_FILTER_DEPTH - 1 {
            deep = FilterExpr::Not(Box::new(deep));
        }
        assert!(deep.validate_bounds().is_ok());
        assert!(FilterExpr::Not(Box::new(deep)).validate_bounds().is_err());

        let mut wide = leaf();
        for _ in 0..MAX_FILTER_NODES {
            wide = FilterExpr::And(Box::new(wide), Box::new(leaf()));
        }
        assert!(wide.validate_bounds().is_err());
    }

    #[test]
    fn test_filter_serialization() {
        let filter = FilterExpr::And(
            Box::new(FilterExpr::Eq {
                field: "category".to_string(),
                value: json!("electronics"),
            }),
            Box::new(FilterExpr::Gt {
                field: "price".to_string(),
                value: json!(100),
            }),
        );

        let ser = serde_json::to_string(&filter).unwrap(); // unwrap #[cfg(test)]
        let deser: FilterExpr = serde_json::from_str(&ser).unwrap(); // unwrap #[cfg(test)]
        assert_eq!(filter, deser);
    }

    #[test]
    fn test_filter_variants() {
        let f1 = FilterExpr::In {
            field: "tags".to_string(),
            values: vec![json!("a"), json!("b")],
        };
        let f2 = FilterExpr::Not(Box::new(f1));
        let f3 = FilterExpr::Or(
            Box::new(f2),
            Box::new(FilterExpr::Lt {
                field: "v".to_string(),
                value: json!(1),
            }),
        );

        assert!(matches!(f3, FilterExpr::Or(_, _)));
    }

    #[test]
    fn test_filter_expr_evaluate_all_operators() {
        let meta = json!({
            "category": "electronics",
            "price": 500,
            "rating": 4.5,
            "tags": ["laptop", "gadget"],
            "archived": false
        });

        // Eq & Ne
        assert!(FilterExpr::Eq {
            field: "category".to_string(),
            value: json!("electronics")
        }
        .evaluate(&meta));

        assert!(!FilterExpr::Eq {
            field: "category".to_string(),
            value: json!("books")
        }
        .evaluate(&meta));

        assert!(FilterExpr::Ne {
            field: "category".to_string(),
            value: json!("books")
        }
        .evaluate(&meta));

        assert!(!FilterExpr::Ne {
            field: "category".to_string(),
            value: json!("electronics")
        }
        .evaluate(&meta));

        // Missing field for Eq / Ne
        assert!(!FilterExpr::Eq {
            field: "missing".to_string(),
            value: json!("val")
        }
        .evaluate(&meta));

        assert!(FilterExpr::Ne {
            field: "missing".to_string(),
            value: json!("val")
        }
        .evaluate(&meta));

        // Gt, Gte, Lt, Lte
        assert!(FilterExpr::Gt {
            field: "price".to_string(),
            value: json!(100)
        }
        .evaluate(&meta));

        assert!(FilterExpr::Gte {
            field: "price".to_string(),
            value: json!(500)
        }
        .evaluate(&meta));

        assert!(FilterExpr::Lt {
            field: "price".to_string(),
            value: json!(1000)
        }
        .evaluate(&meta));

        assert!(FilterExpr::Lte {
            field: "price".to_string(),
            value: json!(500)
        }
        .evaluate(&meta));

        // In & NotIn
        assert!(FilterExpr::In {
            field: "category".to_string(),
            values: vec![json!("electronics"), json!("books")]
        }
        .evaluate(&meta));

        assert!(FilterExpr::In {
            field: "tags".to_string(),
            values: vec![json!("laptop")]
        }
        .evaluate(&meta));

        assert!(FilterExpr::NotIn {
            field: "category".to_string(),
            values: vec![json!("clothing"), json!("books")]
        }
        .evaluate(&meta));

        assert!(FilterExpr::NotIn {
            field: "missing".to_string(),
            values: vec![json!("anything")]
        }
        .evaluate(&meta));

        // Exists
        assert!(FilterExpr::Exists {
            field: "category".to_string(),
            exists: true
        }
        .evaluate(&meta));

        assert!(!FilterExpr::Exists {
            field: "category".to_string(),
            exists: false
        }
        .evaluate(&meta));

        assert!(FilterExpr::Exists {
            field: "non_existent".to_string(),
            exists: false
        }
        .evaluate(&meta));

        assert!(!FilterExpr::Exists {
            field: "non_existent".to_string(),
            exists: true
        }
        .evaluate(&meta));
    }

    #[test]
    fn test_filter_evaluate_null_and_empty_meta() {
        let null_meta = json!(null);
        let empty_meta = json!({});

        let eq = FilterExpr::Eq {
            field: "key".to_string(),
            value: json!("val"),
        };
        assert!(!eq.evaluate(&null_meta));
        assert!(!eq.evaluate(&empty_meta));

        let exists_false = FilterExpr::Exists {
            field: "key".to_string(),
            exists: false,
        };
        assert!(exists_false.evaluate(&null_meta));
        assert!(exists_false.evaluate(&empty_meta));

        let exists_true = FilterExpr::Exists {
            field: "key".to_string(),
            exists: true,
        };
        assert!(!exists_true.evaluate(&null_meta));
        assert!(!exists_true.evaluate(&empty_meta));
    }

    #[test]
    fn test_nested_filter_expression() {
        let meta = json!({
            "category": "electronics",
            "price": 500,
            "rating": 4.5
        });

        // Nested expression: And(Or(Eq(category, "electronics"), Eq(category, "books")), Not(Lt(price, 100)))
        let expr = FilterExpr::And(
            Box::new(FilterExpr::Or(
                Box::new(FilterExpr::Eq {
                    field: "category".to_string(),
                    value: json!("electronics"),
                }),
                Box::new(FilterExpr::Eq {
                    field: "category".to_string(),
                    value: json!("books"),
                }),
            )),
            Box::new(FilterExpr::Not(Box::new(FilterExpr::Lt {
                field: "price".to_string(),
                value: json!(100),
            }))),
        );

        assert!(expr.evaluate(&meta));

        // Nested expression: And(Or(Eq, Eq), Not(Lt)) where price is 50 (< 100), so Not(Lt) is false -> false
        let meta_cheap = json!({
            "category": "electronics",
            "price": 50
        });
        assert!(!expr.evaluate(&meta_cheap));
    }
}
