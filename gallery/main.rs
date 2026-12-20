//! RuneHeroUI interactive desktop and headless component gallery.
//!
//! Run with `cargo run`, or inspect scenes headlessly:
//!
//! ```sh
//! rune-heroui-gallery --list-scenes
//! rune-heroui-gallery --scene overview --theme dark --snap overview-dark.png
//! rune-heroui-gallery --scene overlays --theme light --tree overlays.json
//! ```

mod focused;
mod pages;
mod state;
mod tiles;
mod ui;

#[cfg(test)]
mod tests;

#[cfg(target_arch = "wasm32")]
mod web;

use rune::{App, AppSpec, Cx, El, Key, KeyEvent, Tx, col};
use rune_heroui::kit;
use rune_heroui::theme::to_kit;

use state::{Category, GalleryState};

type Scene = (&'static str, fn(&mut GalleryState));

macro_rules! tile_scene {
    ($slug:literal) => {
        (concat!("tile:", $slug), |s: &mut GalleryState| {
            s.clear_overlays();
            s.tile = Some($slug);
        })
    };
}

macro_rules! state_scene {
    ($slug:literal) => {
        (concat!("state:", $slug), |s: &mut GalleryState| {
            s.clear_overlays();
            s.state_tile = Some($slug);
        })
    };
}

macro_rules! focused_scene {
    ($slug:literal) => {
        (concat!("focused:", $slug), |s: &mut GalleryState| {
            s.clear_overlays();
            s.embedded = true;
            s.apply_query("", "", "", "", $slug);
        })
    };
}

const SCENES: &[Scene] = &[
    ("overview", |s| {
        s.clear_overlays();
        s.category = Category::Overview;
    }),
    ("buttons", |s| {
        s.clear_overlays();
        s.category = Category::Buttons;
    }),
    ("buttons-extras", |s| {
        s.clear_overlays();
        s.category = Category::Buttons;
        s.subview = state::SubView::ButtonsExtras;
    }),
    ("surfaces", |s| {
        s.clear_overlays();
        s.category = Category::Surfaces;
    }),
    ("surfaces-extras", |s| {
        s.clear_overlays();
        s.category = Category::Surfaces;
        s.subview = state::SubView::SurfacesExtras;
    }),
    ("forms", |s| {
        s.clear_overlays();
        s.category = Category::Forms;
    }),
    ("forms-inputs", |s| {
        s.clear_overlays();
        s.category = Category::Forms;
        s.subview = state::SubView::FormsInputs;
    }),
    ("navigation", |s| {
        s.clear_overlays();
        s.category = Category::Navigation;
    }),
    ("navigation-extras", |s| {
        s.clear_overlays();
        s.category = Category::Navigation;
        s.subview = state::SubView::NavigationExtras;
    }),
    ("colors", |s| {
        s.clear_overlays();
        s.category = Category::Colors;
    }),
    ("dates", |s| {
        s.clear_overlays();
        s.category = Category::Dates;
    }),
    ("overlays", |s| {
        s.clear_overlays();
        s.category = Category::Overlays;
    }),
    ("states", |s| {
        s.clear_overlays();
        s.category = Category::States;
    }),
    ("rune-kit-interop", |s| {
        s.clear_overlays();
        s.category = Category::Interop;
    }),
    ("modal-open", |s| {
        s.clear_overlays();
        s.category = Category::Overlays;
        s.modal_open = true;
    }),
    ("alert-dialog-open", |s| {
        s.clear_overlays();
        s.category = Category::Overlays;
        s.alert_dialog_open = true;
    }),
    ("drawer-open", |s| {
        s.clear_overlays();
        s.category = Category::Overlays;
        s.drawer_open = true;
    }),
    ("popover-open", |s| {
        s.clear_overlays();
        s.category = Category::Overlays;
        s.popover_open = true;
    }),
    ("tooltip-open", |s| {
        s.clear_overlays();
        s.category = Category::Overlays;
        s.tooltip_open = true;
    }),
    ("hover-card-open", |s| {
        s.clear_overlays();
        s.category = Category::Overlays;
        s.hover_card_open = true;
    }),
    ("dropdown-open", |s| {
        s.clear_overlays();
        s.category = Category::Overlays;
        s.dropdown_open = true;
    }),
    ("select-open", |s| {
        s.clear_overlays();
        s.category = Category::Overlays;
        s.select_open = true;
    }),
    ("combobox-open", |s| {
        s.clear_overlays();
        s.category = Category::Overlays;
        s.combobox_open = true;
    }),
    ("toast-open", |s| {
        s.clear_overlays();
        s.category = Category::Overlays;
        s.seed_demo_toasts();
    }),
    ("command-palette-open", |s| {
        s.clear_overlays();
        s.category = Category::Overlays;
        s.command_palette_open = true;
    }),
    // 66 HeroGPUI pixel-parity tile scenes (alphabetical)
    tile_scene!("accordion"),
    tile_scene!("alert"),
    tile_scene!("alertdialog"),
    tile_scene!("autocomplete"),
    tile_scene!("avatar"),
    tile_scene!("badge"),
    tile_scene!("breadcrumbs"),
    tile_scene!("button"),
    tile_scene!("buttongroup"),
    tile_scene!("calendar"),
    tile_scene!("card"),
    tile_scene!("checkbox"),
    tile_scene!("checkboxgroup"),
    tile_scene!("chip"),
    tile_scene!("closebutton"),
    tile_scene!("colorarea"),
    tile_scene!("colorfield"),
    tile_scene!("colorpicker"),
    tile_scene!("colorslider"),
    tile_scene!("colorswatch"),
    tile_scene!("colorswatchpicker"),
    tile_scene!("combobox"),
    tile_scene!("datefield"),
    tile_scene!("datepicker"),
    tile_scene!("daterangepicker"),
    tile_scene!("disclosure"),
    tile_scene!("drawer"),
    tile_scene!("dropdown"),
    tile_scene!("fieldset"),
    tile_scene!("form"),
    tile_scene!("input"),
    tile_scene!("inputgroup"),
    tile_scene!("inputotp"),
    tile_scene!("kbd"),
    tile_scene!("label-messages"),
    tile_scene!("link"),
    tile_scene!("listbox"),
    tile_scene!("meter"),
    tile_scene!("modal"),
    tile_scene!("numberfield"),
    tile_scene!("pagination"),
    tile_scene!("popover"),
    tile_scene!("progressbar"),
    tile_scene!("progresscircle"),
    tile_scene!("radiogroup"),
    tile_scene!("rangecalendar"),
    tile_scene!("scrollshadow"),
    tile_scene!("searchfield"),
    tile_scene!("select"),
    tile_scene!("separator"),
    tile_scene!("skeleton"),
    tile_scene!("slider"),
    tile_scene!("spinner"),
    tile_scene!("surface"),
    tile_scene!("switch"),
    tile_scene!("table"),
    tile_scene!("tabs"),
    tile_scene!("taggroup"),
    tile_scene!("textarea"),
    tile_scene!("textfield"),
    tile_scene!("timefield"),
    tile_scene!("toast"),
    tile_scene!("togglebutton"),
    tile_scene!("toolbar"),
    tile_scene!("tooltip"),
    tile_scene!("typography"),
    // 3 extra RuneHeroUI tile scenes (outside HeroGPUI's 66-tile parity set)
    tile_scene!("commandpalette"),
    tile_scene!("heroicon"),
    tile_scene!("hovercard"),
    // 18 interactive/open/forced-state scenes (624×361)
    state_scene!("dropdown-open"),
    state_scene!("select-open"),
    state_scene!("combobox-open"),
    state_scene!("autocomplete-open"),
    state_scene!("tooltip-open"),
    state_scene!("toast-open"),
    state_scene!("colorpicker-open"),
    state_scene!("datepicker-open"),
    state_scene!("daterangepicker-open"),
    state_scene!("button-variants"),
    state_scene!("input-states"),
    state_scene!("checkbox-states"),
    state_scene!("switch-states"),
    state_scene!("tabs-secondary"),
    state_scene!("alert-statuses"),
    state_scene!("badge-variants"),
    state_scene!("chip-variants"),
    state_scene!("slider-states"),
    // 70 focused interactive embed scenes (726×420, 69 COMPONENT_SPECS + theme-preview)
    focused_scene!("accordion"),
    focused_scene!("alert"),
    focused_scene!("alertdialog"),
    focused_scene!("autocomplete"),
    focused_scene!("avatar"),
    focused_scene!("badge"),
    focused_scene!("breadcrumbs"),
    focused_scene!("button"),
    focused_scene!("buttongroup"),
    focused_scene!("calendar"),
    focused_scene!("card"),
    focused_scene!("checkbox"),
    focused_scene!("checkboxgroup"),
    focused_scene!("chip"),
    focused_scene!("closebutton"),
    focused_scene!("colorarea"),
    focused_scene!("colorfield"),
    focused_scene!("colorpicker"),
    focused_scene!("colorslider"),
    focused_scene!("colorswatch"),
    focused_scene!("colorswatchpicker"),
    focused_scene!("combobox"),
    focused_scene!("commandpalette"),
    focused_scene!("datefield"),
    focused_scene!("datepicker"),
    focused_scene!("daterangepicker"),
    focused_scene!("disclosure"),
    focused_scene!("drawer"),
    focused_scene!("dropdown"),
    focused_scene!("fieldset"),
    focused_scene!("form"),
    focused_scene!("heroicon"),
    focused_scene!("hovercard"),
    focused_scene!("input"),
    focused_scene!("inputgroup"),
    focused_scene!("inputotp"),
    focused_scene!("kbd"),
    focused_scene!("label-messages"),
    focused_scene!("link"),
    focused_scene!("listbox"),
    focused_scene!("meter"),
    focused_scene!("modal"),
    focused_scene!("numberfield"),
    focused_scene!("pagination"),
    focused_scene!("popover"),
    focused_scene!("progressbar"),
    focused_scene!("progresscircle"),
    focused_scene!("radiogroup"),
    focused_scene!("rangecalendar"),
    focused_scene!("scrollshadow"),
    focused_scene!("searchfield"),
    focused_scene!("select"),
    focused_scene!("separator"),
    focused_scene!("skeleton"),
    focused_scene!("slider"),
    focused_scene!("spinner"),
    focused_scene!("surface"),
    focused_scene!("switch"),
    focused_scene!("table"),
    focused_scene!("tabs"),
    focused_scene!("taggroup"),
    focused_scene!("textarea"),
    focused_scene!("textfield"),
    focused_scene!("theme-preview"),
    focused_scene!("timefield"),
    focused_scene!("toast"),
    focused_scene!("togglebutton"),
    focused_scene!("toolbar"),
    focused_scene!("tooltip"),
    focused_scene!("typography"),
];

fn view(s: &GalleryState, cx: &mut Cx<GalleryState>) -> El {
    let dark = s.is_dark(cx.system_dark());
    let theme = s.build_theme(dark);
    let k = to_kit(&theme);

    let mut layer = Vec::new();
    if let Some(slug) = s.tile {
        let body = tiles::render_tile(slug, s, &k, dark, &mut layer);
        let stage = col()
            .key("tile-stage")
            .w_full()
            .h_full()
            .center()
            .fill(theme.colors.background)
            .child(body);
        return kit::root(stage, layer);
    }

    if let Some(slug) = s.state_tile {
        let body = tiles::render_state_tile(slug, s, &k, dark, &mut layer);
        let stage = col()
            .key("state-stage")
            .w_full()
            .h_full()
            .center()
            .fill(theme.colors.background)
            .child(body);
        return kit::root(stage, layer);
    }

    if let Some(slug) = s.component {
        if let Some(demo) = focused::render(slug, s, &k, dark, &mut layer) {
            pages::mount_global_overlays(s, &k, dark, &mut layer);
            let frame = if s.embedded {
                ui::embedded_stage(cx, &k, theme.colors.background, slug, demo)
            } else {
                ui::focused_shell(s, cx, &k, dark, slug, demo)
            };
            return kit::root(frame, layer);
        }
    }

    let body = pages::render_category(s, &k, dark, &mut layer);
    pages::mount_global_overlays(s, &k, dark, &mut layer);
    let frame = ui::shell(s, cx, &k, dark, body);
    kit::root(frame, layer)
}

fn on_key(s: &mut GalleryState, ev: &KeyEvent, _tx: &mut Tx) -> bool {
    if (ev.mods.cmd || ev.mods.ctrl)
        && matches!(&ev.key, Key::Text(t) if t.eq_ignore_ascii_case("k"))
    {
        s.command_palette_open = !s.command_palette_open;
        return true;
    }
    false
}

/// Builds the [`App`] specification shared by `main()` and headless tests.
pub fn build_app() -> App<GalleryState> {
    App::new(AppSpec {
        scenes: SCENES,
        on_key: Some(on_key),
        ..AppSpec::new(
            "RuneHeroUI Gallery",
            (1200.0, 800.0),
            GalleryState::new,
            view,
        )
    })
}

fn main() {
    #[cfg(not(target_arch = "wasm32"))]
    build_app().run();
}
