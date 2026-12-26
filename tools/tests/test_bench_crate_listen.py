"""Crate-Namen in Bench-Listen und Beispielen muessen Workspace-Mitglieder sein (Befund 6, 12)."""

import importlib.util
import re
import sys
import unittest
from pathlib import Path

try:
    import tomllib
except ModuleNotFoundError:  # pragma: no cover
    tomllib = None

ROOT = Path(__file__).resolve().parents[2]
BENCH = ROOT / "tools" / "bench"
sys.path.insert(0, str(BENCH))


def _load(name: str, file: str):
    spec = importlib.util.spec_from_file_location(name, BENCH / file)
    mod = importlib.util.module_from_spec(spec)
    sys.modules[name] = mod
    spec.loader.exec_module(mod)
    return mod


def workspace_packages() -> set:
    """Paketnamen aller Workspace-Mitglieder aus der Wurzel-Cargo.toml."""
    wurzel = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    namen = set()
    for m in wurzel["workspace"]["members"]:
        namen.add(tomllib.loads((ROOT / m / "Cargo.toml").read_text(encoding="utf-8"))["package"]["name"])
    return namen


def kurz(name: str) -> str:
    return name.removeprefix("contextra-") or name


PAKETE = workspace_packages() if tomllib else set()
KURZ = {kurz(p) for p in PAKETE}


def _ist_crate(name: str) -> bool:
    return name in PAKETE or kurz(name) in KURZ


class WorkspaceListenTest(unittest.TestCase):
    def test_alle_listen_in_bench_all_sind_workspace_crates(self):
        ba = _load("contextra_bench_all_crates", "bench_all.py")
        listen = {
            "STRESS_PRIORITY": ba.STRESS_PRIORITY, "CORE_STRESS": ba.CORE_STRESS,
            "LOOM_CRITICAL": ba.LOOM_CRITICAL, "TSAN_CRATES": ba.TSAN_CRATES,
            "ASAN_EXTRA_CRATES": ba.ASAN_EXTRA_CRATES, "MIRI_EXTRA_CRATES": ba.MIRI_EXTRA_CRATES,
            "DURABILITY_CRATES": ba.DURABILITY_CRATES, "UNSAFE_ISLANDS": ba.UNSAFE_ISLANDS,
            "ALL_FEATURES_CRATES": ba.ALL_FEATURES_CRATES,
        }
        fremd = {n: [x for x in werte if not _ist_crate(x)] for n, werte in listen.items()}
        fremd = {n: v for n, v in fremd.items() if v}
        self.assertEqual(fremd, {}, f"Nicht existierende Crates: {fremd}")

    def test_alle_listen_in_bench_verify_sind_workspace_crates(self):
        bv = _load("bench_verify_crates", "bench_verify.py")
        fremd = [x for werte in (bv.LOOM_CRITICAL, bv.TSAN_CRATES) for x in werte if not _ist_crate(x)]
        self.assertEqual(fremd, [])

    def test_beispiele_in_bench_readme_nennen_nur_workspace_crates(self):
        text = (BENCH / "README.md").read_text(encoding="utf-8")
        namen = [n for treffer in re.findall(r"--(?:crates|crate|only)[ =]([\w,.-]+)", text)
                 for n in treffer.split(",") if n]
        fremd = [n for n in namen if not _ist_crate(n)]
        self.assertEqual(fremd, [], f"README-Beispiele mit unbekannten Crates: {fremd}")

    def test_readme_kennt_kein_bench_all_compare(self):
        text = (BENCH / "README.md").read_text(encoding="utf-8")
        self.assertNotIn("bench_all.py --compare", text)
        self.assertIn("--vergleich", text)


class WaehleCratesTest(unittest.TestCase):
    def setUp(self):
        self.bv = _load("bench_verify_waehle", "bench_verify.py")
        self.alle = ["contextra-store", "contextra-vector", "storebench"]

    def test_unbekannter_name_wird_gemeldet(self):
        sel, unbekannt = self.bv.waehle_crates(self.alle, "store,mvcc")
        self.assertEqual(unbekannt, ["mvcc"])
        self.assertEqual(sel, ["contextra-store"])

    def test_kurz_und_voll_werden_gleich_behandelt(self):
        sel, unbekannt = self.bv.waehle_crates(self.alle, "contextra-vector")
        self.assertEqual(unbekannt, [])
        self.assertEqual(sel, ["contextra-vector"])

    def test_ohne_only_alles(self):
        self.assertEqual(self.bv.waehle_crates(self.alle, None), (self.alle, []))


if __name__ == "__main__":
    unittest.main()
