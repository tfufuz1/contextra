"""Gezielte Tests fuer die Ueberarbeitung von tools/bench/bench_all.py (Uebernacht-Laeufe)."""

from __future__ import annotations

import csv
import importlib.util
import json
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace

_BENCH_DIR = Path(__file__).resolve().parents[1] / "bench"
if str(_BENCH_DIR) not in sys.path:
    sys.path.insert(0, str(_BENCH_DIR))
_SPEC = importlib.util.spec_from_file_location("contextra_bench_all_overnight", _BENCH_DIR / "bench_all.py")
assert _SPEC and _SPEC.loader
runner = importlib.util.module_from_spec(_SPEC)
sys.modules[_SPEC.name] = runner
_SPEC.loader.exec_module(runner)

from bench_lib import hygiene  # noqa: E402


def _mock_ctx(base: Path) -> SimpleNamespace:
    repo = base / "repo"
    outdir = base / "out"
    (outdir / "logs").mkdir(parents=True, exist_ok=True)
    repo.mkdir(parents=True, exist_ok=True)
    args = SimpleNamespace(
        profil="auto",
        repeat=None,
        native=False,
        no_overflow_checks=False,
        tune=False,
        allow_dirty_env=False,
        quiet_wait_min=0,
        fsync_min_us=20.0,
        jobs=None,
        data_dir=None,
        max_minuten=None,
    )
    meta = {
        "commit": "abc1234",
        "commit_date": "2026-12-24",
        "branch": "main",
        "dirty": False,
        "lock_sha256": "deadbeef12345678",
        "host": "linux",
        "cpu": "test-cpu",
        "rustc": "rustc 1.89.0",
        "start": "2026-12-24T00:00:00+00:00",
        "duration_min": 1.0,
        "argv": "bench_all.py --profil auto",
    }
    return SimpleNamespace(
        root=repo,
        outdir=outdir,
        target_dir=repo / "target",
        data_dir=base / "data",
        args=args,
        prof=runner.PROFILES["standard"],
        profile_name="standard",
        profile_reasons=[],
        ncpu=4,
        smoke=False,
        env_invalid=[],
        durability_valid=True,
        gate_blocked=False,
        fsync={},
        meta=meta,
        pkgs={},
        env={},
        telemetry_rows=[],
    )


class OvernightFixesTest(unittest.TestCase):
    def test_standard_profile_meets_min_repeats(self):
        self.assertGreaterEqual(runner.PROFILES["standard"]["repeat"], hygiene.MIN_REPEATS)
        self.assertIsNone(hygiene.repetition_gate(runner.PROFILES["standard"]["repeat"]))

    def test_stale_graph_crate_removed_from_lists(self):
        self.assertNotIn("graph", runner.STRESS_PRIORITY)
        self.assertNotIn("graph", runner.TSAN_CRATES)

    def test_criterion_collect_reads_mad_ns(self):
        with tempfile.TemporaryDirectory() as td:
            est_dir = Path(td) / "grp" / "case" / "new"
            est_dir.mkdir(parents=True)
            (est_dir / "estimates.json").write_text(
                json.dumps(
                    {
                        "mean": {"point_estimate": 100.0, "confidence_interval": {"lower_bound": 90.0, "upper_bound": 110.0}},
                        "median": {"point_estimate": 98.0},
                        "std_dev": {"point_estimate": 5.0},
                        "median_abs_dev": {"point_estimate": 3.5},
                    }
                ),
                encoding="utf-8",
            )
            rows = runner.criterion_collect(Path(td), "bench__store__wal_bench")
            self.assertEqual(len(rows), 1)
            self.assertEqual(rows[0]["mad_ns"], 3.5)

    def test_load_telemetry_rows_filters_rerun_steps(self):
        with tempfile.TemporaryDirectory() as td:
            out = Path(td)
            runner.write_csv_atomic(
                out / "telemetry.csv",
                ["schritt", "status", "qualitaet"],
                [
                    ["bench__a", "PASS", "CLEAN"],
                    ["bench__b", "FAIL", "INVALID"],
                    ["bench__c", "PASS", "DEGRADED"],
                ],
            )
            kept = runner.load_telemetry_rows(out, skip_steps={"bench__b"})
            self.assertEqual([r[0] for r in kept], ["bench__a", "bench__c"])

    def test_write_reports_exports_extra_csvs_and_resolved_profile(self):
        with tempfile.TemporaryDirectory() as td:
            ctx = _mock_ctx(Path(td))
            runner.put_data(
                ctx.outdir,
                "custom_bench",
                "bench__store__contention_bench",
                [{"step": "bench__store__contention_bench", "case": "w1_r4", "metrik": "p99_ns", "wert": 1234, "einheit": "ns"}],
            )
            runner.put_data(
                ctx.outdir,
                "slowest_tests",
                "stress__store",
                [["contextra-store", "core::slow_test", 12.5]],
            )
            runner.put_data(
                ctx.outdir,
                "unsafe_audit",
                "unsafe_audit",
                {
                    "sys": {
                        "crate": "contextra-sys",
                        "short": "sys",
                        "is_allowed_island": True,
                        "root_forbid_unsafe": False,
                        "prod_unsafe": 2,
                        "test_unsafe": 1,
                        "missing_safety": [],
                    }
                },
            )
            s = runner.Step("setup", "env")
            s.status = "PASS"
            runner.write_reports(ctx, [s], ctx.meta, final=True)

            summary = (ctx.outdir / "summary.md").read_text(encoding="utf-8")
            self.assertIn("Profil `standard` (angefordert: `auto`)", summary)

            res = json.loads((ctx.outdir / "results.json").read_text(encoding="utf-8"))
            self.assertIn("summary", res)
            self.assertEqual(res["summary"]["status_counts"]["PASS"], 1)

            for fname in ("custom_bench.csv", "slowest_tests.csv", "unsafe_audit.csv"):
                p = ctx.outdir / fname
                self.assertTrue(p.is_file(), f"{fname} fehlt")
                with open(p, encoding="utf-8") as fh:
                    rows = list(csv.reader(fh))
                self.assertEqual(len(rows), 2)

    def test_expand_plan_wires_custom_bench_and_toml_syntax_gate(self):
        with tempfile.TemporaryDirectory() as td:
            base = Path(td)
            repo = base / "repo"
            pkg_dir = repo / "crates" / "demo"
            (pkg_dir / "benches").mkdir(parents=True)
            (pkg_dir / "Cargo.toml").write_text('[[bench]]\nname = "custom_b"\nharness = false\n', encoding="utf-8")
            custom_src = pkg_dir / "benches" / "custom_b.rs"
            custom_src.write_text("fn main() {}\n", encoding="utf-8")
            ctx = _mock_ctx(base)
            ctx.args.only = None
            ctx.args.bench = None
            ctx.args.filter = None
            ctx.args.no_fix_manifests = False
            ctx.args.no_adaptive_repeat = False
            ctx.args.budget_file = None
            ctx.args.baseline = None
            ctx.args.save_baseline = None
            ctx.args.core_stress_runs = None
            ctx.args.stress_runs = None
            ctx.args.include_ignored = False
            ctx.args.loom_preemptions = None
            ctx.args.fuzz_sekunden = None
            ctx.args.stress_runner = "cargo"
            ctx.fine_grained = True
            ctx.mem_limit_mb = 4096.0
            ctx.pkgs = {
                "demo": {
                    "name": "demo",
                    "dir": pkg_dir,
                    "features": set(),
                    "targets": [{"name": "custom_b", "kind": ["bench"], "req": [], "src": str(custom_src)}],
                }
            }
            steps = runner.expand_plan(ctx, {"build", "check", "bench"}, apply=False)
            by_name = {s.name: s for s in steps}
            self.assertIn("gate_toml_syntax", by_name)
            self.assertIn("bench__demo__custom_b", by_name)
            self.assertIsNotNone(by_name["bench__demo__custom_b"].py)


if __name__ == "__main__":
    unittest.main()
