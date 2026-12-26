//! Selbsttests für die B-901-Erweiterung von `CrashVfs` (Sektor-Modell, Kurzschreiben,
//! `fail_op`, `SimClock`, `AckLog`) inkl. Positivkontrolle (R-12).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use contextra_ports::{Clock, Vfs, VfsOpenOptions};
use contextra_testkit::ack_log::AckLog;
use contextra_testkit::crash_vfs::*;
use contextra_testkit::sim_clock::SimClock;
use std::io::ErrorKind;
use std::path::Path;
use std::time::Duration;

const F: &str = "/d/log";

fn rw() -> VfsOpenOptions {
    VfsOpenOptions {
        read: true,
        write: true,
        create: true,
        ..Default::default()
    }
}

fn fresh(seed: u64) -> CrashVfs {
    let v = CrashVfs::new(CrashSeed(seed));
    v.create_dir_all(Path::new("/d")).unwrap();
    v.sync_dir(Path::new("/")).unwrap();
    v
}

/// Schreibt Satz `id` (ein 4-Byte-Sektor, Wert `id+1`) und liefert bei `sync_first` erst danach ack.
fn run_sut(v: &CrashVfs, acks: &AckLog, n: u64, sync_first: bool) {
    let f = v.open(Path::new(F), &rw()).unwrap();
    v.sync_dir(Path::new("/d")).unwrap();
    for id in 0..n {
        f.write_at(&[u8::try_from(id + 1).unwrap(); 4], id * 4)
            .unwrap();
        if sync_first {
            f.sync_data().unwrap();
        }
        acks.ack(id);
    }
}

fn recovered(v: &CrashVfs) -> Vec<u64> {
    let r = v.restart(CrashPolicy::ReorderSectors { sector: 4 });
    let data = r.read(Path::new(F)).unwrap();
    data.chunks(4)
        .enumerate()
        .filter(|(_, c)| c.len() == 4 && c.iter().all(|b| *b != 0))
        .map(|(i, _)| i as u64)
        .collect()
}

#[test]
fn korrektes_sut_besteht_ueber_viele_seeds() {
    for seed in 0..40 {
        let v = fresh(seed);
        let acks = AckLog::new();
        run_sut(&v, &acks, 6, true);
        acks.check_recovered(recovered(&v)).unwrap();
    }
}

#[test]
fn positivkontrolle_ack_vor_sync_wird_erkannt() {
    let erkannt = (0..40)
        .filter(|seed| {
            let v = fresh(*seed);
            let acks = AckLog::new();
            run_sut(&v, &acks, 6, false);
            acks.check_recovered(recovered(&v)).is_err()
        })
        .count();
    assert!(
        erkannt >= 30,
        "nur {erkannt}/40 Seeds erkannten das Ack vor Sync"
    );
}

#[test]
fn umordnung_ist_seed_deterministisch_und_liefert_teilmengen() {
    let mut verschieden = std::collections::BTreeSet::new();
    for seed in 0..40 {
        let a = {
            let v = fresh(seed);
            run_sut(&v, &AckLog::new(), 6, false);
            recovered(&v)
        };
        let b = {
            let v = fresh(seed);
            run_sut(&v, &AckLog::new(), 6, false);
            recovered(&v)
        };
        assert_eq!(a, b, "Seed {seed} nicht reproduzierbar");
        verschieden.insert(a);
    }
    assert!(
        verschieden.len() > 3,
        "zu wenig Teilmengen: {verschieden:?}"
    );
}

#[test]
fn kurzschreiben_meldet_weniger_bytes() {
    let v = fresh(1);
    let f = v.open(Path::new(F), &rw()).unwrap();
    v.short_write(Path::new(F), 1, 3);
    assert_eq!(f.write_at(&[7; 8], 0).unwrap(), 8);
    assert_eq!(f.write_at(&[9; 8], 8).unwrap(), 3);
    assert_eq!(v.read(Path::new(F)).unwrap().len(), 11);
}

#[test]
fn fail_op_liefert_eio_und_enospc_genau_bei_op_n() {
    for (kind, expect) in [
        (ErrKind::Io, ErrorKind::Other),
        (ErrKind::NoSpace, ErrorKind::StorageFull),
    ] {
        let v = fresh(2);
        let f = v.open(Path::new(F), &rw()).unwrap();
        let n = v.op_count() + 2;
        v.fail_op(n, kind);
        f.write_at(&[1], 0).unwrap();
        match f.write_at(&[2], 1) {
            Err(e) => assert_eq!(e.kind(), expect),
            other => panic!("erwartet Io-Fehler, war {other:?}"),
        }
        f.write_at(&[3], 1).unwrap();
    }
}

#[test]
fn sim_clock_springt_deterministisch_und_monoton_bleibt() {
    let a = SimClock::new(1_000_000_000_000, 5);
    let b = SimClock::new(1_000_000_000_000, 5);
    a.advance(Duration::from_secs(1));
    let mono = a.monotonic_nanos();
    a.jump_back(Duration::from_secs(10));
    assert!(a.now_unix_nanos() < 1_000_000_000_000);
    assert_eq!(a.monotonic_nanos(), mono);
    a.jump_forward(Duration::from_secs(100));
    for _ in 0..10 {
        assert_eq!(
            a.jump_random(Duration::from_secs(3)),
            b.jump_random(Duration::from_secs(3))
        );
    }
    assert_eq!(a.monotonic_nanos(), mono);
}

#[test]
fn b528_300_zyklen_sektor_umordnung_und_positivkontrolle() {
    // 300 Zyklen × 12 quittierte Writes = 3.600 Quittungen über 512-B-Sektor-Umordnung.
    let mut total_acks = 0u64;
    for cycle in 0..300u64 {
        let v = fresh(10_000 + cycle);
        let acks = AckLog::new();
        let f = v.open(Path::new(F), &rw()).unwrap();
        v.sync_dir(Path::new("/d")).unwrap();
        for i in 0..12u64 {
            let mut sector = [0u8; 512];
            let id = cycle * 12 + i;
            sector[..8].copy_from_slice(&(id + 1).to_le_bytes());
            f.write_at(&sector, i * 512).unwrap();
            f.sync_data().unwrap();
            acks.ack(id);
            total_acks += 1;
        }
        let r = v.restart(CrashPolicy::ReorderSectors { sector: 512 });
        let data = r.read(Path::new(F)).unwrap();
        let rec: Vec<u64> = data
            .chunks(512)
            .filter_map(|c| {
                if c.len() == 512 {
                    let raw = u64::from_le_bytes(*c.first_chunk::<8>()?);
                    raw.checked_sub(1)
                } else {
                    None
                }
            })
            .collect();
        acks.check_recovered(rec.clone()).unwrap();

        // Positivkontrolle (R-12): eine künstlich verschluckte Quittung muss auffallen.
        if cycle == 0 {
            let mut missing_one = rec;
            missing_one.pop();
            assert!(acks.check_recovered(missing_one).is_err());
        }
    }
    assert!(total_acks >= 3_500);
}

#[test]
fn faultvfs_sperrt_nach_absturz_auch_open_len_und_link_count() {
    use contextra_testkit::FaultVfs;
    let v = FaultVfs::new();
    let p = Path::new("f");
    v.write_atomic(p, b"x").unwrap();
    let f = v.open(p, &rw()).unwrap();
    v.trigger_crash();
    assert!(v.open(Path::new("neu"), &rw()).is_err());
    assert!(f.len().is_err());
    assert!(v.link_count(p).is_err());
    assert!(v.set_readonly(p).is_err());
    v.reset_counters();
    // Der Absturz darf nichts angelegt haben.
    assert!(!v.exists(Path::new("neu")).unwrap());
}

#[test]
fn faultvfs_begrenzt_dateigroesse_und_meldet_vorgegebene_namenszahl() {
    use contextra_testkit::FaultVfs;
    let v = FaultVfs::new();
    let p = Path::new("f");
    let f = v.open(p, &rw()).unwrap();
    for offset in [1 << 40, u64::MAX] {
        assert_eq!(
            f.write_at(b"x", offset).unwrap_err().kind(),
            ErrorKind::InvalidInput
        );
    }
    assert!(f.set_len(1 << 40).is_err());
    assert_eq!(v.len(p).unwrap(), 0);
    v.set_link_count(p, Some(2));
    assert_eq!(v.link_count(p).unwrap(), Some(2));
    v.set_link_count(p, None);
    assert_eq!(v.link_count(p).unwrap(), None);
}

/// Ein erschöpftes Schreiblimit verhindert auch neue Dateien.
#[test]
fn faultvfs_erschoepftes_schreiblimit_legt_nichts_an() {
    use contextra_testkit::{FaultConfig, FaultVfs};
    let v = FaultVfs::new();
    v.set_config(FaultConfig {
        fail_writes_after: Some(0),
        ..Default::default()
    });
    assert!(v.open(Path::new("neu"), &rw()).is_err());
    assert_eq!(v.write_count(), 0);
    assert!(!v.exists(Path::new("neu")).unwrap());
}

#[test]
fn uhr_saettigt_statt_ueberzulaufen() {
    let clock = contextra_testkit::ManualClock::new(u64::MAX - 1);
    clock.advance(Duration::from_secs(1));
    assert_eq!(clock.now_nanos(), u64::MAX);
    let sim = SimClock::new(5, 1);
    sim.jump_back(Duration::from_secs(1));
    assert_eq!(sim.now_unix_nanos(), 0);
}
