---
name: performance
description: Rules and a measuring procedure for RuneHeroUI speed, memory and CI cache work. Use when adding or changing a list, picker, selection or search component, when asked to optimise, profile or benchmark anything, before claiming that something is slow or faster, and when editing rust-cache steps in CI.
---

# Performance

## Rules when writing components

`build` runs on every state change, so work repeated for each row adds up.
Follow [Per-row work in lists](../../../docs/agents/components.md#per-row-work-in-lists):

- Look up selected rows with `SelectedKeys`; share the selection with row
  callbacks as one `Rc<[_]>`. See `src/components/forms/list_box.rs`.
- Fold a search query once with `Filter::query`, then call `matches` per row.
  See `src/components/overlays/command_palette.rs`.
- Add a new picker to `PICKERS` in `scripts/test_hot_paths.py`, then run
  `python3 scripts/test_hot_paths.py`.
- Every `Swatinem/rust-cache` step in `ci.yml` saves from `main` only.

## Before calling something slow

1. Reproduce it in a release build with realistic data. If the benchmark does
   not show the cost, drop the item and say so.
2. `Runtime::frame(dt)` takes the seconds **since the last frame**, not a clock.
   Pass `1.0 / 60.0` every time. Passing a growing total makes loops look about
   100 times slower than they are.
3. Check the number against a known one. A frame with no state change should
   take microseconds. If it takes milliseconds, suspect the benchmark first.
4. Compare the cost with the time available (16.7 ms per frame at 60 Hz) before
   proposing a change, and more so if the change could alter the picture.

## Changing it

1. Change one thing at a time. Alternate old and new runs, at least 5 of each,
   with no build or test running beside them.
2. Report the median, the range and the number of runs, and also CPU time and
   peak memory. Include small inputs, so a slowdown there is not missed.
3. Keep the change only if the gain is larger than the spread between runs.
   Otherwise undo it and report that.
4. Prove behaviour is the same: compare `accessibility_json()` and `elements()`
   from both versions over many inputs, including clicks, accented text and
   blank queries. For visual code, also compare captures from
   `scripts/pixel_parity.py`.
5. Add a test for each edge case. If the gain matters, add a check to
   `scripts/test_hot_paths.py` and confirm that it fails on the old code.
6. Run the checks for the change type in
   [workflow.md](../../../docs/agents/workflow.md#verification-by-change-type).
7. If an earlier number turns out to be wrong, say so plainly with the
   corrected one.

## Comparing two versions

Work in a temporary folder outside the repository. Choose the baseline commit
explicitly. `HEAD` works when the change is still uncommitted. Create
`<tmp>/old`, export the baseline with `git archive <baseline> | tar -x -C <tmp>/old`,
and change `version` in its `Cargo.toml` so that Cargo accepts both copies.
Create `<tmp>/cmp` with the files below, copy the repository's `Cargo.lock`
into it, and set both
`CARGO_TARGET_DIR` and `CARGO_BUILD_BUILD_DIR` to a folder under `<tmp>`.
Build with `cargo build --release` using the Rust version from `Cargo.toml`
(`package.rust-version`).

`Cargo.toml` (use the repository's Rune `rev`):

```toml
[package]
name = "cmp"
version = "0.0.0"
edition = "2024"

[workspace]

[dependencies]
old = { package = "rune-heroui", path = "../old" }
new = { package = "rune-heroui", path = "<this checkout>" }
rune = { git = "https://github.com/anomalyco/rune", rev = "<rev>" }
```

`src/case.rs`, compiled once per version, holds the work to measure:

```rust
use lib::{ListBox, ListBoxItem, core::SelectionMode, theme::kit};
use std::hint::black_box;

pub fn case(n: usize, selected: usize) -> impl FnMut() {
    move || {
        let list = ListBox::new("lb")
            .selection_mode(SelectionMode::Multiple)
            .items((0..n).map(|i| ListBoxItem::new(format!("k{i}"), format!("Item {i}"))))
            .selected_keys((0..selected).map(|i| format!("k{i}")));
        black_box(list.build(kit(false)));
    }
}
```

`src/main.rs`:

```rust
use std::time::Instant;
mod old_version { use ::old as lib; include!("case.rs"); }
mod new_version { use ::new as lib; include!("case.rs"); }

fn time(work: &mut impl FnMut()) -> f64 {
    let start = Instant::now();
    for _ in 0..20 { work(); }
    start.elapsed().as_secs_f64() * 1e6 / 20.0
}

fn main() {
    for (n, selected) in [(50, 1), (200, 0), (200, 200), (1000, 1000)] {
        let (mut old, mut new) = (old_version::case(n, selected), new_version::case(n, selected));
        time(&mut old);
        time(&mut new);
        let mut runs = [Vec::new(), Vec::new()];
        for round in 0..11 {
            for which in [round % 2, 1 - round % 2] {
                let us = if which == 0 { time(&mut old) } else { time(&mut new) };
                runs[which].push(us);
            }
        }
        for (name, r) in ["old", "new"].iter().zip(&mut runs) {
            r.sort_by(f64::total_cmp);
            println!("{n}/{selected} {name}: {:.1} us [{:.1}..{:.1}], {} runs", r[5], r[0], r[10], r.len());
        }
    }
}
```
