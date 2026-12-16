"""Tests für tools/extract/code_context.py."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "extract"))

import code_context as cc  # noqa: E402

SRC = r'''
/// Doku zu S.
pub struct S { pub a: u8, b: String }
const BRACE: &str = "}{";
fn privat() { let x = '{'; let y = r#"}"#; geheim(); }
impl S {
    pub fn neu() -> Self { geheim() }
    fn intern(&self) -> u8 { 1 }
}
pub trait T { fn f(&self) -> u8 { geheim() } }
#[cfg(test)]
mod tests { #[test] fn pruefung() {} }
'''


class SkeletonTest(unittest.TestCase):
    def test_signaturen_behalten_private_items_ohne_ruempfe(self):
        out = cc.skeleton(SRC, api=False, tests=False)
        for teil in ("b: String", "fn privat()", "fn intern(&self) -> u8", "const BRACE", "Doku zu S"):
            self.assertIn(teil, out)
        self.assertNotIn("geheim", out)
        self.assertNotIn("pruefung", out)

    def test_api_laesst_private_items_weg(self):
        out = cc.skeleton(SRC, api=True, tests=False)
        self.assertIn("pub fn neu() -> Self", out)
        self.assertIn("pub trait T", out)
        self.assertNotIn("fn privat", out)
        self.assertNotIn("fn intern", out)

    def test_tests_werden_auf_wunsch_aufgenommen(self):
        self.assertIn("pruefung", cc.skeleton(SRC, api=False, tests=True))

    def test_maske_erhaelt_laenge_und_blendet_literale_aus(self):
        maske = cc.mask(SRC)
        self.assertEqual(len(maske), len(SRC))
        self.assertEqual(maske.count("{"), maske.count("}"))


if __name__ == "__main__":
    unittest.main()
