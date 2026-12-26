//! `RLIMIT_NOFILE` gilt für den ganzen Prozess, deshalb ein eigenes Test-Binary (`B-215`).
#![cfg(target_os = "linux")]
#![allow(unsafe_code)] // getrlimit/setrlimit als Vorgabe und Gegenprobe

use contextra_sys::{ensure_fd_limit, set_fd_limit};

fn limits() -> (u64, u64) {
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `limit` ist initialisiert und gehört allein diesem Aufruf.
    let rc = unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) };
    assert_eq!(rc, 0, "{}", std::io::Error::last_os_error());
    (limit.rlim_cur, limit.rlim_max)
}

/// Ein Ablauf in fester Reihenfolge: Das harte Limit lässt sich ohne Rechte nur senken.
#[test]
#[cfg_attr(miri, ignore = "getrlimit/setrlimit fehlen in Miri")]
fn fd_limit_wird_angehoben_und_gesetzt() {
    let vorgabe = libc::rlimit {
        rlim_cur: 128,
        rlim_max: 256,
    };
    // SAFETY: `vorgabe` ist initialisiert und wird nur gelesen.
    let rc = unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &vorgabe) };
    assert_eq!(rc, 0, "{}", std::io::Error::last_os_error());

    assert!(ensure_fd_limit(64));
    assert_eq!(limits(), (128, 256), "genügt schon, nichts ändern");
    assert!(ensure_fd_limit(200));
    assert_eq!(limits(), (200, 256));
    // Über dem harten Limit: so weit wie möglich anheben und das Verfehlen melden.
    assert!(!ensure_fd_limit(257));
    assert_eq!(limits(), (256, 256));

    assert!(set_fd_limit(100));
    assert_eq!(limits(), (100, 100));
    assert!(!ensure_fd_limit(101));
    assert_eq!(limits(), (100, 100));
}
