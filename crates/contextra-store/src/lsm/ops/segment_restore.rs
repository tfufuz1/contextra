//! Restore der eingefrorenen Sichten aus der Segmentkette, mit Schadensbehandlung (`F-01`).
//!
//! Text- und Sichtbarkeitssegmente sind aus den KV-Records herleitbar, Vektorsegmente nicht
//! (`ChunkRecord` trägt keinen Vektor). Deshalb gilt je Segment:
//! - Beschädigt oder fehlend: Vermerk in `segment-loss/`, Datei nach `quarantine/`, Verweis aus
//!   dem Manifest. Alle übrigen Segmente bleiben in der Kette.
//! - Der Vermerk ist dauerhaft: Ein Text-/Vis-Schaden lässt die Kette lückenhaft, also werden
//!   Text- und Sichtbarkeitsdaten dieser Collection bei jedem Öffnen aus KV neu aufgebaut. Ein
//!   Vektorschaden ist Datenverlust und wird über
//!   [`LsmStorage::lost_vector_segments`](crate::LsmStorage::lost_vector_segments) gemeldet.
//! - Jeder andere Fehler (E/A, Schlüssel, Formatversion) bricht das Öffnen ab.
//!
//! Vermerke sind leere Dateien, deren Name Art, Mandant, Collection, Generation, obere
//! Slot-Grenze und Segmentdatei trägt; sie enthalten keine Nutzdaten.

use crate::csg2::{Csg2Kind, ViewAccumulator};
use crate::io_seam::StoreIo;
use crate::lsm::catalog_state::CatalogState;
use crate::manifest::SegmentRef;
use contextra_crypto::KeyManager;
use contextra_ports::{CatalogColId, FrozenCollectionView, FrozenViews};
use contextra_types::{CommitSeq, ContextraError, GenerationId, Result, TenantId};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

const LOSS_DIR: &str = "segment-loss";

/// Ein Vektorsegment, dessen Inhalt nicht mehr lesbar ist (nicht herleitbarer Datenverlust).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct LostVectorSegment {
    /// Mandant.
    pub tenant: TenantId,
    /// Collection.
    pub col: CatalogColId,
    /// Collection-Generation.
    pub gen: GenerationId,
    /// Ursprünglicher Dateiname des Segments (die Datei liegt ggf. in `quarantine/`).
    pub file: String,
}

type ColKey = (TenantId, CatalogColId, GenerationId);

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct LossMark {
    kind: u8,
    key: ColKey,
    slot_hi: u32,
    file: String,
}

impl LossMark {
    fn of(seg: &SegmentRef) -> Self {
        Self {
            kind: seg.kind as u8,
            key: (seg.tenant, seg.col, seg.gen),
            slot_hi: seg.slot_hi,
            file: seg.file.clone(),
        }
    }

    fn is_vector(&self) -> bool {
        self.kind == Csg2Kind::Vector as u8
    }

    fn name(&self) -> String {
        let (tenant, col, gen) = self.key;
        format!(
            "{}.{}.{}.{}.{}.{}",
            self.kind,
            tenant.as_u64(),
            col.as_u32(),
            gen.as_u64(),
            self.slot_hi,
            self.file
        )
    }

    /// Liest den Dateinamen eines Vermerks, Gegenstück zu [`Self::name`].
    ///
    /// # Fehler
    /// Nennt das fehlende oder unlesbare Feld.
    fn parse(name: &str) -> std::result::Result<Self, String> {
        fn number<T: std::str::FromStr>(
            field: &'static str,
            part: Option<&str>,
        ) -> std::result::Result<T, String> {
            part.ok_or_else(|| format!("{field} fehlt"))?
                .parse()
                .map_err(|_| format!("{field} unlesbar"))
        }
        let mut parts = name.splitn(6, '.');
        Ok(Self {
            kind: number("Art", parts.next())?,
            key: (
                TenantId(number("Mandant", parts.next())?),
                CatalogColId(number("Collection", parts.next())?),
                GenerationId(number("Generation", parts.next())?),
            ),
            slot_hi: number("Slot", parts.next())?,
            file: parts.next().ok_or("Dateiname fehlt")?.to_owned(),
        })
    }
}

/// Ergebnis von [`restore_segments`].
pub(crate) struct SegmentRestore {
    /// Sichten für [`contextra_ports::CommitApplier::restore`]; `None` ohne Segmentstand.
    pub(crate) views: Option<FrozenViews>,
    /// Intakte Verweise, falls Segmente aus dem Manifest zu nehmen sind.
    pub(crate) cleaned: Option<Vec<SegmentRef>>,
    /// Anzahl geladener Segmente.
    pub(crate) loaded: u64,
    /// Neu erkannte Schäden an herleitbaren Segmenten (Text, Sichtbarkeit).
    pub(crate) derived_broken: u64,
    /// Nach Quarantäne verschobene Dateien.
    pub(crate) quarantined: u64,
    /// Text/Sichtbarkeit müssen aus KV neu aufgebaut werden.
    pub(crate) rebuild_needed: bool,
    /// Alle bekannten Vektorverluste bestehender Collections.
    pub(crate) lost_vectors: Vec<LostVectorSegment>,
}

fn is_damage(err: &ContextraError) -> bool {
    match err {
        ContextraError::SegmentCorrupt(_)
        | ContextraError::ChecksumMismatch(_)
        | ContextraError::NotFound(_) => true,
        ContextraError::Io(e) => e.kind() == std::io::ErrorKind::NotFound,
        _ => false,
    }
}

async fn read_marks(io: &StoreIo, data_dir: &Path) -> Result<BTreeSet<LossMark>> {
    let entries = match io.read_dir(&data_dir.join(LOSS_DIR)).await {
        Ok(entries) => entries,
        Err(ContextraError::NotFound(_)) => return Ok(BTreeSet::new()),
        Err(ContextraError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(BTreeSet::new())
        }
        Err(e) => return Err(e),
    };
    entries
        .iter()
        .filter_map(|path| path.file_name().and_then(|n| n.to_str()))
        // Reste eines abgebrochenen `write_atomic` sind keine Vermerke.
        .filter(|name| name.ends_with(".csg"))
        .map(|name| {
            LossMark::parse(name).map_err(|reason| {
                ContextraError::Storage(
                    format!("{LOSS_DIR}: unlesbarer Vermerk {name}: {reason}").into(),
                )
            })
        })
        .collect()
}

/// Erst der Vermerk, dann die Quarantäne: Ein Absturz dazwischen lässt den Schaden sichtbar.
async fn mark_and_quarantine(
    io: &StoreIo,
    data_dir: &Path,
    mark: &LossMark,
    now_nanos: u64,
) -> Result<bool> {
    let loss_dir = data_dir.join(LOSS_DIR);
    io.create_dir_all(&loss_dir).await?;
    io.write_atomic(&loss_dir.join(mark.name()), Vec::new())
        .await?;
    io.sync_dir(&loss_dir).await?;
    io.sync_dir(data_dir).await?;

    let source = data_dir.join(&mark.file);
    if !io.exists(&source).await? {
        return Ok(false);
    }
    let quarantine = data_dir.join("quarantine");
    io.create_dir_all(&quarantine).await?;
    let target = quarantine.join(format!(
        "{}.{now_nanos}.{}",
        mark.file,
        crate::util::next_temp_file_counter()
    ));
    io.rename(&source, &target).await?;
    io.sync_dir(&quarantine).await?;
    io.sync_dir(data_dir).await?;
    Ok(true)
}

fn alive(catalog: &CatalogState, (tenant, col, gen): ColKey) -> bool {
    catalog
        .col(tenant, col)
        .is_some_and(|meta| meta.generation == gen)
}

/// Lädt die Segmentkette bis `seq`, sortiert beschädigte Segmente aus und berücksichtigt
/// frühere Vermerke.
pub(crate) async fn restore_segments(
    io: &StoreIo,
    data_dir: &Path,
    segments: &[SegmentRef],
    seq: Option<CommitSeq>,
    key_manager: Option<&KeyManager>,
    catalog: &CatalogState,
    now_nanos: u64,
) -> Result<SegmentRestore> {
    let mut marks = read_marks(io, data_dir).await?;
    let mut cols: BTreeMap<ColKey, ViewAccumulator> = BTreeMap::new();
    let mut slot_hi: BTreeMap<ColKey, u32> = BTreeMap::new();
    let mut healthy = Vec::with_capacity(segments.len());
    let mut derived_broken = 0u64;
    let mut quarantined = 0u64;

    for seg in segments.iter().filter(|_| seq.is_some()) {
        let key = (seg.tenant, seg.col, seg.gen);
        let hi = slot_hi.entry(key).or_default();
        *hi = (*hi).max(seg.slot_hi);
        let acc = cols.entry(key).or_default();
        let added = match crate::csg2::read_checked_segment(io, data_dir, seg).await {
            Ok(bytes) => acc.add_segment(seg.kind, bytes, &seg.file, key_manager),
            Err(e) => Err(e),
        };
        match added {
            Ok(()) => healthy.push(seg.clone()),
            Err(err) if is_damage(&err) => {
                let mark = LossMark::of(seg);
                if mark.is_vector() {
                    tracing::error!(
                        error = %err,
                        file = %seg.file,
                        "Vektorsegment verloren: Vektoren sind nicht herleitbar"
                    );
                } else {
                    tracing::warn!(
                        error = %err,
                        file = %seg.file,
                        "Abgeleitetes Segment defekt, Neuaufbau aus KV"
                    );
                    derived_broken = derived_broken.saturating_add(1);
                }
                if mark_and_quarantine(io, data_dir, &mark, now_nanos).await? {
                    quarantined = quarantined.saturating_add(1);
                }
                marks.insert(mark);
            }
            Err(err) => return Err(err),
        }
    }

    // Collections, deren sämtliche Segmente ausgefallen sind, brauchen weiterhin eine Sicht.
    for mark in marks.iter().filter(|m| alive(catalog, m.key)) {
        cols.entry(mark.key).or_default();
        let hi = slot_hi.entry(mark.key).or_default();
        *hi = (*hi).max(mark.slot_hi);
    }
    let gaps: BTreeSet<ColKey> = marks
        .iter()
        .filter(|m| !m.is_vector())
        .map(|m| m.key)
        .collect();

    let views = seq.map(|seq| FrozenViews {
        seq,
        collections: cols
            .into_iter()
            .map(|(key, acc)| {
                let (tenant, col, gen) = key;
                // Lückenhafte Ketten nicht teilweise übernehmen: Ein Teilindex gälte beim
                // Aufrufer als vollständig restauriert.
                let complete = !gaps.contains(&key);
                let text_analyzer_fp = acc.text_analyzer_fp().filter(|_| complete);
                FrozenCollectionView {
                    tenant,
                    col,
                    gen,
                    next_slot: slot_hi.get(&key).copied().unwrap_or(0),
                    vectors: acc.vectors(),
                    text_postings: if complete { acc.postings() } else { Vec::new() },
                    doc_lengths: if complete {
                        acc.doc_lengths()
                    } else {
                        Vec::new()
                    },
                    vis_entries: if complete { acc.vis() } else { Vec::new() },
                    hnsw_snapshot: None,
                    text_analyzer_fp,
                }
            })
            .collect(),
    });

    let lost_vectors = marks
        .iter()
        .filter(|m| m.is_vector() && alive(catalog, m.key))
        .map(|m| LostVectorSegment {
            tenant: m.key.0,
            col: m.key.1,
            gen: m.key.2,
            file: m.file.clone(),
        })
        .collect();
    let loaded = u64::try_from(healthy.len()).unwrap_or(u64::MAX);
    Ok(SegmentRestore {
        views,
        cleaned: (seq.is_some() && healthy.len() != segments.len()).then_some(healthy),
        loaded,
        derived_broken,
        quarantined,
        rebuild_needed: marks
            .iter()
            .any(|m| !m.is_vector() && alive(catalog, m.key)),
        lost_vectors,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn verlustvermerk_liest_seinen_namen_und_nennt_das_defekte_feld() {
        let mark = LossMark {
            kind: 1,
            key: (TenantId(2), CatalogColId(3), GenerationId(4)),
            slot_hi: 5,
            file: "seg-7.csg".to_owned(),
        };
        assert_eq!(LossMark::parse(&mark.name()), Ok(mark));
        assert_eq!(LossMark::parse("1.2").unwrap_err(), "Collection fehlt");
        assert_eq!(
            LossMark::parse("1.2.3.x.5.a").unwrap_err(),
            "Generation unlesbar"
        );
    }
}
