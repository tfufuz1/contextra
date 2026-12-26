#!/usr/bin/env python3
"""
bench_all.py - autonomes Setup, Benchmarking, Belastungs- und Tiefenpruefung fuer Contextra (v2).

Ein Aufruf richtet alles ein (Rust-Toolchain laut rust-toolchain.toml, C-Compiler, Abhaengigkeiten),
klont das Repo falls noetig, baut, misst, belastet, prueft (Miri, Loom, Sanitizer, Fuzz) und speichert alle
Ergebnisse maschinenlesbar. v2 behebt die Evidenzluecken und Messfehler aus
BENCHMARK_EVIDENCE_ANALYSE_2026-11-28.md / IMPLEMENTIERUNGSPLAN_VERIFIKATION_UND_FIXES_2026-11-28.md.

  python3 bench_all.py                       # alles (inkl. deep), Profil standard (viele Stunden)
  python3 bench_all.py --profil smoke        # Funktionstest der Pipeline (Minuten bis ~1 h; ohne deep)
  python3 bench_all.py --profil max          # maximale Tiefe
  python3 bench_all.py --list                # Plan zeigen, nichts ausfuehren
  python3 bench_all.py --gruppen setup,stress --only store,engine
  python3 bench_all.py --data-dir /mnt/nvme/bench --tune        # echtes Blockgeraet, Governor/Swap
  python3 bench_all.py --resume evidence/bench-...
  python3 bench_all.py --vergleich evidence/bench-A evidence/bench-B     # Exit 1 bei Regression

Gruppen (Reihenfolge = Ausfuehrung):
  setup    Rust via rustup, Pin-Toolchain, C-Compiler, cargo fetch, Messumgebungs-Gate (Swap, Last, Governor,
           Dateisystem + fsync-Probe, memlock, dirty/Lock-Hash)
  build    jedes Bench-Ziel einzeln bauen (Zeit, CPU, Spitzen-RSS); Fehler bleiben isoliert
  check    fmt, clippy, cargo-deny, cargo-audit, unsafe-Inventar, Panic-Flaeche, strace-Nachweis des fsync-Syscalls
  stress   Tests im Release-Modus je Crate (zuerst die Kern-Crates store/engine/vector/simd/graph/sys),
           par/threads=1/2xCPU + --include-ignored; required-features werden aktiviert; Flake-/Hang-/Crash-Erkennung
  bench    jedes Criterion-Ziel mit Zeitbudget, Teilergebnissen, adaptiver Wiederholung (CV>30 % -> 5 Laeufe);
           Median, Min, MAD, CV; Plausibilitaetspruefung (No-Op-Sync, Setup-dominiert, nur-Zeit-statt-Recall)
  harness  contextra-bench (synthetisch, --ann) mit Validierung (Fixture? n? Reranking ausgefuehrt?) und
           scale-Leiter (10k/20k x768/100k ...) unter Speicherlimit mit Peak-RSS
  deep     (Standard an, ausser smoke / --no-deep) Loom (nur echte Targets, Attrappen-Erkennung), Miri (alle
           Crates mit unsafe, Stacked + Tree Borrows, automatische Ausnahmenliste), ASan, TSan, cargo-fuzz

Ergebnisse: evidence/bench-<UTC>-<commit>/
  summary.md  failures.md  env.txt  results.json/.csv  bench_runs.csv  bench_results.csv  scale_curve.csv
  metrics.csv  flake_report.csv  tests.csv  worktree.patch  manifest.patch  logs/  logs.tar.gz  criterion/  harness/

Messvalidiaet: Ergebnisse tragen den Status UNGUELTIG, wenn die Messumgebung (Swap, Last, Governor) oder das
Messmedium (fsync wirkungslos, tmpfs) die Aussage nicht traegt. Fehlende Evidenz ist ein Fehler, kein stilles
PENDING: nicht ausgefuehrte Schritte werden ABGEBROCHEN mit Grund, Luecken (SKIPPED) setzen Exit-Code 1.

Grenzen (ehrlich): Der Runner veraendert keinen Rust-Quellcode. Bench-Implementierungen und ein statisches
Criterion-Harness-Gate liegen im Workspace; der Runner prueft, baut und misst diese Ziele. Nicht Teil des
Benchmark-Runners sind Loom-Modelle gegen Produktionscode und ein Crash-Konsistenz-Harness. Nur Python-
Standardbibliothek (3.9+), Linux (macOS eingeschraenkt).
"""
from __future__ import annotations

import argparse
import atexit
import csv
import datetime as dt
import difflib
import hashlib
import inspect
import json
import math
import os
import platform
import re
import shlex
import shutil
import signal
import statistics
import subprocess
import sys
import tarfile
import time
import traceback
import urllib.request
from collections import defaultdict
from pathlib import Path
from typing import Callable, Optional

try:
    import resource
except ImportError:  # Windows
    resource = None

try:
    import tomllib  # Python 3.11+
except ImportError:
    tomllib = None

sys.path.insert(0, str(Path(__file__).resolve().parent))
from bench_lib import hygiene, testparse  # noqa: E402
from bench_lib.stats import comparability_conflict, only_one_side, scale_findings  # noqa: E402
from bench_lib import (  # noqa: E402
    E2E_BIN_CMD,
    E2E_CRATE,
    TelemetryWindow,
    detect_recommended_profile,
    e2e_bin_path,
    cargo_version_matches_pin,
    ensure_local_toolchain,
    grade_quality,
    probe_swap_activity,
    read_cgroup_limits,
    read_meminfo,
    read_memory_pressure,
    read_thermal_sensors,
    run_proc_monitored,
    thermal_cooldown,
    wrap_command,
    write_atomic,
    write_csv_atomic,
)

REPO_URL = "https://github.com/tfufuz1/contextra"
GROUPS = ["setup", "build", "check", "stress", "bench", "harness", "deep"]

# crit = Criterion-Argumente; stress_runs = Testlaeufe je Crate (zyklisch par/t1/t2n); ladder = (Dokumente, Schritt, Dim)
_LAPTOP_PROFILE = dict(
    crit=["--warm-up-time", "0.5", "--measurement-time", "1.5", "--sample-size", "25"],
    repeat=3,
    ladder=[(2_000, 1_000, 128), (10_000, 2_000, 128), (30_000, 10_000, 128)],
    stress_runs=3,
    core_stress_runs=6,
    stress_fast_build=True,
    stress_max_threads=4,
    ignored=False,
    fuzz=45,
    fuzz_rss_limit_mb=2048,
    bench_to=900,
    loom_preempt=2,
    loom_to=15,
    miri_to=20,
    san_to=20,
    seeds=4,
    adaptive=True,
    fine_grained=True,
    bench_granularity="benchmark",
    stress_granularity="run",
    deep_granularity="target",
    prune_deep_targets=True,
    swap_thrash_limit=3000,
    thermal_pause_c=hygiene.THERMAL_PAUSE_C,
    thermal_resume_c=77.0,
    thermal_abort_c=hygiene.THERMAL_INVALID_C,
)
PROFILES = {
    "smoke": dict(crit=["--warm-up-time", "0.3", "--measurement-time", "0.5", "--sample-size", "10"], repeat=1,
                  ladder=[(2_000, 1_000, 128), (30_000, 15_000, 128)], stress_runs=1, core_stress_runs=1, stress_fast_build=True,
                  stress_max_threads=4, ignored=False, fuzz=20, fuzz_rss_limit_mb=2048, bench_to=900,
                  loom_preempt=2, loom_to=20, miri_to=20, san_to=20, seeds=2,
                  adaptive=False, fine_grained=True, bench_granularity="benchmark", stress_granularity="run",
                  deep_granularity="target", prune_deep_targets=True, swap_thrash_limit=3000,
                  thermal_pause_c=hygiene.THERMAL_PAUSE_C, thermal_resume_c=77.0, thermal_abort_c=hygiene.THERMAL_INVALID_C),
    "laptop": dict(_LAPTOP_PROFILE),
    "eco": dict(_LAPTOP_PROFILE),
    "standard": dict(crit=["--warm-up-time", "1", "--measurement-time", "3", "--sample-size", "50"], repeat=5,
                     ladder=[(10_000, 2_000, 128), (30_000, 10_000, 768), (100_000, 10_000, 128)], stress_runs=3,
                     core_stress_runs=6, stress_fast_build=False, stress_max_threads=None, ignored=True, fuzz=300,
                     fuzz_rss_limit_mb=0, bench_to=3600, loom_preempt=3, loom_to=90, miri_to=90, san_to=90, seeds=16,
                     adaptive=True, fine_grained=False, bench_granularity="auto", stress_granularity="run",
                     deep_granularity="target", prune_deep_targets=False, swap_thrash_limit=0,
                     thermal_pause_c=hygiene.THERMAL_PAUSE_C, thermal_resume_c=77.0, thermal_abort_c=hygiene.THERMAL_INVALID_C),
    "max": dict(crit=["--warm-up-time", "3", "--measurement-time", "10", "--sample-size", "100"], repeat=5,
                ladder=[(10_000, 2_000, 128), (20_000, 5_000, 768), (100_000, 10_000, 128),
                        (1_000_000, 100_000, 128)], stress_runs=6, core_stress_runs=6, stress_fast_build=False,
                stress_max_threads=None, ignored=True, fuzz=600, fuzz_rss_limit_mb=0, bench_to=7200,
                loom_preempt=4, loom_to=180, miri_to=180, san_to=180, seeds=32, adaptive=False,
                fine_grained=False, bench_granularity="target", stress_granularity="run",
                deep_granularity="target", prune_deep_targets=False, swap_thrash_limit=0,
                thermal_pause_c=hygiene.THERMAL_PAUSE_C, thermal_resume_c=77.0, thermal_abort_c=hygiene.THERMAL_INVALID_C),
}
STRESS_FEATURES = ("fault-injection", "test-hooks", "inspect")  # zusaetzlich zu required-features der Test-Ziele
MIN_FREE_GB = 8.0
TEST_TIMEOUT = 3600

# Zeitbudgets je Bench-Ziel (Plan C3). timeout_min gilt je Lauf; args ersetzen Criterion-Flags (nicht im Profil smoke).
BUDGET_DEFAULT_MIN = 20
BUDGETS = {
    "competitive_kv": dict(timeout_min=90, args=["--warm-up-time", "1", "--measurement-time", "2", "--sample-size", "10"]),
    "lsm_concurrency_bench": dict(timeout_min=25),
    "harness_scale": dict(timeout_min=120, mem_limit_gib=6),
}
# Crate-Kurznamen laut Workspace (Stand: default-members plus Nicht-default-Crates). contextra-checkpoint ist seit B-27
# nicht mehr default-member und wird nur noch mit --only checkpoint getestet; mvcc/db/graph existieren nicht mehr.
STRESS_PRIORITY = ["store", "engine", "vector", "simd", "sys", "text", "types", "ports", "crypto", "ingest",
                   "mcp", "cli", "testkit", "infer-http", "contextra"]  # Kern-Crates zuerst
CORE_STRESS = {"store", "engine", "vector", "simd", "sys", "text", "types", "ports", "crypto", "ingest", "mcp"}
LOOM_CRITICAL = ("store", "engine", "testkit")  # ohne Loom-Targets = gemeldete Luecke
TSAN_CRATES = ("store", "engine", "vector")
ASAN_EXTRA_CRATES = ("store", "vector")
MIRI_EXTRA_CRATES = ("store",)
UNSAFE_ISLANDS = {"contextra-simd", "contextra-sys"}
# Crates, deren Messungen auf Platte schreiben. Ohne wirksames fsync sind ihre Zahlen wertlos.
DURABILITY_CRATES = {"store", "sys", "engine", "bench", "storebench"}
MEASURING_HARNESS = ("harness_scale__", "harness_r1_measure", "harness_storebench", "harness_synthetisch",
                     "harness_bm25_de_mini", "harness_ann_synthetisch")
NO_DISK_HARNESS = ("harness_synthetisch", "harness_bm25_de_mini", "harness_ann_synthetisch")
CRASH_MIN_ACKED = 3500     # Mindestzahl bestaetigter Schreibvorgaenge fuer einen Absturznachweis (SPEC A-1)
THERMAL_RETRIES = 2        # Wiederholungen eines Schritts nach einem Thermik-Abbruch
THERMAL_COOL_MAX_SEC = 1800.0
LOAD_PER_CPU_MAX = 0.25
FSYNC_MIN_US = 20.0
NOISY_CV = 30.0
MIRI_MAX_SKIPS = 40
FAST_FS_TYPES = {"tmpfs", "ramfs"}
RED = {"FAIL", "TIMEOUT", "PARTIAL", "UNGUELTIG", "ABGEBROCHEN"}
GAP = {"SKIPPED", "PENDING"}
STATUS_ORDER = {"FAIL": 0, "TIMEOUT": 1, "ABGEBROCHEN": 2, "UNGUELTIG": 3, "PARTIAL": 4, "SKIPPED": 5, "PENDING": 6,
                "INFO": 7, "PASS": 8}


# ---------------------------------------------------------------------------------------------
# Hilfen
# ---------------------------------------------------------------------------------------------

def cell(s) -> str:
    return str(s).replace("|", "\\|").replace("\n", " ")


def toolchain_pin(root: Path) -> str:
    m = re.search(r'channel\s*=\s*"([^"]+)"', read(root / "rust-toolchain.toml"))
    return m.group(1) if m else "stable"


def add_cargo_to_path(ctx: Ctx) -> None:
    cb = str(Path.home() / ".cargo" / "bin")
    if cb not in ctx.env["PATH"].split(os.pathsep):
        ctx.env["PATH"] = cb + os.pathsep + ctx.env["PATH"]
        os.environ["PATH"] = ctx.env["PATH"]


def capture(cmd: list, cwd: Path, env: dict, timeout: int):
    try:
        p = subprocess.run(cmd, cwd=cwd, env=env, capture_output=True, text=True, timeout=timeout)
        return p.returncode, p.stdout, p.stderr
    except subprocess.TimeoutExpired:
        return None, "", "Zeitlimit"
    except OSError as e:
        return 127, "", str(e)


def criterion_collect(home: Path, target: str) -> list:
    rows = []
    for est in home.rglob("new/estimates.json"):
        try:
            d = json.loads(est.read_text(encoding="utf-8"))
            name = "/".join(est.relative_to(home).parts[:-2])
            row = dict(benchmark=name, target=target, mean_ns=d["mean"]["point_estimate"],
                       median_ns=d["median"]["point_estimate"], std_ns=d["std_dev"]["point_estimate"],
                       mad_ns=d.get("median_abs_dev", {}).get("point_estimate"),
                       ci_low_ns=d["mean"]["confidence_interval"]["lower_bound"],
                       ci_high_ns=d["mean"]["confidence_interval"]["upper_bound"], tp_elems=None, tp_bytes=None)
            bm = est.parent / "benchmark.json"
            if bm.exists():
                tp = json.loads(bm.read_text(encoding="utf-8")).get("throughput") or {}
                row["tp_elems"], row["tp_bytes"] = tp.get("Elements"), tp.get("Bytes")
            rows.append(row)
        except (OSError, KeyError, ValueError):
            continue
    return rows


def find_root(args) -> Path:
    root = Path(args.root).resolve()
    if "[workspace]" in read(root / "Cargo.toml"):
        return root
    target = root / "contextra"
    if "[workspace]" not in read(target / "Cargo.toml"):
        if not shutil.which("git"):
            raise SystemExit("git fehlt und kein Repo gefunden. Bitte git installieren oder im Repo-Root starten.")
        print(f"Klone {args.repo_url} -> {target}")
        if subprocess.run(["git", "clone", args.repo_url, str(target)]).returncode != 0:
            raise SystemExit("git clone fehlgeschlagen (Netz/Proxy?)")
    return target


def first_errors(text: str, n: int = 3) -> str:
    errs = re.findall(r"^error(?:\[\w+\])?: .+$", text, re.M)
    return " | ".join(errs[:n])


def flatten(obj, prefix="", out=None, limit=300):
    out = {} if out is None else out
    if len(out) >= limit:
        return out
    if isinstance(obj, bool):
        out[prefix] = int(obj)
    elif isinstance(obj, (int, float)):
        out[prefix] = obj
    elif isinstance(obj, dict):
        for k, v in obj.items():
            flatten(v, f"{prefix}.{k}" if prefix else str(k), out, limit)
    elif isinstance(obj, list) and len(obj) <= 32:
        for i, v in enumerate(obj):
            flatten(v, f"{prefix}[{i}]", out, limit)
    return out


def fmt_ns(ns: float) -> str:
    for unit, div in (("s", 1e9), ("ms", 1e6), ("us", 1e3)):
        if abs(ns) >= div:
            return f"{ns / div:.3g} {unit}"
    return f"{ns:.3g} ns"


def free_gb(path: Path) -> float:
    return shutil.disk_usage(path).free / 2**30


def get_data(outdir: Path, kind: str) -> list:
    out = []
    for f in sorted((outdir / "data").glob(f"{kind}__*.json")):
        try:
            out.append((f.stem.split("__", 1)[1], json.loads(f.read_text())))
        except (OSError, ValueError):
            pass
    return out


def parse_kv_lines(text: str) -> dict:
    """'  Max Recall@10    : 0.9870' und '... : 12.3 ms' -> {name: zahl}."""
    out = {}
    for m in re.finditer(r"^\s*([A-Za-z][^:\n=]{1,40}?)\s*:\s*(-?\d+(?:\.\d+)?)\s*(ms|ns|us|s)?\s*$", text, re.M):
        key = re.sub(r"[^A-Za-z0-9]+", "_", m.group(1).replace("@", " at ")).strip("_").lower()
        out[key + (f"_{m.group(3)}" if m.group(3) else "")] = float(m.group(2))
    return out


def parse_tests(text: str):
    tests, bins, cur, open_ = [], [], "?", None
    for line in text.splitlines():
        m = RUNNING.match(line)
        if m:
            cur, open_ = m.group(1), None
            continue
        m = TEST_LINE.match(line)
        if m:
            tests.append((cur, m.group(1), "ignored" if m.group(2).startswith("ignored") else m.group(2)))
            open_ = None
            continue
        m = TEST_OPEN.match(line)
        if m:
            open_ = (cur, m.group(1))
            continue
        m = TEST_TAIL.match(line) if open_ else None
        if m:
            tests.append(open_ + ("ignored" if m.group(1).startswith("ignored") else m.group(1),))
            open_ = None
            continue
        m = RESULT.match(line)
        if m:
            bins.append((cur, int(m.group(1)), int(m.group(2)), int(m.group(3)), float(m.group(4))))
            open_ = None
    return tests, bins, open_


def privileged(cmd: list) -> Optional[list]:
    if hasattr(os, "geteuid") and os.geteuid() == 0:
        return cmd
    if shutil.which("sudo") and subprocess.run(["sudo", "-n", "true"], capture_output=True).returncode == 0:
        return ["sudo", "-n"] + cmd
    return None


def put_data(outdir: Path, kind: str, step: str, payload) -> None:
    d = outdir / "data"
    d.mkdir(parents=True, exist_ok=True)
    target = d / f"{kind}__{re.sub(r'[^A-Za-z0-9_.-]', '_', step)}.json"
    write_atomic(target, json.dumps(payload, ensure_ascii=False))


def read_from(p: Path, pos: int) -> str:
    """Logausschnitt ab Byte-Position `pos` (aus fh.tell()). Nie den dekodierten Text mit Byte-Offsets schneiden."""
    try:
        with open(p, "rb") as f:
            f.seek(pos)
            return f.read().decode("utf-8", errors="replace").replace("\r\n", "\n")
    except OSError:
        return ""


def read(p: Path) -> str:
    try:
        return p.read_text(errors="replace")
    except OSError:
        return ""


def selected_crates(ctx: Ctx) -> list:
    names = sorted(ctx.pkgs)
    if ctx.args.only:
        want = {short(w.strip()) for w in ctx.args.only.split(",") if w.strip()}
        unknown = want - {short(n) for n in names}
        if unknown:
            raise SystemExit(f"--only: unbekannte Crates {sorted(unknown)}")
        names = [n for n in names if short(n) in want]
    return names


def sh(cmd: str, cwd: Optional[Path] = None, timeout: int = 30) -> str:
    try:
        return subprocess.run(cmd, shell=True, cwd=cwd, capture_output=True, text=True, timeout=timeout).stdout.strip()
    except (subprocess.SubprocessError, OSError):
        return ""


def short(n: str) -> str:
    return n.removeprefix("contextra-") or n


def step_fetch(ctx: Ctx, step: Step):
    # `cargo metadata --no-deps` prueft Cargo.lock nicht gegen Cargo.toml; `cargo fetch --offline --locked`
    # validiert sowohl Lockfile-Konsistenz als auch vollstaendigen Offline-Cache.
    rc_off, _o, err_off = capture(["cargo", "fetch", "--offline", "--locked"], ctx.root, ctx.env, 120)
    if rc_off == 0:
        Path(step.log).write_text("offline cargo fetch --locked ok (Lockfile aktuell, Cache vollstaendig)\n")
        return "PASS", "Abhaengigkeiten offline im Cache vorhanden"
    if "lock file" in err_off and "needs to be updated" in err_off:
        Path(step.log).write_text(err_off)
        last = (err_off.strip().splitlines() or [""])[0][:180]
        return "FAIL", f"Cargo.lock veraltet (--locked): {last}"
    with open(step.log, "w") as fh:
        r = run_proc(["cargo", "fetch", "--locked"], ctx.root, ctx.env, fh, 1800)
    return ("PASS", "Abhaengigkeiten geladen") if r.rc == 0 else ("FAIL", f"cargo fetch rc={r.rc} (Netz? Lockfile?)")


def step_metadata(ctx: Ctx, step: Step):
    rc, out, err = capture(["cargo", "metadata", "--no-deps", "--format-version", "1", "--locked", "--offline"], ctx.root, ctx.env, 600)
    if rc != 0:
        rc, out, err = capture(["cargo", "metadata", "--no-deps", "--format-version", "1", "--locked"], ctx.root, ctx.env, 600)
    if rc != 0:
        Path(step.log).write_text(err)
        return "FAIL", "cargo metadata fehlgeschlagen: " + (err.strip().splitlines() or [""])[-1][:160]
    meta = json.loads(out)
    members = set(meta["workspace_members"])
    ctx.target_dir = Path(meta["target_directory"])
    ctx.env["CARGO_TARGET_DIR"] = str(ctx.target_dir)
    for p in meta["packages"]:
        if p["id"] in members:
            ctx.pkgs[p["name"]] = dict(name=p["name"], dir=Path(p["manifest_path"]).parent, features=set(p["features"]),
                                       targets=[dict(name=t["name"], kind=t["kind"], req=t.get("required-features") or [],
                                                     src=t["src_path"]) for t in p["targets"]])
    sel = selected_crates(ctx)
    if step.log:
        Path(step.log).write_text("\n".join(f"{n}: {len(p['targets'])} Ziele" for n, p in sorted(ctx.pkgs.items())))
    return "PASS", f"{len(ctx.pkgs)} Workspace-Crates, {len(sel)} ausgewaehlt, target={ctx.target_dir}"


def step_rust(ctx: Ctx, step: Step):
    add_cargo_to_path(ctx)
    pin = toolchain_pin(ctx.root)
    ok_local, local_info = ensure_local_toolchain(ctx.root, ctx.env)
    if ok_local:
        Path(step.log).write_text(f"lokale Toolchain ok: {local_info}\n")
        return "PASS", local_info
    log = []
    if not shutil.which("rustup"):
        if ctx.args.no_install:
            return "FAIL", "rustup fehlt und --no-install gesetzt"
        script = ctx.outdir / "rustup-init.sh"
        try:
            urllib.request.urlretrieve("https://sh.rustup.rs", script)
        except OSError as e:
            return "FAIL", f"rustup-Download fehlgeschlagen: {e} (Netz/Proxy pruefen)"
        rc, out, err = capture(["sh", str(script), "-y", "--profile", "minimal", "--default-toolchain", "none"],
                               ctx.root, os.environ.copy(), 900)
        log.append(out + err)
        add_cargo_to_path(ctx)
        if rc != 0 or not shutil.which("rustup"):
            Path(step.log).write_text("\n".join(log))
            return "FAIL", "rustup-Installation fehlgeschlagen"
    rc, out, err = capture(["rustup", "toolchain", "install", pin, "--profile", "minimal",
                            "-c", "rustfmt", "-c", "clippy"], ctx.root, ctx.env, 1800)
    log.append(out + err)
    rc2, v, e2 = capture(["cargo", "-V"], ctx.root, ctx.env, 600)
    log.append(v + e2)
    Path(step.log).write_text("\n".join(log))
    if rc2 != 0:
        return "FAIL", f"cargo mit Pin {pin} nicht nutzbar: {(e2 or err).strip().splitlines()[-1:]}"
    if not cargo_version_matches_pin(v, pin):
        return "FAIL", (f"cargo meldet {v.strip()}, Pin ist {pin}: vermutlich ein cargo ohne rustup-Proxy im PATH "
                        f"(rust-toolchain.toml greift dort nicht). Bitte rustup-cargo voranstellen.")
    return "PASS", f"{v.strip()} | Pin {pin}"


def step_system_deps(ctx: Ctx, step: Step):
    """C-Compiler (Crate `cc` ist im Lockfile), git, curl."""
    missing = [t for t, alts in (("cc", ("cc", "gcc", "clang")), ("git", ("git",)), ("curl", ("curl",)),
                                 ("make", ("make",))) if not any(shutil.which(a) for a in alts)]
    if not missing:
        return "PASS", "cc, git, curl, make vorhanden"
    if ctx.args.no_system_install:
        return "FAIL", f"fehlt: {missing} (--no-system-install gesetzt)"
    pm = next(((n, c) for n, c in (
        ("apt-get", ["apt-get", "install", "-y", "build-essential", "git", "curl", "pkg-config"]),
        ("dnf", ["dnf", "install", "-y", "gcc", "gcc-c++", "make", "git", "curl", "pkgconf-pkg-config"]),
        ("pacman", ["pacman", "-S", "--noconfirm", "base-devel", "git", "curl"]),
        ("zypper", ["zypper", "-n", "install", "-t", "pattern", "devel_basis"])) if shutil.which(n)), None)
    if sys.platform == "darwin":
        return "FAIL", f"fehlt: {missing}. Bitte `xcode-select --install` ausfuehren."
    if not pm:
        return "FAIL", f"fehlt: {missing}; kein bekannter Paketmanager"
    cmd = privileged(pm[1])
    if cmd is None:
        return "FAIL", f"fehlt: {missing}. Kein root/sudo ohne Passwort. Manuell: sudo {' '.join(pm[1])}"
    with open(step.log, "w") as fh:
        if pm[0] == "apt-get":
            run_proc(privileged(["apt-get", "update"]) or cmd, ctx.root, os.environ.copy(), fh, 900)
        r = run_proc(cmd, ctx.root, os.environ.copy(), fh, 1800)
    ok = all(any(shutil.which(a) for a in alts) for alts in (("cc", "gcc", "clang"), ("git",), ("curl",)))
    return ("PASS", f"installiert via {pm[0]}") if ok else ("FAIL", f"Installation ergebnislos (rc={r.rc}), Log pruefen")


def table(header: list, rows: list, align: Optional[list] = None) -> list:
    out = ["| " + " | ".join(header) + " |", "|" + "|".join(align or ["---"] * len(header)) + "|"]
    return out + ["| " + " | ".join(cell(c) for c in r) + " |" for r in rows]


def test_targets(pkg: dict, excluded: set) -> list:
    sel = []
    for t in pkg["targets"]:
        k = t["kind"]
        if t["name"] in excluded and "test" in k:
            continue
        if "lib" in k or "rlib" in k or "proc-macro" in k:
            sel += ["--lib"]
        elif "bin" in k:
            sel += ["--bin", t["name"]]
        elif "test" in k:
            sel += ["--test", t["name"]]
    return sel


def write_csv(path: Path, header: list, rows: list, root: Optional[Path] = None) -> None:
    write_csv_atomic(path, header, rows, root=root)



def wilson(k: float, n: int, z: float = 1.96) -> tuple:
    """Wilson-Intervall (95 %) fuer einen Anteil k/n."""
    if n <= 0:
        return 0.0, 1.0
    p = k / n
    d = 1 + z * z / n
    c = (p + z * z / (2 * n)) / d
    h = z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n)) / d
    return max(0.0, c - h), min(1.0, c + h)


def mad(xs: list) -> float:
    if not xs:
        return 0.0
    m = statistics.median(xs)
    return statistics.median([abs(x - m) for x in xs])


def swap_used_mb() -> float:
    v = {m.group(1): int(m.group(2)) for m in
         re.finditer(r"^(SwapTotal|SwapFree):\s+(\d+)", read(Path("/proc/meminfo")), re.M)}
    return max(0.0, (v.get("SwapTotal", 0) - v.get("SwapFree", 0)) / 1024)


def mem_available_mb() -> float:
    m = re.search(r"MemAvailable:\s+(\d+)", read(Path("/proc/meminfo")))
    return int(m.group(1)) / 1024 if m else 0.0


def compute_safe_build_jobs(ncpu: int, mem_avail_gib: float, max_cap: Optional[int] = None) -> int:
    if mem_avail_gib <= 0:
        return 1
    jobs = max(1, min(max(1, ncpu), int(mem_avail_gib // 3.5)))
    if max_cap is not None and max_cap > 0:
        jobs = min(jobs, max_cap)
    return max(1, jobs)


def sanitize_paths(text: str, root: Path, home: Optional[Path] = None) -> str:
    """Ersetzt absolute Repo- und Home-Pfade durch neutrale Platzhalter (<REPO>, <HOME>)."""
    if not text:
        return text
    h = home or Path.home()
    pairs = []
    for raw_path, token in (
        (str(root.resolve()), "<REPO>"),
        (str(root), "<REPO>"),
        (str(h.resolve()), "<HOME>"),
        (str(h), "<HOME>"),
    ):
        if raw_path and raw_path != "/":
            pairs.append((raw_path, token))
    # Laengere Pfade zuerst (z. B. Repo innerhalb von $HOME vor $HOME selbst).
    seen = set()
    for raw_path, token in sorted(pairs, key=lambda kv: -len(kv[0])):
        if raw_path in seen:
            continue
        seen.add(raw_path)
        text = text.replace(raw_path, token)
    return text


class _SignalAbort(BaseException):
    def __init__(self, signum: int):
        try:
            self.signame = signal.Signals(signum).name
        except ValueError:
            self.signame = f"SIG{signum}"
        self.signum = signum
        super().__init__(self.signame)


class _LowMemoryAbort(BaseException):
    def __init__(self, avail_mb: float, threshold_mb: float):
        self.avail_mb = avail_mb
        self.threshold_mb = threshold_mb
        super().__init__(f"MemAvailable {avail_mb:.0f} MiB < {threshold_mb:.0f} MiB")


class _ThermalAbort(BaseException):
    def __init__(self, temp_c: float, threshold_c: float):
        self.temp_c = temp_c
        self.threshold_c = threshold_c
        super().__init__(f"CPU-Temperatur {temp_c:.1f} C >= {threshold_c:.1f} C")


class _SwapThrashAbort(BaseException):  # wie Speicherdruck: beendet den Lauf geordnet
    def __init__(self, swap_pages: int, avail_mb: Optional[float]):
        self.swap_pages = swap_pages
        self.avail_mb = avail_mb
        super().__init__(f"Swap-Thrashing ({swap_pages} Seiten, MemAvailable={avail_mb} MiB)")


RUN_ABORTS = (_LowMemoryAbort, _ThermalAbort, _SwapThrashAbort)


def install_signal_handlers() -> list:
    """Registriert SIGTERM/SIGHUP-Handler fuer geordnete Finalisierung; gibt alte Handler zurueck."""
    def _handler(signum, _frame):
        raise _SignalAbort(signum)

    saved = []
    for sig_name in ("SIGTERM", "SIGHUP"):
        sig = getattr(signal, sig_name, None)
        if sig is not None:
            saved.append((sig, signal.getsignal(sig)))
            signal.signal(sig, _handler)
    return saved


def finalize_pending_steps(steps: list, stop_reason: str) -> None:
    """Setzt alle verbliebenen PENDING-Schritte explizit auf ABGEBROCHEN (kein stilles PENDING)."""
    for s in steps:
        if s.status == "PENDING":
            s.status, s.detail = "ABGEBROCHEN", stop_reason or "Lauf endete vor diesem Schritt"
            s.log = s.log or ""


def mount_info(p: Path) -> dict:
    q = shlex.quote(str(p))
    fstype = sh(f"findmnt -no FSTYPE -T {q} 2>/dev/null") or sh(f"stat -f -c %T {q} 2>/dev/null")
    return dict(fstype=fstype, source=sh(f"findmnt -no SOURCE -T {q} 2>/dev/null"),
                options=sh(f"findmnt -no OPTIONS -T {q} 2>/dev/null"))


def fsync_probe(d: Path, n: int = 200) -> dict:
    """Misst die echte fsync-Latenz im Messverzeichnis (Plan C5). 'append' ahmt ein Journal nach (Dateigroesse waechst)."""
    d.mkdir(parents=True, exist_ok=True)
    out: dict = {}
    for mode in ("overwrite", "append"):
        p = d / f".fsync_probe_{mode}"
        lat = []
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
        out[mode] = dict(min_us=lat[0] / 1e3, median_us=lat[len(lat) // 2] / 1e3,
                         p99_us=lat[min(len(lat) - 1, int(len(lat) * 0.99))] / 1e3)
    out.update(mount_info(d))
    out["eatmydata"] = "eatmydata" in os.environ.get("LD_PRELOAD", "")
    return out


def fsync_is_effective(probe: dict, min_us: float) -> tuple:
    why = []
    if probe.get("fstype") in FAST_FS_TYPES:
        why.append(f"Dateisystem {probe['fstype']}")
    if probe.get("eatmydata"):
        why.append("LD_PRELOAD eatmydata")
    med = probe["append"]["median_us"]
    if med < min_us:
        why.append(f"fsync-Median {med:.1f} us < {min_us:g} us")
    return (not why), "; ".join(why)


def wait_quiet(ctx, max_min: float) -> tuple:
    """Wartet, bis die 1-min-Last je CPU unter LOAD_PER_CPU_MAX liegt (Messungen nach Builds/Stress)."""
    t_end = time.time() + max_min * 60
    while True:
        lpc = os.getloadavg()[0] / ctx.ncpu
        if lpc < LOAD_PER_CPU_MAX:
            return True, lpc
        if time.time() >= t_end:
            return False, lpc
        time.sleep(10)


HINTS = [
    (r"Unrecognized option: '([^']+)'",
     "HARNESS-DEFEKT: Criterion-Flag '{0}' an Ziel ohne Criterion (Cargo.toml: `harness = false` fehlt)"),
    (r"(?:requires|require) the features?: ([^\n]+)", "FEATURE-DEFEKT: Ziel braucht Features {0}"),
    (r"No space left on device", "Platte voll"),
    (r"(?i)MemoryLockFailed|mlock\b|FailClosed", "mlock/RLIMIT_MEMLOCK moeglich (ulimit -l, Hard-Limit pruefen)"),
    (r"(?i)memory allocation of \d+ bytes failed|out of memory|Cannot allocate memory", "Speichermangel"),
]


def oom_hint() -> str:
    out = sh("dmesg -T 2>/dev/null | grep -i -E 'out of memory|oom-kill|killed process' | tail -2", timeout=15) or \
        sh("journalctl -k --since '-120min' -g 'oom|killed process' --no-pager 2>/dev/null | tail -2", timeout=15)
    return out.replace("\n", " | ")[:240]


def diagnose(text: str, rc: Optional[int]) -> str:
    tail = "\n".join(text.splitlines()[-500:])
    hints = []
    for pat, msg in HINTS:
        m = re.search(pat, tail)
        if m:
            hints.append(msg.format(*m.groups()))
    if rc == -9 and not any("Speicher" in h for h in hints):
        oh = oom_hint()
        hints.append("rc=-9 (SIGKILL): vermutlich OOM-Kill" + (f" [{oh}]" if oh else " (dmesg nicht lesbar)"))
    return "; ".join(hints)


# ---------------------------------------------------------------------------------------------
# Prozesse: Prozessgruppe beenden bei Timeout, CPU und Spitzen-RSS per wait4, Speicher-Watchdog
# ---------------------------------------------------------------------------------------------

class Res:
    def __init__(self):
        self.rc: Optional[int] = None
        self.timeout = False
        self.mem_exceeded = False
        self.wall = self.user = self.sys = self.rss_mb = 0.0


def group_rss_mb(pgid: int) -> float:
    """Summe des residenten Speichers aller Prozesse der Prozessgruppe (Linux /proc)."""
    try:
        names = os.listdir("/proc")
        page = os.sysconf("SC_PAGE_SIZE")
    except (OSError, ValueError):
        return 0.0
    total = 0
    for n in names:
        if not n.isdigit():
            continue
        try:
            st = read(Path(f"/proc/{n}/stat"))
            if not st or int(st.rsplit(")", 1)[1].split()[2]) != pgid:
                continue
            total += int(read(Path(f"/proc/{n}/statm")).split()[1])
        except (ValueError, IndexError):
            continue
    return total * page / 1048576


def kill_group(p: subprocess.Popen):
    """SIGTERM, dann SIGKILL an die Gruppe; liefert rusage des Leiters (oder None)."""
    ru = None
    for sig in (signal.SIGTERM, signal.SIGKILL):
        try:
            os.killpg(p.pid, sig)
        except ProcessLookupError:
            pass
        t_end = time.monotonic() + 15
        while time.monotonic() < t_end:
            try:
                pid, _status, ru = os.wait4(p.pid, os.WNOHANG)
            except ChildProcessError:
                return ru
            if pid == p.pid:
                try:
                    os.killpg(p.pid, signal.SIGKILL)  # uebrig gebliebene Kinder
                except ProcessLookupError:
                    pass
                return ru
            time.sleep(0.1)
    return ru


def _child_limits(mem_limit_mb: float = 0.0) -> None:
    """Raise memlock and optionally hard-cap virtual address space in the child."""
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
                raise RuntimeError(f"cannot enforce benchmark address-space limit: {exc}") from exc


def run_proc(cmd: list, cwd: Path, env: dict, fh, timeout: int, mem_limit_mb: float = 0.0,
             hard_mem_limit: bool = False, sample_sensors: bool = False,
             min_mem_avail_mb: float = 0.0, heartbeat_cb=None, heartbeat_interval_sec: float = 10.0,
             thermal_pause_c: float = 0.0, thermal_resume_c: float = 0.0, thermal_abort_c: float = 0.0,
             allow_thermal_pause: bool = True, swap_thrash_limit: int = 0,
             swap_thrash_mem_mb: float = 1536.0):
    return run_proc_monitored(
        cmd, cwd, env, fh, timeout,
        mem_limit_mb=mem_limit_mb,
        hard_mem_limit=hard_mem_limit,
        sample_sensors=sample_sensors,
        min_mem_avail_mb=min_mem_avail_mb,
        heartbeat_cb=heartbeat_cb,
        heartbeat_interval_sec=heartbeat_interval_sec,
        thermal_pause_c=thermal_pause_c,
        thermal_resume_c=thermal_resume_c,
        thermal_abort_c=thermal_abort_c,
        allow_thermal_pause=allow_thermal_pause,
        swap_thrash_limit=swap_thrash_limit,
        swap_thrash_mem_mb=swap_thrash_mem_mb,
    )


def _check_run_aborts(r, ctx: "Ctx") -> None:
    """Prueft Abbruch-Flags aus run_proc_monitored einheitlich und loest die passende Abort-Exception aus."""
    if getattr(r, "low_mem_abort", False):
        raise _LowMemoryAbort(
            getattr(r, "mem_avail_at_abort_mb", None) or 0.0,
            float(getattr(ctx, "min_mem_avail_mb", 0.0) or 0.0),
        )
    if getattr(r, "thermal_abort", False):
        raise _ThermalAbort(
            getattr(r, "temp_at_abort_c", None) or 0.0,
            float(getattr(ctx, "thermal_abort_c", 0.0) or 0.0),
        )
    if getattr(r, "swap_thrash_abort", False):
        raise _SwapThrashAbort(
            int(getattr(r, "swap_io_pages", 0) or 0),
            getattr(r, "mem_avail_at_abort_mb", None),
        )


def _invoke_run_proc(ctx: "Ctx", cmd: list, cwd: Path, env: dict, fh, timeout: int,
                     mem_limit_mb: float = 0.0, hard_mem_limit: bool = False,
                     sample_sensors: bool = False, allow_thermal_pause: bool = True):
    """Ruft run_proc kompatibel mit Test-Mocks auf, die weniger Parameter akzeptieren."""
    fn = run_proc
    try:
        sig = inspect.signature(fn)
        params = sig.parameters
        has_varkw = any(p.kind == inspect.Parameter.VAR_KEYWORD for p in params.values())
    except (ValueError, TypeError):
        params, has_varkw = {}, False
    kwargs = {}
    cand = {
        "mem_limit_mb": mem_limit_mb,
        "hard_mem_limit": hard_mem_limit,
        "sample_sensors": sample_sensors,
        "min_mem_avail_mb": float(getattr(ctx, "min_mem_avail_mb", 0.0) or 0.0),
        "heartbeat_cb": getattr(ctx, "heartbeat_cb", None),
        "thermal_pause_c": float(getattr(ctx, "thermal_pause_c", 0.0) or 0.0),
        "thermal_resume_c": float(getattr(ctx, "thermal_resume_c", 0.0) or 0.0),
        "thermal_abort_c": float(getattr(ctx, "thermal_abort_c", 0.0) or 0.0),
        "allow_thermal_pause": allow_thermal_pause,
        "swap_thrash_limit": int(getattr(ctx, "swap_thrash_limit", 0) or 0),
        "swap_thrash_mem_mb": float(getattr(ctx, "swap_thrash_mem_mb", 1536.0) or 1536.0),
    }
    for k, v in cand.items():
        if has_varkw or k in params:
            kwargs[k] = v
    if not kwargs and len(params) >= 6 and mem_limit_mb:
        return fn(cmd, cwd, env, fh, timeout, mem_limit_mb)
    return fn(cmd, cwd, env, fh, timeout, **kwargs)


def dynamic_cargo_env(ctx: "Ctx", base_env: Optional[dict] = None, *, max_cap: Optional[int] = None) -> dict:
    """Berechnet CARGO_BUILD_JOBS dynamisch anhand der aktuellen freien RAM-Menge (sofern --jobs nicht fixiert)."""
    env = dict(ctx.env if base_env is None else base_env)
    if not getattr(ctx.args, "jobs", None):
        prof_name = getattr(ctx, "profile_name", getattr(ctx.args, "profil", ""))
        cap = max_cap
        if prof_name in ("laptop", "eco", "smoke"):
            cap = 2 if cap is None else min(cap, 2)
        env["CARGO_BUILD_JOBS"] = str(compute_safe_build_jobs(ctx.ncpu, mem_available_mb() / 1024.0, max_cap=cap))
    return env


def resolve_profile_name(requested: str, mem_total_mb: float, mem_avail_mb: float,
                         ncpu: int, cpu_temp_c: Optional[float]) -> tuple[str, list[str]]:
    """Loest --profil auto anhand der Hardware auf ('laptop' vs 'standard')."""
    if requested != "auto":
        return requested, []
    return detect_recommended_profile(mem_total_mb, mem_avail_mb, ncpu, cpu_temp_c)



# ---------------------------------------------------------------------------------------------
# Kontext und Schritte
# ---------------------------------------------------------------------------------------------

class Ctx:
    def __init__(self, root: Path, outdir: Path, args):
        self.root, self.outdir, self.args = root, outdir, args
        self.ncpu = os.cpu_count() or 1
        mem = re.search(r"MemTotal:\s+(\d+)", read(Path("/proc/meminfo")))
        self.mem_total_mb = int(mem.group(1)) / 1024 if mem else 0.0
        mem_avail = mem_available_mb()
        cpu_temp = read_thermal_sensors().get("cpu_temp_c")
        self.profile_name, self.profile_reasons = resolve_profile_name(
            getattr(args, "profil", "auto"), self.mem_total_mb, mem_avail, self.ncpu, cpu_temp
        )
        self.prof = PROFILES[self.profile_name]
        self.smoke = self.profile_name == "smoke"
        self.pkgs: dict = {}      # name -> {dir, features, targets}
        self.target_dir = Path(args.target_dir).resolve() if args.target_dir else root / "target"
        self.cargo_ok: Optional[bool] = None
        self.tuned: list = []
        self.start_ts = time.time()
        self.deadline = self.start_ts + args.max_minuten * 60 if args.max_minuten else None
        if args.mem_limit_gib:
            self.mem_limit_mb = args.mem_limit_gib * 1024
        elif self.profile_name in ("laptop", "eco", "smoke") and self.mem_total_mb:
            self.mem_limit_mb = min(6144.0, 0.65 * self.mem_total_mb)
        else:
            self.mem_limit_mb = 0.8 * self.mem_total_mb
        raw_min_mem = getattr(args, "min_mem_avail_mb", None)
        if raw_min_mem is None:
            self.min_mem_avail_mb = 768.0 if (self.mem_total_mb and self.mem_total_mb <= 12288) else 512.0
        else:
            self.min_mem_avail_mb = float(raw_min_mem)
        fg_arg = getattr(args, "fine_grained", None)
        self.fine_grained = bool(self.prof.get("fine_grained", False)) if fg_arg is None else bool(fg_arg)
        bg_arg = getattr(args, "bench_granularity", None)
        self.bench_granularity = bg_arg or str(self.prof.get("bench_granularity", "group" if self.fine_grained else "auto"))
        sg_arg = getattr(args, "stress_granularity", None)
        self.stress_granularity = sg_arg or str(self.prof.get("stress_granularity", "run"))
        dg_arg = getattr(args, "deep_granularity", None)
        self.deep_granularity = dg_arg or str(self.prof.get("deep_granularity", "target"))
        sw_arg = getattr(args, "max_swap_thrash_pages", None)
        self.swap_thrash_limit = int(self.prof.get("swap_thrash_limit", 0)) if sw_arg is None else int(sw_arg)
        self.swap_thrash_mem_mb = max(1536.0, self.min_mem_avail_mb + 512.0)
        self.hard_rlimit_as = bool(getattr(args, "hard_rlimit_as", False))
        self.prune_deep_targets = bool(getattr(args, "prune_deep_targets", self.prof.get("prune_deep_targets", False)))
        tp_arg = getattr(args, "thermal_pause_c", None)
        ta_arg = getattr(args, "thermal_abort_c", None)
        self.thermal_pause_c = float(self.prof.get("thermal_pause_c", hygiene.THERMAL_PAUSE_C)) if tp_arg is None else float(tp_arg)
        self.thermal_resume_c = float(self.prof.get("thermal_resume_c", max(70.0, self.thermal_pause_c - 9.0)))
        self.thermal_abort_c = float(self.prof.get("thermal_abort_c", hygiene.THERMAL_INVALID_C)) if ta_arg is None else float(ta_arg)
        self.stress_excluded: dict[str, set] = {}
        self.stress_feat_fail: dict[str, bool] = {}
        self.bench_bins: dict[str, dict] = {}
        self.heartbeat_cb = None
        self.save_progress_cb = None
        base = Path(args.data_dir).resolve() / f"contextra-bench-{os.getpid()}" if args.data_dir else outdir / "tmp"
        self.data_dir = base
        self.own_data_dir = True
        self.gate_blocked = False       # Messumgebung verletzt: bench/harness werden uebersprungen
        self.env_invalid: list = []     # Verstoesse, die bei --allow-dirty-env zu UNGUELTIG fuehren
        self.durability_valid = True    # fsync im Messverzeichnis wirksam?
        self.fsync: dict = {}
        self.media: dict = {}           # Verzeichnis -> "" (fsync wirkt) oder Grund
        self.meta: dict = {}
        self.manifest_orig: dict = {}
        self.telemetry_rows: list = []
        self.source_fp = ""
        self.clippy_rows: list = []
        self.host = ""
        self.nightly = self._nightly()
        self.env = os.environ.copy()
        self.env.update({"CARGO_TERM_COLOR": "never", "RUST_BACKTRACE": "1", "CARGO_TARGET_DIR": str(self.target_dir)})
        # Debug-Info aus: spart Platz und Linkzeit; Messwerte bleiben gleich
        for prof in ("RELEASE", "BENCH", "TEST", "DEV"):
            self.env.setdefault(f"CARGO_PROFILE_{prof}_DEBUG", "false")
        rf = self.env.get("RUSTFLAGS", "")
        if args.native:
            rf = (rf + " -C target-cpu=native").strip()
        if rf:
            self.env["RUSTFLAGS"] = rf
        if args.no_overflow_checks:
            self.env["CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS"] = "false"
            self.env["CARGO_PROFILE_BENCH_OVERFLOW_CHECKS"] = "false"
        for kv in args.env or []:
            k, _, v = kv.partition("=")
            if not _:
                raise SystemExit(f"--env erwartet KEY=VALUE: {kv!r}")
            self.env[k] = v
        if args.jobs:
            self.env["CARGO_BUILD_JOBS"] = str(args.jobs)
        elif "CARGO_BUILD_JOBS" not in self.env:
            self.env["CARGO_BUILD_JOBS"] = str(compute_safe_build_jobs(self.ncpu, mem_available_mb() / 1024.0))

    def _nightly(self) -> str:
        v = read(self.root / "tools" / "nightly-version").strip()
        return v or "nightly"

    def host_triple(self) -> str:
        if not self.host:
            m = re.search(r"^host:\s*(\S+)", sh("rustc -vV", self.root), re.M)
            self.host = m.group(1) if m else "x86_64-unknown-linux-gnu"
        return self.host


class Step:
    def __init__(self, group: str, name: str, cmd: Optional[list] = None, *, py: Optional[Callable] = None,
                 timeout: int = 3600, env: Optional[dict] = None, cwd: Optional[Path] = None, repeat: int = 1,
                 post: Optional[Callable] = None, dep: str = "", cargo: bool = True, info: bool = False,
                 crit_base: Optional[Path] = None, note: str = "", crate: str = "", mem_mb: Optional[float] = None,
                 adaptive: bool = False, criterion: bool = False):
        self.group, self.name, self.cmd, self.py = group, name, cmd or [], py
        self.timeout, self.env, self.cwd, self.repeat = timeout, env or {}, cwd, max(1, repeat)
        self.post, self.dep, self.cargo, self.info = post, dep, cargo, info
        self.crit_base, self.note, self.crate, self.mem_mb = crit_base, note, crate, mem_mb
        self.adaptive, self.criterion = adaptive, criterion
        self.skip_grund = ""  # gesetzt: Schritt wird als SKIPPED mit diesem Grund protokolliert (z. B. --only)
        self.status, self.rc, self.seconds, self.detail, self.log = "PENDING", None, 0.0, "", ""
        self.cpu_user = self.cpu_sys = self.rss_mb = 0.0
        self.metrics: dict = {}
        self.acc: list = []
        self.recall_rows: list = []
        self.force_fail = False
        self.force_invalid = False
        self.validity = ""
        self.reason = ""
        self.quality = ""
        self.quality_reasons: list = []
        self.telemetry: dict = {}
        self.t0 = 0.0
        self.medium: Optional[Path] = None   # Verzeichnis, auf das der Schritt schreibt (None = ctx.data_dir)
        self.retrying = False                # Wiederholung nach Thermik-Abbruch: Teilfortschritt uebernehmen


# ---------------------------------------------------------------------------------------------
# Parser
# ---------------------------------------------------------------------------------------------

TEST_LINE = re.compile(r"^test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored(?:, .*)?)\s*$")
# Testausgabe (oder Miri-"error: …") kann zwischen Name und Ergebnis stehen; dann folgt das Ergebnis allein
TEST_OPEN = re.compile(r"^test (\S+)(?: - should panic)? \.\.\. ")
TEST_TAIL = re.compile(r"^(ok|FAILED|ignored(?:, .*)?)\s*$")
RUNNING = re.compile(r"^\s+Running (?:unittests )?(.+?) \(([^)]+)\)\s*$")
RESULT = re.compile(r"^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;.*?finished in ([\d.]+)s")
FAIL_HDR = re.compile(r"^---- (\S+) stdout ----$")


def parse_failures(text: str) -> dict:
    """Test -> erste Zeilen der Panikmeldung ('---- name stdout ----'-Bloecke)."""
    out: dict = {}
    cur, buf = None, []
    for line in text.splitlines():
        m = FAIL_HDR.match(line)
        if m:
            if cur:
                out[cur] = " / ".join(buf[:3])
            cur, buf = m.group(1), []
        elif cur is not None:
            if line.startswith("failures:") or line.startswith("test result:"):
                out[cur] = " / ".join(buf[:3])
                cur = None
            elif line.strip():
                buf.append(line.strip()[:200])
    if cur:
        out[cur] = " / ".join(buf[:3])
    return out


def required_features(pkg: dict, kinds=("test", "bin", "lib")) -> set:
    """required-features aller Test-/Bin-Ziele (Plan C2)."""
    return {f for t in pkg["targets"] if set(kinds) & set(t["kind"]) for f in (t.get("req") or [])}


# ---------------------------------------------------------------------------------------------
# Quelltext-Inventar (nur Lesen)
# ---------------------------------------------------------------------------------------------

def src_files(pkgdir: Path) -> list:
    d = pkgdir / "src"
    return sorted(d.rglob("*.rs")) if d.is_dir() else []


_RUST_NOISE = re.compile(
    r'//[^\n]*|/\*.*?\*/|r(#*)".*?"\1|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\\n])\'',
    re.S,
)


def mask_rust_noise(code: str) -> str:
    """Ersetzt Kommentare, String- und Zeichenliterale durch Leerzeichen (Zeilenzahl bleibt erhalten)."""
    return _RUST_NOISE.sub(lambda m: re.sub(r"[^\n]", " ", m.group(0)), code)


def unsafe_count(pkgdir: Path) -> int:
    """Zaehlt `unsafe`-Keywords im Produktionscode (ohne Kommentare, Strings, Testdateien und cfg(test))."""
    n = 0
    for _, txt in testparse.production_sources(pkgdir):
        clean = mask_rust_noise(txt)
        n += len(re.findall(r"\bunsafe\b", clean))
    return n


def audit_unsafe_crate(pkgdir: Path, crate_name: str) -> dict:
    """Prueft Produktions- und Test-unsafe, `// SAFETY:`-Nachweise und `#![forbid(unsafe_code)]`."""
    forbid_pat = re.compile(r"#!\[(?:deny|forbid)\(unsafe_code\)\]")
    unsafe_pat = re.compile(r"\bunsafe(?:\s*\{|\s+(?:fn|trait|impl)\b)")
    root_forbid = False
    for cand in (pkgdir / "src" / "lib.rs", pkgdir / "src" / "main.rs"):
        if cand.is_file() and forbid_pat.search(read(cand)):
            root_forbid = True
            break
    prod_count = 0
    prod_missing_safety = []
    for path, txt in testparse.production_sources(pkgdir):
        raw_lines = read(path).splitlines()
        clean_lines = mask_rust_noise(txt).splitlines()
        for idx, cl in enumerate(clean_lines):
            hits = unsafe_pat.findall(cl)
            if not hits:
                continue
            prod_count += len(hits)
            start_back = max(0, idx - 5)
            window = "\n".join(raw_lines[start_back:idx + 1])
            if not ("// SAFETY:" in window or "/// # Safety" in window or "/// # Invariant" in window):
                prod_missing_safety.append(f"{path.name}:{idx + 1}")
    test_count = 0
    for sub in ("src", "tests"):
        d = pkgdir / sub
        if not d.is_dir():
            continue
        for f in sorted(d.rglob("*.rs")):
            clean = mask_rust_noise(read(f))
            test_count += len(unsafe_pat.findall(clean))
    test_only = max(0, test_count - prod_count)
    return {
        "crate": crate_name,
        "short": short(crate_name),
        "is_allowed_island": crate_name in UNSAFE_ISLANDS,
        "root_forbid_unsafe": root_forbid,
        "prod_unsafe": prod_count,
        "test_unsafe": test_only,
        "missing_safety": prod_missing_safety,
    }


def uses_fs(pkgdir: Path) -> bool:
    pat = re.compile(r"std::fs|tempfile|OpenOptions|File::(?:open|create)|temp_dir\(")
    return any(pat.search(read(f)) for f in src_files(pkgdir))


def panic_surface(pkgdir: Path) -> dict:
    """unwrap/expect/panic!/unreachable!/todo! im Produktionscode (ohne Testdateien, cfg(test)-Items, Kommentare)."""
    pats = dict(unwrap=r"\.unwrap\(\)", expect=r"\.expect\(", panic=r"\bpanic!\(", unreachable=r"\bunreachable!\(",
                todo=r"\b(?:todo|unimplemented)!\(")
    out = {k: 0 for k in pats}
    for _, txt in testparse.production_sources(pkgdir):
        for k, p in pats.items():
            out[k] += len(re.findall(p, txt))
    return out


# ---------------------------------------------------------------------------------------------
# Cargo.toml: [[bench]] harness = false (Plan C1)
# ---------------------------------------------------------------------------------------------

def parse_bench_entries(text: str) -> dict:
    ents = {}
    for m in re.finditer(r"^\[\[bench\]\]\s*\n(.*?)(?=^\[|\Z)", text, re.M | re.S):
        nm = re.search(r'^\s*name\s*=\s*"([^"]+)"', m.group(1), re.M)
        if nm:
            ents[nm.group(1)] = m.group(1)
    return ents


def classify_bench(pkgdir: Path, t: dict) -> tuple:
    """-> (art, braucht_manifest_patch). art: criterion | custom (eigenes main) | libtest."""
    src = read(Path(t["src"]))
    ents = parse_bench_entries(read(pkgdir / "Cargo.toml"))
    harness_off = t["name"] in ents and re.search(r"^\s*harness\s*=\s*false", ents[t["name"]], re.M) is not None
    if "criterion_main!" in src or "criterion_group!" in src or "configure_from_args" in src:
        return "criterion", not harness_off
    return ("custom", False) if harness_off else ("libtest", False)


def patch_manifest_text(text: str, names: list) -> str:
    ents = parse_bench_entries(text)
    for name in names:
        if name in ents:
            text = re.sub(rf'(^\[\[bench\]\]\s*\n(?:(?!^\[).*\n)*?\s*name\s*=\s*"{re.escape(name)}"[^\n]*\n)',
                          r"\1harness = false\n", text, count=1, flags=re.M)
        else:
            text = text.rstrip("\n") + f'\n\n[[bench]]\nname = "{name}"\nharness = false\n'
    return text


def apply_manifest_patches(ctx: Ctx, needed: dict) -> None:
    for crate, names in needed.items():
        mp = ctx.pkgs[crate]["dir"] / "Cargo.toml"
        orig = read(mp)
        if mp not in ctx.manifest_orig:
            ctx.manifest_orig[mp] = orig
        new = patch_manifest_text(orig, names)
        if new != orig:
            mp.write_text(new)


def restore_manifests(ctx: Ctx) -> None:
    for mp, orig in ctx.manifest_orig.items():
        try:
            mp.write_text(orig)
        except OSError:
            pass
    ctx.manifest_orig = {}


def manifest_patch_text(ctx: Ctx, orig: dict) -> str:
    out = []
    for mp, o in orig.items():
        out += list(difflib.unified_diff(o.splitlines(True), read(mp).splitlines(True),
                                         f"a/{mp.relative_to(ctx.root)}", f"b/{mp.relative_to(ctx.root)}"))
    return "".join(out)


def load_budgets(ctx: Ctx) -> dict:
    """BUDGETS + optional benchmarks/budget.toml (Python 3.11+) oder --budget-file (JSON)."""
    b = {k: dict(v) for k, v in BUDGETS.items()}
    b["_default"] = dict(timeout_min=BUDGET_DEFAULT_MIN)
    extra = {}
    explicit = bool(ctx.args.budget_file)
    bf = Path(ctx.args.budget_file) if explicit else ctx.root / "benchmarks" / "budget.toml"
    if explicit and not bf.is_file():
        raise ValueError(f"Budgetdatei fehlt: {bf}")
    if bf.exists():
        if bf.suffix == ".toml" and not tomllib:
            if explicit:
                raise ValueError(f"{bf} braucht Python 3.11+ (tomllib); JSON-Budgetdatei angeben")
            print(f"WARNUNG: {bf} nicht gelesen (Python < 3.11); es gelten die eingebauten Zeitgrenzen.",
                  file=sys.stderr)
        else:
            try:
                extra = tomllib.loads(read(bf)) if bf.suffix == ".toml" else json.loads(read(bf))
            except ValueError as exc:
                raise ValueError(f"Budgetdatei {bf} unlesbar: {exc}") from exc
    for k, v in extra.items():
        if isinstance(v, dict):
            key = "_default" if k == "default" else k
            b.setdefault(key, {}).update(v)
    return b



# ---------------------------------------------------------------------------------------------
# Messumgebungs-Gate (Plan C5)
# ---------------------------------------------------------------------------------------------

def step_messumgebung(ctx: Ctx, step: Step):
    a = ctx.args
    strict_gate = bool(getattr(a, "strict_gate", False))
    block, flag, info = [], [], []
    ctx.data_dir.mkdir(parents=True, exist_ok=True)
    ctx.env["TMPDIR"] = str(ctx.data_dir)          # TempDir::new() der Benches/Tests landet auf dem Messmedium
    ctx.env["BENCH_DATA_DIR"] = str(ctx.data_dir)
    flag_tune = tune_system(ctx) if a.tune else []
    quiet, lpc = wait_quiet(ctx, 0 if ctx.smoke else a.quiet_wait_min)
    if not quiet:
        if strict_gate:
            block.append(f"Last {lpc:.2f} je CPU (Grenze {LOAD_PER_CPU_MAX})")
        else:
            flag.append(f"Last {lpc:.2f} je CPU (Grenze {LOAD_PER_CPU_MAX}; Messungen werden ggf. DEGRADED markiert)")
    gov = sh("cat /sys/devices/system/cpu/cpu0/cpufreq/scaling_governor 2>/dev/null")
    if gov and gov != "performance":
        if strict_gate:
            block.append(f"CPU-Governor `{gov}` (--tune oder cpupower frequency-set -g performance)")
        else:
            flag.append(f"CPU-Governor `{gov}` (kein `performance`; im Bericht vermerkt)")
    intel_nt_raw = sh("cat /sys/devices/system/cpu/intel_pstate/no_turbo 2>/dev/null")
    amd_boost_raw = sh("cat /sys/devices/system/cpu/cpufreq/boost 2>/dev/null")
    intel_no_turbo = (intel_nt_raw == "1") if intel_nt_raw in ("0", "1") else None
    amd_boost = (amd_boost_raw == "1") if amd_boost_raw in ("0", "1") else None
    for turbo_reason in hygiene.turbo_gate(amd_boost, intel_no_turbo):
        flag.append(f"Turbo/Boost: {turbo_reason}")
    swap_max_raw = hygiene.cgroup_swap_max()
    for sm_reason in hygiene.swap_limit_gate(swap_max_raw):
        flag.append(sm_reason)
    temps_start = read_thermal_sensors()
    if temps_start.get("cpu_temp_c") is not None and temps_start["cpu_temp_c"] >= hygiene.THERMAL_START_C:
        flag.append(f"Starttemperatur {temps_start['cpu_temp_c']:.1f} C >= {hygiene.THERMAL_START_C:.0f} C (Abkuehlung empfohlen)")
    sw = swap_used_mb()
    if sw > 1:
        sw_act = probe_swap_activity(0.5 if not ctx.smoke else 0.0)
        t_end = time.time() + (0 if ctx.smoke else a.quiet_wait_min * 60)
        while sw_act["active_thrashing"] and time.time() < t_end:
            time.sleep(10)
            sw_act = probe_swap_activity(2.0)
        sw = swap_used_mb()
        if sw_act["active_thrashing"] or strict_gate:
            block.append(f"Swap in Benutzung ({sw:.0f} MiB, I/O={sw_act['swap_io_pages']} Seiten; --tune versucht swapoff, sonst `sudo swapoff -a`)")
        else:
            flag.append(f"Swap belegt ({sw:.0f} MiB), aber ruhend (0 Seiten I/O -> kein Messabbruch)")
    if ctx.mem_total_mb and ctx.mem_total_mb < 6 * 1024:
        flag.append("unter 6 GiB RAM: lto=fat-Builds und scale-Laeufe koennen scheitern (OOM); --jobs 1 empfohlen")
    free = shutil.disk_usage(ctx.root).free / 2**30
    if free < 25:
        flag.append(f"nur {free:.1f} GiB frei: Release-Builds aller Benches brauchen leicht 15-25 GiB")
    if ctx.ncpu == 1:
        flag.append("nur 1 CPU: Parallelitaets-Benches sind nicht aussagekraeftig")
    cg = read_cgroup_limits()
    cg_quota = cg.get("cpu_quota_cpus")
    if cg_quota is not None and cg_quota < ctx.ncpu:
        msg_q = f"Cgroup CPU-Quota aktiv ({cg_quota:g}/{ctx.ncpu} CPUs, z. B. iso.sh): Messwerte gedrosselt"
        (block if strict_gate else flag).append(msg_q)
    cg_nice = cg.get("nice_level")
    if cg_nice is not None and cg_nice > 0:
        msg_n = f"Prozess-Prioritaet abgesenkt (nice={cg_nice}): Messwerte werden DEGRADED markiert"
        (block if strict_gate else flag).append(msg_n)
    cg_mem = cg.get("cgroup_memory_max_mb")
    if cg_mem is not None and cg_mem < 5 * 1024:
        flag.append(f"Cgroup MemoryMax={cg_mem:.0f} MiB: grosse Builds/scale-Laeufe koennen OOM abbrechen")
    ml = None
    if resource is not None:
        soft, hard = resource.getrlimit(resource.RLIMIT_MEMLOCK)
        ml = (soft, hard)
        lim = resource.RLIM_INFINITY
        if hard != lim and hard < 256 * 2**20:
            flag.append(f"RLIMIT_MEMLOCK hard={hard // 1024} KiB: mlock(FailClosed) in sys_bench/Compliance-Profil "
                        "scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited`)")
        elif soft != lim and soft < 256 * 2**20:
            info.append(f"RLIMIT_MEMLOCK soft={soft // 1024} KiB wird fuer Kindprozesse auf hard angehoben")
    try:
        probe = fsync_probe(ctx.data_dir)
        ok, why = fsync_is_effective(probe, a.fsync_min_us)
    except OSError as e:
        probe, ok, why = {"error": str(e)}, False, f"fsync-Probe fehlgeschlagen: {e}"
    ctx.fsync, ctx.durability_valid = probe, ok
    if not ok:
        flag.append(f"Messmedium {ctx.data_dir}: fsync wirkungslos ({why}) -> Durability-Benches "
                    f"({', '.join(sorted(DURABILITY_CRATES))}) sind UNGUELTIG; --data-dir auf Blockgeraet legen")
        # D-01: CONTEXTRA_BENCH_ALLOW_FAST_FS wird NICHT automatisch gesetzt, damit das Rust-Gate
        # require_real_fsync() aktiv bleibt und keine Schein-Durability-Zahlen entstehen.
    if ctx.meta.get("dirty"):
        flag.append("Arbeitsbaum dirty: Lauf nicht exakt reproduzierbar (worktree.patch liegt bei)")
    if not ctx.meta.get("lock_sha256"):
        flag.append("Cargo.lock-Hash leer: Lauf nicht reproduzierbar")
    ctx.env_invalid = [] if ctx.smoke else list(block)
    if block and not ctx.smoke and not a.allow_dirty_env:
        ctx.gate_blocked = True
    put_data(ctx.outdir, "hygiene", "messumgebung",
             {"warnungen": block + flag + flag_tune, "info": info, "blockierend": block, "fsync": probe,
              "durability_valid": ok, "memlock": list(ml) if ml else None, "load_je_cpu": lpc, "swap_mb": sw,
              "amd_boost": amd_boost, "intel_no_turbo": intel_no_turbo, "memory_swap_max": swap_max_raw,
              "cpu_temp_start_c": temps_start.get("cpu_temp_c"), "nvme_temp_start_c": temps_start.get("nvme_temp_c"),
              "gate_blockiert": ctx.gate_blocked})
    Path(step.log).write_text("\n".join(["BLOCKIEREND:"] + block + ["WARNUNGEN:"] + flag + flag_tune + ["INFO:"] + info +
                                        ["FSYNC: " + json.dumps(probe)]) + "\n")
    write_env(ctx)
    if ctx.gate_blocked:
        return "FAIL", ("Messumgebung ungueltig, bench/harness werden uebersprungen: " + "; ".join(block) +
                        " | Abhilfe: --tune (root/sudo), Host beruhigen, oder --allow-dirty-env (Ergebnisse UNGUELTIG)")
    msg = "; ".join(block + flag + flag_tune) or "keine Warnungen"
    if block and a.allow_dirty_env and not ctx.smoke:
        msg = "UNGUELTIG-Modus (--allow-dirty-env): " + msg
    return "INFO", msg


def _sysfs_setzen(ctx: Ctx, wert_cmd: str, undo: str) -> Optional[str]:
    """Setzt einen Systemwert. None bei Erfolg, sonst der Grund; der Rueckgabecode wird ausgewertet, nie verschluckt."""
    cmd = privileged(["sh", "-c", wert_cmd])
    if cmd is None:
        return "kein root/sudo ohne Passwort"
    rc = subprocess.run(cmd, capture_output=True).returncode
    if rc != 0:
        return f"Schreiben fehlgeschlagen (rc={rc})"
    ctx.tuned.append(("sh", undo))
    return None


def tune_system(ctx: Ctx) -> list:
    """Optional: Governor, Turbo, Swap; beim Ende zuruecksetzen. Braucht root/sudo ohne Passwort. Fehlschlaege stehen in der Rueckgabe."""
    msgs = []
    gov_files = sorted(Path("/sys/devices/system/cpu").glob("cpu[0-9]*/cpufreq/scaling_governor"))
    gov_fehler = []
    for f in gov_files:
        old = read(f).strip()
        if not old or old == "performance":
            continue
        err = _sysfs_setzen(ctx, f"echo performance > {f}", f"echo {old} > {f}")
        if err:
            gov_fehler.append(f"{f.parent.parent.name}: {err}")
    if gov_fehler:
        msgs.append(f"Governor nicht auf performance ({len(gov_fehler)} CPUs), erste Meldung: {gov_fehler[0]}")
    nt = Path("/sys/devices/system/cpu/intel_pstate/no_turbo")
    if nt.exists() and read(nt).strip() == "0":
        err = _sysfs_setzen(ctx, f"echo 1 > {nt}", f"echo 0 > {nt}")
        if err:
            msgs.append(f"Intel-Turbo bleibt aktiv ({err})")
    boost = Path("/sys/devices/system/cpu/cpufreq/boost")
    if boost.exists() and read(boost).strip() == "1":
        err = _sysfs_setzen(ctx, f"echo 0 > {boost}", f"echo 1 > {boost}")
        if err:
            msgs.append(f"AMD-Boost bleibt aktiv ({err}): Messung DEGRADED (B-1071)")
    sw = swap_used_mb()
    if sw > 1:
        avail = mem_available_mb()
        if avail > sw * 1.3 + 1024:
            err = _sysfs_setzen(ctx, "swapoff -a", "swapon -a")
            if err:
                msgs.append(f"swapoff fehlgeschlagen ({err})")
        else:
            msgs.append(f"Swap {sw:.0f} MiB belegt, MemAvailable {avail:.0f} MiB reicht fuer swapoff nicht")
    if not ctx.tuned and gov_files and not msgs:
        msgs.append("--tune ohne Wirkung (schon performance)")
    return msgs


def untune(ctx: Ctx) -> list:
    """Setzt alle getunten Werte zurueck. Liefert die Fehlschlaege; leer heisst: alles zurueckgesetzt."""
    fehler = []
    for _, c in reversed(ctx.tuned):
        cmd = privileged(["sh", "-c", c])
        if cmd is None:
            fehler.append(f"{c}: kein root/sudo ohne Passwort")
            continue
        rc = subprocess.run(cmd, capture_output=True).returncode
        if rc != 0:
            fehler.append(f"{c} (rc={rc})")
    ctx.tuned = []
    return fehler


def probe_rustc_vv(cwd: Optional[Path] = None, toolchain: Optional[str] = None, timeout: int = 30) -> str:
    """Liest `rustc -vV` fuer die Standard- oder eine benannte Toolchain ohne Absturz."""
    cmd = ["rustc", f"+{toolchain}", "-vV"] if toolchain else ["rustc", "-vV"]
    try:
        p = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, timeout=timeout)
    except (subprocess.SubprocessError, OSError) as exc:
        return f"nicht verfuegbar ({exc})"
    if p.returncode == 0 and p.stdout.strip():
        return p.stdout.strip()
    detail = (p.stderr or p.stdout).strip().splitlines()
    msg = detail[0][:160] if detail else f"exit {p.returncode}"
    return f"nicht verfuegbar ({msg})"


def collect_meta(ctx: Ctx, start: dt.datetime) -> dict:
    r = ctx.root
    mem = re.search(r"MemTotal:\s+(\d+)", read(Path("/proc/meminfo")))
    lock = r / "Cargo.lock"
    lock_hash = hashlib.sha256(lock.read_bytes()).hexdigest() if lock.exists() else ""
    return dict(commit=sh("git rev-parse --short HEAD", r) or "unknown", commit_date=sh("git log -1 --format=%ci", r),
                branch=sh("git rev-parse --abbrev-ref HEAD", r),
                dirty=bool(sh("git status --porcelain -- . ':(exclude)evidence'", r)),
                host=f"{platform.platform()} | {ctx.ncpu} CPUs | {int(mem.group(1)) // 1024 // 1024 if mem else '?'} GiB RAM",
                cpu=sh("lscpu 2>/dev/null | grep 'Model name' | head -1 | cut -d: -f2").strip() or platform.processor(),
                rustc=sh("rustc -V", r),
                rustc_stable_vv=probe_rustc_vv(r),
                rustc_nightly_vv=probe_rustc_vv(r, ctx.nightly),
                start=start.isoformat(timespec="seconds"), duration_min=0.0,
                argv=" ".join(sys.argv), lock_sha256=lock_hash)


def write_env(ctx: Ctx) -> None:
    m, O = ctx.meta, ctx.outdir
    gov = sh("cat /sys/devices/system/cpu/cpu0/cpufreq/scaling_governor 2>/dev/null") or "n/a"
    amd_boost_txt = sh("cat /sys/devices/system/cpu/cpufreq/boost 2>/dev/null") or "n/a"
    intel_nt_txt = sh("cat /sys/devices/system/cpu/intel_pstate/no_turbo 2>/dev/null") or "n/a"
    swap_max_txt = hygiene.cgroup_swap_max()
    temps_now = read_thermal_sensors()
    ml = resource.getrlimit(resource.RLIMIT_MEMLOCK) if resource is not None else None
    stable_vv = m.get("rustc_stable_vv") or probe_rustc_vv(ctx.root)
    nightly_vv = m.get("rustc_nightly_vv") or probe_rustc_vv(ctx.root, ctx.nightly)
    L = [f"commit: {m.get('commit')} ({m.get('commit_date')}) branch {m.get('branch')}",
         f"dirty: {m.get('dirty')}", f"Cargo.lock sha256: {m.get('lock_sha256') or 'FEHLT'}",
         f"host: {m.get('host')}", f"cpu: {m.get('cpu')}", f"rustc: {m.get('rustc')}",
         f"profil: {ctx.profile_name} (angefordert={getattr(ctx.args, 'profil', '?')}, gruende={ctx.profile_reasons})",
         f"fine_grained: {ctx.fine_grained} (bench={ctx.bench_granularity}, stress={ctx.stress_granularity}, deep={ctx.deep_granularity})",
         f"limits: mem_limit_mb={round(ctx.mem_limit_mb, 1)} min_mem_avail_mb={ctx.min_mem_avail_mb} swap_thrash_limit={ctx.swap_thrash_limit} thermal_pause_c={ctx.thermal_pause_c} thermal_abort_c={ctx.thermal_abort_c}",
         f"nightly (deep): {ctx.nightly}", f"governor: {gov}",
         f"amd_boost: {amd_boost_txt}", f"intel_no_turbo: {intel_nt_txt}",
         f"memory_swap_max: {swap_max_txt if swap_max_txt is not None else 'n/a'}",
         f"cpu_temp_c: {temps_now.get('cpu_temp_c')}", f"nvme_temp_c: {temps_now.get('nvme_temp_c')}",
         f"swap_in_benutzung_mib: {swap_used_mb():.0f}",
         f"last1_je_cpu: {os.getloadavg()[0] / ctx.ncpu:.2f}", f"memlock(soft,hard): {ml}",
         f"messverzeichnis: {ctx.data_dir}", f"mount_data_dir: {json.dumps(mount_info(ctx.data_dir))}",
         f"target_dir: {ctx.target_dir}", f"mount_target_dir: {json.dumps(mount_info(ctx.target_dir))}",
         f"fsync_probe: {json.dumps(ctx.fsync)}",
         f"durability_valid: {ctx.durability_valid}", f"env_verstoesse: {ctx.env_invalid}",
         f"native: {ctx.args.native}", f"argv: {m.get('argv')}",
         "",
         "--- rustc -vV (stable/default) ---",
         stable_vv,
         f"--- rustc -vV ({ctx.nightly}) ---",
         nightly_vv]
    write_atomic(O / "env.txt", sanitize_paths("\n".join(L) + "\n", ctx.root))


def source_fingerprint(root: Path) -> str:
    """Hash ueber den build-relevanten Stand (Quellen, Manifeste, Lockfile). Reine Doku-Commits aendern ihn nicht."""
    spec = "-- '*.rs' '*.toml' Cargo.lock ':(exclude)evidence'"
    names = sh(f"git ls-files --cached --others --exclude-standard {spec}", root, timeout=120).splitlines()
    parts = []
    for name in sorted(set(names)):
        f = root / name
        parts.append(name + "\n" + (hashlib.sha256(f.read_bytes()).hexdigest() if f.is_file() else "fehlt"))
    return hashlib.sha256("\0".join(parts).encode()).hexdigest()


def resume_conflict(prev: dict, meta: dict) -> str:
    """Grund, warum Ergebnisse eines frueheren Laufs nicht zu diesem Quellstand gehoeren; leer = passt."""
    if prev.get("source_fp"):
        return "" if prev["source_fp"] == meta["source_fp"] else (
            f"Quellstand weicht ab (Lauf: {prev.get('commit')}, jetzt: {meta.get('commit')})")
    if prev.get("commit") != meta.get("commit") or prev.get("dirty") or meta.get("dirty"):
        return f"Quellstand nicht nachweisbar gleich (Lauf: {prev.get('commit')}, jetzt: {meta.get('commit')})"
    return ""


def check_source_drift(step: Step, ctx: Ctx) -> None:
    """Wurde waehrend des Laufs editiert, gehoert das Ergebnis nicht zum protokollierten Stand."""
    if not ctx.source_fp or step.group == "setup" or step.status in GAP | {"ABGEBROCHEN"}:
        return
    if source_fingerprint(ctx.root) == ctx.source_fp:
        return
    why = "Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)"
    if step.status in ("PASS", "INFO"):
        step.status = "UNGUELTIG"
    step.validity = "; ".join(x for x in (step.validity, why) if x)
    step.detail = f"{step.detail} | {why}".strip(" |")


def save_worktree(ctx: Ctx) -> None:
    """Bei dirty-Baum: git diff als worktree.patch (Plan C6)."""
    if not ctx.meta.get("dirty"):
        return
    diff = sh("git diff HEAD -- . ':(exclude)evidence'", ctx.root, timeout=120)
    untracked = sh("git ls-files --others --exclude-standard -- . ':(exclude)evidence'", ctx.root)
    patch_txt = diff + ("\n# untracked:\n" + untracked if untracked else "") + "\n"
    write_atomic(ctx.outdir / "worktree.patch", sanitize_paths(patch_txt, ctx.root))


# ---------------------------------------------------------------------------------------------
# Post-Hooks
# ---------------------------------------------------------------------------------------------

def noisy_fraction(acc: list) -> float:
    by = defaultdict(list)
    for r in acc:
        by[r["benchmark"]].append(r["median_ns"])
    cvs = []
    for v in by.values():
        if len(v) > 1 and statistics.mean(v) > 0:
            cvs.append(statistics.stdev(v) / statistics.mean(v) * 100)
    return sum(1 for c in cvs if c > NOISY_CV) / len(cvs) if cvs else 0.0


def _merge_acc_rows(acc: list, new_rows: list) -> list:
    """Fuegt Criterion-Messzeilen ohne Duplikate nach (step, run, benchmark) zusammen."""
    by_key = {(r.get("step"), r.get("run"), r.get("benchmark")): r for r in acc}
    for r in new_rows:
        by_key[(r.get("step"), r.get("run"), r.get("benchmark"))] = r
    return list(by_key.values())


def _merge_recall_rows(rows: list, new_rows: list) -> list:
    """Fuegt Recall-Zeilen ohne Duplikate nach (datei, lauf, label, k) zusammen."""
    by_key = {}
    for r in rows:
        k = (r.get("datei"), r.get("lauf"), r.get("label"), r.get("k"), r.get("recall"), r.get("wert"))
        by_key[k] = r
    for r in new_rows:
        k = (r.get("datei"), r.get("lauf"), r.get("label"), r.get("k"), r.get("recall"), r.get("wert"))
        by_key[k] = r
    return list(by_key.values())


def post_bench(step: Step, text: str, ctx: Ctx, run: int) -> None:
    home = step.crit_base / f"run{run + 1}"
    collected = []
    for r in criterion_collect(home, step.name):
        r["run"], r["step"] = run + 1, step.name
        collected.append(r)
    step.acc = _merge_acc_rows(step.acc, collected)
    backend_report = home / "backend.json"
    if backend_report.exists():
        report = json.loads(read(backend_report))
        if (not isinstance(report, dict) or not report.get("simd_auto_backend")
                or not report.get("vector_public_backend")):
            step.force_fail = True
            raise ValueError(f"unvollstaendiger SIMD-Backend-Bericht: {backend_report}")
        step.metrics["vector_public_backend"] = report["vector_public_backend"]
        step.metrics["simd_auto_backend"] = report["simd_auto_backend"]
        step.metrics["rustflags"] = report.get("rustflags", "")
        step.metrics["distance_dimensions"] = report.get("dimensions", [])
    put_data(ctx.outdir, "bench", step.name, step.acc)
    # Recall-Export (Plan D5): recall*.json im CRITERION_HOME oder (Rust-Seite ohne CRITERION_HOME) im Standardpfad
    new_recalls = []
    for base in (home, ctx.target_dir / "criterion"):
        if not base.is_dir():
            continue
        for f in base.rglob("recall*.json"):
            if base != home and f.stat().st_mtime < step.t0 - 2:
                continue
            try:
                d = json.loads(read(f))
                new_recalls.append(dict(datei=str(f.relative_to(base)), lauf=run + 1,
                                        **(d if isinstance(d, dict) else {"wert": d})))
            except ValueError:
                continue
    if new_recalls:
        step.recall_rows = _merge_recall_rows(step.recall_rows, new_recalls)
    post_recall(step, text, ctx, run)


def parse_custom_bench_metrics(step_name: str, text: str) -> tuple[dict, list[dict]]:
    """Extrahiert strukturierte Messwerte aus Custom-Benchmarks (contention_bench, audit_benchmarks, hyperedge_insert_scaling)."""
    metrics: dict = {}
    rows: list[dict] = []
    # contention_bench: writers=1 readers=4 searches=12345 p50_ns=1234 p99_ns=5678 write_ops=999
    for m in re.finditer(
        r"writers=(\d+)\s+readers=(\d+)\s+searches=(\d+)\s+p50_ns=(\d+)\s+p99_ns=(\d+)\s+write_ops=(\d+)",
        text,
    ):
        w, r, s, p50, p99, wops = (int(g) for g in m.groups())
        metrics[f"w{w}_p50_ns"] = p50
        metrics[f"w{w}_p99_ns"] = p99
        metrics[f"w{w}_searches"] = s
        metrics[f"w{w}_write_ops"] = wops
        rows.append({"step": step_name, "case": f"contention_w{w}_r{r}", "metrik": "p50_ns", "wert": p50, "einheit": "ns"})
        rows.append({"step": step_name, "case": f"contention_w{w}_r{r}", "metrik": "p99_ns", "wert": p99, "einheit": "ns"})
        rows.append({"step": step_name, "case": f"contention_w{w}_r{r}", "metrik": "write_ops", "wert": wops, "einheit": "ops"})
    # audit_benchmarks: SIMD speedup
    for m in re.finditer(
        r"^(Cosine|Euclidean|DotProduct)\s+([\d.]+)\s+([\d.]+)\s+([\d.eE+-]+)\s+([\d.]+)x\s*$",
        text,
        re.M,
    ):
        kind, sc_ms, simd_ms, ops_s, spd = m.groups()
        lk = kind.lower()
        metrics[f"simd_{lk}_speedup_x"] = float(spd)
        metrics[f"simd_{lk}_ops_s"] = float(ops_s)
        rows.append({"step": step_name, "case": f"simd_{lk}", "metrik": "speedup_x", "wert": float(spd), "einheit": "x"})
        rows.append({"step": step_name, "case": f"simd_{lk}", "metrik": "simd_ms", "wert": float(simd_ms), "einheit": "ms"})
        rows.append({"step": step_name, "case": f"simd_{lk}", "metrik": "scalar_ms", "wert": float(sc_ms), "einheit": "ms"})
    # audit_benchmarks: SQ8 reduction & recall loss
    in_sq8 = False
    for line in text.splitlines():
        if "MEMORY FOOTPRINT & SQ8" in line:
            in_sq8 = True
            continue
        if line.startswith("--- ") and in_sq8:
            in_sq8 = False
        if in_sq8:
            m = re.match(r"^\s*(\d+)\s+([\d.]+)\s+([\d.]+)\s+([\d.]+)x\s+(-?[\d.]+)\s*$", line)
            if m:
                dim, f32_mb, sq8_mb, red_x, r_loss = m.groups()
                metrics[f"sq8_dim{dim}_reduction_x"] = float(red_x)
                metrics[f"sq8_dim{dim}_recall_loss"] = float(r_loss)
                rows.append({"step": step_name, "case": f"sq8_dim{dim}", "metrik": "reduction_x", "wert": float(red_x), "einheit": "x"})
                rows.append({"step": step_name, "case": f"sq8_dim{dim}", "metrik": "recall_at_10_loss", "wert": float(r_loss), "einheit": "delta"})
                rows.append({"step": step_name, "case": f"sq8_dim{dim}", "metrik": "sq8_mb", "wert": float(sq8_mb), "einheit": "MiB"})
                rows.append({"step": step_name, "case": f"sq8_dim{dim}", "metrik": "f32_mb", "wert": float(f32_mb), "einheit": "MiB"})
    m_deg = re.search(r"Search Latency Degradation Factor:\s*([\d.]+)x", text)
    if m_deg:
        metrics["mixed_latency_degradation_x"] = float(m_deg.group(1))
        rows.append({"step": step_name, "case": "mixed_workload", "metrik": "degradation_x", "wert": float(m_deg.group(1)), "einheit": "x"})
    # hyperedge_insert_scaling: "(1000,1000)   12.34   5.67" & "RATIO hyperedge ... = 1.23"
    for m in re.finditer(r"^\s*\((\d+),(\d+)\)\s+([\d.]+)\s+([\d.]+)\s*$", text, re.M):
        n_v, e_v, h_us, b_us = m.groups()
        metrics[f"hyperedge_{n_v}_{e_v}_us"] = float(h_us)
        metrics[f"binary_{n_v}_{e_v}_us"] = float(b_us)
        rows.append({"step": step_name, "case": f"graph_{n_v}_{e_v}", "metrik": "hyperedge_us", "wert": float(h_us), "einheit": "us"})
        rows.append({"step": step_name, "case": f"graph_{n_v}_{e_v}", "metrik": "binary_us", "wert": float(b_us), "einheit": "us"})
    for kind, key in (("hyperedge", "ratio_hyperedge"), ("binary", "ratio_binary")):
        mr = re.search(rf"RATIO\s+{kind}\s+\([^)]+\)/\([^)]+\)\s*=\s*([\d.]+)", text)
        if mr:
            val = float(mr.group(1))
            metrics[key] = val
            rows.append({"step": step_name, "case": "scaling_ratio", "metrik": key, "wert": val, "einheit": "x"})
    return metrics, rows


def post_recall(step: Step, text: str, ctx: Ctx, run: int) -> None:
    new_std = [dict(datei="stdout", lauf=run + 1, **r) for r in testparse.parse_recall_lines(text)]
    if new_std:
        step.recall_rows = _merge_recall_rows(step.recall_rows, new_std)
    if step.recall_rows:
        put_data(ctx.outdir, "recall", step.name, step.recall_rows)
    if not step.criterion:
        cm, crows = parse_custom_bench_metrics(step.name, text)
        if cm:
            step.metrics.update(cm)
        if crows:
            put_data(ctx.outdir, "custom_bench", step.name, crows)
            summary_bits = [f"{r['case']}:{r['metrik']}={r['wert']}{r['einheit']}" for r in crows[:4]]
            step.detail = (step.detail + " " + " ".join(summary_bits)).strip()


def post_build_size(step: Step, text: str, ctx: Ctx, run: int) -> None:
    for b in ("contextra-bench", "scale-100k", "compare-baseline"):
        p = ctx.target_dir / "release" / b
        if p.exists():
            step.metrics[f"bin_mb_{b}"] = round(p.stat().st_size / 1048576, 2)


def post_beir(step: Step, text: str, ctx: Ctx, run: int) -> None:
    f = step.cwd / "benchmarks" / "results" / "beir_results.json"
    try:
        d = json.loads(f.read_text())
    except (OSError, ValueError):
        step.force_fail = True
        step.detail = "keine beir_results.json erzeugt"
        return
    step.metrics.update(flatten(d))
    step.detail = (
        f"BEIR nfcorpus (BM25): NDCG@10={d.get('ndcg_at_10', 0):.4f} "
        f"Recall@10={d.get('recall_at_10', 0):.4f} MAP@100={d.get('map_at_100', 0):.4f} "
        f"n={d.get('num_queries', 0)}"
    )


def apply_post(step: Step, label: str, fn: Callable, *args) -> bool:
    """Ein Auswertungsfehler macht den Schritt rot: ohne Auswertung gibt es keinen Messwert."""
    try:
        fn(*args)
        return True
    except Exception as e:
        step.force_fail = True
        step.detail += f" | {label} fehlgeschlagen: {type(e).__name__}: {e}"
        return False


def post_ann(step: Step, text: str, ctx: Ctx, run: int) -> None:
    found = parse_kv_lines(text)
    if not found:
        step.force_fail = True
        step.detail = "keine Kennzahlen in der Ausgabe"
        return
    step.metrics.update(found)
    keep = [f"{k}={v}" for k, v in list(step.metrics.items())[:6]]
    step.detail = " ".join(keep)


def post_storebench(step: Step, text: str, ctx: Ctx, run: int) -> None:
    out_json = Path(step.env.get("_STOREBENCH_OUT", ""))
    try:
        d = json.loads(out_json.read_text(encoding="utf-8"))
    except (OSError, ValueError) as exc:
        step.force_fail = True
        step.detail = f"storebench JSON nicht lesbar ({out_json}): {exc}"
        return
    c = d.get("contextra") or {}
    bs = c.get("build_stats") or {}
    if bs:  # fsync_count ist dort nur angenommen (= Dokumentzahl, B-1103) und wird nicht uebernommen
        step.metrics["build_commits_per_sec"] = round(float(bs.get("commits_per_sec", 0.0)), 1)
    missing = []
    for key in ("cold_start_total_ms", "search_1t_p50_ms", "write_docs_per_sec"):
        m = c.get(key) or {}
        median = (m.get("data") or {}).get("median") if m.get("status") == "ok" else None
        if median is not None:
            step.metrics[key] = round(float(median), 3)
        else:
            ev = m.get("evidence_dir")
            missing.append(f"{key}: {m.get('reason') or 'fehlt im Bericht'}" + (f" [Beweis: {ev}]" if ev else ""))
    # Loeschnachweis: zaehlt das Maximum ueber alle Wiederholungen (wie storebench report.rs max_of).
    # Ein Median kaschiert einzelne Treffer; ein Treffer in einem Lauf ist FAIL.
    em = c.get("erasure_hits") or {}
    erasure_max = (em.get("data") or {}).get("max") if em.get("status") == "ok" else None
    if erasure_max is not None:
        step.metrics["erasure_hits"] = round(float(erasure_max), 3)
    else:
        ev = em.get("evidence_dir")
        missing.append(f"erasure_hits: {em.get('reason') or 'Maximum fehlt im Bericht'}" + (f" [Beweis: {ev}]" if ev else ""))
    need = {"search_under_load": (), "crash": ("lost_acked_writes", "partial_states", "open_failures",
                                               "total_acked_writes")}
    for key, fields in need.items():
        m = c.get(key) or {}
        if m.get("status") != "ok":
            missing.append(f"{key}: {m.get('reason') or 'fehlt im Bericht'}")
            continue
        absent = [f for f in fields if f not in (m.get("data") or {})]
        if absent:
            missing.append(f"{key}: Felder fehlen ({', '.join(absent)})")
    if missing:
        step.force_fail = True
        step.detail = "nicht gemessen: " + "; ".join(missing)
        return
    if step.metrics["erasure_hits"] > 0:
        step.force_fail = True
        step.detail = f"Geloeschte Daten noch lesbar: {step.metrics['erasure_hits']:g} Treffer"
        return
    sul = c.get("search_under_load") or {}
    if sul.get("status") == "ok":
        sd = sul.get("data") or {}
        step.metrics["load_overloaded"] = int(bool(sd.get("overloaded")))
        if not sd.get("overloaded") and sd.get("p99_9_ms") is not None:
            step.metrics["load_p99_9_ms"] = round(float(sd["p99_9_ms"]), 3)
        step.metrics["load_over_30ms"] = int(sd.get("over_30ms", 0))
        step.metrics["load_write_docs_per_sec"] = round(float(sd.get("write_rate_docs_per_sec", 0.0)), 1)
    cr = c.get("crash") or {}
    if cr.get("status") == "ok":
        cd = cr.get("data") or {}
        lost = int(cd.get("lost_acked_writes", 0))
        open_f = int(cd.get("open_failures", 0))
        partial = int(cd.get("partial_states", 0))
        acked = int(cd.get("total_acked_writes", 0))
        step.metrics["crash_acked"] = acked
        step.metrics["crash_lost"] = lost
        step.metrics["crash_partial"] = partial
        step.metrics["crash_open_failures"] = open_f
        if lost > 0 or partial > 0 or open_f > 0:
            step.force_fail = True
            first = cd.get("first_open_failure") or ""
            step.detail = f"Crash-Verlust: lost={lost}, partial={partial}, open_failures={open_f} {first}".rstrip()
            return
        if acked < CRASH_MIN_ACKED and not ctx.smoke:
            step.validity = "; ".join(x for x in (step.validity, f"Absturznachweis nur {acked} Bestaetigungen (< {CRASH_MIN_ACKED})") if x)
    reps = int(d.get("repeats", 0))
    step.metrics["repeats"] = reps
    step.detail = (
        f"storebench n={d.get('corpus_chunks', 0)} "
        f"cold={step.metrics.get('cold_start_total_ms', '?')}ms "
        f"p50={step.metrics.get('search_1t_p50_ms', '?')}ms "
        + ("load=ueberlastet " if step.metrics.get("load_overloaded")
           else f"load_p99.9={step.metrics.get('load_p99_9_ms', '?')}ms ")
        + f"bei {step.metrics.get('load_write_docs_per_sec', '?')} Schreibungen/s "
        f"SIGKILL: {step.metrics.get('crash_acked', 0)} bestaetigt, 0 verloren"
        + (f" | {reps} Wiederholung(en): nicht entscheidungsfaehig" if reps < 5 else "")
    )


def post_min_tests(step: Step, text: str, ctx: Ctx, run: int) -> None:
    """Ein Testfilter ohne Treffer endet mit rc=0. Das ist kein Nachweis."""
    passed = sum(int(m.group(1)) for m in re.finditer(r"^test result: \w+\. (\d+) passed", text, re.M))
    step.metrics["tests_ok"] = passed
    if passed == 0:
        step.force_fail = True
        step.detail = "kein einziger Test lief (Filter ohne Treffer?)"


def post_r1_measure(step: Step, text: str, ctx: Ctx, run: int) -> None:
    out_json = Path(step.env.get("_R1_OUT", ""))
    try:
        d = json.loads(out_json.read_text(encoding="utf-8"))
    except (OSError, ValueError) as exc:
        step.force_fail = True
        step.detail = f"r1_measure JSON nicht lesbar ({out_json}): {exc}"
        return
    if step.env.get("_R1_EXPECT_WAL_REST") == "1" and int(d.get("wal_rest_bytes", 0)) <= 0:
        step.force_fail = True
        step.detail = "--mit-wal-rest hatte wal_rest_bytes=0"
        return
    # Ungueltige Laeufe (gedrosselt, swappend, Positivkontrolle verfehlt) duerfen nie PASS werden.
    if "invalid_reasons" not in d or not isinstance(d.get("invalid_reasons"), list):
        step.force_fail = True
        step.detail = "r1_measure: invalid_reasons fehlt im Bericht, Gueltigkeit nicht pruefbar"
        return
    gruende = [str(g) for g in d["invalid_reasons"]]
    if gruende:
        step.force_fail = True
        step.detail = "UNGUELTIG (r1_measure): " + "; ".join(gruende)
        return
    if not isinstance(d.get("r1_confirmed"), bool):
        step.force_fail = True
        step.detail = "r1_measure: r1_confirmed fehlt im Bericht, Bestaetigungsstatus nicht pruefbar"
        return
    step.metrics["r1_confirmed"] = int(d["r1_confirmed"])
    for m in d.get("metrics") or []:
        if isinstance(m, dict) and "name" in m and "value" in m:
            step.metrics[str(m["name"])] = round(float(m["value"]), 3)
    if not any(isinstance(m, dict) and "name" in m and "value" in m for m in d.get("metrics") or []):
        step.force_fail = True
        step.detail = "r1_measure lieferte keine Metriken"
        return
    status_r1 = "R1-bestaetigt" if d["r1_confirmed"] else "NICHT R1-bestaetigt (kein R1-Referenzwert)"
    step.detail = (
        f"r1 {status_r1} docs={d.get('docs', 0)} wal_rest={d.get('wal_rest_bytes', 0)}B "
        f"cold={step.metrics.get('kaltstart_bis_erste_suche', '?')}s "
        f"(open={step.metrics.get('oeffnen_ms', '?')}ms) "
        f"wa={step.metrics.get('write_amplification', '?')}x "
        f"pss_anon={step.metrics.get('pss_anon_nach_oeffnen', '?')}MiB "
        f"p95={step.metrics.get('bm25_p95', '?')}ms "
        f"recall={step.metrics.get('recall_at_10', '?')}"
    )


TS_KEYS = re.compile(r"(timestamp|generated|created|date|time)", re.I)


def walk_json(obj, path=""):
    if isinstance(obj, dict):
        yield path, obj
        for k, v in obj.items():
            yield from walk_json(v, f"{path}.{k}" if path else str(k))
    elif isinstance(obj, list):
        for i, v in enumerate(obj[:64]):
            yield from walk_json(v, f"{path}[{i}]")


def validate_retrieval(step: Step, ctx: Ctx, docs: list) -> list:
    """Erkennt statisches Fixture, zu kleine Stichprobe, nie ausgefuehrtes Szenario; Wilson-Intervalle (Plan D7)."""
    probs, rows, skipped = [], [], []
    today = dt.datetime.now(dt.timezone.utc).date()
    for f, doc in docs:
        try:
            if f.stat().st_mtime < step.t0 - 2:
                probs.append(f"{f.name}: Datei aelter als der Lauf (statisches Fixture)")
        except OSError:
            pass
        for path, d in walk_json(doc):
            for k, v in d.items():
                if isinstance(v, str) and TS_KEYS.search(k):
                    m = re.match(r"(\d{4})-(\d{2})-(\d{2})", v)
                    if m:
                        day = dt.date(int(m.group(1)), int(m.group(2)), int(m.group(3)))
                        if abs((today - day).days) > 1:
                            probs.append(f"{f.name}: Zeitstempel {v[:19]} liegt nicht im Lauf (Fixture?)")
            n = d.get("total_queries")
            if isinstance(n, (int, float)) and not isinstance(n, bool):
                n = int(n)
                if n == 0:
                    skipped.append(path or f.name)
                    probs.append(f"{f.name}:{path or '.'} total_queries=0: Szenario nicht ausgefuehrt")
                    rows.append(dict(datei=f.name, pfad=path, n=0, notiz="SZENARIO NIE AUSGEFUEHRT (kein Messwert, nicht 0 %)"))
                    continue
                if n < ctx.args.min_queries:
                    probs.append(f"{f.name}:{path or '.'} n={n} < {ctx.args.min_queries} Abfragen")
                for k, v in d.items():
                    if re.search(r"recall|ndcg|mrr|precision|hit", k, re.I) and isinstance(v, (int, float)) \
                            and not isinstance(v, bool):
                        p = v / 100 if v > 1 else v
                        lo, hi = wilson(round(p * n), n)
                        rows.append(dict(datei=f.name, pfad=path, n=n, metrik=k, wert=round(p, 4),
                                         ci_low=round(lo, 4), ci_high=round(hi, 4)))
    for sp in skipped:
        for k in list(step.metrics):
            if sp and (k == sp or k.startswith(sp + ".") or k.startswith(sp + "[")):
                del step.metrics[k]
    if not any("n" in r and r.get("n") for r in rows) and not skipped:
        probs.append("kein total_queries-Feld: Stichprobengroesse nicht pruefbar")
    put_data(ctx.outdir, "retrieval", step.name, rows)
    return sorted(set(probs))


def post_synthetic(step: Step, text: str, ctx: Ctx, run: int) -> None:
    src = step.cwd / "benchmarks" / "results"
    dest = ctx.outdir / "harness" / "synthetic"
    n, docs = 0, []
    if src.is_dir():
        dest.mkdir(parents=True, exist_ok=True)
        for f in sorted(src.rglob("*")):
            if f.is_file():
                shutil.copy2(f, dest / f.name)
                n += 1
                if f.suffix == ".json":
                    try:
                        doc = json.loads(f.read_text())
                        step.metrics.update(flatten(doc))
                        docs.append((f, doc))
                    except (OSError, ValueError):
                        pass
    probs = validate_retrieval(step, ctx, docs)
    step.detail = f"DIAGNOSE, keine Qualitaetsaussage (Abfragen aus Zieldokumenten abgeleitet); {n} Ergebnisdateien"
    if not docs:
        step.force_fail = True
        step.detail = f"keine lesbare JSON-Ergebnisdatei ({n} Dateien)"
        return
    if probs:
        # total_queries == 0 oder fehlend: Stichprobe nicht pruefbar bzw. Szenario nie ausgefuehrt = FAIL.
        if any("total_queries" in p for p in probs):
            step.force_fail = True
        step.validity = "; ".join(probs)
        step.detail += " | " + "; ".join(probs)[:300]


def post_de_mini(step: Step, text: str, ctx: Ctx, run: int) -> None:
    f = step.cwd / "benchmarks" / "results" / "beir_results.json"
    try:
        d = json.loads(f.read_text())
    except (OSError, ValueError):
        step.force_fail = True
        step.detail = "keine Ausgabedatei"
        return
    step.metrics.update(flatten(d))
    step.detail = (f"nur BM25 (keine Embeddings), synthetischer Korpus: NDCG@10={d['ndcg_at_10']:.3f} "
                   f"Recall@10={d['recall_at_10']:.3f} n={d['num_queries']}")
    if d["ndcg_at_10"] >= 0.999:
        step.detail = "GESAETTIGT (Korpus trennt nicht, keine Qualitaetsaussage): " + step.detail


def post_scale(step: Step, text: str, ctx: Ctx, run: int) -> None:
    out = Path(step.env["_SCALE_OUT"])
    try:
        d = json.loads(out.read_text())
    except (OSError, ValueError):
        step.detail = "keine Ausgabedatei"
        step.force_fail = True
        return
    iv = d.get("intervals", [])
    put_data(ctx.outdir, "scale", step.name, {"intervals": iv, "reopen": d.get("reopen")})
    metrics, problems = scale_findings(d, getattr(ctx.args, "min_recall", 0.90))
    step.metrics.update(metrics)
    step.detail = f"{len(iv)} Intervalle, erreicht={metrics.get('docs_reached')}"
    if problems:
        step.force_fail = True
        step.detail += " | " + " | ".join(problems)


def post_fuzz(step: Step, text: str, ctx: Ctx, run: int) -> None:
    last = None
    for m in re.finditer(r"^#(\d+)\s+\w+\s+cov: (\d+) ft: (\d+) corp: (\d+)/\S+.*?exec/s: (\d+)", text, re.M):
        last = m
    if last:
        step.metrics.update(execs=int(last.group(1)), cov=int(last.group(2)), exec_per_s=int(last.group(5)))
        step.detail = f"execs={last.group(1)} cov={last.group(2)} exec/s={last.group(5)}"
    if re.search(r"Test unit written to|SUMMARY: (libFuzzer|AddressSanitizer)", text):
        step.force_fail = True
        step.detail += " | ABSTURZ GEFUNDEN"


# ---------------------------------------------------------------------------------------------
# Stress: Tests im Release-Modus mit Flake-, Hang- und Crash-Erkennung
# ---------------------------------------------------------------------------------------------

# Crates, deren Tests nur mit allen Features sinnvoll sind (B-1152). Leer: kein Workspace-Crate hat diesen Fall mehr
# (contextra-adapt existiert nicht). Test tools/tests/test_bench_crate_listen.py prueft jede Liste gegen den Workspace.
ALL_FEATURES_CRATES: tuple = ()


def test_features(pkg: dict) -> list:
    """Ohne diese Features werden Teile der Tests still nicht kompiliert (ASan/TSan/Miri/Clippy/Stress)."""
    if pkg.get("name") in ALL_FEATURES_CRATES:
        return sorted(f for f in pkg["features"] if f != "default")
    return sorted({f for f in testparse.TEST_FEATURES if f in pkg["features"]} | required_features(pkg))


def stress_isolation_env(ctx: Ctx, env: dict, fast_build: bool) -> dict:
    """LTO=off nur in einem eigenen Target-Verzeichnis: die Harness-Binaries bleiben LTO-Builds."""
    if fast_build:
        env["CARGO_PROFILE_RELEASE_LTO"] = "off"
        env["CARGO_PROFILE_RELEASE_CODEGEN_UNITS"] = "4"
        env["CARGO_TARGET_DIR"] = str(ctx.target_dir / "stress-fast")
    return env


def make_stress(crate: str) -> Callable:
    def fn(ctx: Ctx, step: Step):
        pkg = ctx.pkgs[crate]
        req = required_features(pkg)
        unresolved = sorted(f for f in req if "/" not in f and not f.startswith("dep:") and f not in pkg["features"])
        feats = test_features(pkg)

        s_env = dict(ctx.env)
        if not getattr(ctx.args, "jobs", None):
            s_env["CARGO_BUILD_JOBS"] = str(compute_safe_build_jobs(ctx.ncpu, mem_available_mb() / 1024.0))
        fast_build_arg = getattr(ctx.args, "stress_fast_build", None)
        fast_build = bool(ctx.prof.get("stress_fast_build", False)) if fast_build_arg is None else bool(fast_build_arg)
        # Nur fuer Stress-Testkompilierung: verhindert 3600s-Link-Timeouts bei kleinem RAM
        stress_isolation_env(ctx, s_env, fast_build)

        runner_pref = getattr(ctx.args, "stress_runner", "auto")
        has_nextest = shutil.which("cargo-nextest", path=s_env.get("PATH")) is not None
        use_nextest = (runner_pref == "nextest") or (runner_pref == "auto" and has_nextest)

        base = ["cargo", "test", "--release", "-p", crate, "--locked", "--no-fail-fast"]
        feat_args = ["--features", ",".join(feats)] if feats else []
        excluded: set = set()
        feature_fallback_fail = False
        ursache = ""
        known = testparse.known_red_tests(pkg["dir"])
        acc = defaultdict(list)
        fail_msgs: dict = {}
        hangs, timeouts, bins_all, rc_bad = [], 0, [], 0
        executed, run_clean = [], {}
        incomplete: list = []
        with open(step.log, "w") as fh:
            # 0) e2e braucht das Release-Binary des aktuellen Stands; ohne frischen Build kein Testlauf
            if crate == E2E_CRATE:
                fh.write(f"\n$ {' '.join(E2E_BIN_CMD)}\n")
                fh.flush()
                rb = run_proc(E2E_BIN_CMD, ctx.root, s_env, fh, int(TEST_TIMEOUT * ctx.args.timeout_faktor))
                if rb.timeout or rb.rc != 0:
                    return ("TIMEOUT" if rb.timeout else "FAIL"), f"Build des Binaries contextra fehlgeschlagen (rc={rb.rc}); e2e nicht ausgefuehrt"
                s_env["CONTEXTRA_BIN"] = str(e2e_bin_path(Path(s_env.get("CARGO_TARGET_DIR", ctx.target_dir))))
            # 1) Kompilierung mit Isolierung kaputter Test-Ziele und Feature-Fallback
            for _ in range(8):
                sel = test_targets(pkg, excluded)
                if not sel:
                    return "SKIPPED", "LUECKE: keine Testziele (oder alle nicht kompilierbar)"
                cmd_build = base + feat_args + ["--no-run"] + sel
                fh.write(f"\n$ {' '.join(cmd_build)}\n")
                fh.flush()
                pos = fh.tell()
                r = run_proc(cmd_build, ctx.root, s_env, fh, int(TEST_TIMEOUT * ctx.args.timeout_faktor))
                step.cpu_user += r.user
                step.cpu_sys += r.sys
                step.rss_mb = max(step.rss_mb, r.rss_mb)
                if r.rc == 0:
                    break
                fh.flush()
                chunk = read_from(Path(step.log), pos)
                bad = set(re.findall(r'could not compile `[^`]+` \(test "([^"]+)"\)', chunk))
                if not bad and feat_args and "could not compile" in chunk:
                    # FB-16: Nur als Feature-Defekt zurückfallen, wenn ein optionales Feature
                    # nicht selbst wegen eines fehlgeschlagenen Abhängigkeits-Builds scheiterte.
                    if "error[E" in chunk or "required-features" in chunk:
                        return "FAIL", "Build der Tests fehlgeschlagen: " + (first_errors(chunk) or "unbekannt") + \
                            (f" | {diagnose(chunk, r.rc)}" if diagnose(chunk, r.rc) else "")
                    feature_fallback_fail = True
                    ursache = first_errors(chunk) or "unbekannt"
                    fh.write("\n# FEATURE_BUILD_FAIL: Fallback auf Default-Features fuer Stresslauf\n")
                    fh.flush()
                    feat_args = []
                    excluded |= {t["name"] for t in pkg["targets"] if "test" in t["kind"] and t.get("req")}
                    continue
                if r.timeout or not (bad - excluded):
                    grund = (first_errors(chunk) or "Timeout/unbekannt") + \
                        (f" | {diagnose(chunk, r.rc)}" if diagnose(chunk, r.rc) else "")
                    if ursache:
                        grund = f"{ursache} (Rueckfall auf Default-Features ebenfalls rot, siehe Log)"
                    return "FAIL", "Build der Tests fehlgeschlagen: " + grund
                excluded |= bad

            runs = ctx.prof["stress_runs"]
            if crate.removeprefix("contextra-") in CORE_STRESS and not ctx.smoke:
                runs = max(runs, ctx.args.core_stress_runs or ctx.prof["core_stress_runs"])
            if ctx.args.stress_runs:
                runs = ctx.args.stress_runs
            t2n_threads = ctx.prof.get("stress_max_threads") or (2 * ctx.ncpu)
            modes = [("par", []), ("t1", ["--test-threads=1"]), ("t2n", [f"--test-threads={t2n_threads}"])]
            variants = [(f"{modes[i % 3][0]}#{i + 1}", modes[i % 3][1]) for i in range(runs)]
            if ctx.prof["ignored"] or ctx.args.include_ignored:
                variants.append(("ign", ["--include-ignored", "--test-threads=1"]))
            labels_main = [v[0] for v in variants if v[0] != "ign"]

            for label, margs in variants:
                if use_nextest:
                    cmd = ["cargo", "nextest", "run", "--release", "-p", crate, "--locked", "--no-fail-fast", "--retries", "0",
                           "--color", "never", "--status-level", "pass", "--no-tests", "pass"] + feat_args + test_targets(pkg, excluded)
                    if label == "ign":
                        cmd += ["--run-ignored", "all", "--test-threads", "1"]
                    elif label.startswith("t1#"):
                        cmd += ["--test-threads", "1"]
                    elif label.startswith("t2n#"):
                        cmd += ["--test-threads", str(t2n_threads)]
                else:
                    cmd = base + feat_args + test_targets(pkg, excluded) + ["--"] + margs
                fh.write(f"\n##### {label}: {' '.join(cmd)}\n")
                fh.flush()
                pos = fh.tell()
                r = _invoke_run_proc(
                    ctx,
                    cmd,
                    ctx.root,
                    s_env,
                    fh,
                    int(TEST_TIMEOUT * ctx.args.timeout_faktor),
                    mem_limit_mb=ctx.mem_limit_mb,
                    allow_thermal_pause=True,
                )
                fh.flush()
                step.cpu_user += r.user
                step.cpu_sys += r.sys
                step.rss_mb = max(step.rss_mb, r.rss_mb)
                _check_run_aborts(r, ctx)
                chunk = read_from(Path(step.log), pos)
                if use_nextest:
                    nx = testparse.parse_nextest(chunk)
                    tests, bins, open_ = nx["tests"], nx["binaries"], None
                    messages = nx["messages"]
                    for b_to, t_to in nx.get("timeouts", []):
                        timeouts += 1
                        hangs.append(f"{label}: TIMEOUT {b_to}::{t_to}")
                    for b_ab, t_ab, st_ab in nx.get("aborts", []):
                        hangs.append(f"{label}: {st_ab} {b_ab}::{t_ab}")
                    if nx["planned"] is None:
                        if r.rc != 0:
                            incomplete.append(f"{label}: kein Testlauf (rc={r.rc})")
                    elif len(tests) < nx["planned"]:
                        incomplete.append(f"{label}: nur {len(tests)} von {nx['planned']} Tests mit Ergebnis")
                else:
                    tests, bins, open_ = parse_tests(chunk)
                    messages = parse_failures(chunk)
                    if not tests and r.rc != 0:
                        incomplete.append(f"{label}: kein Testergebnis erkannt (rc={r.rc})")
                for b, t, s in tests:
                    acc[(b, t)].append((label, s))
                for t, msg in messages.items():
                    fail_msgs.setdefault(t, f"{label}: {msg}")
                bins_all += [(label,) + b for b in bins]
                executed.append(label)
                excused = only_known_red(r, tests, bins, chunk, known, nx if use_nextest else None)
                run_clean[label] = excused or (r.rc == 0 and not r.timeout and not r.mem_exceeded)
                if r.mem_exceeded:
                    hangs.append(f"{label}: Speicherlimit {ctx.mem_limit_mb / 1024:.1f} GiB ueberschritten "
                                 f"(Peak {r.rss_mb / 1024:.1f} GiB)")
                elif r.timeout:
                    timeouts += 1
                    hangs.append(f"{label}: " + (f"{open_[0]}::{open_[1]}" if open_ else "unbekannter Test"))
                elif r.rc != 0 and not excused:
                    rc_bad += 1
                    if r.rc is not None and r.rc < 0:
                        hangs.append(f"{label}: ABSTURZ durch Signal {-r.rc}" + (f" in {open_[0]}::{open_[1]}" if open_ else ""))
            # nextest fuehrt keine Doctests aus: einmal separat, sonst bleiben sie ungemessen
            if use_nextest and any("lib" in t["kind"] or "rlib" in t["kind"] for t in pkg["targets"]):
                cmd = ["cargo", "test", "--release", "-p", crate, "--locked", "--no-fail-fast", "--doc"] + feat_args
                fh.write(f"\n##### doc: {' '.join(cmd)}\n")
                fh.flush()
                pos = fh.tell()
                r = _invoke_run_proc(
                    ctx,
                    cmd,
                    ctx.root,
                    s_env,
                    fh,
                    int(TEST_TIMEOUT * ctx.args.timeout_faktor),
                    mem_limit_mb=ctx.mem_limit_mb,
                    allow_thermal_pause=True,
                )
                fh.flush()
                _check_run_aborts(r, ctx)
                tests, bins, _ = parse_tests(read_from(Path(step.log), pos))
                for b, t, s in tests:
                    acc[("doc", t)].extend((l, s) for l in labels_main)
                if r.rc != 0:
                    rc_bad += 1
                    incomplete.append(f"doc: Doctests rot (rc={r.rc})")
        for key, res in acc.items():
            present = {l for l, _ in res}
            for l in executed:
                if l not in present and not run_clean.get(l, True):
                    res.append((l, "MISSING"))
        rows, flaky, red, absicht = [], 0, 0, []
        for (b, t), res in sorted(acc.items()):
            msg = fail_msgs.get(t.split("::")[-1], "") or fail_msgs.get(t, "")
            kind = testparse.classify_runs(res, labels_main, t.split("::")[-1] in known)
            if kind:
                flaky += kind == "flaky"
                red += kind == "rot"
                if kind == "absicht-rot":
                    absicht.append(t)
                rows.append([crate, b, t, ";".join(f"{l}:{s}" for l, s in res), kind, msg])
        rows += [[crate, "", "", h, "hang", ""] for h in hangs]
        rows += [[crate, "", "", i, "unvollstaendig", ""] for i in incomplete]
        put_data(ctx.outdir, "flake", step.name, rows)
        put_data(ctx.outdir, "tests", step.name, [[crate, b, t, ";".join(f"{l}:{s}" for l, s in res)]
                                                  for (b, t), res in sorted(acc.items())])
        put_data(ctx.outdir, "testbins", step.name, [[crate] + list(b) for b in bins_all])
        step.metrics.update(tests=len(acc), rot=red, flaky=flaky, hangs=len(hangs), timeouts=timeouts,
                            laeufe=len(executed), ausgeschlossene_ziele=",".join(sorted(excluded)),
                            feature_build_fail=int(feature_fallback_fail), unvollstaendig=len(incomplete),
                            absicht_rot=len(absicht))
        detail = (f"{len(acc)} Tests, {red} rot, {flaky} flaky, {len(hangs)} Hang/Timeout/Crash, {len(executed)} Laeufe"
                  + (f" [{ 'nextest' if use_nextest else 'cargo' }{' +fast-build' if fast_build else ''}]")
                  + (", FEATURE_BUILD_FAIL (Fallback lief)" if feature_fallback_fail else "")
                  + (f", nicht kompilierbare Ziele: {sorted(excluded)}" if excluded else "")
                  + (f", Features {feats}" if feat_args and feats else "")
                  + (f", FEATURE-LUECKE: {unresolved} nicht definiert" if unresolved else "")
                  + (f", UNVOLLSTAENDIG: {'; '.join(incomplete)}" if incomplete else "")
                  + (f", {len(absicht)} bekannt rot (Absicht): {', '.join(absicht)}" if absicht else "")
                  + (f", {rc_bad} Lauf/Laeufe mit Exit-Code != 0 (Log)" if rc_bad else ""))
        bad = red or flaky or hangs or rc_bad or excluded or unresolved or feature_fallback_fail or incomplete or not acc
        return ("FAIL" if bad else "PASS"), detail
    return fn


def _stress_env(ctx: Ctx, crate: str) -> tuple[dict, bool]:
    s_env = dynamic_cargo_env(ctx)
    fast_build_arg = getattr(ctx.args, "stress_fast_build", None)
    fast_build = bool(ctx.prof.get("stress_fast_build", False)) if fast_build_arg is None else bool(fast_build_arg)
    stress_isolation_env(ctx, s_env, fast_build)
    tdir = Path(s_env.get("CARGO_TARGET_DIR", ctx.target_dir))
    if crate == E2E_CRATE and e2e_bin_path(tdir).exists():
        s_env["CONTEXTRA_BIN"] = str(e2e_bin_path(tdir))
    return s_env, fast_build


def _load_stress_meta(ctx: Ctx, crate: str) -> tuple[set, bool]:
    if crate in ctx.stress_excluded:
        return set(ctx.stress_excluded[crate]), bool(ctx.stress_feat_fail.get(crate, False))
    meta_file = ctx.outdir / "data" / f"stress_meta__{short(crate)}.json"
    if meta_file.exists():
        try:
            d = json.loads(meta_file.read_text())
            return set(d.get("excluded") or []), bool(d.get("feature_fallback_fail", False))
        except (OSError, ValueError):
            pass
    return set(), False


def make_stress_build(crate: str) -> Callable:
    """Feingranularer Build-Schritt fuer Stress-Tests eines Crates (--no-run)."""
    def fn(ctx: Ctx, step: Step):
        pkg = ctx.pkgs[crate]
        feats = test_features(pkg)
        s_env, fast_build = _stress_env(ctx, crate)
        base = ["cargo", "test", "--release", "-p", crate, "--locked", "--no-fail-fast"]
        feat_args = ["--features", ",".join(feats)] if feats else []
        excluded: set = set()
        feature_fallback_fail = False
        ursache = ""
        with open(step.log, "w") as fh:
            if crate == E2E_CRATE:
                fh.write(f"\n$ {' '.join(E2E_BIN_CMD)}\n")
                fh.flush()
                rb = _invoke_run_proc(
                    ctx, E2E_BIN_CMD, ctx.root, s_env, fh, int(TEST_TIMEOUT * ctx.args.timeout_faktor),
                    sample_sensors=True, allow_thermal_pause=True,
                )
                step.cpu_user += rb.user
                step.cpu_sys += rb.sys
                step.rss_mb = max(step.rss_mb, rb.rss_mb)
                _check_run_aborts(rb, ctx)
                if rb.timeout or rb.rc != 0:
                    return ("TIMEOUT" if rb.timeout else "FAIL"), f"Build des Binaries contextra fehlgeschlagen (rc={rb.rc}); e2e nicht ausgefuehrt"
                tdir = Path(s_env.get("CARGO_TARGET_DIR", ctx.target_dir))
                s_env["CONTEXTRA_BIN"] = str(e2e_bin_path(tdir))
            for _ in range(8):
                sel = test_targets(pkg, excluded)
                if not sel:
                    return "SKIPPED", "LUECKE: keine Testziele (oder alle nicht kompilierbar)"
                cmd_build = base + feat_args + ["--no-run"] + sel
                fh.write(f"\n$ {' '.join(cmd_build)}\n")
                fh.flush()
                pos = fh.tell()
                r = _invoke_run_proc(
                    ctx, cmd_build, ctx.root, s_env, fh, int(TEST_TIMEOUT * ctx.args.timeout_faktor),
                    sample_sensors=True, allow_thermal_pause=True,
                )
                step.cpu_user += r.user
                step.cpu_sys += r.sys
                step.rss_mb = max(step.rss_mb, r.rss_mb)
                _check_run_aborts(r, ctx)
                if r.rc == 0:
                    break
                fh.flush()
                chunk = read_from(Path(step.log), pos)
                bad = set(re.findall(r'could not compile `[^`]+` \(test "([^"]+)"\)', chunk))
                if not bad and feat_args and "could not compile" in chunk:
                    # FB-16: Nur als Feature-Defekt zurückfallen, wenn ein optionales Feature
                    # nicht selbst wegen eines fehlgeschlagenen Abhängigkeits-Builds scheiterte.
                    if "error[E" in chunk or "required-features" in chunk:
                        return "FAIL", "Build der Tests fehlgeschlagen: " + (first_errors(chunk) or "unbekannt") + \
                            (f" | {diagnose(chunk, r.rc)}" if diagnose(chunk, r.rc) else "")
                    feature_fallback_fail = True
                    ursache = first_errors(chunk) or "unbekannt"
                    fh.write("\n# FEATURE_BUILD_FAIL: Fallback auf Default-Features fuer Stresslauf\n")
                    fh.flush()
                    feat_args = []
                    excluded |= {t["name"] for t in pkg["targets"] if "test" in t["kind"] and t.get("req")}
                    continue
                if r.timeout or not (bad - excluded):
                    grund = (first_errors(chunk) or "Timeout/unbekannt") + \
                        (f" | {diagnose(chunk, r.rc)}" if diagnose(chunk, r.rc) else "")
                    if ursache:
                        grund = f"{ursache} (Rueckfall auf Default-Features ebenfalls rot, siehe Log)"
                    return "FAIL", "Build der Tests fehlgeschlagen: " + grund
                excluded |= bad
        ctx.stress_excluded[crate] = excluded
        ctx.stress_feat_fail[crate] = feature_fallback_fail
        put_data(ctx.outdir, "stress_meta", short(crate),
                 {"excluded": sorted(excluded), "feature_fallback_fail": feature_fallback_fail})
        detail = ("Test-Build ok" + (" [+fast-build]" if fast_build else "")
                  + (f", Features {feats}" if feat_args and feats else "")
                  + (", FEATURE_BUILD_FAIL (Fallback)" if feature_fallback_fail else "")
                  + (f", nicht kompilierbare Ziele: {sorted(excluded)}" if excluded else ""))
        return ("FAIL" if (excluded or feature_fallback_fail) else "PASS"), detail
    return fn


def only_known_red(r, tests: list, bins: list, chunk: str, known: set, nx: Optional[dict] = None) -> bool:
    """Exit != 0 allein durch absichtlich rote Tests; jedes Testbinary hat dabei vollstaendig gemeldet."""
    failed = [t for _, t, s in tests if s == "FAILED"]
    if not r.rc or r.rc < 0 or r.timeout or r.mem_exceeded or not failed:
        return False
    if any(t.split("::")[-1] not in known for t in failed):
        return False
    if nx is not None:
        return nx["planned"] is not None and len(tests) >= nx["planned"]
    gestartet = sum(1 for line in chunk.splitlines() if RUNNING.match(line))
    return gestartet == len(bins)


def rebuild_crate_stress_aggregates(outdir: Path, crate: str) -> dict:
    """Kombiniert alle feingranularen `stress_run__<crate>__*.json` zu Cross-Run-Flakes, Tests und Slowest."""
    sc = short(crate)
    d = outdir / "data"
    if not d.is_dir():
        return {}
    runs_data = []
    for f in sorted(d.glob(f"stress_run__{re.sub(r'[^A-Za-z0-9_.-]', '_', sc)}__*.json")):
        try:
            runs_data.append(json.loads(f.read_text()))
        except (OSError, ValueError):
            continue
    if not runs_data:
        return {}
    acc = defaultdict(list)
    durations: dict = {}
    fail_msgs: dict = {}
    hangs, incomplete, bins_all = [], [], []
    executed, run_clean = [], {}
    labels_main = []
    known: set = set()
    for rd in runs_data:
        known.update(rd.get("known_red") or [])
        lbl = rd.get("label", "?")
        executed.append(lbl)
        if lbl not in ("ign", "doc"):
            labels_main.append(lbl)
        run_clean[lbl] = bool(rd.get("clean", False))
        for b, t, s in rd.get("tests") or []:
            acc[(b, t)].append((lbl, s))
        for key_str, sec in (rd.get("durations") or {}).items():
            durations[key_str] = max(durations.get(key_str, 0.0), float(sec))
        for t, msg in (rd.get("messages") or {}).items():
            fail_msgs.setdefault(t, f"{lbl}: {msg}")
        hangs.extend(rd.get("hangs") or [])
        incomplete.extend(rd.get("incomplete") or [])
        bins_all.extend(rd.get("binaries") or [])
    for _key, res in acc.items():
        present = {l for l, _ in res}
        for l in executed:
            if l not in present and not run_clean.get(l, True):
                res.append((l, "MISSING"))
    rows, flaky, red = [], 0, 0
    for (b, t), res in sorted(acc.items()):
        msg = fail_msgs.get(t.split("::")[-1], "") or fail_msgs.get(t, "")
        kind = testparse.classify_runs(res, labels_main, t.split("::")[-1] in known)
        if kind:
            flaky += kind == "flaky"
            red += kind == "rot"
            rows.append([crate, b, t, ";".join(f"{l}:{s}" for l, s in res), kind, msg])
    rows += [[crate, "", "", h, "hang", ""] for h in hangs]
    rows += [[crate, "", "", inc, "unvollstaendig", ""] for inc in incomplete]
    agg_step = f"stress__{sc}"
    put_data(outdir, "flake", agg_step, rows)
    put_data(outdir, "tests", agg_step, [[crate, b, t, ";".join(f"{l}:{s}" for l, s in res)]
                                         for (b, t), res in sorted(acc.items())])
    if bins_all:
        put_data(outdir, "testbins", agg_step, [[crate] + list(b) for b in bins_all])
    if durations:
        slow_rows = [[crate, k, round(v, 3)] for k, v in sorted(durations.items(), key=lambda kv: -kv[1])[:30]]
        put_data(outdir, "slowest_tests", agg_step, slow_rows)
    return {"tests": len(acc), "rot": red, "flaky": flaky, "hangs": len(hangs),
            "incomplete": len(incomplete), "runs": len(executed)}


def make_stress_run(crate: str, label: str, margs: list) -> Callable:
    """Feingranularer einzelner Stress-Lauf fuer ein Crate (par/t1/t2n/ign)."""
    def fn(ctx: Ctx, step: Step):
        pkg = ctx.pkgs[crate]
        req = required_features(pkg)
        unresolved = sorted(f for f in req if "/" not in f and not f.startswith("dep:") and f not in pkg["features"])
        feats = test_features(pkg)
        excluded, feature_fallback_fail = _load_stress_meta(ctx, crate)
        s_env, fast_build = _stress_env(ctx, crate)
        runner_pref = getattr(ctx.args, "stress_runner", "auto")
        has_nextest = shutil.which("cargo-nextest", path=s_env.get("PATH")) is not None
        use_nextest = (runner_pref == "nextest") or (runner_pref == "auto" and has_nextest)
        feat_args = ["--features", ",".join(feats)] if (feats and not feature_fallback_fail) else []
        sel = test_targets(pkg, excluded)
        if not sel:
            return "SKIPPED", "LUECKE: keine Testziele"
        t2n_threads = ctx.prof.get("stress_max_threads") or (2 * ctx.ncpu)
        if use_nextest:
            cmd = ["cargo", "nextest", "run", "--release", "-p", crate, "--locked", "--no-fail-fast", "--retries", "0",
                   "--color", "never", "--status-level", "pass", "--no-tests", "pass"] + feat_args + sel
            if label == "ign":
                cmd += ["--run-ignored", "all", "--test-threads", "1"]
            elif label.startswith("t1#"):
                cmd += ["--test-threads", "1"]
            elif label.startswith("t2n#"):
                cmd += ["--test-threads", str(t2n_threads)]
        else:
            run_margs = list(margs)
            if label.startswith("t2n#"):
                run_margs = [f"--test-threads={t2n_threads}"]
            cmd = ["cargo", "test", "--release", "-p", crate, "--locked", "--no-fail-fast"] + feat_args + sel + ["--"] + run_margs
        acc = defaultdict(list)
        fail_msgs: dict = {}
        durations: dict = {}
        hangs, timeouts, bins_all, rc_bad = [], 0, [], 0
        incomplete: list = []
        known = testparse.known_red_tests(pkg["dir"])
        with open(step.log, "w") as fh:
            fh.write(f"\n##### {label}: {' '.join(cmd)}\n")
            fh.flush()
            pos = fh.tell()
            r = _invoke_run_proc(
                ctx, cmd, ctx.root, s_env, fh, int(TEST_TIMEOUT * ctx.args.timeout_faktor),
                mem_limit_mb=ctx.mem_limit_mb, sample_sensors=True, allow_thermal_pause=True,
            )
            fh.flush()
            step.cpu_user += r.user
            step.cpu_sys += r.sys
            step.rss_mb = max(step.rss_mb, r.rss_mb)
            _check_run_aborts(r, ctx)
            chunk = read_from(Path(step.log), pos)
            if use_nextest:
                nx = testparse.parse_nextest(chunk)
                tests, bins, open_ = nx["tests"], nx["binaries"], None
                messages = nx["messages"]
                durations = {f"{b}::{t}": sec for (b, t), sec in (nx.get("seconds") or {}).items()}
                for b_to, t_to in nx.get("timeouts", []):
                    timeouts += 1
                    hangs.append(f"{label}: TIMEOUT {b_to}::{t_to}")
                for b_ab, t_ab, st_ab in nx.get("aborts", []):
                    hangs.append(f"{label}: {st_ab} {b_ab}::{t_ab}")
                if nx["planned"] is None:
                    if r.rc != 0:
                        incomplete.append(f"{label}: kein Testlauf (rc={r.rc})")
                elif len(tests) < nx["planned"]:
                    incomplete.append(f"{label}: nur {len(tests)} von {nx['planned']} Tests mit Ergebnis")
            else:
                tests, bins, open_ = parse_tests(chunk)
                messages = parse_failures(chunk)
                if not tests and r.rc != 0:
                    incomplete.append(f"{label}: kein Testergebnis erkannt (rc={r.rc})")
            for b, t, s in tests:
                acc[(b, t)].append((label, s))
            for t, msg in messages.items():
                fail_msgs.setdefault(t, f"{label}: {msg}")
            bins_all += [(label,) + b for b in bins]
            excused = only_known_red(r, tests, bins, chunk, known, nx if use_nextest else None)
            if r.mem_exceeded:
                hangs.append(f"{label}: Speicherlimit {ctx.mem_limit_mb / 1024:.1f} GiB ueberschritten (Peak {r.rss_mb / 1024:.1f} GiB)")
            elif r.timeout:
                timeouts += 1
                hangs.append(f"{label}: " + (f"{open_[0]}::{open_[1]}" if open_ else "unbekannter Test"))
            elif r.rc != 0 and not excused:
                rc_bad += 1
                if r.rc is not None and r.rc < 0:
                    hangs.append(f"{label}: ABSTURZ durch Signal {-r.rc}")
        clean = excused or (r.rc == 0 and not r.timeout and not r.mem_exceeded)
        put_data(
            ctx.outdir,
            "stress_run",
            f"{short(crate)}__{label.replace('#', '_')}",
            {
                "crate": crate,
                "label": label,
                "clean": clean,
                "known_red": sorted(known),
                "tests": tests,
                "durations": durations,
                "messages": messages,
                "hangs": hangs,
                "incomplete": incomplete,
                "binaries": [(label,) + b for b in bins],
            },
        )
        agg_info = rebuild_crate_stress_aggregates(ctx.outdir, crate)
        absicht = sorted(t for (_, t), res in acc.items()
                         if t.split("::")[-1] in known and any(s == "FAILED" for _, s in res))
        red = sum(1 for (_, t), res in acc.items()
                  if t.split("::")[-1] not in known and {s for _, s in res if s != "ignored"} == {"FAILED"})
        flaky_total = agg_info.get("flaky", 0)
        step.metrics.update(tests=len(acc), rot=red, flaky=flaky_total, hangs=len(hangs), timeouts=timeouts,
                            laeufe=1, unvollstaendig=len(incomplete), absicht_rot=len(absicht), thermal_pauses=getattr(r, "thermal_pauses", 0))
        detail = (f"{len(acc)} Tests ({label}), {red} rot, {flaky_total} flaky gesamt, {len(hangs)} Hang/Timeout/Crash"
                  + (f" [{'nextest' if use_nextest else 'cargo'}{' +fast-build' if fast_build else ''}]")
                  + (f", UNVOLLSTAENDIG: {'; '.join(incomplete)}" if incomplete else "")
                  + (f", {len(absicht)} bekannt rot (Absicht): {', '.join(absicht)}" if absicht else "")
                  + (f", {r.thermal_pauses} Waermepause(n): Zeitgrenzen in Tests nicht wertbar"
                     if getattr(r, "thermal_pauses", 0) else ""))
        # excluded/feature_fallback_fail: Ziele liefen in diesem Lauf nicht; wie in make_stress als FAIL werten (sonst stille Luecke).
        bad = (red or hangs or rc_bad or unresolved or incomplete or excluded or feature_fallback_fail
               or (not acc and label != "ign"))
        return ("FAIL" if bad else "PASS"), detail
    return fn


def make_stress_doc(crate: str) -> Callable:
    """Feingranularer Doctest-Lauf fuer ein Crate."""
    def fn(ctx: Ctx, step: Step):
        pkg = ctx.pkgs[crate]
        feats = test_features(pkg)
        _, feature_fallback_fail = _load_stress_meta(ctx, crate)
        s_env, _ = _stress_env(ctx, crate)
        feat_args = ["--features", ",".join(feats)] if (feats and not feature_fallback_fail) else []
        cmd = ["cargo", "test", "--release", "-p", crate, "--locked", "--no-fail-fast", "--doc"] + feat_args
        acc = defaultdict(list)
        with open(step.log, "w") as fh:
            fh.write(f"\n##### doc: {' '.join(cmd)}\n")
            fh.flush()
            pos = fh.tell()
            r = _invoke_run_proc(
                ctx, cmd, ctx.root, s_env, fh, int(TEST_TIMEOUT * ctx.args.timeout_faktor),
                mem_limit_mb=ctx.mem_limit_mb, sample_sensors=True, allow_thermal_pause=True,
            )
            fh.flush()
            step.cpu_user += r.user
            step.cpu_sys += r.sys
            step.rss_mb = max(step.rss_mb, r.rss_mb)
            _check_run_aborts(r, ctx)
            tests, _, _ = parse_tests(read_from(Path(step.log), pos))
            for _, t, s in tests:
                acc[("doc", t)].append(("doc", s))
        red = sum(1 for res in acc.values() if any(s == "FAILED" for _, s in res))
        put_data(ctx.outdir, "tests", step.name, [[crate, b, t, ";".join(f"{l}:{s}" for l, s in res)]
                                                  for (b, t), res in sorted(acc.items())])
        step.metrics.update(tests=len(acc), rot=red, laeufe=1)
        return ("FAIL" if (r.rc != 0 or r.timeout or red) else "PASS"), f"{len(acc)} Doctests, {red} rot (rc={r.rc})"
    return fn


def _resolve_bench_executable(ctx: Ctx, crate: str, bench_name: str, req_features: list) -> Optional[str]:
    """Ermittelt den Pfad des kompilierten Bench-Binaries ohne Neubau-Overhead."""
    key = f"{crate}::{bench_name}"
    cached = getattr(ctx, "bench_bins", {}).get(key)
    if isinstance(cached, str) and Path(cached).is_file():
        return cached
    feat = ["--features", ",".join(req_features)] if req_features else []
    cmd = ["cargo", "bench", "-p", crate, "--bench", bench_name, "--locked"] + feat + ["--no-run", "--message-format=json"]
    rc, out, _ = capture(cmd, ctx.root, dynamic_cargo_env(ctx), 300)
    if rc != 0:
        return None
    for line in out.splitlines():
        try:
            m = json.loads(line)
        except ValueError:
            continue
        if m.get("reason") == "compiler-artifact" and m.get("executable") and m.get("target", {}).get("name") == bench_name:
            exe = m["executable"]
            if Path(exe).is_file():
                if hasattr(ctx, "bench_bins"):
                    ctx.bench_bins[key] = exe
                return exe
    return None


def _discover_criterion_units(
    ctx: Ctx,
    exec_prefix: list,
    is_exe: bool,
    granularity: str,
    user_filter: Optional[str] = None,
) -> tuple[list[tuple[str, list[str]]], int, bool]:
    """Ermittelt feingranulare Benchmark-Einheiten via `--list`.

    Returns: ([(unit_id, criterion_filter_args)], total_discovered_benchmarks, filter_applied_in_python)
    """
    list_cmd = exec_prefix + (["--list"] if is_exe else ["--", "--list"])
    rc, out, _ = capture(list_cmd, ctx.root, dynamic_cargo_env(ctx), 60)
    if rc != 0 or not out:
        flt = [user_filter] if user_filter else []
        return [("ALL", flt)], 0, False
    bids: list[str] = []
    for line in out.splitlines():
        if not line.endswith(": benchmark"):
            continue
        bid = line[:-len(": benchmark")].strip()
        if bid:
            bids.append(bid)
    total_found = len(bids)
    if user_filter:
        try:
            rx = re.compile(user_filter)
            bids = [b for b in bids if rx.search(b)]
        except re.error:
            bids = [b for b in bids if user_filter in b]
        if not bids:
            return [], total_found, True
    if not bids:
        return [("ALL", [])], total_found, True
    if granularity == "benchmark":
        return [(bid, [f"^{re.escape(bid)}$"]) for bid in bids], total_found, True
    if granularity == "group":
        grouped: dict[str, list[str]] = defaultdict(list)
        order: list[str] = []
        for bid in bids:
            grp = bid.split("/", 1)[0]
            if grp not in grouped:
                order.append(grp)
            grouped[grp].append(bid)
        units: list[tuple[str, list[str]]] = []
        for grp in order:
            members = grouped[grp]
            if any("/" in m for m in members):
                # Exakt Gruppe mit Slash oder flacher Name ohne Slash
                pat = f"^{re.escape(grp)}/" if all("/" in m for m in members) else f"^{re.escape(grp)}(?:/|$)"
            else:
                pat = f"^{re.escape(grp)}$"
            units.append((grp, [pat]))
        return units, total_found, True
    return [("ALL", [user_filter] if user_filter else [])], total_found, True


def _nur_mit_only(S: list, group: str, names: list, grund: str, crate: str = "") -> None:
    """Haengt Schritte an, die wegen --only nicht gewaehlt sind: sie erscheinen als SKIPPED mit Grund, nicht still als fehlend."""
    for nm in names:
        s = Step(group, nm, cargo=False, crate=crate)
        s.skip_grund = grund
        S.append(s)


def ohne_metrik(ctx: Ctx, msg: str) -> tuple:
    """Bench-Lauf ohne auswertbare Metrik ist FAIL (kein Messnachweis). INFO nur, wenn der Nutzer --filter ausdruecklich setzt."""
    if getattr(ctx.args, "filter", None):
        return "INFO", f"{msg} (Nutzerfilter --filter {ctx.args.filter!r} gesetzt)"
    return "FAIL", f"{msg}: kein Messnachweis (kein --filter gesetzt)"


def make_custom_bench(crate: str, bench_name: str, base_cmd: list, req_features: list,
                      timeout: int, mem_mb: Optional[float]) -> Callable:
    """Fuehrt Nicht-Criterion-Bench-Targets (custom/libtest) direkt ueber das gebaute Binary mit Guards aus."""
    def fn(ctx: Ctx, step: Step):
        exe = _resolve_bench_executable(ctx, crate, bench_name, req_features)
        exec_cmd = [exe] if exe else base_cmd
        cmd = wrap_command(exec_cmd, cpu_affinity=getattr(ctx.args, "cpu_affinity", None))
        env = dynamic_cargo_env(ctx)
        for k, v in step.env.items():
            if not k.startswith("_"):
                env[k] = v
        mem = mem_mb if mem_mb is not None else ctx.mem_limit_mb
        with open(step.log, "w") as fh:
            fh.write(f"$ {' '.join(cmd)}\n# cwd={ctx.root} timeout={timeout}s speicherlimit={mem / 1024:.1f}GiB TMPDIR={env.get('TMPDIR', '')}\n\n")
            fh.flush()
            pos = fh.tell()
            r = _invoke_run_proc(
                ctx, cmd, ctx.root, env, fh, timeout, mem_limit_mb=mem,
                sample_sensors=True, allow_thermal_pause=False,
            )
            fh.flush()
        step.cpu_user += r.user
        step.cpu_sys += r.sys
        step.rss_mb = max(step.rss_mb, r.rss_mb)
        if getattr(r, "temp_peak_c", None) is not None:
            prev_t = step.metrics.get("temp_peak_c")
            step.metrics["temp_peak_c"] = r.temp_peak_c if prev_t is None else max(prev_t, r.temp_peak_c)
        chunk = read_from(Path(step.log), pos)
        evaluated = apply_post(step, "Auswertung", post_recall, step, chunk, ctx, 0)
        try:
            for p in ctx.data_dir.iterdir():
                shutil.rmtree(p, ignore_errors=True) if p.is_dir() else p.unlink()
        except OSError:
            pass
        _check_run_aborts(r, ctx)
        if r.timeout:
            return "TIMEOUT", f">{timeout}s"
        if r.mem_exceeded:
            return "FAIL", f"Speicherlimit {mem / 1024:.1f} GiB ueberschritten (Peak {r.rss_mb / 1024:.1f} GiB)"
        if r.rc != 0:
            return "FAIL", (first_errors(chunk) or f"rc={r.rc}") + (" | " + diagnose(chunk, r.rc) if diagnose(chunk, r.rc) else "")
        if not evaluated:
            return "FAIL", step.detail.strip(" |")
        if step.metrics or step.recall_rows:
            return "PASS", step.detail or f"{len(step.metrics)} Metriken gemessen"
        return ohne_metrik(ctx, "ohne Criterion; keine Metrik aus der Ausgabe (Rohausgabe im Log)")
    return fn


def make_fine_bench(crate: str, bench_name: str, base_cmd: list, crit_flags: list,
                    timeout: int, repeat: int, adaptive: bool, mem_mb: Optional[float],
                    req_features: Optional[list] = None) -> Callable:
    """Fuehrt Criterion-Benchmarks feingranular (je Benchmark/Gruppe) aus, mit Cooldown, Resume & Sofortsicherung."""
    def fn(ctx: Ctx, step: Step):
        exe = _resolve_bench_executable(ctx, crate, bench_name, req_features or [])
        is_exe = exe is not None
        exec_prefix = [exe, "--bench"] if is_exe else base_cmd
        user_filter = getattr(ctx.args, "filter", None)
        gran = getattr(ctx, "bench_granularity", "benchmark")
        if gran == "auto":
            gran = "group" if getattr(ctx, "fine_grained", False) else "target"
        units, total_found, py_filtered = _discover_criterion_units(ctx, exec_prefix, is_exe, gran, user_filter)
        if not units:
            if user_filter:
                return "INFO", f"0/{total_found} Benchmarks passen zu --filter {user_filter!r}"
            return "FAIL", f"0 Benchmarks gefunden ({total_found} gelistet) ohne --filter: kein Messnachweis"
        base_flags = list(crit_flags)
        if py_filtered and user_filter and user_filter in base_flags:
            base_flags = [f for f in base_flags if f != user_filter]
        env = dynamic_cargo_env(ctx)
        for k, v in step.env.items():
            if not k.startswith("_"):
                env[k] = v
        mem = mem_mb if mem_mb is not None else ctx.mem_limit_mb
        total = max(1, repeat)
        adaptive_left = adaptive and 2 <= total < 5
        completed: set[tuple[int, str]] = set()
        prog_name = re.sub(r"[^A-Za-z0-9_.-]", "_", step.name)
        prog_file = ctx.outdir / "data" / f"fine_bench_progress__{prog_name}.json"
        resuming = (bool(getattr(ctx.args, "resume", None)) or step.retrying) and prog_file.is_file()
        if resuming:
            try:
                pd = json.loads(prog_file.read_text(encoding="utf-8"))
                completed = {(int(r_i), str(u_i)) for r_i, u_i in (pd.get("completed") or [])}
                total = max(total, int(pd.get("total", total)))
                adaptive_left = bool(pd.get("adaptive_left", adaptive_left))
            except (OSError, ValueError, TypeError):
                completed = set()
            bench_file = ctx.outdir / "data" / f"bench__{prog_name}.json"
            if bench_file.is_file():
                try:
                    step.acc = json.loads(bench_file.read_text(encoding="utf-8"))
                except (OSError, ValueError):
                    pass
            recall_file = ctx.outdir / "data" / f"recall__{prog_name}.json"
            if recall_file.is_file():
                try:
                    step.recall_rows = json.loads(recall_file.read_text(encoding="utf-8"))
                except (OSError, ValueError):
                    pass
        post_errors = 0
        run = 0
        t_runs_start = time.monotonic()
        rc_last = 0
        timed_out = mem_hit = False
        log_mode = "a" if (resuming and Path(step.log).is_file()) else "w"
        with open(step.log, log_mode) as fh:
            while run < total:
                if step.crit_base:
                    env["CRITERION_HOME"] = str(step.crit_base / f"run{run + 1}")
                for u_idx, (uid, flt) in enumerate(units):
                    if (run, uid) in completed:
                        continue
                    _check_mem_avail_before_step(ctx, step)
                    if not ctx.smoke and not getattr(ctx.args, "no_cooldown", False) and (run > 0 or u_idx > 0):
                        thermal_cooldown(getattr(ctx.args, "cool_target_c", 82.0),
                                         min(60.0, getattr(ctx.args, "cool_wait_sec", 90.0)))
                    cmd = wrap_command(exec_prefix + ([] if is_exe else ["--"]) + base_flags + flt,
                                       cpu_affinity=getattr(ctx.args, "cpu_affinity", None))
                    fh.write(f"\n##### Lauf {run + 1}/{total} Einheit={uid}: {' '.join(cmd)}\n")
                    fh.flush()
                    pos = fh.tell()
                    r = _invoke_run_proc(
                        ctx, cmd, ctx.root, env, fh, timeout, mem_limit_mb=mem,
                        sample_sensors=True, allow_thermal_pause=False,
                    )
                    fh.flush()
                    step.cpu_user += r.user
                    step.cpu_sys += r.sys
                    step.rss_mb = max(step.rss_mb, r.rss_mb)
                    if getattr(r, "temp_peak_c", None) is not None:
                        prev_t = step.metrics.get("temp_peak_c")
                        step.metrics["temp_peak_c"] = r.temp_peak_c if prev_t is None else max(prev_t, r.temp_peak_c)
                    chunk = read_from(Path(step.log), pos)
                    evaluated = apply_post(step, f"Auswertung ({uid})", post_bench, step, chunk, ctx, run)
                    post_errors += not evaluated
                    try:
                        for p in ctx.data_dir.iterdir():
                            shutil.rmtree(p, ignore_errors=True) if p.is_dir() else p.unlink()
                    except OSError:
                        pass
                    if evaluated and r.rc == 0 and not r.timeout and not r.mem_exceeded and not getattr(r, "low_mem_abort", False) and not getattr(r, "thermal_abort", False) and not getattr(r, "swap_thrash_abort", False):
                        completed.add((run, uid))
                        put_data(ctx.outdir, "fine_bench_progress", step.name, {
                            "completed": sorted([r_i, u_i] for r_i, u_i in completed),
                            "total": total,
                            "adaptive_left": adaptive_left,
                        })
                    cb = getattr(ctx, "save_progress_cb", None)
                    if cb:
                        try:
                            cb()
                        except Exception:
                            pass
                    _check_run_aborts(r, ctx)
                    if r.timeout:
                        timed_out = True
                        break
                    if r.mem_exceeded:
                        mem_hit = True
                        break
                    if r.rc != 0:
                        rc_last = r.rc or 1
                        break
                if timed_out or mem_hit or rc_last != 0:
                    break
                run += 1
                if run == total and adaptive_left and step.acc and noisy_fraction(step.acc) > 0:
                    per_run = (time.monotonic() - t_runs_start) / max(1, run)
                    if per_run <= 600:
                        total, adaptive_left = 5, False
                        step.metrics["adaptiv_aufgestockt"] = 1
                        put_data(ctx.outdir, "fine_bench_progress", step.name, {
                            "completed": sorted([r_i, u_i] for r_i, u_i in completed),
                            "total": total,
                            "adaptive_left": adaptive_left,
                        })
        step.metrics["gruppen"] = len(units)
        step.metrics["granularity"] = gran
        step.metrics["laeufe"] = run
        n_b = len({r["benchmark"] for r in step.acc})
        if timed_out:
            return ("PARTIAL" if step.acc else "TIMEOUT"), f">{timeout}s je Einheit ({n_b} Benchmarks gesichert)"
        if mem_hit:
            return ("PARTIAL" if step.acc else "FAIL"), f"Speicherlimit {mem / 1024:.1f} GiB ueberschritten ({n_b} Benchmarks gesichert)"
        if rc_last != 0:
            return ("PARTIAL" if step.acc else "FAIL"), f"rc={rc_last} ({n_b} Benchmarks gesichert)"
        if not step.acc:
            return "FAIL", "Criterion lieferte keine Daten"
        if post_errors:
            return "PARTIAL", step.detail.strip(" |")
        return "PASS", f"{n_b} Benchmarks x {run} Lauf/Laeufe ({len(units)} Einheiten, {gran})"
    return fn


# ---------------------------------------------------------------------------------------------
# Loom: nur echte Targets, Attrappen-Erkennung (Plan 2.5/2.6)
# ---------------------------------------------------------------------------------------------

def make_loom(crate: str) -> Callable:
    def fn(ctx: Ctx, step: Step):
        pkg = ctx.pkgs[crate]
        d = pkg["dir"]
        loom_tests = [t for t in pkg["targets"] if "test" in t["kind"] and t["name"].startswith("loom")]
        lib_models, lib_copies = testparse.loom_models({str(p.relative_to(d)): read(p) for p in src_files(d)})
        lib_has = bool(lib_models)
        # Modelle in Testdateien ausserhalb eines loom*-Ziels laufen nie (z. B. cfg(not(..)) im Sammelziel).
        loom_srcs = {Path(t["src"]).resolve() for t in loom_tests}
        stray, _ = testparse.loom_models({str(p.relative_to(d)): read(p) for p in sorted((d / "tests").rglob("*.rs"))
                                          if p.resolve() not in loom_srcs})
        if not loom_tests and not lib_has and stray:
            return "FAIL", f"Loom-Modelle werden nie ausgefuehrt (kein loom*-Testziel): {stray}"
        if not loom_tests and not lib_has:
            return "SKIPPED", "LUECKE: keine Loom-Modelle (kein tests/loom_*.rs, kein `loom::model` in src); Concurrency nur per Stress/TSan"
        mod = crate.replace("-", "_")
        fakes = [f"{f}: modelliert nachgebaute Typen statt der produktiven" for f in lib_copies]
        for t in loom_tests:
            src = read(Path(t["src"]))
            if not testparse.loom_models({t["name"]: src})[0]:
                fakes.append(f"{t['name']}: heisst Loom-Test, enthaelt aber kein loom::model")
            has_prod = bool(re.search(rf"\b{mod}::|\bcrate::", src))
            if not has_prod:
                fakes.append(f"{t['name']}: importiert keinen Produktionscode ({mod})")
            if re.search(r"\bstruct\s+Mock\w+", src) or (
                not has_prod and re.search(r"\bstruct\s+\w*Model\w*", src)
            ):
                fakes.append(f"{t['name']}: definiert Mock-/Model-Struktur statt echter Typen")
        env = dynamic_cargo_env(ctx)
        # E-44: mvcc/sync schalten auf contextra_loom (--cfg loom kippt tokio, E0432);
        # alle anderen Crates haben noch eigene cfg(loom)-Pfade.
        loom_cfg = testparse.loom_cfg(d)
        env["RUSTFLAGS"] = (env.get("RUSTFLAGS", "") + f" --cfg {loom_cfg}").strip()
        env["CARGO_TARGET_DIR"] = str(ctx.target_dir / "loom")
        env["LOOM_MAX_PREEMPTIONS"] = str(ctx.args.loom_preemptions or ctx.prof["loom_preempt"])
        feats = sorted(required_features(pkg, ("test",)))
        feat = ["--features", ",".join(feats)] if feats else []
        runs = []
        if lib_has:
            runs.append(("lib", ["--lib", "--", "loom"]))
        runs += [(t["name"], ["--test", t["name"]]) for t in loom_tests]  # einzeln: jedes Ziel muss laufen
        n_ok, empty = 0, []
        with open(step.log, "w") as fh:
            for label, args in runs:
                _check_mem_avail_before_step(ctx, step)
                cmd = ["cargo", "test", "--release", "-p", crate, "--locked", "--no-fail-fast"] + feat + args
                fh.write(f"\n##### {label}: LOOM_MAX_PREEMPTIONS={env['LOOM_MAX_PREEMPTIONS']} {' '.join(cmd)}\n")
                fh.flush()
                pos = fh.tell()
                r = _invoke_run_proc(
                    ctx, cmd, ctx.root, env, fh, ctx.prof["loom_to"] * 60,
                    mem_limit_mb=ctx.mem_limit_mb, sample_sensors=True, allow_thermal_pause=True,
                )
                fh.flush()
                step.cpu_user += r.user
                step.cpu_sys += r.sys
                step.rss_mb = max(step.rss_mb, r.rss_mb)
                _check_run_aborts(r, ctx)
                chunk = read_from(Path(step.log), pos)
                tests, bins, _ = parse_tests(chunk)
                ran = sum(b[1] for b in bins)
                n_ok += ran
                if ran == 0:
                    empty.append(label)
                if r.timeout:
                    return "TIMEOUT", f"Zeitlimit {ctx.prof['loom_to']} min ({label}); Modell zu gross/Preemption-Bound senken"
                if r.rc != 0:
                    return "FAIL", (first_errors(chunk) or f"rc={r.rc}") + f" ({n_ok} ok, {label})"
        step.metrics.update(loom_tests=n_ok, attrappen=len(fakes))
        gaps = ([f"nie ausgefuehrte Modelle: {stray}"] if stray else []) + ([f"0 Tests in: {empty}"] if empty else [])
        if gaps:
            return "FAIL", f"LOOM-LUECKE ({n_ok} ok): " + "; ".join(gaps) + (f"; ATTRAPPE: {' | '.join(fakes)}" if fakes else "")
        if fakes:
            return "FAIL", f"ATTRAPPE: {n_ok} Loom-Tests gruen, pruefen aber nicht den Produktionscode: " + " | ".join(fakes)
        return ("FAIL", "Loom-Modelle vorhanden, aber 0 Tests ausgefuehrt (cfg-Name/Filter pruefen)") if n_ok == 0 else ("PASS", f"{n_ok} Loom-Tests ok")
    return fn


# ---------------------------------------------------------------------------------------------
# Miri (alle Crates mit unsafe), Sanitizer
# ---------------------------------------------------------------------------------------------

# Miri-Partition aus P3: Tests mit diesem Namenspraefix. Hook vorbereitet, Verdrahtung erst nach P3-Bericht.
MIRI_PARTITION_PREFIX = "miri_"


def make_miri(crate: str, mode: str, test: Optional[str] = None, name_filter: Optional[str] = None) -> Callable:
    """name_filter (z. B. MIRI_PARTITION_PREFIX) beschraenkt Miri auf passende Testnamen; None = alle."""
    def fn(ctx: Ctx, step: Step):
        pkg = ctx.pkgs[crate]
        env = dynamic_cargo_env(ctx)
        env["CARGO_TARGET_DIR"] = str(ctx.target_dir / "miri")
        env["PROPTEST_CASES"] = "4"
        fl = ["-Zmiri-strict-provenance"]
        if mode == "sb":
            fl += ["-Zmiri-symbolic-alignment-check", "-Zmiri-backtrace=full"]
        elif mode == "tb":
            fl.append("-Zmiri-tree-borrows")
        elif mode == "seeds":
            fl.append(f"-Zmiri-many-seeds=0..{ctx.prof['seeds']}")
        if uses_fs(pkg["dir"]):
            fl.append("-Zmiri-disable-isolation")
        env["MIRIFLAGS"] = " ".join(fl)
        feats = test_features(pkg)
        feat = ["--features", ",".join(feats)] if feats else []
        tgt = ["--test", test] if test else ["--lib"]
        skips, unsupported, n_ok = [], [], 0
        # Jede Ausnahme startet Miri neu; das Zeitlimit gilt fuer alle Versuche zusammen.
        t_end = time.monotonic() + ctx.prof["miri_to"] * 60 * float(getattr(ctx.args, "timeout_faktor", 1.0))
        with open(step.log, "w") as fh:
            for _attempt in range(MIRI_MAX_SKIPS + 1):
                _check_mem_avail_before_step(ctx, step)
                cmd = ["cargo", f"+{ctx.nightly}", "miri", "test", "-p", crate, "--locked", "--no-fail-fast"] + feat + tgt
                cmd += ["--", "--test-threads=1"] + ([name_filter] if name_filter else []) + [x for s in skips for x in ("--skip", s)]
                fh.write(f"\n$ MIRIFLAGS='{env['MIRIFLAGS']}' {' '.join(cmd)}\n")
                fh.flush()
                pos = fh.tell()
                r = _invoke_run_proc(
                    ctx, cmd, ctx.root, env, fh, max(1, int(t_end - time.monotonic())), mem_limit_mb=ctx.mem_limit_mb,
                    sample_sensors=True, allow_thermal_pause=True,
                )
                fh.flush()
                step.cpu_user += r.user
                step.cpu_sys += r.sys
                step.rss_mb = max(step.rss_mb, r.rss_mb)
                t_end += getattr(r, "thermal_pause_sec", 0.0)
                _check_run_aborts(r, ctx)
                chunk = read_from(Path(step.log), pos)
                tests, bins, open_ = parse_tests(chunk)
                n_ok = sum(b[1] for b in bins)
                if r.timeout:
                    n_done = sum(1 for _b, _t, st in tests if st == "ok")
                    step.metrics.update(miri_ok=n_done, miri_ausgelassen=len(skips))
                    return ("PARTIAL" if n_done else "TIMEOUT"), (
                        f"Zeitlimit {ctx.prof['miri_to']} min, {n_done} Tests ok, {len(skips)} ausgelassen "
                        "(Iterationen per cfg!(miri) kuerzen)")
                if r.mem_exceeded:
                    return "FAIL", f"Speicherlimit {ctx.mem_limit_mb / 1024:.1f} GiB ueberschritten (Peak {r.rss_mb / 1024:.1f} GiB)"
                if r.rc == 0:
                    break
                ub = re.search(r"Undefined Behavior: ([^\n]+)", chunk)
                if ub:
                    return "FAIL", "UB: " + ub.group(1)[:200] + (f" in {open_[1]}" if open_ else "")
                um = re.search(r"unsupported operation: ([^\n]+)", chunk)
                if um and open_ and open_[1] not in skips:
                    skips.append(open_[1])
                    unsupported.append(f"{open_[1]}: {um.group(1)[:90]}")
                    continue
                return "FAIL", (first_errors(chunk) or f"rc={r.rc}") + f" ({n_ok} ok)"
            else:
                return "FAIL", f"mehr als {MIRI_MAX_SKIPS} nicht unterstuetzte Tests; Miri-Abdeckung ungenuegend"
        step.metrics.update(miri_ok=n_ok, miri_ausgelassen=len(skips))
        put_data(ctx.outdir, "miri_exceptions", step.name, unsupported)
        if skips:
            return "PARTIAL", f"{n_ok} ok, {len(skips)} Tests von Miri nicht ausfuehrbar (Luecke): " + " | ".join(unsupported)[:600]
        return ("INFO", "keine Tests") if n_ok == 0 else ("PASS", f"{n_ok} Tests ok unter Miri ({mode})")
    return fn


def make_san(crate: str, kind: str) -> Callable:
    def fn(ctx: Ctx, step: Step):
        pkg = ctx.pkgs[crate]
        san = "address" if kind == "asan" else "thread"
        cap = 1 if (ctx.profile_name in ("laptop", "eco", "smoke") and mem_available_mb() < 5120) else 2
        env = dynamic_cargo_env(ctx, max_cap=cap)
        env["CARGO_INCREMENTAL"] = "0"
        env["RUSTFLAGS"] = (env.get("RUSTFLAGS", "") + f" -Zsanitizer={san}").strip()
        env["CARGO_TARGET_DIR"] = str(ctx.target_dir / kind)
        if kind == "asan":
            env["ASAN_OPTIONS"] = (
                "detect_stack_use_after_return=1:quarantine_size_mb=16:detect_leaks=1"
            )
        else:
            env["TSAN_OPTIONS"] = "halt_on_error=0:second_deadlock_stack=1"
        feats = test_features(pkg)
        feat = ["--features", ",".join(feats)] if feats else []
        targets: list[tuple[str, list[str]]] = []
        for t in pkg["targets"]:
            k = t["kind"]
            if "lib" in k or "rlib" in k or "proc-macro" in k:
                targets.append(("lib", ["--lib"]))
            elif "bin" in k:
                targets.append((f"bin:{t['name']}", ["--bin", t["name"]]))
            elif "test" in k:
                targets.append((f"test:{t['name']}", ["--test", t["name"]]))
        if not targets:
            return "INFO", "keine Tests"
        to = ctx.prof["san_to"] * 60
        t_threads = ["--test-threads=2"] if ctx.profile_name in ("laptop", "eco", "smoke") else []
        prog_name = re.sub(r"[^A-Za-z0-9_.-]", "_", step.name)
        prog_file = ctx.outdir / "data" / f"san_progress__{prog_name}.json"
        completed: dict[str, int] = {}
        resuming = (bool(getattr(ctx.args, "resume", None)) or step.retrying) and prog_file.is_file()
        if resuming:
            try:
                completed = {str(k): int(v) for k, v in (json.loads(prog_file.read_text(encoding="utf-8")).get("passed") or {}).items()}
            except (OSError, ValueError, TypeError):
                completed = {}
        n_total = sum(completed.values())
        hits: list[str] = []
        fail_msg = ""
        timed_out = mem_hit = False
        log_mode = "a" if (resuming and Path(step.log).is_file()) else "w"
        with open(step.log, log_mode) as fh:
            if len(completed) < len(targets):
                _check_mem_avail_before_step(ctx, step)
                build_cmd = ["cargo", f"+{ctx.nightly}", "test", "-p", crate, "--locked", "--no-fail-fast",
                             "--target", ctx.host_triple(), "-Zbuild-std", "--no-run"] + feat + test_targets(pkg, set())
                fh.write(f"\n$ RUSTFLAGS='{env['RUSTFLAGS']}' {' '.join(build_cmd)}\n")
                fh.flush()
                pos = fh.tell()
                rb = _invoke_run_proc(
                    ctx, build_cmd, ctx.root, env, fh, to, mem_limit_mb=ctx.mem_limit_mb,
                    sample_sensors=True, allow_thermal_pause=True,
                )
                fh.flush()
                step.cpu_user += rb.user
                step.cpu_sys += rb.sys
                step.rss_mb = max(step.rss_mb, rb.rss_mb)
                _check_run_aborts(rb, ctx)
                if rb.timeout:
                    return "TIMEOUT", f"Build-Zeitlimit {ctx.prof['san_to']} min"
                if rb.mem_exceeded:
                    return "FAIL", f"Build-Speicherlimit {ctx.mem_limit_mb / 1024:.1f} GiB ueberschritten"
                if rb.rc != 0:
                    btxt = read_from(Path(step.log), pos)
                    return "FAIL", (first_errors(btxt) or f"Build rc={rb.rc}") + " " + diagnose(btxt, rb.rc)
            for idx_t, (label, targs) in enumerate(targets):
                if label in completed:
                    continue
                _check_mem_avail_before_step(ctx, step)
                if idx_t > 0 and ctx.fine_grained and not getattr(ctx.args, "no_cooldown", False):
                    thermal_cooldown(getattr(ctx.args, "cool_target_c", 82.0), 25.0)
                cmd = ["cargo", f"+{ctx.nightly}", "test", "-p", crate, "--locked", "--no-fail-fast",
                       "--target", ctx.host_triple(), "-Zbuild-std"] + feat + targs + (["--"] + t_threads if t_threads else [])
                fh.write(f"\n##### {label}: {' '.join(cmd)}\n")
                fh.flush()
                pos = fh.tell()
                r = _invoke_run_proc(
                    ctx, cmd, ctx.root, env, fh, to, mem_limit_mb=ctx.mem_limit_mb,
                    sample_sensors=True, allow_thermal_pause=True,
                )
                fh.flush()
                step.cpu_user += r.user
                step.cpu_sys += r.sys
                step.rss_mb = max(step.rss_mb, r.rss_mb)
                _check_run_aborts(r, ctx)
                chunk = read_from(Path(step.log), pos)
                hit = re.search(r"(ERROR: AddressSanitizer[^\n]*|WARNING: ThreadSanitizer[^\n]*|SUMMARY: (?:Address|Thread)Sanitizer[^\n]*)", chunk)
                _, bins, _ = parse_tests(chunk)
                n_ran = sum(b[1] for b in bins)
                if hit:
                    hits.append(f"{label}: {hit.group(1)[:180]}")
                    break
                if r.timeout:
                    timed_out = True
                    fail_msg = f"{label}: Zeitlimit {ctx.prof['san_to']} min"
                    break
                if r.mem_exceeded:
                    mem_hit = True
                    fail_msg = f"{label}: Speicherlimit {ctx.mem_limit_mb / 1024:.1f} GiB ueberschritten"
                    break
                if r.rc != 0:
                    fail_msg = f"{label}: " + (first_errors(chunk) or f"rc={r.rc}") + f" ({n_ran} ok) " + diagnose(chunk, r.rc)
                    break
                n_total += n_ran
                completed[label] = n_ran
                put_data(ctx.outdir, "san_progress", step.name, {"passed": completed})
                cb = getattr(ctx, "save_progress_cb", None)
                if cb:
                    try:
                        cb()
                    except Exception:
                        pass
        step.metrics.update(san_tests=n_total, san_targets_done=len(completed), san_targets_total=len(targets))
        if hits:
            return "FAIL", f"Sanitizer-Fund: {hits[0]}"
        if timed_out:
            return ("PARTIAL" if n_total else "TIMEOUT"), fail_msg
        if mem_hit or fail_msg:
            return "FAIL", fail_msg
        return ("INFO", "keine Tests") if n_total == 0 else ("PASS", f"{n_total} Tests ohne {san.capitalize()}Sanitizer-Fund ({len(targets)} Ziele)")
    return fn


def step_nightly_tooling(ctx: Ctx, step: Step):
    n = ctx.nightly
    with open(step.log, "w") as fh:
        check = run_proc(["cargo", f"+{n}", "miri", "--version"], ctx.root, ctx.env, fh, 60)
        if check.rc == 0:
            sys_chk = run_proc(["cargo", f"+{n}", "miri", "setup", "--print-sysroot"], ctx.root, ctx.env, fh, 120)
            if sys_chk.rc == 0:
                return "PASS", f"{n} mit miri + rust-src bereit (Sysroot vorhanden)"
            r1 = check
        else:
            r1 = run_proc(["rustup", "toolchain", "install", n, "--profile", "minimal", "-c", "miri", "-c", "rust-src"],
                          ctx.root, ctx.env, fh, 1800)
        r2 = run_proc(["cargo", f"+{n}", "miri", "setup"], ctx.root, ctx.env, fh, 1800) if r1.rc == 0 else r1
    ok = r1.rc == 0 and r2.rc == 0
    return ("PASS", f"{n} mit miri + rust-src bereit") if ok else \
        ("FAIL", f"nightly {n} rc={r1.rc}, miri setup rc={r2.rc} (Netz/rustup pruefen)")


def step_fuzz_tooling(ctx: Ctx, step: Step):
    n = ctx.nightly
    with open(step.log, "w") as fh:
        r_n = run_proc(["cargo", f"+{n}", "--version"], ctx.root, ctx.env, fh, 60)
        if shutil.which("cargo-fuzz", path=ctx.env.get("PATH")) and r_n.rc == 0:
            return "PASS", f"{n} + cargo-fuzz bereit"
        if r_n.rc != 0:
            r_n = run_proc(["rustup", "toolchain", "install", n, "--profile", "minimal"], ctx.root, ctx.env, fh, 1800)
        if r_n.rc == 0 and not shutil.which("cargo-fuzz", path=ctx.env.get("PATH")):
            r2 = run_proc(["cargo", f"+{n}", "install", "cargo-fuzz", "--locked"], ctx.root, ctx.env, fh, 3600)
        else:
            r2 = r_n
    ok = r_n.rc == 0 and r2.rc == 0
    return ("PASS", f"{n} + cargo-fuzz bereit") if ok else ("FAIL", f"nightly rc={r_n.rc}, cargo-fuzz rc={r2.rc}")


# ---------------------------------------------------------------------------------------------
# Check-Gruppe: Inventare, Werkzeuge, fsync-Syscall-Nachweis
# ---------------------------------------------------------------------------------------------

def step_unsafe_inventory(ctx: Ctx, step: Step):
    rows = {short(c): unsafe_count(p["dir"]) for c, p in sorted(ctx.pkgs.items())}
    audits = {short(c): audit_unsafe_crate(p["dir"], c) for c, p in sorted(ctx.pkgs.items())}
    put_data(ctx.outdir, "unsafe", "unsafe_inventar", rows)
    put_data(ctx.outdir, "unsafe_audit", "unsafe_audit", audits)
    step.metrics.update({f"unsafe_{k}": v for k, v in rows.items() if v})
    tot = {k: v for k, v in rows.items() if v}
    violations = [a["short"] for a in audits.values() if not a["is_allowed_island"] and a["prod_unsafe"] > 0]
    Path(step.log).write_text(json.dumps({"counts": rows, "audit": audits, "island_violations": violations}, indent=1))
    summary = ", ".join(f"{k}={v}" for k, v in sorted(tot.items(), key=lambda kv: -kv[1]))
    if violations:
        return "FAIL", f"UNSAFE-INSEL VERLETZT in {violations} (nur {sorted(UNSAFE_ISLANDS)} erlaubt): {summary}"
    return "PASS", f"{sum(tot.values())} unsafe in {len(tot)} Crates (nur Inseln; Miri/ASan-Status siehe Abdeckungsmatrix): {summary}"


def step_clippy_per_crate(ctx: Ctx, step: Step):
    """Lintet jedes ausgewaehlte Crate isoliert (--no-deps), mit Resume & Sofortsicherung."""
    crates = selected_crates(ctx)
    prog_file = ctx.outdir / "data" / "clippy_progress.json"
    prev_rows: dict[str, list] = {}
    if getattr(ctx.args, "resume", None) and prog_file.is_file():
        try:
            for r_row in json.loads(prog_file.read_text(encoding="utf-8")).get("rows") or []:
                if isinstance(r_row, list) and len(r_row) >= 5 and r_row[1] == "PASS":
                    prev_rows[str(r_row[0])] = r_row
        except (OSError, ValueError):
            prev_rows = {}
    bad_crates, ok_crates, clippy_rows = [], [], []
    log_mode = "a" if (prev_rows and Path(step.log).is_file()) else "w"
    with open(step.log, log_mode) as fh:
        for idx_c, c in enumerate(crates):
            sc = short(c)
            if sc in prev_rows:
                ok_crates.append(sc)
                clippy_rows.append(prev_rows[sc])
                ctx.clippy_rows = clippy_rows
                continue
            _check_mem_avail_before_step(ctx, step)
            if idx_c > 0 and ctx.fine_grained and not getattr(ctx.args, "no_cooldown", False):
                thermal_cooldown(getattr(ctx.args, "cool_target_c", 82.0), 20.0)
            feats = test_features(ctx.pkgs[c])
            cmd = (["cargo", "clippy", "-p", c, "--no-deps", "--all-targets", "--locked"]
                   + (["--features", ",".join(feats)] if feats else []) + ["--", "-D", "warnings"])
            fh.write(f"\n$ {' '.join(cmd)}\n")
            fh.flush()
            pos = fh.tell()
            r = _invoke_run_proc(
                ctx, cmd, ctx.root, dynamic_cargo_env(ctx), fh, 1800,
                sample_sensors=True, allow_thermal_pause=True,
            )
            fh.flush()
            step.cpu_user += r.user
            step.cpu_sys += r.sys
            step.rss_mb = max(step.rss_mb, r.rss_mb)
            _check_run_aborts(r, ctx)
            chunk = read_from(Path(step.log), pos)
            errs = len(re.findall(r"^error(?:\[\w+\])?:", chunk, re.M))
            st = "PASS" if r.rc == 0 else "FAIL"
            if r.rc == 0:
                ok_crates.append(sc)
            else:
                bad_crates.append(f"{sc}({errs or r.rc})")
            clippy_rows.append([sc, st, errs, round(r.wall, 1), first_errors(chunk) if r.rc != 0 else "ok"])
            ctx.clippy_rows = clippy_rows
            put_data(ctx.outdir, "clippy_progress", "clippy", {"rows": clippy_rows})
            write_csv_atomic(ctx.outdir / "clippy_by_crate.csv", ["crate", "status", "fehler", "sekunden", "detail"], clippy_rows, root=ctx.root)
            cb = getattr(ctx, "save_progress_cb", None)
            if cb:
                try:
                    cb()
                except Exception:
                    pass
    if bad_crates:
        return "FAIL", f"{len(ok_crates)}/{len(crates)} Crates gruen; rot: {', '.join(bad_crates[:10])}"
    return "PASS", f"alle {len(ok_crates)} Crates ohne Clippy-Fehler (--no-deps)"


ZERO_PANIC_LINTS = tuple(f"clippy::{n}" for n in (
    "unwrap_used", "expect_used", "panic", "indexing_slicing", "todo", "unimplemented", "unreachable",
    "await_holding_lock", "await_holding_refcell_ref", "string_slice"))


def step_zero_panic_per_crate(ctx: Ctx, step: Step):
    """Prueft Zero-Panic-Gate (SPEC R-1, -F verbietet #[allow]) je Crate isoliert, mit Resume & CSV."""
    crates = selected_crates(ctx)
    prog_file = ctx.outdir / "data" / "zero_panic_progress.json"
    prev_rows: dict[str, list] = {}
    if getattr(ctx.args, "resume", None) and prog_file.is_file():
        try:
            for r_row in json.loads(prog_file.read_text(encoding="utf-8")).get("rows") or []:
                if isinstance(r_row, list) and len(r_row) >= 5 and r_row[1] == "PASS":
                    prev_rows[str(r_row[0])] = r_row
        except (OSError, ValueError):
            prev_rows = {}
    bad_crates, ok_crates, zp_rows = [], [], []
    log_mode = "a" if (prev_rows and Path(step.log).is_file()) else "w"
    with open(step.log, log_mode) as fh:
        for idx_c, c in enumerate(crates):
            if not any("lib" in t["kind"] or "bin" in t["kind"] or "rlib" in t["kind"]
                       for t in ctx.pkgs[c]["targets"]):
                continue
            sc = short(c)
            if sc in prev_rows:
                ok_crates.append(sc)
                zp_rows.append(prev_rows[sc])
                continue
            _check_mem_avail_before_step(ctx, step)
            if idx_c > 0 and ctx.fine_grained and not getattr(ctx.args, "no_cooldown", False):
                thermal_cooldown(getattr(ctx.args, "cool_target_c", 82.0), 20.0)
            cmd = ["cargo", "clippy", "-p", c, "--lib", "--bins", "--locked", "-q", "--"]
            cmd += [a for lint in ZERO_PANIC_LINTS for a in ("-F", lint)]
            fh.write(f"\n$ {' '.join(cmd)}\n")
            fh.flush()
            pos = fh.tell()
            r = _invoke_run_proc(
                ctx, cmd, ctx.root, dynamic_cargo_env(ctx), fh, 1800,
                sample_sensors=True, allow_thermal_pause=True,
            )
            fh.flush()
            step.cpu_user += r.user
            step.cpu_sys += r.sys
            step.rss_mb = max(step.rss_mb, r.rss_mb)
            _check_run_aborts(r, ctx)
            chunk = read_from(Path(step.log), pos)
            errs = len(re.findall(r"^error(?:\[\w+\])?:", chunk, re.M))
            if r.rc == 0:
                ok_crates.append(sc)
                zp_rows.append([sc, "PASS", 0, round(r.wall, 1), "ok"])
            else:
                bad_crates.append(f"{sc}({first_errors(chunk) or r.rc})")
                zp_rows.append([sc, "FAIL", errs, round(r.wall, 1), first_errors(chunk) or f"rc={r.rc}"])
            put_data(ctx.outdir, "zero_panic_progress", "zero_panic", {"rows": zp_rows})
            write_csv_atomic(ctx.outdir / "zero_panic_by_crate.csv", ["crate", "status", "fehler", "sekunden", "detail"], zp_rows, root=ctx.root)
            cb = getattr(ctx, "save_progress_cb", None)
            if cb:
                try:
                    cb()
                except Exception:
                    pass
    if bad_crates:
        return "FAIL", f"{len(ok_crates)} Crates gruen; rot: {', '.join(bad_crates[:6])}"
    return "PASS", f"Zero-Panic-Gate fuer alle {len(ok_crates)} Crates gruen"


def step_panic_surface(ctx: Ctx, step: Step):
    rows = {short(c): panic_surface(p["dir"]) for c, p in sorted(ctx.pkgs.items())}
    put_data(ctx.outdir, "panic", "panic_flaeche", rows)
    Path(step.log).write_text(json.dumps(rows, indent=1))
    tot = {k: sum(v.values()) for k, v in rows.items() if sum(v.values())}
    step.metrics.update({f"panic_{k}": v for k, v in tot.items()})
    return "PASS", f"{sum(tot.values())} unwrap/expect/panic!/todo im Produktionscode (Slice-Indexierung: siehe clippy): " + \
        ", ".join(f"{k}={v}" for k, v in sorted(tot.items(), key=lambda kv: -kv[1])[:8])


def step_check_tooling(ctx: Ctx, step: Step):
    miss, log = [], []
    for sub, crate in (("deny", "cargo-deny"), ("audit", "cargo-audit")):
        rc, o, e = capture(["cargo", sub, "--version"], ctx.root, ctx.env, 60)
        log.append(f"{sub}: rc={rc}")
        if rc == 0:
            continue
        if ctx.args.no_install:
            miss.append(crate)
            continue
        rc2, o, e = capture(["cargo", "install", crate, "--locked"], ctx.root, ctx.env, 3600)
        log.append(f"install {crate}: rc={rc2} {e[-200:]}")
        if rc2 != 0:
            miss.append(crate)
    Path(step.log).write_text("\n".join(log))
    return ("FAIL", f"fehlt/nicht installierbar: {miss}") if miss else ("PASS", "cargo-deny, cargo-audit vorhanden")


# Abgeschlossene Aufrufe aus `strace -f -T`: vollstaendige Zeilen und "<... X resumed>"-Fortsetzungen.
FSYNC_TRACE_LINE = re.compile(
    r"^\s*(?:\[pid\s+\d+\]\s+|\d+\s+)?"
    r"(?:(?P<call>fsync|fdatasync|sync_file_range)\(|<\.\.\. (?P<resumed>fsync|fdatasync|sync_file_range) resumed)"
    r".*?\)\s+=\s+(?P<ret>-?\d+).*<(?P<secs>\d+\.\d+)>\s*$",
    re.M,
)


def parse_fsync_trace(text: str) -> dict:
    """Wertet Rohzeilen von `strace -T` aus. Zeiten sind Wanduhrzeit je Aufruf.

    calls: erfolgreiche Sync-Aufrufe; failed: Aufrufe mit negativem Rueckgabewert;
    latency_us: Dauer der erfolgreichen fsync/fdatasync-Aufrufe in Mikrosekunden
    (sync_file_range erzwingt keinen Geraete-Flush und zaehlt hier nicht).
    """
    calls, failed, latency_us = 0, 0, []
    for m in FSYNC_TRACE_LINE.finditer(text):
        if int(m["ret"]) < 0:
            failed += 1
            continue
        calls += 1
        if (m["call"] or m["resumed"]) != "sync_file_range":
            latency_us.append(float(m["secs"]) * 1e6)
    return dict(calls=calls, failed=failed, latency_us=latency_us)


def evaluate_fsync_trace(rc: Optional[int], trace: str, stderr: str, min_us: float) -> tuple:
    """(Status, Meldung, Metriken). Ausgewertet wird nur ein Lauf mit rc == 0."""
    parsed = parse_fsync_trace(trace)
    lat = sorted(parsed["latency_us"])
    median = lat[len(lat) // 2] if lat else 0.0
    metrics = dict(fsync_calls=parsed["calls"], fsync_fehlgeschlagen=parsed["failed"],
                   fsync_median_us=round(median, 1))
    if rc != 0:
        if "Operation not permitted" in stderr and not parsed["calls"]:
            return "SKIPPED", "LUECKE: strace nicht erlaubt (ptrace-Rechte): " + stderr[-120:], metrics
        return ("FAIL", f"Bench-Lauf unter strace abgebrochen (rc={rc}); fsync-Nachweis nicht ausgewertet: "
                        + stderr[-120:], metrics)
    if parsed["failed"]:
        return "FAIL", f"{parsed['failed']} Sync-Syscalls mit Fehler (siehe Log)", metrics
    if not parsed["calls"]:
        return ("FAIL", "KEIN fsync/fdatasync-Syscall im Always-Sync-Pfad: echter Durability-Defekt (P0), "
                        "nicht nur Medium", metrics)
    if not lat:
        return "UNGUELTIG", "nur sync_file_range beobachtet; keine Flush-Latenz messbar", metrics
    if median < min_us:
        return ("UNGUELTIG", f"{parsed['calls']} Sync-Syscalls, aber Median {median:.1f} us < {min_us:g} us: "
                             "Medium ohne wirksamen Flush (Durability-Zahlen sind Obergrenzen)", metrics)
    return ("PASS", f"{parsed['calls']} Sync-Syscalls, fsync/fdatasync-Median {median:.1f} us "
                    "(Wanduhrzeit, inklusive strace-Overhead)", metrics)


FSYNC_BENCH = "lsm_commit_probe_bench"
FSYNC_FILTER = "single_writer_1put_per_commit"


def make_fsync_check(crate: str, bench: str) -> Callable:
    """Plan 0.1: strace-Nachweis, dass pro Append wirklich fsync/fdatasync aufgerufen wird, plus Latenz je Aufruf."""
    def fn(ctx: Ctx, step: Step):
        if not shutil.which("strace"):
            return "SKIPPED", "LUECKE: strace fehlt (apt install strace); fsync-Syscall nicht nachgewiesen"
        exe = _resolve_bench_executable(ctx, crate, bench, [])
        if not exe:
            return "FAIL", f"Bench-Binary nicht gefunden ({crate}::{bench})"
        trace = ctx.outdir / "logs" / "strace_fsync.txt"
        trace.unlink(missing_ok=True)  # nie die Spur eines frueheren Laufs auswerten
        env = dict(ctx.env, LC_ALL="C")
        cmd = ["strace", "-f", "-T", "-o", str(trace), "-e", "trace=fsync,fdatasync,sync_file_range", exe, "--bench",
               FSYNC_FILTER, "--warm-up-time", "0.3", "--measurement-time", "1", "--sample-size", "10", "--noplot"]
        rc, o, e = capture(cmd, ctx.root, env, 600)
        txt = read(trace)
        Path(step.log).write_text(f"$ {' '.join(cmd)}\nrc={rc}\n{o[-2000:]}\n{e[-2000:]}\n\n{txt}")
        if rc == 0 and FSYNC_FILTER not in o + e:
            return "FAIL", f"HARNESS-DEFEKT: Filter '{FSYNC_FILTER}' trifft keinen Benchmark in {bench}"
        status, msg, metrics = evaluate_fsync_trace(rc, txt, e, ctx.args.fsync_min_us)
        step.metrics.update(metrics)
        return status, msg
    return fn


def step_harness_probe(ctx: Ctx, step: Step):
    rel = ctx.target_dir / "release"
    need = {"scale-100k": ["--docs", "--step", "--dim", "--seed", "--out"], "contextra-bench": ["--ann", "--de-mini"]}
    miss, fehlt, log = [], [], []
    for b, flags in need.items():
        rc, o, e = capture([str(rel / b), "--help"], ctx.root, ctx.env, 60)
        txt = o + e
        log.append(f"$ {b} --help (rc={rc})\n{txt[:3000]}")
        if rc == 127:  # capture liefert 127 bei OSError: Binary nicht vorhanden
            fehlt.append(b)
            continue
        lost = [f for f in flags if f not in txt]
        if lost:
            miss.append(f"{b}: Hilfe nennt {lost} nicht")
    Path(step.log).write_text("\n\n".join(log))
    if fehlt:
        return "FAIL", f"Binary fehlt (rc 127) unter {rel}: {', '.join(fehlt)}"
    return ("INFO", "CLI-Abgleich unsicher: " + "; ".join(miss)) if miss else ("PASS", "CLI-Flags laut --help vorhanden")


def make_manifest_defect(crate: str, name: str) -> Callable:
    def fn(ctx: Ctx, step: Step):
        return "FAIL", (f"HARNESS-DEFEKT: {crate}/benches/{name}.rs nutzt Criterion, aber Cargo.toml hat keinen "
                        f'`[[bench]] name = "{name}" harness = false`; ohne --no-fix-manifests wird das automatisch ergaenzt')
    return fn


# ---------------------------------------------------------------------------------------------
# Plan
# ---------------------------------------------------------------------------------------------

def build_plan(ctx: Ctx, groups: set) -> list:
    S: list = []
    S.append(Step("setup", "system_deps", py=step_system_deps, cargo=False))
    S.append(Step("setup", "rust_toolchain", py=step_rust, cargo=False, timeout=3600))
    S.append(Step("setup", "workspace_metadata", py=step_metadata, dep="rust_toolchain"))
    S.append(Step("setup", "cargo_fetch", py=step_fetch, dep="workspace_metadata"))
    S.append(Step("setup", "messumgebung", py=step_messumgebung, cargo=False))
    return S  # der restliche Plan entsteht nach dem Setup (expand_plan), weil er cargo metadata braucht


def bench_flags(ctx: Ctx, bud: dict) -> list:
    flags = list(ctx.prof["crit"])
    if bud.get("args") and not ctx.smoke and getattr(ctx, "profile_name", ctx.args.profil) not in ("laptop", "eco", "smoke"):
        flags = list(bud["args"])
    flags.append("--noplot")
    a = ctx.args
    if a.baseline:
        flags += ["--baseline", a.baseline]
    if a.save_baseline:
        flags += ["--save-baseline", a.save_baseline]
    if getattr(a, "filter", None):
        flags.append(a.filter)
    return flags


def expand_plan(ctx: Ctx, groups: set, apply: bool = True) -> list:
    """Wird nach den Setup-Schritten aufgerufen, wenn cargo metadata vorliegt. apply=False (--list): nichts aendern."""
    a, prof, O = ctx.args, ctx.prof, ctx.outdir
    crates = selected_crates(ctx)
    S: list = []
    budgets = load_budgets(ctx)
    repeat = a.repeat if a.repeat is not None else prof["repeat"]
    rel = ctx.target_dir / "release"
    patch_needed: dict = defaultdict(list)

    # ---- Bench-Ziele: einzeln bauen, dann messen (Zeitbudget je Ziel, Kind-Erkennung, Manifest-Defekt) ----
    bench_filter = {x.strip() for x in a.bench.split(",") if x.strip()} if getattr(a, "bench", None) else None
    for c in crates:
        for t in ctx.pkgs[c]["targets"]:
            if "bench" not in t["kind"]:
                continue
            if bench_filter and t["name"] not in bench_filter:
                continue
            feat = ["--features", ",".join(t["req"])] if t["req"] else []
            base = ["cargo", "bench", "-p", c, "--bench", t["name"], "--locked"] + feat
            bname = f"build__{short(c)}__{t['name']}"
            nm = f"bench__{short(c)}__{t['name']}"
            kind, needs_patch = classify_bench(ctx.pkgs[c]["dir"], t)
            S.append(Step("build", bname, base + ["--no-run"], timeout=7200, dep="cargo_fetch", crate=short(c),
                          note="requires " + ",".join(t["req"]) if t["req"] else ""))
            if needs_patch and a.no_fix_manifests:
                S.append(Step("bench", nm, py=make_manifest_defect(c, t["name"]), dep=bname, cargo=False, crate=short(c)))
                continue
            if needs_patch:
                patch_needed[c].append(t["name"])
            bud = budgets.get(t["name"], budgets["_default"])
            to = int(bud.get("timeout_min", budgets["_default"]["timeout_min"]) * 60)
            if ctx.smoke:
                to = min(to, prof["bench_to"])
            crit = kind == "criterion"
            flags = bench_flags(ctx, bud) if crit else []
            cmd = base + (["--"] + flags if crit else [])
            mem = bud["mem_limit_gib"] * 1024 if bud.get("mem_limit_gib") else None
            adaptive = crit and prof["adaptive"] and not a.no_adaptive_repeat and 2 <= repeat < 5
            if crit and ctx.fine_grained:
                S.append(Step("bench", nm, cmd, py=make_fine_bench(c, t["name"], base, flags, to, repeat, adaptive, mem, req_features=t["req"]),
                              timeout=to, dep=bname, post=post_bench, repeat=repeat, crit_base=O / "criterion" / nm,
                              crate=short(c), mem_mb=mem, adaptive=adaptive, criterion=True,
                              note=f"Criterion feingranular, Budget {to // 60} min/Gruppe" + (", Patch harness=false" if needs_patch else "")))
            elif not crit:
                S.append(Step("bench", nm, cmd, py=make_custom_bench(c, t["name"], base, t["req"], to, mem),
                              timeout=to, dep=bname, post=post_recall, repeat=1, crate=short(c), mem_mb=mem,
                              criterion=False,
                              note={"custom": "eigenes main: Binary direkt mit Guards + Metrik-Extraktion",
                                    "libtest": "libtest-Harness: Binary direkt mit Guards"}[kind]))
            else:
                S.append(Step("bench", nm, cmd, timeout=to, dep=bname, post=post_bench,
                              repeat=repeat, crit_base=O / "criterion" / nm, crate=short(c), mem_mb=mem,
                              adaptive=adaptive, criterion=True,
                              note=f"Criterion, Budget {to // 60} min/Lauf" + (", Patch harness=false" if needs_patch else "")))
    if patch_needed and apply:
        apply_manifest_patches(ctx, patch_needed)

    # ---- check: Inventare, Werkzeuge, fsync-Syscall ----
    scope = [x for c in crates for x in ("-p", c)] if a.only else ["--workspace"]
    S.append(Step("check", "unsafe_inventar", py=step_unsafe_inventory, cargo=False))
    S.append(Step("check", "panic_flaeche", py=step_panic_surface, cargo=False))
    S.append(Step("check", "fmt", ["cargo", "fmt", "--all", "--", "--check"], timeout=900, dep="cargo_fetch"))
    S.append(Step("check", "clippy", py=step_clippy_per_crate, timeout=5400, dep="cargo_fetch"))
    S.append(Step("check", "check_tooling", py=step_check_tooling, dep="cargo_fetch", cargo=False, timeout=7200))
    S.append(Step("check", "deny", ["cargo", "deny", "check"], timeout=1800, dep="check_tooling"))
    S.append(Step("check", "audit", ["cargo", "audit"], timeout=1800, dep="check_tooling"))
    # CLAUDE.md-Gates, die vorher fehlten: Zero-Panic (SPEC R-1, -F verbietet #[allow]), Arch-Gate, Abnahme.
    S.append(Step("check", "zero_panic_clippy", py=step_zero_panic_per_crate,
                  timeout=5400, dep="cargo_fetch",
                  note="Zero-Panic-Gate Produktionscode je Crate (SPEC R-1, D-85)"))
    S.append(Step("check", "arch_gate", ["cargo", "test", "-p", "contextra-arch-tests", "--locked"],
                  post=post_min_tests, timeout=3600, dep="cargo_fetch", note="Ring-, Unsafe- und Kanten-Gate (tests/arch)"))
    # Repo-Gates (Python/Shell), jeweils Selbsttest zuerst; Reihenfolge wie in CLAUDE.md.
    repo_gates = [
        ("erasure_gates", "python3 tools/checks/erasure_gates.py --self-test && python3 tools/checks/erasure_gates.py"),
        ("no_global_faults", "python3 tools/checks/check_no_global_faults.py --self-test && python3 tools/checks/check_no_global_faults.py"),
        ("bench_inventory", "python3 tools/checks/bench_inventory_gate.py --self-test"),
        ("toml_syntax", "python3 tools/checks/check_toml_syntax.py"),
        ("docs_consistency", "python3 tools/checks/docs_consistency.py --self-test && python3 tools/checks/docs_consistency.py"),
        ("workspace_map", "python3 tools/extract/generate_workspace_map.py --check"),
        ("git_hygiene", "tools/checks/check_git_hygiene.sh --self-test && tools/checks/check_git_hygiene.sh"),
        ("release_ohne_fault", "tools/checks/check_release_without_fault_code.sh"),
    ]
    for gname, gcmd in repo_gates:
        S.append(Step("check", f"gate_{gname}", ["bash", "-c", gcmd], cargo=False, timeout=1800,
                      note="Repo-Gate aus CLAUDE.md"))
    if "contextra-store" in crates:
        S.append(Step("check", "store_fault_injection",
                      ["cargo", "test", "-p", "contextra-store", "--features", "fault-injection", "--test", "fault",
                       "--locked"], timeout=3600, dep="cargo_fetch", crate="store", post=post_min_tests,
                      note="Fault-Injection-Test des Stores"))
    if "contextra-store" in crates:
        S.append(Step("check", "fsync_syscall_check", py=make_fsync_check("contextra-store", FSYNC_BENCH),
                      dep=f"build__store__{FSYNC_BENCH}", cargo=False, crate="store", timeout=3600 + 900))

    # ---- harness: CLI-Probe, synthetisch, ANN, scale-Leiter unter Speicherlimit ----
    if "contextra-bench" in crates or not a.only:
        hroot = O / "harness"
        S.append(Step("harness", "harness_build", ["cargo", "build", "--release", "-p", "contextra-bench", "--bins",
                                                   "--features", "external-benchmarks", "--locked"],
                      timeout=7200, dep="cargo_fetch", post=post_build_size, crate="bench"))
        S.append(Step("harness", "harness_cli_probe", py=step_harness_probe, dep="harness_build", cargo=False))
        S.append(Step("harness", "harness_synthetisch", [str(rel / "contextra-bench")], cwd=hroot / "work_syn",
                      timeout=3600, dep="harness_cli_probe", cargo=False, post=post_synthetic, crate="bench",
                      note="Szenario A/B; validiert Fixture/n/Reranking (schreibt benchmarks/results im Arbeitsverzeichnis)"))
        S.append(Step("harness", "harness_bm25_de_mini",
                      [str(rel / "contextra-bench"), "--de-mini", str(ctx.root / "benchmarks" / "data" / "de_mini")],
                      cwd=hroot / "work_de_mini", timeout=1800, dep="harness_cli_probe", cargo=False, post=post_de_mini,
                      crate="bench", note="BM25 auf de_mini; kein Hybrid-Vergleich"))
        S.append(Step("harness", "harness_ann_synthetisch", [str(rel / "contextra-bench"), "--ann"],
                      cwd=hroot / "work_ann", timeout=1800, dep="harness_cli_probe", cargo=False, post=post_ann,
                      crate="bench", note="Zufallsvektoren (Diagnose): Recall@10 und QPS je ef_search"))
        hb = budgets.get("harness_scale", {})
        for docs, stp, dim in prof["ladder"]:
            nm = f"harness_scale__{docs}" + ("" if dim == 128 else f"x{dim}")
            sj = hroot / f"{nm.removeprefix('harness_')}.json"
            mem = hb["mem_limit_gib"] * 1024 if hb.get("mem_limit_gib") else None
            if mem and ctx.mem_limit_mb:
                mem = min(mem, ctx.mem_limit_mb)
            S.append(Step("harness", nm, [str(rel / "scale-100k"), "--docs", str(docs), "--step", str(stp), "--dim", str(dim),
                                          "--seed", "42", "--out", str(sj)], cwd=hroot / f"work_{nm.removeprefix('harness_')}",
                          timeout=max(int(hb.get("timeout_min", 120)) * 60, docs // 100_000 * 7200),
                          env={"_SCALE_OUT": str(sj)}, dep="harness_cli_probe", cargo=False, post=post_scale, crate="bench",
                          mem_mb=mem, note=f"Einfuegerate, Such-Perzentile und RSS bis {docs} Dok., dim {dim}, Speicherlimit"))
        # R1-Referenzmessung (r1-measure): Kopie je Messung, Fail-fast, --stufen und --mit-wal-rest
        r1_docs = 1_000 if ctx.smoke else (10_000 if getattr(ctx, "profile_name", "") in ("laptop", "eco") else 100_000)
        r1_queries = 100 if ctx.smoke else (500 if getattr(ctx, "profile_name", "") in ("laptop", "eco") else 1000)
        r1_stufen = [] if ctx.smoke else ["--stufen"]
        r1_clean_json = hroot / "r1_measure.json"
        S.append(Step("harness", "harness_r1_measure",
                      [str(rel / "r1-measure"), "--phase", "all", "--docs", str(r1_docs), "--queries", str(r1_queries),
                       "--data-dir", str(hroot / "work_r1_clean"), "--out", str(r1_clean_json)] + r1_stufen,
                      cwd=ctx.root, timeout=7200, dep="harness_cli_probe", cargo=False, post=post_r1_measure,
                      env={"_R1_OUT": str(r1_clean_json)}, crate="bench",
                      note=f"r1-measure (sauberes Schliessen, docs={r1_docs})"))
        r1_wal_json = hroot / "r1_measure_wal_rest.json"
        S.append(Step("harness", "harness_r1_measure_wal_rest",
                      [str(rel / "r1-measure"), "--phase", "all", "--docs", str(r1_docs), "--queries", str(r1_queries),
                       "--mit-wal-rest", "--data-dir", str(hroot / "work_r1_wal"), "--out", str(r1_wal_json)] + r1_stufen,
                      cwd=ctx.root, timeout=7200, dep="harness_cli_probe", cargo=False, post=post_r1_measure,
                      env={"_R1_OUT": str(r1_wal_json), "_R1_EXPECT_WAL_REST": "1"}, crate="bench",
                      note=f"r1-measure (--mit-wal-rest, docs={r1_docs})"))
    else:
        _nur_mit_only(S, "harness", ["harness_build", "harness_cli_probe", "harness_synthetisch",
                                     "harness_bm25_de_mini", "harness_ann_synthetisch"]
                      + [f"harness_scale__{docs}" + ("" if dim == 128 else f"x{dim}") for docs, _stp, dim in prof["ladder"]]
                      + ["harness_r1_measure", "harness_r1_measure_wal_rest"],
                      "--only ohne contextra-bench: Harness-Schritt nicht gemessen", crate="bench")
    if "storebench" in crates or not a.only:
        hroot = O / "harness"
        sb_count = 1_000 if ctx.smoke else (10_000 if getattr(ctx, "profile_name", "") in ("laptop", "eco") else 50_000)
        sb_rep = 1 if ctx.smoke else 5  # storebench wertet erst ab 5 Wiederholungen aus
        sb_write = 200 if ctx.smoke else (500 if getattr(ctx, "profile_name", "") in ("laptop", "eco") else 2000)
        sb_crash = 10 if ctx.smoke else (50 if getattr(ctx, "profile_name", "") in ("laptop", "eco") else 100)
        sb_crash_acks = 10 if ctx.smoke else (200 if getattr(ctx, "profile_name", "") in ("laptop", "eco") else 100)
        sb_stages = [] if ctx.smoke else ["--stages"]
        sb_json = hroot / "storebench.json"
        sb_md = hroot / "storebench_ENTSCHEIDUNG.md"
        S.append(Step("harness", "storebench_build", ["cargo", "build", "--release", "--locked", "-p", "storebench"],
                      timeout=7200, dep="cargo_fetch", crate="storebench"))
        S.append(Step("harness", "harness_storebench",
                      [str(rel / "storebench"), "all", "--count", str(sb_count), "--repeats", str(sb_rep),
                       "--settle-secs", "0", "--write-docs", str(sb_write), "--crash-cycles", str(sb_crash),
                       "--crash-acks", str(sb_crash_acks),
                       "--out", str(sb_json), "--entscheidung", str(sb_md)] + sb_stages,
                      cwd=ctx.root, timeout=7200, dep="storebench_build", cargo=False, post=post_storebench,
                      env={"_STOREBENCH_OUT": str(sb_json)}, crate="storebench",
                      note=f"storebench (SQLite-Vergleich, search_under_load, count={sb_count})"))
    else:
        _nur_mit_only(S, "harness", ["storebench_build", "harness_storebench"],
                      "--only ohne storebench: Storebench-Schritt nicht gemessen", crate="storebench")

    # ---- stress: Kern-Crates zuerst (feingranular oder monolithisch) ----
    def prio(c: str) -> tuple:
        s = short(c)
        return (STRESS_PRIORITY.index(s) if s in STRESS_PRIORITY else len(STRESS_PRIORITY), s)
    runner_pref = getattr(a, "stress_runner", "auto")
    has_nextest = shutil.which("cargo-nextest", path=ctx.env.get("PATH")) is not None
    use_nextest = (runner_pref == "nextest") or (runner_pref == "auto" and has_nextest)
    for c in sorted(crates, key=prio):
        if any(("test" in t["kind"] or "lib" in t["kind"] or "bin" in t["kind"]) for t in ctx.pkgs[c]["targets"]):
            if ctx.fine_grained:
                sc = short(c)
                b_step = f"stress_build__{sc}"
                S.append(Step("stress", b_step, py=make_stress_build(c), dep="cargo_fetch", timeout=10**6,
                              crate=sc, note="Test-Build (--no-run, feingranular)"))
                runs = prof["stress_runs"]
                if sc in CORE_STRESS and not ctx.smoke:
                    runs = max(runs, a.core_stress_runs or prof["core_stress_runs"])
                if a.stress_runs:
                    runs = a.stress_runs
                modes = [("par", []), ("t1", ["--test-threads=1"]), ("t2n", [f"--test-threads={2 * ctx.ncpu}"])]
                variants = [(f"{modes[i % 3][0]}#{i + 1}", modes[i % 3][1]) for i in range(runs)]
                if prof["ignored"] or a.include_ignored:
                    variants.append(("ign", ["--include-ignored", "--test-threads=1"]))
                for label, margs in variants:
                    safe_lbl = label.replace("#", "_")
                    S.append(Step("stress", f"stress__{sc}__{safe_lbl}", py=make_stress_run(c, label, margs),
                                  dep=b_step, timeout=10**6, crate=sc,
                                  note=f"Stress-Einzellauf {label}, Release"))
                if use_nextest and any("lib" in t["kind"] or "rlib" in t["kind"] for t in ctx.pkgs[c]["targets"]):
                    S.append(Step("stress", f"stress_doc__{sc}", py=make_stress_doc(c), dep=b_step,
                                  timeout=10**6, crate=sc, note="Doctests Release"))
            else:
                S.append(Step("stress", f"stress__{short(c)}", py=make_stress(c), dep="cargo_fetch", timeout=10**6,
                              crate=short(c), note="par/threads=1/2xCPU + --include-ignored, Release"))

    # ---- deep: Loom, Miri, Sanitizer, Fuzz ----
    unsafe_crates = [c for c in crates if unsafe_count(ctx.pkgs[c]["dir"]) > 0]
    for c in crates:
        d = ctx.pkgs[c]["dir"]
        if short(c) in LOOM_CRITICAL or re.search(r"\bloom\b", read(d / "Cargo.toml")):
            S.append(Step("deep", f"loom__{short(c)}", py=make_loom(c), dep="cargo_fetch", timeout=10**6, crate=short(c)))
    miri_crates = [c for c in crates if c in unsafe_crates or short(c) in MIRI_EXTRA_CRATES]
    asan_crates = [c for c in crates if c in unsafe_crates or short(c) in ASAN_EXTRA_CRATES]
    if miri_crates or asan_crates or any(short(c) in TSAN_CRATES for c in crates):
        S.append(Step("deep", "nightly_tooling", py=step_nightly_tooling, dep="cargo_fetch", cargo=False, timeout=10**6))
    for c in miri_crates:
        if any("lib" in t["kind"] or "rlib" in t["kind"] for t in ctx.pkgs[c]["targets"]):
            for mode in ("sb", "tb"):
                S.append(Step("deep", f"miri__{short(c)}__{mode}", py=make_miri(c, mode), dep="nightly_tooling",
                              timeout=10**6, crate=short(c)))
        for t in ctx.pkgs[c]["targets"]:
            if "test" in t["kind"] and re.search(r"concurrent|thread|race", t["name"]):
                S.append(Step("deep", f"miri__{short(c)}__seeds__{t['name']}", py=make_miri(c, "seeds", t["name"]),
                              dep="nightly_tooling", timeout=10**6, crate=short(c)))
    for c in asan_crates:
        S.append(Step("deep", f"san__asan__{short(c)}", py=make_san(c, "asan"), dep="nightly_tooling", timeout=10**6,
                      crate=short(c)))
    for c in crates:
        if short(c) in TSAN_CRATES:
            S.append(Step("deep", f"san__tsan__{short(c)}", py=make_san(c, "tsan"), dep="nightly_tooling", timeout=10**6,
                          crate=short(c)))
    fuzz_targets = []
    for c in crates:
        ft = ctx.pkgs[c]["dir"] / "fuzz" / "fuzz_targets"
        if ft.is_dir():
            fuzz_targets += [(c, p.stem) for p in sorted(ft.glob("*.rs"))]
    if fuzz_targets:
        S.append(Step("deep", "fuzz_tooling", py=step_fuzz_tooling, dep="cargo_fetch", cargo=False, timeout=10**6))
        secs = a.fuzz_sekunden or prof["fuzz"]
        fuzz_rss = int(prof.get("fuzz_rss_limit_mb") or 0)
        fuzz_extra = [f"-rss_limit_mb={fuzz_rss}"] if fuzz_rss > 0 else []
        for c, tgt in fuzz_targets:
            S.append(Step("deep", f"fuzz__{short(c)}__{tgt}",
                          ["cargo", f"+{ctx.nightly}", "fuzz", "run", tgt, "--", f"-max_total_time={secs}"] + fuzz_extra,
                          cwd=ctx.pkgs[c]["dir"], timeout=secs + 1800, post=post_fuzz, dep="fuzz_tooling", crate=short(c)))
    # CI-Loom-Läufe exakt wie in CLAUDE.md (eigene cfg-Namen; --cfg loom allein kippt tokio, E0432).
    # Loom: nur echte Produkt-Loom-Ziele (Attrappe loom_erasure entfernt, B-902)
    if "contextra-store" in crates:
        S.append(Step("deep", "loom_gate", ["bash", "-c", 'RUSTFLAGS="--cfg contextra_loom" cargo test -p contextra-store '
                      '--locked --release --test loom_gate'], cargo=False, post=post_min_tests, timeout=7200, crate="store",
                      note="Loom-Gate loom_gate (store)"))
        if not ctx.smoke:
            for p6_var in ("p6_full_single_op", "p6_full_batch", "p6_full_segment_rollover",
                           "p6_full_group_commit", "p6_full_aead"):
                S.append(Step("deep", f"power_loss__{p6_var}",
                              ["cargo", "test", "--release", "-p", "contextra-store", "--locked",
                               "--test", "core", "--", "--ignored", p6_var],
                              timeout=3600, dep="cargo_fetch", crate="store", post=post_min_tests,
                              note=f"Stromausfall-Gate D-183 ({p6_var})"))
    # Produkt-Abnahme E2E-0…E2E-3 gegen das Release-Binary ohne Testfeatures (SPEC R-11).
    if "contextra-e2e" in crates or "contextra-cli" in crates or not a.only:
        S.append(Step("deep", "e2e_release_build", ["cargo", "build", "--release", "--locked", "-p", "contextra-cli"],
                      timeout=7200, dep="cargo_fetch", crate="cli", note="Release-Binary für E2E"))
        S.append(Step("deep", "e2e_acceptance", ["cargo", "test", "-p", "contextra-e2e", "--features", "acceptance",
                                                "--locked"], timeout=3600, dep="e2e_release_build", crate="e2e", post=post_min_tests,
                      note="E2E-0 bis E2E-3 (tests/e2e/README.md)"))
    for s in S:  # r1-measure schreibt ins Evidenzverzeichnis, storebench fest nach target/storebench-tmp
        if s.name.startswith("harness_r1_measure"):
            s.medium = O / "harness"
        elif s.name == "harness_storebench":
            s.medium = ctx.root / "target" / "storebench-tmp"
    by_step = {s.name: s for s in S}
    keep_names = {s.name for s in S if s.group in groups}
    # Benoetigte Build-Abhaengigkeiten (z. B. build__* fuer --gruppen bench oder fsync_syscall_check) behalten
    changed = True
    while changed:
        changed = False
        for nm in list(keep_names):
            st = by_step.get(nm)
            if st and st.dep and st.dep in by_step and st.dep not in keep_names:
                if by_step[st.dep].group == "build":
                    keep_names.add(st.dep)
                    changed = True
    S = [s for s in S if s.name in keep_names]
    S.sort(key=lambda s: GROUPS.index(s.group))  # stabil: Reihenfolge innerhalb der Gruppe bleibt (Abhaengigkeiten)
    return S


# ---------------------------------------------------------------------------------------------
# Ausfuehrung
# ---------------------------------------------------------------------------------------------

def is_measurement(step: Step) -> bool:
    """Misst der Schritt etwas? Builds und CLI-Proben haengen nicht an der Messumgebung."""
    return step.group == "bench" or (step.group == "harness" and step.name.startswith(MEASURING_HARNESS))


def medium_error(step: Step, ctx: Ctx) -> str:
    """Prueft das Medium, auf das der Schritt wirklich schreibt; leer = fsync wirkt (oder Schritt schreibt nicht)."""
    if not is_measurement(step) or step.crate not in DURABILITY_CRATES or step.name.startswith(NO_DISK_HARNESS):
        return ""
    medium = getattr(step, "medium", None)
    if medium is None or Path(medium) == ctx.data_dir:
        return "" if ctx.durability_valid else "fsync im Messverzeichnis wirkungslos (Zahlen sind nur Obergrenzen)"
    key = str(medium)
    if key not in ctx.media:
        try:
            ok, why = fsync_is_effective(fsync_probe(Path(medium), 50), ctx.args.fsync_min_us)
        except OSError as e:
            ok, why = False, f"fsync-Probe fehlgeschlagen: {e}"
        ctx.media[key] = "" if ok else f"fsync auf {medium} wirkungslos ({why})"
    return ctx.media[key]


def ensure_disk(ctx: Ctx) -> bool:
    if free_gb(ctx.root) >= ctx.args.min_free_gb:
        return True
    prune_subs = ("loom", "miri", "asan", "tsan")
    if getattr(ctx.args, "allow_target_prune", False):
        prune_subs = ("debug",) + prune_subs
    for sub in prune_subs:
        shutil.rmtree(ctx.target_dir / sub, ignore_errors=True)
    return free_gb(ctx.root) >= ctx.args.min_free_gb


def mem_for(step: Step, ctx: Ctx) -> float:
    if step.mem_mb is not None:
        return step.mem_mb
    if step.group in ("stress", "bench", "harness", "deep") and not step.name.startswith(("build__", "harness_build")):
        return ctx.mem_limit_mb
    return 0.0


def apply_validity(step: Step, ctx: Ctx) -> None:
    """Messung lief, traegt aber die Aussage nicht: Status UNGUELTIG (Plan C5)."""
    reasons = [step.validity] if step.validity else []
    if is_measurement(step) and not ctx.smoke:
        if ctx.env_invalid:
            reasons.append("Messumgebung: " + "; ".join(ctx.env_invalid))
        reasons.append(medium_error(step, ctx))
    step.validity = "; ".join(r for r in reasons if r)
    if not step.validity:
        return
    if step.status in ("PASS", "INFO"):
        step.status = "UNGUELTIG"
    step.detail = (step.detail + " | UNGUELTIG: " + step.validity).strip()


def apply_quality(step: Step, reasons: list) -> None:
    """INVALID-Telemetrie macht den Schritt zu FAIL (TASKS.md:111); DEGRADED bleibt sichtbar."""
    if step.quality == "INVALID" and step.status not in ("FAIL", "TIMEOUT", "SKIPPED", "ABGEBROCHEN"):
        step.status = "FAIL"
        step.detail = f"{step.detail} | INVALID: {'; '.join(reasons)}".strip(" |")


def _record_step_telemetry(ctx: Ctx, step: Step, tel: dict, *, apply_bench_quality: bool) -> None:
    step.telemetry = tel
    if apply_bench_quality:
        qual, q_reasons, q_notes = grade_quality(
            tel,
            is_durability=step.crate in DURABILITY_CRATES,
            durability_valid=not medium_error(step, ctx),
        )
        step.quality = qual
        step.quality_reasons = list(q_reasons)
        if not ctx.smoke:
            apply_quality(step, q_reasons)
        reasons_str = "; ".join(q_reasons + q_notes)
    else:
        qual = step.quality or "N/A"
        reasons_str = ""
    if not hasattr(ctx, "telemetry_rows"):
        ctx.telemetry_rows = []
    ctx.telemetry_rows.append([
        step.name, step.status, qual,
        tel.get("temp_before_c"), tel.get("temp_peak_c"), tel.get("temp_after_c"),
        tel.get("swap_io_pages"), tel.get("major_faults"), tel.get("governor"),
        step.rss_mb, tel.get("mem_avail_min_mb"), tel.get("swap_used_after_mb"),
        tel.get("psi_mem_some_avg10"), tel.get("psi_mem_full_avg10"),
        reasons_str,
    ])


def _check_mem_avail_before_step(ctx: Ctx, step: Step) -> None:
    min_mb = float(getattr(ctx, "min_mem_avail_mb", 0.0) or 0.0)
    if min_mb <= 0:
        return
    avail = read_meminfo().get("mem_available_mb")
    if avail is not None and 0 < avail < min_mb:
        step.status = "ABGEBROCHEN"
        step.detail = f"Speicherschutz: MemAvailable {avail:.0f} MiB < {min_mb:.0f} MiB"
        Path(step.log).write_text(step.detail + "\n")
        raise _LowMemoryAbort(avail, min_mb)


MEASUREMENT_DATA = ("bench", "recall", "scale", "retrieval", "custom_bench")


def purge_step_outputs(step: Step, ctx: Ctx) -> None:
    """Entfernt Ausgaben eines frueheren Versuchs, damit sie nie als Ergebnis dieses Laufs zaehlen."""
    safe = re.sub(r"[^A-Za-z0-9_.-]", "_", step.name)
    data = ctx.outdir / "data"
    progress = data / f"fine_bench_progress__{safe}.json"
    if (getattr(ctx.args, "resume", None) or step.retrying) and progress.is_file():
        return  # feingranulare Fortsetzung: erledigte Einheiten behalten ihre Daten
    stale = [data / f"{kind}__{safe}.json" for kind in MEASUREMENT_DATA] + [progress]
    stale += [Path(v) for k, v in step.env.items() if k in ("_SCALE_OUT", "_R1_OUT", "_STOREBENCH_OUT") and v]
    for f in stale:
        f.unlink(missing_ok=True)
    dirs = [Path(step.crit_base)] if step.crit_base else []
    if step.cwd and Path(ctx.outdir) in Path(step.cwd).parents:
        dirs.append(Path(step.cwd) / "benchmarks" / "results")
    for d in dirs:
        shutil.rmtree(d, ignore_errors=True)


def run_step(step: Step, idx: int, ctx: Ctx, by_name: dict) -> None:
    safe = re.sub(r"[^A-Za-z0-9_.-]", "_", step.name)
    step.log = str(ctx.outdir / "logs" / f"{idx:03d}_{safe}.log")
    purge_step_outputs(step, ctx)
    skip = None
    if step.dep:
        d = by_name.get(step.dep)
        if d is not None and d.status not in ("PASS", "INFO"):
            skip = f"Voraussetzung `{step.dep}` ist {d.status}" + (f" ({d.detail[:100]})" if d.detail else "")
    if not skip and step.skip_grund:
        skip = step.skip_grund
    if step.cargo and ctx.cargo_ok is False:
        skip = "Toolchain nicht verfuegbar"
    if not skip and step.group in ("bench", "harness") and ctx.gate_blocked:
        skip = "Messumgebung ungueltig (siehe Schritt `messumgebung`); --tune, Host beruhigen oder --allow-dirty-env"
    if not skip and ctx.deadline and time.time() > ctx.deadline:
        step.status, step.detail = "ABGEBROCHEN", f"Zeitbudget --max-minuten {ctx.args.max_minuten} erreicht, nicht ausgefuehrt"
        Path(step.log).write_text(step.detail + "\n")
        return
    if not skip and step.cargo and not ensure_disk(ctx):
        skip = f"weniger als {ctx.args.min_free_gb} GiB frei ({free_gb(ctx.root):.1f}); Platz schaffen oder --target-dir waehlen"
    if skip:
        step.status, step.detail = "SKIPPED", skip
        Path(step.log).write_text(f"SKIPPED: {skip}\n")
        return
    step.t0 = time.time()
    _check_mem_avail_before_step(ctx, step)
    heavy_cooldown = step.group in ("bench", "harness") or (
        getattr(ctx, "fine_grained", False) and step.group in ("build", "check", "stress", "deep") and step.cargo
    )
    if heavy_cooldown and not ctx.smoke and not getattr(ctx.args, "no_cooldown", False):
        cool_c = getattr(ctx.args, "cool_target_c", 82.0)
        cool_w = getattr(ctx.args, "cool_wait_sec", 90.0) if step.group in ("bench", "harness") else min(30.0, getattr(ctx.args, "cool_wait_sec", 90.0))
        thermal_cooldown(cool_c, cool_w)
    if is_measurement(step) and not ctx.smoke:  # nach Builds/Stress erst beruhigen lassen
        quiet, lpc = wait_quiet(ctx, ctx.args.quiet_wait_min)
        step.metrics.update(last_je_cpu_vor=round(lpc, 2), swap_mb_vor=round(swap_used_mb()))
        if not quiet:
            step.validity = f"Last {lpc:.2f} je CPU vor dem Schritt"
    t0 = time.time()
    tw = TelemetryWindow()
    tw.start()
    if step.py:
        try:
            status, detail = step.py(ctx, step)
        except RUN_ABORTS as ab:
            tel = tw.finish(temp_peak_c=step.metrics.get("temp_peak_c"))
            step.seconds = round(time.time() - t0, 1)
            step.status = "PARTIAL" if step.acc else "ABGEBROCHEN"
            step.detail = f"Abbruch: {ab}. {step.detail}".strip()
            if step.log and not Path(step.log).exists():
                Path(step.log).write_text(step.detail + "\n")
            is_bh = is_measurement(step)
            _record_step_telemetry(ctx, step, tel, apply_bench_quality=is_bh and bool(step.acc))
            raise
        except Exception as e:  # Schritt selbst defekt: sichtbar machen
            status, detail = "FAIL", f"Schritt abgestuerzt: {type(e).__name__}: {e}"
            Path(step.log).write_text(traceback.format_exc())
        if not Path(step.log).exists():
            Path(step.log).write_text(detail + "\n")
        step.status, step.detail = (("INFO" if step.info and status == "PASS" else status), detail)
        step.seconds = round(time.time() - t0, 1)
        step.cpu_user, step.cpu_sys, step.rss_mb = round(step.cpu_user, 1), round(step.cpu_sys, 1), round(step.rss_mb, 1)
        is_bh = is_measurement(step)
        if is_bh:
            apply_validity(step, ctx)
        tel = tw.finish(temp_peak_c=step.metrics.get("temp_peak_c"))
        _record_step_telemetry(ctx, step, tel, apply_bench_quality=is_bh)
        return
    env = dynamic_cargo_env(ctx) if step.cargo else dict(ctx.env)
    env.update({k: v for k, v in step.env.items() if not k.startswith("_")})
    cwd = step.cwd or ctx.root
    cwd.mkdir(parents=True, exist_ok=True)
    timeout = int(step.timeout * ctx.args.timeout_faktor)
    mem = mem_for(step, ctx)
    u = s = rss = 0.0
    timed_out = mem_hit = low_mem_hit = thermal_hit = swap_hit = False
    low_mem_avail = 0.0
    thermal_temp = 0.0
    rc = 0
    total, run, last_text = step.repeat, 0, ""
    temp_peak = None
    mem_min = None
    cmd_exec = wrap_command(step.cmd, cpu_affinity=getattr(ctx.args, "cpu_affinity", None)) if step.group in ("bench", "harness") else step.cmd
    with open(step.log, "w") as fh:
        fh.write(f"$ {' '.join(cmd_exec)}\n# cwd={cwd} wiederholungen={step.repeat} timeout={timeout}s "
                 f"speicherlimit={mem / 1024:.1f}GiB TMPDIR={env.get('TMPDIR', '')}\n\n")
        while run < total:
            if step.crit_base:
                env["CRITERION_HOME"] = str(step.crit_base / f"run{run + 1}")
            if total > 1:
                fh.write(f"\n##### Lauf {run + 1}/{total}\n")
            fh.flush()
            pos = fh.tell()
            r = run_proc(
                cmd_exec, cwd, env, fh, timeout, mem,
                hard_mem_limit=step.group == "harness",
                sample_sensors=(step.group in ("bench", "harness", "build", "stress", "deep")),
                min_mem_avail_mb=float(getattr(ctx, "min_mem_avail_mb", 0.0) or 0.0),
                heartbeat_cb=getattr(ctx, "heartbeat_cb", None),
                thermal_pause_c=getattr(ctx, "thermal_pause_c", 0.0),
                thermal_resume_c=getattr(ctx, "thermal_resume_c", 0.0),
                thermal_abort_c=getattr(ctx, "thermal_abort_c", 0.0),
                allow_thermal_pause=not is_measurement(step),
                swap_thrash_limit=int(getattr(ctx, "swap_thrash_limit", 0) or 0),
                swap_thrash_mem_mb=float(getattr(ctx, "swap_thrash_mem_mb", 1536.0) or 1536.0),
            )
            fh.flush()
            u, s, rss = u + r.user, s + r.sys, max(rss, r.rss_mb)
            if r.temp_peak_c is not None:
                temp_peak = r.temp_peak_c if temp_peak is None else max(temp_peak, r.temp_peak_c)
            if r.mem_avail_min_mb is not None:
                mem_min = r.mem_avail_min_mb if mem_min is None else min(mem_min, r.mem_avail_min_mb)
            rc, timed_out, mem_hit = r.rc, r.timeout, r.mem_exceeded
            low_mem_hit = getattr(r, "low_mem_abort", False)
            if low_mem_hit:
                low_mem_avail = getattr(r, "mem_avail_at_abort_mb", None) or 0.0
            swap_hit = getattr(r, "swap_thrash_abort", False)
            thermal_hit = getattr(r, "thermal_abort", False)
            if thermal_hit:
                thermal_temp = getattr(r, "temp_at_abort_c", None) or 0.0
            last_text = read_from(Path(step.log), pos)
            if step.post:
                apply_post(step, "Auswertung", step.post, step, last_text, ctx, run)
            run += 1
            if timed_out or mem_hit or low_mem_hit or thermal_hit or swap_hit or rc != 0:
                break
            if run == total and step.adaptive and total < 5 and step.acc and noisy_fraction(step.acc) > 0:
                per_run = (time.time() - t0) / run
                if per_run <= 600:   # CV > 30 %: auf 5 Laeufe aufstocken (Plan C7), nur einmal
                    total, step.adaptive = 5, False
                    step.metrics["adaptiv_aufgestockt"] = 1
    step.seconds = round(time.time() - t0, 1)
    step.cpu_user, step.cpu_sys, step.rss_mb = round(u, 1), round(s, 1), round(rss, 1)
    text = read(Path(step.log))
    hint = diagnose(last_text or text, rc)
    if low_mem_hit:
        min_mb = float(getattr(ctx, "min_mem_avail_mb", 0.0) or 0.0)
        step.status = "ABGEBROCHEN"
        step.detail = f"Speicherschutz: MemAvailable {low_mem_avail:.0f} MiB < {min_mb:.0f} MiB. " + step.detail
        tel = tw.finish(temp_peak_c=temp_peak, mem_avail_min_mb=mem_min)
        _record_step_telemetry(ctx, step, tel, apply_bench_quality=False)
        raise _LowMemoryAbort(low_mem_avail, min_mb)
    if swap_hit:
        step.status = "PARTIAL" if step.acc else "ABGEBROCHEN"
        step.detail = f"Swap-Thrashing ({r.swap_io_pages} Seiten). " + step.detail
        tel = tw.finish(temp_peak_c=temp_peak, mem_avail_min_mb=mem_min)
        _record_step_telemetry(ctx, step, tel, apply_bench_quality=False)
        raise _SwapThrashAbort(r.swap_io_pages, r.mem_avail_at_abort_mb)
    if thermal_hit:
        th_c = float(getattr(ctx, "thermal_abort_c", 0.0) or 0.0)
        step.status = "PARTIAL" if step.acc else "ABGEBROCHEN"
        step.detail = f"Thermik-Notabbruch: CPU {thermal_temp:.1f} C >= {th_c:.1f} C. " + step.detail
        tel = tw.finish(temp_peak_c=temp_peak, mem_avail_min_mb=mem_min)
        _record_step_telemetry(ctx, step, tel, apply_bench_quality=False)
        raise _ThermalAbort(thermal_temp, th_c)
    if timed_out:
        step.status = "PARTIAL" if step.acc else "TIMEOUT"
        step.detail = f">{timeout}s je Lauf" + (" (Teilergebnisse gesichert). " if step.acc else ". ") + step.detail
    elif mem_hit:
        step.status = "PARTIAL" if step.acc else "FAIL"
        step.detail = f"Speicherlimit {mem / 1024:.1f} GiB ueberschritten, Spitzen-RSS {rss / 1024:.1f} GiB. " + step.detail
    else:
        step.rc = rc
        step.status = "PASS" if rc == 0 else ("PARTIAL" if step.criterion and step.acc else "FAIL")
        if rc != 0:
            step.detail = (first_errors(text) or f"rc={rc}") + " " + step.detail
    if step.force_fail and step.status == "PASS":
        step.status = "FAIL"
    if step.criterion and step.status == "PASS" and not step.acc:
        step.status, step.detail = "FAIL", "Criterion lieferte keine Daten (Ziel lief, aber keine estimates.json)"
    if step.name.startswith("bench__") and step.acc:
        step.detail = f"{len({r['benchmark'] for r in step.acc})} Benchmarks x {run} Lauf/Laeufe " + step.detail
    if step.name.startswith("bench__") and step.status == "PASS" and not step.acc and not step.criterion:
        step.status, step.detail = ohne_metrik(ctx, "ohne Criterion; keine Metrik aus der Ausgabe (Rohausgabe im Log)")
    if hint and step.status in ("FAIL", "PARTIAL", "TIMEOUT"):
        step.detail += " | " + hint
    step.detail = step.detail.strip()
    apply_validity(step, ctx)
    tel = tw.finish(temp_peak_c=temp_peak, mem_avail_min_mb=mem_min)
    _record_step_telemetry(ctx, step, tel, apply_bench_quality=is_measurement(step))
    # verwaiste Temp-Dateien (abgebrochene Laeufe) im Messmedium wegraeumen
    if step.group in ("bench", "harness"):
        try:
            for p in ctx.data_dir.iterdir():
                shutil.rmtree(p, ignore_errors=True) if p.is_dir() else p.unlink()
        except OSError:
            pass


def cool_after_abort(ctx: Ctx) -> bool:
    """Wartet nach einem Thermik-Abbruch auf die Fortsetz-Temperatur. False = Geraet kuehlt nicht ab."""
    if getattr(ctx.args, "no_cooldown", False):
        return False
    t_end = time.time() + THERMAL_COOL_MAX_SEC
    if ctx.deadline:
        t_end = min(t_end, ctx.deadline)
    while time.time() < t_end:
        cb = getattr(ctx, "heartbeat_cb", None)
        if cb:
            cb()
        if thermal_cooldown(ctx.thermal_resume_c, min(30.0, max(1.0, t_end - time.time())))["cooled_down"]:
            return True
    return False


def run_step_guarded(step: Step, idx: int, ctx: Ctx, by_name: dict) -> None:
    """Ein heisser Schritt beendet nicht den ganzen Lauf: abkuehlen, wiederholen, sonst als ABGEBROCHEN weiter."""
    for attempt in range(THERMAL_RETRIES + 1):
        try:
            run_step(step, idx, ctx, by_name)
            return
        except _ThermalAbort:
            if not cool_after_abort(ctx):
                raise
            if attempt == THERMAL_RETRIES:
                step.detail += f" | nach {attempt + 1} Versuchen zu heiss, Lauf geht weiter"
                return
            log = Path(step.log)
            if log.is_file():
                log.replace(log.with_suffix(f".versuch{attempt + 1}.log"))
            fresh = Step(step.group, step.name)
            for k in ("status", "rc", "seconds", "detail", "cpu_user", "cpu_sys", "rss_mb", "metrics", "acc",
                      "recall_rows", "force_fail", "force_invalid", "validity", "reason", "quality", "quality_reasons",
                      "telemetry"):
                setattr(step, k, getattr(fresh, k))
            step.retrying = True
            step.metrics["thermik_wiederholungen"] = attempt + 1


# ---------------------------------------------------------------------------------------------
# Auswertung
# ---------------------------------------------------------------------------------------------

SYNC_PAT = re.compile(r"(always_sync|fsync|durable_flush|sync_all|flush_file)", re.I)


def plausibility(agg: list, recall_steps: set) -> None:
    """Haengt jedem Benchmark Messfehler-Hinweise an (x['flags'])."""
    groups = defaultdict(list)
    by_name = {(x["step"], x["benchmark"]): x for x in agg}
    for x in agg:
        x["flags"] = []
        if x["runs"] == 1:
            x["flags"].append("EINZELLAUF")
        elif x["cv_pct"] is not None and x["cv_pct"] > NOISY_CV:
            x["flags"].append(f"NICHT BELASTBAR (CV {x['cv_pct']:.0f} %)")
        if SYNC_PAT.search(x["benchmark"]) and x["median_ns"] < FSYNC_MIN_US * 1000:
            x["flags"].append(f"SYNC<{FSYNC_MIN_US:g}us: kein wirksames fsync bzw. No-Op")
        if "recall" in x["benchmark"].lower() and x["step"] not in recall_steps:
            x["flags"].append("NUR_ZEIT: heisst Recall, exportiert aber keinen Recall")
        if "always_sync" in x["benchmark"]:
            for alt in ("manual_sync", "no_sync"):
                o = by_name.get((x["step"], x["benchmark"].replace("always_sync", alt)))
                if o and o["median_ns"] > x["median_ns"]:
                    x["flags"].append(f"PAARUNG: {alt} langsamer als always_sync (Messartefakt)")
                    o["flags"].append("PAARUNG: ohne Sync langsamer als mit Sync (Messartefakt)")
        m = re.match(r"^(.*[/_=])(\d+)$", x["benchmark"])
        if m:
            groups[(x["step"], m.group(1))].append((int(m.group(2)), x))
    for (_step, _g), items in groups.items():
        items.sort(key=lambda t: t[0])
        if len(items) < 3:
            continue
        p0, p1 = items[0][0], items[-1][0]
        if p0 <= 0 or p1 / p0 < 8:
            continue
        tps = [x["tp_elems"] for _, x in items]
        if not all(tps) or tps[-1] / tps[0] < 0.5 * (p1 / p0):
            continue  # Arbeit waechst nicht mit dem Parameter: flache Kurve ist legitim (z. B. O(1)-Strukturen)
        meds = [x["median_ns"] for _, x in items]
        b = (meds[-1] - meds[0]) / (p1 - p0)
        a = meds[0] - b * p0
        share = max(0.0, min(1.0, a / meds[-1])) if meds[-1] > 0 else 0.0
        if max(meds) / min(meds) < 1.25 or share > 0.8:
            for _, x in items:
                x["flags"].append(f"SETUP_DOMINIERT: Arbeit x{p1 / p0:.0f}, Zeit x{meds[-1] / meds[0]:.2f}, "
                                  f"Fixanteil ~{share:.0%}: Bench misst Oeffnen/Schliessen, nicht die Last")


def apply_step_quality(agg: list, steps: list, smoke: bool = False) -> None:
    """Uebertraegt Schritt-Qualitaet und -Validitaet auf jede Benchmark-Zeile."""
    by = {s.name: s for s in steps}
    for x in agg:
        s = by.get(x["step"])
        x["qualitaet"] = (s.quality if s else "") or "UNBEKANNT"
        if smoke:
            x["flags"].append("SMOKE: Funktionstest, keine Messaussage")
        if s and s.status not in ("PASS", "INFO", "UNGUELTIG"):
            x["flags"].insert(0, f"SCHRITT_{s.status}: kein gueltiger Messwert")
        if s and (s.status == "UNGUELTIG" or s.validity or s.quality == "INVALID"):
            x["flags"].insert(0, "UNGUELTIG: Messbedingungen")
        elif x["qualitaet"] in ("DEGRADED", "UNGEPRUEFT"):
            gruende = "; ".join(getattr(s, "quality_reasons", None) or []) or "Grund nicht erfasst"
            x["flags"].append(f"{x['qualitaet']}: {gruende}")


def belastbar(x: dict) -> str:
    if any(f.startswith(("NICHT", "EINZEL", "UNGUELTIG", "SYNC", "SETUP", "PAARUNG", "SCHRITT", "SMOKE")) for f in x["flags"]):
        return "nein"
    return "eingeschraenkt" if x.get("qualitaet") != "CLEAN" else "ja"


def aggregate_bench(outdir: Path, steps: list = (), smoke: bool = False) -> list:
    raw = [r for _, rows in get_data(outdir, "bench") for r in rows]
    if not raw:
        return []
    write_csv(outdir / "bench_runs.csv",
              ["step", "benchmark", "lauf", "mean_ns", "median_ns", "std_ns", "mad_ns", "ci_low_ns", "ci_high_ns", "tp_elems", "tp_bytes"],
              [[r["step"], r["benchmark"], r["run"], r["mean_ns"], r["median_ns"], r["std_ns"], r.get("mad_ns"),
                r["ci_low_ns"], r["ci_high_ns"], r["tp_elems"], r["tp_bytes"]]
               for r in sorted(raw, key=lambda x: (x["step"], x["benchmark"], x["run"]))])
    groups = defaultdict(list)
    for r in raw:
        groups[(r["step"], r["benchmark"])].append(r)
    agg = []
    for (step, name), rs in sorted(groups.items()):
        meds = [x["median_ns"] for x in rs]
        means = [x["mean_ns"] for x in rs]
        med = statistics.median(meds)
        mean = statistics.mean(meds)
        cv = statistics.stdev(meds) / mean * 100 if len(meds) > 1 and mean > 0 else None
        last = rs[-1]
        agg.append(dict(crate=step.split("__")[1], step=step, benchmark=name, runs=len(rs), median_ns=med,
                        min_ns=min(meds), max_ns=max(meds), mad_ns=mad(meds), cv_pct=cv,
                        skew=statistics.mean(means) / med if med > 0 else None, tp_elems=last["tp_elems"],
                        tp_elems_s=(last["tp_elems"] / (med * 1e-9)) if last["tp_elems"] and med > 0 else None,
                        tp_bytes_s=(last["tp_bytes"] / (med * 1e-9)) if last["tp_bytes"] and med > 0 else None))
    recall_steps = {st for st, rows in get_data(outdir, "recall") if rows}
    plausibility(agg, recall_steps)
    apply_step_quality(agg, steps, smoke)
    write_csv(outdir / "bench_results.csv",
              ["crate", "step", "benchmark", "laeufe", "median_ns", "min_ns", "max_ns", "mad_ns", "cv_pct", "mean_zu_median",
               "durchsatz_elem_s", "durchsatz_byte_s", "belastbar", "hinweise", "qualitaet"],
              [[x["crate"], x["step"], x["benchmark"], x["runs"], f"{x['median_ns']:.3f}", f"{x['min_ns']:.3f}",
                f"{x['max_ns']:.3f}", f"{x['mad_ns']:.3f}", "" if x["cv_pct"] is None else f"{x['cv_pct']:.2f}",
                "" if x["skew"] is None else f"{x['skew']:.2f}",
                "" if x["tp_elems_s"] is None else f"{x['tp_elems_s']:.1f}",
                "" if x["tp_bytes_s"] is None else f"{x['tp_bytes_s']:.1f}",
                belastbar(x), " | ".join(x["flags"]), x["qualitaet"]] for x in agg])
    return agg


def coverage_matrix(steps: list, crates: list) -> list:
    cols = ["stress", "loom", "miri", "asan", "tsan", "fuzz"]
    cell: dict = defaultdict(list)
    for s in steps:
        p = s.name.split("__")
        if p[0] in ("stress", "loom", "miri", "fuzz") and len(p) > 1:
            cell[(p[1], p[0])].append(s.status)
        elif p[0] in ("stress_build", "stress_doc") and len(p) > 1:
            cell[(p[1], "stress")].append(s.status)
        elif p[0] == "san" and len(p) > 2:
            cell[(p[2], p[1])].append(s.status)
    rows = []
    for c in crates:
        r = [c]
        for col in cols:
            st = cell.get((c, col))
            r.append("-" if not st else min(st, key=lambda x: STATUS_ORDER.get(x, 9)))
        rows.append(r)
    return ["Crate"] + cols, rows


def load_telemetry_rows(outdir: Path, skip_steps: set[str] | None = None) -> list:
    """Liest bestehende telemetry.csv-Zeilen fuer --resume, damit fruehere Messungen nicht ueberschrieben werden."""
    f = outdir / "telemetry.csv"
    if not f.is_file():
        return []
    skip = skip_steps or set()
    rows = []
    try:
        with open(f, newline="", encoding="utf-8") as fh:
            reader = csv.reader(fh)
            _header = next(reader, None)
            for row in reader:
                if row and row[0] not in skip:
                    rows.append(row)
    except OSError:
        return []
    return rows


def worst_recalls(data: list) -> list:
    """Je Schritt/Fall/k zaehlt der schlechteste gemessene Recall, nicht der letzte."""
    rec: dict = {}
    for st, rr in data:
        for r in rr:
            if "recall" in r:
                key = (st, r.get("label", r.get("datei")), r.get("k"))
                rec[key] = min(rec.get(key, r["recall"]), r["recall"])
    return [[st, label, k, v] for (st, label, k), v in sorted(rec.items(), key=lambda kv: kv[1])]


def red_build_banner(steps: list) -> list:
    bad = [f"`{s.name}` ({s.status})" for s in steps
           if (s.name.startswith("build__") or s.name in ("harness_build", "storebench_build")) and s.status in RED]
    if not bad:
        return []
    return [f"> **BUILD ROT:** {', '.join(bad)}. Von diesen Zielen gibt es keine gueltigen Zahlen; "
            "die davon abhaengigen Schritte sind Luecken.", ""]


def write_reports(ctx: Ctx, steps: list, meta: dict, final: bool = False) -> None:
    O = ctx.outdir
    rows = [dict(nr=i, gruppe=s.group, schritt=s.name, status=s.status, rc=s.rc, sekunden=s.seconds, cpu_user_s=s.cpu_user,
                 cpu_sys_s=s.cpu_sys, rss_mb=s.rss_mb, quality=getattr(s, "quality", ""), quality_reasons=s.quality_reasons,
                 detail=sanitize_paths(s.detail, ctx.root), validitaet=s.validity,
                 log=os.path.relpath(s.log, O) if s.log else "", befehl=sanitize_paths(" ".join(s.cmd), ctx.root),
                 hinweis=sanitize_paths(s.note, ctx.root), metrics=s.metrics)
            for i, s in enumerate(steps)]
    cnt = defaultdict(int)
    qual = defaultdict(list)
    for s in steps:
        cnt[s.status] += 1
        if s.quality:
            qual[s.quality].append(s.name)
    meta_out = dict(meta, final=bool(final))
    # Inkrementelle CSV-Sicherung vor results.json, damit summary-Kennzahlen konsistent sind
    agg = aggregate_bench(O, steps, smoke=bool(ctx.smoke))
    noisy_cnt = sum(1 for x in agg if x["cv_pct"] is not None and x["cv_pct"] > 10)
    unrel_cnt = sum(1 for x in agg if any(f.startswith(("NICHT", "EINZEL")) for f in x["flags"]))
    summary_obj = {
        "status_counts": dict(sorted(cnt.items(), key=lambda kv: STATUS_ORDER.get(kv[0], 9))),
        "quality_counts": {k: len(v) for k, v in sorted(qual.items())},
        "bench_count": len(agg),
        "noisy_bench_count": noisy_cnt,
        "unreliable_bench_count": unrel_cnt,
    }
    write_atomic(
        O / "results.json",
        sanitize_paths(json.dumps({"meta": meta_out, "summary": summary_obj, "steps": rows}, indent=2, ensure_ascii=False, default=str), ctx.root),
    )
    if rows:
        import io as _io
        sio = _io.StringIO()
        w = csv.DictWriter(sio, fieldnames=[k for k in rows[0] if k != "metrics"])
        w.writeheader()
        w.writerows([{k: v for k, v in r.items() if k != "metrics"} for r in rows])
        write_atomic(O / "results.csv", sanitize_paths(sio.getvalue(), ctx.root))
    tel_rows = getattr(ctx, "telemetry_rows", None)
    if tel_rows:
        write_csv_atomic(
            O / "telemetry.csv",
            ["schritt", "status", "qualitaet", "temp_vor_c", "temp_peak_c", "temp_nach_c",
             "swap_io_seiten", "major_faults", "governor", "rss_mb",
             "mem_avail_min_mb", "swap_belegt_mb", "psi_mem_some_avg10", "psi_mem_full_avg10", "gruende"],
            tel_rows,
            root=ctx.root,
        )
    cnt = defaultdict(int)
    for s in steps:
        cnt[s.status] += 1
    repro = not meta.get("dirty") and bool(meta.get("lock_sha256"))
    L = ["# Contextra Benchmark und Belastungstest", ""]
    if not final or meta.get("abbruchgrund") or cnt.get("ABGEBROCHEN", 0) > 0 or cnt.get("PENDING", 0) > 0:
        reason = meta.get("abbruchgrund") or ("Zwischenstand (Lauf noch aktiv)" if not final else "Schritte nicht abgeschlossen")
        L += [
            f"> **UNVOLLSTAENDIG:** {reason} "
            f"(ABGEBROCHEN: {cnt.get('ABGEBROCHEN', 0)}, PENDING: {cnt.get('PENDING', 0)})",
            "",
        ]
    L += red_build_banner(steps)
    red_names = {s.name for s in steps if s.status in RED}
    _rep_eff = ctx.args.repeat if ctx.args.repeat is not None else ctx.prof["repeat"]
    _rep_warn = hygiene.repetition_gate(_rep_eff)
    _therm_conflicts = hygiene.profile_thermal_conflicts(
        float(ctx.prof.get("thermal_pause_c", 0.0)),
        float(ctx.prof.get("thermal_abort_c", 0.0)),
    )
    _prof_eff = getattr(ctx, "profile_name", ctx.args.profil)
    _prof_req = getattr(ctx.args, "profil", _prof_eff)
    _prof_lbl = f"`{_prof_eff}`" + (f" (angefordert: `{_prof_req}`)" if _prof_req != _prof_eff else "")
    L += [
         f"- Commit `{meta['commit']}` ({meta['commit_date']}), Branch `{meta['branch']}`, ungespeicherte Aenderungen: {meta['dirty']}, "
         f"Cargo.lock `{(meta.get('lock_sha256') or 'FEHLT')[:12]}`, reproduzierbar: {'ja' if repro else 'NEIN'}",
         f"- Start {meta['start']}, Dauer {meta['duration_min']} min, Profil {_prof_lbl}, Wiederholungen je Bench "
         f"{_rep_eff} (adaptiv bis 5 bei CV > {NOISY_CV:g} %){f' — **{_rep_warn}**' if _rep_warn else ''}",
         f"- Host: {meta['host']}", f"- CPU: {meta['cpu']}", f"- Toolchain: {meta['rustc']}",
         f"- Messverzeichnis: `{ctx.data_dir}`, fsync wirksam: {ctx.durability_valid}",
         f"- native: {ctx.args.native}, Overflow-Checks aus: {ctx.args.no_overflow_checks}, tune: {ctx.args.tune}", "",
         "## Gesamt", ""]
    for _tc in _therm_conflicts:
        L += [f"- **Thermik-Konflikt im Profil `{ctx.args.profil}`:** {_tc}"]
    L += [f"- **{k}**: {v}" for k, v in sorted(cnt.items(), key=lambda kv: STATUS_ORDER.get(kv[0], 9))]
    if ctx.smoke:
        L += ["", "**Profil smoke: Funktionstest der Pipeline, keine Messaussage.**"]
    elif ctx.env_invalid or not ctx.durability_valid or ctx.gate_blocked:
        L += ["", "**MESSUNG UNGUELTIG ODER EINGESCHRAENKT:**"]
        L += [f"- Umgebung: {x}" for x in ctx.env_invalid]
        if ctx.gate_blocked:
            L += ["- Gate blockiert: bench/harness wurden uebersprungen"]
        if not ctx.durability_valid:
            L += ["- fsync im Messverzeichnis wirkungslos: alle Sync-/WAL-/LSM-/redb-Zahlen sind nur Obergrenzen"]
    qual = defaultdict(list)
    for s in steps:
        if s.quality:
            qual[s.quality].append(s.name)
    if qual:
        L += ["", "## Messqualitaet (bench/harness)", ""]
        L += [f"- **{k}** ({len(v)}): " + ", ".join(f"`{n}`" for n in v) for k, v in sorted(qual.items())]
    hyg = get_data(O, "hygiene")
    if hyg and hyg[0][1].get("warnungen"):
        L += ["", "**Warnungen zur Messumgebung:**"] + [f"- {w}" for w in hyg[0][1]["warnungen"]]
    L += ["", "## Rote Schritte, Abbrueche und Luecken", ""]
    red = [[f"`{s.name}`", s.status, s.seconds, s.detail[:300], f"`{os.path.relpath(s.log, O) if s.log else ''}`"]
           for s in sorted(steps, key=lambda x: STATUS_ORDER.get(x.status, 9)) if s.status in RED | GAP and s.status != "PENDING"]
    L += table(["Schritt", "Status", "Sek", "Detail", "Log"], red) if red else ["Keine."]
    # Inkrementelle CSV-Sicherung bei jedem Zwischenstand (Schutz vor Datenverlust bei Absturz/Abbruch)
    sc = []
    reo: list = []
    status_of = {x.name: x.status for x in steps}
    for st, sd in get_data(O, "scale"):
        iv = sd.get("intervals", []) if isinstance(sd, dict) else sd
        ro = sd.get("reopen") if isinstance(sd, dict) else None
        sc += [[st, x["docs_inserted"], round(x["insert_rate_docs_per_sec"], 1), x["search_p50_ns"], x["search_p95_ns"],
                x["search_p99_ns"], round(x["rss_bytes"] / 1048576, 1), x.get("recall_at_10", ""),
                x.get("hybrid_p50_ns", ""), x.get("hybrid_p99_ns", ""), x.get("settled", ""),
                status_of.get(st, "")] for x in iv]
        if ro:
            reo.append([st, ro.get("open_ms"), ro.get("first_query_ms"), ro.get("hits"), ro.get("recall_at_10")])
    if sc:
        write_csv(O / "scale_curve.csv", ["schritt", "dokumente", "einfuegerate_docs_s", "p50_ns", "p95_ns", "p99_ns", "rss_mb",
                                          "recall_at_10", "hybrid_p50_ns", "hybrid_p99_ns", "settled", "status"], sc, root=ctx.root)
    rec_rows = worst_recalls(get_data(O, "recall"))
    if rec_rows:
        write_csv(O / "recall.csv", ["schritt", "fall", "k", "recall"], rec_rows, root=ctx.root)
    fl = [r for _, rr in get_data(O, "flake") for r in rr]
    if fl:
        write_csv(O / "flake_report.csv", ["crate", "binary", "test", "ergebnisse_je_lauf", "art", "meldung"],
                  [r + [""] * (6 - len(r)) for r in fl], root=ctx.root)
    tr = [[st] + r for st, rr in get_data(O, "tests") for r in rr]
    if tr:
        write_csv(O / "tests.csv", ["schritt", "crate", "binary", "test", "ergebnisse_je_lauf"], tr, root=ctx.root)
    mrows = [[s.name, k, v] for s in steps for k, v in sorted(s.metrics.items())]
    if mrows:
        write_csv(O / "metrics.csv", ["schritt", "schluessel", "wert"], mrows, root=ctx.root)
    cb_rows = [[r.get("step", st), r.get("case", ""), r.get("metrik", ""), r.get("wert", ""), r.get("einheit", "")]
               for st, rr in get_data(O, "custom_bench") for r in rr]
    if cb_rows:
        write_csv(O / "custom_bench.csv", ["schritt", "fall", "metrik", "wert", "einheit"], cb_rows, root=ctx.root)
    slow_rows = [r for _, rr in get_data(O, "slowest_tests") for r in rr]
    if slow_rows:
        write_csv(O / "slowest_tests.csv", ["crate", "test", "sekunden"],
                  sorted(slow_rows, key=lambda r: -float(r[2])), root=ctx.root)
    ua_data = get_data(O, "unsafe_audit")
    ua_rows = []
    if ua_data:
        aud = ua_data[0][1]
        for _k, a in sorted(aud.items()):
            ua_rows.append([a.get("crate"), a.get("short"), int(bool(a.get("is_allowed_island"))),
                            int(bool(a.get("root_forbid_unsafe"))), a.get("prod_unsafe", 0), a.get("test_unsafe", 0),
                            ";".join(a.get("missing_safety") or [])])
        write_csv(O / "unsafe_audit.csv",
                  ["crate", "kurz", "erlaubte_insel", "forbid_unsafe_code", "prod_unsafe", "test_unsafe", "ohne_safety_kommentar"],
                  ua_rows, root=ctx.root)
    if final:
        crates = sorted({short(c) for c in ctx.pkgs} | set(STRESS_PRIORITY))
        crates = [c for c in crates if any(s.name.split("__")[1:2] == [c] or s.name.split("__")[2:3] == [c] for s in steps)] or crates
        h, mr = coverage_matrix(steps, crates)
        L += ["", "## Abdeckungsmatrix (schlechtester Status je Crate; `-` = kein Schritt geplant = Evidenzluecke)", ""] + table(h, mr)
        unsafe = get_data(O, "unsafe")
        if unsafe:
            u = {k: v for k, v in unsafe[0][1].items() if v}
            miri_cov = {short(c) for c in ctx.pkgs if any(s.name.startswith(f"miri__{short(c)}__") for s in steps)}
            L += ["", "Crates mit `unsafe` (Anzahl) und Miri-Abdeckung: " +
                  ", ".join(f"{k}={v}{'' if k in miri_cov else ' (OHNE Miri!)'}" for k, v in sorted(u.items(), key=lambda kv: -kv[1]))]
        ex = [(st, e) for st, rr in get_data(O, "miri_exceptions") for e in rr]
        if ex:
            L += ["", "### Miri-Ausnahmen (Tests, die Miri nicht ausfuehren kann; Gegenmassnahme: ASan + Stress)", ""] + \
                 [f"- `{st}`: {e}" for st, e in ex[:40]]
        if agg:
            noisy = [x for x in agg if x["cv_pct"] is not None and x["cv_pct"] > 10]
            unrel = [x for x in agg if any(f.startswith(("NICHT", "EINZEL")) for f in x["flags"])]
            L += ["", f"## Criterion: {len(agg)} Benchmarks, {len(noisy)} mit CV > 10 %, {len(unrel)} NICHT BELASTBAR (CV > {NOISY_CV:g} % bzw. Einzellauf)", "",
                  "Kennzahl ist der Median der Lauf-Mediane (robust gegen Ausreisser), dazu Min..Max und MAD. Die 30 langsamsten; "
                  "vollstaendig in `bench_results.csv`, jede Wiederholung in `bench_runs.csv`.", ""]
            L += table(["Crate", "Benchmark", "Median", "min..max", "MAD", "CV %", "Durchsatz", "Hinweise"],
                       [[short(x["crate"]), x["benchmark"], fmt_ns(x["median_ns"]),
                         f"{fmt_ns(x['min_ns'])}..{fmt_ns(x['max_ns'])}" if x["runs"] > 1 else "-",
                         fmt_ns(x["mad_ns"]) if x["runs"] > 1 else "-",
                         "-" if x["cv_pct"] is None else f"{x['cv_pct']:.1f}",
                         f"{x['tp_elems_s']:.3g} Elem/s" if x["tp_elems_s"] else
                         (f"{x['tp_bytes_s'] / 1048576:.3g} MiB/s" if x["tp_bytes_s"] else "-"),
                         "; ".join(x["flags"])[:90]]
                        for x in sorted(agg, key=lambda x: -x["median_ns"])[:30]], ["---", "---", "---:", "---:", "---:", "---:", "---:", "---"])
            sus = [x for x in agg if any(f.startswith(("SYNC", "SETUP", "NUR_ZEIT", "PAARUNG")) for f in x["flags"])]
            if sus:
                L += ["", "### Messfehler-Verdacht (Zahl misst nicht, was der Name verspricht)", ""]
                L += table(["Crate", "Benchmark", "Median", "Hinweis"],
                           [[short(x["crate"]), x["benchmark"], fmt_ns(x["median_ns"]),
                             "; ".join(f for f in x["flags"] if f.startswith(("SYNC", "SETUP", "NUR_ZEIT", "PAARUNG")))[:200]]
                            for x in sus])
        hs = [s for s in steps if s.group == "harness" and s.metrics and not s.name.endswith("_build")]
        if hs:
            L += ["", "## Harness-Kennzahlen", ""]
            for s in hs:
                if s.status in RED:
                    L += [f"**`{s.name}`** ({s.status}): rot, keine gueltigen Messwerte", ""]
                    continue
                L += [f"**`{s.name}`** ({s.status})", ""] + table(["Kennzahl", "Wert"], [[k, v] for k, v in list(s.metrics.items())[:30]],
                                                                  ["---", "---:"]) + [""]
        rv = [(st, r) for st, rr in get_data(O, "retrieval") for r in rr]
        if rv:
            L += ["", "## Retrieval-Validierung (Wilson 95 %)", ""]
            L += table(["Schritt", "Szenario", "n", "Metrik", "Wert", "95 %-Intervall", "Notiz"],
                       [[st, r.get("pfad") or r.get("datei"), r.get("n"), r.get("metrik", "-"), r.get("wert", "-"),
                         f"{r['ci_low']}..{r['ci_high']}" if "ci_low" in r else "-", r.get("notiz", "")] for st, r in rv[:40]])
        if sc:
            L += ["", "## Skalierung (scale-100k)", ""] + table(["Schritt", "Dokumente", "Einfuegen Docs/s", "p50", "p95", "p99", "RSS MiB", "Recall@10", "Hybrid p50", "Hybrid p99"],
                  [[r[0], r[1], r[2], fmt_ns(r[3]), fmt_ns(r[4]), fmt_ns(r[5]), r[6], r[7],
                    fmt_ns(r[8]) if r[8] != "" else "-", fmt_ns(r[9]) if r[9] != "" else "-"]
                   for r in sc if r[0] not in red_names],
                  ["---", "---:", "---:", "---:", "---:", "---:", "---:", "---:", "---:", "---:"])
            if reo:
                L += ["", "Reopen (Store schliessen, neu oeffnen, erste Anfrage):", ""] + table(
                    ["Schritt", "open ms", "erste Anfrage ms", "Treffer", "Recall@10"],
                    [r for r in reo if r[0] not in red_names])
        if rec_rows:
            L += ["", "## Gemessener Recall (schlechteste zuerst)", ""] + table(
                ["Schritt", "Fall", "k", "Recall"], [r for r in rec_rows if r[0] not in red_names][:40])
        st_steps = [s for s in steps if s.group == "stress"]
        if st_steps:
            L += ["", "## Stress / Belastungstests (Release, mehrere Laeufe)", ""]
            L += table(["Crate", "Status", "Tests", "Laeufe", "rot", "flaky", "Hang/Crash", "Detail"],
                       [[s.name.split("__", 1)[1], s.status, s.metrics.get("tests", "-"), s.metrics.get("laeufe", "-"),
                         s.metrics.get("rot", "-"), s.metrics.get("flaky", "-"), s.metrics.get("hangs", "-"), s.detail[:160]]
                        for s in st_steps])
        if fl:
            L += ["", "### Rote, flaky und haengende Tests", ""] + table(["Crate", "Test", "Art", "Ergebnisse", "Meldung"],
                  [[short(r[0]), r[2] or "-", r[4], r[3][:140], (r[5] if len(r) > 5 else "")[:160]] for r in fl[:200]])
        heavy = sorted([s for s in steps if s.status in ("PASS", "INFO", "FAIL") and (s.cpu_user + s.cpu_sys) > 0],
                       key=lambda x: -(x.cpu_user + x.cpu_sys))[:12]
        if heavy:
            L += ["", "## Ressourcenverbrauch (Top 12 nach CPU-Zeit)", ""] + table(
                ["Schritt", "Wand s", "CPU user s", "CPU sys s", "Spitzen-RSS MiB"],
                [[f"`{s.name}`", s.seconds, s.cpu_user, s.cpu_sys, s.rss_mb] for s in heavy], ["---", "---:", "---:", "---:", "---:"])
        # Vollstaendigkeit
        L += ["", "## Evidenz-Vollstaendigkeit", ""]
        bg = defaultdict(lambda: defaultdict(int))
        for s in steps:
            bg[s.group][s.status] += 1
        L += table(["Gruppe", "geplant", "PASS/INFO", "rot (FAIL/TIMEOUT/PARTIAL/UNGUELTIG/ABGEBROCHEN)", "Luecke (SKIPPED)"],
                   [[g, sum(v.values()), v.get("PASS", 0) + v.get("INFO", 0), sum(v.get(k, 0) for k in RED),
                     sum(v.get(k, 0) for k in GAP)] for g, v in ((g, bg[g]) for g in GROUPS if g in bg)])
    L += ["", "## Nicht gemessen (aus diesem Lauf nicht ableitbar)", "",
          "- Hybrid-Retrieval gegen bestes Einzelsignal (P1): kein Korpus mit echten Embeddings",
          "- Hybrid-Recall gegen echte Embeddings (scale-100k nutzt synthetische Zufallsvektoren: Recall@10 der Vektorsuche, Hybrid-Latenz, Reopen)",
          "- Reranking (keine ONNX-Inferenz)"]
    L += ["", "## Alle Schritte", ""] + table(["Gruppe", "Schritt", "Status", "Sek", "CPU s", "RSS MiB", "Detail"],
          [[s.group, f"`{s.name}`", s.status, s.seconds, round(s.cpu_user + s.cpu_sys, 1), s.rss_mb, s.detail[:140]] for s in steps])
    write_atomic(O / "summary.md", sanitize_paths("\n".join(L) + "\n", ctx.root))


def write_failures(ctx: Ctx, steps: list) -> None:
    """Letzte 200 Logzeilen jedes nicht gruenen Schritts (Plan C6)."""
    L = ["# Fehlerauszuege (letzte 200 Zeilen je nicht gruenem Schritt)", ""]
    for s in sorted(steps, key=lambda x: STATUS_ORDER.get(x.status, 9)):
        if s.status in RED | {"SKIPPED"}:
            L += [f"## `{s.name}` - {s.status}", "", s.detail[:600], ""]
            if s.log and Path(s.log).exists():
                L += ["```", *read(Path(s.log)).splitlines()[-200:], "```", ""]
    write_atomic(ctx.outdir / "failures.md", sanitize_paths("\n".join(L) + "\n", ctx.root))


def archive_logs(ctx: Ctx) -> None:
    d = ctx.outdir / "logs"
    if d.is_dir():
        try:
            with tarfile.open(ctx.outdir / "logs.tar.gz", "w:gz") as tf:
                tf.add(d, arcname="logs")
        except OSError:
            pass


def compare_runs(a: Path, b: Path) -> int:
    def load(p: Path) -> dict:
        f = p / "bench_results.csv"
        if not f.exists():
            return {}
        with open(f) as fh:
            return {f"{r['crate']}/{r['benchmark']}": (float(r["median_ns"]), float(r["cv_pct"]) if r["cv_pct"] else 0.0,
                                                       float(r.get("mad_ns") or 0.0), r.get("belastbar", "ja") != "nein")
                    for r in csv.DictReader(fh)}
    ba, bb = load(a), load(b)
    conflict = comparability_conflict(a, b)
    if not conflict and not set(ba) & set(bb):
        conflict = "keine gemeinsamen Benchmarks (bench_results.csv fehlt oder ist leer)"
    if conflict:
        print(f"Vergleich nicht moeglich: {conflict}", file=sys.stderr)
        return 2
    out = ["# Vergleich", "", f"A: `{a}`", f"B: `{b}`", "",
           "Regressions-Gate (Plan C7): Fehler nur, wenn Median_B > Median_A x 1,10 UND Differenz > 3 x MAD (groesserer MAD beider Laeufe) "
           "UND beide Messungen belastbar. Nicht belastbare Benches gehen in kein Gate ein. Negativ = B schneller.", "",
           "| Benchmark | A | B | Delta | 3xMAD | Urteil |", "|---|---:|---:|---:|---:|---|"]
    regressions = 0
    for k in sorted(set(ba) & set(bb)):
        (ma, cva, mada, oka), (mb, cvb, madb, okb) = ba[k], bb[k]
        d = (mb - ma) / ma * 100 if ma else 0.0
        m3 = 3 * max(mada, madb)
        if abs(d) <= 5 and abs(mb - ma) <= m3:
            continue
        if not (oka and okb):
            verdict = "NICHT BELASTBAR"
        elif mb > ma * 1.10 and (mb - ma) > m3:
            verdict, regressions = "REGRESSION", regressions + 1
        elif mb < ma * 0.90 and (ma - mb) > m3:
            verdict = "schneller"
        else:
            verdict = "im Rauschen"
        out.append(f"| `{k}` | {fmt_ns(ma)} | {fmt_ns(mb)} | {d:+.1f} % | {fmt_ns(m3)} | {verdict} |")
    out += ["", f"**Regressionen: {regressions}**"]
    out += only_one_side(ba, bb)
    text = "\n".join(out) + "\n"
    write_atomic(b / "vergleich.md", text)
    print(text)
    return 1 if regressions else 0


# ---------------------------------------------------------------------------------------------
# main
# ---------------------------------------------------------------------------------------------

def write_heartbeat(
    outdir: Path,
    *,
    step_idx: int = 0,
    step_name: str = "",
    status: str = "RUNNING",
    final: bool = False,
    stop_reason: str = "",
) -> None:
    """Schreibt atomar einen Lauf-Heartbeat nach `heartbeat.json` (BX-15/19)."""
    mem = read_meminfo()
    psi = read_memory_pressure()
    payload = {
        "pid": os.getpid(),
        "updated_at": dt.datetime.now(dt.timezone.utc).isoformat(timespec="seconds"),
        "epoch": round(time.time(), 3),
        "step_idx": step_idx,
        "step_name": step_name,
        "status": status,
        "final": bool(final),
        "stop_reason": stop_reason,
        "mem_available_mb": mem.get("mem_available_mb"),
        "swap_used_mb": mem.get("swap_used_mb"),
        "psi_memory": psi,
    }
    write_atomic(outdir / "heartbeat.json", json.dumps(payload, indent=2, ensure_ascii=False))


def maybe_prune_deep_target(ctx: Ctx, steps: list, idx: int) -> None:
    """Gibt tiefe Artefakt-Verzeichnisse nach Abschluss ihrer Unterphase frei (verhindert Plattenueberlauf)."""
    if not getattr(ctx, "prune_deep_targets", False):
        return
    s = steps[idx]
    rest = [x.name for x in steps[idx + 1:]]
    for prefix, sub in (("loom__", "loom"), ("miri__", "miri"), ("san__asan__", "asan"), ("san__tsan__", "tsan")):
        if s.name.startswith(prefix) and not any(n.startswith(prefix) for n in rest):
            shutil.rmtree(ctx.target_dir / sub, ignore_errors=True)
            return
    if s.name.startswith("fuzz__") and s.crate and s.cwd:
        c_pref = f"fuzz__{s.crate}__"
        if not any(n.startswith(c_pref) for n in rest):
            shutil.rmtree(Path(s.cwd) / "fuzz" / "target", ignore_errors=True)


def write_final_marker(outdir: Path, *, stop_reason: str, exit_code: int) -> None:
    """Schreibt den Abschluss-Marker `final.json` erst nach vollstaendiger Finalisierung."""
    payload = {
        "final": True,
        "pid": os.getpid(),
        "finished_at": dt.datetime.now(dt.timezone.utc).isoformat(timespec="seconds"),
        "stop_reason": stop_reason,
        "exit_code": int(exit_code),
    }
    write_atomic(outdir / "final.json", json.dumps(payload, indent=2, ensure_ascii=False))


def _pid_alive(pid: int) -> bool:
    if pid <= 0:
        return False
    try:
        os.kill(pid, 0)
        return True
    except ProcessLookupError:
        return False
    except PermissionError:
        return True
    except OSError:
        return False


def classify_run_state(
    outdir: Path,
    *,
    max_age_sec: float = 120.0,
    now_epoch: Optional[float] = None,
) -> str:
    """Unterscheidet 'finished', 'running' und 'dead' anhand final.json und heartbeat.json."""
    if (outdir / "final.json").is_file():
        return "finished"
    hb_path = outdir / "heartbeat.json"
    if not hb_path.is_file():
        return "dead"
    try:
        hb = json.loads(hb_path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return "dead"
    if hb.get("final"):
        return "finished"
    now_ts = time.time() if now_epoch is None else float(now_epoch)
    updated_epoch = hb.get("epoch")
    if updated_epoch is None:
        return "dead"
    age = now_ts - float(updated_epoch)
    if age > max_age_sec:
        return "dead"
    pid = int(hb.get("pid") or 0)
    return "running" if _pid_alive(pid) else "dead"


def build_memory_scope_cmd(argv: list[str], memory_max: str, swap_max: str = "0") -> list[str]:
    """Erzeugt einen systemd-run --user --scope Wrapper mit MemoryMax/MemorySwapMax."""
    return [
        "systemd-run",
        "--user",
        "--scope",
        "-p",
        f"MemoryMax={memory_max}",
        "-p",
        f"MemorySwapMax={swap_max}",
        "--",
        sys.executable,
        *argv,
    ]


def maybe_reexec_in_memory_scope(args, argv: list[str]) -> Optional[int]:
    """Startet den Lauf einmalig in einem systemd-run Memory-Scope neu, falls --memory-scope gesetzt."""
    scope = getattr(args, "memory_scope", None)
    if not scope or os.environ.get("CONTEXTRA_IN_MEMORY_SCOPE") == "1":
        return None
    if not shutil.which("systemd-run"):
        print("Fehler: --memory-scope benoetigt `systemd-run` im PATH.", file=sys.stderr)
        return 2
    swap_max = getattr(args, "memory_swap_max", "0") or "0"
    cmd = build_memory_scope_cmd(argv, str(scope), str(swap_max))
    env = dict(os.environ)
    env["CONTEXTRA_IN_MEMORY_SCOPE"] = "1"
    return subprocess.run(cmd, env=env).returncode


def check_clean_worktree(dirty: bool, allow_dirty_worktree: bool) -> Optional[str]:
    """Blockiert Start bei geaendertem Arbeitsbaum ohne explizites --allow-dirty-worktree."""
    if dirty and not allow_dirty_worktree:
        return (
            "Fehler: Arbeitsbaum hat ungespeicherte Aenderungen (git status nicht sauber). "
            "Bitte committen/stashen oder explizit mit --allow-dirty-worktree starten."
        )
    return None


def main() -> int:
    ap = argparse.ArgumentParser(description="Contextra: autonomes Setup, Benchmarking, Belastungs- und Tiefenpruefung")
    ap.add_argument("--profil", choices=sorted(PROFILES) + ["auto"], default="auto")
    ap.add_argument("--gruppen", help=f"kommagetrennt aus {','.join(GROUPS)} (Standard: alle; deep nicht bei smoke)")
    ap.add_argument("--deep", action="store_true", help="deep auch im Profil smoke (sonst Standard an)")
    ap.add_argument("--no-deep", action="store_true", help="Loom/Miri/Sanitizer/Fuzz weglassen")
    ap.add_argument("--only", help="Crates (Kurzname), z. B. store,vector")
    ap.add_argument("--bench", help="Bench-Ziele (kommagetrennt, z. B. wal_bench,rank_bench)")
    ap.add_argument("--filter", help="Criterion-Regex-Filter")
    ap.add_argument("--repeat", type=int, help="Wiederholungen je Criterion-Bench")
    ap.add_argument("--no-adaptive-repeat", action="store_true", help="CV>30 %%: nicht automatisch auf 5 Laeufe aufstocken")
    ap.add_argument("--native", action="store_true", help="-C target-cpu=native")
    ap.add_argument("--no-overflow-checks", action="store_true", help="overflow-checks in release/bench aus (A/B-Vergleich)")
    ap.add_argument("--tune", action="store_true", help="Governor=performance, Turbo aus, swapoff (root/sudo ohne Passwort), danach Reset")
    ap.add_argument("--allow-dirty-env", action="store_true",
                    help="Messumgebungs-Gate nicht abbrechen lassen; alle Messergebnisse werden UNGUELTIG markiert")
    ap.add_argument("--allow-dirty-worktree", action="store_true",
                    help="Start auch bei ungespeicherten Aenderungen im Arbeitsbaum erlauben")
    ap.add_argument("--strict-gate", action="store_true", help="Strenges Messumgebungs-Gate (ruhender Swap/Governor blockiert)")
    ap.add_argument("--cool-target-c", type=float, default=82.0, help="Thermisches Cooldown-Ziel in Grad C")
    ap.add_argument("--cool-wait-sec", type=float, default=90.0, help="Max. Wartezeit fuer thermisches Cooldown")
    ap.add_argument("--no-cooldown", action="store_true", help="Thermisches Cooldown ueberspringen")
    ap.add_argument("--thermal-pause-c", type=float, default=None, help="SIGSTOP-Abkuehlpause ab dieser CPU-Temp (C)")
    ap.add_argument("--thermal-abort-c", type=float, default=None, help="Notabbruch ab dieser CPU-Temp (C)")
    ap.add_argument("--fine-grained", dest="fine_grained", action="store_true", default=None,
                    help="Feingranulare Zerlegung fuer Stress/Bench (Standard bei laptop/eco)")
    ap.add_argument("--no-fine-grained", dest="fine_grained", action="store_false")
    ap.add_argument("--stress-runner", choices=["auto", "nextest", "cargo"], default="auto")
    ap.add_argument("--stress-fast-build", dest="stress_fast_build", action="store_true", default=None)
    ap.add_argument("--no-stress-fast-build", dest="stress_fast_build", action="store_false")
    ap.add_argument("--cpu-affinity", help="CPU-Pinning fuer Benches/Harness (z. B. 0-3)")
    ap.add_argument("--allow-target-prune", action="store_true", help="Erlaubt Loeschen von target/debug bei Platzmangel")
    ap.add_argument("--quiet-wait-min", type=float, default=5.0, help="max. Wartezeit auf ruhigen Host (Last/CPU < 0,25)")
    ap.add_argument("--data-dir", help="Messverzeichnis auf einem echten Blockgeraet (wird TMPDIR/BENCH_DATA_DIR)")
    ap.add_argument("--min-recall", type=float, default=0.90, help="Recall@10-Untergrenze der Skalierungsleiter (auch nach Reopen)")
    ap.add_argument("--fsync-min-us", type=float, default=FSYNC_MIN_US, help="darunter gilt fsync als wirkungslos")
    ap.add_argument("--mem-limit-gib", type=float, help="Speicherlimit je Mess-/Teststart (Standard 80 %% RAM; Watchdog, kein OOM-Kill)")
    ap.add_argument("--min-mem-avail-mb", type=float, default=None,
                    help="Sauberer Laufabbruch unterhalb dieser MemAvailable-Schwelle in MiB (Standard: 768 bei <=12GiB RAM, sonst 512; 0=aus)")
    ap.add_argument("--memory-scope", help="Lauf in systemd-run --user --scope mit MemoryMax=<LIMIT> starten (z. B. 6G)")
    ap.add_argument("--memory-swap-max", default="0", help="MemorySwapMax fuer --memory-scope (Standard: 0)")
    ap.add_argument("--max-minuten", type=int, help="globales Zeitbudget; Rest wird als ABGEBROCHEN protokolliert")
    ap.add_argument("--budget-file", help="Zeitbudgets je Bench-Ziel (TOML ab Python 3.11, sonst JSON)")
    ap.add_argument("--no-fix-manifests", action="store_true", help="fehlendes `harness = false` NICHT voruebergehend ergaenzen")
    ap.add_argument("--min-queries", type=int, default=200, help="Mindestzahl Abfragen im Retrieval-Harness")
    ap.add_argument("--core-stress-runs", type=int, help="Mindest-Stresslaeufe fuer store/engine/vector/simd/graph/sys (Standard je Profil)")
    ap.add_argument("--include-ignored", action="store_true", help="ignorierte Tests auch in laptop/eco/smoke ausfuehren")
    ap.add_argument("--stress-runs", type=int, help="Stresslaeufe je Crate ueberschreiben (z. B. 20)")
    ap.add_argument("--loom-preemptions", type=int, help="LOOM_MAX_PREEMPTIONS (Standard je Profil)")
    ap.add_argument("--fuzz-sekunden", type=int, help="Fuzzzeit je Target (Standard je Profil)")
    ap.add_argument("--gaps-ok", action="store_true", help="Exit-Code ignoriert SKIPPED-Luecken")
    ap.add_argument("--env", action="append", metavar="K=V")
    ap.add_argument("--baseline"), ap.add_argument("--save-baseline")
    ap.add_argument("--target-dir"), ap.add_argument("--jobs", type=int)
    ap.add_argument("--min-free-gb", type=float, default=MIN_FREE_GB)
    ap.add_argument("--timeout-faktor", type=float, default=1.0)
    ap.add_argument("--no-install", action="store_true", help="rustup/Cargo-Tools nicht installieren")
    ap.add_argument("--no-system-install", action="store_true", help="keine Systempakete installieren")
    ap.add_argument("--fail-fast", action="store_true")
    ap.add_argument("--list", action="store_true", help="Plan zeigen (benoetigt vorhandene Toolchain fuer die Bench-Liste)")
    ap.add_argument("--resume")
    ap.add_argument("--resume-latest", action="store_true", help="Letzten bench-* Lauf in evidence/ fortsetzen")
    ap.add_argument("--retry-failed", action="store_true", help="Bei --resume nur PASS/INFO uebernehmen, rote Schritte neu starten")
    ap.add_argument("--out-dir", help="Explizites Ausgabeverzeichnis")
    ap.add_argument("--vergleich", nargs=2, metavar=("A", "B"))
    ap.add_argument("--root", default=".")
    ap.add_argument("--repo-url", default=REPO_URL)
    args = ap.parse_args()
    if args.vergleich:
        return compare_runs(Path(args.vergleich[0]), Path(args.vergleich[1]))
    if sys.version_info < (3, 9):
        sys.exit("Python 3.9+ erforderlich")
    if not args.list:
        scope_rc = maybe_reexec_in_memory_scope(args, sys.argv)
        if scope_rc is not None:
            return scope_rc

    if args.gruppen:
        groups = {g.strip() for g in args.gruppen.split(",")}
    else:
        groups = set(GROUPS)
        if args.no_deep or (args.profil == "smoke" and not args.deep):
            groups.discard("deep")
    if args.deep:
        groups.add("deep")
    bad = groups - set(GROUPS)
    if bad:
        sys.exit(f"unbekannte Gruppen: {sorted(bad)}")
    groups.add("setup")  # alles andere haengt davon ab

    root = find_root(args)
    start = dt.datetime.now(dt.timezone.utc)
    commit = sh("git rev-parse --short HEAD", root) or "nogit"
    if not args.list:
        is_dirty = bool(sh("git status --porcelain -- . ':(exclude)evidence'", root))
        dirty_err = check_clean_worktree(is_dirty, bool(getattr(args, "allow_dirty_worktree", False)))
        if dirty_err:
            print(dirty_err, file=sys.stderr)
            return 2
    now = {"commit": commit, "source_fp": source_fingerprint(root),
           "dirty": bool(sh("git status --porcelain -- . ':(exclude)evidence'", root))}

    def prev_meta(d: Path) -> dict:
        try:
            return json.loads((d / "results.json").read_text(encoding="utf-8")).get("meta") or {}
        except (OSError, ValueError):
            return {}

    if args.resume_latest and not args.resume:
        cand = [d for d in sorted((root / "evidence").glob("bench-*")) if prev_meta(d) and not resume_conflict(prev_meta(d), now)]
        if cand:
            args.resume = str(cand[-1])
        else:
            print("Kein frueherer Lauf mit diesem Quellstand: neuer Lauf.")
    if args.resume and (Path(args.resume) / "results.json").exists():
        pm = prev_meta(Path(args.resume))
        why = resume_conflict(pm, now)
        if why:
            print(f"--resume abgelehnt: {why}. Neuen Lauf starten, sonst mischt der Bericht zwei Staende.", file=sys.stderr)
            return 2
        if args.profil == "auto" and pm.get("profil") in PROFILES:
            args.profil = pm["profil"]   # auto haengt an Temperatur und RAM; ein Lauf hat genau ein Profil
        elif pm.get("profil") and pm["profil"] != args.profil:
            print(f"--resume abgelehnt: Lauf nutzt Profil {pm['profil']}, angefordert ist {args.profil}.", file=sys.stderr)
            return 2
    if args.resume:
        outdir = Path(args.resume).resolve()
    elif args.out_dir:
        outdir = Path(args.out_dir).resolve()
    else:
        outdir = root / "evidence" / f"bench-{start.strftime('%Y%m%dT%H%M%SZ')}-{commit}"
    if not args.list:
        (outdir / "logs").mkdir(parents=True, exist_ok=True)
    ctx = Ctx(root, outdir, args)
    add_cargo_to_path(ctx)
    meta = collect_meta(ctx, start)
    meta.update(source_fp=now["source_fp"], profil=ctx.profile_name)
    ctx.meta = meta
    if args.resume and not args.list:
        (outdir / "final.json").unlink(missing_ok=True)   # der Lauf ist wieder offen
    t_start = time.time()
    previous = {}
    if args.resume and (outdir / "results.json").exists():
        previous = {s["schritt"]: s for s in json.loads((outdir / "results.json").read_text(encoding="utf-8"))["steps"]}
        kept_steps = {k for k, v in previous.items() if v.get("status") in ("PASS", "INFO")
                      and k not in ("rust_toolchain", "workspace_metadata", "messumgebung")}
        ctx.telemetry_rows = load_telemetry_rows(outdir, skip_steps=set(previous) - kept_steps)
    if not args.list:
        save_worktree(ctx)
        atexit.register(restore_manifests, ctx)

    steps: list = build_plan(ctx, groups)
    by_name = {s.name: s for s in steps}

    def expand(apply: bool = True) -> None:
        extra = expand_plan(ctx, groups, apply)
        steps.extend(extra)
        by_name.update({e.name: e for e in extra})

    if args.list:  # nur Plan: einzig cargo metadata (lesend) wird ausgefuehrt, nichts wird veraendert
        if shutil.which("cargo") and step_metadata(ctx, Step("setup", "m", py=None))[0] == "PASS":
            expand(apply=False)
        else:
            print("Hinweis: ohne cargo/Toolchain ist nur der Setup-Teil des Plans bekannt.")
        for n, s in enumerate(steps):
            print(f"{n:03d} [{s.group:7s}] {s.name:58s} {' '.join(s.cmd) if s.cmd else '(Python-Schritt)'}")
        print(f"\n{len(steps)} Schritte geplant.")
        return 0

    print(f"Ausgabe: {outdir}\nPlatz frei: {free_gb(root):.1f} GiB\n")
    expanded = False
    stop_reason = ""
    saved_signals = install_signal_handlers()
    i = 0
    write_heartbeat(outdir, step_idx=0, step_name="init", status="RUNNING", final=False)
    try:
        while i < len(steps):
            s = steps[i]
            ctx.heartbeat_cb = lambda _idx=i, _name=s.name: write_heartbeat(
                outdir, step_idx=_idx, step_name=_name, status="RUNNING", final=False
            )
            prev = previous.get(s.name)
            if prev and prev["status"] in ("PASS", "INFO") and s.name not in ("rust_toolchain", "workspace_metadata", "messumgebung"):
                s.status, s.seconds, s.detail = prev["status"], prev["sekunden"], (prev["detail"] + " (uebernommen)").strip()
                s.rc = prev.get("rc")
                s.cpu_user = float(prev.get("cpu_user_s") or 0.0)
                s.cpu_sys = float(prev.get("cpu_sys_s") or 0.0)
                s.rss_mb = float(prev.get("rss_mb") or 0.0)
                s.log = str(outdir / prev["log"]) if prev["log"] else ""
                s.metrics = prev.get("metrics") or {}
                s.quality, s.validity = prev.get("quality", ""), prev.get("validitaet", "")
                s.quality_reasons = prev.get("quality_reasons") or []
                print(f"[{i + 1:03d}] {s.group:8s} {s.name} ... uebernommen")
            else:
                print(f"[{i + 1:03d}/{len(steps)}] {s.group:8s} {s.name} ...", end=" ", flush=True)
                write_heartbeat(outdir, step_idx=i, step_name=s.name, status="RUNNING", final=False)
                run_step_guarded(s, i, ctx, by_name)
                check_source_drift(s, ctx)
                maybe_prune_deep_target(ctx, steps, i)
                if s.name == "rust_toolchain":
                    ctx.cargo_ok = s.status == "PASS"
                print(f"{s.status} ({s.seconds}s) {s.detail[:110]}")
            if s.name == "messumgebung" and not expanded:
                expanded = True
                if ctx.pkgs:
                    expand()
                    ctx.source_fp = source_fingerprint(ctx.root)
                else:
                    print("Hinweis: ohne Workspace-Metadaten gibt es keine Bench-/Stress-Schritte.")
            meta["duration_min"] = round((time.time() - t_start) / 60, 1)
            write_reports(ctx, steps, meta)
            write_heartbeat(outdir, step_idx=i, step_name=s.name, status=s.status, final=False)
            if args.fail_fast and s.status in ("FAIL", "TIMEOUT") and s.group != "setup":
                stop_reason = "Abbruch durch --fail-fast nach " + s.name
                print(stop_reason)
                break
            i += 1
    except _SwapThrashAbort as swap_abort:
        stop_reason = f"Abbruch wegen Swap-Thrashing ({swap_abort})"
        print(f"\n{stop_reason}. Zwischenstand gespeichert. Fortsetzen: --resume {outdir}")
    except _LowMemoryAbort as mem_abort:
        stop_reason = f"Abbruch wegen Speicherdruck ({mem_abort})"
        print(f"\n{stop_reason}. Zwischenstand gespeichert. Fortsetzen: --resume {outdir}")
    except _ThermalAbort as th_abort:
        stop_reason = f"Abbruch wegen Thermik-Notgrenze ({th_abort})"
        print(f"\n{stop_reason}. Zwischenstand gespeichert. Fortsetzen: --resume {outdir}")
    except _SignalAbort as sig_abort:
        stop_reason = f"Abbruch durch Signal {sig_abort.signame}"
        print(f"\n{stop_reason}. Zwischenstand gespeichert. Fortsetzen: --resume {outdir}")
    except KeyboardInterrupt:
        stop_reason = "Abbruch durch Benutzer (Strg-C)"
        print(f"\nAbgebrochen. Zwischenstand gespeichert. Fortsetzen: --resume {outdir}")
    except Exception as e:  # Runner-Fehler darf Evidenz nicht verlieren
        stop_reason = f"Runner-Fehler {type(e).__name__}: {e}"
        (outdir / "runner_error.txt").write_text(traceback.format_exc())
        print(f"\nRunner-Fehler: {e} (runner_error.txt)")
    finally:
        for sig, old_handler in saved_signals:
            try:
                signal.signal(sig, old_handler)
            except (ValueError, OSError):
                pass
        untune_fehler = untune(ctx)
        if untune_fehler:
            print("WARNUNG: Systemwerte NICHT zurueckgesetzt: " + "; ".join(untune_fehler), file=sys.stderr)
            write_atomic(outdir / "untune_fehler.txt", "\n".join(untune_fehler) + "\n")
        if ctx.manifest_orig:
            write_atomic(outdir / "manifest.patch", manifest_patch_text(ctx, ctx.manifest_orig))
        restore_manifests(ctx)
        if getattr(ctx, "own_data_dir", False) and ctx.data_dir.name.startswith(("contextra-bench-", "tmp")):
            shutil.rmtree(ctx.data_dir, ignore_errors=True)
    finalize_pending_steps(steps, stop_reason)
    meta["duration_min"] = round((time.time() - t_start) / 60, 1)
    meta["abbruchgrund"] = stop_reason
    write_reports(ctx, steps, meta, final=True)
    write_failures(ctx, steps)
    archive_logs(ctx)
    red = [s for s in steps if s.status in RED]
    gaps = [s for s in steps if s.status in GAP]
    exit_code = 1 if red or (gaps and not args.gaps_ok) else 0
    write_heartbeat(outdir, step_idx=len(steps), step_name="final", status="FINISHED", final=True, stop_reason=stop_reason)
    write_final_marker(outdir, stop_reason=stop_reason, exit_code=exit_code)
    print(f"\nFertig in {meta['duration_min']} min. rot: {len(red)}  Luecken: {len(gaps)}  -> {outdir}/summary.md")
    return exit_code


if __name__ == "__main__":
    sys.exit(main())
