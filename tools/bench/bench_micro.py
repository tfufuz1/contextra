#!/usr/bin/env python3
"""
bench_micro.py - Feingranularer, hardware-angepasster Criterion-Microbenchmark-Runner.

Misst gezielt einzelne Crates, Bench-Ziele oder Criterion-Filter mit:
- dynamischem CARGO_BUILD_JOBS (RAM-schonend)
- thermischem Cooldown vor Messungen
- Vorher-/Nachher-Telemetrie (Temperatur, aktives Swap-Paging, Takt, Last, RSS)
- ehrlicher Qualitaetsbewertung (CLEAN / DEGRADED / INVALID)
- voller Fehlertoleranz: ein kaputtes Ziel stoppt niemals nachfolgende Benchmarks
- atomarem Sichern von Teilergebnissen nach jedem Lauf
"""

from __future__ import annotations

import argparse
import csv
import datetime as dt
import json
import os
import platform
import re
import shutil
import statistics
import sys
import time
from collections import defaultdict
from pathlib import Path
from typing import Optional

try:
    import tomllib
except ImportError:
    tomllib = None  # type: ignore[assignment]

sys.path.insert(0, str(Path(__file__).resolve().parent))
from bench_lib.stats import git_state  # noqa: E402
from bench_lib import (  # noqa: E402
    FSYNC_MIN_US,
    SignalAbort,
    TelemetryWindow,
    add_cargo_to_path,
    aggregate_criterion_rows,
    classify_bench,
    compare_bench_runs,
    compute_safe_build_jobs,
    criterion_collect,
    ensure_local_toolchain,
    fmt_ns,
    fsync_is_effective,
    fsync_probe,
    RED_STATUSES,
    grade_quality,
    resolve_step_status,
    install_signal_handlers,
    load_workspace_metadata,
    md_cell,
    mount_info,
    read_meminfo,
    read_text,
    restore_signal_handlers,
    run_proc_monitored,
    sanitize_paths,
    short_crate_name,
    thermal_cooldown,
    wrap_command,
    write_atomic,
    write_csv_atomic,
    write_json_atomic,
)

DURABILITY_CRATES = {"durable-fs", "store", "sys", "checkpoint", "engine", "db"}

# Feste n >= 5 in jedem Profil (F-15): weniger Läufe tragen keine Streuungsaussage.
PROFILES = {
    "smoke": dict(crit=["--warm-up-time", "0.3", "--measurement-time", "0.5", "--sample-size", "10"], repeat=5, adaptive=False, timeout_min=10),
    "laptop": dict(crit=["--warm-up-time", "0.5", "--measurement-time", "1.5", "--sample-size", "25"], repeat=5, adaptive=False, timeout_min=15),
    "eco": dict(crit=["--warm-up-time", "0.5", "--measurement-time", "1.5", "--sample-size", "25"], repeat=5, adaptive=False, timeout_min=15),
    "standard": dict(crit=["--warm-up-time", "1", "--measurement-time", "3", "--sample-size", "50"], repeat=5, adaptive=False, timeout_min=30),
    "max": dict(crit=["--warm-up-time", "3", "--measurement-time", "10", "--sample-size", "100"], repeat=5, adaptive=False, timeout_min=60),
}


def load_budgets(root: Path) -> dict:
    out: dict = {"_default": {"timeout_min": 20}}
    bf = root / "benchmarks" / "budget.toml"
    if bf.is_file() and tomllib is None:
        print(f"WARNUNG: {bf} nicht gelesen (Python < 3.11); es gelten die Vorgabe-Zeitgrenzen.", file=sys.stderr)
    elif bf.is_file():
        data = tomllib.loads(read_text(bf))  # unlesbar: Abbruch statt still anderer Zeitgrenzen
        for k, v in data.items():
            if isinstance(v, dict):
                key = "_default" if k == "default" else k
                out.setdefault(key, {}).update(v)
    return out


def discover_targets(pkgs: dict, budgets: dict, crates_filter: Optional[set[str]], bench_filter: Optional[set[str]]) -> list[dict]:
    targets: list[dict] = []
    for cname in sorted(pkgs):
        sc = short_crate_name(cname)
        if crates_filter and sc not in crates_filter and cname not in crates_filter:
            continue
        for t in pkgs[cname]["targets"]:
            if "bench" not in t["kind"]:
                continue
            if bench_filter and t["name"] not in bench_filter:
                continue
            kind, needs_patch = classify_bench(pkgs[cname]["dir"], t)
            bud = budgets.get(t["name"], budgets["_default"])
            targets.append(
                {
                    "crate": cname,
                    "short": sc,
                    "bench": t["name"],
                    "req": list(t.get("req") or []),
                    "kind": kind,
                    "needs_patch": needs_patch,
                    "budget": bud,
                }
            )
    return targets


def _criterion_args(args, prof: dict, bud: dict) -> list[str]:
    if args.warm_up_time or args.measurement_time or args.sample_size:
        flags = []
        if args.warm_up_time:
            flags += ["--warm-up-time", str(args.warm_up_time)]
        if args.measurement_time:
            flags += ["--measurement-time", str(args.measurement_time)]
        if args.sample_size:
            flags += ["--sample-size", str(args.sample_size)]
    elif bud.get("args") and args.profil not in ("smoke", "laptop", "eco"):
        flags = list(bud["args"])
    else:
        flags = list(prof["crit"])
    flags.append("--noplot")
    if args.baseline:
        flags += ["--baseline", args.baseline]
    if args.save_baseline:
        flags += ["--save-baseline", args.save_baseline]
    if args.filter:
        flags.append(args.filter)
    return flags


def _noisy_fraction(rows: list[dict]) -> float:
    by = defaultdict(list)
    for r in rows:
        by[r["benchmark"]].append(r["median_ns"])
    cvs = []
    for v in by.values():
        if len(v) > 1 and statistics.mean(v) > 0:
            cvs.append(statistics.stdev(v) / statistics.mean(v) * 100.0)
    return sum(1 for c in cvs if c > 25.0) / len(cvs) if cvs else 0.0


RUN_VALUE_COLUMNS = ("mean_ns", "median_ns", "std_ns", "mad_ns", "ci_low_ns", "ci_high_ns", "tp_elems", "tp_bytes")


def load_previous_runs(outdir: Path, step_names: set) -> list[dict]:
    """Messzeilen uebernommener Schritte aus `bench_runs.csv`, damit sie beim Fortsetzen nicht verschwinden."""
    f = outdir / "bench_runs.csv"
    if not f.is_file():
        return []
    rows = []
    with open(f, newline="", encoding="utf-8") as fh:
        for r in csv.DictReader(fh):
            if r.get("step") in step_names:
                row = {"step": r["step"], "benchmark": r["benchmark"], "run": int(r["lauf"])}
                for c in RUN_VALUE_COLUMNS:
                    row[c] = float(r[c]) if r.get(c) else None
                rows.append(row)
    return rows


def row_belastbar(x: dict, steps: list[dict], profil: str) -> str:
    """Nur gruene, gueltige Schritte ausserhalb von smoke liefern belastbare Werte."""
    step = next((s for s in steps if s["schritt"] == x["step"]), None)
    green = step is not None and step["status"] == "PASS" and step.get("quality") != "INVALID"
    noisy = any(f.startswith(("NICHT", "EINZEL")) for f in x["flags"])
    return "nein" if noisy or not green or profil == "smoke" else "ja"


def _write_outputs(
    outdir: Path,
    root: Path,
    meta: dict,
    steps: list[dict],
    raw_runs: list[dict],
    telemetry_rows: list[list],
    durability_valid: bool,
    fsync_info: dict,
) -> None:
    write_json_atomic(outdir / "results.json", {"meta": meta, "steps": steps}, root=root)

    if raw_runs:
        write_csv_atomic(
            outdir / "bench_runs.csv",
            ["step", "benchmark", "lauf", *RUN_VALUE_COLUMNS],
            [
                [r["step"], r["benchmark"], r["run"], *(r.get(c) for c in RUN_VALUE_COLUMNS)]
                for r in sorted(raw_runs, key=lambda x: (x["step"], x["benchmark"], x["run"]))
            ],
            root=root,
        )

    agg = aggregate_criterion_rows(raw_runs)
    if agg:
        write_csv_atomic(
            outdir / "bench_results.csv",
            [
                "crate",
                "step",
                "benchmark",
                "laeufe",
                "median_ns",
                "min_ns",
                "max_ns",
                "mad_ns",
                "cv_pct",
                "mean_zu_median",
                "durchsatz_elem_s",
                "durchsatz_byte_s",
                "belastbar",
                "hinweise",
            ],
            [
                [
                    x["crate"],
                    x["step"],
                    x["benchmark"],
                    x["runs"],
                    f"{x['median_ns']:.3f}",
                    f"{x['min_ns']:.3f}",
                    f"{x['max_ns']:.3f}",
                    f"{x['mad_ns']:.3f}",
                    "" if x["cv_pct"] is None else f"{x['cv_pct']:.2f}",
                    "" if x["skew"] is None else f"{x['skew']:.2f}",
                    "" if x["tp_elems_s"] is None else f"{x['tp_elems_s']:.1f}",
                    "" if x["tp_bytes_s"] is None else f"{x['tp_bytes_s']:.1f}",
                    row_belastbar(x, steps, meta["profil"]),
                    " | ".join(x["flags"]),
                ]
                for x in agg
            ],
            root=root,
        )

    if telemetry_rows:
        write_csv_atomic(
            outdir / "telemetry.csv",
            [
                "schritt",
                "status",
                "qualitaet",
                "temp_vor_c",
                "temp_peak_c",
                "temp_nach_c",
                "swap_io_seiten",
                "major_faults",
                "governor",
                "rss_mb",
                "gruende",
            ],
            telemetry_rows,
            root=root,
        )

    lines = [
        "# Contextra Microbenchmark-Bericht (`bench_micro.py`)",
        "",
        f"- Commit: `{meta['commit']}` | ungespeicherte Aenderungen: {meta.get('dirty')} | Profil: `{meta['profil']}` | Dauer: `{meta['duration_min']} min`",
        f"- Host: {meta['host']} | fsync wirksam: `{durability_valid}` (median={fsync_info.get('append', {}).get('median_us', '?')} us)",
        "",
        "## Schritte",
        "",
        "| Schritt | Status | Qualitaet | Sek | RSS MiB | Temp Peak C | Swap-I/O | Detail |",
        "|---|---|---|---:|---:|---:|---:|---|",
    ]
    for s in steps:
        lines.append(
            f"| `{md_cell(s['schritt'])}` | {md_cell(s['status'])} | {md_cell(s.get('quality', '-'))} | {s['sekunden']} | "
            f"{s['rss_mb']} | {s.get('temp_peak_c', '-')} | {s.get('swap_io_pages', '-')} | {md_cell(s['detail'][:120])} |"
        )
    if agg:
        lines += [
            "",
            f"## Messergebnisse ({len(agg)} Benchmarks)",
            "",
            "| Crate | Benchmark | Median | MAD | CV % | Belastbar | Hinweise |",
            "|---|---|---:|---:|---:|---|---|",
        ]
        for x in sorted(agg, key=lambda r: -r["median_ns"])[:40]:
            ok = row_belastbar(x, steps, meta["profil"])
            lines.append(
                f"| {md_cell(x['crate'])} | `{md_cell(x['benchmark'])}` | {fmt_ns(x['median_ns'])} | {fmt_ns(x['mad_ns'])} | "
                f"{'-' if x['cv_pct'] is None else f'{x['cv_pct']:.1f}'} | {ok} | {md_cell('; '.join(x['flags'])[:80])} |"
            )
    write_atomic(outdir / "summary.md", sanitize_paths("\n".join(lines) + "\n", root))

    fail_lines = ["# Fehlerauszuege (`bench_micro.py`)", ""]
    for s in steps:
        if s["status"] in ("FAIL", "TIMEOUT", "PARTIAL", "ABGEBROCHEN", "INVALID"):
            fail_lines += [f"## `{s['schritt']}` ({s['status']})", "", s["detail"], ""]
            lp = outdir / s["log"] if s.get("log") else None
            if lp and lp.is_file():
                fail_lines += ["```", *read_text(lp).splitlines()[-120:], "```", ""]
    write_atomic(outdir / "failures.md", sanitize_paths("\n".join(fail_lines) + "\n", root))


def main() -> int:
    ap = argparse.ArgumentParser(description="Feingranularer, hardware-angepasster Criterion-Benchmark-Runner")
    ap.add_argument("--root", default=".", help="Pfad zum Repository-Root")
    ap.add_argument("--list", action="store_true", help="Alle verfuegbaren Bench-Ziele anzeigen")
    ap.add_argument("--crate", "--only", dest="only", help="Crates (kommagetrennt, z. B. store,rank)")
    ap.add_argument("--bench", help="Bench-Ziele (kommagetrennt, z. B. wal_bench,rank_bench)")
    ap.add_argument("--filter", help="Criterion-Regex-Filter (z. B. sequential_write)")
    ap.add_argument("--profil", choices=sorted(PROFILES), default="laptop")
    ap.add_argument("--repeat", type=int, help="Anzahl Wiederholungen ueberschreiben")
    ap.add_argument("--no-adaptive-repeat", action="store_true")
    ap.add_argument("--warm-up-time", type=float)
    ap.add_argument("--measurement-time", type=float)
    ap.add_argument("--sample-size", type=int)
    ap.add_argument("--data-dir", help="Messverzeichnis auf Blockgeraet (Default: <root>/target/bench-data)")
    ap.add_argument("--cool-target-c", type=float, default=82.0)
    ap.add_argument("--cool-wait-sec", type=float, default=90.0)
    ap.add_argument("--no-cooldown", action="store_true")
    ap.add_argument("--cpu-affinity", help="z. B. 0-3 fuer taskset -c")
    ap.add_argument("--jobs", type=int, help="CARGO_BUILD_JOBS ueberschreiben")
    ap.add_argument("--mem-limit-gib", type=float, help="RSS-Watchdog-Limit in GiB")
    ap.add_argument("--timeout-faktor", type=float, default=1.0)
    ap.add_argument("--native", action="store_true", help="-C target-cpu=native")
    ap.add_argument("--baseline")
    ap.add_argument("--save-baseline")
    ap.add_argument("--compare", help="Vergleich mit vorherigem Laufverzeichnis")
    ap.add_argument("--resume", help="Vorheriges Ergebnisverzeichnis fortsetzen")
    ap.add_argument("--out-dir", help="Ausgabeverzeichnis")
    args = ap.parse_args()

    root = Path(args.root).resolve()
    env = os.environ.copy()
    env["CARGO_TERM_COLOR"] = "never"
    env["RUST_BACKTRACE"] = "1"
    for prof_name in ("RELEASE", "BENCH", "TEST", "DEV"):
        env.setdefault(f"CARGO_PROFILE_{prof_name}_DEBUG", "false")
    if args.native:
        env["RUSTFLAGS"] = (env.get("RUSTFLAGS", "") + " -C target-cpu=native").strip()

    ok_tc, tc_info = ensure_local_toolchain(root, env)
    if not ok_tc:
        print(f"Fehler: Toolchain nicht nutzbar: {tc_info}", file=sys.stderr)
        return 1

    ws, err = load_workspace_metadata(root, env)
    if ws is None:
        print(f"Fehler bei cargo metadata: {err}", file=sys.stderr)
        return 1

    budgets = load_budgets(root)
    crates_f = {short_crate_name(x.strip()) for x in args.only.split(",") if x.strip()} if args.only else None
    bench_f = {x.strip() for x in args.bench.split(",") if x.strip()} if args.bench else None
    targets = discover_targets(ws["pkgs"], budgets, crates_f, bench_f)

    if args.list:
        for t in targets:
            req = ",".join(t["req"]) if t["req"] else "-"
            bmin = t["budget"].get("timeout_min", budgets["_default"]["timeout_min"])
            print(f"{t['short']:14s} {t['bench']:38s} kind={t['kind']:9s} req={req:22s} budget={bmin}m")
        print(f"\n{len(targets)} Bench-Ziele gefunden.")
        return 0

    if not targets:
        print("Keine passenden Bench-Ziele gefunden.", file=sys.stderr)
        return 1

    start_dt = dt.datetime.now(dt.timezone.utc)
    state = git_state(root)
    commit = state["commit"]

    if args.resume:
        outdir = Path(args.resume).resolve()
    elif args.out_dir:
        outdir = Path(args.out_dir).resolve()
    else:
        outdir = root / "evidence" / f"micro-{start_dt.strftime('%Y%m%dT%H%M%SZ')}-{commit}"
    if args.resume and (outdir / "results.json").is_file():
        old = json.loads((outdir / "results.json").read_text(encoding="utf-8")).get("meta") or {}
        if old.get("commit") != commit or old.get("diff_sha256", "") != state["diff_sha256"]:
            print(f"Fehler: {outdir} stammt von einem anderen Stand (Commit {old.get('commit')}, jetzt {commit} "
                  "oder andere ungespeicherte Aenderungen); Werte werden nicht gemischt.", file=sys.stderr)
            return 1
    (outdir / "logs").mkdir(parents=True, exist_ok=True)

    base_data = Path(args.data_dir).resolve() if args.data_dir else root / "target" / "bench-data"
    run_data_dir = base_data / f"micro-{os.getpid()}"
    run_data_dir.mkdir(parents=True, exist_ok=True)
    # D-01: echtes Blockgeraet fuer TMPDIR und BENCH_DATA_DIR; kein CONTEXTRA_BENCH_ALLOW_FAST_FS!
    env["TMPDIR"] = str(run_data_dir)
    env["BENCH_DATA_DIR"] = str(run_data_dir)

    mem_info = read_meminfo()
    mem_limit_mb = (
        args.mem_limit_gib * 1024.0
        if args.mem_limit_gib
        else max(2048.0, mem_info["mem_total_mb"] * 0.75)
    )
    ncpu = os.cpu_count() or 1
    try:
        fprobe = fsync_probe(run_data_dir, n=40)
        durability_valid, fwhy = fsync_is_effective(fprobe, FSYNC_MIN_US)
    except OSError as exc:
        fprobe, durability_valid, fwhy = {"error": str(exc)}, False, str(exc)

    meta = {
        **state,
        "profil": args.profil,
        "host": f"{platform.platform()} | {ncpu} CPUs | {mem_info['mem_total_mb'] / 1024:.1f} GiB RAM",
        "rustc": tc_info,
        "start": start_dt.isoformat(timespec="seconds"),
        "duration_min": 0.0,
        "durability_valid": durability_valid,
        "fsync_reason": fwhy,
        "data_dir": str(run_data_dir),
    }
    write_atomic(
        outdir / "env.txt",
        sanitize_paths(json.dumps(meta, indent=2, ensure_ascii=False) + "\n", root),
    )

    previous_steps: dict[str, dict] = {}
    if args.resume and (outdir / "results.json").is_file():
        try:
            prev_json = json.loads((outdir / "results.json").read_text(encoding="utf-8"))
            previous_steps = {s["schritt"]: s for s in prev_json.get("steps", [])}
        except (OSError, ValueError):
            pass

    prof = PROFILES[args.profil]
    steps: list[dict] = []
    adopted = {n for n, v in previous_steps.items() if v.get("status") == "PASS" and v.get("quality") != "INVALID"}
    raw_runs: list[dict] = load_previous_runs(outdir, adopted)
    telemetry_rows: list[list] = []
    t_start = time.time()
    saved_sigs = install_signal_handlers()

    try:
        for idx, tgt in enumerate(targets):
            step_name = f"bench__{tgt['short']}__{tgt['bench']}"
            prev = previous_steps.get(step_name)
            if prev and prev.get("status") == "PASS" and prev.get("quality") != "INVALID":
                steps.append(prev)
                print(f"[{idx + 1}/{len(targets)}] {step_name} ... uebernommen (PASS)")
                continue

            if tgt["needs_patch"]:
                steps.append(
                    {
                        "schritt": step_name,
                        "status": "FAIL",
                        "quality": "INVALID",
                        "sekunden": 0.0,
                        "rss_mb": 0.0,
                        "detail": "HARNESS-DEFEKT: Cargo.toml fehlt harness = false",
                        "log": "",
                    }
                )
                print(f"[{idx + 1}/{len(targets)}] {step_name} ... FAIL (harness = false fehlt)")
                continue

            jobs = args.jobs or compute_safe_build_jobs(
                ncpu, read_meminfo()["mem_available_mb"] / 1024.0
            )
            build_env = dict(env)
            build_env["CARGO_BUILD_JOBS"] = str(jobs)
            feat = ["--features", ",".join(tgt["req"])] if tgt["req"] else []
            base_cmd = ["cargo", "bench", "-p", tgt["crate"], "--bench", tgt["bench"], "--locked"] + feat

            log_rel = f"logs/{idx + 1:03d}_{tgt['short']}__{tgt['bench']}.log"
            log_path = outdir / log_rel
            print(f"[{idx + 1}/{len(targets)}] {step_name} (jobs={jobs}) ...", end=" ", flush=True)

            t0 = time.time()
            with open(log_path, "w", encoding="utf-8") as fh:
                fh.write(f"$ {' '.join(base_cmd + ['--no-run'])}\n")
                fh.flush()
                rb = run_proc_monitored(base_cmd + ["--no-run"], root, build_env, fh, 3600, sample_sensors=False)
                if rb.rc != 0 or rb.timeout:
                    dt_s = round(time.time() - t0, 1)
                    st = "TIMEOUT" if rb.timeout else "FAIL"
                    steps.append(
                        {
                            "schritt": step_name,
                            "status": st,
                            "quality": "INVALID",
                            "sekunden": dt_s,
                            "rss_mb": round(rb.rss_mb, 1),
                            "detail": f"Build fehlgeschlagen (rc={rb.rc})",
                            "log": log_rel,
                        }
                    )
                    print(f"{st} (Build, {dt_s}s)")
                    meta["duration_min"] = round((time.time() - t_start) / 60.0, 2)
                    _write_outputs(outdir, root, meta, steps, raw_runs, telemetry_rows, durability_valid, fprobe)
                    continue

                if not args.no_cooldown and args.profil != "smoke":
                    cd = thermal_cooldown(args.cool_target_c, args.cool_wait_sec)
                    fh.write(f"\n# Cooldown: {json.dumps(cd)}\n")

                crit = tgt["kind"] == "criterion"
                repeat = args.repeat if args.repeat is not None else (prof["repeat"] if crit else 1)
                adaptive = crit and prof["adaptive"] and not args.no_adaptive_repeat and 2 <= repeat < 5
                to_sec = int(tgt["budget"].get("timeout_min", prof["timeout_min"]) * 60 * args.timeout_faktor)
                cmd_run = base_cmd + (["--"] + _criterion_args(args, prof, tgt["budget"]) if crit else [])
                cmd_run = wrap_command(cmd_run, cpu_affinity=args.cpu_affinity)

                tw = TelemetryWindow()
                tw.start()
                temp_peak: Optional[float] = None
                mem_min: Optional[float] = None
                peak_rss = rb.rss_mb
                step_rows: list[dict] = []
                run_idx = 0
                final_rc = 0
                timed_out = False
                mem_hit = False
                crit_base = outdir / "criterion" / step_name
                shutil.rmtree(crit_base, ignore_errors=True)  # nie Werte eines frueheren Versuchs einsammeln

                while run_idx < repeat:
                    run_env = dict(build_env)
                    if crit:
                        run_env["CRITERION_HOME"] = str(crit_base / f"run{run_idx + 1}")
                    fh.write(f"\n##### Lauf {run_idx + 1}/{repeat}: {' '.join(cmd_run)}\n")
                    fh.flush()
                    rr = run_proc_monitored(
                        cmd_run,
                        root,
                        run_env,
                        fh,
                        to_sec,
                        mem_limit_mb=mem_limit_mb,
                        sample_sensors=True,
                    )
                    peak_rss = max(peak_rss, rr.rss_mb)
                    if rr.temp_peak_c is not None:
                        temp_peak = rr.temp_peak_c if temp_peak is None else max(temp_peak, rr.temp_peak_c)
                    if rr.mem_avail_min_mb is not None:
                        mem_min = rr.mem_avail_min_mb if mem_min is None else min(mem_min, rr.mem_avail_min_mb)
                    final_rc = rr.rc if rr.rc is not None else 1
                    timed_out = rr.timeout
                    mem_hit = rr.mem_exceeded
                    if crit:
                        for row in criterion_collect(crit_base / f"run{run_idx + 1}", step_name):
                            row["run"] = run_idx + 1
                            row["step"] = step_name
                            step_rows.append(row)
                    run_idx += 1
                    if timed_out or mem_hit or final_rc != 0:
                        break
                    if run_idx == repeat and adaptive and step_rows and _noisy_fraction(step_rows) > 0:
                        if (time.time() - t0) / run_idx <= 180.0:
                            repeat = 5
                            adaptive = False

                tel = tw.finish(temp_peak_c=temp_peak, mem_avail_min_mb=mem_min)

            # Temp-Dateien dieses Schritts aufraeumen
            for item in run_data_dir.iterdir():
                shutil.rmtree(item, ignore_errors=True) if item.is_dir() else item.unlink(missing_ok=True)

            raw_runs.extend(step_rows)
            if timed_out:
                status = "PARTIAL" if step_rows else "TIMEOUT"
            elif mem_hit:
                status = "PARTIAL" if step_rows else "FAIL"
            elif final_rc == 0:
                status = "PASS" if (step_rows or not crit) else "FAIL"
            else:
                status = "PARTIAL" if (crit and step_rows) else "FAIL"

            agg_step = aggregate_criterion_rows(step_rows)
            max_cv = max((r["cv_pct"] for r in agg_step if r["cv_pct"] is not None), default=None)
            quality, q_reasons, q_notes = grade_quality(
                tel,
                is_durability=tgt["short"] in DURABILITY_CRATES,
                durability_valid=durability_valid,
                cv_pct=max_cv,
            )

            status = resolve_step_status(status, quality)
            dt_s = round(time.time() - t0, 1)
            detail_parts = []
            if step_rows:
                detail_parts.append(f"{len({r['benchmark'] for r in step_rows})} Benches x {run_idx} Laeufe")
            elif crit and final_rc == 0:
                detail_parts.append("keine Criterion-Daten")
            elif final_rc != 0:
                detail_parts.append(f"rc={final_rc}")
            if q_reasons:
                detail_parts.append("Qualitaet: " + "; ".join(q_reasons))
            elif q_notes:
                detail_parts.append("; ".join(q_notes))

            steps.append(
                {
                    "schritt": step_name,
                    "status": status,
                    "quality": quality,
                    "sekunden": dt_s,
                    "rss_mb": round(peak_rss, 1),
                    "temp_peak_c": tel.get("temp_peak_c"),
                    "swap_io_pages": tel.get("swap_io_pages"),
                    "detail": " | ".join(detail_parts),
                    "log": log_rel,
                }
            )
            telemetry_rows.append(
                [
                    step_name,
                    status,
                    quality,
                    tel.get("temp_before_c"),
                    tel.get("temp_peak_c"),
                    tel.get("temp_after_c"),
                    tel.get("swap_io_pages"),
                    tel.get("major_faults"),
                    tel.get("governor"),
                    round(peak_rss, 1),
                    "; ".join(q_reasons + q_notes),
                ]
            )
            print(f"{status} [{quality}] ({dt_s}s) {steps[-1]['detail'][:80]}")
            meta["duration_min"] = round((time.time() - t_start) / 60.0, 2)
            _write_outputs(outdir, root, meta, steps, raw_runs, telemetry_rows, durability_valid, fprobe)
    except (KeyboardInterrupt, SignalAbort) as exc:
        meta["abbruchgrund"] = f"Abbruch ({type(exc).__name__})"
        print(f"\nAbgebrochen: {meta['abbruchgrund']} -> Teilergebnisse gesichert in {outdir}")
    finally:
        restore_signal_handlers(saved_sigs)
        shutil.rmtree(run_data_dir, ignore_errors=True)

    meta["duration_min"] = round((time.time() - t_start) / 60.0, 2)
    _write_outputs(outdir, root, meta, steps, raw_runs, telemetry_rows, durability_valid, fprobe)

    rc_cmp = 0
    if args.compare:
        rc_cmp, _txt, _sum = compare_bench_runs(
            Path(args.compare).resolve(),
            outdir,
            out_md=outdir / "vergleich.md",
        )

    bad = [s for s in steps if s["status"] in RED_STATUSES]
    print(f"\nFertig in {meta['duration_min']} min. Schritte={len(steps)}, rot={len(bad)} -> {outdir}/summary.md")
    return 1 if (bad or rc_cmp != 0 or meta.get("abbruchgrund")) else 0


if __name__ == "__main__":
    sys.exit(main())
