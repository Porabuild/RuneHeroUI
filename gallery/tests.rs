//! Headless runtime tests covering all gallery scenes, navigation, theming, and overlays.

use rune::{Env, Key, KeyEvent, Mods, Runtime};
use rune_heroui::theme::Appearance;

use crate::state::{AccentPreset, Category, GalleryState};
use crate::{SCENES, build_app};

fn settle(rt: &mut Runtime<GalleryState>) {
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(1.0 / 60.0);
}

fn find_el(rt: &Runtime<GalleryState>, key: &str) -> Option<rune::ElementInfo> {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
}

fn click_key(rt: &mut Runtime<GalleryState>, key: &str) {
    let (x, y) = rt
        .find(key)
        .unwrap_or_else(|| panic!("element `{key}` not found"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

fn press_key(rt: &mut Runtime<GalleryState>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

#[test]
fn every_scene_renders_in_light_and_dark() {
    for dark in [false, true] {
        for (id, setup) in SCENES {
            if id.starts_with("tile:") || id.starts_with("state:") {
                continue;
            }
            let mut rt = build_app().headless_runtime((1200.0, 800.0), Env::new(dark, 1.0));
            rt.update(|s, _| setup(s));
            settle(&mut rt);

            let root = find_el(&rt, "gallery-root")
                .unwrap_or_else(|| panic!("scene `{id}` (dark={dark}) missing gallery-root"));
            assert!((root.rect[2] - 1200.0).abs() < 1.0, "root width on `{id}`");
            assert!((root.rect[3] - 800.0).abs() < 1.0, "root height on `{id}`");

            let scroll = find_el(&rt, "gallery-scroll")
                .unwrap_or_else(|| panic!("scene `{id}` (dark={dark}) missing gallery-scroll"));
            assert!(
                scroll.rect[3] > 0.0 && scroll.rect[3] <= 800.0,
                "bounded scroll height on `{id}`: {}",
                scroll.rect[3]
            );
            assert!(
                find_el(&rt, "gallery-sidebar").is_some(),
                "scene `{id}` (dark={dark}) missing sidebar"
            );
            let topbar = find_el(&rt, "gallery-topbar")
                .unwrap_or_else(|| panic!("scene `{id}` (dark={dark}) missing topbar"));
            assert!(
                topbar.rect[3] <= 72.0,
                "scene `{id}` (dark={dark}) topbar wrapped: {}pt",
                topbar.rect[3]
            );

            match *id {
                "buttons-extras" => assert!(find_el(&rt, "page-buttons-extras").is_some()),
                "surfaces-extras" => assert!(find_el(&rt, "page-surfaces-extras").is_some()),
                "forms-inputs" => assert!(find_el(&rt, "page-forms-inputs").is_some()),
                "navigation-extras" => assert!(find_el(&rt, "page-navigation-extras").is_some()),
                "states" => {
                    assert!(find_el(&rt, "page-states").is_some());
                    assert!(find_el(&rt, "state-btn-Rest").is_some());
                    assert!(find_el(&rt, "state-btn-Disabled").is_some());
                    assert!(find_el(&rt, "state-btn-Pending").is_some());
                    assert!(find_el(&rt, "state-input-Invalid").is_some());
                }
                "modal-open" => assert!(find_el(&rt, "demo-modal-dialog").is_some()),
                "alert-dialog-open" => {
                    assert!(find_el(&rt, "demo-alert-dialog-dialog").is_some());
                }
                "drawer-open" => assert!(find_el(&rt, "demo-drawer-drawer").is_some()),
                "popover-open" => assert!(find_el(&rt, "demo-popover-content").is_some()),
                "tooltip-open" => assert!(find_el(&rt, "demo-tooltip-tooltip").is_some()),
                "hover-card-open" => assert!(find_el(&rt, "demo-hover-card-card").is_some()),
                "dropdown-open" => assert!(find_el(&rt, "demo-dropdown-content").is_some()),
                "select-open" => assert!(find_el(&rt, "demo-select-content").is_some()),
                "combobox-open" => assert!(find_el(&rt, "demo-combobox-content").is_some()),
                "toast-open" => assert!(find_el(&rt, "gallery-toast-region").is_some()),
                "command-palette-open" => {
                    assert!(find_el(&rt, "gallery-command-palette-dialog").is_some());
                }
                _ => {}
            }
        }
    }
}

#[test]
fn every_tile_scene_renders_at_624x361() {
    assert_eq!(crate::tiles::TILE_SLUGS.len(), 66);
    for slug in crate::tiles::TILE_SLUGS {
        let scene_id = format!("tile:{slug}");
        let (_, setup) = SCENES
            .iter()
            .find(|(id, _)| *id == scene_id)
            .unwrap_or_else(|| panic!("missing scene `{scene_id}` in SCENES"));
        for dark in [false, true] {
            let mut rt = build_app().headless_runtime((624.0, 361.0), Env::new(dark, 1.0));
            rt.update(|s, _| setup(s));
            settle(&mut rt);

            let stage = find_el(&rt, "tile-stage")
                .unwrap_or_else(|| panic!("scene `{scene_id}` (dark={dark}) missing tile-stage"));
            assert!(
                (stage.rect[2] - 624.0).abs() < 1.0,
                "tile-stage width on `{scene_id}`: {}",
                stage.rect[2]
            );
            assert!(
                (stage.rect[3] - 361.0).abs() < 1.0,
                "tile-stage height on `{scene_id}`: {}",
                stage.rect[3]
            );
        }
    }
}

#[test]
fn every_state_scene_renders_at_624x361() {
    assert_eq!(crate::tiles::STATE_SLUGS.len(), 18);
    for slug in crate::tiles::STATE_SLUGS {
        let scene_id = format!("state:{slug}");
        let (_, setup) = SCENES
            .iter()
            .find(|(id, _)| *id == scene_id)
            .unwrap_or_else(|| panic!("missing scene `{scene_id}` in SCENES"));
        for dark in [false, true] {
            let mut rt = build_app().headless_runtime((624.0, 361.0), Env::new(dark, 1.0));
            rt.update(|s, _| setup(s));
            settle(&mut rt);

            let stage = find_el(&rt, "state-stage")
                .unwrap_or_else(|| panic!("scene `{scene_id}` (dark={dark}) missing state-stage"));
            assert!(
                (stage.rect[2] - 624.0).abs() < 1.0,
                "state-stage width on `{scene_id}`: {}",
                stage.rect[2]
            );
            assert!(
                (stage.rect[3] - 361.0).abs() < 1.0,
                "state-stage height on `{scene_id}`: {}",
                stage.rect[3]
            );
        }
    }
}

#[test]
fn sidebar_category_switching_works() {
    let mut rt = build_app().headless_runtime((1200.0, 800.0), Env::new(false, 1.0));
    settle(&mut rt);
    assert_eq!(rt.state.category, Category::Overview);

    for cat in Category::ALL {
        click_key(&mut rt, &format!("sidebar-{}", cat.id()));
        assert_eq!(rt.state.category, cat, "clicked sidebar-{}", cat.id());
    }
}

#[test]
fn theme_toggle_and_accent_presets_work() {
    // System light default (`appearance: None`) respects Env(false, 1.0).
    let mut light_rt = build_app().headless_runtime((1200.0, 800.0), Env::new(false, 1.0));
    settle(&mut light_rt);
    assert_eq!(light_rt.state.appearance, None);
    assert!(!light_rt.state.is_dark(false));

    click_key(&mut light_rt, "topbar-theme-toggle");
    assert_eq!(light_rt.state.appearance, Some(Appearance::Dark));

    for preset in AccentPreset::ALL {
        click_key(&mut light_rt, &format!("preset-{}", preset.id()));
        assert_eq!(light_rt.state.accent, preset);
    }

    // Distinct OKLCH accent colors across all 4 presets.
    let colors: Vec<_> = AccentPreset::ALL
        .into_iter()
        .map(|p| p.build_theme(true).colors.accent.color)
        .collect();
    for i in 0..colors.len() {
        for j in (i + 1)..colors.len() {
            assert_ne!(
                colors[i], colors[j],
                "presets {i} and {j} share identical accent color"
            );
        }
    }

    // Emerald light seed yields white foreground ink to match rune-kit Accent badges.
    assert_eq!(
        AccentPreset::Emerald
            .build_theme(false)
            .colors
            .accent
            .foreground,
        rune::Color::WHITE
    );

    // System dark default (`appearance: None`) respects Env(true, 1.0) for `--theme dark`.
    let mut dark_rt = build_app().headless_runtime((1200.0, 800.0), Env::new(true, 1.0));
    settle(&mut dark_rt);
    assert_eq!(dark_rt.state.appearance, None);
    assert!(dark_rt.state.is_dark(true));

    click_key(&mut dark_rt, "topbar-theme-toggle");
    assert_eq!(dark_rt.state.appearance, Some(Appearance::Light));
}

#[test]
fn interactive_controls_and_overlays_work() {
    let mut rt = build_app().headless_runtime((1200.0, 1000.0), Env::new(false, 1.0));
    settle(&mut rt);

    // Overview interactive button & switch.
    click_key(&mut rt, "overview-click-btn");
    assert_eq!(rt.state.overview_clicks, 1);

    let prev_notif = rt.state.overview_notifications;
    click_key(&mut rt, "overview-notif-switch");
    assert_ne!(rt.state.overview_notifications, prev_notif);

    // Buttons page: press, toggle, pending simulation.
    click_key(&mut rt, "sidebar-buttons");
    click_key(&mut rt, "btn-Md-Primary");
    assert_eq!(rt.state.btn_presses, 1);
    let prev_bold = rt.state.btn_toggle_bold;
    click_key(&mut rt, "toggle-bold");
    assert_ne!(rt.state.btn_toggle_bold, prev_bold);
    click_key(&mut rt, "btn-toggle-pending");
    assert!(rt.state.btn_pending);

    // Navigation page: tab switching.
    click_key(&mut rt, "sidebar-navigation");
    click_key(&mut rt, "nav-tabs-primary-tab-metrics");
    assert_eq!(rt.state.nav_tab_primary, "metrics");

    // Overlays page: Modal open & Escape close, Select open & Escape close, Toast push.
    click_key(&mut rt, "sidebar-overlays");
    click_key(&mut rt, "trigger-modal");
    assert!(rt.state.modal_open);
    assert!(find_el(&rt, "demo-modal-dialog").is_some());
    press_key(&mut rt, Key::Escape, Mods::default());
    assert!(!rt.state.modal_open);

    click_key(&mut rt, "demo-select-field");
    assert!(rt.state.select_open);
    press_key(&mut rt, Key::Escape, Mods::default());
    assert!(!rt.state.select_open);

    // Global CommandPalette via Ctrl+K shortcut and Escape close.
    press_key(
        &mut rt,
        Key::Text("k".to_owned()),
        Mods {
            ctrl: true,
            ..Mods::default()
        },
    );
    assert!(rt.state.command_palette_open);
    press_key(&mut rt, Key::Escape, Mods::default());
    assert!(!rt.state.command_palette_open);

    // Push toast notification.
    rt.update(|s, _| {
        s.push_toast("Saved", "Ready for inspection", rune_heroui::Color::Success);
    });
    settle(&mut rt);
    assert_eq!(rt.state.toasts.len(), 1);
    assert!(find_el(&rt, "gallery-toast-region").is_some());
}
