#!/usr/bin/env python3
"""Startet tools/bench/bench_all.py auf einer Google-Colab-Laufzeit und hält den Lauf am Leben.

Läuft in der Colab-VM (nur Standardbibliothek). Der Lauf ist vom Notebook entkoppelt:
  python3 colab_bench.py start [--ref main] [--profil max] [--teile kompat,bench] [--fortsetzen] [-- <bench_all-Optionen>]
  python3 colab_bench.py warten [--minuten 9]   # hält die Laufzeit beschäftigt, zeigt den Stand
  python3 colab_bench.py status
  python3 colab_bench.py paket                  # Ergebnisse als tar.gz zum Herunterladen

Ist Google Drive unter /content/drive eingebunden, werden Ergebnisse alle fünf Minuten dorthin
gespiegelt; nur so überleben sie das Zurücksetzen der Laufzeit.
"""
import argparse
import json
import os
import shlex
import shutil
import subprocess
import sys
import tarfile
import time
from pathlib import Path

BASIS = Path(os.environ.get("COLAB_BENCH_DIR", "/content/colab-bench"))
REPO = BASIS / "contextra"
LAEUFE = BASIS / "evidence"
LOG = BASIS / "lauf.log"
PID = BASIS / "lauf.pid"
ENDE = BASIS / "lauf.exit"
DRIVE = Path("/content/drive/MyDrive")
SPIEGEL = DRIVE / "contextra-bench"
URL = "https://github.com/tfufuz1/contextra"


def git(*args):
    return subprocess.run(["git", "-C", str(REPO), *args], check=True, capture_output=True, text=True).stdout.strip()


def laeuft():
    try:
        cmd = Path(f"/proc/{int(PID.read_text())}/cmdline").read_bytes()
    except (OSError, ValueError):
        return False
    return b"_lauf" in cmd


def spiegeln():
    if not DRIVE.is_dir() or not LAEUFE.is_dir():
        return
    try:
        shutil.copytree(LAEUFE, SPIEGEL, dirs_exist_ok=True, ignore=shutil.ignore_patterns("target"))
    except (OSError, shutil.Error) as fehler:
        print(f"colab_bench: Spiegeln nach Drive fehlgeschlagen: {fehler}", flush=True)


A64 = "aarch64-unknown-linux-gnu"
A64_ENV = (f"CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc CC_aarch64_unknown_linux_gnu=aarch64-linux-gnu-gcc "
           "CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER='qemu-aarch64 -L /usr/aarch64-linux-gnu'")
ZERO_PANIC = " ".join(f"-F clippy::{n}" for n in (
    "unwrap_used expect_used panic indexing_slicing todo unimplemented unreachable "
    "await_holding_lock await_holding_refcell_ref string_slice").split())

# (Name, Shell-Befehl). Spiegelt die Gates aus CLAUDE.md und ergänzt Features, Zielplattformen und Compiler.
MATRIX = [
    ("einrichten", "apt-get update -qq && apt-get install -y -qq build-essential pkg-config gcc-aarch64-linux-gnu "
                   "g++-aarch64-linux-gnu libc6-dev-arm64-cross qemu-user musl-tools strace >/dev/null "
                   "&& { command -v rustup >/dev/null || curl -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain none; } "
                   "&& rustup toolchain install && rustup component add rustfmt clippy "
                   f"&& rustup target add {A64} x86_64-unknown-linux-musl "
                   "&& rustup toolchain install stable --profile minimal "
                   "&& cargo +stable install --locked cargo-hack cargo-deny"),
    ("umgebung", "uname -a; lscpu; free -h; df -h .; rustc -Vv; grep -m1 flags /proc/cpuinfo; "
                 "echo io_uring_disabled=$(cat /proc/sys/kernel/io_uring_disabled 2>/dev/null || echo unbekannt)"),
    ("fmt", "cargo fmt --all -- --check"),
    ("clippy", "cargo clippy --workspace --all-targets --locked -- -D warnings"),
    ("clippy-zero-panic", f"cargo clippy --workspace --lib --bins --locked -- {ZERO_PANIC}"),
    ("tests", "cargo test --workspace --locked --no-fail-fast"),
    ("tests-release", "cargo test --workspace --release --locked --no-fail-fast"),
    ("fault-injection", "cargo test -p contextra-store --features fault-injection --test fault --locked"),
    ("loom", "RUSTFLAGS='--cfg contextra_loom' cargo test -p contextra-store --locked --release --test loom_gate"),
    ("e2e-abnahme", "cargo build --release --locked -p contextra-cli && "
                    "cargo test -p contextra-e2e --features acceptance --locked"),
    ("release-ohne-fault-code", "tools/checks/check_release_without_fault_code.sh"),
    ("python-gates", "set -e; for g in erasure_gates check_no_global_faults docs_consistency; do "
                     "python3 tools/checks/$g.py --self-test; python3 tools/checks/$g.py; done; "
                     "python3 tools/checks/bench_inventory_gate.py --self-test; "
                     "python3 tools/extract/generate_workspace_map.py --check; "
                     "tools/checks/check_git_hygiene.sh --self-test; tools/checks/check_git_hygiene.sh; "
                     "python3 -m unittest discover -s tools/tests"),
    ("cargo-deny", "cargo +stable deny check"),
    ("features-einzeln", "cargo hack check --workspace --each-feature --no-dev-deps --locked"),
    ("aarch64-check", f"{A64_ENV} cargo check --workspace --all-targets --target {A64} --locked"),
    ("aarch64-release", f"{A64_ENV} cargo build --release -p contextra-cli --target {A64} --locked"),
    ("aarch64-qemu-tests", f"{A64_ENV} cargo test -p contextra-simd -p contextra-sys -p contextra-store "
                           f"--target {A64} --locked --no-fail-fast"),
    ("musl-release", "cargo build --release -p contextra-cli --target x86_64-unknown-linux-musl --locked"),
    ("stable-compiler", "cargo +stable check --workspace --all-targets --locked"),
]


def kompat(args):
    aus = Path(args.aus)
    aus.mkdir(parents=True, exist_ok=True)
    stand = aus / "kompat.json"
    ergebnisse = json.loads(stand.read_text()) if stand.is_file() else {}
    env = dict(os.environ, CARGO_TARGET_DIR=str(BASIS / "target-kompat"), CARGO_TERM_COLOR="never")
    env["PATH"] = f"{Path.home() / '.cargo/bin'}:{env['PATH']}"
    for name, befehl in MATRIX:
        if ergebnisse.get(name, {}).get("exit") == 0 and name != "einrichten":
            continue
        print(f"kompat: {name}", flush=True)
        beginn = time.time()
        with (aus / f"{name}.log").open("w") as log:
            try:
                code = subprocess.run(["bash", "-c", befehl], cwd=REPO, env=env, stdout=log,
                                      stderr=subprocess.STDOUT, timeout=4 * 3600).returncode
            except subprocess.TimeoutExpired:
                code = 124
        ergebnisse[name] = {"exit": code, "sekunden": round(time.time() - beginn)}
        stand.write_text(json.dumps(ergebnisse, indent=1))
        zeilen = ["| Schritt | Ergebnis | Sekunden |", "|---|---|---|"]
        zeilen += [f"| {n} | {'OK' if e['exit'] == 0 else 'ROT ' + str(e['exit'])} | {e['sekunden']} |"
                   for n, e in ergebnisse.items()]
        (aus / "kompat.md").write_text("\n".join(zeilen) + "\n")
        print(f"kompat: {name} exit={code}", flush=True)
    sys.exit(1 if any(e["exit"] for e in ergebnisse.values()) else 0)


def start(args):
    if laeuft():
        sys.exit("colab_bench: Es läuft bereits ein Lauf (status / warten).")
    BASIS.mkdir(parents=True, exist_ok=True)
    if not (REPO / ".git").is_dir():
        subprocess.run(["git", "clone", "-q", URL, str(REPO)], check=True)
    git("fetch", "-q", "origin")
    ziel = f"origin/{args.ref}"
    if subprocess.run(["git", "-C", str(REPO), "rev-parse", "-q", "--verify", ziel], capture_output=True).returncode:
        ziel = args.ref
    git("checkout", "-q", "--detach", ziel)
    commit = git("rev-parse", "--short", "HEAD")
    if args.fortsetzen:
        if SPIEGEL.is_dir():
            shutil.copytree(SPIEGEL, LAEUFE, dirs_exist_ok=True)
        alte = sorted(LAEUFE.glob(f"lauf-*-{commit}"), key=lambda p: p.name)
        if not alte:
            sys.exit(f"colab_bench: kein früherer Lauf für Commit {commit} gefunden.")
        ordner = alte[-1]
    else:
        ordner = LAEUFE / f"lauf-{time.strftime('%Y%m%dT%H%M%SZ', time.gmtime())}-{commit}"
    daten = BASIS / "data"
    daten.mkdir(exist_ok=True)
    ich = str(Path(__file__).resolve())
    bench_ordner = ordner / "bench"
    ziel_args = ["--resume" if (bench_ordner / "results.json").exists() else "--out-dir", str(bench_ordner)]
    extra = args.extra[1:] if args.extra[:1] == ["--"] else args.extra
    schritte = {
        "kompat": [sys.executable, ich, "kompat", "--aus", str(ordner / "kompat")],
        "bench": [sys.executable, str(REPO / "tools/bench/bench_all.py"), "--root", str(REPO),
                  "--profil", args.profil, "--data-dir", str(daten), "--include-ignored", *ziel_args, *extra],
    }
    teile = args.teile.split(",")
    unbekannt = [x for x in teile if x not in schritte]
    if unbekannt:
        sys.exit(f"colab_bench: unbekannte Teile {unbekannt}, möglich: kompat, bench")
    plan = BASIS / "plan.json"
    plan.write_text(json.dumps([[x, schritte[x]] for x in teile]))
    ENDE.unlink(missing_ok=True)
    teil_datei().unlink(missing_ok=True)
    with LOG.open("w") as log:
        prozess = subprocess.Popen([sys.executable, ich, "_lauf", str(plan)],
                                   stdin=subprocess.DEVNULL, stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
    PID.write_text(str(prozess.pid))
    print(f"Gestartet: Commit {commit}, PID {prozess.pid}, Log {LOG}")
    print("Drive-Spiegel aktiv." if DRIVE.is_dir() else "WARNUNG: Drive nicht eingebunden, Ergebnisse sind flüchtig.")


def teil_datei():
    return ENDE.with_suffix(".teile")


def lauf(args):
    gesamt = 0
    for teil, befehl in json.loads(Path(args.plan).read_text()):
        print("$ " + shlex.join(befehl), flush=True)
        prozess = subprocess.Popen(befehl, cwd=REPO)
        while True:
            try:
                code = abs(prozess.wait(timeout=300))
                break
            except subprocess.TimeoutExpired:
                spiegeln()
        gesamt = max(gesamt, code)
        with teil_datei().open("a") as teile:
            teile.write(f"{teil}: Exit {code}\n")
        spiegeln()
    ENDE.write_text(str(gesamt))


def status(_args):
    if laeuft():
        print("Zustand: LÄUFT")
    elif ENDE.is_file():
        print(f"Zustand: BEENDET, Exit {ENDE.read_text()} (0 = grün, sonst rot oder Lücken)")
        if teil_datei().is_file():
            print(teil_datei().read_text().rstrip())
    elif LOG.is_file():
        print("Zustand: ABGEBROCHEN (kein Prozess, kein Exit-Code)")
    else:
        print("Zustand: kein Lauf")
    if LOG.is_file():
        print("\n".join(LOG.read_text(errors="replace").splitlines()[-25:]))


def warten(args):
    bis = time.time() + args.minuten * 60
    while laeuft() and time.time() < bis:
        time.sleep(10)
    status(args)


def paket(_args):
    if laeuft():
        sys.exit("colab_bench: Lauf noch aktiv, erst nach dem Ende packen (status / warten).")
    if not LAEUFE.is_dir():
        sys.exit("colab_bench: keine Ergebnisse vorhanden.")
    ziel = BASIS / "ergebnisse.tar.gz"
    with tarfile.open(ziel, "w:gz") as tar:
        tar.add(LAEUFE, arcname="evidence")
        if LOG.is_file():
            tar.add(LOG, arcname="evidence/lauf.log")
    print(f"{ziel} ({ziel.stat().st_size / 2**20:.1f} MiB)")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="aktion", required=True)
    s = sub.add_parser("start")
    s.add_argument("--ref", default="main")
    s.add_argument("--profil", default="max")
    s.add_argument("--teile", default="kompat,bench")
    s.add_argument("--fortsetzen", action="store_true")
    s.add_argument("extra", nargs=argparse.REMAINDER)
    s.set_defaults(fn=start)
    sub.add_parser("_lauf").add_argument("plan")
    sub.choices["_lauf"].set_defaults(fn=lauf)
    k = sub.add_parser("kompat")
    k.add_argument("--aus", required=True)
    k.set_defaults(fn=kompat)
    w = sub.add_parser("warten")
    w.add_argument("--minuten", type=float, default=9)
    w.set_defaults(fn=warten)
    sub.add_parser("status").set_defaults(fn=status)
    sub.add_parser("paket").set_defaults(fn=paket)
    args = ap.parse_args()
    args.fn(args)


if __name__ == "__main__":
    main()
