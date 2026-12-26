//! `IndexCache`-Nutzlast eines [`VectorWriter`] im SQ8-only-Betrieb (`B-43e`, `B-356`).
//!
//! Gespeichert werden SQ8-Codes samt Kalibrierung, die Graphen der Segmente und die
//! Verwaltungsfelder des Arbeitsstandes. **Nie** `f32`-Vollvektoren oder Dokumentschlüssel.
//!
//! **Löschpflicht:** Die SQ8-Codes sind aus dem Text abgeleitet und damit personenbezogen,
//! auch die zurückgezogener, noch nicht kompaktierter Slots. Die Engine muss den Cache beim
//! Löschen verwerfen (`IndexCache::invalidate`), nicht erst beim nächsten Schreiben ersetzen.
//!
//! Der Cache ist nie Wahrheit: Jede Abweichung ist ein [`CacheMiss`], nie ein Teilstand.

use std::sync::atomic::Ordering;
use std::sync::Arc;

use contextra_ports::{
    open_index_cache, seal_index_cache, CacheMiss, CacheReader, IndexCacheKind, IndexCacheMeta,
};
use roaring::{RoaringBitmap, RoaringTreemap};
use zeroize::Zeroizing;

use crate::codec::{HnswTopologyCodec, MAX_CODEC_LAYERS, MAX_CODEC_NODES, MAX_CODEC_SEGMENTS};
use crate::flat::FlatIndex;
use crate::hnsw::types::{HnswNode, VectorData, SENTINEL_NO_ENTRY_POINT};
use crate::hnsw::{HnswConfig, HnswIndex};
use crate::index::View;
use crate::index::{
    EfCertificate, VectorConfig, VectorWriter, MAX_CALIBRATED_EF, MAX_CALIBRATION_SAMPLES,
};
use crate::segmented_hnsw::{segment_config, ImmutableHnswSegment};
use crate::types::{layer_rng, ChunkSlot};

fn put_u32(out: &mut Vec<u8>, value: usize) -> Result<(), CacheMiss> {
    let value = u32::try_from(value).map_err(|_| CacheMiss::TooLarge)?;
    out.extend_from_slice(&value.to_le_bytes());
    Ok(())
}

fn put_u64(out: &mut Vec<u8>, value: usize) {
    out.extend_from_slice(&(value as u64).to_le_bytes());
}

fn put_blob(out: &mut Vec<u8>, blob: &[u8]) -> Result<(), CacheMiss> {
    put_u32(out, blob.len())?;
    out.extend_from_slice(blob);
    Ok(())
}

fn put_slots(out: &mut Vec<u8>, slots: &RoaringBitmap) -> Result<(), CacheMiss> {
    let len = usize::try_from(slots.len()).map_err(|_| CacheMiss::TooLarge)?;
    put_u32(out, len)?;
    for slot in slots {
        out.extend_from_slice(&slot.to_le_bytes());
    }
    Ok(())
}

fn get_slots(r: &mut CacheReader<'_>) -> Result<RoaringBitmap, CacheMiss> {
    let n = r.count(4)?;
    let mut slots = RoaringBitmap::new();
    for _ in 0..n {
        if !slots.push(r.u32()?) {
            return Err(CacheMiss::Corrupt("Slotliste nicht aufsteigend"));
        }
    }
    Ok(slots)
}

fn get_blob<'a>(r: &mut CacheReader<'a>) -> Result<&'a [u8], CacheMiss> {
    let len = r.count(1)?;
    r.take(len)
}

fn get_usize(r: &mut CacheReader<'_>) -> Result<usize, CacheMiss> {
    usize::try_from(r.u64()?).map_err(|_| CacheMiss::Corrupt("Zähler"))
}

fn get_bool(r: &mut CacheReader<'_>) -> Result<bool, CacheMiss> {
    match r.u8()? {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(CacheMiss::Corrupt("Wahrheitswert")),
    }
}

impl VectorWriter {
    /// Kodiert den Arbeitsstand. `meta` nennt den Datenstand und den Fingerabdruck, den der
    /// Aufrufer aus Store, Collection, Generation und Embedding-Modell bildet.
    ///
    /// # Errors
    /// [`CacheMiss::Params`] bei `store_raw` (Vollvektoren gehören nicht in den Cache),
    /// [`CacheMiss::TooLarge`] über den Obergrenzen.
    pub fn to_cache(&self, meta: &IndexCacheMeta) -> Result<Vec<u8>, CacheMiss> {
        if self.config.store_raw {
            return Err(CacheMiss::Params("store_raw"));
        }
        let view = &self.work;
        let mut out = Zeroizing::new(view.covered.to_le_bytes().to_vec());
        put_u64(&mut out, view.tail_len);
        put_u64(&mut out, view.retired_in_graph);
        put_u64(&mut out, view.graph_len);
        out.push(u8::from(view.ef_cert.is_some()));
        if let Some(cert) = view.ef_cert {
            put_u64(&mut out, cert.ef);
            out.extend_from_slice(&cert.target_recall.to_bits().to_le_bytes());
            put_u64(&mut out, cert.sample_count);
            out.extend_from_slice(&cert.seed.to_le_bytes());
            out.push(u8::from(cert.target_reached));
        }
        put_slots(&mut out, &view.holes)?;
        put_slots(&mut out, &self.retired)?;
        out.push(u8::from(view.flat.is_some()));
        if let Some(flat) = &view.flat {
            let codes = Zeroizing::new(flat.encode().map_err(|_| CacheMiss::TooLarge)?);
            put_blob(&mut out, &codes)?;
        }
        put_u32(&mut out, view.segments.len())?;
        for seg in &view.segments {
            let topology = seg.index.export_topology();
            put_blob(
                &mut out,
                &topology.encode().map_err(|_| CacheMiss::TooLarge)?,
            )?;
        }
        seal_index_cache(IndexCacheKind::Vector, meta, &out)
    }

    /// Stellt den Schreiber aus [`Self::to_cache`] ohne Distanzberechnung wieder her und
    /// veröffentlicht ihn. `config` und `dimension` sind die heute gültigen Parameter.
    ///
    /// # Errors
    /// [`CacheMiss`]: kein Treffer, der Aufrufer baut aus dem Store neu.
    pub fn from_cache(
        config: VectorConfig,
        dimension: usize,
        expected: &IndexCacheMeta,
        bytes: &[u8],
    ) -> Result<Self, CacheMiss> {
        if config.store_raw {
            return Err(CacheMiss::Params("store_raw"));
        }
        let mut r = CacheReader::new(open_index_cache(IndexCacheKind::Vector, expected, bytes)?);
        let mut writer = Self::new(config);
        writer.work.covered = r.u32()?;
        writer.work.tail_len = get_usize(&mut r)?;
        writer.work.retired_in_graph = get_usize(&mut r)?;
        writer.work.graph_len = get_usize(&mut r)?;
        if get_bool(&mut r)? {
            let cert = EfCertificate {
                ef: get_usize(&mut r)?,
                target_recall: f32::from_bits(r.u32()?),
                sample_count: get_usize(&mut r)?,
                seed: r.u64()?,
                target_reached: get_bool(&mut r)?,
            };
            if !(1..=MAX_CALIBRATED_EF).contains(&cert.ef)
                || !(0.0..=1.0).contains(&cert.target_recall)
                || cert.sample_count > MAX_CALIBRATION_SAMPLES
            {
                return Err(CacheMiss::Corrupt("Zertifikat"));
            }
            writer.work.ef_cert = Some(cert);
        }
        let holes = get_slots(&mut r)?;
        writer.retired = get_slots(&mut r)?;
        if get_bool(&mut r)? {
            let flat = FlatIndex::decode(get_blob(&mut r)?)
                .map_err(|_| CacheMiss::Corrupt("SQ8-Daten"))?;
            if flat.dimension() != dimension {
                return Err(CacheMiss::Params("Dimension"));
            }
            if flat.metric() != config.metric {
                return Err(CacheMiss::Params("Metrik"));
            }
            writer.work.flat = Some(flat);
        }
        let flat = writer.work.flat.as_ref();
        let (len, next_slot) = flat.map_or((0, 0), |f| (f.len(), f.next_slot()));
        if writer.work.covered > next_slot
            || writer.work.tail_len > len
            || holes.max().is_some_and(|slot| slot >= writer.work.covered)
            || writer.work.graph_len > MAX_CODEC_NODES
            || writer.work.retired_in_graph > writer.work.graph_len
        {
            return Err(CacheMiss::Corrupt("Abdeckung"));
        }

        let count = r.count(4)?;
        if count > MAX_CODEC_SEGMENTS {
            return Err(CacheMiss::Corrupt("Segmentzahl"));
        }
        let mut segments = Vec::with_capacity(count);
        let mut free_from = 0u32;
        for _ in 0..count {
            let topology = HnswTopologyCodec::decode(get_blob(&mut r)?)
                .map_err(|_| CacheMiss::Corrupt("Graph"))?;
            let source = flat.ok_or(CacheMiss::Corrupt("Segment ohne Vektoren"))?;
            let segment = load_segment(&topology, source, config.build_seed)?;
            if segment.len == 0 || segment.slot_min < free_from {
                return Err(CacheMiss::Corrupt("Segmentfolge"));
            }
            free_from = segment.slot_max.saturating_add(1);
            segments.push(Arc::new(segment));
        }
        r.finish()?;
        writer.work.holes = Arc::new(holes);
        writer.work.segments = segments;
        check_coverage(&writer.work, &writer.retired)?;
        writer.publish();
        Ok(writer)
    }
}

/// Jeder Slot unter `covered` muss im Graphen, in einer Lücke oder zurückgezogen sein, und
/// die Zähler müssen dazu passen: Ein fehlendes Segment wäre sonst ein stiller Teilstand
/// (`B-377`).
fn check_coverage(view: &View, retired: &RoaringBitmap) -> Result<(), CacheMiss> {
    let broken = || Err(CacheMiss::Corrupt("Abdeckung"));
    let in_graph = |slot: u32| {
        view.segments.iter().any(|seg| {
            (seg.slot_min..=seg.slot_max).contains(&slot)
                && seg.index.contained_slots(std::iter::once(slot)) == 1
        })
    };
    let mut graph_len = 0usize;
    let mut retired_in_graph = 0usize;
    for seg in &view.segments {
        if seg.slot_max >= view.covered {
            return broken();
        }
        graph_len = graph_len.saturating_add(seg.len);
        retired_in_graph = retired_in_graph.saturating_add(seg.retired_nodes(retired));
    }
    let mut tail_len = 0usize;
    let mut holes = 0u64;
    for slot in view.flat.iter().flat_map(|flat| flat.slots_from(0)) {
        if slot >= view.covered {
            tail_len = tail_len.saturating_add(1);
        } else if view.holes.contains(slot) {
            if in_graph(slot) {
                return broken();
            }
            holes = holes.saturating_add(1);
            tail_len = tail_len.saturating_add(1);
        } else if !retired.contains(slot) && !in_graph(slot) {
            return broken();
        }
    }
    if holes != view.holes.len()
        || tail_len != view.tail_len
        || graph_len != view.graph_len
        || retired_in_graph != view.retired_in_graph
    {
        return broken();
    }
    Ok(())
}

/// Prüft den Graphen und baut daraus ein Segment, dessen Vektoren aus `source` kommen.
fn load_segment(
    topology: &HnswTopologyCodec,
    source: &FlatIndex,
    seed: u64,
) -> Result<ImmutableHnswSegment, CacheMiss> {
    let config = segment_config(source.dimension(), source.metric());
    validate_topology(topology, &config, source)?;
    let mut index = HnswIndex::from_topology(config, seed, topology)?;
    let (len, slot_min, slot_max) = index.active_slot_bounds();
    let mut own = source.clone();
    own.restrict_to(slot_min, slot_max);
    index
        .set_source(own)
        .map_err(|_| CacheMiss::Corrupt("Vektorquelle"))?;
    Ok(ImmutableHnswSegment {
        index,
        len,
        slot_min,
        slot_max,
    })
}

/// Weist alles ab, was die Traversierung aus dem Graphen heraus oder ins Leere führte.
/// Zyklen zwischen Knoten gehören zu HNSW; Selbstkanten und doppelte Kanten nicht.
fn validate_topology(
    topology: &HnswTopologyCodec,
    config: &HnswConfig,
    source: &FlatIndex,
) -> Result<(), CacheMiss> {
    let same = |a: u32, b: usize| usize::try_from(a) == Ok(b);
    if !same(topology.dimension, config.dimension) {
        return Err(CacheMiss::Params("Dimension"));
    }
    if topology.metric != config.distance_metric {
        return Err(CacheMiss::Params("Metrik"));
    }
    if !same(topology.m, config.m)
        || !same(topology.ef_construction, config.ef_construction)
        || !same(topology.ef_search, config.ef_search)
    {
        return Err(CacheMiss::Params("Graphparameter"));
    }
    let nodes = topology.node_slots.len();
    let max_layer = match usize::try_from(topology.max_layer) {
        Ok(layer) if layer < MAX_CODEC_LAYERS => layer,
        _ => return Err(CacheMiss::Corrupt("Ebenenzahl")),
    };
    let valid_entry =
        |ep: u32| ep == SENTINEL_NO_ENTRY_POINT || usize::try_from(ep).is_ok_and(|i| i < nodes);
    if !valid_entry(topology.entry_point) || !valid_entry(topology.ram_entry_point) {
        return Err(CacheMiss::Corrupt("Einstiegsknoten"));
    }
    if topology
        .deleted_nodes
        .max()
        .is_some_and(|i| i >= nodes as u64)
    {
        return Err(CacheMiss::Corrupt("gelöschter Knoten"));
    }
    let mut seen = RoaringTreemap::new();
    let mut top_sum = 0usize;
    let entries = topology.node_slots.iter().zip(&topology.node_layers);
    for (idx, (&slot, layers)) in entries.enumerate() {
        if slot == u32::MAX {
            if !topology.deleted_nodes.contains(idx as u64) {
                return Err(CacheMiss::Corrupt("toter Knoten ohne Löschmarke"));
            }
        } else if !source.contains(ChunkSlot(slot)) || !seen.insert(u64::from(slot)) {
            return Err(CacheMiss::Corrupt("Knoten-Slot"));
        }
        if layers.len() > max_layer.saturating_add(1) {
            return Err(CacheMiss::Corrupt("Ebenenzahl"));
        }
        top_sum = top_sum.saturating_add(layers.iter().rposition(|c| !c.is_empty()).unwrap_or(0));
        for (layer, neighbors) in layers.iter().enumerate() {
            let degree = if layer == 0 {
                config.m.saturating_mul(2)
            } else {
                config.m
            };
            if neighbors.len() > degree {
                return Err(CacheMiss::Corrupt("Nachbarzahl"));
            }
            for (i, &n) in neighbors.iter().enumerate() {
                let inside = usize::try_from(n).is_ok_and(|n| n < nodes && n != idx);
                if !inside || neighbors.iter().take(i).any(|&other| other == n) {
                    return Err(CacheMiss::Corrupt("Nachbar"));
                }
            }
        }
    }
    // Die Arena belegt je Ebene Platz. Ein echter Graph hat im Mittel weniger als eine obere
    // Ebene je Knoten (`1/(m-1)`); mehr bläht nur den Speicher auf.
    if top_sum > nodes.saturating_add(MAX_CODEC_LAYERS) {
        return Err(CacheMiss::Corrupt("Ebenensumme"));
    }
    Ok(())
}

impl HnswIndex {
    /// Baut den Graphen aus einer mit [`validate_topology`] geprüften Topologie.
    fn from_topology(
        config: HnswConfig,
        seed: u64,
        topology: &HnswTopologyCodec,
    ) -> Result<Self, CacheMiss> {
        let broken = |_| CacheMiss::Corrupt("Graph");
        let m = config.m;
        let index = Self::try_new_with_rng(config, Arc::new(layer_rng(seed))).map_err(broken)?;
        {
            let hot = &index.inner.hot;
            let mut nodes = hot.nodes.write();
            let mut table = hot.doc_to_node.write();
            for (&slot, layers) in topology.node_slots.iter().zip(&topology.node_layers) {
                let top = layers.iter().rposition(|c| !c.is_empty()).unwrap_or(0);
                let used = layers.get(..layers.len().min(top.saturating_add(1)));
                let node = hot
                    .arena
                    .allocate_node(top, m, used.unwrap_or_default())
                    .map_err(broken)?;
                if slot != u32::MAX {
                    table.insert(ChunkSlot(slot), node).map_err(broken)?;
                }
                nodes.push(HnswNode {
                    doc_id: ChunkSlot(slot),
                    vector: VectorData::Shared(ChunkSlot(slot)),
                    #[cfg(test)]
                    max_layer: top,
                    committed_tx: 1,
                });
            }
            hot.entry_point
                .store(topology.entry_point, Ordering::Release);
            hot.ram_entry_point
                .store(topology.ram_entry_point, Ordering::Release);
            hot.max_layer.store(topology.max_layer, Ordering::Release);
            #[cfg(any(test, feature = "adaptive-ef"))]
            hot.deleted_count
                .store(topology.deleted_nodes.len(), Ordering::Relaxed);
            *index.inner.cold.deleted_nodes.write() = topology.deleted_nodes.clone();
        }
        Ok(index)
    }
}

#[cfg(test)]
#[path = "cache_codec_tests.rs"]
mod tests;
