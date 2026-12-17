"""Tests fuer die Gueltigkeit der Messlaeufe: Thermik, Prozessbaum, Medium, Resume, leere Nachweise."""

from __future__ import annotations

import importlib.util
import json
import os
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

_BENCH_DIR = Path(__file__).resolve().parents[1] / "bench"
if str(_BENCH_DIR) not in sys.path:
    sys.path.insert(0, str(_BENCH_DIR))
_SPEC = importlib.util.spec_from_file_location("contextra_bench_all_validity", _BENCH_DIR / "bench_all.py")
assert _SPEC and _SPEC.loader
runner = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(runner)

from bench_lib import proc  # noqa: E402

# Wie cargo nextest: Das Kind laeuft in einer eigenen Prozessgruppe, aber in derselben Sitzung.
_CHILD = (
    "import os,sys,time\n"
    "os.setpgid(0,0)\n"
    "x=bytearray(int(sys.argv[2])*1024*1024)\n"
    "f=open(sys.argv[1],'w')\n"
    "for _ in range(int(sys.argv[3])):\n"
    "  f.write('x'); f.flush(); time.sleep(0.05)\n"
)


def _parent_cmd(tick: Path, mib: int, ticks: int) -> list:
    code = f"import subprocess,sys; subprocess.run([sys.executable,'-c',{_CHILD!r},{str(tick)!r},'{mib}','{ticks}'])"
    return [sys.executable, "-c", code]


def _run(tmp: Path, cmd: list, temp_fn, timeout: float = 30, **kw):
    with (
        mock.patch.object(proc, "read_thermal_sensors", side_effect=lambda: {"cpu_temp_c": temp_fn()}),
        mock.patch.object(proc, "read_meminfo", return_value={"mem_available_mb": 4096.0}),
        open(tmp / "proc.log", "w") as fh,
    ):
        return proc.run_proc_monitored(cmd, tmp, dict(os.environ), fh, timeout, **kw)


class ProcessTreeTest(unittest.TestCase):
    def test_memory_limit_counts_children_in_own_group(self):
        with tempfile.TemporaryDirectory() as t:
            r = _run(Path(t), _parent_cmd(Path(t) / "tick", 150, 100), lambda: 50.0, mem_limit_mb=100)
            self.assertTrue(r.mem_exceeded)

    def test_pause_stops_children_in_own_group(self):
        with tempfile.TemporaryDirectory() as t:
            tick, t0, seen = Path(t) / "tick", time.monotonic(), []

            def temp():
                el = time.monotonic() - t0
                size = tick.stat().st_size if tick.exists() else 0
                seen.append((el, size))
                return 95.0 if 1.5 <= el < 5.5 else 50.0

            r = _run(Path(t), _parent_cmd(tick, 1, 80), temp, thermal_pause_c=90.0, thermal_resume_c=80.0)
            self.assertEqual(r.thermal_pauses, 1)
            hot = [s for el, s in seen if 2.9 <= el < 5.5]
            self.assertGreaterEqual(len(hot), 2)
            self.assertEqual(hot[0], hot[-1], "Kind lief waehrend der Pause weiter")

    def test_timeout_kills_children_in_own_group(self):
        with tempfile.TemporaryDirectory() as t:
            tick = Path(t) / "tick"
            r = _run(Path(t), _parent_cmd(tick, 1, 400), lambda: 50.0, timeout=2)
            self.assertTrue(r.timeout)
            before = tick.stat().st_size
            time.sleep(0.5)
            self.assertEqual(before, tick.stat().st_size, "Kind ueberlebt den Abbruch")


class ThermalPauseTest(unittest.TestCase):
    def test_no_resume_while_still_hot(self):
        with tempfile.TemporaryDirectory() as t:
            r = _run(Path(t), [sys.executable, "-c", "import time; time.sleep(60)"], lambda: 96.0,
                     thermal_pause_c=90.0, thermal_resume_c=80.0, thermal_pause_max_sec=5.0)
            self.assertTrue(r.thermal_abort)
            self.assertEqual(r.thermal_pauses, 1)
            self.assertNotIn("Fortgesetzt", (Path(t) / "proc.log").read_text())

    def test_pause_does_not_consume_timeout(self):
        with tempfile.TemporaryDirectory() as t:
            t0 = time.monotonic()
            r = _run(Path(t), [sys.executable, "-c", "import time\nfor _ in range(20): time.sleep(0.1)"],
                     lambda: 95.0 if time.monotonic() - t0 < 5 else 50.0, timeout=4,
                     thermal_pause_c=90.0, thermal_resume_c=80.0)
            self.assertFalse(r.timeout)
            self.assertEqual(r.rc, 0)
            self.assertGreater(r.thermal_pause_sec, 3.0)


def _ctx(tmp: Path, **kw):
    args = SimpleNamespace(no_cooldown=False, cool_target_c=82.0, cool_wait_sec=90.0, resume=None, fsync_min_us=20.0)
    base = dict(root=tmp, outdir=tmp, data_dir=tmp / "data", args=args, smoke=False, env_invalid=[], durability_valid=True,
                fsync={}, deadline=None, thermal_resume_c=80.0, thermal_abort_c=99.0, telemetry_rows=[], media={})
    base.update(kw)
    return SimpleNamespace(**base)


class ThermalRetryTest(unittest.TestCase):
    def _go(self, tmp, outcomes, cooled=True):
        ctx, step = _ctx(tmp), runner.Step("bench", "bench__store__x", crate="store")
        calls = []

        def fake(s, _i, _c, _b):
            calls.append(1)
            s.log = str(tmp / "x.log")
            Path(s.log).write_text("log")
            res = outcomes[len(calls) - 1]
            if res == "heiss":
                s.status = "ABGEBROCHEN"
                raise runner._ThermalAbort(101.0, 99.0)
            s.status = res

        with mock.patch.object(runner, "run_step", fake), mock.patch.object(runner, "cool_after_abort", return_value=cooled):
            runner.run_step_guarded(step, 0, ctx, {})
        return step, len(calls)

    def test_step_is_repeated_after_cooling(self):
        with tempfile.TemporaryDirectory() as t:
            step, n = self._go(Path(t), ["heiss", "PASS"])
            self.assertEqual((step.status, n, step.metrics["thermik_wiederholungen"]), ("PASS", 2, 1))

    def test_run_continues_when_one_step_stays_too_hot(self):
        with tempfile.TemporaryDirectory() as t:
            step, n = self._go(Path(t), ["heiss"] * 5)
            self.assertEqual((step.status, n), ("ABGEBROCHEN", runner.THERMAL_RETRIES + 1))

    def test_run_stops_when_device_does_not_cool(self):
        with tempfile.TemporaryDirectory() as t, self.assertRaises(runner._ThermalAbort):
            self._go(Path(t), ["heiss", "PASS"], cooled=False)


class MediumTest(unittest.TestCase):
    def test_tmpfs_invalidates_every_persistent_measurement(self):
        with tempfile.TemporaryDirectory() as t:
            for group, name, crate in (("bench", "bench__bench__competitive_kv", "bench"),
                                       ("bench", "bench__store__wal_bench", "store"),
                                       ("harness", "harness_scale__30000", "bench")):
                s = runner.Step(group, name, crate=crate)
                s.status = "PASS"
                runner.apply_validity(s, _ctx(Path(t), durability_valid=False))
                self.assertEqual(s.status, "UNGUELTIG", name)

    def test_step_medium_is_probed_itself(self):
        with tempfile.TemporaryDirectory() as t:
            s = runner.Step("harness", "harness_storebench", crate="storebench")
            s.medium, s.status = Path(t) / "anderes", "PASS"
            bad = {"fstype": "tmpfs", "append": {"median_us": 1.0}}
            with mock.patch.object(runner, "fsync_probe", return_value=bad):
                runner.apply_validity(s, _ctx(Path(t)))
            self.assertEqual(s.status, "UNGUELTIG")

    def test_build_steps_are_never_invalidated_by_environment(self):
        with tempfile.TemporaryDirectory() as t:
            s = runner.Step("harness", "harness_build", crate="bench")
            s.status = "PASS"
            runner.apply_validity(s, _ctx(Path(t), env_invalid=["Last"], durability_valid=False))
            self.assertEqual(s.status, "PASS")


class FullAuditMediumTest(unittest.TestCase):
    def test_audit_measures_on_real_medium_or_refuses(self):
        import full_audit
        with tempfile.TemporaryDirectory() as t:
            ctx = SimpleNamespace(extra_env={}, target_dir=Path(t) / "target")
            good = {"fstype": "ext4", "append": {"median_us": 4000.0}, "overwrite": {"median_us": 4000.0}}
            with mock.patch.object(full_audit, "fsync_probe", return_value=good):
                self.assertEqual(full_audit.use_real_medium(ctx), "")
            self.assertEqual(ctx.extra_env["TMPDIR"], str(Path(t) / "target" / "audit-tmp"))
            self.assertEqual(ctx.extra_env["BENCH_DATA_DIR"], ctx.extra_env["TMPDIR"])
            with mock.patch.object(full_audit, "fsync_probe", return_value=dict(good, fstype="tmpfs")):
                self.assertIn("wirkungslos", full_audit.use_real_medium(ctx))


class EmptyEvidenceTest(unittest.TestCase):
    def test_filter_without_tests_is_not_green(self):
        s = runner.Step("deep", "power_loss__x")
        runner.post_min_tests(s, "test result: ok. 0 passed; 0 failed; 9 ignored; 0 measured; 5 filtered out; finished in 0.00s\n", None, 0)
        self.assertTrue(s.force_fail)
        s = runner.Step("deep", "power_loss__x")
        runner.post_min_tests(s, "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out; finished in 0.00s\n", None, 0)
        self.assertFalse(s.force_fail)

    def _storebench(self, **over):
        ok = lambda v: {"status": "ok", "data": {"median": v}}  # noqa: E731
        c = {k: ok(1.0) for k in ("cold_start_total_ms", "search_1t_p50_ms", "write_docs_per_sec")}
        c["erasure_hits"] = ok(0.0)
        c["search_under_load"] = {"status": "ok", "data": {"p99_9_ms": 5.0, "over_30ms": 0}}
        c["crash"] = {"status": "ok", "data": {"total_acked_writes": 4000, "lost_acked_writes": 0, "partial_states": 0, "open_failures": 0}}
        c["build_stats"] = {"commits_per_sec": 10.0, "fsync_count": 99}
        c.update(over)
        with tempfile.TemporaryDirectory() as t:
            f = Path(t) / "s.json"
            f.write_text(json.dumps({"contextra": c, "corpus_chunks": 10000, "repeats": 1}))
            s = runner.Step("harness", "harness_storebench", env={"_STOREBENCH_OUT": str(f)}, crate="storebench")
            runner.post_storebench(s, "", _ctx(Path(t)), 0)
        return s

    def test_complete_storebench_is_accepted_and_labelled(self):
        s = self._storebench()
        self.assertFalse(s.force_fail)
        self.assertEqual(s.metrics["crash_acked"], 4000)
        self.assertNotIn("build_fsync_count", s.metrics)
        self.assertIn("nicht entscheidungsfaehig", s.detail)
        self.assertEqual(s.metrics["load_p99_9_ms"], 5.0)

    def test_overloaded_search_reports_no_percentile(self):
        s = self._storebench(search_under_load={"status": "ok", "data": {
            "overloaded": True, "p99_9_ms": None, "over_30ms": 900, "write_rate_docs_per_sec": 12.5}})
        self.assertNotIn("load_p99_9_ms", s.metrics)
        self.assertIn("ueberlastet", s.detail)
        self.assertIn("12.5", s.detail)

    def test_missing_crash_measurement_fails(self):
        self.assertTrue(self._storebench(crash={"status": "nicht_gemessen", "reason": "x"}).force_fail)

    def test_too_few_acknowledged_writes_is_no_proof(self):
        s = self._storebench(crash={"status": "ok", "data": {"total_acked_writes": 5}})
        self.assertIn("5", s.validity)

    def test_erasure_hits_fail(self):
        self.assertTrue(self._storebench(erasure_hits={"status": "ok", "data": {"median": 2.0}}).force_fail)


class DeepPlanTest(unittest.TestCase):
    def test_store_gets_asan_and_miri(self):
        from test_thermal_and_fine_grained import FineGrainedPlanAndReportsTest as Base
        with tempfile.TemporaryDirectory() as t:
            root, out = Path(t) / "repo", Path(t) / "out"
            (out / "logs").mkdir(parents=True)
            ctx = Base()._make_ctx(root, out)
            names = [s.name for s in runner.expand_plan(ctx, {"deep"}, apply=False)]
        for n in ("san__asan__store", "san__tsan__store", "miri__store__sb", "miri__store__tb"):
            self.assertIn(n, names)


class SwapAbortTest(unittest.TestCase):
    def test_swap_abort_is_recorded_on_the_step(self):
        with tempfile.TemporaryDirectory() as t:
            from test_thermal_and_fine_grained import FineGrainedPlanAndReportsTest as Base
            root, out = Path(t) / "repo", Path(t) / "out"
            (out / "logs").mkdir(parents=True)
            ctx = Base()._make_ctx(root, out)

            def py(_c, _s):
                raise runner._SwapThrashAbort(9000, 500.0)

            step = runner.Step("deep", "x", py=py, cargo=False)
            with self.assertRaises(runner._SwapThrashAbort), mock.patch.object(runner, "_check_mem_avail_before_step"):
                runner.run_step(step, 0, ctx, {})
            self.assertEqual(step.status, "ABGEBROCHEN")
        self.assertIn(runner._SwapThrashAbort, runner.RUN_ABORTS)


class ResumeTest(unittest.TestCase):
    def _repo(self, t: Path) -> Path:
        def git(*a):
            subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.invalid", *a], cwd=t, check=True,
                           stdout=subprocess.DEVNULL)
        git("init", "-q")
        (t / "a.rs").write_text("fn a() {}\n")
        (t / "doc.md").write_text("x\n")
        git("add", "."), git("commit", "-qm", "1")
        self.git = git
        return t

    def test_docs_commit_keeps_fingerprint_but_source_change_does_not(self):
        with tempfile.TemporaryDirectory() as t:
            r = self._repo(Path(t))
            fp = runner.source_fingerprint(r)
            (r / "doc.md").write_text("y\n")
            self.git("commit", "-qam", "2")
            self.assertEqual(fp, runner.source_fingerprint(r))
            (r / "a.rs").write_text("fn b() {}\n")
            changed = runner.source_fingerprint(r)
            self.assertNotEqual(fp, changed)
            self.git("commit", "-qam", "3")
            self.assertNotEqual(fp, runner.source_fingerprint(r))

    def test_resume_rejects_other_source(self):
        new = {"source_fp": "b", "commit": "2", "dirty": False}
        self.assertTrue(runner.resume_conflict({"source_fp": "a", "commit": "1"}, new))
        self.assertFalse(runner.resume_conflict({"source_fp": "b", "commit": "1"}, new))
        self.assertTrue(runner.resume_conflict({"commit": "1", "dirty": False}, new))
        self.assertFalse(runner.resume_conflict({"commit": "2", "dirty": False}, new))
        self.assertTrue(runner.resume_conflict({"commit": "2", "dirty": True}, new))

    def test_scale_findings_rejects_tmpfs_and_extracts_wa_pss(self):
        base = {
            "data_fs_type": "ext4",
            "intervals": [{
                "docs_inserted": 2000,
                "insert_rate_docs_per_sec": 350.0,
                "search_p50_ns": 100000,
                "search_p99_ns": 500000,
                "hybrid_p50_ns": 120000,
                "hybrid_p99_ns": 600000,
                "rss_bytes": 64 * 1048576,
                "pss_anon_bytes": 32 * 1048576,
                "write_amplification": 4.25,
                "settle_secs": 1.0,
                "settled": True,
                "recall_at_10": 0.98,
            }],
            "reopen": {"open_ms": 50.0, "first_query_ms": 5.0, "hits": 10, "recall_at_10": 0.98},
        }
        m, probs = runner.scale_findings(base, 0.90)
        self.assertEqual(probs, [])
        self.assertEqual(m["pss_anon_mb_last"], 32.0)
        self.assertEqual(m["write_amplification_last"], 4.25)

        tmpfs_case = dict(base, data_fs_type="tmpfs")
        _m2, probs2 = runner.scale_findings(tmpfs_case, 0.90)
        self.assertTrue(any("tmpfs" in p for p in probs2))

    def test_maybe_prune_deep_target_cleans_only_after_last_phase_step(self):
        with tempfile.TemporaryDirectory() as t:
            tdir = Path(t) / "target"
            (tdir / "miri").mkdir(parents=True)
            (tdir / "miri" / "dummy").write_text("x")
            ctx = type("C", (), {"prune_deep_targets": True, "target_dir": tdir})()
            steps = [
                runner.Step("deep", "miri__simd__sb"),
                runner.Step("deep", "miri__simd__tb"),
                runner.Step("deep", "san__asan__simd"),
            ]
            runner.maybe_prune_deep_target(ctx, steps, 0)
            self.assertTrue((tdir / "miri").exists(), "muss bleiben bis letzter miri-Schritt fertig ist")
            runner.maybe_prune_deep_target(ctx, steps, 1)
            self.assertFalse((tdir / "miri").exists(), "muss nach letztem miri-Schritt geraeumt werden")


if __name__ == "__main__":
    unittest.main()
