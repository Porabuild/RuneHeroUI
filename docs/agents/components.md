# Component implementation

Read this guide when adding or changing components, theme tokens, or `rune-kit`
adapters.

## Pure view functions and `Kit`

- `AppSpec::new` takes `fn(&S, &mut Cx<S>) -> El`, including for unit state
  (`fn view(_: &(), cx: &mut Cx<()>) -> El`). Keep app data in `S` and mutate
  it through typed callbacks.
- Components are typed Rust builders configured via consuming `self` setters
  (`.key(...)`, `.state(State)`, `.variant(...)`, `.size(...)`) and built with
  `.build(k) -> El` or `.build(k, &mut layer) -> El`.
- Call `theme::kit(cx.system_dark())` inside the view to get a cached `&Kit`
  for the active blend mode. `theme::to_kit(&theme)` returns an owned `Kit`.
  Pass it to builders by reference.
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
- Build a single `Toast` inline with `.build(k)`. A floating `ToastRegion`
  takes `.build(k, &mut layer)`.
- Root views mount both parts once with `rune_heroui::root(body, layer)`.

## Accessibility, keyboard & motion

- Expose stable `.key(...)` identifiers for interactive elements and test
  targets.
- Preserve accessible `role`, `name`, and `states` (such as `busy` and
  `disabled` on pending buttons, and descriptive labels on icon-only controls).
- Test keyboard activation and disabled-item skipping for pickers. For dialogs,
  test focus trapping, Escape dismissal and focus return. Use
  `src/components/overlays/tests.rs` for examples.
- Gate press/hover scale animations on reduced-motion helpers
  (`press_scale_snap_reduced_motion(true)`).
- Do not add `#[allow(...)]` without a `reason = "..."`.

## Per-row work in lists

`build` runs on every state change, so work repeated for each row adds up.

- Look up selected rows with `SelectedKeys` (`common.rs`), and share the
  selection with row callbacks as one `Rc<[_]>`. Build the index once.
- Fold a search query once with `Filter::query`, then call `matches` per row.
- Both helpers are crate-private. Add new pickers to `PICKERS` in
  `scripts/test_hot_paths.py` and run `python3 scripts/test_hot_paths.py`.

## Headless behavior tests

Each component module keeps tests in `src/components/<module>/tests.rs`.
Use `rune::{Env, Runtime}` for event simulation. The `headless` re-export
provides widget logic such as civil date types. The following test body
uses `find_a11y` from `src/components/buttons/tests.rs` and assumes a button
named `Save` with key `save` that increments `App::presses`.

```rust
use rune::{Env, Runtime};

let mut rt = Runtime::new(App::default(), view, (420.0, 640.0), Env::new(false, 1.0));
rt.frame(0.0);
rt.settle_all();
rt.frame(0.0);

let tree = rt.accessibility_json();
assert_eq!(find_a11y(&tree, "save").unwrap()["name"], "Save");
let (x, y) = rt.find("save").expect("save button");
rt.pointer_down(x, y);
rt.pointer_up(x, y);
rt.frame(1.0 / 60.0);
rt.settle_all();
assert_eq!(rt.state.presses, 1);
```

Always test both light (`Env::new(false, 1.0)`) and dark
(`Env::new(true, 1.0)`) modes when changing tokens, fills, or contrast.
