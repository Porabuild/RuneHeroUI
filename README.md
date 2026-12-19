# RuneHeroUI

Hybrid HeroUI v3.2.7 design system built on [`anomalyco/rune`](https://github.com/anomalyco/rune) (`rune-kit` + `rune-headless`).

## Architecture

RuneHeroUI is a **single crate** (`rune-heroui`) that keeps `rune-kit` intact and layers HeroUI v3 tokens and components over it using a single `Kit` token carrier:

- **`rune_heroui::core`** (`src/core/`) provides pure HeroUI v3 enums, OKLCH/OKLab color helpers on linear-sRGB `rune::Color`, formatting, validation (`ValidationErrors`), selection, and string filtering.
- **`rune_heroui::theme`** (`src/theme/`) translates HeroUI v3.2.7 light/dark OKLCH tokens, live OKLab derived shades (`hover`, `soft`, `soft_foreground`, surface/border/separator ladders), elevation shadows, blend-mode adaptation (`rune::theme::for_blend`), and 245 embedded Lucide icons (`lucide-static` v1.31.0) onto `rune_kit::Kit` and attaches `HeroTokens` via `Kit::with_ext`. Optional `serde` support enables sparse JSON `ThemeDocument` loading.
- **`rune_heroui::components`** (`src/components/`) wraps `rune-kit` controls where behavior aligns (`Button`, `Switch`, `Checkbox`, `RadioGroup`, `Slider`, `ProgressBar`, `Input`, `TextArea`, `NumberField`, `Link`, `Spinner`, `Popover`, `Tooltip`, `HoverCard`) and builds HeroUI-specific geometry on `rune` + `rune-headless` (`Card`, `Surface`, `Alert`, `Avatar`, `Chip`, `Tabs`, `Accordion`, `InputGroup`, `InputOtp`, `Form`, `ListBox`, `Modal`, `AlertDialog`, `Drawer`, `Dropdown`, `Select`, `ComboBox`, `ToastRegion`, `CommandPalette`).
- Both HeroUI components and unmodified `rune-kit` widgets (`kit::Callout`, `kit::Table`, `kit::Badge`, `kit::Keybind`, etc.) read from the same `Kit` and switch themes together.

All Rune dependencies are pinned to `https://github.com/anomalyco/rune` at revision `30eb8ce4f3965912c540d740fb3c599c7a5e50e8` with zero `[patch.crates-io]` entries.

## Repository Layout

| Path | Target / Module | Role |
| --- | --- | --- |
| `src/core/` | `rune_heroui::core` | Pure HeroUI v3 enums, OKLCH/OKLab color helpers, formatting, validation, selection, and filtering |
| `src/theme/` | `rune_heroui::theme` | `Theme` / `ThemeBuilder`, semantic/layout tokens, optional `serde` `ThemeDocument`, `kit` / `to_kit` / `kit_theme` / `kit_theme_pair`, skins, and 245 Lucide icons |
| `src/components/` | `rune_heroui::components` | 47 HeroUI v3 components across `display`, `buttons`, `forms`, and `overlays` |
| `gallery/` | `rune-heroui-gallery` (`[[bin]]`) | Interactive component gallery and showcase |
| `examples/hello.rs` | `hello` (`[[example]]`) | Minimal card, switch, button, chip, icon, and typography app |
| `examples/form.rs` | `form` (`[[example]]`) | Validated sign-up form with `Input`, `InputGroup`, `Select`, `Checkbox`, `Switch`, `Alert`, and `Form` |
| `examples/theme_switch.rs` | `theme_switch` (`[[example]]`) | Live Light/Dark and OKLCH preset switcher driving HeroUI and native `rune-kit` widgets side by side |

### Feature Flags

- `components` *(default)* — enables `theme`, `core`, `headless`, `kit`, and re-exports all HeroUI components at the crate root.
- `theme` — enables `core`, `kit_core`, and `theme`.
- `core` — enables `core` only (no `rune-kit` / `rune-headless` dependencies).
- `serde` — enables `theme` plus JSON `ThemeDocument` serialization/deserialization.

## Component Inventory

- **Display (10):** `Surface`, `Card` (+ `CardHeader`, `CardTitle`, `CardDescription`, `CardContent`, `CardFooter`), `Typography` (`Heading`, `Text`, `Code`), `Separator`, `Skeleton`, `Spinner`, `ScrollShadow`, `HeroIcon`, `Alert`, `Avatar` (+ `AvatarGroup`, `AvatarGroupCount`)
- **Buttons & Navigation (14):** `Button`, `ButtonGroup`, `CloseButton`, `ToggleButton`, `Chip`, `Badge` (+ `BadgeAnchor`), `Kbd`, `Link`, `Tabs`, `Accordion`, `Disclosure`, `Breadcrumbs`, `Pagination`, `TagGroup`
- **Forms & Data (12):** `Switch`, `Checkbox` (+ `CheckboxItem`, `CheckboxGroup`), `RadioGroup` (+ `RadioItem`), `Slider`, `ProgressBar` / `Meter`, `Field` (+ `Label`, `Description`, `FieldError`), `Input` / `TextArea`, `InputGroup`, `InputOtp`, `NumberField`, `Form`, `ListBox` (+ `ListBoxItem`, `ListBoxSection`)
- **Overlays (11):** `Modal`, `AlertDialog`, `Drawer`, `Popover`, `Tooltip`, `HoverCard`, `Dropdown`, `Select`, `ComboBox`, `Toast` / `ToastRegion`, `CommandPalette`

Overlays follow Rune's two-part layer contract: `.build(k, &mut layer) -> El` returns the trigger (or placeholder) in place and pushes scrims and floating surfaces into `layer`, which the root view mounts with `rune_heroui::root(body, layer)`.

## `rune-kit` Interop

Every app constructs or scopes one HeroUI `Kit` / `KitTheme` and passes `&*k` to both HeroUI components and `rune_heroui::kit::*`:

```rust
use rune_heroui::rune::{Cx, El, col};
use rune_heroui::{Button, Color, RgbaColor, Variant, kit, root, theme};

fn view(cx: &mut Cx<()>) -> El {
    let k = theme::kit(cx.system_dark());
    let layer = Vec::new();
    let _role: Color = Color::Accent;
    let _ink: RgbaColor = RgbaColor::WHITE;

    let body = col()
        .padding(16.0)
        .gap(12.0)
        .fill(k.c.page)
        .child(Button::new("Save").variant(Variant::Primary).build(k))
        .child(
            kit::Callout::info()
                .title("Shared tokens")
                .description("HeroUI and native rune-kit widgets switch themes together.")
                .build(k),
        );
    root(body, layer)
}
```

### Name Collisions

- `Color` at the `rune_heroui` root is the HeroUI semantic role enum (`Default | Accent | Success | Warning | Danger`). Use `RgbaColor` (re-export of `rune::Color`) for linear-sRGB RGBA colors.
- Native `rune-kit` controls live under `rune_heroui::kit::*` (e.g., `kit::Button`, `kit::Card`, `kit::Callout`, `kit::Table`, `kit::Badge`, `kit::Keybind`), avoiding collisions with HeroUI builders at the crate root.
- In Rust's namespaces, `rune_heroui::kit` is the `rune_kit` crate in path position (`kit::Callout`) and the default HeroUI kit helper in call position (`kit(dark)`). Prefer `rune_heroui::theme::kit(dark)` for clarity.

## Running Apps, Tests & Headless Tooling

```sh
cargo run
cargo run --example hello
cargo run --example form
cargo run --example theme_switch
cargo test --all-targets --all-features
```

Every Rune app accepts headless inspection and capture flags after `--`:

```sh
# List registered scenes
cargo run --example form -- --list-scenes

# Render a named scene in dark mode to a PNG snapshot
cargo run --example theme_switch -- --scene emerald --theme dark --snap out.png

# Dump the rendered element/accessibility tree to JSON
cargo run --example hello -- --scene on --tree tree.json
```

## License & Attribution

Licensed under the [Apache License, Version 2.0](LICENSE) (with Lucide icon notices under ISC / MIT). See [NOTICE](NOTICE) for full HeroUI / HeroGPUI Apache-2.0 attribution and Lucide (`lucide-static` v1.31.0, ISC License) / Feather (MIT License) icon notices.