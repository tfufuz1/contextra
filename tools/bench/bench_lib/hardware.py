"""Hardware-, Thermik-, Swap-, Disk- und fsync-Telemetrie fuer Contextra-Benchmarks."""

from __future__ import annotations

import os
import re
import shlex
import subprocess
import time
from pathlib import Path
from typing import Optional

from . import hygiene

FAST_FS_TYPES = {"tmpfs", "ramfs"}
FSYNC_MIN_US = 20.0


def read_text(path: Path) -> str:
    """Liest eine Textdatei fehlersicher, bei OSError wird ein leerer String geliefert."""
    try:
        return path.read_text(errors="replace")
    except OSError:
        return ""


def _sh(cmd: str, cwd: Optional[Path] = None, timeout: int = 30) -> str:
    try:
        return subprocess.run(
            cmd,
            shell=True,
            cwd=cwd,
            capture_output=True,
            text=True,
            timeout=timeout,
        ).stdout.strip()
    except (subprocess.SubprocessError, OSError):
        return ""


def read_meminfo() -> dict[str, float]:
    """Liest RAM- und Swap-Kennzahlen in MiB aus /proc/meminfo."""
    raw = read_text(Path("/proc/meminfo"))
    vals: dict[str, int] = {}
    for m in re.finditer(
        r"^(MemTotal|MemAvailable|SwapTotal|SwapFree):\s+(\d+)", raw, re.M
    ):
        vals[m.group(1)] = int(m.group(2))
    mem_total = vals.get("MemTotal", 0) / 1024.0
    mem_avail = vals.get("MemAvailable", 0) / 1024.0
    swap_total = vals.get("SwapTotal", 0) / 1024.0
    swap_free = vals.get("SwapFree", 0) / 1024.0
    return {
        "mem_total_mb": round(mem_total, 1),
        "mem_available_mb": round(mem_avail, 1),
        "swap_total_mb": round(swap_total, 1),
        "swap_used_mb": round(max(0.0, swap_total - swap_free), 1),
    }


def read_vmstat() -> dict[str, int]:
    """Liest Paging-Zaehler (pswpin, pswpout, pgmajfault) aus /proc/vmstat."""
    raw = read_text(Path("/proc/vmstat"))
    out = {"pswpin": 0, "pswpout": 0, "pgmajfault": 0}
    for m in re.finditer(r"^(pswpin|pswpout|pgmajfault)\s+(\d+)", raw, re.M):
        out[m.group(1)] = int(m.group(2))
    return out


def read_memory_pressure(path: Path = Path("/proc/pressure/memory")) -> Optional[dict]:
    """Liest Linux-PSI-Speicherdruck aus /proc/pressure/memory (some/full)."""
    raw = read_text(path)
    if not raw.strip():
        return None
    out: dict = {}
    for line in raw.splitlines():
        parts = line.strip().split()
        if not parts or parts[0] not in ("some", "full"):
            continue
        kind = parts[0]
        entry: dict[str, float | int] = {}
        for tok in parts[1:]:
            if "=" not in tok:
                continue
            k, v = tok.split("=", 1)
            try:
                entry[k] = int(v) if k == "total" else float(v)
            except ValueError:
                continue
        if entry:
            out[kind] = entry
    return out or None


def read_thermal_sensors() -> dict:
    """Liest CPU-, NVMe- und weitere Temperatursensoren unter Linux /sys."""
    sensors: dict[str, float] = {}
    hwmon_root = Path("/sys/class/hwmon")
    if hwmon_root.is_dir():
        for hdir in sorted(hwmon_root.iterdir()):
            name = read_text(hdir / "name").strip()
            if not name:
                continue
            for tfile in sorted(hdir.glob("temp*_input")):
                raw = read_text(tfile).strip()
                if not raw:
                    continue
                try:
                    temp_c = round(int(raw) / 1000.0, 1)
                except ValueError:
                    continue
                label_file = tfile.with_name(tfile.name.replace("_input", "_label"))
                label = read_text(label_file).strip()
                key = f"{name}:{label}" if label else f"{name}:{tfile.stem}"
                if key in sensors:
                    key = f"{hdir.name}:{key}"
                sensors[key] = temp_c

    tz_root = Path("/sys/class/thermal")
    if tz_root.is_dir():
        for zdir in sorted(tz_root.glob("thermal_zone*")):
            ztype = read_text(zdir / "type").strip() or zdir.name
            raw = read_text(zdir / "temp").strip()
            if not raw:
                continue
            try:
                temp_c = round(int(raw) / 1000.0, 1)
            except ValueError:
                continue
            sensors.setdefault(f"tz:{ztype}", temp_c)

    def _pick(prefixes: tuple[str, ...]) -> Optional[float]:
        for pref in prefixes:
            for k, v in sensors.items():
                if k == pref or k.startswith(pref + ":"):
                    return v
        return None

    cpu_temp = _pick(("k10temp", "coretemp", "zenpower", "acpitz", "tz:acpitz", "tz:x86_pkg_temp"))
    if cpu_temp is None:
        cpu_temp = sensors.get("tz:thermal_zone0")
    nvme_temp = _pick(("nvme",))

    return {
        "cpu_temp_c": cpu_temp,
        "nvme_temp_c": nvme_temp,
        "sensors": sensors,
    }


def read_cpu_freq_info() -> dict:
    """Liest CPU-Governor, aktuellen/maximalen Takt, Boost-Status und Last."""
    gov = read_text(Path("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor")).strip() or None
    cur_raw = read_text(Path("/sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq")).strip()
    max_raw = read_text(Path("/sys/devices/system/cpu/cpu0/cpufreq/scaling_max_freq")).strip()
    cur_mhz = round(int(cur_raw) / 1000.0, 1) if cur_raw.isdigit() else None
    max_mhz = round(int(max_raw) / 1000.0, 1) if max_raw.isdigit() else None

    amd_boost_raw = read_text(Path("/sys/devices/system/cpu/cpufreq/boost")).strip()
    amd_boost = (amd_boost_raw == "1") if amd_boost_raw in ("0", "1") else None

    intel_no_turbo_raw = read_text(Path("/sys/devices/system/cpu/intel_pstate/no_turbo")).strip()
    intel_no_turbo = (intel_no_turbo_raw == "1") if intel_no_turbo_raw in ("0", "1") else None

    ncpu = os.cpu_count() or 1
    try:
        load1 = os.getloadavg()[0] / ncpu
    except OSError:
        load1 = 0.0

    return {
        "governor": gov,
        "cur_mhz": cur_mhz,
        "max_mhz": max_mhz,
        "amd_boost": amd_boost,
        "intel_no_turbo": intel_no_turbo,
        "load1_per_cpu": round(load1, 3),
        "ncpu": ncpu,
    }


def read_cgroup_limits(
    cgroup_proc_path: Path = Path("/proc/self/cgroup"),
    cgroup_fs_root: Path = Path("/sys/fs/cgroup"),
) -> dict:
    """Liest Cgroup-v2-Limits (cpu.max, memory.max) und Prozess-Niceness."""
    ncpu = os.cpu_count() or 1
    try:
        nice_val: Optional[int] = os.nice(0)
    except OSError:
        nice_val = None

    rel_path = ""
    raw_cg = read_text(cgroup_proc_path)
    for line in raw_cg.splitlines():
        parts = line.split(":", 2)
        if len(parts) == 3 and parts[0] == "0":
            rel_path = parts[2].strip()
            break

    cpu_quota_cpus: Optional[float] = None
    memory_max_mb: Optional[float] = None

    if rel_path:
        cur = cgroup_fs_root / rel_path.lstrip("/")
        # Cgroup-v2-Hierarchie bis zur Wurzel ablaufen, da Limits auch auf Eltern-Slices liegen koennen.
        while True:
            if cpu_quota_cpus is None:
                cmax = read_text(cur / "cpu.max").strip().split()
                if len(cmax) == 2 and cmax[0] != "max":
                    try:
                        quota = int(cmax[0])
                        period = int(cmax[1])
                        if period > 0:
                            cpu_quota_cpus = round(quota / period, 2)
                    except ValueError:
                        pass
            if memory_max_mb is None:
                mmax = read_text(cur / "memory.max").strip()
                if mmax and mmax != "max" and mmax.isdigit():
                    memory_max_mb = round(int(mmax) / (1024.0 * 1024.0), 1)
            if cur == cgroup_fs_root or cur.parent == cur:
                break
            cur = cur.parent

    return {
        "ncpu": ncpu,
        "cpu_quota_cpus": cpu_quota_cpus,
        "cgroup_memory_max_mb": memory_max_mb,
        "nice_level": nice_val,
    }


def mount_info(path: Path) -> dict[str, str]:
    """Ermittelt Dateisystemtyp, Geraet und Mount-Optionen fuer einen Pfad."""
    target = path
    while not target.exists() and target.parent != target:
        target = target.parent
    q = shlex.quote(str(target))
    fstype = _sh(f"findmnt -no FSTYPE -T {q} 2>/dev/null") or _sh(f"stat -f -c %T {q} 2>/dev/null")
    return {
        "fstype": fstype,
        "source": _sh(f"findmnt -no SOURCE -T {q} 2>/dev/null"),
        "options": _sh(f"findmnt -no OPTIONS -T {q} 2>/dev/null"),
    }


def fsync_probe(directory: Path, n: int = 80) -> dict:
    """Misst die echte fsync-Latenz im Messverzeichnis (overwrite + append)."""
    directory.mkdir(parents=True, exist_ok=True)
    out: dict = {}
    for mode in ("overwrite", "append"):
        p = directory / f".fsync_probe_{mode}_{os.getpid()}"
        lat: list[int] = []
        fd = os.open(str(p), os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
        try:
            for i in range(n):
                os.pwrite(fd, os.urandom(4096), 0 if mode == "overwrite" else i * 4096)
                t = time.perf_counter_ns()
                os.fsync(fd)
                lat.append(time.perf_counter_ns() - t)
        finally:
            os.close(fd)
            try:
                p.unlink()
            except OSError:
                pass
        lat.sort()
        out[mode] = {
            "min_us": round(lat[0] / 1e3, 2),
            "median_us": round(lat[len(lat) // 2] / 1e3, 2),
            "p99_us": round(lat[min(len(lat) - 1, int(len(lat) * 0.99))] / 1e3, 2),
        }
    out.update(mount_info(directory))
    out["eatmydata"] = "eatmydata" in os.environ.get("LD_PRELOAD", "")
    return out


def fsync_is_effective(probe: dict, min_us: float = FSYNC_MIN_US) -> tuple[bool, str]:
    """Prueft, ob fsync auf dem Zielmedium physisch wirksam ist."""
    why: list[str] = []
    if probe.get("fstype") in FAST_FS_TYPES:
        why.append(f"Dateisystem {probe['fstype']}")
    if probe.get("eatmydata"):
        why.append("LD_PRELOAD eatmydata")
    med = probe.get("append", {}).get("median_us", 0.0)
    if med < min_us:
        why.append(f"fsync-Median {med:.1f} us < {min_us:g} us")
    return (not why), "; ".join(why)


def probe_swap_activity(duration_sec: float = 1.0) -> dict:
    """Misst Swap-I/O-Aktivitaet (pswpin/pswpout) ueber ein kurzes Zeitfenster."""
    before = read_vmstat()
    if duration_sec > 0:
        time.sleep(duration_sec)
    after = read_vmstat()
    mem = read_meminfo()
    pin = max(0, after["pswpin"] - before["pswpin"])
    pout = max(0, after["pswpout"] - before["pswpout"])
    maj = max(0, after["pgmajfault"] - before["pgmajfault"])
    return {
        "duration_sec": duration_sec,
        "swap_used_mb": mem["swap_used_mb"],
        "swap_in_pages": pin,
        "swap_out_pages": pout,
        "swap_io_pages": pin + pout,
        "major_faults": maj,
        "active_thrashing": (pin + pout) > 0,
    }


def compute_safe_build_jobs(
    ncpu: int,
    mem_avail_gib: float,
    max_cap: Optional[int] = None,
) -> int:
    """Berechnet sicheres CARGO_BUILD_JOBS (~3.5 GiB je LTO-Linkjob)."""
    if mem_avail_gib <= 0:
        return 1
    jobs = max(1, min(max(1, ncpu), int(mem_avail_gib // 3.5)))
    if max_cap is not None and max_cap > 0:
        jobs = min(jobs, max_cap)
    return max(1, jobs)


def detect_recommended_profile(
    mem_total_mb: float,
    mem_avail_mb: float,
    ncpu: int,
    cpu_temp_c: Optional[float],
) -> tuple[str, list[str]]:
    """Empfiehlt auf Basis der Hardware das geeignete Profil ('laptop' vs 'standard')."""
    reasons: list[str] = []
    if mem_total_mb and mem_total_mb <= 12288:
        reasons.append(f"Gesamt-RAM {mem_total_mb / 1024:.1f} GiB <= 12 GiB")
    if mem_avail_mb and mem_avail_mb < 6144:
        reasons.append(f"MemAvailable {mem_avail_mb / 1024:.1f} GiB < 6 GiB")
    if cpu_temp_c is not None and cpu_temp_c >= 75.0:
        reasons.append(f"CPU-Temperatur {cpu_temp_c:.1f} C >= 75 C")
    if ncpu <= 8 and not reasons and mem_total_mb <= 16384:
        reasons.append(f"Desktop/Mobil-Hardware ({ncpu} vCPUs)")
    profile = "laptop" if reasons else "standard"
    return profile, reasons


def thermal_cooldown(
    target_c: float = 82.0,
    max_wait_sec: float = 90.0,
    poll_sec: float = 3.0,
) -> dict:
    """Wartet vor Messschritten, bis die CPU-Temperatur unter target_c faellt."""
    therm = read_thermal_sensors()
    start_c = therm.get("cpu_temp_c")
    if start_c is None:
        return {
            "sensor_available": False,
            "start_c": None,
            "end_c": None,
            "waited_sec": 0.0,
            "cooled_down": True,
        }
    if start_c <= target_c or max_wait_sec <= 0:
        return {
            "sensor_available": True,
            "start_c": start_c,
            "end_c": start_c,
            "waited_sec": 0.0,
            "cooled_down": start_c <= target_c,
        }
    t0 = time.monotonic()
    cur_c = start_c
    while time.monotonic() - t0 < max_wait_sec:
        time.sleep(min(poll_sec, max(0.1, max_wait_sec - (time.monotonic() - t0))))
        cur_c = read_thermal_sensors().get("cpu_temp_c")
        if cur_c is None or cur_c <= target_c:
            break
    waited = round(time.monotonic() - t0, 1)
    end_c = cur_c if cur_c is not None else start_c
    return {
        "sensor_available": True,
        "start_c": start_c,
        "end_c": end_c,
        "waited_sec": waited,
        "cooled_down": end_c <= target_c,
    }


def target_disk_breakdown(target_dir: Path, timeout: int = 15) -> list[tuple[str, float]]:
    """Listet Unterverzeichnisse in target_dir mit Groesse in MiB (absteigend)."""
    if not target_dir.is_dir():
        return []
    entries: list[tuple[str, float]] = []
    try:
        p = subprocess.run(
            ["du", "-sk", "--max-depth=1", str(target_dir)],
            capture_output=True,
            text=True,
            timeout=timeout,
        )
        if p.returncode == 0 or p.stdout:
            for line in p.stdout.splitlines():
                parts = line.split("\t", 1)
                if len(parts) != 2 or not parts[0].strip().isdigit():
                    continue
                sub = Path(parts[1].strip())
                if sub.resolve() == target_dir.resolve():
                    continue
                entries.append((sub.name, round(int(parts[0].strip()) / 1024.0, 1)))
    except (subprocess.SubprocessError, OSError):
        return []
    entries.sort(key=lambda kv: -kv[1])
    return entries


class TelemetryWindow:
    """Erfasst Vorher-/Nachher-Hardwaretelemetrie rund um einen Messschritt."""

    def __init__(self) -> None:
        self._before: Optional[dict] = None

    def start(self) -> None:
        self._before = {
            "vmstat": read_vmstat(),
            "mem": read_meminfo(),
            "therm": read_thermal_sensors(),
            "cpu": read_cpu_freq_info(),
            "psi": read_memory_pressure(),
        }

    def finish(
        self,
        temp_peak_c: Optional[float] = None,
        mem_avail_min_mb: Optional[float] = None,
    ) -> dict:
        if self._before is None:
            self.start()
        assert self._before is not None
        vm_b = self._before["vmstat"]
        mem_b = self._before["mem"]
        th_b = self._before["therm"]
        cpu_b = self._before["cpu"]
        psi_b = self._before.get("psi")

        vm_a = read_vmstat()
        mem_a = read_meminfo()
        th_a = read_thermal_sensors()
        cpu_a = read_cpu_freq_info()
        psi_a = read_memory_pressure()
        cg = read_cgroup_limits()

        t_before = th_b.get("cpu_temp_c")
        t_after = th_a.get("cpu_temp_c")
        temps = [t for t in (t_before, t_after, temp_peak_c) if t is not None]
        t_peak = max(temps) if temps else None

        m_before = mem_b["mem_available_mb"]
        m_after = mem_a["mem_available_mb"]
        m_candidates = [m for m in (m_before, m_after, mem_avail_min_mb) if m is not None and m > 0]
        m_min = min(m_candidates) if m_candidates else m_after

        pin = max(0, vm_a["pswpin"] - vm_b["pswpin"])
        pout = max(0, vm_a["pswpout"] - vm_b["pswpout"])
        maj = max(0, vm_a["pgmajfault"] - vm_b["pgmajfault"])

        def _psi_val(snap: Optional[dict], kind: str, key: str) -> Optional[float | int]:
            if not snap or kind not in snap:
                return None
            return snap[kind].get(key)

        some_tot_b = _psi_val(psi_b, "some", "total")
        some_tot_a = _psi_val(psi_a, "some", "total")
        full_tot_b = _psi_val(psi_b, "full", "total")
        full_tot_a = _psi_val(psi_a, "full", "total")

        return {
            "swap_in_pages": pin,
            "swap_out_pages": pout,
            "swap_io_pages": pin + pout,
            "major_faults": maj,
            "temp_before_c": t_before,
            "temp_peak_c": t_peak,
            "temp_after_c": t_after,
            "freq_before_mhz": cpu_b.get("cur_mhz"),
            "freq_after_mhz": cpu_a.get("cur_mhz"),
            "governor": cpu_a.get("governor") or cpu_b.get("governor"),
            "amd_boost": cpu_a.get("amd_boost"),
            "load_before": cpu_b.get("load1_per_cpu"),
            "load_after": cpu_a.get("load1_per_cpu"),
            "ncpu": cg.get("ncpu"),
            "cpu_quota_cpus": cg.get("cpu_quota_cpus"),
            "cgroup_memory_max_mb": cg.get("cgroup_memory_max_mb"),
            "nice_level": cg.get("nice_level"),
            "mem_avail_before_mb": m_before,
            "mem_avail_min_mb": round(m_min, 1),
            "mem_avail_after_mb": m_after,
            "swap_used_before_mb": mem_b["swap_used_mb"],
            "swap_used_after_mb": mem_a["swap_used_mb"],
            "psi_mem_some_avg10": _psi_val(psi_a, "some", "avg10"),
            "psi_mem_full_avg10": _psi_val(psi_a, "full", "avg10"),
            "psi_mem_some_total_delta": (
                max(0, int(some_tot_a) - int(some_tot_b))
                if some_tot_a is not None and some_tot_b is not None
                else None
            ),
            "psi_mem_full_total_delta": (
                max(0, int(full_tot_a) - int(full_tot_b))
                if full_tot_a is not None and full_tot_b is not None
                else None
            ),
        }


def grade_quality(
    summary: dict,
    *,
    is_durability: bool,
    durability_valid: bool,
    thermal_throttle_c: float = 88.0,
    load_max: float = 0.35,
    cv_pct: Optional[float] = None,
) -> tuple[str, list[str], list[str]]:
    """Bewertet einen Messschritt ehrlich als CLEAN, UNGEPRUEFT (nicht belegbar), DEGRADED oder INVALID."""
    invalid_reasons: list[str] = []
    degraded_reasons: list[str] = []
    unverifiable: list[str] = []
    notes: list[str] = []

    if is_durability and not durability_valid:
        invalid_reasons.append("fsync im Messverzeichnis wirkungslos (Zahlen sind Obergrenzen)")

    swap_io = int(summary.get("swap_io_pages") or 0)
    invalid_reasons.extend(hygiene.swap_gate(swap_io))

    thermal_invalid, thermal_degraded = hygiene.thermal_gate(
        summary.get("temp_start_c"), summary.get("temp_peak_c")
    )
    invalid_reasons.extend(thermal_invalid)
    degraded_reasons.extend(thermal_degraded)
    if "amd_boost" in summary or "intel_no_turbo" in summary:
        for reason in hygiene.turbo_gate(summary.get("amd_boost"), summary.get("intel_no_turbo")):
            (unverifiable if hygiene.is_unverifiable(reason) else degraded_reasons).append(reason)

    load_before = summary.get("load_before")
    if load_before is not None and load_before > load_max:
        degraded_reasons.append(f"Host-Last vor Messung {load_before:.2f}/CPU > {load_max:.2f}")

    if cv_pct is not None and cv_pct > 30.0:
        degraded_reasons.append(f"hohe Streuung CV={cv_pct:.1f}% > 30%")

    quota_cpus = summary.get("cpu_quota_cpus")
    ncpu = int(summary.get("ncpu") or os.cpu_count() or 1)
    if quota_cpus is not None and float(quota_cpus) < float(ncpu):
        degraded_reasons.append(f"Cgroup CPU-Quota aktiv ({quota_cpus:g}/{ncpu} CPUs)")

    nice_lvl = summary.get("nice_level")
    if nice_lvl is not None and int(nice_lvl) > 0:
        degraded_reasons.append(f"Prozess-Prioritaet abgesenkt (nice={int(nice_lvl)})")

    swap_used_before = float(summary.get("swap_used_before_mb") or 0.0)
    if swap_used_before > 1.0 and swap_io == 0:
        notes.append(f"ruhender Desktop-Swap ({swap_used_before:.0f} MiB belegt, 0 Seiten I/O)")

    gov = summary.get("governor")
    if gov and gov != "performance":
        notes.append(f"Governor={gov}")

    if invalid_reasons:
        return "INVALID", invalid_reasons + degraded_reasons + unverifiable, notes
    if degraded_reasons:
        return "DEGRADED", degraded_reasons + unverifiable, notes
    if unverifiable:
        return "UNGEPRUEFT", unverifiable, notes
    return "CLEAN", [], notes


# Status, die einen Messschritt rot macht (Exit != 0). INVALID zaehlt dazu:
# eine Messung unter ungueltigen Bedingungen ist kein PASS.
RED_STATUSES = ("FAIL", "TIMEOUT", "ABGEBROCHEN", "INVALID")


def resolve_step_status(status: str, quality: str) -> str:
    """Ein INVALID-Lauf wird nie als PASS/PARTIAL/INFO gefuehrt."""
    if quality == "INVALID" and status in ("PASS", "PARTIAL", "INFO"):
        return "INVALID"
    return status
