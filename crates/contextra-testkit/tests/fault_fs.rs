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
                    let raw = u64::from_le_bytes(c[..8].try_into().ok()?);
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
