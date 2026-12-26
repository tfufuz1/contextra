#!/usr/bin/env python3
"""
bench_doctor.py - Hardware-, Thermik-, Swap-, Disk- und Toolchain-Preflight fuer Contextra.

Analysiert das aktuelle System (CPU, RAM, ruhender vs. aktiver Swap, Thermik,
Mountpoint + fsync-Latenz, Plattenplatz inkl. target/-Aufschluesselung und
verfuegbare Rust/Audit-Werkzeuge) und gibt konkrete Empfehlungen aus.
"""

from __future__ import annotations

import argparse
import json
import os
import platform
import shutil
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from bench_lib import hygiene  # noqa: E402
from bench_lib import (  # noqa: E402
    FSYNC_MIN_US,
    add_cargo_to_path,
    compute_safe_build_jobs,
    detect_recommended_profile,
    fsync_is_effective,
    fsync_probe,
    mount_info,
    probe_swap_activity,
    read_cpu_freq_info,
    read_meminfo,
    read_thermal_sensors,
    sanitize_paths,
    target_disk_breakdown,
    write_atomic,
)

try:
    import resource
except ImportError:
    resource = None  # type: ignore[assignment]


def _check_cmd(cmd: list[str], cwd: Path, env: dict[str, str], timeout: int = 10) -> tuple[bool, str]:
    try:
        p = subprocess.run(cmd, cwd=cwd, env=env, capture_output=True, text=True, timeout=timeout)
        txt = (p.stdout or p.stderr).strip().splitlines()
        return p.returncode == 0, (txt[0] if txt else f"rc={p.returncode}")
    except (subprocess.SubprocessError, OSError) as exc:
        return False, str(exc)


def collect_diagnostics(root: Path, data_dir: Path, probe_sec: float, fsync_min_us: float) -> dict:
    env = os.environ.copy()
    add_cargo_to_path(env)

    mem = read_meminfo()
    cpu = read_cpu_freq_info()
    therm = read_thermal_sensors()
    swap_act = probe_swap_activity(probe_sec)

    data_dir.mkdir(parents=True, exist_ok=True)
    mnt = mount_info(data_dir)
    try:
        fprobe = fsync_probe(data_dir, n=40)
        f_ok, f_why = fsync_is_effective(fprobe, min_us=fsync_min_us)
    except OSError as exc:
        fprobe = {"error": str(exc)}
        f_ok, f_why = False, str(exc)

    disk_root = shutil.disk_usage(root)
    disk_data = shutil.disk_usage(data_dir)
    target_dir = root / "target"
    target_top = target_disk_breakdown(target_dir)[:8]

    memlock = None
    if resource is not None:
        soft, hard = resource.getrlimit(resource.RLIMIT_MEMLOCK)
        memlock = {"soft": soft, "hard": hard}

    tools_status = {}
    checks = {
        "rustc": ["rustc", "--version"],
        "cargo": ["cargo", "--version"],
        "nightly_miri": ["cargo", "+nightly", "miri", "--version"],
        "cargo_nextest": ["cargo", "nextest", "--version"],
        "cargo_deny": ["cargo", "deny", "--version"],
        "cargo_audit": ["cargo", "audit", "--version"],
        "cargo_fuzz": ["cargo", "fuzz", "--version"],
        "strace": ["strace", "-V"],
        "perf": ["perf", "--version"],
        "taskset": ["taskset", "--version"],
        "ionice": ["ionice", "--version"],
    }
    for name, cmd in checks.items():
        ok, info = _check_cmd(cmd, root, env)
        tools_status[name] = {"available": ok, "info": info}

    inv_ok, inv_info = _check_cmd(
        [sys.executable, str(root / "tools" / "checks" / "bench_inventory_gate.py")],
        root,
        env,
        timeout=20,
    )
    tools_status["bench_inventory_gate"] = {"available": inv_ok, "info": inv_info}

    rec_profile, rec_reasons = detect_recommended_profile(
        mem["mem_total_mb"],
        mem["mem_available_mb"],
        cpu["ncpu"],
        therm.get("cpu_temp_c"),
    )
    safe_jobs = compute_safe_build_jobs(cpu["ncpu"], mem["mem_available_mb"] / 1024.0)
    mem_limit_gib = round(min(4.5, max(2.0, (mem["mem_total_mb"] / 1024.0) * 0.65)), 1)

    issues: list[str] = []
    warnings: list[str] = []
    if not f_ok:
        issues.append(f"fsync auf {data_dir} unwirksam: {f_why}")
    if swap_act["active_thrashing"]:
        warnings.append(
            f"aktives Swap-I/O erkannt ({swap_act['swap_io_pages']} Seiten in {probe_sec:.1f}s)"
        )
    elif mem["swap_used_mb"] > 1.0:
        warnings.append(
            f"Swap belegt ({mem['swap_used_mb']:.0f} MiB), aber ruhend (0 Seiten I/O in {probe_sec:.1f}s)"
        )
    t_invalid, t_degraded = hygiene.thermal_gate(therm.get("cpu_temp_c"), therm.get("cpu_temp_c"))
    issues.extend(t_invalid)
    warnings.extend(t_degraded)
    if therm.get("cpu_temp_c") is not None and therm["cpu_temp_c"] >= hygiene.THERMAL_PAUSE_C:
        warnings.append(f"CPU-Temperatur hoch ({therm['cpu_temp_c']:.1f} C) -> thermisches Cooldown nutzen")
    issues.extend(hygiene.swap_gate(swap_act.get("swap_io_pages")))
    warnings.extend(hygiene.turbo_gate(cpu.get("amd_boost"), cpu.get("intel_no_turbo")))
    if not hygiene.turbo_writable():
        warnings.append("Turbo-Schalter nicht beschreibbar (Boost/no_turbo nur pruefbar, nicht setzbar)")
    warnings.extend(hygiene.swap_limit_gate(hygiene.cgroup_swap_max()))
    if disk_root.free / (2**30) < 15.0:
        warnings.append(
            f"nur {disk_root.free / (2**30):.1f} GiB frei auf {root}; target/debug ggf. bereinigen"
        )
    if memlock and memlock["hard"] != getattr(resource, "RLIM_INFINITY", -1) and memlock["hard"] < 256 * 2**20:
        warnings.append(
            f"RLIMIT_MEMLOCK hard={memlock['hard'] // 1024} KiB (Compliance-mlock in sys_bench kann scheitern)"
        )

    return {
        "host": platform.platform(),
        "memory": mem,
        "cpu": cpu,
        "thermal": therm,
        "swap_activity": swap_act,
        "mount": mnt,
        "fsync_probe": fprobe,
        "fsync_effective": f_ok,
        "fsync_reason": f_why,
        "disk_free_gb": {
            "repo": round(disk_root.free / (2**30), 2),
            "data_dir": round(disk_data.free / (2**30), 2),
        },
        "target_top_mib": target_top,
        "memlock": memlock,
        "tools": tools_status,
        "recommendation": {
            "profile": rec_profile,
            "reasons": rec_reasons,
            "cargo_build_jobs": safe_jobs,
            "mem_limit_gib": mem_limit_gib,
        },
        "issues": issues,
        "warnings": warnings,
    }


def format_report(diag: dict, root: Path, data_dir: Path) -> str:
    mem = diag["memory"]
    cpu = diag["cpu"]
    therm = diag["thermal"]
    sw = diag["swap_activity"]
    rec = diag["recommendation"]
    fp = diag["fsync_probe"]
    lines = [
        "=== Contextra Hardware- & Messumgebungs-Diagnose ===",
        f"Host:          {diag['host']}",
        f"CPU:           {cpu['ncpu']} CPUs | Governor={cpu['governor']} | Takt={cpu['cur_mhz']} / {cpu['max_mhz']} MHz | Load1/CPU={cpu['load1_per_cpu']}",
        f"Thermik:       CPU={therm.get('cpu_temp_c')} C | NVMe={therm.get('nvme_temp_c')} C",
        f"RAM:           Total={mem['mem_total_mb']:.0f} MiB | Verfuegbar={mem['mem_available_mb']:.0f} MiB",
        f"Swap:          Belegt={mem['swap_used_mb']:.0f} MiB | Live-I/O={sw['swap_io_pages']} Seiten in {sw['duration_sec']:.1f}s (Thrashing={sw['active_thrashing']})",
        f"Messmedium:    {data_dir} | fstype={diag['mount'].get('fstype')} ({diag['mount'].get('source')})",
        f"fsync-Probe:   wirksam={diag['fsync_effective']} | append_median={fp.get('append', {}).get('median_us', '?')} us ({diag['fsync_reason'] or 'ok'})",
        f"Plattenplatz:  Repo frei={diag['disk_free_gb']['repo']} GiB | DataDir frei={diag['disk_free_gb']['data_dir']} GiB",
    ]
    if diag["target_top_mib"]:
        top_str = ", ".join(f"{name}={mib:.0f} MiB" for name, mib in diag["target_top_mib"][:5])
        lines.append(f"target/ Top:   {top_str}")
    lines.append("")
    lines.append("=== Werkzeuge ===")
    for name, st in diag["tools"].items():
        tag = "OK  " if st["available"] else "FEHLT"
        lines.append(f"  [{tag}] {name:20s} {st['info']}")
    lines.append("")
    lines.append("=== Empfehlung fuer dieses Geraet ===")
    lines.append(
        f"  Profil: --profil {rec['profile']} | CARGO_BUILD_JOBS={rec['cargo_build_jobs']} | --mem-limit-gib {rec['mem_limit_gib']}"
    )
    if rec["reasons"]:
        lines.append(f"  Grund:  {'; '.join(rec['reasons'])}")
    if diag["issues"]:
        lines.append("  [BLOCKER] " + " | ".join(diag["issues"]))
    if diag["warnings"]:
        for w in diag["warnings"]:
            lines.append(f"  [HINWEIS] {w}")
    lines.append("")
    lines.append("=== Schnellbefehle ===")
    lines.append("  Microbench (einzeln): python3 tools/bench/bench_micro.py --crate store --profil laptop")
    lines.append("  Skalierung (sicher):  python3 tools/bench/bench_scale.py --preset laptop")
    lines.append("  Audit + Fsync:        python3 tools/bench/bench_verify.py --suites static,fsync")
    lines.append("  Stress (Nextest):     python3 tools/bench/bench_verify.py --suites stress --crates store,vector")
    lines.append("  Voll-Lauf (Laptop):   python3 tools/bench/bench_all.py --profil laptop")
    return sanitize_paths("\n".join(lines) + "\n", root)


def main() -> int:
    ap = argparse.ArgumentParser(description="Hardware-, Thermik-, Swap-, Disk- und Toolchain-Diagnose")
    ap.add_argument("--root", default=".", help="Pfad zum Repository-Root")
    ap.add_argument("--data-dir", help="Messverzeichnis (Default: <root>/target/bench-data)")
    ap.add_argument("--probe-sec", type=float, default=1.5, help="Messfenster fuer Swap-I/O-Probe in Sekunden")
    ap.add_argument("--fsync-min-us", type=float, default=FSYNC_MIN_US)
    ap.add_argument("--json", action="store_true", help="Ausgabe als JSON")
    ap.add_argument("--out", help="Optionaler Ausgabepfad")
    ap.add_argument("--strict", action="store_true", help="Exit 1 bei harten Problemen oder aktivem Thrashing")
    args = ap.parse_args()

    root = Path(args.root).resolve()
    data_dir = Path(args.data_dir).resolve() if args.data_dir else root / "target" / "bench-data"
    diag = collect_diagnostics(root, data_dir, args.probe_sec, args.fsync_min_us)

    if args.json:
        text = sanitize_paths(json.dumps(diag, indent=2, ensure_ascii=False), root) + "\n"
    else:
        text = format_report(diag, root, data_dir)

    print(text, end="")
    if args.out:
        write_atomic(Path(args.out), text)

    if args.strict and (diag["issues"] or diag["swap_activity"]["active_thrashing"]):
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
