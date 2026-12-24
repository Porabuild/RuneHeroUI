# Component implementation

Read this guide when adding or changing components, theme tokens, or `rune-kit`
adapters.

## Pure view functions and `Kit`

- Components are typed Rust builders configured via consuming `self` setters
  (`.key(...)`, `.state(State)`, `.variant(...)`, `.size(...)`) and built with
  `.build(k) -> El` or `.build(k, &mut layer) -> El`.
- Read semantic tokens from `common::hero_tokens(k)`. `HeroTokens` attaches to
  Rune's standard `Kit` via `Kit::with_ext` in `src/theme/kit_adapter.rs`.
- Never fork `rune-kit` widgets; compose them under `rune_heroui::kit::*`
  (`kit::Callout`, `kit::Table`, `kit::Badge`, `kit::Keybind`, `kit::Tree`) so
  both widget families switch light/dark and OKLCH themes together.

## `Color` vs `RgbaColor`

- `rune_heroui::Color` (re-exported from `core`) is the semantic role enum:
  `Default | Accent | Success | Warning | Danger`.
- `rune_heroui::RgbaColor` aliases linear-sRGB `rune::Color`.
- Derive hover, soft, and foreground mixes live via `mix_oklab`, `soft_mix`, and
  `rune::theme::for_blend` rather than hard-coding static hex shades.

## Two-part overlay layer contract

- Overlays, dialogs, drawers, popovers, dropdowns, selects, comboboxes,
  autocompletes, command palettes, hover cards, tooltips, toast regions, and
  picker popovers must accept `layer: &mut Vec<El>`.
- Return the trigger (or inline placeholder) directly and push scrims and
  floating surfaces into `layer`.
- Root views mount both parts once with `rune_heroui::root(body, layer)`.

## Accessibility, keyboard & motion

- Expose stable `.key(...)` identifiers for interactive elements and test
  targets.
- Preserve accessible `role`, `name`, and `states` (such as `busy` and
  `disabled` on pending buttons, and descriptive labels on icon-only controls).
- Gate press/hover scale animations on reduced-motion helpers
  (`press_scale_snap_reduced_motion(true)`).
- Do not add `#[allow(...)]` without a `reason = "..."`.

## Per-row work in lists

`build` runs on every state change, so work repeated for each row adds up.

- Look up selected rows with `SelectedKeys` (`common.rs`), and share the
  selection with row callbacks as one `Rc<[_]>`. Never search or copy it per row.
- Fold a search query once with `Filter::query`, then call `matches` per row.
- `scripts/test_hot_paths.py` enforces both in CI. Add new pickers to its list.

## Headless behavior tests

Each component module keeps tests in `src/components/<module>/tests.rs`:

```rust
let mut rt = Runtime::new(App::default(), view, (420.0, 640.0), Env::new(false, 1.0));
rt.frame(0.0);
rt.settle_all();
rt.frame(0.0);

let a11y = rt.accessibility_json();
let (x, y) = rt.find("save").expect("save button");
rt.pointer_down(x, y);
rt.pointer_up(x, y);
rt.frame(0.016);
rt.settle_all();
assert_eq!(rt.state.presses, 1);
```

Always test both light (`Env::new(false, 1.0)`) and dark
(`Env::new(true, 1.0)`) modes when changing tokens, fills, or contrast.
