#!/usr/bin/env python3
"""Tests that worktrees build only their own code, and that seeding stays safe.

The Cargo tests build tiny crates against this repository's `.cargo/config.toml`.
"""

from __future__ import annotations

import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time
import unittest
from unittest import mock

import build_wasm
import seed_worktree

CONFIG = seed_worktree.ROOT / ".cargo" / "config.toml"
HOUR_AGO = time.time() - 3600


def age(root: Path, when: float = HOUR_AGO) -> None:
    for path in [*root.rglob("*"), root]:
        os.utime(path, (when, when))


def write(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8", newline="\n")


class TempDirTest(unittest.TestCase):
    def setUp(self) -> None:
        temp = tempfile.TemporaryDirectory(ignore_cleanup_errors=True)
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve()


class CargoTest(TempDirTest):
    def setUp(self) -> None:
        super().setUp()
        # The caller's Cargo settings must not decide the result. RUSTUP_* stays.
        self.env = {k: v for k, v in os.environ.items() if not k.startswith("CARGO_")}
        self.env["CARGO_HOME"] = str(self.root / "cargo-home")
        self.env["CARGO_TARGET_DIR"] = str(self.root / "shared")

    def checkout(self, path: Path, word: str, dependency: str = "", body: str = "") -> Path:
        write(
            path / "Cargo.toml",
            '[package]\nname = "app"\nversion = "0.1.0"\nedition = "2024"\n'
            f"[workspace]\n[dependencies]\n{dependency}",
        )
        write(path / "src/lib.rs", f'pub fn who() -> String {{ "{word}".to_owned(){body} }}\n')
        write(path / "src/main.rs", 'fn main() { println!("{}", app::who()); }\n')
        # Checkouts made at the same moment have equal file times.
        age(path)
        return path

    def cargo(self, cwd: Path, *args: str) -> subprocess.CompletedProcess[str]:
        proc = subprocess.run(
            ["cargo", *args], cwd=cwd, env=self.env, capture_output=True, text=True, encoding="utf-8"
        )
        self.assertEqual(proc.returncode, 0, proc.stderr)
        return proc

    def assert_isolated(self, first: Path, second: Path) -> None:
        for path, word in ((first, "first"), (second, "second"), (first, "first")):
            self.assertEqual(self.cargo(path, "run", "-q").stdout.strip(), word)


class IsolationTests(CargoTest):
    def test_siblings_sharing_a_target_dir_run_their_own_code(self) -> None:
        checkouts = [self.checkout(self.root / word, word) for word in ("first", "second")]
        for path in checkouts:
            (path / ".cargo").mkdir()
            shutil.copy(CONFIG, path / ".cargo")
        self.assert_isolated(*checkouts)

    def test_nested_worktrees_without_their_own_config_run_their_own_code(self) -> None:
        main = self.root / "main"
        (main / ".cargo").mkdir(parents=True)
        shutil.copy(CONFIG, main / ".cargo")
        self.assert_isolated(
            *(self.checkout(main / ".claude/worktrees" / word, word) for word in ("first", "second"))
        )


class WasmBuildTests(TempDirTest):
    def test_artifact_path_follows_cargo_target_dir(self) -> None:
        with mock.patch.dict(os.environ, {"CARGO_TARGET_DIR": str(self.root)}):
            self.assertEqual(build_wasm.cargo_target_directory(), self.root)


class SeededBuildTests(CargoTest):
    def test_seeded_checkout_reuses_dependencies_and_builds_its_own_code(self) -> None:
        dep = self.root / "dep"
        write(dep / "Cargo.toml", '[package]\nname = "dep"\nversion = "0.1.0"\nedition = "2024"\n')
        write(
            dep / "build.rs",
            'fn main() { let out = std::env::var("OUT_DIR").unwrap(); '
            'std::fs::write(format!("{out}/word.txt"), "dep").unwrap(); }\n',
        )
        write(
            dep / "src/lib.rs",
            'pub const WORD: &str = include_str!(concat!(env!("OUT_DIR"), "/word.txt"));\n',
        )
        for args in (
            ("init", "-q"),
            ("add", "."),
            ("-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false",
             "commit", "-q", "-m", "dep"),
        ):
            subprocess.run(["git", *args], cwd=dep, check=True, capture_output=True)

        dependency = f'dep = {{ git = "{dep.as_uri()}" }}\n'
        first, second = (
            self.checkout(self.root / word, word, dependency, " + dep::WORD")
            for word in ("first", "second")
        )
        for path in (first, second):
            (path / ".cargo").mkdir()
            shutil.copy(CONFIG, path / ".cargo")
        self.assertEqual(self.cargo(first, "run", "-q").stdout.strip(), "firstdep")

        shutil.copy(first / "Cargo.lock", second)
        packages = seed_worktree.third_party_packages(second / "Cargo.lock")
        self.assertEqual(packages, {"dep"})
        with mock.patch.object(seed_worktree, "SETTLED_SECONDS", -60):
            copied, skipped = seed_worktree.seed(second / "target", first / "target", packages)
        self.assertGreater(copied, 0)
        self.assertEqual(skipped, 0)
        # The copy must not depend on the donor.
        shutil.rmtree(first)

        built = self.cargo(second, "run", "-v")
        self.assertEqual(built.stdout.strip(), "seconddep")
        self.assertRegex(built.stderr, r"Fresh dep ")
        self.assertRegex(built.stderr, r"Compiling app ")
        self.assertNotRegex(built.stderr, r"(Compiling|Dirty) dep ")


class SeedTests(TempDirTest):
    def setUp(self) -> None:
        super().setUp()
        self.donor, self.build = self.root / "donor", self.root / "build"
        self.unit = self.donor / "debug/build/dep/1234"
        write(self.unit / "out/libdep.rlib", "compiled")
        write(self.donor / "debug/build/app/5678/out/libapp.rlib", "workspace")
        age(self.donor)
        self.copied = self.build / "debug/build/dep/1234/out/libdep.rlib"

    def seed(self) -> tuple[int, int]:
        return seed_worktree.seed(self.build, self.donor, {"dep"})

    def test_copies_only_listed_packages_and_keeps_file_times(self) -> None:
        self.assertEqual(self.seed(), (1, 0))
        self.assertEqual(self.copied.stat().st_mtime_ns, (self.unit / "out/libdep.rlib").stat().st_mtime_ns)
        self.assertEqual([p.name for p in (self.build / "debug/build").iterdir()], ["dep"])
        self.assertEqual([p.name for p in self.build.iterdir()], ["debug"])

    def test_skips_a_unit_with_any_recent_file(self) -> None:
        os.utime(self.unit / "out/libdep.rlib")
        self.assertEqual(self.seed(), (0, 1))
        self.assertFalse(self.copied.exists())

    def test_discards_a_unit_that_changes_during_the_copy(self) -> None:
        copytree = shutil.copytree

        def copy_then_change(source: Path, *args: object, **kwargs: object) -> object:
            result = copytree(source, *args, **kwargs)
            write(self.unit / "out/libdep.rlib", "rebuilt")
            return result

        with mock.patch.object(shutil, "copytree", copy_then_change):
            self.assertEqual(self.seed(), (0, 1))
        self.assertFalse(self.copied.exists())

    def test_leaves_existing_units_alone(self) -> None:
        write(self.copied, "already here")
        self.assertEqual(self.seed(), (0, 0))
        self.assertEqual(self.copied.read_text(encoding="utf-8"), "already here")

    def test_removes_only_abandoned_staging_folders(self) -> None:
        abandoned, active = self.build / ".seed-old", self.build / ".seed-new"
        write(abandoned / "file", "")
        write(active / "file", "")
        age(abandoned, HOUR_AGO - 60)
        self.assertEqual(self.seed(), (1, 0))
        self.assertFalse(abandoned.exists())
        self.assertTrue(active.exists())

    def test_a_name_that_is_also_a_local_crate_is_not_third_party(self) -> None:
        lock = self.root / "Cargo.lock"
        write(
            lock,
            '[[package]]\nname = "app"\nversion = "1.0.0"\n'
            '[[package]]\nname = "app"\nversion = "0.9.0"\nsource = "registry"\n'
            '[[package]]\nname = "dep"\nversion = "1.0.0"\nsource = "registry"\n',
        )
        self.assertEqual(seed_worktree.third_party_packages(lock), {"dep"})

    def test_donor_needs_the_same_rustc_and_profiles_and_prefers_the_same_lockfile(self) -> None:
        manifest = (seed_worktree.ROOT / "Cargo.toml").read_bytes()
        lockfile = (seed_worktree.ROOT / "Cargo.lock").read_bytes()
        roots = {}
        for name, version, toml, lock, when in (
            ("other-rustc", "rustc 1.99.1", manifest, lockfile, 0),
            ("other-profile", "rustc 1.100.1", b"[profile.dev]\nopt-level = 0\n", lockfile, 0),
            ("other-lock", "rustc 1.100.1", manifest, b"", 0),
            ("match", "rustc 1.100.1", manifest, lockfile, -60),
        ):
            roots[name] = root = self.root / name
            (root / "target/debug/build").mkdir(parents=True)
            (root / "Cargo.toml").write_bytes(toml)
            (root / "Cargo.lock").write_bytes(lock)
            info = {"outputs": {"1": {"stdout": version + "\n"}}}
            write(root / "target/.rustc_info.json", json.dumps(info))
            age(root, HOUR_AGO + when)

        def find(*names: str, build_dir: Path = self.build) -> Path | None:
            paths = [self.root / "missing", *(roots[name] for name in names)]
            return seed_worktree.find_donor(paths, build_dir, "rustc 1.100.1\n")

        self.assertEqual(find(*roots), roots["match"] / "target")
        self.assertEqual(find("other-lock"), roots["other-lock"] / "target")
        self.assertIsNone(find("other-rustc"))
        self.assertIsNone(find("other-profile"))
        self.assertIsNone(find("match", build_dir=roots["match"] / "target"))


if __name__ == "__main__":
    unittest.main()
