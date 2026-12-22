//! `RLIMIT_MEMLOCK = 0` gilt für den ganzen Prozess, deshalb ein eigenes Test-Binary (`B-202`).
#![cfg(target_os = "linux")]
#![allow(unsafe_code)] // setrlimit und mlock als Gegenprobe; `src` stellt dafür bewusst nichts bereit
#![allow(clippy::unwrap_used)]

use contextra_sys::vault::{
    LockedRegion, SysVaultError, VaultLockStatus, VaultPinPolicy, MAX_LOCKED_VAULT_BYTES,
};

#[test]
#[cfg_attr(miri, ignore = "mlock/setrlimit fehlen in Miri")]
fn vault_ohne_memlock_rechte_meldet_statt_abzubrechen() {
    let kein_limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `kein_limit` ist initialisiert und wird nur gelesen.
    let rc = unsafe { libc::setrlimit(libc::RLIMIT_MEMLOCK, &kein_limit) };
    assert_eq!(rc, 0, "{}", std::io::Error::last_os_error());

    // Gegenprobe ohne den Tresor: Mit `CAP_IPC_LOCK` (root) gilt das Limit nicht.
    let probe = [0u8; 16];
    // SAFETY: `probe` lebt länger als die Sperre, die gleich wieder aufgehoben wird.
    let rc = unsafe { libc::mlock(probe.as_ptr().cast(), probe.len()) };
    if rc == 0 {
        // SAFETY: derselbe Bereich wie bei `mlock`.
        let rc = unsafe { libc::munlock(probe.as_ptr().cast(), probe.len()) };
        assert_eq!(rc, 0);
        let region = LockedRegion::new(64, VaultPinPolicy::RequireLocked).unwrap();
        assert_eq!(region.status(), VaultLockStatus::Locked);
        return;
    }
    let erwartet = std::io::Error::last_os_error().raw_os_error().unwrap();

    let fehler = LockedRegion::new(64, VaultPinPolicy::RequireLocked).unwrap_err();
    assert!(
        matches!(fehler, SysVaultError::MemlockDenied { errno } if errno == erwartet),
        "{fehler:?}"
    );

    // Ohne Sperre weiterarbeiten. Der gescheiterte Versuch hat sein Kontingent zurückgegeben.
    let mut region =
        LockedRegion::new(MAX_LOCKED_VAULT_BYTES, VaultPinPolicy::DegradeIfDenied).unwrap();
    assert_eq!(
        region.status(),
        VaultLockStatus::DegradedUnlocked { errno: erwartet }
    );
    region.as_mut_slice().fill(0x3C);
    assert!(region.as_slice().iter().all(|&b| b == 0x3C));

    // Auch die nicht gesperrte Region zählt zur Obergrenze.
    assert!(matches!(
        LockedRegion::new(1, VaultPinPolicy::DegradeIfDenied),
        Err(SysVaultError::CapExceeded { .. })
    ));
    drop(region);
    assert!(LockedRegion::new(1, VaultPinPolicy::DegradeIfDenied).is_ok());
}
