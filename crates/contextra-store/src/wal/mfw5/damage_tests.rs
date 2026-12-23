//! `B-551`, `B-587`: Schaden und Stromausfall an einem Log mit mehreren Gruppen und Segmenten.
//!
//! Zusage: Was bestätigt war, ist lesbar, oder das Öffnen scheitert, oder der Verlust steht im
//! Bericht. [`Log`] schreibt wie der Aktor, aber unabhängig von ihm. [`judge`] vergleicht jedes
//! Ergebnis mit den geschriebenen Batches.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use crate::io_seam::{StoreEnv, StoreIo};
use contextra_ports::Vfs;
use contextra_testkit::crash_vfs::{CrashPolicy, CrashSeed, CrashVfs};
use proptest::prelude::*;
use std::collections::BTreeMap;

const SECTOR: usize = 512;
const POLICIES: [WalTailPolicy; 2] = [WalTailPolicy::Quarantine, WalTailPolicy::Fail];

fn dir() -> &'static Path {
    Path::new("/wal")
}

fn quarantine() -> PathBuf {
    dir().join("wal.quarantine")
}

fn km() -> Arc<KeyManager> {
    Arc::new(KeyManager::try_new("top-secret", b"salt-damage-tests").unwrap())
}

/// Geschriebener Frame.
#[derive(Debug, Clone)]
struct Written {
    seg_id: u32,
    start: usize,
    end: usize,
    batch: DurableBatch,
}

/// Referenz-Schreiber: eine Gruppe je `write` + `fsync`, ausgerichtet wie im Modus `Synced`.
#[derive(Clone)]
struct Log {
    km: Option<Arc<KeyManager>>,
    /// Inhalt je Segment ohne Vorabnullung.
    segments: BTreeMap<u32, Vec<u8>>,
    frames: Vec<Written>,
    /// Anfang der letzten Gruppe samt Füllung davor.
    last_group: (u32, usize),
    prev_tag: [u8; 16],
}

impl Log {
    fn new(km: Option<&Arc<KeyManager>>) -> Self {
        Self {
            km: km.cloned(),
            segments: BTreeMap::from([(1, Vec::new())]),
            frames: Vec::new(),
            last_group: (1, 0),
            prev_tag: [0; 16],
        }
    }

    fn next_seq(&self) -> u64 {
        self.frames.len() as u64 + 1
    }

    fn rotate(&mut self) {
        let id = self.segments.keys().last().unwrap() + 1;
        self.segments.insert(id, Vec::new());
    }

    fn push_header(&mut self) {
        let seq = self.next_seq();
        let flags = if self.km.is_some() {
            MFW5_FLAG_ENCRYPTED
        } else {
            0
        };
        let (id, bytes) = self.segments.iter_mut().next_back().unwrap();
        let header = Mfw5Header {
            version: MFW5_FORMAT_VERSION,
            flags,
            first_seq: CommitSeq::from_wire(seq),
            seg_id: *id,
        };
        bytes.extend_from_slice(&header.encode());
    }

    /// Eine Gruppe mit einem Frame je Eintrag von `value_lens`.
    fn group(&mut self, value_lens: &[usize]) {
        let seg_id = *self.segments.keys().last().unwrap();
        let durable_to = self.segments[&seg_id].len();
        self.last_group = (seg_id, durable_to);
        if durable_to == 0 {
            self.push_header();
        } else {
            let bytes = self.segments.get_mut(&seg_id).unwrap();
            bytes.resize(durable_to.next_multiple_of(4096), 0);
        }
        for len in value_lens {
            let seq = self.next_seq();
            let batch = DurableBatch {
                commit_seq: CommitSeq::from_wire(seq),
                commit_unix_ms: 1_000 + seq,
                ops: vec![WalOp::KvPut {
                    key: Bytes::from(format!("k{seq}")),
                    value: Bytes::from(vec![0xC0 | seq as u8; *len]),
                }],
                applied_bytes: 0,
            };
            let bytes = self.segments.get_mut(&seg_id).unwrap();
            let start = bytes.len();
            let site = FrameSite {
                seg_id,
                offset: start as u64,
                durable_to: durable_to as u64,
                prev_tag: &self.prev_tag,
            };
            let (frame, tag) =
                encode_frame(&batch, site, &[7; 8], seq as u32, self.km.as_deref()).unwrap();
            self.prev_tag = tag;
            bytes.extend_from_slice(&frame);
            self.frames.push(Written {
                seg_id,
                start,
                end: bytes.len(),
                batch,
            });
        }
    }

    /// Dateien mit Vorabnullung hinter dem beschriebenen Teil.
    fn files(&self) -> BTreeMap<u32, Vec<u8>> {
        let mut files = self.segments.clone();
        for bytes in files.values_mut() {
            bytes.resize(bytes.len() + 4096, 0);
        }
        files
    }

    /// Zahl der Frames vor der letzten Gruppe.
    fn before_last_group(&self) -> usize {
        let (seg_id, start) = self.last_group;
        self.frames
            .iter()
            .filter(|f| f.seg_id < seg_id || f.start < start)
            .count()
    }
}

/// Zwei Segmente mit drei und zwei Gruppen; Gruppen aus einem und aus mehreren Frames.
fn sample_log(km: Option<&Arc<KeyManager>>) -> Log {
    let mut log = Log::new(km);
    log.group(&[40, 60]);
    log.group(&[30]);
    log.group(&[20, 20]);
    log.rotate();
    log.group(&[50]);
    log.group(&[30, 45, 10]);
    log
}

fn segment_path(id: u32) -> PathBuf {
    dir().join(format!("wal_{id:06}.wal"))
}

/// Dauerhafter Bestand im Speicher.
fn disk(files: &BTreeMap<u32, Vec<u8>>, seed: u64) -> CrashVfs {
    let vfs = CrashVfs::new(CrashSeed(seed));
    vfs.create_dir_all(dir()).unwrap();
    vfs.sync_dir(Path::new("/")).unwrap();
    for (id, bytes) in files {
        vfs.write_atomic(&segment_path(*id), bytes).unwrap();
    }
    vfs
}

fn stored(vfs: &CrashVfs) -> BTreeMap<u32, Vec<u8>> {
    let io = StoreIo::new(Arc::new(vfs.clone()));
    list_mfw5_segments(&io, dir())
        .unwrap()
        .into_iter()
        .map(|(id, path)| (id, vfs.read(&path).unwrap()))
        .collect()
}

#[derive(Debug)]
struct Recovered {
    batches: Vec<DurableBatch>,
    dropped_tails: u64,
    loss: Option<WalTailLossReport>,
}

fn recover(
    vfs: &CrashVfs,
    km: Option<&Arc<KeyManager>>,
    policy: WalTailPolicy,
) -> Result<Recovered> {
    let env = StoreEnv::with_io(StoreIo::new(Arc::new(vfs.clone())));
    let mut batches = Vec::new();
    let reports = replay_wal_dir(&env, dir(), &quarantine(), km, policy, |mut batch| {
        batch.applied_bytes = 0;
        batches.push(batch);
    })?;
    Ok(Recovered {
        batches,
        dropped_tails: reports.iter().map(|r| r.wal_torn_tail_total).sum(),
        loss: reports.into_iter().find_map(|r| r.wal_tail_loss),
    })
}

/// Prüft die Zusage für `files`, entstanden aus dem vollständig bestätigten `log`, und liefert
/// die Zahl der gelesenen Frames oder den Fehler.
fn judge(
    log: &Log,
    files: &BTreeMap<u32, Vec<u8>>,
    policy: WalTailPolicy,
) -> std::result::Result<usize, String> {
    let vfs = disk(files, 1);
    let got = match recover(&vfs, log.km.as_ref(), policy) {
        Ok(got) => got,
        Err(error) => {
            assert!(
                matches!(
                    error,
                    ContextraError::WalCorruption { .. }
                        | ContextraError::WalTailAmbiguous(_)
                        | ContextraError::UnsupportedStoreVersion { .. }
                ),
                "{error:?}"
            );
            let ambiguous = matches!(error, ContextraError::WalTailAmbiguous(_));
            assert!(!ambiguous || policy == WalTailPolicy::Fail, "{error:?}");
            assert_eq!(&stored(&vfs), files, "Ablehnung verändert nichts");
            return Err(error.to_string());
        }
    };
    let n = got.batches.len();
    assert!(n <= log.frames.len(), "erfundene Frames");
    for (batch, written) in got.batches.iter().zip(&log.frames) {
        assert_eq!(batch, &written.batch, "verfälschter Frame");
    }
    if let Some(loss) = &got.loss {
        let raw = &files[&loss.segment][loss.offset as usize..];
        let end = raw.iter().rposition(|&b| b != 0).unwrap() + 1;
        assert_eq!(vfs.read(&loss.quarantine_path).unwrap(), raw[..end]);
        assert_eq!(loss.bytes, end);
    }
    // Ohne Spur auf der Platte sieht ein Frame aus wie nie geschrieben (Moduldoku, Grenzen).
    let traceless = log.frames[n..].iter().all(|f| {
        files.get(&f.seg_id).is_none_or(|bytes| {
            let end = f.end.min(bytes.len());
            bytes
                .get(f.start..end)
                .unwrap_or_default()
                .iter()
                .all(|&b| b == 0)
        })
    });
    assert!(
        n == log.frames.len() || got.dropped_tails > 0 || traceless,
        "stiller Verlust: {n} von {}",
        log.frames.len()
    );
    // Ein zweiter Lauf liest dasselbe und findet nichts mehr zu verwerfen.
    let again = recover(&vfs, log.km.as_ref(), WalTailPolicy::Fail).expect("zweites Öffnen");
    assert_eq!(again.batches, got.batches);
    assert_eq!(again.dropped_tails, 0);
    Ok(n)
}

/// Klartext und AEAD.
fn both(run: impl Fn(Option<&Arc<KeyManager>>)) {
    run(None);
    run(Some(&km()));
}

#[test]
fn undamaged_log_is_read_completely() {
    both(|km| {
        let log = sample_log(km);
        for policy in POLICIES {
            assert_eq!(judge(&log, &log.files(), policy), Ok(log.frames.len()));
        }
    });
}

/// Jedes beschriebene Byte auf vier Arten verändert, die Füllung in Stichproben.
#[test]
fn damaged_byte_is_never_a_silent_loss() {
    both(|km| {
        let log = sample_log(km);
        let files = log.files();
        let keep = log.before_last_group();
        let mut quarantined = 0;
        for (&seg_id, bytes) in &log.segments {
            for (at, &old) in bytes.iter().enumerate() {
                let mut frames = log.frames.iter().filter(|f| f.seg_id == seg_id);
                let in_frame = frames.any(|f| (f.start..f.end).contains(&at));
                let in_header = at < MFW5_HEADER_LEN;
                if !in_frame && !in_header && at % 251 != 0 {
                    continue;
                }
                for new in [old ^ 0x01, old ^ 0x80, !old, 0] {
                    if new == old {
                        continue;
                    }
                    let mut damaged = files.clone();
                    damaged.get_mut(&seg_id).unwrap()[at] = new;
                    let ctx = format!("Segment {seg_id}, Byte {at}, {old:#x} -> {new:#x}");
                    let got = judge(&log, &damaged, WalTailPolicy::Quarantine);
                    if (seg_id, at) < log.last_group || in_header {
                        assert!(got.is_err(), "{ctx}: bestätigter Schaden, {got:?}");
                    } else {
                        // Der Schaden kostet höchstens die letzte Gruppe ab der Stelle.
                        let intact = log
                            .frames
                            .iter()
                            .filter(|f| f.seg_id < seg_id || f.end <= at)
                            .count();
                        assert_eq!(got, Ok(intact.max(keep)), "{ctx}");
                        quarantined += 1;
                    }
                }
            }
        }
        assert!(quarantined > 100, "{quarantined}");
    });
}

/// `D-183` Nr. 1 und 2: Bricht das Schreiben der letzten Gruppe ab, öffnet das Log unter jeder
/// Politik mit genau den vollständigen Frames, ob die Datei dort endet oder Nullen folgen.
#[test]
fn torn_last_group_opens_with_all_complete_frames() {
    both(|km| {
        let mut fresh_segment = sample_log(km);
        fresh_segment.rotate();
        fresh_segment.group(&[30, 45]);
        for log in [sample_log(km), fresh_segment] {
            let (seg_id, start) = log.last_group;
            for cut in start..=log.segments[&seg_id].len() {
                let complete = log
                    .frames
                    .iter()
                    .filter(|f| f.seg_id < seg_id || f.end <= cut)
                    .count();
                for truncate in [false, true] {
                    let mut files = log.files();
                    let bytes = files.get_mut(&seg_id).unwrap();
                    if truncate {
                        bytes.truncate(cut);
                    } else {
                        bytes[cut..].fill(0);
                    }
                    for policy in POLICIES {
                        let got = judge(&log, &files, policy);
                        assert_eq!(got, Ok(complete), "Schnitt {cut}, gekürzt: {truncate}");
                    }
                }
            }
        }
    });
}

/// Stromausfall im Gruppencommit: Jede Teilmenge der Sektoren kann überleben. Bestätigtes bleibt
/// lesbar, und das Log öffnet mit `Quarantine` immer.
#[test]
fn any_sector_subset_of_the_last_write_keeps_confirmed_frames() {
    both(|km| {
        let mut log = sample_log(km);
        log.group(&[300, 700, 400, 900, 200]);
        let (seg_id, start) = log.last_group;
        let sectors = sectors_of(&log, seg_id, start);
        assert!((5..=8).contains(&sectors.len()), "{}", sectors.len());
        let keep = log.before_last_group();
        let mut ambiguous = 0;
        for mask in 0u32..1 << sectors.len() {
            let files = with_sectors(&log, seg_id, &sectors, mask);
            let read = judge(&log, &files, WalTailPolicy::Quarantine).expect("muss öffnen");
            assert!(read >= keep, "Teilmenge {mask:#b}: {read} < {keep}");
            match judge(&log, &files, WalTailPolicy::Fail) {
                Ok(n) => assert_eq!(n, read),
                Err(_) => ambiguous += 1,
            }
        }
        assert!(ambiguous > 10, "{ambiguous}");
    });
}

/// Dasselbe für den ersten Schreibvorgang eines Segments. Fehlt der Sektor mit dem Header und
/// steht dahinter noch ein Frame, bleibt das Log geschlossen (`D-183`, Grenzen).
#[test]
fn any_sector_subset_of_the_first_write_never_loses_earlier_segments() {
    both(|km| {
        for lens in [vec![1_500], vec![300, 700, 400]] {
            let mut log = sample_log(km);
            log.rotate();
            log.group(&lens);
            let (seg_id, start) = log.last_group;
            assert_eq!(start, 0);
            let keep = log.before_last_group();
            let sectors = sectors_of(&log, seg_id, 0);
            let (mut rescued, mut refused) = (0, 0);
            for mask in 0u32..1 << sectors.len() {
                let files = with_sectors(&log, seg_id, &sectors, mask);
                let header_lost = mask & 1 == 0;
                match judge(&log, &files, WalTailPolicy::Quarantine) {
                    Ok(n) => {
                        assert!(n >= keep, "Teilmenge {mask:#b}");
                        if header_lost && mask != 0 {
                            assert_eq!(n, keep);
                            rescued += 1;
                        }
                    }
                    Err(error) => {
                        assert!(header_lost && lens.len() > 1, "{mask:#b}: {error}");
                        refused += 1;
                    }
                }
            }
            assert!(rescued > 0, "kein Rest ohne Header");
            assert_eq!(refused > 0, lens.len() > 1);
        }
    });
}

fn sectors_of(log: &Log, seg_id: u32, start: usize) -> Vec<usize> {
    let first = start.next_multiple_of(4096);
    (first..log.segments[&seg_id].len())
        .step_by(SECTOR)
        .collect()
}

/// Von `sectors` überlebt, wessen Bit in `mask` gesetzt ist; die übrigen sind noch genullt.
fn with_sectors(log: &Log, seg_id: u32, sectors: &[usize], mask: u32) -> BTreeMap<u32, Vec<u8>> {
    let mut files = log.files();
    let bytes = files.get_mut(&seg_id).unwrap();
    for (i, &at) in sectors.iter().enumerate() {
        if mask & (1 << i) == 0 {
            bytes[at..at + SECTOR].fill(0);
        }
    }
    files
}

/// Zwei vertauschte Sektoren, auch ganze Seiten gleicher Länge.
#[test]
fn swapped_sectors_are_detected() {
    both(|km| {
        let mut log = Log::new(km);
        log.group(&[600]);
        log.group(&[700, 100]);
        log.group(&[600]);
        log.group(&[600]);
        let files = log.files();
        for size in [SECTOR, 4096] {
            let count = log.segments[&1].len().div_ceil(size);
            for a in 0..count {
                for b in a + 1..count {
                    let mut swapped = files.clone();
                    let bytes = swapped.get_mut(&1).unwrap();
                    for i in 0..size {
                        bytes.swap(a * size + i, b * size + i);
                    }
                    let got = judge(&log, &swapped, WalTailPolicy::Quarantine);
                    if swapped == files {
                        assert_eq!(got, Ok(log.frames.len()));
                    } else {
                        assert_ne!(got, Ok(log.frames.len()), "Tausch {a}/{b} zu {size}");
                    }
                }
            }
        }
    });
}

/// Eine Nulllücke an jeder Stelle und in jeder Länge.
#[test]
fn zeroed_gaps_are_detected() {
    both(|km| {
        let log = sample_log(km);
        for (&seg_id, bytes) in &log.segments {
            let count = bytes.len().div_ceil(SECTOR);
            for from in 0..count {
                for to in from + 1..=count {
                    let mut files = log.files();
                    files.get_mut(&seg_id).unwrap()[from * SECTOR..to * SECTOR].fill(0);
                    let same = files == log.files();
                    let got = judge(&log, &files, WalTailPolicy::Quarantine);
                    if same {
                        assert_eq!(got, Ok(log.frames.len()));
                    } else if seg_id == 1 {
                        // `B-587`: auch dann, wenn Segment 1 dadurch nur kürzer aussieht.
                        assert!(got.is_err(), "Lücke {from}..{to}: {got:?}");
                    }
                }
            }
        }
    });
}

/// `B-587`: Ein abgelöstes Segment ist ganz bestätigt. Fehlt sein Ende oder ein ganzes Segment,
/// scheitert das Öffnen, statt dahinter weiterzulesen.
#[test]
fn lost_end_of_a_sealed_segment_is_corruption() {
    both(|km| {
        let mut log = sample_log(km);
        log.rotate();
        log.group(&[25]);
        for seg_id in [1, 2] {
            let last = log.frames.iter().rfind(|f| f.seg_id == seg_id).unwrap();
            for cut in last.start - 1..last.end {
                for truncate in [false, true] {
                    let mut files = log.files();
                    let bytes = files.get_mut(&seg_id).unwrap();
                    if truncate {
                        bytes.truncate(cut);
                    } else {
                        bytes[cut..].fill(0);
                    }
                    for policy in POLICIES {
                        let got = judge(&log, &files, policy);
                        assert!(got.is_err(), "Segment {seg_id}, Schnitt {cut}: {got:?}");
                    }
                }
            }
        }
    });
}

/// Fehlt Segment 2 von 3 ganz, zeigt es der Header von Segment 3, sobald der Aufrufer Lücken
/// ausschließt. `repair_wal` kennt den Checkpoint nicht und nimmt es hin.
#[test]
fn gap_between_segments_is_visible_in_the_header() {
    both(|km| {
        let mut log = sample_log(km);
        log.rotate();
        log.group(&[25]);
        let vfs = disk(&log.files(), 1);
        let facts = SegmentFacts {
            gapless: true,
            ..SegmentFacts::default()
        };
        let expected = log.frames.iter().filter(|f| f.seg_id < 3).count() as u64 + 1;
        for (seq, ok) in [(expected, true), (expected - 1, false)] {
            let reader = open_segment(&vfs, 3, km, WalTailPolicy::Fail, seq);
            assert_eq!(reader.unwrap().with_facts(facts).is_ok(), ok, "{seq}");
        }
    });
}

fn open_segment(
    vfs: &CrashVfs,
    seg_id: u32,
    km: Option<&Arc<KeyManager>>,
    policy: WalTailPolicy,
    expected_seq: u64,
) -> Result<Mfw5SegmentReader> {
    Mfw5SegmentReader::open(
        &StoreEnv::with_io(StoreIo::new(Arc::new(vfs.clone()))),
        &segment_path(seg_id),
        &quarantine(),
        km,
        policy,
        DurabilityMode::Synced,
        CommitSeq::from_wire(expected_seq),
        [0; 16],
    )
}

/// Ein abgelöstes Segment nur mit Header ist kein Schaden: So sieht es nach dem Kürzen seines
/// ersten Schreibvorgangs aus.
#[test]
fn sealed_segment_with_header_only_is_accepted() {
    both(|km| {
        let mut log = sample_log(km);
        log.rotate();
        log.push_header();
        log.rotate();
        log.group(&[25]);
        assert_eq!(
            judge(&log, &log.files(), WalTailPolicy::Fail),
            Ok(log.frames.len())
        );
    });
}

#[test]
fn only_a_started_successor_seals_a_segment() {
    let segments: Vec<_> = (1..=3).map(|id| (id, segment_path(id))).collect();
    let unsealed = |n: usize, unstarted| unsealed_segment(&segments[..n], unstarted);
    assert_eq!(unsealed(0, None), None);
    assert_eq!(unsealed(3, None), Some(3));
    assert_eq!(unsealed(3, Some(UnstartedSegment::Blank)), Some(2));
    assert_eq!(unsealed(1, Some(UnstartedSegment::Blank)), None);
    assert_eq!(unsealed(3, Some(UnstartedSegment::TornHeader)), None);
    assert_eq!(unsealed(3, Some(UnstartedSegment::HeaderLost)), None);
}

/// Was das `MANIFEST` bezeugt, ist auch ohne späteren Frame bestätigt (`B-585` Schritt 6).
#[test]
fn manifest_boundary_confirms_the_last_group() {
    both(|km| {
        let mut log = Log::new(km);
        log.group(&[40]);
        log.group(&[50]);
        let (first, last) = (log.frames[0].end, log.frames[1].clone());
        let read = |bytes: &[u8], confirmed_to: usize| {
            let files = BTreeMap::from([(1, bytes.to_vec())]);
            let vfs = disk(&files, 1);
            let facts = SegmentFacts {
                confirmed_to: confirmed_to as u64,
                ..SegmentFacts::default()
            };
            let mut reader = open_segment(&vfs, 1, km, WalTailPolicy::Quarantine, 1)
                .unwrap()
                .with_facts(facts)
                .unwrap();
            let mut n = 0;
            loop {
                match reader.next_batch() {
                    Ok(Some(_)) => n += 1,
                    Ok(None) => return Ok(n),
                    Err(error) => {
                        assert!(matches!(error, ContextraError::WalCorruption { .. }));
                        assert_eq!(stored(&vfs), files);
                        return Err(());
                    }
                }
            }
        };
        let intact = log.files().remove(&1).unwrap();
        let mut flipped = intact.clone();
        flipped[last.start + 30] ^= 1;
        let mut torn = intact.clone();
        torn[last.end - 2..].fill(0);
        let gone = &intact[..first];
        assert_eq!(read(&intact, last.end), Ok(2));
        for bytes in [&flipped[..], &torn, gone] {
            assert_eq!(read(bytes, first), Ok(1), "Grenze am Ende von Frame 1");
            assert_eq!(read(bytes, last.end), Err(()), "Frame 2 ist bezeugt");
        }
    });
}

/// Ein unversehrter Frame an falscher Stelle ist weder Frame noch Beleg. Sonst hinge das Öffnen
/// am Inhalt der Nutzdaten.
#[test]
fn frame_bytes_inside_a_payload_prove_nothing() {
    let mut log = Log::new(None);
    log.group(&[10]);
    log.group(&[2_000]);
    let start = log.frames[1].start;
    // Behauptet eine Grenze hinter `start`, gehört aber an Offset 9000.
    let site = FrameSite {
        seg_id: 1,
        offset: 9_000,
        durable_to: start as u64 + 100,
        prev_tag: &[0; 16],
    };
    let (foreign, _) = encode_frame(&log.frames[0].batch, site, &[0; 8], 0, None).unwrap();
    // Der zweite Frame ist zerrissen: Kopf verloren, im Rest steht der fremde Frame.
    let mut files = log.files();
    let bytes = files.get_mut(&1).unwrap();
    bytes[start..start + SECTOR].fill(0);
    bytes[start + SECTOR..start + SECTOR + foreign.len()].copy_from_slice(&foreign);
    assert_eq!(judge(&log, &files, WalTailPolicy::Quarantine), Ok(1));
}

#[test]
fn quarantine_never_replaces_an_older_copy() {
    let log = sample_log(None);
    let (seg_id, _) = log.last_group;
    let first = &log.frames[log.before_last_group()];
    let vfs = disk(&log.files(), 1);
    let mut kept = Vec::new();
    for flip in [1u8, 2, 3] {
        let mut bytes = log.files().remove(&seg_id).unwrap();
        bytes[first.start + 40] ^= flip;
        vfs.write_atomic(&segment_path(seg_id), &bytes).unwrap();
        let got = recover(&vfs, None, WalTailPolicy::Quarantine).unwrap();
        let path = got.loss.expect("Verlust").quarantine_path;
        kept.push((path.clone(), vfs.read(&path).unwrap()));
    }
    for (path, bytes) in &kept {
        assert_eq!(&vfs.read(path).unwrap(), bytes);
    }
    kept.dedup_by(|a, b| a.0 == b.0);
    assert_eq!(kept.len(), 3);
}

/// Absturz an jeder Operation des Aufräumens: Danach öffnet das Log mit demselben Stand, und die
/// verworfenen Bytes sind noch da, im Segment oder in der Quarantäne.
#[test]
fn crash_while_dropping_a_tail_keeps_the_evidence() {
    let mut damaged_tail = sample_log(None);
    damaged_tail.group(&[300, 700]);
    let keep = damaged_tail.before_last_group();
    let first = damaged_tail.frames[keep].clone();
    let mut tail_files = damaged_tail.files();
    tail_files.get_mut(&first.seg_id).unwrap()[first.start + 40] ^= 1;

    let mut lost_header = sample_log(None);
    lost_header.rotate();
    lost_header.group(&[1_500]);
    let mut header_files = lost_header.files();
    header_files.get_mut(&3).unwrap()[..SECTOR].fill(0);

    for (files, seg_id, offset) in [
        (tail_files, first.seg_id, first.start),
        (header_files, 3, 0),
    ] {
        let raw = &files[&seg_id][offset..];
        let evidence = &raw[..raw.iter().rposition(|&b| b != 0).unwrap() + 1];
        let vfs = disk(&files, 0);
        let base = vfs.op_count();
        let expected = recover(&vfs, None, WalTailPolicy::Quarantine).unwrap();
        assert!(expected.loss.is_some());
        let ops = vfs.op_count() - base;
        assert!(ops >= 6, "{ops}");
        for point in 0..=ops {
            for (seed, policy) in [
                (0, CrashPolicy::DropUnsynced),
                (0, CrashPolicy::KeepAll),
                (1, CrashPolicy::PartialNamespace),
                (2, CrashPolicy::PartialNamespace),
                (3, CrashPolicy::ReorderSectors { sector: 512 }),
                (4, CrashPolicy::ReorderSectors { sector: 512 }),
            ] {
                let vfs = disk(&files, seed);
                vfs.crash_after(vfs.op_count() + point);
                drop(recover(&vfs, None, WalTailPolicy::Quarantine));
                let vfs = vfs.restart(policy.clone());
                let ctx = format!("Operation {point}, {policy:?}");
                let got = recover(&vfs, None, WalTailPolicy::Quarantine)
                    .unwrap_or_else(|e| panic!("{ctx}: {e}"));
                assert_eq!(got.batches, expected.batches, "{ctx}");
                let copies = vfs.list_dir(&quarantine()).unwrap();
                assert!(
                    copies
                        .iter()
                        .any(|name| vfs.read(&quarantine().join(name)).unwrap() == evidence),
                    "{ctx}: Beleg verloren, vorhanden: {copies:?}"
                );
            }
        }
    }
}

/// WAL der Version 1 und älter: typisierte Ablehnung, bevor etwas verändert wird.
#[test]
fn other_versions_are_rejected_untouched() {
    let mut log = sample_log(None);
    log.rotate();
    log.group(&[10]);
    for old in [*b"MFW5\x01", *b"MFW5\x03", *b"MFW2\x01", *b"MFW4\x02"] {
        let mut files = log.files();
        files.get_mut(&2).unwrap()[..5].copy_from_slice(&old);
        let vfs = disk(&files, 1);
        let before = vfs.op_count();
        let io = StoreIo::new(Arc::new(vfs.clone()));
        let err = reject_other_wal_versions(&io, dir()).unwrap_err();
        assert!(
            matches!(err, ContextraError::UnsupportedStoreVersion { .. }),
            "{old:?}: {err:?}"
        );
        assert_eq!(vfs.op_count(), before, "keine schreibende Operation");
        assert_eq!(stored(&vfs), files);
        let err = Mfw5Header::decode(&files[&2]).unwrap_err();
        assert!(matches!(
            err,
            ContextraError::UnsupportedStoreVersion { .. }
        ));
    }
    // Leere und abgerissene Header sind kein fremdes Format.
    for head in [&b""[..], &[0; 24], b"MFW", b"MFW5\0\0\0"] {
        assert!(Mfw5Header::reject_other_versions(head).is_ok(), "{head:?}");
    }
}

/// Ein Frame, den der Leser ablehnen müsste, wird nicht geschrieben.
#[test]
fn encoder_refuses_a_boundary_behind_the_frame() {
    let log = sample_log(None);
    let site = FrameSite {
        seg_id: 1,
        offset: 100,
        durable_to: 101,
        prev_tag: &[0; 16],
    };
    assert!(encode_frame(&log.frames[0].batch, site, &[0; 8], 0, None).is_err());
}

#[derive(Debug, Clone)]
enum Damage {
    Flip { at: usize, mask: u8 },
    Zero { at: usize, len: usize },
    Swap { a: usize, b: usize },
    Truncate { at: usize },
}

impl Damage {
    /// `at` und Sektoren sind auf den beschriebenen Teil des Logs bezogen.
    fn apply(&self, log: &Log, files: &mut BTreeMap<u32, Vec<u8>>) {
        let total: usize = log.segments.values().map(Vec::len).sum();
        let locate = |at: usize| {
            let mut rest = at % total;
            for (&id, bytes) in &log.segments {
                if rest < bytes.len() {
                    return (id, rest);
                }
                rest -= bytes.len();
            }
            panic!("at liegt vor dem Ende")
        };
        match *self {
            Self::Flip { at, mask } => {
                let (id, at) = locate(at);
                if let Some(byte) = files.get_mut(&id).unwrap().get_mut(at) {
                    *byte ^= mask;
                }
            }
            Self::Zero { at, len } => {
                let (id, at) = locate(at);
                let bytes = files.get_mut(&id).unwrap();
                let end = (at + len).min(bytes.len());
                bytes[at.min(end)..end].fill(0);
            }
            Self::Swap { a, b } => {
                let ((ia, a), (ib, b)) = (locate(a), locate(b));
                let (a, b) = (a / SECTOR * SECTOR, b / SECTOR * SECTOR);
                let read = |files: &BTreeMap<u32, Vec<u8>>, id, at: usize| {
                    files[&id].get(at..at + SECTOR).map(<[u8]>::to_vec)
                };
                if let (Some(x), Some(y)) = (read(files, ia, a), read(files, ib, b)) {
                    files.get_mut(&ia).unwrap()[a..a + SECTOR].copy_from_slice(&y);
                    files.get_mut(&ib).unwrap()[b..b + SECTOR].copy_from_slice(&x);
                }
            }
            Self::Truncate { at } => {
                let (id, at) = locate(at);
                files.get_mut(&id).unwrap().truncate(at);
            }
        }
    }
}

fn damage() -> impl Strategy<Value = Damage> {
    let at = 0usize..1 << 20;
    prop_oneof![
        3 => (at.clone(), 1u8..).prop_map(|(at, mask)| Damage::Flip { at, mask }),
        2 => (at.clone(), 1usize..6_000).prop_map(|(at, len)| Damage::Zero { at, len }),
        1 => (at.clone(), at.clone()).prop_map(|(a, b)| Damage::Swap { a, b }),
        1 => at.prop_map(|at| Damage::Truncate { at }),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    /// Bestätigt heißt lesbar, harter Fehler oder gemeldeter Verlust, bei beliebigem Schaden.
    #[test]
    fn confirmed_frames_are_never_lost_silently(
        segments in prop::collection::vec(
            prop::collection::vec(prop::collection::vec(0usize..900, 1..4), 1..4),
            1..4,
        ),
        damages in prop::collection::vec(damage(), 0..4),
        encrypted: bool,
        fail_policy: bool,
    ) {
        let key = encrypted.then(km);
        let mut log = Log::new(key.as_ref());
        for (i, groups) in segments.iter().enumerate() {
            if i > 0 {
                log.rotate();
            }
            for group in groups {
                log.group(group);
            }
        }
        let mut files = log.files();
        for damage in &damages {
            damage.apply(&log, &mut files);
        }
        let got = judge(&log, &files, POLICIES[usize::from(fail_policy)]);
        if files == log.files() {
            prop_assert_eq!(got, Ok(log.frames.len()));
        }
    }
}
