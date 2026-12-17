//! Abfrage des physischen Arbeitsspeichers (Grundlage des Standard-Speicherbudgets, `SPEC §9.1`).

/// Liefert den physischen Arbeitsspeicher in Bytes oder `None`, wenn das Betriebssystem
/// keine Auskunft gibt.
pub fn physical_memory_bytes() -> Option<u64> {
    imp::physical_memory_bytes()
}

#[cfg(unix)]
mod imp {
    pub(super) fn physical_memory_bytes() -> Option<u64> {
        // SAFETY: `sysconf` liest nur Systemkonstanten, hat keine Vorbedingungen und
        // signalisiert Fehler über den Rückgabewert -1.
        let pages = unsafe { libc::sysconf(libc::_SC_PHYS_PAGES) };
        // SAFETY: wie oben.
        let page_size = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
        // -1 (Fehler) und 0 bedeuten: keine Auskunft.
        match (u64::try_from(pages), u64::try_from(page_size)) {
            (Ok(pages), Ok(page_size)) => pages.checked_mul(page_size).filter(|&b| b > 0),
            _ => None,
        }
    }
}

#[cfg(windows)]
mod imp {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

    pub(super) fn physical_memory_bytes() -> Option<u64> {
        let Ok(len) = u32::try_from(std::mem::size_of::<MEMORYSTATUSEX>()) else {
            return None;
        };
        // SAFETY: `MEMORYSTATUSEX` ist eine reine POD-Struktur; ein Nullmuster ist gültig.
        let mut status: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
        status.dwLength = len;
        // SAFETY: `status` ist initialisiert, `dwLength` korrekt gesetzt, der Zeiger lebt
        // für die Dauer des Aufrufs.
        let ok = unsafe { GlobalMemoryStatusEx(&mut status) };
        (ok != 0 && status.ullTotalPhys > 0).then_some(status.ullTotalPhys)
    }
}

#[cfg(not(any(unix, windows)))]
mod imp {
    pub(super) fn physical_memory_bytes() -> Option<u64> {
        None
    }
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(miri, ignore = "requires OS sysconf")]
    fn reports_plausible_physical_memory() {
        let bytes = super::physical_memory_bytes().expect("Plattform liefert RAM-Größe");
        assert!(bytes >= 64 * 1024 * 1024, "{bytes}");
    }
}
