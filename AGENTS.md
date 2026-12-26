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
3. Read [Workflow and architecture](docs/agents/workflow.md) and the matching
   task guide below. Check `Cargo.toml`, `src/lib.rs` and the target module's
   re-exports before using a feature or API.
4. In a new worktree, run `python3 scripts/seed_worktree.py` with Python 3.11+
   before the first build to reuse dependencies from a sibling worktree.

## Start with a headless check

Run `cargo run -- --list-scenes` for the gallery registry. Use the example's own
`--list-scenes` when testing an example. Pass `--snap` or `--tree` to capture
without opening a window. Verify interactions with a `Runtime` test.

```sh
cargo test --example hello
cargo run -- --scene focused:button --theme dark --size 726x420 --scale 1 --settle --snap target/button.png --tree target/button.json
```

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
python3 scripts/release.py check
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
- [Headless and gallery](docs/agents/headless-gallery.md) — shell, tile, state and
  focused scenes, examples, the WebAssembly bridge and parity scripts.
- [Performance skill](.claude/skills/performance/SKILL.md) — read before changing
  a list, picker, selection or search component, measuring performance, or
  changing CI cache steps.

`CLAUDE.md` is a symlink to this file. [`llms.txt`](llms.txt) supplements these
guides and does not replace reading the implementation and tests.
