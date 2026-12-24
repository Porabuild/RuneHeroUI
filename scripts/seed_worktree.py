#!/usr/bin/env python3
"""Warm this checkout's build folder with dependencies a sibling worktree already compiled.

Copies third-party units only. This crate is never copied: Cargo compares its
relative path and file times, so another checkout's build would look up to date.
Units Cargo cannot use are ignored by Cargo, and it compiles whatever is missing.
"""

from __future__ import annotations

import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time
import tomllib

ROOT = Path(__file__).resolve().parent.parent
PROFILE_DIR = "debug"
# Anything touched more recently may still be written by a running build.
SETTLED_SECONDS = 60
STAGING_PREFIX = ".seed-"
ABANDONED_SECONDS = 3600


def third_party_packages(lockfile: Path) -> set[str]:
    packages = tomllib.loads(lockfile.read_text(encoding="utf-8")).get("package", [])
    local = {pkg["name"] for pkg in packages if "source" not in pkg}
    return {pkg["name"] for pkg in packages} - local


def profiles(root: Path) -> object:
    """Build profiles are part of every unit's identity, so a donor's must match."""
    return tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8")).get("profile")


def built_with(build_dir: Path, rustc_version: str) -> bool:
    try:
        info = json.loads((build_dir / ".rustc_info.json").read_text(encoding="utf-8"))
        outputs = [entry["stdout"].strip() for entry in info["outputs"].values()]
    except (OSError, ValueError, KeyError, AttributeError, TypeError):
        return False
    return rustc_version.strip() in outputs


def snapshot(unit: Path) -> dict[str, tuple[int, int]]:
    paths = [unit, *unit.rglob("*")]
    return {str(p.relative_to(unit)): ((s := p.stat()).st_mtime_ns, s.st_size) for p in paths}


def copy_unit(source: Path, target: Path, staging: Path) -> bool:
    """Copy one settled unit, then rename it into place so Cargo never sees half of it."""
    copy = staging / f"{source.parent.name}-{source.name}"
    try:
        before = snapshot(source)
        if max(mtime for mtime, _ in before.values()) > (time.time() - SETTLED_SECONDS) * 1e9:
            return False
        shutil.copytree(source, copy, copy_function=shutil.copy2)
        if snapshot(source) != before:
            return False
        target.parent.mkdir(parents=True, exist_ok=True)
        copy.rename(target)
    except OSError:  # The donor was cleaned, or a build here created the unit first.
        return False
    return True


def seed(build_dir: Path, donor: Path, packages: set[str]) -> tuple[int, int]:
    """Copy the donor's third-party units that `build_dir` lacks. Returns (copied, skipped)."""
    source = donor / PROFILE_DIR / "build"
    if not build_dir.exists():
        build_dir.mkdir(parents=True)
        tag = donor / "CACHEDIR.TAG"  # Cargo writes it only when it creates the folder.
        if tag.is_file():
            shutil.copy2(tag, build_dir)
    for left in build_dir.glob(f"{STAGING_PREFIX}*"):  # From a run that was killed.
        if left.stat().st_mtime < time.time() - ABANDONED_SECONDS:
            shutil.rmtree(left, ignore_errors=True)
    copied = skipped = 0
    with tempfile.TemporaryDirectory(prefix=STAGING_PREFIX, dir=build_dir) as staging:
        for package in sorted(packages):
            for unit in sorted((source / package).glob("*")):
                target = build_dir / PROFILE_DIR / "build" / package / unit.name
                if target.exists():
                    continue
                if copy_unit(unit, target, Path(staging)):
                    copied += 1
                else:
                    skipped += 1
    return copied, skipped


def find_donor(candidates: list[Path], build_dir: Path, rustc_version: str) -> Path | None:
    """The best sibling build folder: same rustc and profiles, then same lockfile, then most recent."""
    wanted = profiles(ROOT)
    lockfile = (ROOT / "Cargo.lock").read_bytes()
    usable = []
    for root in candidates:
        donor, lock = root / "target", root / "Cargo.lock"
        units = donor / PROFILE_DIR / "build"
        if donor.resolve() == build_dir.resolve() or not lock.is_file() or not units.is_dir():
            continue
        if built_with(donor, rustc_version) and profiles(root) == wanted:
            usable.append((lock.read_bytes() == lockfile, units.stat().st_mtime, donor))
    return max(usable)[2] if usable else None


def output(*command: str) -> str:
    return subprocess.run(
        command, cwd=ROOT, stdout=subprocess.PIPE, text=True, encoding="utf-8", check=True
    ).stdout


def main() -> int:
    rustc_version = output("rustc", "-vV")
    metadata = json.loads(output("cargo", "metadata", "--no-deps", "--format-version", "1"))
    build_dir = Path(metadata["build_directory"])
    worktrees = [
        Path(line.removeprefix("worktree "))
        for line in output("git", "worktree", "list", "--porcelain").splitlines()
        if line.startswith("worktree ")
    ]
    donor = find_donor(worktrees, build_dir, rustc_version)
    if donor is None:
        print(
            "No other worktree has a target folder with the same build profiles and "
            f"{rustc_version.splitlines()[0]}; Cargo will compile the dependencies here once."
        )
        return 0
    copied, skipped = seed(build_dir, donor, third_party_packages(ROOT / "Cargo.lock"))
    print(f"Copied {copied} compiled dependency units from {donor}")
    if skipped:
        # One missing unit makes Cargo rebuild everything that depends on it.
        print(
            f"Skipped {skipped} that changed in the last {SETTLED_SECONDS} seconds or during the "
            "copy. Before building here, let any build there finish, wait a minute and run this again."
        )
    return 0


if __name__ == "__main__":
    sys.exit(main())
