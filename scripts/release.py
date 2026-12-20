#!/usr/bin/env python3
"""Release metadata validator, bumper, and changelog extractor for RuneHeroUI."""

from __future__ import annotations

import argparse
from datetime import date
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parent.parent
REPO_URL = "https://github.com/Porabuild/RuneHeroUI"
SEMVER_RE = re.compile(r"^(\d+)\.(\d+)\.(\d+)$")

CARGO_TOML = ROOT / "Cargo.toml"
CARGO_LOCK = ROOT / "Cargo.lock"
README_MD = ROOT / "README.md"
LLMS_TXT = ROOT / "llms.txt"
CHANGELOG_MD = ROOT / "CHANGELOG.md"


def parse_semver(raw: str) -> tuple[int, int, int]:
    cleaned = raw.removeprefix("v").strip()
    match = SEMVER_RE.match(cleaned)
    if not match:
        raise ValueError(f"invalid semver version {raw!r}; expected X.Y.Z")
    return (int(match.group(1)), int(match.group(2)), int(match.group(3)))


def fmt_semver(parts: tuple[int, int, int]) -> str:
    return f"{parts[0]}.{parts[1]}.{parts[2]}"


def read_cargo_toml_version(text: str) -> str:
    in_package = False
    for line in text.splitlines():
        stripped = line.strip()
        if stripped.startswith("["):
            in_package = stripped == "[package]"
            continue
        if in_package:
            match = re.match(r'^version = "([^"]+)"$', stripped)
            if match:
                return match.group(1)
    raise ValueError("could not find [package] version in Cargo.toml")


def read_cargo_lock_version(text: str) -> str:
    match = re.search(
        r'^\[\[package\]\]\nname = "rune-heroui"\nversion = "([^"]+)"$',
        text,
        re.MULTILINE,
    )
    if not match:
        raise ValueError("could not find rune-heroui package version in Cargo.lock")
    return match.group(1)


def extract_notes(changelog: str, version: str) -> str:
    escaped = re.escape(version.removeprefix("v").strip())
    heading_re = re.compile(rf"^## \[{escaped}\](?:\s*-\s*\S+)?\s*$", re.MULTILINE)
    match = heading_re.search(changelog)
    if not match:
        raise ValueError(f"CHANGELOG.md has no section for [{version}]")
    rest = changelog[match.end() :]
    end_idx = len(rest)
    for stop_pattern in (r"^## \[", r"^\[[^\]]+\]:\s+https://"):
        stop_match = re.search(stop_pattern, rest, re.MULTILINE)
        if stop_match and stop_match.start() < end_idx:
            end_idx = stop_match.start()
    body = rest[:end_idx].strip()
    if not body:
        raise ValueError(f"CHANGELOG.md section [{version}] is empty")
    return body


def collect_mismatches() -> tuple[str, list[str]]:
    cargo_ver = read_cargo_toml_version(CARGO_TOML.read_text(encoding="utf-8"))
    errors: list[str] = []
    try:
        parse_semver(cargo_ver)
    except ValueError as exc:
        errors.append(f"Cargo.toml: {exc}")

    lock_ver = read_cargo_lock_version(CARGO_LOCK.read_text(encoding="utf-8"))
    if lock_ver != cargo_ver:
        errors.append(f"Cargo.lock: rune-heroui is {lock_ver}, expected {cargo_ver}")

    readme = README_MD.read_text(encoding="utf-8")
    readme_overview = re.search(r"RuneHeroUI `([^`]+)`", readme)
    if not readme_overview or readme_overview.group(1) != cargo_ver:
        found = readme_overview.group(1) if readme_overview else "<missing>"
        errors.append(f"README.md overview: found {found}, expected {cargo_ver}")
    readme_tags = re.findall(r'tag = "v(\d+\.\d+\.\d+)"', readme)
    if not readme_tags:
        errors.append('README.md Quickstart: missing `tag = "v..."` example')
    for found in readme_tags:
        if found != cargo_ver:
            errors.append(f"README.md tag: found v{found}, expected v{cargo_ver}")

    llms = LLMS_TXT.read_text(encoding="utf-8")
    llms_overview = re.search(r"`rune-heroui` \(`([^`]+)`,", llms)
    if not llms_overview or llms_overview.group(1) != cargo_ver:
        found = llms_overview.group(1) if llms_overview else "<missing>"
        errors.append(f"llms.txt overview: found {found}, expected {cargo_ver}")
    llms_tags = re.findall(r'Porabuild/RuneHeroUI", tag = "v([^"]+)"', llms)
    if not llms_tags:
        errors.append('llms.txt Installation: missing `tag = "v..."` example')
    for found in llms_tags:
        if found != cargo_ver:
            errors.append(f"llms.txt Installation tag: found v{found}, expected v{cargo_ver}")

    changelog = CHANGELOG_MD.read_text(encoding="utf-8")
    try:
        extract_notes(changelog, cargo_ver)
    except ValueError as exc:
        errors.append(str(exc))

    cargo_toml = CARGO_TOML.read_text(encoding="utf-8")
    rune_revs = set(
        re.findall(
            r'git = "https://github\.com/anomalyco/rune",\s*rev = "([0-9a-f]{40})"',
            cargo_toml,
        )
    )
    if len(rune_revs) != 1:
        errors.append(f"Cargo.toml: expected exactly 1 unique anomalyco/rune rev, found {sorted(rune_revs)}")
    else:
        pinned_rev = next(iter(rune_revs))
        for doc_rel in ("README.md", "llms.txt", "AGENTS.md", "docs/agents/workflow.md"):
            doc_text = (ROOT / doc_rel).read_text(encoding="utf-8")
            doc_revs = set(re.findall(r"\b[0-9a-f]{40}\b", doc_text))
            if pinned_rev not in doc_revs or len(doc_revs) != 1:
                errors.append(
                    f"{doc_rel}: expected pinned rev {pinned_rev}, found {sorted(doc_revs)}"
                )
        ui_rs = (ROOT / "gallery" / "ui.rs").read_text(encoding="utf-8")
        expected_short = pinned_rev[:7]
        short_match = re.search(r'const RUNE_SHORT_REV: &str = "([0-9a-f]+)";', ui_rs)
        if not short_match or short_match.group(1) != expected_short:
            found_short = short_match.group(1) if short_match else "<missing>"
            errors.append(
                f"gallery/ui.rs: expected RUNE_SHORT_REV {expected_short}, found {found_short}"
            )

    return cargo_ver, errors


def latest_v_tag() -> str | None:
    proc = subprocess.run(
        ["git", "tag", "--list", "v*", "--sort=-v:refname"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
    )
    for line in proc.stdout.splitlines():
        tag = line.strip()
        if SEMVER_RE.match(tag.removeprefix("v")):
            return tag
    return None


def collect_changelog_bullets(prev_tag: str | None) -> list[str]:
    rev_range = f"{prev_tag}..HEAD" if prev_tag else "HEAD"
    proc = subprocess.run(
        ["git", "log", rev_range, "--no-merges", "--pretty=format:%s (%h)"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
    )
    bullets: list[str] = []
    for line in proc.stdout.splitlines():
        entry = line.strip()
        if not entry or entry.startswith("chore(release):"):
            continue
        bullets.append(f"- {entry}")
    return bullets or ["- Maintenance and release metadata updates."]


def replace_exact_once(text: str, pattern: str, replacement: str, label: str) -> str:
    updated, count = re.subn(pattern, replacement, text, count=1, flags=re.MULTILINE)
    if count != 1:
        raise ValueError(f"failed to update {label} (matched {count} times)")
    return updated


def cmd_check() -> int:
    version, errors = collect_mismatches()
    if errors:
        print(f"Release metadata check failed (Cargo.toml version {version}):", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1
    print(f"OK: release metadata consistent at {version}")
    return 0


def cmd_notes(version: str) -> int:
    normalized = fmt_semver(parse_semver(version))
    changelog = CHANGELOG_MD.read_text(encoding="utf-8")
    print(extract_notes(changelog, normalized))
    return 0


def cmd_bump(target: str, release_date: str) -> int:
    if not re.match(r"^\d{4}-\d{2}-\d{2}$", release_date):
        raise ValueError(f"invalid --date {release_date!r}; expected YYYY-MM-DD")

    cargo_text = CARGO_TOML.read_text(encoding="utf-8")
    current_str = read_cargo_toml_version(cargo_text)
    major, minor, patch = parse_semver(current_str)

    if target == "patch":
        new_parts = (major, minor, patch + 1)
    elif target == "minor":
        new_parts = (major, minor + 1, 0)
    elif target == "major":
        new_parts = (major + 1, 0, 0)
    else:
        new_parts = parse_semver(target)
        if new_parts == (major, minor, patch):
            raise ValueError(f"target version {fmt_semver(new_parts)} equals current version")

    new_ver = fmt_semver(new_parts)
    if re.search(rf"^## \[{re.escape(new_ver)}\]", CHANGELOG_MD.read_text(encoding="utf-8"), re.M):
        raise ValueError(f"CHANGELOG.md already contains a section for [{new_ver}]")

    # 1. Cargo.toml
    new_cargo = replace_exact_once(
        cargo_text,
        rf'^(version = "){re.escape(current_str)}(")$',
        rf"\g<1>{new_ver}\g<2>",
        "Cargo.toml",
    )
    CARGO_TOML.write_text(new_cargo, encoding="utf-8")

    # 2. Cargo.lock (rune-heroui package entry only)
    lock_text = CARGO_LOCK.read_text(encoding="utf-8")
    new_lock = replace_exact_once(
        lock_text,
        rf'(\[\[package\]\]\nname = "rune-heroui"\nversion = "){re.escape(current_str)}(")',
        rf"\g<1>{new_ver}\g<2>",
        "Cargo.lock",
    )
    CARGO_LOCK.write_text(new_lock, encoding="utf-8")

    # 3. README.md
    readme_text = README_MD.read_text(encoding="utf-8")
    new_readme = replace_exact_once(
        readme_text,
        rf"(RuneHeroUI `){re.escape(current_str)}(`)",
        rf"\g<1>{new_ver}\g<2>",
        "README.md overview",
    )
    new_readme, tag_count = re.subn(
        rf'(tag = "v){re.escape(current_str)}(")',
        rf"\g<1>{new_ver}\g<2>",
        new_readme,
    )
    if tag_count < 1:
        raise ValueError("failed to update README.md Quickstart tag")
    README_MD.write_text(new_readme, encoding="utf-8")

    # 4. llms.txt
    llms_text = LLMS_TXT.read_text(encoding="utf-8")
    new_llms = replace_exact_once(
        llms_text,
        rf"(`rune-heroui` \(`){re.escape(current_str)}(`,)",
        rf"\g<1>{new_ver}\g<2>",
        "llms.txt overview",
    )
    new_llms, llms_tag_count = re.subn(
        rf'(Porabuild/RuneHeroUI", tag = "v){re.escape(current_str)}(")',
        rf"\g<1>{new_ver}\g<2>",
        new_llms,
    )
    if llms_tag_count < 1:
        raise ValueError("failed to update llms.txt Installation tag")
    LLMS_TXT.write_text(new_llms, encoding="utf-8")

    # 5. CHANGELOG.md
    prev_tag = latest_v_tag()
    bullets = collect_changelog_bullets(prev_tag)
    section = f"## [{new_ver}] - {release_date}\n\n### Changed\n\n" + "\n".join(bullets) + "\n"
    changelog_text = CHANGELOG_MD.read_text(encoding="utf-8")
    new_changelog = replace_exact_once(
        changelog_text,
        r"^## \[Unreleased\]\s*$",
        f"## [Unreleased]\n\n{section}",
        "CHANGELOG.md Unreleased section",
    )
    compare_target = f"{REPO_URL}/compare/{prev_tag}...v{new_ver}" if prev_tag else f"{REPO_URL}/releases/tag/v{new_ver}"
    new_changelog = replace_exact_once(
        new_changelog,
        r"^\[Unreleased\]:\s+.*$",
        f"[Unreleased]: {REPO_URL}/compare/v{new_ver}...HEAD\n[{new_ver}]: {compare_target}",
        "CHANGELOG.md footer links",
    )
    CHANGELOG_MD.write_text(new_changelog, encoding="utf-8")

    print(new_ver)
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="cmd", required=True)

    sub.add_parser("check", help="verify version and changelog consistency across release files")

    notes_p = sub.add_parser("notes", help="print CHANGELOG.md notes for a version")
    notes_p.add_argument("version", help="release version (e.g. 0.17.0 or v0.17.0)")

    bump_p = sub.add_parser("bump", help="bump version across release files and prepend CHANGELOG.md")
    bump_p.add_argument("target", help="patch, minor, major, or explicit X.Y.Z version")
    bump_p.add_argument("--date", default=date.today().isoformat(), help="release date (YYYY-MM-DD)")

    args = parser.parse_args(argv)
    try:
        if args.cmd == "check":
            return cmd_check()
        if args.cmd == "notes":
            return cmd_notes(args.version)
        if args.cmd == "bump":
            return cmd_bump(args.target, args.date)
    except ValueError as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 1
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
