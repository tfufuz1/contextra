"""WP-6: Parser und Bewertung des strace-Nachweises im Benchmark-Runner."""

import importlib.util
import sys
import unittest
from pathlib import Path

_PATH = Path(__file__).resolve().parents[1] / "contextra_bench_all.py"
_SPEC = importlib.util.spec_from_file_location("contextra_bench_all", _PATH)
runner = importlib.util.module_from_spec(_SPEC)
sys.modules[_SPEC.name] = runner
_SPEC.loader.exec_module(runner)

# Format von `strace -f -T -o <datei>`.
TRACE = """\
101   fsync(3)                          = 0 <0.004500>
102   fdatasync(4 <unfinished ...>
101   fsync(3 <unfinished ...>
102   <... fdatasync resumed>)          = 0 <0.004700>
101   <... fsync resumed>)              = 0 <0.005100>
103   sync_file_range(5, 0, 4096, SYNC_FILE_RANGE_WRITE) = 0 <0.000003>
101   +++ exited with 0 +++
"""


class ParseTrace(unittest.TestCase):
    def test_counts_completed_calls_including_resumed_lines(self):
        r = runner.parse_fsync_trace(TRACE)
        self.assertEqual((r["calls"], r["failed"]), (4, 0))

    def test_latencies_are_wall_time_in_microseconds_without_sync_file_range(self):
        r = runner.parse_fsync_trace(TRACE)
        self.assertEqual([round(x) for x in r["latency_us"]], [4500, 4700, 5100])

    def test_failed_calls_are_not_counted_as_proof(self):
        r = runner.parse_fsync_trace(
            "7  fsync(999)  = -1 EBADF (Bad file descriptor) <0.000002>\n"
        )
        self.assertEqual((r["calls"], r["failed"], r["latency_us"]), (0, 1, []))

    def test_summary_table_is_not_mistaken_for_raw_lines(self):
        table = "100,00    0,014383          71       200           fsync\n"
        self.assertEqual(runner.parse_fsync_trace(table)["calls"], 0)


class Evaluate(unittest.TestCase):
    def status(self, rc, trace, min_us=20.0, stderr=""):
        return runner.evaluate_fsync_trace(rc, trace, stderr, min_us)[0]

    def test_healthy_medium_passes(self):
        self.assertEqual(self.status(0, TRACE), "PASS")

    def test_aborted_bench_is_not_evaluated(self):
        status, msg, _ = runner.evaluate_fsync_trace(101, TRACE, "panicked", 20.0)
        self.assertEqual(status, "FAIL")
        self.assertIn("rc=101", msg)
        self.assertNotIn("P0", msg)

    def test_aborted_bench_without_calls_is_not_reported_as_p0(self):
        self.assertNotIn("P0", runner.evaluate_fsync_trace(101, "", "boom", 20.0)[1])

    def test_timeout_is_not_evaluated(self):
        self.assertEqual(self.status(None, TRACE), "FAIL")

    def test_missing_ptrace_permission_is_skipped(self):
        self.assertEqual(
            self.status(1, "", stderr="ptrace(PTRACE_TRACEME): Operation not permitted"),
            "SKIPPED",
        )

    def test_no_syscall_in_successful_run_is_p0(self):
        status, msg, _ = runner.evaluate_fsync_trace(0, "", "", 20.0)
        self.assertEqual(status, "FAIL")
        self.assertIn("P0", msg)

    def test_any_failed_sync_call_fails(self):
        bad = TRACE + "7  fsync(9)  = -1 EIO (Input/output error) <0.000002>\n"
        self.assertEqual(self.status(0, bad), "FAIL")

    def test_median_below_threshold_is_invalid(self):
        fast = "1  fsync(3)  = 0 <0.000002>\n" * 3
        self.assertEqual(self.status(0, fast), "UNGUELTIG")

    def test_only_sync_file_range_has_no_flush_latency(self):
        only = "1  sync_file_range(5, 0, 1, 2) = 0 <0.000100>\n"
        self.assertEqual(self.status(0, only), "UNGUELTIG")


if __name__ == "__main__":
    unittest.main()
