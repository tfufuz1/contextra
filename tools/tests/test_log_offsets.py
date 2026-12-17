"""Regression: Logausschnitte muessen mit Byte-Offsets aus fh.tell() gelesen werden."""

import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

_TOOLS_DIR = Path(__file__).resolve().parents[1] / "bench"
if str(_TOOLS_DIR) not in sys.path:
    sys.path.insert(0, str(_TOOLS_DIR))

import contextra_bench_all as bench_all  # noqa: E402
from bench_lib import testparse  # noqa: E402


class LoomDetectionTest(unittest.TestCase):
    def test_comment_or_name_is_not_a_model(self):
        files = {"a.rs": "// loom::model(|| {})\nfn loom_x() {}\n"}
        self.assertEqual(testparse.loom_models(files), ([], []))

    def test_copied_types_are_flagged(self):
        files = {
            "copy.rs": "struct LoomLocks; fn t() { loom::model(|| {}); }",
            "real.rs": "use x::Y; fn t() { loom::model::Builder::new(); }",
        }
        self.assertEqual(testparse.loom_models(files), (["copy.rs", "real.rs"], ["copy.rs"]))

    def test_engine_uses_its_own_cfg_name(self):
        root = _TOOLS_DIR.parents[1] / "crates" / "contextra-engine"
        # Die Engine nutzt ihren eigenen Loom-cfg-Namen (`contextra_engine_loom` in tests/loom_vis_table.rs).
        self.assertEqual(testparse.loom_cfg(root), "contextra_engine_loom")


class LogOffsetTest(unittest.TestCase):
    def test_chunk_after_multibyte_prefix_is_complete(self):
        with tempfile.TemporaryDirectory() as d:
            log = Path(d) / "x.log"
            with open(log, "w") as fh:
                fh.write("────────────\r\n" * 50)
                fh.flush()
                pos = fh.tell()
                chunk_in = "    Starting 1 test across 1 binary\n        PASS [   0.001s] crate::bin mod::a\n"
                fh.write(chunk_in)
            chunk = bench_all.read_from(log, pos)
            self.assertEqual(chunk, chunk_in)
            parsed = testparse.parse_nextest(chunk)
            self.assertEqual(parsed["planned"], 1)
            self.assertEqual(len(parsed["tests"]), 1)


class MakeLoomGapTest(unittest.TestCase):
    """Nie ausgefuehrte Loom-Modelle duerfen weder PASS noch SKIPPED ergeben."""

    MODEL = "use demo::X; fn t() { loom::model(|| {}); }\n"

    def _run(self, files, targets, output=""):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            for rel, text in files.items():
                (root / rel).parent.mkdir(parents=True, exist_ok=True)
                (root / rel).write_text(text)
            pkg = {"dir": root, "features": {},
                   "targets": [{"name": n, "kind": ["test"], "src": str(root / "tests" / f"{n}.rs")}
                               for n in targets]}
            ctx = SimpleNamespace(pkgs={"demo": pkg}, env={}, root=root, target_dir=root / "target",
                                  args=SimpleNamespace(loom_preemptions=0),
                                  ncpu=2, mem_limit_mb=0.0, profile_name="laptop",
                                  prof={"loom_preempt": 2, "loom_to": 1})
            step = SimpleNamespace(log=str(root / "step.log"), cpu_user=0.0, cpu_sys=0.0,
                                   rss_mb=0.0, metrics={})

            def fake_run(cmd, cwd, env, fh, timeout):
                fh.write(output)
                return SimpleNamespace(rc=0, timeout=False, user=0.0, sys=0.0, rss_mb=0.0)

            with mock.patch.object(bench_all, "run_proc", fake_run):
                return bench_all.make_loom("demo")(ctx, step)

    def test_model_outside_loom_target_fails(self):
        status, detail = self._run({"tests/campaign.rs": self.MODEL}, [])
        self.assertEqual(status, "FAIL")
        self.assertIn("campaign.rs", detail)

    def test_target_with_zero_executed_tests_fails(self):
        status, detail = self._run(
            {"tests/loom_a.rs": self.MODEL}, ["loom_a"],
            "running 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; "
            "0 filtered out; finished in 0.00s\n")
        self.assertEqual(status, "FAIL")
        self.assertIn("0 Tests in", detail)


if __name__ == "__main__":
    unittest.main()
