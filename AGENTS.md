# RuneHeroUI agent guide

RuneHeroUI (`rune-heroui`) is a single-crate Rust UI component library built on
[`anomalyco/rune`](https://github.com/anomalyco/rune) (`rune-kit` and
`rune-headless`). The repository targets Rust `1.101`, edition `2024`,
`unsafe_code = "deny"`, and pins every Rune git dependency in `Cargo.toml` at
`rev = "cd842ba4d8ebfe06e99ce02c7d44a562d170eea7"` with zero
`[patch.crates-io]` entries.

## Before editing

1. Run `git status --short` and inspect the diff before changing anything. Treat
   pre-existing edits as user-owned and do not revert, format, or stage unrelated
   files.
2. Check [`llms.txt`](llms.txt) and read the target module, its callers, and its
   tests before writing code. Do not emit GPUI APIs (`gpui::*`, `Render`,
   `IntoElement`, `app_focus_root`) or legacy design-token names.
3. Read the matching task guide below before starting implementation work.
4. In a new worktree, run `python3 scripts/seed_worktree.py` before the first
   build to reuse dependencies a sibling worktree already compiled.

## Core commands

```sh
cargo fmt --all -- --check
cargo check --no-default-features --features core
cargo check --no-default-features --features theme
cargo check --no-default-features --features theme,serde
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
cargo test --doc --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features
```

Run focused tests while iterating (`cargo test --lib <module>` or
`cargo test --bin rune-heroui-gallery`) and match final verification to the
matrix in [`docs/agents/workflow.md`](docs/agents/workflow.md).

## Task guides

- [Workflow and architecture](docs/agents/workflow.md) — repository layout,
  invariants, and change-to-verification matrix.
- [Component implementation](docs/agents/components.md) — pure views,
  `Kit::with_ext`, `Color` vs `RgbaColor`, two-part overlay layers, and headless
  `Runtime` tests.
- [Headless and gallery](docs/agents/headless-gallery.md) — 112 gallery scenes,
  examples, CLI capture flags, and parity/icon scripts.
- [Performance skill](.claude/skills/performance/SKILL.md) — read before changing
  a list, picker or search component, and before measuring or optimising.

`CLAUDE.md` is a symlink to this file. [`llms.txt`](llms.txt) supplements these
guides and does not replace reading the implementation and tests.
