"""Verbindliche Messhygiene-Gates (B-1071, D-208): reine, testbare Funktionen.

Jedes Gate liefert Gruende statt Seiteneffekte; ``grade_quality`` und der
Runner bilden daraus CLEAN/DEGRADED/INVALID. Nichts wird geraten: ist ein
Zustand nicht lesbar oder nicht aenderbar, wird DEGRADED gemeldet.
"""

from __future__ import annotations

import os
from pathlib import Path
from typing import Optional

# Grenzwerte laut D-208 / B-1071.
SWAP_MAX_PAGES = 0
THERMAL_START_C = 75.0
THERMAL_PAUSE_C = 85.0
THERMAL_INVALID_C = 88.0
MIN_REPEATS = 5
MIN_COMPARE_REPEATS = 10

AMD_BOOST_PATH = Path("/sys/devices/system/cpu/cpufreq/boost")
INTEL_NO_TURBO_PATH = Path("/sys/devices/system/cpu/intel_pstate/no_turbo")


def swap_gate(swap_io_pages: Optional[int]) -> list[str]:
    """INVALID-Gruende: jede Swap-Seite waehrend der Messung ist ungueltig."""
    pages = int(swap_io_pages or 0)
    if pages > SWAP_MAX_PAGES:
        return [f"Swap-I/O waehrend Messung ({pages} Seiten, erlaubt {SWAP_MAX_PAGES})"]
    return []


def is_unverifiable(reason: str) -> bool:
    """True: Zustand nicht lesbar. Das ist ein fehlender Beleg, keine beobachtete Stoerung."""
    return "nicht lesbar" in reason


def turbo_gate(amd_boost: Optional[bool], intel_no_turbo: Optional[bool]) -> list[str]:
    """DEGRADED-Gruende: Turbo muss aus sein; unlesbar gilt als nicht belegt."""
    if amd_boost is None and intel_no_turbo is None:
        return ["Turbo-Zustand nicht lesbar (weder cpufreq/boost noch intel_pstate/no_turbo)"]
    reasons: list[str] = []
    if amd_boost is True:
        reasons.append("AMD-Boost aktiv (cpufreq/boost=1)")
    if intel_no_turbo is False:
        reasons.append("Intel-Turbo aktiv (intel_pstate/no_turbo=0)")
    return reasons


def turbo_writable() -> bool:
    """True, wenn mindestens ein vorhandener Turbo-Schalter beschreibbar ist."""
    return any(p.exists() and os.access(p, os.W_OK) for p in (AMD_BOOST_PATH, INTEL_NO_TURBO_PATH))


def thermal_gate(start_c: Optional[float], peak_c: Optional[float]) -> tuple[list[str], list[str]]:
    """(invalid, degraded): Start < 75 C, Spitze >= 88 C ungueltig."""
    invalid: list[str] = []
    degraded: list[str] = []
    if start_c is not None and start_c >= THERMAL_START_C:
        degraded.append(f"Starttemperatur {start_c:.1f} C >= {THERMAL_START_C:.0f} C")
    if peak_c is not None and peak_c >= THERMAL_INVALID_C:
        invalid.append(f"Thermik-Spitze {peak_c:.1f} C >= {THERMAL_INVALID_C:.0f} C")
    return invalid, degraded


def profile_thermal_conflicts(pause_c: float, abort_c: float) -> list[str]:
    """Findet Profilgrenzen, die die Hygiene-Grenzen aufweichen (Pause > 85 C)."""
    out: list[str] = []
    if pause_c > THERMAL_PAUSE_C:
        out.append(f"thermal_pause_c={pause_c:g} > {THERMAL_PAUSE_C:g}")
    if abort_c > THERMAL_INVALID_C + 10.0:
        out.append(f"thermal_abort_c={abort_c:g} unplausibel hoch")
    return out


def repetition_gate(n: int, *, comparison: bool = False) -> Optional[str]:
    """None = entscheidungsfaehig, sonst Begruendung 'nicht entscheidungsfaehig'."""
    need = MIN_COMPARE_REPEATS if comparison else MIN_REPEATS
    if int(n) < need:
        kind = "Vergleichslauf" if comparison else "Messung"
        return f"nicht entscheidungsfaehig: {kind} n={int(n)} < {need}"
    return None


def drop_page_cache(path: Path) -> None:
    """Kaltcache: POSIX_FADV_DONTNEED fuer die Datei (Fehler werden gemeldet)."""
    fd = os.open(path, os.O_RDONLY)
    try:
        os.posix_fadvise(fd, 0, 0, os.POSIX_FADV_DONTNEED)
    finally:
        os.close(fd)


def cgroup_memory_current(cgroup_dir: Path) -> Optional[int]:
    """Bytes aus cgroup-v2 ``memory.current`` (statt VmHWM); None wenn unlesbar."""
    try:
        return int((cgroup_dir / "memory.current").read_text().strip())
    except (OSError, ValueError):
        return None


def cgroup_swap_max(proc_cgroup: Path = Path("/proc/self/cgroup"),
                    root: Path = Path("/sys/fs/cgroup")) -> Optional[str]:
    """Liest memory.swap.max der eigenen cgroup (v2); None = nicht lesbar."""
    try:
        for line in proc_cgroup.read_text().splitlines():
            if line.startswith("0::"):
                rel = line[3:].strip().lstrip("/")
                return (root / rel / "memory.swap.max").read_text().strip()
    except OSError:
        return None
    return None


def swap_limit_gate(swap_max: Optional[str]) -> list[str]:
    """DEGRADED-Gruende: MemorySwapMax=0 ist Pflicht; unlesbar gilt als nicht belegt."""
    if swap_max is None:
        return ["MemorySwapMax nicht lesbar (cgroup v2 memory.swap.max)"]
    if swap_max != "0":
        return [f"MemorySwapMax={swap_max} (erwartet 0; Start via setup_bench_env.sh)"]
    return []
