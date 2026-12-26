//! ReadGate-Implementierung (`StoreGate`, `GateSnapshot`, `KeyIndex`, `DocIndex`) (§6).
//!
//! Synchron, I/O-frei und allokationsfrei auf dem `Open`-Fast-Path.
//!
//! Invarianten: Ein Auftrag trifft nur Versionen bis zu seiner `gated_seq` (`up_to`). Erst
//! `GatePhase::Erased` (Bereinigung begonnen) erlaubt das Verwerfen von Daten. Die Epoche
//! steigt monoton; der Fail-Closed-Modus wird in diesem Modul nur gesetzt, nie aufgehoben.

use crate::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use crate::sync::RwLock;
use ahash::{AHashMap, RandomState};
use contextra_ports::erasure::{DocScope, KeyPattern, KeyScope, Verdict};
use contextra_ports::gate::{DiscardRule, GateDecision, RangeGate, ReadGate};

/// Rangprüfung der Gate-Sperre; unter Loom gibt es das Sperrenregister nicht.
macro_rules! ranked_snap {
    ($acquire:expr) => {{
        #[cfg(not(contextra_loom))]
        let guard =
            crate::lsm::lock_order::ranked(crate::lsm::lock_order::RANK_ERASURE_GATE, || $acquire);
        #[cfg(contextra_loom)]
        let guard = $acquire;
        guard
    }};
}
use contextra_types::{DocId, ErasureId, Seq, TenantId};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
#[cfg(not(contextra_loom))]
use std::sync::OnceLock;

const GATE_HASH_SEED_0: u64 = 0x517c_c1b7_2722_0a95;
const GATE_HASH_SEED_1: u64 = 0x9e37_79b9_7f4a_7c15;
const GATE_HASH_SEED_2: u64 = 0x243f_6a88_85a3_08d3;
const GATE_HASH_SEED_3: u64 = 0x1319_8a2e_0370_7344;

const MAX_PREFIX_LENGTHS: usize = 64;

#[inline]
fn fixed_hasher() -> RandomState {
    RandomState::with_seeds(
        GATE_HASH_SEED_0,
        GATE_HASH_SEED_1,
        GATE_HASH_SEED_2,
        GATE_HASH_SEED_3,
    )
}

/// Phase eines aktiven Gate-Eintrags (§6.1).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum GatePhase {
    Restricted,
    Erased,
}

/// Unveränderlicher Gate-Zustand je aktivem Löschauftrag.
#[derive(Clone, Debug)]
pub(crate) struct JobGate {
    pub id: ErasureId,
    pub scope: Arc<KeyScope>,
    pub docs: Vec<DocScope>,
    pub up_to: Seq,
    pub phase: GatePhase,
    pub reinsert_after_sealed: bool,
    pub sealed: bool,
}

/// Kompakte Menge von Job-Indizes innerhalb eines `GateSnapshot`.
#[derive(Clone, Default, Debug)]
struct SmallJobSet {
    indices: Vec<usize>,
}

impl SmallJobSet {
    fn insert(&mut self, idx: usize) {
        if !self.indices.contains(&idx) {
            self.indices.push(idx);
        }
    }
}

/// Wie [`KeyScope::contains`], aber `O(log Regeln + Präfixregeln)` statt linear.
///
/// Ein Auftrag über viele Dokumente trägt tausende `Exact`-Regeln; linear je Schlüssel
/// wäre der Purge quadratisch. Nutzt die kanonische Ordnung der Regeln: erst alle
/// Präfixe, dann alle `Exact` nach Bytes. Ein `Exact`-Treffer hat immer Vorrang.
///
/// Der Vektor eines Datensatzes gehört immer zu dessen Löschauftrag (`B-545`): Ein Auftrag
/// nennt nur den Datensatz, und bliebe der Vektor liegen, fände ihn danach niemand mehr.
/// Ebenso die Quellenzeile des Katalogs zu ihrem Manifest (`B-585`).
pub(crate) fn scope_contains(scope: &KeyScope, key: &[u8]) -> bool {
    rules_contain(scope, key)
        || crate::record::owner_key(key).is_some_and(|owner| rules_contain(scope, &owner))
}

/// Wie [`KeyScope::could_overlap_range`], erfasst aber auch die Vektoren der Datensätze: Eine
/// SSTable kann nur Vektoren tragen, deren Datensätze in einer anderen liegen.
pub(crate) fn scope_overlaps_range(scope: &KeyScope, min: &[u8], max: &[u8]) -> bool {
    if scope.could_overlap_range(min, max) {
        return true;
    }
    min <= max
        && scope.rules().iter().any(|(pattern, verdict)| {
            *verdict == Verdict::In
                && crate::record::vector_sibling_pattern(pattern.bytes()).is_some_and(|p| {
                    let p = p.as_slice();
                    match pattern {
                        KeyPattern::Exact(_) => min <= p && p <= max,
                        KeyPattern::Prefix(_) => p <= max && (min < p || min.starts_with(p)),
                    }
                })
        })
}

/// Ob `sst` Schlüssel aus `scope` tragen kann, samt Vektoren und Katalogzeilen
/// (`0x02` Collection, `0x03` Quelle, `0x06` Retired; `B-585`, `AP6`).
/// Falsch-positiv erlaubt, falsch-negativ nie; ein Lesefehler zählt als Treffer.
#[cfg(not(contextra_loom))]
pub(crate) fn scope_touches_sstable(scope: &KeyScope, sst: &crate::sstable::SstableReader) -> bool {
    let (first, last) = (sst.first_key().as_ref(), sst.last_key().as_ref());
    if first.is_empty() && last.is_empty() {
        return true;
    }
    let in_data = match sst.first_data_key() {
        Ok(Some(first)) => scope_overlaps_range(scope, first, last),
        Ok(None) => false,
        Err(_) => true,
    };
    in_data
        || (crate::catalog_key::is_reserved(first)
            && scope.rules().iter().any(|(pattern, verdict)| {
                *verdict == Verdict::In
                    && crate::catalog_key::catalog_sibling_prefixes(pattern)
                        .into_iter()
                        .any(|p| sst.holds_prefix(&p).unwrap_or(true))
            }))
}

fn rules_contain(scope: &KeyScope, key: &[u8]) -> bool {
    let rules = scope.rules();
    let split = rules.partition_point(|(p, _)| matches!(p, KeyPattern::Prefix(_)));
    let (prefixes, exact) = rules.split_at_checked(split).unwrap_or((rules, &[]));
    let at = exact.partition_point(|(p, _)| p.bytes() < key);
    if let Some((pattern, verdict)) = exact.get(at) {
        if pattern.bytes() == key {
            return *verdict == Verdict::In;
        }
    }
    let mut best: Option<(usize, Verdict)> = None;
    for (pattern, verdict) in prefixes {
        let len = pattern.bytes().len();
        if pattern.matches(key) && best.is_none_or(|(l, _)| len > l) {
            best = Some((len, *verdict));
        }
    }
    matches!(best, Some((_, Verdict::In)))
}

/// O(Präfixlängen)-Schlüsselindex für `KeyScope` (§6.1.1).
#[derive(Clone, Debug)]
pub(crate) struct KeyIndex {
    exact: AHashMap<Box<[u8]>, SmallJobSet, RandomState>,
    by_len: BTreeMap<usize, AHashMap<Box<[u8]>, SmallJobSet, RandomState>>,
    fallback_linear: bool,
}

impl Default for KeyIndex {
    fn default() -> Self {
        Self {
            exact: AHashMap::with_hasher(fixed_hasher()),
            by_len: BTreeMap::new(),
            fallback_linear: false,
        }
    }
}

impl KeyIndex {
    fn build(jobs: &[Arc<JobGate>]) -> Self {
        let mut idx = Self::default();
        for (job_idx, job) in jobs.iter().enumerate() {
            for (pat, verdict) in job.scope.rules() {
                if *verdict != Verdict::In {
                    continue;
                }
                match pat {
                    KeyPattern::Exact(b) => {
                        idx.exact
                            .entry(b.clone().into_boxed_slice())
                            .or_default()
                            .insert(job_idx);
                    }
                    KeyPattern::Prefix(p) => {
                        let map = idx
                            .by_len
                            .entry(p.len())
                            .or_insert_with(|| AHashMap::with_hasher(fixed_hasher()));
                        map.entry(p.clone().into_boxed_slice())
                            .or_default()
                            .insert(job_idx);
                    }
                }
            }
        }
        if idx.by_len.len() > MAX_PREFIX_LENGTHS {
            idx.fallback_linear = true;
        }
        idx
    }

    fn matching_jobs<'a>(&self, jobs: &'a [Arc<JobGate>], raw_key: &[u8]) -> Vec<&'a Arc<JobGate>> {
        if jobs.is_empty() {
            return Vec::new();
        }
        if self.fallback_linear {
            return jobs
                .iter()
                .filter(|j| scope_contains(&j.scope, raw_key))
                .collect();
        }

        let mut candidate_indices: Vec<usize> = Vec::new();
        self.collect_candidates(raw_key, &mut candidate_indices);
        if let Some(owner) = crate::record::owner_key(raw_key) {
            self.collect_candidates(&owner, &mut candidate_indices);
        }

        let mut matched = Vec::with_capacity(candidate_indices.len());
        for i in candidate_indices {
            if let Some(job) = jobs.get(i) {
                if scope_contains(&job.scope, raw_key) {
                    matched.push(job);
                }
            }
        }
        matched
    }

    fn collect_candidates(&self, key: &[u8], out: &mut Vec<usize>) {
        let prefix_hits = self
            .by_len
            .iter()
            .take_while(|(len, _)| **len <= key.len())
            .filter_map(|(len, map)| map.get(key.get(..*len)?));
        for set in self.exact.get(key).into_iter().chain(prefix_hits) {
            for &i in &set.indices {
                if !out.contains(&i) {
                    out.push(i);
                }
            }
        }
    }
}

#[derive(Clone, Debug)]
enum DocEntry {
    All(GatePhase),
    Set(BTreeMap<DocId, GatePhase>),
}

/// Dokument-Index für sekundäre Indizes (§6.1.2).
#[derive(Clone, Default, Debug)]
pub(crate) struct DocIndex {
    tenants: BTreeMap<TenantId, GatePhase>,
    collections: BTreeMap<(TenantId, Box<str>), DocEntry>,
}

impl DocIndex {
    fn merge_phase(existing: GatePhase, new: GatePhase) -> GatePhase {
        match (existing, new) {
            (GatePhase::Erased, _) | (_, GatePhase::Erased) => GatePhase::Erased,
            _ => GatePhase::Restricted,
        }
    }

    fn build(jobs: &[Arc<JobGate>]) -> Self {
        let mut idx = Self::default();
        for job in jobs {
            if job.sealed && job.reinsert_after_sealed {
                continue;
            }
            for ds in &job.docs {
                match ds {
                    DocScope::Tenant { tenant } => {
                        idx.tenants
                            .entry(*tenant)
                            .and_modify(|p| *p = Self::merge_phase(*p, job.phase))
                            .or_insert(job.phase);
                    }
                    DocScope::Collection { tenant, collection } => {
                        let key = (*tenant, collection.as_str().into());
                        idx.collections
                            .entry(key)
                            .and_modify(|e| {
                                let merged = match e {
                                    DocEntry::All(p) => Self::merge_phase(*p, job.phase),
                                    DocEntry::Set(_) => job.phase,
                                };
                                *e = DocEntry::All(merged);
                            })
                            .or_insert(DocEntry::All(job.phase));
                    }
                    DocScope::Set {
                        tenant,
                        collection,
                        docs,
                    } => {
                        let key = (*tenant, collection.as_str().into());
                        let entry = idx
                            .collections
                            .entry(key)
                            .or_insert_with(|| DocEntry::Set(BTreeMap::new()));
                        match entry {
                            DocEntry::All(p) => {
                                *p = Self::merge_phase(*p, job.phase);
                            }
                            DocEntry::Set(map) => {
                                for doc_id in docs {
                                    map.entry(*doc_id)
                                        .and_modify(|p| *p = Self::merge_phase(*p, job.phase))
                                        .or_insert(job.phase);
                                }
                            }
                        }
                    }
                }
            }
        }
        idx
    }

    fn check_doc(&self, tenant: TenantId, collection: &str, doc: DocId) -> GateDecision {
        if let Some(p) = self.tenants.get(&tenant) {
            return match p {
                GatePhase::Restricted => GateDecision::Restricted,
                GatePhase::Erased => GateDecision::Erased,
            };
        }
        // BTreeMap lookup über temporären Allokations-Key vermeiden oder Box<str> bilden.
        let key: (TenantId, Box<str>) = (tenant, collection.into());
        match self.collections.get(&key) {
            Some(DocEntry::All(p)) => match p {
                GatePhase::Restricted => GateDecision::Restricted,
                GatePhase::Erased => GateDecision::Erased,
            },
            Some(DocEntry::Set(set)) => match set.get(&doc) {
                Some(GatePhase::Restricted) => GateDecision::Restricted,
                Some(GatePhase::Erased) => GateDecision::Erased,
                None => GateDecision::Open,
            },
            None => GateDecision::Open,
        }
    }
}

/// Unveränderlicher Copy-on-Write-Snapshot des Gates (§6.1).
#[derive(Clone, Default, Debug)]
pub(crate) struct GateSnapshot {
    pub epoch: u64,
    pub jobs: Vec<Arc<JobGate>>,
    pub key_index: KeyIndex,
    pub docs: DocIndex,
    /// PII-freie Dokument-Hashes (`document_id_32`) von `Restricted`-Legal-Holds (`AP4`).
    pub restricted_doc_hashes: BTreeSet<[u8; 32]>,
    #[cfg(not(contextra_loom))]
    store_id: Arc<OnceLock<[u8; 16]>>,
}

impl GateSnapshot {
    pub fn from_jobs(epoch: u64, mut jobs: Vec<Arc<JobGate>>) -> Self {
        jobs.sort_by(|a, b| a.id.0.cmp(&b.id.0));
        let key_index = KeyIndex::build(&jobs);
        let docs = DocIndex::build(&jobs);
        Self {
            epoch,
            jobs,
            key_index,
            docs,
            restricted_doc_hashes: BTreeSet::new(),
            #[cfg(not(contextra_loom))]
            store_id: Arc::new(OnceLock::new()),
        }
    }

    #[cfg(not(contextra_loom))]
    pub fn from_jobs_and_restricted(
        epoch: u64,
        jobs: Vec<Arc<JobGate>>,
        restricted_doc_hashes: BTreeSet<[u8; 32]>,
    ) -> Self {
        let mut snap = Self::from_jobs(epoch, jobs);
        snap.restricted_doc_hashes = restricted_doc_hashes;
        snap
    }

    pub fn with_upserted_job(&self, new_epoch: u64, job: JobGate) -> Self {
        let mut jobs: Vec<Arc<JobGate>> = self
            .jobs
            .iter()
            .filter(|j| j.id != job.id)
            .cloned()
            .collect();
        jobs.push(Arc::new(job));
        let mut snap = Self::from_jobs(new_epoch, jobs);
        snap.restricted_doc_hashes = self.restricted_doc_hashes.clone();
        #[cfg(not(contextra_loom))]
        {
            snap.store_id = Arc::clone(&self.store_id);
        }
        snap
    }

    pub fn without_job(&self, new_epoch: u64, id: ErasureId) -> Self {
        let jobs: Vec<Arc<JobGate>> = self.jobs.iter().filter(|j| j.id != id).cloned().collect();
        let mut snap = Self::from_jobs(new_epoch, jobs);
        snap.restricted_doc_hashes = self.restricted_doc_hashes.clone();
        #[cfg(not(contextra_loom))]
        {
            snap.store_id = Arc::clone(&self.store_id);
        }
        snap
    }

    #[cfg(not(contextra_loom))]
    pub fn with_restricted_doc_hash(&self, new_epoch: u64, doc_key_hash: [u8; 32]) -> Self {
        let mut snap = self.clone();
        snap.epoch = new_epoch;
        snap.restricted_doc_hashes.insert(doc_key_hash);
        snap
    }

    #[cfg(not(contextra_loom))]
    pub fn with_upserted_job_clearing_unheld(
        &self,
        new_epoch: u64,
        job: JobGate,
        clear_hashes: &[[u8; 32]],
        drop_job_ids: &[ErasureId],
    ) -> Self {
        let mut jobs: Vec<Arc<JobGate>> = self
            .jobs
            .iter()
            .filter(|j| j.id != job.id && !drop_job_ids.contains(&j.id))
            .cloned()
            .collect();
        jobs.push(Arc::new(job));
        let mut snap = Self::from_jobs(new_epoch, jobs);
        snap.restricted_doc_hashes = self.restricted_doc_hashes.clone();
        for hash in clear_hashes {
            snap.restricted_doc_hashes.remove(hash);
        }
        snap.store_id = Arc::clone(&self.store_id);
        snap
    }

    pub fn matches_restricted_doc_hash(&self, raw_key: &[u8]) -> bool {
        if self.restricted_doc_hashes.is_empty() {
            return false;
        }
        if raw_key.len() == 32 {
            if let Some(arr) = raw_key.first_chunk::<32>() {
                if self.restricted_doc_hashes.contains(arr) {
                    return true;
                }
            }
        }
        #[cfg(not(contextra_loom))]
        if let Some(store_id) = self.store_id.get() {
            if let Some((tenant, col, doc_key)) = crate::record::decode_manifest_key(raw_key) {
                let hash = crate::erasure::holds::document_id_32(
                    store_id,
                    tenant.as_u64(),
                    col.as_u32(),
                    doc_key.as_bytes(),
                );
                if self.restricted_doc_hashes.contains(&hash) {
                    return true;
                }
            }
        }
        false
    }

    pub fn check_version(&self, raw_key: &[u8], version_seq: Seq) -> GateDecision {
        let matches = self.key_index.matching_jobs(&self.jobs, raw_key);
        let mut decision = GateDecision::Open;
        for job in matches {
            let job_dec = match job.phase {
                GatePhase::Restricted => GateDecision::Restricted,
                GatePhase::Erased => {
                    if version_seq <= job.up_to {
                        GateDecision::Erased
                    } else if job.sealed && job.reinsert_after_sealed {
                        GateDecision::Open
                    } else {
                        GateDecision::Erased
                    }
                }
            };
            match (decision, job_dec) {
                (_, GateDecision::Erased) => decision = GateDecision::Erased,
                (GateDecision::Open, GateDecision::Restricted) => {
                    decision = GateDecision::Restricted;
                }
                _ => {}
            }
        }
        if decision == GateDecision::Open && self.matches_restricted_doc_hash(raw_key) {
            return GateDecision::Restricted;
        }
        decision
    }

    /// Ob ein Auftrag im Purge (`Erased`) einen Schlüssel aus `[min, max]` mit Version
    /// `version_seq` verwerfen könnte. Konservativ: falsch-positiv erlaubt, falsch-negativ nie.
    pub fn may_drop_in_range(&self, min: &[u8], max: &[u8], version_seq: Seq) -> bool {
        self.jobs.iter().any(|j| {
            j.phase == GatePhase::Erased
                && version_seq <= j.up_to
                && scope_overlaps_range(&j.scope, min, max)
        })
    }

    pub fn discard_rule(&self, raw_key: &[u8], version_seq: Seq) -> DiscardRule {
        if self.matches_restricted_doc_hash(raw_key) {
            return DiscardRule::Keep;
        }
        let matches = self.key_index.matching_jobs(&self.jobs, raw_key);
        if matches.is_empty() {
            return DiscardRule::Keep;
        }
        let mut any_may_drop = false;
        for job in matches {
            match job.phase {
                GatePhase::Restricted => {
                    // Solange mindestens ein Auftrag noch nicht im Purge ist, nicht verwerfen.
                    return DiscardRule::Keep;
                }
                GatePhase::Erased => {
                    if version_seq <= job.up_to {
                        any_may_drop = true;
                    }
                }
            }
        }
        if any_may_drop {
            DiscardRule::MayDrop
        } else {
            DiscardRule::Keep
        }
    }
}

/// Zentrales ReadGate des Stores (§6).
pub(crate) struct StoreGate {
    active: AtomicBool,
    epoch: AtomicU64,
    snap: RwLock<Arc<GateSnapshot>>,
    fail_closed: AtomicBool,
    #[cfg(not(contextra_loom))]
    store_id: Arc<OnceLock<[u8; 16]>>,
}

impl StoreGate {
    pub fn new() -> Self {
        #[cfg(not(contextra_loom))]
        let store_id = Arc::new(OnceLock::new());
        #[cfg(not(contextra_loom))]
        let init_snap = GateSnapshot {
            store_id: Arc::clone(&store_id),
            ..GateSnapshot::default()
        };
        #[cfg(contextra_loom)]
        let init_snap = GateSnapshot::default();
        Self {
            active: AtomicBool::new(false),
            epoch: AtomicU64::new(0),
            snap: RwLock::new(Arc::new(init_snap)),
            fail_closed: AtomicBool::new(false),
            #[cfg(not(contextra_loom))]
            store_id,
        }
    }

    /// Hinterlegt die Store-Kennung für die PII-freie Zuordnung von Manifestschlüsseln zu
    /// `restricted_doc_hashes` nach einem Neustart (`AP4`).
    #[cfg(not(contextra_loom))]
    pub fn set_store_id(&self, id: [u8; 16]) {
        if self.store_id.set(id).is_err() {
            tracing::debug!("StoreGate store_id war bereits gesetzt");
        }
    }

    /// Aktiviert den Fail-Closed-Modus bei korruptem Journal (I-7, §5.4).
    ///
    /// Haelt denselben Lock wie [`Self::install_snapshot`]: Ohne ihn kann eine Installation
    /// `fail_closed` noch als `false` lesen und danach `active = false` schreiben, waehrend
    /// der Fail-Closed-Modus bereits gesetzt ist. Leser pruefen `is_active()` als Schnellpfad
    /// und wuerden dann die Gate-Filterung ueberspringen (Loom-Modell `loom_gate_fail_closed_*`).
    pub fn set_fail_closed(&self) {
        let _guard = ranked_snap!(self.snap.write());
        self.fail_closed.store(true, Ordering::Release);
        self.epoch.fetch_add(1, Ordering::Release);
        self.active.store(true, Ordering::Release);
    }

    pub fn is_fail_closed(&self) -> bool {
        self.fail_closed.load(Ordering::Acquire)
    }

    pub fn snapshot(&self) -> Arc<GateSnapshot> {
        let guard = ranked_snap!(self.snap.read());
        Arc::clone(&guard)
    }

    /// Atomarer Snapshot-Tausch unter Rang 960. Liefert die neue Epoche zurück.
    pub fn install_snapshot(
        &self,
        mut build: impl FnMut(&GateSnapshot, u64) -> GateSnapshot,
    ) -> u64 {
        let mut guard = ranked_snap!(self.snap.write());
        // Epoche monoton halten: `set_fail_closed` erhoeht den Atomic-Zaehler ohne Snapshot-Tausch.
        let next_epoch = guard
            .epoch
            .max(self.epoch.load(Ordering::Acquire))
            .saturating_add(1);
        #[allow(unused_mut)]
        let mut built = build(&guard, next_epoch);
        #[cfg(not(contextra_loom))]
        {
            built.store_id = Arc::clone(&self.store_id);
        }
        let new_snap = Arc::new(built);
        let has_jobs = !new_snap.jobs.is_empty()
            || !new_snap.restricted_doc_hashes.is_empty()
            || self.fail_closed.load(Ordering::Acquire);
        *guard = new_snap;
        self.epoch.store(next_epoch, Ordering::Release);
        self.active.store(has_jobs, Ordering::Release);
        next_epoch
    }
}

impl ReadGate for StoreGate {
    #[inline]
    fn is_active(&self) -> bool {
        // Acquire verhindert veraltete Sicht nach Rückkehr von publish_gate (I-5, K-28).
        self.active.load(Ordering::Acquire)
    }

    #[inline]
    fn epoch(&self) -> u64 {
        self.epoch.load(Ordering::Acquire)
    }

    fn check(&self, raw_key: &[u8]) -> GateDecision {
        if self.fail_closed.load(Ordering::Acquire) {
            return GateDecision::Restricted;
        }
        if !self.is_active() {
            return GateDecision::Open;
        }
        let snap = self.snapshot();
        let matches = snap.key_index.matching_jobs(&snap.jobs, raw_key);
        let mut decision = GateDecision::Open;
        for job in matches {
            if job.sealed && job.reinsert_after_sealed {
                continue;
            }
            match job.phase {
                GatePhase::Erased => return GateDecision::Erased,
                GatePhase::Restricted => decision = GateDecision::Restricted,
            }
        }
        if decision == GateDecision::Open && snap.matches_restricted_doc_hash(raw_key) {
            return GateDecision::Restricted;
        }
        decision
    }

    fn check_version(&self, raw_key: &[u8], version_seq: Seq) -> GateDecision {
        if self.fail_closed.load(Ordering::Acquire) {
            return GateDecision::Restricted;
        }
        if !self.is_active() {
            return GateDecision::Open;
        }
        let snap = self.snapshot();
        snap.check_version(raw_key, version_seq)
    }

    fn check_prefix(&self, prefix: &[u8]) -> RangeGate {
        if self.fail_closed.load(Ordering::Acquire) {
            return RangeGate::Partial;
        }
        if !self.is_active() {
            return RangeGate::EntirelyOpen;
        }
        let snap = self.snapshot();
        let owner = crate::record::owner_record_prefix(prefix);
        let mut any_overlap = !snap.restricted_doc_hashes.is_empty();

        for job in &snap.jobs {
            if job.sealed && job.reinsert_after_sealed {
                // Für bereits versiegelte Aufträge mit Reinsert können neuere Versionen existieren -> Partial prüfen.
                any_overlap = true;
                continue;
            }
            let mut job_entirely_blocks = false;
            let mut job_has_out_under_prefix = false;

            for (pat, verdict) in job.scope.rules() {
                let pb = pat.bytes();
                let under = |p: &[u8]| p.starts_with(pb);
                let overlaps = pb.starts_with(prefix)
                    || under(prefix)
                    || owner
                        .as_deref()
                        .is_some_and(|o| pb.starts_with(o) || under(o));
                if overlaps {
                    any_overlap = true;
                }
                match verdict {
                    Verdict::In => {
                        if matches!(pat, KeyPattern::Prefix(_))
                            && (under(prefix) || owner.as_deref().is_some_and(under))
                        {
                            job_entirely_blocks = true;
                        }
                    }
                    Verdict::Out => {
                        if overlaps {
                            job_has_out_under_prefix = true;
                        }
                    }
                }
            }

            if job_entirely_blocks && !job_has_out_under_prefix {
                return RangeGate::EntirelyBlocked;
            }
        }

        if any_overlap {
            RangeGate::Partial
        } else {
            RangeGate::EntirelyOpen
        }
    }

    fn discard_rule(&self, raw_key: &[u8], version_seq: Seq) -> DiscardRule {
        if self.fail_closed.load(Ordering::Acquire) {
            return DiscardRule::Keep;
        }
        if !self.is_active() {
            return DiscardRule::Keep;
        }
        let snap = self.snapshot();
        snap.discard_rule(raw_key, version_seq)
    }

    fn check_doc(&self, tenant: TenantId, collection: &str, doc: DocId) -> GateDecision {
        if self.fail_closed.load(Ordering::Acquire) {
            return GateDecision::Restricted;
        }
        if !self.is_active() {
            return GateDecision::Open;
        }
        let snap = self.snapshot();
        snap.docs.check_doc(tenant, collection, doc)
    }

    fn gated_seq(&self, raw_key: &[u8]) -> Option<Seq> {
        if self.fail_closed.load(Ordering::Acquire) || !self.is_active() {
            return None;
        }
        let snap = self.snapshot();
        let matches = snap.key_index.matching_jobs(&snap.jobs, raw_key);
        matches
            .into_iter()
            .filter(|j| !(j.sealed && j.reinsert_after_sealed))
            .map(|j| j.up_to)
            .min()
    }
}

// Nicht im Loom-Build: dort fehlt `tenant_codec` (gate.rs ist dann nur `gate_model`).
#[cfg(test)]
#[cfg(not(contextra_loom))]
mod tests {
    use super::*;
    use crate::tenant_codec::TenantKeyCodec;
    use proptest::prelude::*;

    fn make_job(
        id_byte: u8,
        rules: Vec<(KeyPattern, Verdict)>,
        up_to: u64,
        phase: GatePhase,
    ) -> JobGate {
        JobGate {
            id: ErasureId([id_byte; 16]),
            scope: Arc::new(KeyScope::new(rules).unwrap()),
            docs: Vec::new(),
            up_to: Seq(up_to),
            phase,
            reinsert_after_sealed: false,
            sealed: false,
        }
    }

    /// TST-STORE-GATE-5: is_active() ohne Gates -> Open, Epoche streng monoton.
    #[test]
    fn test_gate_5_empty_and_monotonic_epoch() {
        let gate = StoreGate::new();
        assert!(!gate.is_active());
        assert_eq!(gate.epoch(), 0);
        assert_eq!(gate.check(b"t:1:doc"), GateDecision::Open);
        assert_eq!(gate.check_prefix(b"t:1:"), RangeGate::EntirelyOpen);

        let e1 = gate.install_snapshot(|s, ep| {
            s.with_upserted_job(
                ep,
                make_job(
                    1,
                    vec![(KeyPattern::Prefix(b"t:1:".to_vec()), Verdict::In)],
                    10,
                    GatePhase::Restricted,
                ),
            )
        });
        assert_eq!(e1, 1);
        assert!(gate.is_active());
        assert_eq!(gate.epoch(), 1);
        assert_eq!(gate.check(b"t:1:doc"), GateDecision::Restricted);
        assert_eq!(gate.discard_rule(b"t:1:doc", Seq(5)), DiscardRule::Keep);

        let e2 = gate.install_snapshot(|s, ep| s.without_job(ep, ErasureId([1; 16])));
        assert_eq!(e2, 2);
        assert!(!gate.is_active());
        assert_eq!(gate.check(b"t:1:doc"), GateDecision::Open);
    }

    /// TST-STORE-GATE-2: up_to-Semantik nach Sealed + AllowAfterSealed.
    #[test]
    fn test_gate_2_reinsert_after_sealed_up_to() {
        let gate = StoreGate::new();
        gate.install_snapshot(|s, ep| {
            s.with_upserted_job(
                ep,
                JobGate {
                    id: ErasureId([2; 16]),
                    scope: Arc::new(
                        KeyScope::new(vec![(KeyPattern::Prefix(b"t:2:".to_vec()), Verdict::In)])
                            .unwrap(),
                    ),
                    docs: Vec::new(),
                    up_to: Seq(100),
                    phase: GatePhase::Erased,
                    reinsert_after_sealed: true,
                    sealed: true,
                },
            )
        });

        assert_eq!(gate.check(b"t:2:a"), GateDecision::Open);
        assert_eq!(gate.check_version(b"t:2:a", Seq(100)), GateDecision::Erased);
        assert_eq!(gate.check_version(b"t:2:a", Seq(101)), GateDecision::Open);
        assert_eq!(gate.discard_rule(b"t:2:a", Seq(100)), DiscardRule::MayDrop);
        assert_eq!(gate.discard_rule(b"t:2:a", Seq(101)), DiscardRule::Keep);
    }

    /// TST-STORE-GATE-3: Fail-Closed-Modus.
    #[test]
    fn test_gate_3_fail_closed() {
        let gate = StoreGate::new();
        gate.set_fail_closed();
        assert!(gate.is_active());
        assert_eq!(gate.check(b"anything"), GateDecision::Restricted);
        assert_eq!(
            gate.check_version(b"anything", Seq(1)),
            GateDecision::Restricted
        );
        assert_eq!(gate.discard_rule(b"anything", Seq(1)), DiscardRule::Keep);
        assert_eq!(
            gate.check_doc(TenantId::try_new(1).unwrap(), "default", DocId(1)),
            GateDecision::Restricted
        );
    }

    /// TST-STORE-GATE-4: > 64 Präfixlängen -> linearer Rückfall liefert identische Ergebnisse.
    #[test]
    fn test_gate_4_over_64_prefix_lengths_fallback() {
        let gate = StoreGate::new();
        let mut rules = Vec::new();
        for len in 1..=70 {
            let p = vec![b'a'; len];
            rules.push((KeyPattern::Prefix(p), Verdict::In));
        }
        gate.install_snapshot(|s, ep| {
            s.with_upserted_job(ep, make_job(3, rules.clone(), 50, GatePhase::Erased))
        });
        assert!(gate.snapshot().key_index.fallback_linear);
        assert_eq!(gate.check(b"aaa"), GateDecision::Erased);
        assert_eq!(gate.check(b"bbb"), GateDecision::Open);
    }

    /// TST-STORE-ISO-1: Mandantenpräfix t:7: berührt t:70: nicht.
    #[test]
    fn test_iso_1_tenant_prefix_trap() {
        let gate = StoreGate::new();
        let t7 = TenantKeyCodec::new(TenantId::try_new(7).unwrap());
        let t70 = TenantKeyCodec::new(TenantId::try_new(70).unwrap());
        assert_eq!(t7.scan_prefix(), b"t:7:");
        assert_eq!(t70.scan_prefix(), b"t:70:");

        gate.install_snapshot(|s, ep| {
            s.with_upserted_job(
                ep,
                make_job(
                    7,
                    vec![(KeyPattern::Prefix(t7.scan_prefix().to_vec()), Verdict::In)],
                    99,
                    GatePhase::Erased,
                ),
            )
        });
        assert_eq!(gate.check(b"t:7:k1"), GateDecision::Erased);
        assert_eq!(gate.check(b"t:70:k1"), GateDecision::Open);
    }

    /// `B-545`: Ein Auftrag, der nur Datensätze nennt, sperrt und verwirft deren Vektoren,
    /// auch in Tabellen, die ausschließlich Vektoren tragen.
    #[test]
    fn record_scope_covers_the_vector_of_the_same_slot() {
        use crate::record::{record_key, record_prefix, vector_key};
        use contextra_types::{CatalogColId, ChunkSlot, GenerationId};
        let (t, c) = (TenantId::try_new(1).unwrap(), CatalogColId(2));
        let (g, other_gen) = (GenerationId(3), GenerationId(4));
        let v = |gen, slot| vector_key(t, c, gen, ChunkSlot(slot));
        let prefix = record_prefix(t, c, g).to_vec();
        let vector_prefix = b"t:1:c:2:g:3:v:".as_slice();
        for (pattern, neighbor_hit) in [
            (
                KeyPattern::Exact(record_key(t, c, g, ChunkSlot(5)).to_vec()),
                false,
            ),
            (KeyPattern::Prefix(prefix), true),
        ] {
            let gate = StoreGate::new();
            let job = make_job(1, vec![(pattern, Verdict::In)], 10, GatePhase::Erased);
            let scope = Arc::clone(&job.scope);
            gate.install_snapshot(|s, ep| s.with_upserted_job(ep, job.clone()));

            assert_eq!(gate.check(&v(g, 5)), GateDecision::Erased);
            assert_eq!(gate.discard_rule(&v(g, 5), Seq(9)), DiscardRule::MayDrop);
            assert!(scope_contains(&scope, &v(g, 5)));
            assert_eq!(scope_contains(&scope, &v(g, 6)), neighbor_hit);
            assert!(!scope_contains(&scope, &v(other_gen, 5)));
            assert!(scope_overlaps_range(&scope, &v(g, 4), &v(g, 6)));
            assert!(!scope_overlaps_range(
                &scope,
                &v(other_gen, 4),
                &v(other_gen, 6)
            ));
            assert_ne!(gate.check_prefix(vector_prefix), RangeGate::EntirelyOpen);
            assert_eq!(
                gate.check_prefix(b"t:1:c:2:g:4:v:"),
                RangeGate::EntirelyOpen
            );
        }
    }

    /// `AP6`: Ein Collection- oder Mandanten-Löschauftrag erfasst auch die Katalogzeilen
    /// `0x02` (Collection samt Klartextname), `0x03` (Quelle) und `0x06` (Retired), ohne
    /// benachbarte Collections oder Mandanten zu treffen.
    #[test]
    fn collection_and_tenant_scope_cover_catalog_rows_0x02_0x03_0x06() {
        use crate::catalog_key::{catalog_sibling_prefixes, CatalogKey};
        use contextra_types::{CatalogColId, ChunkSlot, DocKey, GenerationId};

        let t1 = TenantId::try_new(1).unwrap();
        let t2 = TenantId::try_new(2).unwrap();
        let c1 = CatalogColId(1);
        let c2 = CatalogColId(2);
        let dk = DocKey::try_new(b"secret-doc".to_vec()).unwrap();

        let col_row_1 = CatalogKey::Collection((t1, c1)).encode();
        let src_row_1 = CatalogKey::Source((t1, c1), dk.clone()).encode();
        let ret_row_1 = CatalogKey::Retired((t1, c1), GenerationId(0), ChunkSlot(3)).encode();
        let col_row_other_col = CatalogKey::Collection((t1, c2)).encode();
        let col_row_other_tenant = CatalogKey::Collection((t2, c1)).encode();

        let col_pat = KeyPattern::Prefix(b"t:1:c:1:".to_vec());
        let col_scope = KeyScope::new(vec![(col_pat.clone(), Verdict::In)]).unwrap();
        assert!(scope_contains(&col_scope, &col_row_1));
        assert!(scope_contains(&col_scope, &src_row_1));
        assert!(scope_contains(&col_scope, &ret_row_1));
        assert!(!scope_contains(&col_scope, &col_row_other_col));
        assert!(!scope_contains(&col_scope, &col_row_other_tenant));

        let prefixes = catalog_sibling_prefixes(&col_pat);
        assert!(prefixes.iter().any(|p| col_row_1.starts_with(p)));
        assert!(prefixes.iter().any(|p| src_row_1.starts_with(p)));
        assert!(prefixes.iter().any(|p| ret_row_1.starts_with(p)));
        assert!(!prefixes.iter().any(|p| col_row_other_col.starts_with(p)));

        // Dokumentlöschung darf die 0x02-Collection-Zeile niemals erfassen.
        let doc_scope = KeyScope::new(vec![(
            KeyPattern::Exact(b"t:1:c:1:dm:secret-doc".to_vec()),
            Verdict::In,
        )])
        .unwrap();
        assert!(!scope_contains(&doc_scope, &col_row_1));
        assert!(scope_contains(&doc_scope, &src_row_1));

        // Mandanten-Löschung erfasst alle Katalogzeilen von t1, nie t2.
        let tenant_pat = KeyPattern::Prefix(b"t:1:".to_vec());
        let tenant_scope = KeyScope::new(vec![(tenant_pat.clone(), Verdict::In)]).unwrap();
        assert!(scope_contains(&tenant_scope, &col_row_1));
        assert!(scope_contains(&tenant_scope, &col_row_other_col));
        assert!(scope_contains(&tenant_scope, &src_row_1));
        assert!(scope_contains(&tenant_scope, &ret_row_1));
        assert!(!scope_contains(&tenant_scope, &col_row_other_tenant));
    }

    /// Unter Miri: wenige Fälle, keine Datei-Persistenz (kein `getcwd`).
    fn miri_safe_proptest_config() -> ProptestConfig {
        if cfg!(miri) {
            ProptestConfig {
                cases: 8,
                // `None` statt `FileFailurePersistence::Off`: Off ruft beim Laden noch `getcwd`.
                failure_persistence: None,
                ..ProptestConfig::default()
            }
        } else {
            ProptestConfig::default()
        }
    }

    proptest! {
        #![proptest_config(miri_safe_proptest_config())]
        /// TST-STORE-GATE-1: Vergleich gegen Brute-Force-Modell.
        #[test]
        fn prop_gate_matches_bruteforce(
            rules in prop::collection::vec(
                (prop::collection::vec(any::<u8>(), 1..12), any::<bool>(), any::<bool>()),
                1..8
            ),
            query in prop::collection::vec(any::<u8>(), 0..16),
            seq in 0u64..200,
        ) {
            let mut parsed_rules = Vec::new();
            for (bytes, is_exact, is_in) in rules {
                let pat = if is_exact { KeyPattern::Exact(bytes) } else { KeyPattern::Prefix(bytes) };
                let v = if is_in { Verdict::In } else { Verdict::Out };
                parsed_rules.push((pat, v));
            }
            if let Ok(scope) = KeyScope::new(parsed_rules) {
                let gate = StoreGate::new();
                let scope_arc = Arc::new(scope.clone());
                gate.install_snapshot(|s, ep| {
                    s.with_upserted_job(ep, JobGate {
                        id: ErasureId([9; 16]),
                        scope: Arc::clone(&scope_arc),
                        docs: Vec::new(),
                        up_to: Seq(100),
                        phase: GatePhase::Erased,
                        reinsert_after_sealed: false,
                        sealed: false,
                    })
                });
                let expected_in = scope.contains(&query);
                let expected_dec = if expected_in { GateDecision::Erased } else { GateDecision::Open };
                prop_assert_eq!(gate.check(&query), expected_dec);
                prop_assert_eq!(gate.check_version(&query, Seq(seq)), expected_dec);
                let expected_discard = if expected_in && seq <= 100 {
                    DiscardRule::MayDrop
                } else {
                    DiscardRule::Keep
                };
                prop_assert_eq!(gate.discard_rule(&query, Seq(seq)), expected_discard);
            }
        }
    }
}
