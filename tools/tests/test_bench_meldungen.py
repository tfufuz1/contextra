"""Meldungen des Messwerkzeugs: nichts Leeres, Ungueltiges oder Fehlendes darf PASS werden (Befunde 4-10)."""

import importlib.util
import json
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

_BENCH = Path(__file__).resolve().parents[1] / "bench"
_SPEC = importlib.util.spec_from_file_location("contextra_bench_all_meld", _BENCH / "bench_all.py")
runner = importlib.util.module_from_spec(_SPEC)
sys.modules[_SPEC.name] = runner
_SPEC.loader.exec_module(runner)
sys.path.insert(0, str(Path(__file__).resolve().parent))
from test_bench_runner import _make_mock_ctx  # noqa: E402


def _ctx(td):
    return SimpleNamespace(outdir=Path(td), args=SimpleNamespace(min_queries=10, min_recall=0.9), smoke=False)


def _r1_bericht(**over):
    d = {"docs": 10, "wal_rest_bytes": 5, "r1_confirmed": False, "invalid_reasons": [],
         "metrics": [{"name": "bm25_p95", "value": 1.5}]}
    d.update(over)
    return d


class R1AuswertungTest(unittest.TestCase):
    def _lauf(self, bericht):
        with tempfile.TemporaryDirectory() as td:
            out = Path(td) / "r1.json"
            out.write_text(json.dumps(bericht), encoding="utf-8")
            s = runner.Step("harness", "harness_r1_measure", env={"_R1_OUT": str(out)})
            runner.post_r1_measure(s, "", _ctx(td), 0)
            return s

    def test_ungueltiger_lauf_ist_fail(self):
        s = self._lauf(_r1_bericht(invalid_reasons=["Host gedrosselt"]))
        self.assertTrue(s.force_fail)
        self.assertIn("UNGUELTIG", s.detail)
        self.assertIn("gedrosselt", s.detail)

    def test_r1_confirmed_fehlt_ist_fail(self):
        bericht = _r1_bericht()
        del bericht["r1_confirmed"]
        self.assertTrue(self._lauf(bericht).force_fail)

    def test_invalid_reasons_fehlt_ist_fail(self):
        bericht = _r1_bericht()
        del bericht["invalid_reasons"]
        self.assertTrue(self._lauf(bericht).force_fail)

    def test_gueltig_aber_nicht_r1_bleibt_ohne_fail_und_wird_vermerkt(self):
        s = self._lauf(_r1_bericht())
        self.assertFalse(s.force_fail)
        self.assertIn("NICHT R1-bestaetigt", s.detail)
        self.assertEqual(s.metrics["r1_confirmed"], 0)


class RetrievalTotalQueriesTest(unittest.TestCase):
    def _synthetic(self, doc):
        with tempfile.TemporaryDirectory() as td:
            res = Path(td) / "benchmarks" / "results"
            res.mkdir(parents=True)
            (res / "szenario.json").write_text(json.dumps(doc), encoding="utf-8")
            s = runner.Step("harness", "harness_synthetisch", cwd=Path(td))
            s.t0 = 0.0  # Datei ist neuer als der Lauf
            runner.post_synthetic(s, "", _ctx(td), 0)
            return s

    def test_total_queries_null_ist_fail(self):
        s = self._synthetic({"szenario_a": {"total_queries": 0, "recall_at_10": 0.0}})
        self.assertTrue(s.force_fail)
        self.assertIn("total_queries=0", s.detail)

    def test_total_queries_fehlt_ist_fail(self):
        self.assertTrue(self._synthetic({"szenario_a": {"recall_at_10": 0.9}}).force_fail)

    def test_ausreichende_stichprobe_bleibt_ohne_fail(self):
        s = self._synthetic({"szenario_a": {"total_queries": 50, "recall_at_10": 0.9}})
        self.assertFalse(s.force_fail)


class HarnessProbeTest(unittest.TestCase):
    def test_fehlendes_binary_rc127_ist_fail(self):
        with tempfile.TemporaryDirectory() as td:
            ctx = SimpleNamespace(root=Path(td), target_dir=Path(td) / "target", env={})
            s = runner.Step("harness", "harness_cli_probe")
            s.log = str(Path(td) / "probe.log")
            with mock.patch.object(runner, "capture", return_value=(127, "", "No such file")):
                status, detail = runner.step_harness_probe(ctx, s)
            self.assertEqual(status, "FAIL")
            self.assertIn("rc 127", detail)


class OhneMetrikTest(unittest.TestCase):
    def test_ohne_filter_ist_fail(self):
        ctx = SimpleNamespace(args=SimpleNamespace(filter=None))
        status, detail = runner.ohne_metrik(ctx, "ohne Criterion")
        self.assertEqual(status, "FAIL")
        self.assertIn("kein --filter", detail)

    def test_mit_nutzerfilter_bleibt_info(self):
        ctx = SimpleNamespace(args=SimpleNamespace(filter="wal"))
        status, _ = runner.ohne_metrik(ctx, "ohne Criterion")
        self.assertEqual(status, "INFO")


class OnlyLuckenTest(unittest.TestCase):
    def _plan(self, only):
        with tempfile.TemporaryDirectory() as td:
            ctx = _make_mock_ctx(Path(td), Path(td) / "repo")
            ctx.pkgs = {"contextra-store": {"dir": Path(td), "features": set(), "targets": []}}
            ctx.args.only = only
            ctx.args.bench = None
            ctx.args.filter = None
            ctx.args.deep = False
            ctx.args.no_deep = True
            ctx.args.include_ignored = False
            ctx.args.stress_runs = 1
            ctx.args.core_stress_runs = 1
            ctx.args.fuzz_sekunden = 5
            ctx.args.loom_preemptions = 2
            ctx.args.min_queries = 10
            ctx.args.min_recall = 0.5
            ctx.args.no_fix_manifests = True
            ctx.args.stress_runner = "cargo"
            ctx.args.budget_file = None
            ctx.smoke = False
            ctx.prof = {"repeat": 1, "ladder": [(1000, 1000, 128)], "smoke": False}
            return runner.expand_plan(ctx, {"harness"}, apply=False)

    def test_nicht_gewaehlte_harness_schritte_sind_skipped_mit_grund(self):
        steps = {s.name: s for s in self._plan("store")}
        for nm in ("harness_build", "harness_storebench", "harness_synthetisch", "harness_r1_measure",
                   "harness_scale__1000", "storebench_build"):
            self.assertIn(nm, steps, nm)
            self.assertIn("--only", steps[nm].skip_grund, nm)

    def test_ohne_only_gibt_es_keine_luecke(self):
        steps = {s.name: s for s in self._plan(None)}
        self.assertEqual(steps["harness_storebench"].skip_grund, "")

    def test_run_step_protokolliert_skipped(self):
        with tempfile.TemporaryDirectory() as td:
            ctx = _make_mock_ctx(Path(td), Path(td) / "repo")
            ctx.cargo_ok = True
            s = runner.Step("harness", "harness_storebench", cargo=False)
            s.skip_grund = "--only ohne storebench: nicht gemessen"
            s.log = str(Path(td) / "x.log")
            runner.run_step(s, 0, ctx, {})
            self.assertEqual(s.status, "SKIPPED")
            self.assertIn("--only", s.detail)


class TuneRueckgabeTest(unittest.TestCase):
    def test_fehlgeschlagenes_schreiben_wird_gemeldet_und_nicht_gemerkt(self):
        ctx = SimpleNamespace(tuned=[])
        with mock.patch.object(runner, "privileged", return_value=["sh", "-c"]), \
             mock.patch.object(runner.subprocess, "run", return_value=SimpleNamespace(returncode=1)):
            err = runner._sysfs_setzen(ctx, "echo 1 > /x", "echo 0 > /x")
        self.assertIn("rc=1", err)
        self.assertEqual(ctx.tuned, [])

    def test_ohne_root_wird_gemeldet(self):
        ctx = SimpleNamespace(tuned=[])
        with mock.patch.object(runner, "privileged", return_value=None):
            self.assertIn("root", runner._sysfs_setzen(ctx, "echo 1 > /x", "echo 0 > /x"))

    def test_erfolg_wird_zum_zuruecksetzen_gemerkt(self):
        ctx = SimpleNamespace(tuned=[])
        with mock.patch.object(runner, "privileged", return_value=["sh", "-c"]), \
             mock.patch.object(runner.subprocess, "run", return_value=SimpleNamespace(returncode=0)):
            self.assertIsNone(runner._sysfs_setzen(ctx, "echo 1 > /x", "echo 0 > /x"))
        self.assertEqual(ctx.tuned, [("sh", "echo 0 > /x")])

    def test_untune_meldet_fehlschlag(self):
        ctx = SimpleNamespace(tuned=[("sh", "echo 0 > /x")])
        with mock.patch.object(runner, "privileged", return_value=["sh", "-c"]), \
             mock.patch.object(runner.subprocess, "run", return_value=SimpleNamespace(returncode=1)):
            fehler = runner.untune(ctx)
        self.assertEqual(len(fehler), 1)
        self.assertIn("rc=1", fehler[0])
        self.assertEqual(ctx.tuned, [])


if __name__ == "__main__":
    unittest.main()
