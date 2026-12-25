#!/usr/bin/env python3
"""Messfehler aus dem Colab-Lauf auf 8d43c9118: Stress-Auswertung, Parser, Qualitaet, Matrix."""
from __future__ import annotations

import importlib.util
import json
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace

_BENCH = Path(__file__).resolve().parents[1] / "bench"
sys.path.insert(0, str(_BENCH))


def _load(name: str, file: str):
    spec = importlib.util.spec_from_file_location(name, _BENCH / file)
    mod = importlib.util.module_from_spec(spec)
    sys.modules[name] = mod
    spec.loader.exec_module(mod)
    return mod


ba = _load("contextra_bench_all_mf2", "bench_all.py")

from bench_lib import testparse  # noqa: E402
from bench_lib.hardware import grade_quality  # noqa: E402

RUN = "     Running tests/arch.rs (target/release/deps/arch-1)\n"
ENDE_OK = "test result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.1s\n"
ENDE_ROT = "test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.1s\n"


def stress_lauf(tmp: Path, ausgabe, targets=None, quelle: str = "", features=()):
    """make_stress mit nachgestelltem Cargo: `ausgabe(cmd)` liefert (rc, Text)."""
    pkgdir = tmp / "pkg"
    (pkgdir / "tests").mkdir(parents=True)
    (pkgdir / "tests" / "arch.rs").write_text(quelle)
    targets = targets or [{"name": "arch", "kind": ["test"], "req": []}]
    ctx = SimpleNamespace(
        pkgs={"demo": {"name": "demo", "dir": pkgdir, "features": set(features), "targets": targets}},
        args=SimpleNamespace(jobs=1, stress_fast_build=False, stress_runner="cargo", include_ignored=True,
                             stress_runs=1, core_stress_runs=0, timeout_faktor=1),
        env={}, root=tmp, ncpu=2, smoke=False, outdir=tmp / "out", target_dir=tmp / "target", mem_limit_mb=1024,
        prof={"stress_runs": 1, "core_stress_runs": 1, "ignored": True},
    )

    def fake(cmd, cwd, env, fh, timeout, **kw):
        rc, text = ausgabe(cmd)
        fh.write(text)
        fh.flush()
        r = ba.Res()
        r.rc = rc
        return r

    alt = ba.run_proc, ba._invoke_run_proc, ba._check_run_aborts
    ba.run_proc = fake
    ba._invoke_run_proc = lambda ctx_, *a, **kw: fake(*a, **kw)
    ba._check_run_aborts = lambda r, ctx_: None
    try:
        step = ba.Step("stress", "stress__demo")
        step.log = str(tmp / "step.log")
        status, detail = ba.make_stress("demo")(ctx, step)
    finally:
        ba.run_proc, ba._invoke_run_proc, ba._check_run_aborts = alt
    zeilen = [r for _, rr in ba.get_data(ctx.outdir, "flake") for r in rr]
    return status, detail, step, zeilen


def nur_ign_rot(name: str):
    def ausgabe(cmd):
        if "--no-run" in cmd:
            return 0, ""
        if "--include-ignored" in cmd:
            return 101, RUN + f"test a ... ok\ntest {name} ... FAILED\n" + ENDE_ROT
        return 0, RUN + f"test a ... ok\ntest {name} ... ignored, offen\n" + ENDE_OK
    return ausgabe


class NurIgnRotTest(unittest.TestCase):
    def test_nur_im_ign_lauf_rot_wird_gezaehlt(self):
        with tempfile.TemporaryDirectory() as d:
            status, detail, step, zeilen = stress_lauf(Path(d), nur_ign_rot("teuer"))
        self.assertEqual(status, "FAIL")
        self.assertEqual(step.metrics["rot"], 1, detail)
        self.assertEqual([(z[2], z[4]) for z in zeilen], [("teuer", "rot")])

    def test_aggregat_zaehlt_ign_rot_und_ign_flake(self):
        with tempfile.TemporaryDirectory() as d:
            data = Path(d) / "data"
            data.mkdir()
            for label, tests in (("par_1", [["b", "nur_ign", "ignored"], ["b", "wackelt", "ok"]]),
                                 ("ign", [["b", "nur_ign", "FAILED"], ["b", "wackelt", "FAILED"]])):
                (data / f"stress_run__demo__{label}.json").write_text(json.dumps(
                    {"crate": "demo", "label": label.replace("_", "#"), "clean": False, "tests": tests}))
            info = ba.rebuild_crate_stress_aggregates(Path(d), "demo")
        self.assertEqual((info["rot"], info["flaky"]), (1, 1))


class AbsichtRotTest(unittest.TestCase):
    QUELLE = '#[test]\n#[ignore = "V1: Scanner-Treffer"]\nfn v0_red_beispiel() {}\n'

    def test_bekannt_rot_ist_sichtbar_aber_kein_fehler(self):
        with tempfile.TemporaryDirectory() as d:
            status, detail, step, zeilen = stress_lauf(Path(d), nur_ign_rot("v0_red_beispiel"), quelle=self.QUELLE)
        self.assertEqual(status, "PASS", detail)
        self.assertEqual([z[4] for z in zeilen], ["absicht-rot"])
        self.assertIn("v0_red_beispiel", detail)
        self.assertEqual(step.metrics["absicht_rot"], 1)

    def test_bekannt_rot_deckt_keinen_abbruch_zu(self):
        def ausgabe(cmd):
            rc, text = nur_ign_rot("v0_red_beispiel")(cmd)
            if "--include-ignored" in cmd:
                text += "     Running tests/zwei.rs (target/release/deps/zwei-1)\nerror: test failed\n"
            return rc, text
        with tempfile.TemporaryDirectory() as d:
            status, detail, _, _ = stress_lauf(Path(d), ausgabe, quelle=self.QUELLE)
        self.assertEqual(status, "FAIL", detail)


class ParserTest(unittest.TestCase):
    def test_testausgabe_zwischen_name_und_ergebnis(self):
        text = (RUN + "test d::a ... UNGEPRUEFT a: neon\nUNGEPRUEFT a: neon-dotprod\nok\n"
                "test d::b - should panic ... ok\ntest d::c ... ok\n" + ENDE_OK)
        tests, _, offen = ba.parse_tests(text)
        self.assertEqual([(t, s) for _, t, s in tests], [("d::a", "ok"), ("d::b", "ok"), ("d::c", "ok")])
        self.assertIsNone(offen)


class FallbackUrsacheTest(unittest.TestCase):
    def test_meldet_die_erste_ursache_statt_des_folgefehlers(self):
        targets = [{"name": "demo", "kind": ["lib"], "req": []},
                   {"name": "fault", "kind": ["test"], "req": ["fault-injection"]}]

        def ausgabe(cmd):
            if "--features" not in cmd and "fault" in cmd:
                return 101, "error: target `fault` in package `demo` requires the features: `fault-injection`\n"
            return 101, "error: method `x` is never used\nerror: could not compile `demo` (lib) due to 1 previous error\n"

        with tempfile.TemporaryDirectory() as d:
            status, detail, _, _ = stress_lauf(Path(d), ausgabe, targets=targets, features=["fault-injection"])
        self.assertEqual(status, "FAIL")
        self.assertIn("method `x` is never used", detail)
        self.assertNotIn("requires the features", detail)


class UngeprueftTest(unittest.TestCase):
    def test_unlesbarer_turbo_ist_keine_stoerung(self):
        q, gruende, _ = grade_quality({"amd_boost": None, "intel_no_turbo": None},
                                      is_durability=False, durability_valid=True)
        self.assertEqual(q, "UNGEPRUEFT")
        step = ba.Step("bench", "bench__x")
        step.status, step.quality, step.quality_reasons = "PASS", q, gruende
        x = {"step": "bench__x", "flags": []}
        ba.apply_step_quality([x], [step])
        text = " | ".join(x["flags"])
        self.assertIn("Turbo-Zustand nicht lesbar", text)
        self.assertNotIn("Drosselung", text)
        self.assertEqual(ba.belastbar(x), "eingeschraenkt")

    def test_echte_stoerung_bleibt_degraded_mit_grund(self):
        q, gruende, _ = grade_quality({"amd_boost": None, "intel_no_turbo": None, "load_before": 2.0},
                                      is_durability=False, durability_valid=True)
        self.assertEqual(q, "DEGRADED")
        self.assertTrue(any("Host-Last" in g for g in gruende))


class MatrixTest(unittest.TestCase):
    def test_features_einzeln_vertraegt_sich_mit_locked(self):
        cb = _load("contextra_colab_mf2", "colab_bench.py")
        cmd = dict((m[0], m[1]) for m in cb.MATRIX)["features-einzeln"]
        self.assertIn("--locked", cmd)
        self.assertNotIn("--no-dev-deps", cmd)


if __name__ == "__main__":
    unittest.main()
