#!/usr/bin/env python3
"""
bench_verify.py - Feingranularer Audit-, Static-Gate-, Fsync-, Stress- und Deep-Check-Runner.

Eigenschaften:
- Per-Crate `cargo clippy --no-deps` (Fehler in contextra-crypto blockieren nicht contextra-store!)
- Fsync-Syscall-Nachweis per strace auf realem Blockmedium (D-01)
- Stress-Suite mit cargo-nextest (oder cargo test Fallback), optionalem LTO=off fuer
  RAM-schonende Release-Testbuilds (--stress-fast-build) und Feature-Fallback bei
  defekten optionalen Features (z. B. contextra-vector experimental-diskann)
- Deep-Suites: loom, miri, asan, tsan, fuzz mit isolierten CARGO_TARGET_DIRs
- Fehlertolerant: jeder Fehler wird sauber protokolliert, nachfolgende Schritte laufen weiter
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import os
import platform
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path
from typing import Optional

sys.path.insert(0, str(Path(__file__).resolve().parent))
from bench_lib.stats import git_state  # noqa: E402
from bench_lib import hygiene  # noqa: E402
from bench_lib import (  # noqa: E402
    E2E_BIN_CMD,
    E2E_CRATE,
    FSYNC_MIN_US,
    SignalAbort,
    compute_safe_build_jobs,
    e2e_bin_path,
    ensure_local_toolchain,
    install_signal_handlers,
    load_workspace_metadata,
    md_cell,
    panic_surface,
    read_meminfo,
    read_text,
    required_features,
    restore_signal_handlers,
    run_proc_monitored,
    sanitize_paths,
    short_crate_name,
    unsafe_count,
    write_atomic,
    write_csv_atomic,
    write_json_atomic,
)

ALL_SUITES = ["static", "fsync", "stress", "loom", "miri", "asan", "tsan", "fuzz"]
STRESS_FEATURES = ("fault-injection", "test-hooks", "inspect")
LOOM_CRITICAL = {"store", "engine", "testkit"}  # Workspace-Crates mit Loom-Modellen (vgl. bench_all.py)
TSAN_CRATES = {"store", "engine", "vector"}

FSYNC_TRACE_LINE = re.compile(
    r"^\s*(?:\[pid\s+\d+\]\s+|\d+\s+)?"
    r"(?:(?P<call>fsync|fdatasync|sync_file_range)\(|<\.\.\. (?P<resumed>fsync|fdatasync|sync_file_range) resumed)"
    r".*?\)\s+=\s+(?P<ret>-?\d+).*<(?P<secs>\d+\.\d+)>\s*$",
    re.M,
)


def parse_fsync_trace(text: str) -> dict:
    calls, failed, latency_us = 0, 0, []
    for m in FSYNC_TRACE_LINE.finditer(text):
        if int(m["ret"]) < 0:
            failed += 1
            continue
        calls += 1
        if (m["call"] or m["resumed"]) != "sync_file_range":
            latency_us.append(float(m["secs"]) * 1e6)
    return {"calls": calls, "failed": failed, "latency_us": latency_us}


def evaluate_fsync_trace(rc: Optional[int], trace: str, stderr: str, min_us: float) -> tuple[str, str, dict]:
    parsed = parse_fsync_trace(trace)
    lat = sorted(parsed["latency_us"])
    median = lat[len(lat) // 2] if lat else 0.0
    metrics = {"fsync_calls": parsed["calls"], "fsync_fehlgeschlagen": parsed["failed"], "fsync_median_us": round(median, 1)}
    if rc != 0:
        if "Operation not permitted" in stderr and not parsed["calls"]:
            return "SKIPPED", "strace nicht erlaubt (ptrace)", metrics
        return "FAIL", f"Bench unter strace abgebrochen (rc={rc})", metrics
    if parsed["failed"]:
        return "FAIL", f"{parsed['failed']} Sync-Syscalls mit Fehler", metrics
    if not parsed["calls"]:
        return "FAIL", "KEIN fsync/fdatasync-Syscall im Always-Sync-Pfad (P0)", metrics
    if not lat:
        return "UNGUELTIG", "nur sync_file_range beobachtet", metrics
    if median < min_us:
        return "UNGUELTIG", f"Median {median:.1f} us < {min_us:g} us (kein wirksamer Flush)", metrics
    return "PASS", f"{parsed['calls']} Sync-Syscalls, Median {median:.1f} us", metrics


def _first_errors(text: str, n: int = 3) -> str:
    errs = re.findall(r"^error(?:\[\w+\])?: .+$", text, re.M)
    return " | ".join(errs[:n])


def _run_cmd_step(
    name: str,
    group: str,
    cmd: list[str],
    cwd: Path,
    env: dict[str, str],
    outdir: Path,
    idx: int,
    timeout: int,
    mem_limit_mb: float = 0.0,
) -> dict:
    log_rel = f"logs/{idx:03d}_{re.sub(r'[^A-Za-z0-9_.-]', '_', name)}.log"
    log_path = outdir / log_rel
    t0 = time.time()
    with open(log_path, "w", encoding="utf-8") as fh:
        fh.write(f"$ {' '.join(cmd)}\n")
        fh.flush()
        rr = run_proc_monitored(cmd, cwd, env, fh, timeout, mem_limit_mb=mem_limit_mb, sample_sensors=False)
    text = read_text(log_path)
    if rr.timeout:
        status, detail = "TIMEOUT", f"Zeitlimit {timeout}s ueberschritten"
    elif rr.mem_exceeded:
        status, detail = "FAIL", f"Speicherlimit {mem_limit_mb / 1024:.1f} GiB ueberschritten"
    elif rr.rc == 0:
        status, detail = "PASS", "ok"
    else:
        status, detail = "FAIL", (_first_errors(text) or f"rc={rr.rc}")[:240]
    return {
        "schritt": name,
        "gruppe": group,
        "status": status,
        "rc": rr.rc,
        "sekunden": round(time.time() - t0, 1),
        "rss_mb": round(rr.rss_mb, 1),
        "detail": detail,
        "log": log_rel,
    }


def _write_outputs(
    outdir: Path,
    root: Path,
    meta: dict,
    steps: list[dict],
    clippy_rows: list[list],
) -> None:
    write_json_atomic(outdir / "results.json", {"meta": meta, "steps": steps}, root=root)
    if clippy_rows:
        write_csv_atomic(
            outdir / "clippy_by_crate.csv",
            ["crate", "status", "fehler_anzahl", "sekunden", "detail"],
            clippy_rows,
            root=root,
        )
    lines = [
        "# Contextra Verifikations- & Audit-Bericht (`bench_verify.py`)",
        "",
        f"- Commit: `{meta['commit']}` | Profil: `{meta['profil']}` | Suites: `{','.join(meta['suites'])}` | Dauer: `{meta['duration_min']} min`",
        f"- Host: {meta['host']} | Stress-Runner: `{meta['stress_runner']}` | Fast-Build: `{meta['stress_fast_build']}`",
        "",
        "## Schritte",
        "",
        "| Gruppe | Schritt | Status | Sek | RSS MiB | Detail |",
        "|---|---|---|---:|---:|---|",
    ]
    for s in steps:
        lines.append(
            f"| {md_cell(s['gruppe'])} | `{md_cell(s['schritt'])}` | {md_cell(s['status'])} | {s['sekunden']} | {s['rss_mb']} | {md_cell(s['detail'][:120])} |"
        )
    if clippy_rows:
        lines += [
            "",
            "## Per-Crate Clippy (`--no-deps`)",
            "",
            "| Crate | Status | Fehler | Sek | Detail |",
            "|---|---|---:|---:|---|",
        ]
        for r in clippy_rows:
            lines.append(f"| `{md_cell(r[0])}` | {md_cell(r[1])} | {r[2]} | {r[3]} | {md_cell(str(r[4])[:100])} |")
    write_atomic(outdir / "summary.md", sanitize_paths("\n".join(lines) + "\n", root))

    fails = ["# Fehlerauszuege (`bench_verify.py`)", ""]
    for s in steps:
        if s["status"] in ("FAIL", "TIMEOUT", "PARTIAL", "UNGUELTIG"):
            fails += [f"## `{s['schritt']}` ({s['status']})", "", s["detail"], ""]
            lp = outdir / s["log"] if s.get("log") else None
            if lp and lp.is_file():
                fails += ["```", *read_text(lp).splitlines()[-120:], "```", ""]
    write_atomic(outdir / "failures.md", sanitize_paths("\n".join(fails) + "\n", root))


def hygiene_snapshot() -> dict:
    """B-1071: Messhygiene-Zustand fuer den Bericht (Verify misst keine Zeiten, meldet aber DEGRADED)."""
    def _flag(path: Path) -> Optional[bool]:
        try:
            return path.read_text().strip() == "1"
        except OSError:
            return None
    amd = _flag(hygiene.AMD_BOOST_PATH)
    nt = _flag(hygiene.INTEL_NO_TURBO_PATH)
    degraded = hygiene.turbo_gate(amd, nt) + hygiene.swap_limit_gate(hygiene.cgroup_swap_max())
    if not degraded:
        klasse = "CLEAN"
    else:
        klasse = "UNGEPRUEFT" if all(map(hygiene.is_unverifiable, degraded)) else "DEGRADED"
    return {"klasse": klasse, "gruende": degraded}


def waehle_crates(alle: list, only: Optional[str]) -> tuple[list, list]:
    """Waehlt Workspace-Crates nach --crates/--only. Liefert (Auswahl, unbekannte Namen); Namen mit oder ohne 'contextra-'."""
    if not only:
        return list(alle), []
    gewuenscht = [x.strip() for x in only.split(",") if x.strip()]
    kurz = {short_crate_name(c) for c in alle}
    unbekannt = sorted({x for x in gewuenscht if short_crate_name(x) not in kurz and x not in alle})
    wanted = {short_crate_name(x) for x in gewuenscht}
    sel = [c for c in alle if short_crate_name(c) in wanted or c in gewuenscht]
    return sel, unbekannt


def main() -> int:
    ap = argparse.ArgumentParser(description="Feingranularer Audit-, Static-, Fsync-, Stress- & Deep-Check-Runner")
    ap.add_argument("--root", default=".")
    ap.add_argument("--suites", default="static,fsync", help=f"Kommagetrennt aus {','.join(ALL_SUITES)}")
    ap.add_argument("--crates", "--only", dest="only", help="Crates (Kurznamen, z. B. store,vector)")
    ap.add_argument("--profil", choices=["smoke", "laptop", "standard"], default="laptop")
    ap.add_argument("--stress-runner", choices=["auto", "nextest", "cargo"], default="auto")
    ap.add_argument("--stress-fast-build", dest="stress_fast_build", action="store_true", default=None)
    ap.add_argument("--no-stress-fast-build", dest="stress_fast_build", action="store_false")
    ap.add_argument("--stress-runs", type=int)
    ap.add_argument("--include-ignored", action="store_true")
    ap.add_argument("--fuzz-seconds", type=int)
    ap.add_argument("--loom-preemptions", type=int)
    ap.add_argument("--panic-baseline", help="JSON-Datei fuer Panic-Ratchet")
    ap.add_argument("--jobs", type=int)
    ap.add_argument("--mem-limit-gib", type=float)
    ap.add_argument("--data-dir")
    ap.add_argument("--resume")
    ap.add_argument("--out-dir")
    ap.add_argument("--list", action="store_true", help="Geplante Schritte anzeigen")
    args = ap.parse_args()

    suites = [x.strip() for x in args.suites.split(",") if x.strip()]
    bad_suites = set(suites) - set(ALL_SUITES)
    if bad_suites:
        ap.error(f"unbekannte Suites: {sorted(bad_suites)}")

    root = Path(args.root).resolve()
    env = os.environ.copy()
    env["CARGO_TERM_COLOR"] = "never"
    env["RUST_BACKTRACE"] = "1"
    for prof_name in ("RELEASE", "BENCH", "TEST", "DEV"):
        env.setdefault(f"CARGO_PROFILE_{prof_name}_DEBUG", "false")

    ok_tc, tc_info = ensure_local_toolchain(root, env)
    if not ok_tc:
        print(f"Fehler: Toolchain nicht nutzbar: {tc_info}", file=sys.stderr)
        return 1
    ws, err = load_workspace_metadata(root, env)
    if ws is None:
        print(f"Fehler bei cargo metadata: {err}", file=sys.stderr)
        return 1

    pkgs = ws["pkgs"]
    target_dir = ws["target_dir"]
    all_crates = sorted(pkgs)
    sel_crates, unbekannt = waehle_crates(all_crates, args.only)
    if unbekannt:
        print(f"Fehler: --crates nennt unbekannte Crates {unbekannt}. Bekannt: {[short_crate_name(c) for c in all_crates]}",
              file=sys.stderr)
        return 2
    if not sel_crates:
        print("Fehler: --crates ergibt keine Crates, es gibt nichts zu pruefen", file=sys.stderr)
        return 2

    has_nextest = shutil.which("cargo-nextest", path=env.get("PATH")) is not None
    stress_runner = ("nextest" if has_nextest else "cargo") if args.stress_runner == "auto" else args.stress_runner
    fast_build = (args.profil in ("smoke", "laptop")) if args.stress_fast_build is None else args.stress_fast_build

    if args.list:
        print(f"Suites: {suites}")
        print(f"Crates ({len(sel_crates)}): {[short_crate_name(c) for c in sel_crates]}")
        print(f"Stress-Runner: {stress_runner} (fast_build={fast_build})")
        return 0

    start_dt = dt.datetime.now(dt.timezone.utc)
    state = git_state(root)
    commit = state["commit"]

    if args.resume:
        outdir = Path(args.resume).resolve()
    elif args.out_dir:
        outdir = Path(args.out_dir).resolve()
    else:
        outdir = root / "evidence" / f"verify-{start_dt.strftime('%Y%m%dT%H%M%SZ')}-{commit}"
    if args.resume and (outdir / "results.json").is_file():
        old = json.loads((outdir / "results.json").read_text(encoding="utf-8")).get("meta") or {}
        if old.get("commit") != commit or old.get("diff_sha256", "") != state["diff_sha256"]:
            print(f"Fehler: {outdir} stammt von einem anderen Stand (Commit {old.get('commit')}, jetzt {commit} "
                  "oder andere ungespeicherte Aenderungen); Ergebnisse werden nicht gemischt.", file=sys.stderr)
            return 1
    (outdir / "logs").mkdir(parents=True, exist_ok=True)

    base_data = Path(args.data_dir).resolve() if args.data_dir else root / "target" / "bench-data"
    run_data_dir = base_data / f"verify-{os.getpid()}"
    run_data_dir.mkdir(parents=True, exist_ok=True)
    env["TMPDIR"] = str(run_data_dir)
    env["BENCH_DATA_DIR"] = str(run_data_dir)

    mem_info = read_meminfo()
    ncpu = os.cpu_count() or 1
    mem_limit_mb = args.mem_limit_gib * 1024.0 if args.mem_limit_gib else max(2048.0, mem_info["mem_total_mb"] * 0.78)
    nightly = read_text(root / "tools" / "nightly-version").strip() or "nightly"

    meta = {
        **state,
        "profil": args.profil,
        "suites": suites,
        "host": f"{platform.platform()} | {ncpu} CPUs | {mem_info['mem_total_mb'] / 1024:.1f} GiB RAM",
        "rustc": tc_info,
        "start": start_dt.isoformat(timespec="seconds"),
        "duration_min": 0.0,
        "stress_runner": stress_runner,
        "stress_fast_build": fast_build,
        "hygiene": hygiene_snapshot(),
    }
    write_atomic(outdir / "env.txt", sanitize_paths(json.dumps(meta, indent=2, ensure_ascii=False) + "\n", root))

    prev_steps: dict[str, dict] = {}
    if args.resume and (outdir / "results.json").is_file():
        try:
            prev_steps = {s["schritt"]: s for s in json.loads((outdir / "results.json").read_text(encoding="utf-8")).get("steps", [])}
        except (OSError, ValueError):
            pass

    steps: list[dict] = []
    clippy_rows: list[list] = []
    t_start = time.time()
    step_idx = 0
    saved_sigs = install_signal_handlers()

    def _record(step: dict) -> None:
        steps.append(step)
        print(f"  [{step['schritt']}] {step['status']} ({step['sekunden']}s) {step['detail'][:80]}")
        meta["duration_min"] = round((time.time() - t_start) / 60.0, 2)
        _write_outputs(outdir, root, meta, steps, clippy_rows)

    try:
        jobs = args.jobs or compute_safe_build_jobs(ncpu, read_meminfo()["mem_available_mb"] / 1024.0)
        run_env = dict(env)
        run_env["CARGO_BUILD_JOBS"] = str(jobs)

        # 1. STATIC SUITE
        if "static" in suites:
            print("=== Suite: static ===")
            # unsafe inventory
            step_idx += 1
            u_map = {short_crate_name(c): unsafe_count(pkgs[c]["dir"]) for c in sel_crates}
            u_nz = {k: v for k, v in u_map.items() if v}
            _record(
                {
                    "schritt": "unsafe_inventar",
                    "gruppe": "static",
                    "status": "PASS",
                    "rc": 0,
                    "sekunden": 0.1,
                    "rss_mb": 0.0,
                    "detail": f"{sum(u_nz.values())} unsafe in {len(u_nz)} Crates: "
                    + ", ".join(f"{k}={v}" for k, v in sorted(u_nz.items(), key=lambda kv: -kv[1])),
                    "log": "",
                }
            )

            # panic surface + optional baseline ratchet
            step_idx += 1
            p_map = {short_crate_name(c): panic_surface(pkgs[c]["dir"]) for c in sel_crates}
            p_tot = {k: sum(v.values()) for k, v in p_map.items()}
            p_status = "PASS"
            p_detail = f"{sum(p_tot.values())} Panic-Stellen im Nicht-Test-Code"
            if args.panic_baseline and Path(args.panic_baseline).is_file():
                try:
                    base = json.loads(Path(args.panic_baseline).read_text(encoding="utf-8"))
                    worse = [f"{k}:{v}>{base[k]}" for k, v in p_tot.items() if k in base and v > int(base[k])]
                    if worse:
                        p_status = "FAIL"
                        p_detail += " | Ratchet verletzt: " + ", ".join(worse)
                except (OSError, ValueError):
                    pass
            _record(
                {
                    "schritt": "panic_flaeche",
                    "gruppe": "static",
                    "status": p_status,
                    "rc": 0 if p_status == "PASS" else 1,
                    "sekunden": 0.2,
                    "rss_mb": 0.0,
                    "detail": p_detail,
                    "log": "",
                }
            )

            # bench_inventory_gate & erasure_gates
            step_idx += 1
            _record(_run_cmd_step("bench_inventory_gate", "static", [sys.executable, str(root / "tools" / "checks" / "bench_inventory_gate.py")], root, run_env, outdir, step_idx, 120))
            if (root / "tools" / "checks" / "erasure_gates.py").is_file():
                step_idx += 1
                _record(_run_cmd_step("erasure_gates", "static", [sys.executable, str(root / "tools" / "checks" / "erasure_gates.py")], root, run_env, outdir, step_idx, 120))

            # fmt, deny, audit
            step_idx += 1
            _record(_run_cmd_step("fmt", "static", ["cargo", "fmt", "--all", "--", "--check"], root, run_env, outdir, step_idx, 600))
            if shutil.which("cargo-deny", path=run_env.get("PATH")):
                step_idx += 1
                _record(_run_cmd_step("deny", "static", ["cargo", "deny", "check"], root, run_env, outdir, step_idx, 900))
            if shutil.which("cargo-audit", path=run_env.get("PATH")):
                step_idx += 1
                _record(_run_cmd_step("audit", "static", ["cargo", "audit"], root, run_env, outdir, step_idx, 900))

            # Per-Crate Clippy (--no-deps)
            for c in sel_crates:
                sc = short_crate_name(c)
                sname = f"clippy__{sc}"
                if prev_steps.get(sname, {}).get("status") == "PASS":
                    _record(prev_steps[sname])
                    continue
                step_idx += 1
                st = _run_cmd_step(
                    sname,
                    "static",
                    ["cargo", "clippy", "-p", c, "--no-deps", "--all-targets", "--locked", "--", "-D", "warnings"],
                    root,
                    run_env,
                    outdir,
                    step_idx,
                    1800,
                )
                ltxt = read_text(outdir / st["log"]) if st["log"] else ""
                err_cnt = len(re.findall(r"^error(?:\[\w+\])?:", ltxt, re.M))
                clippy_rows.append([sc, st["status"], err_cnt, st["sekunden"], st["detail"]])
                _record(st)

        # 2. FSYNC SUITE
        if "fsync" in suites and "contextra-store" in pkgs:
            print("=== Suite: fsync ===")
            step_idx += 1
            log_rel = f"logs/{step_idx:03d}_fsync_syscall_check.log"
            log_path = outdir / log_rel
            t0 = time.time()
            if not shutil.which("strace"):
                _record({"schritt": "fsync_syscall_check", "gruppe": "fsync", "status": "SKIPPED", "rc": None, "sekunden": 0.0, "rss_mb": 0.0, "detail": "strace fehlt", "log": ""})
            else:
                p_build = subprocess.run(
                    ["cargo", "bench", "-p", "contextra-store", "--bench", "lsm_commit_probe_bench", "--no-run", "--locked", "--message-format=json"],
                    cwd=root,
                    env=run_env,
                    capture_output=True,
                    text=True,
                    timeout=1800,
                )
                exe = None
                for line in p_build.stdout.splitlines():
                    try:
                        m = json.loads(line)
                    except ValueError:
                        continue
                    if m.get("reason") == "compiler-artifact" and m.get("executable") and m.get("target", {}).get("name") == "lsm_commit_probe_bench":
                        exe = m["executable"]
                if p_build.returncode != 0 or not exe:
                    write_atomic(log_path, p_build.stdout + "\n" + p_build.stderr)
                    _record({"schritt": "fsync_syscall_check", "gruppe": "fsync", "status": "FAIL", "rc": p_build.returncode, "sekunden": round(time.time() - t0, 1), "rss_mb": 0.0, "detail": "lsm_commit_probe_bench Build fehlgeschlagen", "log": log_rel})
                else:
                    trace_file = outdir / "logs" / "strace_fsync.txt"
                    trace_file.unlink(missing_ok=True)
                    st_env = dict(run_env, LC_ALL="C")
                    cmd = ["strace", "-f", "-T", "-o", str(trace_file), "-e", "trace=fsync,fdatasync,sync_file_range", exe, "--bench", "single_writer_1put_per_commit", "--warm-up-time", "0.3", "--measurement-time", "1", "--sample-size", "10", "--noplot"]
                    p_run = subprocess.run(cmd, cwd=root, env=st_env, capture_output=True, text=True, timeout=600)
                    txt = read_text(trace_file)
                    write_atomic(log_path, f"$ {' '.join(cmd)}\nrc={p_run.returncode}\n{p_run.stdout[-1500:]}\n{p_run.stderr[-1500:]}\n\n{txt}")
                    st, msg, _metrics = evaluate_fsync_trace(p_run.returncode, txt, p_run.stderr, FSYNC_MIN_US)
                    _record({"schritt": "fsync_syscall_check", "gruppe": "fsync", "status": st, "rc": p_run.returncode, "sekunden": round(time.time() - t0, 1), "rss_mb": 0.0, "detail": msg, "log": log_rel})

        # 3. STRESS SUITE
        if "stress" in suites:
            print("=== Suite: stress ===")
            stress_runs = args.stress_runs if args.stress_runs is not None else (1 if args.profil == "smoke" else (2 if args.profil == "laptop" else 3))
            for c in sel_crates:
                sc = short_crate_name(c)
                sname = f"stress__{sc}"
                if prev_steps.get(sname, {}).get("status") == "PASS":
                    _record(prev_steps[sname])
                    continue
                pkg = pkgs[c]
                if not any(("test" in t["kind"] or "lib" in t["kind"] or "bin" in t["kind"]) for t in pkg["targets"]):
                    continue
                step_idx += 1
                log_rel = f"logs/{step_idx:03d}_{sname}.log"
                log_path = outdir / log_rel
                t0 = time.time()

                jobs_now = args.jobs or compute_safe_build_jobs(ncpu, read_meminfo()["mem_available_mb"] / 1024.0)
                s_env = dict(env)
                s_env["CARGO_BUILD_JOBS"] = str(jobs_now)
                if fast_build:
                    # Nur fuer Stress-Testkompilierung: verhindert 3600s-OOM/Link-Timeouts auf 9.7 GiB Host
                    s_env["CARGO_PROFILE_RELEASE_LTO"] = "off"
                    s_env["CARGO_PROFILE_RELEASE_CODEGEN_UNITS"] = "4"

                req = required_features(pkg)
                feats = sorted({f for f in STRESS_FEATURES if f in pkg["features"]} | req)
                feat_args = ["--features", ",".join(feats)] if feats else []
                feature_failed = False

                with open(log_path, "w", encoding="utf-8") as fh:
                    # e2e braucht das Release-Binary des aktuellen Stands; ohne frischen Build kein Testlauf
                    if c == E2E_CRATE:
                        fh.write(f"$ {' '.join(E2E_BIN_CMD)}\n")
                        fh.flush()
                        rb = run_proc_monitored(E2E_BIN_CMD, root, s_env, fh, 3600, sample_sensors=False)
                        if rb.rc != 0 or rb.timeout:
                            _record({"schritt": sname, "gruppe": "stress", "status": "TIMEOUT" if rb.timeout else "FAIL", "rc": rb.rc, "sekunden": round(time.time() - t0, 1), "rss_mb": round(rb.rss_mb, 1), "detail": "Build des Binaries contextra fehlgeschlagen; e2e nicht ausgefuehrt", "log": log_rel})
                            continue
                        s_env["CONTEXTRA_BIN"] = str(e2e_bin_path(target_dir))

                    # Build-Check mit Feature-Fallback
                    b_cmd = ["cargo", "test", "--release", "-p", c, "--locked", "--no-run"] + feat_args
                    fh.write(f"$ {' '.join(b_cmd)}\n")
                    fh.flush()
                    rb = run_proc_monitored(b_cmd, root, s_env, fh, 2400, sample_sensors=False)
                    if rb.rc != 0 and feat_args:
                        feature_failed = True
                        fh.write("\n# FEATURE_BUILD_FAIL: Fallback-Lauf ohne optionale Features\n")
                        fh.flush()
                        feat_args = []
                        b_cmd = ["cargo", "test", "--release", "-p", c, "--locked", "--no-run"]
                        rb = run_proc_monitored(b_cmd, root, s_env, fh, 2400, sample_sensors=False)

                    if rb.rc != 0 or rb.timeout:
                        _record({"schritt": sname, "gruppe": "stress", "status": "TIMEOUT" if rb.timeout else "FAIL", "rc": rb.rc, "sekunden": round(time.time() - t0, 1), "rss_mb": round(rb.rss_mb, 1), "detail": "Test-Build fehlgeschlagen", "log": log_rel})
                        continue

                    all_ok = True
                    peak_rss = rb.rss_mb
                    for r_i in range(stress_runs):
                        if stress_runner == "nextest":
                            rcmd = ["cargo", "nextest", "run", "--release", "-p", c, "--locked", "--no-fail-fast"] + feat_args
                            if args.include_ignored:
                                rcmd += ["--run-ignored", "all"]
                        else:
                            rcmd = ["cargo", "test", "--release", "-p", c, "--locked", "--no-fail-fast"] + feat_args + ["--"]
                            if r_i % 2 == 1:
                                rcmd.append("--test-threads=1")
                            if args.include_ignored:
                                rcmd.append("--include-ignored")
                        fh.write(f"\n##### Lauf {r_i + 1}/{stress_runs}: {' '.join(rcmd)}\n")
                        fh.flush()
                        rr = run_proc_monitored(rcmd, root, s_env, fh, 2400, mem_limit_mb=mem_limit_mb, sample_sensors=False)
                        peak_rss = max(peak_rss, rr.rss_mb)
                        if rr.rc != 0 or rr.timeout or rr.mem_exceeded:
                            all_ok = False

                status = "FAIL" if (feature_failed or not all_ok) else "PASS"
                detail = (
                    f"{stress_runs}x {stress_runner}"
                    + (" (fast-build)" if fast_build else "")
                    + (" | FEATURE_BUILD_FAIL (Fallback lief)" if feature_failed else "")
                )
                _record({"schritt": sname, "gruppe": "stress", "status": status, "rc": 0 if status == "PASS" else 1, "sekunden": round(time.time() - t0, 1), "rss_mb": round(peak_rss, 1), "detail": detail, "log": log_rel})

        # 4. DEEP SUITES (loom, miri, asan, tsan, fuzz)
        if "loom" in suites:
            print("=== Suite: loom ===")
            preempt = args.loom_preemptions or (2 if args.profil in ("smoke", "laptop") else 3)
            for c in sel_crates:
                sc = short_crate_name(c)
                d = pkgs[c]["dir"]
                loom_tests = [t["name"] for t in pkgs[c]["targets"] if "test" in t["kind"] and t["name"].startswith("loom")]
                if not loom_tests and sc not in LOOM_CRITICAL:
                    continue
                if not loom_tests:
                    step_idx += 1
                    _record({"schritt": f"loom__{sc}", "gruppe": "loom", "status": "SKIPPED", "rc": None, "sekunden": 0.0, "rss_mb": 0.0, "detail": "keine tests/loom_*.rs", "log": ""})
                    continue
                step_idx += 1
                l_env = dict(run_env)
                l_env["RUSTFLAGS"] = (l_env.get("RUSTFLAGS", "") + " --cfg loom --cfg contextra_loom").strip()
                l_env["CARGO_TARGET_DIR"] = str(target_dir / "loom")
                l_env["LOOM_MAX_PREEMPTIONS"] = str(preempt)
                t_args = [x for tname in loom_tests for x in ("--test", tname)]
                _record(_run_cmd_step(f"loom__{sc}", "loom", ["cargo", "test", "--release", "-p", c, "--locked", "--no-fail-fast"] + t_args, root, l_env, outdir, step_idx, 1200, mem_limit_mb))

        if "miri" in suites:
            print("=== Suite: miri ===")
            for c in sel_crates:
                if unsafe_count(pkgs[c]["dir"]) == 0:
                    continue
                sc = short_crate_name(c)
                m_env = dict(run_env)
                m_env["CARGO_TARGET_DIR"] = str(target_dir / "miri")
                m_env["MIRIFLAGS"] = "-Zmiri-strict-provenance -Zmiri-disable-isolation"
                step_idx += 1
                _record(_run_cmd_step(f"miri__{sc}", "miri", ["cargo", f"+{nightly}", "miri", "test", "-p", c, "--locked", "--lib", "--", "--test-threads=1"], root, m_env, outdir, step_idx, 1200, mem_limit_mb))

        if "asan" in suites:
            print("=== Suite: asan ===")
            for c in sel_crates:
                if unsafe_count(pkgs[c]["dir"]) == 0:
                    continue
                sc = short_crate_name(c)
                a_env = dict(run_env)
                a_env["RUSTFLAGS"] = (a_env.get("RUSTFLAGS", "") + " -Zsanitizer=address").strip()
                a_env["CARGO_TARGET_DIR"] = str(target_dir / "asan")
                step_idx += 1
                _record(_run_cmd_step(f"san__asan__{sc}", "asan", ["cargo", f"+{nightly}", "test", "-p", c, "--locked", "--lib", "--target", "x86_64-unknown-linux-gnu", "-Zbuild-std"], root, a_env, outdir, step_idx, 1200, mem_limit_mb))

        if "tsan" in suites:
            print("=== Suite: tsan ===")
            for c in sel_crates:
                sc = short_crate_name(c)
                if sc not in TSAN_CRATES:
                    continue
                t_env = dict(run_env)
                t_env["RUSTFLAGS"] = (t_env.get("RUSTFLAGS", "") + " -Zsanitizer=thread").strip()
                t_env["CARGO_TARGET_DIR"] = str(target_dir / "tsan")
                step_idx += 1
                _record(_run_cmd_step(f"san__tsan__{sc}", "tsan", ["cargo", f"+{nightly}", "test", "-p", c, "--locked", "--lib", "--target", "x86_64-unknown-linux-gnu", "-Zbuild-std"], root, t_env, outdir, step_idx, 1200, mem_limit_mb))

        if "fuzz" in suites:
            print("=== Suite: fuzz ===")
            secs = args.fuzz_seconds or (30 if args.profil == "smoke" else 45)
            for c in sel_crates:
                sc = short_crate_name(c)
                ft = pkgs[c]["dir"] / "fuzz" / "fuzz_targets"
                if not ft.is_dir():
                    continue
                for p in sorted(ft.glob("*.rs")):
                    step_idx += 1
                    _record(_run_cmd_step(f"fuzz__{sc}__{p.stem}", "fuzz", ["cargo", f"+{nightly}", "fuzz", "run", p.stem, "--", f"-max_total_time={secs}"], pkgs[c]["dir"], run_env, outdir, step_idx, secs + 600, mem_limit_mb))

    except (KeyboardInterrupt, SignalAbort) as exc:
        meta["abbruchgrund"] = f"Abbruch ({type(exc).__name__})"
        print(f"\nAbgebrochen: {meta['abbruchgrund']} -> Teilergebnisse gesichert in {outdir}")
    finally:
        restore_signal_handlers(saved_sigs)
        shutil.rmtree(run_data_dir, ignore_errors=True)

    meta["duration_min"] = round((time.time() - t_start) / 60.0, 2)
    _write_outputs(outdir, root, meta, steps, clippy_rows)
    bad = [s for s in steps if s["status"] in ("FAIL", "TIMEOUT", "UNGUELTIG", "ABGEBROCHEN")]
    print(f"\nFertig in {meta['duration_min']} min. Schritte={len(steps)}, rot={len(bad)} -> {outdir}/summary.md")
    if not steps and not meta.get("abbruchgrund"):
        print("Fehler: Auswahl ergibt 0 Schritte (Suites/Crates passen nicht), nichts gemessen", file=sys.stderr)
        return 1
    return 1 if (bad or meta.get("abbruchgrund")) else 0


if __name__ == "__main__":
    sys.exit(main())
