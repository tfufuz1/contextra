"""Prozesssteuerung, Ressourcen-Watchdog und atomare Datei-Ausgabe."""

from __future__ import annotations

import csv
import io
import os
import shutil
import signal
import subprocess
import sys
import time
from pathlib import Path
from typing import Optional

from .hardware import read_meminfo, read_thermal_sensors, read_vmstat
from .workspace import sanitize_paths

try:
    import resource
except ImportError:
    resource = None  # type: ignore[assignment]


class SignalAbort(BaseException):
    """Kontrollierter Abbruch bei SIGTERM/SIGHUP mit geordneter Finalisierung."""

    def __init__(self, signum: int):
        try:
            self.signame = signal.Signals(signum).name
        except ValueError:
            self.signame = f"SIG{signum}"
        self.signum = signum
        super().__init__(self.signame)


def install_signal_handlers() -> list:
    """Registriert SIGTERM/SIGHUP-Handler und gibt die alten Handler zurueck."""

    def _handler(signum: int, _frame) -> None:
        raise SignalAbort(signum)

    saved = []
    for sig_name in ("SIGTERM", "SIGHUP"):
        sig = getattr(signal, sig_name, None)
        if sig is not None:
            saved.append((sig, signal.getsignal(sig)))
            signal.signal(sig, _handler)
    return saved


def restore_signal_handlers(saved: list) -> None:
    """Stellt zuvor gesicherte Signal-Handler wieder her."""
    for sig, old_handler in saved:
        try:
            signal.signal(sig, old_handler)
        except (ValueError, OSError):
            pass


def write_atomic(path: Path, content: str) -> None:
    """Schreibt eine Datei atomar via Temp-Datei, flush+fsync und os.replace."""
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_name(f".{path.name}.tmp.{os.getpid()}")
    try:
        with open(tmp, "w", encoding="utf-8") as fh:
            fh.write(content)
            fh.flush()
            os.fsync(fh.fileno())
        os.replace(tmp, path)
    finally:
        if tmp.exists():
            try:
                tmp.unlink()
            except OSError:
                pass


def write_json_atomic(path: Path, payload, root: Optional[Path] = None) -> None:
    """Serialisiert JSON und schreibt es optional pfad-sanitisiert atomar."""
    import json

    txt = json.dumps(payload, indent=2, ensure_ascii=False, default=str)
    if root is not None:
        txt = sanitize_paths(txt, root)
    write_atomic(path, txt)


def write_csv_atomic(
    path: Path,
    header: list,
    rows: list,
    root: Optional[Path] = None,
) -> None:
    """Schreibt CSV atomar und optional pfad-sanitisiert."""
    sio = io.StringIO()
    w = csv.writer(sio)
    w.writerow(header)
    w.writerows(rows)
    txt = sio.getvalue()
    if root is not None:
        txt = sanitize_paths(txt, root)
    write_atomic(path, txt)


def wrap_command(
    cmd: list[str],
    *,
    cpu_affinity: Optional[str] = None,
    nice_level: Optional[int] = None,
    ionice_idle: bool = False,
) -> list[str]:
    """Kapselt einen Befehl optional mit taskset, nice und ionice."""
    prefix: list[str] = []
    if cpu_affinity and shutil.which("taskset"):
        prefix += ["taskset", "-c", str(cpu_affinity)]
    if nice_level is not None and shutil.which("nice"):
        prefix += ["nice", "-n", str(nice_level)]
    if ionice_idle and shutil.which("ionice"):
        prefix += ["ionice", "-c", "3"]
    return prefix + list(cmd)


class RunResult:
    """Ergebnis eines ueberwachten Kindprozess-Laufs."""

    def __init__(self) -> None:
        self.rc: Optional[int] = None
        self.timeout = False
        self.mem_exceeded = False
        self.low_mem_abort = False
        self.swap_thrash_abort = False
        self.mem_avail_at_abort_mb: Optional[float] = None
        self.swap_io_pages = 0
        self.thermal_abort = False
        self.temp_at_abort_c: Optional[float] = None
        self.thermal_pauses = 0
        self.thermal_pause_sec = 0.0
        self.wall = 0.0
        self.user = 0.0
        self.sys = 0.0
        self.rss_mb = 0.0
        self.temp_peak_c: Optional[float] = None
        self.mem_avail_min_mb: Optional[float] = None


def session_pids(sid: int) -> list[int]:
    """Alle Prozesse der Sitzung `sid`.

    Der Kindprozess startet mit eigener Sitzung. Enkel koennen die Prozessgruppe wechseln (`cargo nextest`
    gibt jedem Test eine eigene), die Sitzung behalten sie. Nur so erfassen Limit, Pause und Abbruch alle.
    """
    out = []
    try:
        names = os.listdir("/proc")
    except OSError:
        return out
    for n in names:
        if not n.isdigit():
            continue
        try:
            st = Path(f"/proc/{n}/stat").read_text(errors="replace")
            if int(st.rsplit(")", 1)[1].split()[3]) == sid:
                out.append(int(n))
        except (OSError, ValueError, IndexError):
            continue
    return out


def signal_tree(sid: int, sig: int) -> None:
    """Sendet `sig` an Prozessgruppe und ganze Sitzung; zweiter Durchgang fuer gerade gestartete Enkel."""
    try:
        os.killpg(sid, sig)
    except (ProcessLookupError, PermissionError):
        pass
    sent: set[int] = {sid}
    for _ in range(2):
        for pid in session_pids(sid):
            if pid in sent:
                continue
            sent.add(pid)
            try:
                os.kill(pid, sig)
            except (ProcessLookupError, PermissionError):
                pass


def group_rss_mb(sid: int) -> float:
    """Summe des residenten Speichers aller Prozesse der Sitzung (MiB)."""
    try:
        page = os.sysconf("SC_PAGE_SIZE")
    except (OSError, ValueError):
        return 0.0
    total = 0
    for n in session_pids(sid):
        try:
            total += int(Path(f"/proc/{n}/statm").read_text(errors="replace").split()[1])
        except (OSError, ValueError, IndexError):
            continue
    return total * page / 1048576.0


def kill_group(p: subprocess.Popen):
    """Beendet die ganze Sitzung erst sanft (SIGTERM), dann hart (SIGKILL)."""
    ru = None
    for sig in (signal.SIGTERM, signal.SIGKILL):
        signal_tree(p.pid, sig)
        signal_tree(p.pid, signal.SIGCONT)  # angehaltene Prozesse nehmen SIGTERM sonst nicht an
        t_end = time.monotonic() + 15.0
        while time.monotonic() < t_end:
            try:
                pid, _status, ru = os.wait4(p.pid, os.WNOHANG)
            except ChildProcessError:
                signal_tree(p.pid, signal.SIGKILL)
                return ru
            if pid == p.pid:
                signal_tree(p.pid, signal.SIGKILL)
                return ru
            time.sleep(0.1)
    return ru


def _child_limits(mem_limit_mb: float = 0.0) -> None:
    """Hebt RLIMIT_MEMLOCK auf hard an und setzt optional RLIMIT_AS."""
    if resource is not None:
        try:
            _soft, hard = resource.getrlimit(resource.RLIMIT_MEMLOCK)
            resource.setrlimit(resource.RLIMIT_MEMLOCK, (hard, hard))
        except (ValueError, OSError):
            pass
        if mem_limit_mb > 0:
            try:
                _soft, hard = resource.getrlimit(resource.RLIMIT_AS)
                requested = int(mem_limit_mb * 1024 * 1024)
                limit = min(requested, hard) if hard != resource.RLIM_INFINITY else requested
                resource.setrlimit(resource.RLIMIT_AS, (limit, limit))
            except (ValueError, OSError) as exc:
                raise RuntimeError(f"cannot enforce address-space limit: {exc}") from exc


def run_proc_monitored(
    cmd: list[str],
    cwd: Path,
    env: dict[str, str],
    fh,
    timeout: int,
    mem_limit_mb: float = 0.0,
    hard_mem_limit: bool = False,
    sample_sensors: bool = True,
    min_mem_avail_mb: float = 0.0,
    heartbeat_cb=None,
    heartbeat_interval_sec: float = 10.0,
    thermal_pause_c: float = 0.0,
    thermal_resume_c: float = 0.0,
    thermal_abort_c: float = 0.0,
    allow_thermal_pause: bool = True,
    thermal_pause_max_sec: float = 900.0,
    swap_thrash_limit: int = 0,
    swap_thrash_mem_mb: float = 1536.0,
) -> RunResult:
    """Startet cmd in eigener Prozessgruppe, ueberwacht RSS, Timeout, Swap-Thrashing und optional Thermik."""
    r = RunResult()
    t0 = time.monotonic()
    vm_start = read_vmstat() if swap_thrash_limit > 0 else {"pswpin": 0, "pswpout": 0}
    prev_vm = vm_start
    thrash_streak = 0
    try:
        p = subprocess.Popen(
            cmd,
            cwd=cwd,
            env=env,
            stdout=fh,
            stderr=subprocess.STDOUT,
            start_new_session=True,
            preexec_fn=(lambda: _child_limits(mem_limit_mb if hard_mem_limit else 0.0))
            if resource is not None
            else None,
        )
    except FileNotFoundError as e:
        fh.write(f"Befehl nicht gefunden: {e}\n")
        r.rc = 127
        return r
    except subprocess.SubprocessError as e:
        fh.write(f"Kindprozess-Limits konnten nicht gesetzt werden: {e}\n")
        r.rc = 125
        return r

    peak_rss = 0.0
    next_watch = 0.0
    next_heartbeat = t0 + max(0.5, float(heartbeat_interval_sec)) if heartbeat_cb else float("inf")
    hot_streak = 0
    paused = False
    pause_start = 0.0
    pause_deadline = 0.0
    try:
        while True:
            pid, status, ru = os.wait4(p.pid, os.WNOHANG)
            if pid == p.pid:
                r.rc = os.waitstatus_to_exitcode(status)
                signal_tree(p.pid, signal.SIGKILL)  # Nachzuegler wuerden die naechste Messung stoeren
                r.user, r.sys = ru.ru_utime, ru.ru_stime
                r.rss_mb = max(
                    peak_rss,
                    ru.ru_maxrss / (1048576.0 if sys.platform == "darwin" else 1024.0),
                )
                break
            now = time.monotonic()
            pause_sec = r.thermal_pause_sec + (now - pause_start if paused else 0.0)
            if now - t0 - pause_sec > timeout:  # Pausenzeit zaehlt nicht als Laufzeit
                ru = kill_group(p)
                if p.returncode is None:
                    p.returncode = -signal.SIGKILL
                r.timeout = True
                if ru:
                    r.user, r.sys = ru.ru_utime, ru.ru_stime
                r.rss_mb = max(
                    peak_rss,
                    (ru.ru_maxrss / (1048576.0 if sys.platform == "darwin" else 1024.0))
                    if ru
                    else 0.0,
                )
                break
            if heartbeat_cb is not None and now >= next_heartbeat:
                next_heartbeat = now + max(0.5, float(heartbeat_interval_sec))
                try:
                    heartbeat_cb()
                except Exception:
                    pass
            if now >= next_watch:
                next_watch = now + 1.0
                cur = group_rss_mb(p.pid)
                peak_rss = max(peak_rss, cur)
                m_av = read_meminfo().get("mem_available_mb")
                if m_av is not None and m_av > 0:
                    r.mem_avail_min_mb = (
                        m_av if r.mem_avail_min_mb is None else min(r.mem_avail_min_mb, m_av)
                    )
                t_c = None
                if sample_sensors or thermal_pause_c > 0 or thermal_abort_c > 0:
                    t_c = read_thermal_sensors().get("cpu_temp_c")
                    if t_c is not None:
                        r.temp_peak_c = t_c if r.temp_peak_c is None else max(r.temp_peak_c, t_c)
                if paused:
                    resume_target = thermal_resume_c if thermal_resume_c > 0 else max(0.0, thermal_pause_c - 6.0)
                    expired = now >= pause_deadline
                    if expired and t_c is not None and t_c >= thermal_pause_c:
                        # Weiterlaufen wuerde nur heisse, gedrosselte Werte liefern.
                        fh.write(f"\n# [THERMAL] Abbruch: nach {now - pause_start:.0f} s Pause noch {t_c:.1f} C\n")
                        fh.flush()
                        kill_group(p)
                        if p.returncode is None:
                            p.returncode = -signal.SIGKILL
                        r.thermal_pause_sec += now - pause_start
                        r.thermal_abort = True
                        r.temp_at_abort_c = t_c
                        r.rss_mb = max(peak_rss, cur)
                        break
                    if t_c is None or t_c <= resume_target or expired:
                        signal_tree(p.pid, signal.SIGCONT)
                        paused = False
                        r.thermal_pause_sec += now - pause_start
                        fh.write(f"\n# [THERMAL] Fortgesetzt bei {t_c} C nach {now - pause_start:.0f} s\n")
                        fh.flush()
                if not paused and thermal_abort_c > 0 and t_c is not None and t_c >= thermal_abort_c:
                    hot_streak += 1
                    if hot_streak >= 3:
                        ru = kill_group(p)
                        if p.returncode is None:
                            p.returncode = -signal.SIGKILL
                        r.thermal_abort = True
                        r.temp_at_abort_c = t_c
                        if ru:
                            r.user, r.sys = ru.ru_utime, ru.ru_stime
                        r.rss_mb = max(peak_rss, cur)
                        break
                else:
                    hot_streak = 0
                if (
                    not paused
                    and allow_thermal_pause
                    and thermal_pause_c > 0
                    and t_c is not None
                    and t_c >= thermal_pause_c
                    and hasattr(signal, "SIGSTOP")
                ):
                    signal_tree(p.pid, signal.SIGSTOP)
                    paused = True
                    r.thermal_pauses += 1
                    pause_start = now
                    pause_deadline = now + max(5.0, float(thermal_pause_max_sec))
                    fh.write(f"\n# [THERMAL] Pause bei {t_c:.1f} C >= {thermal_pause_c:.1f} C\n")
                    fh.flush()
                if swap_thrash_limit > 0:
                    cur_vm = read_vmstat()
                    delta_swap = max(0, cur_vm["pswpin"] - prev_vm["pswpin"]) + max(
                        0, cur_vm["pswpout"] - prev_vm["pswpout"]
                    )
                    r.swap_io_pages = max(
                        0, cur_vm["pswpin"] - vm_start["pswpin"]
                    ) + max(0, cur_vm["pswpout"] - vm_start["pswpout"])
                    prev_vm = cur_vm
                    if delta_swap >= swap_thrash_limit and (m_av is None or m_av < swap_thrash_mem_mb):
                        thrash_streak += 1
                    else:
                        thrash_streak = 0
                    if thrash_streak >= 2:
                        ru = kill_group(p)
                        if p.returncode is None:
                            p.returncode = -signal.SIGKILL
                        r.swap_thrash_abort = True
                        r.mem_avail_at_abort_mb = m_av
                        if ru:
                            r.user, r.sys = ru.ru_utime, ru.ru_stime
                        r.rss_mb = max(peak_rss, cur)
                        break
                if min_mem_avail_mb > 0 and m_av is not None and 0 < m_av < min_mem_avail_mb:
                    ru = kill_group(p)
                    if p.returncode is None:
                        p.returncode = -signal.SIGKILL
                    r.low_mem_abort = True
                    r.mem_avail_at_abort_mb = m_av
                    if ru:
                        r.user, r.sys = ru.ru_utime, ru.ru_stime
                    r.rss_mb = max(peak_rss, cur)
                    break
                if mem_limit_mb and cur > mem_limit_mb:
                    ru = kill_group(p)
                    if p.returncode is None:
                        p.returncode = -signal.SIGKILL
                    r.mem_exceeded = True
                    if ru:
                        r.user, r.sys = ru.ru_utime, ru.ru_stime
                    r.rss_mb = max(peak_rss, cur)
                    break
            time.sleep(0.1)
    except BaseException:  # auch fremde Abbruchklassen duerfen keine Kindprozesse zuruecklassen
        kill_group(p)
        raise
    r.wall = time.monotonic() - t0
    return r
