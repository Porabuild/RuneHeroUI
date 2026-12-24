#!/usr/bin/env python3
"""Fails when a measured speed-up is undone: per-row work in pickers, or pull requests saving caches."""

from __future__ import annotations

from pathlib import Path
import re
import unittest

ROOT = Path(__file__).resolve().parent.parent
COMPONENTS = ROOT / "src" / "components"
PICKERS = [
    COMPONENTS / "forms" / "list_box.rs",
    COMPONENTS / "overlays" / "autocomplete.rs",
    COMPONENTS / "overlays" / "combo_box.rs",
    COMPONENTS / "overlays" / "command_palette.rs",
]
# Each one repeats work over the whole selection or query for every row.
PER_ROW = {
    r"selected_keys\s*\.iter\(\)\s*\.any\(": "use SelectedKeys::contains",
    r"selected_keys\s*\.contains\(": "use SelectedKeys::contains",
    r"selected_keys\s*\.(clone|to_vec)\(\)": "share one Rc<[_]> with every row",
    r"\bfilter\s*\.contains\(": "fold the query once with Filter::query",
}
SAVE_FROM_MAIN = "save-if: ${{ github.ref == 'refs/heads/main' }}"


class HotPathTests(unittest.TestCase):
    def test_pickers_do_no_whole_selection_or_query_work_per_row(self) -> None:
        for path in PICKERS:
            source = path.read_text(encoding="utf-8")
            for pattern, instead in PER_ROW.items():
                for match in re.finditer(pattern, source):
                    line = source.count("\n", 0, match.start()) + 1
                    self.fail(f"{path.relative_to(ROOT)}:{line}: `{match.group()}`: {instead}")

    def test_only_main_saves_ci_caches(self) -> None:
        workflow = (ROOT / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8")
        steps = re.split(r"\n\s*\n", workflow)
        caches = [step for step in steps if "uses: Swatinem/rust-cache@" in step]
        self.assertTrue(caches, "no rust-cache step found")
        for step in caches:
            self.assertIn(SAVE_FROM_MAIN, step)


if __name__ == "__main__":
    unittest.main()
