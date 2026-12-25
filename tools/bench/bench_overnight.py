#!/usr/bin/env python3
"""
bench_overnight.py - Autonomes Ueber-Nacht-Audit- und Benchmark-Skript fuer Contextra.

Fuehrt nacheinander aus:
  1. preflight : Hardware-, Thermik-, Swap-I/O-, fsync- & target/-Diagnose (bench_doctor.py)
  2. static    : Static-Gates (fmt, per-crate clippy --no-deps, deny, audit, gates) + strace-fsync
  3. micro     : Alle Criterion-Microbenchmarks mit dynamischem Jobs-Limit & Telemetrie
  4. scale     : Retrieval- & Skalierungskurve (scale-100k) unter Speicherlimit
  5. stress    : Nextest-Release-Stresslaeufe (LTO=off Fast-Build + Feature-Fallback)
  6. deep      : Loom, Miri, ASan, TSan und zeitbudgetiertes Fuzzing (mit Disk-Guard)

Eigenschaften:
- Bricht bei roten Einzelergebnissen oder roten Phasen NIEMALS ab.
- Ueberwacht Zeitbudget (--max-hours) und freien Speicher (--min-free-gb) vor jeder Phase.
- Schuetzt gegen Ueberhitzung per thermischem Cooldown zwischen und in den Phasen.
- PID-Lockfile verhindert versehentliche Doppelstarts; --resume-latest setzt nahtlos fort.
- Erstellt am Ende einen konsolidierten Morgen-Bericht (<outdir>/REPORT.md).
"""

from __future__ import annotations

import argparse
import csv
import datetime as dt
import json
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path
from typing import Optional

sys.path.insert(0, str(Path(__file__).resolve().parent))
from bench_lib import (  # noqa: E402
    SignalAbort,
    compare_bench_runs,
    install_signal_handlers,
    md_cell,
    read_meminfo,
    read_text,
    read_thermal_sensors,
    restore_signal_handlers,
    sanitize_paths,
    thermal_cooldown,
    write_atomic,
    write_json_atomic,
)

ALL_PHASES = ["preflight", "static", "micro", "scale", "stress", "deep"]
DONE_STATUSES = {"PASS"}  # Befunde und Luecken laufen beim Fortsetzen erneut


def _git_short_head(root: Path) -> str:
    try:
        return subprocess.check_output(
            ["git", "rev-parse", "--short", "HEAD"],
            cwd=root,
            text=True,
            timeout=10,
        ).strip()
    except (subprocess.SubprocessError, OSError):
        return "nogit"


def _free_gb(path: Path) -> float:
    target = path
    while not target.exists() and target.parent != target:
        target = target.parent
    return shutil.disk_usage(target).free / (2**30)


def _acquire_lock(lock_path: Path) -> None:
    lock_path.parent.mkdir(parents=True, exist_ok=True)
    if lock_path.is_file():
        old_pid_raw = read_text(lock_path).strip()
        if old_pid_raw.isdigit():
            old_pid = int(old_pid_raw)
            if old_pid != os.getpid() and Path(f"/proc/{old_pid}").exists():
                raise SystemExit(
                    f"Ein anderer Ueber-Nacht-Lauf ist bereits aktiv (PID {old_pid}, Lock: {lock_path})."
                )
    write_atomic(lock_path, f"{os.getpid()}\n")


def _release_lock(lock_path: Path) -> None:
    try:
        if lock_path.is_file() and read_text(lock_path).strip() == str(os.getpid()):
            lock_path.unlink()
    except OSError:
        pass


def _find_latest_overnight(evidence_dir: Path, exclude: Optional[Path] = None) -> Optional[Path]:
    if not evidence_dir.is_dir():
        return None
    cands = sorted(
        d
        for d in evidence_dir.glob("overnight-*")
        if d.is_dir() and (exclude is None or d.resolve() != exclude.resolve())
    )
    return cands[-1] if cands else None


def _build_phase_specs(args, root: Path, outdir: Path, phases: list[str]) -> list[dict]:
    tools = Path(__file__).resolve().parent
    py = sys.executable
    common_data = ["--data-dir", args.data_dir] if args.data_dir else []
    common_jobs = ["--jobs", str(args.jobs)] if args.jobs else []
    common_mem = ["--mem-limit-gib", str(args.mem_limit_gib)] if args.mem_limit_gib else []
    cool_args = (
        ["--no-cooldown"]
        if args.no_cooldown
        else ["--cool-target-c", str(args.cool_target_c), "--cool-wait-sec", str(args.cool_wait_sec)]
    )
    crate_args = ["--crates", args.crates] if args.crates else []
    micro_crate = ["--crate", args.crates] if args.crates else []

    scale_preset = "tiny" if args.profil == "smoke" else ("laptop" if args.profil == "laptop" else "standard")
    fuzz_secs = args.fuzz_seconds if args.fuzz_seconds is not None else (30 if args.profil in ("smoke", "laptop") else 120)

    specs: list[dict] = []
    if "preflight" in phases:
        pdir = outdir / "00_preflight"
        specs.append(
            {
                "phase": "preflight",
                "subdir": pdir,
                "cmd": [py, str(tools / "bench_doctor.py"), "--root", str(root), "--json", "--out", str(pdir / "doctor.json")]
                + common_data,
                "report": "00_preflight/doctor.json",
                "resume_flag": False,
            }
        )
    if "static" in phases:
        sdir = outdir / "01_static"
        specs.append(
            {
                "phase": "static",
                "subdir": sdir,
                "cmd": [py, str(tools / "bench_verify.py"), "--root", str(root), "--suites", "static,fsync", "--profil", args.profil, "--out-dir", str(sdir)]
                + crate_args
                + common_data
                + common_jobs
                + common_mem,
                "report": "01_static/summary.md",
                "resume_flag": True,
            }
        )
    if "micro" in phases:
        mdir = outdir / "02_micro"
        specs.append(
            {
                "phase": "micro",
                "subdir": mdir,
                "cmd": [py, str(tools / "bench_micro.py"), "--root", str(root), "--profil", args.profil, "--out-dir", str(mdir)]
                + micro_crate
                + cool_args
                + common_data
                + common_jobs
                + common_mem,
                "report": "02_micro/summary.md",
                "resume_flag": True,
            }
        )
    if "scale" in phases:
        scdir = outdir / "03_scale"
        specs.append(
            {
                "phase": "scale",
                "subdir": scdir,
                "cmd": [py, str(tools / "bench_scale.py"), "--root", str(root), "--preset", scale_preset, "--out-dir", str(scdir)]
                + cool_args
                + common_data
                + common_jobs
                + common_mem,
                "report": "03_scale/summary.md",
                "resume_flag": False,
            }
        )
    if "stress" in phases:
        stdir = outdir / "04_stress"
        specs.append(
            {
                "phase": "stress",
                "subdir": stdir,
                "cmd": [py, str(tools / "bench_verify.py"), "--root", str(root), "--suites", "stress", "--profil", args.profil, "--out-dir", str(stdir)]
                + crate_args
                + common_data
                + common_jobs
                + common_mem,
                "report": "04_stress/summary.md",
                "resume_flag": True,
            }
        )
    if "deep" in phases:
        ddir = outdir / "05_deep"
        specs.append(
            {
                "phase": "deep",
                "subdir": ddir,
                "cmd": [
                    py,
                    str(tools / "bench_verify.py"),
                    "--root",
                    str(root),
                    "--suites",
                    "loom,miri,asan,tsan,fuzz",
                    "--profil",
                    args.profil,
                    "--fuzz-seconds",
                    str(fuzz_secs),
                    "--out-dir",
                    str(ddir),
                ]
                + crate_args
                + common_data
                + common_jobs
                + common_mem,
                "report": "05_deep/summary.md",
                "resume_flag": True,
            }
        )
    return specs


def _summarize_phase_artifacts(outdir: Path) -> list[str]:
    highlights: list[str] = []

    # 1. Preflight
    doc_p = outdir / "00_preflight" / "doctor.json"
    if doc_p.is_file():
        try:
            d = json.loads(doc_p.read_text(encoding="utf-8"))
            fp = d.get("fsync_probe", {}).get("append", {}).get("median_us", "?")
            highlights.append(
                f"- **Preflight:** fsync wirksam=`{d.get('fsync_effective')}` (append Median={fp} us), "
                f"Empfehlung=`--profil {d.get('recommendation', {}).get('profile', '?')}`"
            )
        except (OSError, ValueError):
            pass

    # 2. Static & Clippy
    clip_p = outdir / "01_static" / "clippy_by_crate.csv"
    if clip_p.is_file():
        try:
            with open(clip_p, encoding="utf-8") as fh:
                rows = list(csv.DictReader(fh))
            ok_c = sum(1 for r in rows if r.get("status") == "PASS")
            highlights.append(f"- **Per-Crate Clippy (`--no-deps`):** {ok_c}/{len(rows)} Crates gruen")
        except OSError:
            pass

    # 3. Microbenchmarks & Telemetrie
    micro_res = outdir / "02_micro" / "bench_results.csv"
    if micro_res.is_file():
        try:
            with open(micro_res, encoding="utf-8") as fh:
                mrows = list(csv.DictReader(fh))
            rel = sum(1 for r in mrows if r.get("belastbar") == "ja")
            highlights.append(f"- **Microbenchmarks:** {len(mrows)} Benchmarks gemessen, davon {rel} belastbar (`belastbar=ja`)")
        except OSError:
            pass

    micro_tel = outdir / "02_micro" / "telemetry.csv"
    if micro_tel.is_file():
        try:
            with open(micro_tel, encoding="utf-8") as fh:
                trows = list(csv.DictReader(fh))
            q_cnt = {"CLEAN": 0, "UNGEPRUEFT": 0, "DEGRADED": 0, "INVALID": 0}
            for r in trows:
                q = r.get("qualitaet", "")
                if q in q_cnt:
                    q_cnt[q] += 1
            highlights.append(
                f"- **Micro-Telemetrie:** CLEAN={q_cnt['CLEAN']}, UNGEPRUEFT={q_cnt['UNGEPRUEFT']}, DEGRADED={q_cnt['DEGRADED']}, INVALID={q_cnt['INVALID']}"
            )
        except OSError:
            pass

    # 4. Scale
    scale_csv = outdir / "03_scale" / "scale_curve.csv"
    if scale_csv.is_file():
        try:
            with open(scale_csv, encoding="utf-8") as fh:
                srows = list(csv.DictReader(fh))
            if srows:
                last = srows[-1]
                highlights.append(
                    f"- **Skalierung (`scale-100k`):** {len(srows)} Intervalle, max. {last.get('dokumente')} Docs "
                    f"(RSS={last.get('rss_mb')} MiB, Insert={last.get('einfuegerate_docs_s')} Docs/s)"
                )
        except OSError:
            pass

    # 5. Stress & Deep
    for label, sub in (("Stress", "04_stress"), ("Deep-Checks", "05_deep")):
        rj = outdir / sub / "results.json"
        if rj.is_file():
            try:
                steps = json.loads(rj.read_text(encoding="utf-8")).get("steps", [])
                ok_s = sum(1 for s in steps if s.get("status") == "PASS")
                highlights.append(f"- **{label}:** {ok_s}/{len(steps)} Schritte PASS")
            except (OSError, ValueError):
                pass

    return highlights


def _write_consolidated_report(
    outdir: Path,
    root: Path,
    meta: dict,
    phase_results: list[dict],
    compare_summary: Optional[dict] = None,
) -> None:
    write_json_atomic(
        outdir / "status.json",
        {"meta": meta, "phases": phase_results, "compare": compare_summary},
        root=root,
    )

    lines = [
        "# Contextra Ueber-Nacht-Bericht (`bench_overnight.py`)",
        "",
        f"- **Commit:** `{meta['commit']}` | **Profil:** `{meta['profil']}` | **Gesamtdauer:** `{meta['duration_min']} min`",
        f"- **Start:** {meta['start']} | **Ende:** {meta.get('end', 'aktiv')}",
        f"- **Thermik Start -> Ende:** `{meta.get('temp_start_c')} C -> {meta.get('temp_end_c')} C`",
        f"- **Freier Speicher Start -> Ende:** `{meta.get('free_gb_start')} GiB -> {meta.get('free_gb_end')} GiB`",
    ]
    if meta.get("abbruchgrund"):
        lines.append(f"- **Abbruchgrund:** {meta['abbruchgrund']}")
    lines += [
        "",
        "## Phasen-Uebersicht",
        "",
        "| Phase | Status | Sek | Exit-Code | Unterbericht | Hinweis |",
        "|---|---|---:|---:|---|---|",
    ]
    for pr in phase_results:
        # Nur Berichte nennen, die tatsaechlich existieren (kein Verweis ins Leere).
        rep = pr["report"] if pr.get("report") and (outdir / pr["report"]).is_file() else "-"
        rep_cell = f"`{rep}`" if rep != "-" else "-"
        lines.append(
            f"| `{md_cell(pr['phase'])}` | {md_cell(pr['status'])} | {pr['sekunden']} | "
            f"{pr.get('rc', '-')} | {rep_cell} | {md_cell(pr.get('detail', '')[:120])} |"
        )

    highlights = _summarize_phase_artifacts(outdir)
    if compare_summary is not None:
        highlights.append(
            f"- **Regressionsvergleich (`06_vergleich.md`):** {compare_summary['compared']} verglichen, "
            f"{compare_summary['improvements']} schneller, {compare_summary['regressions']} Regressionen"
        )
    if highlights:
        lines += ["", "## Kernergebnisse auf einen Blick", ""] + highlights

    # Nur tatsaechlich vorhandene Berichte als naechste Schritte nennen.
    next_items = [
        f"Oeffne `{pr['report']}` ({pr['phase']}, Status {pr['status']})"
        for pr in phase_results
        if pr.get("report") and (outdir / pr["report"]).is_file()
    ]
    if (outdir / "02_micro" / "telemetry.csv").is_file():
        next_items.append("Pruefe `02_micro/telemetry.csv` (achte auf `CLEAN` vs. `DEGRADED`/`INVALID`).")
    lines += ["", "## Naechste Schritte am Morgen", ""]
    if next_items:
        lines += [f"{i}. {item}" for i, item in enumerate(next_items, start=1)]
    else:
        lines.append("- Keine Unterberichte vorhanden; Ursache anhand von `status.json` und `logs/` pruefen.")
    write_atomic(outdir / "REPORT.md", sanitize_paths("\n".join(lines) + "\n", root))


def run_overnight(args) -> int:
    root = Path(args.root).resolve()
    phases = [x.strip() for x in args.phases.split(",") if x.strip()]
    bad_phases = set(phases) - set(ALL_PHASES)
    if bad_phases:
        raise SystemExit(f"Unbekannte Phasen in --phases: {sorted(bad_phases)}")
    if args.no_deep and "deep" in phases:
        phases.remove("deep")

    commit = _git_short_head(root)
    start_dt = dt.datetime.now(dt.timezone.utc)

    if args.resume_latest and not args.resume:
        latest = _find_latest_overnight(root / "evidence")
        if latest is None:
            raise SystemExit("Kein vorheriger overnight-* Lauf in evidence/ gefunden.")
        args.resume = str(latest)

    if args.resume:
        outdir = Path(args.resume).resolve()
    elif args.out_dir:
        outdir = Path(args.out_dir).resolve()
    else:
        outdir = root / "evidence" / f"overnight-{start_dt.strftime('%Y%m%dT%H%M%SZ')}-{commit}"

    specs = _build_phase_specs(args, root, outdir, phases)

    if args.dry_run:
        print(f"=== Ueber-Nacht-Plan (dry-run) -> {outdir} ===")
        print(f"Profil={args.profil} | max_hours={args.max_hours} | min_free_gb={args.min_free_gb}")
        for i, sp in enumerate(specs, start=1):
            print(f"[{i}/{len(specs)}] {sp['phase']:10s} -> {' '.join(sp['cmd'])}")
        return 0

    (outdir / "logs").mkdir(parents=True, exist_ok=True)
    lock_base = Path(args.data_dir).resolve() if args.data_dir else root / "target" / "bench-data"
    lock_path = lock_base / ".overnight.lock"
    _acquire_lock(lock_path)

    previous: dict[str, dict] = {}
    if args.resume and (outdir / "status.json").is_file():
        try:
            prev_data = json.loads((outdir / "status.json").read_text(encoding="utf-8"))
            old_commit = (prev_data.get("meta") or {}).get("commit")
            if old_commit and old_commit != commit:
                _release_lock(lock_path)
                raise SystemExit(f"{outdir} stammt von Commit {old_commit}, jetzt {commit}: Werte werden nicht gemischt.")
            for pr in prev_data.get("phases", []):
                previous[pr["phase"]] = pr
        except (OSError, ValueError):
            pass

    mem0 = read_meminfo()
    th0 = read_thermal_sensors()
    meta = {
        "commit": commit,
        "profil": args.profil,
        "phases_planned": phases,
        "start": start_dt.isoformat(timespec="seconds"),
        "end": "",
        "duration_min": 0.0,
        "temp_start_c": th0.get("cpu_temp_c"),
        "temp_end_c": th0.get("cpu_temp_c"),
        "free_gb_start": round(_free_gb(root), 2),
        "free_gb_end": round(_free_gb(root), 2),
        "mem_total_mb": mem0.get("mem_total_mb"),
        "abbruchgrund": "",
    }

    t_start = time.time()
    deadline = t_start + args.max_hours * 3600.0 if args.max_hours >= 0 else None
    phase_results: list[dict] = []
    compare_summary: Optional[dict] = None
    rc_cmp = 0
    saved_sigs = install_signal_handlers()

    try:
        for idx, sp in enumerate(specs, start=1):
            pname = sp["phase"]
            prev = previous.get(pname)
            if prev and prev.get("status") in DONE_STATUSES:
                phase_results.append(prev)
                print(f"[{idx}/{len(specs)}] {pname}: uebernommen ({prev['status']})")
                continue

            if deadline is not None and time.time() >= deadline:
                phase_results.append(
                    {
                        "phase": pname,
                        "status": "SKIPPED_BUDGET",
                        "sekunden": 0.0,
                        "rc": None,
                        "report": sp["report"],
                        "detail": f"Zeitbudget --max-hours {args.max_hours} erschoepft",
                    }
                )
                print(f"[{idx}/{len(specs)}] {pname}: SKIPPED_BUDGET")
                continue

            free_now = _free_gb(root)
            if free_now < args.min_free_gb:
                phase_results.append(
                    {
                        "phase": pname,
                        "status": "SKIPPED_DISK",
                        "sekunden": 0.0,
                        "rc": None,
                        "report": sp["report"],
                        "detail": f"nur {free_now:.1f} GiB frei (< {args.min_free_gb} GiB)",
                    }
                )
                print(f"[{idx}/{len(specs)}] {pname}: SKIPPED_DISK ({free_now:.1f} GiB frei)")
                continue

            if idx > 1 and not args.no_cooldown and args.phase_cooldown_sec > 0:
                cd = thermal_cooldown(args.cool_target_c, args.phase_cooldown_sec)
                print(f"  [Cooldown] {cd.get('start_c')} C -> {cd.get('end_c')} C ({cd.get('waited_sec')}s)")

            sp["subdir"].mkdir(parents=True, exist_ok=True)
            cmd = list(sp["cmd"])
            if sp["resume_flag"] and (sp["subdir"] / "results.json").is_file():
                cmd += ["--resume", str(sp["subdir"])]

            log_path = outdir / "logs" / f"{idx:02d}_{pname}.log"
            print(f"[{idx}/{len(specs)}] Starte Phase '{pname}' ...", flush=True)
            t0 = time.time()
            with open(log_path, "w", encoding="utf-8") as fh:
                fh.write(f"$ {' '.join(cmd)}\n\n")
                fh.flush()
                p = subprocess.Popen(cmd, cwd=root, stdout=fh, stderr=subprocess.STDOUT)
                rc = p.wait()
            dt_s = round(time.time() - t0, 1)

            rep_file = outdir / sp["report"]
            if rc == 0:
                st, detail = "PASS", "ok"
            elif rep_file.is_file() and rep_file.stat().st_mtime >= t0 - 2:
                st, detail = "COMPLETED_WITH_FINDINGS", f"rc={rc} (Teil-/Befundbericht erzeugt)"
            else:
                st, detail = "FAIL", f"rc={rc} (kein Unterbericht erzeugt)"

            phase_results.append(
                {
                    "phase": pname,
                    "status": st,
                    "sekunden": dt_s,
                    "rc": rc,
                    "report": sp["report"],
                    "detail": detail,
                }
            )
            print(f"[{idx}/{len(specs)}] Phase '{pname}' -> {st} ({dt_s}s)")
            meta["duration_min"] = round((time.time() - t_start) / 60.0, 2)
            meta["temp_end_c"] = read_thermal_sensors().get("cpu_temp_c")
            meta["free_gb_end"] = round(_free_gb(root), 2)
            _write_consolidated_report(outdir, root, meta, phase_results, compare_summary)

        # Optionaler Regressionsvergleich mit vorherigem Lauf
        prev_run: Optional[Path] = None
        if args.compare_with:
            prev_run = Path(args.compare_with).resolve()
        elif args.compare_prev:
            prev_run = _find_latest_overnight(root / "evidence", exclude=outdir)

        if prev_run is not None and (prev_run / "02_micro" / "bench_results.csv").is_file() and (outdir / "02_micro" / "bench_results.csv").is_file():
            rc_cmp, _md, compare_summary = compare_bench_runs(
                prev_run / "02_micro",
                outdir / "02_micro",
                out_md=outdir / "06_vergleich.md",
            )

    except (KeyboardInterrupt, SignalAbort) as exc:
        meta["abbruchgrund"] = f"Abbruch ({type(exc).__name__})"
        print(f"\nUnterbrochen: {meta['abbruchgrund']}. Fortsetzen mit: python3 tools/bench/bench_overnight.py --resume {outdir}")
    finally:
        restore_signal_handlers(saved_sigs)
        _release_lock(lock_path)

    end_dt = dt.datetime.now(dt.timezone.utc)
    meta["end"] = end_dt.isoformat(timespec="seconds")
    meta["duration_min"] = round((time.time() - t_start) / 60.0, 2)
    meta["temp_end_c"] = read_thermal_sensors().get("cpu_temp_c")
    meta["free_gb_end"] = round(_free_gb(root), 2)
    _write_consolidated_report(outdir, root, meta, phase_results, compare_summary)
    print(f"\nUeber-Nacht-Lauf beendet in {meta['duration_min']} min -> {outdir}/REPORT.md")

    not_green = [p for p in phase_results if p["status"] != "PASS"]
    return 1 if (not_green or rc_cmp or meta["abbruchgrund"]) else 0


def build_arg_parser() -> argparse.ArgumentParser:
    ap = argparse.ArgumentParser(description="Autonomer Ueber-Nacht-Runner (Audit + Benchmarks + Stress + Deep)")
    ap.add_argument("--root", default=".")
    ap.add_argument("--profil", choices=["smoke", "laptop", "standard"], default="laptop")
    ap.add_argument("--phases", default=",".join(ALL_PHASES), help=f"Kommagetrennt aus {','.join(ALL_PHASES)}")
    ap.add_argument("--no-deep", action="store_true", help="Phase 'deep' (Loom/Miri/ASan/TSan/Fuzz) weglassen")
    ap.add_argument("--crates", help="Optionales Crate-Filter (z. B. store,vector,mvcc)")
    ap.add_argument("--max-hours", type=float, default=8.0, help="Globales Zeitbudget in Stunden (Standard: 8.0)")
    ap.add_argument("--min-free-gb", type=float, default=6.0, help="Minimaler freier Speicher vor Phasenstart (GiB)")
    ap.add_argument("--cool-target-c", type=float, default=80.0)
    ap.add_argument("--cool-wait-sec", type=float, default=120.0)
    ap.add_argument("--phase-cooldown-sec", type=float, default=45.0)
    ap.add_argument("--no-cooldown", action="store_true")
    ap.add_argument("--fuzz-seconds", type=int)
    ap.add_argument("--compare-prev", action="store_true", help="Mit letztem overnight-* Lauf in evidence/ vergleichen")
    ap.add_argument("--compare-with", help="Explizites Vergleichs-Laufverzeichnis")
    ap.add_argument("--resume", help="Unterbrochenen overnight-Lauf fortsetzen")
    ap.add_argument("--resume-latest", action="store_true", help="Letzten overnight-* Lauf fortsetzen")
    ap.add_argument("--dry-run", "--list", dest="dry_run", action="store_true", help="Nur Plan anzeigen, nichts ausfuehren")
    ap.add_argument("--data-dir")
    ap.add_argument("--jobs", type=int)
    ap.add_argument("--mem-limit-gib", type=float)
    ap.add_argument("--out-dir")
    return ap


def main() -> int:
    ap = build_arg_parser()
    args = ap.parse_args()
    return run_overnight(args)


if __name__ == "__main__":
    sys.exit(main())
