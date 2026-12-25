//! Deterministischer Metadaten-Bitmap-Index je Collection-Sicht (`E-2`, `PLAN.md` Schritt 10).
//!
//! Bildet `Feld -> Wert -> RoaringBitmap` über `BTreeMap` ab und schneidet `allowed` im
//! `QueryScope` **vor** jedem Score und Top-k.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use contextra_store::record::MetadataScalar;
use contextra_types::{ChunkSlot, CommitSeq, FilterExpr};
use roaring::RoaringBitmap;
use serde_json::Value;

/// Deterministischer Schlüssel für einen [`MetadataScalar`] im Bitmap-Index.
#[derive(Debug, Clone, PartialEq, Eq)]
enum MetaKey {
    Null,
    Bool(bool),
    Int(i64),
    Float(u64),
    Str(String),
}

impl MetaKey {
    fn from_scalar(scalar: &MetadataScalar) -> Self {
        match scalar {
            MetadataScalar::Null => Self::Null,
            MetadataScalar::Bool(b) => Self::Bool(*b),
            MetadataScalar::Int(i) => Self::Int(*i),
            MetadataScalar::FloatBits(bits) => Self::from_float(f64::from_bits(*bits)),
            MetadataScalar::Str(s) => Self::Str(s.clone()),
        }
    }

    /// Ganzzahlige Floats werden zu `Int` normalisiert, damit `1` und `1.0` denselben Schlüssel haben (S5).
    fn from_float(f: f64) -> Self {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "S5: Rundreise-Prüfung auf exakt darstellbare Ganzzahl"
        )]
        let i = f as i64;
        #[expect(clippy::cast_precision_loss, reason = "S5: Rundreise-Prüfung")]
        let exakt = f.is_finite() && (i as f64) == f && i.unsigned_abs() < (1u64 << 53);
        if exakt {
            Self::Int(i)
        } else {
            Self::Float(f.to_bits())
        }
    }

    fn from_json(value: &Value) -> Option<Self> {
        match value {
            Value::Null => Some(Self::Null),
            Value::Bool(b) => Some(Self::Bool(*b)),
            Value::Number(n) => {
                if let Some(i) = n.as_i64() {
                    Some(Self::Int(i))
                } else {
                    n.as_f64().map(Self::from_float)
                }
            }
            Value::String(s) => Some(Self::Str(s.clone())),
            Value::Array(_) | Value::Object(_) => None,
        }
    }

    /// Schlüssel als JSON-Zahl für den exakten Vergleich (`compare_numbers`, S5).
    fn as_number(&self) -> Option<serde_json::Number> {
        match self {
            Self::Int(i) => Some(serde_json::Number::from(*i)),
            Self::Float(bits) => serde_json::Number::from_f64(f64::from_bits(*bits)),
            Self::Null | Self::Bool(_) | Self::Str(_) => None,
        }
    }
}

impl Ord for MetaKey {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Null, Self::Null) => Ordering::Equal,
            (Self::Null, _) => Ordering::Less,
            (_, Self::Null) => Ordering::Greater,
            (Self::Bool(a), Self::Bool(b)) => a.cmp(b),
            (Self::Bool(_), _) => Ordering::Less,
            (_, Self::Bool(_)) => Ordering::Greater,
            (Self::Int(a), Self::Int(b)) => a.cmp(b),
            (Self::Int(_), _) => Ordering::Less,
            (_, Self::Int(_)) => Ordering::Greater,
            (Self::Float(a), Self::Float(b)) => f64::from_bits(*a).total_cmp(&f64::from_bits(*b)),
            (Self::Float(_), _) => Ordering::Less,
            (_, Self::Float(_)) => Ordering::Greater,
            (Self::Str(a), Self::Str(b)) => a.cmp(b),
        }
    }
}

impl PartialOrd for MetaKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone, Copy)]
enum CmpOp {
    Gt,
    Gte,
    Lt,
    Lte,
}

impl CmpOp {
    fn matches(self, ord: Ordering) -> bool {
        match self {
            Self::Gt => ord == Ordering::Greater,
            Self::Gte => matches!(ord, Ordering::Greater | Ordering::Equal),
            Self::Lt => ord == Ordering::Less,
            Self::Lte => matches!(ord, Ordering::Less | Ordering::Equal),
        }
    }
}

/// Invertierter Metadaten-Bitmap-Index einer Collection-Sicht (`E-2`).
///
/// Retirte Slots bleiben bis [`Self::purge_dead_now`] (oder bis zum nächsten Cutover)
/// für laufende ältere Snapshots (`seq < retire_seq`) konsistent; die Sichtbarkeit
/// steuert `VisTable::visible_bitmap(seq, max_slot)`. Beim Löschpfad entfernt
/// [`Self::purge_dead_now`] tote Slots samt leer gewordener Feldwerte und Felder aus dem RAM.
#[derive(Default)]
pub(crate) struct MetadataIndex {
    by_field: BTreeMap<String, BTreeMap<MetaKey, RoaringBitmap>>,
    present_by_field: BTreeMap<String, RoaringBitmap>,
    retired: BTreeMap<ChunkSlot, CommitSeq>,
}

impl MetadataIndex {
    /// Nimmt die Metadaten eines `ChunkRecord` für `slot` in den Index auf.
    pub(crate) fn insert(&mut self, slot: ChunkSlot, metadata: &BTreeMap<String, MetadataScalar>) {
        let raw = slot.as_u32();
        for (field, scalar) in metadata {
            if field == crate::relations::RELATIONS_KEY {
                continue;
            }
            let key = MetaKey::from_scalar(scalar);
            self.by_field
                .entry(field.clone())
                .or_default()
                .entry(key)
                .or_default()
                .insert(raw);
            self.present_by_field
                .entry(field.clone())
                .or_default()
                .insert(raw);
        }
    }

    /// Merkt `slot` ab `seq` zum Entfernen vor; ältere laufende Snapshots (`s < seq`)
    /// sehen seine Einträge bis [`Self::purge_dead_now`] weiterhin.
    pub(crate) fn retire(&mut self, slot: ChunkSlot, seq: CommitSeq) {
        self.retired.entry(slot).or_insert(seq);
    }

    /// Löschpfad (`#A2`): entfernt alle vorgemerkten toten Slots mit `retire_seq <= oldest_reader`
    /// (oder alle bei `None`) aus allen Posting-Bitmaps und löscht leer gewordene Feldwerte sowie
    /// Felder aus den `BTreeMap`s, sodass kein Klartext-Metadaten-String im RAM verbleibt.
    pub(crate) fn purge_dead_now(&mut self, oldest_reader: Option<CommitSeq>) -> usize {
        let mut dead = RoaringBitmap::new();
        self.retired.retain(|slot, retire_seq| {
            if oldest_reader.is_none_or(|oldest| *retire_seq <= oldest) {
                dead.insert(slot.as_u32());
                false
            } else {
                true
            }
        });
        if dead.is_empty() {
            return 0;
        }
        self.remove_slots(&dead);
        usize::try_from(dead.len()).unwrap_or(usize::MAX)
    }

    fn remove_slots(&mut self, dead: &RoaringBitmap) {
        self.present_by_field.retain(|field, present| {
            if present.is_disjoint(dead) {
                return true;
            }
            *present -= dead;
            if present.is_empty() {
                self.by_field.remove(field);
                return false;
            }
            if let Some(values) = self.by_field.get_mut(field) {
                values.retain(|_, bm| {
                    *bm -= dead;
                    !bm.is_empty()
                });
                if values.is_empty() {
                    self.by_field.remove(field);
                }
            }
            true
        });
    }

    /// Baut den Index für eine neue Generation nach `CompactCutover` um (`moved: alt -> neu`).
    pub(crate) fn remap(&self, moved: &BTreeMap<u32, u32>) -> Self {
        let mut out = Self::default();
        for (field, values) in &self.by_field {
            let mut new_values = BTreeMap::new();
            for (key, bm) in values {
                let remapped = remap_bitmap(bm, moved);
                if !remapped.is_empty() {
                    new_values.insert(key.clone(), remapped);
                }
            }
            if !new_values.is_empty() {
                out.by_field.insert(field.clone(), new_values);
            }
        }
        for (field, bm) in &self.present_by_field {
            let remapped = remap_bitmap(bm, moved);
            if !remapped.is_empty() {
                out.present_by_field.insert(field.clone(), remapped);
            }
        }
        for (&old_slot, &seq) in &self.retired {
            if let Some(&new_slot) = moved.get(&old_slot.as_u32()) {
                out.retired.insert(ChunkSlot(new_slot), seq);
            }
        }
        out
    }

    /// Wertet `expr` auf der zulässigen Slot-Menge `universe` aus.
    ///
    /// `should_stop` wird je Knoten gefragt. `None` heißt abgebrochen; ein halb ausgewerteter
    /// Filter verlässt diese Funktion nie (`D-186`).
    pub(crate) fn eval(
        &self,
        expr: &FilterExpr,
        universe: &RoaringBitmap,
        should_stop: &dyn Fn() -> bool,
    ) -> Option<RoaringBitmap> {
        if should_stop() {
            return None;
        }
        if universe.is_empty() {
            return Some(RoaringBitmap::new());
        }
        Some(match expr {
            FilterExpr::Eq { field, value } => self.eval_eq(field, value, universe),
            FilterExpr::Ne { field, value } => universe - &self.eval_eq(field, value, universe),
            FilterExpr::Gt { field, value } => {
                self.eval_cmp(field, value, CmpOp::Gt, universe, should_stop)?
            }
            FilterExpr::Gte { field, value } => {
                self.eval_cmp(field, value, CmpOp::Gte, universe, should_stop)?
            }
            FilterExpr::Lt { field, value } => {
                self.eval_cmp(field, value, CmpOp::Lt, universe, should_stop)?
            }
            FilterExpr::Lte { field, value } => {
                self.eval_cmp(field, value, CmpOp::Lte, universe, should_stop)?
            }
            FilterExpr::In { field, values } => self.eval_in(field, values, universe),
            FilterExpr::NotIn { field, values } => {
                universe - &self.eval_in(field, values, universe)
            }
            FilterExpr::Exists { field, exists } => {
                let present = self
                    .present_by_field
                    .get(field)
                    .map_or_else(RoaringBitmap::new, |bm| bm & universe);
                if *exists {
                    present
                } else {
                    universe - &present
                }
            }
            FilterExpr::And(left, right) => {
                let l = self.eval(left, universe, should_stop)?;
                self.eval(right, &l, should_stop)?
            }
            FilterExpr::Or(left, right) => {
                self.eval(left, universe, should_stop)? | self.eval(right, universe, should_stop)?
            }
            FilterExpr::Not(inner) => universe - &self.eval(inner, universe, should_stop)?,
            _ => RoaringBitmap::new(),
        })
    }

    fn eval_eq(&self, field: &str, value: &Value, universe: &RoaringBitmap) -> RoaringBitmap {
        let Some(key) = MetaKey::from_json(value) else {
            return RoaringBitmap::new();
        };
        self.by_field
            .get(field)
            .and_then(|vals| vals.get(&key))
            .map_or_else(RoaringBitmap::new, |bm| bm & universe)
    }

    fn eval_in(&self, field: &str, values: &[Value], universe: &RoaringBitmap) -> RoaringBitmap {
        let Some(field_vals) = self.by_field.get(field) else {
            return RoaringBitmap::new();
        };
        let mut out = RoaringBitmap::new();
        for value in values {
            if let Some(key) = MetaKey::from_json(value) {
                if let Some(bm) = field_vals.get(&key) {
                    out |= bm;
                }
            }
        }
        out & universe
    }

    fn eval_cmp(
        &self,
        field: &str,
        value: &Value,
        op: CmpOp,
        universe: &RoaringBitmap,
        should_stop: &dyn Fn() -> bool,
    ) -> Option<RoaringBitmap> {
        let Some(field_vals) = self.by_field.get(field) else {
            return Some(RoaringBitmap::new());
        };
        let mut out = RoaringBitmap::new();
        match value {
            Value::Number(n) => {
                for (i, (key, bm)) in field_vals.iter().enumerate() {
                    if i % 64 == 63 && should_stop() {
                        return None;
                    }
                    if let Some(actual) = key.as_number() {
                        if contextra_types::compare_numbers(&actual, n)
                            .is_some_and(|ord| op.matches(ord))
                        {
                            out |= bm;
                        }
                    }
                }
            }
            Value::String(target) => {
                for (i, (key, bm)) in field_vals.iter().enumerate() {
                    if i % 64 == 63 && should_stop() {
                        return None;
                    }
                    if let MetaKey::Str(actual) = key {
                        if op.matches(actual.cmp(target)) {
                            out |= bm;
                        }
                    }
                }
            }
            _ => return Some(out),
        }
        Some(out & universe)
    }
}

fn remap_bitmap(bm: &RoaringBitmap, moved: &BTreeMap<u32, u32>) -> RoaringBitmap {
    let mut out = RoaringBitmap::new();
    for old_slot in bm {
        if let Some(&new_slot) = moved.get(&old_slot) {
            out.insert(new_slot);
        }
    }
    out
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use serde_json::json;

    fn meta(entries: Vec<(&str, MetadataScalar)>) -> BTreeMap<String, MetadataScalar> {
        entries
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect()
    }

    #[test]
    fn zahlen_werden_exakt_verglichen_und_normalisiert() {
        let mut idx = MetadataIndex::default();
        idx.insert(
            ChunkSlot(0),
            &meta(vec![("n", MetadataScalar::Int((1i64 << 53) + 1))]),
        );
        idx.insert(
            ChunkSlot(1),
            &meta(vec![("n", MetadataScalar::FloatBits(1.0f64.to_bits()))]),
        );
        idx.insert(ChunkSlot(2), &meta(vec![("n", MetadataScalar::Int(1))]));
        let mut universe = RoaringBitmap::new();
        universe.insert_range(0..3);
        let eval = |expr: FilterExpr| {
            idx.eval(&expr, &universe, &|| false)
                .unwrap()
                .iter()
                .collect::<Vec<_>>()
        };
        // 2^53+1 ist nicht gleich 2^53 (kein f64-Rundungsfehler).
        assert!(eval(FilterExpr::Eq {
            field: "n".into(),
            value: json!(1u64 << 53),
        })
        .is_empty());
        assert_eq!(
            eval(FilterExpr::Gt {
                field: "n".into(),
                value: json!(1u64 << 53),
            }),
            vec![0]
        );
        // 1 und 1.0 sind derselbe Wert.
        assert_eq!(
            eval(FilterExpr::Eq {
                field: "n".into(),
                value: json!(1),
            }),
            vec![1, 2]
        );
    }

    #[test]
    fn metadata_index_evaluates_all_operators_and_remaps() {
        let mut idx = MetadataIndex::default();
        idx.insert(
            ChunkSlot(0),
            &meta(vec![
                ("lang", MetadataScalar::Str("rust".into())),
                ("rating", MetadataScalar::Int(5)),
                ("score", MetadataScalar::FloatBits(4.5f64.to_bits())),
                ("active", MetadataScalar::Bool(true)),
            ]),
        );
        idx.insert(
            ChunkSlot(1),
            &meta(vec![
                ("lang", MetadataScalar::Str("python".into())),
                ("rating", MetadataScalar::Int(3)),
                ("active", MetadataScalar::Bool(false)),
            ]),
        );
        idx.insert(ChunkSlot(2), &meta(vec![("empty", MetadataScalar::Null)]));

        let mut universe = RoaringBitmap::new();
        universe.insert_range(0..3);

        let eq = idx
            .eval(
                &FilterExpr::Eq {
                    field: "lang".into(),
                    value: json!("rust"),
                },
                &universe,
                &|| false,
            )
            .unwrap();
        assert_eq!(eq.iter().collect::<Vec<_>>(), vec![0]);

        let ne = idx
            .eval(
                &FilterExpr::Ne {
                    field: "lang".into(),
                    value: json!("rust"),
                },
                &universe,
                &|| false,
            )
            .unwrap();
        assert_eq!(ne.iter().collect::<Vec<_>>(), vec![1, 2]);

        let gt = idx
            .eval(
                &FilterExpr::Gt {
                    field: "rating".into(),
                    value: json!(3.5),
                },
                &universe,
                &|| false,
            )
            .unwrap();
        assert_eq!(gt.iter().collect::<Vec<_>>(), vec![0]);

        let lte_str = idx
            .eval(
                &FilterExpr::Lte {
                    field: "lang".into(),
                    value: json!("python"),
                },
                &universe,
                &|| false,
            )
            .unwrap();
        assert_eq!(lte_str.iter().collect::<Vec<_>>(), vec![1]);

        let not_in = idx
            .eval(
                &FilterExpr::NotIn {
                    field: "lang".into(),
                    values: vec![json!("rust")],
                },
                &universe,
                &|| false,
            )
            .unwrap();
        assert_eq!(not_in.iter().collect::<Vec<_>>(), vec![1, 2]);

        let exists_false = idx
            .eval(
                &FilterExpr::Exists {
                    field: "rating".into(),
                    exists: false,
                },
                &universe,
                &|| false,
            )
            .unwrap();
        assert_eq!(exists_false.iter().collect::<Vec<_>>(), vec![2]);

        let moved = BTreeMap::from([(0, 10), (2, 20)]);
        let remapped = idx.remap(&moved);
        let mut new_uni = RoaringBitmap::new();
        new_uni.insert(10);
        new_uni.insert(20);
        let after = remapped
            .eval(
                &FilterExpr::Eq {
                    field: "active".into(),
                    value: json!(true),
                },
                &new_uni,
                &|| false,
            )
            .unwrap();
        assert_eq!(after.iter().collect::<Vec<_>>(), vec![10]);
    }

    /// Der Abbruch greift an jedem Knoten und liefert nie ein halbes Ergebnis.
    #[test]
    fn filter_bricht_je_knoten_ab() {
        let mut idx = MetadataIndex::default();
        idx.insert(ChunkSlot(0), &meta(vec![("n", MetadataScalar::Int(1))]));
        let universe = RoaringBitmap::from_iter([0u32]);
        let eq = || {
            Box::new(FilterExpr::Eq {
                field: "n".into(),
                value: json!(1),
            })
        };
        // Vier Knoten: Or, Not, Eq, Eq.
        let expr = FilterExpr::Or(Box::new(FilterExpr::Not(eq())), eq());
        for limit in 0..5 {
            let calls = std::cell::Cell::new(0);
            let stop = || {
                calls.set(calls.get() + 1);
                calls.get() > limit
            };
            assert_eq!(idx.eval(&expr, &universe, &stop).is_some(), limit == 4);
        }
    }

    /// `#A2`: `purge_dead_now` entfernt tote Slots sowie leer gewordene Feldwerte und Felder
    /// aus dem RAM und schützt gleichzeitig ältere laufende Snapshots.
    #[test]
    fn metadata_purge_dead_now_entfernt_klartext_werte_und_slots() {
        let mut idx = MetadataIndex::default();
        idx.insert(
            ChunkSlot(0),
            &meta(vec![
                (
                    "geheim_feld",
                    MetadataScalar::Str("klartext-geheimwert-4711".into()),
                ),
                (
                    "gemeinsam_feld",
                    MetadataScalar::Str("exklusiv-slot-0".into()),
                ),
                ("geteilt", MetadataScalar::Str("gemeinsamer-wert".into())),
            ]),
        );
        idx.insert(
            ChunkSlot(1),
            &meta(vec![
                (
                    "gemeinsam_feld",
                    MetadataScalar::Str("exklusiv-slot-1".into()),
                ),
                ("geteilt", MetadataScalar::Str("gemeinsamer-wert".into())),
            ]),
        );

        let retire_seq = CommitSeq::from_wire(5);
        idx.retire(ChunkSlot(0), retire_seq);

        // Ein älterer aktiver Leser hält den Slot noch im Index.
        assert_eq!(idx.purge_dead_now(Some(CommitSeq::from_wire(4))), 0);
        assert!(idx.by_field.contains_key("geheim_feld"));

        // Ohne älteren Leser verschwinden Slot, Feldwert-Key und leeres Feld vollständig.
        assert_eq!(idx.purge_dead_now(None), 1);
        assert!(!idx.by_field.contains_key("geheim_feld"));
        assert!(!idx.present_by_field.contains_key("geheim_feld"));
        assert!(idx.retired.is_empty());

        let gemeinsam = idx.by_field.get("gemeinsam_feld").unwrap();
        assert!(!gemeinsam.contains_key(&MetaKey::Str("exklusiv-slot-0".into())));
        assert!(gemeinsam.contains_key(&MetaKey::Str("exklusiv-slot-1".into())));

        let geteilt = idx
            .by_field
            .get("geteilt")
            .unwrap()
            .get(&MetaKey::Str("gemeinsamer-wert".into()))
            .unwrap();
        assert!(!geteilt.contains(0));
        assert!(geteilt.contains(1));

        let mut universe = RoaringBitmap::new();
        universe.insert_range(0..2);
        let hits = idx
            .eval(
                &FilterExpr::Eq {
                    field: "geheim_feld".into(),
                    value: json!("klartext-geheimwert-4711"),
                },
                &universe,
                &|| false,
            )
            .unwrap();
        assert!(hits.is_empty());

        // Auch ein `oldest_reader >= retire_seq` räumt den zweiten Slot vollständig ab.
        idx.retire(ChunkSlot(1), retire_seq);
        assert_eq!(idx.purge_dead_now(Some(retire_seq)), 1);
        assert!(idx.by_field.is_empty());
        assert!(idx.present_by_field.is_empty());
    }
}

#[cfg(test)]
mod frist_tests {
    use super::*;

    /// `B-738` (1): Auch die Schleife über die Werte eines Feldes prüft die Frist.
    #[test]
    fn vergleichsfilter_bricht_in_der_werteschleife_ab() {
        let mut idx = MetadataIndex::default();
        for slot in 0..200u32 {
            let value = MetadataScalar::Int(i64::from(slot));
            idx.insert(ChunkSlot(slot), &BTreeMap::from([("n".into(), value)]));
        }
        let universe: RoaringBitmap = (0..200).collect();
        let expr = FilterExpr::Gt {
            field: "n".into(),
            value: serde_json::json!(5),
        };
        let calls = std::cell::Cell::new(0);
        // Der erste Aufruf gehört dem Knoten, der zweite der Schleife.
        let stop = || {
            calls.set(calls.get() + 1);
            calls.get() > 1
        };
        assert!(idx.eval(&expr, &universe, &stop).is_none());
        assert!(idx.eval(&expr, &universe, &|| false).is_some());
    }
}
