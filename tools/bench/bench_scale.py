#!/usr/bin/env python3
"""
bench_scale.py - Hardware-sicherer Skalierungs- und Retrieval-Harness-Runner.

Baut contextra-bench + scale-100k mit --features external-benchmarks, prueft CLI-Flags,
waehlt hardware-angepasste Stufen (tiny / laptop / standard / custom) und sichert auch
bei RSS-Watchdog oder Timeout alle bereits gemessenen scale-100k-Intervalle.
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import os
import platform
import re
import shutil
import sys
import time
from pathlib import Path
from typing import Optional

sys.path.insert(0, str(Path(__file__).resolve().parent))
from bench_lib.stats import git_state, scale_findings  # noqa: E402
from bench_lib import (  # noqa: E402
    FSYNC_MIN_US,
    SignalAbort,
    TelemetryWindow,
    compute_safe_build_jobs,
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
    read_meminfo,
    read_text,
    restore_signal_handlers,
    run_proc_monitored,
    sanitize_paths,
    thermal_cooldown,
    wilson,
    write_atomic,
    write_csv_atomic,
    write_json_atomic,
)

PRESETS = {
    "tiny": [(1_000, 500, 128)],
    "laptop": [(2_000, 1_000, 128), (10_000, 2_000, 128), (25_000, 5_000, 128)],
    "standard": [(10_000, 2_000, 128), (20_000, 5_000, 768), (100_000, 10_000, 128)],
}


def _parse_kv(text: str) -> dict[str, float]:
    out: dict[str, float] = {}
    for m in re.finditer(
        r"^\s*([A-Za-z][^:\n=]{1,40}?)\s*:\s*(-?\d+(?:\.\d+)?)\s*(ms|ns|us|s)?\s*$",
        text,
        re.M,
    ):
        key = re.sub(r"[^A-Za-z0-9]+", "_", m.group(1).replace("@", " at ")).strip("_").lower()
        out[key + (f"_{m.group(3)}" if m.group(3) else "")] = float(m.group(2))
    return out


def _validate_synthetic(work_dir: Path, step_t0: float, min_queries: int) -> tuple[list[str], list[dict]]:
    res_dir = work_dir / "benchmarks" / "results"
    probs: list[str] = []
    rows: list[dict] = []
    if not res_dir.is_dir():
        return ["keine benchmarks/results-Ausgabe erzeugt"], rows
    for f in sorted(res_dir.glob("*.json")):
        try:
            if f.stat().st_mtime < step_t0 - 2:
                probs.append(f"{f.name}: aelter als Lauf (Fixture?)")
            doc = json.loads(f.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            continue
        stack = [("", doc)]
        while stack:
            path, cur = stack.pop()
            if isinstance(cur, dict):
                n = cur.get("total_queries")
                if isinstance(n, (int, float)) and not isinstance(n, bool):
                    ni = int(n)
                    if ni == 0:
                        rows.append({"datei": f.name, "pfad": path, "n": 0, "notiz": "NICHT AUSGEFUEHRT"})
                    else:
                        if ni < min_queries:
                            probs.append(f"{f.name}:{path or '.'} n={ni} < {min_queries}")
                        for k, v in cur.items():
                            if re.search(r"recall|ndcg|mrr|precision|hit", k, re.I) and isinstance(v, (int, float)) and not isinstance(v, bool):
                                p = v / 100.0 if v > 1 else v
                                lo, hi = wilson(round(p * ni), ni)
                                rows.append(
                                    {
                                        "datei": f.name,
                                        "pfad": path,
                                        "n": ni,
                                        "metrik": k,
                                        "wert": round(p, 4),
                                        "ci_low": round(lo, 4),
                                        "ci_high": round(hi, 4),
                                    }
                                )
                for k, v in cur.items():
                    stack.append((f"{path}.{k}" if path else str(k), v))
            elif isinstance(cur, list):
                for i, v in enumerate(cur[:32]):
                    stack.append((f"{path}[{i}]", v))
    return probs, rows


def evaluate_run(kind: str, name: str, status: str, detail: str, cwd: Path, t_step: float, text: str,
                 out_json: Optional[Path], min_queries: int, min_recall: float) -> tuple[str, str, list[list]]:
    """Bewertet die Ausgabe eines Harness-Laufs. rc=0 ohne Messwerte ist rot, nie gruen."""
    problems: list[str] = []
    scale_rows: list[list] = []
    if kind == "syn":
        probs, r_rows = _validate_synthetic(cwd, t_step, min_queries)
        detail = f"{len(r_rows)} Metriken" + (f" | {'; '.join(probs[:3])}" if probs else "")
        if not any(r.get("n") for r in r_rows):
            problems.append("keine Metrik mit ausgefuehrten Abfragen")
    elif kind == "ann":
        kv = _parse_kv(text)
        detail = " ".join(f"{k}={v}" for k, v in list(kv.items())[:5]) or detail
        if not kv:
            problems.append("keine Kennzahlen in der Ausgabe")
    elif kind == "scale":
        try:
            sd = json.loads(out_json.read_text(encoding="utf-8"))
            for x in sd.get("intervals") or []:
                scale_rows.append([name, x["docs_inserted"], round(x["insert_rate_docs_per_sec"], 1),
                                   x["search_p50_ns"], x["search_p95_ns"], x["search_p99_ns"],
                                   round(x["rss_bytes"] / 1048576.0, 1)])
            _metrics, found = scale_findings(sd, min_recall)
            problems += found
            last_docs = scale_rows[-1][1] if scale_rows else 0
            detail = f"{len(scale_rows)} Intervalle (erreicht={last_docs})" + (f" | {detail}" if detail else "")
            if scale_rows and status != "PASS":
                status = "PARTIAL"
        except (AttributeError, OSError, ValueError, KeyError, TypeError) as exc:
            problems.append(f"keine lesbare Ausgabe ({type(exc).__name__})")
    if problems:
        status = "FAIL" if status == "PASS" else status
        detail = " | ".join(([detail] if detail else []) + problems)
    return status, detail, scale_rows


def _write_outputs(
    outdir: Path,
    root: Path,
    meta: dict,
    steps: list[dict],
    scale_rows: list[list],
    telemetry_rows: list[list],
) -> None:
    write_json_atomic(outdir / "results.json", {"meta": meta, "steps": steps}, root=root)
    if scale_rows:
        write_csv_atomic(
            outdir / "scale_curve.csv",
            ["schritt", "dokumente", "einfuegerate_docs_s", "p50_ns", "p95_ns", "p99_ns", "rss_mb"],
            scale_rows,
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
        "# Contextra Skalierungs- & Harness-Bericht (`bench_scale.py`)",
        "",
        f"- Commit: `{meta['commit']}` | ungespeicherte Aenderungen: {meta.get('dirty')} | Preset: `{meta['preset']}` | Dauer: `{meta['duration_min']} min`",
        f"- Host: {meta['host']} | Mem-Limit: `{meta['mem_limit_gib']} GiB`",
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
    if scale_rows:
        lines += [
            "",
            "## Skalierungskurve (`scale-100k`)",
            "",
            "| Schritt | Dokumente | Einfuegen Docs/s | p50 | p95 | p99 | RSS MiB |",
            "|---|---:|---:|---:|---:|---:|---:|",
        ]
        red = {s["schritt"] for s in steps if s["status"] in RED_STATUSES}
        if red & {r[0] for r in scale_rows}:
            lines.insert(-2, f"Rote Schritte ohne gueltige Werte (nur in `scale_curve.csv`): {', '.join(sorted(red))}")
        for r in (r for r in scale_rows if r[0] not in red):
            lines.append(
                f"| `{r[0]}` | {r[1]} | {r[2]} | {fmt_ns(r[3])} | {fmt_ns(r[4])} | {fmt_ns(r[5])} | {r[6]} |"
            )
    write_atomic(outdir / "summary.md", sanitize_paths("\n".join(lines) + "\n", root))

    fails = ["# Fehlerauszuege (`bench_scale.py`)", ""]
    for s in steps:
        if s["status"] in ("FAIL", "TIMEOUT", "PARTIAL", "ABGEBROCHEN", "INVALID"):
            fails += [f"## `{s['schritt']}` ({s['status']})", "", s["detail"], ""]
            lp = outdir / s["log"] if s.get("log") else None
            if lp and lp.is_file():
                fails += ["```", *read_text(lp).splitlines()[-120:], "```", ""]
    write_atomic(outdir / "failures.md", sanitize_paths("\n".join(fails) + "\n", root))


def main() -> int:
    ap = argparse.ArgumentParser(description="Hardware-sicherer Skalierungs- & Retrieval-Harness-Runner")
    ap.add_argument("--root", default=".")
    ap.add_argument("--preset", choices=["tiny", "laptop", "standard", "custom"], default="laptop")
    ap.add_argument("--only", default="synthetic,ann,scale", help="Kommagetrennt aus synthetic,ann,scale")
    ap.add_argument("--docs", type=int, default=10_000, help="Dokumente bei --preset custom")
    ap.add_argument("--step", type=int, default=2_000, help="Schrittweite bei --preset custom")
    ap.add_argument("--dim", type=int, default=128, help="Dimension bei --preset custom")
    ap.add_argument("--queries", type=int, default=200, help="Suchanfragen je Intervall")
    ap.add_argument("--min-queries", type=int, default=200)
    ap.add_argument("--min-recall", type=float, default=0.90)
    ap.add_argument("--data-dir", help="Messverzeichnis auf Blockgeraet")
    ap.add_argument("--mem-limit-gib", type=float)
    ap.add_argument("--cool-target-c", type=float, default=82.0)
    ap.add_argument("--cool-wait-sec", type=float, default=90.0)
    ap.add_argument("--no-cooldown", action="store_true")
    ap.add_argument("--jobs", type=int)
    ap.add_argument("--timeout-faktor", type=float, default=1.0)
    ap.add_argument("--out-dir")
    args = ap.parse_args()

    selected = {x.strip() for x in args.only.split(",") if x.strip()}
    bad_sel = selected - {"synthetic", "ann", "scale"}
    if bad_sel:
        ap.error(f"unbekannte Auswahl in --only: {sorted(bad_sel)}")

    root = Path(args.root).resolve()
    env = os.environ.copy()
    env["CARGO_TERM_COLOR"] = "never"
    env["RUST_BACKTRACE"] = "1"
    env.setdefault("CARGO_PROFILE_RELEASE_DEBUG", "false")

    ok_tc, tc_info = ensure_local_toolchain(root, env)
    if not ok_tc:
        print(f"Fehler: Toolchain nicht nutzbar: {tc_info}", file=sys.stderr)
        return 1
    ws, err = load_workspace_metadata(root, env)
    if ws is None:
        print(f"Fehler bei cargo metadata: {err}", file=sys.stderr)
        return 1

    target_dir = ws["target_dir"]
    start_dt = dt.datetime.now(dt.timezone.utc)
    state = git_state(root)
    commit = state["commit"]

    outdir = Path(args.out_dir).resolve() if args.out_dir else root / "evidence" / f"scale-{start_dt.strftime('%Y%m%dT%H%M%SZ')}-{commit}"
    (outdir / "logs").mkdir(parents=True, exist_ok=True)
    hroot = outdir / "harness"
    hroot.mkdir(parents=True, exist_ok=True)

    base_data = Path(args.data_dir).resolve() if args.data_dir else root / "target" / "bench-data"
    run_data_dir = base_data / f"scale-{os.getpid()}"
    run_data_dir.mkdir(parents=True, exist_ok=True)
    env["TMPDIR"] = str(run_data_dir)
    env["BENCH_DATA_DIR"] = str(run_data_dir)

    mem_info = read_meminfo()
    ncpu = os.cpu_count() or 1
    default_mem_gib = round(min(4.5, max(2.0, (mem_info["mem_total_mb"] / 1024.0) * 0.70)), 2)
    mem_limit_gib = args.mem_limit_gib if args.mem_limit_gib else default_mem_gib
    mem_limit_mb = mem_limit_gib * 1024.0

    try:
        fprobe = fsync_probe(run_data_dir, n=40)
        durability_valid, fwhy = fsync_is_effective(fprobe, FSYNC_MIN_US)
    except OSError as exc:
        fprobe, durability_valid, fwhy = {"error": str(exc)}, False, str(exc)

    meta = {
        **state,
        "preset": args.preset,
        "host": f"{platform.platform()} | {ncpu} CPUs | {mem_info['mem_total_mb'] / 1024:.1f} GiB RAM",
        "rustc": tc_info,
        "start": start_dt.isoformat(timespec="seconds"),
        "duration_min": 0.0,
        "mem_limit_gib": mem_limit_gib,
        "durability_valid": durability_valid,
        "fsync_reason": fwhy,
    }
    write_atomic(outdir / "env.txt", sanitize_paths(json.dumps(meta, indent=2, ensure_ascii=False) + "\n", root))

    steps: list[dict] = []
    scale_rows: list[list] = []
    telemetry_rows: list[list] = []
    t_start = time.time()
    saved_sigs = install_signal_handlers()

    try:
        jobs = args.jobs or compute_safe_build_jobs(ncpu, read_meminfo()["mem_available_mb"] / 1024.0)
        build_env = dict(env)
        build_env["CARGO_BUILD_JOBS"] = str(jobs)

        build_cmd = ["cargo", "build", "--release", "-p", "contextra-bench", "--bins", "--features", "external-benchmarks", "--locked"]
        build_log = outdir / "logs" / "001_harness_build.log"
        print(f"[1] harness_build (jobs={jobs}) ...", end=" ", flush=True)
        t0 = time.time()
        ext_features_ok = True
        with open(build_log, "w", encoding="utf-8") as fh:
            fh.write(f"$ {' '.join(build_cmd)}\n")
            fh.flush()
            rb = run_proc_monitored(build_cmd, root, build_env, fh, int(3600 * args.timeout_faktor), sample_sensors=False)
            if rb.rc != 0 and not rb.timeout:
                ext_features_ok = False
                fb_cmd = ["cargo", "build", "--release", "-p", "contextra-bench", "--bins", "--locked"]
                fh.write(f"\n# FEATURE_BUILD_FAIL (external-benchmarks): Fallback-Build ohne external-benchmarks\n$ {' '.join(fb_cmd)}\n")
                fh.flush()
                rb = run_proc_monitored(fb_cmd, root, build_env, fh, int(3600 * args.timeout_faktor), sample_sensors=False)
        build_status = "PASS" if rb.rc == 0 and not rb.timeout else ("TIMEOUT" if rb.timeout else "FAIL")
        build_detail = f"rc={rb.rc}" + (" | FEATURE_BUILD_FAIL: external-benchmarks (Fallback-Build aktiv)" if not ext_features_ok and build_status == "PASS" else "")
        steps.append(
            {
                "schritt": "harness_build",
                "status": build_status,
                "quality": "CLEAN" if build_status == "PASS" else "INVALID",
                "sekunden": round(time.time() - t0, 1),
                "rss_mb": round(rb.rss_mb, 1),
                "detail": build_detail,
                "log": "logs/001_harness_build.log",
            }
        )
        print(f"{build_status} ({steps[-1]['sekunden']}s)")
        _write_outputs(outdir, root, meta, steps, scale_rows, telemetry_rows)

        if build_status != "PASS":
            return 1

        rel = target_dir / "release"
        run_list: list[tuple[str, list[str], Path, int, str, Optional[Path]]] = []
        if "synthetic" in selected:
            run_list.append(("harness_synthetisch", [str(rel / "contextra-bench")], hroot / "work_syn", 1800, "syn", None))
        if "ann" in selected:
            if not ext_features_ok:
                steps.append(
                    {
                        "schritt": "harness_ann_synthetisch",
                        "status": "FAIL",
                        "quality": "INVALID",
                        "sekunden": 0.0,
                        "rss_mb": 0.0,
                        "detail": "FEATURE_BUILD_FAIL: external-benchmarks nicht kompilierbar (siehe 001_harness_build.log)",
                        "log": "logs/001_harness_build.log",
                    }
                )
            else:
                run_list.append(("harness_ann_synthetisch", [str(rel / "contextra-bench"), "--ann"], hroot / "work_ann", 1800, "ann", None))
        if "scale" in selected:
            ladder = [(args.docs, args.step, args.dim)] if args.preset == "custom" else PRESETS[args.preset]
            for docs, stp, dim in ladder:
                nm = f"harness_scale__{docs}" + ("" if dim == 128 else f"x{dim}")
                out_json = hroot / f"{nm}.json"
                cmd = [
                    str(rel / "scale-100k"),
                    "--docs", str(docs),
                    "--step", str(stp),
                    "--dim", str(dim),
                    "--queries", str(args.queries),
                    "--seed", "42",
                    "--out", str(out_json),
                ]
                run_list.append((nm, cmd, hroot / f"work_{nm}", max(1800, docs // 20), "scale", out_json))

        for idx, (name, cmd, cwd, base_to, kind, out_json) in enumerate(run_list, start=2):
            # Ausgaben eines frueheren Laufs im selben --out-dir zaehlen nie als Ergebnis
            shutil.rmtree(cwd, ignore_errors=True)
            if out_json is not None:
                out_json.unlink(missing_ok=True)
            cwd.mkdir(parents=True, exist_ok=True)
            log_rel = f"logs/{idx:03d}_{name}.log"
            log_path = outdir / log_rel
            print(f"[{idx}] {name} ...", end=" ", flush=True)
            t_step = time.time()
            with open(log_path, "w", encoding="utf-8") as fh:
                if not args.no_cooldown:
                    cd = thermal_cooldown(args.cool_target_c, args.cool_wait_sec)
                    fh.write(f"# Cooldown: {json.dumps(cd)}\n")
                fh.write(f"$ {' '.join(cmd)}\n")
                fh.flush()
                tw = TelemetryWindow()
                tw.start()
                rr = run_proc_monitored(
                    cmd,
                    cwd,
                    build_env,
                    fh,
                    int(base_to * args.timeout_faktor),
                    mem_limit_mb=mem_limit_mb,
                    hard_mem_limit=True,
                    sample_sensors=True,
                )
                tel = tw.finish(temp_peak_c=rr.temp_peak_c, mem_avail_min_mb=rr.mem_avail_min_mb)

            for item in run_data_dir.iterdir():
                shutil.rmtree(item, ignore_errors=True) if item.is_dir() else item.unlink(missing_ok=True)

            text = read_text(log_path)
            detail = ""
            status = "PASS" if rr.rc == 0 and not rr.timeout and not rr.mem_exceeded else "FAIL"
            if rr.timeout:
                status = "TIMEOUT"
                detail = f"Zeitlimit ({base_to}s) ueberschritten"
            elif rr.mem_exceeded:
                status = "FAIL"
                detail = f"Speicherlimit {mem_limit_gib:.1f} GiB ueberschritten (Peak {rr.rss_mb / 1024:.2f} GiB)"
            elif rr.rc != 0:
                detail = f"rc={rr.rc}"

            status, detail, rows = evaluate_run(kind, name, status, detail, cwd, t_step, text, out_json,
                                                args.min_queries, args.min_recall)
            scale_rows.extend(rows)

            quality, q_reasons, q_notes = grade_quality(
                tel,
                is_durability=False,
                durability_valid=durability_valid,
            )
            if q_reasons:
                detail = (detail + " | " if detail else "") + "; ".join(q_reasons)

            status = resolve_step_status(status, quality)
            dt_s = round(time.time() - t_step, 1)
            steps.append(
                {
                    "schritt": name,
                    "status": status,
                    "quality": quality,
                    "sekunden": dt_s,
                    "rss_mb": round(rr.rss_mb, 1),
                    "temp_peak_c": tel.get("temp_peak_c"),
                    "swap_io_pages": tel.get("swap_io_pages"),
                    "detail": detail,
                    "log": log_rel,
                }
            )
            telemetry_rows.append(
                [
                    name,
                    status,
                    quality,
                    tel.get("temp_before_c"),
                    tel.get("temp_peak_c"),
                    tel.get("temp_after_c"),
                    tel.get("swap_io_pages"),
                    tel.get("major_faults"),
                    tel.get("governor"),
                    round(rr.rss_mb, 1),
                    "; ".join(q_reasons + q_notes),
                ]
            )
            print(f"{status} [{quality}] ({dt_s}s) {detail[:80]}")
            meta["duration_min"] = round((time.time() - t_start) / 60.0, 2)
            _write_outputs(outdir, root, meta, steps, scale_rows, telemetry_rows)

    except (KeyboardInterrupt, SignalAbort) as exc:
        meta["abbruchgrund"] = f"Abbruch ({type(exc).__name__})"
        print(f"\nAbgebrochen: {meta['abbruchgrund']} -> Teilergebnisse gesichert in {outdir}")
    finally:
        restore_signal_handlers(saved_sigs)
        shutil.rmtree(run_data_dir, ignore_errors=True)

    meta["duration_min"] = round((time.time() - t_start) / 60.0, 2)
    _write_outputs(outdir, root, meta, steps, scale_rows, telemetry_rows)
    bad = [s for s in steps if s["status"] in RED_STATUSES]
    print(f"\nFertig in {meta['duration_min']} min. Schritte={len(steps)}, rot={len(bad)} -> {outdir}/summary.md")
    return 1 if (bad or meta.get("abbruchgrund")) else 0


if __name__ == "__main__":
    sys.exit(main())
