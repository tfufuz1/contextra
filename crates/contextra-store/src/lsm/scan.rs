//! # Bereichsscans im LSM-Tree (Ring 1)
//!
//! Merged Iteratoren ueber MemTable und SSTables mit Snapshot-Sichtbarkeit.

use super::merge::{KeyRange, MergeScan, OwnedKeyRange, Version, Visibility, MEMTABLE_BATCH};
use super::*;
use crate::memtable::is_valid_range_bounds;
use contextra_ports::gate::ReadGate;
use contextra_types::{Result, TOMBSTONE_BIT};
use std::ops::Bound;

pub(super) enum ScanMode<'a> {
    Prefix(&'a [u8]),
    Range(Bound<&'a [u8]>, Bound<&'a [u8]>),
}

/// So viele Schlüssel, dann kooperativ abgeben.
const KEYS_PER_BUDGET: usize = 128;

#[inline]
fn upper_bound_for_prefix(prefix: &[u8]) -> Option<Vec<u8>> {
    let mut ub = prefix.to_vec();
    while let Some(last) = ub.pop() {
        if last < 0xFF {
            ub.push(last + 1);
            return Some(ub);
        }
    }
    None
}

/// `false`, wenn die Tabelle laut Schlüsselbereich nichts zum Scan beitragen kann.
fn overlaps(sst: &SstableReader, start: Bound<&[u8]>, end: Bound<&[u8]>) -> bool {
    let first = sst.first_key();
    let last = sst.last_key();
    if first.is_empty() || last.is_empty() {
        return true;
    }
    let before_sst = match end {
        Bound::Included(e) => e < first.as_ref(),
        Bound::Excluded(e) => e <= first.as_ref(),
        Bound::Unbounded => false,
    };
    let after_sst = match start {
        Bound::Included(s) => s > last.as_ref(),
        Bound::Excluded(s) => s >= last.as_ref(),
        Bound::Unbounded => false,
    };
    !(before_sst || after_sst)
}

/// Ergebnis eines Scans.
pub(super) struct ScanPage {
    pub(super) entries: Vec<(Bytes, Bytes)>,
    /// `true`, wenn nach `limit` Treffern noch ein sichtbarer Schlüssel folgt.
    pub(super) has_more: bool,
}

/// Parameter eines sichtbarkeitsgefilterten Scans.
pub(super) struct ScanRequest<'a> {
    pub(super) mode: ScanMode<'a>,
    /// Exklusiver Fortsetzungsschlüssel.
    pub(super) cursor: Option<&'a [u8]>,
    /// Obergrenze der Sichtbarkeit; wird auf `last_applied_seq` gekappt (P3).
    pub(super) max_seq: u64,
    /// `None` oder `Some(0)`: ohne Begrenzung.
    pub(super) limit: Option<usize>,
    /// Prüfen, ob hinter dem Limit noch etwas folgt (Paginierung).
    pub(super) probe_more: bool,
    pub(super) context: &'static str,
}

impl LsmStorage {
    /// Evaluates detailed traversal metrics (evaluated_sstables, bloom_passes, range_passes, block_reads, found) for point lookups.
    pub async fn point_lookup_metrics(&self, key: &[u8]) -> (usize, usize, usize, usize, bool) {
        self.compaction_engine.record_read_op();
        let sstables = self.sstables.read().await;
        let mut total_eval = 0usize;
        let mut total_bloom_pass = 0usize;
        let mut total_range_pass = 0usize;
        let mut total_block_read = 0usize;
        let mut found = false;

        for sst in sstables.iter().rev() {
            total_eval += 1;
            let (b_pass, r_pass, blk_read, k_found) = sst.lookup_metrics(key).await;
            if b_pass {
                total_bloom_pass += 1;
            }
            if r_pass {
                total_range_pass += 1;
            }
            if blk_read {
                total_block_read += 1;
            }
            if k_found {
                found = true;
                break;
            }
        }

        (
            total_eval,
            total_bloom_pass,
            total_range_pass,
            total_block_read,
            found,
        )
    }

    /// Sichtbare, nicht gelöschte Einträge in Schlüsselreihenfolge (fauler k-Way-Merge).
    ///
    /// Gesammelt werden höchstens [`contextra_ports::MAX_SCAN_MERGE_ACCUMULATOR`]
    /// Treffer, danach `LimitExceeded`.
    pub(super) async fn merge_visible(&self, request: ScanRequest<'_>) -> Result<ScanPage> {
        self.compaction_engine.record_read_op();
        let limit = request.limit.filter(|l| *l > 0);
        let mut page = ScanPage {
            entries: Vec::new(),
            has_more: false,
        };
        let gate = self.erasure.gate_ref();
        let gate_active = gate.is_active();

        let prefix_end;
        let (mut start, end) = match request.mode {
            ScanMode::Prefix(prefix) => {
                if gate_active
                    && gate.check_prefix(prefix)
                        == contextra_ports::gate::RangeGate::EntirelyBlocked
                {
                    return Ok(page);
                }
                prefix_end = upper_bound_for_prefix(prefix);
                let end = prefix_end
                    .as_deref()
                    .map_or(Bound::Unbounded, Bound::Excluded);
                (Bound::Included(prefix), end)
            }
            ScanMode::Range(start, end) => (start, end),
        };
        if let Some(cursor) = request.cursor {
            let narrows = match start {
                Bound::Included(s) => cursor >= s,
                Bound::Excluded(s) => cursor > s,
                Bound::Unbounded => true,
            };
            // Der Cursor engt nur ein: ein Wert vor `start` öffnet den Bereich nicht.
            if narrows {
                start = Bound::Excluded(cursor);
            }
        }
        if !is_valid_range_bounds(start, end) {
            return Ok(page);
        }

        // Snapshot Arc handles under short read locks and release BOTH locks BEFORE any SST I/O (N-1 / DEC-35).
        let (active_memtable, immutable_memtables, sstables, vis) = {
            let state = self.state.read().await;
            let sstables = self.sstables.read().await;
            let visible = self.pipeline.visible_seq_u64();
            let vis = Visibility {
                snapshot_seq: (request.max_seq & !TOMBSTONE_BIT).min(visible),
                last_tx: visible,
            };
            (
                std::sync::Arc::clone(&state.memtable),
                state.immutable_memtables.clone(),
                sstables
                    .iter()
                    .filter(|sst| overlaps(sst, start, end))
                    .cloned()
                    .collect::<Vec<_>>(),
                vis,
            )
        };
        for sst in &sstables {
            super::ops::read::ensure_history(sst, vis.snapshot_seq)?;
        }

        let mut merge = MergeScan::new(
            KeyRange { start, end },
            vis,
            sstables,
            immutable_memtables
                .into_iter()
                .chain(std::iter::once(active_memtable)),
            limit,
        )?;
        if let Some(limit) = limit {
            page.entries.reserve(limit.min(MEMTABLE_BATCH * 4));
        }

        let mut visited = 0usize;
        while let Some(version) = merge.next_version()? {
            visited += 1;
            if visited % KEYS_PER_BUDGET == 0 {
                tokio::task::consume_budget().await;
            }
            if (version.seq & TOMBSTONE_BIT) != 0
                || (gate_active
                    && gate
                        .check_version(&version.key, contextra_types::Seq(version.seq))
                        .is_blocked())
            {
                continue;
            }
            if limit.is_some_and(|l| page.entries.len() >= l) {
                page.has_more = true;
                break;
            }
            if page.entries.len() >= contextra_ports::MAX_SCAN_MERGE_ACCUMULATOR {
                return Err(ContextraError::limit_exceeded(
                    contextra_ports::MAX_SCAN_MERGE_ACCUMULATOR,
                    format!(
                        "{}: scan result exceeds the accumulator limit — narrow the range or paginate",
                        request.context
                    ),
                ));
            }
            page.entries.push((version.key, version.value));
            if !request.probe_more && limit.is_some_and(|l| page.entries.len() >= l) {
                break;
            }
        }

        Ok(page)
    }
}

/// Anzahl besuchter Versionen zwischen zwei kooperativen Abbruchprüfungen (`B-549`).
pub const SCAN_STOP_CHECK_STRIDE: usize = 64;

/// Zeigerbasierter Scan ohne Allokation je Eintrag (`B-549`).
///
/// Besitzt die beim Start gezogenen Handles (SSTables, MemTables) und die Bereichsgrenzen;
/// kein Lock wird gehalten. `advance` liefert Schlüssel und Wert als Slices, die bis zum
/// nächsten Aufruf gültig sind. Das Löschgate wird je Zugriff live geprüft (`INV-DELETE-2`).
pub struct BorrowingScan {
    merge: MergeScan,
    range: OwnedKeyRange,
    vis: Visibility,
    ssts: Vec<std::sync::Arc<SstableReader>>,
    mems: Vec<std::sync::Arc<crate::memtable::MemTable>>,
    gate: std::sync::Arc<crate::erasure::gate::StoreGate>,
    current: Option<Version>,
    visited: usize,
}

impl LsmStorage {
    /// Öffnet einen [`BorrowingScan`] über `[start, end]`-Grenzen. Einziger `.await`: Handles ziehen.
    pub async fn open_range_cursor(
        &self,
        start: Bound<&[u8]>,
        end: Bound<&[u8]>,
        max_seq: u64,
    ) -> Result<BorrowingScan> {
        self.open_borrowing_scan(start, end, max_seq).await
    }

    /// Öffnet einen [`BorrowingScan`] über alle Schlüssel mit `prefix`. Einziger `.await`: Handles ziehen.
    pub async fn open_prefix_cursor(&self, prefix: &[u8], max_seq: u64) -> Result<BorrowingScan> {
        let end = upper_bound_for_prefix(prefix);
        self.open_borrowing_scan(
            Bound::Included(prefix),
            end.as_deref().map_or(Bound::Unbounded, Bound::Excluded),
            max_seq,
        )
        .await
    }

    /// Öffnet einen [`BorrowingScan`] über `[start, end)`-Grenzen. Einziger `.await`: Handles ziehen.
    pub(crate) async fn open_borrowing_scan(
        &self,
        start: Bound<&[u8]>,
        end: Bound<&[u8]>,
        max_seq: u64,
    ) -> Result<BorrowingScan> {
        self.compaction_engine.record_read_op();
        let (mems, ssts, vis) = {
            let state = self.state.read().await;
            let sstables = self.sstables.read().await;
            let visible = self.pipeline.visible_seq_u64();
            let vis = Visibility {
                snapshot_seq: (max_seq & !TOMBSTONE_BIT).min(visible),
                last_tx: visible,
            };
            let mut mems = state.immutable_memtables.clone();
            mems.push(std::sync::Arc::clone(&state.memtable));
            let ssts = sstables
                .iter()
                .filter(|sst| overlaps(sst, start, end))
                .cloned()
                .collect::<Vec<_>>();
            (mems, ssts, vis)
        };
        for sst in &ssts {
            super::ops::read::ensure_history(sst, vis.snapshot_seq)?;
        }
        let range = OwnedKeyRange::from_borrowed(KeyRange { start, end });
        let merge = if is_valid_range_bounds(start, end) {
            MergeScan::new(
                range.borrow(),
                vis,
                ssts.iter().cloned(),
                mems.iter().cloned(),
                None,
            )?
        } else {
            MergeScan::new(
                KeyRange {
                    start: Bound::Unbounded,
                    end: Bound::Unbounded,
                },
                vis,
                std::iter::empty(),
                std::iter::empty(),
                None,
            )?
        };
        Ok(BorrowingScan {
            merge,
            range,
            vis,
            ssts,
            mems,
            gate: std::sync::Arc::clone(self.erasure.gate_ref()),
            current: None,
            visited: 0,
        })
    }
}

impl BorrowingScan {
    /// Nächster sichtbarer, nicht gelöschter Eintrag; `None` am Ende.
    pub fn advance(&mut self) -> Result<Option<(&[u8], &[u8])>> {
        self.advance_inner(None)
    }

    /// Wie [`Self::advance`], prüft aber alle [`SCAN_STOP_CHECK_STRIDE`] besuchten Versionen
    /// `stop()` und bricht mit [`ContextraError::Timeout`] ab, sobald `true` zurückkommt.
    pub fn advance_stoppable(&mut self, stop: &dyn Fn() -> bool) -> Result<Option<(&[u8], &[u8])>> {
        self.advance_inner(Some(stop))
    }

    fn advance_inner(&mut self, stop: Option<&dyn Fn() -> bool>) -> Result<Option<(&[u8], &[u8])>> {
        loop {
            let Some(version) = self.merge.next_version()? else {
                self.current = None;
                return Ok(None);
            };
            self.visited = self.visited.wrapping_add(1);
            if let Some(check) = stop {
                if self.visited % SCAN_STOP_CHECK_STRIDE == 0 && check() {
                    return Err(ContextraError::Timeout(Box::new(
                        contextra_types::TimeoutDetail {
                            operation: "borrowing_scan".to_string(),
                            timeout_ms: 0,
                        },
                    )));
                }
            }
            if (version.seq & TOMBSTONE_BIT) != 0
                || (self.gate.is_active()
                    && self
                        .gate
                        .check_version(&version.key, contextra_types::Seq(version.seq))
                        .is_blocked())
            {
                continue;
            }
            let cur = self.current.insert(version);
            return Ok(Some((cur.key.as_ref(), cur.value.as_ref())));
        }
    }

    /// Setzt den Scan auf den ersten Schlüssel `>= target` (innerhalb des Bereichs).
    pub fn seek(&mut self, target: &[u8]) -> Result<()> {
        let start = match self.range.borrow().start {
            Bound::Included(s) if s > target => Bound::Included(s),
            Bound::Excluded(s) if s >= target => Bound::Excluded(s),
            _ => Bound::Included(target),
        };
        let end = self.range.borrow().end;
        let merge = if is_valid_range_bounds(start, end) {
            MergeScan::new(
                KeyRange { start, end },
                self.vis,
                self.ssts.iter().cloned(),
                self.mems.iter().cloned(),
                None,
            )?
        } else {
            MergeScan::new(
                KeyRange {
                    start: Bound::Unbounded,
                    end: Bound::Unbounded,
                },
                self.vis,
                std::iter::empty(),
                std::iter::empty(),
                None,
            )?
        };
        self.merge = merge;
        self.current = None;
        Ok(())
    }
}

/// Testzugang zu [`BorrowingScan`] (`B-549`); nur mit `test-hooks`.
#[cfg(feature = "test-hooks")]
pub struct BorrowingScanProbe(BorrowingScan);

#[cfg(feature = "test-hooks")]
impl BorrowingScanProbe {
    /// Nächster Eintrag; liefert nur die Längen, damit nichts kopiert wird.
    pub fn advance_lens(&mut self) -> Result<Option<(usize, usize)>> {
        Ok(self.0.advance()?.map(|(k, v)| (k.len(), v.len())))
    }

    /// Setzt auf den ersten Schlüssel `>= target`.
    pub fn seek(&mut self, target: &[u8]) -> Result<()> {
        self.0.seek(target)
    }

    /// Aktueller Schlüssel (nach `advance_lens`) als Kopie.
    pub fn current_key(&self) -> Option<Vec<u8>> {
        self.0.current.as_ref().map(|v| v.key.to_vec())
    }
}

#[cfg(feature = "test-hooks")]
impl LsmStorage {
    /// Öffnet einen Probe-Scan über alle Schlüssel mit `prefix`.
    pub async fn borrowing_scan_probe(&self, prefix: &[u8]) -> Result<BorrowingScanProbe> {
        let end = upper_bound_for_prefix(prefix);
        let scan = self
            .open_borrowing_scan(
                Bound::Included(prefix),
                end.as_deref().map_or(Bound::Unbounded, Bound::Excluded),
                u64::MAX,
            )
            .await?;
        Ok(BorrowingScanProbe(scan))
    }
}
