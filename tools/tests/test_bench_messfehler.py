"""Messfehler der Messkette: nichts Rotes, Altes oder Leeres darf als Messwert gelten."""

import csv
import importlib.util
import json
import re
import sys
import tempfile
import unittest
from unittest import mock
from pathlib import Path
from types import SimpleNamespace

_ROOT = Path(__file__).resolve().parents[2]
_BENCH = _ROOT / "tools" / "bench"
sys.path.insert(0, str(_BENCH))
sys.path.insert(0, str(Path(__file__).resolve().parent))


def _load(name: str, file: str):
    spec = importlib.util.spec_from_file_location(name, _BENCH / file)
    mod = importlib.util.module_from_spec(spec)
    sys.modules[name] = mod
    spec.loader.exec_module(mod)
    return mod


runner = _load("contextra_bench_all_mf", "bench_all.py")
import bench_lib  # noqa: E402

micro = _load("bench_micro_mf", "bench_micro.py")
scale = _load("bench_scale_mf", "bench_scale.py")
verify = _load("bench_verify_mf", "bench_verify.py")
colab = _load("colab_bench_mf", "colab_bench.py")


def step(name="bench__store__wal", status="PASS", group="bench"):
    s = runner.Step(group, name)
    s.status = status
    return s


def criterion_row(step_name, run, median=1000.0):
    return dict(step=step_name, benchmark="append", run=run, mean_ns=median, median_ns=median, std_ns=1.0,
                mad_ns=1.0, ci_low_ns=median, ci_high_ns=median, tp_elems=None, tp_bytes=None)


class RoteSchritteTest(unittest.TestCase):
    def _agg(self, status, smoke=False):
        with tempfile.TemporaryDirectory() as td:
            out = Path(td)
            runner.put_data(out, "bench", "bench__store__wal",
                            [criterion_row("bench__store__wal", r) for r in (1, 2, 3)])
            s = step(status=status)
            s.quality = "CLEAN"
            return runner.aggregate_bench(out, [s], smoke=smoke)

    def test_zeilen_roter_schritte_sind_nicht_belastbar(self):
        for status in ("FAIL", "PARTIAL", "TIMEOUT", "ABGEBROCHEN", "SKIPPED", "PENDING"):
            agg = self._agg(status)
            self.assertEqual(runner.belastbar(agg[0]), "nein", status)
        self.assertEqual(runner.belastbar(self._agg("PASS")[0]), "ja")

    def test_smoke_ist_nie_belastbar(self):
        self.assertEqual(runner.belastbar(self._agg("PASS", smoke=True)[0]), "nein")

    def test_build_rot_wird_oben_gemeldet(self):
        banner = runner.red_build_banner([step("build__store__wal_bench", "FAIL", "build")])
        self.assertIn("BUILD ROT", " ".join(banner))
        self.assertIn("build__store__wal_bench", " ".join(banner))
        self.assertEqual(runner.red_build_banner([step("build__x__y", "PASS", "build")]), [])

    def test_schlechtester_recall_zaehlt(self):
        rows = [("bench__v__h", [{"label": "ef=10", "k": 10, "recall": 0.5, "lauf": 1},
                                 {"label": "ef=10", "k": 10, "recall": 0.9, "lauf": 2}])]
        self.assertEqual(runner.worst_recalls(rows), [["bench__v__h", "ef=10", 10, 0.5]])

    def test_auswertungsfehler_macht_den_schritt_rot(self):
        s = step()

        def kaputt(*_):
            raise KeyError("ndcg_at_10")

        self.assertFalse(runner.apply_post(s, "Auswertung", kaputt, s, "", None, 0))
        self.assertTrue(s.force_fail)
        self.assertIn("KeyError", s.detail)


class AlteAusgabenTest(unittest.TestCase):
    def test_uebersprungener_schritt_hinterlaesst_keine_alten_zahlen(self):
        with tempfile.TemporaryDirectory() as td:
            out = Path(td)
            (out / "logs").mkdir()
            runner.put_data(out, "bench", "bench__store__wal", [criterion_row("bench__store__wal", 1)])
            runner.put_data(out, "scale", "bench__store__wal", {"intervals": []})
            crit = out / "criterion" / "x" / "run1"
            crit.mkdir(parents=True)
            results = out / "harness" / "work" / "benchmarks" / "results"
            results.mkdir(parents=True)
            (results / "beir_results.json").write_text("{}")
            sj = out / "harness" / "scale.json"
            sj.write_text("{}")
            s = runner.Step("harness", "bench__store__wal", crit_base=out / "criterion" / "x",
                            cwd=out / "harness" / "work", env={"_SCALE_OUT": str(sj)}, dep="build__rot")
            ctx = SimpleNamespace(outdir=out, args=SimpleNamespace(resume="x"), cargo_ok=None)
            runner.run_step(s, 0, ctx, {"build__rot": step("build__rot", "FAIL", "build")})
            self.assertEqual(s.status, "SKIPPED")
            self.assertEqual(runner.get_data(out, "bench"), [])
            self.assertEqual(runner.get_data(out, "scale"), [])
            for p in (crit, results, sj):
                self.assertFalse(p.exists(), str(p))

    def test_feingranulare_fortsetzung_behaelt_ihren_fortschritt(self):
        with tempfile.TemporaryDirectory() as td:
            out = Path(td)
            runner.put_data(out, "bench", "bench__store__wal", [criterion_row("bench__store__wal", 1)])
            runner.put_data(out, "fine_bench_progress", "bench__store__wal", {"completed": []})
            s = step()
            runner.purge_step_outputs(s, SimpleNamespace(outdir=out, args=SimpleNamespace(resume="x")))
            self.assertEqual(len(runner.get_data(out, "bench")), 1)


class LeereErgebnisseTest(unittest.TestCase):
    def _ctx(self, td):
        return SimpleNamespace(outdir=Path(td), args=SimpleNamespace(min_recall=0.9), smoke=False)

    def test_ann_ohne_kennzahlen(self):
        s = step("harness_ann_synthetisch", group="harness")
        runner.post_ann(s, "nichts", None, 0)
        self.assertTrue(s.force_fail)

    def test_synthetisch_ohne_ergebnisdateien(self):
        with tempfile.TemporaryDirectory() as td:
            s = runner.Step("harness", "harness_synthetisch", cwd=Path(td))
            runner.post_synthetic(s, "", self._ctx(td), 0)
            self.assertTrue(s.force_fail)

    def test_r1_ohne_metriken(self):
        with tempfile.TemporaryDirectory() as td:
            out = Path(td) / "r1.json"
            out.write_text(json.dumps({"docs": 10, "metrics": []}))
            s = runner.Step("harness", "harness_r1_measure", env={"_R1_OUT": str(out)})
            runner.post_r1_measure(s, "", self._ctx(td), 0)
            self.assertTrue(s.force_fail)

    def test_storebench_ok_ohne_median_oder_crashfelder_ist_nicht_gemessen(self):
        leer = {"status": "ok", "data": {}}
        ok = {"status": "ok", "data": {"median": 0.0}}
        with tempfile.TemporaryDirectory() as td:
            out = Path(td) / "sb.json"
            for erasure, crash in ((leer, {"status": "ok", "data": {"lost_acked_writes": 0, "partial_states": 0,
                                                                   "open_failures": 0, "total_acked_writes": 500}}),
                                   (ok, leer)):
                out.write_text(json.dumps({"repeats": 5, "contextra": {
                    "cold_start_total_ms": ok, "search_1t_p50_ms": ok, "write_docs_per_sec": ok,
                    "erasure_hits": erasure, "search_under_load": {"status": "ok", "data": {}}, "crash": crash}}))
                s = runner.Step("harness", "harness_storebench", env={"_STOREBENCH_OUT": str(out)})
                runner.post_storebench(s, "", self._ctx(td), 0)
                self.assertTrue(s.force_fail, s.detail)
                self.assertIn("nicht gemessen", s.detail)


class GateUndKonfigurationTest(unittest.TestCase):
    def test_zero_panic_verbietet_dieselben_lints_wie_claude_md(self):
        line = next(ln for ln in (_ROOT / "CLAUDE.md").read_text(encoding="utf-8").splitlines()
                    if ln.startswith("cargo clippy --workspace --lib --bins"))
        self.assertEqual(sorted(runner.ZERO_PANIC_LINTS), sorted(re.findall(r"-F (clippy::\w+)", line)))

    def test_kaputte_oder_fehlende_budgetdatei_ist_kein_stiller_vorgabewert(self):
        with tempfile.TemporaryDirectory() as td:
            kaputt = Path(td) / "budget.json"
            kaputt.write_text("{ kaputt")
            for f in (kaputt, Path(td) / "fehlt.json"):
                ctx = SimpleNamespace(root=Path(td), args=SimpleNamespace(budget_file=str(f)))
                with self.assertRaises(ValueError):
                    runner.load_budgets(ctx)

    def test_stress_ohne_lto_nutzt_eigenes_target(self):
        ctx = SimpleNamespace(target_dir=Path("/t"))
        env = runner.stress_isolation_env(ctx, {}, True)
        self.assertEqual(env["CARGO_TARGET_DIR"], str(Path("/t") / "stress-fast"))
        self.assertEqual(env["CARGO_PROFILE_RELEASE_LTO"], "off")
        self.assertNotIn("CARGO_TARGET_DIR", runner.stress_isolation_env(ctx, {}, False))


HEADER = ["crate", "step", "benchmark", "median_ns", "mad_ns", "cv_pct", "belastbar"]


def lauf(base: Path, name: str, rows, **meta):
    d = base / name
    d.mkdir()
    if rows is not None:
        with open(d / "bench_results.csv", "w", newline="") as fh:
            w = csv.writer(fh)
            w.writerow(HEADER)
            w.writerows([["store", "s", b, m, 1, 1, "ja"] for b, m in rows])
    if meta:
        (d / "results.json").write_text(json.dumps({"meta": meta}))
    return d


class VergleichTest(unittest.TestCase):
    META = dict(host="h1", cpu="c1", rustc="rustc 1.89.0", profil="max")

    def _beide(self, td, a, b):
        return runner.compare_runs(a, b), bench_lib.compare_bench_runs(a, b)[0]

    def test_fehlender_lauf_ist_fehler(self):
        with tempfile.TemporaryDirectory() as td:
            base = Path(td)
            a = lauf(base, "a", [("x", 100)])
            b = lauf(base, "b", None)
            self.assertEqual(self._beide(td, a, b), (2, 2))

    def test_keine_gemeinsamen_benchmarks_ist_fehler(self):
        with tempfile.TemporaryDirectory() as td:
            base = Path(td)
            a = lauf(base, "a", [("x", 100)])
            b = lauf(base, "b", [("y", 100)])
            self.assertEqual(self._beide(td, a, b), (2, 2))

    def test_andere_maschine_oder_profil_wird_abgelehnt(self):
        for key in ("host", "cpu", "rustc", "profil"):
            with tempfile.TemporaryDirectory() as td:
                base = Path(td)
                a = lauf(base, "a", [("x", 100)], **self.META)
                b = lauf(base, "b", [("x", 100)], **dict(self.META, **{key: "anders"}))
                self.assertEqual(self._beide(td, a, b), (2, 2), key)

    def test_fehlende_benchmarks_werden_gemeldet(self):
        with tempfile.TemporaryDirectory() as td:
            base = Path(td)
            a = lauf(base, "a", [("x", 100), ("weg", 100)], **self.META)
            b = lauf(base, "b", [("x", 100), ("neu", 100)], **self.META)
            rc_all, rc_stats = self._beide(td, a, b)
            self.assertEqual((rc_all, rc_stats), (0, 0))
            text = (b / "vergleich.md").read_text(encoding="utf-8")
            self.assertIn("store/weg", text)
            self.assertIn("store/neu", text)


def fake_env(mod, **extra):
    """Ersetzt Toolchain, cargo metadata und Geraeteproben: kein Test startet einen Messlauf."""
    patches = dict(
        ensure_local_toolchain=lambda *a, **k: (True, "rustc 1.89.0"),
        load_workspace_metadata=lambda root, env: ({"pkgs": {}, "target_dir": Path(root) / "target"}, ""),
        fsync_probe=lambda *a, **k: {"append": {"median_us": 100.0}},
        fsync_is_effective=lambda *a, **k: (True, ""),
        thermal_cooldown=lambda *a, **k: {},
    )
    patches.update(extra)
    return mock.patch.multiple(mod, **{k: v for k, v in patches.items() if v is not None})


def abbruch(*a, **k):
    raise KeyboardInterrupt


def run_main(mod, argv):
    with mock.patch.object(sys, "argv", ["x"] + argv), mock.patch("builtins.print"):
        return mod.main()


TARGET = dict(short="store", bench="wal_bench", crate="contextra-store", req=[], budget={}, kind="criterion",
              needs_patch=False)
MICRO_STEP = "bench__store__wal_bench"


class MicroLaeufeTest(unittest.TestCase):
    def _env(self, proc):
        return fake_env(micro, discover_targets=lambda *a, **k: [TARGET], run_proc_monitored=proc,
                        load_budgets=lambda root: {"_default": {"timeout_min": 1}})

    def test_abbruch_endet_nicht_mit_null(self):
        with tempfile.TemporaryDirectory() as td, self._env(abbruch):
            self.assertEqual(run_main(micro, ["--root", td, "--out-dir", td + "/o"]), 1)

    def test_fortsetzung_behaelt_die_messwerte_uebernommener_schritte(self):
        with tempfile.TemporaryDirectory() as td, self._env(abbruch):
            out = Path(td) / "o"
            out.mkdir()
            (out / "results.json").write_text(json.dumps({"meta": {"commit": "nogit", "profil": "laptop"}, "steps": [
                {"schritt": MICRO_STEP, "status": "PASS", "quality": "CLEAN", "sekunden": 1, "rss_mb": 1,
                 "detail": "", "log": ""}]}))
            rows = [criterion_row(MICRO_STEP, r) for r in (1, 2, 3)]
            with open(out / "bench_runs.csv", "w", newline="") as fh:
                w = csv.writer(fh)
                w.writerow(["step", "benchmark", "lauf"] + list(micro.RUN_VALUE_COLUMNS))
                w.writerows([[r["step"], r["benchmark"], r["run"]] + [r[c] for c in micro.RUN_VALUE_COLUMNS]
                             for r in rows])
            run_main(micro, ["--root", td, "--resume", str(out)])
            with open(out / "bench_results.csv") as fh:
                got = list(csv.DictReader(fh))
            self.assertEqual([(r["benchmark"], r["laeufe"], r["belastbar"]) for r in got], [("append", "3", "ja")])

    def test_fortsetzung_auf_anderem_commit_wird_abgelehnt(self):
        with tempfile.TemporaryDirectory() as td, self._env(abbruch):
            out = Path(td) / "o"
            out.mkdir()
            (out / "results.json").write_text(json.dumps({"meta": {"commit": "alt1234"}, "steps": []}))
            self.assertEqual(run_main(micro, ["--root", td, "--resume", str(out)]), 1)
            self.assertFalse((out / "env.txt").exists())

    def test_rote_und_smoke_zeilen_sind_nicht_belastbar(self):
        x = {"step": MICRO_STEP, "flags": []}
        ok = [{"schritt": MICRO_STEP, "status": "PASS", "quality": "CLEAN"}]
        self.assertEqual(micro.row_belastbar(x, ok, "laptop"), "ja")
        self.assertEqual(micro.row_belastbar(x, ok, "smoke"), "nein")
        for status in ("PARTIAL", "FAIL", "TIMEOUT"):
            bad = [dict(ok[0], status=status)]
            self.assertEqual(micro.row_belastbar(x, bad, "laptop"), "nein", status)


class ScaleAuswertungTest(unittest.TestCase):
    def _ev(self, kind, td, doc=None, text=""):
        out = Path(td) / "s.json"
        if doc is not None:
            out.write_text(json.dumps(doc))
        return scale.evaluate_run(kind, "harness_x", "PASS", "", Path(td), 0.0, text, out, 200, 0.9)

    def test_leere_ergebnisse_sind_rot(self):
        for kind in ("syn", "ann", "scale"):
            with tempfile.TemporaryDirectory() as td:
                self.assertEqual(self._ev(kind, td)[0], "FAIL", kind)

    def test_scale_befunde_machen_rot(self):
        doc = {"intervals": [{"docs_inserted": 100, "insert_rate_docs_per_sec": 1.0, "search_p50_ns": 1,
                              "search_p95_ns": 2, "search_p99_ns": 3, "rss_bytes": 1048576,
                              "recall_at_10": 0.1, "settled": True, "hybrid_p50_ns": 1, "hybrid_p99_ns": 1}],
               "reopen": {"hits": 1, "recall_at_10": 0.99}}
        with tempfile.TemporaryDirectory() as td:
            status, detail, rows = self._ev("scale", td, doc)
        self.assertEqual(status, "FAIL")
        self.assertIn("Recall@10", detail)
        self.assertEqual(len(rows), 1)

    def test_alte_ausgabe_wird_vor_dem_lauf_entfernt_und_abbruch_ist_rot(self):
        with tempfile.TemporaryDirectory() as td:
            out = Path(td) / "o"
            stale = out / "harness" / "work_syn" / "benchmarks" / "results" / "alt.json"
            stale.parent.mkdir(parents=True)
            stale.write_text("{}")
            calls = []

            def proc(cmd, *a, **k):
                calls.append(cmd)
                if len(calls) == 1:  # Build
                    return SimpleNamespace(rc=0, timeout=False, rss_mb=1.0)
                raise KeyboardInterrupt

            with fake_env(scale, run_proc_monitored=proc):
                rc = run_main(scale, ["--root", td, "--out-dir", str(out), "--only", "synthetic"])
            self.assertEqual(rc, 1)
            self.assertFalse(stale.exists())
            meta = json.loads((out / "results.json").read_text())["meta"]
            self.assertIn("dirty", meta)


class VerifyTest(unittest.TestCase):
    def test_abbruch_endet_nicht_mit_null_und_anderer_stand_wird_abgelehnt(self):
        # Ein Crate genuegt: ohne Crates bricht der Lauf frueher mit Exit 2 ab (leere Auswahl, s. waehle_crates).
        with tempfile.TemporaryDirectory() as td, fake_env(
                verify, load_workspace_metadata=lambda r, e: ({"pkgs": {"contextra-store": {
                    "dir": Path(r) / "s", "features": set(), "targets": []}}, "target_dir": Path(r) / "t"}, ""),
                compute_safe_build_jobs=abbruch, fsync_probe=None, fsync_is_effective=None, thermal_cooldown=None):
            self.assertEqual(run_main(verify, ["--root", td, "--out-dir", td + "/o"]), 1)
            out = Path(td) / "alt"
            out.mkdir()
            (out / "results.json").write_text(json.dumps({"meta": {"commit": "alt1234"}, "steps": []}))
            self.assertEqual(run_main(verify, ["--root", td, "--resume", str(out)]), 1)
            self.assertFalse((out / "env.txt").exists())


class ColabTest(unittest.TestCase):
    def test_spiegel_enthaelt_die_messdaten_fuer_das_fortsetzen(self):
        with tempfile.TemporaryDirectory() as td:
            base = Path(td)
            data = base / "evidence" / "lauf-1" / "bench" / "data" / "bench__x.json"
            data.parent.mkdir(parents=True)
            data.write_text("[]")
            with mock.patch.multiple(colab, DRIVE=base, LAEUFE=base / "evidence", SPIEGEL=base / "spiegel"):
                colab.spiegeln()
            self.assertTrue((base / "spiegel" / "lauf-1" / "bench" / "data" / "bench__x.json").is_file())

    def test_status_nennt_den_exit_code_je_teil(self):
        with tempfile.TemporaryDirectory() as td:
            base = Path(td)
            plan = base / "plan.json"
            plan.write_text(json.dumps([["kompat", [sys.executable, "-c", "raise SystemExit(0)"]],
                                        ["bench", [sys.executable, "-c", "raise SystemExit(1)"]]]))
            with mock.patch.multiple(colab, BASIS=base, REPO=base, LAEUFE=base / "e", LOG=base / "l.log",
                                     PID=base / "l.pid", ENDE=base / "l.exit", DRIVE=base / "kein"), \
                 mock.patch("builtins.print") as out:
                colab.lauf(SimpleNamespace(plan=str(plan)))
                colab.status(None)
            text = "\n".join(str(c.args[0]) for c in out.call_args_list)
            self.assertIn("kompat: Exit 0", text)
            self.assertIn("bench: Exit 1", text)

    def test_notebook_faehrt_die_vollstaendige_messung(self):
        nb = json.loads((_BENCH / "contextra_colab.ipynb").read_text(encoding="utf-8"))
        cells = ["".join(c["source"]) for c in nb["cells"] if c["cell_type"] == "code"]
        for src in cells:
            compile("\n".join("pass" if ln.startswith("!") else ln for ln in src.splitlines()), "zelle", "exec")
        code = "\n".join(ln for src in cells for ln in src.splitlines() if not ln.lstrip().startswith("#"))
        self.assertNotIn("smoke", code)
        for needed in ("'--profil', 'max'", "'--teile', 'kompat,bench'", "'warten'", "check_returncode"):
            self.assertIn(needed, code)


if __name__ == "__main__":
    unittest.main()
